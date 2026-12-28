/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.763699
+ Revised: 	2026/12/28 18:44:24.585165
*/

//! The page that asks for a licence key, which covers everything while the game is locked, and a
//! part of the settings.

mod field;
mod standing;
mod trial;
mod words;

pub use field::Typed;
pub use standing::settings;
pub use trial::{on_trial, warn};

use crate::about::link;
use crate::kit::{Kit, Panel, column, open, row};
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_licence::{Notice, Outcome, SUPPORT, can_check};
use bromar_ui_shared::button::whole_screen;
use bromar_ui_shared::licence::{Lock, Permit, TrialNews, Unlock};
use bromar_ui_shared::shelf::Ask;
use bromar_ui_shared::theme::{Fill, Role, Style, Theme, sheet};
use bromar_ui_shared::{Page, Stage};
use std::f32::consts::TAU;

pub fn build(app: &mut App) {
    app.init_resource::<Typed>();
    app.add_systems(
        Update,
        (turn, trial::tell, field::keep_focus, field::forget.run_if(resource_changed::<Permit>)),
    );
}

pub fn lay_out(
    (permit, lock): (Res<Permit>, Res<Lock>),
    (typed, theme): (Res<Typed>, Res<Theme>),
    stage: Res<State<Stage>>,
    mut kit: Kit,
) {
    let card = card(&mut kit);
    emblem(&mut kit, card);
    if permit.trial_news == TrialNews::Starting {
        trial::starting(&mut kit, card);
        return;
    }
    kit.say(card, (Words::LicenceTitle, &[]), (Style::Title, Role::Ink));
    message(&mut kit, card, &permit);
    field::lay_out(&mut kit, card, (&typed, &theme, permit.busy));
    buttons(&mut kit, card, &permit);
    let last = kit.group(card, row(8.0));
    let words = kit.speech.say(Words::HowToGetKey);
    link(&mut kit, last, (words, permit.key_page.clone()));
    if lock.0 {
        kit.go(last, Words::Settings, Page::Settings);
        let words = kit.speech.say(Words::Quit);
        kit.button(last, (Role::Raised, words), |_: On<Activate>, mut ask: MessageWriter<Ask>| {
            ask.write(Ask::Quit);
        });
    } else {
        let words = kit.speech.say(Words::Back);
        kit.button(last, (Role::Raised, words), open(Page::Licence.back(*stage.get())));
    }
    kit.say(card, (Words::KeyHelp, &[&SUPPORT]), (Style::Small, Role::Faint));
}

/// The sheet in the middle. It lies under the flag of the language, which stays in reach.
fn card(kit: &mut Kit) -> Entity {
    let shade = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5));
    let cover = (Panel, whole_screen(), shade, GlobalZIndex(4));
    let cover = kit.commands.spawn(cover).id();
    let node = Node {
        padding: UiRect::all(px(26)),
        width: px(460),
        max_width: percent(96),
        ..column(14.0)
    };
    kit.commands.spawn((sheet(node), ChildOf(cover))).id()
}

/// A key and the name of the game.
fn emblem(kit: &mut Kit, card: Entity) {
    let line = kit.group(card, row(12.0));
    let key = kit.group(line, Node { width: px(44), height: px(22), ..default() });
    let mut part = |(left, top): (f32, f32), (width, height): (f32, f32), role| {
        let round = if role == Role::Paper || width == height { px(height / 2.0) } else { px(1) };
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top),
            width: px(width),
            height: px(height),
            border_radius: BorderRadius::all(round),
            ..default()
        };
        let look = (node, Fill(role), BackgroundColor(Color::NONE), ChildOf(key));
        kit.commands.spawn(look);
    };
    part((0.0, 0.0), (22.0, 22.0), Role::Accent);
    part((6.0, 6.0), (10.0, 10.0), Role::Paper);
    part((20.0, 9.0), (24.0, 4.0), Role::Accent);
    part((32.0, 12.0), (4.0, 7.0), Role::Accent);
    part((40.0, 12.0), (4.0, 9.0), Role::Accent);
    kit.text(line, "Bromar", (Style::Strong, Role::Ink));
}

fn message(kit: &mut Kit, card: Entity, permit: &Permit) {
    let says = match permit.notice() {
        None if permit.trial().is_some() => return trial::left(kit, card, permit),
        says => says.unwrap_or(Notice::AskForKey),
    };
    let role = if says.is_calm() { Role::Ink } else { Role::Alarm };
    let words = words::told(*kit.speech, says);
    kit.text(card, words, (Style::Body, role));
}

/// Activating matters most, unless the licence is there and only has to be confirmed, or the trial
/// only has to be started.
fn buttons(kit: &mut Kit, card: Entity, permit: &Permit) {
    let checks = can_check(&permit.status);
    let activate = kit.speech.say(Words::Activate);
    let starts = permit.status == Outcome::TrialNotStarted;
    let check = kit.speech.say(if starts { Words::TryAgain } else { Words::CheckLicence });
    if permit.busy {
        let line = kit.group(card, row(10.0));
        kit.still(line, activate);
        if checks {
            kit.still(line, check);
        }
        spinner(kit, line);
        return;
    }
    if checks {
        kit.main_button(card, check, ask_check);
    }
    let press = |_: On<Activate>, mut commands: Commands| commands.run_system_cached(submit);
    if checks {
        kit.button(card, (Role::Raised, activate), press);
    } else {
        kit.main_button(card, activate, press);
    }
}

fn ask_check(_: On<Activate>, mut unlock: MessageWriter<Unlock>) {
    unlock.write(Unlock::Check);
}

/// Hands in the key that was typed.
pub fn submit(typed: Res<Typed>, permit: Res<Permit>, mut unlock: MessageWriter<Unlock>) {
    if !permit.busy && !typed.0.trim().is_empty() {
        unlock.write(Unlock::Activate(typed.0.clone()));
    }
}

/// A ring that turns while the server is asked.
#[derive(Component)]
struct Spinner;

fn spinner(kit: &mut Kit, parent: Entity) {
    let node = Node {
        width: px(24),
        height: px(24),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let faint = Color::srgba(0.5, 0.5, 0.5, 0.35);
    let rim = BorderColor { top: Color::srgb(0.5, 0.5, 0.5), ..BorderColor::all(faint) };
    kit.commands.spawn((Spinner, node, rim, UiTransform::default(), ChildOf(parent)));
}

fn turn(time: Res<Time<Real>>, mut rings: Query<&mut UiTransform, With<Spinner>>) {
    for mut ring in &mut rings {
        ring.rotation = Rot2::radians(time.elapsed_secs_wrapped() * TAU % TAU);
    }
}
