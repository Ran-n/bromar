/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:33.055467
+ Revised: 	2026/12/28 00:50:05.517550
*/

//! What the updater works through, so that tests give it a local server, their own keys and scratch
//! files, and never the registry, the real folders or a forge.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use semver::Version;

use crate::check::Want;
use crate::copy::ThisCopy;
use crate::http::{HttpClient, HttpOptions, UreqHttp};
use crate::install::{PendingSetup, Replacer, download_folder};
use crate::signature::{PublicKey, trusted_keys};
use crate::source::SourceUrls;
use crate::target::{APP_DISPLAY, Build, current_version};

use super::{NEWER_DATA, Options, Timers};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A backstop only: a download keeps its own 30 minutes and stall limits, and gives up a request
/// that isn't answered.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(31 * 60);

pub struct Parts {
    /// Gives up after half a minute.
    pub check_http: Arc<dyn HttpClient>,
    pub download_http: Arc<dyn HttpClient>,
    pub sources: SourceUrls,
    pub keys: Vec<PublicKey>,
    pub want: Want,
    pub current: Version,
    pub downloads: PathBuf,
    /// Read before any swap; what a restart starts.
    pub program: PathBuf,
    pub replacer: Arc<dyn Replacer>,
    pub timers: Timers,
    pub newer_data: &'static AtomicBool,
    /// Done once, first; gives an earlier update's setup that stopped part-way.
    pub chores: Box<dyn FnOnce() -> Option<PendingSetup> + Send>,
}

impl Parts {
    pub fn real(build: Build, options: &Options) -> Self {
        let sources = SourceUrls::current();
        let copy = ThisCopy::find();
        let downloads = download_folder(&options.cache);
        Self {
            check_http: client(CHECK_TIMEOUT, &sources),
            download_http: client(DOWNLOAD_TIMEOUT, &sources),
            sources,
            keys: trusted_keys(),
            want: Want { build, form: copy.form() },
            current: current_version(),
            program: copy.program.clone(),
            replacer: copy.replacer(&downloads),
            timers: options.timers,
            newer_data: &NEWER_DATA,
            downloads: downloads.clone(),
            chores: Box::new(move || copy.chores(&downloads)),
        }
    }
}

/// HTTPS only, but for the debug override's local server. It says nothing but the game's name and
/// version.
fn client(total: Duration, sources: &SourceUrls) -> Arc<dyn HttpClient> {
    Arc::new(UreqHttp::new(&HttpOptions {
        user_agent: format!("{APP_DISPLAY}/{}", current_version()),
        connect_timeout: CONNECT_TIMEOUT,
        total_timeout: Some(total),
        https_only: !sources.overridden,
    }))
}
