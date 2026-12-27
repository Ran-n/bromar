/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.909084
+ Revised: 	2026/12/27 21:30:51.909084
*/

//! The flags of the languages, drawn in code.

use crate::canvas::Canvas;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bromar_language::Language;

/// One picture for each language.
#[derive(Resource, Default)]
pub struct Flags(HashMap<Language, Handle<Image>>);

impl Flags {
    #[must_use]
    pub fn of(&self, language: Language) -> Handle<Image> {
        self.0.get(&language).cloned().unwrap_or_default()
    }
}

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
}

fn draw_all(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let draw = |language| (language, images.add(draw_flag(language).picture()));
    commands.insert_resource(Flags(Language::ALL.map(draw).into_iter().collect()));
}

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A colour from its web number.
#[must_use]
pub fn web(colour: u32) -> Color {
    let [_, red, green, blue] = colour.to_be_bytes();
    Color::srgb_u8(red, green, blue)
}

/// A flag three wide and two high.
fn draw_flag(language: Language) -> Canvas {
    let mut canvas = Canvas::new(96, 64);
    let third = 2.0 / 3.0;
    let all = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, third), at(0.0, third)];
    match language {
        Language::Galician => {
            canvas.polygon(Color::WHITE, &all);
            let band =
                [(0.0, 0.0), (0.16, 0.0), (1.0, 0.56), (1.0, third), (0.84, third), (0.0, 0.1067)];
            canvas.polygon(web(0x0000_99CC), &band.map(|(x, y)| at(x, y)));
        }
        Language::English => {
            let (white, red) = (Color::WHITE, web(0x00C8_102E));
            canvas.polygon(web(0x0001_2169), &all);
            for ends in [[at(0.0, 0.0), at(1.0, third)], [at(1.0, 0.0), at(0.0, third)]] {
                canvas.line(white, ends, 0.13);
                canvas.line(red, ends, 0.045);
            }
            let cross =
                [[at(0.5, 0.0), at(0.5, third)], [at(0.0, third / 2.0), at(1.0, third / 2.0)]];
            for (colour, thick) in [(white, 0.22), (red, 0.13)] {
                cross.iter().for_each(|ends| canvas.line(colour, *ends, thick));
            }
        }
    }
    canvas
}
