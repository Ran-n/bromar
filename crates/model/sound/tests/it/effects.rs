/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.272474
+ Revised: 	2026/12/28 01:05:46.078025
*/

use crate::gauge::{offset, peak, rms, side};
use bromar_sound::{Clip, Effect, effect};
use std::ops::RangeInclusive;

/// Checks both sides of every effect.
fn each_side(check: impl Fn(Effect, &[f32])) {
    for kind in Effect::ALL {
        let clip = effect(*kind);
        check(*kind, &side(&clip, 0));
        check(*kind, &side(&clip, 1));
    }
}

fn lasts(kind: Effect) -> RangeInclusive<f32> {
    match kind {
        Effect::Press => 0.03..=0.12,
        Effect::March => 1.6..=1.8,
        Effect::Victory | Effect::Defeat => 4.0..=7.0,
        _ => 0.2..=2.5,
    }
}

/// The level of the loudest twentieth of a second, over both sides.
fn loudest(clip: &Clip) -> f32 {
    let sides = [side(clip, 0), side(clip, 1)];
    let parts = sides.iter().flat_map(|sound| sound.as_chunks::<2205>().0);
    parts.map(|part| rms(part)).fold(0.0, f32::max)
}

#[test]
fn every_effect_is_heard_without_clipping() {
    each_side(|kind, sound| {
        let peak = peak(sound);
        assert!((0.05..0.95).contains(&peak), "{kind:?} peaks at {peak}");
    });
}

#[test]
fn effects_start_and_end_in_silence() {
    each_side(|kind, sound| {
        let first = sound[0].abs();
        let last = peak(&sound[sound.len() - 40..]);
        assert!(first < 0.004, "{kind:?} starts at {first}");
        assert!(last < 0.004, "{kind:?} ends at {last}");
    });
}

#[test]
fn effects_lie_around_the_middle() {
    each_side(|kind, sound| {
        let offset = offset(sound);
        assert!(offset < 0.002, "{kind:?} is off by {offset}");
    });
}

#[test]
fn effects_last_as_long_as_they_should() {
    for kind in Effect::ALL {
        let seconds = effect(*kind).seconds();
        assert!(lasts(*kind).contains(&seconds), "{kind:?} lasts {seconds} s");
    }
}

#[test]
fn effects_are_balanced_and_the_desk_is_quiet() {
    let level = |kind| loudest(&effect(kind));
    for kind in Effect::ALL {
        let level = level(*kind);
        assert!((0.04..0.45).contains(&level), "{kind:?} has a level of {level}");
    }
    let field = level(Effect::Taken).min(level(Effect::Clash));
    assert!(level(Effect::Press) < field / 2.0);
    assert!(level(Effect::Choose) < field / 2.0);
}

#[test]
fn effects_are_the_same_every_time_and_unlike_each_other() {
    let clips: Vec<Clip> = Effect::ALL.iter().map(|kind| effect(*kind)).collect();
    for (at, kind) in Effect::ALL.iter().enumerate() {
        assert!(clips[at] == effect(*kind), "{kind:?} changes");
        assert!(!clips[..at].contains(&clips[at]), "{kind:?} is there twice");
    }
}
