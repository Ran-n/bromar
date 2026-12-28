/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:46:38.882842
+ Revised: 	2026/12/28 14:04:48.982530
*/

//! The first screen, and the menu during a game.

use crate::kit::{Kit, column, open, row};
use crate::licence;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_ui_shared::button::worded;
use bromar_ui_shared::shelf::{Ask, Shelf};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Page, Permit, Stage};

pub fn lay_out((page, permit): (Res<Page>, Res<Permit>), shelf: Res<Shelf>, mut kit: Kit) {
    if *page != Page::Table {
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(24),
        bottom: px(24),
        width: px(400),
        ..column(11.0)
    };
    let panel = kit.panel(node);
    kit.text(panel, "Bromar", (Style::Name, Role::Ink));
    kit.say(panel, (Words::AboutLine, &[]), (Style::Body, Role::Faint));
    licence::on_trial(&mut kit, panel, &permit);

    let last = shelf.unfinished().and_then(|kept| Some((kept.id, kept.summary.as_ref().ok()?)));
    if let Some((id, summary)) = last {
        let words = kit.speech.say(Words::Continue);
        let place = kit.speech.region(summary.setup.home);
        let action = move |_: On<Activate>, mut ask: MessageWriter<Ask>| {
            ask.write(Ask::Open(id));
        };
        kit.main_button(panel, words, action);
        kit.say(
            panel,
            (Words::ContinueFrom, &[&place, &summary.turn]),
            (Style::Small, Role::Faint),
        );
    }
    let role = if last.is_some() { Role::Raised } else { Role::Accent };
    let fresh = wide(&mut kit, panel, (role, Words::NewGame), Page::NewGame);
    // Another home each time, so that no two games begin alike.
    kit.commands.entity(fresh).observe(crate::new_game::roll);
    if !shelf.0.is_empty() {
        wide(&mut kit, panel, (Role::Raised, Words::SavedGames), Page::Games);
    }
    let last = kit.group(panel, row(8.0));
    kit.go(last, Words::HowToPlay, Page::Help);
    kit.go(last, Words::Settings, Page::Settings);
    ask(&mut kit, last, Words::Quit, Ask::Quit);
}

/// A button as wide as the panel that opens a page.
fn wide(kit: &mut Kit, panel: Entity, (role, words): (Role, Words), page: Page) -> Entity {
    let words = kit.speech.say(words);
    let one = worded(&mut kit.commands, panel, &kit.letters, (role, words));
    kit.commands.entity(one).observe(open(page));
    one
}

fn ask(kit: &mut Kit, parent: Entity, words: Words, wish: Ask) {
    let words = kit.speech.say(words);
    let action = move |_: On<Activate>, mut ask: MessageWriter<Ask>| {
        ask.write(wish);
    };
    kit.button(parent, (Role::Raised, words), action);
}

pub fn lay_out_pause(stage: Res<State<Stage>>, mut kit: Kit) {
    if *stage.get() == Stage::Start {
        return;
    }
    let page = kit.page(Words::Menu, 400.0);
    let resume = kit.speech.say(Words::Resume);
    kit.main_button(page, resume, open(Page::Table));
    wide(&mut kit, page, (Role::Raised, Words::HowToPlay), Page::Help);
    wide(&mut kit, page, (Role::Raised, Words::Settings), Page::Settings);
    kit.say(page, (Words::SavedAlways, &[]), (Style::Small, Role::Faint));
    let last = kit.group(page, row(8.0));
    ask(&mut kit, last, Words::SaveAndLeave, Ask::Leave);
    ask(&mut kit, last, Words::Quit, Ask::Quit);
}
