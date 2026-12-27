/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.109434
+ Revised: 	2026/12/27 21:30:49.109434
*/

//! Checks the map that comes with the game.

use bromar_world::{Atlas, RegionId, SEA};

#[test]
fn every_region_is_drawn_and_can_be_reached() {
    let atlas = Atlas::of_the_world();
    let steps = atlas.steps_from(&[RegionId(0)]);
    for region in RegionId::all() {
        let key = region.region().key;
        assert!(atlas.dots.iter().filter(|dot| **dot == region.0).count() > 900, "{key} is tiny");
        assert_ne!(steps[region.index()], u32::MAX, "{key} cannot be reached");
        assert!(atlas.around(region).len() >= 2, "{key} is a dead end");
    }
}

#[test]
fn neighbours_know_each_other() {
    let atlas = Atlas::of_the_world();
    for one in RegionId::all() {
        assert!(atlas.around(one).iter().all(|other| atlas.touch(*other, one)));
    }
}

#[test]
fn every_flag_stands_on_its_own_land() {
    let atlas = Atlas::of_the_world();
    for (region, seat) in RegionId::all().zip(&atlas.seats) {
        assert_eq!(atlas.at(seat.0 as usize, seat.1 as usize), Some(region));
    }
    assert_eq!(atlas.at(0, 0), None);
    assert_eq!(atlas.at(atlas.width, 0), None);
}

#[test]
fn the_file_keeps_the_whole_map() {
    let atlas = Atlas::of_the_world();
    assert!(atlas.dots.contains(&SEA));
    assert_eq!(atlas.to_bytes(), include_bytes!("../../../../../assets/map/world.bin"));
}
