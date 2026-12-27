/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.250938
+ Revised: 	2026/12/27 21:30:48.250938
*/

//! A game between one person and rivals.

use crate::diplomacy::{Refusal, answer, propose};
use crate::plan::plan;
use bromar_rules::{Event, Game, Offer, Orders, PlayerId, Sight, play_turn};
use bromar_world::{Atlas, RegionId};

/// A running game. The person is always the first player.
#[derive(Clone, Debug)]
pub struct Table {
    pub game: Game,
    pub atlas: Atlas,
    /// What rivals propose to the person this turn.
    pub offers: Vec<Offer>,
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

    /// Starts a game with this many rivals.
    #[must_use]
    pub fn new(atlas: Atlas, home: RegionId, (rivals, seed): (u8, u64)) -> Self {
        let game = Game::new(&atlas, home, (rivals, seed));
        Self { game, atlas, offers: Vec::new() }
    }

    /// What the person sees now.
    #[must_use]
    pub fn sight(&self) -> Sight {
        self.game.sight(&self.atlas, Self::ME)
    }

    /// Plays a turn with the person's orders and those of the rivals, who do not know them.
    pub fn end_turn(&mut self, mine: Orders) -> Report {
        let before = self.sight();
        let mut seen = self.game.seen_by(&self.atlas, Self::ME);
        let rivals = self.game.players().skip(1);
        let mut orders = vec![mine];
        orders.extend(rivals.map(|rival| plan(&self.game.sight(&self.atlas, rival), &self.atlas)));
        let mut events = play_turn(&mut self.game, &self.atlas, &orders);
        for (seen, now) in seen.iter_mut().zip(self.game.seen_by(&self.atlas, Self::ME)) {
            *seen |= now;
        }
        events.retain(|event| event.reaches(Self::ME, &seen));
        self.offers.clear();
        if self.game.winners.is_empty() {
            self.negotiate();
        }
        Report { events, before }
    }

    /// Lets rivals sign treaties with each other and leave offers for the person.
    fn negotiate(&mut self) {
        for rival in self.game.players().skip(1) {
            let wish = propose(&self.game.sight(&self.atlas, rival), &self.atlas);
            let Some(offer) = wish.filter(|offer| offer.stands(&self.game)) else { continue };
            if offer.to == Self::ME {
                self.offers.push(offer);
            } else if answer(&self.game.sight(&self.atlas, offer.to), &self.atlas, &offer).is_ok() {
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
        answer(&self.game.sight(&self.atlas, offer.to), &self.atlas, &offer)?;
        offer.sign(&mut self.game);
        Ok(())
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
