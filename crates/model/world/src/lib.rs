/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.044358
+ Revised: 	2026/12/28 02:02:26.505823
*/

//! The regions of the world: what each one gives, where it lies and what lies next to it.
//!
//! It knows nothing of players or turns; those are in `bromar-rules`.

mod atlas;
mod few;
mod many;
mod more;
mod regions;

pub use atlas::{Atlas, SEA};
pub use regions::{Region, RegionId, Terrain, World};
