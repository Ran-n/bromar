/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:38.402071
+ Revised: 	2026/12/28 00:50:06.515772
*/

//! A release on a local server that stands for both forges, and a scratch program to update.

use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

use crate::check::Want;
use crate::http::{HttpClient, HttpOptions, UreqHttp};
use crate::install::{InstallError, PendingSetup, Replacer, Staged};
use crate::signature::SecretKey;
use crate::signature::hashes::{checksum_line, digest};
use crate::signature::minisign::{sign, statement};
use crate::source::SourceUrls;
use crate::target::{Form, Target, asset_name, checksum_name, signature_name};
use crate::test_forge::{Reply, TestForge};

use super::super::*;

pub const CURRENT: &str = "1.0.0";
pub const NEW: &str = "1.1.0";
pub const PROGRAM: &str = "/files/program";
const GITHUB: &str = "/github";
const GITLAB: &str = "/gitlab";
/// Longer than anything here takes on a busy computer.
const PATIENCE: Duration = Duration::from_secs(30);

pub fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

pub fn new_program() -> Vec<u8> {
    (0..200_000_u32).map(|n| (n % 251) as u8).collect()
}

/// Waits until the state is what `wanted` says, and gives it.
pub fn until(updater: &Updater, wanted: impl Fn(&State) -> bool) -> State {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let state = updater.state();
        if wanted(&state) {
            return state;
        }
        assert!(Instant::now() < deadline, "still {state:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn is_offer(state: &State) -> bool {
    matches!(state, State::Available { .. })
}

pub struct World {
    pub forge: TestForge,
    pub key: SecretKey,
    pub folder: tempfile::TempDir,
    pub replacer: Arc<Scratch>,
    /// This test's own flag: the real one is the whole process's.
    pub newer_data: &'static AtomicBool,
}

impl World {
    /// Version [`NEW`] is out, whole and signed.
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("bromar.exe");
        std::fs::write(&program, b"old").unwrap();
        let world = Self {
            forge: TestForge::start(),
            key: SecretKey::generate().unwrap(),
            replacer: Arc::new(Scratch::new(program)),
            folder,
            newer_data: Box::leak(Box::new(AtomicBool::new(false))),
        };
        world.publish(NEW);
        world.forge.route(PROGRAM, Reply::ok(new_program()));
        world.sign_with(&world.key);
        world
    }

    /// Both forges say that `latest` is out, with this system's files.
    pub fn publish(&self, latest: &str) {
        let name = asset_name(&version(latest), Target::WindowsX86_64, Form::Portable);
        let files = [
            (name.clone(), PROGRAM),
            (checksum_name(&name), "/files/checksum"),
            (signature_name(&name), "/files/signature"),
        ];
        let assets = |field: &str| {
            let one = |(name, path): &(String, &str)| {
                format!(r#"{{"name":"{name}","{field}":"{}"}}"#, self.forge.url(path))
            };
            files.iter().map(one).collect::<Vec<_>>().join(",")
        };
        let github = format!(
            r#"{{"tag_name":"v{latest}","html_url":"https://hub/{latest}","assets":[{}]}}"#,
            assets("browser_download_url")
        );
        let gitlab = format!(
            r#"{{"tag_name":"v{latest}","_links":{{"self":"https://lab/{latest}"}},"assets":{{"links":[{}]}}}}"#,
            assets("direct_asset_url")
        );
        self.forge.route(GITHUB, Reply::ok(github));
        self.forge.route(GITLAB, Reply::ok(gitlab));
    }

    /// The checksum and signature of the new program, by `key`.
    pub fn sign_with(&self, key: &SecretKey) {
        let name = asset_name(&version(NEW), Target::WindowsX86_64, Form::Portable);
        let digests = digest(&new_program());
        let comment = statement(&version(NEW), &name, &digests.blake3_hex());
        let signature = sign(key, &digests.blake2b, &comment).unwrap();
        self.forge.route("/files/checksum", Reply::ok(checksum_line(&digests, &name)));
        self.forge.route("/files/signature", Reply::ok(signature));
    }

    /// Both forges give this answer.
    pub fn answer(&self, reply: &Reply) {
        self.forge.route(GITHUB, reply.clone());
        self.forge.route(GITLAB, reply.clone());
    }

    /// How many checks reached the server.
    pub fn checks(&self) -> usize {
        self.forge.hits(GITHUB)
    }

    /// Started with nothing done by itself.
    pub fn start(&self) -> Updater {
        let settings = Settings { automatic: AutomaticChecks::Off, ..Settings::default() };
        self.start_after(settings, None)
    }

    /// Started, checked, and offering [`NEW`].
    pub fn offering(&self) -> Updater {
        let updater = self.start();
        updater.check_now();
        until(&updater, is_offer);
        updater
    }

    /// Started with these settings after a run that left `stopped`. Its own checks run only when
    /// the settings say so.
    pub fn start_after(&self, settings: Settings, stopped: Option<PendingSetup>) -> Updater {
        let timers = if stopped.is_some() { Timers::Never } else { Timers::Run };
        let parts = Parts {
            check_http: client(),
            download_http: client(),
            sources: SourceUrls {
                github: self.forge.url(GITHUB),
                gitlab: self.forge.url(GITLAB),
                overridden: true,
            },
            keys: vec![self.key.public()],
            want: Want { build: Build::Release(Target::WindowsX86_64), form: Form::Portable },
            current: version(CURRENT),
            downloads: self.downloads(),
            program: self.replacer.program.clone(),
            replacer: self.replacer.clone(),
            timers,
            newer_data: self.newer_data,
            chores: Box::new(move || stopped),
        };
        Updater::with(settings, move || parts)
    }

    fn downloads(&self) -> PathBuf {
        self.folder.path().join("updates")
    }

    /// What is left in the download folder.
    pub fn downloads_left(&self) -> usize {
        std::fs::read_dir(self.downloads()).map_or(0, Iterator::count)
    }

    pub fn program(&self) -> Vec<u8> {
        std::fs::read(&self.replacer.program).unwrap()
    }
}

fn client() -> Arc<dyn HttpClient> {
    Arc::new(UreqHttp::new(&HttpOptions {
        user_agent: "Bromar/1.0.0".to_owned(),
        connect_timeout: Duration::from_secs(5),
        total_timeout: Some(PATIENCE),
        https_only: false,
    }))
}

/// Copies the download onto the scratch program, and notes every start instead of starting
/// anything.
pub struct Scratch {
    pub program: PathBuf,
    /// How long putting it in place takes.
    pub slowness: Mutex<Duration>,
    /// Stands for a setup that can't be started.
    pub is_refused: AtomicBool,
    pub replaced: AtomicUsize,
    pub started: Mutex<Vec<Vec<String>>>,
    pub reopened: Mutex<Vec<Vec<String>>>,
}

impl Scratch {
    fn new(program: PathBuf) -> Self {
        Self {
            program,
            slowness: Mutex::default(),
            is_refused: AtomicBool::new(false),
            replaced: AtomicUsize::new(0),
            started: Mutex::default(),
            reopened: Mutex::default(),
        }
    }
}

impl Replacer for Scratch {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        std::thread::sleep(*self.slowness.lock().unwrap());
        std::fs::copy(file.path(), &self.program)
            .map_err(|error| InstallError::Replace(error.into()))?;
        self.replaced.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn restart(&self, _: &std::path::Path, arguments: &[String]) -> std::io::Result<()> {
        if self.is_refused.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("the setup is gone"));
        }
        self.started.lock().unwrap().push(arguments.to_vec());
        Ok(())
    }

    fn installs_on_restart(&self) -> bool {
        self.is_refused.load(Ordering::SeqCst)
    }

    fn reopen(&self, _: &std::path::Path, arguments: &[String]) -> std::io::Result<()> {
        self.reopened.lock().unwrap().push(arguments.to_vec());
        Ok(())
    }
}
