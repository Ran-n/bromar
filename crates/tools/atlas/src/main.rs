/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.307050
+ Revised: 	2026/12/28 16:50:06.275866
*/

//! Turns land shapes into the map of regions.
//!
//! `bromar-atlas <land.json> <folder>` reads the land of Natural Earth in TopoJSON form and gives
//! every dot of land to the region whose points lie nearest, once for each world.

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "dots of a map a few thousand wide"
)]

mod globe;
mod land;
mod tidy;

use bromar_world::{Atlas, Drawing, SEA, World};
use globe::{Globe, noise, on_ball};
use std::error::Error;

const WIDTH: usize = 2400;
const HEIGHT: usize = 1130;

fn main() -> Result<(), Box<dyn Error>> {
    let mut words = std::env::args().skip(1);
    let (Some(source), Some(folder)) = (words.next(), words.next()) else {
        return Err("usage: bromar-atlas <land.json> <folder>".into());
    };
    let folder = std::path::PathBuf::from(folder);
    let globe = Globe::new(WIDTH, HEIGHT);
    let rings = land::rings(&std::fs::read_to_string(source)?)?;
    let ground = land::fill(&rings, &globe, (WIDTH, HEIGHT));
    let fine = (WIDTH * Drawing::FINER, HEIGHT * Drawing::FINER);
    let fine_ground = land::fill(&rings, &Globe::new(fine.0, fine.1), fine);
    for world in World::ALL {
        let raw = divide(world, &ground, (&globe, 1));
        let dots = tidy::join_scraps(raw.clone(), WIDTH);
        let mut fine_dots = divide(world, &fine_ground, (&globe, Drawing::FINER));
        follow(&mut fine_dots, (&raw, &dots));
        let fine = Drawing { width: fine.0, height: fine.1, dots: fine_dots };
        std::fs::write(folder.join(format!("{}-fine.bin", world.code())), fine.to_bytes())?;
        let atlas = Atlas::from_dots(world, (WIDTH, HEIGHT), dots);
        std::fs::write(folder.join(world.code()).with_extension("bin"), atlas.to_bytes())?;
        describe(&atlas);
    }
    Ok(())
}

/// Prints the size and the neighbours of every region.
fn describe(atlas: &Atlas) {
    println!("\n{:?}", atlas.world);
    for (dot, region) in (0_u8..).zip(atlas.world.regions()) {
        let size = atlas.dots.iter().filter(|other| **other == dot).count();
        let around: Vec<_> = atlas.around(region).iter().map(|other| other.region().key).collect();
        println!("{:15} {size:6} {}", region.region().key, around.join(", "));
    }
}

/// How far borders wander, in dots.
const fn wander(world: World) -> f32 {
    match world {
        World::Few => 44.0,
        World::More => 32.0,
        World::Many => 24.0,
    }
}

/// Gives the scraps that changed hands on the small map to the same regions on the fine one, so
/// that a click finds what one sees.
fn follow(fine: &mut [u8], (raw, tidy): (&[u8], &[u8])) {
    let wide = WIDTH * Drawing::FINER;
    for (at, dot) in fine.iter_mut().enumerate().filter(|(_, dot)| **dot != SEA) {
        let (x, y) = (at % wide / Drawing::FINER, at / wide / Drawing::FINER);
        // The fine map has shores that the small one has not, so its neighbours tell too.
        let around = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (1, -1), (-1, 1)];
        let near = around.iter().filter_map(|(right, down): &(isize, isize)| {
            let (x, y) = (x.checked_add_signed(*right)?, y.checked_add_signed(*down)?);
            (x < WIDTH && y < HEIGHT).then_some(y * WIDTH + x)
        });
        if let Some(place) = near.into_iter().find(|place| raw[*place] == *dot) {
            *dot = tidy[place];
        }
    }
}

/// Gives every dot of land to a region. `finer` dots stand for one of the small map.
fn divide(world: World, ground: &[bool], (globe, finer): (&Globe, usize)) -> Vec<u8> {
    let mut points = Vec::new();
    for (index, region) in (0_u8..).zip(world.list()) {
        points.extend(region.around.iter().map(|place| (index, on_ball(*place))));
    }
    let nearest = |at: usize| {
        let wide = WIDTH * finer;
        // The middle of a small dot among the fine ones counts as its corner on the small map.
        let small = |dot: usize| (dot as f32 + 0.5) / finer as f32 - 0.5;
        let (x, y) = (small(at % wide), small(at / wide));
        // Borders wander a little, as if rivers and ridges had made them.
        let shift = |seed: f32| (noise(x / 62.0 + seed, y / 62.0) - 0.5) * wander(world);
        let here = on_ball(globe.place((x + shift(0.0), y + shift(50.0))));
        let near = |to: &[f32; 3]| here.iter().zip(to).map(|(a, b)| a * b).sum::<f32>();
        points
            .iter()
            .max_by(|(_, one), (_, other)| near(one).total_cmp(&near(other)))
            .map_or(SEA, |(index, _)| *index)
    };
    ground.iter().enumerate().map(|(at, land)| if *land { nearest(at) } else { SEA }).collect()
}
