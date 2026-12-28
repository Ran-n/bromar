/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:41.846659
+ Revised: 	2026/12/28 16:00:21.259648
*/

//! The three ways to colour the map, each light and dark. `map.wgsl` has the other colours.

use crate::ground::Rgb;
use bromar_storage::Look;

/// How the map is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
    pub look: Look,
    pub dark: bool,
}

impl Brush {
    /// The colour of water far from any land.
    pub const fn open_sea(self) -> Rgb {
        match (self.look, self.dark) {
            (Look::Painted, false) => [66.0, 106.0, 124.0],
            (Look::Painted, true) => [55.0, 89.0, 104.0],
            (Look::OldAtlas, false) => [228.0, 211.0, 172.0],
            (Look::OldAtlas, true) => [104.0, 90.0, 66.0],
            (Look::WarRoom, false) => [203.0, 215.0, 224.0],
            (Look::WarRoom, true) => [16.0, 24.0, 34.0],
        }
    }
}
