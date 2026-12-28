/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:48:17.620295
+ Revised: 	2026/12/28 18:44:25.803586
*/

//! What is shown of the trial: that it starts, the time left, and that it is nearly over.

use super::{spinner, words};
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_ui_shared::licence::TrialNews;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Page, Permit, Speech};

/// Words that follow the time left.
#[derive(Component)]
pub struct Follows(Words);

/// Instead of asking for a key, while the server is asked for the trial.
pub fn starting(kit: &mut Kit, card: Entity) {
    let line = kit.group(card, row(12.0));
    spinner(kit, line);
    kit.say(line, (Words::TrialStarting, &[]), (Style::Body, Role::Ink));
}

/// The time left, during a trial.
pub fn left(kit: &mut Kit, parent: Entity, permit: &Permit) {
    follow(kit, (parent, permit), Words::TrialLeft);
}

/// The time left and the way to a key, for the first screen.
pub fn on_trial(kit: &mut Kit, panel: Entity, permit: &Permit) {
    if permit.trial().is_none() {
        return;
    }
    let line = kit.group(panel, row(12.0));
    left(kit, line, permit);
    kit.go(line, Words::EnterKey, Page::Licence);
}

fn follow(kit: &mut Kit, (parent, permit): (Entity, &Permit), says: Words) {
    let Some(left) = permit.trial() else { return };
    let look = kit.letters.style(Style::Body, Role::Ink);
    let says_now = kit.speech.say_with(says, &[&words::span(left)]);
    kit.commands.spawn((Text::new(says_now), look, Follows(says), ChildOf(parent)));
}

/// Writes the time left without laying anything out anew, which could lose a click.
pub fn tell(
    (permit, speech): (Res<Permit>, Res<Speech>),
    mut lines: Query<(&Follows, &mut Text)>,
    mut told: Local<Option<String>>,
) {
    let left = permit.trial().map(words::span);
    if *told == left {
        return;
    }
    for (follows, mut text) in &mut lines {
        if let Some(left) = &left {
            text.0 = speech.say_with(follows.0, &[left]);
        }
    }
    *told = left;
}

/// Tells once, over whatever is open, that the trial is nearly over.
pub fn warn(permit: Res<Permit>, mut kit: Kit) {
    if permit.trial_news != TrialNews::Ending || permit.trial().is_none() {
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(90),
        left: percent(50),
        margin: UiRect::left(px(-230)),
        width: px(460),
        ..column(12.0)
    };
    let panel = kit.panel(node);
    kit.commands.entity(panel).insert(GlobalZIndex(18));
    follow(&mut kit, (panel, &permit), Words::TrialEnding);
    let line = kit.group(panel, row(8.0));
    let fine = kit.speech.say(Words::Fine);
    kit.button(line, (Role::Accent, fine), |_: On<Activate>, mut permit: ResMut<Permit>| {
        permit.trial_news = TrialNews::None;
    });
    let key = kit.speech.say(Words::EnterKey);
    kit.button(
        line,
        (Role::Raised, key),
        |_: On<Activate>, mut permit: ResMut<Permit>, mut page: ResMut<Page>| {
            permit.trial_news = TrialNews::None;
            *page = Page::Licence;
        },
    );
}
