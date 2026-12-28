/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.968191
+ Revised: 	2026/12/28 18:44:25.236240
*/

//! What the licence page says.

use bromar_language::{Text as Words, date};
use bromar_licence::{Day, Notice, SUPPORT};
use bromar_ui_shared::Speech;
use std::time::Duration;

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
        Notice::TrialNotStarted => speech.say(Words::TrialNotStarted).to_owned(),
        Notice::TrialEnded => speech.say(Words::TrialEnded).to_owned(),
        Notice::NoTrialHere => speech.say(Words::NoTrialHere).to_owned(),
    }
}

pub fn day(speech: Speech, on: Day) -> String {
    date(speech.0, (on.year, on.month, on.day))
}

/// Rounded up to the minute, the way every language here writes it.
pub fn span(time: Duration) -> String {
    let minutes = time.as_secs().div_ceil(60).max(1);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::span;
    use std::time::Duration;

    #[test]
    fn a_time_is_never_told_shorter_than_it_is() {
        let told = [1, 60, 61, 3600, 3601, 9000].map(|time| span(Duration::from_secs(time)));
        assert_eq!(told, ["1 min", "1 min", "2 min", "1 h", "1 h 1 min", "2 h 30 min"]);
    }
}
