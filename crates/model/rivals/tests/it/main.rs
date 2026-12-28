/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.398756
+ Revised: 	2026/12/28 02:02:25.480382
*/

//! Lets rivals play whole games.

use bromar_rivals::{Refusal, Setup, Skill, Table, answer, plan};
use bromar_rules::{Event, Game, Offer, Orders, PactKind, PlayerId, land_to_win, play_turn};
use bromar_world::{Atlas, RegionId, World};

fn place(key: &str) -> RegionId {
    World::Few.find(key).expect("a region of that name")
}

fn table(seed: u64) -> Table {
    let setup = Setup { home: place("iberia"), rivals: 4, skill: Skill::Fair, clock: None, seed };
    Table::new(Atlas::of(World::Few), setup)
}

fn offer(to: u8, kind: PactKind) -> Offer {
    Offer { by: Table::ME, to: PlayerId(to), kind, payer: Table::ME, secret: false }
}

/// Lets a rival play for the person too.
fn turn(table: &mut Table) -> Vec<Event> {
    let orders = plan(&table.sight(), &table.atlas, Skill::Fair);
    table.end_turn(orders).events
}

#[test]
fn everybody_starts_alone_and_far_from_the_others() {
    for seed in 0..20 {
        let table = table(seed);
        let homes: Vec<_> =
            table.game.players().flat_map(|player| table.game.held_by(player)).collect();
        assert_eq!(homes.len(), 5, "one region each");
        for home in &homes {
            let steps = table.atlas.steps_from(&[*home]);
            assert!(homes.iter().all(|other| other == home || steps[other.index()] >= 2));
        }
    }
}

#[test]
fn rivals_only_give_orders_the_rules_allow() {
    let mut table = table(3);
    for _ in 0..25 {
        for rival in table.game.players() {
            let orders = plan(&table.game.sight(&table.atlas, rival), &table.atlas, Skill::Fierce);
            let allowed = orders.allowed(&table.game, &table.atlas, rival);
            assert_eq!(allowed.cost(), orders.cost());
            let troops = |orders: &Orders| orders.marches.iter().map(|m| m.troops).sum::<u32>();
            assert_eq!(troops(&allowed), troops(&orders));
        }
        turn(&mut table);
    }
}

#[test]
fn rivals_grow_fight_and_deal() {
    let (mut fights, mut pacts, mut ended) = (0, 0, 0);
    for seed in 0..8 {
        let mut table = table(seed);
        for _ in 0..60 {
            for event in turn(&mut table) {
                fights += u32::from(matches!(event, Event::Taken { from: Some(_), .. }));
            }
            pacts += table.game.pacts.len();
            if !table.game.winners.is_empty() {
                ended += 1;
                break;
            }
        }
        let free = table.game.lands.iter().filter(|land| land.owner.is_none()).count();
        assert!(free < 8, "seed {seed}: {free} regions are still free");
    }
    assert!(fights > 30, "only {fights} regions were taken from others");
    assert!(pacts > 50, "only {pacts} treaties");
    assert!(ended >= 4, "only {ended} of 8 games came to an end");
}

#[test]
fn rivals_sign_what_helps_them_and_remember_betrayal() {
    let mut table = table(1);
    assert_eq!(table.ask(offer(2, PactKind::Trade)), Ok(()));
    assert_eq!(table.ask(offer(2, PactKind::Trade)), Err(Refusal::Impossible));
    table.game.betrayals[0] = 1;
    assert_eq!(table.ask(offer(3, PactKind::Trade)), Err(Refusal::Distrust));
}

#[test]
fn nobody_deals_with_a_player_about_to_win() {
    let mut table = table(1);
    for land in table.game.lands.iter_mut().filter(|land| land.owner.is_none()).take(14) {
        land.owner = Some(Table::ME);
    }
    assert!(14 < land_to_win(World::Few, 1));
    let rival = table.game.sight(&table.atlas, PlayerId(2));
    let told = answer(&rival, &table.atlas, &offer(2, PactKind::Peace));
    assert_eq!(told, Err(Refusal::TooStrong));
}

#[test]
fn an_accepted_offer_binds_and_a_dismissed_one_does_not() {
    let mut table = table(1);
    let one = Offer { by: PlayerId(1), to: Table::ME, ..offer(0, PactKind::Peace) };
    let other = Offer { by: PlayerId(2), to: Table::ME, ..offer(0, PactKind::Peace) };
    table.offers = vec![one, other];
    table.accept(one);
    assert!(table.dismiss(other));
    table.accept(other);
    assert!(table.game.bound(Table::ME, PlayerId(1)) && !table.game.bound(Table::ME, PlayerId(2)));
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let play = || {
        let mut table = table(9);
        (0..15).for_each(|_| drop(turn(&mut table)));
        table.game
    };
    assert_eq!(play(), play());
}

/// Plays one skill against another, two players each, and tells how many regions each side holds.
fn duel(world: World, skills: [Skill; 2], seed: u64) -> [usize; 2] {
    let atlas = Atlas::of(world);
    let home = world.regions().nth((seed * 7) as usize % world.list().len()).expect("a region");
    let mut game = Game::new(&atlas, home, (3, seed));
    // The seats change sides, so that no character always plays the same skill.
    let side = |player: PlayerId| usize::from(player.0.is_multiple_of(2) == seed.is_multiple_of(2));
    for _ in 0..40 {
        let orders: Vec<_> = game
            .players()
            .map(|player| plan(&game.sight(&atlas, player), &atlas, skills[side(player)]))
            .collect();
        play_turn(&mut game, &atlas, &orders);
        if !game.winners.is_empty() {
            break;
        }
    }
    let mut held = [0; 2];
    game.players().for_each(|player| held[side(player)] += game.held_by(player).count());
    held
}

#[test]
fn better_skills_hold_more_land() {
    for pair in Skill::ALL.windows(2) {
        let duels = (0..24).map(|seed| duel(World::Few, [pair[1], pair[0]], seed));
        let [better, worse] = duels.fold([0, 0], |sum, one| [sum[0] + one[0], sum[1] + one[1]]);
        println!("{:?} {better}, {:?} {worse}", pair[1], pair[0]);
        assert!(better * 10 > worse * 11, "{:?} holds {better} and {:?} {worse}", pair[1], pair[0]);
    }
}

#[test]
fn games_come_to_an_end_in_every_world() {
    for world in World::ALL {
        let home = world.region(0);
        let setup = Setup { home, rivals: 4, skill: Skill::Fair, clock: None, seed: 3 };
        let mut table = Table::new(Atlas::of(world), setup);
        let mut turns = 0;
        while table.game.winners.is_empty() && turns < 400 {
            turn(&mut table);
            turns += 1;
        }
        println!("{world:?}: {turns} turns");
        assert!(turns < 400, "{world:?} never ends");
        assert_eq!(table.history.len(), turns + 1);
    }
}
