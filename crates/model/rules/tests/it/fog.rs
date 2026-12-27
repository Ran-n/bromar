/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.811358
+ Revised: 	2026/12/27 21:30:48.811358
*/

use crate::desk::{BLUE, Desk, GOLD, RED, place};
use bromar_rules::{Forecast, March, Offer, Orders, PactKind};

#[test]
fn a_player_sees_own_land_and_next_door_only() {
    let desk = Desk::new().put(RED, "iberia", 3).put(BLUE, "danube", 5);
    let sight = desk.game.sight(&desk.atlas, RED);
    assert!(sight.land(place("gaul")).is_some());
    assert!(sight.land(place("danube")).is_none(), "two marches away is dark");
}

#[test]
fn what_is_lost_from_sight_is_dark_again() {
    let mut desk = Desk::new().put(RED, "iberia", 1).put(BLUE, "maghreb", 5);
    assert!(desk.game.sight(&desk.atlas, RED).land(place("gaul")).is_some());
    desk = desk.march(BLUE, ["maghreb", "iberia"], 5);
    desk.play();
    assert!(desk.game.sight(&desk.atlas, RED).land(place("gaul")).is_none());
}

#[test]
fn allies_share_what_they_see() {
    let desk = Desk::new().put(BLUE, "danube", 5).sign(PactKind::Alliance, RED, BLUE);
    assert!(desk.game.sight(&desk.atlas, RED).land(place("steppe")).is_some());
    assert!(desk.game.sight(&desk.atlas, GOLD).land(place("steppe")).is_none());
}

#[test]
fn secret_treaties_are_known_to_the_two_only() {
    let mut desk = Desk::new();
    let kind = PactKind::Peace;
    Offer { by: RED, to: BLUE, kind, payer: RED, secret: true }.sign(&mut desk.game);
    let known = |player| desk.game.sight(&desk.atlas, player).pacts.len();
    assert_eq!((known(RED), known(BLUE), known(GOLD)), (1, 1, 0));
}

#[test]
fn the_forecast_is_what_happens_when_nobody_interferes() {
    for troops in 1..=9 {
        let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "italy", 3).castle("italy");
        let march = March { from: place("gaul"), to: place("italy"), troops };
        let orders = Orders { marches: vec![march], ..Orders::default() };
        let told = desk.game.sight(&desk.atlas, RED).forecast(&desk.atlas, &orders, march.to);
        let mut desk = desk.march(RED, ["gaul", "italy"], troops);
        desk.play();
        let (owner, left) = desk.at("italy");
        let ours = owner == Some(RED);
        assert_eq!(told, if ours { Forecast::Ours(left) } else { Forecast::Theirs(left) });
    }
}
