/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:48.578277
+ Revised: 	2026/12/28 16:33:17.375220
*/

//! The rules of the game: orders given in secret, fights without luck, treaties and fog.
//!
//! Nothing here draws, decides for a player or uses chance beyond the starting places. The
//! players that the computer plays are in `bromar-rivals`.

mod army;
mod event;
mod fight;
mod game;
mod ledger;
mod orders;
mod pact;
mod realm;
mod sight;
mod strength;
mod tactic;
mod turn;
mod victory;

pub use army::{Army, Footing, Kind};
pub use event::{Clash, Event};
pub use fight::{Band, defence};
pub use game::{Game, Land, PlayerId, Stores};
pub use ledger::Ledger;
pub use orders::{March, Orders};
pub use pact::{Offer, Pact, PactKind};
pub use realm::{Goods, Lean, Swap, Works};
pub use sight::{Forecast, Sight};
pub use strength::{Ground, SOLDIER, assault};
pub use tactic::{Habit, Stance, Tactic};
pub use turn::play_turn;
pub use victory::{Victory, half};

/// Numbers that set the pace of the game.
pub mod pace {
    /// Gold for one foot soldier, one rider and one siege engine.
    pub const PRICES: [u32; 3] = [2, 3, 4];
    /// The strength of one of each, in hundredths of a plain soldier.
    pub const STRENGTH: [u32; 3] = [100, 130, 110];
    /// Rivals give up once they hold one region in this many of a world with a master.
    pub const HOPELESS: usize = 20;
    /// What soldiers add to a hundred of strength when all they fight are of the kind that they
    /// are strong against.
    pub const PREY: u32 = 50;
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
    /// What the right tactic adds to a hundred of strength, and the wrong one takes away.
    pub const TACTIC: u32 = 25;
    /// What every further side that an attack comes from adds to a hundred of strength, and the
    /// most that they add together.
    pub const PINCER: u32 = 20;
    pub const MOST_PINCER: u32 = 60;
    /// What attackers that come over the sea lack of a hundred of strength.
    pub const LANDING: u32 = 25;
    /// What defenders without supplies lack of a hundred of strength.
    pub const CUT_OFF: u32 = 40;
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
