/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.307050
+ Revised: 	2026/12/27 21:30:49.307050
*/

//! Turns land shapes into the map of regions.
//!
//! `bromar-atlas <land.json> <world.bin>` reads the land of Natural Earth in TopoJSON form and
//! gives every dot of land to the region whose points lie nearest.

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "dots of a map a few thousand wide"
)]

mod globe;
mod land;
mod tidy;

use bromar_world::{Atlas, REGIONS, RegionId, SEA};
use globe::{Globe, noise, on_ball};
use std::error::Error;

const WIDTH: usize = 2400;
const HEIGHT: usize = 1130;

fn main() -> Result<(), Box<dyn Error>> {
    let mut words = std::env::args().skip(1);
    let (Some(source), Some(target)) = (words.next(), words.next()) else {
        return Err("usage: bromar-atlas <land.json> <world.bin>".into());
    };
    let globe = Globe::new(WIDTH, HEIGHT);
    let rings = land::rings(&std::fs::read_to_string(source)?)?;
    let ground = land::fill(&rings, &globe, (WIDTH, HEIGHT));
    let atlas = Atlas::from_dots(WIDTH, HEIGHT, tidy::join_scraps(divide(&ground, &globe), WIDTH));
    std::fs::write(target, atlas.to_bytes())?;
    for region in RegionId::all() {
        let around: Vec<_> = atlas.around(region).iter().map(|other| other.region().key).collect();
        println!("{:14} {}", region.region().key, around.join(", "));
    }
    Ok(())
}

/// Gives every dot of land to a region.
fn divide(ground: &[bool], globe: &Globe) -> Vec<u8> {
    let mut points = Vec::new();
    for (index, region) in (0_u8..).zip(&REGIONS) {
        points.extend(region.around.iter().map(|place| (index, on_ball(*place))));
    }
    let nearest = |at: usize| {
        let (x, y) = ((at % WIDTH) as f32, (at / WIDTH) as f32);
        // Borders wander a little, as if rivers and ridges had made them.
        let shift = |seed: f32| (noise(x / 62.0 + seed, y / 62.0) - 0.5) * 44.0;
        let here = on_ball(globe.place((x + shift(0.0), y + shift(50.0))));
        let near = |to: &[f32; 3]| here.iter().zip(to).map(|(a, b)| a * b).sum::<f32>();
        points
            .iter()
            .max_by(|(_, one), (_, other)| near(one).total_cmp(&near(other)))
            .map_or(SEA, |(index, _)| *index)
    };
    ground.iter().enumerate().map(|(at, land)| if *land { nearest(at) } else { SEA }).collect()
}
