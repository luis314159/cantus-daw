//! r51 (ADR 0200) — **Wires**: a measured snare's wires, from off to loose.
//!
//! What the wires add to each band and breakpoint of a stroke is measured on the jazz
//! snare's source (`tools/tympanum-fit/wires/wires_fit.py`: Virtuosity Drums' snares-on and
//! snares-off strokes paired by the stick, the kit's own microphones): `ON_OVER_OFF`, dB, at
//! four velocities. A stroke's band energy is the bare head's plus the wires':
//! `E = E_off + G · (E_on − E_off)`, so relative to the table (which is the snares-on
//! stroke) each band moves by `10 · log10(ρ + G · (1 − ρ))`, `ρ = E_off / E_on`.
//!
//! `G`, the wires' share, by the control `w` (0 … 2; 1 as recorded):
//!
//! - **1**: the table untouched — the caller does not come here (to the bit).
//! - **0**: snares off — the measured bare head.
//! - **0 … 1, tighter** (after Fletcher & Rossing §18.13, from Bork 1983: the snares sound
//!   only over a critical amplitude of the head, which rises with their tension; tight wires
//!   are dry): the wires answer only a stroke over a knee that rises from no threshold at 1
//!   to every stroke at 0, and their buzz dies sooner. The knee's place and width and the
//!   extra decay are **fitted** to that direction, not measured (no source gives them as
//!   numbers): knee `127 · (1 − w) − 24`, 24 velocity units wide; level `× w`; decay
//!   `(1 − w) · 30` dB/s faster.
//! - **1 … 2, looser** (the same sources: less tension, more and longer buzz, darker):
//!   **fitted** — the wires' part `+ 0.6 · (w − 1)` of its energy (+2 dB at 2), `(w − 1) · 2`
//!   dB an octave less above 4 kHz, and its measured envelope played `1 + 0.45 · (w − 1)`
//!   times slower (a 0.3 s buzz lasting about 0.43 s at 2): at time `t` a band holds the bare
//!   head's energy at `t` plus the wires' part as measured at `t / stretch`. The buzz never
//!   rises above what was measured, and where the wires take energy away (a few dB in the
//!   head's range) the share only scales that measured difference.
//!
//! - **1 … 2 on a soft stroke** (after the owner's ear, 2026-12-28: barely heard, not natural):
//!   under velocity 90, wholly from 45 down, the looser wires lean towards a second real
//!   snare's, wirier than this one (VSCO 2's, `wires-transfer.json`: what its wires add over
//!   what these do, by octave: [`WIRIER`], measured), with the longer buzz above. A hard
//!   stroke keeps the law above.
//!
//! The head's modes are the table's in every state: at the stroke the measured 250 Hz–1 kHz
//! change is within ±3 dB and is the buzz's own noise, which the bands play. Only a table
//! with a measurement has wires (the jazz kit's snare); every other ignores the control.

// Bands and breakpoints are read across several arrays by the same index.
#![allow(clippy::needless_range_loop)]

#[rustfmt::skip]
#[path = "pulsus_measured_wires_data.rs"]
mod data;

use super::{BP_MS, CENTRES, NBP};
use crate::math;
use std::f32::consts::LN_10;

/// The wires' measurement for table `id`, if it has one.
pub(crate) fn of(id: u8) -> Option<Wires> {
    (id == data::TABLE).then_some(Wires)
}

/// A table's wires (the jazz snare's).
#[derive(Copy, Clone, Debug)]
pub(crate) struct Wires;

/// The lowest a band may fall relative to the table (−30 dB), whatever the law asks.
const FLOOR: f32 = 1e-3;

impl Wires {
    /// What the wires add at band `b`, breakpoint `k`, velocity `vel` (dB, linear between
    /// the anchors, held past the ends).
    fn on_over_off(self, vel: f32, b: usize, k: usize) -> f32 {
        let v = &data::VEL;
        let i = b * NBP + k;
        let at = |a: usize| f32::from(data::ON_OVER_OFF[a][i]) * 0.1;
        if vel <= v[0] {
            return at(0);
        }
        for a in 1..v.len() {
            if vel <= v[a] {
                let x = (vel - v[a - 1]) / (v[a] - v[a - 1]);
                return at(a - 1) + x * (at(a) - at(a - 1));
            }
        }
        at(v.len() - 1)
    }

    /// Tighter wires' share `G` (`w` < 1) at breakpoint `k` (see the module's laws).
    fn tight(w: f32, vel: f32, k: usize) -> f32 {
        let t = BP_MS[k] * 0.001;
        let w = w.max(0.0);
        let knee = 127.0 * (1.0 - w) - 24.0;
        let x = ((vel - knee) / 24.0).clamp(0.0, 1.0);
        let step = x * x * (3.0 - 2.0 * x);
        let die = (1.0 - w) * 30.0 * t;
        w * step * math::exp(-die * (LN_10 / 10.0))
    }

    /// Band `b`'s envelope of a stroke at `vel` (`row`: its `NBP` breakpoints, power dB, as
    /// the table gives them) with the wires at `w` (`w` ≠ 1). A silent breakpoint stays so.
    pub(crate) fn apply(self, w: f32, vel: f32, b: usize, row: &mut [f32]) {
        let mut on = [0.0f32; NBP];
        let mut rho = [0.0f32; NBP];
        for k in 0..NBP {
            if row[k] > -199.0 {
                on[k] = math::exp(row[k] * (LN_10 / 10.0));
            }
            rho[k] = math::exp(-self.on_over_off(vel, b, k) * (LN_10 / 10.0));
        }
        let level = if w > 1.0 {
            let more = w.min(2.0) - 1.0;
            let oct = math::log2(CENTRES[b] / 4_000.0).max(0.0);
            let hard = (1.0 + 0.6 * more) * math::exp(-more * 2.0 * oct * (LN_10 / 10.0));
            let soft = softness(vel);
            if soft > 0.0 {
                let wirier = math::exp(more * wirier(CENTRES[b]) * (LN_10 / 10.0));
                hard + soft * (wirier - hard)
            } else {
                hard
            }
        } else {
            0.0
        };
        let stretch = 1.0 + STRETCH * (w.min(2.0) - 1.0).max(0.0);
        // The wires' part (signed: negative where they damp the head) at `t` ms.
        let part = |t: f32| -> f32 {
            let mut j = 0;
            while j + 2 < NBP && BP_MS[j + 1] <= t {
                j += 1;
            }
            let x = ((t - BP_MS[j]) / (BP_MS[j + 1] - BP_MS[j]).max(1e-3)).clamp(0.0, 1.0);
            let p = |i: usize| on[i] * (1.0 - rho[i]);
            p(j) + x * (p(j + 1) - p(j))
        };
        for k in 0..NBP {
            if row[k] <= -199.0 {
                continue;
            }
            let off = on[k] * rho[k];
            let e = if w < 1.0 {
                off + Self::tight(w, vel, k) * (on[k] - off)
            } else {
                off + level * part(BP_MS[k] / stretch)
            };
            row[k] = 10.0 * math::log10(e.max(FLOOR * on[k]).max(1e-30));
        }
    }
}

/// What a second real snare's wires add over this one's on a soft stroke, dB, at the middles of
/// the octaves 1–2, 2–4, 4–8 and 8–16 kHz (VSCO 2's `v3`, the predicted gap of
/// `wires-transfer.json` with its sign turned; nothing measured under 2 kHz: 0).
const WIRIER: [f32; 4] = [0.0, 6.7, -1.0, -6.0];

/// How soft a stroke is: 1 up to velocity 45, 0 from 90 on.
fn softness(vel: f32) -> f32 {
    let x = ((90.0 - vel) / 45.0).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// [`WIRIER`] at `hz`, linear in octaves, held past the ends.
fn wirier(hz: f32) -> f32 {
    let o = math::log2(hz / 1_414.2).clamp(0.0, 3.0);
    let i = (o as usize).min(2);
    WIRIER[i] + (o - i as f32) * (WIRIER[i + 1] - WIRIER[i])
}

/// How much slower looser wires' buzz plays at 2 (fitted: 0.3 s → about 0.43 s).
const STRETCH: f32 = 0.45;
