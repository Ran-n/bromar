/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.981739
+ Revised: 	2026/12/28 02:02:25.151542
*/

//! When rivals sign treaties, and which ones they propose.

use crate::temper::Temper;
use bromar_rules::{Game, Offer, PactKind, PlayerId, Sight, land_to_win};
use bromar_world::{Atlas, RegionId};

/// Why a rival does not sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// The other has broken treaties.
    Distrust,
    /// The other is close to winning.
    TooStrong,
    /// It gains too little by it.
    NoUse,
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
        self.sight.sizes[self.other.index()] * 3 >= land_to_win(self.sight.world, 1) * 2
    }

    /// Whether a third player is well ahead of both.
    fn common_danger(&self) -> bool {
        let ours = self.size(self.sight.me).max(self.size(self.other));
        self.world
            .players()
            .filter(|player| *player != self.sight.me && *player != self.other)
            .any(|player| self.size(player) >= ours + 3)
    }

    fn has_ally(&self) -> bool {
        let mine = |pact: &&bromar_rules::Pact| pact.binds(self.sight.me);
        self.sight.pacts.iter().filter(mine).any(|pact| pact.kind == PactKind::Alliance)
    }

    /// What a treaty is worth. It is signed when that is more than nothing.
    fn worth(&self, offer: &Offer) -> i32 {
        let bound = i32::from(self.world.bound(self.sight.me, self.other));
        let near = i32::from(self.near);
        let prey = i32::from(self.near && self.lead() <= -3) * 2;
        match offer.kind {
            PactKind::Peace => 1 + near * i32::from(self.lead() >= 0) - prey,
            PactKind::Trade => 2,
            PactKind::Passage => bound * 2 - 1,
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
}

/// Whether the rival whose sight this is signs an offer made to it.
///
/// # Errors
/// Says why it does not.
pub fn answer(sight: &Sight, atlas: &Atlas, offer: &Offer) -> Result<(), Refusal> {
    let view = View::new(sight, atlas, offer.by);
    let broken = i32::try_from(sight.betrayals[offer.by.index()]).unwrap_or(i32::MAX);
    if view.close_to_winning() && !matches!(offer.kind, PactKind::Tribute(_)) {
        return Err(Refusal::TooStrong);
    }
    let worth = view.worth(offer) + Temper::of(sight.me).warmth();
    match worth {
        1.. if worth > broken.saturating_mul(2) => Ok(()),
        1.. => Err(Refusal::Distrust),
        _ => Err(Refusal::NoUse),
    }
}

/// The treaty that a rival would like most this turn, if any.
#[must_use]
pub fn propose(sight: &Sight, atlas: &Atlas) -> Option<Offer> {
    let me = sight.me;
    // Not everybody speaks up every turn.
    if !(sight.turn + u32::from(me.0)).is_multiple_of(3) {
        return None;
    }
    let world = sight.known_world();
    let secret = Temper::of(me) == Temper::Sly;
    let others = world.players().filter(|other| *other != me && sight.sizes[other.index()] > 0);
    let kinds = [PactKind::Alliance, PactKind::Peace, PactKind::Trade];
    let wishes = others.flat_map(|to| {
        kinds.map(|kind| {
            (Offer { by: me, to, kind, payer: me, secret }, View::new(sight, atlas, to))
        })
    });
    wishes
        .filter(|(_, view)| (view.near || view.common_danger()) && !view.close_to_winning())
        .filter(|(offer, _)| {
            !world.pacts.iter().any(|p| p.between(me, offer.to) && p.kind.alike(offer.kind))
        })
        .map(|(offer, view)| (view.worth(&offer) - broken(sight, offer.to) * 2, offer))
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
    let weak = sight.land(at).is_some_and(|land| land.troops <= 2);
    Temper::of(sight.me) == Temper::Sly && sight.turn > 8 && weak && size(victim) >= size(sight.me)
}
