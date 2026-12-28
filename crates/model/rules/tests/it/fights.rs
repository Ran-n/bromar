/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.778779
+ Revised: 	2026/12/27 21:30:48.778779
*/

use crate::desk::{BLUE, Desk, GOLD, RED, place};
use bromar_rules::{Event, PactKind};

#[test]
fn soldiers_cancel_one_for_one() {
    let mut desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 5);
    desk = desk.march(RED, ["gaul", "danube"], 9);
    desk.play();
    assert_eq!(desk.at("danube"), (Some(RED), 4));
    assert_eq!(desk.at("gaul"), (Some(RED), 0), "land without soldiers stays its owner's");
}

#[test]
fn a_castle_counts_as_four_more() {
    let desk = |troops| {
        let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 4).castle("danube");
        let mut desk = desk.march(RED, ["gaul", "danube"], troops);
        desk.play();
        desk.at("danube")
    };
    assert_eq!(desk(9), (Some(RED), 1));
    assert_eq!(desk(8), (Some(BLUE), 1), "a tie keeps the land");
    assert_eq!(desk(6), (Some(BLUE), 2));
    assert_eq!(desk(4), (Some(BLUE), 4), "the walls take it all");
}

#[test]
fn walls_without_defenders_stop_nobody() {
    let desk = Desk::new().put(RED, "gaul", 2).put(BLUE, "italy", 0).castle("italy");
    let mut desk = desk.march(RED, ["gaul", "italy"], 1);
    desk.play();
    assert_eq!(desk.at("italy"), (Some(RED), 1));
}

#[test]
fn armies_on_the_same_road_meet_on_the_way() {
    let desk = Desk::new().put(RED, "gaul", 7).put(BLUE, "danube", 5);
    let desk = desk.march(RED, ["gaul", "danube"], 7).march(BLUE, ["danube", "gaul"], 5);
    let mut desk = desk;
    let events = desk.play();
    assert!(events.iter().any(|event| matches!(event, Event::Met { .. })));
    assert_eq!(desk.at("danube"), (Some(RED), 2));
    assert_eq!(desk.at("gaul"), (Some(RED), 0));
}

#[test]
fn three_armies_can_chase_each_other_round() {
    let desk = Desk::new().put(RED, "gaul", 3).put(BLUE, "italy", 4).put(GOLD, "danube", 5);
    let desk = desk.march(RED, ["gaul", "italy"], 3).march(BLUE, ["italy", "danube"], 4);
    let mut desk = desk.march(GOLD, ["danube", "gaul"], 5);
    desk.play();
    assert_eq!(desk.at("italy"), (Some(RED), 3));
    assert_eq!(desk.at("danube"), (Some(BLUE), 4));
    assert_eq!(desk.at("gaul"), (Some(GOLD), 5));
}

#[test]
fn equal_rivals_ruin_each_other() {
    let desk = Desk::new().put(RED, "gaul", 6).put(BLUE, "steppe", 6).free("danube", 3);
    let desk = desk.march(RED, ["gaul", "danube"], 6).march(BLUE, ["steppe", "danube"], 6);
    let mut desk = desk;
    desk.play();
    assert_eq!(desk.at("danube"), (None, 1));
    assert_eq!((desk.at("gaul").1, desk.at("steppe").1), (0, 0));
}

#[test]
fn allies_attack_as_one_and_the_smaller_army_goes_home() {
    let desk = Desk::new().put(RED, "gaul", 6).put(GOLD, "steppe", 4).put(BLUE, "danube", 5);
    let desk = desk.sign(PactKind::Alliance, RED, GOLD).march(RED, ["gaul", "danube"], 6);
    let mut desk = desk.march(GOLD, ["steppe", "danube"], 4);
    desk.play();
    assert_eq!(desk.at("danube"), (Some(RED), 3));
    assert_eq!(desk.at("steppe"), (Some(GOLD), 2));
}

#[test]
fn an_ally_next_door_helps_to_defend() {
    let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 5).put(GOLD, "steppe", 8);
    let mut desk = desk.sign(PactKind::Alliance, BLUE, GOLD).march(RED, ["gaul", "danube"], 9);
    desk.play();
    assert_eq!(desk.at("danube"), (Some(BLUE), 1), "half of 8 soldiers stand in for the ally");
    assert_eq!(desk.at("steppe"), (Some(GOLD), 8), "and none of them dies");
}

#[test]
fn recruits_defend_at_once_but_do_not_march() {
    let mut desk = Desk::new().put(RED, "gaul", 5).put(BLUE, "danube", 2);
    desk.orders[1].recruits.insert(place("danube"), 9.into());
    desk = desk.march(BLUE, ["danube", "steppe"], 6).march(RED, ["gaul", "danube"], 5);
    desk.play();
    assert_eq!(desk.at("steppe"), (Some(BLUE), 2));
    assert_eq!(desk.at("danube"), (Some(RED), 1), "four recruits, the most without a castle");
}

#[test]
fn a_new_castle_stands_only_if_the_land_is_kept() {
    let mut desk = Desk::new().put(RED, "gaul", 5).put(BLUE, "danube", 2);
    desk.orders[1].castles.insert(place("danube"));
    desk.orders[0].castles.insert(place("gaul"));
    desk = desk.march(RED, ["gaul", "danube"], 4);
    desk.play();
    assert!(!desk.game.land(place("danube")).castle);
    assert!(desk.game.land(place("gaul")).castle);
}
