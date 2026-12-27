/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.354648
+ Revised: 	2026/12/27 21:30:48.354648
*/

//! What sets one rival apart from another.

use bromar_rules::PlayerId;

/// The character of a rival.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temper {
    /// Attacks with little to spare and does not care for peace.
    Bold,
    /// Keeps its word, whatever it could gain.
    Loyal,
    /// Likes to deal, and breaks its word when that pays.
    Sly,
    /// Defends itself well before it goes further.
    Careful,
}

impl Temper {
    /// The character of a player's rival. They differ as far as there are enough of them.
    #[must_use]
    pub const fn of(player: PlayerId) -> Self {
        match player.0 % 4 {
            1 => Self::Bold,
            2 => Self::Loyal,
            3 => Self::Sly,
            _ => Self::Careful,
        }
    }

    /// Soldiers it wants to have beyond what it takes to win a fight against a player.
    pub(crate) const fn margin(self) -> u32 {
        match self {
            Self::Bold => 1,
            Self::Loyal | Self::Sly => 3,
            Self::Careful => 5,
        }
    }

    /// How gladly it signs, before it looks at anything else.
    pub(crate) const fn warmth(self) -> i32 {
        match self {
            Self::Bold => -1,
            Self::Careful => 1,
            Self::Loyal | Self::Sly => 0,
        }
    }
}
