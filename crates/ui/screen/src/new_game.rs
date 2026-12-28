/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:53.204284
+ Revised: 	2026/12/28 18:44:25.311627
*/

//! What is chosen before a game: a home on the map, the world, the rivals and the time.

use crate::kit::{Kit, column, open, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rivals::Skill;
use bromar_rules::Victory;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Choice, Desk, Page, Permit, Prefs, Stage, WorldMap};
use bromar_world::{Atlas, World};
use std::time::{SystemTime, UNIX_EPOCH};

const RIVALS: [u8; 5] = [1, 2, 3, 4, 5];
const CLOCKS: [Option<u16>; 4] = [None, Some(180), Some(90), Some(45)];

pub fn lay_out(choice: Res<Choice>, mut kit: Kit) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(24),
        bottom: px(24),
        width: px(430),
        ..column(9.0)
    };
    let setup = choice.0;
    let panel = kit.panel(node);
    kit.say(panel, (Words::NewGame, &[]), (Style::Title, Role::Ink));
    kit.say(panel, (Words::PickHome, &[]), (Style::Body, Role::Ink));
    let home = kit.speech.region(setup.home);
    let line = kit.group(panel, row(12.0));
    kit.say(line, (Words::HomeIs, &[&home]), (Style::Strong, Role::Accent));
    let words = kit.speech.say(Words::AnotherPlace);
    kit.button(line, (Role::Raised, words), roll);

    let worlds = World::ALL.map(|world| (world, world.list().len().to_string()));
    pick(&mut kit, (panel, Words::WorldSize), (&worlds, setup.home.world()), Choice::divide);
    kit.say(panel, (Words::WorldHelp, &[]), (Style::Small, Role::Faint));
    let rivals = RIVALS.map(|rivals| (rivals, rivals.to_string()));
    pick(&mut kit, (panel, Words::HowMany), (&rivals, setup.rivals), |c, to| c.0.rivals = to);
    skills(&mut kit, panel, setup.skill);
    let clocks = CLOCKS.map(|clock| (clock, time_for(&kit, clock)));
    pick(&mut kit, (panel, Words::Clock), (&clocks, setup.clock), |c, to| c.0.clock = to);

    goals(&mut kit, panel, setup.victory);
    let words = kit.speech.say(Words::Begin);
    kit.main_button(panel, words, |_: On<Activate>, mut commands: Commands| {
        commands.run_system_cached(begin);
    });
    let last = kit.group(panel, row(8.0));
    let back = kit.speech.say(Words::Back);
    kit.button(last, (Role::Raised, back), open(Page::Table));
}

/// What it takes to win.
fn goals(kit: &mut Kit, panel: Entity, now: Victory) {
    let goals = [(Victory::Conquest, Words::Conquest), (Victory::Dominion, Words::Dominion)]
        .map(|(goal, words)| (goal, kit.speech.say(words).to_owned()));
    pick(kit, (panel, Words::VictoryBy), (&goals, now), |c, to| c.0.victory = to);
    let help = match now {
        Victory::Conquest => Words::ConquestHelp,
        Victory::Dominion => Words::DominionHelp,
    };
    kit.say(panel, (help, &[]), (Style::Small, Role::Faint));
}

/// How well the rivals play, and what that means.
fn skills(kit: &mut Kit, panel: Entity, now: Skill) {
    let skills = [
        (Skill::Gentle, Words::Gentle),
        (Skill::Fair, Words::Fair),
        (Skill::Fierce, Words::Fierce),
    ]
    .map(|(skill, words)| (skill, kit.speech.say(words).to_owned()));
    pick(kit, (panel, Words::SkillOf), (&skills, now), |c, to| c.0.skill = to);
    let help = match now {
        Skill::Gentle => Words::GentleHelp,
        Skill::Fair => Words::FairHelp,
        Skill::Fierce => Words::FierceHelp,
    };
    kit.say(panel, (help, &[]), (Style::Small, Role::Faint));
}

fn time_for(kit: &Kit, clock: Option<u16>) -> String {
    match clock {
        None => kit.speech.say(Words::NoClock).to_owned(),
        Some(seconds) if seconds % 60 == 0 => {
            kit.speech.say_with(Words::Minutes, &[&(seconds / 60)])
        }
        Some(seconds) => kit.speech.say_with(Words::Seconds, &[&seconds]),
    }
}

/// A name, and under it a button for every way to choose it.
fn pick<T: Copy + PartialEq + Send + Sync + 'static>(
    kit: &mut Kit,
    (panel, label): (Entity, Words),
    (choices, now): (&[(T, String)], T),
    set: fn(&mut Choice, T),
) {
    let group = kit.group(panel, column(5.0));
    kit.say(group, (label, &[]), (Style::Strong, Role::Ink));
    let line = kit.group(group, row(7.0));
    for (value, words) in choices {
        let value = *value;
        let role = if value == now { Role::Accent } else { Role::Raised };
        let action = move |_: On<Activate>, mut choice: ResMut<Choice>| set(&mut choice, value);
        kit.button(line, (role, words), action);
    }
}

/// Picks another home by chance.
pub fn roll(_: On<Activate>, mut choice: ResMut<Choice>) {
    choice.roll(luck());
}

/// A number that nobody can foresee. It only chooses where one starts.
fn luck() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::from(now.subsec_nanos() / 100) ^ now.as_secs()
}

/// Begins a game with what is chosen, if the game may be played.
pub fn begin(
    (map, prefs, mut choice): (Res<WorldMap>, Res<Prefs>, ResMut<Choice>),
    (mut page, mut next): (ResMut<Page>, ResMut<NextState<Stage>>),
    permit: Res<Permit>,
    mut commands: Commands,
) {
    if !permit.may_play() {
        return;
    }
    choice.0.seed = luck();
    let plan = prefs.0.plan.filter(|plan| plan.shares.fit()).unwrap_or_default();
    let world = choice.0.home.world();
    let atlas = if map.0.world == world { map.0.clone() } else { Atlas::of(world) };
    commands.insert_resource(Desk::new(atlas, choice.0, plan));
    *page = Page::Table;
    next.set(Stage::Orders);
}
