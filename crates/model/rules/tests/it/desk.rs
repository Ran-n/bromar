/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.744486
+ Revised: 	2026/12/28 15:01:52.262843
*/

//! A small world to try things in.

use bromar_rules::{Army, Event, Game, Land, March, Offer, Orders, PactKind, PlayerId, play_turn};
use bromar_world::{Atlas, RegionId, World};

pub const RED: PlayerId = PlayerId(0);
pub const BLUE: PlayerId = PlayerId(1);
pub const GOLD: PlayerId = PlayerId(2);

pub struct Desk {
    pub atlas: Atlas,
    pub game: Game,
    pub orders: Vec<Orders>,
}

pub fn place(key: &str) -> RegionId {
    World::Few.find(key).expect("a region of that name")
}

impl Desk {
    /// Three players with a far home each, plenty of stores and nobody on the free land.
    pub fn new() -> Self {
        let atlas = Atlas::of(World::Few);
        let mut game = Game::new(&atlas, place("alaska"), (2, 1));
        game.lands.fill(Land::default());
        game.stores.iter_mut().for_each(|stores| (stores.food, stores.gold) = (1000, 100));
        let orders = vec![Orders::default(); 3];
        let desk = Self { atlas, game, orders };
        desk.put(RED, "alaska", 1).put(BLUE, "coral-coast", 1).put(GOLD, "cape", 1)
    }

    pub fn put(mut self, player: PlayerId, key: &str, troops: u32) -> Self {
        self.game.lands[place(key).index()] =
            Land { owner: Some(player), troops: Army::foot(troops), ..Land::default() };
        self
    }

    pub fn free(mut self, key: &str, troops: u32) -> Self {
        self.game.lands[place(key).index()] =
            Land { troops: Army::foot(troops), ..Land::default() };
        self
    }

    pub fn castle(mut self, key: &str) -> Self {
        self.game.lands[place(key).index()].castle = true;
        self
    }

    pub fn sign(mut self, kind: PactKind, one: PlayerId, other: PlayerId) -> Self {
        Offer { by: one, to: other, kind, payer: one, secret: false }.sign(&mut self.game);
        self
    }

    pub fn march(mut self, player: PlayerId, way: [&str; 2], troops: u32) -> Self {
        let march = March::new((place(way[0]), place(way[1])), troops);
        self.orders[player.index()].marches.push(march);
        self
    }

    pub fn play(&mut self) -> Vec<Event> {
        let orders = std::mem::replace(&mut self.orders, vec![Orders::default(); 3]);
        play_turn(&mut self.game, &self.atlas, &orders)
    }

    /// The owner and soldiers of a region.
    pub fn at(&self, key: &str) -> (Option<PlayerId>, u32) {
        let land = self.game.land(place(key));
        (land.owner, land.troops.count())
    }
}
