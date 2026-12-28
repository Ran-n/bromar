/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.816006
+ Revised: 	2026/12/28 14:04:48.615750
*/

//! Turns places on the map into places in the scene, whose middle is the middle of the map.

use bevy::prelude::*;
use bromar_world::{Atlas, RegionId};

/// The scene's place of a dot.
#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
pub fn in_scene(atlas: &Atlas, (column, row): (f32, f32)) -> Vec2 {
    Vec2::new(column - atlas.width as f32 / 2.0, atlas.height as f32 / 2.0 - row)
}

/// The region at a place in the scene.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a map is a few thousand dots wide, and outside of it there is no land"
)]
pub fn region_at(atlas: &Atlas, at: Vec2) -> Option<RegionId> {
    let (column, row) = (at.x + atlas.width as f32 / 2.0, atlas.height as f32 / 2.0 - at.y);
    (column >= 0.0 && row >= 0.0).then(|| atlas.at(column as usize, row as usize)).flatten()
}

/// Where the flag of a region stands.
pub fn seat(atlas: &Atlas, region: RegionId) -> Vec2 {
    in_scene(atlas, atlas.seats[region.index()])
}

/// A bent way between two flags.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    from: Vec2,
    bend: Vec2,
    to: Vec2,
}

impl Way {
    /// The ways to draw for one march: two when it leaves the map at one side and comes back at
    /// the other.
    pub fn between(atlas: &Atlas, from: RegionId, to: RegionId) -> Vec<Self> {
        #[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
        let wide = atlas.width as f32;
        let (from, to) = (seat(atlas, from), seat(atlas, to));
        let across = to.x - from.x;
        if across.abs() < wide / 2.0 {
            return vec![Self::bent(from, to)];
        }
        let round = Vec2::X * wide * across.signum();
        vec![Self::bent(from, to - round), Self::bent(from + round, to)]
    }

    /// The ways of a longer march, region by region.
    pub fn through(atlas: &Atlas, route: &[RegionId]) -> Vec<Vec<Self>> {
        route.windows(2).map(|hop| Self::between(atlas, hop[0], hop[1])).collect()
    }

    fn bent(from: Vec2, to: Vec2) -> Self {
        let bend = (from + to) / 2.0 + Vec2::Y * from.distance(to) * 0.22;
        Self { from, bend, to }
    }

    /// A point on it, with 0 at its start and 1 at its end.
    pub fn at(&self, part: f32) -> Vec2 {
        let (one, two) = (self.from.lerp(self.bend, part), self.bend.lerp(self.to, part));
        one.lerp(two, part)
    }

    pub fn length(&self) -> f32 {
        self.from.distance(self.to)
    }
}
