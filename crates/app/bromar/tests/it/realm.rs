/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:45:21.375822
+ Revised: 	2026/12/28 15:01:49.405366
*/

//! Runs a realm: the plan, the market, what people work at, the flag, and a new home each game.

use crate::{begin, desk, place, press, start, texts};
use bevy::prelude::*;
use bromar_rules::{Army, Forecast, Goods, Kind, Lean, PlayerId, Stance, Tactic, Works, pace};
use bromar_steward::{Plan, Shares, Work};
use bromar_storage::Storage;
use bromar_ui_shared::{Choice, Desk, Prefs, Speech};
use bromar_world::RegionId;
use std::collections::HashSet;

const ME: PlayerId = PlayerId(0);

/// Gives the person land with soldiers.
fn grant(desk: &mut Desk, lands: &[(&str, u32)]) {
    for (key, troops) in lands {
        let land = &mut desk.table.game.lands[place(key).index()];
        (land.owner, land.troops) = (Some(ME), Army::foot(*troops));
    }
    desk.sight = desk.table.sight();
}

#[test]
fn a_plan_orders_at_once_and_keeps_what_was_sent_by_hand() {
    let mut desk = desk();
    desk.click(place("gaul"));
    desk.send(3);
    desk.plan_anew(|plan| plan.shares = Shares::WAR);
    assert!(!desk.draft.recruits.is_empty(), "gold becomes soldiers");
    assert_eq!(desk.draft.marches.len(), 1);
    assert!(desk.draft.cost() <= desk.sight.stores.gold);
    desk.undo();
    assert!(desk.draft.recruits.is_empty());
    assert_eq!(desk.plan().shares, Shares::NONE, "the plan is taken back too");
}

#[test]
fn a_plan_orders_again_every_turn() {
    let mut desk = desk();
    // One region alone can't feed more than the soldiers it starts with.
    grant(&mut desk, &[("gaul", 1), ("italy", 1), ("danube", 1)]);
    desk.plan_anew(|plan| plan.shares = Shares::WAR);
    for _ in 0..3 {
        desk.end_turn();
        assert!(!desk.draft.recruits.is_empty(), "turn {}", desk.sight.turn);
        assert!(!desk.can_undo(), "what the plan orders is where a turn begins");
    }
}

#[test]
fn soldiers_gather_where_the_flag_is() {
    let mut desk = desk();
    grant(&mut desk, &[("gaul", 1), ("maghreb", 1)]);
    desk.plan_anew(|plan| plan.shares = Shares::WAR);
    desk.plant_flag(place("maghreb"));
    let most = desk.draft.recruits.iter().max_by_key(|(_, troops)| troops.count());
    assert_eq!(most.map(|(region, _)| *region), Some(place("maghreb")));
    desk.plant_flag(place("maghreb"));
    assert_eq!(desk.plan().flag, None, "a second time takes it away");
}

#[test]
fn people_work_at_what_they_are_told() {
    let mut desk = desk();
    let home = place("iberia");
    let even = desk.harvest(home);
    desk.set_lean(Lean::GOLD);
    let gold = desk.harvest(home);
    assert_eq!((gold.food, gold.gold), (even.food - 2, even.gold + 2));
    desk.set_focus(home, Some(Lean::FOOD));
    assert_eq!(desk.harvest(home).food, even.food + 2, "a region may differ from the realm");
    desk.set_focus(home, None);
    assert_eq!(desk.harvest(home), gold);
    assert_eq!(desk.plan().work, Work::ByHand);
}

#[test]
fn the_market_never_takes_what_is_already_spent() {
    let mut desk = desk();
    let before = desk.sight.stores;
    desk.sell(Goods::Food, 2);
    assert_eq!(desk.purse(), before.gold + 1);
    desk.recruit((place("iberia"), Kind::Foot), 99);
    let orders = desk.draft.clone();
    desk.sell(Goods::Gold, 99);
    assert!(desk.draft.cost() <= desk.draft.market(before).gold);
    desk.sell(Goods::Food, -99);
    assert!(desk.draft.cost() <= desk.draft.market(before).gold);
    assert_eq!(desk.draft.recruits, orders.recruits);
}

#[test]
fn a_farm_is_ordered_changed_and_taken_back() {
    let mut desk = desk();
    let home = place("iberia");
    desk.table.game.stores[ME.index()].gold = pace::WORKS;
    desk.sight = desk.table.sight();
    let even = desk.harvest(home);
    desk.improve(home, Works::Farm);
    assert_eq!(desk.harvest(home).food, even.food + pace::WORKS_GIVE);
    desk.improve(home, Works::Mine);
    assert_eq!(desk.harvest(home).gold, even.gold + pace::WORKS_GIVE);
    desk.improve(home, Works::Mine);
    assert_eq!(desk.harvest(home), even);
}

#[test]
fn idle_soldiers_come_from_the_whole_inner_land() {
    let mut desk = desk();
    let world = desk.table.game.world;
    let far = place("china");
    // All of the world is mine but one region, so that most of it lies inside.
    let lands: Vec<_> = world.regions().filter(|region| *region != far).collect();
    for region in lands {
        let land = &mut desk.table.game.lands[region.index()];
        (land.owner, land.troops) = (Some(ME), Army::foot(2));
    }
    desk.sight = desk.table.sight();
    assert!(desk.can_gather(place("iberia")));
    desk.gather(place("iberia"));
    assert!(desk.draft.marches.len() > 10);
    assert!(desk.draft.marches.iter().all(|march| march.to == place("iberia")));
    assert!(!desk.can_gather(place("iberia")), "nobody is left to come");
}

#[test]
fn every_new_game_finds_another_fair_home() {
    let mut choice = Choice::default();
    let mut seen: HashSet<RegionId> = HashSet::new();
    for luck in 0..200 {
        let before = choice.0.home;
        choice.roll(luck * 7919);
        let gives = choice.0.home.region();
        assert_ne!(choice.0.home, before);
        assert!(gives.food + gives.gold >= 6);
        seen.insert(choice.0.home);
    }
    assert!(seen.len() > 8, "only {} homes", seen.len());
}

#[test]
fn keys_open_the_realm_and_show_the_harvest() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    app.insert_resource(Speech(bromar_language::Language::English));
    begin(&mut app);
    press(&mut app, KeyCode::KeyR);
    assert!(texts(&mut app).iter().any(|text| text == "Where new gold goes"));
    press(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<Desk>().at_realm);
    assert!(app.world().resource::<Desk>().chosen.is_some(), "one thing at a time");
    press(&mut app, KeyCode::KeyH);
    assert!(!app.world().resource::<Prefs>().0.harvest);
}

#[test]
fn the_plan_of_the_last_game_waits_for_the_next() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    begin(&mut app);
    let mut desk = app.world_mut().resource_mut::<Desk>();
    desk.plan_anew(|plan| plan.shares = Shares::GROW);
    desk.plant_flag(place("iberia"));
    app.update();
    drop(app);
    let mut again = start(Storage::at(folder.path()));
    begin(&mut again);
    let plan = *again.world().resource::<Desk>().plan();
    assert_eq!(plan, Plan { shares: Shares::GROW, ..Plan::default() }, "but not its flag");
}

#[test]
fn an_attack_gets_a_tactic_that_can_be_changed() {
    let mut desk = desk();
    let gaul = &mut desk.table.game.lands[place("gaul").index()];
    (gaul.owner, gaul.troops) = (Some(PlayerId(2)), Army::foot(7));
    desk.sight = desk.table.sight();
    desk.click(place("gaul"));
    assert_eq!(desk.march().and_then(|march| march.tactic), Some(Tactic::Flank));
    let [worst, best] = desk.forecast().expect("a forecast");
    assert!(
        matches!((worst, best), (Forecast::Theirs(_), Forecast::Ours(_))),
        "{worst:?} {best:?}"
    );
    desk.set_tactic(Tactic::Siege);
    desk.send(5);
    assert_eq!(desk.march().and_then(|march| march.tactic), Some(Tactic::Siege), "it stays");
    desk.set_stance(place("iberia"), Stance::Sortie);
    desk.undo();
    assert_ne!(desk.draft.stances.get(&place("iberia")), Some(&Stance::Sortie));
}

#[test]
fn every_kind_can_be_raised_and_sent_by_itself() {
    let mut desk = desk();
    let home = place("iberia");
    desk.table.game.lands[home.index()].troops = Army::new([4, 3, 1]);
    desk.sight = desk.table.sight();
    desk.recruit((home, Kind::Riders), 2);
    desk.recruit((home, Kind::Engines), 9);
    assert_eq!(desk.draft.recruits[&home], Army::new([0, 2, 1]), "ten gold pay no more");
    desk.click(place("gaul"));
    assert_eq!(desk.march().map(|march| march.troops), Some(Army::new([4, 3, 1])));
    desk.send_kind(Kind::Foot, -4);
    desk.send_kind(Kind::Riders, 5);
    assert_eq!(desk.march().map(|march| march.troops), Some(Army::new([0, 3, 1])));
    desk.plan_anew(|plan| (plan.shares, plan.kind) = (Shares::WAR, Some(Kind::Riders)));
    let raised: Army = desk.draft.recruits.values().copied().sum();
    assert_eq!(raised, Army::of(Kind::Riders, raised.count()));
}
