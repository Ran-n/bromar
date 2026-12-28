/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:05:13.611144
+ Revised: 	2026/12/28 16:33:16.908388
*/

//! A person who plays simply: keeps the plan that a new game starts with, takes what one region can
//! take alone, and guards nothing on purpose. Signs no treaty, or asks everybody for one each turn.

use bromar_rivals::{Setup, Table};
use bromar_rules::{Band, Game, Ground, March, Offer, Orders, PactKind, assault};
use bromar_world::{Atlas, RegionId};

/// Turns after which nobody would go on.
const LONGEST: u32 = 400;

fn orders(table: &Table) -> Orders {
    let mut orders = table.arranged();
    let world = table.sight().known_world();
    for from in world.held_by(Table::ME) {
        let troops = world.land(from).troops - orders.leaving(from);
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
    let hold = Ground::of(world, atlas, to).hold(land.troops, band.troops);
    !land.owner.is_some_and(spared) && assault(atlas, to, (None, land.troops), &[band]) > hold
}

/// How the person treats the rivals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manner {
    Alone,
    Friendly,
}

/// How a game went for the person.
pub struct Outcome {
    pub won: bool,
    pub turns: u32,
    /// Whether there was ever an alliance.
    pub allied: bool,
}

/// Asks every rival for an alliance, and for trade when it wants none.
fn court(table: &mut Table) {
    let me = Table::ME;
    for to in table.game.players().skip(1) {
        let offer = |kind| Offer { by: me, to, kind, payer: me, secret: false };
        if table.ask(offer(PactKind::Alliance)).is_err() {
            let _ = table.ask(offer(PactKind::Trade));
        }
    }
}

pub fn play(atlas: &Atlas, setup: Setup, manner: Manner) -> Outcome {
    let mut table = Table::new(atlas.clone(), setup);
    let mut allied = false;
    let alive = |table: &Table| table.game.held_by(Table::ME).next().is_some();
    while table.game.winners.is_empty() && alive(&table) && table.game.turn < LONGEST {
        if manner == Manner::Friendly {
            court(&mut table);
            let mut pacts = table.game.pacts.iter();
            allied |= pacts.any(|pact| pact.kind == PactKind::Alliance && pact.binds(Table::ME));
        }
        let orders = orders(&table);
        table.end_turn(orders);
    }
    Outcome { won: table.game.winners.contains(&Table::ME), turns: table.game.turn, allied }
}
