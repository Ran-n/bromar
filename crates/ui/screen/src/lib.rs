/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.939891
+ Revised: 	2026/12/28 02:02:27.816048
*/

//! The start screen, the panels around the map and the pages that open over it.
//!
//! Each panel is laid out anew when the game, the stage or the language changes.

mod about;
mod chart;
mod clock;
mod games;
mod help;
mod keys;
mod kit;
mod new_game;
mod news;
mod over;
mod region;
mod rivals;
mod settings;
mod start;
mod top;
mod trouble;
mod upkeep;

pub use about::Facts;

use bevy::prelude::*;
use bromar_ui_shared::flags::Flags;
use bromar_ui_shared::shelf::{Shelf, Trouble};
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::upkeep::{Fetched, Upkeep};
use bromar_ui_shared::{Choice, Desk, Page, Prefs, Speech, Stage, languages};

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Facts>();
        app.init_resource::<games::Doomed>();
        app.init_resource::<about::Marks>();
        app.add_systems(PreStartup, about::load_marks);
        app.add_systems(Startup, corner);
        clock::build(app);
        keys::build(app);
        let game = resource_exists_and_changed::<Desk>
            .or_else(state_changed::<Stage>)
            .or_else(resource_changed::<Choice>);
        let person = resource_changed::<Speech>
            .or_else(resource_changed::<Prefs>)
            .or_else(resource_changed::<Page>);
        let files = resource_changed::<Shelf>
            .or_else(resource_changed::<Trouble>)
            .or_else(resource_changed::<Upkeep>)
            .or_else(resource_changed::<games::Doomed>);
        let panels =
            (kit::clear, lay_out_stage, lay_out_page, trouble::lay_out, upkeep::lay_out).chain();
        app.add_systems(Update, panels.run_if(game.or_else(person).or_else(files)));
        app.add_systems(Update, upkeep::follow.run_if(resource_changed::<Fetched>));
    }
}

/// What belongs to the stage: the first screen, or the panels of the game.
fn lay_out_stage(stage: Res<State<Stage>>, desk: Option<Res<Desk>>, mut commands: Commands) {
    if *stage.get() == Stage::Start {
        commands.run_system_cached(start::lay_out);
    } else if desk.is_some() {
        commands.run_system_cached(top::lay_out);
        commands.run_system_cached(region::lay_out);
        commands.run_system_cached(rivals::lay_out);
        commands.run_system_cached(news::lay_out);
    }
    if *stage.get() == Stage::Over && desk.is_some() {
        commands.run_system_cached(over::lay_out);
    }
}

fn lay_out_page(page: Res<Page>, mut commands: Commands) {
    match *page {
        Page::Table => {}
        Page::NewGame => commands.run_system_cached(new_game::lay_out),
        Page::Games => commands.run_system_cached(games::lay_out),
        Page::Help => commands.run_system_cached(help::lay_out),
        Page::Settings => commands.run_system_cached(settings::lay_out),
        Page::About => commands.run_system_cached(about::lay_out),
        Page::Pause => commands.run_system_cached(start::lay_out_pause),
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
