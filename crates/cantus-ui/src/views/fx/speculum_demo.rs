//! A song to look at for Speculum's shots (never the view's data — the view only measures
//! what it is fed): 32 seconds at 128 BPM in sections — an intro of pad and hats, a verse
//! with the drums and the bass, a breakdown, a fuller chorus — so the spectrum reads as a
//! broadband mix, the spectrogram moves with the hits and the bass notes, the vectorscope is
//! a stereo cloud and the loudness changes over the 30-second history. Deterministic: seeded
//! noise and `cantus_dsp::math`, the same samples on every machine.

use cantus_dsp::math::{exp, sin, tanh};
use std::f32::consts::TAU;

/// The demo's sample rate.
pub const SR: f32 = 48_000.0;
/// How long the shots feed it, in samples (17 bars and a little: it ends in the chorus).
pub const LEN: usize = 32 * 48_000;
/// Samples per beat at 128 BPM.
pub const BEAT: usize = 22_500;
const BAR: usize = 4 * BEAT;
const SIXTEENTH: usize = BEAT / 4;

/// The progression, a bar each: Am, F, C, G — the root (Hz, bass octave) and the chord's
/// three tones (the pad's octave).
const CHORDS: [(f32, [f32; 3]); 4] = [
    (55.0, [220.0, 261.63, 329.63]),
    (43.65, [174.61, 220.0, 261.63]),
    (65.41, [261.63, 329.63, 392.0]),
    (49.0, [196.0, 246.94, 293.66]),
];
/// The bass's eighth notes over the root: octave multipliers (1 root, 2 the octave up).
const BASS_LINE: [f32; 8] = [1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.5, 2.0];
/// Each pad voice's detune (ratio), left and right apart: the width of a chorus.
const DETUNE: [[f32; 5]; 2] = [
    [0.988, 0.994, 1.0, 1.006, 1.012],
    [0.991, 0.997, 1.003, 1.009, 1.015],
];

/// How loud each chord tone is on each side (the voicing spread across the stereo field).
const VOICING: [[f32; 3]; 2] = [[1.0, 0.6, 0.2], [0.2, 0.6, 1.0]];

/// What plays in a bar: (pad, hats, drums, bass) levels, and the pad's brightness 0…1.
fn section(bar: usize) -> ([f32; 4], f32) {
    match bar {
        0..=3 => ([0.9, 0.8, 0.0, 0.55], 0.45), // intro
        4..=7 => ([0.9, 0.9, 0.85, 0.9], 0.6),  // verse
        8..=9 => ([0.9, 0.6, 0.0, 0.9], 0.4),   // breakdown
        _ => ([1.0, 1.0, 1.0, 1.0], 1.0),       // chorus
    }
}

/// A one-pole low-pass's coefficient for `hz`.
fn pole(hz: f32) -> f32 {
    1.0 - exp(-TAU * hz / SR)
}

/// The song, sample by sample.
pub struct Song {
    n: usize,
    seed: u32,
    /// The pad's saw phases: [channel][tone][voice].
    pad: [[[f32; 5]; 3]; 2],
    pad_lp: [f32; 2],
    bass: f32,
    bass_lp: [f32; 2],
    hat_hp: [f32; 2],
    hat_lp: [f32; 2],
    snare_hp: f32,
    snare_lp: f32,
    /// The air's low-pass a side: the top octave falls away as a mix's does.
    air_lp: [f32; 2],
    out_lp: [[f32; 2]; 2],
    /// Pink noise (Kellet's three poles) per channel.
    pink: [[f32; 3]; 2],
    /// Two damped combs per channel, of different lengths: the room, wider than the mix.
    combs: [[(Vec<f32>, usize, f32); 2]; 2],
}

impl Default for Song {
    fn default() -> Self {
        let comb = |len: usize| (vec![0.0; len], 0usize, 0.0f32);
        Song {
            n: 0,
            seed: 0x2545_F491,
            pad: [[[0.0; 5]; 3]; 2],
            pad_lp: [0.0; 2],
            bass: 0.0,
            bass_lp: [0.0; 2],
            hat_hp: [0.0; 2],
            hat_lp: [0.0; 2],
            snare_hp: 0.0,
            snare_lp: 0.0,
            air_lp: [0.0; 2],
            out_lp: [[0.0; 2]; 2],
            pink: [[0.0; 3]; 2],
            combs: [[comb(1557), comb(1617)], [comb(1491), comb(1422)]],
        }
    }
}

impl Song {
    /// White noise, −1…1 (xorshift).
    fn white(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn pink(&mut self, ch: usize) -> f32 {
        let w = self.white();
        let p = &mut self.pink[ch];
        p[0] = 0.997_65 * p[0] + w * 0.099_046;
        p[1] = 0.963 * p[1] + w * 0.296_516_4;
        p[2] = 0.57 * p[2] + w * 1.052_691_3;
        (p[0] + p[1] + p[2] + w * 0.1848) * 0.11
    }

    /// The next frame, left and right.
    pub fn frame(&mut self) -> (f32, f32) {
        let n = self.n;
        self.n += 1;
        let bar = n / BAR;
        let (lv, bright) = section(bar);
        let (root, tones) = CHORDS[bar % 4];
        let tb = (n % BEAT) as f32 / SR;
        let beat = (n / BEAT) % 4;
        let t16 = (n % SIXTEENTH) as f32 / SR;
        let six = (n / SIXTEENTH) % 16;

        // Kick on every beat, snare on two and four.
        let kick = exp(-tb / 0.09) * sin(TAU * (48.0 + 110.0 * exp(-tb / 0.025)) * tb);
        let w = self.white();
        self.snare_hp += 0.25 * (w - self.snare_hp);
        // The crack: the noise above the low end and under 4 kHz (a drum, not a hiss).
        self.snare_lp += pole(4_000.0) * ((w - self.snare_hp) - self.snare_lp);
        let crack = self.snare_lp;
        let snare = if beat % 2 == 1 {
            exp(-tb / 0.11) * (0.55 * crack + 0.25 * sin(TAU * 185.0 * tb))
        } else {
            0.0
        };
        // Hats on the sixteenths, the off-beat eighths accented, an open one before the bar.
        let open = six == 14;
        let accent = if six % 4 == 2 { 1.0 } else { 0.45 };
        let hat_env = accent * exp(-t16 / if open { 0.09 } else { 0.022 });
        let mut hats = [0.0; 2];
        for (c, h) in hats.iter_mut().enumerate() {
            let w = self.white();
            self.hat_hp[c] += pole(7_000.0) * (w - self.hat_hp[c]);
            self.hat_lp[c] += pole(12_000.0) * ((w - self.hat_hp[c]) - self.hat_lp[c]);
            *h = self.hat_lp[c] * hat_env;
        }

        // The bass's eighth notes: a saw, its envelope and two low-pass poles.
        let eighth = (n % BAR) / (BEAT / 2);
        let f = root * BASS_LINE[eighth];
        self.bass = (self.bass + f / SR).fract();
        let t8 = (n % (BEAT / 2)) as f32 / SR;
        let saw = 2.0 * self.bass - 1.0;
        let cut = pole(180.0 + 900.0 * exp(-t8 / 0.06));
        self.bass_lp[0] += cut * (saw - self.bass_lp[0]);
        self.bass_lp[1] += cut * (self.bass_lp[0] - self.bass_lp[1]);
        let bass = self.bass_lp[1] * (0.6 + 0.4 * exp(-t8 / 0.2));

        // The pad: three detuned saws a tone, each side its own, through a low-pass that
        // opens with the section.
        let mut pad = [0.0; 2];
        let lp = pole(1_200.0 + 4_800.0 * bright);
        for (c, out) in pad.iter_mut().enumerate() {
            let mut sum = 0.0;
            for (t, tone) in tones.iter().enumerate() {
                for (v, d) in DETUNE[c].iter().enumerate() {
                    let ph = &mut self.pad[c][t][v];
                    *ph = (*ph + tone * d / SR).fract();
                    sum += VOICING[c][t] * (2.0 * *ph - 1.0);
                }
            }
            self.pad_lp[c] += lp * (sum - self.pad_lp[c]);
            *out = self.pad_lp[c] / 9.0;
        }

        let air = [self.pink(0), self.pink(1)];
        for (c, a) in air.into_iter().enumerate() {
            self.air_lp[c] += pole(8_000.0) * (a - self.air_lp[c]);
        }
        let air = self.air_lp;
        let mut out = [0.0f32; 2];
        for c in 0..2 {
            let dry = lv[2] * (0.6 * kick + 0.5 * snare)
                + lv[3] * 0.38 * bass
                + lv[0] * 0.45 * pad[c]
                + lv[1] * 0.07 * hats[c] * if c == 0 { 0.6 } else { 1.0 }
                // A ride's wash and the room's air: broadband, its own each side, swelling
                // on the eighths (what fills a mix's spectrum between the notes).
                + (0.25 + 0.35 * bright) * 1.1 * air[c] * (0.7 + 0.3 * exp(-t8 / 0.15));
            // The room: the snare and the pad into two damped combs a side.
            let send = lv[2] * 0.25 * snare + lv[0] * 0.35 * pad[c];
            let mut wet = 0.0;
            for (buf, at, damp) in self.combs[c].iter_mut() {
                let y = buf[*at];
                *damp += 0.35 * (y - *damp);
                buf[*at] = send + 0.8 * *damp;
                *at = (*at + 1) % buf.len();
                wet += y;
            }
            // The master: a soft clip, then two poles at 11 kHz (the top octave falls away).
            let y = tanh(0.7 * (dry + 0.6 * wet));
            let o = &mut self.out_lp[c];
            o[0] += pole(11_000.0) * (y - o[0]);
            o[1] += pole(11_000.0) * (o[0] - o[1]);
            out[c] = o[1];
        }
        (out[0], out[1])
    }
}
