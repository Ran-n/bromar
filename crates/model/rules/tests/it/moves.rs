/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:35:38.092069
+ Revised: 	2026/12/28 12:35:38.092069
*/

use crate::desk::{BLUE, Desk, RED, place};
use bromar_rules::{March, PactKind};

/// Red holds a line of regions from the Atlantic to India.
fn line() -> Desk {
    ["iberia", "gaul", "danube", "anatolia", "persia"]
        .into_iter()
        .fold(Desk::new(), |desk, key| desk.put(RED, key, 1))
}

#[test]
fn soldiers_cross_the_whole_connected_land_in_a_turn() {
    let mut desk = line().put(RED, "iberia", 6).march(RED, ["iberia", "persia"], 5);
    desk.play();
    assert_eq!((desk.at("iberia").1, desk.at("persia").1), (1, 6));
}

#[test]
fn land_of_others_in_between_stops_them() {
    let desk = line().put(BLUE, "danube", 1).put(RED, "italy", 1).put(BLUE, "italy", 1);
    let reach = desk.game.reach(&desk.atlas, RED, place("iberia"));
    assert!(reach.contains(&place("gaul")));
    assert!(!reach.contains(&place("anatolia")) && !reach.contains(&place("persia")));
}

#[test]
fn an_attack_still_goes_next_door_only() {
    let desk = line();
    let reach = desk.game.reach(&desk.atlas, RED, place("iberia"));
    assert!(reach.contains(&place("maghreb")) && reach.contains(&place("persia")));
    assert!(!reach.contains(&place("india")), "it touches persia, not iberia");
}

#[test]
fn who_comes_from_far_away_is_too_late_for_the_fight() {
    let mut late = line().put(RED, "iberia", 9).put(BLUE, "india", 4);
    late = late.march(RED, ["iberia", "persia"], 8).march(BLUE, ["india", "persia"], 4);
    late.play();
    assert_eq!(late.at("persia").0, Some(BLUE));
    assert_eq!(late.at("iberia").1, 9, "they went back");

    let mut near = line().put(RED, "anatolia", 9).put(BLUE, "india", 4);
    near = near.march(RED, ["anatolia", "persia"], 8).march(BLUE, ["india", "persia"], 4);
    near.play();
    assert_eq!(near.at("persia").0, Some(RED));
}

#[test]
fn a_route_follows_the_own_land() {
    let desk = line();
    let march = |from, to| March { from: place(from), to: place(to), troops: 1 };
    let route = desk.game.route(&desk.atlas, (RED, &march("iberia", "anatolia")));
    assert_eq!(route, ["iberia", "gaul", "danube", "anatolia"].map(place));
    let next = desk.game.route(&desk.atlas, (RED, &march("iberia", "maghreb")));
    assert_eq!(next, ["iberia", "maghreb"].map(place));

    let guest = Desk::new().put(RED, "iberia", 1).put(BLUE, "gaul", 1);
    let guest = guest.sign(PactKind::Passage, RED, BLUE);
    let through = guest.game.route(&guest.atlas, (RED, &march("iberia", "danube")));
    assert_eq!(through, ["iberia", "gaul", "danube"].map(place));
}
