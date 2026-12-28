/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.511024
+ Revised: 	2026/12/28 19:06:12.783517
*/

//! Arrows for the marches being ordered, and dots along the sea lanes.

use crate::camera::Eye;
use crate::flags::{KeepSize, size_at};
use crate::place::{Way, in_scene, region_at};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bromar_rivals::Table;
use bromar_storage::Look;
use bromar_ui_shared::theme::{Letters, Theme};
use bromar_ui_shared::{Desk, Prefs, Stage, WorldMap, colour_of};

#[derive(Component)]
struct Arrow;

/// A dot of a sea lane.
#[derive(Component)]
struct Buoy;

/// How thick arrows are now. Like flags, they grow less than the land when one comes closer.
#[derive(Resource, Clone, Copy, PartialEq)]
struct Thick(f32);

/// Steps between one thickness and half of it. Arrows are drawn anew at each.
const STEPS: f32 = 6.0;

/// Pieces that an arrow's shaft is made of.
const PIECES: u16 = 20;

pub fn build(app: &mut App) {
    app.insert_resource(Thick(1.0));
    let moved = resource_changed::<WorldMap>.or_eager(resource_changed::<Prefs>);
    app.add_systems(PostUpdate, mark_lanes.run_if(moved.or_eager(resource_changed::<Theme>)));
    let changed = resource_exists_and_changed::<Desk>.or_eager(state_changed::<Stage>);
    let changed = resource_exists::<Desk>.and_then(changed.or_eager(resource_changed::<Thick>));
    app.add_systems(PostUpdate, (thicken, draw.run_if(changed)).chain());
}

fn thicken(eye: Single<&Projection, With<Eye>>, mut thick: ResMut<Thick>) {
    let Projection::Orthographic(flat) = *eye else { return };
    let step = (size_at(flat.scale).log2() * STEPS).round() / STEPS;
    thick.set_if_neq(Thick(step.exp2().min(1.0)));
}

/// A line of dots over the water between regions joined by a sea lane.
fn mark_lanes(
    old: Query<Entity, With<Buoy>>,
    (map, prefs, theme): (Res<WorldMap>, Res<Prefs>, Res<Theme>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    mut commands: Commands,
) {
    let dot = meshes.add(Circle::new(2.4));
    old.iter().for_each(|old| commands.entity(old).despawn());
    let paint = materials.add(match (prefs.0.look, theme.dark) {
        (Look::OldAtlas, false) | (Look::WarRoom, false) => Color::srgba(0.25, 0.17, 0.12, 0.7),
        (Look::WarRoom, true) => Color::srgba(0.55, 0.80, 0.90, 0.65),
        _ => Color::srgba(0.96, 0.93, 0.82, 0.75),
    });
    let dry = |place: Vec2| region_at(&map.0, place).is_some() || place.x.abs() >= edge(&map);
    let lanes = map.0.lanes().iter();
    for way in lanes.flat_map(|(from, to)| Way::between(&map.0, *from, *to)) {
        let steps = (0_u8..).map(|step| f32::from(step) * 13.0 / way.length());
        let places = steps.take_while(|part| *part < 1.0).map(|part| way.at(part));
        for place in places.filter(|place| !dry(*place)) {
            let look = (Mesh2d(dot.clone()), MeshMaterial2d(paint.clone()));
            let place = Transform::from_translation(place.extend(1.0));
            commands.spawn((Buoy, KeepSize, look, place, Pickable::IGNORE));
        }
    }
}

fn edge(map: &WorldMap) -> f32 {
    -in_scene(&map.0, (0.0, 0.0)).x
}

fn draw(
    old: Query<Entity, With<Arrow>>,
    now: (Res<Desk>, Res<State<Stage>>, Res<Letters>, Res<Thick>),
    stock: (ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    mut commands: Commands,
) {
    let (mut meshes, mut materials) = stock;
    old.iter().for_each(|old| commands.entity(old).despawn());
    let (desk, stage, letters, thick) = now;
    if *stage.get() != Stage::Orders {
        return;
    }
    let coin = meshes.add(Circle::new(12.0));
    let ink = materials.add(Color::srgb(0.17, 0.11, 0.09));
    let red = materials.add(colour_of(Some(Table::ME)).lighter(0.08));
    let bright = materials.add(Color::srgb(1.0, 0.93, 0.74));
    let world = desk.sight.known_world();
    for march in &desk.draft.marches {
        let route = world.route(&desk.table.atlas, (Table::ME, march));
        let prepared = desk.march() == Some(*march);
        let fill = if prepared { &bright } else { &red };
        let hops = Way::through(&desk.table.atlas, &route).into_iter().enumerate();
        for (hop, way) in hops.flat_map(|(hop, ways)| ways.into_iter().map(move |way| (hop, way))) {
            for (paint, wide, height) in [(&ink, 13.0, 5.0), (fill, 8.0, 5.1)] {
                let look = (
                    Mesh2d(meshes.add(shape(&way, (wide, thick.0)))),
                    MeshMaterial2d(paint.clone()),
                );
                commands.spawn((
                    Arrow,
                    look,
                    Transform::from_xyz(0.0, 0.0, height),
                    Pickable::IGNORE,
                ));
            }
            if hop > 0 {
                continue;
            }
            let place = Transform::from_translation(way.at(0.42).extend(8.0));
            let look = (Mesh2d(coin.clone()), MeshMaterial2d(ink.clone()));
            let coin = commands.spawn((Arrow, KeepSize, look, place, Pickable::IGNORE)).id();
            let number = Text2d::new(march.troops.count().to_string());
            let words = (number, letters.bold_of(15.0), TextColor(Color::WHITE));
            let above = Transform::from_xyz(0.0, 0.0, 0.1);
            commands.spawn((words, above, Pickable::IGNORE, ChildOf(coin)));
        }
    }
}

/// A bent arrow along a way. The head of a wider one reaches further, so it works as an outline.
fn shape(way: &Way, (wide, thick): (f32, f32)) -> Mesh {
    // Between close flags there is little room, so the arrow uses more of the way.
    let long = way.length();
    let (first, last) = ((26.0 * thick / long).min(0.14), 1.0 - (36.0 * thick / long).min(0.34));
    let mut corners = Vec::new();
    for piece in 0..=PIECES {
        let part = first + (last - first) * f32::from(piece) / f32::from(PIECES);
        let side = (way.at(part + 0.01) - way.at(part - 0.01)).normalize_or_zero().perp() * thick;
        corners.extend([way.at(part) + side * wide / 2.0, way.at(part) - side * wide / 2.0]);
    }
    let ahead = (way.at(last) - way.at(last - 0.02)).normalize_or_zero() * thick;
    let neck = way.at(last);
    let back = ahead * (wide - 8.0) * 0.5;
    corners.extend([
        neck - back + ahead.perp() * (wide + 5.0),
        neck - back - ahead.perp() * (wide + 5.0),
        neck + ahead * (12.0 + wide),
    ]);
    let mut order: Vec<u16> = Vec::new();
    for piece in (0..PIECES).map(|piece| piece * 2) {
        order.extend([piece, piece + 1, piece + 2, piece + 2, piece + 1, piece + 3]);
    }
    let head = PIECES * 2 + 2;
    order.extend([head, head + 1, head + 2]);
    let corners: Vec<[f32; 3]> = corners.into_iter().map(|c| c.extend(0.0).to_array()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_indices(Indices::U16(order))
}
