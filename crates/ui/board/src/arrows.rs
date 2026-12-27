/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.511024
+ Revised: 	2026/12/27 21:30:49.511024
*/

//! Arrows for the marches being ordered, and dots along the sea lanes.

use crate::flags::KeepSize;
use crate::place::{Way, in_scene, region_at};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bromar_rivals::Table;
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::{Desk, Stage, WorldMap, colour_of};

#[derive(Component)]
struct Arrow;

/// Pieces that an arrow's shaft is made of.
const PIECES: u16 = 20;

pub fn build(app: &mut App) {
    app.add_systems(Startup, mark_lanes);
    let changed = resource_exists_and_changed::<Desk>.or_else(state_changed::<Stage>);
    app.add_systems(PostUpdate, draw.run_if(resource_exists::<Desk>.and_then(changed)));
}

/// A line of dots over the water between regions joined by a sea lane.
fn mark_lanes(
    map: Res<WorldMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
) {
    let dot = meshes.add(Circle::new(2.4));
    let paint = materials.add(Color::srgba(0.96, 0.93, 0.82, 0.75));
    let dry = |place: Vec2| region_at(&map.0, place).is_some() || place.x.abs() >= edge(&map);
    let lanes = map.0.lanes().iter();
    for way in lanes.flat_map(|(from, to)| Way::between(&map.0, *from, *to)) {
        let steps = (0_u8..).map(|step| f32::from(step) * 13.0 / way.length());
        let places = steps.take_while(|part| *part < 1.0).map(|part| way.at(part));
        for place in places.filter(|place| !dry(*place)) {
            let look = (Mesh2d(dot.clone()), MeshMaterial2d(paint.clone()));
            let place = Transform::from_translation(place.extend(1.0));
            commands.spawn((look, place, Pickable::IGNORE));
        }
    }
}

fn edge(map: &WorldMap) -> f32 {
    -in_scene(&map.0, (0.0, 0.0)).x
}

fn draw(
    old: Query<Entity, With<Arrow>>,
    now: (Res<Desk>, Res<State<Stage>>, Res<WorldMap>, Res<Letters>),
    stock: (ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    mut commands: Commands,
) {
    let (mut meshes, mut materials) = stock;
    old.iter().for_each(|old| commands.entity(old).despawn());
    let (desk, stage, map, letters) = now;
    if *stage.get() != Stage::Orders {
        return;
    }
    let coin = meshes.add(Circle::new(12.0));
    let ink = materials.add(Color::srgb(0.17, 0.11, 0.09));
    let red = materials.add(colour_of(Some(Table::ME)).lighter(0.08));
    let bright = materials.add(Color::srgb(1.0, 0.93, 0.74));
    for march in &desk.draft.marches {
        let prepared = desk.march() == Some(*march);
        let fill = if prepared { &bright } else { &red };
        for way in Way::between(&map.0, march.from, march.to) {
            for (paint, wide, height) in [(&ink, 13.0, 5.0), (fill, 8.0, 5.1)] {
                let look = (Mesh2d(meshes.add(shape(&way, wide))), MeshMaterial2d(paint.clone()));
                commands.spawn((
                    Arrow,
                    look,
                    Transform::from_xyz(0.0, 0.0, height),
                    Pickable::IGNORE,
                ));
            }
            let place = Transform::from_translation(way.at(0.42).extend(8.0));
            let look = (Mesh2d(coin.clone()), MeshMaterial2d(ink.clone()));
            let coin = commands.spawn((Arrow, KeepSize, look, place, Pickable::IGNORE)).id();
            let number = Text2d::new(march.troops.to_string());
            let words = (number, letters.bold_of(15.0), TextColor(Color::WHITE));
            let above = Transform::from_xyz(0.0, 0.0, 0.1);
            commands.spawn((words, above, Pickable::IGNORE, ChildOf(coin)));
        }
    }
}

/// A bent arrow along a way. The head of a wider one reaches further, so it works as an outline.
fn shape(way: &Way, wide: f32) -> Mesh {
    // Between close flags there is little room, so the arrow uses more of the way.
    let long = way.length();
    let (first, last) = ((26.0 / long).min(0.14), 1.0 - (36.0 / long).min(0.34));
    let mut corners = Vec::new();
    for piece in 0..=PIECES {
        let part = first + (last - first) * f32::from(piece) / f32::from(PIECES);
        let side = (way.at(part + 0.01) - way.at(part - 0.01)).normalize_or_zero().perp();
        corners.extend([way.at(part) + side * wide / 2.0, way.at(part) - side * wide / 2.0]);
    }
    let ahead = (way.at(last) - way.at(last - 0.02)).normalize_or_zero();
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
