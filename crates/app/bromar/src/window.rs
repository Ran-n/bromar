/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:36:32.716162
+ Revised: 	2026/12/28 02:28:56.842462
*/

//! Opens the window with something on it: it stays hidden until the map can be drawn, and carries
//! the mark of the game in the title bar and the task bar.

use bevy::ecs::system::NonSendMarker;
#[cfg(not(windows))]
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp};
use bevy::time::common_conditions::on_timer;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use bromar_storage::Claim;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;
use winit::window::{Icon, Window as Frame};

/// Complete pictures drawn before the window shows, so that it never opens white or half drawn.
const HIDDEN: u8 = 3;

/// The window shows after this long whatever happens, because a hidden one can't be closed.
const LONGEST_HIDDEN: Duration = Duration::from_secs(5);

/// Seconds between two looks for a call from another copy.
const LISTENING: f32 = 0.3;

pub fn build(app: &mut App) {
    let drawn = Drawn::default();
    app.insert_resource(drawn.clone()).add_systems(Update, (put_on, show));
    if let Some(painter) = app.get_sub_app_mut(RenderApp) {
        painter.insert_resource(drawn).add_systems(Render, count);
    }
}

/// How many pictures in a row had everything on them. The side that draws counts them.
#[derive(Resource, Clone, Default)]
struct Drawn(Arc<AtomicU8>);

/// The graphics card prepares each kind of drawing apart, and leaves out what isn't ready.
fn count(drawn: Res<Drawn>, kinds: Res<PipelineCache>) {
    let before = drawn.0.load(Ordering::Relaxed);
    let complete = kinds.waiting_pipelines().next().is_none();
    drawn.0.store(if complete { before.saturating_add(1) } else { 0 }, Ordering::Relaxed);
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

fn show(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    drawn: Res<Drawn>,
    time: Res<Time<Real>>,
    mut done: Local<bool>,
) {
    let late = time.elapsed() > LONGEST_HIDDEN;
    if *done || (drawn.0.load(Ordering::Relaxed) < HIDDEN && !late) {
        return;
    }
    *done = true;
    windows.iter_mut().for_each(|mut window| window.visible = true);
}

/// The window opens a moment after the program starts, so this tries until it is there. Only the
/// main thread knows the open windows.
fn put_on(
    windows: Query<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
    _main_thread: NonSendMarker,
) {
    let Some(window) = windows.iter().next().filter(|_| !*done) else { return };
    WINIT_WINDOWS.with_borrow(|open| {
        if let Some(open) = open.get_window(window) {
            mark(open);
            *done = true;
        }
    });
}

/// Windows wants a small mark for the title bar and a larger one for the task bar, and the icon
/// of the program has a drawing for each size.
#[cfg(windows)]
fn mark(window: &Frame) {
    use winit::dpi::LogicalSize;
    use winit::platform::windows::{IconExtWindows, WindowExtWindows};

    /// The number that the icon has inside the program.
    const ICON: u16 = 1;
    let sized = |side: u32| {
        let size = LogicalSize::new(side, side).to_physical(window.scale_factor());
        Icon::from_resource(ICON, Some(size))
            .inspect_err(|error| warn!("the window stays without its mark: {error}"))
            .ok()
    };
    window.set_window_icon(sized(16));
    window.set_taskbar_icon(sized(32));
}

#[cfg(not(windows))]
fn mark(window: &Frame) {
    window.set_window_icon(picture());
}

#[cfg(not(windows))]
fn picture() -> Option<Icon> {
    const MARK: &[u8] = include_bytes!("../../../../assets/brand/bromar-256.png");
    let kind = ImageType::Extension("png");
    let formats = CompressedImageFormats::NONE;
    let picture = Image::from_buffer(MARK, kind, formats, true, ImageSampler::linear(), default())
        .inspect_err(|error| warn!("the window stays without its mark: {error}"))
        .ok()?;
    let (width, height) = (picture.width(), picture.height());
    Icon::from_rgba(picture.data?, width, height)
        .inspect_err(|error| warn!("the window stays without its mark: {error}"))
        .ok()
}
