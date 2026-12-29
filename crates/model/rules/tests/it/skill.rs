/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:09:11.910501
+ Revised: 	2026/12/29 11:17:39.659348
*/

//! A smaller army wins by how it fights: from several sides, in the right way, or against land
//! without supplies.

use crate::desk::{BLUE, Desk, RED, place};
use bromar_rules::{Forecast, Stance, Tactic};

/// Red in Gaul and Italy with six each, against Blue in the Danube lands.
fn border(blue: u32) -> Desk {
    Desk::new().put(RED, "gaul", 6).put(RED, "italy", 6).put(BLUE, "danube", blue)
}

fn duel(tactic: Tactic, stance: Stance) -> (bool, u32) {
    let mut desk = border(8).put(RED, "gaul", 8).march(RED, ["gaul", "danube"], 8);
    desk.orders[0].marches[0].tactic = Some(tactic);
    desk.orders[1].stances.insert(place("danube"), stance);
    desk.play();
    (desk.at("danube").0 == Some(RED), desk.at("danube").1)
}

#[test]
fn each_way_beats_one_and_loses_to_another() {
    for tactic in Tactic::ALL {
        assert_eq!(duel(tactic, tactic.beats()), (true, 1), "ten against eight");
        assert_eq!(duel(tactic, tactic.beaten_by()), (false, 2), "six against eight");
        let ends = Stance::ALL.map(|stance| duel(tactic, stance).0);
        assert_eq!(ends.iter().filter(|won| **won).count(), 1, "a tie keeps the land");
    }
}

#[test]
fn two_sides_are_worth_more_than_one() {
    let mut one = border(12).put(RED, "gaul", 12).march(RED, ["gaul", "danube"], 12);
    one.play();
    assert_eq!(one.at("danube").0, Some(BLUE));
    let two = border(12).march(RED, ["gaul", "danube"], 6);
    let mut two = two.march(RED, ["italy", "danube"], 6);
    two.play();
    assert_eq!(two.at("danube"), (Some(RED), 2), "a fifth more, so a sixth of them is left");
}

#[test]
fn land_without_supplies_defends_worse_unless_it_has_a_castle() {
    // Blue holds two regions far away and one alone, next to Red.
    let realm = || {
        let mut realm = Desk::new().put(BLUE, "danube", 10).put(RED, "gaul", 7);
        let near = realm.atlas.around(place("coral-coast"))[0];
        realm.game.lands[near.index()].owner = Some(BLUE);
        realm
    };
    let cut = realm();
    assert!(cut.game.cut_off(&cut.atlas, place("danube")));
    let mut fed = cut.march(RED, ["gaul", "danube"], 7);
    fed.play();
    assert_eq!(fed.at("danube"), (Some(RED), 1), "ten without supplies fight like six");
    let walls = realm().castle("danube");
    assert!(!walls.game.cut_off(&walls.atlas, place("danube")));
}

#[test]
fn a_landing_is_weaker_than_a_march() {
    let (from, to) = Desk::new().atlas.lanes()[0];
    let key = |region: bromar_world::RegionId| region.region().key;
    let mut desk = Desk::new().put(RED, key(from), 9).free(key(to), 5);
    desk = desk.march(RED, [key(from), key(to)], 9);
    let extra = bromar_rules::defence(&desk.game, &desk.atlas, to);
    desk.play();
    // Nine from the sea are worth not quite seven.
    let won = 675 > (5 + extra) * 100;
    assert_eq!(desk.at(key(to)).0 == Some(RED), won);
}

#[test]
fn everybody_hears_how_a_fight_was_fought() {
    let mut desk = border(8).march(RED, ["gaul", "danube"], 6);
    desk.orders[0].marches[0].tactic = Some(Tactic::Siege);
    desk.orders[1].stances.insert(place("danube"), Stance::Wall);
    desk.play();
    assert_eq!(desk.game.habit(RED).attack, Some(Tactic::Siege));
    assert_eq!(desk.game.habit(BLUE).defence, Some(Stance::Wall));
    let gold = desk.game.sight(&desk.atlas, crate::desk::GOLD);
    assert_eq!(gold.habits[0].attack, Some(Tactic::Siege));
}

#[test]
fn the_outlook_has_the_worst_and_the_best_end() {
    let mut desk = border(8).put(RED, "gaul", 8).march(RED, ["gaul", "danube"], 8);
    desk.orders[0].marches[0].tactic = Some(Tactic::Flank);
    let sight = desk.game.sight(&desk.atlas, RED);
    let outlook = sight.outlook(&desk.atlas, &desk.orders[0], place("danube"));
    assert_eq!(outlook, [Forecast::Theirs(2), Forecast::Ours(1)]);
}

#[test]
fn land_that_goes_on_in_the_dark_counts_as_supplied() {
    // Blue holds Danube and, out of Red's sight, the land that joins it to the rest.
    let mut desk = Desk::new().put(RED, "gaul", 8).put(BLUE, "danube", 10);
    let gaul = desk.game.seen_by(&desk.atlas, RED);
    let behind: Vec<_> = desk.atlas.around(place("danube")).to_vec();
    let behind = behind.into_iter().find(|region| !gaul[region.index()]).expect("a dark one");
    desk.game.lands[behind.index()].owner = Some(BLUE);
    assert!(!desk.game.cut_off(&desk.atlas, place("danube")), "two hang together");
    // One far region more would be the heartland, as far as Red could guess.
    let known = desk.game.sight(&desk.atlas, RED).known_world();
    assert!(!known.cut_off(&desk.atlas, place("danube")));
    let desk = desk.march(RED, ["gaul", "danube"], 8);
    let told = desk.game.sight(&desk.atlas, RED);
    let told = told.forecast(&desk.atlas, &desk.orders[0], place("danube"));
    assert!(matches!(told, Forecast::Theirs(_)), "{told:?}");
}
