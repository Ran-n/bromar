/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:45:21.792710
+ Revised: 	2026/12/29 11:17:43.471543
*/

//! What runs the whole realm: where food and gold go, the plan, what people work at and the
//! market.

use crate::kit::{Kit, Roll, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rules::{Goods, Kind, Lean, Ledger, Orders, Works, pace};
use bromar_steward::{Purpose, Shares, Work};
use bromar_ui_shared::Desk;
use bromar_ui_shared::icons::Icon;
use bromar_ui_shared::theme::{Role, Style};

const SMALL: (Style, Role) = (Style::Small, Role::Faint);

/// How wide the panel is, with its margin.
pub const WIDTH: f32 = 468.0;

pub fn lay_out(kit: &mut Kit, desk: &Desk) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(14),
        left: px(14),
        width: px(WIDTH),
        max_height: percent(86),
        ..column(12.0)
    };
    let panel = kit.panel(node);
    let head = kit.group(panel, Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) });
    kit.say(head, (Words::Realm, &[]), (Style::Title, Role::Ink));
    let close = kit.speech.say(Words::Close);
    kit.act(head, (Role::Raised, close), |desk| desk.at_realm = false);
    let list = kit.roll(panel, Roll::Realm, column(14.0));
    goods(kit, list, &desk.ledger());
    plan(kit, list, desk);
    work(kit, list, desk);
    market(kit, list, desk);
    gathering(kit, list, desk);
}

/// Where food and gold come from and go to, line by line.
fn goods(kit: &mut Kit, panel: Entity, ledger: &Ledger) {
    let table = kit.group(panel, column(3.0));
    let signed = |value: i64| if value == 0 { String::new() } else { format!("{value:+}") };
    let [soldiers, castles, works] = ledger.paid.map(i64::from);
    let treason = i64::from(ledger.treason);
    let (trade, eaten) = (i64::from(ledger.trade), i64::from(ledger.eaten));
    let stores = (ledger.stores.food.to_string(), ledger.stores.gold.to_string());
    let land = (i64::from(ledger.land.food), i64::from(ledger.land.gold));
    kit.goods_line(table, (Words::InStore, (Style::Body, Role::Ink)), stores);
    for (words, (food, gold)) in [
        (Words::FromMarket, ledger.market),
        (Words::ForSoldiers, (0, -soldiers)),
        (Words::ForCastles, (0, -castles)),
        (Words::ForWorks, (0, -works)),
        (Words::ForTreason, (0, -treason)),
        (Words::FromLand, land),
        (Words::FromTreaties, (trade, trade + ledger.tribute)),
        (Words::ArmyEats, (-eaten, 0)),
    ] {
        if (food, gold) != (0, 0) {
            kit.goods_line(table, (words, SMALL), (signed(food), signed(gold)));
        }
    }
    let (food, gold) = ledger.next();
    let role = if food < 0 { Role::Alarm } else { Role::Ink };
    let next = (food.to_string(), gold.to_string());
    kit.goods_line(table, (Words::NextTurn, (Style::Strong, role)), next);
    if food < 0 {
        kit.say(table, (Words::Hunger, &[]), (Style::Small, Role::Alarm));
    }
}

/// How new gold is shared out.
fn plan(kit: &mut Kit, panel: Entity, desk: &Desk) {
    let part = kit.group(panel, column(6.0));
    kit.say(part, (Words::PlanOf, &[]), (Style::Strong, Role::Ink));
    let shares = desk.plan().shares;
    let line = kit.group(part, row(7.0));
    for (known, words) in [
        (Shares::GROW, Words::PlanGrow),
        (Shares::EVEN, Words::PlanEven),
        (Shares::WAR, Words::PlanWar),
        (Shares::NONE, Words::PlanNone),
    ] {
        let words = kit.speech.say(words);
        let role = if known == shares { Role::Accent } else { Role::Raised };
        kit.act(line, (role, words), move |desk| desk.plan_anew(|plan| plan.shares = known));
    }
    for (purpose, words) in [
        (Purpose::Soldiers, Words::Army),
        (Purpose::Works, Words::ForWorks),
        (Purpose::Castles, Words::ForCastles),
    ] {
        let line = kit.group(part, row(6.0));
        let name = kit.group(line, Node { width: px(142), ..column(0.0) });
        let now = shares.of(purpose);
        kit.say(name, (words, &[]), (Style::Small, Role::Ink));
        kit.say(name, (Words::Percent, &[&(u32::from(now) * 10)]), (Style::SmallStrong, Role::Ink));
        let set = move |to: u8| {
            move |_: On<Activate>, mut desk: ResMut<Desk>| {
                desk.plan_anew(|plan| plan.shares = plan.shares.with(purpose, to));
            }
        };
        kit.bars(line, (now, Shares::WHOLE), set);
    }
    raising(kit, part, desk.plan().kind);
    kit.say(part, (Words::Saved, &[&(u32::from(shares.saved()) * 10)]), SMALL);
    this_turn(kit, part, &desk.draft);
}

/// The kind of soldiers that the plan raises.
fn raising(kit: &mut Kit, part: Entity, now: Option<Kind>) {
    let line = kit.group(part, row(7.0));
    kit.say(line, (Words::Raise, &[]), (Style::Small, Role::Ink));
    for (kind, words) in [
        (None, Words::BestKind),
        (Some(Kind::Foot), Words::Foot),
        (Some(Kind::Riders), Words::Riders),
        (Some(Kind::Engines), Words::Engines),
    ] {
        let role = if kind == now { Role::Accent } else { Role::Raised };
        let words = kit.speech.say(words);
        kit.act(line, (role, words), move |desk| desk.plan_anew(|plan| plan.kind = kind));
    }
    kit.say(part, (Words::KindsHelp, &[]), SMALL);
}

/// What is ordered this turn, by the plan or by hand.
fn this_turn(kit: &mut Kit, part: Entity, orders: &Orders) {
    let recruits: u32 = orders.recruits.values().map(|army| army.count()).sum();
    let mut told = Vec::new();
    if recruits > 0 {
        told.push(kit.speech.say_with(Words::OrderedSoldiers, &[&recruits]));
    }
    for (region, works) in &orders.works {
        let words = match works {
            Works::Farm => Words::OrderedFarm,
            Works::Mine => Words::OrderedMine,
        };
        told.push(kit.speech.say_with(words, &[&kit.speech.region(*region)]));
    }
    for region in &orders.castles {
        told.push(kit.speech.say_with(Words::OrderedCastle, &[&kit.speech.region(*region)]));
    }
    let all = if told.is_empty() {
        kit.speech.say(Words::OrderedNothing).to_owned()
    } else {
        told.join(", ")
    };
    kit.say(part, (Words::ThisTurn, &[&all]), (Style::Small, Role::Ink));
}

fn work(kit: &mut Kit, panel: Entity, desk: &Desk) {
    let part = kit.group(panel, column(6.0));
    kit.say(part, (Words::WorkOf, &[]), (Style::Strong, Role::Ink));
    let line = kit.group(part, row(6.0));
    let fitting = desk.plan().work == Work::Fitting;
    let role = if fitting { Role::Accent } else { Role::Raised };
    let words = kit.speech.say(Words::Alone);
    kit.act(line, (role, words), |desk| desk.plan_anew(|plan| plan.work = Work::Fitting));
    kit.icon(line, Icon::Gold, 24.0);
    for lean in Lean::ALL {
        let role = if lean == desk.lean() { Role::Accent } else { Role::Raised };
        kit.act(line, (role, "   "), move |desk| desk.set_lean(lean));
    }
    kit.icon(line, Icon::Food, 24.0);
    if fitting {
        kit.say(part, (Words::WorkFitting, &[]), SMALL);
    }
}

fn market(kit: &mut Kit, panel: Entity, desk: &Desk) {
    let part = kit.group(panel, column(6.0));
    kit.say(part, (Words::Market, &[&pace::MARKET]), (Style::Strong, Role::Ink));
    let line = kit.group(part, row(18.0));
    for (goods, given, gained) in
        [(Goods::Food, Icon::Food, Icon::Gold), (Goods::Gold, Icon::Gold, Icon::Food)]
    {
        let one = kit.group(line, row(6.0));
        let amount = desk.selling(goods);
        kit.act(one, (Role::Raised, "−"), move |desk| desk.sell(goods, -2));
        kit.amount(one, given, (&amount.to_string(), (Style::Strong, Role::Ink)));
        kit.text(one, "→", SMALL);
        let gets = (amount / pace::MARKET).to_string();
        kit.amount(one, gained, (&gets, (Style::Strong, Role::Ink)));
        kit.act(one, (Role::Raised, "+"), move |desk| desk.sell(goods, 2));
    }
}

/// Where soldiers go by themselves.
fn gathering(kit: &mut Kit, panel: Entity, desk: &Desk) {
    let part = kit.group(panel, column(6.0));
    let flag = desk.plan().flag.filter(|flag| desk.owns(*flag));
    let line = kit.group(part, row(8.0));
    if let Some(flag) = flag {
        kit.icon(line, Icon::Flag, 22.0);
        let place = kit.speech.region(flag);
        kit.say(line, (Words::GatherAt, &[&place]), (Style::Small, Role::Ink));
        let words = kit.speech.say(Words::TakeFlag);
        kit.act(line, (Role::Raised, words), move |desk| desk.plant_flag(flag));
    } else {
        kit.say(line, (Words::GatherInDanger, &[]), SMALL);
    }
    let line = kit.group(part, row(7.0));
    kit.say(line, (Words::IdleSoldiers, &[]), (Style::Strong, Role::Ink));
    for (forward, words) in [(true, Words::GoForward), (false, Words::StayPut)] {
        let role = if desk.plan().forward == forward { Role::Accent } else { Role::Raised };
        let words = kit.speech.say(words);
        kit.act(line, (role, words), move |desk| desk.plan_anew(|plan| plan.forward = forward));
    }
}
