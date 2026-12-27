/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.044358
+ Revised: 	2026/12/27 21:30:49.044358
*/

//! The regions of the world: what each one gives, where it lies and what lies next to it.
//!
//! It knows nothing of players or turns; those are in `bromar-rules`.

mod atlas;
mod regions;

pub use atlas::{Atlas, SEA};
pub use regions::{REGIONS, Region, RegionId, SEA_LANES, Terrain};
