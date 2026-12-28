/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.398756
+ Revised: 	2026/12/28 19:08:42.442337
*/

//! Lets rivals play whole games.

mod beginner;

use beginner::{Manner, play};
use bromar_rivals::{Refusal, Setup, Skill, Table, answer, plan};
use bromar_rules::{
    Army, Event, Game, Kind, Offer, Orders, PactKind, PlayerId, Victory, half, play_turn,
};
use bromar_world::{Atlas, RegionId, World};

fn place(key: &str) -> RegionId {
    World::Few.find(key).expect("a region of that name")
}

fn table(seed: u64) -> Table {
    table_of(Skill::Fair, seed)
}

fn table_of(skill: Skill, seed: u64) -> Table {
    let setup = Setup {
        home: place("iberia"),
        rivals: 4,
        skill,
        clock: None,
        seed,
        victory: Victory::default(),
    };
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
            let troops =
                |orders: &Orders| orders.marches.iter().map(|m| m.troops.count()).sum::<u32>();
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
fn everybody_can_be_won_for_an_alliance() {
    for rival in 1..=4 {
        let ask = |skill, first: bool| {
            let mut table = table_of(skill, 1);
            assert!(!first || table.ask(offer(rival, PactKind::Trade)).is_ok());
            table.ask(offer(rival, PactKind::Alliance))
        };
        assert_eq!(ask(Skill::Gentle, false), Ok(()), "rival {rival} at once");
        assert_eq!(ask(Skill::Fair, true), Ok(()), "rival {rival} after another treaty");
    }
    let mut table = table_of(Skill::Fierce, 1);
    assert_eq!(table.ask(offer(1, PactKind::Alliance)), Err(Refusal::Unthreatened));
    assert_eq!(table.ask(offer(2, PactKind::Alliance)), Err(Refusal::Stranger));
    assert_eq!(table.ask(offer(2, PactKind::Trade)), Ok(()));
    assert_eq!(table.ask(offer(2, PactKind::Alliance)), Ok(()), "as the refusal said");
}

#[test]
fn a_refusal_names_what_stands_in_the_way() {
    let mut table = table_of(Skill::Fierce, 1);
    assert_eq!(table.ask(offer(1, PactKind::Peace)), Err(Refusal::NoUse));
    assert_eq!(table.ask(offer(1, PactKind::Tribute(3))), Ok(()), "gold changes its mind");
    let asked = Offer { payer: PlayerId(2), ..offer(2, PactKind::Tribute(2)) };
    assert_eq!(table.ask(asked), Err(Refusal::Unafraid));
    let ally = PlayerId(3);
    let friends = Offer { by: ally, payer: ally, ..offer(2, PactKind::Alliance) };
    friends.sign(&mut table.game);
    assert_eq!(table.ask(offer(2, PactKind::Trade)), Ok(()));
    assert_eq!(table.ask(offer(2, PactKind::Alliance)), Err(Refusal::Taken));
    // A large neighbour of a small person.
    for key in ["gaul", "maghreb", "italy", "isles"] {
        table.game.lands[place(key).index()].owner = Some(PlayerId(3));
    }
    assert_eq!(table.ask(offer(3, PactKind::Peace)), Err(Refusal::Prey));
}

#[test]
fn a_full_world_does_not_fall_asleep() {
    let mut table = table_of(Skill::Gentle, 1);
    let rivals = [1, 2, 3, 4].map(PlayerId);
    for (index, land) in table.game.lands.iter_mut().enumerate() {
        land.owner = Some(PlayerId(u8::try_from(index % 5).expect("five players")));
    }
    let friends = |to: &PlayerId| Offer {
        by: rivals[0],
        payer: rivals[0],
        to: *to,
        ..offer(1, PactKind::Peace)
    };
    assert_eq!(table.ask(offer(1, PactKind::Peace)), Ok(()), "it has other foes");
    table.game.pacts.clear();
    rivals[1..].iter().for_each(|other| friends(other).sign(&mut table.game));
    assert_eq!(table.ask(offer(1, PactKind::Peace)), Err(Refusal::LastFoe));
    table.setup.victory = Victory::Dominion;
    table.game.victory = Victory::Dominion;
    assert_eq!(table.ask(offer(1, PactKind::Peace)), Ok(()), "half of the world is enough");
}

#[test]
fn gentle_rivals_do_not_gang_up_on_the_person() {
    let mut offered = 0;
    for seed in 0..6 {
        let mut table = table_of(Skill::Gentle, seed);
        for _ in 0..40 {
            table.end_turn(Orders::default());
            offered += table.offers.len();
            let among = table.game.pacts.iter().find(|pact| !pact.binds(Table::ME));
            assert_eq!(among, None, "seed {seed}");
        }
    }
    assert!(offered > 10, "only {offered} offers to the person");
}

#[test]
fn nobody_deals_with_a_player_about_to_win() {
    let mut table = table(1);
    for land in
        table.game.lands.iter_mut().filter(|land| land.owner.is_none()).take(half(World::Few))
    {
        land.owner = Some(Table::ME);
    }
    let rival = table.game.sight(&table.atlas, PlayerId(2));
    let told = answer(&rival, &table.atlas, &offer(2, PactKind::Peace), Skill::Gentle);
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

/// How many of 32 games a person who plays simply wins.
fn wins(skill: Skill, manner: Manner) -> usize {
    let game = |(world, seed): (World, u64)| {
        let home = world.regions().nth(seed as usize * 11 % world.list().len());
        let setup = Setup {
            home: home.expect("a region"),
            rivals: 4,
            skill,
            clock: None,
            seed,
            victory: Victory::default(),
        };
        play(&Atlas::of(world), setup, manner)
    };
    let games = [World::Few, World::More].into_iter().flat_map(|w| (0..16).map(move |s| (w, s)));
    let games: Vec<_> = games.map(game).collect();
    let won = games.iter().filter(|game| game.won).count();
    let longest = games.iter().map(|game| game.turns).max();
    println!("{skill:?} {manner:?}: {won} won, {longest:?} turns at most");
    assert!(manner == Manner::Alone || games.iter().all(|game| game.allied));
    won
}

#[test]
fn whoever_plays_simply_wins_against_the_gentle_and_seldom_against_the_fierce() {
    let [gentle, fair, fierce] = Skill::ALL.map(|skill| wins(skill, Manner::Alone));
    assert!(gentle >= 26, "only {gentle} of 32 against the gentle");
    assert!(gentle >= fair + 8 && fair >= fierce + 3, "{gentle}, {fair}, {fierce}");
    assert!(wins(Skill::Gentle, Manner::Friendly) >= 20, "allies are no burden");
}

#[test]
fn games_come_to_an_end_in_every_world() {
    for world in World::ALL {
        let home = world.region(0);
        let setup = Setup {
            home,
            rivals: 4,
            skill: Skill::Fair,
            clock: None,
            seed: 3,
            victory: Victory::default(),
        };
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

/// The last islands have one way in, over the sea, and riders beat siege engines.
#[test]
fn islands_do_not_hold_out_against_the_rest_of_the_world() {
    let mut table = table(3);
    let islands = ["spice-islands", "papua", "outback", "coral-coast"].map(place);
    for (index, land) in table.game.lands.iter_mut().enumerate() {
        let island = islands.iter().any(|island| island.index() == index);
        land.owner = Some(if island { PlayerId(2) } else { Table::ME });
        land.troops = Army::of(if island { Kind::Riders } else { Kind::Engines }, 4);
        land.castle = island;
    }
    for _ in 0..30 {
        if table.game.winners.is_empty() {
            turn(&mut table);
        }
    }
    assert_eq!(table.game.winners, [Table::ME]);
}
