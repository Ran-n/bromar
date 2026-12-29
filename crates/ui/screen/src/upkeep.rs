/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:56.611061
+ Revised: 	2026/12/29 11:17:43.751063
*/

//! Newer versions of the program: the notice on every screen, and a part of the settings.

mod words;

use crate::about::{CHANGES, NEWEST, link};
use crate::kit::{Kit, Panel, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_ui_shared::theme::{Role, Style, sheet};
use bromar_ui_shared::upkeep::{Fetched, Renew, Upkeep};
use bromar_ui_shared::{Prefs, Speech, Stage as Table};
use bromar_updater::{AutomaticChecks, Stage, State};

/// Words that follow the download.
#[derive(Component)]
pub struct Follows(String);

/// The notice, for whatever matters most.
pub fn lay_out(
    (upkeep, fetched): (Res<Upkeep>, Res<Fetched>),
    stage: Res<bevy::state::state::State<Table>>,
    mut kit: Kit,
) {
    let Some(says) = words::notice(*kit.speech, (&upkeep, fetched.0)) else { return };
    // Between the panels of the lower corners, and above when the result of a game is there.
    let (top, bottom) =
        if *stage.get() == Table::Over { (px(90), Val::Auto) } else { (Val::Auto, px(24)) };
    let room = Node {
        position_type: PositionType::Absolute,
        left: px(478),
        right: px(358),
        top,
        bottom,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let room = kit.commands.spawn((Panel, room, GlobalZIndex(15), Pickable::IGNORE)).id();
    let node = Node { padding: UiRect::all(px(16)), max_width: px(540), ..column(10.0) };
    let panel = kit.commands.spawn((sheet(node), ChildOf(room))).id();
    say(&mut kit, panel, (&upkeep.state, says));
    let line = kit.group(panel, row(8.0));
    if upkeep.failed.is_some() {
        ask(&mut kit, line, (Role::Accent, Words::Fine), Renew::Dismiss);
    } else {
        buttons(&mut kit, line, &upkeep);
    }
}

/// The words, in letters that keep up with a download.
fn say(kit: &mut Kit, parent: Entity, (state, says): (&State, String)) {
    let look = kit.letters.style(Style::Body, Role::Ink);
    let one = kit.commands.spawn((Text::new(says), look, ChildOf(parent))).id();
    if let State::Downloading { version, stage: Stage::Fetching, .. } = state {
        kit.commands.entity(one).insert(Follows(version.to_string()));
    }
}

/// Writes how far the download is without laying anything out anew.
pub fn follow(
    (fetched, speech): (Res<Fetched>, Res<Speech>),
    mut lines: Query<(&Follows, &mut Text)>,
) {
    for (follows, mut text) in &mut lines {
        text.0 = words::fetching(*speech, &follows.0, fetched.0);
    }
}

fn buttons(kit: &mut Kit, line: Entity, upkeep: &Upkeep) {
    match &upkeep.state {
        State::Available { version, hidden: false, .. } => {
            ask(kit, line, (Role::Accent, Words::UpdateAndRestart), Renew::Install);
            ask(kit, line, (Role::Raised, Words::SkipThis), Renew::Skip(version.clone()));
            ask(kit, line, (Role::Raised, Words::NotNow), Renew::Dismiss);
        }
        State::Downloading { stage: Stage::Fetching, .. } => {
            ask(kit, line, (Role::Raised, Words::CancelMarch), Renew::Cancel);
        }
        State::Downloading { .. } => {}
        State::ReadyToRestart { .. } => {
            ask(kit, line, (Role::Accent, Words::RestartNow), Renew::Restart);
        }
        State::InstallFailed { page, .. } | State::StoppedPartWay { page, .. } => {
            let words = kit.speech.say(Words::WebPage);
            link(kit, line, (words, page.clone()));
            ask(kit, line, (Role::Raised, Words::Fine), Renew::Dismiss);
        }
        _ => {
            if upkeep.arrived.is_some() {
                let words = kit.speech.say(Words::Changelog);
                link(kit, line, (words, CHANGES.to_owned()));
            } else if upkeep.missed.is_some() {
                let words = kit.speech.say(Words::WebPage);
                link(kit, line, (words, NEWEST.to_owned()));
            }
            ask(kit, line, (Role::Accent, Words::Fine), Renew::Dismiss);
        }
    }
}

fn ask(kit: &mut Kit, parent: Entity, (role, words): (Role, Words), wish: Renew) {
    let words = kit.speech.say(words);
    let action = move |_: On<Activate>, mut renew: MessageWriter<Renew>| {
        renew.write(wish.clone());
    };
    kit.button(parent, (role, words), action);
}

/// The part of the settings about newer versions.
pub fn settings(kit: &mut Kit, page: Entity, (upkeep, prefs): (&Upkeep, &Prefs)) {
    let updates = &prefs.0.updates;
    let line = kit.setting(page, Words::Updates);
    let body = Node { flex_basis: px(0), flex_grow: 1.0, ..column(6.0) };
    let body = kit.group(line, body);
    let says = words::standing(*kit.speech, &upkeep.state, updates.last_check);
    say(kit, body, (&upkeep.state, says));
    if upkeep.state == State::SourceBuild {
        return;
    }
    let line = kit.group(body, row(8.0));
    match &upkeep.state {
        State::Available { .. } => {
            ask(kit, line, (Role::Accent, Words::UpdateAndRestart), Renew::Install);
        }
        State::Skipped { .. } => {
            ask(kit, line, (Role::Raised, Words::StopSkipping), Renew::StopSkipping);
        }
        State::Checking | State::Downloading { .. } | State::ReadyToRestart { .. } => {}
        _ => ask(kit, line, (Role::Raised, Words::CheckNow), Renew::Check),
    }
    let line = kit.setting(page, Words::LookAlone);
    for (choice, words) in
        [(AutomaticChecks::On, Words::Alone), (AutomaticChecks::Off, Words::OnlyWhenAsked)]
    {
        let on = choice == AutomaticChecks::On;
        let role = if on == updates.automatic { Role::Accent } else { Role::Raised };
        ask(kit, line, (role, words), Renew::Automatic(choice));
    }
}
