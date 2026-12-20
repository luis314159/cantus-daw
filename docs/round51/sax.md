# Round 51 — sax: Halitus, the saxophone in the engine

Branch `r51/sax`. The decision is ADR 0193 and the plan `docs/winds/port-plan.md`. The
reference is `tools/soundlab/subjects/winds-sax/modal_sax.py` v27 since round 5 (v15 at first,
v20 in round 4; the round-4 and round-5 sections below). Schema 107. `DSP_VERSION` 27.

The instrument was built as **Calamus** («the reed»). On 2026-12-19 the owner named it
**Halitus** («aliento», breath), and every file, type, key and tool was renamed with no sample
changed (the golden's hashes are the same). Commits, logs and work folders made before then
still say Calamus: `calamus_render`, `gate_calamus.py`, `tune_calamus.py` are now `halitus_*`.

## What a user gets

- **Halitus** in the instrument picker, under *Other instruments*: an **alto** or a **tenor**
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
  round's scene is `views::inst::halitus::scene`.
- **The credit** for the CC BY recordings the colour and the levels were measured from is in
  *Help ▸ About* and in THIRD-PARTY-NOTICES.

## Where it is

| Crate | What |
|---|---|
| `cantus-dsp` | `halitus.rs` and its parts: `_reed` (loop, decimator), `_bore` (tables, FFT, radiation, release), `_player`, `_noise`, `_voice`, `_resample`, `_unit`, the generated `_data.rs`, `_rad.bin`, `_tuning.rs`; tests `_tests`, `_tests_engine`, `_golden_tests`; `examples/halitus_render.rs`, `examples/halitus_profile.rs` (`_unsw.rs` was removed in round 5) |
| `cantus-core` | `inst/halitus.rs` (`InstrumentKind::Reed`, its parameters) |
| `cantus-engine` | `inst/halitus.rs` (the unit), `listen_fork.rs` (800 KB); tests `inst_halitus`, `halitus_image`, `rt_memory`'s Halitus case, the contract's `per_kind` |
| `cantus-project` | schema 107, `migrate_106_to_107`, `fixtures/v107.cantus`, `schema_107_keeps_the_saxophone` |
| `cantus-ui` | `views/inst/halitus.rs`, `kit/skin/halitus.rs`, the picker, the choices' words, `locales/areas/halitus.{en,es}.txt`, About's credit; test `halitus_e2e` |
| `cantus-ai`, `cantus-bench` | the catalogue's entry, the bench's name |
| `tools/soundlab/subjects/winds-sax/port/` | `emit_halitus.py`, `loop_ref.py`, `tune_halitus.py`, `halitus_tuning_rs.py`, `gate_halitus.py` |
| `xtask` | the notices' paragraph |

## Round 4: v16–v20 in the engine (2026-12-19/20)

The owner heard the engine's renders (`DSP_VERSION` 26, v15 in Rust) beside the real takes and
asked for more sound: «más aeroso, menos cuerpo, más agudo y plano», and 04's real attack «más
de golpe». winds/w0 answered with v16–v20 (`docs/winds/analysis.md` §9, port plan §8); on his
word «Has las mejoras que consideras necesarias» they are in the engine without waiting for his
ear. The reference files came over unchanged from w0 at 80f9dca45 (`modal_sax.py`,
`modal_sax_eq-v19.json`, the listener's round-4 cues in `battery.py`).

| Step | In the engine | Where |
|---|---|---|
| v16 | the shimmer stage removed; jitter 0.2 cents; the alto's f/ff turbulence −6 dB from MIDI 66 up, none at 61, straight between, interpolated over the continuous dynamic | `halitus_voice.rs`, `player::Articulation`, `data::NOISE_TRIM` |
| v17 | the breath's wander 0.5 % and the pitch's wander through 3 Hz (the same Butterworth twice, causal); the embouchure's 6 % to 20 Hz | `halitus_player.rs` (`lp_g`, `lp_c`) |
| v18 | the tongue's push on the reed's forcing (`g + push` in the reed, not in the flow), 2.0 at f/ff, let go with the tongue's 4 ms opening; the alto's low accent (+3 dB, 50 ms, full to MIDI 58, gone by 61, f/ff), its smoothed shape tabled once per instrument | `halitus_reed.rs` (`step`'s new argument), `halitus_bore.rs` (`Breath::accent`), `data::TONGUE_PUSH`, `data::ACCENT_LOW` |
| v19 | the UNSW source's calibration is v19's (only the alto's loud class moved); the fallback keeps v12's | `emit_halitus.py`, `data::ALTO_EQ` |
| v20 | a drift on the breath the level and the colour follow: unit-deviation noise under 0.15 Hz (the Butterworth twice) drawn at 100 Hz and interpolated, 0.25 dB, not on the loop's pressure | `halitus_player.rs` (`drift`), `noise::BandNoise::slow` |

The loop reference (`port/loop_ref.py`) now feeds the push: the Rust loop and decimation still
equal the Python within 1e-9. New tests: `round_four_terms_follow_the_register_and_the_dynamic`
and `the_drift_is_slow_and_of_unit_deviation`.

## Round 5: v21–v27 in the engine (2026-12-20)

While round 4 was being ported, winds/w0 finished round 5 on v20 (w0 at aa5f4db81,
`docs/winds/analysis.md` §10, port plan §8.1–8.2). The coordinator asked for it in the same
port, so the engine takes one `DSP_VERSION` (27) and one golden change for v16–v27. The
reference files came over unchanged from w0 (`modal_sax.py` with `LATEST = "v27"`, `listen.py`,
`battery.py` with the listener's DRY gate, `rel_iowa.py`, `relfit.py`, their tests).

| Step | In the engine | Where |
|---|---|---|
| v21 | the mouth pressure's offset per note on the dynamic's gamma (alto 73/78 at pp and mf), inside the tuned scale | `voice::by_dynamic`, `NoteTerms::dgamma` |
| v22 | the turbulence per note (dB) on top of v16's trim; the jitter's depth times the same gain where it is a cut | `player::Articulation` (`trim_db`, `jitter`), `NoteTerms::noise_db` |
| v23 | the lip leak: two band-passed noises (0.1–0.8, 1–4 kHz) added to the output beside the note, each at a level per note re the held note's, riding the 30 Hz breath; the held level is the tuner's measurement (`held_db`), the band off at −100 dB or under; the search and the guard judge the note without it | `halitus_voice.rs` (`leak`, `set_leak`), `NoteTerms::leak_db`, `data::LEAK_BANDS` |
| v24 | the lip's and the breath's wander scaled per note; the colour's own wander (1/f to 20 Hz, and a 1 Hz slow part drawn at 100 Hz) added to the ladder's tilt and turned about the held note's power-weighted octave (the tuner's `piv`) so the level holds; the sag, −0.28 dB/s on the breath the level and colour follow, about the onset + 1.25 s, held from the note-off | `halitus_player.rs` (`colour`, `cslow`, `SAG_PIVOT`), `halitus_voice.rs` (`begin_tick`) |
| v25 | the bore's voicing per instrument from the free takes alone: top 1 025 / 760 Hz, first resonance +2.0 / +1.3 dB (alto / tenor). `halitus_unsw.rs`, `BoreSource`, the fallback's EQ (v12) and its tuning table are removed: one bore, one table | `data::VOICE_TOP`, `data::FIRST_DB`, `bore::modes` |
| v26 | not ported (the reference took it out in v27) | — |
| v27 | the release: `REL_IOWA_BREATH` per class, carried to −70 dB, smoothed per class at load, interpolated between classes; the loop let go 20 ms after; v10's taper removed | `bore::release_fade`, `Breath::release`, `data::REL_BREATH` |

The tuner (`tune_halitus.py`) now tunes one table: its search renders run with the sag and the
leak off (`sag=0 leak=0`, the example's new keys), the gamma it scales is the dynamic's with
v21's offset, and each entry carries the held note's level and pivot octave. The gate reads the
Python's v27 renders in `escucha5\`. The loop is unchanged (v26 was not ported), so
`halitus_loop_ref.bin` stands. New tests: `the_bore_is_voiced_by_v25s_free_constants_per_instrument`,
`round_five_terms_are_the_references_tables`, `the_release_follows_the_anechoic_takes_breath`,
`the_held_note_sags_about_its_pivot_and_holds_from_the_note_off`.

### What rounds 4 and 5 measure in the engine

**The listener** (`lab.py listen`'s cues, the battery of `battery-v20.json`; one seed per clip,
the gate's renders at −23 LUFS). «Motor before» is `DSP_VERSION` 26 (v15), «motor now» is 27
(v27), and the Python is v27's own render (`escucha5\`):

| Clip | Motor before (DSP 26) | Motor now (DSP 27) | Python v27 |
|---|---|---|---|
| 01 alto A♭4 ff | AIR at 0.2–1 (−43.7), 1–2 (−43.3), 2–4 kHz (−38.1); GRAIN 0.22 dB | passes | passes |
| 02 alto C♯4 mf | GRAIN 0.26 dB | passes | passes |
| 02 with «Aire» | not rendered | AIR 0.2–1 kHz −34.0, 4–8 kHz −39.6 | AIR 0.2–1 kHz −32.5 |
| 03 alto C♯4 pp | AIR 0.2–1 kHz −43.7; GRAIN 0.30 dB | passes | passes |
| 04 alto A♭3 ff | BLUNT: attack +2.1 dB over the steady | passes | passes |
| 05 tenor D3 f | ATTACK 136 ms; AIR 2–4 kHz −40.7; GRAIN 0.26 dB | DRY 1–2 kHz −49.6 (the takes ≥ −45.5) | passes |
| 07 alto A♭4 ff, vibrato | AIR at four bands | DRY 1–2 kHz −54.8, 2–4 kHz −50.1 | DRY −55.3 and −50.3: the same |

- 02 with «Aire» is the control at +9 dB, meant to be breathier than a take; the Python is too.
- **05's DRY is seed spread on an edge**, not the port. Over eight seeds the Rust reads medians
  −45.3 / −48.8 / −47.3 / −57.1 dB (0.2–1, 1–2, 2–4, 4–8 kHz), 1–2 kHz from −49.6 to −47.5; the
  Python over seeds 1–4 reads −45.4 / −48.5 / −46.4 / −56.7, two of its seeds −49.0 and −49.2 at
  1–2 kHz. The port agrees within about 1 dB.
- **07's DRY is the reference's own** (the same two bands within 0.5 dB).
- The port's distance per clip (median JND over the readings, Rust against Python v27): 01
  0.27, 02 1.35, 03 0.58, 04 0.43, 05 0.77, 07 0.37. 02's is the loudness and the release
  falls: on a 9 s note the sag and the slow drift leave the last second more than 1 dB under
  the steady window's mean on this seed (the Rust 4.11 sones, the Python 4.29), so the fall is
  counted from earlier in the note (2.2 s against 0.4 s). The tails themselves agree within
  about 1 dB from −7 dB to −64 dB.

**G8**, the ladder on the final table (8 s held, seeds 0–3): **36 of 36 core, 60 of 60**,
tenor B♭4 pp included (the reference fails it). The 16-seed hold on the core ladder (seeds
0–15, 8 s, the guard on): **2 jumps in 576**, tenor B♭2 (46) pp and mf, both on seed 8 with the
guard's two acts spent. The guard acted on tenor 46 ff (32 times, every note twice), tenor 50 ff
(17), tenor 46 pp and mf (2 each) and tenor 50 mf (1). Before the final re-tune of tenor 70 it
was 18 jumps, 16 of them tenor 70 pp.

**G9**: settled by v18's tongue. The Rust 05 rises in 52 ms at the gate's seed (the Python 30),
36–52 ms over seeds (the Python 26–70). Every clip passes.

**The tuning** (`tune_halitus.py`, 16 seeds × 8 s, the pitch on 3 seeds' mean, then repaired):

| Table | Hold on their own breath | Borrowed | Some seeds | None |
|---|---|---|---|---|
| Round 4, DSP 26's voice | 279 | 30 | 4 | 7 |
| Round 5, v27's voice | **285** | 18 | 7 | 10 |

- The 17 that fail: alto 74 p, 77 f, 78 mf (some seeds), 77 ff; tenor 44 pp/p/mf, 45 pp/p/mf
  (some), 67 p (some), 74 p, 75 at every dynamic.
- Alto 73 pp holds now (v21's breath offset).
- Tenor B♭4 (70) pp, p and mf hold on 16 seeds only at 1.27, 1.24 and 1.21 × the dynamic's
  breath (`--gammas`). The reference's own tries stop at 1.09; its search passes tenor 70 mf
  per seed at its own gamma (0.567, 0.551).

**CPU** on the v27 voice, on a quiet machine:
- `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, as written (Arcus's
  cello timed beside it), 30 runs in a row: **30 of 30**, Halitus 248–410 ns/frame (median
  252, 1.21 % of a core), ratio 1.02–1.78 (median 1.18; ≤ 2 asked). The first pass read
  260–263 ns/frame and 1.22–1.25.
- `halitus_profile` tenor D3 mf: 280.7 ns/frame (1.35 %), as in the first pass. The player
  and the guard cost 62 (with the shimmer they were 44; the colour wander, the leak's noises and the sag
  replace it), the loop 111 (the push), the convolver 119.5, the ladder 30.8.

**Tests** on the final table (Windows): `cantus-dsp --lib -- halitus aula` 40/40 (the golden
among them); `cantus-engine`: `inst_halitus` 7/7, `inst_contract` 59/59, `halitus_image` (a
unit's fork 804 KB at 48 kHz, 869 KB at 44.1 and 96 kHz; the shared tables 21.0 MB),
`rt_memory::halitus_never_allocates_on_the_audio_thread`; `cantus-ui`'s named tests:
`halitus_e2e` 2/2, `inst_faces` 2/2, `inst_shell` 3/3, `instruments_narrow_e2e` 1/1, `i18n::`
7/7, `kit::skin::instruments::` 4/4; clippy `-D warnings` on `cantus-dsp` and `cantus-engine`,
all targets. `cantus-project` was not re-run: it does not depend on the crates that changed,
and nothing in it changed since the first pass.

**The golden** moved completely, as the new noises must: the alto phrase −15.9 → −14.3 dBFS RMS
with a difference +3.1 dB re the old; the tenor line −15.6 → −15.1 dBFS with a difference −3.2
dB re the old. `DSP_VERSION` 27; alto `0x8d53c237085c33c1`, tenor `0xe70a6dbc5c4bbc55`.

## The Rust voice against the Python (first pass, v15, DSP 26)

| What | How it was measured | Result |
|---|---|---|
| The reed loop and the decimation | the same inputs (`port/loop_ref.py`: closed-form pressure, embouchure, noise, tongue and detune; alto 61), Rust against `modal_sax.loop` + `resample_poly` | worst difference **2.0e-13** (on a peak of 0.30) with the reference's summation order; the shipped loop sums the modes in four lanes (CPU), held by the test to 1e-9 |
| The moving tilt | the shelf ladder against the 7 octave bands per note | 0.02 dB at ±1 dB/oct, ≤ 0.18 dB at ±3, 0.8 at −6, 2.5–4.4 dB at −10 (the attack's and the release's extremes) |
| The radiation | the FIR truncated to 4 096 taps against 8 192 | refused: band errors up to 2.6 dB; 8 192 kept |
| The listening set, reading by reading | `lab.py listen`'s readings of each Rust render against the Python render of the same note (JNDs; one seed each, numpy's and ours), final table | 01 alto A♭4 ff 0.12 · 02 alto C♯4 mf 0.28 · 03 alto C♯4 pp 0.22 · 04 alto A♭3 ff 0.47 · 05 tenor D3 f 0.23 · 07 alto A♭4 ff vibrato 0.25 median JND |

## G8 in the first pass (v15, DSP 26)

Rounds 4 and 5's G8 is above; this is how the guard and the tuner came to be.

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
| Dip 0.7, re-tuned on 16 seeds, the scale on the mean pitch of 3 seeds | 4 seeds × 8 s (`gate_halitus.py --seeds 4`; the tuner's seeds are 1001…16016, the gate's 0…3) | 36 of 36 core, 60 of 60 |
| **DSP 26's table** on that pass's final voice (the CPU cuts below) | 4 seeds × 8 s; and the core ladder on 16 seeds × 8 s (`rates.py`, seeds 0–15) | **36 of 36 core, 60 of 60; 0 jumps in 576**. The guard acted on alto 56 ff (15 times in 16 notes), tenor 46 mf and ff (32 each, both acts every note), tenor 50 ff (7), tenor 46 pp (3) and alto 56 mf (1) |

The pitch of a soft high note moves a few cents from seed to seed: alto 78 pp read −0.2 … +3.6
cents over eight seeds, while the gate asks 3 cents of each. So the tuner now sets the scale on
the mean of three seeds. The reference never meets this, because it varispeeds each render onto
its note afterwards (`baselines.varispeed`), which an instrument cannot do.

DSP 26's table (the UNSW source, since removed):
- 269 of 320 hold on all 16 seeds;
- 26 hold by borrowing a neighbour's breath (tenor 70 pp, p and mf take ff's);
- 13 hold on some seeds only, all off the ladder: alto 49, 50, 72, 73 p, 76 f, 77; tenor 45, 67, 70 f;
- 12 hold at no breath: **tenor E♭5 (75) and tenor B♭2 (44) at every dynamic**, and alto 77 f/ff.

The fallback source was re-tuned like the UNSW one (the 0.7 guard, 16 seeds × 8 s, the scale
on 3 seeds' mean, then repaired). Round 5 removed both: v25's free constants voice one bore.
- 247 of 320 hold on all 16 seeds, and 15 more by borrowing a neighbour's breath;
- 17 hold on some seeds only;
- 41 hold at no breath: alto 75 and 76 (pp–mf), alto 79 f/ff, tenor 44, 45, 70, 71, 72 and
  75 at every dynamic, tenor 46 f.

Its first table passed 273 entries, but on the old test (6 seeds), so the two counts do not
compare. On the core ladder, tenor B♭2 (46) and B♭4 (70) at pp, mf and ff do not hold in the
fallback. The UNSW source holds both, and its entries are unchanged by this re-tune.

An observation, not a change: the top register's entries (alto 77–80, tenor 73–74, 29 of
them) sound with the modes scaled about ×1.7, which means the reed is on a lower mode of a
scaled bore. Every table so far has done this. It comes from the reference's own search
(`baselines._tuned`, the same in `modal_sax.render`), so the port keeps it. Whether those notes
sound right is a question for the ear.

## G9 in the first pass (v15, DSP 26)

v18's tongue settled it in round 5 (above); this was the gap before.

| Note | Rust rise | Python | The takes' slowest | Gate (rise > 1.5 × slowest and > slowest + 20 ms) |
|---|---|---|---|---|
| 01 alto A♭4 ff | 48 ms | 58 ms | — | pass |
| 02 alto C♯4 mf | 62 ms | 44 ms | — | pass |
| 03 alto C♯4 pp | 80 ms | 74 ms | — | pass |
| 04 alto A♭3 ff | 38 ms | 74 ms | — | pass |
| **05 tenor D3 f** | **136 ms** | **62 ms** | 74 ms | **fails** (limit 111 ms) |
| 07 alto A♭4 ff, vibrato | 58 ms | 82 ms | — | pass |

**Tenor 50 f is the one gap, and the Python has it too.** The gate reads one seed. Over the
same eight seed numbers (0–7, 2 s renders) the two rise alike (the noises match in
distribution, not in bits, so the same number is not the same take):

| Note | Rust, seeds 0–7 (median) | Python, seeds 0–7 (median) |
|---|---|---|
| alto A♭4 ff | 48–72 ms (53) | 46–58 ms (51) |
| alto C♯4 mf | 44–78 ms (60) | 44–58 ms (53) |
| alto C♯4 pp | 56–88 ms (75) | 50–88 ms (63) |
| alto A♭3 ff | 38–84 ms (46) | 46–64 ms (52) |
| **tenor D3 f** | **78–148 ms (120)** | **74–198 ms (117)** |
| alto A♭4 ff, vibrato | 54–284 ms (64) | 52–70 ms (61) |

The Python's own seed 0 rises in 136 ms and fails the same gate; four of its eight seeds
do (136, 198, 164, 160 ms). Its 62–70 ms in the listening set is its search's seed
(`1000·midi + Σ ord(dyn)`). Tenor D3 f rises slowly because its fundamental and its octave
compete through the attack: at seed 0 the fundamental leads at first, the octave
overtakes it from about 75 ms to 150 ms (f 5–7 dB under 2f), and the fundamental wins back
only by about 200 ms. The loudness reaches 80 % quickly and then creeps the last 20 % for
about 300 ms. A lower breath (the table's ×0.94, the lowest that holds the octave on 16
seeds) makes the creep a little slower. At ×1.0 the rise is not faster on seed 0 either
(186 ms, the guard acting).

The Rust alto A♭4 ff with vibrato reaches 284 ms on one seed. That is a loudness swell at
0.4–0.55 s, with the note in its octave all the time (f 6–8 dB over 2f). The gate's seed
reads 54 ms.

**The breath accent was built and measured, and taken out.** It blew the reference's
breath through the attack where the table's is lower: held 60 ms, then a raised cosine to
the table's over 150 ms (other shapes were tried, from 20/30 ms to 250/400 ms).
- On tenor D3 f the extra breath starts the octave sooner. The guard pulls it back, and
  seed 0 rises in 190 ms instead of 144.
- On D3 ff it puts three seeds of four in the octave.
- Only tenor B♭2 p gains (384 ms → 150).

It does not help the low notes as a whole, and no table entry needs it for G9, so the
voice does not carry it (`1bddf2402` holds it, measured).

## CPU per voice (first pass)

`cargo run -p cantus-dsp --release --example halitus_profile` times the whole voice. It then
times each stage alone on the same note's own signals, best of five over 10 s:

| Stage, tenor D3 mf (ns per output frame) | Before | After | What was done |
|---|---|---|---|
| The radiation (Aula's convolver, 8 192 taps) | 254 | 115 | A mono path, `Convolver::process_mono`. The right side's head, spectra and products are not computed (Halitus fed it zeros and threw its output away). The left head is summed in eight lanes, and the left products run over slices (no bounds checks) |
| The reed loop, 28 modes at 96 kHz | 106 | 84–89 | The lanes over exact fours (no bounds checks). The next sample's first pass is done in this one's second (the same bits) |
| The tilt ladder, 15 shelves | 86 | 28 | Two `powf` a shelf on every tick became one `exp2` |
| The decimator | 19 | 5 | Folded as the half-band it is: 10 products and the centre instead of 41 |
| The player, the guard, the shimmer | 46 | 44 | — |
| **The whole voice** | **510 (2.45 %)** | **281 (1.35 %)** | |

Alto C♯4 mf went from 459 to about 265 ns per frame.

| `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s` (the unit, alto C♯4, 256-frame blocks, best of 5, Arcus's cello timed beside it) | Before | Now |
|---|---|---|
| Halitus | 479–697 ns/frame (2.3–3.4 %), on a busy machine | **260–263 ns/frame (1.25–1.26 % of a core)** |
| Arcus's cello | 231–287 ns/frame | 210–211 ns/frame |
| Ratio (≤ 2 asked) | 2.08–2.55: failed 4 runs of 5 | **1.24–1.25: 5 of 5**; then 30 runs in a row: 30 of 30, ratio 1.22–1.25 |

The "now" runs were taken when no cargo, rustc or renderer was running (checked before each
run). The test is as written. **The plan's 1.5 % is met:** 1.25 % for the unit, 1.35 % for the
bare voice in the profile at tenor D3.

Things measured and left as they are:
- The radiation's responses are long. Alto F♯3 pp (MIDI 54) keeps energy only 2.5 dB under the whole
  past 1 024 taps (−10.7 dB past 4 096), so they are not shortened.
- Taking the modes' sums off the sample's chain (algebraically: Σ pn = du·Σ b0 − Σ past)
  gained nothing and was not kept.
- The modes' retuning, one `tan` per mode per tick, is 18 ns.

The size of the change: the gate's six listening renders, against the same requests from the
voice before it, differ by at most −133.8 dB re their peak (RMS −150 dB). That is f32
rounding. The golden was re-blessed, and `DSP_VERSION` stays 26 because it has not shipped.

## Tests run in the first pass (Windows)

- `cantus-dsp --lib -- halitus aula`: **35/35** on the final voice, Aula's 18 tests among them,
  and the new `aula_conv::tests::the_mono_path_is_the_left_side_with_a_silent_right`.
  The Halitus tests:
  - pitch and octave on both instruments and at 44.1 kHz;
  - block size to the bit, every control null at its default;
  - velocity soft to loud, the fold, the rest, tonguing;
  - the loop against the Python within 1e-9;
  - the guard: its two unit tests, alto 56 ff in its octave on 8 seeds at 8.6 s with block
    sizes 1/37/512 equal where it acts, and the guard out of notes that hold;
  - the golden (`DSP_VERSION` 26), re-blessed for the CPU cuts: alto `0x28bad8148546473d`,
    tenor `0x1381c3a1d907b7fd`.
- `cantus-engine`:
  - `inst_halitus`: 6 of 6 on the final voice, the CPU test on its own (above);
  - `halitus_image`: a unit's fork 794 KB at 48 kHz, 858 KB at 44.1 and 96 kHz; the shared tables 20.6 MB;
  - `rt_memory::halitus_never_allocates_on_the_audio_thread`;
  - `inst_contract` 59/59 on the final voice (Halitus in `per_kind`, `ALL` 13); `note_step`, `tuning_instruments`, `listen`, `render_from_bar` before the first handback.
- `cantus-project`: every test, including `schema_107_keeps_the_saxophone`.
- `cantus-ui`, the named tests only:
  - `halitus_e2e` 2/2 on the final table (through `CantusApp::assemble`: the picker in both languages, the alto C♯4 and the tenor preset's D3 at pitch and in their octave);
  - `inst_faces` 2/2, `inst_shell` 3/3;
  - `instruments_narrow_e2e` 1/1, after short forms for four labels that were cut (Vibrato rate, Bend range, Transpose, Afinación fina);
  - `i18n::` 7/7;
  - `kit::skin::instruments::` 4/4, after the accent on light themes went to L 0.24 (it read 3.8–4.4:1 on six paper themes).
- Clippy with `-D warnings` on `cantus-core`, `-dsp`, `-engine`, `-project`, `-ui`, `-ai`, `-bench` and `xtask`, all targets: clean.
- Aula's own bits: no golden pins them, so this rests on the code. `process` runs the same
  operations in the same order as before (the mono branches are off for it), and Rust does not
  contract floating-point operations. The struck-kit goldens and the Arca tests pass.
- `cargo run -p xtask -- notices`: THIRD-PARTY-NOTICES regenerated with the Halitus paragraph.
- Headroom: the loud line peaks at −4.0 dBFS on the alto and −6.3 on the tenor.

Not run here: the Linux check (`tools/wsl/check.sh`), the integrator's.

## The Rust listening set

`F:\projects\winds-analysis\escucha-rust\`: the seven clips from `DSP_VERSION` 27 (v27) and the
final table, seed 0, at their takes' held lengths, 24-bit, 48 kHz, −23.0 LUFS: 01 alto A♭4 ff,
02 alto C♯4 mf (and again with «Aire» at +9 dB), 03 alto C♯4 pp, 04 alto A♭3 ff, 05 tenor D3 f,
07 alto A♭4 ff with vibrato. DSP 26's six are kept in `escucha-rust\dsp26\`. The listening
page's «motor nuevo» is these.

## What is left, in order

1. The owner's ear on v27 in the engine (the clips above beside `escucha5\`).
2. Tenor B♭2 (46) pp and mf on seed 8 of 16: the guard's two acts are spent and the note
   jumps. Raising the cap pushed tenor 46 mf/ff to the octave in the first pass, so it stays.
3. Tenor B♭4 (70) holds at pp–mf only on breaths above the reference's search; the
   reference's own G8 skips it. Worth a look in the model (winds/w0), not in the port.
4. The Linux check, at integration.
5. Not this pass:
   - tenor E♭5 (75) and B♭2 (44), which no breath holds;
   - legato, growl, subtone, the altissimo; v26's soft reed (the reference took it out);
   - the design round's face and scene.

## Verified only by measurement

Nothing here has been judged by ear. The owner has not heard a Rust render of v27. The
octave, the pitch, the attack and the distance to the Python are the estimators' readings.
The CPU figures were taken on a quiet machine, on this one only (no other CPU was tried). The
first pass's CPU cuts were judged by the size of the change (−133.8 dB re peak at worst), not
by ear. The breath accent was judged by the readings alone.
