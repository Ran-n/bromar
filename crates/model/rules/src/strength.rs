/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:09:16.495663
+ Revised: 	2026/12/28 14:09:16.495663
*/

//! How strong armies are where they fight. The fights, the forecast and everybody who plans with
//! them count with what is here.
//!
//! Strength is counted in hundredths of a soldier.

use crate::fight::{Band, defence};
use crate::game::{Game, PlayerId};
use crate::pace;
use crate::tactic::Stance;
use bromar_world::{Atlas, RegionId};
use std::cmp::Reverse;

/// The strength of a soldier whom nothing helps.
pub const SOLDIER: u32 = 100;

/// What a region adds to its defenders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ground {
    /// Defenders that it counts besides its soldiers.
    pub extra: u32,
    /// Whether no supplies reach it.
    pub cut_off: bool,
}

impl Ground {
    #[must_use]
    pub fn of(game: &Game, atlas: &Atlas, region: RegionId) -> Self {
        Self { extra: defence(game, atlas, region), cut_off: game.cut_off(atlas, region) }
    }

    /// The strength of soldiers here without the help of the land.
    #[must_use]
    pub const fn garrison(self, troops: u32) -> u32 {
        troops * if self.cut_off { SOLDIER - pace::CUT_OFF } else { SOLDIER }
    }

    /// The strength of soldiers who defend this land. Without any, it defends itself no more.
    #[must_use]
    pub const fn hold(self, troops: u32) -> u32 {
        if troops == 0 { 0 } else { self.garrison(troops) + self.extra * SOLDIER }
    }
}

/// The strength of armies that attack a region together. It grows with every side they come from.
#[must_use]
pub fn assault(atlas: &Atlas, to: RegionId, (stance, bands): (Option<Stance>, &[Band])) -> u32 {
    let mut from: Vec<_> = bands.iter().map(|band| band.from).collect();
    from.sort_unstable();
    from.dedup();
    let more = u32::try_from(from.len().saturating_sub(1)).unwrap_or(0);
    let pincer = (more * pace::PINCER).min(pace::MOST_PINCER);
    bands.iter().map(|band| band.troops * (help(atlas, to, (stance, band)) + pincer)).sum()
}

/// What each soldier of an army counts for, before other sides join.
fn help(atlas: &Atlas, to: RegionId, (stance, band): (Option<Stance>, &Band)) -> u32 {
    let landing = if atlas.by_sea(band.from, to) { pace::LANDING } else { 0 };
    let base = SOLDIER - landing;
    match band.tactic.zip(stance) {
        Some((tactic, stance)) if tactic.beats() == stance => base + pace::TACTIC,
        Some((tactic, stance)) if tactic.beaten_by() == stance => base - pace::TACTIC,
        _ => base,
    }
}

impl Game {
    /// Whether no supplies reach a region: it hangs together neither with the largest part of its
    /// owner's land nor with a castle.
    #[must_use]
    pub fn cut_off(&self, atlas: &Atlas, region: RegionId) -> bool {
        let Some(owner) = self.land(region).owner else { return false };
        let part = self.connected(atlas, region);
        if part.iter().any(|region| self.land(*region).castle) {
            return false;
        }
        !self.heartland(atlas, owner).contains(&region)
    }

    /// The largest part of a player's land that hangs together.
    fn heartland(&self, atlas: &Atlas, player: PlayerId) -> Vec<RegionId> {
        let mut left: Vec<_> = self.held_by(player).collect();
        let mut parts = Vec::new();
        while let Some(first) = left.first().copied() {
            let part = self.connected(atlas, first);
            left.retain(|region| !part.contains(region));
            parts.push(part);
        }
        let troops = |part: &[RegionId]| -> u32 {
            part.iter().map(|region| self.land(*region).troops).sum()
        };
        parts
            .into_iter()
            .min_by_key(|part| (Reverse((part.len(), troops(part))), part[0]))
            .unwrap_or_default()
    }
}
