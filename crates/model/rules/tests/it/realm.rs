/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:35:38.056897
+ Revised: 	2026/12/28 12:35:38.056897
*/

use crate::desk::{BLUE, Desk, RED, place};
use bromar_rules::{Event, Goods, Lean, PactKind, Stores, Swap, Works, pace};

const fn goods(food: u32, gold: u32) -> Stores {
    Stores { food, gold }
}

#[test]
fn people_can_work_more_for_food_or_for_gold() {
    let shares = Lean::ALL.map(|lean| lean.share(goods(6, 1)));
    assert_eq!(shares, [goods(4, 3), goods(5, 2), goods(6, 1), goods(7, 0), goods(7, 0)]);
}

#[test]
fn a_region_follows_the_realm_unless_it_has_a_wish_of_its_own() {
    let mut desk = Desk::new().put(RED, "gaul", 1).put(RED, "italy", 1);
    let before = desk.game.stores[0].gold;
    desk.orders[0].lean = Some(Lean::GOLD);
    desk.orders[0].focus.insert(place("italy"), Some(Lean::FOOD));
    desk.play();
    assert_eq!(desk.game.harvest(place("gaul")), goods(3, 6));
    assert_eq!(desk.game.harvest(place("italy")), goods(5, 3));
    let brought = desk.game.income(RED).gold;
    assert_eq!(desk.game.stores[0].gold, before + brought, "it already counts this turn");
    desk.orders[0].focus.insert(place("italy"), None);
    desk.play();
    assert_eq!(desk.game.harvest(place("italy")), goods(1, 7));
}

#[test]
fn works_stay_with_the_land_and_wishes_do_not() {
    let mut desk = Desk::new().put(RED, "gaul", 1).put(BLUE, "danube", 9);
    desk.orders[0].works.insert(place("gaul"), Works::Mine);
    desk.orders[0].focus.insert(place("gaul"), Some(Lean::FOOD));
    let events = desk.play();
    assert!(events.contains(&Event::Improved { player: RED, region: place("gaul") }));
    let mut desk = desk.march(BLUE, ["danube", "gaul"], 5);
    desk.play();
    let gaul = *desk.game.land(place("gaul"));
    assert_eq!((gaul.owner, gaul.works, gaul.focus), (Some(BLUE), Some(Works::Mine), None));
    assert_eq!(desk.game.harvest(place("gaul")), goods(5, 4 + pace::WORKS_GIVE));
}

#[test]
fn works_cost_gold_and_there_is_room_for_one() {
    let mut desk = Desk::new().put(RED, "gaul", 1).put(RED, "italy", 1);
    desk.game.stores[0].gold = pace::WORKS + 1;
    for key in ["gaul", "italy"] {
        desk.orders[0].works.insert(place(key), Works::Farm);
    }
    let allowed = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert_eq!((allowed.works.len(), allowed.left(desk.game.stores[0]).gold), (1, 1));
    desk.play();
    desk.orders[0].works.insert(place("gaul"), Works::Mine);
    let again = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert!(again.works.is_empty());
}

#[test]
fn the_market_gives_half_and_pays_for_the_orders_of_the_turn() {
    let swap = |sell, amount| Swap { sell, amount }.applied(goods(9, 4));
    assert_eq!(swap(Goods::Food, 99), goods(1, 8));
    assert_eq!(swap(Goods::Food, 3), goods(7, 5));
    assert_eq!(swap(Goods::Gold, 4), goods(11, 0));

    let mut desk = Desk::new().put(RED, "gaul", 1);
    desk.game.stores[0] = goods(9, 0);
    desk.orders[0].swap = Some(Swap { sell: Goods::Food, amount: 8 });
    desk.orders[0].recruits.insert(place("gaul"), 4.into());
    let allowed = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert_eq!(allowed.recruits[&place("gaul")], 2.into());
    assert_eq!(allowed.left(desk.game.stores[0]), goods(1, 0));
}

#[test]
fn a_rival_does_not_learn_what_people_work_at() {
    let mut desk = Desk::new().put(RED, "gaul", 1).put(BLUE, "danube", 1);
    desk.game.lands[place("gaul").index()].focus = Some(Lean::GOLD);
    desk.game.set_lean(RED, Lean::GOLD);
    let seen = desk.game.sight(&desk.atlas, BLUE);
    assert_eq!(seen.land(place("gaul")).expect("next door").focus, None);
    assert_eq!(seen.known_world().lean(RED), Lean::EVEN);
    assert_eq!(desk.game.sight(&desk.atlas, RED).known_world().lean(RED), Lean::GOLD);
}

#[test]
fn the_ledger_knows_what_a_quiet_turn_brings() {
    let mut desk = Desk::new().put(RED, "gaul", 9).put(RED, "italy", 3);
    desk = desk.sign(PactKind::Trade, RED, BLUE).sign(PactKind::Tribute(3), RED, BLUE);
    let orders = &mut desk.orders[0];
    orders.swap = Some(Swap { sell: Goods::Food, amount: 20 });
    orders.lean = Some(Lean::GOLD);
    orders.focus.insert(place("italy"), Some(Lean::FOOD));
    orders.works.insert(place("gaul"), Works::Mine);
    orders.castles.insert(place("gaul"));
    orders.recruits.insert(place("italy"), 3.into());
    let ledger = desk.game.ledger(RED, &desk.orders[0]);
    assert_eq!((ledger.market, ledger.paid, ledger.tribute), ((-20, 10), [6, 15, 12], -3));
    desk.play();
    let stores = desk.game.stores[0];
    assert_eq!(ledger.next(), (i64::from(stores.food), i64::from(stores.gold)));
}
