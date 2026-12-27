/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.873267
+ Revised: 	2026/12/27 21:30:51.873267
*/

//! The game on the table and what the person is doing with it.
//!
//! The panels and the map only read this and call its methods; the rules are in `bromar-rules`.

use bevy::prelude::*;
use bromar_rivals::{Refusal, Table};
use bromar_rules::{Event, Forecast, March, Offer, Orders, PactKind, PlayerId, Sight, pace};
use bromar_world::{Atlas, RegionId};
use std::time::Duration;

/// How long the armies are seen marching.
const MARCH: Duration = Duration::from_millis(1700);

/// The part of the game one is in.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stage {
    /// Picking a home.
    #[default]
    Start,
    /// Giving orders.
    Orders,
    /// Watching the armies march.
    March,
    /// Somebody has won, or the person has lost.
    Over,
}

/// The map of the world, also there before a game begins.
#[derive(Resource, Clone)]
pub struct WorldMap(pub Atlas);

/// What is chosen for the next game.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Homes {
    pub home: RegionId,
    pub rivals: u8,
}

/// How a rival answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub from: PlayerId,
    pub refusal: Option<Refusal>,
}

/// A running game and the orders being prepared.
#[derive(Resource, Clone)]
pub struct Desk {
    pub table: Table,
    /// What the person sees now.
    pub sight: Sight,
    /// What the person saw before the last turn.
    pub before: Sight,
    pub draft: Orders,
    pub chosen: Option<RegionId>,
    /// Where the march being prepared goes.
    pub aim: Option<RegionId>,
    /// The next click says where soldiers go, also on the person's own land.
    pub moving: bool,
    pub news: Vec<Event>,
    /// The rival whose treaties are shown.
    pub partner: Option<PlayerId>,
    /// Whether the next treaty is proposed in secret.
    pub secret: bool,
    pub reply: Option<Reply>,
}

/// How far the armies on screen have come, from 0 to 1.
#[derive(Resource, Debug)]
pub struct Marching(pub Timer);

pub fn build(app: &mut App) {
    app.init_state::<Stage>();
    app.insert_resource(WorldMap(Atlas::of_the_world()));
    app.insert_resource(Marching(Timer::new(MARCH, TimerMode::Once)));
    let iberia = RegionId::all().find(|region| region.region().key == "iberia");
    app.insert_resource(Homes { home: iberia.unwrap_or(RegionId(0)), rivals: 4 });
    app.add_systems(OnEnter(Stage::March), |mut marching: ResMut<Marching>| marching.0.reset());
    app.add_systems(Update, march_on.run_if(in_state(Stage::March)));
}

fn march_on(
    time: Res<Time>,
    desk: Res<Desk>,
    mut marching: ResMut<Marching>,
    mut next: ResMut<NextState<Stage>>,
) {
    if marching.0.tick(time.delta()).is_finished() {
        next.set(if desk.is_over() { Stage::Over } else { Stage::Orders });
    }
}

impl Desk {
    /// Begins a game.
    #[must_use]
    pub fn new(atlas: Atlas, homes: Homes, seed: u64) -> Self {
        let table = Table::new(atlas, homes.home, (homes.rivals, seed));
        let sight = table.sight();
        Self {
            before: sight.clone(),
            sight,
            table,
            draft: Orders::default(),
            chosen: Some(homes.home),
            aim: None,
            moving: false,
            news: Vec::new(),
            partner: None,
            secret: false,
            reply: None,
        }
    }

    #[must_use]
    pub fn owns(&self, region: RegionId) -> bool {
        self.sight.land(region).is_some_and(|land| land.owner == Some(Table::ME))
    }

    /// Soldiers in a region that have no order to leave.
    #[must_use]
    pub fn idle(&self, region: RegionId) -> u32 {
        let here = self.sight.land(region).map_or(0, |land| land.troops);
        here.saturating_sub(self.draft.leaving(region))
    }

    /// Gold that is not spent yet.
    #[must_use]
    pub fn purse(&self) -> u32 {
        self.sight.stores.gold.saturating_sub(self.draft.cost())
    }

    /// The march being prepared.
    #[must_use]
    pub fn march(&self) -> Option<March> {
        let (from, to) = (self.chosen?, self.aim?);
        self.draft.marches.iter().find(|march| march.from == from && march.to == to).copied()
    }

    /// Answers a click on a region: on one's own land it chooses it, and elsewhere it sends
    /// soldiers there from the chosen region when they can reach it.
    pub fn click(&mut self, region: RegionId) {
        if (self.moving || !self.owns(region)) && self.point_at(region) {
            return;
        }
        self.chosen = Some(region);
        self.aim = None;
        self.moving = false;
    }

    /// Sends soldiers from the chosen region. Tells whether they can go.
    pub fn point_at(&mut self, to: RegionId) -> bool {
        let Some(from) = self.chosen.filter(|from| self.owns(*from) && *from != to) else {
            return false;
        };
        let reach = self.table.game.reach(&self.table.atlas, Table::ME, from);
        if !reach.contains(&to) {
            return false;
        }
        self.aim = Some(to);
        self.moving = false;
        if self.march().is_none() {
            self.send(self.idle(from));
        }
        if self.march().is_none() {
            self.aim = None;
            return false;
        }
        true
    }

    /// Sets how many soldiers go on the march being prepared.
    pub fn send(&mut self, troops: u32) {
        let (Some(from), Some(to)) = (self.chosen, self.aim) else { return };
        let marches = &mut self.draft.marches;
        marches.retain(|march| (march.from, march.to) != (from, to));
        let troops = troops.min(self.idle(from));
        if troops > 0 {
            self.draft.marches.push(March { from, to, troops });
        } else {
            self.aim = None;
        }
    }

    /// Most soldiers that could go on the march being prepared.
    #[must_use]
    pub fn most(&self) -> u32 {
        let from = self.chosen.map_or(0, |from| self.idle(from));
        from + self.march().map_or(0, |march| march.troops)
    }

    /// Raises more or fewer recruits in a region.
    pub fn recruit(&mut self, region: RegionId, change: i32) {
        let now = self.draft.recruits.get(&region).copied().unwrap_or(0);
        let most = (now + self.purse() / pace::RECRUIT).min(self.table.game.muster(region));
        let wanted = now.saturating_add_signed(change).min(most);
        if wanted == 0 {
            self.draft.recruits.remove(&region);
        } else {
            self.draft.recruits.insert(region, wanted);
        }
    }

    /// Orders a castle, or takes the order back.
    pub fn build_castle(&mut self, region: RegionId) {
        if !self.draft.castles.remove(&region) && self.purse() >= pace::CASTLE {
            self.draft.castles.insert(region);
        }
    }

    /// How the march being prepared would end, as far as the person can see.
    #[must_use]
    pub fn forecast(&self) -> Option<Forecast> {
        Some(self.sight.forecast(&self.table.atlas, &self.draft, self.march()?.to))
    }

    /// The partner that a march to this region would betray.
    #[must_use]
    pub fn victim(&self, region: RegionId) -> Option<PlayerId> {
        let owner = self.sight.land(region)?.owner?;
        self.table.game.bound(Table::ME, owner).then_some(owner)
    }

    /// Proposes a treaty to the rival on show. In a tribute, `payer` pays.
    pub fn propose(&mut self, kind: PactKind, payer: PlayerId) {
        let Some(to) = self.partner else { return };
        let offer = Offer { by: Table::ME, to, kind, payer, secret: self.secret };
        self.reply = Some(Reply { from: to, refusal: self.table.ask(offer).err() });
        self.look_again();
    }

    /// Signs what a rival offers.
    pub fn accept(&mut self, offer: Offer) {
        self.table.accept(offer);
        self.look_again();
    }

    /// Treaties can open new land to the eye.
    fn look_again(&mut self) {
        self.sight = self.table.sight();
    }

    /// Carries out everybody's orders.
    pub fn end_turn(&mut self) {
        let report = self.table.end_turn(std::mem::take(&mut self.draft));
        self.news = report.events;
        self.before = report.before;
        self.look_again();
        self.aim = None;
        self.moving = false;
        self.reply = None;
        self.chosen = self.chosen.filter(|region| self.owns(*region));
        self.partner = self.partner.filter(|rival| self.sight.sizes[rival.index()] > 0);
    }

    #[must_use]
    pub fn is_over(&self) -> bool {
        !self.table.game.winners.is_empty() || self.sight.sizes[Table::ME.index()] == 0
    }
}
