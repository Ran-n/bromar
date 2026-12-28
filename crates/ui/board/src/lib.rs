/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.760929
+ Revised: 	2026/12/28 20:35:38.822002
*/

//! The painted map: land in the colours of its owners, the dark, flags, arrows and the armies on
//! the march. It draws what [`Desk`](bromar_ui_shared::Desk) holds and tells it about clicks.

mod arrows;
mod brush;
mod camera;
mod canvas;
mod flags;
mod ground;
mod land;
mod place;
mod standards;

pub use camera::Eye;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

/// When the map takes on what changed in a frame: after everything else moved, and before
/// `PostUpdate`. There Bevy gives each new sprite its mesh, and stops the program if the sprite is
/// removed at the same time.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Drawing;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.init_schedule(Drawing);
        app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(Update, Drawing);
        camera::build(app);
        canvas::build(app);
        land::build(app);
        flags::build(app);
        arrows::build(app);
    }
}
