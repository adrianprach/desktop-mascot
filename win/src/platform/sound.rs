//! The little bell for timers. It is worked out here, so there is no sound file to ship.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const RATE: u32 = 44_100;
const SECONDS: f32 = 0.35;

/// Plays on by itself: this does not wait for the end.
pub fn play_chime() {
    // It has to stay in memory while it plays, so it is kept for good.
    static CHIME: OnceLock<Vec<u8>> = OnceLock::new();
    let wav = CHIME.get_or_init(chime);
    // SAFETY: with SND_MEMORY the "name" is the address of a whole WAV file, and this one is never freed or changed.
    let _ = unsafe {
        PlaySoundW(
            PCWSTR(wav.as_ptr().cast()),
            HMODULE::default(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        )
    };
}

/// A struck glass: a few clear tones, the higher ones fading sooner. 16 bits, one channel.
fn chime() -> Vec<u8> {
    // Frequency, loudness and how fast it fades.
    const TONES: [(f32, f32, f32); 4] = [
        (1046.5, 0.50, 9.0),
        (1568.0, 0.28, 11.0),
        (2093.0, 0.16, 15.0),
        (3951.1, 0.06, 26.0),
    ];
    let count = (RATE as f32 * SECONDS) as u32;
    let bytes = count * 2;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // plain samples
    wav.extend(1u16.to_le_bytes()); // one channel
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes()); // bytes a second
    wav.extend(2u16.to_le_bytes()); // bytes a sample
    wav.extend(16u16.to_le_bytes()); // bits a sample
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        // Eased in and out, so it clicks neither at the start nor at the end.
        let ease = (t / 0.004).min(1.0) * ((SECONDS - t) / 0.12).clamp(0.0, 1.0);
        let wave: f32 = TONES
            .iter()
            .map(|&(f, loud, fade)| loud * (-fade * t).exp() * (TAU * f * t).sin())
            .sum();
        let sample = (wave * ease * 0.35 * f32::from(i16::MAX)) as i16;
        wav.extend(sample.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chime_is_a_whole_wav_file() {
        let w = chime();
        let long = |at: usize| u32::from_le_bytes(w[at..at + 4].try_into().unwrap());
        let short = |at: usize| u16::from_le_bytes(w[at..at + 2].try_into().unwrap());
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(&w[36..40], b"data");
        assert_eq!(long(4) as usize, w.len() - 8);
        assert_eq!(long(40) as usize, w.len() - 44);
        assert_eq!((long(16), short(20), short(22)), (16, 1, 1));
        assert_eq!((long(24), long(28)), (44_100, 88_200));
        assert_eq!((short(32), short(34)), (2, 16));
        let seconds = f64::from(long(40)) / f64::from(long(28));
        assert!((0.34..0.36).contains(&seconds));
    }

    #[test]
    fn the_chime_is_gentle_and_fades_out() {
        let w = chime();
        let samples: Vec<i32> = w[44..]
            .chunks_exact(2)
            .map(|b| i32::from(i16::from_le_bytes([b[0], b[1]])))
            .collect();
        let peak = |s: &[i32]| s.iter().map(|v| v.abs()).max().unwrap_or(0);
        assert!((2_000..14_000).contains(&peak(&samples)));
        assert_eq!(samples[0], 0);
        assert!(peak(&samples[samples.len() - 50..]) < 20);
    }
}
