/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:39.156106
+ Revised: 	2026/12/29 12:02:10.842495
*/

//! Writes files on a thread of its own, so that the game never waits for the disk.

use crate::{GameId, Settings, Storage};
use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

#[derive(Clone)]
enum Job {
    Remember(Box<Settings>),
    Keep(GameId, String),
    Forget(GameId),
}

impl Job {
    /// The game it is about, or none for the settings.
    const fn about(&self) -> Option<GameId> {
        match self {
            Self::Remember(_) => None,
            Self::Keep(id, _) | Self::Forget(id) => Some(*id),
        }
    }
}

/// What the disk refused last about each game and the settings, with its number.
type Refused = Arc<Mutex<HashMap<Option<GameId>, (u64, Job)>>>;

/// Takes what is to be written and writes it in order. Dropping it waits for the last file.
///
/// It holds on to what the disk refuses, until [`Keeper::try_again`] or something newer about the
/// same file goes through.
pub struct Keeper {
    jobs: Option<Sender<(u64, Job)>>,
    count: AtomicU64,
    refused: Refused,
    failures: Mutex<Receiver<io::Error>>,
    hand: Option<JoinHandle<()>>,
}

impl Keeper {
    /// # Errors
    /// When the system gives no thread.
    pub fn new(storage: Storage) -> io::Result<Self> {
        let (jobs, work) = channel();
        let (complain, failures) = channel();
        let refused = Refused::default();
        let mut hand = Hand { storage, refused: Arc::clone(&refused), newest: HashMap::new() };
        let work = move || {
            for error in work.into_iter().filter_map(|(number, job)| hand.take(number, job).err()) {
                // Nobody listens any more once the game closes.
                let _ = complain.send(error);
            }
        };
        let hand = std::thread::Builder::new().name("bromar-keeper".to_owned()).spawn(work)?;
        let (count, failures) = (AtomicU64::new(0), Mutex::new(failures));
        Ok(Self { jobs: Some(jobs), count, refused, failures, hand: Some(hand) })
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

    /// Does again what the disk refused, unless something newer about the same file was done.
    pub fn try_again(&self) {
        let refused = std::mem::take(&mut *held(&self.refused));
        for job in refused.into_values() {
            self.queue(job);
        }
    }

    /// A game that is not on the disk as it should be, because the disk refused it.
    pub fn refused(&self, id: GameId) -> Option<String> {
        match held(&self.refused).get(&Some(id)) {
            Some((_, Job::Keep(_, text))) => Some(text.clone()),
            _ => None,
        }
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
        self.queue((self.count.fetch_add(1, Ordering::Relaxed), job));
    }

    fn queue(&self, job: (u64, Job)) {
        if let Some(jobs) = &self.jobs {
            // The thread only ends when this sender is gone.
            let _ = jobs.send(job);
        }
    }
}

/// What the thread works with.
struct Hand {
    storage: Storage,
    refused: Refused,
    /// The number of the newest job seen about each file.
    newest: HashMap<Option<GameId>, u64>,
}

impl Hand {
    fn take(&mut self, number: u64, job: Job) -> io::Result<()> {
        let about = job.about();
        let newest = self.newest.entry(about).or_default();
        // An old text that is tried again must not replace a newer one.
        if number < *newest {
            return Ok(());
        }
        *newest = number;
        let done = match &job {
            Job::Remember(settings) => self.storage.remember(settings),
            Job::Keep(id, text) => self.storage.keep(*id, text),
            Job::Forget(id) => self.storage.forget(*id),
        };
        let mut refused = held(&self.refused);
        match &done {
            Ok(()) => refused.remove(&about),
            Err(_) => refused.insert(about, (number, job)),
        };
        drop(refused);
        done
    }
}

fn held(refused: &Refused) -> std::sync::MutexGuard<'_, HashMap<Option<GameId>, (u64, Job)>> {
    refused.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.wait();
    }
}
