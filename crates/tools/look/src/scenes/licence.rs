/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:40:52.690778
+ Revised: 	2026/12/28 12:11:18.296282
*/

//! What the licence says in each scene.

use super::Shot;
use bromar_licence::{Notice, Outcome, Timestamp};
use bromar_ui_shared::Permit;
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
}

fn valid(days: u64) -> Outcome {
    let until = Timestamp::now() + Duration::from_secs(days * 24 * 3600);
    Outcome::Licensed { licence_expires_at: None, offline_until: until, test: false }
}

pub fn permit(scene: Shot) -> Permit {
    let said = match scene {
        Shot::Licence(said) => said,
        _ => return Permit { status: valid(30), ..Permit::default() },
    };
    let none = Outcome::NeedsActivation;
    let (status, said, busy) = match said {
        Said::NoKey | Said::Outdated => (none, None, false),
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
    };
    Permit { status, said, busy, ..Permit::default() }
}
