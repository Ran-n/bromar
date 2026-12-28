/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.109434
+ Revised: 	2026/12/28 02:02:26.633083
*/

//! Checks the map that comes with the game.

use bromar_world::{Atlas, SEA, World};

/// Fewest dots of land that a region may have in each world.
const SMALLEST: [(World, usize); 3] = [(World::Few, 900), (World::More, 700), (World::Many, 400)];

#[test]
fn every_region_is_drawn_and_can_be_reached() {
    for (world, smallest) in SMALLEST {
        let atlas = Atlas::of(world);
        let steps = atlas.steps_from(&[world.region(0)]);
        let mut sizes = vec![0; world.list().len()];
        atlas.dots.iter().filter(|dot| **dot != SEA).for_each(|dot| sizes[usize::from(*dot)] += 1);
        for region in world.regions() {
            let key = region.region().key;
            let size = sizes[region.index()];
            assert!(size > smallest, "{key} is tiny in {world:?}: {size}");
            assert_ne!(steps[region.index()], u32::MAX, "{key} cannot be reached in {world:?}");
            assert!(atlas.around(region).len() >= 2, "{key} is a dead end in {world:?}");
        }
    }
}

#[test]
fn neighbours_know_each_other() {
    for atlas in World::ALL.map(Atlas::of) {
        for one in atlas.world.regions() {
            assert!(atlas.around(one).iter().all(|other| atlas.touch(*other, one)));
        }
    }
}

#[test]
fn every_flag_stands_on_its_own_land() {
    for atlas in World::ALL.map(Atlas::of) {
        for (region, seat) in atlas.world.regions().zip(&atlas.seats) {
            assert_eq!(atlas.at(seat.0 as usize, seat.1 as usize), Some(region));
        }
        assert_eq!(atlas.at(0, 0), None);
        assert_eq!(atlas.at(atlas.width, 0), None);
    }
}

#[test]
fn the_file_keeps_the_whole_map() {
    let atlas = Atlas::of(World::Few);
    assert!(atlas.dots.contains(&SEA));
    assert_eq!(atlas.to_bytes(), include_bytes!("../../../../../assets/map/few.bin"));
}

#[test]
fn regions_and_worlds_are_found_by_name() {
    for world in World::ALL {
        assert_eq!(World::from_code(world.code()), Some(world));
        for region in world.regions() {
            assert_eq!(world.find(region.region().key), Some(region));
            assert_eq!(region.world(), world);
        }
    }
    assert_eq!(World::from_code("moon"), None);
    assert_eq!(World::Few.find("moon"), None);
}
