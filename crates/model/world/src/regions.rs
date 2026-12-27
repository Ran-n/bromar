/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.076295
+ Revised: 	2026/12/27 21:30:49.076295
*/

//! The list of regions. Its order is the numbering used on the drawn map, so after changing a
//! place here the map has to be made again with `bromar-atlas`.

use Terrain::{Mountains, Open, Wild};

/// Number of a region, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(pub u8);

impl RegionId {
    /// Every region, in order.
    pub fn all() -> impl DoubleEndedIterator<Item = Self> + ExactSizeIterator + Clone {
        #[expect(clippy::cast_possible_truncation, reason = "far fewer than 255 regions")]
        (0..REGIONS.len() as u8).map(Self)
    }

    /// Its place in lists that hold one entry for each region.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// What is known about it from the start.
    #[must_use]
    pub fn region(self) -> &'static Region {
        &REGIONS[self.index()]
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
#[derive(Clone, Copy, Debug)]
pub struct Region {
    /// The name used in code and tests. What players read is in `bromar-language`.
    pub key: &'static str,
    pub terrain: Terrain,
    /// Food it gives every turn.
    pub food: u32,
    /// Gold it gives every turn.
    pub gold: u32,
    /// Points, as longitude and latitude, whose surroundings make up the region.
    pub around: &'static [(f32, f32)],
}

const fn region(
    key: &'static str,
    terrain: Terrain,
    (food, gold): (u32, u32),
    around: &'static [(f32, f32)],
) -> Region {
    Region { key, terrain, food, gold, around }
}

/// Every region.
#[rustfmt::skip]
pub const REGIONS: [Region; 41] = [
    region("alaska", Mountains, (2, 3), &[(-152.0, 64.0), (-134.0, 63.0)]),
    region("hudson", Wild, (2, 3), &[(-112.0, 60.0), (-96.0, 62.0), (-90.0, 72.0), (-112.0, 70.0)]),
    region("labrador", Wild, (3, 2), &[(-76.0, 52.0), (-64.0, 50.0), (-74.0, 68.0)]),
    region("greenland", Mountains, (1, 2), &[(-42.0, 72.0), (-42.0, 80.0), (-46.0, 63.0)]),
    region("pacific-coast", Mountains, (3, 4), &[(-120.0, 47.0), (-116.0, 38.0)]),
    region("great-plains", Open, (6, 2), &[(-100.0, 45.0), (-98.0, 35.0)]),
    region("appalachia", Wild, (4, 5), &[(-82.0, 41.0), (-82.0, 33.0), (-72.0, 43.0)]),
    region("mexico", Mountains, (3, 3), &[(-104.0, 25.0), (-97.0, 18.0)]),
    region("caribbean", Wild, (3, 4), &[(-86.0, 13.0), (-79.0, 21.0), (-70.0, 19.0)]),
    region("andes", Mountains, (2, 5), &[(-75.0, 5.0), (-77.0, -7.0), (-70.0, -16.0)]),
    region("amazon", Wild, (4, 2), &[(-62.0, 4.0), (-60.0, -6.0), (-51.0, -4.0)]),
    region("brazil", Open, (5, 4), &[(-41.0, -8.0), (-46.0, -19.0), (-52.0, -17.0)]),
    region("pampas", Open, (6, 2), &[(-62.0, -28.0), (-65.0, -40.0), (-53.0, -29.0), (-70.0, -50.0)]),
    region("isles", Open, (3, 5), &[(-3.0, 54.0), (-8.0, 53.0), (-18.0, 65.0)]),
    region("iberia", Mountains, (3, 4), &[(-4.0, 40.0), (-8.0, 42.8), (-2.0, 42.0)]),
    region("gaul", Open, (5, 4), &[(2.0, 46.5), (-2.0, 48.0), (5.0, 50.5)]),
    region("scandinavia", Wild, (2, 4), &[(14.0, 62.0), (26.0, 65.0), (16.0, 78.0)]),
    region("italy", Mountains, (3, 5), &[(11.0, 44.0), (13.0, 42.0), (15.5, 39.0), (9.0, 41.0)]),
    region("danube", Open, (5, 3), &[(15.0, 51.0), (21.0, 46.0), (22.0, 40.0), (25.0, 35.5)]),
    region("steppe", Open, (6, 2), &[(32.0, 50.0), (38.0, 57.0), (28.0, 56.0), (45.0, 46.0)]),
    region("maghreb", Mountains, (2, 3), &[(-6.0, 32.0), (5.0, 31.0), (-9.0, 25.0)]),
    region("nile", Open, (6, 3), &[(17.0, 27.0), (30.0, 26.0), (31.0, 15.0)]),
    region("guinea", Wild, (4, 4), &[(-9.0, 13.0), (3.0, 12.0), (11.0, 11.0)]),
    region("congo", Wild, (4, 3), &[(20.0, 6.0), (20.0, -5.0), (16.0, -13.0)]),
    region("rift", Mountains, (3, 3), &[(41.0, 8.0), (36.0, -4.0), (36.0, -13.0)]),
    region("cape", Open, (3, 5), &[(22.0, -28.0), (30.0, -22.0), (47.0, -19.0)]),
    region("anatolia", Mountains, (3, 4), &[(33.0, 39.0), (43.0, 40.0), (38.0, 34.0)]),
    region("arabia", Open, (1, 6), &[(44.0, 24.0), (52.0, 20.0)]),
    region("persia", Mountains, (3, 4), &[(52.0, 33.0), (64.0, 32.0)]),
    region("turan", Open, (3, 3), &[(60.0, 45.0), (72.0, 44.0), (66.0, 50.0)]),
    region("siberia", Wild, (2, 4), &[(64.0, 62.0), (85.0, 60.0), (102.0, 64.0), (100.0, 74.0)]),
    region("kamchatka", Mountains, (2, 3), &[(128.0, 64.0), (150.0, 65.0), (170.0, 66.0), (133.0, 53.0)]),
    region("mongolia", Open, (3, 3), &[(88.0, 43.0), (103.0, 47.0), (118.0, 48.0)]),
    region("china", Open, (6, 5), &[(88.0, 32.0), (106.0, 32.0), (115.0, 36.0), (113.0, 27.0)]),
    region("india", Open, (6, 4), &[(75.0, 26.0), (78.0, 16.0), (88.0, 24.0)]),
    region("indochina", Wild, (5, 3), &[(97.0, 20.0), (104.0, 15.0), (102.0, 4.0)]),
    region("nippon", Mountains, (3, 5), &[(137.0, 36.0), (127.0, 38.0), (142.0, 44.0), (126.0, 45.0)]),
    region("spice-islands", Wild, (4, 4), &[(102.0, -2.0), (114.0, 0.0), (121.0, -3.0), (122.0, 12.0)]),
    region("papua", Mountains, (3, 2), &[(138.0, -4.0), (147.0, -7.0)]),
    region("outback", Open, (2, 5), &[(122.0, -25.0), (133.0, -20.0)]),
    region("coral-coast", Open, (5, 3), &[(145.0, -24.0), (145.0, -36.0), (172.0, -42.0)]),
];

/// Regions joined over water, by their keys.
pub const SEA_LANES: [(&str, &str); 21] = [
    ("alaska", "kamchatka"),
    ("greenland", "labrador"),
    ("greenland", "isles"),
    ("isles", "gaul"),
    ("isles", "scandinavia"),
    ("iberia", "maghreb"),
    ("italy", "maghreb"),
    ("brazil", "guinea"),
    ("arabia", "rift"),
    ("danube", "anatolia"),
    ("arabia", "india"),
    ("appalachia", "caribbean"),
    ("caribbean", "andes"),
    ("scandinavia", "danube"),
    ("italy", "nile"),
    ("nippon", "kamchatka"),
    ("indochina", "spice-islands"),
    ("spice-islands", "papua"),
    ("spice-islands", "outback"),
    ("papua", "coral-coast"),
    ("nippon", "spice-islands"),
];
