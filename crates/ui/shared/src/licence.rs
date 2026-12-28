/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:45.030820
+ Revised: 	2026/12/28 18:44:25.594485
*/

//! Whether the game may be played, and what the screen asks of whoever checks the licence.
//!
//! Without a licence or a trial, or when it no longer holds, everything is locked behind the page
//! that asks for a key.

use crate::Page;
use bevy::prelude::*;
use bromar_licence::{Notice, Outcome, notice};
use std::time::Duration;

/// What the person is being told of the trial, besides the time left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrialNews {
    #[default]
    None,
    /// It is being started, so nobody is asked for a key yet.
    Starting,
    /// It is nearly over.
    Ending,
}

/// Where the licence stands.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Permit {
    pub status: Outcome,
    /// What came of the last thing the person asked for, when it did not work.
    pub said: Option<Notice>,
    /// Whether the server is being asked for the person.
    pub busy: bool,
    pub trial_news: TrialNews,
    /// Whether this is a virtual machine, which gets no trial.
    pub virtual_machine: bool,
    /// The page that says how to get a key.
    pub key_page: String,
}

impl Default for Permit {
    fn default() -> Self {
        let status = Outcome::NeedsActivation;
        Self {
            status,
            said: None,
            busy: false,
            trial_news: TrialNews::None,
            virtual_machine: false,
            key_page: String::new(),
        }
    }
}

impl Permit {
    /// Whether the game may be played, with a licence or on trial.
    #[must_use]
    pub fn may_play(&self) -> bool {
        self.status.may_run()
    }

    /// What the licence page has to say, when there is something.
    #[must_use]
    pub fn notice(&self) -> Option<Notice> {
        let stands = notice(&self.status).map(|says| match says {
            Notice::AskForKey if self.virtual_machine => Notice::NoTrialHere,
            says => says,
        });
        self.said.or(stands)
    }

    /// How long the game may still be tried, during a trial.
    #[must_use]
    pub const fn trial(&self) -> Option<Duration> {
        match self.status {
            Outcome::Trial { remaining, .. } => Some(remaining),
            _ => None,
        }
    }
}

/// Whether everything is locked.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lock(pub bool);

/// What the screen asks for. It can hold a key, so it is never printed.
#[derive(Message, Clone, PartialEq, Eq)]
pub enum Unlock {
    Activate(String),
    Check,
}

/// When the lock is decided. Whoever changes the page comes before, and whoever draws it after.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Locking;

pub fn build(app: &mut App) {
    app.init_resource::<Permit>();
    app.init_resource::<Lock>();
    app.add_message::<Unlock>();
    app.add_systems(Update, hold.in_set(Locking));
}

/// While it is locked only the pages that help to unlock it open. During a trial a key can be
/// entered too, so the page for it closes only when the game opens or the licence is there.
fn hold(mut permit: ResMut<Permit>, mut lock: ResMut<Lock>, mut page: ResMut<Page>) {
    let opened = lock.0 && permit.may_play();
    lock.set_if_neq(Lock(!permit.may_play()));
    if lock.0 && !matches!(*page, Page::Licence | Page::Settings | Page::About) {
        *page = Page::Licence;
    }
    if (opened || permit.status.is_licensed()) && *page == Page::Licence {
        *page = Page::Table;
    }
    // An old answer is not told again when the page opens another time.
    if permit.said.is_some() && !matches!(*page, Page::Licence | Page::Settings) {
        permit.said = None;
    }
}
