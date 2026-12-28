/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.173056
+ Revised: 	2026/12/28 20:38:12.924915
*/

//! What a rival orders in a turn.
//!
//! It takes the regions that give most for the fewest soldiers, keeps enough at home against what
//! it sees next door, and brings idle soldiers to the border.

use crate::diplomacy::would_betray;
use crate::skill::Skill;
use crate::temper::Temper;
use bromar_rules::{
    Army, Band, Game, Ground, Kind, Lean, March, Orders, PlayerId, SOLDIER, Sight, Works, assault,
    defence, half, pace,
};
use bromar_steward::{Front, fitting_kind, fitting_lean, forward, most_fed, stances, works_place};
use bromar_world::{Atlas, RegionId};
use std::cmp::Reverse;

/// The orders of the player whose sight this is.
#[must_use]
pub fn plan(sight: &Sight, atlas: &Atlas, skill: Skill) -> Orders {
    let mut mind = Mind::new(sight, atlas, skill);
    mind.set_to_work();
    mind.attack();
    if skill == Skill::Fierce {
        mind.follow_through();
    }
    if skill != Skill::Gentle {
        mind.gather_for_an_assault();
    }
    mind.gather_at_the_border();
    mind.build();
    mind.improve();
    mind.recruit();
    mind.defend();
    mind.orders.surrender = mind.is_hopeless();
    mind.orders
}

/// The turn from which rivals spare no soldiers to end a war.
const LONG_WAR: u32 = 60;

struct Mind<'a> {
    sight: &'a Sight,
    atlas: &'a Atlas,
    skill: Skill,
    world: Game,
    me: PlayerId,
    mine: Vec<RegionId>,
    /// Soldiers in each region that have no order yet.
    idle: Vec<Army>,
    orders: Orders,
}

/// A region worth taking.
struct Target {
    region: RegionId,
    /// Who holds it.
    owner: Option<PlayerId>,
    /// Soldiers to reckon with beyond those that are seen there.
    margin: u32,
    /// Plain soldiers that it takes.
    need: u32,
    worth: u32,
}

impl<'a> Mind<'a> {
    fn new(sight: &'a Sight, atlas: &'a Atlas, skill: Skill) -> Self {
        let world = sight.known_world();
        let mine: Vec<_> = world.held_by(sight.me).collect();
        let mut idle = vec![Army::NONE; world.lands.len()];
        for region in &mine {
            idle[region.index()] = world.land(*region).troops;
        }
        let orders = Orders::default();
        Self { sight, atlas, skill, world, me: sight.me, mine, idle, orders }
    }

    const fn front(&self) -> Front<'_> {
        Front { world: &self.world, atlas: self.atlas, me: self.me }
    }

    /// Soldiers that should stay in a region.
    fn guard(&self, region: RegionId) -> u32 {
        let threat = self.front().threat(region);
        let walls = defence(&self.world, self.atlas, region);
        let wanted = match Temper::of(self.me) {
            Temper::Bold => threat / 3,
            Temper::Careful => threat / 2,
            Temper::Loyal | Temper::Sly => threat * 2 / 5,
        };
        wanted.saturating_sub(walls).max(u32::from(threat > 0))
    }

    /// Soldiers that may leave a region.
    fn free(&self, region: RegionId) -> Army {
        let idle = self.idle[region.index()];
        idle.part(idle.count().saturating_sub(self.guard(region)))
    }

    fn ready(&self, region: RegionId) -> u32 {
        self.free(region).worth()
    }

    fn targets(&self) -> Vec<Target> {
        let mut near: Vec<_> =
            self.mine.iter().flat_map(|mine| self.atlas.around(*mine)).copied().collect();
        near.sort_unstable();
        near.dedup();
        let mut targets: Vec<_> =
            near.into_iter().filter_map(|region| self.target(region)).collect();
        targets
            .sort_by_key(|target| (Reverse(target.worth * 12 / (target.need + 1)), target.region));
        targets
    }

    fn target(&self, region: RegionId) -> Option<Target> {
        let land = self.world.land(region);
        let bound = |owner| self.world.bound(self.me, owner);
        match land.owner {
            Some(owner) if owner == self.me => return None,
            Some(_) if self.sight.turn < self.skill.patience() => return None,
            Some(owner) if bound(owner) && !would_betray(self.sight, owner, region) => return None,
            _ => {}
        }
        let margin = land.owner.map_or(0, |_| Temper::of(self.me).margin() + self.skill.doubt());
        let hold = Ground::of(&self.world, self.atlas, region)
            .hold(land.troops + Army::foot(margin), Army::NONE);
        let gives = region.region().food + region.region().gold;
        // Land of others weakens them too.
        let taken = land.owner.map_or(0, |owner| 2 + self.alarm(owner));
        let worth = gives + 2 + u32::from(land.castle) * 3 + taken;
        Some(Target { region, owner: land.owner, margin, need: hold / SOLDIER + 1, worth })
    }

    /// How much more it is worth to take land from a player who is close to winning.
    fn alarm(&self, owner: PlayerId) -> u32 {
        let close = self.sight.sizes[owner.index()] * 2 >= half(self.sight.world);
        if close && self.skill == Skill::Fierce { 6 } else { 0 }
    }

    fn attack(&mut self) {
        let mut made = 0;
        for target in self.targets() {
            if made == self.skill.attacks() {
                return;
            }
            let mut near: Vec<_> = self.atlas.around(target.region).to_vec();
            near.retain(|region| self.ready(*region) > 0);
            near.sort_by_key(|region| (Reverse(self.ready(*region)), *region));
            let bands = self.enough(&target, &near);
            made += usize::from(!bands.is_empty());
            for band in bands {
                let Band { from, troops, tactic, .. } = band;
                self.send(March { from, to: target.region, troops, tactic });
            }
        }
    }

    /// The smallest number of armies that takes a target, or none if all together do not.
    fn enough(&self, target: &Target, near: &[RegionId]) -> Vec<Band> {
        let tactic = target.owner.map(|owner| self.skill.tactic(&self.world, (self.me, owner)));
        let strong = |bands: &[Band]| self.is_strong(target, bands);
        let mut bands = Vec::new();
        for from in near {
            bands.push(Band { player: self.me, from: *from, troops: self.free(*from), tactic });
            if strong(&bands) {
                break;
            }
        }
        if !strong(&bands) {
            return Vec::new();
        }
        // The last of them sends no more than it takes.
        let target = &Target { margin: target.margin + self.raised(target), ..*target };
        let strong = |bands: &[Band]| self.is_strong(target, bands);
        let last = bands.len() - 1;
        let all = bands[last].troops;
        for troops in 1..=all.count() {
            bands[last].troops = all.part(troops);
            if strong(&bands) {
                break;
            }
        }
        bands
    }

    /// Recruits to reckon with besides the soldiers that are there, when it is time to make an end:
    /// against somebody much smaller, or in a long war. Otherwise a few of them would hold a last
    /// corner for ever. To always reckon with them would make rivals too hard for most people.
    fn raised(&self, target: &Target) -> u32 {
        let size = |player: PlayerId| self.sight.sizes[player.index()];
        let small = target.owner.is_some_and(|owner| size(owner) * 4 <= size(self.me));
        let late = target.owner.is_some() && self.sight.turn >= LONG_WAR;
        if small || late { self.world.muster(target.region) } else { 0 }
    }

    /// Whether armies take a target together, by what is known of it.
    fn is_strong(&self, target: &Target, bands: &[Band]) -> bool {
        let ground = Ground::of(&self.world, self.atlas, target.region);
        let there = self.world.land(target.region).troops + Army::foot(target.margin);
        let all: Army = bands.iter().map(|band| band.troops).sum();
        assault(self.atlas, target.region, (None, there), bands) > ground.hold(there, all)
    }

    /// Whether it holds next to nothing while another player is master of the world. The end of a
    /// conquest would drag if the last corners had to be taken one by one.
    fn is_hopeless(&self) -> bool {
        let all = self.sight.sizes.iter();
        let master = all.max().is_some_and(|most| *most >= half(self.sight.world));
        master && self.mine.len() * pace::HOPELESS <= self.world.lands.len()
    }

    /// Chooses how to defend against whoever is next door.
    fn defend(&mut self) {
        let choose = |foe| self.skill.stance(&self.world, (self.me, foe));
        self.orders.stances = stances(&self.front(), choose);
    }

    fn send(&mut self, march: March) {
        if !march.troops.is_empty() {
            self.idle[march.from.index()] -= march.troops;
            self.orders.marches.push(march);
        }
    }

    /// Joins an attack with every soldier that would be left behind with nothing to guard.
    fn follow_through(&mut self) {
        let goals: Vec<_> =
            self.orders.marches.iter().map(|march| (march.from, march.to)).collect();
        for (from, to) in goals {
            let around = self.atlas.around(from).iter();
            let foes = around.filter(|next| **next != to && self.front().foe(**next).is_some());
            let spare = if foes.count() == 0 { self.idle[from.index()] } else { self.free(from) };
            let tactic = self.orders.marches.iter().find(|march| march.to == to);
            let tactic = tactic.and_then(|march| march.tactic);
            self.send(March { from, to, troops: spare, tactic });
        }
    }

    /// Brings soldiers from the whole realm next to the best target that no single border is strong
    /// enough to take, if all of them together are.
    fn gather_for_an_assault(&mut self) {
        let Some((camp, need)) = self.targets().iter().find_map(|target| self.camp(target)) else {
            return;
        };
        let steps = self.atlas.steps_from(&[camp]);
        let mut near = self.world.connected(self.atlas, camp);
        near.retain(|region| *region != camp);
        near.sort_by_key(|region| (steps[region.index()], *region));
        // Some more than it takes, because the other side does not sleep.
        let mut missing = (need + need / 4).saturating_sub(self.ready(camp));
        for from in near {
            let troops = self.free(from).part(missing);
            self.send(March::new((from, camp), troops));
            missing = missing.saturating_sub(troops.worth());
        }
    }

    /// Where to gather against a target that is not attacked yet, and the plain soldiers that it
    /// takes from there: more than usual over the sea, or against a kind that beats one's own.
    fn camp(&self, target: &Target) -> Option<(RegionId, u32)> {
        if self.orders.marches.iter().any(|march| march.to == target.region) {
            return None;
        }
        let around = self.atlas.around(target.region).iter().copied();
        let mine = around.filter(|region| self.front().owns(*region));
        let camp = mine.max_by_key(|region| (self.ready(*region), Reverse(*region)))?;
        let near = self.world.connected(self.atlas, camp);
        let ready: Army = near.iter().map(|region| self.free(*region)).sum();
        let mut sent = target.need.min(ready.count());
        loop {
            let troops = ready.part(sent);
            let band = Band { player: self.me, from: camp, troops, tactic: None };
            if self.is_strong(target, &[band]) {
                return Some((camp, troops.worth()));
            }
            if sent == ready.count() {
                return None;
            }
            sent = (sent + sent / 8 + 1).min(ready.count());
        }
    }

    /// Sends soldiers with nothing to do to the border.
    fn gather_at_the_border(&mut self) {
        let marches = forward(&self.front(), &self.idle, None);
        marches.into_iter().for_each(|march| self.send(march));
    }

    /// Lets people work for the gold that is left once the army eats.
    fn set_to_work(&mut self) {
        let lean = fitting_lean(&self.world, self.me, self.world.army(self.me));
        self.orders.lean = Some(lean).filter(|lean| *lean != self.sight.lean);
        self.world.set_lean(self.me, lean);
    }

    /// Improves a safe region once there is gold to spare.
    fn improve(&mut self) {
        let gold = self.sight.stores.gold.saturating_sub(self.orders.cost());
        if self.skill == Skill::Gentle || gold < pace::WORKS {
            return;
        }
        let front = self.front();
        let place = works_place(&front).filter(|place| front.threat(*place) == 0);
        if let Some(place) = place {
            let short = self.world.lean(self.me) > Lean::EVEN;
            self.orders.works.insert(place, if short { Works::Farm } else { Works::Mine });
        }
    }

    /// Walls the most threatened region once there is gold to spare.
    fn build(&mut self) {
        let reserve = if Temper::of(self.me) == Temper::Careful { 2 } else { 8 };
        if self.skill == Skill::Gentle || self.sight.stores.gold < pace::CASTLE + reserve {
            return;
        }
        let open = self.mine.iter().filter(|region| !self.world.land(**region).castle);
        let place = open.max_by_key(|region| (self.front().threat(**region), Reverse(**region)));
        if let Some(place) = place.filter(|place| self.front().threat(**place) >= 4) {
            self.orders.castles.insert(*place);
        }
    }

    /// Spends the rest on soldiers, where they are needed most, as long as they can be fed.
    fn recruit(&mut self) {
        let mut gold = self.sight.stores.gold.saturating_sub(self.orders.cost());
        gold = gold * self.skill.thrift() / 10;
        let mut fed = most_fed(&self.world, self.me);
        let front = self.front();
        let kind = match self.skill {
            Skill::Gentle => Kind::Foot,
            Skill::Fair | Skill::Fierce => fitting_kind(&front, (gold, fed)),
        };
        let mut places: Vec<_> =
            self.mine.iter().copied().filter(|region| front.is_border(*region)).collect();
        // Where the strongest army is, not where most are lacking: soldiers spread evenly hold every
        // border and break none, and then a game never ends.
        places.sort_by_key(|region| {
            let castle = self.world.land(*region).castle;
            (Reverse(front.threat(*region)), Reverse(castle), *region)
        });
        for region in places {
            let troops = self.world.muster(region).min(gold / kind.price()).min(fed);
            if troops > 0 {
                gold -= troops * kind.price();
                fed -= troops;
                self.orders.recruits.insert(region, Army::of(kind, troops));
            }
        }
    }
}
