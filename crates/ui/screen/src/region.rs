/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.296929
+ Revised: 	2026/12/29 12:02:11.557572
*/

//! The chosen region and the orders for it.

use crate::fighting;
use crate::kit::{Kit, Roll, column, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Army, Kind, Land, Lean, March, Works, pace};
use bromar_ui_shared::icons::Icon;
use bromar_ui_shared::theme::{Role, Style, sheet};
use bromar_ui_shared::{Desk, Stage};
use bromar_world::{RegionId, Terrain};

pub fn lay_out(desk: Res<Desk>, stage: Res<State<Stage>>, mut kit: Kit) {
    if *stage.get() != Stage::Orders {
        return;
    }
    if desk.at_realm {
        crate::realm::lay_out(&mut kit, &desk);
        return;
    }
    let panel = below_news(&mut kit, &desk);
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
    describe(&mut kit, panel, (&desk, region, land));
    if desk.owns(region) {
        work(&mut kit, panel, (&desk, region, land));
        raise(&mut kit, panel, (&desk, region));
        match desk.march() {
            Some(march) => prepare(&mut kit, panel, (&desk, march)),
            None => {
                fighting::defend(&mut kit, panel, (&desk, region));
                hint(&mut kit, panel, (&desk, region));
            }
        }
    }
}

/// The panel, at the bottom of the left side. The news above gets the room that is left, and rolls
/// when it needs more.
fn below_news(kit: &mut Kit, desk: &Desk) -> Entity {
    let side = Node {
        position_type: PositionType::Absolute,
        top: px(104),
        bottom: px(14),
        left: px(14),
        justify_content: JustifyContent::SpaceBetween,
        ..column(14.0)
    };
    let side = kit.commands.spawn((crate::kit::Panel, side, Pickable::IGNORE)).id();
    let told = kit.roll(side, Roll::News, Node { width: px(340), ..column(10.0) });
    crate::news::fill(kit, told, (desk, Stage::Orders));
    let node =
        Node { width: px(450), flex_shrink: 0.0, padding: UiRect::all(px(16)), ..column(9.0) };
    kit.commands.spawn((sheet(node), ChildOf(side))).id()
}

fn describe(kit: &mut Kit, panel: Entity, (desk, region, land): (&Desk, RegionId, &Land)) {
    let line = kit.group(panel, row(8.0));
    kit.swatch(line, land.owner);
    let (words, name) = match land.owner {
        None => (Words::FreeLand, ""),
        Some(Table::ME) => (Words::Yours, ""),
        Some(owner) => (Words::HeldBy, kit.speech.player(owner)),
    };
    kit.say(line, (words, &[&name]), (Style::Strong, Role::Ink));
    if land.troops.is_empty() {
        kit.say(line, (Words::Soldiers, &[&0]), (Style::Body, Role::Ink));
    }
    for kind in Kind::ALL.into_iter().filter(|kind| land.troops.get(*kind) > 0) {
        let count = land.troops.get(kind).to_string();
        kit.amount(line, kind.into(), (&count, (Style::Strong, Role::Ink)));
    }
    let gives = desk.harvest(region);
    let small = (Style::Small, Role::Faint);
    let line = kit.group(panel, row(12.0));
    kit.say(line, (Words::Gives, &[]), small);
    for (icon, amount) in [(Icon::Food, gives.food), (Icon::Gold, gives.gold)] {
        kit.amount(line, icon, (&amount.to_string(), (Style::Strong, Role::Ink)));
    }
    match land.works {
        None => {}
        Some(Works::Farm) => kit.say(panel, (Words::HasFarm, &[&pace::WORKS_GIVE]), small),
        Some(Works::Mine) => kit.say(panel, (Words::HasMine, &[&pace::WORKS_GIVE]), small),
    }
    if desk.sight.known_world().cut_off(&desk.table.atlas, region) {
        kit.say(panel, (Words::CutOff, &[]), (Style::Small, Role::Alarm));
    }
    if land.castle {
        kit.say(panel, (Words::Castle, &[]), small);
    }
    match region.region().terrain {
        Terrain::Open => {}
        Terrain::Wild => kit.say(panel, (Words::Wild, &[]), small),
        Terrain::Mountains => kit.say(panel, (Words::Mountains, &[]), small),
    }
}

/// What people here work at, and a farm or a mine.
fn work(kit: &mut Kit, panel: Entity, (desk, region, land): (&Desk, RegionId, &Land)) {
    let line = kit.group(panel, row(7.0));
    kit.say(line, (Words::WorkHere, &[]), (Style::Body, Role::Ink));
    for (focus, words) in [
        (None, Words::AsRealm),
        (Some(Lean::GOLD), Words::Gold),
        (Some(Lean::EVEN), Words::Both),
        (Some(Lean::FOOD), Words::Food),
    ] {
        let role = if focus == desk.focus(region) { Role::Accent } else { Role::Raised };
        let words = kit.speech.say(words);
        kit.act(line, (role, words), move |desk| desk.set_focus(region, focus));
    }
    if land.works.is_some() {
        return;
    }
    let ordered = desk.draft.works.get(&region).copied();
    let rich = ordered.is_some() || desk.purse() >= pace::WORKS;
    let line = kit.group(panel, row(7.0));
    for (works, offer, done) in [
        (Works::Farm, Words::BuildFarm, Words::FarmOrdered),
        (Works::Mine, Words::BuildMine, Words::MineOrdered),
    ] {
        if ordered == Some(works) {
            let words = kit.speech.say(done);
            kit.act(line, (Role::Accent, words), move |desk| desk.improve(region, works));
        } else if rich {
            let words = kit.speech.say_with(offer, &[&pace::WORKS_GIVE, &pace::WORKS]);
            kit.act(line, (Role::Raised, &words), move |desk| desk.improve(region, works));
        }
    }
}

/// Recruits and castles.
fn raise(kit: &mut Kit, panel: Entity, (desk, region): (&Desk, RegionId)) {
    let recruits = desk.draft.recruits.get(&region).copied().unwrap_or_default();
    let line = kit.group(panel, row(9.0));
    kit.say(line, (Words::Recruit, &[]), (Style::Body, Role::Ink));
    let room = format!("{} / {}", recruits.count(), desk.table.game.muster(region));
    kit.text(line, room, (Style::Strong, Role::Ink));
    let (all, usual) = (kit.speech.say(Words::All), desk.usual_kind());
    kit.act(line, (Role::Raised, all), move |desk| desk.recruit((region, usual), 99));
    let change = move |kind, by| move |desk: &mut Desk| desk.recruit((region, kind), by);
    kinds(kit, panel, (recruits, &Kind::ALL), change);
    let prices = Kind::ALL.map(Kind::price);
    let values: [&dyn std::fmt::Display; 3] = [&prices[0], &prices[1], &prices[2]];
    kit.say(panel, (Words::Prices, &values), (Style::Small, Role::Faint));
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

/// A number of soldiers of each kind, with less and more.
fn kinds<A: Fn(&mut Desk) + Send + Sync + 'static>(
    kit: &mut Kit,
    panel: Entity,
    (army, shown): (Army, &[Kind]),
    change: impl Fn(Kind, i32) -> A,
) {
    let line = kit.group(panel, row(16.0));
    for kind in shown.iter().copied() {
        let one = kit.group(line, Node { flex_wrap: FlexWrap::NoWrap, ..row(6.0) });
        kit.icon(one, kind.into(), 26.0);
        kit.act(one, (Role::Raised, "−"), change(kind, -1));
        kit.text(one, army.get(kind).to_string(), (Style::Strong, Role::Ink));
        kit.act(one, (Role::Raised, "+"), change(kind, 1));
    }
}

fn hint(kit: &mut Kit, panel: Entity, (desk, region): (&Desk, RegionId)) {
    if desk.moving {
        kit.say(panel, (Words::MoveHint, &[]), (Style::Strong, Role::Accent));
        return;
    }
    let idle = !desk.idle(region).is_empty();
    if idle {
        kit.say(panel, (Words::MarchHint, &[]), (Style::Body, Role::Ink));
    }
    let line = kit.group(panel, row(7.0));
    if idle {
        let words = kit.speech.say(Words::Move);
        kit.act(line, (Role::Raised, words), |desk| desk.moving = true);
    }
    if desk.can_gather(region) {
        let words = kit.speech.say(Words::BringAll);
        kit.act(line, (Role::Raised, words), move |desk| desk.gather(region));
    }
    let here = desk.plan().flag == Some(region);
    let words = kit.speech.say(if here { Words::TakeFlag } else { Words::PlantFlag });
    let role = if here { Role::Accent } else { Role::Raised };
    kit.act(line, (role, words), move |desk| desk.plant_flag(region));
}

/// The march being prepared, and how it would end.
fn prepare(kit: &mut Kit, panel: Entity, (desk, march): (&Desk, March)) {
    let names = [kit.speech.region(march.from), kit.speech.region(march.to)];
    kit.say(panel, (Words::March, &[&names[0], &names[1]]), (Style::Strong, Role::Ink));
    let line = kit.group(panel, row(7.0));
    let (troops, most) = (march.troops.count(), desk.most().count());
    kit.act(line, (Role::Raised, "−"), move |desk| desk.send((troops - 1).max(1)));
    kit.text(line, format!("{troops} / {most}"), (Style::Strong, Role::Ink));
    kit.act(line, (Role::Raised, "+"), move |desk| desk.send(troops + 1));
    let half = kit.speech.say(Words::Half);
    kit.act(line, (Role::Raised, half), move |desk| desk.send(most.div_ceil(2)));
    let all = kit.speech.say(Words::All);
    kit.act(line, (Role::Raised, all), move |desk| desk.send(most));
    let cancel = kit.speech.say(Words::CancelMarch);
    kit.act(line, (Role::Raised, cancel), |desk| desk.send(0));

    let present: Vec<_> = Kind::ALL.into_iter().filter(|kind| desk.most().get(*kind) > 0).collect();
    if present.len() > 1 {
        let change = |kind, by| move |desk: &mut Desk| desk.send_kind(kind, by);
        kinds(kit, panel, (march.troops, &present), change);
    }
    fighting::attack(kit, panel, (desk, march));
    if desk.table.atlas.by_sea(march.from, march.to) && !desk.owns(march.to) {
        kit.say(panel, (Words::Landing, &[]), (Style::Small, Role::Faint));
    }
    if let Some(ends) = desk.forecast() {
        fighting::outcome(kit, panel, (ends, desk.owns(march.to)));
    }
    if let Some(victim) = desk.victim(march.to) {
        let name = kit.speech.player(victim);
        let look = (Style::Strong, Role::Accent);
        kit.say(panel, (Words::WouldBetray, &[&name, &pace::BETRAYAL]), look);
    } else if let Some(host) = desk.perhaps_victim(march) {
        let name = kit.speech.player(host);
        let look = (Style::Strong, Role::Accent);
        kit.say(panel, (Words::MayBetray, &[&name, &pace::BETRAYAL]), look);
    }
}
