/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.643412
+ Revised: 	2026/12/28 02:02:25.861018
*/

//! Treaties.

use crate::game::{Game, PlayerId};
use serde::{Deserialize, Serialize};

/// What two players promise each other. Every kind also forbids attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PactKind {
    /// Only the promise not to attack.
    Peace,
    /// They see what the other sees, help defend land next to their own and can win together.
    Alliance,
    /// Both earn food and gold.
    Trade,
    /// Armies may cross one region of the other.
    Passage,
    /// The first player pays the other this much gold every turn.
    Tribute(u32),
}

impl PactKind {
    /// How many turns it lasts.
    #[must_use]
    pub const fn length(self) -> u32 {
        match self {
            Self::Peace | Self::Passage | Self::Tribute(_) => 5,
            Self::Trade => 6,
            Self::Alliance => 8,
        }
    }

    /// Whether both are the same sort of treaty, whatever the amount.
    #[must_use]
    pub const fn alike(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Peace, Self::Peace)
                | (Self::Alliance, Self::Alliance)
                | (Self::Trade, Self::Trade)
                | (Self::Passage, Self::Passage)
                | (Self::Tribute(_), Self::Tribute(_))
        )
    }
}

/// A treaty in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pact {
    pub kind: PactKind,
    pub one: PlayerId,
    pub other: PlayerId,
    pub turns_left: u32,
    /// Only the two players know of it.
    pub secret: bool,
}

impl Pact {
    /// Whether it binds this player.
    #[must_use]
    pub fn binds(&self, player: PlayerId) -> bool {
        self.one == player || self.other == player
    }

    /// Whether it is between these two, in any order.
    #[must_use]
    pub fn between(&self, one: PlayerId, other: PlayerId) -> bool {
        one != other && self.binds(one) && self.binds(other)
    }

    /// The other side for one of the two players.
    #[must_use]
    pub fn partner(&self, player: PlayerId) -> PlayerId {
        if self.one == player { self.other } else { self.one }
    }
}

/// A treaty that one player proposes to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Offer {
    pub by: PlayerId,
    pub to: PlayerId,
    pub kind: PactKind,
    /// For tribute: who pays.
    pub payer: PlayerId,
    pub secret: bool,
}

impl Offer {
    /// Whether it can be signed: both hold land and have no treaty of this sort yet.
    #[must_use]
    pub fn stands(&self, game: &Game) -> bool {
        let alive = |player| game.held_by(player).next().is_some();
        let have = |pact: &Pact| pact.kind.alike(self.kind) && pact.between(self.by, self.to);
        self.by != self.to && alive(self.by) && alive(self.to) && !game.pacts.iter().any(have)
    }

    /// Puts it in force. An offer that no longer [stands](Self::stands) changes nothing.
    pub fn sign(&self, game: &mut Game) {
        if !self.stands(game) {
            return;
        }
        let other = if self.payer == self.by { self.to } else { self.by };
        game.pacts.push(Pact {
            kind: self.kind,
            one: self.payer,
            other,
            turns_left: self.kind.length(),
            secret: self.secret,
        });
    }
}
