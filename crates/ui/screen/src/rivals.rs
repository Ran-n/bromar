/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.327188
+ Revised: 	2026/12/29 11:17:43.656940
*/

//! The rivals, and the treaties with each.

use crate::kit::{Kit, Panel, Roll, column, row};
use crate::top::end_of_turn;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::{Refusal, Table, Temper};
use bromar_rules::{Offer, Pact, PactKind, PlayerId};
use bromar_ui_shared::button::button;
use bromar_ui_shared::theme::{Role, Style, sheet};
use bromar_ui_shared::{Desk, Stage};

/// Gold in a tribute, by who pays.
const PAID: u32 = 3;
const ASKED: u32 = 2;

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    let stage = *stage.get();
    let side = Node {
        position_type: PositionType::Absolute,
        top: px(76),
        bottom: px(14),
        right: px(14),
        width: px(330),
        justify_content: JustifyContent::SpaceBetween,
        ..column(14.0)
    };
    let side = kit.commands.spawn((Panel, side, Pickable::IGNORE)).id();
    let node = Node { padding: UiRect::all(px(16)), min_height: px(0), ..column(7.0) };
    let panel = kit.commands.spawn((sheet(node), ChildOf(side))).id();
    kit.say(panel, (Words::Rivals, &[]), (Style::Strong, Role::Ink));
    // The treaties take the room that the end of the turn leaves.
    let list = kit.roll(panel, Roll::Rivals, column(7.0));
    for rival in desk.table.game.players().skip(1) {
        line(&mut kit, list, (&desk, rival));
        if desk.partner == Some(rival) && stage == Stage::Orders {
            deals(&mut kit, list, (&desk, rival));
        }
    }
    if stage != Stage::Over {
        end_of_turn(&mut kit, side, (&desk, stage));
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
    // Above the offers, where it is seen even when these need more room than there is.
    if let Some(reply) = desk.reply.filter(|reply| reply.from == rival) {
        answered(kit, panel, reply.refusal);
    }
    offers(kit, panel, (desk, rival));
}

/// What the rival said, and what would change its mind.
fn answered(kit: &mut Kit, panel: Entity, refusal: Option<Refusal>) {
    let Some(refusal) = refusal else {
        kit.say(panel, (Words::Signed, &[]), (Style::Strong, Role::Ink));
        return;
    };
    let (words, hint) = match refusal {
        Refusal::Distrust => (Words::Distrust, Some(Words::DistrustHint)),
        Refusal::TooStrong => (Words::TooStrong, Some(Words::TooStrongHint)),
        Refusal::NoUse => (Words::NoUse, Some(Words::NoUseHint)),
        Refusal::Stranger => (Words::Stranger, Some(Words::StrangerHint)),
        Refusal::Prey => (Words::Prey, Some(Words::PreyHint)),
        Refusal::Taken => (Words::Taken, Some(Words::TakenHint)),
        Refusal::Unthreatened => (Words::Unthreatened, Some(Words::UnthreatenedHint)),
        Refusal::Unafraid => (Words::Unafraid, Some(Words::UnafraidHint)),
        Refusal::LastFoe => (Words::LastFoe, Some(Words::LastFoeHint)),
        Refusal::Impossible => (Words::Impossible, None),
    };
    kit.say(panel, (words, &[]), (Style::Strong, Role::Accent));
    if let Some(hint) = hint {
        kit.say(panel, (hint, &[]), (Style::Small, Role::Ink));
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
