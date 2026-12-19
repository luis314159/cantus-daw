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
| The reed loop and the decimation | the same inputs (`port/loop_ref.py`: closed-form pressure, embouchure, noise, tongue and detune; alto 61), Rust against `modal_sax.loop` + `resample_poly` | worst difference **2.0e-13** (on a peak of 0.30) with the reference's summation order; the shipped loop sums the modes in four lanes (CPU), held by the test to 1e-9 |
| The moving tilt | the shelf ladder against the 7 octave bands per note | 0.02 dB at ±1 dB/oct, ≤ 0.18 dB at ±3, 0.8 at −6, 2.5–4.4 dB at −10 (the attack's and the release's extremes) |
| The radiation | the FIR truncated to 4 096 taps against 8 192 | refused: band errors up to 2.6 dB; 8 192 kept |
| The listening set, reading by reading | `lab.py listen`'s readings of each Rust render against the Python render of the same note (JNDs; one seed each, numpy's and ours), final table | 01 alto A♭4 ff 0.12 · 02 alto C♯4 mf 0.28 · 03 alto C♯4 pp 0.22 · 04 alto A♭3 ff 0.47 · 05 tenor D3 f 0.23 · 07 alto A♭4 ff vibrato 0.25 median JND |

## G8: the note in its octave

The engine seeds every note's noise anew (`note_seed`: the instance's seed, the key, the
note's id). The reference instead searches its breath on each render's own seed and
re-renders until the note holds. That difference is this round's main finding.

| Table and voice | Ladder (36 core notes × pp/mf/ff, plus p and f) | Result |
|---|---|---|
| First table, tuned on one seed | 3 s held, the key as seed | 33 of 36 core: alto 73 pp and tenor 70 pp (the reference fails both), plus tenor 70 mf. 56 of 60. A probe at 8 s: alto 56 ff jumped on 6 seeds of 8, tenor 50 f on 4 |
| Second table: 6 more seeds held for 8 s, dead entries repaired from a neighbour dynamic | 4 seeds × 8 s | 30 of 36 core, 48 of 60 |
| Second table and the register guard (dip 0.8, no cap) | probe | alto 56 ff saved where it jumps once; **tenor 46 mf/ff pushed to the octave**: their fundamental fades slowly on its own (−10 dB of odd harmonics by 8 s), and the guard dipped them 24 times (−31 dB). Hence the cap: two acts a note |
| Re-tuned with the guard, 6 seeds | 4 seeds × 8 s; and the core ladder on 16 seeds | 30 of 36 core. Over 16 seeds: 19 jumps in 576 notes, on alto 56 ff (3/16, both acts spent), tenor 46 pp (1/16), tenor 70 pp/mf/ff (6, 6 and 3 of 16: a wander between 0.41, 0.61, 0.82 and 1.03 × the note that the guard never sees) |
| Re-tuned on 16 seeds, the scale fine-tuned over 8 s | 4 seeds × 8 s | 33 of 36 core: alto 56 ff (seed 0), alto 78 pp (+3.6 ct), tenor 46 pp (seed 1) |
| A sweep of the guard's shape on the hard notes (alto 56 f/ff, tenor 46 pp/mf/ff, tenor 50 f/ff), 16 seeds | dip 0.8 / 0.7 / 0.7 + 80 ms hold / 0.6 + 80 ms / 0.7 + 80 ms, 4 acts | 5 / **0** / 4 / 0 / 29 jumps in 112. Dip 0.7 with 30 ms and 2 acts: the core ladder on 16 seeds, **0 jumps in 576** |
| **Shipped**: dip 0.7, re-tuned on 16 seeds, the scale on the mean pitch of 3 seeds | 4 seeds × 8 s (`gate_calamus.py --seeds 4`; the tuner's seeds are 1001…16016, the gate's 0…3) | **36 of 36 core, 60 of 60** |

The pitch of a soft high note moves a few cents from seed to seed: alto 78 pp read −0.2 … +3.6
cents over eight seeds, while the gate asks 3 cents of each. So the tuner now sets the scale on
the mean of three seeds. The reference never meets this, because it varispeeds each render onto
its note afterwards (`baselines.varispeed`), which an instrument cannot do.

The shipped table's UNSW entries:
- 269 of 320 hold on all 16 seeds;
- 26 hold by borrowing a neighbour's breath (tenor 70 pp, p and mf take ff's);
- 13 hold on some seeds only, all off the ladder: alto 49, 50, 72, 73 p, 76 f, 77; tenor 45, 67, 70 f;
- 12 hold at no breath: **tenor E♭5 (75) and tenor B♭2 (44) at every dynamic**, and alto 77 f/ff.

The fallback source is tuned on 6 seeds with the 0.8 dip (table 3) and was not re-tuned: 72
entries fail there. It ships only if the UNSW constants have to go (ADR 0193).

An observation, not a change: the top register's entries (alto 77–80, tenor 73–74, 29 of
them) sound with the modes scaled about ×1.7, which means the reed is on a lower mode of a
scaled bore. Every table so far has done this. It comes from the reference's own search
(`baselines._tuned`, the same in `modal_sax.render`), so the port keeps it. Whether those notes
sound right is a question for the ear.

## G9: the attack

| Note | Rust rise | Python | The takes' slowest | Gate (rise > 1.5 × slowest and > slowest + 20 ms) |
|---|---|---|---|---|
| 01 alto A♭4 ff | 48 ms | 58 ms | — | pass |
| 02 alto C♯4 mf | 62 ms | 44 ms | — | pass |
| 03 alto C♯4 pp | 80 ms | 74 ms | — | pass |
| 04 alto A♭3 ff | 38 ms | 74 ms | — | pass |
| **05 tenor D3 f** | **136 ms** | **62 ms** | 74 ms | **fails** (limit 111 ms) |
| 07 alto A♭4 ff, vibrato | 58 ms | 82 ms | — | pass |

**Tenor 50 f is the one gap, and it is a trade with G8.** At the reference's breath (×1.0)
it rises in 60–88 ms, but its fundamental fades into the octave over about 2 s on 3 seeds of
4. That fade is slow, not a jump, so the guard can only delay it (with or without the guard
it has left its octave by 0.3–0.5 s on those seeds). The lowest breath that holds it on 16 seeds is ×0.94,
and the rise grows with the drop: ×0.97 gives 72–106 ms, ×0.94 gives 78–144, ×0.91 gives
94–152. The Python's 62 ms is its search's lucky seed at ×1.0.

The way out is to keep the reference's breath for the attack and settle to the table's
breath after it: a pressure accent at the tongue's release, which players use anyway. It is
not built. It means a change to the player's envelope, a re-tune with it, and the gates
again.

## CPU per voice

| Measure | Result |
|---|---|
| `inst_calamus::one_voice_costs_no_more_than_twice_a_bowed_cello_s` (the unit, 256-frame blocks, best of 5, Arcus's cello timed beside it) | Five runs: Calamus 479–697 ns/frame = **2.3–3.4 % of a core** at 48 kHz; Arcus 231–287 ns/frame = 1.1–1.4 %; **ratio 2.08–2.55**. It asks ≤ 2: it failed four runs of five and passed one, so it sits on its limit and is flaky as it stands |
| The example, 30 s held notes (`calamus_render`, 64-frame blocks, best of 5) | alto 61 mf 2.7 %, alto 56 ff 3.0 %, tenor 50 f 3.1 % (3.3 % at 44.1 kHz with the resampler), alto 68 ff with vibrato and «Aire» 3.0 % |

**The plan's 1.5 % is missed by about ×1.8.** Both measures were taken while another session's
release builds were running, so the absolute figures are high; the ratio to Arcus is the
steadier number, and it is over too, though not by much. The reed's modes are now summed in four lanes (one pass
fewer, the additions side by side), which changed the bits, not visibly the time. The
radiation is Aula's non-uniform convolver, so the bulk is most likely the reed loop at 96 kHz
over up to 40 modes. That is a guess: no profile has been taken. The test is left as written, not loosened. Until
the voice is cut, it fails more often than it passes (`docs/RELEASING.md` L12: it must not
be quarantined either).

## Tests run (Windows)

- `cantus-dsp --lib calamus`: **17/17** on the final voice and table:
  - pitch and octave on both instruments and at 44.1 kHz;
  - block size to the bit, every control null at its default;
  - velocity soft to loud, the fold, the rest, tonguing;
  - the loop against the Python within 1e-9;
  - the guard: its two unit tests, alto 56 ff in its octave on 8 seeds at 8.6 s with block
    sizes 1/37/512 equal where it acts, and the guard out of notes that hold;
  - the golden (`DSP_VERSION` 26): alto `0xce501f315a1b8dc5`, tenor `0xf617f49ecf51c4d1`.
- `cantus-engine`:
  - `inst_calamus`: 6 of 7 steady; the CPU test failed 4 runs of 5 (above);
  - `calamus_image`: a unit's fork 794 KB at 48 kHz, 858 KB at 44.1 and 96 kHz; the shared tables 20.6 MB;
  - `rt_memory::calamus_never_allocates_on_the_audio_thread`;
  - `inst_contract` 59/59 on the final voice (Calamus in `per_kind`, `ALL` 13); `note_step`, `tuning_instruments`, `listen`, `render_from_bar` before this pass.
- `cantus-project`: every test, including `schema_107_keeps_the_saxophone`.
- `cantus-ui`, the named tests only:
  - `calamus_e2e` 2/2 on the final table (through `CantusApp::assemble`: the picker in both languages, the alto C♯4 and the tenor preset's D3 at pitch and in their octave);
  - `inst_faces` 2/2, `inst_shell` 3/3;
  - `instruments_narrow_e2e` 1/1, after short forms for four labels that were cut (Vibrato rate, Bend range, Transpose, Afinación fina);
  - `i18n::` 7/7;
  - `kit::skin::instruments::` 4/4, after the accent on light themes went to L 0.24 (it read 3.8–4.4:1 on six paper themes).
- Clippy with `-D warnings` on `cantus-core`, `-dsp`, `-engine`, `-project`, `-ui`, `-ai`, `-bench` and `xtask`, all targets: clean.
- `cargo run -p xtask -- notices`: THIRD-PARTY-NOTICES regenerated with the Calamus paragraph.
- Headroom: the loud line peaks at −4.0 dBFS on the alto and −6.3 on the tenor.

Not run here: the Linux check (`tools/wsl/check.sh`), the integrator's.

## The Rust listening set

`F:\projects\winds-analysis\escucha-rust\`: the six notes from the final voice and table,
seed 0, at their takes' held lengths, 24-bit, 48 kHz, −23.0 LUFS (peaks −11.8 … −16.1 dBFS):
01 alto A♭4 ff, 02 alto C♯4 mf, 03 alto C♯4 pp, 04 alto A♭3 ff (in its octave now), 05 tenor
D3 f (its attack slower than the takes'), 07 alto A♭4 ff with vibrato.

## What is left, in order

1. **G9 on tenor 50 f**: the attack accent (the reference's breath through the attack, the
   table's after it), a re-tune with it, the gates again.
2. **CPU**: a profile of one voice, then the cut. The candidates are the reed's modes above
   the voicing's ceiling, the loop's rate, and wider vectors. Then
   `one_voice_costs_no_more_than_twice_a_bowed_cello_s` should pass and the plan's 1.5 % be
   measured on a quiet machine.
3. The fallback source re-tuned with the 0.7 guard (it is the standby, tuned with 0.8 on 6 seeds).
4. The Linux check, at integration.
5. Not this pass:
   - tenor E♭5 (75) and B♭2 (44), which no breath holds;
   - legato, growl, subtone, the altissimo;
   - the design round's face and scene.

## Verified only by measurement

Nothing here has been judged by ear. The owner has not yet heard a Rust render. The octave,
the pitch, the attack and the distance to the Python are the estimators' readings. The CPU
figures were taken on a busy machine.
