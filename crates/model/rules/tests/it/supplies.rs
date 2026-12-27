/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.909936
+ Revised: 	2026/12/27 21:30:48.909936
*/

use crate::desk::{Desk, RED, place};
use bromar_rules::{Event, March, Orders, pace};

#[test]
fn an_army_eats_and_the_rest_is_stored() {
    let mut desk = Desk::new().put(RED, "great-plains", 9);
    let food = desk.game.stores[0].food;
    let income = desk.game.income(RED).food;
    desk.play();
    assert_eq!(desk.game.stores[0].food, food + income - 5, "ten soldiers eat five");
}

#[test]
fn hungry_soldiers_leave_the_largest_garrison_first() {
    let mut desk = Desk::new().put(RED, "greenland", 20);
    desk.game.stores[0].food = 0;
    let income = desk.game.income(RED).food;
    let events = desk.play();
    let gone = (21_u32.div_ceil(2) - income) * 2;
    assert!(events.contains(&Event::Deserted { player: RED, troops: gone }));
    assert_eq!(desk.at("greenland").1, 20 - gone);
    assert_eq!(desk.at("alaska").1, 1);
}

#[test]
fn orders_beyond_the_means_are_cut_down() {
    let mut desk = Desk::new().put(RED, "gaul", 4);
    desk.game.stores[0].gold = 17;
    let mut orders = Orders::default();
    for (to, troops) in [("italy", 3), ("danube", 3), ("china", 1)] {
        orders.marches.push(March { from: place("gaul"), to: place(to), troops });
    }
    orders.marches.push(March { from: place("cape"), to: place("congo"), troops: 1 });
    orders.castles.insert(place("gaul"));
    orders.castles.insert(place("alaska"));
    orders.recruits.insert(place("gaul"), 50);
    let allowed = orders.allowed(&desk.game, &desk.atlas, RED);
    assert_eq!(allowed.leaving(place("gaul")), 4);
    assert_eq!(allowed.marches.len(), 2, "neither far away nor with soldiers of others");
    assert_eq!(allowed.castles.len(), 1);
    assert_eq!(allowed.cost(), pace::CASTLE + pace::RECRUIT);
}
