/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.250938
+ Revised: 	2026/12/28 16:33:16.814417
*/

//! A game between one person and rivals.

use crate::diplomacy::{Refusal, answer, propose};
use crate::plan::plan;
use crate::skill::Skill;
use bromar_rules::{Event, Game, Offer, Orders, PlayerId, Sight, Victory, play_turn};
use bromar_steward::{Plan, arrange, close};
use bromar_world::{Atlas, RegionId};
use serde::{Deserialize, Serialize};

/// What is chosen before a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// The region the person starts from. It also says which world is played.
    pub home: RegionId,
    pub rivals: u8,
    pub skill: Skill,
    /// Seconds to give orders in each turn, if there is a limit.
    pub clock: Option<u16>,
    /// Decides where the rivals start.
    pub seed: u64,
    #[serde(default)]
    pub victory: Victory,
}

/// A running game. The person is always the first player.
#[derive(Clone, Debug)]
pub struct Table {
    pub setup: Setup,
    pub game: Game,
    pub atlas: Atlas,
    /// What the person wants to happen every turn.
    pub plan: Plan,
    /// What rivals propose to the person this turn.
    pub offers: Vec<Offer>,
    /// How many regions each player held at the start of every turn.
    pub history: Vec<Vec<u8>>,
}

/// What a turn brought, as far as the person learns of it.
#[derive(Clone, Debug)]
pub struct Report {
    pub events: Vec<Event>,
    /// The world as the person saw it before the turn.
    pub before: Sight,
}

impl Table {
    /// The person.
    pub const ME: PlayerId = PlayerId(0);

    /// Starts a game. The map has to be that of the home.
    #[must_use]
    pub fn new(atlas: Atlas, setup: Setup) -> Self {
        let mut game = Game::new(&atlas, setup.home, (setup.rivals, setup.seed));
        game.victory = setup.victory;
        let history = vec![sizes(&game)];
        Self { setup, game, atlas, plan: Plan::default(), offers: Vec::new(), history }
    }

    /// What the person sees now.
    #[must_use]
    pub fn sight(&self) -> Sight {
        self.game.sight(&self.atlas, Self::ME)
    }

    /// The orders that follow from the person's plan, before any is given by hand.
    #[must_use]
    pub fn arranged(&self) -> Orders {
        arrange(&self.plan, &self.sight(), &self.atlas)
    }

    /// Plays a turn with the person's orders and those of the rivals, who do not know them.
    pub fn end_turn(&mut self, mine: Orders) -> Report {
        let before = self.sight();
        close(&mut self.plan, &before, &mine.allowed(&self.game, &self.atlas, Self::ME));
        let mut seen = self.game.seen_by(&self.atlas, Self::ME);
        let rivals = self.game.players().skip(1);
        let mut orders = vec![mine];
        let skill = self.setup.skill;
        orders.extend(
            rivals.map(|rival| plan(&self.game.sight(&self.atlas, rival), &self.atlas, skill)),
        );
        let mut events = play_turn(&mut self.game, &self.atlas, &orders);
        for (seen, now) in seen.iter_mut().zip(self.game.seen_by(&self.atlas, Self::ME)) {
            *seen |= now;
        }
        events.retain(|event| event.reaches(Self::ME, &seen));
        self.history.push(sizes(&self.game));
        self.offers.clear();
        if self.game.winners.is_empty() {
            self.negotiate();
        }
        Report { events, before }
    }

    /// Lets rivals sign treaties with each other and leave offers for the person.
    fn negotiate(&mut self) {
        let skill = self.setup.skill;
        for rival in self.game.players().skip(1) {
            let wish = propose(&self.game.sight(&self.atlas, rival), &self.atlas, skill);
            let Some(offer) = wish.filter(|offer| offer.stands(&self.game)) else { continue };
            if offer.to == Self::ME {
                self.offers.push(offer);
            } else if self.asked(&offer).is_ok() {
                offer.sign(&mut self.game);
            }
        }
    }

    /// Proposes a treaty to a rival, who answers at once.
    ///
    /// # Errors
    /// Says why the rival does not sign.
    pub fn ask(&mut self, offer: Offer) -> Result<(), Refusal> {
        if !offer.stands(&self.game) {
            return Err(Refusal::Impossible);
        }
        self.asked(&offer)?;
        offer.sign(&mut self.game);
        Ok(())
    }

    /// What the rival that an offer is made to says.
    fn asked(&self, offer: &Offer) -> Result<(), Refusal> {
        let sight = self.game.sight(&self.atlas, offer.to);
        answer(&sight, &self.atlas, offer, self.setup.skill)
    }

    /// Signs an offer of a rival.
    pub fn accept(&mut self, offer: Offer) {
        if self.dismiss(offer) {
            offer.sign(&mut self.game);
        }
    }

    /// Takes an offer off the table. Tells whether it lay there.
    pub fn dismiss(&mut self, offer: Offer) -> bool {
        let before = self.offers.len();
        self.offers.retain(|other| *other != offer);
        self.offers.len() < before
    }
}

fn sizes(game: &Game) -> Vec<u8> {
    let held = |player| u8::try_from(game.held_by(player).count()).unwrap_or(u8::MAX);
    game.players().map(held).collect()
}
