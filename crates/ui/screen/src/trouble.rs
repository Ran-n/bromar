/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:55.956263
+ Revised: 	2026/12/28 01:01:55.956263
*/

//! Says what went wrong with a file, and what to do about it.

use crate::kit::Kit;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_ui_shared::shelf::Trouble;
use bromar_ui_shared::theme::{Role, Style};

pub fn lay_out(trouble: Res<Trouble>, mut kit: Kit) {
    let words = match *trouble {
        Trouble::None => return,
        Trouble::NotSaved => Words::NotSaved,
        Trouble::NotRead => Words::CannotRead,
        Trouble::TooNew => Words::TooNew,
    };
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(90),
        left: percent(50),
        margin: UiRect::left(px(-230)),
        width: px(460),
        ..crate::kit::column(12.0)
    };
    let panel = kit.panel(node);
    kit.commands.entity(panel).insert(GlobalZIndex(20));
    kit.say(panel, (words, &[]), (Style::Body, Role::Ink));
    let fine = kit.speech.say(Words::Fine);
    kit.button(panel, (Role::Accent, fine), |_: On<Activate>, mut trouble: ResMut<Trouble>| {
        *trouble = Trouble::None;
    });
}
