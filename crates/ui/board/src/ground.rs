/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.671697
+ Revised: 	2026/12/28 02:02:27.467636
*/

//! The map dot by dot: where borders, coasts and hills are. How it is coloured is in `brush`.

use crate::brush::Brush;
use bromar_world::{Atlas, SEA};

/// The mark of a dot with nothing but its own region around it.
const INSIDE: u8 = SEA - 1;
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

/// What never changes about the map.
pub struct Ground {
    width: usize,
    dots: Vec<u8>,
    /// The other region at a border, [`SEA`] at a coast, or [`INSIDE`].
    beyond: Vec<u8>,
    /// Light and shade of the hills, around 1.
    shade: Vec<f32>,
    /// How near land is, from 0 to 1.
    near: Vec<f32>,
}

/// One dot, with all that its colour can depend on.
pub struct Dot {
    pub x: usize,
    pub y: usize,
    pub shade: f32,
    /// How near land is, for a dot in the water.
    pub near: f32,
    /// How far the edge of the map is, from 0 to 1 at some 90 dots.
    pub calm: f32,
}

/// What a dot of land is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// In the middle of its region.
    None,
    Coast,
    /// Between two regions of the same holder.
    Inner,
    /// Between two holders.
    Front,
}

impl Ground {
    pub fn new(atlas: &Atlas) -> Self {
        let (width, dots) = (atlas.width, atlas.dots.clone());
        let beyond = (0..dots.len()).map(|at| beyond(&dots, width, at)).collect();
        let shade = (0..dots.len()).map(|at| shade(at % width, at / width)).collect();
        let near = near_land(&dots, width);
        Self { width, dots, beyond, shade, near }
    }

    /// Divides the same land in another way.
    pub fn divide(&mut self, atlas: &Atlas) {
        self.dots.clone_from(&atlas.dots);
        self.beyond = (0..self.dots.len()).map(|at| beyond(&self.dots, self.width, at)).collect();
    }

    /// The map as red, green, blue and alpha.
    pub fn paint(&self, coats: &[Coat], brush: Brush) -> Vec<u8> {
        let mut bytes = vec![255; self.dots.len() * 4];
        let hands = std::thread::available_parallelism().map_or(1, usize::from).min(8);
        let share = self.dots.len().div_ceil(hands);
        std::thread::scope(|scope| {
            for (part, bytes) in bytes.chunks_mut(share * 4).enumerate() {
                scope.spawn(move || self.paint_part((part * share, bytes), coats, brush));
            }
        });
        bytes
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "kept to 0-255")]
    fn paint_part(&self, (from, bytes): (usize, &mut [u8]), coats: &[Coat], brush: Brush) {
        for (at, dot) in (from..).zip(bytes.as_chunks_mut::<4>().0) {
            let colour = self.colour(at, coats, brush);
            for (byte, part) in dot.iter_mut().zip(colour) {
                *byte = part.clamp(0.0, 255.0) as u8;
            }
        }
    }

    fn colour(&self, at: usize, coats: &[Coat], brush: Brush) -> Rgb {
        let dot = self.dot(at);
        // Sea and marks have no coat.
        let Some(coat) = coats.get(usize::from(self.dots[at])) else { return brush.water(&dot) };
        let edge = match self.beyond[at] {
            INSIDE => Edge::None,
            SEA => Edge::Coast,
            other if coats.get(usize::from(other)).is_none_or(|o| o.holder != coat.holder) => {
                Edge::Front
            }
            _ => Edge::Inner,
        };
        brush.land(&dot, coat, edge)
    }

    #[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
    fn dot(&self, at: usize) -> Dot {
        let (x, y) = (at % self.width, at / self.width);
        let side = x.min(self.width - x).min(y).min(self.dots.len() / self.width - y);
        let calm = (side as f32 / 90.0).min(1.0);
        Dot { x, y, shade: self.shade[at], near: self.near[at], calm }
    }
}

fn beyond(dots: &[u8], width: usize, at: usize) -> u8 {
    let here = dots[at];
    if here == SEA {
        return INSIDE;
    }
    let steps = [1, 2, width, 2 * width];
    let around = steps.iter().flat_map(|step| [at.checked_sub(*step), Some(at + step)]);
    let others = around.flatten().filter_map(|at| dots.get(at)).filter(|other| **other != here);
    others.copied().max().unwrap_or(INSIDE)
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
pub fn noise(x: f32, y: f32) -> f32 {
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
