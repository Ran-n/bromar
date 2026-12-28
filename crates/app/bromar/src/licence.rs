/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.267186
+ Revised: 	2026/12/28 18:44:19.324647
*/

//! Joins the licence client to the game: shows where the licence stands, asks the server for the
//! person away from the picture, and keeps the daily check and the time of the trial going until the
//! program closes.

use bevy::prelude::*;
use bromar_licence::{Background, Client, Notice, Outcome, TRIAL_WARNING, failed, notice};
use bromar_ui_shared::Permit;
use bromar_ui_shared::licence::{Locking, TrialNews, Unlock};
use std::mem::discriminant;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// How often the time is held against the licence. That asks neither the disk nor the network.
const LOOK: Duration = Duration::from_secs(1);
const SELDOM: Duration = Duration::from_secs(20);
/// How long closing waits for a check under way. What it would have saved is asked again at the
/// next start.
const PATIENCE: Duration = Duration::from_secs(2);
/// How long the trial is said to be starting before the person is asked to do something.
const START: Duration = Duration::from_secs(5);

/// What came of asking the server.
enum Answer {
    /// The checks found something else than before.
    Changed,
    /// What the person asked for is done, or why it is not.
    Asked(Option<Notice>),
}

/// The licence client, from the start until the program closes.
#[derive(Resource)]
pub struct Licensing {
    client: Arc<Client>,
    tell: Sender<Answer>,
    answers: Mutex<Receiver<Answer>>,
    checks: Option<Background>,
}

pub fn open(app: &mut App, client: Arc<Client>) {
    let (tell, answers) = channel();
    let key_page = client.get_key_url();
    let status = client.status();
    let waits = status == Outcome::TrialNotStarted;
    let trial_news = if waits { TrialNews::Starting } else { TrialNews::None };
    app.insert_resource(Permit { status, trial_news, key_page, ..Permit::default() });
    let changed = tell.clone();
    // Nobody listens any more while the program closes.
    let checks = Background::spawn(client.clone(), move |_| drop(changed.send(Answer::Changed)))
        .inspect_err(|error| error!("the licence is not checked daily: {error}"))
        .ok();
    app.insert_resource(Licensing { client, tell, answers: Mutex::new(answers), checks });
    let all = (answer, hear, look, give_up, warn).chain().before(Locking);
    app.add_systems(Update, all.run_if(resource_exists::<Licensing>));
}

/// Does what the screen asks for, on a thread of its own.
fn answer(mut asked: MessageReader<Unlock>, licensing: Res<Licensing>, mut permit: ResMut<Permit>) {
    for ask in asked.read() {
        if permit.busy {
            continue;
        }
        (permit.busy, permit.said) = (true, None);
        let (client, tell, ask) = (licensing.client.clone(), licensing.tell.clone(), ask.clone());
        let work = move || drop(tell.send(Answer::Asked(done(&client, &ask))));
        let thread = std::thread::Builder::new().name("licence".to_owned());
        if let Err(error) = thread.spawn(work) {
            error!("the licence server cannot be asked: {error}");
            (permit.busy, permit.said) = (false, Some(Notice::NotConfirmed));
        }
    }
}

/// Asks the server. `None` when the game may be played.
fn done(client: &Client, ask: &Unlock) -> Option<Notice> {
    match ask {
        Unlock::Activate(key) => match client.activate(key) {
            Ok(outcome) => notice(&outcome),
            Err(error) => {
                error!("the licence could not be saved: {error}");
                Some(Notice::NotSaved)
            }
        },
        Unlock::Check => match client.check() {
            Ok(outcome) => notice(&outcome),
            Err(why) => {
                warn!("the licence check decided nothing: {why}");
                Some(failed(&why, &client.status()))
            }
        },
    }
}

fn hear(licensing: Res<Licensing>, mut permit: ResMut<Permit>) {
    let answers = licensing.answers.lock().unwrap_or_else(PoisonError::into_inner);
    for answer in answers.try_iter() {
        permit.status = licensing.client.status();
        if permit.trial_news == TrialNews::Starting {
            permit.trial_news = TrialNews::None;
        }
        if let Answer::Asked(said) = answer {
            permit.busy = false;
            permit.said = said;
        }
    }
}

/// Notices a licence whose time runs out, or was renewed, while the game is open. One that does not
/// hold is looked at less often, because the client writes a line about it each time. Only the time
/// left of a trial changes without a word, because everything is laid out anew at a change.
fn look(
    time: Res<Time<Real>>,
    licensing: Res<Licensing>,
    mut permit: ResMut<Permit>,
    mut last: Local<Duration>,
) {
    let pace = if permit.may_play() { LOOK } else { SELDOM };
    if time.elapsed() < *last + pace {
        return;
    }
    *last = time.elapsed();
    let status = licensing.client.status();
    if discriminant(&permit.status) != discriminant(&status) {
        (permit.status, permit.said) = (status, None);
    } else if permit.trial().is_some() {
        permit.bypass_change_detection().status = status;
    } else if permit.status != status {
        permit.status = status;
    }
}

/// A trial that does not start soon needs the person.
fn give_up(time: Res<Time<Real>>, mut permit: ResMut<Permit>) {
    if permit.trial_news == TrialNews::Starting && time.elapsed() > START {
        permit.trial_news = TrialNews::None;
    }
}

/// Tells once that the trial is nearly over.
fn warn(mut permit: ResMut<Permit>, mut told: Local<bool>) {
    if !*told && permit.trial().is_some_and(|left| left <= TRIAL_WARNING) {
        (*told, permit.trial_news) = (true, TrialNews::Ending);
    }
}

/// Stops the daily check. A check under way is not waited for longer than a moment.
pub fn close(licensing: Option<ResMut<Licensing>>) {
    let Some(checks) = licensing.and_then(|mut licensing| licensing.checks.take()) else { return };
    let (tell, stopped) = channel();
    let work = move || {
        checks.stop();
        let _nobody_waits_any_more = tell.send(());
    };
    if let Err(error) = std::thread::Builder::new().name("licence-end".to_owned()).spawn(work) {
        warn!("the licence check ends with the program: {error}");
    } else if stopped.recv_timeout(PATIENCE).is_err() {
        warn!("a licence check was cut short");
    }
}
