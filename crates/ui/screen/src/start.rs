/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.358535
+ Revised: 	2026/12/27 21:30:51.358535
*/

//! Before a game: picking a home on the map and the number of rivals.

use crate::Quit;
use crate::kit::{Kit, column, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rules::Game;
use bromar_ui_shared::theme::{Role, Style};
use bromar_ui_shared::{Desk, Homes, Stage, WorldMap};
use std::time::{SystemTime, UNIX_EPOCH};

const RIVALS: [u8; 3] = [3, 4, 5];

pub fn lay_out(homes: Res<Homes>, mut kit: Kit) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(24),
        bottom: px(24),
        width: px(400),
        ..column(12.0)
    };
    let panel = kit.panel(node);
    kit.text(panel, "Bromar", (Style::Name, Role::Ink));
    for line in [Words::Intro1, Words::Intro2, Words::Intro3] {
        kit.say(panel, (line, &[]), (Style::Body, Role::Ink));
    }
    let goal = (Words::Goal, [Game::land_to_win(1), Game::land_to_win(2)]);
    kit.say(panel, (goal.0, &[&goal.1[0], &goal.1[1]]), (Style::Body, Role::Ink));

    kit.say(panel, (Words::PickHome, &[]), (Style::Small, Role::Faint));
    let home = kit.speech.region(homes.home);
    kit.say(panel, (Words::HomeIs, &[&home]), (Style::Strong, Role::Ink));

    let line = kit.group(panel, row(8.0));
    kit.say(line, (Words::HowMany, &[]), (Style::Strong, Role::Ink));
    for rivals in RIVALS {
        let role = if rivals == homes.rivals { Role::Accent } else { Role::Raised };
        kit.button(
            line,
            (role, &rivals.to_string()),
            move |_: On<Activate>, mut homes: ResMut<Homes>| homes.rivals = rivals,
        );
    }
    let begin_words = kit.speech.say(Words::Begin);
    kit.main_button(panel, begin_words, |_: On<Activate>, mut commands: Commands| {
        commands.run_system_cached(begin);
    });
    let last = kit.group(panel, row(8.0));
    let quit = kit.speech.say(Words::Quit);
    kit.button(last, (Role::Raised, quit), |_: On<Activate>, mut quit: MessageWriter<Quit>| {
        quit.write(Quit);
    });
}

pub fn answer_keys(keys: Res<ButtonInput<KeyCode>>, mut commands: Commands) {
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commands.run_system_cached(begin);
    }
}

fn begin(
    map: Res<WorldMap>,
    homes: Res<Homes>,
    mut next: ResMut<NextState<Stage>>,
    mut commands: Commands,
) {
    // The clock only chooses where the rivals start.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let seed = u64::from(now.subsec_nanos()) ^ now.as_secs();
    commands.insert_resource(Desk::new(map.0.clone(), *homes, seed));
    next.set(Stage::Orders);
}
