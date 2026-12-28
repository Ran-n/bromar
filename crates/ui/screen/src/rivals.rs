/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.327188
+ Revised: 	2026/12/28 15:01:53.411677
*/

//! The rivals, and the treaties with each.

use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::{Refusal, Table, Temper};
use bromar_rules::{Offer, Pact, PactKind, PlayerId};
use bromar_ui_shared::button::button;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Stage};

/// Gold in a tribute, by who pays.
const PAID: u32 = 3;
const ASKED: u32 = 2;

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(76),
        right: px(14),
        width: px(330),
        ..column(7.0)
    };
    let panel = kit.panel(node);
    kit.say(panel, (Words::Rivals, &[]), (Style::Strong, Role::Ink));
    for rival in desk.table.game.players().skip(1) {
        line(&mut kit, panel, (&desk, rival));
        if desk.partner == Some(rival) && *stage.get() == Stage::Orders {
            deals(&mut kit, panel, (&desk, rival));
        }
    }
}

/// One rival. A press opens the treaties.
fn line(kit: &mut Kit, panel: Entity, (desk, rival): (&Desk, PlayerId)) {
    let open = desk.partner == Some(rival);
    let size = desk.sight.sizes[rival.index()];
    let one = button(&mut kit.commands, panel, Role::Raised);
    let node = Node {
        min_height: px(40),
        padding: UiRect::axes(px(12), px(6)),
        border_radius: BorderRadius::all(px(9)),
        ..row(9.0)
    };
    kit.commands.entity(one).insert(node);
    kit.swatch(one, Some(rival));
    let name = kit.speech.player(rival);
    kit.text(one, name, (Style::Strong, if size > 0 { Role::Ink } else { Role::Faint }));
    if size == 0 {
        kit.say(one, (Words::Lost, &[]), (Style::Small, Role::Faint));
        return;
    }
    kit.say(one, (Words::RegionsOf, &[&size]), (Style::Small, Role::Faint));
    if let Some(known) = crate::fighting::known(*kit.speech, desk, rival) {
        kit.text(one, known, (Style::Small, Role::Faint));
    }
    let bound = desk.sight.pacts.iter().filter(|pact| pact.between(Table::ME, rival));
    let bound: Vec<_> = bound.map(|pact| kit.speech.pact(pact.kind)).collect();
    if !bound.is_empty() && !open {
        kit.text(one, bound.join(", "), (Style::Small, Role::Accent));
    }
    kit.commands.entity(one).observe(move |_: On<Activate>, mut desk: ResMut<Desk>| {
        desk.partner = (!open).then_some(rival);
        desk.reply = None;
    });
}

/// What there is with a rival, and what could be proposed.
fn deals(kit: &mut Kit, panel: Entity, (desk, rival): (&Desk, PlayerId)) {
    let small = (Style::Small, Role::Faint);
    let character = match Temper::of(rival) {
        Temper::Bold => Words::BoldHint,
        Temper::Loyal => Words::LoyalHint,
        Temper::Sly => Words::SlyHint,
        Temper::Careful => Words::CarefulHint,
    };
    kit.say(panel, (character, &[]), small);
    let broken = desk.sight.betrayals[rival.index()];
    if broken > 0 {
        kit.say(panel, (Words::BrokenPacts, &[&broken]), (Style::Small, Role::Accent));
    }
    let known = desk.sight.pacts.iter().filter(|pact| pact.binds(rival));
    let (ours, theirs): (Vec<&Pact>, Vec<&Pact>) = known.partition(|pact| pact.binds(Table::ME));
    if ours.is_empty() {
        kit.say(panel, (Words::NoPacts, &[]), small);
    }
    for pact in ours {
        let words = told(kit, pact);
        kit.text(panel, words, (Style::Body, Role::Ink));
    }
    for pact in theirs {
        let other = kit.speech.player(pact.partner(rival));
        let pact = told(kit, pact);
        kit.say(panel, (Words::PactWith, &[&other, &pact]), small);
    }
    offers(kit, panel, (desk, rival));
    if let Some(reply) = desk.reply.filter(|reply| reply.from == rival) {
        let (words, role) = match reply.refusal {
            None => (Words::Signed, Role::Ink),
            Some(Refusal::Distrust) => (Words::Distrust, Role::Accent),
            Some(Refusal::TooStrong) => (Words::TooStrong, Role::Accent),
            Some(Refusal::NoUse) => (Words::NoUse, Role::Accent),
            Some(Refusal::Impossible) => (Words::Impossible, Role::Accent),
        };
        kit.say(panel, (words, &[]), (Style::Strong, role));
    }
}

fn told(kit: &Kit, pact: &Pact) -> String {
    let left = match pact.turns_left {
        1 => kit.speech.say(Words::LastTurn).to_owned(),
        turns => kit.speech.say_with(Words::TurnsLeft, &[&turns]),
    };
    let secret = if pact.secret { kit.speech.say(Words::SecretPact) } else { "" };
    let comma = if pact.secret { ", " } else { "" };
    format!("{}: {left}{comma}{secret}", kit.speech.pact(pact.kind))
}

/// The treaties one can propose now.
fn offers(kit: &mut Kit, panel: Entity, (desk, rival): (&Desk, PlayerId)) {
    let me = Table::ME;
    let kinds = [
        (PactKind::Peace, me, Words::HelpPeace),
        (PactKind::Alliance, me, Words::HelpAlliance),
        (PactKind::Trade, me, Words::HelpTrade),
        (PactKind::Passage, me, Words::HelpPassage),
        (PactKind::Tribute(PAID), me, Words::HelpTribute),
        (PactKind::Tribute(ASKED), rival, Words::HelpTribute),
    ];
    let open = |(kind, payer, _): &(PactKind, PlayerId, Words)| {
        let offer = Offer { by: me, to: rival, kind: *kind, payer: *payer, secret: false };
        offer.stands(&desk.table.game)
    };
    let kinds: Vec<_> = kinds.into_iter().filter(open).collect();
    if kinds.is_empty() {
        return;
    }
    let line = kit.group(panel, row(7.0));
    kit.say(line, (Words::Propose, &[]), (Style::Strong, Role::Ink));
    let how = if desk.secret { Words::AsSecret } else { Words::AsPublic };
    let how = kit.speech.say(how);
    kit.act(line, (Role::Raised, how), |desk| desk.secret = !desk.secret);
    for (kind, payer, help) in kinds {
        let line = kit.group(panel, Node { flex_wrap: FlexWrap::NoWrap, ..row(9.0) });
        let name = match kind {
            PactKind::Tribute(gold) if payer == me => {
                kit.speech.say_with(Words::PayTribute, &[&gold])
            }
            PactKind::Tribute(gold) => kit.speech.say_with(Words::AskTribute, &[&gold]),
            _ => kit.speech.pact(kind),
        };
        let left = kit.group(line, Node { width: px(122), flex_shrink: 0.0, ..column(0.0) });
        kit.act(left, (Role::Raised, &name), move |desk| desk.propose(kind, payer));
        kit.say(line, (help, &[]), (Style::Small, Role::Faint));
    }
}
