//! Regions, and the worlds they make up.

use crate::{few, many, more};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How finely the world is divided. It is always the whole world.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum World {
    #[default]
    Few,
    More,
    Many,
}

/// Numbers that belong to each world.
const ROOM: u16 = 1000;

impl World {
    /// Every division, the coarsest first.
    pub const ALL: [Self; 3] = [Self::Few, Self::More, Self::Many];

    /// The short name it is saved as.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Few => "few",
            Self::More => "more",
            Self::Many => "many",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|world| world.code() == code)
    }

    /// What is known about its regions, in order.
    #[must_use]
    pub fn list(self) -> &'static [Region] {
        match self {
            Self::Few => few::REGIONS,
            Self::More => &more::REGIONS,
            Self::Many => many::REGIONS,
        }
    }

    /// Regions joined over water, by their keys.
    #[must_use]
    pub fn sea_lanes(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Few => few::SEA_LANES,
            Self::More => &more::SEA_LANES,
            Self::Many => many::SEA_LANES,
        }
    }

    /// The region at a place in the lists that hold one entry for each.
    #[must_use]
    pub const fn region(self, index: u8) -> RegionId {
        RegionId(self as u16 * ROOM + index as u16)
    }

    /// Every region, in order.
    pub fn regions(self) -> impl DoubleEndedIterator<Item = RegionId> + ExactSizeIterator + Clone {
        #[expect(clippy::cast_possible_truncation, reason = "far fewer than 255 regions")]
        (0..self.list().len() as u8).map(move |index| self.region(index))
    }

    /// The region with this key.
    #[must_use]
    pub fn find(self, key: &str) -> Option<RegionId> {
        self.regions().find(|region| region.region().key == key)
    }
}

/// One region of one world. It is made with [`World::region`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(u16);

impl RegionId {
    /// Its place in lists that hold one entry for each region of its world.
    #[must_use]
    pub const fn index(self) -> usize {
        (self.0 % ROOM) as usize
    }

    /// The world it belongs to.
    #[must_use]
    pub const fn world(self) -> World {
        match self.0 / ROOM {
            0 => World::Few,
            1 => World::More,
            _ => World::Many,
        }
    }

    /// What is known about it from the start.
    #[must_use]
    pub fn region(self) -> &'static Region {
        &self.world().list()[self.index()]
    }
}

/// Saved games call a region by its world and key, such as `few/iberia`, so that they still fit
/// when the lists are put in another order.
impl Serialize for RegionId {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.collect_str(&format_args!("{}/{}", self.world().code(), self.region().key))
    }
}

impl<'de> Deserialize<'de> for RegionId {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let name = String::deserialize(from)?;
        let found =
            name.split_once('/').and_then(|(world, key)| World::from_code(world)?.find(key));
        found.ok_or_else(|| D::Error::custom(format!("there is no region {name}")))
    }
}

/// How hard a region is to storm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Open,
    /// Forest, jungle or marsh.
    Wild,
    Mountains,
}

/// A region as the world made it.
#[derive(Clone, Debug)]
pub struct Region {
    /// The name used in code and in saved games. What players read is in `bromar-language`.
    pub key: &'static str,
    pub terrain: Terrain,
    /// Food it gives every turn.
    pub food: u32,
    /// Gold it gives every turn.
    pub gold: u32,
    /// Points, as longitude and latitude, whose surroundings make up the region.
    pub around: std::borrow::Cow<'static, [(f32, f32)]>,
}

pub const fn region(
    key: &'static str,
    terrain: Terrain,
    (food, gold): (u32, u32),
    around: &'static [(f32, f32)],
) -> Region {
    Region { key, terrain, food, gold, around: std::borrow::Cow::Borrowed(around) }
}
