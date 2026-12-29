/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:09.607990
+ Revised: 	2026/12/29 11:17:40.073958
*/

//! Checks that a game read from a file can be played: every list has the right length, and every
//! region and player in it exists.

use crate::{Read, Unreadable};
use bromar_rules::{Army, Event, Kind, March, Offer, Pact, PlayerId};
use bromar_world::RegionId;

/// Most rivals that a table has room for.
const MOST_RIVALS: u8 = 5;
/// More soldiers or goods than any game brings together. Below it no sum can overflow.
const MOST_GOODS: u32 = 1_000_000;

impl Read {
    pub fn check(&self) -> Result<(), Unreadable> {
        let parts = [
            (self.lists_are_whole(), "a list has the wrong length"),
            (self.numbers_are_sane(), "a number is out of bounds"),
            (self.regions().all(|region| region.world() == self.game.world), "a strange region"),
            (self.players().all(|player| self.has(player)), "a strange player"),
        ];
        let wrong = parts.into_iter().find(|(right, _)| !right);
        wrong.map_or(Ok(()), |(_, what)| Err(Unreadable::Damaged(what.to_owned())))
    }

    fn has(&self, player: PlayerId) -> bool {
        player.0 <= self.setup.rivals
    }

    fn lists_are_whole(&self) -> bool {
        let players = usize::from(self.setup.rivals) + 1;
        (1..=MOST_RIVALS).contains(&self.setup.rivals)
            && self.game.lands.len() == self.game.world.list().len()
            && self.game.stores.len() == players
            && self.game.betrayals.len() == players
            && [0, players].contains(&self.game.leans.len())
            && !self.history.is_empty()
            && self.history.iter().all(|sizes| sizes.len() == players)
    }

    fn numbers_are_sane(&self) -> bool {
        let stores = self.game.stores.iter().flat_map(|stores| [stores.food, stores.gold]);
        let sizes = |army: Army| Kind::ALL.map(|kind| army.get(kind));
        let troops = self.game.lands.iter().flat_map(|land| sizes(land.troops));
        let marches = self.draft.marches.iter().flat_map(|march| sizes(march.troops));
        let recruits = self.draft.recruits.values().flat_map(|army| sizes(*army));
        let counts = self.game.betrayals.iter().copied().chain([self.game.turn]);
        let sold = self.draft.swap.iter().map(|swap| swap.amount);
        let mut all = stores.chain(sold).chain(troops).chain(marches).chain(recruits).chain(counts);
        all.all(|number| number <= MOST_GOODS)
            && self.game.turn > 0
            && self.plan.shares.fit()
            && self.plan.purse.is_sane(MOST_GOODS)
            && self.game.pacts.iter().all(|pact| pact.turns_left > 0)
    }

    fn regions(&self) -> impl Iterator<Item = RegionId> {
        let ends = |march: &March| [march.from, march.to];
        let draft = self.draft.marches.iter().flat_map(ends);
        let raised = self.draft.recruits.keys().chain(&self.draft.castles);
        let run =
            self.draft.works.keys().chain(self.draft.focus.keys()).chain(self.draft.stances.keys());
        let raised = raised.chain(run).chain(&self.plan.flag).copied();
        let news = self.news.iter().flat_map(places);
        draft.chain(raised).chain(news).chain([self.setup.home])
    }

    fn players(&self) -> impl Iterator<Item = PlayerId> {
        let owners = self.game.lands.iter().filter_map(|land| land.owner);
        let pacts = self.game.pacts.iter().flat_map(sides);
        let offers = self.offers.iter().flat_map(|Offer { by, to, payer, .. }| [*by, *to, *payer]);
        let news = self.news.iter().flat_map(who);
        owners.chain(pacts).chain(offers).chain(news).chain(self.game.winners.iter().copied())
    }
}

const fn sides(pact: &Pact) -> [PlayerId; 2] {
    [pact.one, pact.other]
}

fn places(event: &Event) -> Vec<RegionId> {
    match event {
        Event::Marched { march, .. } => vec![march.from, march.to],
        Event::Met { one, other } => vec![one.1.from, one.1.to, other.1.from, other.1.to],
        Event::Taken { region, .. }
        | Event::Held { region, .. }
        | Event::Built { region, .. }
        | Event::Improved { region, .. } => {
            vec![*region]
        }
        _ => Vec::new(),
    }
}

fn who(event: &Event) -> Vec<PlayerId> {
    match event {
        Event::Betrayed { by, of } | Event::Surrendered { player: by, to: of } => vec![*by, *of],
        Event::Met { one, other } => vec![one.0, other.0],
        Event::Taken { by, from, .. } => from.iter().chain([by]).copied().collect(),
        Event::Held { owner, against, .. } => owner.iter().chain(against).copied().collect(),
        Event::PactEnded(pact) => sides(pact).to_vec(),
        Event::Won(winners) => winners.clone(),
        Event::Marched { player, .. }
        | Event::Built { player, .. }
        | Event::Improved { player, .. }
        | Event::Deserted { player, .. }
        | Event::Fallen(player) => vec![*player],
    }
}
