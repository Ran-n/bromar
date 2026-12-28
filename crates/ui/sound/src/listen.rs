/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:11.416338
+ Revised: 	2026/12/28 01:02:11.416338
*/

//! Finds out what there is to hear by comparing the game with what it was a moment ago.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_rivals::Table;
use bromar_rules::Event;
use bromar_sound::Effect;
use bromar_ui_shared::{Choice, Desk, Stage};

/// An effect for something that just happened.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard(pub Effect);

/// What the game was like when it was last compared.
#[derive(Default, PartialEq, Eq)]
struct Before {
    turn: u32,
    marches: usize,
    recruits: u32,
    castles: usize,
    offers: usize,
    chosen: Option<bromar_world::RegionId>,
    reply: Option<bool>,
}

pub fn build(app: &mut App) {
    app.add_message::<Heard>();
    app.add_observer(|_: On<Activate>, mut heard: MessageWriter<Heard>| {
        heard.write(Heard(Effect::Press));
    });
    app.add_systems(Update, orders.run_if(resource_exists_and_changed::<Desk>));
    app.add_systems(Update, home.run_if(resource_changed::<Choice>));
    app.add_systems(OnEnter(Stage::March), |mut heard: MessageWriter<Heard>| {
        heard.write(Heard(Effect::March));
    });
    app.add_systems(OnExit(Stage::March), fights);
    app.add_systems(OnEnter(Stage::Over), end);
}

fn home(
    choice: Res<Choice>,
    mut last: Local<Option<bromar_world::RegionId>>,
    mut heard: MessageWriter<Heard>,
) {
    if last.replace(choice.0.home).is_some_and(|last| last != choice.0.home) {
        heard.write(Heard(Effect::Choose));
    }
}

fn orders(desk: Res<Desk>, mut before: Local<Before>, mut heard: MessageWriter<Heard>) {
    let now = Before {
        turn: desk.sight.turn,
        marches: desk.draft.marches.len(),
        recruits: desk.draft.recruits.values().map(|army| army.count()).sum(),
        castles: desk.draft.castles.len(),
        offers: desk.table.offers.len(),
        chosen: desk.chosen,
        reply: desk.reply.map(|reply| reply.refusal.is_none()),
    };
    if now.turn == before.turn {
        let changes = [
            (now.reply.is_some() && now.reply != before.reply, answer(now.reply)),
            (now.marches > before.marches, Effect::Order),
            (now.castles > before.castles, Effect::Build),
            (now.recruits > before.recruits, Effect::Recruit),
            (now.chosen.is_some() && now.chosen != before.chosen, Effect::Choose),
        ];
        if let Some((_, effect)) = changes.into_iter().find(|(changed, _)| *changed) {
            heard.write(Heard(effect));
        }
    }
    *before = now;
}

const fn answer(signed: Option<bool>) -> Effect {
    if matches!(signed, Some(true)) { Effect::Signed } else { Effect::Refused }
}

/// Once the armies have arrived: the worst or best news, and the offers that came with it.
fn fights(desk: Option<Res<Desk>>, mut heard: MessageWriter<Heard>) {
    let Some(desk) = desk.filter(|desk| !desk.is_over()) else { return };
    heard.write_batch(loudest(&desk.news).map(Heard));
    if !desk.table.offers.is_empty() {
        heard.write(Heard(Effect::Offer));
    }
}

/// The one thing in the news that is most worth hearing.
fn loudest(news: &[Event]) -> Option<Effect> {
    let me = Table::ME;
    let any = |wanted: fn(&Event) -> bool| news.iter().any(wanted);
    let lost = |event: &Event| matches!(event, Event::Taken { from: Some(Table::ME), .. });
    let taken = |event: &Event| matches!(event, Event::Taken { by: Table::ME, .. });
    let fought = |event: &Event| match event {
        Event::Held { owner, against, .. } => *owner == Some(me) || against.contains(&me),
        Event::Met { one, other } => one.0 == me || other.0 == me,
        _ => false,
    };
    if any(|event| matches!(event, Event::Betrayed { .. })) {
        Some(Effect::Betrayal)
    } else if news.iter().any(lost) {
        Some(Effect::Lost)
    } else if news.iter().any(taken) {
        Some(Effect::Taken)
    } else {
        news.iter().any(fought).then_some(Effect::Clash)
    }
}

fn end(desk: Option<Res<Desk>>, mut heard: MessageWriter<Heard>) {
    let Some(desk) = desk else { return };
    let won = desk.table.game.winners.contains(&Table::ME);
    heard.write(Heard(if won { Effect::Victory } else { Effect::Defeat }));
}
