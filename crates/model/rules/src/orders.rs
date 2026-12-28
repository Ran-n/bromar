/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.612479
+ Revised: 	2026/12/28 15:01:51.435585
*/

//! What a player wants to happen this turn.

use crate::game::{Game, PlayerId, Stores};
use crate::pace;
use crate::pact::PactKind;
use crate::realm::{Lean, Swap, Works};
use crate::tactic::{Stance, Tactic};
use bromar_world::{Atlas, RegionId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Soldiers on their way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct March {
    pub from: RegionId,
    pub to: RegionId,
    pub troops: u32,
    /// How they attack, if anybody chose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tactic: Option<Tactic>,
}

impl March {
    /// A march without a tactic of its own.
    #[must_use]
    pub const fn new((from, to): (RegionId, RegionId), troops: u32) -> Self {
        Self { from, to, troops, tactic: None }
    }
}

/// The secret orders of one player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Orders {
    pub marches: Vec<March>,
    pub recruits: BTreeMap<RegionId, u32>,
    pub castles: BTreeSet<RegionId>,
    /// Farms and mines to build.
    #[serde(default)]
    pub works: BTreeMap<RegionId, Works>,
    /// What people work at from now on, in the whole realm.
    #[serde(default)]
    pub lean: Option<Lean>,
    /// Regions that work at something else from now on, or again at what the realm does.
    #[serde(default)]
    pub focus: BTreeMap<RegionId, Option<Lean>>,
    /// The visit to the market, before anything is paid.
    #[serde(default)]
    pub swap: Option<Swap>,
    /// How regions are defended this turn. The others just stand their ground.
    #[serde(default)]
    pub stances: BTreeMap<RegionId, Stance>,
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
        let count = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
        self.recruits.values().sum::<u32>() * pace::RECRUIT
            + count(self.castles.len()) * pace::CASTLE
            + count(self.works.len()) * pace::WORKS
    }

    /// The stores after the market.
    #[must_use]
    pub fn market(&self, stores: Stores) -> Stores {
        self.swap.map_or(stores, |swap| swap.applied(stores))
    }

    /// What the orders leave of the stores.
    #[must_use]
    pub fn left(&self, stores: Stores) -> Stores {
        let after = self.market(stores);
        Stores { gold: after.gold.saturating_sub(self.cost()), ..after }
    }

    /// The part of the orders that the rules allow, with marches along the same way joined.
    #[must_use]
    pub fn allowed(&self, game: &Game, atlas: &Atlas, player: PlayerId) -> Self {
        let mine = |region: RegionId| game.land(region).owner == Some(player);
        let stores = game.stores[player.index()];
        let focus = self.focus.iter().filter(|(region, _)| mine(**region));
        let mut allowed = Self {
            marches: self.allowed_marches(game, atlas, player),
            lean: self.lean,
            stances: self
                .stances
                .iter()
                .filter(|(r, _)| mine(**r))
                .map(|(r, s)| (*r, *s))
                .collect(),
            focus: focus.map(|(region, lean)| (*region, *lean)).collect(),
            swap: self.swap.map(|swap| swap.within(stores)).filter(|swap| swap.amount > 0),
            ..Self::default()
        };
        let mut gold = allowed.market(stores).gold;
        let mut pay = |price: u32| {
            let paid = gold >= price;
            gold -= if paid { price } else { 0 };
            paid
        };
        for region in self.castles.iter().copied().filter(|region| mine(*region)) {
            if !game.land(region).castle && pay(pace::CASTLE) {
                allowed.castles.insert(region);
            }
        }
        for (region, works) in self.works.iter().filter(|(region, _)| mine(**region)) {
            if game.land(*region).works.is_none() && pay(pace::WORKS) {
                allowed.works.insert(*region, *works);
            }
        }
        for (region, wanted) in self.recruits.iter().filter(|(region, _)| mine(**region)) {
            let most = (*wanted).min(game.muster(*region));
            let troops = (0..most).take_while(|_| pay(pace::RECRUIT)).count();
            if troops > 0 {
                allowed.recruits.insert(*region, u32::try_from(troops).unwrap_or(most));
            }
        }
        allowed
    }

    fn allowed_marches(&self, game: &Game, atlas: &Atlas, player: PlayerId) -> Vec<March> {
        let mut ways: BTreeMap<(RegionId, RegionId), (u32, Option<Tactic>)> = BTreeMap::new();
        let mine = |region: RegionId| game.land(region).owner == Some(player);
        for march in self.marches.iter().filter(|march| mine(march.from)) {
            if game.reach(atlas, player, march.from).contains(&march.to) {
                let (troops, tactic) = ways.entry((march.from, march.to)).or_default();
                *troops = troops.saturating_add(march.troops);
                *tactic = (*tactic).max(march.tactic);
            }
        }
        let mut home: Vec<u32> = game.lands.iter().map(|land| land.troops).collect();
        let mut marches = Vec::new();
        for ((from, to), (wanted, tactic)) in ways {
            let troops = wanted.min(home[from.index()]);
            home[from.index()] -= troops;
            if troops > 0 {
                marches.push(March { from, to, troops, tactic });
            }
        }
        marches
    }
}

impl Game {
    /// Most recruits that a region can raise in one turn.
    #[must_use]
    pub fn muster(&self, region: RegionId) -> u32 {
        pace::MUSTER[usize::from(self.land(region).castle)]
    }

    /// Where a player's soldiers can go from a region in one turn: anywhere in the connected land
    /// of the player, next door, or across one region of a player that lets them through.
    #[must_use]
    pub fn reach(&self, atlas: &Atlas, player: PlayerId, from: RegionId) -> Vec<RegionId> {
        let mut reach = atlas.around(from).to_vec();
        for next in atlas.around(from).iter().filter(|next| self.lets_through(player, **next)) {
            reach.extend(atlas.around(*next));
        }
        if self.land(from).owner == Some(player) {
            reach.extend(self.connected(atlas, from));
        }
        reach.retain(|region| *region != from);
        reach.sort_unstable();
        reach.dedup();
        reach
    }

    fn lets_through(&self, player: PlayerId, region: RegionId) -> bool {
        self.land(region).owner.is_some_and(|host| self.have(PactKind::Passage, player, host))
    }

    /// The land around a region that one can walk without leaving its owner's, with the region.
    #[must_use]
    pub fn connected(&self, atlas: &Atlas, from: RegionId) -> Vec<RegionId> {
        let before = self.walk(atlas, from);
        self.world.regions().filter(|region| before[region.index()].is_some()).collect()
    }

    /// From where one comes to every region on the shortest walk within the land of one owner.
    fn walk(&self, atlas: &Atlas, from: RegionId) -> Vec<Option<RegionId>> {
        let owner = self.land(from).owner;
        let mut before = vec![None; self.lands.len()];
        before[from.index()] = Some(from);
        let mut line = VecDeque::from([from]);
        while let Some(here) = line.pop_front() {
            let fresh =
                |next: &RegionId| before[next.index()].is_none() && self.land(*next).owner == owner;
            let next: Vec<_> = atlas.around(here).iter().copied().filter(fresh).collect();
            next.iter().for_each(|next| before[next.index()] = Some(here));
            line.extend(next);
        }
        before
    }

    /// The regions that a march goes through, with both ends.
    #[must_use]
    pub fn route(&self, atlas: &Atlas, (player, march): (PlayerId, &March)) -> Vec<RegionId> {
        let March { from, to, .. } = *march;
        if atlas.touch(from, to) {
            return vec![from, to];
        }
        let before = self.walk(atlas, from);
        let mut route = vec![to];
        while let Some(back) = before[route[route.len() - 1].index()].filter(|_| route.len() < 255)
        {
            if back == route[route.len() - 1] {
                route.reverse();
                return route;
            }
            route.push(back);
        }
        let host = atlas.around(from).iter().copied();
        let mut host =
            host.filter(|next| self.lets_through(player, *next) && atlas.touch(*next, to));
        host.next().map_or_else(|| vec![from, to], |host| vec![from, host, to])
    }
}
