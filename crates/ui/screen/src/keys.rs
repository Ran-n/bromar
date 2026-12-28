/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:51.971206
+ Revised: 	2026/12/28 14:04:48.735716
*/

//! What the keys do.

use crate::licence::submit;
use crate::new_game::begin;
use crate::top::end_turn;
use bevy::prelude::*;
use bromar_ui_shared::licence::Locking;
use bromar_ui_shared::{Desk, Page, Prefs, Stage};

pub fn build(app: &mut App) {
    app.add_systems(Update, (answer_page, answer_game, show_harvest, go_back).before(Locking));
}

/// Shows or hides food and gold on the map.
fn show_harvest(keys: Res<ButtonInput<KeyCode>>, page: Res<Page>, mut prefs: ResMut<Prefs>) {
    if *page == Page::Table && keys.just_pressed(KeyCode::KeyH) {
        prefs.0.harvest = !prefs.0.harvest;
    }
}

/// Enter begins a game that is ready, and activates a key.
fn answer_page(keys: Res<ButtonInput<KeyCode>>, page: Res<Page>, mut commands: Commands) {
    if !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return;
    }
    match *page {
        Page::NewGame => commands.run_system_cached(begin),
        Page::Licence => commands.run_system_cached(submit),
        _ => {}
    }
}

/// Escape does one thing at a time: it closes a page or the realm, lets go of a region, or opens
/// the menu.
fn go_back(
    keys: Res<ButtonInput<KeyCode>>,
    stage: Res<State<Stage>>,
    desk: Option<ResMut<Desk>>,
    mut page: ResMut<Page>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    let busy = desk.filter(|desk| desk.chosen.is_some() || desk.moving || desk.at_realm);
    match (*page, *stage.get(), busy) {
        (Page::Table, Stage::Start | Stage::March, _) => {}
        (Page::Table, Stage::Orders, Some(mut desk)) if desk.at_realm => desk.turn_to_realm(),
        (Page::Table, Stage::Orders, Some(mut desk)) => {
            desk.chosen = None;
            desk.aim = None;
            desk.moving = false;
        }
        (Page::Table, ..) => *page = Page::Pause,
        (open, stage, _) => *page = open.back(stage),
    }
}

fn answer_game(
    keys: Res<ButtonInput<KeyCode>>,
    (stage, page): (Res<State<Stage>>, Res<Page>),
    desk: Option<ResMut<Desk>>,
    mut commands: Commands,
) {
    let Some(mut desk) = desk else { return };
    if *stage.get() != Stage::Orders || *page != Page::Table {
        return;
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commands.run_system_cached(end_turn);
    }
    if keys.just_pressed(KeyCode::Tab) {
        desk.next_waiting();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        desk.turn_to_realm();
    }
    let held = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if held && keys.just_pressed(KeyCode::KeyZ) && desk.can_undo() {
        desk.undo();
    }
}
