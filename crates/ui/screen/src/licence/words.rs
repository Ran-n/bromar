/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.968191
+ Revised: 	2026/12/28 12:11:18.659454
*/

//! What the licence page says.

use bromar_language::{Text as Words, date};
use bromar_licence::{Day, Notice, SUPPORT};
use bromar_ui_shared::Speech;

pub fn told(speech: Speech, notice: Notice) -> String {
    let with_support = |words| speech.say_with(words, &[&SUPPORT]);
    match notice {
        Notice::AskForKey => speech.say(Words::AskForKey).to_owned(),
        Notice::InvalidKey => speech.say(Words::InvalidKey).to_owned(),
        Notice::InUseElsewhere => with_support(Words::KeyInUse),
        Notice::Revoked => with_support(Words::LicenceRevoked),
        Notice::Ended(None) => with_support(Words::LicenceEnded),
        Notice::Ended(Some(on)) => {
            speech.say_with(Words::LicenceEndedOn, &[&day(speech, on), &SUPPORT])
        }
        Notice::Withdrawn => with_support(Words::LicencesWithdrawn),
        Notice::NeedsInternet => speech.say(Words::LicenceNeedsInternet).to_owned(),
        Notice::Wait { minutes } => speech.say_with(Words::TooManyAttempts, &[&minutes]),
        Notice::Unreachable => speech.say(Words::LicenceUnreachable).to_owned(),
        Notice::NotConfirmed => speech.say(Words::LicenceNotConfirmed).to_owned(),
        Notice::NotSaved => with_support(Words::LicenceNotSaved),
    }
}

pub fn day(speech: Speech, on: Day) -> String {
    date(speech.0, (on.year, on.month, on.day))
}
