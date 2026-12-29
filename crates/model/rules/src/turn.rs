/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.711923
+ Revised: 	2026/12/29 11:17:39.515256
*/

//! Carries out the orders of all players at the same time.
//!
//! The order of the players never matters: every step looks at the world as it was before it.

use crate::army::Footing;
use crate::event::{Clash, Event};
use crate::fight::{Band, Field, fight, left_of};
use crate::game::{Game, Land, PlayerId};
use crate::orders::{March, Orders};
use crate::pace;
use crate::pact::PactKind;
use crate::strength::Ground;
use crate::tactic::Stance;
use crate::victory::hand_over;
use bromar_world::{Atlas, RegionId};
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Plays one turn. `orders` has one entry for each player; what the rules forbid is left out.
pub fn play_turn(game: &mut Game, atlas: &Atlas, orders: &[Orders]) -> Vec<Event> {
    let orders: Vec<(PlayerId, Orders)> = game
        .players()
        .zip(orders)
        .map(|(player, wanted)| (player, wanted.allowed(game, atlas, player)))
        .collect();
    let mut events = Vec::new();
    let fines: Vec<_> = orders.iter().map(|(by, orders)| orders.treason(game, *by)).collect();
    betray(game, &orders, &mut events);
    let marches = depart(game, &orders);
    for (stores, fine) in game.stores.iter_mut().zip(fines) {
        stores.gold = stores.gold.saturating_sub(fine);
    }
    events.extend(
        marches.iter().map(|(player, march)| Event::Marched { player: *player, march: *march }),
    );
    let marches = meet(game, marches, &mut events);
    // Who comes from far away through the own land arrives after the fights.
    let far = |(player, march): &(PlayerId, March)| {
        game.land(march.to).owner == Some(*player) && !atlas.touch(march.from, march.to)
    };
    let (far, near): (Vec<_>, Vec<_>) = marches.into_iter().partition(far);
    let stances = orders.iter().flat_map(|(_, orders)| orders.stances.clone()).collect();
    arrive(game, atlas, (&near, &stances), &mut events);
    join(game, &far);
    build(game, &orders, &mut events);
    settle(game, &mut events);
    hand_over(game, &orders, &mut events);
    finish(game, &mut events);
    events
}

/// Breaks the treaties of those that march against a partner.
fn betray(game: &mut Game, orders: &[(PlayerId, Orders)], events: &mut Vec<Event>) {
    let mut broken: Vec<(PlayerId, PlayerId)> = Vec::new();
    for (by, orders) in orders {
        let victims = orders.marches.iter().filter_map(|march| game.land(march.to).owner);
        broken.extend(victims.filter(|of| game.bound(*by, *of)).map(|of| (*by, of)));
    }
    broken.sort_unstable();
    broken.dedup();
    for (by, of) in broken {
        game.pacts.retain(|pact| !pact.between(by, of));
        game.betrayals[by.index()] += 1;
        events.push(Event::Betrayed { by, of });
    }
}

/// Pays for everything, adds the recruits and takes the marching soldiers out of their regions.
fn depart(game: &mut Game, orders: &[(PlayerId, Orders)]) -> Vec<(PlayerId, March)> {
    let mut marches = Vec::new();
    for (player, orders) in orders {
        let stores = &mut game.stores[player.index()];
        *stores = orders.left(*stores);
        if let Some(lean) = orders.lean {
            game.set_lean(*player, lean);
        }
        for (region, focus) in &orders.focus {
            game.lands[region.index()].focus = *focus;
        }
        for march in &orders.marches {
            game.lands[march.from.index()].troops -= march.troops;
            marches.push((*player, *march));
        }
        for (region, troops) in &orders.recruits {
            game.lands[region.index()].troops += *troops;
        }
    }
    marches
}

/// Lets armies fight that cross the same border in opposite directions.
fn meet(
    game: &Game,
    marches: Vec<(PlayerId, March)>,
    events: &mut Vec<Event>,
) -> Vec<(PlayerId, March)> {
    let before = marches.clone();
    let against = |player: PlayerId, march: March| {
        before.iter().copied().find(|(other, facing)| {
            facing.from == march.to
                && facing.to == march.from
                && *other != player
                && !game.have(PactKind::Alliance, player, *other)
        })
    };
    let mut after = Vec::new();
    for (player, march) in marches {
        let Some(other) = against(player, march) else {
            after.push((player, march));
            continue;
        };
        if player < other.0 {
            events.push(Event::Met { one: (player, march), other });
        }
        let [ours, theirs] = [(march.troops, other.1.troops), (other.1.troops, march.troops)]
            .map(|(one, against)| one.strength(against, Footing::Open));
        let troops = left_of(march.troops, ours, theirs);
        if !troops.is_empty() {
            after.push((player, March { troops, ..march }));
        }
    }
    after
}

/// Fights over every region at once.
fn arrive(
    game: &mut Game,
    atlas: &Atlas,
    (marches, stances): (&[(PlayerId, March)], &BTreeMap<RegionId, Stance>),
    events: &mut Vec<Event>,
) {
    let mut clashes: Vec<(u32, PlayerId, Clash)> = Vec::new();
    let mut lands = game.lands.clone();
    let mut back = Vec::new();
    for region in game.world.regions() {
        let bands: Vec<Band> = marches
            .iter()
            .filter(|(_, march)| march.to == region)
            .map(|(player, March { from, troops, tactic, .. })| Band {
                player: *player,
                from: *from,
                troops: *troops,
                tactic: *tactic,
            })
            .collect();
        if bands.is_empty() {
            continue;
        }
        let land = *game.land(region);
        let stance = stances.get(&region).copied();
        let field = Field { atlas, region, ground: Ground::of(game, atlas, region), stance };
        let outcome = fight(game, field, &bands);
        clashes.extend(heard(&land, &bands, stance));
        let focus = land.focus.filter(|_| land.owner == outcome.owner);
        lands[region.index()] =
            Land { owner: outcome.owner, troops: outcome.troops, focus, ..land };
        events.extend(outcome.event);
        back.extend(outcome.back);
    }
    for band in back {
        let home = &mut lands[band.from.index()];
        if home.owner == Some(band.player) {
            home.troops += band.troops;
        }
    }
    game.lands = lands;
    talk(game, clashes);
}

/// Lets everybody hear how each player fought. The largest army of each is what they talk about.
fn talk(game: &mut Game, mut clashes: Vec<(u32, PlayerId, Clash)>) {
    clashes.sort_by_key(|(troops, player, _)| (*troops, *player));
    for (_, player, how) in clashes {
        let habit = game.habit_mut(player);
        habit.attack = how.tactic.or(habit.attack);
        habit.defence = how.stance.or(habit.defence);
    }
}

/// How each player fought here, with the soldiers they had. Fights for free land and for land
/// without soldiers teach nobody anything.
fn heard(land: &Land, bands: &[Band], stance: Option<Stance>) -> Vec<(u32, PlayerId, Clash)> {
    let Some(owner) = land.owner.filter(|_| !land.troops.is_empty()) else { return Vec::new() };
    let foes = bands.iter().filter(|band| band.player != owner);
    let mut heard: Vec<_> = foes
        .map(|band| (band.troops.count(), band.player, Clash { tactic: band.tactic, stance: None }))
        .collect();
    if !heard.is_empty() {
        heard.push((land.troops.count(), owner, Clash { tactic: None, stance }));
    }
    heard
}

/// Adds the soldiers that come from far away. Those that find the place lost go back, and are lost
/// themselves if there is no place to go back to.
fn join(game: &mut Game, far: &[(PlayerId, March)]) {
    for (player, march) in far {
        let ends = [march.to, march.from];
        let open = ends.into_iter().find(|region| game.land(*region).owner == Some(*player));
        if let Some(region) = open {
            game.lands[region.index()].troops += march.troops;
        }
    }
}

/// Finishes what is built where the builder still holds the land.
fn build(game: &mut Game, orders: &[(PlayerId, Orders)], events: &mut Vec<Event>) {
    for (player, orders) in orders {
        for region in &orders.castles {
            let land = &mut game.lands[region.index()];
            if land.owner == Some(*player) {
                land.castle = true;
                events.push(Event::Built { player: *player, region: *region });
            }
        }
        for (region, works) in &orders.works {
            let land = &mut game.lands[region.index()];
            if land.owner == Some(*player) {
                land.works = Some(*works);
                events.push(Event::Improved { player: *player, region: *region });
            }
        }
    }
}

/// Brings in food and gold, pays tribute, feeds the armies and lets treaties run out.
fn settle(game: &mut Game, events: &mut Vec<Event>) {
    for player in game.players() {
        let income = game.income(player);
        let stores = &mut game.stores[player.index()];
        stores.food += income.food;
        stores.gold += income.gold;
    }
    for pact in game.pacts.clone() {
        if let PactKind::Tribute(gold) = pact.kind {
            let paid = gold.min(game.stores[pact.one.index()].gold);
            game.stores[pact.one.index()].gold -= paid;
            game.stores[pact.other.index()].gold += paid;
        }
    }
    for player in game.players() {
        feed(game, player, events);
    }
    game.pacts.iter_mut().for_each(|pact| pact.turns_left -= 1);
    let (ended, running) = std::mem::take(&mut game.pacts)
        .into_iter()
        .partition::<Vec<_>, _>(|pact| pact.turns_left == 0);
    game.pacts = running;
    events.extend(ended.into_iter().map(Event::PactEnded));
}

/// Feeds an army. Those without food leave, from the largest garrisons first.
fn feed(game: &mut Game, player: PlayerId, events: &mut Vec<Event>) {
    let appetite = game.appetite(player);
    let stores = &mut game.stores[player.index()];
    let missing = appetite.saturating_sub(stores.food);
    stores.food = stores.food.saturating_sub(appetite);
    if missing == 0 {
        return;
    }
    let leaving = (missing * pace::FED_BY_ONE).min(game.army(player));
    let mine: Vec<_> = game.held_by(player).collect();
    for _ in 0..leaving {
        let largest = mine
            .iter()
            .max_by_key(|region| (game.land(**region).troops.count(), Reverse(**region)));
        if let Some(region) = largest {
            let troops = &mut game.lands[region.index()].troops;
            *troops = troops.less_one();
        }
    }
    events.push(Event::Deserted { player, troops: leaving });
}

/// Ends the treaties of players without land, and the game once somebody has won.
fn finish(game: &mut Game, events: &mut Vec<Event>) {
    let lost: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::Taken { from, .. } => *from,
            _ => None,
        })
        .filter(|player| game.held_by(*player).next().is_none())
        .collect();
    for player in game.players().filter(|player| lost.contains(player)) {
        game.pacts.retain(|pact| !pact.binds(player));
        events.push(Event::Fallen(player));
    }
    game.turn += 1;
    game.winners = game.victors();
    if !game.winners.is_empty() {
        events.push(Event::Won(game.winners.clone()));
    }
}
