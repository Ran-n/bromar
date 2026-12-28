/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:12:55.864117
+ Revised: 	2026/12/28 14:12:55.864117
*/

//! Soldiers of three kinds. Each is strong against one other, and what costs more gold eats no
//! more food.

use crate::pace;
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Sub, SubAssign};

/// A kind of soldier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Cheap, and strong against riders.
    Foot,
    /// Strong on open land, and against siege engines.
    Riders,
    /// Strong against foot soldiers, and each one takes a defender's place on the walls away.
    Engines,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Foot, Self::Riders, Self::Engines];

    /// The kind it is strong against.
    #[must_use]
    pub const fn beats(self) -> Self {
        match self {
            Self::Foot => Self::Riders,
            Self::Riders => Self::Engines,
            Self::Engines => Self::Foot,
        }
    }

    /// The kind that is strong against it.
    #[must_use]
    pub const fn beaten_by(self) -> Self {
        self.beats().beats()
    }

    /// Gold for one.
    #[must_use]
    pub const fn price(self) -> u32 {
        pace::PRICES[self as usize]
    }
}

/// The land under a fight, as far as it matters to riders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    Open,
    /// Forest, marsh or mountains.
    Rough,
}

/// How many soldiers of each kind there are.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(from = "Written", into = "Written")]
pub struct Army([u32; 3]);

/// An army in a file: only a number when all are foot soldiers, as before there were others.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Written {
    Foot(u32),
    Kinds([u32; 3]),
}

impl From<Written> for Army {
    fn from(written: Written) -> Self {
        match written {
            Written::Foot(foot) => Self::foot(foot),
            Written::Kinds(kinds) => Self(kinds),
        }
    }
}

impl From<Army> for Written {
    fn from(army: Army) -> Self {
        match army.0 {
            [foot, 0, 0] => Self::Foot(foot),
            kinds => Self::Kinds(kinds),
        }
    }
}

impl From<u32> for Army {
    fn from(foot: u32) -> Self {
        Self::foot(foot)
    }
}

impl Army {
    pub const NONE: Self = Self([0; 3]);

    #[must_use]
    pub const fn foot(count: u32) -> Self {
        Self([count, 0, 0])
    }

    #[must_use]
    pub const fn new([foot, riders, engines]: [u32; 3]) -> Self {
        Self([foot, riders, engines])
    }

    /// Soldiers of one kind.
    #[must_use]
    pub const fn of(kind: Kind, count: u32) -> Self {
        let mut army = Self::NONE;
        army.0[kind as usize] = count;
        army
    }

    #[must_use]
    pub const fn get(self, kind: Kind) -> u32 {
        self.0[kind as usize]
    }

    /// The same army with another number of one kind.
    #[must_use]
    pub const fn with(mut self, kind: Kind, count: u32) -> Self {
        self.0[kind as usize] = count;
        self
    }

    /// All soldiers together.
    #[must_use]
    pub const fn count(self) -> u32 {
        self.0[0].saturating_add(self.0[1]).saturating_add(self.0[2])
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.count() == 0
    }

    /// Gold to raise it.
    #[must_use]
    pub fn price(self) -> u32 {
        Kind::ALL.iter().map(|kind| self.get(*kind).saturating_mul(kind.price())).sum()
    }

    /// The strength of these soldiers against others, in hundredths of a plain soldier. Riders are
    /// no better than others on rough land.
    #[must_use]
    pub fn strength(self, against: Self, land: Footing) -> u32 {
        let all = against.count();
        let each = |kind: Kind| {
            let prey = against.get(kind.beats()).saturating_mul(pace::PREY).checked_div(all);
            let base = match (kind, land) {
                (Kind::Riders, Footing::Rough) => pace::STRENGTH[Kind::Foot as usize],
                _ => pace::STRENGTH[kind as usize],
            };
            base + prey.unwrap_or(0)
        };
        Kind::ALL.iter().map(|kind| self.get(*kind).saturating_mul(each(*kind))).sum()
    }

    /// How many plain soldiers it is worth when nobody knows whom it will meet.
    #[must_use]
    pub fn worth(self) -> u32 {
        self.strength(Self::NONE, Footing::Open).div_ceil(100)
    }

    /// The army once one soldier went home, the cheapest first.
    #[must_use]
    pub fn less_one(self) -> Self {
        let leaves = Kind::ALL.into_iter().find(|kind| self.get(*kind) > 0);
        leaves.map_or(self, |kind| self - Self::of(kind, 1))
    }

    /// No more of any kind than another army has.
    #[must_use]
    pub fn within(self, most: Self) -> Self {
        Self([0, 1, 2].map(|kind| self.0[kind].min(most.0[kind])))
    }

    /// This many of its soldiers, of each kind as large a part. What does not divide evenly are
    /// foot soldiers first.
    #[must_use]
    pub fn part(self, count: u32) -> Self {
        let all = self.count();
        if count >= all {
            return self;
        }
        let share = |have: u32| {
            let share = u64::from(have) * u64::from(count) / u64::from(all);
            u32::try_from(share).unwrap_or(have)
        };
        let mut part = self.0.map(share);
        let mut missing = count - part.iter().sum::<u32>();
        for (part, have) in part.iter_mut().zip(self.0) {
            let more = missing.min(have - *part);
            *part += more;
            missing -= more;
        }
        Self(part)
    }
}

impl Add for Army {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self([0, 1, 2].map(|kind| self.0[kind].saturating_add(other.0[kind])))
    }
}

impl AddAssign for Army {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

/// Never below nothing.
impl Sub for Army {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self([0, 1, 2].map(|kind| self.0[kind].saturating_sub(other.0[kind])))
    }
}

impl SubAssign for Army {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl std::iter::Sum for Army {
    fn sum<I: Iterator<Item = Self>>(armies: I) -> Self {
        armies.fold(Self::NONE, Add::add)
    }
}
