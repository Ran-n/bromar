/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:47.867918
+ Revised: 	2026/12/28 01:01:47.867918
*/

//! The time to give orders, for games that limit it.

use crate::top::end_turn;
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_ui_shared::{Desk, Page, Speech, Stage};

/// Seconds left in this turn, if there is a limit.
#[derive(Resource, Default)]
pub struct Clock(Option<f32>);

/// The text that shows the time left.
#[derive(Component)]
pub struct Countdown;

pub fn build(app: &mut App) {
    app.init_resource::<Clock>();
    app.add_systems(OnEnter(Stage::Orders), wind);
    // It stands still while a page is open.
    let runs = in_state(Stage::Orders).and_then(resource_equals(Page::Table));
    app.add_systems(Update, tick.run_if(runs));
    app.add_systems(PostUpdate, show.before(bevy::ui::UiSystems::Prepare));
}

fn wind(desk: Res<Desk>, mut clock: ResMut<Clock>) {
    clock.0 = desk.table.setup.clock.map(f32::from);
}

fn tick(time: Res<Time>, mut clock: ResMut<Clock>, mut commands: Commands) {
    let Some(left) = &mut clock.0 else { return };
    *left -= time.delta_secs();
    if *left <= 0.0 {
        clock.0 = None;
        commands.run_system_cached(end_turn);
    }
}

fn show((clock, speech): (Res<Clock>, Res<Speech>), mut texts: Query<&mut Text, With<Countdown>>) {
    let Some(left) = clock.0 else { return };
    let words = speech.say_with(Words::TimeLeft, &[&left.max(0.0).ceil()]);
    for mut text in &mut texts {
        if text.0 != words {
            text.0.clone_from(&words);
        }
    }
}
