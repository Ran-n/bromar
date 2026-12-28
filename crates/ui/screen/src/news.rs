/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.976901
+ Revised: 	2026/12/28 19:06:12.723922
*/

//! What the last turn brought, and what rivals offer.

use crate::fighting;
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Event, PlayerId};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Speech, Stage};

/// More would cover the map.
const MOST: usize = 9;

/// The news where nothing stands below it. Over the chosen region, that panel makes the room.
pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    let stage = *stage.get();
    if stage == Stage::March || (stage == Stage::Orders && !desk.at_realm) {
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(104),
        left: px(14.0 + if desk.at_realm { crate::realm::WIDTH + 14.0 } else { 0.0 }),
        width: px(340),
        ..column(10.0)
    };
    let side = kit.commands.spawn((crate::kit::Panel, node, Pickable::IGNORE)).id();
    fill(&mut kit, side, (&desk, stage));
}

pub fn fill(kit: &mut Kit, side: Entity, (desk, stage): (&Desk, Stage)) {
    if stage == Stage::Orders {
        offers(kit, side, desk);
    }
    if desk.sight.turn > 1 {
        news(kit, side, desk);
    }
}

fn card(kit: &mut Kit, side: Entity) -> Entity {
    let node = Node { padding: UiRect::all(px(14)), ..column(6.0) };
    let card = bromar_ui_shared::theme::sheet(node);
    kit.commands.spawn((card, ChildOf(side))).id()
}

fn offers(kit: &mut Kit, side: Entity, desk: &Desk) {
    for offer in desk.table.offers.iter().copied() {
        let card = card(kit, side);
        let words = if offer.secret { Words::OffersSecret } else { Words::Offers };
        let (name, pact) = (kit.speech.player(offer.by), kit.speech.pact(offer.kind));
        kit.say(card, (words, &[&name, &pact]), (Style::Strong, Role::Ink));
        let line = kit.group(card, row(8.0));
        let accept = kit.speech.say(Words::Accept);
        kit.act(line, (Role::Accent, accept), move |desk| desk.accept(offer));
        let decline = kit.speech.say(Words::Decline);
        kit.act(line, (Role::Raised, decline), move |desk| {
            desk.table.dismiss(offer);
        });
    }
}

fn news(kit: &mut Kit, side: Entity, desk: &Desk) {
    let card = card(kit, side);
    kit.say(card, (Words::News, &[]), (Style::Strong, Role::Ink));
    let mut told: Vec<_> = desk.news.iter().filter_map(|event| tell(*kit.speech, event)).collect();
    // What concerns the person comes first.
    told.sort_by_key(|(_, mine)| !mine);
    if told.is_empty() {
        kit.say(card, (Words::Quiet, &[]), (Style::Small, Role::Faint));
    }
    for (words, mine) in told.into_iter().take(MOST) {
        kit.text(card, words, (Style::Small, if mine { Role::Ink } else { Role::Faint }));
    }
}

/// One line of news, and whether it is about the person.
fn tell(speech: Speech, event: &Event) -> Option<(String, bool)> {
    let me = Table::ME;
    let name = |player: PlayerId| speech.player(player);
    let told = match event {
        Event::Marched { .. } | Event::Won(_) | Event::Fallen(Table::ME) => return None,
        Event::Betrayed { by, of } => (between(speech, Words::NewsBetrayed, [*by, *of]), true),
        Event::Taken { .. } => taken(speech, event)?,
        Event::Held { region, owner, against, left, how } => {
            let held = *owner == Some(me);
            let words = if held { Words::NewsYouHeld } else { Words::NewsHeld };
            let told = speech.say_with(words, &[&speech.region(*region), left]);
            let mine = held || against.contains(&me);
            (with(told, fighting::told(speech, how).filter(|_| mine)), mine)
        }
        Event::Met { one, other } => {
            let march = one.1;
            let places = [speech.region(march.from), speech.region(march.to)];
            let numbers = [march.troops.count(), other.1.troops.count()];
            let values: [&dyn std::fmt::Display; 4] =
                [&places[0], &places[1], &numbers[0], &numbers[1]];
            (speech.say_with(Words::NewsMet, &values), one.0 == me || other.0 == me)
        }
        Event::Built { player, region } => {
            (speech.say_with(Words::NewsBuilt, &[&speech.region(*region)]), *player == me)
        }
        Event::Improved { player, region } => {
            (speech.say_with(Words::NewsImproved, &[&speech.region(*region)]), *player == me)
        }
        Event::Deserted { troops, .. } => (speech.say_with(Words::NewsHunger, &[troops]), true),
        Event::PactEnded(pact) => {
            let kind = speech.pact(pact.kind);
            let names = [name(pact.one), within(speech, pact.other)];
            let mine = pact.binds(me);
            (speech.say_with(Words::NewsPactEnded, &[&names[0], &names[1], &kind]), mine)
        }
        Event::Surrendered { player, to } => {
            (between(speech, Words::NewsSurrendered, [*player, *to]), true)
        }
        Event::Fallen(player) => (speech.say_with(Words::NewsFallen, &[&name(*player)]), true),
    };
    Some(told)
}

/// What one player did to another.
fn between(speech: Speech, words: Words, [one, other]: [PlayerId; 2]) -> String {
    speech.say_with(words, &[&speech.player(one), &within(speech, other)])
}

/// Land that changed hands.
fn taken(speech: Speech, event: &Event) -> Option<(String, bool)> {
    let Event::Taken { region, by, from, left, how } = event else { return None };
    let fought = fighting::told(speech, how);
    let (place, winner) = (speech.region(*region), speech.player(*by));
    Some(if *by == Table::ME {
        (with(speech.say_with(Words::NewsYouTook, &[&place, left]), fought), true)
    } else if *from == Some(Table::ME) {
        (with(speech.say_with(Words::NewsYouLost, &[&place, &winner]), fought), true)
    } else {
        (speech.say_with(Words::NewsTook, &[&place, &winner]), false)
    })
}

/// A line of news with how the fight was fought.
fn with(told: String, how: Option<String>) -> String {
    how.map_or_else(|| told.clone(), |how| format!("{told} ({how})"))
}

/// The name of a player inside a sentence, where "you" is not a name.
fn within(speech: Speech, player: PlayerId) -> &'static str {
    if player == Table::ME { speech.say(Words::YouWithin) } else { speech.player(player) }
}
