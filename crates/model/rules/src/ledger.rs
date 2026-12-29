/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:35:39.279728
+ Revised: 	2026/12/29 12:02:10.453472
*/

//! What a turn will bring and take, before it is played.

use crate::army::Army;
use crate::game::{Game, PlayerId, Stores};
use crate::orders::Orders;
use crate::pace;
use crate::pact::PactKind;

/// The goods of a player over one turn, if nobody takes or loses land.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    /// What there is before the turn.
    pub stores: Stores,
    /// What the visit to the market changes.
    pub market: (i64, i64),
    /// Gold for soldiers, for castles, and for farms and mines.
    pub paid: [u32; 3],
    /// Gold for treaties that the orders break, as far as there is any.
    pub treason: u32,
    /// What the land gives, farms and mines included.
    pub land: Stores,
    /// What trade treaties give, of each good.
    pub trade: u32,
    /// Gold that tributes bring, or cost.
    pub tribute: i64,
    /// What the army eats, new soldiers included.
    pub eaten: u32,
}

impl Ledger {
    /// How much food and gold change each turn, without what is only paid once.
    #[must_use]
    pub fn steady(&self) -> (i64, i64) {
        let food = i64::from(self.land.food + self.trade) - i64::from(self.eaten);
        (food, i64::from(self.land.gold + self.trade) + self.tribute)
    }

    /// Food and gold after the turn. Below zero, soldiers leave.
    #[must_use]
    pub fn next(&self) -> (i64, i64) {
        let (food, gold) = self.steady();
        let paid = self.paid.iter().sum::<u32>() + self.treason;
        (
            i64::from(self.stores.food) + self.market.0 + food,
            i64::from(self.stores.gold) + self.market.1 - i64::from(paid) + gold,
        )
    }
}

impl Game {
    /// The game once people work as a player orders, farms and mines included.
    #[must_use]
    pub fn worked(&self, player: PlayerId, orders: &Orders) -> Self {
        let mut after = self.clone();
        if let Some(lean) = orders.lean {
            after.set_lean(player, lean);
        }
        for (region, focus) in &orders.focus {
            after.lands[region.index()].focus = *focus;
        }
        for (region, works) in &orders.works {
            after.lands[region.index()].works = Some(*works);
        }
        after
    }

    /// What a turn with these orders brings a player who keeps the land there is now.
    #[must_use]
    pub fn ledger(&self, player: PlayerId, orders: &Orders) -> Ledger {
        let after = self.worked(player, orders);
        let stores = self.stores[player.index()];
        let sold = orders.market(stores);
        let change = |now: u32, then: u32| i64::from(then) - i64::from(now);
        let count = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
        let recruits: Army = orders.recruits.values().copied().sum();
        let trade = self.trade(player);
        let income = after.income(player);
        Ledger {
            stores,
            market: (change(stores.food, sold.food), change(stores.gold, sold.gold)),
            paid: [
                recruits.price(),
                count(orders.castles.len()) * pace::CASTLE,
                count(orders.works.len()) * pace::WORKS,
            ],
            treason: orders.treason(self, player).min(orders.left(stores).gold),
            land: Stores { food: income.food - trade, gold: income.gold - trade },
            trade,
            tribute: self.tribute(player),
            eaten: (self.army(player) + recruits.count()).div_ceil(pace::FED_BY_ONE),
        }
    }

    /// Food, and as much gold, that trade treaties give a player.
    #[must_use]
    pub fn trade(&self, player: PlayerId) -> u32 {
        let trades = self.pacts.iter().filter(|p| p.kind == PactKind::Trade && p.binds(player));
        u32::try_from(trades.count()).unwrap_or(0) * pace::TRADE
    }

    fn tribute(&self, player: PlayerId) -> i64 {
        let gold = self.pacts.iter().map(|pact| match pact.kind {
            PactKind::Tribute(gold) if pact.one == player => -i64::from(gold),
            PactKind::Tribute(gold) if pact.other == player => i64::from(gold),
            _ => 0,
        });
        gold.sum()
    }
}
