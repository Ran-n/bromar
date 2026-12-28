/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:09:16.629143
+ Revised: 	2026/12/28 14:09:16.629143
*/

//! Which way of fighting answers what another player did last. It is what a careful person would
//! choose who expects others to do the same again.

use crate::front::Front;
use bromar_rules::{Game, PlayerId, Stance, Tactic};
use bromar_world::RegionId;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// The attack that beats the last defence of a player. Nobody knows better than a flank before
/// that: most people first think of a shield wall.
#[must_use]
pub fn tactic_against(world: &Game, foe: PlayerId) -> Tactic {
    world.habit(foe).defence.map_or(Tactic::Flank, Stance::beaten_by)
}

/// The defence that beats the last attack of a player.
#[must_use]
pub fn stance_against(world: &Game, foe: PlayerId) -> Stance {
    world.habit(foe).attack.map_or(Stance::Wall, Tactic::beaten_by)
}

/// The player next door that most is to be feared from.
#[must_use]
pub fn feared(front: &Front, region: RegionId) -> Option<PlayerId> {
    let around = front.atlas.around(region).iter();
    let foes =
        around.filter_map(|next| Some((front.world.land(*next).troops.worth(), front.foe(*next)?)));
    foes.max_by_key(|(troops, foe)| (*troops, Reverse(*foe))).map(|(_, foe)| foe)
}

/// How to defend every region next to a foe. `choose` answers one foe.
#[must_use]
pub fn stances(front: &Front, choose: impl Fn(PlayerId) -> Stance) -> BTreeMap<RegionId, Stance> {
    let mine = front.world.held_by(front.me);
    mine.filter_map(|region| Some((region, choose(feared(front, region)?)))).collect()
}
