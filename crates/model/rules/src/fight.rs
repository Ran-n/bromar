/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.512038
+ Revised: 	2026/12/27 21:30:48.512038
*/

//! Fights over one region. Every soldier cancels one soldier, and nothing is left to chance.

use crate::event::Event;
use crate::game::{Game, PlayerId};
use crate::pace;
use crate::pact::PactKind;
use bromar_world::{Atlas, RegionId, Terrain};
use std::cmp::Reverse;

/// Soldiers of one player that reach a region from another.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub player: PlayerId,
    pub from: RegionId,
    pub troops: u32,
}

/// Attackers that fight as one.
struct Side {
    /// The players and their soldiers, the largest army first.
    armies: Vec<(PlayerId, u32)>,
}

impl Side {
    fn strength(&self) -> u32 {
        self.armies.iter().map(|(_, troops)| troops).sum()
    }
}

/// Defenders that a region counts besides its soldiers, while it has any: walls, rough land and
/// half of the soldiers of allies next door.
#[must_use]
pub fn defence(game: &Game, atlas: &Atlas, region: RegionId) -> u32 {
    let land = game.land(region);
    let walls = if land.castle { pace::CASTLE_WALLS } else { 0 };
    let rough = match region.region().terrain {
        Terrain::Open => 0,
        Terrain::Wild => 1,
        Terrain::Mountains => 2,
    };
    let Some(owner) = land.owner else { return walls + rough };
    let help = |next: &RegionId| {
        let land = game.land(*next);
        let ally = land.owner.is_some_and(|other| game.have(PactKind::Alliance, owner, other));
        if ally { land.troops / 2 } else { 0 }
    };
    walls + rough + atlas.around(region).iter().map(help).sum::<u32>()
}

/// What a fight leaves behind.
pub struct Outcome {
    pub event: Option<Event>,
    pub owner: Option<PlayerId>,
    pub troops: u32,
    /// Allies of the winner that go back where they came from.
    pub back: Vec<Band>,
}

/// Fights over a region. The game still shows who stood where after all armies had left, and
/// `extra` is what [`defence`] gave then.
pub fn fight(game: &Game, region: RegionId, bands: &[Band], extra: u32) -> Outcome {
    let owner = game.land(region).owner;
    let (friends, foes): (Vec<Band>, Vec<Band>) =
        bands.iter().partition(|band| Some(band.player) == owner);
    let garrison = game.land(region).troops + friends.iter().map(|band| band.troops).sum::<u32>();
    if foes.is_empty() {
        return Outcome { event: None, owner, troops: garrison, back: Vec::new() };
    }
    let sides = sides(game, &foes);
    let best = sides[0].strength();
    let second = sides.get(1).map_or(0, Side::strength);
    let hold = if garrison > 0 { garrison + extra } else { 0 };
    if best > hold && best > second {
        return conquer(region, owner, &sides[0], (best - hold.max(second), &foes));
    }
    let losses = best.saturating_sub(extra);
    let troops = garrison.saturating_sub(losses).max(garrison.min(1));
    let mut against: Vec<_> = foes.iter().map(|band| band.player).collect();
    against.sort_unstable();
    against.dedup();
    let event = Some(Event::Held { region, owner, against, left: troops });
    Outcome { event, owner, troops, back: Vec::new() }
}

/// Groups the attackers with their allies, the strongest group first.
fn sides(game: &Game, foes: &[Band]) -> Vec<Side> {
    let mut armies: Vec<(PlayerId, u32)> = Vec::new();
    for band in foes {
        match armies.iter_mut().find(|(player, _)| *player == band.player) {
            Some(army) => army.1 += band.troops,
            None => armies.push((band.player, band.troops)),
        }
    }
    armies.sort_by_key(|(player, troops)| (Reverse(*troops), *player));
    let mut sides = Vec::new();
    while let Some((leader, _)) = armies.first().copied() {
        let present: Vec<_> = armies.iter().map(|(player, _)| *player).collect();
        let group = game.friends_of(leader, &present);
        let (side, rest) = armies.into_iter().partition(|(player, _)| group.contains(player));
        sides.push(Side { armies: side });
        armies = rest;
    }
    sides.sort_by_key(|side| Reverse(side.strength()));
    sides
}

/// Shares out what is left of the winners. The land goes to the largest army among them.
fn conquer(
    region: RegionId,
    from: Option<PlayerId>,
    side: &Side,
    (left, foes): (u32, &[Band]),
) -> Outcome {
    let by = side.armies[0].0;
    let mut back = Vec::new();
    for (player, troops) in &side.armies[1..] {
        let troops = left * troops / side.strength();
        if let Some(band) = foes.iter().find(|band| band.player == *player && troops > 0) {
            back.push(Band { troops, ..*band });
        }
    }
    let troops = left - back.iter().map(|band| band.troops).sum::<u32>();
    let event = Some(Event::Taken { region, by, from, left: troops });
    Outcome { event, owner: Some(by), troops, back }
}
