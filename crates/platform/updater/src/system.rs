/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:24.542505
+ Revised: 	2026/12/28 00:50:03.913373
*/

//! What the updater needs from Windows: replacing the running program, starting another on its own
//! or as an administrator, the installed-app record, and the marks that the game and its installer
//! hold while they run. Knows nothing of releases or signatures.

mod elevate;
mod fresh;
mod launch;
mod leftovers;
mod probe;
mod record;
mod replace;
mod running_mark;
mod setup_mark;
mod shell_owner;
mod swap;

pub use elevate::{ERROR_CANCELLED, ERROR_REFUSED_BY_POLICY, run_elevated};
pub use fresh::{copy_fresh, write_fresh};
pub use launch::{launch_detached, launch_detached_unpacking_in};
pub use leftovers::remove_leftovers;
pub use probe::probe_beside;
pub use record::{RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::hold_running_mark;
pub use setup_mark::setup_still_running;
pub use shell_owner::runs_as_shell_owner;
pub use swap::{StdOps, SwapOps, sibling, swap_in};
