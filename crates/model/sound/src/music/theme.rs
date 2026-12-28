/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:57.304294
+ Revised: 	2026/12/28 01:05:45.498732
*/

//! The theme of Bromar, in D: its two halves, their chords and the lines that go with them.
//!
//! In peace it is mixolydian, bright but without the leading note. [`darkened`] turns it dorian
//! for war. Lengths are in steps, six to a bar.

/// One sung note. A pitch of 0 is a rest.
#[derive(Clone, Copy)]
pub struct Note {
    pub pitch: f32,
    pub steps: f32,
}

/// A bass and three voices above it, written out so that each voice moves as little as it can.
#[derive(Clone, Copy, PartialEq)]
pub struct Chord {
    pub bass: f32,
    pub voices: [f32; 3],
}

pub const fn note(pitch: f32, steps: f32) -> Note {
    Note { pitch, steps }
}

const fn chord(bass: f32, voices: [f32; 3]) -> Chord {
    Chord { bass, voices }
}

const D: Chord = chord(38.0, [57.0, 62.0, 66.0]);
const C: Chord = chord(36.0, [55.0, 64.0, 67.0]);
const G: Chord = chord(43.0, [59.0, 62.0, 67.0]);
const AM: Chord = chord(45.0, [57.0, 60.0, 64.0]);
const BM: Chord = chord(47.0, [59.0, 62.0, 66.0]);
const EM: Chord = chord(40.0, [55.0, 59.0, 64.0]);
const C_LOW: Chord = chord(36.0, [55.0, 60.0, 64.0]);
const G_LOW: Chord = chord(43.0, [55.0, 59.0, 62.0]);
const A_OPEN: Chord = chord(45.0, [57.0, 62.0, 64.0]);
const DM: Chord = chord(38.0, [57.0, 62.0, 65.0]);
const GM: Chord = chord(43.0, [58.0, 62.0, 67.0]);
const GM_LOW: Chord = chord(43.0, [55.0, 58.0, 62.0]);
const GM_TURNED: Chord = chord(46.0, [55.0, 62.0, 67.0]);

/// Steps that each chord of the lists below lasts: half a bar.
pub const HALF: f32 = 3.0;

/// The chords of an opening, half a bar each.
pub const OPENING: [Chord; 8] = [D, D, C, C, G, G, D, D];
/// The chords under the first half of the theme.
pub const FIRST_CHORDS: [Chord; 16] = [D, D, C, C, G, G, D, D, D, D, C, C, G, AM, D, D];
/// The chords under the second half.
pub const SECOND_CHORDS: [Chord; 16] =
    [BM, BM, G, G, AM, AM, EM, EM, C_LOW, C_LOW, G_LOW, G_LOW, AM, AM, A_OPEN, A_OPEN];
/// The same two in war.
pub const FIRST_DARK: [Chord; 16] = [DM, DM, C, C, G, G, DM, DM, DM, DM, C, C, G, AM, DM, DM];
pub const SECOND_DARK: [Chord; 16] = [
    DM, DM, GM, GM, AM, AM, GM_TURNED, GM_TURNED, C_LOW, C_LOW, GM_LOW, GM_LOW, AM, AM, A_OPEN,
    A_OPEN,
];

/// The first half of the theme: it leaps a fifth, answers, and comes home.
pub const FIRST: [Note; 26] = [
    note(62.0, 2.0),
    note(64.0, 1.0),
    note(69.0, 3.0),
    note(67.0, 2.0),
    note(64.0, 1.0),
    note(72.0, 2.0),
    note(71.0, 1.0),
    note(71.0, 3.0),
    note(69.0, 1.0),
    note(67.0, 1.0),
    note(71.0, 1.0),
    note(69.0, 4.0),
    note(66.0, 1.0),
    note(64.0, 1.0),
    note(62.0, 2.0),
    note(64.0, 1.0),
    note(69.0, 2.0),
    note(74.0, 1.0),
    note(76.0, 3.0),
    note(74.0, 2.0),
    note(72.0, 1.0),
    note(71.0, 2.0),
    note(67.0, 1.0),
    note(69.0, 2.0),
    note(64.0, 1.0),
    note(62.0, 6.0),
];

/// The second half: from the top, down in waves, to an open end.
pub const SECOND: [Note; 25] = [
    note(78.0, 2.0),
    note(76.0, 1.0),
    note(74.0, 3.0),
    note(71.0, 2.0),
    note(74.0, 1.0),
    note(79.0, 3.0),
    note(76.0, 2.0),
    note(72.0, 1.0),
    note(69.0, 2.0),
    note(71.0, 1.0),
    note(71.0, 3.0),
    note(67.0, 2.0),
    note(69.0, 1.0),
    note(72.0, 2.0),
    note(76.0, 1.0),
    note(79.0, 2.0),
    note(76.0, 1.0),
    note(74.0, 4.0),
    note(71.0, 1.0),
    note(72.0, 1.0),
    note(76.0, 2.0),
    note(74.0, 1.0),
    note(72.0, 2.0),
    note(71.0, 1.0),
    note(69.0, 6.0),
];

/// A second voice under the first half.
pub const UNDER_FIRST: [Note; 16] = [
    note(62.0, 3.0),
    note(66.0, 3.0),
    note(64.0, 3.0),
    note(67.0, 3.0),
    note(67.0, 3.0),
    note(62.0, 3.0),
    note(66.0, 4.0),
    note(62.0, 2.0),
    note(62.0, 3.0),
    note(66.0, 3.0),
    note(72.0, 3.0),
    note(67.0, 3.0),
    note(62.0, 3.0),
    note(60.0, 3.0),
    note(57.0, 3.0),
    note(57.0, 3.0),
];
/// A second voice under the second half, in long notes.
pub const UNDER_SECOND: [Note; 12] = [
    note(62.0, 6.0),
    note(62.0, 3.0),
    note(59.0, 3.0),
    note(60.0, 6.0),
    note(59.0, 6.0),
    note(60.0, 3.0),
    note(64.0, 3.0),
    note(62.0, 6.0),
    note(60.0, 3.0),
    note(64.0, 3.0),
    note(62.0, 3.0),
    note(64.0, 3.0),
];

/// The same line in dorian: every F sharp becomes F.
pub fn darkened(line: &[Note]) -> Vec<Note> {
    lowered(line, 6.0)
}

/// The same line with one note of the scale, counted from C, a semitone lower.
pub fn lowered(line: &[Note], tone: f32) -> Vec<Note> {
    let lower = |each: &Note| {
        let down = if each.pitch % 12.0 == tone { 1.0 } else { 0.0 };
        Note { pitch: each.pitch - down, ..*each }
    };
    line.iter().map(lower).collect()
}
