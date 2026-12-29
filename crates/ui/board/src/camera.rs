/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.561975
+ Revised: 	2026/12/29 11:17:41.524170
*/

//! Looking at the map: the wheel comes closer, and dragging moves along.

use crate::land::Dragged;
use crate::place::seat;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bromar_ui_shared::{Desk, Page, Stage, WorldMap};
use bromar_world::World;

/// How close the game begins: closer where regions are smaller.
const fn first(world: World) -> f32 {
    match world {
        World::Few => 0.55,
        World::More => 0.42,
        World::Many => 0.34,
    }
}

/// Dots a finger or mouse may slip before a click becomes a drag.
const SLIP: f32 = 6.0;

/// The camera on the map.
#[derive(Component, Clone, Copy, Debug)]
pub struct Eye {
    pub middle: Vec2,
    /// Part of the whole map that is shown: 1 is all of it.
    pub part: f32,
}

impl Eye {
    /// The smallest part of the map that can fill the screen.
    pub const CLOSEST: f32 = 0.16;
}

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, open);
    app.add_systems(OnEnter(Stage::Start), |mut eye: Single<&mut Eye>| {
        **eye = Eye { middle: Vec2::ZERO, part: 1.0 };
    });
    app.add_systems(OnTransition { exited: Stage::Start, entered: Stage::Orders }, go_home);
    // Pages that cover the map keep the wheel and the keys to themselves.
    let open = |page: Res<Page>| matches!(*page, Page::Table | Page::NewGame);
    app.add_systems(
        Update,
        ((zoom.run_if(not(over_a_panel)), walk, drag).chain().run_if(open), look).chain(),
    );
}

fn open(mut commands: Commands) {
    commands.spawn((Camera2d, IsDefaultUiCamera, Eye { middle: Vec2::ZERO, part: 1.0 }));
}

fn go_home(desk: Res<Desk>, mut eye: Single<&mut Eye>) {
    let atlas = &desk.table.atlas;
    let middle = seat(atlas, desk.chosen.unwrap_or(desk.table.setup.home));
    **eye = Eye { middle, part: first(atlas.world) };
}

/// How many dots of the map lie in one dot of the screen when all of it is shown.
#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
fn whole(map: &WorldMap, screen: Vec2) -> f32 {
    (Vec2::new(map.0.width as f32, map.0.height as f32) / screen.max(Vec2::ONE)).max_element()
}

/// Whether the pointer is on a panel, which the wheel then rolls.
fn over_a_panel(hovered: Option<Res<HoverMap>>, panels: Query<(), With<Node>>) -> bool {
    let hovered = hovered.iter().flat_map(|hovered| hovered.values());
    hovered.flat_map(|hits| hits.keys()).any(|entity| panels.contains(*entity))
}

fn zoom(
    wheel: Res<AccumulatedMouseScroll>,
    window: Query<&Window, With<PrimaryWindow>>,
    map: Res<WorldMap>,
    mut eye: Single<(&mut Eye, &Camera)>,
) {
    let Some(screen) = eye.1.logical_viewport_size().filter(|_| wheel.delta.y != 0.0) else {
        return;
    };
    let turned = wheel.delta.y.clamp(-3.0, 3.0);
    let eye = &mut eye.0;
    let part = (eye.part * 0.86_f32.powf(turned)).clamp(Eye::CLOSEST, 1.0);
    // What lies under the pointer stays there.
    let pointer = window.iter().find_map(Window::cursor_position).unwrap_or(screen / 2.0);
    let off = (pointer - screen / 2.0) * Vec2::new(1.0, -1.0) * whole(&map, screen);
    let shift = off * (eye.part - part);
    eye.middle += shift;
    eye.part = part;
}

fn walk(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut eye: Single<&mut Eye>) {
    let held = |pair: [KeyCode; 2]| f32::from(u8::from(keys.any_pressed(pair)));
    let across =
        held([KeyCode::ArrowRight, KeyCode::KeyD]) - held([KeyCode::ArrowLeft, KeyCode::KeyA]);
    let up = held([KeyCode::ArrowUp, KeyCode::KeyW]) - held([KeyCode::ArrowDown, KeyCode::KeyS]);
    let way = Vec2::new(across, up);
    if way != Vec2::ZERO {
        let step = way * eye.part * 1300.0 * time.delta_secs();
        eye.middle += step;
    }
}

fn drag(
    mut drags: MessageReader<PointerDrag>,
    ground: Query<(), With<Sprite>>,
    state: (Res<WorldMap>, ResMut<Dragged>),
    mut eye: Single<(&mut Eye, &Camera)>,
) {
    let (map, mut dragged) = state;
    let Some(screen) = eye.1.logical_viewport_size() else { return };
    for drag in drags.read().filter(|drag| ground.contains(drag.entity)) {
        if drag.distance.length() > SLIP {
            dragged.0 = true;
        }
        if dragged.0 {
            let scale = whole(&map, screen) * eye.0.part;
            eye.0.middle -= drag.delta * Vec2::new(1.0, -1.0) * scale;
        }
    }
}

/// Puts the camera where the eye is, without leaving the map.
#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
fn look(map: Res<WorldMap>, eye: Single<(&mut Eye, &Camera, &mut Transform, &mut Projection)>) {
    let (mut eye, camera, mut place, mut projection) = eye.into_inner();
    let Some(screen) = camera.logical_viewport_size() else { return };
    let scale = whole(&map, screen) * eye.part;
    let half = Vec2::new(map.0.width as f32, map.0.height as f32) / 2.0;
    let room = (half - screen * scale / 2.0 + Vec2::splat(60.0)).max(Vec2::ZERO);
    let middle = eye.middle.clamp(-room, room);
    if middle != eye.middle {
        eye.middle = middle;
    }
    place.translation = middle.extend(place.translation.z);
    if let Projection::Orthographic(flat) = &mut *projection {
        flat.scale = scale;
    }
}
