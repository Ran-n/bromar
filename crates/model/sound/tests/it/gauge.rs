/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.353302
+ Revised: 	2026/12/28 01:05:46.131350
*/

//! What can be measured of a clip.

use bromar_sound::Clip;

/// The samples of one side, 0 for left and 1 for right, between -1 and 1.
pub fn side(clip: &Clip, side: usize) -> Vec<f32> {
    let samples = clip.samples().iter().skip(side).step_by(2);
    samples.map(|sample| f32::from(*sample) / 32_768.0).collect()
}

pub fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

/// The level that a sound has as a whole.
pub fn rms(sound: &[f32]) -> f32 {
    (sound.iter().map(|sample| sample * sample).sum::<f32>() / sound.len() as f32).sqrt()
}

/// How far its middle lies from silence.
pub fn offset(sound: &[f32]) -> f32 {
    let sum: f64 = sound.iter().map(|sample| f64::from(*sample)).sum();
    (sum / sound.len() as f64).abs() as f32
}

/// The largest jump between two samples in a row.
pub fn jump(sound: &[f32]) -> f32 {
    sound.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max)
}
