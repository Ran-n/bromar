/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:02:12.370901
+ Revised: 	2026/12/28 01:02:12.370901
*/

//! Composes the clips on other threads when the program starts, and plays them.

use crate::listen::Heard;
use bevy::audio::Volume;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use bromar_rules::Event;
use bromar_sound::{Effect, Tune, effect, tune};
use bromar_storage::Settings;
use bromar_ui_shared::{Desk, Prefs, Stage};

/// Seconds that one piece of music takes to give way to another.
const FADE: f32 = 2.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Piece {
    Effect(Effect),
    Tune(Tune),
}

/// Clips that are still being composed, and those that are ready.
#[derive(Resource, Default)]
struct Band {
    coming: Vec<Task<(Piece, Vec<u8>)>>,
    ready: HashMap<Piece, Handle<AudioSource>>,
}

/// Music that plays, and how loud it is before the person's choice, from 0 to 1.
#[derive(Component)]
struct Music {
    tune: Tune,
    part: f32,
}

pub fn build(app: &mut App) {
    app.init_resource::<Band>();
    app.add_systems(Startup, compose);
    app.add_systems(Update, (gather, play_effects, change_music, fade).chain());
}

fn compose(mut band: ResMut<Band>) {
    let pool = AsyncComputeTaskPool::get();
    let effects = Effect::ALL.iter().map(|one| Piece::Effect(*one));
    let tunes = Tune::ALL.iter().map(|one| Piece::Tune(*one));
    let clip = |piece| match piece {
        Piece::Effect(one) => effect(one).wav(),
        Piece::Tune(one) => tune(one).wav(),
    };
    let all = effects.chain(tunes);
    band.coming = all.map(|piece| pool.spawn(async move { (piece, clip(piece)) })).collect();
}

fn gather(mut band: ResMut<Band>, mut sources: ResMut<Assets<AudioSource>>) {
    if band.coming.is_empty() {
        return;
    }
    let mut waiting = Vec::new();
    for mut task in std::mem::take(&mut band.coming) {
        match block_on(poll_once(&mut task)) {
            Some((piece, bytes)) => {
                let source = sources.add(AudioSource { bytes: bytes.into() });
                band.ready.insert(piece, source);
            }
            None => waiting.push(task),
        }
    }
    band.coming = waiting;
}

/// The ear hears steps in loudness, not in power.
fn loudness(chosen: u8) -> f32 {
    (f32::from(chosen) / f32::from(Settings::LOUDEST)).powi(2)
}

fn play_effects(
    mut heard: MessageReader<Heard>,
    (band, prefs): (Res<Band>, Res<Prefs>),
    mut commands: Commands,
) {
    let volume = loudness(prefs.0.effects);
    for Heard(effect) in heard.read().filter(|_| volume > 0.0) {
        if let Some(source) = band.ready.get(&Piece::Effect(*effect)) {
            let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume));
            commands.spawn((AudioPlayer(source.clone()), settings));
        }
    }
}

/// The music that fits what is going on.
fn fitting(stage: Stage, desk: Option<&Desk>) -> Tune {
    let Some(desk) = desk.filter(|_| stage != Stage::Start) else { return Tune::Menu };
    let war = desk.news.iter().any(|event| {
        matches!(
            event,
            Event::Betrayed { .. } | Event::Met { .. } | Event::Taken { from: Some(_), .. }
        )
    });
    if war { Tune::War } else { Tune::Calm }
}

fn change_music(
    (stage, desk): (Res<State<Stage>>, Option<Res<Desk>>),
    band: Res<Band>,
    playing: Query<&Music>,
    mut commands: Commands,
) {
    let wanted = fitting(*stage.get(), desk.as_deref());
    if playing.iter().any(|music| music.tune == wanted) {
        return;
    }
    if let Some(source) = band.ready.get(&Piece::Tune(wanted)) {
        let settings = PlaybackSettings::LOOP.with_volume(Volume::SILENT);
        commands.spawn((Music { tune: wanted, part: 0.0 }, AudioPlayer(source.clone()), settings));
    }
}

/// Brings in the music that fits and lets the rest die away.
fn fade(
    time: Res<Time>,
    (stage, desk, prefs): (Res<State<Stage>>, Option<Res<Desk>>, Res<Prefs>),
    mut playing: Query<(Entity, &mut Music, Option<&mut AudioSink>)>,
    mut commands: Commands,
) {
    let wanted = fitting(*stage.get(), desk.as_deref());
    let step = time.delta_secs() / FADE;
    for (entity, mut music, sink) in &mut playing {
        let goal = if music.tune == wanted { step } else { -step };
        music.part = (music.part + goal).clamp(0.0, 1.0);
        if music.part <= 0.0 && music.tune != wanted {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(music.part * loudness(prefs.0.music)));
        }
    }
}
