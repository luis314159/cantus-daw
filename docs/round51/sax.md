# Round 51 — sax: Calamus, the saxophone in the engine

Branch `r51/sax`. The decision is ADR 0193 and the plan `docs/winds/port-plan.md`. The
reference is `tools/soundlab/subjects/winds-sax/modal_sax.py` v15. Schema 107.

## What a user gets

- **Calamus** in the instrument picker, under *Other instruments*: an **alto** or a **tenor**
  saxophone, modelled. It is the reference's reed loop on the bore's computed modes, radiated
  through the bell, and played by the reference's player.
- **One reed.** A new note tongues the last one shut, and its tail rings out. A key outside the
  range is moved by octaves into it, and the display says so.
- **Velocity is the dynamic**: pp at 32, mf at 64, ff at 112. Or a breath controller (CC2) or
  the expression pedal (CC11) moves it continuously (*Dynamic from*).
- **Controls**:
  - *Air* («Aire», 0–12 dB);
  - *Vibrato* (0–40 cents) and its rate (3–7 Hz);
  - *Bend range*, *Transpose*, *Fine*, *Seed*, *Gain*.

  Each one at its default changes no sample.
- **Four factory presets**: *Alto, plain*, *Alto ballad*, *Tenor, plain*, *Smoky tenor*.
- **The editor** is a plain kit panel. Its display shows the note, the instrument, the dynamic
  and the range. Its face is a placeholder, brushed brass and pearl. The seam for the design
  round's scene is `views::inst::calamus::scene`.
- **The credit** for the CC BY recordings the colour and the levels were measured from is in
  *Help ▸ About* and in THIRD-PARTY-NOTICES.

## Where it is

| Crate | What |
|---|---|
| `cantus-dsp` | `calamus.rs` and its parts: `_reed` (loop, decimator), `_bore` (tables, FFT, radiation), `_player`, `_noise`, `_voice`, `_resample`, `_unit`, `_unsw` (the UNSW constants alone), the generated `_data.rs`, `_rad.bin`, `_tuning.rs`; tests `_tests`, `_tests_engine`, `_golden_tests`; `examples/calamus_render.rs` |
| `cantus-core` | `inst/calamus.rs` (`InstrumentKind::Reed`, its parameters) |
| `cantus-engine` | `inst/calamus.rs` (the unit), `listen_fork.rs` (800 KB); tests `inst_calamus`, `calamus_image`, `rt_memory`'s Calamus case, the contract's `per_kind` |
| `cantus-project` | schema 107, `migrate_106_to_107`, `fixtures/v107.cantus`, `schema_107_keeps_the_saxophone` |
| `cantus-ui` | `views/inst/calamus.rs`, `kit/skin/calamus.rs`, the picker, the choices' words, `locales/areas/calamus.{en,es}.txt`, About's credit; test `calamus_e2e` |
| `cantus-ai`, `cantus-bench` | the catalogue's entry, the bench's name |
| `tools/soundlab/subjects/winds-sax/port/` | `emit_calamus.py`, `loop_ref.py`, `tune_calamus.py`, `calamus_tuning_rs.py`, `gate_calamus.py` |
| `xtask` | the notices' paragraph |

## The Rust voice against the Python

| What | How it was measured | Result |
|---|---|---|
| The reed loop and the decimation | the same inputs (`port/loop_ref.py`: closed-form pressure, embouchure, noise, tongue and detune; alto 61), Rust against `modal_sax.loop` + `resample_poly` | worst difference **2.0e-13** (on a peak of 0.30) |
| The moving tilt | the shelf ladder against the 7 octave bands per note | 0.02 dB at ±1 dB/oct, ≤ 0.18 dB at ±3, 0.8 at −6, 2.5–4.4 dB at −10 (the attack's and the release's extremes) |
| The radiation | the FIR truncated to 4 096 taps against 8 192 | refused: band errors up to 2.6 dB; 8 192 kept |
| The listening set, reading by reading | `lab.py listen`'s readings of each Rust render against the Python render of the same note (JNDs; one seed each, numpy's and ours) | 01 alto A♭4 ff 0.12 · 02 alto C♯4 mf 0.28 · 03 alto C♯4 pp 0.26 · 07 alto A♭4 ff vibrato 0.25 median JND. 04 and 05 see G8 below |

## G8: the note in its octave

The engine seeds every note's noise anew (`note_seed`: the instance's seed, the key, the
note's id). The reference instead searches its breath on each render's own seed and
re-renders until the note holds. That difference is this round's main finding.

| Table | Ladder (36 core notes × pp/mf/ff, plus p and f) | Result |
|---|---|---|
| First table, tuned on one seed | 3 s held, the key as seed | 33 of 36 core pass: alto 73 pp and tenor 70 pp (the reference fails both), plus tenor 70 mf. 56 of 60 overall |
| Same table, the listening set at its takes' lengths and seed 0 | `lab.py listen`'s gate | 04 alto A♭3 ff and 05 tenor D3 f **play the octave above**. A probe at 8 s: alto 56 ff jumped on 6 seeds of 8, tenor 50 f on 4 |
| Second table: 6 more seeds held for 8 s, dead entries repaired from a neighbour dynamic | 4 seeds × 8 s | 30 of 36 core pass; 48 of 60 overall. Still failing: alto 56 ff, alto 78 pp, tenor 46 pp, tenor 70 pp/mf/ff. The probability of a jump is lower but not zero |
| Second table plus the register guard | `a_low_loud_note_holds_its_octave_on_every_seed` (8 seeds × 8 s), `the_guard_stays_out_of_notes_that_hold`, the guard's unit tests | **written and committed, not yet built**: the machine's C: floor stopped every build (see *What is left*) |

The second table's UNSW entries:
- 273 of 320 hold on every seed;
- 25 hold by borrowing the nearest dynamic's breath;
- 16 hold on 1–5 seeds of 6, mostly at the lowest notes: alto 49, tenor 44 and 45;
- 6 hold at no breath: **tenor E♭5 (75) at every dynamic**, and alto 77 f.

The fallback source is worse: 56 failing.

The breath scale the robust table chooses is lower on the low loud notes (tenor 50 ff ×0.88,
alto 49 ff ×0.82). That slows their attack: tenor 50 f now rises in 136 ms, against the
Python's 62 ms. G9 has to be read again on the final table.

## Tests run (Windows)

- `cantus-dsp --lib calamus`: 12/12 pass on the first table:
  - pitch and octave on both instruments and at 44.1 kHz;
  - block size to the bit;
  - every control null at its default;
  - velocity soft to loud, the fold, the rest, tonguing;
  - the loop against the Python within 1e-9 (measured 2.0e-13).
- `cantus-engine`, all passing:
  - `inst_calamus`: 6;
  - `calamus_image`: 1. A unit's fork holds 794 KB at 48 kHz, 858 KB at 44.1 and 96 kHz; the shared tables 20.6 MB; `approx_bytes` 800;
  - `rt_memory::calamus_never_allocates_on_the_audio_thread`, serial and on the pool;
  - `inst_contract`: 59, Calamus in `per_kind`, `ALL` 13;
  - `note_step`, `tuning_instruments`, `listen`, `render_from_bar`.
- `cantus-project`: every test, including `schema_107_keeps_the_saxophone`. The newest-fixture tests moved to v107.
- Headroom: the loud line peaks at −4.0 dBFS on the alto and −6.3 on the tenor.

## What is left, in order

1. **Build `cantus-dsp`** and run the register guard's tests:
   - `calamus::guard::tests`;
   - `tests_engine::a_low_loud_note_holds_its_octave_on_every_seed`;
   - `tests_engine::the_guard_stays_out_of_notes_that_hold`;
   - the other twelve again.
2. **Rebuild the `calamus_render` example and run `gate_calamus.py`** with `--seeds 4` (8 s, no `--table`, so it reads the shipped table and the guard). If the guard holds the ladder, re-tune with it (`tune_calamus.py`, about 35 minutes) so the breath scales need not drop and the attacks come back (G9). Then commit the table.
3. **The golden** (`calamus_golden_tests.rs`): its hashes are 0 now and must be blessed on the final voice, with `DSP_VERSION` 26 and its row in `lib.rs`.
4. **The named UI tests**:
   - `calamus_e2e`, `inst_faces`, `inst_shell`;
   - the lib's `i18n::` and `kit::skin::instruments::`;
   - `instruments_narrow_e2e`.

   None of them has run yet; the UI was only `cargo check`ed.
5. **Clippy** on `cantus-dsp`, `cantus-engine`, `cantus-ui`, `cantus-project`.
6. **The CPU per voice**: `inst_calamus::one_voice_costs_no_more_than_twice_a_bowed_cello_s` was written but not run on a quiet machine; the plan's 1.5 % has to be measured.
7. **`cargo run -p xtask -- notices`** to regenerate THIRD-PARTY-NOTICES with the Calamus paragraph.
8. **The Rust listening set for the owner**: `gate_calamus.py` writes the six notes, 24-bit at −23 LUFS, to `F:\projects\winds-analysis\escucha-rust\`. The set there now is from the second table without the guard, and 04 plays the octave above; render it again after steps 1–2.
9. Not this pass:
   - the tenor's E♭5 (75), which no breath holds;
   - legato, growl, subtone, the altissimo;
   - the design round's face and scene.

## Verified only by measurement

Nothing here has been judged by ear. The owner has not heard a Rust render.
