/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:01.841014
+ Revised: 	2026/12/28 12:33:01.841014
*/

//! Where danger is: the borders of a player and who stands beyond them.

use bromar_rules::{Game, PlayerId};
use bromar_world::{Atlas, RegionId};

/// The world as a player knows it, seen as borders.
#[derive(Clone, Copy)]
pub struct Front<'a> {
    pub world: &'a Game,
    pub atlas: &'a Atlas,
    pub me: PlayerId,
}

impl Front<'_> {
    #[must_use]
    pub fn owns(&self, region: RegionId) -> bool {
        self.world.land(region).owner == Some(self.me)
    }

    /// A player that might attack from there: somebody else without a treaty.
    #[must_use]
    pub fn foe(&self, region: RegionId) -> Option<PlayerId> {
        let owner = self.world.land(region).owner?;
        (owner != self.me && !self.world.bound(self.me, owner)).then_some(owner)
    }

    /// The largest army next door that might come.
    #[must_use]
    pub fn threat(&self, region: RegionId) -> u32 {
        let around = self.atlas.around(region).iter();
        let foes = around.filter(|next| self.foe(**next).is_some());
        foes.map(|next| self.world.land(*next).troops.worth()).max().unwrap_or(0)
    }

    /// Whether free land or land of a possible foe lies next door.
    #[must_use]
    pub fn is_border(&self, region: RegionId) -> bool {
        self.atlas.around(region).iter().any(|next| {
            let owner = self.world.land(*next).owner;
            owner.is_none() || self.foe(*next).is_some()
        })
    }

    /// Soldiers that a region lacks against what stands next door. Below zero it has more.
    #[must_use]
    pub fn lacks(&self, region: RegionId, there: u32) -> i64 {
        i64::from(self.threat(region)) - i64::from(there)
    }
}
