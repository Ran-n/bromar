/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:56.987152
+ Revised: 	2026/12/28 01:05:45.376318
*/

//! The table where voices are put together, and what turns it into a finished clip.

use crate::clip::Clip;
use crate::filter::Low;
use crate::room::Room;
use crate::wave::frames;
use std::f32::consts::FRAC_PI_4;

/// Seconds of the end that are heard once before the beginning, so that a loop's echoes are
/// already there when it starts.
const LEAD_IN: f32 = 4.0;
/// Seconds that an effect takes to go silent at its very end.
const LAST_FADE: f32 = 0.03;
/// Below this there is nothing to hear, only movement of the speaker, in hertz.
const RUMBLE: f32 = 28.0;
/// Low sounds count less in how loud something seems, in hertz.
const DEAF_BELOW: f32 = 250.0;
/// Seconds over which loudness is measured.
const GLANCE: f32 = 0.05;
/// The level where peaks begin to be rounded, and the level they never reach.
const KNEE: f32 = 0.6;
const CEILING: f32 = 0.92;

/// Where and how a voice is heard.
#[derive(Clone, Copy)]
pub struct Spot {
    /// Seconds from the beginning.
    pub at: f32,
    pub gain: f32,
    /// From -1, left, to 1, right.
    pub pan: f32,
    /// How much of it goes into the room.
    pub wet: f32,
}

impl Spot {
    /// In the middle, with a little of the room.
    pub fn new(at: f32, gain: f32) -> Self {
        Self { at, gain, pan: 0.0, wet: 0.25 }
    }

    pub fn pan(self, pan: f32) -> Self {
        Self { pan, ..self }
    }

    pub fn wet(self, wet: f32) -> Self {
        Self { wet, ..self }
    }
}

/// How a mix is finished.
pub struct Finish {
    /// Seconds that the room takes to go silent.
    pub room: f32,
    /// How loud it seems at its loudest moment, where 1 is a full wave.
    pub loud: f32,
}

#[derive(Clone, Copy, Default)]
struct Frame {
    sides: [f32; 2],
    wet: f32,
}

/// Voices put together.
pub struct Mix {
    frames: Vec<Frame>,
    round: bool,
}

impl Mix {
    /// A mix that begins and ends. What goes on after its end is left out.
    pub fn once(seconds: f32) -> Self {
        Self { frames: vec![Frame::default(); frames(seconds)], round: false }
    }

    /// A mix that is played again and again. What goes on after its end is heard at the beginning.
    pub fn round(seconds: f32) -> Self {
        Self { round: true, ..Self::once(seconds) }
    }

    /// Adds a voice.
    pub fn add(&mut self, voice: &[f32], spot: Spot) {
        let turn = (spot.pan + 1.0) * FRAC_PI_4;
        let sides = [turn.cos() * spot.gain, turn.sin() * spot.gain];
        let wet = spot.wet * spot.gain;
        let length = self.frames.len();
        let mut at = self.place(spot.at);
        let mut rest = voice;
        while !rest.is_empty() && at < length {
            let (now, later) = rest.split_at(rest.len().min(length - at));
            for (frame, sample) in self.frames[at..].iter_mut().zip(now) {
                frame.sides[0] += sample * sides[0];
                frame.sides[1] += sample * sides[1];
                frame.wet += sample * wet;
            }
            rest = if self.round { later } else { &[] };
            at = 0;
        }
    }

    fn place(&self, seconds: f32) -> usize {
        if self.round && seconds < 0.0 {
            self.frames.len() - frames(-seconds)
        } else {
            frames(seconds.max(0.0))
        }
    }

    /// Puts the mix in its room, at its loudness.
    pub fn finish(self, finish: &Finish) -> Clip {
        let mut sound = self.in_room(finish.room);
        if !self.round {
            fade_out(&mut sound);
        }
        let gain = finish.loud / loudness(&sound).max(1e-6);
        let whole = |sample: f32| {
            let sample = rounded(sample * gain) * f32::from(i16::MAX);
            // Much faster than `round`, which is a call for each sample here.
            (sample + 0.5_f32.copysign(sample)) as i16
        };
        Clip::new(sound.iter().flatten().map(|sample| whole(*sample)).collect())
    }

    fn in_room(&self, seconds: f32) -> Vec<[f32; 2]> {
        let mut room = Room::new(seconds);
        let mut rumble = [Low::new(RUMBLE), Low::new(RUMBLE)];
        let mut pass = |frame: &Frame| {
            let echo = room.pass(frame.wet);
            let mut side = |at: usize| {
                let sample = frame.sides[at] + echo[at];
                sample - rumble[at].pass(sample)
            };
            [side(0), side(1)]
        };
        if self.round {
            let from = self.frames.len().saturating_sub(frames(LEAD_IN));
            self.frames[from..].iter().for_each(|frame| {
                pass(frame);
            });
        }
        self.frames.iter().map(pass).collect()
    }
}

fn fade_out(sound: &mut [[f32; 2]]) {
    let last = frames(LAST_FADE).min(sound.len());
    for (left, frame) in sound.iter_mut().rev().take(last).enumerate() {
        let level = left as f32 / last as f32;
        *frame = frame.map(|sample| sample * level);
    }
}

/// How loud the loudest moment seems.
fn loudness(sound: &[[f32; 2]]) -> f32 {
    let mut deaf = [Low::new(DEAF_BELOW), Low::new(DEAF_BELOW)];
    let mut power = |frame: &[f32; 2]| {
        let side = |at: usize, deaf: &mut Low| {
            let heard = frame[at] - 0.8 * deaf.pass(frame[at]);
            heard * heard
        };
        let [left, right] = &mut deaf;
        side(0, left) + side(1, right)
    };
    let glance = frames(GLANCE);
    let moments = sound.chunks(glance).map(|part| part.iter().map(&mut power).sum::<f32>());
    (moments.fold(0.0, f32::max) / (2 * glance) as f32).sqrt()
}

/// Rounds off peaks instead of cutting them.
fn rounded(sample: f32) -> f32 {
    let over = sample.abs() - KNEE;
    if over <= 0.0 {
        return sample;
    }
    let space = CEILING - KNEE;
    (KNEE + space * over / (over + space)).copysign(sample)
}
