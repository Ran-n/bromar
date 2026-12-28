/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.944291
+ Revised: 	2026/12/28 15:01:52.432279
*/

//! Things that hold whatever the players do.

use bromar_rules::{Army, Event, Game, March, Offer, Orders, PactKind, PlayerId, play_turn};
use bromar_world::{Atlas, World};
use proptest::prelude::*;
use std::sync::LazyLock;

static ATLAS: LazyLock<Atlas> = LazyLock::new(|| Atlas::of(World::Few));
const PLAYERS: u8 = 4;

type Wish = (u8, u8, u32);

/// A world split among everybody, some of them allies.
fn world(owners: &[(u8, u32)], ally: u8) -> Game {
    let mut game = Game::new(&ATLAS, World::Few.region(0), (PLAYERS - 1, 7));
    for (land, (owner, troops)) in game.lands.iter_mut().zip(owners) {
        land.owner = (*owner < PLAYERS).then_some(PlayerId(*owner));
        land.troops = Army::foot(*troops);
    }
    let (by, to) = (PlayerId(0), PlayerId(ally));
    Offer { by, to, kind: PactKind::Alliance, payer: by, secret: false }.sign(&mut game);
    game
}

fn orders(game: &Game, wishes: &[Wish]) -> Vec<Orders> {
    let mut orders = vec![Orders::default(); usize::from(PLAYERS)];
    for (from, way, troops) in wishes {
        let from = World::Few.region(*from);
        let around = ATLAS.around(from);
        let to = around[usize::from(*way) % around.len()];
        if let Some(owner) = game.land(from).owner {
            orders[owner.index()].marches.push(March::new((from, to), *troops));
        }
    }
    orders
}

fn soldiers(game: &Game) -> u32 {
    game.lands.iter().map(|land| land.troops.count()).sum()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn fights_never_create_soldiers_and_order_never_matters(
        owners in prop::collection::vec((0_u8..6, 0_u32..12), 41),
        wishes in prop::collection::vec((0_u8..41, any::<u8>(), 1_u32..12), 0..30),
        ally in 1_u8..PLAYERS,
    ) {
        let start = world(&owners, ally);
        let mut turned = wishes.clone();
        turned.reverse();
        let (mut one, mut other) = (start.clone(), start.clone());
        // With as many wishes as soldiers allow, the way orders are cut down may differ.
        let mut left: Vec<u32> = start.lands.iter().map(|land| land.troops.count()).collect();
        let fits = |wish: &Wish| {
            let home = &mut left[usize::from(wish.0)];
            let fits = *home >= wish.2;
            if fits { *home -= wish.2 }
            fits
        };
        let wishes: Vec<Wish> = wishes.into_iter().filter(fits).collect();
        turned.retain(|wish| wishes.contains(wish));
        turned.sort_unstable();
        let mut sorted = wishes.clone();
        sorted.sort_unstable();
        prop_assume!(turned == sorted);
        turned.reverse();
        play_turn(&mut one, &ATLAS, &orders(&start, &wishes));
        play_turn(&mut other, &ATLAS, &orders(&start, &turned));
        prop_assert!(soldiers(&one) <= soldiers(&start));
        prop_assert_eq!(one, other);
    }

    #[test]
    fn quiet_turns_change_no_borders(
        owners in prop::collection::vec((0_u8..6, 0_u32..12), 41),
    ) {
        let start = world(&owners, 1);
        let mut after = start.clone();
        let events = play_turn(&mut after, &ATLAS, &vec![Orders::default(); usize::from(PLAYERS)]);
        let quiet = |event: &Event| matches!(event, Event::Deserted { .. } | Event::Won(_));
        prop_assert!(events.iter().all(quiet));
        for (before, after) in start.lands.iter().zip(&after.lands) {
            prop_assert_eq!(before.owner, after.owner);
        }
    }
}
