/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:01.889658
+ Revised: 	2026/12/28 15:01:53.011937
*/

//! The steward: fills in the orders that follow from a plan, so that nobody has to go from region
//! to region every turn.
//!
//! It works from what the player sees and uses nothing but the orders that anybody can give. Who
//! has no plan is served too: the rivals use its parts from `bromar-rivals`.

mod front;
mod kinds;
mod places;
mod plan;
mod purse;
mod reading;

pub use front::Front;
pub use kinds::fitting_kind;
pub use places::{forward, muster_places, works_place};
pub use plan::{Plan, Purpose, Shares, Work, arrange, close, fitting_lean, most_fed};
pub use purse::Purse;
pub use reading::{feared, stance_against, stances, tactic_against};
