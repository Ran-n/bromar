/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:33:09.830252
+ Revised: 	2026/12/28 16:33:20.222816
*/

//! Who has won, and the land of those who give up.

use crate::army::Army;
use crate::event::Event;
use crate::game::{Game, Land, PlayerId};
use crate::orders::Orders;
use crate::pact::PactKind;
use bromar_world::World;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// What it takes to win.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Victory {
    /// Nobody else is left, or allies hold the whole world together.
    #[default]
    Conquest,
    /// Half of the world alone, or two thirds as a group of allies.
    Dominion,
}

impl Victory {
    /// Every kind, the longest game first.
    pub const ALL: [Self; 2] = [Self::Conquest, Self::Dominion];

    /// What games were played for before there was a choice.
    pub(crate) const fn before_the_choice() -> Self {
        Self::Dominion
    }

    /// Regions that are enough to win, whatever the others hold.
    #[must_use]
    pub fn land(self, world: World, players: usize) -> usize {
        let all = world.list().len();
        match self {
            Self::Conquest => all,
            Self::Dominion if players < 2 => half(world),
            Self::Dominion => (all * 2).div_ceil(3),
        }
    }
}

/// Half of the regions. Whoever holds them is stronger than all others together.
#[must_use]
pub fn half(world: World) -> usize {
    world.list().len().div_ceil(2)
}

impl Game {
    /// The players that have won, alone or as allies of each other.
    #[must_use]
    pub fn victors(&self) -> Vec<PlayerId> {
        let held = |player| self.held_by(player).count();
        let mut alive: Vec<_> = self.players().filter(|player| held(*player) > 0).collect();
        alive.sort_by_key(|player| Reverse(held(*player)));
        if let [only] = alive[..] {
            return vec![only];
        }
        let enough = |players: usize| self.victory.land(self.world, players);
        if let Some(first) = alive.first().filter(|first| held(**first) >= enough(1)) {
            return vec![*first];
        }
        alive
            .iter()
            .map(|player| self.friends_of(*player, &alive))
            .find(|group| {
                let together: usize = group.iter().map(|player| held(*player)).sum();
                group.len() > 1 && together >= enough(group.len())
            })
            .unwrap_or_default()
    }

    /// The player who holds half of the world, if anybody does.
    #[must_use]
    pub fn master(&self) -> Option<PlayerId> {
        self.players().find(|player| self.held_by(*player).count() >= half(self.world))
    }
}

/// Gives the land of those who surrender to the master of the world. Their soldiers go home.
pub(crate) fn hand_over(game: &mut Game, orders: &[(PlayerId, Orders)], events: &mut Vec<Event>) {
    let Some(to) = game.master() else { return };
    for (player, _) in orders.iter().filter(|(player, orders)| orders.surrender && *player != to) {
        let land: Vec<_> = game.held_by(*player).collect();
        if land.is_empty() || game.have(PactKind::Alliance, *player, to) {
            continue;
        }
        for region in land {
            let given = &mut game.lands[region.index()];
            *given = Land { owner: Some(to), troops: Army::foot(1), focus: None, ..*given };
        }
        game.pacts.retain(|pact| !pact.binds(*player));
        events.push(Event::Surrendered { player: *player, to });
    }
}
