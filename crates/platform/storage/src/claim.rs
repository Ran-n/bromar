/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:54:34.510689
+ Revised: 	2026/12/28 01:54:34.510689
*/

//! Only one copy of the game uses a folder at a time, because two would write over each other's
//! games. A second copy calls the first one to the front and goes away.

use crate::Storage;
use std::fs::{self, File, TryLockError};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long to wait before looking again.
const STEP: Duration = Duration::from_millis(60);

/// The folder is this copy's until this is dropped or the program ends, however that happens.
#[derive(Debug)]
pub struct Claim {
    call: PathBuf,
    /// `None` where files cannot be locked: the game then runs without this protection.
    _lock: Option<File>,
}

impl Claim {
    /// Whether another copy asked for this one since the last time.
    #[must_use]
    pub fn called(&self) -> bool {
        fs::remove_file(&self.call).is_ok()
    }
}

impl Storage {
    /// Takes the folder. When another copy has it, calls that one and waits for it to answer or to
    /// close, which it may be doing to start an update. `None` when it stays.
    #[must_use]
    pub fn claim(&self, patience: Duration) -> Option<Claim> {
        let call = self.folder().join("bromar.call");
        let open = || {
            fs::create_dir_all(self.folder())?;
            File::options()
                .write(true)
                .create(true)
                .truncate(false)
                .open(self.folder().join("bromar.lock"))
        };
        let Ok(lock) = open() else { return Some(Claim { call, _lock: None }) };
        let since = Instant::now();
        let mut asked = false;
        loop {
            match lock.try_lock() {
                Ok(()) => {
                    // A call that nobody answered is for nobody now.
                    let _ = fs::remove_file(&call);
                    return Some(Claim { call, _lock: Some(lock) });
                }
                Err(TryLockError::Error(_)) => return Some(Claim { call, _lock: None }),
                Err(TryLockError::WouldBlock) => {}
            }
            let answered = asked && !call.exists();
            if answered || since.elapsed() > patience {
                return None;
            }
            asked = asked || fs::write(&call, "").is_ok();
            std::thread::sleep(STEP);
        }
    }
}
