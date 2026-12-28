/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.173056
+ Revised: 	2026/12/28 15:01:49.544238
*/

//! What a rival orders in a turn.
//!
//! It takes the regions that give most for the fewest soldiers, keeps enough at home against what
//! it sees next door, and brings idle soldiers to the border.

use crate::diplomacy::would_betray;
use crate::skill::Skill;
use crate::temper::Temper;
use bromar_rules::{
    Band, Game, Ground, Lean, March, Orders, PlayerId, SOLDIER, Sight, Works, assault, defence,
    land_to_win, pace,
};
use bromar_steward::{Front, fitting_lean, forward, most_fed, stances, works_place};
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
    mind.orders
}

struct Mind<'a> {
    sight: &'a Sight,
    atlas: &'a Atlas,
    skill: Skill,
    world: Game,
    me: PlayerId,
    mine: Vec<RegionId>,
    /// Soldiers in each region that have no order yet.
    idle: Vec<u32>,
    orders: Orders,
}

/// A region worth taking.
struct Target {
    region: RegionId,
    /// Who holds it.
    owner: Option<PlayerId>,
    /// The strength it is defended with, and some more to be sure.
    hold: u32,
    /// Plain soldiers that it takes.
    need: u32,
    worth: u32,
}

impl<'a> Mind<'a> {
    fn new(sight: &'a Sight, atlas: &'a Atlas, skill: Skill) -> Self {
        let world = sight.known_world();
        let mine: Vec<_> = world.held_by(sight.me).collect();
        let mut idle = vec![0; world.lands.len()];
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

    fn free(&self, region: RegionId) -> u32 {
        self.idle[region.index()].saturating_sub(self.guard(region))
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
        let hold = Ground::of(&self.world, self.atlas, region).hold(land.troops + margin);
        let gives = region.region().food + region.region().gold;
        // Land of others weakens them too.
        let taken = land.owner.map_or(0, |owner| 2 + self.alarm(owner));
        let worth = gives + 2 + u32::from(land.castle) * 3 + taken;
        Some(Target { region, owner: land.owner, hold, need: hold / SOLDIER + 1, worth })
    }

    /// How much more it is worth to take land from a player who is close to winning.
    fn alarm(&self, owner: PlayerId) -> u32 {
        let close = self.sight.sizes[owner.index()] * 2 >= land_to_win(self.sight.world, 1);
        if close && self.skill == Skill::Fierce { 6 } else { 0 }
    }

    fn attack(&mut self) {
        for target in self.targets() {
            let mut near: Vec<_> = self.atlas.around(target.region).to_vec();
            near.retain(|region| self.free(*region) > 0);
            near.sort_by_key(|region| (Reverse(self.free(*region)), *region));
            for band in self.enough(&target, &near) {
                let Band { from, troops, tactic, .. } = band;
                self.send(March { from, to: target.region, troops, tactic });
            }
        }
    }

    /// The smallest number of armies that takes a target, or none if all together do not.
    fn enough(&self, target: &Target, near: &[RegionId]) -> Vec<Band> {
        let tactic = target.owner.map(|owner| self.skill.tactic(&self.world, (self.me, owner)));
        let strong =
            |bands: &[Band]| assault(self.atlas, target.region, (None, bands)) > target.hold;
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
        let last = bands.len() - 1;
        for troops in 1..=bands[last].troops {
            bands[last].troops = troops;
            if strong(&bands) {
                break;
            }
        }
        bands
    }

    /// Chooses how to defend against whoever is next door.
    fn defend(&mut self) {
        let choose = |foe| self.skill.stance(&self.world, (self.me, foe));
        self.orders.stances = stances(&self.front(), choose);
    }

    fn send(&mut self, march: March) {
        if march.troops > 0 {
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
        let mut missing = (need + need / 4).saturating_sub(self.free(camp));
        for from in near {
            let troops = missing.min(self.free(from));
            self.send(March::new((from, camp), troops));
            missing -= troops;
        }
    }

    /// Where to gather against a target that is not attacked yet, and the soldiers it takes.
    fn camp(&self, target: &Target) -> Option<(RegionId, u32)> {
        if self.orders.marches.iter().any(|march| march.to == target.region) {
            return None;
        }
        let around = self.atlas.around(target.region).iter().copied();
        let mine = around.filter(|region| self.front().owns(*region));
        let camp = mine.max_by_key(|region| (self.free(*region), Reverse(*region)))?;
        let near = self.world.connected(self.atlas, camp);
        let ready: u32 = near.iter().map(|region| self.free(*region)).sum();
        (ready >= target.need).then_some((camp, target.need))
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
        if self.sight.stores.gold < pace::CASTLE + reserve {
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
        let mut places: Vec<_> =
            self.mine.iter().copied().filter(|region| front.is_border(*region)).collect();
        // Where the strongest army is, not where most are lacking: soldiers spread evenly hold every
        // border and break none, and then a game never ends.
        places.sort_by_key(|region| {
            let castle = self.world.land(*region).castle;
            (Reverse(front.threat(*region)), Reverse(castle), *region)
        });
        for region in places {
            let troops = self.world.muster(region).min(gold / pace::RECRUIT).min(fed);
            if troops > 0 {
                gold -= troops * pace::RECRUIT;
                fed -= troops;
                self.orders.recruits.insert(region, troops);
            }
        }
    }
}
