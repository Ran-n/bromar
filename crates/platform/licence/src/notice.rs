/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.601932
+ Revised: 	2026/12/28 18:44:22.036540
*/

//! What an answer of the licence client means for the person.

use clavren_client::{Outcome, Temporary};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::time::Duration;

/// What the licence screen says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    AskForKey,
    InvalidKey,
    InUseElsewhere,
    Revoked,
    /// The licence ended, on this day when known.
    Ended(Option<Day>),
    /// The product was withdrawn.
    Withdrawn,
    /// Too long without internet, or the clock was set back.
    NeedsInternet,
    Wait {
        minutes: u64,
    },
    /// Activating needs the server.
    Unreachable,
    /// A check that got no answer.
    NotConfirmed,
    NotSaved,
    /// The trial has to be started online.
    TrialNotStarted,
    TrialEnded,
    /// A virtual machine gets no trial.
    NoTrialHere,
}

impl Notice {
    /// Whether nothing went wrong: the person only has something to do.
    #[must_use]
    pub const fn is_calm(self) -> bool {
        matches!(
            self,
            Self::AskForKey
                | Self::NeedsInternet
                | Self::TrialNotStarted
                | Self::TrialEnded
                | Self::NoTrialHere
        )
    }
}

/// A day of this computer's calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub year: i16,
    /// From 1.
    pub month: i8,
    pub day: i8,
}

impl From<Timestamp> for Day {
    fn from(at: Timestamp) -> Self {
        let on = at.to_zoned_datetime(TimeZone::system());
        Self { year: on.year(), month: on.month(), day: on.day() }
    }
}

/// What to say about an answer, or `None` when the game may run.
#[must_use]
pub fn notice(outcome: &Outcome) -> Option<Notice> {
    Some(match outcome {
        Outcome::Licensed { .. } | Outcome::Trial { .. } => return None,
        // The game neither takes applications nor sells keys, so the last four never come.
        Outcome::NeedsActivation
        | Outcome::ApplicationPending
        | Outcome::ApplicationRejected { .. }
        | Outcome::PurchasePending
        | Outcome::PurchaseEnded => Notice::AskForKey,
        Outcome::TrialNotStarted => Notice::TrialNotStarted,
        Outcome::TrialEnded => Notice::TrialEnded,
        Outcome::InvalidKey => Notice::InvalidKey,
        Outcome::AlreadyActivatedElsewhere => Notice::InUseElsewhere,
        Outcome::Revoked => Notice::Revoked,
        Outcome::Expired { at } => Notice::Ended(at.map(Day::from)),
        Outcome::ProductUnavailable => Notice::Withdrawn,
        Outcome::NeedsCheck => Notice::NeedsInternet,
        Outcome::RateLimited { retry_after } => Notice::Wait { minutes: minutes(*retry_after) },
        Outcome::Unreachable => Notice::Unreachable,
    })
}

/// What to say when a check decided nothing. Without a licence there was none to confirm.
#[must_use]
pub fn failed(why: &Temporary, status: &Outcome) -> Notice {
    match why {
        Temporary::RateLimited(wait) => Notice::Wait { minutes: minutes(*wait) },
        Temporary::Storage(_) => Notice::NotSaved,
        Temporary::Unreachable(_) | Temporary::Server(_) => match status {
            Outcome::TrialNotStarted => Notice::Unreachable,
            _ => Notice::NotConfirmed,
        },
    }
}

/// Whether a check may open the game: this computer has an activation that the server can confirm,
/// or may have extended, or it can still start its trial.
#[must_use]
pub const fn can_check(status: &Outcome) -> bool {
    matches!(
        status,
        Outcome::NeedsCheck
            | Outcome::Expired { .. }
            | Outcome::ProductUnavailable
            | Outcome::TrialNotStarted
    )
}

/// Rounded up: "in 0 min" would be wrong.
fn minutes(wait: Duration) -> u64 {
    wait.as_secs().div_ceil(60).max(1)
}
