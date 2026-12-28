/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 12:45:23.425843
+ Revised: 	2026/12/28 12:45:23.425843
*/

//! Small pictures of goods and of what stands on the land, for the panels and for the map.

use crate::canvas::Canvas;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bromar_rules::Kind;

/// What a picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Food,
    Gold,
    /// Foot soldiers, and soldiers in general.
    Soldier,
    Riders,
    Engines,
    Farm,
    Mine,
    /// Where soldiers gather.
    Flag,
}

/// What draws one of them.
type Drawing = fn(&mut Canvas);

/// Every picture, drawn when the program starts.
#[derive(Resource)]
pub struct Icons(HashMap<Icon, Handle<Image>>);

impl From<Kind> for Icon {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Foot => Self::Soldier,
            Kind::Riders => Self::Riders,
            Kind::Engines => Self::Engines,
        }
    }
}

impl Icons {
    #[must_use]
    pub fn of(&self, icon: Icon) -> Handle<Image> {
        self.0.get(&icon).cloned().unwrap_or_default()
    }
}

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
}

fn draw_all(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let pictures: [(Icon, Drawing); 8] = [
        (Icon::Food, food),
        (Icon::Gold, gold),
        (Icon::Soldier, soldier),
        (Icon::Riders, riders),
        (Icon::Engines, engines),
        (Icon::Farm, farm),
        (Icon::Mine, mine),
        (Icon::Flag, flag),
    ];
    let pictures = pictures.map(|(icon, draw)| {
        let mut canvas = Canvas::new(96, 96);
        draw(&mut canvas);
        (icon, images.add(canvas.picture()))
    });
    commands.insert_resource(Icons(pictures.into_iter().collect()));
}

const INK: Color = Color::srgb(0.17, 0.11, 0.09);
const WHEAT: Color = Color::srgb(0.93, 0.74, 0.30);
const COIN: Color = Color::srgb(0.98, 0.83, 0.36);
const STONE: Color = Color::srgb(0.80, 0.77, 0.70);
const RED: Color = Color::srgb(0.80, 0.28, 0.20);
const HORSE: Color = Color::srgb(0.72, 0.48, 0.28);
const WOOD: Color = Color::srgb(0.62, 0.42, 0.24);

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Draws something twice: first wider and dark, for the rim.
fn rimmed(canvas: &mut Canvas, colour: Color, draw: impl Fn(&mut Canvas, Color, f32)) {
    draw(canvas, INK, 0.045);
    draw(canvas, colour, 0.0);
}

/// An ear of wheat.
fn food(canvas: &mut Canvas) {
    rimmed(canvas, WHEAT, |canvas, colour, rim| {
        canvas.line(colour, [at(0.30, 0.92), at(0.60, 0.30)], 0.06 + rim * 2.0);
        let grain = Vec2::new(0.075 + rim, 0.135 + rim);
        canvas.ellipse(colour, (at(0.68, 0.16), grain), 0.45);
        for step in [0.0_f32, 1.0, 2.0] {
            let stem = at(0.61, 0.31).lerp(at(0.43, 0.66), step / 2.0);
            canvas.ellipse(colour, (stem + at(-0.135, -0.05), grain), -0.35);
            canvas.ellipse(colour, (stem + at(0.125, 0.075), grain), 1.25);
        }
    });
}

fn gold(canvas: &mut Canvas) {
    canvas.ellipse(INK, (at(0.5, 0.5), Vec2::splat(0.44)), 0.0);
    canvas.ellipse(COIN, (at(0.5, 0.5), Vec2::splat(0.385)), 0.0);
    canvas.ellipse(Color::srgb(0.80, 0.58, 0.16), (at(0.5, 0.5), Vec2::splat(0.285)), 0.0);
    canvas.ellipse(COIN, (at(0.5, 0.5), Vec2::splat(0.235)), 0.0);
    let shine = Color::srgba(1.0, 1.0, 0.92, 0.75);
    canvas.line(shine, [at(0.30, 0.34), at(0.40, 0.25)], 0.06);
}

/// A helmet.
fn soldier(canvas: &mut Canvas) {
    rimmed(canvas, STONE, |canvas, colour, rim| {
        canvas.ellipse(colour, (at(0.5, 0.46), Vec2::splat(0.32 + rim)), 0.0);
        let (left, right) = (0.18 - rim, 0.82 + rim);
        let guard = [at(left, 0.44), at(right, 0.44), at(right, 0.84 + rim), at(left, 0.84 + rim)];
        canvas.polygon(colour, &guard);
    });
    canvas.line(INK, [at(0.30, 0.56), at(0.70, 0.56)], 0.10);
    canvas.line(INK, [at(0.5, 0.56), at(0.5, 0.90)], 0.10);
    canvas.line(RED, [at(0.5, 0.05), at(0.5, 0.24)], 0.11);
}

/// The head of a horse.
fn riders(canvas: &mut Canvas) {
    rimmed(canvas, HORSE, |canvas, colour, rim| {
        canvas.line(colour, [at(0.40, 0.86), at(0.52, 0.36)], 0.34 + rim * 2.0);
        canvas.line(colour, [at(0.52, 0.32), at(0.80, 0.50)], 0.22 + rim * 2.0);
        canvas.line(colour, [at(0.50, 0.28), at(0.52, 0.12)], 0.09 + rim * 2.0);
    });
    canvas.line(INK, [at(0.36, 0.26), at(0.20, 0.78)], 0.11);
    canvas.ellipse(INK, (at(0.60, 0.35), Vec2::splat(0.035)), 0.0);
}

/// A catapult.
fn engines(canvas: &mut Canvas) {
    rimmed(canvas, WOOD, |canvas, colour, rim| {
        canvas.line(colour, [at(0.12, 0.68), at(0.88, 0.68)], 0.12 + rim * 2.0);
        canvas.line(colour, [at(0.62, 0.66), at(0.24, 0.24)], 0.09 + rim * 2.0);
        canvas.line(colour, [at(0.50, 0.66), at(0.66, 0.34)], 0.08 + rim * 2.0);
    });
    for x in [0.26, 0.74] {
        canvas.ellipse(INK, (at(x, 0.80), Vec2::splat(0.13)), 0.0);
        canvas.ellipse(STONE, (at(x, 0.80), Vec2::splat(0.065)), 0.0);
    }
    canvas.ellipse(INK, (at(0.22, 0.20), Vec2::splat(0.14)), 0.0);
    canvas.ellipse(STONE, (at(0.22, 0.20), Vec2::splat(0.095)), 0.0);
}

/// A barn.
fn farm(canvas: &mut Canvas) {
    rimmed(canvas, RED, |canvas, colour, rim| {
        let (left, right) = (0.18 - rim, 0.82 + rim);
        let walls = [at(left, 0.44), at(right, 0.44), at(right, 0.86 + rim), at(left, 0.86 + rim)];
        canvas.polygon(colour, &walls);
        let roof = [at(0.5, 0.12 - rim), at(0.90 + rim, 0.48 + rim), at(0.10 - rim, 0.48 + rim)];
        canvas.polygon(colour, &roof);
    });
    canvas.polygon(WHEAT, &[at(0.38, 0.58), at(0.62, 0.58), at(0.62, 0.86), at(0.38, 0.86)]);
    canvas.line(INK, [at(0.38, 0.58), at(0.62, 0.86)], 0.035);
    canvas.line(INK, [at(0.62, 0.58), at(0.38, 0.86)], 0.035);
}

/// A way into the mountain, held by beams.
fn mine(canvas: &mut Canvas) {
    rimmed(canvas, STONE, |canvas, colour, rim| {
        let rock = [at(0.5, 0.08 - rim), at(0.96 + rim, 0.86 + rim), at(0.04 - rim, 0.86 + rim)];
        canvas.polygon(colour, &rock);
    });
    canvas.polygon(INK, &[at(0.34, 0.48), at(0.66, 0.48), at(0.70, 0.86), at(0.30, 0.86)]);
    for beam in [[at(0.33, 0.47), at(0.67, 0.47)], [at(0.33, 0.47), at(0.29, 0.84)]] {
        canvas.line(WOOD, beam, 0.07);
    }
    canvas.line(WOOD, [at(0.67, 0.47), at(0.71, 0.84)], 0.07);
    canvas.ellipse(COIN, (at(0.5, 0.75), Vec2::splat(0.085)), 0.0);
}

fn flag(canvas: &mut Canvas) {
    canvas.line(INK, [at(0.26, 0.08), at(0.26, 0.93)], 0.09);
    rimmed(canvas, COIN, |canvas, colour, rim| {
        let cloth = [at(0.27, 0.10 - rim), at(0.93 + rim * 1.6, 0.34), at(0.27, 0.58 + rim)];
        canvas.polygon(colour, &cloth);
    });
}
