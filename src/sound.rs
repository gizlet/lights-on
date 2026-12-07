//! Sound effects synthesized at start-up: nothing to load and nothing to
//! license. The audio device is opened once and kept open, so no sound waits
//! on ALSA during play (kb raylib-perf 07).

use raylib_sys as ffi;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Moving through a menu or a line.
    Click,
    /// A newcomer wired, a breaker fitted.
    Clunk,
    /// Not allowed, or a night lost.
    Deny,
    /// A quiet half hour.
    Tick,
    /// A breaker trips.
    Snap,
    /// A wire overheats.
    Sizzle,
    /// A night won.
    Chime,
}

const ALL: [Sfx; 7] = [Sfx::Click, Sfx::Clunk, Sfx::Deny, Sfx::Tick, Sfx::Snap, Sfx::Sizzle, Sfx::Chime];
const RATE: u32 = 22_050;

pub struct Sounds {
    sounds: Vec<ffi::Sound>,
}

impl Sounds {
    /// Needs the audio device open.
    pub fn new() -> Sounds {
        Sounds { sounds: ALL.iter().map(|&s| load(&samples(s))).collect() }
    }

    pub fn play(&self, s: Sfx) {
        if let Some(&sound) = self.sounds.get(s as usize) {
            unsafe { ffi::PlaySound(sound) };
        }
    }
}

impl Drop for Sounds {
    fn drop(&mut self) {
        for s in self.sounds.drain(..) {
            unsafe { ffi::UnloadSound(s) };
        }
    }
}

fn load(pcm: &[i16]) -> ffi::Sound {
    let mut data = pcm.to_vec();
    let wave = ffi::Wave {
        frameCount: data.len() as u32,
        sampleRate: RATE,
        sampleSize: 16,
        channels: 1,
        data: data.as_mut_ptr().cast(),
    };
    // raylib copies the samples into the sound's own buffer.
    unsafe { ffi::LoadSoundFromWave(wave) }
}

/// A small deterministic noise source (xorshift), -1..1.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

fn square(f: f32, t: f32) -> f32 {
    if (f * t).fract() < 0.5 {
        1.0
    } else {
        -1.0
    }
}

pub(crate) fn samples(s: Sfx) -> Vec<i16> {
    let mut noise = Noise(0x1234_5678 ^ s as u32);
    let duration = match s {
        Sfx::Click => 0.04,
        Sfx::Clunk => 0.16,
        Sfx::Deny => 0.26,
        Sfx::Tick => 0.06,
        Sfx::Snap => 0.4,
        Sfx::Sizzle => 0.7,
        Sfx::Chime => 0.95,
    };
    let n = (duration * RATE as f32) as usize;
    let mut low = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let x = match s {
                Sfx::Click => (TAU * 1800.0 * t).sin() * (-t * 160.0).exp() * 0.5,
                Sfx::Clunk => {
                    let f = (110.0 - 300.0 * t).max(55.0);
                    let thump = (TAU * f * t).sin() * (-t * 26.0).exp();
                    let click = noise.next() * (-t * 140.0).exp();
                    thump * 0.75 + click * 0.45
                }
                Sfx::Deny => {
                    let (f, local) = if t < 0.11 { (330.0, t) } else { (247.0, t - 0.12) };
                    if (0.11..0.12).contains(&t) {
                        0.0
                    } else {
                        square(f, t) * 0.22 * (-local * 14.0).exp()
                    }
                }
                Sfx::Tick => ((TAU * 1250.0 * t).sin() * 0.55 + noise.next() * 0.2) * (-t * 90.0).exp(),
                Sfx::Snap => {
                    let crack = noise.next() * (-t * 20.0).exp();
                    let spark = if noise.next() > 0.9 { noise.next() * (-t * 6.0).exp() } else { 0.0 };
                    let boom = (TAU * 70.0 * t).sin() * (-t * 9.0).exp();
                    crack * 0.7 + spark * 0.5 + boom * 0.55
                }
                Sfx::Sizzle => {
                    let raw = noise.next();
                    low += (raw - low) * 0.3;
                    let hiss = raw - low;
                    let pop = if noise.next() > 0.985 { noise.next() } else { 0.0 };
                    let wobble = 0.6 + 0.4 * (TAU * 23.0 * t).sin();
                    let envelope = (t / 0.05).min(1.0) * (1.0 - t / duration).max(0.0);
                    (hiss * wobble * 0.45 + pop * 0.4) * envelope
                }
                Sfx::Chime => {
                    [523.25f32, 659.25, 783.99, 1046.5]
                        .iter()
                        .enumerate()
                        .map(|(k, &f)| {
                            let start = k as f32 * 0.09;
                            if t < start {
                                0.0
                            } else {
                                let u = t - start;
                                ((TAU * f * u).sin() + 0.3 * (TAU * 2.0 * f * u).sin()) * (-u * 4.5).exp()
                            }
                        })
                        .sum::<f32>()
                        * 0.2
                }
            };
            (x.clamp(-1.0, 1.0) * 32767.0 * 0.8) as i16
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_short_audible_and_ends_quietly() {
        for s in ALL {
            let pcm = samples(s);
            assert!(!pcm.is_empty() && pcm.len() <= RATE as usize, "{s:?}");
            let peak = pcm.iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!(peak > 2_000, "{s:?} is audible: {peak}");
            let tail = pcm[pcm.len() - 50..].iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!(tail < peak / 3, "{s:?} fades out");
        }
    }
}
