/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:33.644674
+ Revised: 	2026/12/28 00:50:05.744843
*/

//! What the game's thread and the updater's threads both see.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use semver::Version;

use crate::install::Replacer;
use crate::state::{Settings, SourceFailure, State};

/// What the handle answers with.
pub struct View {
    pub state: State,
    pub settings: Settings,
    /// Whether the settings changed since the game last took them.
    pub unsaved: bool,
    pub failed_check: Option<Vec<SourceFailure>>,
}

/// A new version in place, or whose setup is, waiting for the game to close.
pub struct Ready {
    pub version: Version,
    pub replacer: Arc<dyn Replacer>,
    pub program: PathBuf,
}

/// The one download there may be.
#[derive(Default)]
struct Download {
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    /// The game is closing: none may start.
    closing: bool,
}

pub struct Shared {
    view: Mutex<View>,
    download: Mutex<Download>,
    /// Set by the download's thread itself, so an install that ends while the game closes still
    /// counts.
    ready: Mutex<Option<Ready>>,
}

/// A panic elsewhere never makes the updater unreadable: every value is whole between statements.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub fn new(state: State, settings: Settings) -> Self {
        let view = View { state, settings, unsaved: false, failed_check: None };
        Self { view: Mutex::new(view), download: Mutex::default(), ready: Mutex::new(None) }
    }

    pub fn view(&self) -> MutexGuard<'_, View> {
        lock(&self.view)
    }

    /// Runs `start` with a fresh cancel flag and keeps its thread. Not while another download's
    /// thread still lives, nor once the game is closing.
    pub fn begin_download(
        &self,
        start: impl FnOnce(Arc<AtomicBool>) -> std::io::Result<JoinHandle<()>>,
    ) -> std::io::Result<Begun> {
        let mut download = lock(&self.download);
        if download.closing || download.thread.is_some() {
            return Ok(Begun::Refused);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        download.thread = Some(start(cancel.clone())?);
        download.cancel = cancel;
        Ok(Begun::Started)
    }

    /// The download's thread has said its last word.
    pub fn download_ended(&self) {
        lock(&self.download).thread = None;
    }

    pub fn cancel_download(&self) {
        lock(&self.download).cancel.store(true, Ordering::SeqCst);
    }

    /// Cancels the download, lets no other start, and gives its thread to wait for.
    pub fn close(&self) -> Option<JoinHandle<()>> {
        let mut download = lock(&self.download);
        download.closing = true;
        download.cancel.store(true, Ordering::SeqCst);
        download.thread.take()
    }

    pub fn set_ready(&self, ready: Ready) {
        *lock(&self.ready) = Some(ready);
    }

    pub fn take_ready(&self) -> Option<Ready> {
        lock(&self.ready).take()
    }

    pub fn ready_version(&self) -> Option<Version> {
        lock(&self.ready).as_ref().map(|ready| ready.version.clone())
    }
}

/// Whether a download began.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Begun {
    Started,
    Refused,
}
