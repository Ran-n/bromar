/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:40:52.690778
+ Revised: 	2026/12/28 18:44:24.200722
*/

//! What the licence says in each scene.

use super::Shot;
use bromar_licence::{Notice, Outcome, Timestamp};
use bromar_ui_shared::Permit;
use bromar_ui_shared::licence::TrialNews;
use std::time::Duration;

/// What the licence page has to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    NoKey,
    Asking,
    Wrong,
    Elsewhere,
    Cancelled,
    Ended,
    Withdrawn,
    Offline,
    Hasty,
    Unreachable,
    Unconfirmed,
    FullDisk,
    /// Locked, with a newer version to update to.
    Outdated,
    /// Still valid, and shown in the settings: it needs the internet within days.
    Soon,
    Starting,
    NotStarted,
    TrialOver,
    VirtualMachine,
    /// On trial: the first screen, the page for a key and the settings.
    Trying,
    TryingKey,
    TryingSettings,
    /// In a game, with the last minutes of the trial.
    Ending,
}

fn valid(days: u64) -> Outcome {
    let until = Timestamp::now() + Duration::from_secs(days * 24 * 3600);
    Outcome::Licensed { licence_expires_at: None, offline_until: until, test: false }
}

fn trial(minutes: u64) -> Outcome {
    let remaining = Duration::from_secs(minutes * 60);
    Outcome::Trial { remaining, limit: Duration::from_secs(2 * 3600) }
}

pub fn permit(scene: Shot) -> Permit {
    let scene = match scene {
        Shot::Licence(scene) => scene,
        _ => return Permit { status: valid(30), ..Permit::default() },
    };
    let none = Outcome::NeedsActivation;
    let (status, said, busy) = match scene {
        Said::NoKey | Said::Outdated | Said::VirtualMachine => (none, None, false),
        Said::Asking => (none, None, true),
        Said::Wrong => (none, Some(Notice::InvalidKey), false),
        Said::Elsewhere => (none, Some(Notice::InUseElsewhere), false),
        Said::Cancelled => (Outcome::Revoked, None, false),
        Said::Ended => (Outcome::Expired { at: Some(Timestamp::now()) }, None, false),
        Said::Withdrawn => (Outcome::ProductUnavailable, None, false),
        Said::Offline => (Outcome::NeedsCheck, None, false),
        Said::Hasty => (none, Some(Notice::Wait { minutes: 5 }), false),
        Said::Unreachable => (none, Some(Notice::Unreachable), false),
        Said::Unconfirmed => (Outcome::NeedsCheck, Some(Notice::NotConfirmed), false),
        Said::FullDisk => (none, Some(Notice::NotSaved), false),
        Said::Soon => (valid(3), None, false),
        Said::Starting | Said::NotStarted => (Outcome::TrialNotStarted, None, false),
        Said::TrialOver => (Outcome::TrialEnded, None, false),
        Said::Trying | Said::TryingKey | Said::TryingSettings => (trial(80), None, false),
        Said::Ending => (trial(5), None, false),
    };
    Permit {
        status,
        said,
        busy,
        trial_news: match scene {
            Said::Starting => TrialNews::Starting,
            Said::Ending => TrialNews::Ending,
            _ => TrialNews::None,
        },
        virtual_machine: scene == Said::VirtualMachine,
        ..Permit::default()
    }
}
