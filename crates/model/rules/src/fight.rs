/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.512038
+ Revised: 	2026/12/28 15:01:50.368955
*/

//! Fights over one region. The stronger side wins and keeps the part of its army by which it was
//! stronger, and nothing is left to chance.

use crate::army::Army;
use crate::event::{Clash, Event};
use crate::game::{Game, PlayerId};
use crate::pace;
use crate::pact::PactKind;
use crate::strength::{Ground, assault};
use crate::tactic::{Stance, Tactic};
use bromar_world::{Atlas, RegionId, Terrain};
use std::cmp::Reverse;

/// Soldiers of one player that reach a region from another.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub player: PlayerId,
    pub from: RegionId,
    pub troops: Army,
    pub tactic: Option<Tactic>,
}

/// Where a fight is and what helps the defenders.
#[derive(Clone, Copy)]
pub struct Field<'a> {
    pub atlas: &'a Atlas,
    pub region: RegionId,
    pub ground: Ground,
    pub stance: Option<Stance>,
}

/// Attackers that fight as one.
struct Side {
    /// The players and their soldiers, the largest army first.
    armies: Vec<(PlayerId, Army)>,
    bands: Vec<Band>,
    strength: u32,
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
        if ally { land.troops.count() / 2 } else { 0 }
    };
    walls + rough + atlas.around(region).iter().map(help).sum::<u32>()
}

/// What a fight leaves behind.
pub struct Outcome {
    pub event: Option<Event>,
    pub owner: Option<PlayerId>,
    pub troops: Army,
    /// Allies of the winner that go back where they came from.
    pub back: Vec<Band>,
}

/// Fights over a region. The game still shows who stood where after all armies had left, and the
/// field is as it was then.
pub fn fight(game: &Game, field: Field, bands: &[Band]) -> Outcome {
    let owner = game.land(field.region).owner;
    let (friends, foes): (Vec<Band>, Vec<Band>) =
        bands.iter().partition(|band| Some(band.player) == owner);
    let garrison =
        game.land(field.region).troops + friends.iter().map(|band| band.troops).sum::<Army>();
    if foes.is_empty() {
        return Outcome { event: None, owner, troops: garrison, back: Vec::new() };
    }
    let sides = sides(game, field, (&foes, garrison));
    let all: Army = foes.iter().map(|band| band.troops).sum();
    let how = Clash {
        tactic: sides[0]
            .bands
            .iter()
            .max_by_key(|band| band.troops.count())
            .and_then(|band| band.tactic),
        stance: field.stance.filter(|_| !garrison.is_empty()),
    };
    let best = sides[0].strength;
    let second = sides.get(1).map_or(0, |side| side.strength);
    let hold = field.ground.hold(garrison, all);
    if best > hold && best > second {
        return conquer((field.region, owner, how), &sides[0], hold.max(second));
    }
    let lost = best.saturating_sub(field.ground.help(all));
    let left = left_of(garrison, field.ground.garrison(garrison, all), lost);
    let troops = at_least_one(left, garrison);
    let mut against: Vec<_> = foes.iter().map(|band| band.player).collect();
    against.sort_unstable();
    against.dedup();
    let event =
        Some(Event::Held { region: field.region, owner, against, left: troops.count(), how });
    Outcome { event, owner, troops, back: Vec::new() }
}

/// Soldiers left of an army of this strength once this much of it is lost.
pub fn left_of(troops: Army, strength: u32, lost: u32) -> Army {
    let count = u64::from(troops.count()) * u64::from(strength.saturating_sub(lost));
    let left = count.checked_div(u64::from(strength)).unwrap_or(0);
    troops.part(u32::try_from(left).unwrap_or(u32::MAX))
}

/// Whoever wins keeps somebody.
fn at_least_one(left: Army, before: Army) -> Army {
    if left.is_empty() { before.part(1) } else { left }
}

/// Groups the attackers with their allies, the strongest group first.
fn sides(game: &Game, field: Field, (foes, garrison): (&[Band], Army)) -> Vec<Side> {
    let mut armies: Vec<(PlayerId, Army)> = Vec::new();
    for band in foes {
        match armies.iter_mut().find(|(player, _)| *player == band.player) {
            Some(army) => army.1 += band.troops,
            None => armies.push((band.player, band.troops)),
        }
    }
    armies.sort_by_key(|(player, troops)| (Reverse(troops.count()), *player));
    let all: Army = armies.iter().map(|(_, troops)| *troops).sum();
    let mut sides = Vec::new();
    while let Some((leader, _)) = armies.first().copied() {
        let present: Vec<_> = armies.iter().map(|(player, _)| *player).collect();
        let group = game.friends_of(leader, &present);
        let (side, rest) = armies.into_iter().partition(|(player, _)| group.contains(player));
        let bands: Vec<_> =
            foes.iter().filter(|band| group.contains(&band.player)).copied().collect();
        let own: Army = bands.iter().map(|band| band.troops).sum();
        let strength =
            assault(field.atlas, field.region, (field.stance, all - own + garrison), &bands);
        sides.push(Side { armies: side, bands, strength });
        armies = rest;
    }
    sides.sort_by_key(|side| Reverse(side.strength));
    sides
}

/// Shares out what is left of the winners. The land goes to the largest army among them.
fn conquer(
    (region, from, how): (RegionId, Option<PlayerId>, Clash),
    side: &Side,
    lost: u32,
) -> Outcome {
    let by = side.armies[0].0;
    let all: Army = side.armies.iter().map(|(_, troops)| *troops).sum();
    let left = at_least_one(left_of(all, side.strength, lost), all);
    let mut back = Vec::new();
    for (player, troops) in &side.armies[1..] {
        let troops = left.part(left.count() * troops.count() / all.count());
        if let Some(band) =
            side.bands.iter().find(|band| band.player == *player && !troops.is_empty())
        {
            back.push(Band { troops, ..*band });
        }
    }
    let troops = left - back.iter().map(|band| band.troops).sum::<Army>();
    let event = Some(Event::Taken { region, by, from, left: troops.count(), how });
    Outcome { event, owner: Some(by), troops, back }
}
