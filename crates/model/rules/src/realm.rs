/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:35:37.934687
+ Revised: 	2026/12/28 12:35:37.934687
*/

//! How a player runs the realm: what people work at, farms and mines, and the market.

use crate::game::{Game, PlayerId, Stores};
use crate::pace;
use bromar_world::RegionId;
use serde::{Deserialize, Serialize};

/// What people work at, from all they can for gold to all they can for food. In the middle a
/// region gives what its land gives.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(from = "i8", into = "i8")]
pub struct Lean(i8);

impl Lean {
    /// Every one, from gold to food.
    pub const ALL: [Self; 5] = [Self(-2), Self(-1), Self(0), Self(1), Self(2)];
    pub const GOLD: Self = Self(-2);
    pub const EVEN: Self = Self(0);
    pub const FOOD: Self = Self(2);

    /// What land gives when its people work like this: some of one good becomes the other.
    #[must_use]
    pub fn share(self, land: Stores) -> Stores {
        let wanted = u32::from(self.0.unsigned_abs());
        if self.0 < 0 {
            let moved = wanted.min(land.food);
            Stores { food: land.food - moved, gold: land.gold + moved }
        } else {
            let moved = wanted.min(land.gold);
            Stores { food: land.food + moved, gold: land.gold - moved }
        }
    }
}

impl From<i8> for Lean {
    fn from(steps: i8) -> Self {
        Self(steps.clamp(-2, 2))
    }
}

impl From<Lean> for i8 {
    fn from(lean: Lean) -> Self {
        lean.0
    }
}

/// What improves a region for good. There is room for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Works {
    Farm,
    Mine,
}

/// The two goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Goods {
    Food,
    Gold,
}

/// Goods taken to the market. It gives one of the other for every two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Swap {
    pub sell: Goods,
    pub amount: u32,
}

impl Swap {
    /// The part that the stores have and that divides evenly.
    #[must_use]
    pub fn within(self, stores: Stores) -> Self {
        let most = match self.sell {
            Goods::Food => stores.food,
            Goods::Gold => stores.gold,
        };
        let amount = self.amount.min(most);
        Self { amount: amount - amount % pace::MARKET, ..self }
    }

    /// The stores after it.
    #[must_use]
    pub fn applied(self, stores: Stores) -> Stores {
        let Self { sell, amount } = self.within(stores);
        let gained = amount / pace::MARKET;
        match sell {
            Goods::Food => Stores { food: stores.food - amount, gold: stores.gold + gained },
            Goods::Gold => Stores { food: stores.food + gained, gold: stores.gold - amount },
        }
    }
}

impl Game {
    /// What the people of a player work at, where a region has no wish of its own.
    #[must_use]
    pub fn lean(&self, player: PlayerId) -> Lean {
        self.leans.get(player.index()).copied().unwrap_or_default()
    }

    pub fn set_lean(&mut self, player: PlayerId, lean: Lean) {
        self.leans.resize(self.stores.len(), Lean::EVEN);
        self.leans[player.index()] = lean;
    }

    /// What a region gives every turn to the one that holds it.
    #[must_use]
    pub fn harvest(&self, region: RegionId) -> Stores {
        let land = self.land(region);
        let gives = region.region();
        let lean = land.focus.or_else(|| Some(self.lean(land.owner?))).unwrap_or_default();
        let mut harvest = lean.share(Stores { food: gives.food, gold: gives.gold });
        match land.works {
            None => {}
            Some(Works::Farm) => harvest.food += pace::WORKS_GIVE,
            Some(Works::Mine) => harvest.gold += pace::WORKS_GIVE,
        }
        harvest
    }
}
