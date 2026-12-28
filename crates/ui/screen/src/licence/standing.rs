/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.917266
+ Revised: 	2026/12/28 18:44:25.081308
*/

//! The part of the settings about the licence.

use super::{ask_check, spinner, trial, words};
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_licence::{Day, Outcome, Timestamp};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Page, Permit};

/// From here on the person is asked to connect.
const SOON: i64 = 5 * 24 * 3600;

pub fn settings(kit: &mut Kit, page: Entity, permit: &Permit) {
    let line = kit.setting(page, Words::LicenceOf);
    let body = Node { flex_basis: px(0), flex_grow: 1.0, ..column(6.0) };
    let body = kit.group(line, body);
    if let Outcome::Licensed { licence_expires_at, offline_until, test } = permit.status {
        valid(kit, body, (licence_expires_at, offline_until, test));
        checking(kit, body, permit);
        return;
    }
    trial::left(kit, body, permit);
    let line = kit.group(body, row(10.0));
    kit.go(line, Words::EnterKey, Page::Licence);
}

fn valid(kit: &mut Kit, body: Entity, (ends, offline, test): (Option<Timestamp>, Timestamp, bool)) {
    let speech = *kit.speech;
    let kind = speech.say(if test { Words::LicenceTest } else { Words::LicenceActive });
    let term = match ends {
        None => speech.say(Words::Permanent).to_owned(),
        Some(at) => speech.say_with(Words::EndsOn, &[&words::day(speech, Day::from(at))]),
    };
    kit.text(body, format!("{kind} · {term}"), (Style::Body, Role::Ink));
    let soon = offline.as_second() - Timestamp::now().as_second() < SOON;
    let (says, role) =
        if soon { (Words::ConnectBefore, Role::Alarm) } else { (Words::WorksOffline, Role::Faint) };
    let until = words::day(speech, Day::from(offline));
    kit.say(body, (says, &[&until]), (Style::Small, role));
}

fn checking(kit: &mut Kit, body: Entity, permit: &Permit) {
    if let Some(said) = permit.said {
        let words = words::told(*kit.speech, said);
        kit.text(body, words, (Style::Small, Role::Alarm));
    }
    let line = kit.group(body, row(8.0));
    let words = kit.speech.say(Words::CheckLicence);
    if permit.busy {
        kit.still(line, words);
        spinner(kit, line);
    } else {
        kit.button(line, (Role::Raised, words), ask_check);
    }
}
