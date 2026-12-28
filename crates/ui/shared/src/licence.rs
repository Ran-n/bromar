/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:45.030820
+ Revised: 	2026/12/28 12:11:18.854760
*/

//! Whether the game may be played, and what the screen asks of whoever checks the licence.
//!
//! Without a licence, or when one no longer holds, everything is locked behind the page that asks
//! for a key.

use crate::Page;
use bevy::prelude::*;
use bromar_licence::{Notice, Outcome};

/// Where the licence stands.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Permit {
    pub status: Outcome,
    /// What came of the last thing the person asked for, when it did not work.
    pub said: Option<Notice>,
    /// Whether the server is being asked for the person.
    pub busy: bool,
    /// The page that says how to get a key.
    pub key_page: String,
}

impl Default for Permit {
    fn default() -> Self {
        let status = Outcome::NeedsActivation;
        Self { status, said: None, busy: false, key_page: String::new() }
    }
}

impl Permit {
    /// Whether the game may be played.
    #[must_use]
    pub fn licensed(&self) -> bool {
        self.status.is_licensed()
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

/// While it is locked only the pages that help to unlock it open.
fn hold(mut permit: ResMut<Permit>, mut lock: ResMut<Lock>, mut page: ResMut<Page>) {
    lock.set_if_neq(Lock(!permit.licensed()));
    if lock.0 && !matches!(*page, Page::Licence | Page::Settings | Page::About) {
        *page = Page::Licence;
    }
    if permit.licensed() && *page == Page::Licence {
        *page = Page::Table;
    }
    // An old answer is not told again when the page opens another time.
    if permit.said.is_some() && !matches!(*page, Page::Licence | Page::Settings) {
        permit.said = None;
    }
}
