/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:04:24.124386
+ Revised: 	2026/12/28 15:04:24.124386
*/

//! Which soldiers fit best against those that stand next door.

use crate::front::Front;
use bromar_rules::{Army, Footing, Kind, pace};
use bromar_world::RegionId;
use std::cmp::Reverse;

/// The kind that brings most strength for this much gold and food. Food says how many soldiers
/// there can be, so with plenty of gold the expensive ones are worth it.
#[must_use]
pub fn fitting_kind(front: &Front, (gold, fed): (u32, u32)) -> Kind {
    let near = next_door(front);
    let foes: Army = near.iter().map(|region| front.world.land(*region).troops).sum();
    let walls = near.iter().filter(|region| front.world.land(**region).castle).count();
    // Each engine takes a defender off the walls, where there are any.
    let walled = u32::try_from(walls * 100 / near.len().max(1)).unwrap_or(0);
    let strength = |kind: Kind| {
        let many = fed.min(gold / kind.price());
        let breaks = if kind == Kind::Engines { walled * pace::STRENGTH[0] / 200 } else { 0 };
        many * (Army::of(kind, 1).strength(foes, Footing::Open) + breaks)
    };
    Kind::ALL.into_iter().max_by_key(|kind| (strength(*kind), Reverse(*kind))).unwrap_or(Kind::Foot)
}

/// Land of possible foes next to one's own.
fn next_door(front: &Front) -> Vec<RegionId> {
    let mine = front.world.held_by(front.me);
    let mut near: Vec<_> = mine.flat_map(|region| front.atlas.around(region)).copied().collect();
    near.sort_unstable();
    near.dedup();
    near.retain(|region| front.foe(*region).is_some());
    near
}
