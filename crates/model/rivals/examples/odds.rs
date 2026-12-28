/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:05:13.650534
+ Revised: 	2026/12/28 14:05:13.650534
*/

//! Tells how often a person who plays simply wins against each skill:
//! `cargo run --release -p bromar-rivals --example odds`.

#[path = "../tests/it/beginner.rs"]
mod beginner;

use bromar_rivals::{Setup, Skill};
use bromar_world::{Atlas, World};

const GAMES: u64 = 40;

fn main() {
    std::thread::scope(|scope| {
        for world in World::ALL {
            scope.spawn(move || measure(world));
        }
    });
}

fn measure(world: World) {
    let atlas = Atlas::of(world);
    for (skill, rivals) in Skill::ALL.into_iter().flat_map(|skill| [2, 4, 5].map(|r| (skill, r))) {
        let games = (0..GAMES).map(|seed| {
            let home = world.regions().nth(seed as usize * 11 % world.list().len());
            let home = home.expect("a region");
            beginner::play(&atlas, Setup { home, rivals, skill, clock: None, seed })
        });
        let (won, mut turns): (Vec<_>, Vec<_>) = games.unzip();
        turns.sort_unstable();
        let won = won.into_iter().filter(|won| *won).count() * 100 / turns.len();
        println!(
            "{world:?} {skill:?} {rivals} rivals: wins {won} %, {} turns",
            turns[turns.len() / 2]
        );
    }
}
