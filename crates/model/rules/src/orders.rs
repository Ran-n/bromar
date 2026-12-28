/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.612479
+ Revised: 	2026/12/28 02:02:25.799144
*/

//! What a player wants to happen this turn.

use crate::game::{Game, PlayerId};
use crate::pace;
use crate::pact::PactKind;
use bromar_world::{Atlas, RegionId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Soldiers on their way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct March {
    pub from: RegionId,
    pub to: RegionId,
    pub troops: u32,
}

/// The secret orders of one player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Orders {
    pub marches: Vec<March>,
    pub recruits: BTreeMap<RegionId, u32>,
    pub castles: BTreeSet<RegionId>,
}

impl Orders {
    /// Soldiers that leave a region.
    #[must_use]
    pub fn leaving(&self, from: RegionId) -> u32 {
        self.marches.iter().filter(|march| march.from == from).map(|march| march.troops).sum()
    }

    /// Gold that all of it costs.
    #[must_use]
    pub fn cost(&self) -> u32 {
        let castles = u32::try_from(self.castles.len()).unwrap_or(u32::MAX);
        self.recruits.values().sum::<u32>() * pace::RECRUIT + castles * pace::CASTLE
    }

    /// The part of the orders that the rules allow, with marches along the same way joined.
    #[must_use]
    pub fn allowed(&self, game: &Game, atlas: &Atlas, player: PlayerId) -> Self {
        let mine = |region: RegionId| game.land(region).owner == Some(player);
        let mut allowed = Self::default();
        let mut ways: BTreeMap<(RegionId, RegionId), u32> = BTreeMap::new();
        for march in self.marches.iter().filter(|march| mine(march.from)) {
            if game.reach(atlas, player, march.from).contains(&march.to) {
                *ways.entry((march.from, march.to)).or_default() += march.troops;
            }
        }
        let mut home: Vec<u32> = game.lands.iter().map(|land| land.troops).collect();
        for ((from, to), wanted) in ways {
            let troops = wanted.min(home[from.index()]);
            home[from.index()] -= troops;
            if troops > 0 {
                allowed.marches.push(March { from, to, troops });
            }
        }
        let mut gold = game.stores[player.index()].gold;
        for region in self.castles.iter().copied().filter(|region| mine(*region)) {
            if !game.land(region).castle && gold >= pace::CASTLE {
                gold -= pace::CASTLE;
                allowed.castles.insert(region);
            }
        }
        for (region, wanted) in self.recruits.iter().filter(|(region, _)| mine(**region)) {
            let troops = (*wanted).min(game.muster(*region)).min(gold / pace::RECRUIT);
            gold -= troops * pace::RECRUIT;
            if troops > 0 {
                allowed.recruits.insert(*region, troops);
            }
        }
        allowed
    }
}

impl Game {
    /// Most recruits that a region can raise in one turn.
    #[must_use]
    pub fn muster(&self, region: RegionId) -> u32 {
        pace::MUSTER[usize::from(self.land(region).castle)]
    }

    /// Where a player's soldiers can march from a region: next door, or across one region of a
    /// player that lets them through.
    #[must_use]
    pub fn reach(&self, atlas: &Atlas, player: PlayerId, from: RegionId) -> Vec<RegionId> {
        let mut reach = atlas.around(from).to_vec();
        for next in atlas.around(from) {
            let open = self
                .land(*next)
                .owner
                .is_some_and(|host| self.have(PactKind::Passage, player, host));
            if open {
                reach.extend(atlas.around(*next).iter().filter(|beyond| **beyond != from));
            }
        }
        reach.sort_unstable();
        reach.dedup();
        reach
    }
}
