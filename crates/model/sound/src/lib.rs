/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.910910
+ Revised: 	2026/12/28 01:05:45.346269
*/

//! Every sound of Bromar, composed in code: effects and music.
//!
//! Nothing here plays a sound or reads a file; whoever needs one asks for a [`Clip`]. The same
//! request gives the same clip every time. Instruments are in `voice`, the scores in `music` and
//! `effects`, and `mix` puts them together in a room. Making music takes a moment, so ask for it
//! away from the thread that draws.

mod chance;
mod clip;
mod effects;
mod filter;
mod mix;
mod music;
mod room;
mod scene;
mod voice;
mod wave;

pub use clip::Clip;
pub use effects::effect;
pub use music::tune;

/// Frames a second of every clip.
pub const RATE: u32 = 44_100;

/// A short sound for something that happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    /// A button is pressed.
    Press,
    /// A region is picked.
    Choose,
    /// A march is ordered.
    Order,
    /// Soldiers are recruited.
    Recruit,
    /// A castle is built.
    Build,
    /// Armies march, for as long as the map shows it.
    March,
    /// Armies fight.
    Clash,
    /// A region is won.
    Taken,
    /// A region is lost.
    Lost,
    /// Someone breaks a treaty.
    Betrayal,
    /// A treaty is signed.
    Signed,
    /// A treaty is refused.
    Refused,
    /// Someone offers a treaty.
    Offer,
    /// The game is won.
    Victory,
    /// The game is lost.
    Defeat,
}

impl Effect {
    /// Every effect.
    pub const ALL: &[Self] = &[
        Self::Press,
        Self::Choose,
        Self::Order,
        Self::Recruit,
        Self::Build,
        Self::March,
        Self::Clash,
        Self::Taken,
        Self::Lost,
        Self::Betrayal,
        Self::Signed,
        Self::Refused,
        Self::Offer,
        Self::Victory,
        Self::Defeat,
    ];
}

/// Music that goes round without a seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tune {
    /// For the start screen: broad and inviting, with the theme of the game.
    Menu,
    /// For planning in peace: sparse and slow.
    Calm,
    /// For war: the theme of the game, darker and with drums.
    War,
}

impl Tune {
    /// Every tune.
    pub const ALL: &[Self] = &[Self::Menu, Self::Calm, Self::War];
}
