/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:49.005671
+ Revised: 	2026/12/29 11:17:42.786131
*/

//! The list of saved games.

use crate::kit::{Kit, Roll, column, open, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Skill;
use bromar_save::Unreadable;
use bromar_storage::GameId;
use bromar_ui_shared::shelf::{Ask, Kept, Shelf};
use bromar_ui_shared::theme::{Fill, Role, Style};
use bromar_ui_shared::{Page, Speech};
use std::time::SystemTime;

/// The game that the person asked to delete, until they say that they mean it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct Doomed(Option<GameId>);

pub fn lay_out(shelf: Res<Shelf>, doomed: Res<Doomed>, mut kit: Kit) {
    let page = kit.page(Words::SavedGames, 720.0);
    if shelf.0.is_empty() {
        kit.say(page, (Words::NoGames, &[]), (Style::Body, Role::Faint));
    }
    let list = kit.roll(page, Roll::Games, column(8.0));
    for kept in &shelf.0 {
        game(&mut kit, list, (kept, doomed.0 == Some(kept.id)));
    }
    let back = kit.speech.say(Words::Back);
    let last = kit.group(page, row(8.0));
    kit.button(last, (Role::Raised, back), open(Page::Table));
}

fn game(kit: &mut Kit, list: Entity, (kept, doomed): (&Kept, bool)) {
    let node = Node {
        padding: UiRect::axes(px(14), px(10)),
        border_radius: BorderRadius::all(px(9)),
        justify_content: JustifyContent::SpaceBetween,
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::NoWrap,
        ..row(14.0)
    };
    let look = (node, Fill(Role::Raised), BackgroundColor(Color::NONE), ChildOf(list));
    let line = kit.commands.spawn(look).id();
    let facts = kit.group(line, Node { flex_shrink: 1.0, ..column(3.0) });
    describe(kit, facts, kept);
    let buttons = kit.group(line, Node { flex_shrink: 0.0, ..row(8.0) });
    let id = kept.id;
    if kept.summary.is_ok() {
        let words = kit.speech.say(Words::Open);
        let action = move |_: On<Activate>, mut ask: MessageWriter<Ask>| {
            ask.write(Ask::Open(id));
        };
        kit.button(buttons, (Role::Accent, words), action);
    }
    let words = kit.speech.say(if doomed { Words::ReallyDelete } else { Words::Delete });
    let action = move |_: On<Activate>, mut now: ResMut<Doomed>, mut ask: MessageWriter<Ask>| {
        now.0 = (!doomed).then_some(id);
        if doomed {
            ask.write(Ask::Forget(id));
        }
    };
    kit.button(buttons, (if doomed { Role::Accent } else { Role::Paper }, words), action);
}

fn describe(kit: &mut Kit, facts: Entity, kept: &Kept) {
    let when = ago(*kit.speech, kept.saved);
    let summary = match &kept.summary {
        Ok(summary) => summary,
        Err(why) => {
            let newer = matches!(why, Unreadable::TooNew(_));
            let words = if newer { Words::TooNew } else { Words::CannotRead };
            kit.say(facts, (words, &[]), (Style::Body, Role::Ink));
            kit.text(facts, when, (Style::Small, Role::Faint));
            return;
        }
    };
    let setup = summary.setup;
    let turn = kit.speech.say_with(Words::TurnOf, &[&summary.turn]);
    let over = if summary.over { kit.speech.say(Words::GameOver) } else { "" };
    let comma = if summary.over { ", " } else { "" };
    let title = format!("{}, {turn}{comma}{over}", kit.speech.region(setup.home));
    kit.text(facts, title, (Style::Strong, Role::Ink));
    let skill = kit.speech.say(match setup.skill {
        Skill::Gentle => Words::Gentle,
        Skill::Fair => Words::Fair,
        Skill::Fierce => Words::Fierce,
    });
    let regions = setup.home.world().list().len();
    let line = kit.speech.say_with(Words::GameLine, &[&regions, &setup.rivals, &skill]);
    kit.text(facts, format!("{line} · {when}"), (Style::Small, Role::Faint));
}

/// How long ago something was, in words.
pub fn ago(speech: Speech, then: SystemTime) -> String {
    let minutes = then.elapsed().map_or(0, |passed| passed.as_secs() / 60);
    match (minutes, minutes / 60, minutes / (60 * 24)) {
        (0..=1, ..) => speech.say(Words::JustNow).to_owned(),
        (_, 0, _) => speech.say_with(Words::MinutesAgo, &[&minutes]),
        (_, hours, 0) => speech.say_with(Words::HoursAgo, &[&hours]),
        (_, _, 1) => speech.say(Words::Yesterday).to_owned(),
        (_, _, days) => speech.say_with(Words::DaysAgo, &[&days]),
    }
}
