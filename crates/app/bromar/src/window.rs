/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:36:32.716162
+ Revised: 	2026/12/28 01:36:32.716162
*/

//! Opens the window with something on it: it stays hidden until the first pictures are drawn, and
//! carries the mark of the game in the title bar and the task bar.

use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use bromar_storage::Claim;
use std::time::Duration;
use winit::window::Icon;

/// Pictures drawn before the window shows, so that it never opens white.
const HIDDEN: u8 = 4;

/// Seconds between two looks for a call from another copy.
const LISTENING: f32 = 0.3;

const MARK: &[u8] = include_bytes!("../../../../assets/brand/bromar-256.png");

pub fn build(app: &mut App) {
    app.add_systems(Update, (put_on, show));
}

/// This copy's hold on the folder with the games.
#[derive(Resource)]
struct Held(Claim);

/// Comes to the front when the person starts the program again instead of opening it twice.
pub fn answer_calls(app: &mut App, claim: Claim) {
    let listening = on_timer(Duration::from_secs_f32(LISTENING));
    app.insert_resource(Held(claim)).add_systems(Update, come_forward.run_if(listening));
}

fn come_forward(held: Res<Held>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if held.0.called() {
        for mut window in &mut windows {
            window.set_minimized(false);
            window.focused = true;
        }
    }
}

fn show(mut windows: Query<&mut Window, With<PrimaryWindow>>, mut drawn: Local<u8>) {
    if *drawn > HIDDEN {
        return;
    }
    *drawn += 1;
    if *drawn > HIDDEN {
        windows.iter_mut().for_each(|mut window| window.visible = true);
    }
}

/// The window opens a moment after the program starts, so this tries until it is there.
fn put_on(windows: Query<Entity, With<PrimaryWindow>>, mut done: Local<bool>) {
    let Some(window) = windows.iter().next().filter(|_| !*done) else { return };
    WINIT_WINDOWS.with_borrow(|open| {
        if let Some(open) = open.get_window(window) {
            open.set_window_icon(mark());
            *done = true;
        }
    });
}

fn mark() -> Option<Icon> {
    let kind = ImageType::Extension("png");
    let formats = CompressedImageFormats::NONE;
    let picture =
        Image::from_buffer(MARK, kind, formats, true, ImageSampler::linear(), default()).ok()?;
    let (width, height) = (picture.width(), picture.height());
    Icon::from_rgba(picture.data?, width, height)
        .inspect_err(|error| warn!("the window stays without its mark: {error}"))
        .ok()
}
