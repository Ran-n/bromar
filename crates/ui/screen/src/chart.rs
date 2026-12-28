/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:46.855926
+ Revised: 	2026/12/28 01:01:46.855926
*/

//! The lines that show how every player grew.

use bevy::prelude::*;
use bromar_rules::PlayerId;
use bromar_ui_shared::canvas::Canvas;
use bromar_ui_shared::colour_of;

const SIZE: (u16, u16) = (760, 300);
/// The height of the picture, in widths.
const HIGH: f32 = 300.0 / 760.0;
const RIM: f32 = 0.012;

/// Draws how many regions each player held at the start of every turn.
pub fn draw(history: &[Vec<u8>], goal: usize, paper: Color) -> Image {
    let mut canvas = Canvas::new(SIZE.0, SIZE.1);
    let most = history.iter().flatten().copied().max().unwrap_or(1);
    let most = f32::from(most).max(goal_of(goal)) * 1.04;
    let last = f32::from(u16::try_from(history.len().max(2) - 1).unwrap_or(u16::MAX));
    let place = |turn: usize, regions: f32| {
        let along = f32::from(u16::try_from(turn).unwrap_or(u16::MAX)) / last;
        let up = regions / most;
        Vec2::new(RIM + along * (1.0 - 2.0 * RIM), HIGH - RIM - up * (HIGH - 2.0 * RIM))
    };
    let faint = paper.mix(&Color::srgb(0.5, 0.5, 0.5), 0.55);
    canvas.line(faint, [place(0, 0.0), Vec2::new(1.0 - RIM, HIGH - RIM)], 0.002);
    dashes(&mut canvas, faint, HIGH - RIM - goal_of(goal) / most * (HIGH - 2.0 * RIM));
    let players = history.first().map_or(0, Vec::len);
    // The person's line lies above the others.
    for player in (0..players).rev() {
        let owner = PlayerId(u8::try_from(player).unwrap_or(u8::MAX));
        let colour = colour_of(Some(owner));
        let at = |turn: usize| place(turn, f32::from(history[turn][player]));
        for turn in 1..history.len() {
            canvas.line(
                colour,
                [at(turn - 1), at(turn)],
                if player == 0 { 0.0085 } else { 0.0055 },
            );
        }
    }
    canvas.picture()
}

fn goal_of(goal: usize) -> f32 {
    f32::from(u16::try_from(goal).unwrap_or(u16::MAX))
}

/// The line that has to be reached to win.
fn dashes(canvas: &mut Canvas, colour: Color, height: f32) {
    for dash in (0_u8..40).map(f32::from) {
        let from = RIM + dash * 0.025;
        canvas.line(colour, [Vec2::new(from, height), Vec2::new(from + 0.012, height)], 0.003);
    }
}
