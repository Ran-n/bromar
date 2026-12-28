/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:04:42.326174
+ Revised: 	2026/12/28 15:04:42.326174
*/

//! Three kinds of soldiers.

use crate::desk::{BLUE, Desk, RED, place};
use bromar_rules::{Army, Footing, Kind};

/// Red marches from Gaul on the Danube lands.
fn duel(red: Army, blue: Army) -> (bool, Army) {
    let mut desk = Desk::new().put(RED, "gaul", 0).put(BLUE, "danube", 0);
    desk.game.lands[place("gaul").index()].troops = red;
    desk.game.lands[place("danube").index()].troops = blue;
    desk = desk.march(RED, ["gaul", "danube"], 0);
    desk.orders[0].marches[0].troops = red;
    desk.play();
    let land = desk.game.land(place("danube"));
    (land.owner == Some(RED), land.troops)
}

#[test]
fn for_the_same_gold_each_kind_beats_the_one_it_is_made_for() {
    let worth = |kind: Kind| Army::of(kind, 24 / kind.price());
    let (foot, riders, engines) = (Kind::Foot, Kind::Riders, Kind::Engines);
    assert!(duel(worth(foot), worth(riders)).0);
    assert!(duel(worth(riders), worth(engines)).0);
    // Engines are for whoever has more gold than food: they win one against one.
    assert!(duel(Army::of(engines, 6), Army::of(foot, 6)).0);
    assert!(!duel(Army::of(riders, 6), Army::of(foot, 8)).0);
}

#[test]
fn engines_bring_the_walls_down() {
    let desk = |army: Army| {
        let mut desk = Desk::new().put(RED, "gaul", 0).put(BLUE, "danube", 4).castle("danube");
        desk.game.lands[place("gaul").index()].troops = army;
        desk = desk.march(RED, ["gaul", "danube"], 0);
        desk.orders[0].marches[0].troops = army;
        desk.play();
        desk.at("danube").0 == Some(RED)
    };
    assert!(!desk(Army::foot(7)), "four soldiers and four walls");
    assert!(desk(Army::new([3, 0, 4])), "without walls, seven are too many");
}

#[test]
fn riders_are_nothing_special_on_rough_land() {
    let riders = Army::of(Kind::Riders, 10);
    let against = Army::foot(1);
    assert_eq!(
        riders.strength(against, Footing::Rough),
        Army::foot(10).strength(against, Footing::Rough)
    );
    assert!(riders.strength(against, Footing::Open) > 1000);
}

#[test]
fn a_part_of_an_army_has_some_of_each() {
    let army = Army::new([5, 3, 2]);
    assert_eq!(army.part(5), Army::new([3, 1, 1]));
    assert_eq!((army.part(0), army.part(99)), (Army::NONE, army));
    for count in 0..=10 {
        let part = army.part(count);
        assert_eq!((part.count(), part.within(army)), (count, part));
    }
}

#[test]
fn recruits_of_every_kind_are_paid_and_counted() {
    let mut desk = Desk::new().put(RED, "gaul", 1);
    desk.game.stores[0].gold = 12;
    desk.orders[0].recruits.insert(place("gaul"), Army::new([1, 1, 2]));
    let allowed = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert_eq!(allowed.recruits[&place("gaul")], Army::new([1, 1, 1]), "the last one is too dear");
    assert_eq!(allowed.cost(), 9);
}
