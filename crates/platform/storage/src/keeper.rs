/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:39.156106
+ Revised: 	2026/12/28 00:59:39.156106
*/

//! Writes files on a thread of its own, so that the game never waits for the disk.

use crate::{GameId, Settings, Storage};
use std::io;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

enum Job {
    Remember(Box<Settings>),
    Keep(GameId, String),
    Forget(GameId),
}

/// Takes what is to be written and writes it in order. Dropping it waits for the last file.
pub struct Keeper {
    jobs: Option<Sender<Job>>,
    failures: Mutex<Receiver<io::Error>>,
    hand: Option<JoinHandle<()>>,
}

impl Keeper {
    /// # Errors
    /// When the system gives no thread.
    pub fn new(storage: Storage) -> io::Result<Self> {
        let (jobs, work) = channel::<Job>();
        let (complain, failures) = channel();
        let work = move || {
            for error in work.into_iter().filter_map(|job| done(&storage, job).err()) {
                // Nobody listens any more once the game closes.
                let _ = complain.send(error);
            }
        };
        let hand = std::thread::Builder::new().name("bromar-keeper".to_owned()).spawn(work)?;
        Ok(Self { jobs: Some(jobs), failures: Mutex::new(failures), hand: Some(hand) })
    }

    pub fn remember(&self, settings: &Settings) {
        self.send(Job::Remember(Box::new(settings.clone())));
    }

    pub fn keep(&self, id: GameId, text: String) {
        self.send(Job::Keep(id, text));
    }

    pub fn forget(&self, id: GameId) {
        self.send(Job::Forget(id));
    }

    /// The next thing that could not be written.
    pub fn failure(&self) -> Option<io::Error> {
        self.failures.lock().ok()?.try_recv().ok()
    }

    /// Waits until everything is written, and gives what could not be.
    #[must_use]
    pub fn finish(mut self) -> Vec<io::Error> {
        self.wait();
        std::iter::from_fn(|| self.failure()).collect()
    }

    fn wait(&mut self) {
        drop(self.jobs.take());
        if let Some(hand) = self.hand.take() {
            let _ = hand.join();
        }
    }

    fn send(&self, job: Job) {
        if let Some(jobs) = &self.jobs {
            // The thread only ends when this sender is gone.
            let _ = jobs.send(job);
        }
    }
}

fn done(storage: &Storage, job: Job) -> io::Result<()> {
    match job {
        Job::Remember(settings) => storage.remember(&settings),
        Job::Keep(id, text) => storage.keep(id, &text),
        Job::Forget(id) => storage.forget(id),
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.wait();
    }
}
