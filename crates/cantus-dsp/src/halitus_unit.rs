//! The saxophone as an instrument: one reed, so one sounding note — a new note tongues the
//! one before shut (its bore and radiation ring out on a voice of their own), or, started while
//! the last is held, is slurred on the same voice (round 25, `Settings::legato`) — the dynamic
//! from the velocity or a controller, the pitch bend, the fine tune and the track's tuning on
//! the modes, and the 48 kHz voice resampled to the session's rate.

use super::bore::{layout, tables, Tables};
use super::resample::Resampler;
use super::voice::{Start, Voice, OUT_TICK};
use super::{dyn_of_velocity, DynSource, Instrument, Settings, SR};
use crate::aula_conv::{Convolver, State};

/// Voices: the note that sounds and the tails still ringing.
pub const VOICES: usize = 4;

/// What the editor reads each block: the frame's slots (0 voices, 1 polyphony, 2 stolen),
/// then the instrument's own from 8 ([`tel`]).
pub mod tel {
    /// 0 alto, 1 tenor.
    pub const INSTRUMENT: usize = 8;
    /// The sounding key (0: none).
    pub const KEY: usize = 9;
    /// The last note's dynamic, 0 (pp) … 4 (ff).
    pub const DYNAMIC: usize = 10;
    /// 1 when the last note was folded into the instrument's range by octaves.
    pub const FOLDED: usize = 11;
    /// 1 whenever the unit is there (a feed from an engine, not a blank).
    pub const ALIVE: usize = 12;
    /// How many times the register guard eased the breath on the sounding note.
    pub const GUARD: usize = 13;
    /// The slots it needs.
    pub const LEN: usize = 14;
}

#[derive(Clone, Debug)]
pub struct Halitus {
    t: &'static Tables,
    s: Settings,
    voices: Vec<Voice>,
    order: u64,
    /// The pitch bend, −1 … 1 of its range.
    bend: f64,
    /// The dynamic's controller, 0 … 1 (CC2 or CC11 as `dyn_src` says).
    cc_dyn: f64,
    tuning: [f32; 128],
    resampler: Option<Resampler>,
    scratch: [f32; OUT_TICK],
    folded: bool,
    last_dyn: f64,
    /// The tuner's override for the next notes (`tools/.../tune_halitus.py`); never set by
    /// the engine.
    pub tune_override: Option<[f64; 5]>,
    /// The register guard off for the next notes (the same tools' comparison); never set by
    /// the engine.
    pub guard_off: bool,
    /// Another shape for the guard on the next notes (the same tools' trials).
    pub guard_shape: Option<super::guard::Shape>,
    /// v24's sag and v23's lip leak off for the next notes (the tuner's breath search, as the
    /// reference's own search is made without them); never set by the engine.
    pub sag_off: bool,
    pub leak_off: bool,
    /// Another tongue push for the next notes (the tools' trials); never set by the engine.
    pub push_override: Option<f64>,
    /// A trial's vibrato colour tilt for the next notes (`data::VIB.2`'s; the tools'); never set
    /// by the engine.
    pub vib_tilt_override: Option<f64>,
    /// A trial's swing of the level with the vibrato (dB per 10 cents, degrees) for the next
    /// notes (the tools'); never set by the engine.
    pub vib_am_override: Option<(f64, f64)>,
    /// Another slur, (length ms, loss, breath dip) (the tools' trials, round 25); never set by
    /// the engine.
    pub slur_override: Option<(f64, f64, f64)>,
    /// The register key's mode map off on the next slurs (round 25 part 5, the tools'
    /// comparison); never set by the engine.
    pub register_map_off: bool,
    /// Another slur guard, (headroom dB, length in output samples; 0: none) (the tools'
    /// trials); never set by the engine.
    pub lim_trial: Option<(f64, i64)>,
    /// Another handover, (split, ring, ring fade) in output samples (the tools' trials); never
    /// set by the engine.
    pub hand_trial: Option<(i64, i64, i64)>,
    /// Round 25: the slur's second convolver, one for the unit, lent to the voice that slurs
    /// ([`Voice::lend`] gives it back); made with the unit, so a slur allocates nothing.
    spare: Option<Convolver>,
}

impl Halitus {
    /// A silent saxophone at `sample_rate`. Builds (once per process) or shares the tables:
    /// off the audio thread.
    pub fn new(sample_rate: f32) -> Halitus {
        Halitus::with_tables(sample_rate, tables())
    }

    /// The same over given tables (the tests').
    pub fn with_tables(sample_rate: f32, t: &'static Tables) -> Halitus {
        let rate = sample_rate as f64;
        Halitus {
            t,
            s: Settings::default(),
            voices: (0..VOICES).map(|_| Voice::new(t)).collect(),
            order: 0,
            bend: 0.0,
            cc_dyn: 0.5,
            tuning: [0.0; 128],
            resampler: if (rate - SR).abs() > 1e-6 {
                Some(Resampler::new(rate))
            } else {
                None
            },
            scratch: [0.0; OUT_TICK],
            folded: false,
            last_dyn: 2.0,
            tune_override: None,
            guard_off: false,
            guard_shape: None,
            sag_off: false,
            leak_off: false,
            push_override: None,
            vib_tilt_override: None,
            vib_am_override: None,
            slur_override: None,
            register_map_off: false,
            lim_trial: None,
            hand_trial: None,
            spare: Some(Convolver::new(
                Box::new(State::new(layout())),
                t.inst(Instrument::Alto).notes[0].kernels[2].clone(),
            )),
        }
    }

    pub fn tables(&self) -> &'static Tables {
        self.t
    }

    pub fn settings(&self) -> &Settings {
        &self.s
    }

    /// New settings.
    pub fn set(&mut self, s: &Settings) {
        self.s = *s;
        self.retune();
    }

    pub fn set_tuning(&mut self, offsets: &[f32; 128]) {
        self.tuning = *offsets;
        self.retune();
    }

    /// The pitch bend in semitones at the standard ±2 (the processor's scale).
    pub fn pitch_bend(&mut self, semitones: f32) {
        self.bend = (semitones as f64 / 2.0).clamp(-1.0, 1.0);
        self.retune();
    }

    /// A controller, 0 … 1: `cc` 2 (breath) or 11 (expression) move the dynamic when
    /// `dyn_src` names them.
    pub fn controller(&mut self, cc: u8, value: f32) {
        let mine = matches!(
            (self.s.dyn_src, cc),
            (DynSource::Breath, 2) | (DynSource::Expression, 11)
        );
        if !mine {
            return;
        }
        self.cc_dyn = value.clamp(0.0, 1.0) as f64;
        let d = 4.0 * self.cc_dyn;
        self.last_dyn = d;
        let t = self.t;
        for v in &mut self.voices {
            if v.active && !v.player.released() {
                v.move_dynamic(t, d);
            }
        }
    }

    fn key_cents(&self, key: u8) -> f64 {
        let off = self.tuning[key as usize];
        let off = if off.is_finite() { off as f64 } else { 0.0 };
        100.0 * off + self.s.fine_ct + 100.0 * self.bend * self.s.bend_st
    }

    fn retune(&mut self) {
        for i in 0..self.voices.len() {
            if self.voices[i].active {
                let k = self.voices[i].key;
                self.voices[i].ext_cents = self.key_cents(k) + self.voices[i].expr_cents;
            }
        }
    }

    /// A note's own fine pitch (its tuning expression), semitones.
    pub fn note_tuning(&mut self, id: u64, semitones: f32) {
        for i in 0..self.voices.len() {
            if self.voices[i].active && self.voices[i].id == id {
                self.voices[i].expr_cents = 100.0 * semitones as f64;
                let k = self.voices[i].key;
                self.voices[i].ext_cents = self.key_cents(k) + self.voices[i].expr_cents;
            }
        }
    }

    pub fn note_on(&mut self, key: u8, velocity: f32, id: u64) {
        if !self.tuning[key as usize].is_finite() {
            return; // a key the keyboard map leaves unmapped plays nothing
        }
        let wanted = key as i32 + self.s.transpose_st;
        let midi = self.s.instrument.fold(wanted);
        self.folded = midi as i32 != wanted;
        let dynamic = match self.s.dyn_src {
            DynSource::Velocity => dyn_of_velocity(velocity),
            _ => 4.0 * self.cc_dyn,
        };
        self.last_dyn = dynamic;
        let seed = note_seed(self.s.seed, key, id);
        let start = Start {
            inst: self.s.instrument,
            midi,
            dynamic,
            aire_db: self.s.aire_db,
            vib_cents: self.s.vib_cents,
            vib_rate: self.s.vib_rate,
            seed,
            tune: self.tune_override,
        };
        // round 25: a note while the last is held is slurred, on the voice that sounds
        if self.s.legato {
            if let Some(i) = self
                .voices
                .iter()
                .position(|v| v.holding() && v.instrument() == self.s.instrument)
            {
                let cents = self.key_cents(key);
                let t = self.t;
                if self.spare.is_none() {
                    self.spare = self.voices.iter_mut().find_map(|v| v.lend());
                }
                let v = &mut self.voices[i];
                v.register_map = !self.register_map_off;
                v.lim_trial = self.lim_trial;
                v.hand = self.hand_trial.unwrap_or((
                    super::voice::SPLIT,
                    super::voice::RING,
                    super::voice::RING_FADE,
                ));
                v.slur(t, &start, key, id, self.slur_override, &mut self.spare);
                v.ext_cents = cents;
                return;
            }
        }
        // one reed: the note that sounds is tongued shut, held or in its release (round 30:
        // a release still sounding went on under the new note, and the two summed to 5-6 dB
        // over either; the tongue on the reed stops both). Its bore and radiation ring out.
        for v in &mut self.voices {
            if v.active {
                v.cut();
            }
        }
        let slot = match self.voices.iter().position(|v| !v.active) {
            Some(i) => i,
            None => {
                let (i, _) = self
                    .voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.order)
                    .expect("voices");
                self.voices[i].kill();
                i
            }
        };
        self.order += 1;
        let cents = self.key_cents(key);
        let t = self.t;
        let v = &mut self.voices[slot];
        v.leak_off = self.leak_off;
        v.player.sag = !self.sag_off;
        v.start(t, &start, key, id, self.order);
        if let Some(p) = self.push_override {
            v.player.set_push(p);
        }
        if let Some(x) = self.vib_am_override {
            v.player.set_vib_am(x);
        }
        if let Some(x) = self.vib_tilt_override {
            if v.player.vib_cents != 0.0 {
                v.vib_tilt = x;
            }
        }
        v.guard.off = self.guard_off;
        if let Some(sh) = self.guard_shape {
            v.guard.shape = sh;
        }
        v.ext_cents = cents;
    }

    pub fn note_off(&mut self, _key: u8, id: u64) {
        for v in &mut self.voices {
            if v.active && v.id == id {
                v.release();
            }
        }
    }

    /// Stop a note at once (its tail too).
    pub fn choke(&mut self, _key: u8, id: u64) {
        for v in &mut self.voices {
            if v.active && v.id == id {
                v.kill();
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        for v in &mut self.voices {
            if v.active {
                v.release();
            }
        }
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.kill();
        }
        if let Some(r) = &mut self.resampler {
            r.reset();
        }
        self.bend = 0.0;
        self.order = 0;
    }

    pub fn at_rest(&self) -> bool {
        self.voices.iter().all(|v| !v.active)
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// `frames` of silence skipped while at rest.
    pub fn skip(&mut self, frames: usize) {
        if let Some(r) = &mut self.resampler {
            for _ in 0..frames {
                while r.written() < r.need() {
                    r.push(&[0.0; OUT_TICK]);
                }
                r.pull();
            }
        }
    }

    fn render48(&mut self, out: &mut [f32]) -> bool {
        let t = self.t;
        let mut wrote = false;
        for v in &mut self.voices {
            wrote |= v.render(t, out);
        }
        // round 30: the whole instrument's output (`OUTPUT_DB`), then the user's gain
        let db = self.s.gain_db + super::data::OUTPUT_DB;
        let g = if db != 0.0 {
            crate::math::powf(10.0, db / 20.0) as f32
        } else {
            1.0
        };
        if g != 1.0 {
            for x in out.iter_mut() {
                *x *= g;
            }
        }
        wrote
    }

    /// Render (replacing) a mono saxophone into both channels.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        let n = left.len().min(right.len());
        left[..n].fill(0.0);
        let wrote = if self.resampler.is_none() {
            if self.at_rest() {
                false
            } else {
                self.render48(&mut left[..n])
            }
        } else {
            let mut wrote = false;
            for o in left[..n].iter_mut() {
                loop {
                    let r = self.resampler.as_ref().expect("resampler");
                    if r.written() >= r.need() {
                        break;
                    }
                    let mut buf = [0.0f32; OUT_TICK];
                    if !self.at_rest() {
                        wrote |= self.render48(&mut buf);
                    }
                    self.scratch = buf;
                    let s = self.scratch;
                    self.resampler.as_mut().expect("resampler").push(&s);
                }
                *o = self.resampler.as_mut().expect("resampler").pull();
            }
            wrote || left[..n].iter().any(|&x| x != 0.0)
        };
        right[..n].copy_from_slice(&left[..n]);
        wrote
    }

    /// Fill the editor's read-out (`t` at least [`tel::LEN`] long; shorter is left alone).
    pub fn telemetry(&self, t: &mut [f32]) {
        if t.len() < tel::LEN {
            return;
        }
        let cur = self
            .voices
            .iter()
            .filter(|v| v.active && !v.player.released())
            .max_by_key(|v| v.order);
        t[0] = self.active_voices() as f32;
        t[1] = 1.0;
        t[2] = 0.0;
        t[tel::INSTRUMENT] = self.s.instrument.index() as f32;
        t[tel::KEY] = cur.map_or(0.0, |v| v.midi as f32);
        t[tel::DYNAMIC] = self.last_dyn as f32;
        t[tel::FOLDED] = if self.folded { 1.0 } else { 0.0 };
        t[tel::ALIVE] = 1.0;
        t[tel::GUARD] = cur.map_or(0.0, |v| v.guard.acted as f32);
    }
}

/// A note's seed: the instance's seed, its key and its id (never the clock).
pub fn note_seed(seed: u32, key: u8, id: u64) -> u64 {
    let mut z = (seed as u64) << 40 ^ (key as u64) << 32 ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z ^= z >> 31;
    z = z.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^ (z >> 29)
}
