/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:43.808757
+ Revised: 	2026/12/28 01:01:43.808757
*/

//! The pictures that stand on the map: what shows a number of soldiers in each look, castles and
//! crossed swords.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bromar_rules::PlayerId;
use bromar_storage::Look;
use bromar_ui_shared::canvas::Canvas;
use bromar_ui_shared::{colour_of, ink_on};

#[derive(Resource)]
pub struct Pictures {
    standards: HashMap<(Look, Option<PlayerId>), Handle<Image>>,
    pub castle: Handle<Image>,
    pub swords: Handle<Image>,
}

/// Where the parts of a standard are, from the place it stands on.
pub struct Shape {
    pub size: f32,
    pub picture: Vec2,
    pub number: Vec2,
}

impl Pictures {
    pub fn standard(&self, look: Look, owner: Option<PlayerId>) -> Handle<Image> {
        self.standards.get(&(look, owner)).cloned().unwrap_or_default()
    }
}

/// How a standard of this look is put together.
pub const fn shape(look: Look) -> Shape {
    match look {
        Look::Painted => Shape { size: 44.0, picture: at(14.0, 19.0), number: at(17.3, 26.2) },
        Look::OldAtlas => Shape { size: 38.0, picture: at(8.0, 14.0), number: at(8.0, 14.4) },
        Look::WarRoom => Shape { size: 38.0, picture: at(8.0, 14.0), number: at(8.0, 14.4) },
    }
}

/// The colour of the number on a standard.
pub fn number_ink(look: Look, owner: Option<PlayerId>) -> Color {
    if look == Look::OldAtlas { INK } else { ink_on(colour_of(owner)) }
}

pub fn draw_all(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut standards = HashMap::new();
    let owners = std::iter::once(None).chain((0..6).map(|number| Some(PlayerId(number))));
    for (look, owner) in owners.flat_map(|owner| Look::ALL.map(|look| (look, owner))) {
        let draw = match look {
            Look::Painted => flag,
            Look::OldAtlas => seal,
            Look::WarRoom => counter,
        };
        standards.insert((look, owner), images.add(draw(colour_of(owner)).picture()));
    }
    let (castle, swords) = (images.add(castle().picture()), images.add(swords().picture()));
    commands.insert_resource(Pictures { standards, castle, swords });
}

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

const INK: Color = Color::srgb(0.17, 0.11, 0.09);

fn flag(colour: Color) -> Canvas {
    let mut canvas = Canvas::new(128, 128);
    canvas.ellipse(Color::srgba(0.0, 0.0, 0.0, 0.3), (at(0.24, 0.93), at(0.17, 0.05)), 0.0);
    canvas.line(INK, [at(0.18, 0.08), at(0.18, 0.92)], 0.055);
    let cloth = [at(0.18, 0.08), at(0.97, 0.08), at(0.97, 0.60), at(0.18, 0.60)];
    canvas.polygon(INK, &cloth);
    let cloth = [at(0.215, 0.115), at(0.935, 0.115), at(0.935, 0.565), at(0.215, 0.565)];
    canvas.polygon(colour, &cloth);
    let fold = [at(0.215, 0.49), at(0.935, 0.49), at(0.935, 0.565), at(0.215, 0.565)];
    canvas.polygon(Color::srgba(0.0, 0.0, 0.0, 0.16), &fold);
    canvas
}

fn castle() -> Canvas {
    let mut canvas = Canvas::new(96, 96);
    for (colour, rim) in [(INK, 0.04), (Color::srgb(0.80, 0.77, 0.70), 0.0)] {
        for (left, right, top) in [(0.10, 0.34, 0.26), (0.66, 0.90, 0.26), (0.30, 0.70, 0.46)] {
            let corners = [
                at(left - rim, top - rim),
                at(right + rim, top - rim),
                at(right + rim, 0.88 + rim),
                at(left - rim, 0.88 + rim),
            ];
            canvas.polygon(colour, &corners);
        }
    }
    for x in [0.16, 0.28, 0.72, 0.84] {
        canvas.line(Color::srgb(0.80, 0.77, 0.70), [at(x, 0.19), at(x, 0.25)], 0.07);
    }
    canvas.line(INK, [at(0.5, 0.72), at(0.5, 0.90)], 0.17);
    canvas
}

fn swords() -> Canvas {
    let mut canvas = Canvas::new(96, 96);
    for (colour, thick) in [(INK, 0.17), (Color::srgb(0.98, 0.95, 0.86), 0.075)] {
        for [from, to] in [[at(0.16, 0.14), at(0.84, 0.86)], [at(0.84, 0.14), at(0.16, 0.86)]] {
            canvas.line(colour, [from, to], thick);
            let guard = from.lerp(to, 0.76);
            let side = (to - from).perp() * 0.15;
            canvas.line(colour, [guard - side, guard + side], thick);
        }
    }
    canvas
}

/// A round seal of paper with a ring in the colour of its holder.
fn seal(colour: Color) -> Canvas {
    let mut canvas = Canvas::new(128, 128);
    let round = |canvas: &mut Canvas, colour, radius: f32| {
        canvas.ellipse(colour, (at(0.5, 0.5), Vec2::splat(radius)), 0.0);
    };
    canvas.ellipse(Color::srgba(0.0, 0.0, 0.0, 0.28), (at(0.52, 0.55), Vec2::splat(0.42)), 0.0);
    round(&mut canvas, INK, 0.43);
    round(&mut canvas, colour, 0.405);
    round(&mut canvas, INK, 0.305);
    round(&mut canvas, Color::srgb(0.96, 0.91, 0.79), 0.285);
    canvas
}

/// A square counter, as on a table with a map.
fn counter(colour: Color) -> Canvas {
    let mut canvas = Canvas::new(128, 128);
    let square = |canvas: &mut Canvas, colour, half: f32| {
        canvas.fill(colour, |place| {
            let out = (place - at(0.5, 0.5)).abs() - Vec2::new(half, half * 0.8) + 0.07;
            out.max(Vec2::ZERO).length() + out.max_element().min(0.0) - 0.07
        });
    };
    square(&mut canvas, Color::srgb(0.03, 0.05, 0.07), 0.45);
    square(&mut canvas, colour, 0.405);
    canvas
}
