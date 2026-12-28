/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:05.762104
+ Revised: 	2026/12/28 16:33:16.471459
*/

//! Plays many games between rivals and prints how long they last and who wins them:
//! `cargo run --release -p bromar-rivals --example pace`. With `steward` after `--`, the first player
//! marches like the others and leaves the rest to the plan that every new game starts with. With `half`, half
//! of the world is enough to win.

use bromar_rivals::{Setup, Skill, Table, plan};
use bromar_rules::{Orders, Victory};
use bromar_world::{Atlas, World};

const GAMES: u64 = 30;
const LONGEST: u32 = 600;

/// Gives the orders of the first player.
type First = fn(&Table) -> Orders;

fn like_a_rival(table: &Table) -> Orders {
    plan(&table.sight(), &table.atlas, Skill::Fair)
}

fn with_a_plan(table: &Table) -> Orders {
    Orders { marches: like_a_rival(table).marches, ..table.arranged() }
}

fn main() {
    let steward = std::env::args().any(|word| word == "steward");
    let half = std::env::args().any(|word| word == "half");
    let victory = if half { Victory::Dominion } else { Victory::Conquest };
    let first: First = if steward { with_a_plan } else { like_a_rival };
    for (world, rivals) in World::ALL.into_iter().flat_map(|world| [2, 4, 5].map(|r| (world, r))) {
        let atlas = Atlas::of(world);
        let mut turns = Vec::new();
        let (mut alone, mut together, mut endless) = (vec![0; usize::from(rivals) + 1], 0, 0);
        for seed in 0..GAMES {
            let home = world.regions().nth(seed as usize * 11 % world.list().len());
            let home = home.expect("a region");
            let setup = Setup { home, rivals, skill: Skill::Fair, clock: None, seed, victory };
            let mut table = Table::new(atlas.clone(), setup);
            while table.game.winners.is_empty() && table.game.turn < LONGEST {
                let orders = first(&table);
                table.end_turn(orders);
            }
            match table.game.winners[..] {
                [] => endless += 1,
                [only] => alone[only.index()] += 1,
                _ => together += 1,
            }
            turns.push(table.game.turn);
        }
        turns.sort_unstable();
        let [low, middle, high] = [3, 15, 27].map(|at: usize| turns[at]);
        println!(
            "{world:?} with {rivals} rivals: {low} / {middle} / {high} turns; won alone {alone:?}, \
             as allies {together}, never ended {endless}"
        );
    }
}
