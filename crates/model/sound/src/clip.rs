/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:55.785355
+ Revised: 	2026/12/28 01:05:45.138419
*/

//! A finished piece of sound, ready to be played or written as a WAV.

use crate::RATE;

const CHANNELS: u16 = 2;
const BYTES: u16 = 2;
const HEADER: usize = 44;

/// A finished sound: stereo, 16 bits, [`RATE`] frames a second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    samples: Vec<i16>,
}

impl Clip {
    pub(crate) fn new(samples: Vec<i16>) -> Self {
        Self { samples }
    }

    /// Every sample, left and right in turn.
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        &self.samples
    }

    /// How long it lasts.
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / f32::from(CHANNELS) / RATE as f32
    }

    /// The same sound as the bytes of a 16-bit PCM WAV file.
    #[must_use]
    pub fn wav(&self) -> Vec<u8> {
        let data = self.samples.len() * usize::from(BYTES);
        let frame = CHANNELS * BYTES;
        let mut bytes = Vec::with_capacity(HEADER + data);
        bytes.extend(b"RIFF");
        bytes.extend(((HEADER - 8 + data) as u32).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(CHANNELS.to_le_bytes());
        bytes.extend(RATE.to_le_bytes());
        bytes.extend((RATE * u32::from(frame)).to_le_bytes());
        bytes.extend(frame.to_le_bytes());
        bytes.extend((BYTES * 8).to_le_bytes());
        bytes.extend(b"data");
        bytes.extend((data as u32).to_le_bytes());
        bytes.extend(self.samples.iter().flat_map(|sample| sample.to_le_bytes()));
        bytes
    }
}
