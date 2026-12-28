/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.981739
+ Revised: 	2026/12/28 18:50:09.741950
*/

//! When rivals sign treaties, and which ones they propose.

use crate::skill::Skill;
use crate::table::Table;
use crate::temper::Temper;
use bromar_rules::{Game, Offer, PactKind, PlayerId, Sight, Victory, half};
use bromar_world::{Atlas, RegionId};

/// Why a rival does not sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// The other has broken treaties.
    Distrust,
    /// The other is close to winning.
    TooStrong,
    /// Peace alone gives it nothing.
    NoUse,
    /// It wants another treaty with the other first.
    Stranger,
    /// It would rather take the land of a smaller neighbour.
    Prey,
    /// It has an ally.
    Taken,
    /// It only allies against somebody who is well ahead of both.
    Unthreatened,
    /// It only pays a neighbour that is much larger.
    Unafraid,
    /// Nobody else would be left to conquer.
    LastFoe,
    /// The two have such a treaty, or one of them is gone.
    Impossible,
}

/// What one player looks like to another.
struct View<'a> {
    sight: &'a Sight,
    world: Game,
    other: PlayerId,
    /// Whether they are seen to share a border.
    near: bool,
}

impl<'a> View<'a> {
    fn new(sight: &'a Sight, atlas: &Atlas, other: PlayerId) -> Self {
        let world = sight.known_world();
        let near = world
            .held_by(sight.me)
            .any(|mine| atlas.around(mine).iter().any(|n| world.land(*n).owner == Some(other)));
        Self { sight, world, other, near }
    }

    fn size(&self, player: PlayerId) -> i32 {
        i32::try_from(self.sight.sizes[player.index()]).unwrap_or(i32::MAX)
    }

    /// How much larger the other is.
    fn lead(&self) -> i32 {
        self.size(self.other) - self.size(self.sight.me)
    }

    fn close_to_winning(&self) -> bool {
        let held = self.sight.sizes[self.other.index()];
        match self.sight.victory {
            Victory::Conquest => held >= half(self.sight.world),
            Victory::Dominion => held * 3 >= half(self.sight.world) * 2,
        }
    }

    /// Whether a third player is well ahead of both.
    fn common_danger(&self) -> bool {
        let ours = self.size(self.sight.me).max(self.size(self.other));
        self.world
            .players()
            .filter(|player| *player != self.sight.me && *player != self.other)
            .any(|player| self.size(player) >= ours + 3)
    }

    /// Whether a treaty would leave it at peace with everybody next door in a world without free
    /// land. A conquest would then never end.
    fn is_last_foe(&self, atlas: &Atlas) -> bool {
        let world = self.sight.world.list().len();
        let taken: usize = self.sight.sizes.iter().sum();
        let me = self.sight.me;
        let is_foe = |region: &RegionId| {
            let owner = self.world.land(*region).owner;
            let known = owner.is_some_and(|owner| owner == me || owner == self.other);
            !known && !owner.is_some_and(|owner| self.world.bound(me, owner))
        };
        let foe_next_door =
            || self.world.held_by(me).any(|mine| atlas.around(mine).iter().any(is_foe));
        self.sight.victory == Victory::Conquest
            && taken * 20 >= world * 19
            && self.near
            && !foe_next_door()
    }

    fn has_ally(&self) -> bool {
        let mine = |pact: &&bromar_rules::Pact| pact.binds(self.sight.me);
        self.sight.pacts.iter().filter(mine).any(|pact| pact.kind == PactKind::Alliance)
    }

    fn bound(&self) -> bool {
        self.world.bound(self.sight.me, self.other)
    }

    /// Whether the other is a weak neighbour, with land that is easy to take.
    fn is_prey(&self) -> bool {
        self.near && self.lead() <= -3
    }

    /// What a treaty is worth. It is signed when that is more than nothing.
    fn worth(&self, offer: &Offer) -> i32 {
        let bound = i32::from(self.bound());
        let near = i32::from(self.near);
        let prey = i32::from(self.is_prey()) * 2;
        match offer.kind {
            PactKind::Peace => 1 + near * i32::from(self.lead() >= 0) - prey,
            PactKind::Trade => 2,
            PactKind::Passage => bound * 3 - 1,
            PactKind::Alliance => {
                let danger = i32::from(self.common_danger()) * 2;
                danger + bound - prey - i32::from(self.has_ally()) * 2
            }
            PactKind::Tribute(gold) => {
                let gold = i32::try_from(gold).unwrap_or(i32::MAX);
                if offer.payer == self.sight.me {
                    near * (self.lead() - 2) - gold
                } else {
                    gold - prey - i32::from(self.lead() < 0)
                }
            }
        }
    }

    /// Why it does not sign what is worth this much too little: first whatever would be enough to
    /// change its mind if it were otherwise.
    fn refusal(&self, offer: &Offer, short: i32) -> Refusal {
        let alliance = offer.kind == PactKind::Alliance;
        let first = i32::from(alliance) + i32::from(offer.kind == PactKind::Passage) * 3;
        match offer.kind {
            PactKind::Tribute(_) if offer.payer == self.sight.me => Refusal::Unafraid,
            _ if !self.bound() && short <= first => Refusal::Stranger,
            _ if self.is_prey() => Refusal::Prey,
            _ if alliance && self.has_ally() => Refusal::Taken,
            _ if alliance => Refusal::Unthreatened,
            _ => Refusal::NoUse,
        }
    }
}

/// How much more gladly the easier rivals sign with the person.
fn ease(skill: Skill, offer: &Offer) -> i32 {
    match (skill, offer.kind) {
        _ if offer.by != Table::ME && offer.to != Table::ME => 0,
        (Skill::Gentle, PactKind::Peace | PactKind::Alliance) => 3,
        (Skill::Fair, PactKind::Alliance) => 1,
        _ => 0,
    }
}

/// Whether the rival whose sight this is signs an offer made to it.
///
/// # Errors
/// Says why it does not.
pub fn answer(sight: &Sight, atlas: &Atlas, offer: &Offer, skill: Skill) -> Result<(), Refusal> {
    let view = View::new(sight, atlas, offer.by);
    let broken = i32::try_from(sight.betrayals[offer.by.index()]).unwrap_or(i32::MAX);
    if view.close_to_winning() && !matches!(offer.kind, PactKind::Tribute(_)) {
        return Err(Refusal::TooStrong);
    }
    if view.is_last_foe(atlas) {
        return Err(Refusal::LastFoe);
    }
    let worth = view.worth(offer) + Temper::of(sight.me).warmth() + ease(skill, offer);
    match worth {
        1.. if worth > broken.saturating_mul(2) => Ok(()),
        1.. => Err(Refusal::Distrust),
        _ => Err(view.refusal(offer, 1 - worth)),
    }
}

/// The treaty that a rival would like most this turn, if any.
///
/// Gentle rivals only deal with the person: every treaty forbids attacks, so with treaties among
/// themselves the person would be the only one left to attack.
#[must_use]
pub fn propose(sight: &Sight, atlas: &Atlas, skill: Skill) -> Option<Offer> {
    let me = sight.me;
    // Not everybody speaks up every turn.
    if !(sight.turn + u32::from(me.0)).is_multiple_of(3) {
        return None;
    }
    let world = sight.known_world();
    let secret = Temper::of(me) == Temper::Sly;
    let others = world.players().filter(|other| *other != me && sight.sizes[other.index()] > 0);
    let others = others.filter(|other| skill != Skill::Gentle || *other == Table::ME);
    let kinds = [PactKind::Alliance, PactKind::Peace, PactKind::Trade];
    let wishes = others.flat_map(|to| {
        kinds.map(|kind| {
            (Offer { by: me, to, kind, payer: me, secret }, View::new(sight, atlas, to))
        })
    });
    wishes
        .filter(|(_, view)| (view.near || view.common_danger()) && !view.close_to_winning())
        .filter(|(_, view)| !view.is_last_foe(atlas))
        .filter(|(offer, _)| {
            !world.pacts.iter().any(|p| p.between(me, offer.to) && p.kind.alike(offer.kind))
        })
        .map(|(offer, view)| (view.worth(&offer) + ease(skill, &offer), offer))
        .map(|(worth, offer)| (worth - broken(sight, offer.to) * 2, offer))
        .filter(|(worth, _)| *worth >= 2)
        .max_by_key(|(worth, offer)| (*worth, std::cmp::Reverse(offer.to)))
        .map(|(_, offer)| offer)
}

fn broken(sight: &Sight, by: PlayerId) -> i32 {
    i32::try_from(sight.betrayals[by.index()]).unwrap_or(i32::MAX / 4)
}

/// Whether a rival attacks this player although they have a treaty.
pub(crate) fn would_betray(sight: &Sight, victim: PlayerId, at: RegionId) -> bool {
    let size = |player: PlayerId| sight.sizes[player.index()];
    let weak = sight.land(at).is_some_and(|land| land.troops.count() <= 2);
    Temper::of(sight.me) == Temper::Sly && sight.turn > 8 && weak && size(victim) >= size(sight.me)
}
