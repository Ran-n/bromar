/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.525584
+ Revised: 	2026/12/28 01:05:46.261680
*/

use crate::gauge::{jump, offset, peak, rms, side};
use bromar_sound::{Clip, Tune, tune};
use std::sync::LazyLock;

/// Music takes a while to make, so the tests share it.
static TUNES: LazyLock<Vec<(Tune, Clip)>> =
    LazyLock::new(|| Tune::ALL.iter().map(|kind| (*kind, tune(*kind))).collect());

/// Checks both sides of every tune.
fn each_side(check: impl Fn(Tune, &[f32])) {
    for (kind, clip) in TUNES.iter() {
        check(*kind, &side(clip, 0));
        check(*kind, &side(clip, 1));
    }
}

#[test]
fn tunes_last_between_one_and_two_minutes() {
    for (kind, clip) in TUNES.iter() {
        assert!((60.0..=110.0).contains(&clip.seconds()), "{kind:?} lasts {} s", clip.seconds());
    }
}

#[test]
fn tunes_are_heard_without_clipping() {
    each_side(|kind, sound| {
        let (peak, level) = (peak(sound), rms(sound));
        assert!(peak < 0.95, "{kind:?} peaks at {peak}");
        assert!((0.02..0.3).contains(&level), "{kind:?} has a level of {level}");
        assert!(offset(sound) < 0.001, "{kind:?} is off the middle");
    });
}

#[test]
fn tunes_never_fall_silent() {
    each_side(|kind, sound| {
        for (second, part) in sound.as_chunks::<44_100>().0.iter().enumerate() {
            assert!(rms(part) > 0.004, "{kind:?} is silent at {second} s");
        }
    });
}

#[test]
fn the_end_leads_into_the_beginning() {
    each_side(|kind, sound| {
        let near = 2_000;
        let end = &sound[sound.len() - near..];
        let start = &sound[..near];
        let seam = jump(&[end[near - 1], start[0]]);
        let around = jump(end).max(jump(start));
        assert!(seam <= around, "{kind:?} jumps by {seam}, and by {around} around it");
        let (before, after) = (rms(end), rms(start));
        assert!(after < before * 4.0 && before < after * 4.0, "{kind:?}: {before} to {after}");
    });
}

#[test]
fn a_tune_is_the_same_every_time() {
    for (kind, clip) in TUNES.iter() {
        assert!(*clip == tune(*kind), "{kind:?} changes");
    }
}

/// Run it alone with `--release -- --ignored`: other work on the computer slows it down.
#[test]
#[ignore = "measures time, which only means something in a release build"]
fn all_the_music_is_made_in_three_seconds() {
    let start = std::time::Instant::now();
    let made: Vec<Clip> = Tune::ALL.iter().map(|kind| tune(*kind)).collect();
    let took = start.elapsed();
    println!("made in {took:?}");
    assert_eq!(made.len(), Tune::ALL.len());
    assert!(took.as_secs_f32() < 3.0, "it took {took:?}");
}
