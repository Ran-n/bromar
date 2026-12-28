/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.475301
+ Revised: 	2026/12/28 16:33:17.089869
*/

//! What happened in a turn, in the order it happened.

use crate::game::PlayerId;
use crate::orders::March;
use crate::pact::Pact;
use crate::tactic::{Stance, Tactic};
use bromar_world::RegionId;
use serde::{Deserialize, Serialize};

/// How a fight was fought, as far as anybody chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clash {
    pub tactic: Option<Tactic>,
    pub stance: Option<Stance>,
}

/// One thing that happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A player attacked another in spite of a treaty.
    Betrayed {
        by: PlayerId,
        of: PlayerId,
    },
    Marched {
        player: PlayerId,
        march: March,
    },
    /// Two armies met on the border between two regions. The numbers are those before they met.
    Met {
        one: (PlayerId, March),
        other: (PlayerId, March),
    },
    /// A region changed hands. Without a loser it was free land.
    Taken {
        region: RegionId,
        by: PlayerId,
        from: Option<PlayerId>,
        left: u32,
        #[serde(default)]
        how: Clash,
    },
    /// An attack failed.
    Held {
        region: RegionId,
        owner: Option<PlayerId>,
        against: Vec<PlayerId>,
        left: u32,
        #[serde(default)]
        how: Clash,
    },
    Built {
        player: PlayerId,
        region: RegionId,
    },
    /// A farm or a mine was finished.
    Improved {
        player: PlayerId,
        region: RegionId,
    },
    /// Hungry soldiers went home.
    Deserted {
        player: PlayerId,
        troops: u32,
    },
    PactEnded(Pact),
    /// A player gave up, and all the land went to the master of the world.
    Surrendered {
        player: PlayerId,
        to: PlayerId,
    },
    /// A player lost the last region.
    Fallen(PlayerId),
    Won(Vec<PlayerId>),
}

impl Event {
    /// Whether a player learns of it. `seen` tells which regions the player saw during the turn.
    #[must_use]
    pub fn reaches(&self, player: PlayerId, seen: &[bool]) -> bool {
        let sees = |region: &RegionId| seen[region.index()];
        match self {
            Self::Betrayed { .. } | Self::Surrendered { .. } | Self::Fallen(_) | Self::Won(_) => {
                true
            }
            Self::Marched { player: who, march } => {
                *who == player || (sees(&march.from) && sees(&march.to))
            }
            Self::Met { one, other } => {
                one.0 == player || other.0 == player || (sees(&one.1.from) && sees(&one.1.to))
            }
            Self::Taken { region, by, from, .. } => {
                *by == player || *from == Some(player) || sees(region)
            }
            Self::Held { region, owner, against, .. } => {
                *owner == Some(player) || against.contains(&player) || sees(region)
            }
            Self::Built { player: who, region } | Self::Improved { player: who, region } => {
                *who == player || sees(region)
            }
            Self::Deserted { player: who, .. } => *who == player,
            Self::PactEnded(pact) => pact.binds(player) || !pact.secret,
        }
    }
}
