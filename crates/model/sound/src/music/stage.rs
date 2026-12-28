/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.226734
+ Revised: 	2026/12/28 01:05:45.469556
*/

//! The players: turn notes and chords into voices, with the small unevenness of real hands.

use super::theme::{Chord, Note};
use crate::mix::Spot;
use crate::scene::Scene;
use crate::voice::{Drum, Pipe, Pluck, Tone};

/// Seconds that a player may be early or late, and how much louder or softer than meant.
const LATE: f32 = 0.012;
const UNEVEN: f32 = 0.12;
/// Seconds of a grace note.
const GRACE: f32 = 0.055;
/// Notes up to so many seconds never get one.
const PLAIN: f32 = 0.6;
/// Semitones between the two sides of a wide sound.
const WIDE: f32 = 0.035;

/// Who sings a line.
#[derive(Clone, Copy, PartialEq)]
pub enum Instrument {
    Pipe,
    Horn,
    Harp,
}

/// How a line is sung.
#[derive(Clone, Copy)]
pub struct Part {
    pub instrument: Instrument,
    /// Semitones higher than written.
    pub shift: f32,
    /// How many times slower than written.
    pub stretch: f32,
    pub gain: f32,
    pub pan: f32,
}

impl Part {
    pub fn new(instrument: Instrument) -> Self {
        Self { instrument, shift: 0.0, stretch: 1.0, gain: 0.3, pan: 0.0 }
    }
}

/// Chords that follow each other.
#[derive(Clone, Copy)]
pub struct Passage<'a> {
    /// The step where it begins.
    pub from: f32,
    /// Steps that each chord lasts.
    pub steps: f32,
    pub chords: &'a [Chord],
}

impl Passage<'_> {
    /// Steps that all of it lasts.
    pub fn length(&self) -> f32 {
        self.chords.len() as f32 * self.steps
    }
}

/// A scene whose time is counted in steps of the music.
pub struct Stage {
    pub scene: Scene,
    /// Seconds of one step.
    pub step: f32,
}

impl Stage {
    fn spot(&mut self, step: f32, gain: f32) -> Spot {
        let at = step * self.step + self.scene.chance.near(0.0, LATE);
        Spot::new(at, gain * self.scene.chance.near(1.0, UNEVEN))
    }

    /// Sings a line from a step on.
    pub fn sing(&mut self, from: f32, line: &[Note], part: &Part) {
        let mut at = from;
        for note in line {
            let steps = note.steps * part.stretch;
            if note.pitch > 0.0 {
                let now = Note { pitch: note.pitch + part.shift, steps };
                let spot = self.spot(at, part.gain).pan(part.pan);
                self.sound(now, part.instrument, spot);
            }
            at += steps;
        }
    }

    fn sound(&mut self, note: Note, instrument: Instrument, spot: Spot) {
        let Note { pitch, steps } = note;
        let seconds = steps * self.step;
        let force = self.scene.chance.near(0.5, 0.2);
        match instrument {
            Instrument::Pipe => {
                if seconds > PLAIN {
                    self.grace(pitch, spot);
                }
                let pipe = Pipe { pitch, seconds: seconds + 0.05, force };
                self.scene.add(&pipe, spot.wet(0.4));
            }
            Instrument::Horn => {
                let horn = Tone::horn(pitch, seconds + 0.1, force);
                self.scene.add(&horn, spot.wet(0.4));
            }
            Instrument::Harp => self.pluck(pitch, spot),
        }
    }

    /// The quick touch of the note above that pipers start a note with, now and then.
    fn grace(&mut self, pitch: f32, spot: Spot) {
        if self.scene.chance.share() > 0.4 {
            return;
        }
        // From E, F sharp and B the note two semitones up is outside one of the modes.
        let above = if matches!(pitch as i32 % 12, 4 | 6 | 11) { 3.0 } else { 2.0 };
        let pipe = Pipe { pitch: pitch + above, seconds: GRACE + 0.05, force: 0.3 };
        let early = Spot { at: spot.at - GRACE, gain: spot.gain * 0.6, ..spot };
        self.scene.add(&pipe, early.wet(0.4));
    }

    /// Plucks one string. Low strings ring longer.
    fn pluck(&mut self, pitch: f32, spot: Spot) {
        let ring = 3.4 * ((60.0 - pitch) / 30.0).exp2();
        let force = self.scene.chance.near(0.35, 0.2);
        self.scene.add(&Pluck { pitch, force, ring }, spot.wet(0.35));
    }

    /// Plucks a string of the harp, low ones on the left and high ones on the right.
    pub fn harp(&mut self, step: f32, pitch: f32, gain: f32) {
        let spot = self.spot(step, gain).pan((pitch - 58.0) / 45.0);
        self.pluck(pitch, spot);
    }

    /// Plucks a whole chord, from the bass up.
    pub fn strum(&mut self, step: f32, chord: &Chord, gain: f32) {
        let [low, middle, high] = chord.voices;
        for (turn, pitch) in [chord.bass, low, middle, high].into_iter().enumerate() {
            self.harp(step + 0.035 * turn as f32 / self.step, pitch, gain);
        }
    }

    /// Lays soft voices under everything. A voice that keeps its note from one chord to the next
    /// holds it.
    pub fn bed(&mut self, passage: &Passage, gain: f32) {
        for voice in 0..3 {
            let mut at = passage.from;
            for held in passage.chords.chunk_by(|one, next| one.voices[voice] == next.voices[voice])
            {
                let length = held.len() as f32 * passage.steps;
                self.pad(at, Note { pitch: held[0].voices[voice], steps: length }, gain);
                at += length;
            }
        }
    }

    fn pad(&mut self, at: f32, note: Note, gain: f32) {
        let seconds = note.steps * self.step + 0.9;
        for side in [-1.0, 1.0] {
            let tone = Tone::pad(note.pitch + side * WIDE, seconds);
            let spot = Spot::new(at * self.step - 0.2, gain).pan(side * 0.7).wet(0.5);
            self.scene.add(&tone, spot);
        }
    }

    /// Holds the reeds of a drone from a step on.
    pub fn drone(&mut self, from: f32, steps: f32, reeds: &[(f32, f32)]) {
        let seconds = steps * self.step + 1.6;
        for (pitch, gain) in reeds {
            // The second reed is softer, so that the two waver without ever cancelling out.
            for (side, share) in [(-1.0, 1.2), (1.0, 0.65)] {
                let tone = Tone::drone(pitch + side * WIDE, seconds);
                let spot = Spot::new(from * self.step - 0.8, gain * share).pan(side * 0.4);
                self.scene.add(&tone, spot);
            }
        }
    }

    /// Strikes a drum.
    pub fn strike(&mut self, step: f32, drum: &Drum, gain: f32) {
        let spot = self.spot(step, gain).pan(if drum.hertz > 200.0 { 0.25 } else { 0.0 });
        self.scene.add(drum, spot.wet(0.3));
    }

    /// Strikes a pattern of drums.
    pub fn beat(&mut self, from: f32, pattern: &[(f32, Drum, f32)], gain: f32) {
        for (step, drum, force) in pattern {
            self.strike(from + step, drum, gain * force);
        }
    }
}
