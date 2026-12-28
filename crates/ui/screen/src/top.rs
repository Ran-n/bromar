/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.388530
+ Revised: 	2026/12/28 18:44:25.522242
*/

//! The bar at the top with what one has, and the button that ends the turn.

use crate::clock::Countdown;
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Sight, land_to_win};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Page, Permit, Stage};

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    let node =
        Node { position_type: PositionType::Absolute, top: px(14), left: px(14), ..row(26.0) };
    let bar = kit.panel(node);
    // While the armies march, it shows what there was before they did.
    let marching = *stage.get() == Stage::March;
    let sight = if marching { &desk.before } else { &desk.sight };
    kit.say(bar, (Words::Turn, &[&sight.turn]), (Style::Strong, Role::Ink));
    let spent = if marching { 0 } else { desk.draft.cost() };
    for (name, value, alarming) in facts(sight, spent) {
        let fact = kit.group(bar, row(7.0));
        kit.say(fact, (name, &[]), (Style::Small, Role::Faint));
        kit.text(fact, value, (Style::Strong, if alarming { Role::Accent } else { Role::Ink }));
    }
    kit.go(bar, Words::Menu, Page::Pause);
    if *stage.get() != Stage::Over {
        end_of_turn(&mut kit, &desk, *stage.get());
    }
}

/// What the person has: names, values and whether to worry.
fn facts(sight: &Sight, spent: u32) -> [(Words, String, bool); 4] {
    let world = sight.known_world();
    let income = world.income(Table::ME);
    let fed = i64::from(income.food) - i64::from(world.appetite(Table::ME));
    let regions = sight.sizes[Table::ME.index()];
    let gold = sight.stores.gold.saturating_sub(spent);
    [
        (Words::Food, format!("{} ({fed:+})", sight.stores.food), fed < 0),
        (Words::Gold, format!("{gold} (+{})", income.gold), false),
        (Words::Army, world.army(Table::ME).to_string(), false),
        (Words::Regions, format!("{regions} / {}", land_to_win(sight.world, 1)), false),
    ]
}

fn end_of_turn(kit: &mut Kit, desk: &Desk, stage: Stage) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(14),
        right: px(14),
        width: px(330),
        ..column(8.0)
    };
    let panel = kit.panel(node);
    if stage == Stage::March {
        kit.say(panel, (Words::Marching, &[]), (Style::Strong, Role::Faint));
        return;
    }
    if desk.table.setup.clock.is_some() {
        let look = kit.letters.style(Style::Strong, Role::Accent);
        kit.commands.spawn((Countdown, Text::default(), look, ChildOf(panel)));
    }
    let line = kit.group(panel, row(8.0));
    if desk.waiting().next().is_some() {
        let words = kit.speech.say(Words::NextRegion);
        kit.act(line, (Role::Raised, words), Desk::next_waiting);
    }
    if desk.can_undo() {
        let words = kit.speech.say(Words::Undo);
        kit.act(line, (Role::Raised, words), Desk::undo);
    }
    let words = kit.speech.say(Words::EndTurn);
    kit.main_button(panel, words, |_: On<Activate>, mut commands: Commands| {
        commands.run_system_cached(end_turn);
    });
}

/// Ends the turn, if the game may be played.
pub fn end_turn(
    mut desk: ResMut<Desk>,
    permit: Res<Permit>,
    stage: Res<State<Stage>>,
    mut next: ResMut<NextState<Stage>>,
) {
    if *stage.get() == Stage::Orders && permit.may_play() {
        desk.end_turn();
        next.set(Stage::March);
    }
}
