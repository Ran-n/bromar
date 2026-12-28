/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:08.521158
+ Revised: 	2026/12/28 16:33:18.189089
*/

//! A game as text, and back.
//!
//! The text is JSON with a format number. Where it is kept is up to `bromar-storage`. Nothing in
//! a saved game is trusted: one that was damaged or changed by hand is refused, never played.

mod sound;

use bromar_rivals::{Setup, Table};
use bromar_rules::{Event, Game, Land, Offer, Orders};
use bromar_steward::Plan;
use bromar_world::Atlas;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The newest format. A change that older versions could not read makes it grow.
const FORMAT: u32 = 2;
/// The oldest format that can be read. What it lacks starts as in a new game.
const OLDEST: u32 = 1;

/// A game in the middle of a turn.
#[derive(Clone, Debug)]
pub struct Saved {
    pub table: Table,
    /// The orders being prepared.
    pub draft: Orders,
    /// What the last turn brought.
    pub news: Vec<Event>,
}

/// What a list of games shows of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub setup: Setup,
    pub turn: u32,
    /// Whether somebody won, or the person lost everything.
    pub over: bool,
}

/// Why a game cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// It is damaged, or not one of ours.
    Damaged(String),
    /// A newer version of the program made it.
    TooNew(u32),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Damaged(why) => write!(out, "the saved game is damaged: {why}"),
            Self::TooNew(format) => write!(out, "the saved game has the newer format {format}"),
        }
    }
}

impl std::error::Error for Unreadable {}

impl From<serde_json::Error> for Unreadable {
    fn from(error: serde_json::Error) -> Self {
        Self::Damaged(error.to_string())
    }
}

#[derive(Serialize)]
struct Written<'a> {
    format: u32,
    setup: &'a Setup,
    game: &'a Game,
    plan: &'a Plan,
    offers: &'a [Offer],
    history: &'a [Vec<u8>],
    draft: &'a Orders,
    news: &'a [Event],
}

#[derive(Deserialize)]
struct Read {
    setup: Setup,
    game: Game,
    #[serde(default)]
    plan: Plan,
    offers: Vec<Offer>,
    history: Vec<Vec<u8>>,
    draft: Orders,
    news: Vec<Event>,
}

/// The game as text.
///
/// # Errors
/// Never for a game that follows the rules; the reason otherwise.
pub fn write(table: &Table, draft: &Orders, news: &[Event]) -> Result<String, Unreadable> {
    let written = Written {
        format: FORMAT,
        setup: &table.setup,
        game: &table.game,
        plan: &table.plan,
        offers: &table.offers,
        history: &table.history,
        draft,
        news,
    };
    Ok(serde_json::to_string(&written)?)
}

/// A game from its text.
///
/// # Errors
/// When it is damaged or made by a newer version.
pub fn read(text: &str) -> Result<Saved, Unreadable> {
    check_format(text)?;
    let read: Read = serde_json::from_str(text)?;
    read.check()?;
    let Read { mut setup, game, plan, offers, history, draft, news } = read;
    // Older games do not say it in both places.
    setup.victory = game.victory;
    let atlas = Atlas::of(game.world);
    Ok(Saved { table: Table { setup, game, atlas, plan, offers, history }, draft, news })
}

/// Only what a list of games shows.
///
/// # Errors
/// When it is damaged or made by a newer version.
pub fn summary(text: &str) -> Result<Summary, Unreadable> {
    #[derive(Deserialize)]
    struct Head {
        setup: Setup,
        game: GameHead,
    }
    #[derive(Deserialize)]
    struct GameHead {
        turn: u32,
        winners: Vec<u8>,
        lands: Vec<Land>,
    }
    check_format(text)?;
    let head: Head = serde_json::from_str(text)?;
    let landless = !head.game.lands.iter().any(|land| land.owner == Some(Table::ME));
    let over = landless || !head.game.winners.is_empty();
    Ok(Summary { setup: head.setup, turn: head.game.turn, over })
}

fn check_format(text: &str) -> Result<(), Unreadable> {
    #[derive(Deserialize)]
    struct Mark {
        format: u32,
    }
    match serde_json::from_str::<Mark>(text)?.format {
        OLDEST..=FORMAT => Ok(()),
        0 => Err(Unreadable::Damaged("there is no format 0".to_owned())),
        newer => Err(Unreadable::TooNew(newer)),
    }
}
