/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.090826
+ Revised: 	2026/12/28 02:02:25.212851
*/

//! The players that the computer plays, and the table where a game is played with them.
//!
//! A rival decides from its own [`Sight`](bromar_rules::Sight), so the fog hides from it exactly
//! what it hides from a person.

mod diplomacy;
mod plan;
mod skill;
mod table;
mod temper;

pub use diplomacy::{Refusal, answer, propose};
pub use plan::plan;
pub use skill::Skill;
pub use table::{Report, Setup, Table};
pub use temper::Temper;
