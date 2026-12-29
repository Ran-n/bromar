/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.010221
+ Revised: 	2026/12/29 11:17:40.588696
*/

//! The drawn map: which region every dot belongs to, and what follows from that.
//!
//! The file is made by `bromar-atlas`; `drawing` says what is in it.

use crate::drawing::{Drawing, to_bytes};
use crate::{RegionId, World};
use std::collections::VecDeque;

/// The mark of a dot without land.
pub const SEA: u8 = u8::MAX;

/// Dots of common border below which two regions only touch at a corner.
const SHORTEST_BORDER: u32 = 22;

type Lanes = Vec<(RegionId, RegionId)>;

/// The map and all it tells.
#[derive(Clone, Debug)]
pub struct Atlas {
    /// How it is divided.
    pub world: World,
    pub width: usize,
    pub height: usize,
    /// The region of every dot, row by row, or [`SEA`].
    pub dots: Vec<u8>,
    /// Where the flag of each region stands, in dots from the top left.
    pub seats: Vec<(f32, f32)>,
    neighbours: Vec<Vec<RegionId>>,
    lanes: Lanes,
}

impl Atlas {
    /// The map of a world, as it comes with the game.
    #[must_use]
    pub fn of(world: World) -> Self {
        let bytes: &[u8] = match world {
            World::Few => include_bytes!("../../../../assets/map/few.bin"),
            World::More => include_bytes!("../../../../assets/map/more.bin"),
            World::Many => include_bytes!("../../../../assets/map/many.bin"),
        };
        let Drawing { width, height, dots } = Drawing::from_bytes(bytes);
        Self::from_dots(world, (width, height), dots)
    }

    /// Works out seats and neighbours.
    #[must_use]
    pub fn from_dots(world: World, (width, height): (usize, usize), dots: Vec<u8>) -> Self {
        let mut lanes = lanes(world);
        let borders = borders(world, width, &dots);
        let neighbours = neighbours(world, &borders, &lanes);
        // Who can walk over needs no ship.
        lanes.retain(|(one, other)| !share_land(world, &borders, (*one, *other)));
        let seats = seats(world.list().len(), width, &dots);
        Self { world, width, height, dots, seats, neighbours, lanes }
    }

    /// The map as the bytes of its file.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        to_bytes((self.width, self.height), &self.dots)
    }

    /// The regions that can be reached from one in a single march, by land or by sea lane.
    #[must_use]
    pub fn around(&self, region: RegionId) -> &[RegionId] {
        &self.neighbours[region.index()]
    }

    /// Whether two regions lie next to each other.
    #[must_use]
    pub fn touch(&self, one: RegionId, other: RegionId) -> bool {
        self.around(one).contains(&other)
    }

    /// The regions joined only over water.
    #[must_use]
    pub fn lanes(&self) -> &[(RegionId, RegionId)] {
        &self.lanes
    }

    /// Whether one comes from one region to the other only over the sea.
    #[must_use]
    pub fn by_sea(&self, one: RegionId, other: RegionId) -> bool {
        self.lanes.contains(&(one, other)) || self.lanes.contains(&(other, one))
    }

    /// The region at a dot, if there is land.
    #[must_use]
    pub fn at(&self, column: usize, row: usize) -> Option<RegionId> {
        if column >= self.width || row >= self.height {
            return None;
        }
        Some(self.dots[row * self.width + column])
            .filter(|dot| *dot != SEA)
            .map(|dot| self.world.region(dot))
    }

    /// How many marches every region is from the nearest of the given ones.
    #[must_use]
    pub fn steps_from(&self, starts: &[RegionId]) -> Vec<u32> {
        let mut steps = vec![u32::MAX; self.seats.len()];
        let mut seen = vec![false; self.seats.len()];
        for start in starts {
            steps[start.index()] = 0;
            seen[start.index()] = true;
        }
        let mut line: VecDeque<_> = starts.iter().copied().collect();
        while let Some(here) = line.pop_front() {
            for next in self.around(here).iter().filter(|next| !seen[next.index()]) {
                steps[next.index()] = steps[here.index()] + 1;
                line.push_back(*next);
            }
            self.around(here).iter().for_each(|next| seen[next.index()] = true);
        }
        steps
    }
}

fn lanes(world: World) -> Lanes {
    let find = |key| world.find(key).unwrap_or_else(|| panic!("no region is called {key}"));
    world.sea_lanes().iter().map(|(one, other)| (find(one), find(other))).collect()
}

/// Dots of common border of every two regions, the one with the lower number first.
fn borders(world: World, width: usize, dots: &[u8]) -> Vec<u32> {
    let count = world.list().len();
    let mut borders = vec![0_u32; count * count];
    let mut meet = |one: u8, other: u8| {
        if one != other && one != SEA && other != SEA {
            borders[usize::from(one.min(other)) * count + usize::from(one.max(other))] += 1;
        }
    };
    for row in dots.chunks_exact(width) {
        row.windows(2).for_each(|pair| meet(pair[0], pair[1]));
    }
    dots.iter().zip(&dots[width..]).for_each(|(above, below)| meet(*above, *below));
    borders
}

/// Whether two regions have a common border that armies can cross.
fn share_land(world: World, borders: &[u32], (one, other): (RegionId, RegionId)) -> bool {
    let row = one.min(other).index() * world.list().len();
    borders[row + one.max(other).index()] >= SHORTEST_BORDER
}

fn neighbours(world: World, borders: &[u32], lanes: &Lanes) -> Vec<Vec<RegionId>> {
    let joined = |one: RegionId, other: RegionId| {
        share_land(world, borders, (one, other))
            || lanes.contains(&(one, other))
            || lanes.contains(&(other, one))
    };
    world
        .regions()
        .map(|one| world.regions().filter(|other| *other != one && joined(one, *other)).collect())
        .collect()
}

/// The middle of the largest square that fits in each region: a good place for a flag.
#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
fn seats(count: usize, width: usize, dots: &[u8]) -> Vec<(f32, f32)> {
    let mut best = vec![(0_u32, 0_usize); count];
    let mut side = vec![0_u32; dots.len()];
    for at in 0..dots.len() {
        let near = |back: usize| {
            let same = at >= back && dots[at - back] == dots[at];
            if same { side[at - back] } else { 0 }
        };
        side[at] = near(1).min(near(width)).min(near(width + 1)) + 1;
        if dots[at] != SEA && side[at] > best[usize::from(dots[at])].0 {
            best[usize::from(dots[at])] = (side[at], at);
        }
    }
    let seat = |(side, at): (u32, usize)| {
        let half = side as f32 / 2.0;
        ((at % width) as f32 - half, (at / width) as f32 - half)
    };
    best.into_iter().map(seat).collect()
}
