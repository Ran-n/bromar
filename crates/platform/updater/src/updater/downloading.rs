/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:31.144775
+ Revised: 	2026/12/28 00:50:05.294554
*/

//! An update from the player's yes to the new version in place, on a thread of its own.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

use crate::check::{Offer, Status};
use crate::download::{DownloadError, DownloadJob, Limits, Progress, Watch, download};
use crate::http::HttpClient;
use crate::install::{InstallError, Replacer, install};
use crate::signature::PublicKey;
use crate::state::{Stage, UpdateFailure};

use super::LOG;
use super::control::{Control, Message, Phase, Problem};
use super::shared::{Begun, Ready, Shared};

/// How a download's thread ended.
pub enum Ended {
    Ready,
    Cancelled,
    Failed(UpdateFailure),
}

/// Everything the thread works with.
struct Job {
    http: Arc<dyn HttpClient>,
    offer: Offer,
    keys: Vec<PublicKey>,
    folder: PathBuf,
    program: PathBuf,
    replacer: Arc<dyn Replacer>,
    shared: Arc<Shared>,
    sender: Sender<Message>,
}

impl Control {
    pub(super) fn install(&mut self) {
        let Some(Status::Available(offer)) = self.status.clone() else { return };
        if !matches!(self.phase, Phase::Idle) {
            return;
        }
        let job = self.job(&offer);
        let begun = self.shared.begin_download(move |cancel| {
            let work = move || job.run(&cancel);
            std::thread::Builder::new().name("bromar-update-download".to_owned()).spawn(work)
        });
        match begun {
            Ok(Begun::Started) => {
                self.problem = None;
                self.phase = Phase::Downloading { offer, progress: None, stage: Stage::Fetching };
            }
            Ok(Begun::Refused) => tracing::info!(target: LOG, "a download can't start now"),
            Err(error) => {
                tracing::error!(target: LOG, %error, "could not start the download");
                self.update_failed(&offer, UpdateFailure::Interrupted);
            }
        }
    }

    fn job(&self, offer: &Offer) -> Job {
        Job {
            http: self.parts.download_http.clone(),
            offer: offer.clone(),
            keys: self.parts.keys.clone(),
            folder: self.parts.downloads.clone(),
            program: self.parts.program.clone(),
            replacer: self.parts.replacer.clone(),
            shared: self.shared.clone(),
            sender: self.sender.clone(),
        }
    }

    pub(super) fn progressed(&mut self, step: Progress) {
        if let Phase::Downloading { progress, .. } = &mut self.phase {
            *progress = Some(step);
        }
    }

    pub(super) fn installing(&mut self) {
        if let Phase::Downloading { progress, stage, .. } = &mut self.phase {
            *progress = None;
            *stage = Stage::Installing;
        }
    }

    pub(super) fn download_ended(&mut self, ended: Ended) {
        self.shared.download_ended();
        let Phase::Downloading { offer, .. } = std::mem::replace(&mut self.phase, Phase::Idle)
        else {
            return;
        };
        match ended {
            Ended::Ready => self.phase = Phase::Ready { version: offer.release.version },
            Ended::Cancelled => {}
            Ended::Failed(reason) => self.update_failed(&offer, reason),
        }
    }

    fn update_failed(&mut self, offer: &Offer, reason: UpdateFailure) {
        let (version, page) = (offer.release.version.clone(), offer.release.page.clone());
        self.problem = Some(Problem::Update { version, page, reason });
    }
}

impl Job {
    fn run(self, cancel: &AtomicBool) {
        // Without a last word the updater would stay "downloading" for good.
        let ended = catch_unwind(AssertUnwindSafe(|| self.work(cancel))).unwrap_or_else(|_| {
            tracing::error!(target: LOG, "the download's thread panicked");
            Ended::Failed(UpdateFailure::Interrupted)
        });
        self.tell(Message::DownloadEnded(ended));
    }

    fn work(&self, cancel: &AtomicBool) -> Ended {
        let job = DownloadJob {
            http: &self.http,
            offer: &self.offer,
            keys: &self.keys,
            folder: &self.folder,
        };
        let watch = Watch { limits: Limits::default(), cancel };
        let file = match download(job, watch, &mut |step| self.tell(Message::Progress(step))) {
            Ok(file) => file,
            Err(error) => return download_failed(&error),
        };
        self.tell(Message::Installing);
        match install(file, &*self.replacer, cancel) {
            Ok(()) => {
                self.shared.set_ready(Ready {
                    version: self.offer.release.version.clone(),
                    replacer: self.replacer.clone(),
                    program: self.program.clone(),
                });
                Ended::Ready
            }
            Err(error) => self.install_failed(&error),
        }
    }

    fn install_failed(&self, error: &InstallError) -> Ended {
        UpdateFailure::of_install(error, &self.program).map_or(Ended::Cancelled, Ended::Failed)
    }

    fn tell(&self, message: Message) {
        if self.sender.send(message).is_err() {
            tracing::debug!(target: LOG, "the updater stopped before its download ended");
        }
    }
}

fn download_failed(error: &DownloadError) -> Ended {
    UpdateFailure::of_download(error).map_or(Ended::Cancelled, Ended::Failed)
}
