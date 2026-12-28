/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:05:13.611144
+ Revised: 	2026/12/28 14:05:13.611144
*/

//! A person who plays simply: keeps the plan that a new game starts with, takes what one region can
//! take alone, guards nothing on purpose and signs no treaty.

use bromar_rivals::{Setup, Table};
use bromar_rules::{Band, Game, Ground, March, Orders, assault};
use bromar_world::{Atlas, RegionId};

/// Turns after which nobody would go on.
const LONGEST: u32 = 200;

fn orders(table: &Table) -> Orders {
    let mut orders = table.arranged();
    let world = table.sight().known_world();
    for from in world.held_by(Table::ME) {
        let troops = world.land(from).troops.saturating_sub(orders.leaving(from));
        let taken = |region: &RegionId| orders.marches.iter().any(|march| march.to == *region);
        let near = table.atlas.around(from).iter().copied().filter(|region| !taken(region));
        let band = Band { player: Table::ME, from, troops, tactic: None };
        let open = near.filter(|to| takes(&world, &table.atlas, (band, *to)));
        let best = open.max_by_key(|region| region.region().food + region.region().gold);
        if let Some(to) = best {
            orders.marches.push(March::new((from, to), troops));
        }
    }
    orders
}

/// Whether one army alone takes a region that is neither the person's own nor a partner's.
fn takes(world: &Game, atlas: &Atlas, (band, to): (Band, RegionId)) -> bool {
    let land = world.land(to);
    let spared = |owner| owner == Table::ME || world.bound(Table::ME, owner);
    let hold = Ground::of(world, atlas, to).hold(land.troops);
    !land.owner.is_some_and(spared) && assault(atlas, to, (None, &[band])) > hold
}

/// Whether the person wins this game, and in how many turns it ends.
pub fn play(atlas: &Atlas, setup: Setup) -> (bool, u32) {
    let mut table = Table::new(atlas.clone(), setup);
    let alive = |table: &Table| table.game.held_by(Table::ME).next().is_some();
    while table.game.winners.is_empty() && alive(&table) && table.game.turn < LONGEST {
        let orders = orders(&table);
        table.end_turn(orders);
    }
    (table.game.winners.contains(&Table::ME), table.game.turn)
}
