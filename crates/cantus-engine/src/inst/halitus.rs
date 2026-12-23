//! Halitus's unit (round 51, ADR 0193): the saxophone on the audio thread. The DSP is
//! `cantus_dsp::halitus`; this reads the spec into its settings, hands it the notes, the
//! controllers (CC2 or CC11 move the dynamic when `dyn.src` names them), the pitch bend, each
//! note's fine pitch and the track's tuning (ADR 0155), and evaluates the modulation routes
//! on a grid counted from the stream's start (Arcus's way).
//!
//! The tables (each note's modes and its radiation per dynamic) are built once per process,
//! when the first unit is made — off the audio thread — and shared by every instance.

use super::{Controller, InstrumentUnit, NoteExpression, NoteOn, Telemetry, TELEMETRY_LEN};
use cantus_core::inst::halitus::{self as model, ix, COUNT, PARAMS};
use cantus_core::inst::modulation::{MACRO_KEYS, SLOTS};
use cantus_core::NativeSpec;
use cantus_dsp::halitus::{DynSource, Halitus, Instrument, Settings};
use cantus_dsp::math;
use cantus_dsp::modmatrix::{ModCurve, MAX_ROUTES};

/// The grid the routes are evaluated on, in samples from the stream's start.
pub const CTRL: u64 = 64;

/// Every number of the spec, by index of [`PARAMS`].
pub fn values(spec: &NativeSpec) -> [f32; COUNT] {
    let mut v = [0.0; COUNT];
    for (o, info) in v.iter_mut().zip(PARAMS) {
        *o = spec.get(info.key);
    }
    v
}

/// The DSP's settings from a spec (the editor reads them too).
pub fn settings(spec: &NativeSpec) -> Settings {
    settings_from(&values(spec))
}

/// The DSP's settings from a value array.
pub fn settings_from(v: &[f32; COUNT]) -> Settings {
    Settings {
        instrument: Instrument::from_index(v[ix::INST]),
        aire_db: v[ix::AIRE] as f64,
        vib_cents: v[ix::VIB_DEPTH] as f64,
        vib_rate: v[ix::VIB_RATE] as f64,
        fine_ct: v[ix::FINE] as f64,
        transpose_st: v[ix::TRANSPOSE].round() as i32,
        bend_st: v[ix::BEND].round() as f64,
        dyn_src: DynSource::from_index(v[ix::DYN_SRC]),
        gain_db: v[ix::GAIN] as f64,
        seed: v[ix::SEED].round().max(0.0) as u32,
        legato: v[ix::LEGATO] >= 0.5,
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Route {
    dst: u16,
    src: u16,
    via: Option<u16>,
    depth: f32,
    curve: ModCurve,
}

#[derive(Clone, Debug)]
pub struct Unit {
    c: Halitus,
    sample_rate: f32,
    base: [f32; COUNT],
    routes: [Route; MAX_ROUTES],
    n_routes: usize,
    /// The instance's sources: the macros, mw, at, pb, expr, sus.
    globals: [f32; 13],
    t: u64,
}

impl Unit {
    pub fn new(sample_rate: f32) -> Self {
        Unit {
            c: Halitus::new(sample_rate),
            sample_rate,
            base: values(&NativeSpec::new(cantus_core::InstrumentKind::Reed)),
            routes: [Route::default(); MAX_ROUTES],
            n_routes: 0,
            globals: [0.0; 13],
            t: 0,
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// The DSP, for tests and the editor.
    pub fn dsp(&self) -> &Halitus {
        &self.c
    }

    fn modulate(&mut self) {
        let mut v = self.base;
        for r in &self.routes[..self.n_routes] {
            let x = self.globals[r.src as usize];
            let via = r.via.map_or(1.0, |s| self.globals[s as usize]);
            let o = r.curve.shape(x) * r.depth * via;
            if o == 0.0 {
                continue;
            }
            let i = r.dst as usize;
            let info = &PARAMS[i];
            let x = if info.logarithmic {
                let span = math::ln(info.max / info.min);
                let pos = math::ln(v[i] / info.min) / span + o;
                info.min * math::exp(pos.clamp(0.0, 1.0) * span)
            } else {
                (v[i] + o * (info.max - info.min)).clamp(info.min, info.max)
            };
            v[i] = if info.stepped { x.round() } else { x };
        }
        self.c.set(&settings_from(&v));
    }

    fn run(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        let n = left.len().min(right.len());
        if self.n_routes == 0 {
            self.t += n as u64;
            return self.c.process(&mut left[..n], &mut right[..n]);
        }
        let mut wrote = false;
        let mut at = 0;
        while at < n {
            if self.t.is_multiple_of(CTRL) {
                self.modulate();
            }
            let k = ((CTRL - self.t % CTRL) as usize).min(n - at);
            wrote |= self
                .c
                .process(&mut left[at..at + k], &mut right[at..at + k]);
            at += k;
            self.t += k as u64;
        }
        wrote
    }
}

impl InstrumentUnit for Unit {
    fn fork(&self) -> Option<Box<dyn InstrumentUnit>> {
        Some(Box::new(self.clone()))
    }

    fn configure(&mut self, spec: &NativeSpec, _assets: &super::Assets) {
        self.base = values(spec);
        for (m, key) in MACRO_KEYS.iter().enumerate() {
            self.globals[m] = spec.get(key);
        }
        let kind = cantus_core::InstrumentKind::Reed;
        let mut n = 0;
        for keys in SLOTS.iter() {
            let (Some(src), Some(dst)) = (spec.text(keys.src), spec.text(keys.dst)) else {
                continue;
            };
            let amount = spec.get(keys.amt);
            if spec.get(keys.on) < 0.5 || amount == 0.0 {
                continue;
            }
            let Some(s) = model::SOURCES.iter().position(|t| *t == src) else {
                continue;
            };
            let via = spec
                .text(keys.via)
                .and_then(|v| model::SOURCES.iter().position(|t| *t == v));
            if let Some(i) = model::index(dst) {
                if kind.modulatable(dst) && n < MAX_ROUTES {
                    self.routes[n] = Route {
                        dst: i as u16,
                        src: s as u16,
                        via: via.map(|v| v as u16),
                        depth: amount,
                        curve: ModCurve::from_index(spec.get(keys.curve)),
                    };
                    n += 1;
                }
            }
        }
        self.n_routes = n;
        if n == 0 {
            self.c.set(&settings_from(&self.base));
        } else {
            self.modulate();
        }
    }

    fn note_on(&mut self, note: NoteOn) {
        self.c.note_on(note.key, note.velocity, note.id);
    }

    fn note_off(&mut self, key: u8, id: u64, _velocity: f32) {
        self.c.note_off(key, id);
    }

    fn choke(&mut self, key: u8, id: u64) {
        self.c.choke(key, id);
    }

    fn expression(&mut self, id: u64, expression: NoteExpression, value: f32) {
        if expression == NoteExpression::Tuning {
            self.c.note_tuning(id, value);
        }
    }

    fn controller(&mut self, controller: Controller, value: f32) {
        match controller {
            Controller::PitchBend => {
                self.c.pitch_bend(value);
                self.globals[10] = (value / 2.0).clamp(-1.0, 1.0);
            }
            Controller::ModWheel => self.globals[8] = value,
            Controller::Pressure => self.globals[9] = value,
            Controller::Expression => {
                self.c.controller(11, value);
                self.globals[11] = value;
            }
            Controller::Sustain => self.globals[12] = if value >= 0.5 { 1.0 } else { 0.0 },
            Controller::Cc(2) => self.c.controller(2, value),
            Controller::Cc(_) => {}
        }
    }

    fn set_tuning(&mut self, table: &cantus_core::tuning::TuningTable) {
        self.c.set_tuning(&table.0);
    }

    fn one_voice(&self) -> bool {
        true
    }

    fn all_notes_off(&mut self) {
        self.c.all_notes_off();
        self.globals[12] = 0.0;
    }

    fn reset(&mut self) {
        self.c.reset();
        self.globals[8..].fill(0.0);
        self.t = 0;
        if self.n_routes > 0 {
            self.modulate();
        }
    }

    fn at_rest(&self) -> bool {
        self.c.at_rest()
    }

    fn skip(&mut self, frames: usize) {
        self.c.skip(frames);
        self.t += frames as u64;
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        self.run(left, right)
    }

    fn active_voices(&self) -> usize {
        self.c.active_voices()
    }

    fn telemetry(&self) -> Telemetry {
        let mut t = [0.0; TELEMETRY_LEN];
        self.c.telemetry(&mut t);
        t
    }
}
