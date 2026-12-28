/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:29:58.624765
+ Revised: 	2026/12/28 01:05:46.314099
*/

use bromar_sound::{Effect, RATE, effect};

fn number(bytes: &[u8]) -> u32 {
    bytes.iter().rev().fold(0, |sum, byte| (sum << 8) | u32::from(*byte))
}

#[test]
fn a_wav_says_what_is_in_it() {
    let clip = effect(Effect::Choose);
    let wav = clip.wav();
    let data = clip.samples().len() * 2;
    assert_eq!(wav.len(), 44 + data);
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(number(&wav[4..8]) as usize, wav.len() - 8);
    assert_eq!(&wav[8..16], b"WAVEfmt ");
    assert_eq!(number(&wav[16..20]), 16);
    assert_eq!(number(&wav[20..22]), 1, "PCM");
    assert_eq!(number(&wav[22..24]), 2, "stereo");
    assert_eq!(number(&wav[24..28]), RATE);
    assert_eq!(number(&wav[28..32]), RATE * 4);
    assert_eq!(number(&wav[32..34]), 4);
    assert_eq!(number(&wav[34..36]), 16);
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(number(&wav[40..44]) as usize, data);
}

#[test]
fn a_wav_holds_the_samples_in_order() {
    let clip = effect(Effect::Press);
    let wav = clip.wav();
    let back = wav[44..].as_chunks().0.iter().map(|pair| i16::from_le_bytes(*pair));
    assert!(back.eq(clip.samples().iter().copied()));
}
