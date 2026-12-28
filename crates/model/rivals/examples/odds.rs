/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:05:13.650534
+ Revised: 	2026/12/28 16:33:16.366583
*/

//! Tells how often a person who plays simply wins against each skill:
//! `cargo run --release -p bromar-rivals --example odds`. With
//! `half` after `--`, half of the world is enough to win.

#[path = "../tests/it/beginner.rs"]
mod beginner;

use beginner::{Manner, play};
use bromar_rivals::{Setup, Skill};
use bromar_rules::Victory;
use bromar_world::{Atlas, World};

const GAMES: u64 = 40;

fn main() {
    let half = std::env::args().any(|word| word == "half");
    let victory = if half { Victory::Dominion } else { Victory::Conquest };
    std::thread::scope(|scope| {
        for manner in [Manner::Alone, Manner::Friendly] {
            for world in World::ALL {
                scope.spawn(move || measure(world, manner, victory));
            }
        }
    });
}

fn measure(world: World, manner: Manner, victory: Victory) {
    let atlas = Atlas::of(world);
    for (skill, rivals) in Skill::ALL.into_iter().flat_map(|skill| [2, 4, 5].map(|r| (skill, r))) {
        let games = (0..GAMES).map(|seed| {
            let home = world.regions().nth(seed as usize * 11 % world.list().len());
            let home = home.expect("a region");
            play(&atlas, Setup { home, rivals, skill, clock: None, seed, victory }, manner)
        });
        let mut games: Vec<_> = games.collect();
        games.sort_unstable_by_key(|game| game.turns);
        let share = |count: usize| count * 100 / games.len();
        let won = share(games.iter().filter(|game| game.won).count());
        let allied = share(games.iter().filter(|game| game.allied).count());
        let turns = games[games.len() / 2].turns;
        println!(
            "{manner:?} {world:?} {skill:?} {rivals} rivals: wins {won} %, allied {allied} %, {turns} turns"
        );
    }
}
