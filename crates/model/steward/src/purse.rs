/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:02.017413
+ Revised: 	2026/12/28 12:33:02.017413
*/

//! The gold put aside for each purpose.

use crate::plan::Shares;
use serde::{Deserialize, Serialize};

/// Parts of a piece of gold that are counted. Without them, a tenth of a small income would never
/// come to anything.
const PARTS: u32 = 10;

/// Gold in tenths, by what it is for. What belongs to nothing else is saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purse {
    soldiers: u32,
    castles: u32,
    works: u32,
    saved: u32,
}

impl Purse {
    pub const EMPTY: Self = Self { soldiers: 0, castles: 0, works: 0, saved: 0 };

    /// Whole pieces of gold for soldiers.
    #[must_use]
    pub const fn soldiers(self) -> u32 {
        self.soldiers / PARTS
    }

    #[must_use]
    pub const fn castles(self) -> u32 {
        self.castles / PARTS
    }

    #[must_use]
    pub const fn works(self) -> u32 {
        self.works / PARTS
    }

    /// Whether each part is within bounds, for a purse read from a file.
    #[must_use]
    pub fn is_sane(self, most: u32) -> bool {
        [self.soldiers, self.castles, self.works, self.saved]
            .iter()
            .all(|part| *part / PARTS <= most)
    }

    const fn total(self) -> u32 {
        self.soldiers + self.castles + self.works + self.saved
    }

    /// The purse when there is this much gold: what is new is shared out, and what is missing is
    /// taken from the savings first and from the soldiers last.
    #[must_use]
    pub fn holding(self, gold: u32, shares: Shares) -> Self {
        let (now, before) = (gold.saturating_mul(PARTS), self.total());
        let mut purse = self;
        if let Some(new) = now.checked_sub(before) {
            let part = |share: u8| new / PARTS * u32::from(share);
            purse.soldiers += part(shares.soldiers);
            purse.castles += part(shares.castles);
            purse.works += part(shares.works);
            purse.saved = now - purse.soldiers - purse.castles - purse.works;
            return purse;
        }
        let mut missing = before - now;
        let Self { soldiers, castles, works, saved } = &mut purse;
        for part in [saved, works, castles, soldiers] {
            let taken = missing.min(*part);
            *part -= taken;
            missing -= taken;
        }
        purse
    }

    /// The purse after paying for each purpose. Who paid more than was meant for it took it from
    /// the rest, which [`Self::holding`] sorts out.
    #[must_use]
    pub const fn after(self, (soldiers, castles, works): (u32, u32, u32)) -> Self {
        Self {
            soldiers: self.soldiers.saturating_sub(soldiers * PARTS),
            castles: self.castles.saturating_sub(castles * PARTS),
            works: self.works.saturating_sub(works * PARTS),
            saved: self.saved,
        }
    }
}
