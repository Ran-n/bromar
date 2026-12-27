/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.388530
+ Revised: 	2026/12/27 21:30:51.388530
*/

//! The bar at the top with what one has, and the button that ends the turn.

use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::Game;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Stage};

/// Whether the person has asked to leave and is asked if they mean it.
#[derive(Resource, Default)]
pub struct Leaving(bool);

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, leaving: Res<Leaving>, mut kit: Kit) {
    let node =
        Node { position_type: PositionType::Absolute, top: px(14), left: px(14), ..row(26.0) };
    let bar = kit.panel(node);
    kit.say(bar, (Words::Turn, &[&desk.sight.turn]), (Style::Strong, Role::Ink));
    let game = &desk.table.game;
    let income = game.income(Table::ME);
    let fed = i64::from(income.food) - i64::from(game.appetite(Table::ME));
    let regions = desk.sight.sizes[Table::ME.index()];
    let facts = [
        (Words::Food, format!("{} ({fed:+})", desk.sight.stores.food), fed < 0),
        (Words::Gold, format!("{} (+{})", desk.purse(), income.gold), false),
        (Words::Army, game.army(Table::ME).to_string(), false),
        (Words::Regions, format!("{regions} / {}", Game::land_to_win(1)), false),
    ];
    for (name, value, alarming) in facts {
        let fact = kit.group(bar, row(7.0));
        kit.say(fact, (name, &[]), (Style::Small, Role::Faint));
        kit.text(fact, value, (Style::Strong, if alarming { Role::Accent } else { Role::Ink }));
    }
    let (words, next) = if leaving.0 { (Words::ReallyLeave, true) } else { (Words::Leave, false) };
    let words = kit.speech.say(words);
    kit.button(
        bar,
        (Role::Raised, words),
        move |_: On<Activate>,
              mut leaving: ResMut<Leaving>,
              mut stage: ResMut<NextState<Stage>>| {
            leaving.0 = !next;
            if next {
                stage.set(Stage::Start);
            }
        },
    );
    if *stage.get() != Stage::Over {
        end_of_turn(&mut kit, *stage.get());
    }
}

fn end_of_turn(kit: &mut Kit, stage: Stage) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(14),
        right: px(14),
        width: px(330),
        ..column(0.0)
    };
    let panel = kit.panel(node);
    if stage == Stage::March {
        kit.say(panel, (Words::Marching, &[]), (Style::Strong, Role::Faint));
        return;
    }
    let words = kit.speech.say(Words::EndTurn);
    kit.main_button(panel, words, |_: On<Activate>, mut commands: Commands| {
        commands.run_system_cached(end_turn);
    });
}

fn end_turn(
    mut desk: ResMut<Desk>,
    mut leaving: ResMut<Leaving>,
    stage: Res<State<Stage>>,
    mut next: ResMut<NextState<Stage>>,
) {
    if *stage.get() == Stage::Orders {
        leaving.0 = false;
        desk.end_turn();
        next.set(Stage::March);
    }
}

pub fn answer_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut desk: ResMut<Desk>,
    mut commands: Commands,
) {
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commands.run_system_cached(end_turn);
    }
    if keys.just_pressed(KeyCode::Escape) {
        desk.chosen = None;
        desk.aim = None;
        desk.moving = false;
    }
}
