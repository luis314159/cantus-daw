//! Chorda's candidate 19 (`DSP_VERSION` 23, at candidate 18's level from 24; round 44, ADR 0098's ninth amendment,
//! `docs/round44/chorda-c19.md`): what ships over candidate 18 after measuring a real piano's
//! **dynamic law** — how its top end grows with its body across a note's velocity ladder
//! (`docs/round44/piano-dynamic-law.md`). Two grands at three microphone positions read **2.4 to
//! 3.4 from C2 to C4**; candidate 18 read 1.81 to 2.20 there, and at C4, twenty decibels under
//! its own ff, it was 13 to 18 dB brighter than either grand at the same loudness: easing off
//! lowered the volume without softening the tone. [`SPEC`] (the voicing lab's format, applied
//! after candidate 18's):
//!
//! - **the felt softer for the soft and mezzo strokes alone** (`felt_soft` 0.5 from A0 to E4,
//!   faded to none by E5; a stroke's felt is untouched from velocity 115): a longer contact, so a
//!   darker pp, with the hardest stroke's balance unchanged to a tenth of a decibel. The knob is
//!   round 40's and had shipped at 1.0, which is off. Carried on to C6 it made C5 — which
//!   candidate 18 already had inside the grands' span — 4 to 6 dB too dark at −10 and −15 dB;
//!   stopped at E4 it leaves C5 and C6 where candidate 18 had them. **Half, not a fifth**: a softer
//!   felt also quietens the hammer's own noise between the partials, and at 0.2 the bass's mf
//!   floor fell 9–16 dB under both grands at 1–4 kHz (round 42's between-partials score 1.22 →
//!   4.02; that floor is the constant cue's own ground);
//! - **the slowest hammer faster** (`vmin` 0.95 → 1.4): a softer felt makes the pp quieter as
//!   well as darker, and this keeps the ladder a piano's. It is a three-way trade, measured: at 1.9
//!   the bass's floor held (1.35) but a pp at C4 came out 4.5 dB louder and 1.9 dB *brighter* than
//!   candidate 18's at the same velocity — a harder pp, the opposite of the point; at 0.95 the pp
//!   is darkest but the floor 2.65. At 1.4 a pp is darker at every note measured (C2 −2.4, C3
//!   −3.2, C4 −1.4 dB at velocity 30) and 2 dB louder, and the bass's mf floor is **1.84 against
//!   candidate 18's 1.22: the one regression, known and named**;
//! - **the top octave as it was** (`vmin_treble` 0.712 → 0.712 × 0.95 / 1.4: the treble ramp
//!   takes back what `vmin` added, so from C7 up the product is candidate 18's) — the owner's
//!   standing word on C7–C8;
//! - **its level where candidate 18's was** (`output` 0.03995 → 0.036561, −0.77 dB; `DSP_VERSION`
//!   24): the faster slowest hammer lifts the soft and mezzo strokes, and the factory presets
//!   came out 0.6–1.1 dB louder on the browser's phrase (`tests/preset_render.rs`, mean +0.77),
//!   twenty-one of them over their window's +2 LU. A gain alone, after the strings: the law, the
//!   balances and the owner's blind test (every clip at one loudness) are unchanged by it, and
//!   against candidate 18 *at this level* the hardest stroke is still candidate 18's to the bit
//!   and the top octave its own (`chorda_tests_law.rs`).
//!
//! What it ships, through the voicing lab at the sweep's velocities 30 … 127 (0–400 ms; the
//! grands in brackets): the law C2 2.51 (2.78–3.25), C3 2.43 (2.44–3.39), C4 2.00 (2.62–3.08),
//! C5 2.00 (1.90–2.34), C6 1.60 (1.57–2.67) — candidate 18's 2.20, 2.12, 1.81, 1.95, 1.60; every
//! note's loudness span inside the two grands' own (C2 +22.1 dB, C4 +24.7); the balance at a
//! matched loudness, RMS dB outside the grands' span over C2–C6, **5.74 → 2.87**, no note
//! further out than candidate 18's. Round 42's other gates hold: the top keys' mechanics to the
//! hundredth, the tuning gate (both parts), the knock's fit. A stronger felt (0.2) reached 1.82
//! and is the next step if the owner's ear asks for more, at the bass floor's cost above. C4 stays
//! short either way: round 42 voiced middle C's partials 3, 5 and 6 down for the owner's "nasal
//! middle C", and that ceiling is kept.
//! The felt's exponent (`felt_p`) was tried and refused: it makes the law worse at every note.

/// The pass's spec, over candidate 18's.
pub const SPEC: &str = concat!(
    "felt_soft=0.5,felt_soft.from=21,felt_soft.to=64,",
    "vmin=1.4,vmin_treble=0.48314285714285715,",
    "output=0.03656089205828695",
);
