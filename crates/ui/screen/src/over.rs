/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:35:12.283571
+ Revised: 	2026/12/28 16:35:12.283571
*/

//! The end of a game.

use crate::chart;
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_ui_shared::shelf::Ask;
use bromar_ui_shared::theme::{Role, Style, Theme};
use bromar_ui_shared::{Desk, Page};

pub fn lay_out(
    (desk, page, theme): (Res<Desk>, Res<Page>, Res<Theme>),
    mut images: ResMut<Assets<Image>>,
    mut kit: Kit,
) {
    if *page != Page::Table {
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(24),
        left: percent(50),
        margin: UiRect::left(px(-290)),
        width: px(580),
        align_items: AlignItems::Center,
        ..column(12.0)
    };
    let panel = kit.panel(node);
    let winners = &desk.table.game.winners;
    let others: Vec<_> =
        winners.iter().filter(|w| **w != Table::ME).map(|w| kit.speech.player(*w)).collect();
    let names = others.join(", ");
    let words = match (winners.contains(&Table::ME), others.is_empty()) {
        (true, true) => Words::YouWin,
        (true, false) => Words::YouWinWith,
        (false, true) => Words::YouLose,
        (false, false) => Words::TheyWin,
    };
    kit.say(panel, (words, &[&names]), (Style::Title, Role::Ink));
    growth(&mut kit, panel, (&desk, &theme), &mut images);
    let words = kit.speech.say(Words::PlayAgain);
    kit.main_button(panel, words, |_: On<Activate>, mut ask: MessageWriter<Ask>| {
        ask.write(Ask::Leave);
    });
}

fn growth(
    kit: &mut Kit,
    panel: Entity,
    (desk, theme): (&Desk, &Theme),
    images: &mut Assets<Image>,
) {
    kit.say(panel, (Words::Growth, &[]), (Style::Small, Role::Faint));
    let game = &desk.table.game;
    let goal = game.victory.land(game.world, 1);
    let picture = images.add(chart::draw(&desk.table.history, goal, theme.paper));
    let node = Node { width: px(540), height: px(213), ..default() };
    kit.commands.spawn((ImageNode::new(picture), node, ChildOf(panel)));
    let names = kit.group(panel, row(16.0));
    for player in desk.table.game.players() {
        let one = kit.group(names, row(6.0));
        kit.swatch(one, Some(player));
        let name = kit.speech.player(player);
        kit.text(one, name, (Style::Small, Role::Ink));
    }
}
