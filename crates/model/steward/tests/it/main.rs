/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:02.060339
+ Revised: 	2026/12/28 15:01:53.194380
*/

//! Lets the steward run small realms.

use bromar_rules::{
    Army, Game, Goods, Kind, Land, Lean, March, Orders, PlayerId, Sight, Swap, Works, pace,
};
use bromar_steward::{Plan, Purpose, Shares, Work, arrange, close};
use bromar_world::{Atlas, RegionId, World};

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);

struct Realm {
    atlas: Atlas,
    game: Game,
    plan: Plan,
}

fn place(key: &str) -> RegionId {
    World::Few.find(key).expect("a region of that name")
}

impl Realm {
    /// Land of the player from the Atlantic to the steppe, and a rival in the east.
    fn new(gold: u32) -> Self {
        let atlas = Atlas::of(World::Few);
        let mut game = Game::new(&atlas, place("iberia"), (1, 1));
        game.lands.fill(Land::default());
        (game.stores[0].food, game.stores[0].gold) = (30, gold);
        let own = ["iberia", "gaul", "italy", "danube", "maghreb", "isles", "scandinavia"];
        let realm = Self { atlas, game, plan: Plan::default() };
        let realm = own.iter().fold(realm, |realm, key| realm.put(ME, key, 1));
        realm.put(FOE, "steppe", 6)
    }

    fn put(mut self, player: PlayerId, key: &str, troops: u32) -> Self {
        let land = Land { owner: Some(player), troops: Army::foot(troops), ..Land::default() };
        self.game.lands[place(key).index()] = land;
        self
    }

    fn planned(mut self, plan: Plan) -> Self {
        self.plan = plan;
        self
    }

    fn sight(&self) -> Sight {
        self.game.sight(&self.atlas, ME)
    }

    fn arrange(&self) -> Orders {
        arrange(&self.plan, &self.sight(), &self.atlas)
    }
}

const fn only(shares: Shares) -> Plan {
    Plan { shares, ..by_hand() }
}

/// A plan that does nothing by itself.
const fn by_hand() -> Plan {
    Plan {
        shares: Shares::NONE,
        work: Work::ByHand,
        forward: false,
        flag: None,
        kind: Some(Kind::Foot),
        purse: bromar_steward::Purse::EMPTY,
    }
}

#[test]
fn without_a_plan_nothing_is_ordered() {
    let orders = Realm::new(100).planned(by_hand()).arrange();
    // Only how to defend is chosen, and one may choose something else.
    assert_eq!(orders, Orders { stances: orders.stances.clone(), ..Orders::default() });
}

#[test]
fn soldiers_go_where_danger_is_or_to_the_flag() {
    let all = Shares { soldiers: 10, castles: 0, works: 0 };
    let realm = Realm::new(8).planned(only(all));
    assert_eq!(realm.arrange().recruits.into_iter().collect::<Vec<_>>().len(), 1);
    let first = |realm: &Realm| *realm.arrange().recruits.keys().next().expect("recruits");
    let danger = first(&realm);
    assert!(realm.atlas.touch(danger, place("steppe")), "{danger:?}");
    let flag = Plan { flag: Some(place("iberia")), ..only(all) };
    assert_eq!(first(&Realm::new(8).planned(flag)), place("iberia"));

    let many: Vec<_> = Realm::new(20).planned(flag).arrange().recruits.into_iter().collect();
    assert_eq!(many.iter().map(|(_, troops)| troops.count()).sum::<u32>(), 10);
    let near = |region: &RegionId| {
        *region == place("iberia") || realm.atlas.touch(*region, place("iberia"))
    };
    assert!(many.iter().all(|(region, _)| near(region)), "{many:?}");
}

#[test]
fn no_more_are_raised_than_can_eat() {
    // Enough soldiers that food ends before the places to raise more do.
    let mut realm = Realm::new(500).put(ME, "iberia", 30).planned(only(Shares::WAR));
    realm.game.stores[0].food = 0;
    let raised: u32 = realm.arrange().recruits.values().map(|army| army.count()).sum();
    let fed = realm.game.income(ME).food * pace::FED_BY_ONE;
    assert_eq!(raised + realm.game.army(ME), fed);
}

#[test]
fn small_shares_add_up_to_a_castle_and_a_mine() {
    let mut realm = Realm::new(0).planned(only(Shares::EVEN));
    let (mut castles, mut works) = (0, 0);
    for _ in 0..12 {
        realm.game.stores[0].gold += 15;
        let orders = realm.arrange();
        assert!(orders.cost() <= realm.game.stores[0].gold);
        assert_eq!(orders, orders.allowed(&realm.game, &realm.atlas, ME), "all of it is allowed");
        castles += orders.castles.len();
        works += orders.works.len();
        let sight = realm.sight();
        close(&mut realm.plan, &sight, &orders);
        realm.game.stores[0].gold = orders.left(sight.stores).gold;
    }
    // Of 180 gold, a tenth is for castles and two are for farms and mines.
    assert_eq!((castles, works), (1, 3));
}

#[test]
fn gold_spent_by_hand_comes_out_of_the_savings_first() {
    let mut realm = Realm::new(100).planned(only(Shares::EVEN));
    let mut orders = Orders::default();
    orders.castles.insert(place("gaul"));
    orders.swap = Some(Swap { sell: Goods::Gold, amount: 10 });
    let sight = realm.sight();
    close(&mut realm.plan, &sight, &orders);
    let left = orders.left(sight.stores).gold;
    assert_eq!(left, 75);
    // Ten were meant for castles, ten saved and twenty for works: 25 are gone.
    let purse = realm.plan.purse.holding(left, Shares::NONE);
    assert_eq!((purse.soldiers(), purse.castles(), purse.works()), (60, 0, 15));
}

#[test]
fn people_work_for_food_only_as_much_as_the_army_needs() {
    let fitting = Plan { work: Work::Fitting, ..by_hand() };
    let mut realm = Realm::new(0).planned(fitting);
    assert_eq!(realm.arrange().lean, Some(Lean::GOLD));
    realm = realm.put(ME, "iberia", 60);
    realm.game.stores[0].food = 0;
    let lean = realm.arrange().lean.expect("another work");
    assert!(lean > Lean::EVEN, "{lean:?}");
    realm.game.set_lean(ME, lean);
    assert_eq!(realm.arrange().lean, None, "it already is so");
}

#[test]
fn a_farm_is_built_when_people_already_work_for_food() {
    let plan = Plan { work: Work::Fitting, ..only(Shares { soldiers: 0, castles: 0, works: 10 }) };
    let built = |realm: Realm| *realm.arrange().works.values().next().expect("works");
    assert_eq!(built(Realm::new(12).planned(plan)), Works::Mine);
    let mut hungry = Realm::new(12).planned(plan).put(ME, "iberia", 80);
    hungry.game.stores[0].food = 0;
    assert_eq!(built(hungry), Works::Farm);
}

#[test]
fn idle_soldiers_leave_the_inner_land() {
    let forward = Plan { forward: true, ..by_hand() };
    // Around Gaul everything is the player's.
    let realm = Realm::new(0).planned(forward).put(ME, "gaul", 7);
    let marches = realm.arrange().marches;
    let from_gaul: Vec<_> = marches.iter().filter(|march| march.from == place("gaul")).collect();
    let [March { to, troops, .. }] = from_gaul[..] else { panic!("{marches:?}") };
    assert_eq!(troops.count(), 7);
    assert!(realm.atlas.touch(*to, place("steppe")));
    let flag = Plan { flag: Some(place("isles")), ..forward };
    let marches = realm.planned(flag).arrange().marches;
    assert!(marches.contains(&March::new((place("gaul"), place("isles")), 7)));
}

#[test]
fn a_larger_share_takes_from_the_savings_and_then_from_the_largest() {
    let set = |purpose, tenths| Shares::EVEN.with(purpose, tenths);
    assert_eq!(set(Purpose::Castles, 2), Shares { castles: 2, ..Shares::EVEN });
    assert_eq!(set(Purpose::Works, 5), Shares { soldiers: 4, castles: 1, works: 5 });
    assert_eq!(set(Purpose::Soldiers, 99), Shares { soldiers: 10, castles: 0, works: 0 });
    assert_eq!(set(Purpose::Soldiers, 0).saved(), 7);
}
