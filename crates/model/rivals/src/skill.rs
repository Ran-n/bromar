/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:07.115740
+ Revised: 	2026/12/28 00:59:07.115740
*/

//! How well rivals play. They never see or get more than the person does.

use serde::{Deserialize, Serialize};

/// How well rivals play.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Skill {
    /// They leave others in peace at first, attack only when very sure and waste their gold.
    Gentle,
    #[default]
    Fair,
    /// They send every soldier where it counts and stand up to whoever is winning.
    Fierce,
}

impl Skill {
    /// Every skill, the easiest first.
    pub const ALL: [Self; 3] = [Self::Gentle, Self::Fair, Self::Fierce];

    /// The first turn in which they attack other players.
    pub(crate) const fn patience(self) -> u32 {
        match self {
            Self::Gentle => 10,
            Self::Fair | Self::Fierce => 1,
        }
    }

    /// More soldiers that they want for an attack on a player than their character asks.
    pub(crate) const fn doubt(self) -> u32 {
        match self {
            Self::Gentle => 4,
            Self::Fair | Self::Fierce => 0,
        }
    }

    /// The part of their gold, in tenths, that they use.
    pub(crate) const fn thrift(self) -> u32 {
        match self {
            Self::Gentle => 5,
            Self::Fair | Self::Fierce => 10,
        }
    }
}
