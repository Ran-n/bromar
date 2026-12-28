/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:27.742541
+ Revised: 	2026/12/28 00:50:04.469480
*/

//! What goes wrong with files, told in kinds that a person can act on. The system's own words stay
//! beside the kind for the log; they are never shown.

use std::io;

use thiserror::Error;

/// Why the disk refused, as far as it helps to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskReason {
    /// There is no room left.
    Full,
    /// This person may not write there.
    Denied,
    /// Anything else; the log says what.
    Other,
}

impl DiskReason {
    pub(crate) fn of(error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::Full,
            io::ErrorKind::PermissionDenied => Self::Denied,
            _ => Self::Other,
        }
    }
}

/// A file that couldn't be written, copied or moved.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{detail}")]
pub struct FileTrouble {
    pub reason: DiskReason,
    /// In English, for the log.
    pub detail: String,
}

impl FileTrouble {
    pub(crate) fn other(detail: &str) -> Self {
        Self { reason: DiskReason::Other, detail: detail.to_owned() }
    }
}

impl From<io::Error> for FileTrouble {
    fn from(error: io::Error) -> Self {
        Self { reason: DiskReason::of(&error), detail: error.to_string() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_and_a_refusal_are_told_apart() {
        for (kind, reason) in [
            (io::ErrorKind::StorageFull, DiskReason::Full),
            (io::ErrorKind::PermissionDenied, DiskReason::Denied),
            (io::ErrorKind::NotFound, DiskReason::Other),
        ] {
            assert_eq!(FileTrouble::from(io::Error::from(kind)).reason, reason);
        }
    }
}
