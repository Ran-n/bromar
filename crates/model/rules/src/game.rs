/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.545882
+ Revised: 	2026/12/28 15:01:50.591092
*/

//! Everything that is true at the start of a turn.

use crate::pace;
use crate::pact::{Pact, PactKind};
use crate::realm::{Lean, Works};
use crate::tactic::Habit;
use bromar_world::{Atlas, RegionId, Terrain, World};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// Number of a player, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

impl PlayerId {
    /// Its place in lists that hold one entry for each player.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Who holds a region, and with what.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Land {
    pub owner: Option<PlayerId>,
    pub troops: u32,
    pub castle: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works: Option<Works>,
    /// What its people work at, if not what the whole realm does. Only the owner knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<Lean>,
}

/// What a player has put by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stores {
    pub food: u32,
    pub gold: u32,
}

/// The whole truth, which no player sees. What one sees is a [`crate::Sight`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub world: World,
    pub turn: u32,
    /// One for each region.
    pub lands: Vec<Land>,
    /// One for each player.
    pub stores: Vec<Stores>,
    /// What the people of each player work at.
    #[serde(default)]
    pub leans: Vec<Lean>,
    /// How each player fought last.
    #[serde(default)]
    pub habits: Vec<Habit>,
    pub pacts: Vec<Pact>,
    /// How many treaties each player has broken.
    pub betrayals: Vec<u32>,
    /// Who has won, once somebody has.
    pub winners: Vec<PlayerId>,
}

impl Game {
    /// A new world. The first player starts at `home`, and the others far from everybody, at
    /// places that depend on the seed.
    #[must_use]
    pub fn new(atlas: &Atlas, home: RegionId, (rivals, seed): (u8, u64)) -> Self {
        let homes = homes(atlas, home, (rivals, seed));
        let mut lands: Vec<Land> = atlas
            .world
            .list()
            .iter()
            .map(|region| {
                let rough = u32::from(region.terrain != Terrain::Open);
                let troops = 1 + (region.food + region.gold) / 3 - rough + pace::wary(atlas.world);
                Land { troops, ..Land::default() }
            })
            .collect();
        for (player, home) in (0_u8..).zip(&homes) {
            let owner = Some(PlayerId(player));
            lands[home.index()] =
                Land { owner, troops: pace::FIRST_TROOPS, castle: true, ..Land::default() };
        }
        let (food, gold) = pace::FIRST_STORES;
        Self {
            world: atlas.world,
            turn: 1,
            lands,
            stores: vec![Stores { food, gold }; homes.len()],
            leans: vec![Lean::EVEN; homes.len()],
            habits: vec![Habit::default(); homes.len()],
            pacts: Vec::new(),
            betrayals: vec![0; homes.len()],
            winners: Vec::new(),
        }
    }

    /// Every player, also those that have lost all their land.
    pub fn players(&self) -> impl Iterator<Item = PlayerId> + Clone + use<> {
        #[expect(clippy::cast_possible_truncation, reason = "a handful of players")]
        (0..self.stores.len() as u8).map(PlayerId)
    }

    #[must_use]
    pub fn land(&self, region: RegionId) -> &Land {
        &self.lands[region.index()]
    }

    /// The regions of a player.
    pub fn held_by(&self, player: PlayerId) -> impl Iterator<Item = RegionId> {
        self.world.regions().filter(move |region| self.land(*region).owner == Some(player))
    }

    /// Whether two players have a treaty of any kind.
    #[must_use]
    pub fn bound(&self, one: PlayerId, other: PlayerId) -> bool {
        self.pacts.iter().any(|pact| pact.between(one, other))
    }

    /// Whether two players have this kind of treaty.
    #[must_use]
    pub fn have(&self, kind: PactKind, one: PlayerId, other: PlayerId) -> bool {
        self.pacts.iter().any(|pact| pact.kind == kind && pact.between(one, other))
    }

    /// Food and gold that come in every turn, before the army eats.
    #[must_use]
    pub fn income(&self, player: PlayerId) -> Stores {
        let mut income = Stores::default();
        for region in self.held_by(player) {
            let harvest = self.harvest(region);
            income.food += harvest.food;
            income.gold += harvest.gold;
        }
        let trades = self.trade(player);
        Stores { food: income.food + trades, gold: income.gold + trades }
    }

    /// Food that a player's army eats every turn.
    #[must_use]
    pub fn appetite(&self, player: PlayerId) -> u32 {
        self.army(player).div_ceil(pace::FED_BY_ONE)
    }

    /// All soldiers of a player.
    #[must_use]
    pub fn army(&self, player: PlayerId) -> u32 {
        self.held_by(player).map(|region| self.land(region).troops).sum()
    }

    /// The players that hold enough land to win, alone or as allies of each other.
    #[must_use]
    pub fn victors(&self) -> Vec<PlayerId> {
        let held = |player| self.held_by(player).count();
        let mut alive: Vec<_> = self.players().filter(|player| held(*player) > 0).collect();
        alive.sort_by_key(|player| Reverse(held(*player)));
        if let [only] = alive[..] {
            return vec![only];
        }
        if let Some(first) =
            alive.first().filter(|first| held(**first) >= land_to_win(self.world, 1))
        {
            return vec![*first];
        }
        alive
            .iter()
            .map(|player| self.friends_of(*player, &alive))
            .find(|group| {
                let together: usize = group.iter().map(|player| held(*player)).sum();
                group.len() > 1 && together >= land_to_win(self.world, group.len())
            })
            .unwrap_or_default()
    }

    /// A player and those that are allies of everybody in the group.
    pub(crate) fn friends_of(&self, player: PlayerId, among: &[PlayerId]) -> Vec<PlayerId> {
        let mut group = vec![player];
        for other in among {
            let friend = |one: &PlayerId| self.have(PactKind::Alliance, *one, *other);
            if group.iter().all(friend) {
                group.push(*other);
            }
        }
        group
    }
}

/// Regions needed to win: half of them alone, two thirds as a group of allies.
#[must_use]
pub fn land_to_win(world: World, players: usize) -> usize {
    let all = world.list().len();
    if players < 2 { all.div_ceil(2) } else { (all * 2).div_ceil(3) }
}

/// One home for each player, as far from each other as the map allows.
fn homes(atlas: &Atlas, first: RegionId, (rivals, seed): (u8, u64)) -> Vec<RegionId> {
    let mut homes = vec![first];
    let mut luck = seed;
    for _ in 0..rivals {
        let steps = atlas.steps_from(&homes);
        let mut far: Vec<_> = atlas.world.regions().collect();
        far.sort_by_key(|region| Reverse(steps[region.index()]));
        // The five farthest are all fair. The numbers are those of a well known simple generator.
        luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        homes.push(far[usize::try_from(luck >> 33).unwrap_or(0) % 5]);
    }
    homes
}
