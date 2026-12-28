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
use bromar_rules::land_to_win;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Choice, Desk, Page, Permit, Stage, WorldMap};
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
    kit.say(panel, (Words::HomeIs, &[&home]), (Style::Strong, Role::Accent));

    let worlds = World::ALL.map(|world| (world, world.list().len().to_string()));
    pick(&mut kit, (panel, Words::WorldSize), (&worlds, setup.home.world()), Choice::divide);
    kit.say(panel, (Words::WorldHelp, &[]), (Style::Small, Role::Faint));
    let rivals = RIVALS.map(|rivals| (rivals, rivals.to_string()));
    pick(&mut kit, (panel, Words::HowMany), (&rivals, setup.rivals), |c, to| c.0.rivals = to);
    skills(&mut kit, panel, setup.skill);
    let clocks = CLOCKS.map(|clock| (clock, time_for(&kit, clock)));
    pick(&mut kit, (panel, Words::Clock), (&clocks, setup.clock), |c, to| c.0.clock = to);

    let world = setup.home.world();
    let goal: [&dyn std::fmt::Display; 2] = [&land_to_win(world, 1), &land_to_win(world, 2)];
    kit.say(panel, (Words::Goal, &goal), (Style::Small, Role::Faint));
    let words = kit.speech.say(Words::Begin);
    kit.main_button(panel, words, |_: On<Activate>, mut commands: Commands| {
        commands.run_system_cached(begin);
    });
    let last = kit.group(panel, row(8.0));
    let back = kit.speech.say(Words::Back);
    kit.button(last, (Role::Raised, back), open(Page::Table));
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

/// Begins a game with what is chosen, if the game may be played.
pub fn begin(
    (map, mut choice): (Res<WorldMap>, ResMut<Choice>),
    (mut page, mut next): (ResMut<Page>, ResMut<NextState<Stage>>),
    permit: Res<Permit>,
    mut commands: Commands,
) {
    if !permit.may_play() {
        return;
    }
    // The clock only chooses where the rivals start.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    choice.0.seed = u64::from(now.subsec_nanos()) ^ now.as_secs();
    let world = choice.0.home.world();
    let atlas = if map.0.world == world { map.0.clone() } else { Atlas::of(world) };
    commands.insert_resource(Desk::new(atlas, choice.0));
    *page = Page::Table;
    next.set(Stage::Orders);
}
