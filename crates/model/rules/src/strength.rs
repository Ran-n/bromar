/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:09:16.495663
+ Revised: 	2026/12/29 11:17:39.451889
*/

//! How strong armies are where they fight. The fights, the forecast and everybody who plans with
//! them count with what is here.
//!
//! Strength is counted in hundredths of a soldier.

use crate::army::{Army, Footing, Kind};
use crate::fight::{Band, defence};
use crate::game::{Game, PlayerId};
use crate::pace;
use crate::tactic::Stance;
use bromar_world::{Atlas, RegionId, Terrain};
use std::cmp::Reverse;

/// The strength of a soldier whom nothing helps.
pub const SOLDIER: u32 = 100;

/// What a region adds to its defenders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ground {
    /// Defenders that it counts besides its soldiers.
    pub extra: u32,
    /// How many of those are walls, which siege engines bring down.
    pub walls: u32,
    /// Whether no supplies reach it.
    pub cut_off: bool,
    pub footing: Footing,
}

impl Ground {
    #[must_use]
    pub fn of(game: &Game, atlas: &Atlas, region: RegionId) -> Self {
        Self {
            extra: defence(game, atlas, region),
            walls: if game.land(region).castle { pace::CASTLE_WALLS } else { 0 },
            cut_off: game.cut_off(atlas, region),
            footing: footing(region),
        }
    }

    /// The strength of soldiers here against others, without the help of the land.
    #[must_use]
    pub fn garrison(self, troops: Army, foes: Army) -> u32 {
        let strength = troops.strength(foes, self.footing);
        strength * if self.cut_off { SOLDIER - pace::CUT_OFF } else { SOLDIER } / SOLDIER
    }

    /// The strength that the land lends its defenders against these soldiers.
    #[must_use]
    pub fn help(self, foes: Army) -> u32 {
        (self.extra - self.walls.min(foes.get(Kind::Engines))) * SOLDIER
    }

    /// The strength of soldiers who defend this land. Without any, it defends itself no more.
    #[must_use]
    pub fn hold(self, troops: Army, foes: Army) -> u32 {
        if troops.is_empty() { 0 } else { self.garrison(troops, foes) + self.help(foes) }
    }
}

fn footing(region: RegionId) -> Footing {
    if region.region().terrain == Terrain::Open { Footing::Open } else { Footing::Rough }
}

/// The strength of armies that attack a region together, against the soldiers there. It grows with
/// every side they come from.
#[must_use]
pub fn assault(
    atlas: &Atlas,
    to: RegionId,
    (stance, against): (Option<Stance>, Army),
    bands: &[Band],
) -> u32 {
    let mut from: Vec<_> = bands.iter().map(|band| band.from).collect();
    from.sort_unstable();
    from.dedup();
    let more = u32::try_from(from.len().saturating_sub(1)).unwrap_or(0);
    let pincer = (more * pace::PINCER).min(pace::MOST_PINCER);
    let strength = |band: &Band| {
        let each = help(atlas, to, (stance, band)) + pincer;
        band.troops.strength(against, footing(to)) * each / SOLDIER
    };
    bands.iter().map(strength).sum()
}

/// What each soldier of an army counts for in hundredths, before other sides join.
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
    /// owner's land nor with a castle. Where it may go on in the dark, it counts as supplied.
    #[must_use]
    pub fn cut_off(&self, atlas: &Atlas, region: RegionId) -> bool {
        let Some(owner) = self.land(region).owner else { return false };
        let part = self.connected(atlas, region);
        let unknown =
            |region: &RegionId| atlas.around(*region).iter().any(|next| self.dark.contains(next));
        if part.iter().any(|region| self.land(*region).castle || unknown(region)) {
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
            part.iter().map(|region| self.land(*region).troops.count()).sum()
        };
        parts
            .into_iter()
            .min_by_key(|part| (Reverse((part.len(), troops(part))), part[0]))
            .unwrap_or_default()
    }
}
