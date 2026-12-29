/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.876448
+ Revised: 	2026/12/29 13:10:50.020625
*/

use crate::desk::{BLUE, Desk, GOLD, RED, place};
use bromar_rules::{Event, Goods, Offer, PactKind, Swap, Victory, pace};

#[test]
fn an_attack_on_a_partner_breaks_every_treaty_at_a_price() {
    let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 5);
    let desk = desk.sign(PactKind::Peace, RED, BLUE).sign(PactKind::Trade, BLUE, RED);
    let mut desk = desk.march(RED, ["gaul", "danube"], 9);
    let gold = desk.game.stores[0].gold;
    let events = desk.play();
    assert_eq!(events[0], Event::Betrayed { by: RED, of: BLUE });
    assert!(events[0].reaches(GOLD, &vec![false; desk.game.lands.len()]), "everybody hears of it");
    assert!(!desk.game.bound(RED, BLUE));
    assert_eq!(desk.game.betrayals, [1, 0, 0]);
    let income = desk.game.income(RED).gold;
    assert_eq!(desk.game.stores[0].gold, gold - pace::BETRAYAL + income);
}

#[test]
fn passage_opens_the_land_of_the_partner_and_no_further() {
    let desk = Desk::new().put(RED, "iberia", 6).put(BLUE, "gaul", 3);
    let closed = desk.game.reach(&desk.atlas, RED, place("iberia"));
    assert!(!closed.contains(&place("danube")));
    let desk = desk.sign(PactKind::Passage, BLUE, RED);
    let open = desk.game.reach(&desk.atlas, RED, place("iberia"));
    assert!(open.contains(&place("danube")) && !open.contains(&place("steppe")));
    let mut desk = desk.march(RED, ["iberia", "danube"], 4);
    desk.play();
    assert_eq!(desk.at("danube"), (Some(RED), 4));
    assert!(desk.game.bound(RED, BLUE));
}

#[test]
fn trade_and_tribute_are_paid_every_turn() {
    let desk = Desk::new().sign(PactKind::Trade, RED, BLUE);
    let mut desk = desk.sign(PactKind::Tribute(3), GOLD, BLUE);
    let before: Vec<_> = desk.game.stores.iter().map(|stores| stores.gold).collect();
    desk.play();
    let gained = |player: usize| desk.game.stores[player].gold as i32 - before[player] as i32;
    let own = |key: &str| place(key).region().gold as i32;
    assert_eq!(gained(0), own("alaska") + 2);
    assert_eq!(gained(1), own("coral-coast") + 2 + 3);
    assert_eq!(gained(2), own("cape") - 3);
}

#[test]
fn treaties_run_out() {
    let mut desk = Desk::new().sign(PactKind::Peace, RED, BLUE);
    for _ in 1..PactKind::Peace.length() {
        desk.play();
        assert!(desk.game.bound(RED, BLUE));
    }
    assert!(desk.play().iter().any(|event| matches!(event, Event::PactEnded(_))));
    assert!(!desk.game.bound(RED, BLUE));
}

#[test]
fn nobody_signs_the_same_treaty_twice_or_with_the_fallen() {
    let mut desk = Desk::new().sign(PactKind::Tribute(2), RED, BLUE);
    let offer = |to, kind| Offer { by: RED, to, kind, payer: RED, secret: true };
    assert!(!offer(BLUE, PactKind::Tribute(5)).stands(&desk.game));
    assert!(offer(BLUE, PactKind::Peace).stands(&desk.game));
    desk = desk.free("cape", 1);
    assert!(!offer(GOLD, PactKind::Peace).stands(&desk.game));
}

#[test]
fn allies_win_together_with_two_thirds() {
    let mut desk = Desk::new().sign(PactKind::Alliance, RED, BLUE);
    desk.game.victory = Victory::Dominion;
    let regions = desk.game.lands.len();
    for (index, land) in desk.game.lands.iter_mut().enumerate() {
        if land.owner.is_none() && index < regions * 2 / 3 + 2 {
            land.owner = Some(if index % 2 == 0 { RED } else { BLUE });
        }
    }
    assert_eq!(desk.game.victors().len(), 2);
    desk.game.pacts.clear();
    assert!(desk.game.victors().is_empty());
}

#[test]
fn a_conquest_ends_with_the_last_foe() {
    let mut desk = Desk::new().sign(PactKind::Alliance, RED, BLUE);
    for land in &mut desk.game.lands {
        land.owner = land.owner.or(Some(RED));
    }
    assert!(desk.game.victors().is_empty(), "gold still stands");
    desk.game.lands[place("cape").index()].owner = Some(BLUE);
    assert_eq!(desk.game.victors(), [RED, BLUE], "the whole world as allies");
    desk.game.pacts.clear();
    assert!(desk.game.victors().is_empty(), "one of the two is too many");
    desk = desk.put(RED, "cape", 1).put(RED, "coral-coast", 1).free("alaska", 1);
    assert_eq!(desk.game.victors(), [RED], "free land does not matter");
}

#[test]
fn whoever_surrenders_gives_everything_to_the_master() {
    let mut desk = Desk::new().put(BLUE, "nippon", 9).castle("nippon");
    desk.orders[1].surrender = true;
    let events = desk.play();
    assert_eq!(events.len(), 0, "nobody is master of the world");
    for land in desk.game.lands.iter_mut().filter(|land| land.owner.is_none()).take(25) {
        land.owner = Some(RED);
    }
    desk.orders[1].surrender = true;
    assert!(desk.play().contains(&Event::Surrendered { player: BLUE, to: RED }));
    let land = desk.game.land(place("nippon"));
    assert_eq!((land.owner, land.troops.count(), land.castle), (Some(RED), 1, true));
    assert_eq!(desk.game.held_by(BLUE).count(), 0);
}

#[test]
fn nobody_spends_the_price_of_a_broken_treaty_on_soldiers() {
    let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 5);
    let mut desk = desk.sign(PactKind::Peace, RED, BLUE).march(RED, ["gaul", "danube"], 9);
    desk.game.stores[0].gold = pace::BETRAYAL + 3;
    desk.orders[0].recruits.insert(place("gaul"), 4.into());
    let allowed = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert_eq!(desk.game.ledger(RED, &allowed).treason, pace::BETRAYAL);
    desk.play();
    assert_eq!(desk.at("gaul"), (Some(RED), 1), "three gold are left for one soldier");
}

#[test]
fn the_market_does_not_hide_gold_from_the_price_of_a_broken_treaty() {
    let desk = Desk::new().put(RED, "gaul", 9).put(BLUE, "danube", 5);
    let mut desk = desk.sign(PactKind::Peace, RED, BLUE).march(RED, ["gaul", "danube"], 9);
    desk.game.stores[0].gold = 20;
    desk.orders[0].swap = Some(Swap { sell: Goods::Gold, amount: 20 });
    let allowed = desk.orders[0].allowed(&desk.game, &desk.atlas, RED);
    assert_eq!(allowed.swap.map(|swap| swap.amount), Some(20 - pace::BETRAYAL));
    desk.play();
    assert_eq!(desk.game.stores[0].gold, desk.game.income(RED).gold, "nothing is left");
}
