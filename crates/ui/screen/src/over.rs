/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.267971
+ Revised: 	2026/12/27 21:30:51.267971
*/

//! The end of a game.

use crate::kit::{Kit, column};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Stage};

pub fn lay_out(desk: Res<Desk>, mut kit: Kit) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(40),
        left: percent(50),
        margin: UiRect::left(px(-210)),
        width: px(420),
        align_items: AlignItems::Center,
        ..column(14.0)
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
    let again = kit.speech.say(Words::PlayAgain);
    kit.main_button(panel, again, |_: On<Activate>, mut next: ResMut<NextState<Stage>>| {
        next.set(Stage::Start);
    });
}
