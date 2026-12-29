/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:35:39.395769
+ Revised: 	2026/12/29 12:02:12.156302
*/

//! What the person decides for the whole realm: the plan, the flag, what people work at, farms
//! and mines, and the market.

use crate::Desk;
use bromar_rivals::Table;
use bromar_rules::{
    Army, Game, Goods, Kind, Lean, Ledger, March, Orders, Stance, Stores, Swap, Tactic, Works, pace,
};
use bromar_steward::{Front, Plan, Work, fitting_kind, most_fed, tactic_against};
use bromar_world::RegionId;

/// What costs gold or brings it.
fn bought(orders: &Orders) -> impl PartialEq + '_ {
    (&orders.recruits, &orders.castles, &orders.works, orders.swap)
}

impl Desk {
    #[must_use]
    pub const fn plan(&self) -> &Plan {
        &self.table.plan
    }

    /// Changes the plan. What it orders this turn follows at once, and marches given by hand stay.
    pub fn plan_anew(&mut self, change: impl FnOnce(&mut Plan)) {
        let mut plan = self.table.plan;
        change(&mut plan);
        if plan == self.table.plan || !plan.shares.fit() {
            return;
        }
        self.note();
        let old = self.table.arranged();
        self.table.plan = plan;
        let new = self.table.arranged();
        self.draft.marches.retain(|march| !old.marches.contains(march));
        for march in &new.marches {
            let troops = march.troops.within(self.idle(march.from));
            if !troops.is_empty() {
                self.draft.marches.push(March { troops, ..*march });
            }
        }
        let lean = if plan.work == Work::ByHand { self.draft.lean } else { new.lean };
        let marches = std::mem::take(&mut self.draft.marches);
        let (focus, swap) = (std::mem::take(&mut self.draft.focus), self.draft.swap);
        let stances = std::mem::take(&mut self.draft.stances);
        self.draft = Orders { marches, focus, swap, lean, stances, ..new };
        self.keep_within_means();
    }

    /// A visit to the market can leave less than the plan counts on, and so can a broken treaty.
    fn keep_within_means(&mut self) {
        let Orders { recruits, castles, works, swap, .. } = self.affordable();
        self.draft = Orders { recruits, castles, works, swap, ..std::mem::take(&mut self.draft) };
    }

    /// Makes room for the price of a treaty that a march breaks now, or gives back what had made
    /// room for it once no march does.
    pub(crate) fn weigh_treason(&mut self) {
        if self.treason() > 0 {
            let whole = self.draft.clone();
            self.keep_within_means();
            if bought(&whole) != bought(&self.draft) && self.given_up.is_none() {
                self.given_up = Some((whole, self.draft.clone()));
            }
        } else if let Some((whole, cut)) = self.given_up.take()
            && bought(&cut) == bought(&self.draft)
        {
            let Orders { recruits, castles, works, swap, .. } = whole;
            self.draft =
                Orders { recruits, castles, works, swap, ..std::mem::take(&mut self.draft) };
        }
    }

    /// Gold for the treaties that the orders break, as far as the person can tell.
    pub(crate) fn treason(&self) -> u32 {
        self.draft.treason(&self.sight.known_world(), Table::ME)
    }

    /// The attack that the plan suggests against whoever holds a region.
    pub(crate) fn usual_tactic(&self, at: RegionId) -> Option<Tactic> {
        let owner = self.sight.land(at)?.owner.filter(|owner| *owner != Table::ME)?;
        Some(tactic_against(&self.sight.known_world(), owner))
    }

    /// Chooses how the march being prepared attacks. Every army that goes there follows.
    pub fn set_tactic(&mut self, tactic: Tactic) {
        let Some(march) = self.march().filter(|march| march.tactic != Some(tactic)) else { return };
        self.note();
        let together = self.draft.marches.iter_mut().filter(|other| other.to == march.to);
        together.for_each(|other| other.tactic = Some(tactic));
    }

    /// Chooses how a region is defended this turn.
    pub fn set_stance(&mut self, region: RegionId, stance: Stance) {
        if self.draft.stances.get(&region) != Some(&stance) {
            self.note();
            self.draft.stances.insert(region, stance);
        }
    }

    /// The soldiers that the plan raises now.
    #[must_use]
    pub fn usual_kind(&self) -> Kind {
        let world = self.sight.known_world();
        let front = Front { world: &world, atlas: &self.table.atlas, me: Table::ME };
        let means = (self.sight.stores.gold, most_fed(&world, Table::ME));
        self.plan().kind.unwrap_or_else(|| fitting_kind(&front, means))
    }

    /// Plants the flag, or takes it away from where it stands.
    pub fn plant_flag(&mut self, region: RegionId) {
        self.plan_anew(|plan| plan.flag = (plan.flag != Some(region)).then_some(region));
    }

    /// What people in the whole realm work at after this turn's orders.
    #[must_use]
    pub fn lean(&self) -> Lean {
        self.draft.lean.unwrap_or(self.sight.lean)
    }

    /// Decides by hand what people in the whole realm work at.
    pub fn set_lean(&mut self, lean: Lean) {
        if self.lean() == lean && self.plan().work == Work::ByHand {
            return;
        }
        self.note();
        self.table.plan.work = Work::ByHand;
        self.draft.lean = Some(lean).filter(|lean| *lean != self.sight.lean);
    }

    /// What a region works at of its own after this turn's orders.
    #[must_use]
    pub fn focus(&self, region: RegionId) -> Option<Lean> {
        let now = self.sight.land(region).and_then(|land| land.focus);
        self.draft.focus.get(&region).copied().unwrap_or(now)
    }

    /// Lets a region work at something of its own, or again at what the realm does.
    pub fn set_focus(&mut self, region: RegionId, focus: Option<Lean>) {
        if self.focus(region) == focus {
            return;
        }
        self.note();
        self.draft.focus.insert(region, focus);
    }

    /// Orders a farm or a mine, or takes the order back.
    pub fn improve(&mut self, region: RegionId, works: Works) {
        let ordered = self.draft.works.get(&region).copied();
        if ordered.is_none() && self.purse() < pace::WORKS {
            return;
        }
        self.note();
        if ordered == Some(works) {
            self.draft.works.remove(&region);
        } else {
            self.draft.works.insert(region, works);
        }
    }

    /// Goods that go to the market this turn.
    #[must_use]
    pub fn selling(&self, goods: Goods) -> u32 {
        self.draft.swap.filter(|swap| swap.sell == goods).map_or(0, |swap| swap.amount)
    }

    /// Takes more or fewer goods to the market. Selling one good ends the sale of the other.
    pub fn sell(&mut self, goods: Goods, change: i32) {
        let stores = self.sight.stores;
        let most = match goods {
            Goods::Food => stores.food,
            Goods::Gold => stores.gold.saturating_sub(self.draft.cost() + self.treason()),
        };
        let amount = self.selling(goods).saturating_add_signed(change).min(most);
        let swap = Swap { sell: goods, amount }.within(stores);
        let swap = Some(swap).filter(|swap| swap.amount > 0);
        let draft = Orders { swap, ..self.draft.clone() };
        // Gold from the market may already be spent.
        if draft.swap != self.draft.swap
            && draft.cost() + self.treason() <= draft.market(stores).gold
        {
            self.note();
            self.draft = draft;
        }
    }

    /// Whether idle soldiers of the inner land could come here.
    #[must_use]
    pub fn can_gather(&self, to: RegionId) -> bool {
        self.gathered(to) != self.draft.marches
    }

    /// Brings every idle soldier of the inner land here.
    pub fn gather(&mut self, to: RegionId) {
        let marches = self.gathered(to);
        if marches != self.draft.marches {
            self.note();
            self.draft.marches = marches;
            self.aim = None;
        }
    }

    fn gathered(&self, to: RegionId) -> Vec<March> {
        let world = self.sight.known_world();
        let front = Front { world: &world, atlas: &self.table.atlas, me: Table::ME };
        let near = world.connected(&self.table.atlas, to);
        let inner = near.into_iter().filter(|from| *from != to && !front.is_border(*from));
        let mut marches = self.draft.marches.clone();
        marches.retain(|march| front.is_border(march.from) || !self.owns(march.to));
        for from in inner {
            let leaving: Army =
                marches.iter().filter(|march| march.from == from).map(|march| march.troops).sum();
            let troops = world.land(from).troops - leaving;
            if !troops.is_empty() {
                marches.push(March::new((from, to), troops));
            }
        }
        marches
    }

    /// What a region in sight gives each turn after this turn's orders.
    #[must_use]
    pub fn harvest(&self, region: RegionId) -> Stores {
        self.worked().harvest(region)
    }

    /// The world in sight once people work as ordered.
    #[must_use]
    pub fn worked(&self) -> Game {
        self.sight.known_world().worked(Table::ME, &self.draft)
    }

    /// The orders as far as there is gold for them. Breaking a treaty can take the gold of recruits.
    #[must_use]
    pub fn affordable(&self) -> Orders {
        self.draft.allowed(&self.sight.known_world(), &self.table.atlas, Table::ME)
    }

    /// What this turn brings and takes.
    #[must_use]
    pub fn ledger(&self) -> Ledger {
        self.sight.known_world().ledger(Table::ME, &self.affordable())
    }
}
