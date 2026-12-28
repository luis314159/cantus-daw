# ADR 0193 — Halitus, the saxophone

> **The numbers in this file are the branch's.** `r51/sax` counted `DSP_VERSION` 30–51 by itself; in
> the integrated tree its 30 is 34 and its 51 is 55 (four more each), as the table over
> `DSP_VERSION` in `crates/cantus-dsp/src/lib.rs` says. 29 and under are the same in both.

**Status:** accepted (round 51; the sax builder, on the owner's word of 2026-12-18 «Otra pasada
breve y ya pasarlo al motor»; round 4 on his word of 2026-12-19 «Has las mejoras que consideras
necesarias», which round 5 (v21–v27) also came in on; his ear on the round-4 and round-5
renders is still owed; round 6 on the coordinator's list of what the owner's blind test still caught;
round 7 on the owner's «Identifica lo que le falta y mejóralos»; round 8 on his «Sigue
mejorándolos», toward a 10, and rounds 9 and 10 after it) ·
**Date:** 2026-12-18, amended 2026-12-19 and 2026-12-20 (four times), 2026-12-21 (three times) and 2026-12-22 (twice) ·
**Schema:** 107 · **Builds on:** ADR 0023 (the instrument family), ADR 0042 (CC BY content),
ADR 0047 (MPL engine), ADR 0059 (a model version per instance), ADR 0155 (the project's
tuning), the Aula convolver (round 39) · **Plan:** `docs/winds/port-plan.md` · **Reference:**
`tools/soundlab/subjects/winds-sax/modal_sax.py` v54 (`docs/winds/analysis.md`; v15 until round 4,
v20 in round 4, v27 in rounds 5 and 6, v31 in round 7, v35 in round 8, v36-v41 in rounds 9-14)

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

**Round 5.** While round 4 was being ported, winds/w0 ran a fifth round on v20 (v21–v27,
`docs/winds/analysis.md` §10, port plan §8.1–8.2, w0 at aa5f4db81): per-note tables fitted to
the matched takes (the soft second register's breath, the turbulence, a lip leak beside the
note, the wanders and the colour's own wander), the held note's sag, **a bore with no number
from UNSW's data** (v25), and the anechoic takes' release (v27). It came into the same port, so
the engine took one `DSP_VERSION` and one golden change for v16–v27 together.

**Round 6.** The owner's blind test still caught the engine in most clips, and the listener
flagged three. Round 6 is the engine's own pass on what was measured as wrong, with no new
reference version (`docs/round51/sax.md`, *Round 6*; `DSP_VERSION` 28).

**Round 7.** The owner saw a 7/10 and asked what it lacks. winds/w0 ran a seventh round on the
reference (v28–v31, `docs/winds/analysis.md` §11, port plan §8.3, w0 at c13f82371) and the
engine took it (`docs/round51/sax.md`, *Round 7*; `DSP_VERSION` 29).

**Round 8.** The owner asked to keep going toward a 10 (the listener unable to tell it from the
takes). winds/w0 ran an eighth round on the reference (v32–v35, `docs/winds/analysis.md` §12,
port plan §8.4, w0 at b39260809) and the engine took it (`docs/round51/sax.md`, *Round 8*;
`DSP_VERSION` 30). Tenor B♭4's second register, open since round 6, had a physical cause:
the register vent was lossless and the neck's vent was missing.

**Round 9.** winds/w0's ninth round (v36, `docs/winds/analysis.md` §13, w0 at 51fd4b659) and
the engine's (`docs/round51/sax.md`, *Round 9*; `DSP_VERSION` 31): the model's mf onset was
4 dB brighter than the takes' at 25–50 ms, and its loop, beating from 25 ms, cannot carry a
darker onset through its mouth pressure.

**Round 10.** winds/w0's tenth round (v37, `docs/winds/analysis.md` §14) and the engine's
(`docs/round51/sax.md`, *Round 10*; `DSP_VERSION` 32): the colour law's 8 Hz smoothing rang
(a 3.2 % overshoot 80 ms after the tongue brightened every onset), and the low tenor's slow
rises, read in round 8 as the bore's sharp resonances, are its breath.

**Round 11.** winds/w0's eleventh round (v39, `docs/winds/analysis.md` §15) and the engine's
(`docs/round51/sax.md`, *Round 11*; `DSP_VERSION` 33): the engine and the reference agree at
tenor B♭2 to 1e-12 on the same inputs, and v38's firmer breath held there in the reference only
through its per-render breath search, as a near-octave reed; the takes' held mf note blooms
(about 1 dB louder and brighter for its first second) where the model was flat.

**Round 12.** winds/w0's twelfth round (v40, `docs/winds/analysis.md` §16) and the engine's
(`docs/round51/sax.md`, *Round 12*; `DSP_VERSION` 34): the octave check passed a near-octave reed
at tenor B♭2 f and ff, and the voice blended the modes' scale between two dynamics that play
different registers of the bore (tenor E♭5 between mf and f sounded 2–4 semitones off).

**Round 13.** winds/w0's thirteenth round (v41, `docs/winds/analysis.md` §17) and the engine's
(`docs/round51/sax.md`, *Round 13*; `DSP_VERSION` 35): the tenor's calibration curve lifted the
fundamentals of tenor 44–53 by 6–13 dB, points fitted on renders that played those notes in the
octave or a near-octave reed; once round 12 put them on their fundamental the held note was mostly
fundamental (−1 to −4 dB re the whole against the takes' −10 to −17), and no gate reads colour
(MODELLING M73).

**Round 15.** winds/w0's fifteenth round (v45–v47, `docs/winds/analysis.md` §19) and the engine's
(`docs/round51/sax.md`, *Round 15*; `DSP_VERSION` 36). Every note had played on one reed (2 kHz,
q_r 0.6), and the reed's motion moved no air. Round 14 found that missing flow was what B♭2's upper
partials lacked, but at a fixed reed it stopped the top notes beating (MODELLING M74). A published
tenor reed under an artificial lip (Tonetti & Piana, Forum Acusticum 2025, CC BY 3.0) gives the
reed's resonance and how it stiffens as the lip presses harder.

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

- **Round 5, v21–v27, as the reference has them** (port plan §8.1–8.2). The per-note tables
  are resolved by the emitter per instrument, note and dynamic (`data::*_TERMS`,
  `NoteTerms`), straight lines between the matched notes, p reading pp's row and f ff's, and
  interpolated over the continuous dynamic like every other per-dynamic table:
  - v21: the mouth pressure's offset per note on the dynamic's gamma (alto MIDI 73 and 78 at
    pp and mf), inside the tuned scale (`by_dynamic`);
  - v22: the turbulence per note in dB, and the jitter follows it down (never up);
  - v23: **a stage after the bore**, the breath that leaks past the lips: two band-passed
    noises (0.1–0.8 and 1–4 kHz) added to the output, not to the reed's channel, each at a
    level per note re the held note's, riding the 30 Hz breath. The reference measures the
    held level on its own render; the engine cannot look ahead, so the tuner measures it once
    on the tuned note and the table carries it (`held_db`). A band at −100 dB or under in the
    reference's table is off, and its two noises are not run. The tuner's search and the
    register guard judge the note without it, as the reference's do;
  - v24: the lip's and the breath's wander scaled per note; **the colour's own wander**, a
    1/f part to 20 Hz and a slow part under 1 Hz (drawn at 100 Hz as the drift), applied as
    a tilt through the same shelf ladder, turned about the held note's power-weighted octave
    so the level holds (`piv`, measured once by the tuner with `tilt_bands`' squared weights);
    and **the held note's sag**, −0.28 dB/s on the breath the level follows (not on gamma;
    **since round 6 not on the colour's**: through the colour's law it darkened the held note
    −0.56 dB/s where the takes darken −0.11 to −0.16, and the long clips began 2–5 dB over
    their middle). The reference turns it about the held part's middle; a note that is still
    playing does not know its middle, so the engine turns it about the onset plus 1.25 s (the
    deep renders' middle) and holds it from the note-off. The tuner's search renders hold the
    level, as the reference's do;
  - v25: **the bore's two voicing constants per instrument, fitted to the free takes alone**:
    the voicing stops at 1 025 Hz on the alto and 760 Hz on the tenor, and the note's own
    resonance is 2.0 dB (alto) and 1.3 dB (tenor) over the next in the first register. They
    replace v11/v15's UNSW-derived numbers (1 014 / 760 Hz, 1.3 dB) and their isolation in
    `halitus_unsw.rs` with its fallback source: that file, `BoreSource` and the fallback's
    calibration and tuning table are gone. **The engine's bore uses no UNSW data.**
  - v26's soft pp reed is not ported: the reference itself took it out (v27);
  - v27: the release is the anechoic Iowa takes', as the breath's curve per dynamic class
    (`REL_IOWA_BREATH`, which makes the level follow `REL_IOWA`), carried at its last slope to
    −70 dB, smoothed per class once at load as the attack is, and interpolated between the
    classes on the continuous dynamic; the loop is let go 20 ms after the breath stops (1.0 s
    loud, 1.4 s soft, after the note-off). v10's taper is gone. The reference's other v27 fix
    (its noises no longer depend on the render's tail) the engine has by construction.
- **What is generated** (`port/emit_halitus.py`, Python writes, Rust reads):
  - every note's modes (w, Q, C, d), voiced by the engine with v25's constants;
  - round 5's per-note terms and v27's release knots;
  - the radiation per dynamic class (`halitus_rad.bin`, 2.1 MB in the binary);
  - the shelves;
  - the EQ curves.
- **What is tuned** (`port/tune_halitus.py`, on the Rust voice and judged by the Python
  estimators): per instrument, note and dynamic, the modes' scale, the mouth pressure's scale
  and the level; and, measured on the tuned held note, its level and its pivot octave (round
  5's leak and colour wander read them). The engine has no varispeed, which the Python uses after each render, so the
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
- **Round 6, the engine's own** (`DSP_VERSION` 28):
  - the sag on the level's breath only (above);
  - **the tongue's push on the lowest notes at every dynamic** (`data::LOW_PUSH`, the
    emitter's `ENGINE` overlay): 2.0 up to alto C♯3 (49) and tenor C3 (48), falling to none
    by alto E3 (52) and tenor D3 (50). The note takes the larger of this and v18's push.
    Without it, those notes at pp–mf rose in 280 ms to never (SaxTimbre's soft takes: 62–162
    ms), and tenor A♭2 mf and B♭2 pp/mf could leave their register. The reference does not
    need it, because it re-renders until a note holds;
  - the breath table re-tuned on 16 seeds. The top notes also search from the bore's lower
    mode scaled up, and the repair takes every failed entry.
- **Round 7** (`DSP_VERSION` 29, the reference's v31):
  - **the colour follows 0.4 of the held breath's slow course** (`data::COLOUR_HOLD`): of the
    breath's wander and drift the colour's breath carries that share, while the attack, the
    accent and the release keep the whole law. Following all of it, the held note's brightness
    moved 1.18 dB a dB of level (r 0.81) where the takes move 0.5–0.6 (r 0.2–0.5); now 0.61
    (r 0.47). It also took out clip 05's slow attack on seed 0 (340 → 78 ms);
  - **v24's colour wander turns about the cross-power octave** (the tuner's `held_terms`), and
    every entry's level and pivot were measured again (`port/refinish_halitus.py`): the loudness
    per dynamic is the same, the levels +0.35 dB median;
  - **tenor C3 and E3 f/ff** take their own leak points (v31), fitted to one VCSL take each;
  - v28 (the sag on the level only) and v30 (the reference's drift drawn stationary, as the
    engine's always was) move nothing here; the emitter asserts both.
  - Not taken, because the reference did not keep them: a colour drift of its own (it swelled
    the attacks), a tongue with no overshoot, a register vent for tenor B♭4.
- **Round 8** (`DSP_VERSION` 30, the reference's v35):
  - **the register vent has its losses** (v32, Keefe 1990's open hole: the chimney walls' and
    the edge's resistance beside the radiation's) and **the neck's vent** takes over from 11
    open holes (v33; alto concert 72, tenor 67) at 2 cm under the tenor's top and 3 cm under
    the alto's (at 1.6 cm the alto's F♯5 pp began on its lower register). The second
    register's lower mode falls 3–9 dB and the first register does not move;
  - the breath table tuned again over alto 65–80 and tenor 60–75 on 16 seeds: 6 entries
    borrow a neighbour's breath (19 before); tenor C♯5–D5 at p/pp and C♯5 at mf play a
    multiphonic on their own and borrow f's; tenor E♭5 p and pp hold on 14 and 9 seeds of 16;
  - **the breath settles after the tongue, on the level only** (v34, `data::SETTLE`: mf
    a 0.206 over 90 ms, f/ff 0.06 over 80, none at p/pp): the onset comes in under the held
    level as the takes' does. On the colour too it slowed the rises, so the colour keeps its
    breath; the emitter asserts it;
  - **the tongue's push at every dynamic** (`data::TONGUE_PUSH` 2.0 at each), the alto's low
    accent at mf, alto A♭3 mf's hiss, and v22's turbulence where the vents moved the air (alto
    73 and 78, tenor 70);
  - **a note after rest is a new unit's note, to the bit**: each note takes its voice's
    radiation convolver back to the stream's start. A convolver at rest keeps its block
    grid's phase, and a note tongued shut by the next ends with it at rest, so the voice's
    next note fell on other FFT blocks and rounded differently (1 ulp; `inst_contract`'s
    at-rest twin caught it on a random instrument once round 8's notes moved the timing);
  - not taken: a colour drift of its own (three tried; the brightness's own motion stays
    0.08 dB rms where the takes' is 0.22–0.28), the settle on the colour, the bore's wall
    losses raised to a real tenor's resonance widths (every calibration moves with them; the
    factor must come from licensed data or the takes).
- **Round 9** (`DSP_VERSION` 31, the reference's v36):
  - **the mf onset's colour**: a tilt −3 e^(−t/80 ms) dB an octave from the tongue's release
    (`data::ONSET_COLOUR`, `Tick::oc`), turned about the note's power octave as v24's wander
    is, so the power holds and the loudness dips with the colour, as the takes' does. A
    stand-in: the loop at its tuned breath does not move its brightness with the mouth
    pressure (MODELLING M67). About the loudness octave instead, the attack rose 0.8 dB over
    every class's takes;
  - **v34's settle per instrument**: the alto's pp (and p) 0.75 over 100 ms, level only — its
    takes swell in from 6–13 dB under the held level, the tenor's do not;
  - not taken: the mouth pressure's own settle; a Q factor (the takes' release tails do not
    give it).
- **Round 10** (`DSP_VERSION` 32, the reference's v37):
  - **the colour law's smoothing critically damped** (`data::LAW_CRIT`, `Biquad::crit` and
    `Biquad::law`): two real poles, −3 dB at 8 Hz as v7's Butterworth, whose step overshot
    3.2 % run forward and back. Every filter at `LAW_HI` takes it: the attack's, the accent's
    and the release's breath tables and the held breath's causal pair. Nothing fitted; the
    onset's brightness gap at ff 50–100 ms +1.4 → +0.8 dB in the reference, and the engine's
    attack peaks nearer the takes' (alto ff mean error 0.58 → 0.38 dB);
  - not taken: a later onset colour at ff and pp (no gain on held-out cells); the bore's wall
    losses ×1.25–2 — with the held level kept they move the rise only through the breath they
    ask for, and the same breath on the old bore rises as fast (MODELLING M68), so the takes do
    not size the Q; the reference's v38 (a firmer breath at tenor A♭2–B♭2, its B♭2 cells clean
    there), because the Rust voice at that breath is rough at 2–20 Hz, breathier at pp and
    leaves its octave at p on G8's seeds (battery 38 → 40, G8 59 → 58): the engine keeps the
    old breath and the push until its B♭2 holds the reference's.
- **Round 11** (`DSP_VERSION` 33, the reference's v39):
  - **the mf note blooms, then relaxes** (`data::BLOOM`, `Articulation::bloom`): from the
    tongue's release the breath's level (tenor +7 %, alto 0) and its colour (both +8 %) hold
    their bloom to t1 (alto 0.7 s, tenor 0.9) and fall on a raised cosine to nothing at t2 (1.5
    / 1.8 s); after the loop, so the tuning table and the loop are untouched. Fitted on three
    notes an instrument, judged on three others: the held-out mf course's mean error alto
    0.18 / 0.83 → 0.21 / 0.37 dB (level / brightness), tenor 0.89 / 1.25 → 0.15 / 0.25; the
    engine's battery 39 → 29 gate failures;
  - **v38 withdrawn** in the reference too: the engine had nothing to fix (the trace example
    `halitus_trace.rs` feeds its loop inputs to the reference's loop: 1.1e-12), and v38's note
    sat near the octave (odd partials 3–8 dB under the even, the takes' −0.7 to +7.2 dB over
    them), which the octave check (odd over −15 dB) let pass (MODELLING M69);
  - not taken: the alto's onset colour over 150 ms (the rises 12–24 ms slower); a vibrato
    change for clip 07 (the takes' vibrato slows their measured rise more than the model's).
- **Round 12** (`DSP_VERSION` 34, the reference's v40):
  - **a floor per note on the odd partials** (`modal_sax.PARITY_FLOOR`, `in_octave`): the octave
    check's −15 dB tells the second register from the note, not a near-octave reed; where a
    note's takes set a floor (tenor B♭2: −3 dB, its 15 takes −0.7 to +7.2) the reference's search,
    the tuner and G8 read it. No global floor: real tenor C4 pp reads −10.2 (MODELLING M72). The
    table's B♭2 f and ff tuned again on 16 seeds (x0.94, x0.91, the note's fundamental, +5.3 to
    +7.1 dB where they read −7.5 to −4.1): battery 29 → 26, G8 59 → 60 of 60;
  - **a start never blends two registers** (`voice::by_dynamic_start`): where two neighbour
    dynamics' modes' scales differ by over 5 % (round 6's top notes on the scaled bore's lower
    mode beside the note's own: tenor E♭5 mf 0.98, f 1.71) a start takes the nearer one's breath,
    scale, pivot and held level whole, its level moved along the tuner's loudness law; every
    other place renders as before to the bit. A controller's move during the note keeps the
    blend of breath and level (the scale stays the start's);
  - not taken: a smaller register vent (1.2 mm puts the model's lower mode where a measured
    tenor's is and holds 71–72 soft, but loses 73 and 75); the embouchure and a firmer start at
    71–72 (the multiphonic is the loop's only regime under 0.60); alto F♯5 on its own mode at mf
    alone (its air −31 → −43 dB, its attack blunt; the other dynamics hold only on the scaled
    bore, and a start cannot blend them).
- **Round 13** (`DSP_VERSION` 35, the reference's v41):
  - **the tenor's calibration held flat below 178 Hz** (`data::TENOR_EQ`, pooled and per class:
    the 112 and 141 Hz points equal to the 178 Hz one; no number fitted, a per-class fit on 46 and
    50 failed its held-out notes); the tenor's turbulence at 44–54 moved down by the level the
    loudness law then adds, and the table's tenor 44–53 levels and pivots measured again. The
    fundamental's share at tenor 44 / 46 soft, mid, loud −6 / −10 / −13 and −9 / −11 / −15 dB
    (takes −14 / −14 / −15 and −14 / −12 / −16); battery 26 → 26, G8 60 of 60;
  - not taken: the reed's opening at rest after the tongue's release (`zeta_start`: B♭2 104 → 86
    ms, but every start speeds alike and most already rise faster than their takes); alto F♯5 on
    its own mode at every dynamic (`tune_halitus.py --keep-start`: it holds, but its cells 9 → 16
    gate failures, the lower mode under the note as air); a vocal tract in series with the reed
    (`tract`), sized from Chen, Smith & Wolfe (JASA 129, 2011): in the standard range the measured
    tract is weak and not tuned to the note, and it leaves 71–72's multiphonic or moves the failure
    to 75; only the altissimo's strength (15–33 MPa s m⁻³) changes the regime, and it breaks every
    note. Both stay reference trials, off.
- **Round 15** (`DSP_VERSION` 36, the reference's v47):
  - **each note's reed** (`NoteData::reed`, `Reed::set_reed`): its resonance from 1.53 kHz at the
    bottom note to 1.78 kHz at the top, Tonetti & Piana's reed under a lip loaded 250 to 1000 g,
    the load a straight line over the range (players bite harder up high; no measurement per note
    was found); its damping twice that foam lip's (q_r 0.22–0.31; with theirs alto E♭5 stopped
    sounding);
  - **the flow its motion displaces** (`Reed::step`): −τ dx/dt, added as the reference adds it,
    its equivalent volume 0.085 × the missing apex at 250 g (the takes' size; smaller as the reed
    stiffens); none while the reed is on the lay or the tongue holds it shut;
  - **v46's calibration** (`deep.py calibrate-ex --hold alto:224,tenor:178`: the tenor's curve
    flat under 178 Hz as v41's, the alto's change held where no calibration note's fundamental
    reaches; MODELLING M75) and **v47's palm-key breath** (tenor 70–72 mf +0.02 / +0.06 / +0.04:
    at the class's breath B♭4 played its bore's lower mode);
  - the table tuned again whole; tenor E♭5 speaks on its own mode at pp–f (35: the scaled lower
    mode). The engine's battery 26 → 20, G8 60 of 60; held-out and fresh notes better on both
    instruments, the tenor's calibration notes 0.3–0.6 dB worse;
  - not taken: the measured damping (alto E♭5 silent), the reed's volume taken out of the cavity
    (tenor 52 ff and 68 4–5 dB worse held out), flows of 0.06 / 0.11 / 0.15, loads of 250–750 and
    500–1000 g.
- **Round 22** (`DSP_VERSION` 37, the reference's v53, rounds 17–22):
  - **the tenor's calibration per register on its partials**:
    - one curve per register, each fitted on its own calibration notes, low to 50 and high from 55,
      straight between (`TENOR_EQ_LOW` / `_HIGH` / `_SPAN`);
    - it shapes Gaussian lobes of 0.05 f at each partial (`EqRegister`, `partial_comb`), and the
      whole range's curve shapes the air between them;
  - **the air and the onset at the partials' level**:
    - each note's air, and its onset until the breath settles, take the change in its radiated
      partials' energy that the register curve makes, measured per note and dynamic
      (`NoteTerms::air_db`, `onset_db`, `ONSET_TAU`);
    - tenor B♭4 mf's air is refitted on its takes;
  - **the low register's loud fundamental is held to its takes**: +3.5 dB at 112 Hz, so B♭2 f/ff's
    fundamental re its harmonics (round 13's guard's measure) sits in its takes' range;
  - the alto is unchanged; the tenor's held-out 6.41 → 5.74 dB and fresh 7.22 → 6.03 (median), the
    engine's battery 20 → 20, G8 60 of 60;
  - not taken on the way: a calibration per register on both instruments (v48: the alto lost), with
    the turbulence refitted (v49: the battery 23), the split alone (v50: 24), the air level alone
    (v51: 18), and the published tone-hole ratio 0.54 (the tenor worse).
- **Round 23** (`DSP_VERSION` 38, the reference's v54): tenor B♭2 pp's air refitted on its takes
  (−2.0 dB at that cell; real air, its 0.2–1 kHz to the takes' highest), the engine's battery 20 → 19,
  no golden moved; tenor 50 ff's (one loud take) left.
- **Round 25** (`DSP_VERSION` 39, the reference's v57): one measure for the breath (the spectral
  residual with the battery's air bands inside it; nothing published sizes the reed channel's
  noise), which puts the air at the takes' own spread and the rest in the partials. The alto's f
  and ff take an air curve of their own between the partials (`AIR_SHAPE`); on the scaled bore the
  fingering's own mode is 6 dB down (`SCALED_DB`: alto F♯5 mf's 1–2 kHz air +16 → +1 dB over its
  takes), those top entries tuned again. The alto's golden moved; the null proof holds 38's hashes.
- **Round 25, part 2** (`DSP_VERSION` 40, the reference's v58): after the owner heard three tenor
  cuts as "casi igual que el real", the attack and the held note's motion, measured on the takes:
  the alto's burst of air at the tongue's release (`NoteTerms::burst_db`), the onset's colour per
  note (`NoteTerms::oc_db`, replacing `ONSET_COLOUR`), the colour's fast wander down in the first
  register; never further from the three approved cuts. Both goldens moved; the null proof holds
  39's hashes. A phrase renderer (`examples/halitus_phrase.rs`) for judging music.
- **Round 31** (`DSP_VERSION` 51): **the vibrato's level swing bends past the takes' depth.** To
  11 cents (the takes' deepest vibratos) the swing is round 30's to the bit; past them it leaves
  the straight line with its slope and bends towards 2.4 dB (`VIB_KNEE`), so no setting of the
  instrument's own controls takes a held note over 0 dBFS (a test plays every note at the
  controls' extremes). The render tool writes beside each WAV the tube's move and the mode the
  note sounds on. A bend limit for the tuner (`tune_halitus.py --bend DOWN,UP`, absent:
  bit-identical) from the published lip-bend ranges.
- **Round 30** (`DSP_VERSION` 50): **one reed, one note; the vibrato's level; the output level.**
  A new tongued note stops every sounding voice, its release included (a saxophone has one reed),
  and the release fades from the natural takes' knee (`REL_START`). The vibrato no longer tilts the
  colour on the minimum-phase shelves (that phase-modulated the harmonics and made the level swing
  and its phase); the breath's level follows the vibrato wave instead (`VIB_AM`, from the vibrato
  takes), only with the vibrato on. The whole instrument is lowered by one constant (`OUTPUT_DB`,
  -6.5 dB) so both saxophones meet `instrument_reference` (-18.7 LUFS ±4.5) where the other
  sustained kinds sit; before its note-off every note is DSP 49's times that constant.
- **Round 29b** (`DSP_VERSION` 49): **the alto's level, note to note.** The tuner's loudness law
  is flat across the range; real saxophones are not, and the top notes had drifted under the law.
  Every alto entry's level moves to the law plus one profile pooled from every alto session at every
  dynamic (each zero-mean, smoothed over a semitone), each dynamic keeping its loudness as a whole.
  The gain is the only change (`relevel_cells.py`), so the tone stays as it was, and the tenor is
  unchanged. A test now holds p < mf < f at every note of both saxophones, and the coverage map reads
  the octave as the analysis map does.
- **Round 29** (`DSP_VERSION` 48, the reference's v64): **the alto's top mf, the reed's rest
  opening.** The partial-5 hole at 70-77 is made in the reed's flow: just past the beating
  threshold the flow is nearly even in the pressure, so its odd partials cancel. The vent, the
  radiation, the bore, the reed's resonance and a softer closure were each ruled out alone. At mf
  the embouchure is firmer (`NoteTerms::rest`, `zeta_mul`): gamma x a, zeta / sqrt a, the sound
  / a, with a = 1.18 from 71 to 75, 1.09 at 70 and 76, and 1 at 69 and 77. 77 flips to the scaled
  bore from a = 1.05, so it keeps its hole rather than change bore inside a crescendo. ff keeps
  v63's (the same curve read worse on held out). Calibration 73 mf and held-out mf are better on
  all four paired seeds. 79 p moves to the scaled bore, where its neighbours play (on its own bore
  it sounded an octave low). The retune had put mf at 72-77 on the loudness law while p and f there sit
  under it, so mf came out louder than f at 73 and 75-77; the mf level there is put back at DSP 47's
  loudness (the gain only, `relevel_cells.py`). A coverage map of every semitone, dynamic and gesture now runs in
  the suite (`halitus_cover_tests.rs`) under a list of the faults left open: the second
  register's first notes start in the first (alto 65, tenor 60-62); tenor 66, 74 and 75.
- **Round 28** (`DSP_VERSION` 47, the reference's v63): **the alto's p attack.** Weresax's p, the
  only p source, is a light tongued p rising in 16-50 ms (its files are cut below the rise; both
  round robins and microphones agree); the model's p rose in 143-187 ms. The p settle is 0.2 over
  40 ms to 73 and 0.75 over 100 ms at 78 (`SETTLE_NOTE`). A new fresh set was set aside before the
  fit (Weresax's unread second round robin, Iowa's vibrato attacks), and from this round candidates
  are judged paired on three noise seeds (11-13): the p attack is better on every set and seed.
  The upper register's mf/ff distance is its held colour (partial 5 under the takes at 72-75);
  the trim fitted for it failed the new fresh set and was not taken.
- **Round 27** (`DSP_VERSION` 46, the reference's v62): **the alto's top pp onsets.** The upper
  register's held motion was taken apart first (level, each partial, pitch, the noise's level, their
  couplings; each swapped from one take and read against another source's): the model is as far
  from a real alto as one real alto is from another, so no motion parameter changed, and the old
  "too steady" reading is kept only against the takes' range, with pp and p apart. The pp onset's
  darkening (`NoteTerms::oc_db`, `oc_ms`) now continues above 70: 24 dB an octave at 73 over
  200 ms and at 78 over 80 ms, held past 78; p, mf, ff and the tenor unchanged. Calibration pp
  attack 9.96 -> 7.25 JND (median), held out 7.15 -> 6.88, fresh 12.28 -> 8.79 (79 and 80 pp
  12.7 / 13.3 -> 8.3; 74 pp 7.5 -> 9.0 worse).
- **Round 25, part 6** (`DSP_VERSION` 44, the reference's v60): **the alto's pp attack.** Measured
  with pp and p apart, the p attack was near and the pp far; the pp settle per note
  (`SETTLE_NOTE`) and a darker onset at the low pp notes, p unchanged. Held out the attack 5.60 /
  7.23 -> 5.60 / 6.40 JND (the pp cells 11.7 -> 7.8 median), fresh 6.54 / 8.12 -> 6.50 / 7.47; the
  top notes' second partial: its lobe 8 dB down from 73 with C#5's turbulence 3 dB lower
  (`DSP_VERSION` 45, v61; `HTRIM` in the radiation), the attack and held spectrum nearer on
  held-out and fresh notes.
- **Round 25, part 5** (`DSP_VERSION` 43): **slurs across the register key.** The slide had
  paired modes by place, so a slur up across the key followed the old playing mode down to the
  vent's resonance and played an octave low for up to 350 ms. When the playing mode changes place,
  the old modes are now paired with the new by the partial each carries (`Reed::remap`), the
  unpaired fading out or in from silence; the guard holds only over the radiations' overlap, the
  old radiation fades over 5 ms. Held out: the crossings down 4.83 / 4.75 -> 4.52 / 4.62 JND, up
  measurable at last (4.68 / 4.61), the dip −3.2 -> −3.7 dB.
- **Round 25, part 4** (`DSP_VERSION` 42): **each radiation hears its own fingering.** Under a
  slur the fingering left is held still and driven by the reed's flow (`reed::Shadow`); its
  radiation hears that pressure until the slide is through, the new note's hears the loop's from
  there (10 ms handover, the old ringing out 10 ms and fading over 10), so neither rings at poles
  its fingering does not cancel. DSP 41's output fade is gone, the guard reduced to the louder
  held level for 80 ms, the breath dip 0.15 fitted. Held out: the tracker's transition 22.5 ->
  7.5 ms (the takes'), the dip −1.9 -> −3.2 dB (takes −4.0), the excitation course 4.02 / 4.16 ->
  3.92 / 4.06 JND. A radiation that moves with the modes would be a new radiation (per mode, with
  a pitch-following comb), not an interpolation of the stored responses.
- **Round 25, part 3** (`DSP_VERSION` 41, the reference's v59): **the slur**, the engine's own (the
  reference renders single notes): a note that starts while the last is held slides the bore's
  modes to the new fingering under a sounding reed (`SLUR_MS` 8 ms, `SLUR_LOSS` 0.9), sized on
  Good-sounds' legato scales and judged on held-out ones (the transition's excitation course halved
  against tongued notes); `legato` a spec switch, on by default. The new note's radiation is
  crossfaded in 5–15 ms after the slur on a second convolver, one per unit and lent to the voice
  that slurs (a fork 800 -> 1 003 KB), and a level guard holds the slur and the 150 ms after it
  under the louder note's held level + 3 dB: the per-note radiations differ by up to ±22 dB at
  each other's partials, and a loud tenor fifth swelled to 3x its level without it. The tenor's burst at mf (v59). Every
  note starts on parts as good as a new voice's. The alto golden re-pinned slurred, the tongued
  phrase pinned beside it at 40's hash.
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
- **Licences.** Until round 5 two constants derived from the UNSW tenor impedance (Chen, Smith
  & Wolfe 2009), whose terms are not stated, and lived alone in `halitus_unsw.rs` beside a
  fallback source that could ship by changing one line. **Since v25 (round 5) the bore uses no
  UNSW data:** its two constants were fitted again to the free takes alone (Iowa, TinySOL,
  Weresax, VCSL, SaxTimbre, Good-sounds), and the file, the source switch and the fallback
  are gone. Nothing waits on the authors' answer any more.

  Since v45 (round 15) the reed's resonance and its stiffening with the lip's load are Tonetti &
  Piana's (Forum Acusticum 2025, CC BY 3.0), credited in *Help ▸ About* and THIRD-PARTY-NOTICES.
  The reed's flow volume is the takes' fit; UNSW's 3.25 ml agrees with it but is not used.

  v19's calibration and v27's release are derived from Iowa MIS 1997 (free use, credited by
  courtesy). The EQ curves and the level law are measured off TinySOL (Cella et al., IRCAM) and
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
- **What the model cannot play is named, not hidden.** On round 6's voice the tuner (16 seeds
  × 8 s) finds a breath that holds the note on every seed for 301 of the 320 entries. The other
  19 hold on a neighbour dynamic's breath; the list is `halitus_tuning.rs`'s doc line. None fails.
  Round 5 had 17 failures: 7 held on some seeds and 10 at no breath. Tenor E♭5 (75) holds only
  from the bore's lower mode scaled ×1.79, and its p and pp hold at one scale but not at
  another 1.1 cents away. The 16-seed hold on the core ladder is 0 jumps in 576 (round 5: 2,
  tenor B♭2 on seed 8). Tenor B♭4 (70) at pp, p and mf still holds only at a breath
  1.21–1.27 × the dynamic's, above the reference's own search (its tries stop at 1.09). The
  embouchure, the push and the weight of the modes under the note do not move its threshold
  into the dynamic's breath: the cause is the bore's weak second register there, a matter for
  winds/w0. v21
  settled alto 73 pp, which the reference failed up to v20. The ladder's verdict is in
  `docs/round51/sax.md`.
- Legato (a fingering change while the reed sounds), growl, subtone and the altissimo are not
  in the reference, so they are not here. A new note tongues.
- A model change is a new `model` value, and old songs keep theirs (ADR 0059).
- **The cost.** One voice is about 1.35 % of a core at 48 kHz: tenor D3 mf 281 ns per output
  frame, `examples/halitus_profile.rs`, stage by stage. The radiation is 41 % of it and the
  reed loop 32 %. The first version was 2.45 %; the cuts are in `docs/round51/sax.md` and
  moved the sound by at most −133.8 dB re peak. On v27 (rounds 4 and 5) it is the same 281 ns: the shimmer's
  cost went to the colour wander, the lip leak and the sag; the unit reads a median 252
  ns/frame (1.21 %) in the engine's test, 1.18 × Arcus's cello timed beside it.
- **The attack is the reference's.** Under v15, tenor D3 f rose in 78–148 ms over eight seeds
  (the Python 74–198 ms) and the gate's seed failed G9 in both, the fundamental and its octave
  competing through the attack. v18's tongue push settled it: on v27 the Rust voice rises in
  36–52 ms over seeds (the Python 26–70 ms), and G9 passes. The breath accent tried in the
  first pass (the reference's breath through the attack) was not kept.

## What the tests hold

- `cantus-dsp`:
  - `aula_conv::tests::the_mono_path_is_the_left_side_with_a_silent_right`: the mono path
    against a direct convolution and against `process`'s left (within 1e-5 of the peak) in
    every format, and the same bits for any split of the blocks;
  - `halitus::tests`: the data, v25's voicing per instrument, the tables, the loop and
    decimation against the Python (`halitus_loop_ref.bin`, regenerated on v25's voicing), round
    4's terms by register and dynamic, the drift's spectrum, round 5's per-note tables against
    the reference's, the release's knots, and the sag's law to 1e-9;
  - `halitus::tests_engine`: pitch and octave on both instruments and at 44.1 kHz, block size
    to the bit at 48 and 44.1 kHz, every control null at its default, velocity soft to loud,
    the fold, the rest, tonguing, and a tongued note that stops the last one's release;
  - `halitus::guard`: the guard never acts on the note itself, acts on its octave once
    settled, rests between acts and stops after two; the dip falls, holds and returns.
    `tests_engine` holds alto 56 ff in its octave on eight seeds at 8.6 s, block size to the
    bit where the guard acts, and checks that the guard stays out of notes that hold.
- `cantus-engine`:
  - `inst_halitus`: a line block-size independent and deterministic at 48 and 44.1 kHz, every
    key at its default null, 12-TET null, a breath controller moving the dynamic, exact
    silence and rest as new, headroom; a staccato line peaks no higher than its notes alone; the
    pedal holds no note, a slur stays a slur and a repeat sounds anew (round 30);
  - `halitus_image`;
  - the kind-wide `inst_contract` and `rt_memory`.
- `cantus-ui`: `halitus_e2e`, through `CantusApp::assemble`. It checks the picker in both
  languages; it checks that a note on a new Halitus track is at its pitch and octave; and it
  checks the tenor preset's note; a staccato line from a clip sounds each note and peaks as one (round 30).
- The golden: `halitus_golden_tests.rs`, re-pinned once for rounds 4 and 5 together with
  `DSP_VERSION` 27 (26 before), once for round 6 with `DSP_VERSION` 28, once for round 7
  with `DSP_VERSION` 29, once for round 8 with `DSP_VERSION` 30, once for round 9 with
  `DSP_VERSION` 31, once for round 10 with `DSP_VERSION` 32 and once for round 11 with
  `DSP_VERSION` 33. Round 12 (`DSP_VERSION` 34) moved neither phrase: neither plays tenor B♭2 f/ff
  or E♭5 between mf and f. Round 13 re-pinned the tenor's with `DSP_VERSION` 35 (the line plays
  50: −14.40 → −14.32 dBFS, the difference −13.5 dB re the old); the alto's did not move. Round 15
  re-pinned both with `DSP_VERSION` 36 (each note's reed and its flow: the alto phrase −13.81 →
  −13.67 dBFS, the difference +2.4 dB re the old; the tenor line −14.32 → −14.96 dBFS, −2.6 dB). Round
  22 re-pinned the tenor's with `DSP_VERSION` 37 (−14.96 → −14.78 dBFS, −19.0 dB re the old); the
  alto's did not move.
- Round 6: `round_four_terms_follow_the_register_and_the_dynamic` holds the low push at its
  knots (tenor 44 pp 2.0, 48 mf 2.0, 49 p 1.0, 50 mf 0; alto 49 pp 2.0, 50 mf 4/3, 52 pp 0;
  tenor 49 ff 2.0, v18's). `the_held_note_sags_about_its_pivot_and_holds_from_the_note_off_and_its_colour_does_not`
  holds the colour's breath to the bit with the sag on and off.
- Round 7: `v29s_colour_follows_a_share_of_the_held_breath` holds the colour's breath at
  `COLOUR_HOLD` of the level's held course (8 seeds, 12 s, within a tenth: their low-passes
  differ); `round_five_terms_are_the_references_tables` holds v31's leak at tenor 48, 50 and 52.
  On the reference: `RoundSeven` in `test_winds_modal.py` (the round's switches at their old
  values render v27 to the bit; the colour moves 0.40 of what the whole law moves it).
- Round 8: `v34s_breath_settles_on_the_level_only_and_not_at_pp` holds the level's breath
  dipping by the settle's weight after the tongue and back within 5e-3 later, the colour's
  breath to the bit with the settle on and off, and pp to the bit;
  `a_note_after_rest_is_a_new_units_note_to_the_bit` plays a note tongued shut, rests, and
  holds the next note to a new unit's, three pairs of notes;
  `round_four_terms_follow_the_register_and_the_dynamic` and
  `round_five_terms_are_the_references_tables` hold v35's push (2.0 at every dynamic), the
  alto's accent at mf, and the noise and leak points v35 moved. On the reference: `RoundEight`
  in `test_winds_modal.py` (v31's switches render v31 to the bit; the vents move the second
  register and not the first; the neck's vent from 67 on the tenor and not at 66; the settle
  on the level only, none at pp).
- Round 9: `v36s_onset_colour_darkens_the_mf_onset_only` holds `Tick::oc` at −A e^(−t/τ) from
  the release within 1e-12 at mf, 0 at pp and ff, and the level's and the colour's breath to
  the bit with it on and off; `v34s_breath_settles_on_the_level_only_and_the_tenor_not_at_pp`
  reads the per-instrument table (the alto's pp settles, the tenor's not, to the bit). On the
  reference: `RoundNine` (v36 with the onset colour off and v35's settle renders v35 to the
  bit; the onset darkens at 55–80 ms by more than 1.5 dB and the held note moves under 0.05).
- Round 10: `v37s_the_colour_law_rises_without_overshoot` holds the attack's 8 Hz breath under
  its held value and never falling at any tick, the 30 Hz one still Butterworth (over 2 %),
  and `Biquad::crit` at unit DC gain and −3 dB (within 0.002) at `LAW_HI`. On the reference:
  `RoundTen` (v37 with `law_crit` off renders v36 to the bit; the law's step never overshoots
  where v36's does by 3 %; v38's offsets and their null).
- Round 11: `v39s_the_mf_note_blooms_then_relaxes` holds the bloom table's shape (mf only), the
  level's and the colour's breath at (1 + share × weight) of the unbloomed player's within
  1e-12, the bits equal where the weight is zero and after t2, and the loop's inputs untouched;
  with the table at zero the golden renders DSP 32's hashes. On the reference: `RoundEleven`
  (the bloom's shape, and v39 with the bloom off renders v37 to the bit).
- Round 12: `a_start_never_blends_two_registers_scales` walks every note of both instruments
  every 0.05 of a dynamic: where the neighbours' scales are within 5 % (or on an anchor) the start
  is the blend to the bit; between two registers it is the nearer anchor's scale with the level
  on the loudness law; one such pair in the table (19 places). `v40s_b_flat_2_loud_breath_sits_under_the_near_octave_reed`
  holds tenor 46 f and ff under 0.53. On the reference: `RoundTwelve` (v40 differs from v39 by
  the floor alone and renders tenor 50 ff to the bit; the floor fails a −5 dB balance at B♭2 and
  passes it elsewhere; B♭2 ff's search leaves the near-octave breath).
- Round 13: `v41s_tenor_calibration_holds_below_178_hz_and_its_turbulence_follows_the_level`
  holds the tenor's curve flat below its 178 Hz point, the alto's rows as v19's and the turbulence
  at its knots; `v41s_tenor_b_flat_2_carries_its_fundamental_as_its_takes_do` renders tenor 46 mf
  and ff through the voice and holds the fundamental's share between −18 and −8 dB re the whole,
  on its pitch and octave. On the reference: `RoundThirteen` (v41 differs from v40 by the
  calibration and the turbulence alone; tenor notes over 53 move under 200 Hz only, by less than
  −25 dB; the alto renders to the bit; B♭2 mf's share −6 dB or over at v40, between −18 and −8 at
  v41).
- Round 15: `v47s_reed_follows_the_lip_and_its_breath_holds_the_palm_keys` holds each note's reed
  at the table's ends (the resonance, q_r twice the foam lip's, the flow shrinking up the range),
  the alto's calibration held under 224 Hz, v41's turbulence and the palm keys' offsets;
  `the_loop_and_the_decimation_reproduce_the_python_within_1e_9` runs with v45's reed and flow;
  `a_start_never_blends_two_registers_scales` counts the new table's 78 places;
  `a_note_after_rest_is_a_new_units_note_to_the_bit` held the tongue-stop's rule (it failed
  without it). On the reference: `RoundFifteen` (the reed's table and cavity, the calibration's
  holds, B♭4 mf over its lower mode, B♭2's h7) and `RoundFourteen` (v41's trials off).
- Round 22: `v52s_tenor_partials_take_their_register_curve_and_its_air_their_level` holds the curves
  per register (the tenor's span 50–55, none on the alto), the comb (1 on each partial, under 1e-12
  half way) and the air and onset terms (none on the alto, B♭4 mf's refit). At v47's data the new
  code renders DSP 36's goldens to the bit. On the reference: `RoundSeventeen` to `RoundTwentyOne`.
