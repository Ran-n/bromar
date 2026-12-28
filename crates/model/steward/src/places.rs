/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:01.932895
+ Revised: 	2026/12/28 15:01:53.135783
*/

//! Which region something is for.

use crate::front::Front;
use bromar_rules::{Army, March};
use bromar_world::RegionId;
use std::cmp::Reverse;

/// Where new soldiers are raised, the best place first: as near to the flag as one can walk, or
/// where most are lacking.
#[must_use]
pub fn muster_places(front: &Front, flag: Option<RegionId>) -> Vec<RegionId> {
    let flag = flag.filter(|flag| front.owns(*flag));
    let near = flag.map(|flag| front.world.connected(front.atlas, flag)).unwrap_or_default();
    let steps = flag.map(|flag| front.atlas.steps_from(&[flag])).unwrap_or_default();
    let mut places: Vec<_> = front.world.held_by(front.me).collect();
    places.sort_by_key(|region| {
        let land = front.world.land(*region);
        let away = if near.contains(region) { steps[region.index()] } else { u32::MAX };
        let lacks = Reverse(front.lacks(*region, land.troops.worth()));
        (away, Reverse(front.is_border(*region)), lacks, Reverse(land.castle), *region)
    });
    places
}

/// The marches that bring idle soldiers from the inner land to the flag, or to the border they can
/// walk to that lacks most. `idle` holds the soldiers without orders of every region.
#[must_use]
pub fn forward(front: &Front, idle: &[Army], flag: Option<RegionId>) -> Vec<March> {
    let mut there: Vec<u32> = front.world.lands.iter().map(|land| land.troops.worth()).collect();
    let mut marches = Vec::new();
    for from in front.world.held_by(front.me) {
        let troops = idle[from.index()];
        if troops.is_empty() || flag == Some(from) || front.is_border(from) {
            continue;
        }
        let near = front.world.connected(front.atlas, from);
        let steps = front.atlas.steps_from(&[from]);
        let lacking = |region: &RegionId| {
            let lacks = Reverse(front.lacks(*region, there[region.index()]));
            (lacks, steps[region.index()], *region)
        };
        let border = near.iter().copied().filter(|region| front.is_border(*region));
        let to = flag.filter(|flag| near.contains(flag)).or_else(|| border.min_by_key(lacking));
        if let Some(to) = to {
            there[to.index()] += troops.worth();
            marches.push(March::new((from, to), troops));
        }
    }
    marches
}

/// Where a farm or a mine is safest: a region without one, as far from any border as there is.
#[must_use]
pub fn works_place(front: &Front) -> Option<RegionId> {
    let border: Vec<_> =
        front.world.held_by(front.me).filter(|region| front.is_border(*region)).collect();
    let steps = front.atlas.steps_from(&border);
    let mine = front.world.held_by(front.me);
    let open = mine.filter(|region| front.world.land(*region).works.is_none());
    open.min_by_key(|region| (Reverse(steps[region.index()]), front.threat(*region), *region))
}
