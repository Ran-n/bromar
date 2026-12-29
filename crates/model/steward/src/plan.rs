/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:33:01.974703
+ Revised: 	2026/12/29 12:02:10.735709
*/

//! The plan of a player, and the orders that follow from it.

use crate::front::Front;
use crate::kinds::fitting_kind;
use crate::places::{forward, muster_places, works_place};
use crate::purse::Purse;
use crate::reading::{stance_against, stances};
use bromar_rules::{Army, Game, Kind, Lean, Orders, PlayerId, Sight, Works, pace};
use bromar_world::{Atlas, RegionId};
use serde::{Deserialize, Serialize};

/// Tenths of new gold for each purpose. What is left is saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shares {
    pub soldiers: u8,
    pub castles: u8,
    pub works: u8,
}

/// What gold is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Soldiers,
    Castles,
    Works,
}

impl Shares {
    /// Land first: farms and mines, and the soldiers it takes to grow.
    pub const GROW: Self = Self { soldiers: 5, castles: 0, works: 4 };
    pub const EVEN: Self = Self { soldiers: 6, castles: 1, works: 2 };
    pub const WAR: Self = Self { soldiers: 9, castles: 1, works: 0 };
    /// Everything is saved, and nothing is ordered by itself.
    pub const NONE: Self = Self { soldiers: 0, castles: 0, works: 0 };
    /// Tenths there are.
    pub const WHOLE: u8 = 10;

    /// Tenths that are saved.
    #[must_use]
    pub const fn saved(self) -> u8 {
        Self::WHOLE.saturating_sub(self.soldiers + self.castles + self.works)
    }

    #[must_use]
    pub const fn of(self, purpose: Purpose) -> u8 {
        match purpose {
            Purpose::Soldiers => self.soldiers,
            Purpose::Castles => self.castles,
            Purpose::Works => self.works,
        }
    }

    /// The shares with another one for a purpose. What the savings lack for it comes from the
    /// largest of the others.
    #[must_use]
    pub fn with(self, purpose: Purpose, tenths: u8) -> Self {
        let Self { mut soldiers, mut castles, mut works } = self;
        let [set, one, other] = match purpose {
            Purpose::Soldiers => [&mut soldiers, &mut castles, &mut works],
            Purpose::Castles => [&mut castles, &mut soldiers, &mut works],
            Purpose::Works => [&mut works, &mut soldiers, &mut castles],
        };
        *set = tenths.min(Self::WHOLE);
        while *set + *one + *other > Self::WHOLE {
            let largest = if *one >= *other { &mut *one } else { &mut *other };
            *largest -= 1;
        }
        Self { soldiers, castles, works }
    }

    /// Whether they come to no more than there is.
    #[must_use]
    pub fn fit(self) -> bool {
        let parts = [self.soldiers, self.castles, self.works].map(u32::from);
        parts.iter().sum::<u32>() <= u32::from(Self::WHOLE)
    }
}

/// Who decides what people work at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Work {
    /// Food for the army, and gold with the rest.
    #[default]
    Fitting,
    ByHand,
}

/// What a player wants to happen every turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub shares: Shares,
    pub work: Work,
    /// Whether idle soldiers go from the inner land to the border by themselves.
    pub forward: bool,
    /// Where soldiers gather, instead of where most are lacking.
    pub flag: Option<RegionId>,
    /// The soldiers to raise, or those that fit best against whoever is near.
    #[serde(default)]
    pub kind: Option<Kind>,
    /// The gold put aside at the end of the last turn.
    pub purse: Purse,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            shares: Shares::EVEN,
            work: Work::Fitting,
            forward: true,
            flag: None,
            kind: None,
            purse: Purse::default(),
        }
    }
}

impl Plan {
    /// The plan without what belongs to one game: the flag and the gold put aside.
    #[must_use]
    pub const fn habit(self) -> Self {
        Self { flag: None, purse: Purse::EMPTY, ..self }
    }
}

/// The orders that follow from a plan this turn.
#[must_use]
pub fn arrange(plan: &Plan, sight: &Sight, atlas: &Atlas) -> Orders {
    let mut world = sight.known_world();
    let purse = plan.purse.holding(sight.stores.gold, plan.shares);
    let mut orders = Orders::default();
    if plan.work == Work::Fitting {
        let army = world.army(sight.me) + purse.soldiers() / Kind::Foot.price();
        let lean = fitting_lean(&world, sight.me, army);
        orders.lean = Some(lean).filter(|lean| *lean != sight.lean);
        world.set_lean(sight.me, lean);
    }
    let front = Front { world: &world, atlas, me: sight.me };
    build(&mut orders, &front, purse);
    let fed = most_fed(&world, sight.me);
    let kind = plan.kind.unwrap_or_else(|| fitting_kind(&front, (purse.soldiers(), fed)));
    let mut troops = fed.min(purse.soldiers() / kind.price());
    for region in muster_places(&front, plan.flag) {
        let raised = troops.min(world.muster(region));
        if raised > 0 {
            orders.recruits.insert(region, Army::of(kind, raised));
            troops -= raised;
        }
    }
    orders.stances = stances(&front, |foe| stance_against(&world, foe));
    if plan.forward {
        let idle: Vec<Army> = world.lands.iter().map(|land| land.troops).collect();
        orders.marches = forward(&front, &idle, plan.flag);
    }
    orders
}

/// Walls where most soldiers stand next door, and a farm or a mine where it is safest.
fn build(orders: &mut Orders, front: &Front, purse: Purse) {
    if purse.castles() >= pace::CASTLE {
        let open = front.world.held_by(front.me);
        let open = open.filter(|region| !front.world.land(*region).castle);
        let place = open.map(|region| (front.threat(region), region)).max();
        orders.castles.extend(place.filter(|(threat, _)| *threat > 0).map(|(_, region)| region));
    }
    if purse.works() >= pace::WORKS
        && let Some(region) = works_place(front)
    {
        orders.works.insert(region, fitting_works(front.world, front.me));
    }
}

/// A farm when people already have to work more for food than their land asks for.
fn fitting_works(world: &Game, me: PlayerId) -> Works {
    if world.lean(me) > Lean::EVEN { Works::Farm } else { Works::Mine }
}

/// The work that brings most gold and still feeds an army of this size. A part of the stores may
/// be eaten too.
#[must_use]
pub fn fitting_lean(world: &Game, me: PlayerId, army: u32) -> Lean {
    let need = army.div_ceil(pace::FED_BY_ONE);
    let mut world = world.clone();
    let stock = world.stores[me.index()].food / 4;
    let feeds = |lean: &Lean| {
        world.set_lean(me, *lean);
        world.income(me).food + stock >= need
    };
    Lean::ALL.into_iter().find(feeds).unwrap_or(Lean::FOOD)
}

/// Most new soldiers that can be fed for some turns.
#[must_use]
pub fn most_fed(world: &Game, me: PlayerId) -> u32 {
    let food = world.stores[me.index()].food / 3 + world.income(me).food;
    (food * pace::FED_BY_ONE).saturating_sub(world.army(me))
}

/// Keeps what is put aside after a turn with these orders.
pub fn close(plan: &mut Plan, sight: &Sight, orders: &Orders) {
    let purse = plan.purse.holding(sight.stores.gold, plan.shares);
    let count = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
    let paid = (
        orders.recruits.values().copied().sum::<Army>().price(),
        count(orders.castles.len()) * pace::CASTLE,
        count(orders.works.len()) * pace::WORKS,
    );
    // Gold from the market and what was overspent count as savings.
    let treason = orders.treason(&sight.known_world(), sight.me);
    let left = orders.left(sight.stores).gold.saturating_sub(treason);
    plan.purse = purse.after(paid).holding(left, Shares::NONE);
}
