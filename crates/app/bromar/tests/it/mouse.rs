/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:49:22.132405
+ Revised: 	2026/12/28 12:11:17.857913
*/

//! Plays with the mouse, in a window that never opens.

use bevy::camera::NormalizedRenderTarget;
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::{PrimaryWindow, WindowRef};
use bromar_storage::Settings;
use bromar_ui_board::Eye;
use bromar_ui_shared::{Choice, Desk, Page, Stage, WorldMap};
use bromar_world::RegionId;

/// A place on the screen of the middle of a region's flag.
fn on_screen(app: &mut App, region: RegionId) -> Vec2 {
    let map = &app.world().resource::<WorldMap>().0;
    let (column, row) = map.seats[region.index()];
    let scene = Vec3::new(column - map.width as f32 / 2.0, map.height as f32 / 2.0 - row, 0.0);
    let mut cameras = app.world_mut().query_filtered::<(&Camera, &GlobalTransform), With<Eye>>();
    let (camera, place) = cameras.single(app.world()).expect("one camera");
    camera.world_to_viewport(place, scene).expect("the region is on the screen")
}

pub fn click(app: &mut App, position: Vec2) {
    let mut windows = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(app.world()).ok();
    let window = WindowRef::Primary.normalize(window).expect("a window");
    let target = NormalizedRenderTarget::Window(window);
    let button = PointerButton::Primary;
    let moved = PointerAction::Move { delta: Vec2::ONE };
    for action in [moved, PointerAction::Press(button), PointerAction::Release(button)] {
        let location = Location { target: target.clone(), position };
        app.world_mut().write_message(PointerInput::new(PointerId::Mouse, location, action));
        app.update();
        app.update();
    }
}

/// The middle of a text on the screen, once it has stopped moving.
pub fn text(app: &mut App, words: &str) -> Vec2 {
    let mut last = place_of(app, words);
    let mut still = 0;
    while still < 3 {
        app.update();
        let now = place_of(app, words);
        still = if now == last { still + 1 } else { 0 };
        last = now;
    }
    last
}

fn place_of(app: &mut App, words: &str) -> Vec2 {
    let mut texts = app.world_mut().query::<(&Text, &UiGlobalTransform)>();
    let found = texts.iter(app.world()).find(|(text, _)| text.0 == words);
    found.map(|(_, place)| place.translation).unwrap_or_else(|| panic!("{words} is not there"))
}

#[test]
fn the_mouse_picks_a_home_begins_and_attacks() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = bromar_storage::Storage::at(folder.path());
    let language = Some("en".to_owned());
    storage.remember(&Settings { language, ..Settings::default() }).expect("a language");
    let mut app = crate::start_with(storage, Some(crate::unopened()));
    (0..4).for_each(|_| app.update());

    let new_game = text(&mut app, "New game");
    click(&mut app, new_game);
    assert_eq!(*app.world().resource::<Page>(), Page::NewGame);

    let place = on_screen(&mut app, crate::place("india"));
    click(&mut app, place);
    assert_eq!(app.world().resource::<Choice>().0.home, crate::place("india"));

    let begin = text(&mut app, "Begin");
    click(&mut app, begin);
    crate::until(&mut app, Stage::Orders);
    (0..4).for_each(|_| app.update());
    assert!(app.world().resource::<Desk>().owns(crate::place("india")));

    let place = on_screen(&mut app, crate::place("persia"));
    click(&mut app, place);
    let march = app.world().resource::<Desk>().march().expect("a march");
    assert_eq!((march.from, march.to), (crate::place("india"), crate::place("persia")));

    let half = text(&mut app, "Half");
    click(&mut app, half);
    assert_eq!(app.world().resource::<Desk>().march().map(|march| march.troops.count()), Some(4));
}
