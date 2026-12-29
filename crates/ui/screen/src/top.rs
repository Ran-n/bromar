/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.388530
+ Revised: 	2026/12/29 11:17:43.719195
*/

//! The bar at the top with what one has, and the button that ends the turn.

use crate::clock::Countdown;
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Orders, Sight};
use bromar_ui_shared::icons::Icon;
use bromar_ui_shared::theme::{Role, Style, sheet};
use bromar_ui_shared::{Desk, Page, Permit, Stage};

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    let node =
        Node { position_type: PositionType::Absolute, top: px(14), left: px(14), ..row(26.0) };
    let bar = kit.panel(node);
    // While the armies march, it shows what there was before they did.
    let marching = *stage.get() == Stage::March;
    let sight = if marching { &desk.before } else { &desk.sight };
    kit.say(bar, (Words::Turn, &[&sight.turn]), (Style::Strong, Role::Ink));
    let orders = if marching { Orders::default() } else { desk.affordable() };
    goods(&mut kit, bar, (sight, &orders));
    let last = kit.group(bar, row(8.0));
    if *stage.get() == Stage::Orders {
        let words = kit.speech.say(Words::Realm);
        let role = if desk.at_realm { Role::Accent } else { Role::Raised };
        kit.act(last, (role, words), Desk::turn_to_realm);
    }
    kit.go(last, Words::Menu, Page::Pause);
}

/// What the person has once the orders are paid, and how much it changes each turn.
fn goods(kit: &mut Kit, bar: Entity, (sight, orders): (&Sight, &Orders)) {
    let world = sight.known_world();
    let ledger = world.ledger(Table::ME, orders);
    let left = orders.left(sight.stores);
    let left_gold = left.gold.saturating_sub(ledger.treason);
    let (food, gold) = ledger.steady();
    let hungry = ledger.next().0 < 0;
    let recruits: u32 = orders.recruits.values().map(|army| army.count()).sum();
    let regions = sight.sizes[Table::ME.index()];
    let goal = sight.victory.land(sight.world, 1);
    let coming = if recruits > 0 { format!("+{recruits}") } else { String::new() };
    for (words, icon, (value, change), alarming) in [
        (Words::Food, Some(Icon::Food), (left.food.to_string(), format!("{food:+}")), hungry),
        (Words::Gold, Some(Icon::Gold), (left_gold.to_string(), format!("{gold:+}")), false),
        (Words::Army, Some(Icon::Soldier), (world.army(Table::ME).to_string(), coming), false),
        (Words::Regions, None, (format!("{regions} / {goal}"), String::new()), false),
    ] {
        let fact = kit.group(bar, Node { flex_wrap: FlexWrap::NoWrap, ..row(8.0) });
        if let Some(icon) = icon {
            kit.icon(fact, icon, 32.0);
        }
        let side = kit.group(fact, column(0.0));
        kit.say(side, (words, &[]), (Style::Small, Role::Faint));
        let line = kit.group(side, Node { flex_wrap: FlexWrap::NoWrap, ..row(6.0) });
        let role = if alarming { Role::Alarm } else { Role::Ink };
        kit.text(line, value, (Style::Strong, role));
        if !change.is_empty() {
            kit.text(line, change, (Style::Small, if alarming { role } else { Role::Faint }));
        }
    }
}

/// The end of the turn, below the rivals.
pub fn end_of_turn(kit: &mut Kit, side: Entity, (desk, stage): (&Desk, Stage)) {
    let node = Node { flex_shrink: 0.0, padding: UiRect::all(px(16)), ..column(8.0) };
    let panel = kit.commands.spawn((sheet(node), ChildOf(side))).id();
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
    if desk.can_sweep() {
        let words = kit.speech.say(Words::Sweep);
        kit.act(line, (Role::Raised, words), Desk::sweep);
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
