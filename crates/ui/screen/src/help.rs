/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:50.312333
+ Revised: 	2026/12/29 11:17:43.073569
*/

//! How the game is played, on one page.

use crate::kit::{Kit, Roll, column, open, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Page, Stage};

const LEFT: [(Words, Words); 5] = [
    (Words::HelpGoalTitle, Words::HelpGoal),
    (Words::HelpTurnTitle, Words::HelpTurn),
    (Words::HelpMoveTitle, Words::HelpMove),
    (Words::HelpFightTitle, Words::HelpFight),
    (Words::HelpKeysTitle, Words::HelpKeys),
];
const RIGHT: [(Words, Words); 4] = [
    (Words::HelpFoodTitle, Words::HelpFoodText),
    (Words::HelpRealmTitle, Words::HelpRealm),
    (Words::HelpDarkTitle, Words::HelpDark),
    (Words::HelpPactTitle, Words::HelpPact),
];

pub fn lay_out(stage: Res<State<Stage>>, mut kit: Kit) {
    let page = kit.page(Words::HowToPlay, 980.0);
    let node = Node { column_gap: px(34), ..default() };
    let columns = kit.roll(page, Roll::Help, node);
    for parts in [&LEFT[..], &RIGHT[..]] {
        let side = kit.group(columns, Node { flex_basis: px(0), flex_grow: 1.0, ..column(16.0) });
        for (title, text) in parts {
            let part = kit.group(side, column(4.0));
            kit.say(part, (*title, &[]), (Style::Strong, Role::Accent));
            kit.say(part, (*text, &[]), (Style::Body, Role::Ink));
        }
    }
    let back = kit.speech.say(Words::Back);
    let last = kit.group(page, row(8.0));
    kit.button(last, (Role::Raised, back), open(Page::Help.back(*stage.get())));
}
