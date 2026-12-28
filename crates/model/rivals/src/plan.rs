/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.173056
+ Revised: 	2026/12/28 02:02:25.276342
*/

//! What a rival orders in a turn.
//!
//! It takes the regions that give most for the fewest soldiers, keeps enough at home against what
//! it sees next door, and brings idle soldiers to the border.

use crate::diplomacy::would_betray;
use crate::skill::Skill;
use crate::temper::Temper;
use bromar_rules::{Game, March, Orders, PlayerId, Sight, defence, land_to_win, pace};
use bromar_world::{Atlas, RegionId};
use std::cmp::Reverse;

/// The orders of the player whose sight this is.
#[must_use]
pub fn plan(sight: &Sight, atlas: &Atlas, skill: Skill) -> Orders {
    let mut mind = Mind::new(sight, atlas, skill);
    mind.attack();
    if skill == Skill::Fierce {
        mind.follow_through();
    }
    mind.gather_at_the_border();
    mind.build();
    mind.recruit();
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
    /// Soldiers it takes.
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

    /// A player that might attack: somebody else without a treaty.
    fn foe(&self, region: RegionId) -> Option<PlayerId> {
        let owner = self.world.land(region).owner?;
        (owner != self.me && !self.world.bound(self.me, owner)).then_some(owner)
    }

    /// The largest army next door that might come.
    fn threat(&self, region: RegionId) -> u32 {
        let around = self.atlas.around(region).iter();
        let foes = around.filter(|next| self.foe(**next).is_some());
        foes.map(|next| self.world.land(*next).troops).max().unwrap_or(0)
    }

    /// Soldiers that should stay in a region.
    fn guard(&self, region: RegionId) -> u32 {
        let threat = self.threat(region);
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
        let walls =
            if land.troops + margin > 0 { defence(&self.world, self.atlas, region) } else { 0 };
        let gives = region.region().food + region.region().gold;
        // Land of others weakens them too.
        let taken = land.owner.map_or(0, |owner| 2 + self.alarm(owner));
        let worth = gives + 2 + u32::from(land.castle) * 3 + taken;
        Some(Target { region, need: land.troops + walls + margin + 1, worth })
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
            let ready: u32 = near.iter().map(|region| self.free(*region)).sum();
            if ready < target.need {
                continue;
            }
            let mut missing = target.need;
            for from in near {
                let troops = missing.min(self.free(from));
                self.send(March { from, to: target.region, troops });
                missing -= troops;
            }
        }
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
            let foes = around.filter(|next| **next != to && self.foe(**next).is_some());
            let spare = if foes.count() == 0 { self.idle[from.index()] } else { self.free(from) };
            self.send(March { from, to, troops: spare });
        }
    }

    /// Sends soldiers with nothing to do one step towards land that is not theirs.
    fn gather_at_the_border(&mut self) {
        let border: Vec<_> = self.mine.iter().copied().filter(|r| self.is_border(*r)).collect();
        let steps = self.atlas.steps_from(&border);
        for from in self.mine.clone() {
            let here = steps[from.index()];
            if here == 0 || here == u32::MAX {
                continue;
            }
            let closer = |next: &&RegionId| steps[next.index()] < here && self.mine.contains(next);
            if let Some(to) = self.atlas.around(from).iter().find(closer).copied() {
                self.send(March { from, to, troops: self.idle[from.index()] });
            }
        }
    }

    fn is_border(&self, region: RegionId) -> bool {
        self.atlas.around(region).iter().any(|next| {
            let owner = self.world.land(*next).owner;
            owner.is_none() || self.foe(*next).is_some()
        })
    }

    /// Walls the most threatened region once there is gold to spare.
    fn build(&mut self) {
        let reserve = if Temper::of(self.me) == Temper::Careful { 2 } else { 8 };
        if self.sight.stores.gold < pace::CASTLE + reserve {
            return;
        }
        let open = self.mine.iter().filter(|region| !self.world.land(**region).castle);
        let place = open.max_by_key(|region| (self.threat(**region), Reverse(**region)));
        if let Some(place) = place.filter(|place| self.threat(**place) >= 4) {
            self.orders.castles.insert(*place);
        }
    }

    /// Spends the rest on soldiers, where they are needed most, as long as they can be fed.
    fn recruit(&mut self) {
        let mut gold = self.sight.stores.gold.saturating_sub(self.orders.cost());
        gold = gold * self.skill.thrift() / 10;
        let food = self.sight.stores.food / 3 + self.world.income(self.me).food;
        let mut fed = (food * pace::FED_BY_ONE).saturating_sub(self.world.army(self.me));
        let mut places: Vec<_> = self.mine.iter().copied().filter(|r| self.is_border(*r)).collect();
        places.sort_by_key(|region| {
            let castle = self.world.land(*region).castle;
            (Reverse(self.threat(*region)), Reverse(castle), *region)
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
