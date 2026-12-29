/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.873267
+ Revised: 	2026/12/29 12:02:11.919231
*/

//! The game on the table and what the person is doing with it.
//!
//! The panels and the map only read this and call its methods; the rules are in `bromar-rules`.

use crate::Prefs;
use bevy::prelude::*;
use bromar_rivals::{Refusal, Setup, Skill, Table, plan};
use bromar_rules::{
    Army, Event, Forecast, Kind, March, Offer, Orders, PactKind, PlayerId, Sight, Victory, half,
    pace,
};
use bromar_save::Saved;
use bromar_steward::Plan;
use bromar_world::{Atlas, RegionId, World};
use std::time::Duration;

/// Food and gold together that a home picked by chance gives at least.
const FAIR_HOME: u32 = 6;
/// How long the armies are seen marching.
const MARCH: Duration = Duration::from_millis(1700);
/// The same for those in a hurry.
const FAST_MARCH: Duration = Duration::from_millis(550);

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
pub struct Choice(pub Setup);

impl Default for Choice {
    fn default() -> Self {
        let home = World::Few.find("iberia").unwrap_or(World::Few.region(0));
        Self(Setup {
            home,
            rivals: 4,
            skill: Skill::default(),
            clock: None,
            seed: 0,
            victory: Victory::default(),
        })
    }
}

impl Choice {
    /// Picks another home by chance. The poorest land is left out, for a fair start.
    pub fn roll(&mut self, luck: u64) {
        let world = self.0.home.world();
        let fair = world.regions().filter(|region| {
            let gives = region.region();
            gives.food + gives.gold >= FAIR_HOME && *region != self.0.home
        });
        let homes: Vec<_> = fair.collect();
        let place = usize::try_from(luck % homes.len().max(1) as u64).unwrap_or(0);
        self.0.home = homes.get(place).copied().unwrap_or(self.0.home);
    }

    /// Divides the world in another way, with a home of the same name if there is one.
    pub fn divide(&mut self, world: World) {
        let same = world.find(self.0.home.region().key);
        self.0.home = same.unwrap_or(world.region(0));
    }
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
    /// Whether the panel of the whole realm is open.
    pub at_realm: bool,
    /// The next click says where soldiers go, also on the person's own land.
    pub moving: bool,
    pub news: Vec<Event>,
    /// The rival whose treaties are shown.
    pub partner: Option<PlayerId>,
    /// Whether the next treaty is proposed in secret.
    pub secret: bool,
    pub reply: Option<Reply>,
    /// The orders and the plan before each change, for taking changes back.
    past: Vec<(Orders, Plan)>,
    /// The orders before and after the price of a broken treaty took their gold.
    pub(crate) given_up: Option<(Orders, Orders)>,
}

/// How far the armies on screen have come, from 0 to 1.
#[derive(Resource, Debug)]
pub struct Marching(pub Timer);

pub fn build(app: &mut App) {
    app.init_state::<Stage>();
    app.insert_resource(WorldMap(Atlas::of(World::Few)));
    app.insert_resource(Marching(Timer::new(MARCH, TimerMode::Once)));
    app.init_resource::<Choice>();
    app.add_systems(OnEnter(Stage::March), set_out);
    app.add_systems(PreUpdate, unfold);
    app.add_systems(Update, march_on.run_if(in_state(Stage::March)));
}

/// Shows the map of the game on the table, or that of the next one.
fn unfold(
    stage: Res<State<Stage>>,
    choice: Res<Choice>,
    desk: Option<Res<Desk>>,
    mut map: ResMut<WorldMap>,
) {
    let desk = desk.filter(|_| *stage.get() != Stage::Start);
    let wanted = desk.map_or(choice.0.home.world(), |desk| desk.table.game.world);
    if map.0.world != wanted {
        map.0 = Atlas::of(wanted);
    }
}

fn set_out(prefs: Res<Prefs>, mut marching: ResMut<Marching>) {
    marching.0.set_duration(if prefs.0.hurry { FAST_MARCH } else { MARCH });
    marching.0.reset();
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
    pub fn new(atlas: Atlas, setup: Setup, plan: Plan) -> Self {
        let mut table = Table::new(atlas, setup);
        table.plan = plan;
        let draft = table.arranged();
        Self::lay_out(Saved { table, draft, news: Vec::new() })
    }

    /// Goes on with a game.
    #[must_use]
    pub fn lay_out(Saved { table, draft, news }: Saved) -> Self {
        let sight = table.sight();
        let home = table.setup.home;
        let still = sight.land(home).is_some_and(|land| land.owner == Some(Table::ME));
        Self {
            before: sight.clone(),
            sight,
            table,
            draft,
            chosen: still.then_some(home),
            aim: None,
            at_realm: false,
            moving: false,
            news,
            past: Vec::new(),
            given_up: None,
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
    pub fn idle(&self, region: RegionId) -> Army {
        let here = self.sight.land(region).map(|land| land.troops).unwrap_or_default();
        here - self.draft.leaving(region)
    }

    /// Gold that is not spent yet.
    #[must_use]
    pub fn purse(&self) -> u32 {
        self.draft.left(self.sight.stores).gold.saturating_sub(self.treason())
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
        self.at_realm = false;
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
            self.send(self.idle(from).count());
        }
        if self.march().is_none() {
            self.aim = None;
            return false;
        }
        true
    }

    /// Sets how many soldiers go on the march being prepared, of each kind as large a part.
    pub fn send(&mut self, troops: u32) {
        self.send_army(self.most().part(troops));
    }

    /// Sends more or fewer of one kind on the march being prepared.
    pub fn send_kind(&mut self, kind: Kind, change: i32) {
        let Some(march) = self.march() else { return };
        let wanted = march.troops.get(kind).saturating_add_signed(change);
        let troops = march.troops.with(kind, wanted).within(self.most());
        if !troops.is_empty() {
            self.send_army(troops);
        }
    }

    fn send_army(&mut self, troops: Army) {
        let (Some(from), Some(to)) = (self.chosen, self.aim) else { return };
        let before = self.draft.clone();
        self.note();
        let tactic = self.march().and_then(|march| march.tactic);
        let marches = &mut self.draft.marches;
        marches.retain(|march| (march.from, march.to) != (from, to));
        let troops = troops.within(self.idle(from));
        if !troops.is_empty() {
            let tactic = tactic.or_else(|| self.usual_tactic(to));
            self.draft.marches.push(March { from, to, troops, tactic });
        } else {
            self.aim = None;
        }
        self.weigh_treason();
        if self.draft == before {
            self.past.pop();
        }
    }

    /// Most soldiers that could go on the march being prepared.
    #[must_use]
    pub fn most(&self) -> Army {
        let from = self.chosen.map(|from| self.idle(from)).unwrap_or_default();
        from + self.march().map(|march| march.troops).unwrap_or_default()
    }

    /// Raises more or fewer recruits of a kind in a region.
    pub fn recruit(&mut self, (region, kind): (RegionId, Kind), change: i32) {
        let raised = self.draft.recruits.get(&region).copied().unwrap_or_default();
        let now = raised.get(kind);
        let room = self.table.game.muster(region).saturating_sub(raised.count());
        let most = now + room.min(self.purse() / kind.price());
        let wanted = raised.with(kind, now.saturating_add_signed(change).min(most));
        if wanted == raised {
            return;
        }
        self.note();
        if wanted.is_empty() {
            self.draft.recruits.remove(&region);
        } else {
            self.draft.recruits.insert(region, wanted);
        }
    }

    /// Orders a castle, or takes the order back.
    pub fn build_castle(&mut self, region: RegionId) {
        let ordered = self.draft.castles.contains(&region);
        if !ordered && self.purse() < pace::CASTLE {
            return;
        }
        self.note();
        if !self.draft.castles.remove(&region) {
            self.draft.castles.insert(region);
        }
    }

    /// Remembers how things are, before a change.
    pub(crate) fn note(&mut self) {
        self.past.push((self.draft.clone(), self.table.plan));
    }

    /// Whether there is a change to take back.
    #[must_use]
    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Takes back the last change of the orders.
    pub fn undo(&mut self) {
        if let Some(before) = self.past.pop() {
            (self.draft, self.table.plan) = before;
            self.given_up = None;
            self.aim = None;
            self.moving = false;
        }
    }

    /// Own regions at the border with soldiers that have no order.
    pub fn waiting(&self) -> impl Iterator<Item = RegionId> {
        let foreign =
            |region: RegionId| self.table.atlas.around(region).iter().any(|next| !self.owns(*next));
        let mine = self.table.game.world.regions().filter(|region| self.owns(*region));
        mine.filter(move |region| !self.idle(*region).is_empty() && foreign(*region))
    }

    /// Whether the person is master of the world and only has to finish a conquest.
    #[must_use]
    pub fn can_sweep(&self) -> bool {
        let held = self.sight.sizes[Table::ME.index()];
        self.sight.victory == Victory::Conquest && held >= half(self.sight.world)
    }

    /// Orders every attack that cannot fail as far as one sees, beside the orders given already.
    pub fn sweep(&mut self) {
        self.note();
        let atlas = &self.table.atlas;
        let mut wanted = plan(&self.sight, atlas, Skill::Fair).marches;
        wanted.retain(|march| !self.owns(march.to) && self.victim(march.to).is_none());
        let mut goals: Vec<_> = wanted.iter().map(|march| march.to).collect();
        goals.sort_unstable();
        goals.dedup();
        for to in goals {
            if self.draft.marches.iter().any(|march| march.to == to) {
                continue;
            }
            let mut tried = self.draft.clone();
            let there = wanted.iter().filter(|march| march.to == to);
            let there = there.map(|march| March {
                troops: march.troops.within(self.idle(march.from)),
                ..*march
            });
            tried.marches.extend(there.filter(|march| !march.troops.is_empty()));
            let [worst, _] = self.sight.outlook(&self.table.atlas, &tried, to);
            if matches!(worst, Forecast::Ours(_)) {
                self.draft = tried;
            }
        }
    }

    /// Opens the panel of the whole realm, or closes it.
    pub const fn turn_to_realm(&mut self) {
        self.at_realm = !self.at_realm;
        self.moving = false;
    }

    /// Chooses the next region that waits for orders.
    pub fn next_waiting(&mut self) {
        let after = |region: &RegionId| self.chosen.is_none_or(|chosen| *region > chosen);
        let next = self.waiting().find(after).or_else(|| self.waiting().next());
        if next.is_some() {
            self.chosen = next;
            self.at_realm = false;
            self.aim = None;
            self.moving = false;
        }
    }

    /// How the march being prepared would end, as far as the person can see: at worst and at best,
    /// because nobody knows how the other side will defend.
    #[must_use]
    pub fn forecast(&self) -> Option<[Forecast; 2]> {
        Some(self.sight.outlook(&self.table.atlas, &self.draft, self.march()?.to))
    }

    /// The partner that a march to this region would betray.
    #[must_use]
    pub fn victim(&self, region: RegionId) -> Option<PlayerId> {
        let owner = self.sight.land(region)?.owner?;
        self.table.game.bound(Table::ME, owner).then_some(owner)
    }

    /// The partner whose land a march crosses into the dark, who may hold that land too.
    #[must_use]
    pub fn perhaps_victim(&self, march: March) -> Option<PlayerId> {
        let atlas = &self.table.atlas;
        if self.sight.land(march.to).is_some() || atlas.touch(march.from, march.to) {
            return None;
        }
        let between = atlas.around(march.from).iter().filter(|way| atlas.touch(**way, march.to));
        between.filter_map(|way| self.victim(*way)).next()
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
        self.draft = self.table.arranged();
        self.past.clear();
        self.given_up = None;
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
