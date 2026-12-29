/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:11.154674
+ Revised: 	2026/12/29 11:17:40.525284
*/

//! Keeps games as text and plays on from them.

use bromar_rivals::{Setup, Skill, Table, plan};
use bromar_rules::{Orders, Victory};
use bromar_save::{Saved, Unreadable, read, summary, write};
use bromar_world::{Atlas, World};

fn game(world: World, turns: u32) -> Saved {
    let home = world.region(5);
    let setup = Setup {
        home,
        rivals: 4,
        skill: Skill::Fair,
        clock: Some(90),
        seed: u64::MAX,
        victory: Victory::Conquest,
    };
    let mut table = Table::new(Atlas::of(world), setup);
    let mut news = Vec::new();
    for _ in 0..turns {
        let orders = mine(&table);
        news = table.end_turn(orders).events;
    }
    Saved { draft: mine(&table), table, news }
}

fn mine(table: &Table) -> Orders {
    plan(&table.sight(), &table.atlas, Skill::Fair)
}

fn text(saved: &Saved) -> String {
    write(&saved.table, &saved.draft, &saved.news).expect("a sound game")
}

#[test]
fn a_saved_game_goes_on_as_if_nothing_had_happened() {
    for world in World::ALL {
        for turns in [0, 1, 14] {
            let mut one = game(world, turns);
            let mut other = read(&text(&one)).expect("it can be read");
            assert_eq!((&one.draft, &one.news), (&other.draft, &other.news));
            assert_eq!(
                (&one.table.offers, one.table.setup),
                (&other.table.offers, other.table.setup)
            );
            let ends = [&mut one, &mut other].map(|saved| {
                (0..5).for_each(|_| drop(saved.table.end_turn(mine(&saved.table))));
                (saved.table.game.clone(), saved.table.history.clone())
            });
            assert_eq!(ends[0], ends[1]);
        }
    }
}

#[test]
fn a_list_shows_the_turn_and_the_choices() {
    let saved = game(World::More, 3);
    let told = summary(&text(&saved)).expect("a summary");
    assert_eq!((told.turn, told.setup, told.over), (4, saved.table.setup, false));
}

#[test]
fn a_newer_format_is_told_apart_from_damage() {
    let newer = text(&game(World::Few, 0)).replacen("\"format\":2", "\"format\":7", 1);
    assert_eq!(read(&newer).err(), Some(Unreadable::TooNew(7)));
    assert_eq!(summary(&newer).err(), Some(Unreadable::TooNew(7)));
}

#[test]
fn damaged_games_are_refused_and_never_crash() {
    let whole = text(&game(World::Few, 6));
    for end in (0..whole.len()).step_by(97) {
        assert!(read(&whole[..end]).is_err(), "cut at {end}");
    }
    let changes = [
        ("\"rivals\":4", "\"rivals\":3"),
        ("\"rivals\":4", "\"rivals\":250"),
        ("\"world\":\"few\"", "\"world\":\"many\""),
        ("few/", "more/"),
        ("few/", "few/no-"),
        ("\"owner\":1", "\"owner\":9"),
        ("\"troops\":1", "\"troops\":4000000000"),
        ("\"turn\":7", "\"turn\":0"),
        ("\"soldiers\":6", "\"soldiers\":16"),
        ("\"flag\":null", "\"flag\":\"many/iberia\""),
        ("\"saved\":", "\"saved\":400000000"),
        ("\"leans\":[", "\"leans\":[0,"),
    ];
    for (from, to) in changes {
        assert!(whole.contains(from), "{from} is not there");
        let changed = whole.replacen(from, to, 1);
        assert!(matches!(read(&changed), Err(Unreadable::Damaged(_))), "{from} to {to}");
    }
}

#[test]
fn a_game_of_the_first_version_goes_on() {
    let new = game(World::Few, 4);
    let mut old: serde_json::Value = serde_json::from_str(&text(&new)).expect("our own text");
    old["format"] = 1.into();
    let drop = |part: &mut serde_json::Value, names: &[&str]| {
        let part = part.as_object_mut().expect("an object");
        names.iter().for_each(|name| drop(part.remove(*name).expect("it was there")));
    };
    drop(&mut old, &["plan"]);
    drop(&mut old["game"], &["leans", "victory"]);
    drop(&mut old["setup"], &["victory"]);
    drop(&mut old["draft"], &["works", "lean", "focus", "swap"]);
    for land in old["game"]["lands"].as_array_mut().expect("a list") {
        let land = land.as_object_mut().expect("an object");
        land.remove("works");
        land.remove("focus");
    }
    let mut old = read(&old.to_string()).expect("it can be read");
    assert_eq!(old.table.plan, bromar_steward::Plan::default());
    // It goes on under the rule that it began with.
    assert_eq!(old.table.game.victory, Victory::Dominion);
    assert_eq!(old.table.setup.victory, Victory::Dominion);
    assert_eq!(old.table.game.stores, new.table.game.stores);
    let draft = old.table.arranged();
    old.table.end_turn(draft);
}

#[test]
fn a_defence_in_another_world_is_damage() {
    let mut saved: serde_json::Value =
        serde_json::from_str(&text(&game(World::Few, 4))).expect("our own text");
    saved["draft"]["stances"] = serde_json::json!({ "few/iberia": "wall" });
    assert!(read(&saved.to_string()).is_ok());
    saved["draft"]["stances"] = serde_json::json!({ "many/madagascar": "wall" });
    assert!(matches!(read(&saved.to_string()), Err(Unreadable::Damaged(_))));
}
