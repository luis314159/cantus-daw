# ADR 0193 — Halitus, the saxophone

**Status:** accepted (round 51; the sax builder, on the owner's word of 2026-12-18 «Otra pasada
breve y ya pasarlo al motor»; round 4 on his word of 2026-12-19 «Has las mejoras que consideras
necesarias»; his ear on the round-4 renders is still owed) · **Date:** 2026-12-18, amended 2026-12-19 ·
**Schema:** 107 · **Builds on:** ADR 0023 (the instrument family), ADR 0042 (CC BY content),
ADR 0047 (MPL engine), ADR 0059 (a model version per instance), ADR 0155 (the project's
tuning), the Aula convolver (round 39) · **Plan:** `docs/winds/port-plan.md` · **Reference:**
`tools/soundlab/subjects/winds-sax/modal_sax.py` v20 (`docs/winds/analysis.md`; v15 until round 4)

## Context

The road to an orchestra (the owner, 2026-12-09) puts the saxophone first among the winds, and
the model is judged before it is ported. Round 51's first pass built and judged the model in
Python (v1–v15). Its gates are G8 (the note sounds in its octave for its whole length) and G9
(the attack's rise is no slower than the slowest matched take). The owner listened to v12 and
asked for air («Aire»), for the octave and for the attack; v14 and v15 answered them. On
2026-12-18 he asked to move the model into the engine. The Python is the reference: the engine
must reproduce it, measured with the same estimators, and not be re-tuned by ear in Rust.

**Round 4.** On 2026-12-19 the owner heard the engine's renders (v15 in Rust, `DSP_VERSION` 26)
beside the real takes. He rated them 4–5 of 5 and told them apart on four notes of five: «más
aeroso, menos cuerpo, más agudo y plano», and 04's real attack «más de golpe». The reference
answered each cue with one measured step, v16–v20 (`docs/winds/analysis.md` §9, port plan §8),
and he asked for the improvements to go in without waiting for his ear.

**The name.** The round built the instrument as **Calamus** («the reed»). The owner chose
**Halitus** («aliento», breath) on 2026-12-19, before it shipped. The rename touched no sample:
the golden's hashes are the same, and schema 107's fixture was regenerated because its track is
named after the instrument. Commits and work folders from before the rename say Calamus.

## Decision

- **Halitus** (`InstrumentKind::Reed`, the Latin for breath, «aliento», HA-li-tus) is its own
  instrument: the **alto** (sounding D♭3–A♭5, MIDI 49–80) and the **tenor** (A♭2–E♭5, 44–75),
  with **one reed**. One note sounds at a time. A new note tongues the last one shut: its
  breath closes over 4 ms, and its bore and bell ring out on a voice of their own. Four
  voices are kept and the oldest is stolen. A key outside the range is folded into it by
  octaves, and the editor says so. A key the track's keyboard map leaves unmapped plays nothing.
- **What runs per sample** (`cantus_dsp::halitus`):
  - the reed loop at 96 kHz, ported line for line: Kergomard's beating reed, Guillemain's
    flow in closed form, and the bore's modes as bilinear resonators prewarped at their own
    frequency, detuned every 32 samples;
  - `resample_poly`'s halving filter (41 taps, Kaiser 5.0), run as the half-band it is: its
    taps at even distances from the centre are zero, held as 1e-17 rounding in the table, and
    the rest are symmetric, so it takes 10 products and the centre. The loop and the
    decimation equal the Python to **2.0e-13** on the same inputs (`halitus_loop_ref.bin`, a
    test);
  - the radiation through Aula's zero-latency convolver: the stored 8 192-tap FIR per note and
    dynamic. Truncating it was measured and refused: at 4 096 taps up to 2.6 dB band errors,
    and alto F♯3 pp (MIDI 54) keeps energy only 10.7 dB under the whole past 4 096 taps. The voice
    drives the convolver through a mono path, `Convolver::process_mono`, added here. It is
    the left side with a silent right. The right side's head, spectra and products are not
    made, the left head is summed in eight lanes, and the left products run over slices.
    Aula's own `process` keeps its code and its bits;
  - the moving tilt, which the Python applies as 7 octave bands per block, as a ladder of RBJ
    high shelves at half-octave spacing, its gains fitted per note by ridge least squares at
    six tilts and interpolated. Its error is 0.02 dB at ±1 dB/oct and ≤ 0.18 dB at ±3; it only
    reaches 0.8 dB at −6 and 2.5–4.4 dB at −10, which only the attack's and the release's
    extremes visit;
  - the player's slow noises (the breath's wander, the reed's, the pitch's 1/f, the flutter,
    the jitter, the flow noise and v20's drift) as streaming generators with the same bands
    and gains: a cascade of the same Butterworth twice for `filtfilt`, and a 3 kHz control
    grid interpolated (the drift at 100 Hz, as the reference draws it). They are
    statistically equal, not bit-equal: the Python's seeds are numpy's.
- **Round 4, v16–v20, as the reference has them** (port plan §8), each per-dynamic table
  interpolated over the continuous dynamic as the others are:
  - v16: the shimmer stage is gone; the jitter is 0.2 cents (was 0.4); the alto's turbulence
    is −6 dB at f and ff from MIDI 66 up, none at 61 and under, straight between;
  - v17: the breath's wander (which the level follows) is low-passed at 3 Hz and 0.5 % deep
    (was 2 %); the pitch's wander is low-passed at 3 Hz; the embouchure's (the colour) runs to
    20 Hz at 6 % (was 2 %). The reference filters forwards and backwards; the engine runs the
    same Butterworth twice, causally;
  - v18: **the reed's forcing gains a term**, the tongue's push (2.0 at f and ff, none at mf
    and under), let go as the tongue opens (4 ms), and so re-applied at every tongued note;
    it is added to the pressure the reed sees, not to the flow's. And the alto's low accent:
    the breath the level follows times 1 + (10^(3/20) − 1)·e^(−t/50 ms) from the tongue's
    release, at f/ff, full to MIDI 58 and gone by 61 (the smoothed shape is tabled once, so a
    note adds it at no cost per sample);
  - v19: the calibration is v19's: v14's, with the alto's loud class moved by Iowa's
    anechoic pairs (+1.7 to +2.2 dB at 224–449 Hz, −0.4 to −1.1 dB at 1.4–4.5 kHz);
  - v20: a drift under 0.15 Hz, 0.25 dB rms, on the breath the level and the colour follow,
    not on the loop's pressure.

  The fallback source takes v16–v18 and v20 too (they are the player's, not UNSW's) and keeps
  v12's calibration: v19's curve was fitted on the UNSW voicing.
- **What is generated** (`port/emit_halitus.py`, Python writes, Rust reads):
  - every note's modes (w, Q, C, d) voiced by v11/v15;
  - the radiation per dynamic class (`halitus_rad.bin`, 2.1 MB in the binary);
  - the shelves;
  - the EQ curves.
- **What is tuned** (`port/tune_halitus.py`, on the Rust voice and judged by the Python
  estimators): per instrument, note and dynamic, the modes' scale, the mouth pressure's scale
  and the level. The engine has no varispeed, which the Python uses after each render, so the
  residual is folded into the scale (within 0.5 cent).
- **The level law is the engine's own addition.** The Python renders at `level_db` 0. Halitus
  puts each held note at pp −26, p −21, mf −18, f −15, ff −12 LUFS. These are real
  saxophones' steps, measured off TinySOL's alto (pp −9.0, ff +5.8 re mf) and SaxTimbre's tenor
  (pp −7.0, p −2.5, f +2.9, ff +6.4).
- **Velocity is the dynamic**: pp at 32, p 48, mf 64, f 88, ff 112, linear between. Or, by
  `dyn.src`, a breath controller (CC2) or the expression pedal (CC11) moves it continuously.
  The scale, the pressure, the level and the tilt are interpolated between the dynamics, and
  the FIR is the nearest class's.
- **Controls**, each null at its default to the bit (tests in `cantus-dsp` and
  `cantus-engine`):
  - `aire` (0–12 dB of flow noise over the reference's; the owner's «Aire»);
  - `vib.depth` 0–40 cents and `vib.rate` 3–7 Hz, the jaw's vibrato with its colour
    antiphase, off at 0;
  - `dyn.src`, `bend`, `transpose`, `fine`, `seed` and `gain`;
  - `inst` and `model` (1).
- **The octave is held at every seed.** The reference searches its breath on each render's
  own noise and re-renders until the note holds its octave. An instrument seeds every note
  anew, and the first table, tuned on one seed, let alto 56 ff play the octave above on six
  seeds of eight at 8 s. Two answers:
  - **The tuner** (`tune_halitus.py`) keeps a breath scale only when the note holds its octave
    for 8 s on six more seeds. An entry that holds at no breath of its own takes the nearest
    dynamic's pressure, but keeps its own radiation, tilt and level (`borrowed`).
  - **A register guard** in the voice (`halitus_guard.rs`) does what a player does when the
    reed jumps. It listens to the mouthpiece's pressure at the note and at its octave. When
    the note has fallen 12 dB under the octave for 30 ms, past the attack and before the
    release, it eases the breath to 0.7 for 30 ms and lets it back (at 0.8, alto 56 ff
    still jumped on 3 seeds of 16). It acts at most twice on
    a note, because some notes fade slowly on their own rather than jump. Tenor 46 at mf
    loses 10 dB of its odd harmonics over 8 s without the guard. An uncapped guard dipped it
    24 times and pushed it to −31 dB; a player who has tried twice stops fighting the reed.
    A note that never jumps renders the same bits as without it. It is an engine addition:
    the reference has none, because it has no need of one. The tools can switch it off for
    a comparison (`Halitus::guard_off`, the example's `guard=0`); the engine never does.
- **The voice runs at 48 kHz.** At another session rate Exemplar's windowed-sinc kernel
  resamples it in 16-sample chunks. Its 10 samples (0.2 ms) of decimation latency are not
  reported to the engine.
- **No allocation on the audio thread.** The tables are built once per process on the first
  Halitus (a `OnceLock`). A unit holds its voices' state.
- **Licences and the UNSW numbers.** Two constants derive from the UNSW tenor impedance (Chen,
  Smith & Wolfe 2009), whose terms are not stated:
  - v11's `voice_top` (1 014 / 760 Hz);
  - v15's `first_db` (1.3 dB).

  They live in one file, `halitus_unsw.rs` (`BoreSource::Unsw`). Beside them is the plan's
  fallback, `BoreSource::Fallback`: no voicing ceiling, no boost, and the v12 EQ, tuned on its
  own. `BoreSource::SHIPPED` picks one, so either can ship by changing that one line and
  nothing else. **It ships `Unsw` until the owner hears from the authors.** If they refuse,
  the line becomes `Fallback`.

  The EQ curves and the level law are measured off TinySOL (Cella et al., IRCAM) and
  Good-sounds (MTG-UPF), both CC BY 4.0, and off CC0 sets (Weresax, VCSL, SaxTimbre). No
  recording ships, but a derived number is an adaptation, so the credit is in *Help ▸ About*
  and in THIRD-PARTY-NOTICES (ADR 0042).
- **The editor** (`views/inst/halitus.rs`) is a plain kit panel:
  - a display with the note, the instrument, the dynamic and the range;
  - the instrument, «Aire» and the vibrato;
  - the dynamic's source and the tuning;
  - the output.

  Its face (`kit/skin/halitus.rs`, brushed brass and pearl) is a placeholder. `scene()` is the
  seam where the design round's saxophone (`r51/design`) will draw.

## Consequences

- A saxophone exists in the picker (Other instruments), with four factory presets: the alto
  and the tenor plain, an alto ballad and a smoky tenor.
- The process holds the tables once: the modes and every note's kernels for both instruments,
  measured by `tests/halitus_image.rs`. A unit's fork is counted there against
  `approx_bytes`'s figure.
- **What the model cannot play is named, not hidden.** The tuner found no pressure at which
  some upper second-register notes sound their note for 3 s: 31 of the 320 shipped entries,
  alto 73–80 and tenor 66–75, mostly pp and p. The reference has the same weakness: alto 73
  pp and tenor 70 pp sound no note in v12, v14 and v15. Those entries play their first full
  render's values. The list is `halitus_tuning.rs`'s `STATE`. The ladder's verdict is in
  `docs/round51/sax.md`.
- Legato (a fingering change while the reed sounds), growl, subtone and the altissimo are not
  in the reference, so they are not here. A new note tongues.
- A model change is a new `model` value, and old songs keep theirs (ADR 0059).
- **The cost.** One voice is about 1.35 % of a core at 48 kHz: tenor D3 mf 281 ns per output
  frame, `examples/halitus_profile.rs`, stage by stage. The radiation is 41 % of it and the
  reed loop 32 %. The first version was 2.45 %; the cuts are in `docs/round51/sax.md` and
  moved the sound by at most −133.8 dB re peak.
- **The attack is the reference's, slow notes included.** Tenor D3 f rises in 78–148 ms over
  eight seeds, against the Python's 74–198 ms (medians 120 and 117 ms). The gate's seed fails
  G9 in both. Its fundamental and its octave compete through the attack. A breath accent (the
  reference's breath held through the attack, the table's after it) was built and measured:
  it sends the low loud notes toward the octave, which the guard then pulls back, so it was
  not kept.

## What the tests hold

- `cantus-dsp`:
  - `aula_conv::tests::the_mono_path_is_the_left_side_with_a_silent_right`: the mono path
    against a direct convolution and against `process`'s left (within 1e-5 of the peak) in
    every format, and the same bits for any split of the blocks;
  - `halitus::tests`: the data, the UNSW constants in one place, the tables, and the loop and
    decimation against the Python;
  - `halitus::tests_engine`: pitch and octave on both instruments and at 44.1 kHz, block size
    to the bit at 48 and 44.1 kHz, every control null at its default, velocity soft to loud,
    the fold, the rest, tonguing;
  - `halitus::guard`: the guard never acts on the note itself, acts on its octave once
    settled, rests between acts and stops after two; the dip falls, holds and returns.
    `tests_engine` holds alto 56 ff in its octave on eight seeds at 8.6 s, block size to the
    bit where the guard acts, and checks that the guard stays out of notes that hold.
- `cantus-engine`:
  - `inst_halitus`: a line block-size independent and deterministic at 48 and 44.1 kHz, every
    key at its default null, 12-TET null, a breath controller moving the dynamic, exact
    silence and rest as new, headroom;
  - `halitus_image`;
  - the kind-wide `inst_contract` and `rt_memory`.
- `cantus-ui`: `halitus_e2e`, through `CantusApp::assemble`. It checks the picker in both
  languages; it checks that a note on a new Halitus track is at its pitch and octave; and it
  checks the tenor preset's note.
- The golden: `halitus_golden_tests.rs` with `DSP_VERSION` 26.
