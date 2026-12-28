/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:07.115740
+ Revised: 	2026/12/28 15:01:49.678534
*/

//! How well rivals play. They never see or get more than the person does.

use crate::temper::Temper;
use bromar_rules::{Game, PlayerId, Stance, Tactic};
use bromar_steward::{stance_against, tactic_against};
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

    /// How `me` attacks `foe`: always in the same way, in answer to what the other did last, or in
    /// answer to somebody who thinks like that.
    pub(crate) fn tactic(self, world: &Game, (me, foe): (PlayerId, PlayerId)) -> Tactic {
        match (self, world.habit(me).attack) {
            (Self::Gentle, _) => Temper::of(me).tactic(),
            (Self::Fierce, Some(last)) => last.beaten_by().beaten_by(),
            _ => tactic_against(world, foe),
        }
    }

    /// How `me` defends against `foe`, chosen in the same way.
    pub(crate) fn stance(self, world: &Game, (me, foe): (PlayerId, PlayerId)) -> Stance {
        match (self, world.habit(me).defence) {
            (Self::Gentle, _) => Temper::of(me).stance(),
            (Self::Fierce, Some(last)) => last.beaten_by().beaten_by(),
            _ => stance_against(world, foe),
        }
    }
}
