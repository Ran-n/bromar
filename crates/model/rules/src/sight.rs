/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.676174
+ Revised: 	2026/12/29 11:17:39.349533
*/

//! What one player knows. Everything out of sight is dark: nothing is remembered.

use crate::event::Event;
use crate::game::{Game, Land, PlayerId, Stores};
use crate::orders::Orders;
use crate::pact::{Pact, PactKind};
use crate::realm::Lean;
use crate::tactic::{Habit, Stance};
use crate::turn::play_turn;
use crate::victory::Victory;
use bromar_world::{Atlas, RegionId, World};

/// The world as one player sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sight {
    pub world: World,
    pub me: PlayerId,
    pub turn: u32,
    /// One for each region; nothing where it is dark.
    pub lands: Vec<Option<Land>>,
    pub stores: Stores,
    /// What the player's people work at.
    pub lean: Lean,
    /// How each player fought last.
    pub habits: Vec<Habit>,
    /// Public treaties, and the player's own.
    pub pacts: Vec<Pact>,
    /// How many treaties each player has broken.
    pub betrayals: Vec<u32>,
    /// How many regions each player holds. Everybody knows that much.
    pub sizes: Vec<usize>,
    pub victory: Victory,
}

/// How a march would end if nobody else did anything and nothing were hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forecast {
    /// The region is or becomes the player's, with this many soldiers.
    Ours(u32),
    /// The defenders keep it, with this many soldiers.
    Theirs(u32),
}

impl Game {
    /// Which regions a player sees: their own, those next to them, and what allies see.
    #[must_use]
    pub fn seen_by(&self, atlas: &Atlas, player: PlayerId) -> Vec<bool> {
        let mut seen = vec![false; self.lands.len()];
        for region in self.world.regions() {
            let Some(owner) = self.land(region).owner else { continue };
            if owner == player || self.have(PactKind::Alliance, player, owner) {
                seen[region.index()] = true;
                atlas.around(region).iter().for_each(|next| seen[next.index()] = true);
            }
        }
        seen
    }

    /// Everything a player knows.
    #[must_use]
    pub fn sight(&self, atlas: &Atlas, player: PlayerId) -> Sight {
        let seen = self.seen_by(atlas, player);
        let look = |land: &Land| Land {
            focus: land.focus.filter(|_| land.owner == Some(player)),
            ..*land
        };
        Sight {
            world: self.world,
            me: player,
            turn: self.turn,
            lands: self
                .lands
                .iter()
                .zip(seen)
                .map(|(land, seen)| seen.then(|| look(land)))
                .collect(),
            stores: self.stores[player.index()],
            lean: self.lean(player),
            habits: self.habits.clone(),
            pacts: self.pacts.iter().filter(|p| !p.secret || p.binds(player)).copied().collect(),
            betrayals: self.betrayals.clone(),
            sizes: self.players().map(|player| self.held_by(player).count()).collect(),
            victory: self.victory,
        }
    }
}

impl Sight {
    #[must_use]
    pub fn land(&self, region: RegionId) -> Option<&Land> {
        self.lands[region.index()].as_ref()
    }

    /// The world as far as the player knows it, with empty free land in the dark.
    #[must_use]
    pub fn known_world(&self) -> Game {
        let mut stores = vec![Stores::default(); self.sizes.len()];
        stores[self.me.index()] = self.stores;
        let mut leans = vec![Lean::EVEN; self.sizes.len()];
        leans[self.me.index()] = self.lean;
        Game {
            world: self.world,
            turn: self.turn,
            lands: self.lands.iter().map(|land| land.unwrap_or_default()).collect(),
            stores,
            leans,
            habits: self.habits.clone(),
            pacts: self.pacts.clone(),
            betrayals: self.betrayals.clone(),
            victory: self.victory,
            winners: Vec::new(),
            dark: self.world.regions().filter(|region| self.land(*region).is_none()).collect(),
        }
    }

    /// How these orders would end at a region, by the very rules that will decide it.
    #[must_use]
    pub fn forecast(&self, atlas: &Atlas, orders: &Orders, at: RegionId) -> Forecast {
        self.foretell(atlas, (orders, at), None)
    }

    /// The same for the worst and the best way in which the owner could defend it.
    #[must_use]
    pub fn outlook(&self, atlas: &Atlas, orders: &Orders, at: RegionId) -> [Forecast; 2] {
        let mut ends = Stance::ALL.map(|stance| self.foretell(atlas, (orders, at), Some(stance)));
        ends.sort_by_key(|end| match end {
            Forecast::Ours(left) => i64::from(*left),
            Forecast::Theirs(left) => -1 - i64::from(*left),
        });
        [ends[0], ends[2]]
    }

    fn foretell(
        &self,
        atlas: &Atlas,
        (orders, at): (&Orders, RegionId),
        stance: Option<Stance>,
    ) -> Forecast {
        let mut world = self.known_world();
        // Hunger comes after the fights and is shown elsewhere.
        world.stores[self.me.index()].food = u32::MAX / 2;
        let mut all = vec![Orders::default(); self.sizes.len()];
        all[self.me.index()] = orders.clone();
        if let Some(owner) = world.land(at).owner.filter(|owner| *owner != self.me) {
            all[owner.index()].stances.extend(stance.map(|stance| (at, stance)));
        }
        let events = play_turn(&mut world, atlas, &all);
        let kept = events.iter().find_map(|event| match event {
            Event::Taken { region, by, left, .. } if *region == at && *by == self.me => {
                Some(Forecast::Ours(*left))
            }
            Event::Held { region, left, .. } if *region == at => Some(Forecast::Theirs(*left)),
            _ => None,
        });
        kept.unwrap_or_else(|| Forecast::Ours(world.land(at).troops.count()))
    }
}
