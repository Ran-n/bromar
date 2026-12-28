/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:09:12.388061
+ Revised: 	2026/12/28 14:09:12.388061
*/

//! How an army attacks and how land is defended. Each way beats one and loses to another, and
//! everybody hears what was used, so a player can learn what another tends to do.

use crate::game::{Game, PlayerId};
use serde::{Deserialize, Serialize};

/// How an army attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tactic {
    /// Straight at them. It beats a sortie and breaks on a shield wall.
    Charge,
    /// Round their side. It beats a shield wall and walks into an ambush.
    Flank,
    /// Slowly, from a camp. It starves out an ambush and is broken up by a sortie.
    Siege,
}

/// How land is defended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stance {
    Wall,
    Ambush,
    Sortie,
}

impl Tactic {
    pub const ALL: [Self; 3] = [Self::Charge, Self::Flank, Self::Siege];

    /// The defence it is best against.
    #[must_use]
    pub const fn beats(self) -> Stance {
        match self {
            Self::Charge => Stance::Sortie,
            Self::Flank => Stance::Wall,
            Self::Siege => Stance::Ambush,
        }
    }

    /// The defence that is best against it.
    #[must_use]
    pub const fn beaten_by(self) -> Stance {
        match self {
            Self::Charge => Stance::Wall,
            Self::Flank => Stance::Ambush,
            Self::Siege => Stance::Sortie,
        }
    }
}

impl Stance {
    pub const ALL: [Self; 3] = [Self::Wall, Self::Ambush, Self::Sortie];

    /// The attack that is best against it.
    #[must_use]
    pub const fn beaten_by(self) -> Tactic {
        match self {
            Self::Wall => Tactic::Flank,
            Self::Ambush => Tactic::Siege,
            Self::Sortie => Tactic::Charge,
        }
    }
}

/// How a player fought last. Everybody hears of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Habit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Tactic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defence: Option<Stance>,
}

impl Game {
    #[must_use]
    pub fn habit(&self, player: PlayerId) -> Habit {
        self.habits.get(player.index()).copied().unwrap_or_default()
    }

    pub(crate) fn habit_mut(&mut self, player: PlayerId) -> &mut Habit {
        self.habits.resize(self.stores.len(), Habit::default());
        &mut self.habits[player.index()]
    }
}
