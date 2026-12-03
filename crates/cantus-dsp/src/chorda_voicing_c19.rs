//! Chorda's candidate 19 (`DSP_VERSION` 23; round 44, ADR 0098's ninth amendment,
//! `docs/round44/chorda-c19.md`): what ships over candidate 18 after measuring a real piano's
//! **dynamic law** — how its top end grows with its body across a note's velocity ladder
//! (`docs/round44/piano-dynamic-law.md`). Two grands at three microphone positions read **2.4 to
//! 3.4 from C2 to C4**; candidate 18 read 1.81 to 2.20 there, and at C4, twenty decibels under
//! its own ff, it was 13 to 18 dB brighter than either grand at the same loudness: easing off
//! lowered the volume without softening the tone. [`SPEC`] (the voicing lab's format, applied
//! after candidate 18's):
//!
//! - **the felt softer for the soft and mezzo strokes alone** (`felt_soft` 0.2 from A0 to E4,
//!   faded to none by E5; a stroke's felt is untouched from velocity 115): a longer contact, so a
//!   darker pp, with the hardest stroke's balance unchanged to a tenth of a decibel. The knob is
//!   round 40's and had shipped at 1.0, which is off. Carried on to C6 it made C5 — which
//!   candidate 18 already had inside the grands' span — 4 to 6 dB too dark at −10 and −15 dB;
//!   stopped at E4 it leaves C5 and C6 where candidate 18 had them;
//! - **the slowest hammer twice as fast** (`vmin` 0.95 → 1.9): a softer felt makes the pp quieter
//!   as well as darker, and the ladder had grown to +31.5 dB at C4 where a real piano's is +25;
//!   it comes back to +24.2. Loudness without colour — the mirror image of the 10.8 dB a sampled
//!   library's `amp_veltrack` adds;
//! - **the top octave as it was** (`vmin_treble` 0.712 → 0.356: the treble ramp halves what `vmin`
//!   doubled, so from C7 up the product is candidate 18's) — the owner's standing word on C7–C8.
//!   Measured on the rendered sweep: −117 dB under candidate 18 at C7, −314 … −326 dB above.
//!
//! What it ships, through the voicing lab at the sweep's velocities 30 … 127 (0–400 ms; the
//! grands in brackets): the law C2 2.85 (2.78–3.25), C3 2.70 (2.44–3.39), C4 2.02 (2.62–3.08),
//! C5 2.09 (1.90–2.34), C6 1.62 (1.57–2.67); the balance at a matched loudness, RMS dB outside
//! the grands' span over C2–C6, **5.74 → 1.82**, no note further out than candidate 18's. C4
//! stays short: round 42 voiced middle C's partials 3, 5 and 6 down for the owner's "nasal
//! middle C", and that ceiling is kept. The felt's exponent (`felt_p`) was tried and refused:
//! it makes the law worse at every note.

/// The pass's spec, over candidate 18's.
pub const SPEC: &str = concat!(
    "felt_soft=0.2,felt_soft.from=21,felt_soft.to=64,",
    "vmin=1.9,vmin_treble=0.356",
);
