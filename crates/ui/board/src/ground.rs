/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.671697
+ Revised: 	2026/12/28 19:04:02.477383
*/

//! The map dot by dot: where borders, coasts and hills are. How it is drawn is in `map.wgsl`.

use bromar_world::{Atlas, Drawing, SEA, World};

/// Fine dots from a border that know of it. The lines along borders are narrower.
const REACH: isize = 5;
/// The way to a border that is farther than that, in fine dots.
const FARTHEST: f32 = 5.0;
/// How far shallow water reaches, in dots.
const SHALLOWS: usize = 11;

pub type Rgb = [f32; 3];

/// How a region looks now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    /// The colour of its holder.
    pub colour: Rgb,
    /// Regions of different holders have a strong line between them.
    pub holder: u8,
    /// Out of sight.
    pub dark: bool,
    pub outline: Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    None,
    /// The chosen region.
    Chosen,
    /// Soldiers can march there.
    InReach,
}

/// What never changes about the map. Hills and shallows are soft, so the small map is enough for
/// them; borders come from the fine one.
pub struct Ground {
    small: (usize, usize),
    fine: Drawing,
    /// Light and shade of the hills, around 1.
    shade: Vec<f32>,
    /// How near land is, from 0 to 1.
    near: Vec<f32>,
    /// For each fine dot the nearest other region or [`SEA`], and the way to it.
    beyond: Vec<(u8, f32)>,
}

impl Ground {
    pub fn new(atlas: &Atlas) -> Self {
        let width = atlas.width;
        let shade = by_all_hands(atlas.dots.len(), |at| shade(at % width, at / width));
        let near = near_land(&atlas.dots, width);
        let fine = Drawing::fine(atlas.world);
        let beyond = beyond(&fine.dots, fine.width);
        Self { small: (width, atlas.height), fine, shade, near, beyond }
    }

    /// Divides the same land in another way.
    pub fn divide(&mut self, world: World) {
        self.fine = Drawing::fine(world);
        self.beyond = beyond(&self.fine.dots, self.fine.width);
    }

    /// The size of [`relief`](Self::relief).
    pub const fn small(&self) -> (usize, usize) {
        self.small
    }

    /// The size of [`marks`](Self::marks) and [`ways`](Self::ways).
    pub const fn fine(&self) -> (usize, usize) {
        (self.fine.width, self.fine.height)
    }

    /// For each fine dot its region and the nearest other one.
    pub fn marks(&self) -> Vec<u8> {
        let all = self.fine.dots.iter().zip(&self.beyond);
        all.flat_map(|(dot, (other, _))| [*dot, *other]).collect()
    }

    /// For each fine dot the way to the nearest other region.
    pub fn ways(&self) -> Vec<u8> {
        self.beyond.iter().map(|(_, away)| byte(away / FARTHEST)).collect()
    }

    /// For each small dot how near land is, and the light on it.
    pub fn relief(&self) -> Vec<u8> {
        let all = self.near.iter().zip(&self.shade);
        all.flat_map(|(near, shade)| [byte(*near), byte((shade - 0.4) / 1.2)]).collect()
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "kept to 0-255")]
fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Works out something for every dot on all processors.
fn by_all_hands<T: Copy + Default + Send>(long: usize, one: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let mut all = vec![T::default(); long];
    let hands = std::thread::available_parallelism().map_or(1, usize::from).min(8);
    let share = long.div_ceil(hands);
    let one = &one;
    std::thread::scope(|scope| {
        for (part, places) in all.chunks_mut(share).enumerate() {
            let numbered = (part * share..).zip(places);
            scope.spawn(move || numbered.for_each(|(at, place)| *place = one(at)));
        }
    });
    all
}

/// The nearest dot of another region, and how far the border to it is. Only dots at a border can
/// be the nearest one of somebody, so each of those tells the dots around it.
#[expect(clippy::cast_precision_loss, reason = "a few dots")]
fn beyond(dots: &[u8], width: usize) -> Vec<(u8, f32)> {
    let row = width.cast_signed();
    let steps: Vec<_> = (-REACH..=REACH)
        .flat_map(|down| (-REACH..=REACH).map(move |across| (across, down)))
        .map(|(x, y)| (y * row + x, ((x * x + y * y) as f32).sqrt() - 0.5))
        .filter(|(_, long)| *long < FARTHEST)
        .collect();
    let mut found: Vec<_> = dots.iter().map(|dot| (*dot, FARTHEST)).collect();
    for (at, dot) in dots.iter().enumerate() {
        let near = [at.checked_sub(1), Some(at + 1), at.checked_sub(width), Some(at + width)];
        let mut near = near.into_iter().flatten().filter_map(|at| dots.get(at));
        if near.all(|other| other == dot) {
            continue;
        }
        for (step, long) in &steps {
            let Some(to) = at.checked_add_signed(*step).filter(|to| *to < dots.len()) else {
                continue;
            };
            if dots[to] != *dot && *long < found[to].1 {
                found[to] = (*dot, *long);
            }
        }
    }
    found
}

/// Hills lit from the top left.
#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
fn shade(column: usize, row: usize) -> f32 {
    let (x, y) = (column as f32 / 68.0, row as f32 / 68.0);
    1.0 + (noise(x, y) - noise(x + 0.06, y + 0.06)) * 2.5
}

/// Blurs the land three times in both directions, which is close to a soft round brush.
#[expect(clippy::cast_precision_loss, reason = "a small number")]
fn near_land(dots: &[u8], width: usize) -> Vec<f32> {
    let mut field: Vec<f32> = dots.iter().map(|dot| f32::from(u8::from(*dot != SEA))).collect();
    let height = dots.len() / width;
    let share = 1.0 / (2 * SHALLOWS + 1) as f32;
    for _ in 0..3 {
        for (lines, long, step, next) in [(height, width, 1, width), (width, height, width, 1)] {
            for line in 0..lines {
                smear(&mut field, (line * next, step, long), share);
            }
        }
    }
    field.iter().map(|part| (part * 1.6).min(1.0)).collect()
}

/// Gives each dot of a line the average of those around it.
fn smear(field: &mut [f32], (start, step, long): (usize, usize, usize), share: f32) {
    let line: Vec<f32> = (0..long).map(|place| field[start + place * step]).collect();
    let mut sum: f32 = line[..SHALLOWS].iter().sum();
    for place in 0..long {
        sum += line.get(place + SHALLOWS).copied().unwrap_or(0.0);
        field[start + place * step] = sum * share;
        sum -= place.checked_sub(SHALLOWS).map_or(0.0, |gone| line[gone]);
    }
}

/// Smooth disorder between 0 and 1.
fn noise(x: f32, y: f32) -> f32 {
    let one = |size: f32| smooth(x * size, y * size);
    one(1.0) * 0.55 + one(2.1) * 0.28 + one(4.3) * 0.17
}

fn smooth(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |part: f32| part * part * (3.0 - 2.0 * part);
    let (across, down) = (ease(x - left), ease(y - top));
    let corner = |dx: f32, dy: f32| scatter(left + dx, top + dy);
    let row = |dy: f32| corner(0.0, dy) * (1.0 - across) + corner(1.0, dy) * across;
    row(0.0) * (1.0 - down) + row(1.0) * down
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "any number will do as long as it is always the same"
)]
fn scatter(x: f32, y: f32) -> f32 {
    let (x, y) = (x as i32, y as i32);
    let mixed = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dot_knows_the_nearest_border() {
        // Water, then two regions.
        let mut row = [2; 20];
        row[..6].copy_from_slice(&[SEA, SEA, SEA, SEA, 1, 1]);
        let dots: Vec<u8> = (0..8).flat_map(|_| row).collect();
        let found = beyond(&dots, row.len());
        let fourth_row = &found[4 * row.len()..];
        assert_eq!(fourth_row[3], (1, 0.5));
        assert_eq!(fourth_row[4], (SEA, 0.5));
        assert_eq!(fourth_row[5], (2, 0.5));
        assert_eq!(fourth_row[7], (1, 1.5));
        assert_eq!(fourth_row[12], (2, FARTHEST), "nothing else in reach");
    }

    #[test]
    fn the_card_gets_every_dot_of_every_world() {
        for world in World::ALL {
            let ground = Ground::new(&Atlas::of(world));
            let (width, height) = ground.fine();
            assert_eq!(ground.marks().len(), width * height * 2);
            assert_eq!(ground.ways().len(), width * height);
            let (width, height) = ground.small();
            assert_eq!(ground.relief().len(), width * height * 2);
            assert!(world.list().len() <= crate::canvas::MOST);
        }
    }
}
