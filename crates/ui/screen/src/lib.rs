/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.939891
+ Revised: 	2026/12/27 21:30:49.939891
*/

//! The start screen and the panels around the map.
//!
//! Each panel is laid out anew when the game, the stage or the language changes.

mod kit;
mod news;
mod over;
mod region;
mod rivals;
mod start;
mod top;

use bevy::prelude::*;
use bromar_ui_shared::flags::Flags;
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::{Desk, Homes, Speech, Stage, languages};

/// Asks the program to close.
#[derive(Message, Clone, Copy, Debug)]
pub struct Quit;

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Quit>();
        app.init_resource::<top::Leaving>();
        app.add_systems(Startup, corner);
        let changed = resource_exists_and_changed::<Desk>
            .or_else(state_changed::<Stage>)
            .or_else(resource_changed::<Speech>)
            .or_else(resource_changed::<Homes>)
            .or_else(resource_changed::<top::Leaving>);
        let panels = (
            kit::clear,
            start::lay_out.run_if(in_state(Stage::Start)),
            (top::lay_out, region::lay_out, rivals::lay_out, news::lay_out)
                .chain()
                .run_if(not(in_state(Stage::Start)).and_then(resource_exists::<Desk>)),
            over::lay_out.run_if(in_state(Stage::Over)),
        );
        app.add_systems(Update, panels.chain().run_if(changed));
        app.add_systems(Update, top::answer_keys.run_if(in_state(Stage::Orders)));
        app.add_systems(Update, start::answer_keys.run_if(in_state(Stage::Start)));
    }
}

/// The flag of the language, in the top right corner of every screen.
fn corner(letters: Res<Letters>, flags: Res<Flags>, mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(14),
        right: px(14),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexEnd,
        row_gap: px(8),
        ..default()
    };
    let corner = commands.spawn((node, GlobalZIndex(5))).id();
    languages::lay_out(&mut commands, corner, (&letters, &flags));
}
