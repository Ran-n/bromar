/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.578277
+ Revised: 	2026/12/28 02:02:25.735854
*/

//! The rules of the game: orders given in secret, fights without luck, treaties and fog.
//!
//! Nothing here draws, decides for a player or uses chance beyond the starting places. The
//! players that the computer plays are in `bromar-rivals`.

mod event;
mod fight;
mod game;
mod ledger;
mod orders;
mod pact;
mod realm;
mod sight;
mod turn;

pub use event::Event;
pub use fight::defence;
pub use game::{Game, Land, PlayerId, Stores, land_to_win};
pub use ledger::Ledger;
pub use orders::{March, Orders};
pub use pact::{Offer, Pact, PactKind};
pub use realm::{Goods, Lean, Swap, Works};
pub use sight::{Forecast, Sight};
pub use turn::play_turn;

/// Numbers that set the pace of the game.
pub mod pace {
    /// Gold for one recruit.
    pub const RECRUIT: u32 = 2;
    /// Gold for a castle.
    pub const CASTLE: u32 = 15;
    /// Gold for a farm or a mine.
    pub const WORKS: u32 = 12;
    /// Food or gold that a farm or a mine adds every turn.
    pub const WORKS_GIVE: u32 = 2;
    /// Goods that the market takes for one of the other.
    pub const MARKET: u32 = 2;
    /// Most recruits a region raises in one turn, without and with a castle.
    pub const MUSTER: [u32; 2] = [4, 8];
    /// Defenders that a castle counts for.
    pub const CASTLE_WALLS: u32 = 4;
    /// Soldiers that one food keeps for a turn.
    pub const FED_BY_ONE: u32 = 2;
    /// Food and gold that a trade treaty gives each side every turn.
    pub const TRADE: u32 = 2;
    /// Gold lost by breaking a treaty.
    pub const BETRAYAL: u32 = 10;
    /// Soldiers in a player's first region.
    pub const FIRST_TROOPS: u32 = 8;
    /// More soldiers that every free region has in finer worlds. Without them, more regions would
    /// not make a longer game, because everybody would grow faster.
    #[must_use]
    pub const fn wary(world: bromar_world::World) -> u32 {
        match world {
            bromar_world::World::Few => 0,
            bromar_world::World::More => 1,
            bromar_world::World::Many => 3,
        }
    }
    /// Food and gold at the start.
    pub const FIRST_STORES: (u32, u32) = (12, 10);
}
