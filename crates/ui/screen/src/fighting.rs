/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 14:10:13.921775
+ Revised: 	2026/12/28 14:10:13.921775
*/

//! How to attack and how to defend, what others did last, and how a fight would end.

use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bromar_language::Text as Words;
use bromar_rivals::Table;
use bromar_rules::{Clash, Forecast, Habit, March, PlayerId, Stance, Tactic};
use bromar_steward::{Front, feared};
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Speech};
use bromar_world::RegionId;

const SMALL: (Style, Role) = (Style::Small, Role::Faint);

const fn tactic_name(tactic: Tactic) -> Words {
    match tactic {
        Tactic::Charge => Words::Charge,
        Tactic::Flank => Words::Flank,
        Tactic::Siege => Words::Siege,
    }
}

const fn stance_name(stance: Stance) -> Words {
    match stance {
        Stance::Wall => Words::ShieldWall,
        Stance::Ambush => Words::Ambush,
        Stance::Sortie => Words::Sortie,
    }
}

/// How the march being prepared attacks somebody's land.
pub fn attack(kit: &mut Kit, panel: Entity, (desk, march): (&Desk, March)) {
    let Some(owner) = desk.sight.land(march.to).and_then(|land| land.owner) else { return };
    if owner == Table::ME {
        return;
    }
    let part = kit.group(panel, column(5.0));
    let line = kit.group(part, row(7.0));
    kit.say(line, (Words::HowToAttack, &[]), (Style::Body, Role::Ink));
    for tactic in Tactic::ALL {
        let role = if march.tactic == Some(tactic) { Role::Accent } else { Role::Raised };
        let words = kit.speech.say(tactic_name(tactic));
        kit.act(line, (role, words), move |desk| desk.set_tactic(tactic));
    }
    if let Some(tactic) = march.tactic {
        let ends = [stance_name(tactic.beats()), stance_name(tactic.beaten_by())];
        beats(kit, part, ends);
    }
    if let Some(last) = habit(desk, owner).defence {
        let (name, how) = (kit.speech.player(owner), kit.speech.say(stance_name(last)));
        kit.say(part, (Words::LastDefended, &[&name, &how]), SMALL);
    }
}

/// How a region next to a foe is defended this turn.
pub fn defend(kit: &mut Kit, panel: Entity, (desk, region): (&Desk, RegionId)) {
    let world = desk.sight.known_world();
    let front = Front { world: &world, atlas: &desk.table.atlas, me: Table::ME };
    let Some(foe) = feared(&front, region) else { return };
    let now = desk.draft.stances.get(&region).copied();
    let part = kit.group(panel, column(5.0));
    let line = kit.group(part, row(7.0));
    kit.say(line, (Words::HowToDefend, &[]), (Style::Body, Role::Ink));
    for stance in Stance::ALL {
        let role = if now == Some(stance) { Role::Accent } else { Role::Raised };
        let words = kit.speech.say(stance_name(stance));
        kit.act(line, (role, words), move |desk| desk.set_stance(region, stance));
    }
    if let Some(stance) = now {
        let weak = stance.beaten_by();
        let ends = Tactic::ALL.into_iter().find(|tactic| tactic.beaten_by() == stance);
        beats(kit, part, [tactic_name(ends.unwrap_or(weak)), tactic_name(weak)]);
    }
    if let Some(last) = habit(desk, foe).attack {
        let (name, how) = (kit.speech.player(foe), kit.speech.say(tactic_name(last)));
        kit.say(part, (Words::LastAttacked, &[&name, &how]), SMALL);
    }
}

fn beats(kit: &mut Kit, part: Entity, ends: [Words; 2]) {
    let [good, bad] = ends.map(|words| kit.speech.say(words));
    kit.say(part, (Words::BeatsAndLoses, &[&good, &bad]), SMALL);
}

fn habit(desk: &Desk, player: PlayerId) -> Habit {
    desk.sight.habits.get(player.index()).copied().unwrap_or_default()
}

/// How the march being prepared would end, at worst and at best.
pub fn outcome(kit: &mut Kit, panel: Entity, (ends, peaceful): ([Forecast; 2], bool)) {
    let good = (Style::Strong, Role::Ink);
    let bad = (Style::Strong, Role::Accent);
    match ends {
        [Forecast::Ours(left), _] if peaceful => {
            kit.say(panel, (Words::WeHave, &[&left]), (Style::Body, Role::Ink));
        }
        [Forecast::Ours(low), Forecast::Ours(high)] if low == high => {
            kit.say(panel, (Words::WeTake, &[&low]), good);
        }
        [Forecast::Ours(low), Forecast::Ours(high)] => {
            kit.say(panel, (Words::WeTakeWith, &[&low, &high]), good);
        }
        [Forecast::Theirs(high), Forecast::Theirs(low)] if low == high => {
            kit.say(panel, (Words::TheyHold, &[&low]), bad);
        }
        [Forecast::Theirs(high), Forecast::Theirs(low)] => {
            kit.say(panel, (Words::TheyHoldWith, &[&low, &high]), bad);
        }
        [Forecast::Theirs(theirs), Forecast::Ours(ours)]
        | [Forecast::Ours(ours), Forecast::Theirs(theirs)] => {
            kit.say(panel, (Words::Depends, &[&ours, &theirs]), bad);
        }
    }
}

/// What a player did last, in a few words, if anybody knows.
pub fn known(speech: Speech, desk: &Desk, player: PlayerId) -> Option<String> {
    let Habit { attack, defence } = habit(desk, player);
    let attack = attack.map(|tactic| speech.say(tactic_name(tactic)));
    let defence = defence.map(|stance| speech.say(stance_name(stance)));
    let told: Vec<_> = attack.into_iter().chain(defence).collect();
    (!told.is_empty()).then(|| told.join(" · "))
}

/// How a fight was fought, when both sides chose.
pub fn told(speech: Speech, how: &Clash) -> Option<String> {
    let (tactic, stance) = how.tactic.zip(how.stance)?;
    let names = [speech.say(tactic_name(tactic)), speech.say(stance_name(stance))];
    Some(speech.say_with(Words::HowFought, &[&names[0], &names[1]]))
}
