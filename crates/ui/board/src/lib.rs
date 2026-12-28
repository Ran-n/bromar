/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.760929
+ Revised: 	2026/12/28 16:00:21.414271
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

use bevy::prelude::*;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        camera::build(app);
        canvas::build(app);
        land::build(app);
        flags::build(app);
        arrows::build(app);
    }
}
