/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.296929
+ Revised: 	2026/12/27 21:30:51.296929
*/

//! The chosen region and the orders for it.

use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Forecast, Land, March, pace};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Stage};
use bromar_world::{RegionId, Terrain};

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    if *stage.get() != Stage::Orders {
        return;
    }
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(14),
        left: px(14),
        width: px(450),
        ..column(9.0)
    };
    let panel = kit.panel(node);
    let Some(region) = desk.chosen else {
        kit.say(panel, (Words::PickRegion, &[]), (Style::Body, Role::Ink));
        return;
    };
    let name = kit.speech.region(region);
    kit.text(panel, name, (Style::Title, Role::Ink));
    let Some(land) = desk.sight.land(region) else {
        kit.say(panel, (Words::Dark, &[]), (Style::Body, Role::Faint));
        return;
    };
    describe(&mut kit, panel, (region, land));
    if desk.owns(region) {
        raise(&mut kit, panel, (&desk, region));
        match desk.march() {
            Some(march) => prepare(&mut kit, panel, (&desk, march)),
            None => hint(&mut kit, panel, (&desk, region)),
        }
    }
}

fn describe(kit: &mut Kit, panel: Entity, (region, land): (RegionId, &Land)) {
    let line = kit.group(panel, row(8.0));
    kit.swatch(line, land.owner);
    let (words, name) = match land.owner {
        None => (Words::FreeLand, ""),
        Some(Table::ME) => (Words::Yours, ""),
        Some(owner) => (Words::HeldBy, kit.speech.player(owner)),
    };
    kit.say(line, (words, &[&name]), (Style::Strong, Role::Ink));
    kit.say(line, (Words::Soldiers, &[&land.troops]), (Style::Body, Role::Ink));
    let gives = region.region();
    let small = (Style::Small, Role::Faint);
    kit.say(panel, (Words::Gives, &[&gives.food, &gives.gold]), small);
    if land.castle {
        kit.say(panel, (Words::Castle, &[]), small);
    }
    match gives.terrain {
        Terrain::Open => {}
        Terrain::Wild => kit.say(panel, (Words::Wild, &[]), small),
        Terrain::Mountains => kit.say(panel, (Words::Mountains, &[]), small),
    }
}

/// Recruits and castles.
fn raise(kit: &mut Kit, panel: Entity, (desk, region): (&Desk, RegionId)) {
    let line = kit.group(panel, row(7.0));
    kit.say(line, (Words::Recruit, &[&pace::RECRUIT]), (Style::Body, Role::Ink));
    let recruits = desk.draft.recruits.get(&region).copied().unwrap_or(0);
    kit.act(line, (Role::Raised, "−"), move |desk| desk.recruit(region, -1));
    kit.text(
        line,
        format!("{recruits} / {}", desk.table.game.muster(region)),
        (Style::Strong, Role::Ink),
    );
    kit.act(line, (Role::Raised, "+"), move |desk| desk.recruit(region, 1));
    let all = kit.speech.say(Words::All);
    kit.act(line, (Role::Raised, all), move |desk| desk.recruit(region, 99));
    if desk.draft.castles.contains(&region) {
        let words = kit.speech.say(Words::CastleOrdered);
        kit.act(panel, (Role::Raised, words), move |desk| desk.build_castle(region));
    } else if desk.sight.land(region).is_some_and(|land| !land.castle)
        && desk.purse() >= pace::CASTLE
    {
        let words = kit.speech.say_with(Words::BuildCastle, &[&pace::CASTLE]);
        kit.act(panel, (Role::Raised, &words), move |desk| desk.build_castle(region));
    }
}

fn hint(kit: &mut Kit, panel: Entity, (desk, region): (&Desk, RegionId)) {
    if desk.moving {
        kit.say(panel, (Words::MoveHint, &[]), (Style::Strong, Role::Accent));
    } else if desk.idle(region) > 0 {
        kit.say(panel, (Words::MarchHint, &[]), (Style::Body, Role::Ink));
        let words = kit.speech.say(Words::Move);
        kit.act(panel, (Role::Raised, words), |desk| desk.moving = true);
    }
}

/// The march being prepared, and how it would end.
fn prepare(kit: &mut Kit, panel: Entity, (desk, march): (&Desk, March)) {
    let names = [kit.speech.region(march.from), kit.speech.region(march.to)];
    kit.say(panel, (Words::March, &[&names[0], &names[1]]), (Style::Strong, Role::Ink));
    let line = kit.group(panel, row(7.0));
    let (troops, most) = (march.troops, desk.most());
    kit.act(line, (Role::Raised, "−"), move |desk| desk.send((troops - 1).max(1)));
    kit.text(line, format!("{troops} / {most}"), (Style::Strong, Role::Ink));
    kit.act(line, (Role::Raised, "+"), move |desk| desk.send(troops + 1));
    let half = kit.speech.say(Words::Half);
    kit.act(line, (Role::Raised, half), move |desk| desk.send(most.div_ceil(2)));
    let all = kit.speech.say(Words::All);
    kit.act(line, (Role::Raised, all), move |desk| desk.send(most));
    let cancel = kit.speech.say(Words::CancelMarch);
    kit.act(line, (Role::Raised, cancel), |desk| desk.send(0));

    let peaceful = desk.owns(march.to);
    match desk.forecast() {
        Some(Forecast::Ours(left)) if peaceful => {
            kit.say(panel, (Words::WeHave, &[&left]), (Style::Body, Role::Ink));
        }
        Some(Forecast::Ours(left)) => {
            kit.say(panel, (Words::WeTake, &[&left]), (Style::Strong, Role::Ink));
        }
        Some(Forecast::Theirs(left)) => {
            kit.say(panel, (Words::TheyHold, &[&left]), (Style::Strong, Role::Accent));
        }
        None => {}
    }
    if let Some(victim) = desk.victim(march.to) {
        let name = kit.speech.player(victim);
        let look = (Style::Strong, Role::Accent);
        kit.say(panel, (Words::WouldBetray, &[&name, &pace::BETRAYAL]), look);
    }
}
