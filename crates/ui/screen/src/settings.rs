/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:54.624808
+ Revised: 	2026/12/28 12:11:18.727337
*/

//! What can be chosen about the program. Every choice counts at once and is remembered.

use crate::kit::{Kit, column, open, row};
use crate::{licence, upkeep};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::{Language, Text as Words};
use bromar_storage::{Look, Scheme, Settings};
use bromar_ui_shared::button::button;
use bromar_ui_shared::theme::{Fill, Role, Style};
use bromar_ui_shared::upkeep::Upkeep;
use bromar_ui_shared::{Page, Permit, Prefs, Speech, Stage};

pub fn lay_out(
    (prefs, upkeep, permit): (Res<Prefs>, Res<Upkeep>, Res<Permit>),
    stage: Res<State<Stage>>,
    mut kit: Kit,
) {
    let now = &prefs.0;
    let page = kit.page(Words::Settings, 760.0);
    let list = kit.roll(page, column(14.0));
    let looks = [
        (Look::Painted, Words::Painted),
        (Look::OldAtlas, Words::OldAtlas),
        (Look::WarRoom, Words::WarRoom),
    ];
    kit.options(list, (Words::LookOf, &looks, now.look), |s, to| s.look = to);
    let schemes = [
        (Scheme::System, Words::AsSystem),
        (Scheme::Light, Words::Light),
        (Scheme::Dark, Words::Dim),
    ];
    kit.options(list, (Words::SchemeOf, &schemes, now.scheme), |s, to| s.scheme = to);
    volume(&mut kit, list, (Words::Music, now.music), |s, to| s.music = to);
    volume(&mut kit, list, (Words::Effects, now.effects), |s, to| s.effects = to);
    let screens = [(false, Words::WholeScreen), (true, Words::InWindow)];
    kit.options(list, (Words::Screen, &screens, now.windowed), |s, to| s.windowed = to);
    let speeds = [(false, Words::Calm), (true, Words::Fast)];
    kit.options(list, (Words::MarchSpeed, &speeds, now.hurry), |s, to| s.hurry = to);
    languages(&mut kit, list);
    licence::settings(&mut kit, list, &permit);
    upkeep::settings(&mut kit, list, (&upkeep, &prefs));
    let last = kit.group(page, row(8.0));
    let back = kit.speech.say(Words::Back);
    kit.button(last, (Role::Raised, back), open(Page::Settings.back(*stage.get())));
    kit.go(last, Words::About, Page::About);
}

/// A row of little steps, each one louder than the one before it.
fn volume(kit: &mut Kit, page: Entity, (label, now): (Words, u8), set: fn(&mut Settings, u8)) {
    let line = kit.setting(page, label);
    let change = |to: u8| move |_: On<Activate>, mut prefs: ResMut<Prefs>| set(&mut prefs.0, to);
    kit.button(line, (Role::Raised, "−"), change(now.saturating_sub(1)));
    let steps = kit.group(line, Node { flex_wrap: FlexWrap::NoWrap, ..row(3.0) });
    for step in 1..=Settings::LOUDEST {
        let one = button(&mut kit.commands, steps, Role::Paper);
        let node =
            Node { width: px(17), height: px(32), align_items: AlignItems::FlexEnd, ..default() };
        kit.commands.entity(one).insert(node).observe(change(step));
        let role = if step <= now { Role::Accent } else { Role::Raised };
        let bar = Node {
            width: percent(100),
            height: px(8.0 + f32::from(step) * 2.2),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        };
        let look = (bar, Fill(role), BackgroundColor(Color::NONE), Pickable::IGNORE);
        kit.commands.spawn((look, ChildOf(one)));
    }
    kit.button(line, (Role::Raised, "+"), change((now + 1).min(Settings::LOUDEST)));
    kit.text(line, now.to_string(), (Style::Strong, Role::Ink));
}

fn languages(kit: &mut Kit, page: Entity) {
    let line = kit.setting(page, Words::LanguageOf);
    for language in Language::ALL {
        let role = if language == kit.speech.0 { Role::Accent } else { Role::Raised };
        let action = move |_: On<Activate>, mut speech: ResMut<Speech>| {
            speech.set_if_neq(Speech(language));
        };
        kit.button(line, (role, language.own_name()), action);
    }
}
