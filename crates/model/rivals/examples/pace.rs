/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:05.762104
+ Revised: 	2026/12/28 00:59:05.762104
*/

//! Plays many games between rivals and prints how long they last and who wins them:
//! `cargo run --release -p bromar-rivals --example pace`.

use bromar_rivals::{Setup, Skill, Table, plan};
use bromar_rules::Orders;
use bromar_world::{Atlas, World};

const GAMES: u64 = 30;
const LONGEST: u32 = 300;

fn main() {
    for (world, rivals) in World::ALL.into_iter().flat_map(|world| [2, 4, 5].map(|r| (world, r))) {
        let atlas = Atlas::of(world);
        let mut turns = Vec::new();
        let (mut alone, mut together, mut endless) = (vec![0; usize::from(rivals) + 1], 0, 0);
        for seed in 0..GAMES {
            let home = world.regions().nth(seed as usize * 11 % world.list().len());
            let home = home.expect("a region");
            let setup = Setup { home, rivals, skill: Skill::Fair, clock: None, seed };
            let mut table = Table::new(atlas.clone(), setup);
            while table.game.winners.is_empty() && table.game.turn < LONGEST {
                let orders: Orders = plan(&table.sight(), &table.atlas, Skill::Fair);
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
