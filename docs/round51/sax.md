# Round 51 — sax: Halitus, the saxophone in the engine

> **The numbers in this file are the branch's.** `r51/sax` counted `DSP_VERSION` 30–51 by itself; in
> the integrated tree its 30 is 34 and its 51 is 55 (four more each), as the table over
> `DSP_VERSION` in `crates/cantus-dsp/src/lib.rs` says. 29 and under are the same in both.

Branch `r51/sax`. The decision is ADR 0193 and the plan `docs/winds/port-plan.md`. The
reference is `tools/soundlab/subjects/winds-sax/modal_sax.py` v47 since round 15 (v15 at first,
v20 in round 4, v27 in rounds 5 and 6, v31 in round 7, v35 in round 8, v36 in round 9, v37 in
round 10, v39 in round 11, v40 in round 12, v41 in rounds 13 and 14; each round's section below;
round 6 is the engine's own fixes; v53 since round 22, v54 since round 23, v62 since round 27, v63 since round 28, v64 since round 29). Schema 107. `DSP_VERSION` 51.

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
| `cantus-dsp` | `halitus.rs` and its parts: `_reed` (loop, decimator), `_bore` (tables, FFT, radiation, release), `_player`, `_noise`, `_voice`, `_resample`, `_unit`, the generated `_data.rs`, `_rad.bin`, `_tuning.rs`; tests `_tests`, `_tests_engine`, `_golden_tests`; `examples/halitus_render.rs`, `examples/halitus_profile.rs`, `examples/halitus_ticks.rs` (the player alone, round 6; `_unsw.rs` was removed in round 5) |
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

## Round 6: what still gave it away (DSP 28, 2026-12-20)

The owner's blind test caught the engine in most clips, and the listener still flagged three.
The coordinator listed five faults. Each was measured before and after, one change at a time.
The reference (winds/w0 v27) is unchanged. What the engine adds is marked as the engine's.

| Change | Why | Where |
|---|---|---|
| **The sag on the level's breath only** | v24's −0.28 dB/s rode the colour's law too | `halitus_player.rs` (`tick`: `sag` on `r`, not on `rl`) |
| **The tongue's push on the lowest notes at every dynamic** (an engine addition) | the lowest notes swelled at pp–mf, and tenor B♭2 jumped | `data::LOW_PUSH` (`emit_halitus.py`'s `ENGINE` overlay), `Articulation::of` |
| **The breath table re-tuned** | 17 entries failed | `halitus_tuning.rs`, `tune_halitus.py` (`--starts`, the repair of every failed entry) |

### The sag on the level only

The sag (v24) multiplied the breath that both the level and the colour follow. Through the
colour's law (`TILT_LAW`, 9 dB an octave per unit of breath) it also darkened the note over
time. The ladder's held notes were measured with one estimator: level slope, and brightness
(the level over 1.5 kHz less the level under it) over 0.4 s blocks, from onset + 0.5 s to the
end − 0.5 s. The takes were measured the same way:

| | Level, dB/s | Brightness, dB/s |
|---|---|---|
| 99 TinySOL alto takes (median) | −0.177 | −0.159 |
| 46 VCSL tenor takes (median) | −0.217 | −0.111 |
| The ladder, DSP 27 (24 notes, 2 seeds) | −0.325 | **−0.457** |
| The ladder, DSP 27, the sag's own share | −0.45 | −0.56 |
| The ladder, DSP 28 | −0.222 | +0.102 |
| The ladder, DSP 28, the sag's own share | −0.279 | 0.000 |

The held note now falls as the takes do and keeps its colour. The long clips no longer start
2–5 dB over their middle. **Fault 3, the attack peak** (`battery.attack_shape`, dB re the
steady window, median of seeds 0–3):

| Clip | DSP 27 | DSP 28 | The takes |
|---|---|---|---|
| 02 alto C♯4 mf | 5.54 | **4.18** (3.56, 5.27, 4.39, 3.97) | 0.52, 1.64, 2.92 |
| 05 tenor D3 f | 5.17 | **4.07** (3.59, 4.55, 2.98, 5.40) | 1.15 |

What is left of the two peaks is not the attack:
- **05** is the tenor's waveform crest. In the same units, its steady part reads +4.0 to +4.5
  where the tenor takes read +1.6 to +3.4. Those takes are VCSL and SaxTimbre, recorded in a
  room. The alto's steady crest matches the anechoic Iowa takes: 04 reads 3.0 against
  3.4–3.6, and 01 reads 0.7 against 0.8–1.0. There is no anechoic tenor take to judge the
  tenor by, so it is not changed. 05's attack now sits under its own steady crest.
- **02** is the breath's own slow course on some seeds. Seed 1's 8 Hz breath starts 0.7 dB
  over its middle and falls 0.9 dB in 4 s (the player's ticks,
  `examples/halitus_ticks.rs … noteseed`). The colour follows it, +2.5 dB on the upper
  harmonics, decaying over about 3 s. The breath table is the takes' breath, so this is
  inside what a player does. Two measurements say so, with the sag off and over 96 renders
  of the ladder:
  - the colour's slow change is smaller than the takes': brightness |slope| median 0.180
    dB/s, against 0.242 (alto takes) and 0.282 (tenor takes);
  - it follows the level more tightly: 1.29 dB of brightness per dB of level (r 0.81),
    against the alto takes' 0.56 (r 0.48) and the tenor takes' −0.41 (r −0.30).

  The coupling is the reference's colour law (v24). Making it looser would also shrink the
  colour's movement, which is already smaller than the takes'. It is reported to winds/w0,
  not changed here.

### The low push (faults 1 and 2)

At pp–mf the lowest notes had no tongue push (v18 gives 2.0 at f and ff only). They speak
late, or not at all:

| Note, dynamic | Rise to −1 dB without the push | With push 2 |
|---|---|---|
| tenor A♭2 (44) pp | never reached | 160 ms |
| tenor B♭2 (46) mf | 284 ms | 101 ms |
| alto C♯3 (49) mf | 325 ms | 157 ms |

SaxTimbre's soft takes of these notes rise in 62–162 ms, peaking +1.5 to +6.4 dB.

`LOW_PUSH` gives a push at every dynamic: 2.0 up to alto C♯3 (49) and tenor C3 (48), then
straight down to none by alto E3 (52) and tenor D3 (50). It takes the larger of this and v18's
push. The push lets go as the tongue opens (4 ms), so it touches only the attack. It is the
engine's, in `emit_halitus.py`'s `ENGINE` overlay. The reference does not need it, because it
re-renders a note until it holds.

The register jumps had the same cause. Tenor A♭2 (44) mf left for its octave with the
guard's two acts spent; it was not the turbulence. With push 2 and breath × 0.94 it holds 16
seeds of 16. Tenor B♭2 (46), whose two jumps were on seed 8, is covered below.

### The table (fault 1)

`tune_halitus.py` re-tuned the failing entries and every note the push moves: tenor 44–49 at
every dynamic and alto 49–51 at pp/p/mf. It ran on 16 seeds × 8 s, with the pitch on 3 seeds.
The top notes also search from the bore's lower mode scaled up (`--starts 1.0,1.78,1.84`): tenor
E♭5 (75) does not speak on its own mode at any breath, and it holds at scale ≈ 1.79. Tenor 75
p and pp hold at 1.7904 (16/16, from the `t75` trial) but not at the 1.7915 that the 3-seed
pitch mean chose in the full run (0/16). These top notes sit on a knife's edge, and the table
keeps the scale that holds. The repair now handles every failed entry, not only those that held on no seed: a
neighbour dynamic's breath that holds on all 16 seeds beats an own breath that holds on 2.

| Table | Hold on their own breath | Borrowed | Some seeds | None |
|---|---|---|---|---|
| Round 5 (DSP 27) | 285 | 18 | 7 | 10 |
| **Round 6 (DSP 28)** | **301** | **19** | **0** | **0** |

Every entry holds on 16 seeds. The borrowed ones are in `halitus_tuning.rs`'s doc line:
alto 74 pp/p, 79 p/f/ff, 80 p/mf/ff; tenor 66–69 at the soft dynamics, 70 f, 74 f.

**Fault 2, the 16-seed hold on the core ladder** (`rates.py`: seeds 0–15, 8 s, the guard on):
**2 jumps in 576 → 0 in 576.** Tenor B♭2 (46) pp and mf, the two jumps, now hold with no
guard act at all. The guard still acts on tenor 46 ff (32 times), tenor 50 ff (17), alto 56 ff
(11) and tenor 50 mf (1), as on DSP 27 (alto 56 ff checked on both builds: the same acts on
the same seeds). None of them jumps.

**G8** on the new table, seeds 0–3: 36 of 36 core and 60 of 60.

### Fault 4: air at 1–2 kHz

- **05.** Over eight seeds, 1–2 kHz moved from a median of −48.8 dB (DSP 27) to −47.0, with
  the lowest seed at −47.8. The DRY limit is 3 dB under every take, −48.5 dB. The gate's own
  render moved from −49.6 to −47.8, and 05 no longer reads DRY. The cause was the same
  colour sag: the steady window sat darker. Its neighbours are drier than VCSL's C2 takes
  (tenor 48 f by about 10 dB, 52 f by about 5 dB). Their v22 terms are interpolated, so this is
  reported to winds/w0 and not changed.
- **07** was checked, not chased. Iowa's non-vibrato A♭4 ff by the same player reads −53.9 dB
  at 1–2 kHz. The model's alto 68 ff reads −55.6, so it matches. The vibrato take reads −49.5:
  the player blew breathier on that take. Vibrato depth 0, 10 or 16 cents does not change
  the model's air (the take's vibrato is 16.3 cents, the model's default 10.5). 07's DRY is
  the take's way of playing, as the Python's identical reading already said in round 5.

### Fault 5: tenor B♭4 (70), not fixed

The note speaks at about gamma 0.55 at every dynamic; the dynamics' own are 0.49–0.57.
Holding it for 8 s on 16 seeds needs about 0.60–0.63, because the breath's wander dips under
the threshold. That is why the table's breath scale is 1.21–1.27 at pp–mf and why f/ff borrow.
Tried, each alone, on 3 s holds of six seeds at mf:

| Trial | Holds at gs 1.00 / 1.06 / 1.12 / 1.21 |
|---|---|
| as it is | 0 / 4 / 6 / 6 |
| embouchure ζ × 0.85 | 0 / 6 / 6 / 6 |
| ζ × 1.15 | 0 / 2 / 5 / 6 |
| ζ × 1.30 | 0 / 0 / 5 / 6 |
| push 2 or 4 | no change |
| the modes under the note −6 or −12 dB | no change |

No trial brings the note inside the dynamic's breath. The cause is in the bore. Tenor 66–70's
second register is weak: h2 is 10–15 dB under 71–72's, and the register-2 lower mode grows
toward 70, overtaking the note's own at 73–75. The fault goes to winds/w0 (its own G8 skips
tenor 70 pp). An explicit per-note breath offset like v21's would only relabel what the table
already does, so it was not added. The trial knobs (`low2`, `zeta`) were removed.

### The listener, DSP 27 against DSP 28

Gate renders at seed 0, −23 LUFS. `lab.py listen` was run against `battery-v20.json`'s takes.
The clips are in `F:\projects\winds-analysis\escucha-rust\dsp28\`. DSP 27's stay in
`escucha-rust\`.

| Clip | DSP 27 | DSP 28 |
|---|---|---|
| 01 alto A♭4 ff | passes | passes |
| 02 alto C♯4 mf | passes | passes |
| 02 with «Aire» (+9 dB, meant breathier) | AIR 0.2–1 kHz −34.0, 4–8 kHz −39.6 | AIR 0.2–1 −34.5, 2–4 −28.2, 4–8 −37.1; GRAIN 0.17 dB |
| 03 alto C♯4 pp | passes | passes |
| 04 alto A♭3 ff | passes | passes |
| 05 tenor D3 f | DRY 1–2 kHz −49.6 | **ATTACK 340 ms** (no DRY: 1–2 kHz −47.8) |
| 07 alto A♭4 ff, vibrato | DRY 1–2 kHz −54.8, 2–4 −50.1 | DRY −54.4 and −49.5 (the take's own) |

- **05's ATTACK is seed 0's.** The listener's rise runs from 10 % to 90 % of the steady
  loudness. Over eight seeds DSP 28 rises in 340, 66, 66, 56, 68, 52, 54 and 60 ms (median 63).
  DSP 27 rose in 36–52 ms (median 42). The take rises in 74 ms. On seed 0 the level is −0.5 dB
  re steady by 150 ms and −0.1 dB by 250 ms. The upper harmonics stay 1.6–2 dB under theirs
  until 0.45 s: the colour's own wander (v24, rms 0.64 dB an octave) is negative there on this
  seed. DSP 27's colour sag had brightened the first second by about 0.3 dB an octave and hid
  it. The 90 % loudness crossing sits on a cliff, so a dip of under 1 dB moves it from 60 ms to
  340 ms. The seed is not chosen to pass the gate.
- **02 with «Aire»** moved +0.5 to +2.5 dB in the air bands and its grain rose. The steady
  window no longer sits under a darkened colour. Plain 02 passes. «Aire» at +9 dB is the
  owner's control for a breathier sound.

| Clip | Air 0.2–1 / 1–2 / 2–4 / 4–8 kHz, DSP 27 | DSP 28 |
|---|---|---|
| 01 | −53.5 / −54.4 / −49.8 / −56.0 | −53.6 / −54.3 / −49.5 / −55.6 |
| 02 | −42.8 / −43.7 / −39.1 / −48.4 | −43.4 / −42.6 / −37.3 / −45.9 |
| 03 | −55.9 / −52.5 / −49.2 / −52.4 | −55.9 / −52.6 / −49.3 / −52.4 |
| 04 | −44.8 / −49.1 / −42.7 / −51.1 | −44.8 / −48.9 / −42.4 / −50.8 |
| 05 | −45.6 / −49.6 / −48.1 / −58.4 | −45.8 / −47.8 / −45.2 / −54.7 |
| 07 | −54.2 / −54.8 / −50.1 / −55.7 | −54.3 / −54.4 / −49.5 / −54.8 |

The port's distance to the Python v27 per clip (median JND): 01 0.38, 02 1.90, 03 0.71, 04
0.34, 05 0.70, 07 0.37. DSP 27's was 0.27, 1.35, 0.58, 0.43, 0.77 and 0.37. The engine now
departs from the reference on purpose, in the sag and the low push.

### The golden, tests and cost

**The golden** moved, as it must: `CANTUS_GOLDEN_DUMP` against DSP 27's dumps. The alto phrase
reads −14.3 → −14.5 dBFS RMS, max |Δ| 0.094, and the difference's RMS is −40.1 dBFS, −25.8 dB
re the phrase. Its notes are C♯4, F♯4 and A♭3, so the change there is the sag alone. The
tenor line reads −15.14 → −15.17 dBFS, max |Δ| 0.027, and the difference is −47.2 dBFS, −32.0
dB re the line. `DSP_VERSION` 28; alto `0x7b27d6d6ef81d279`, tenor `0xc75930f16544d4ad`.

**Tests** (Windows, on the final code):
- `cantus-dsp --lib -- halitus aula`: 40/40, the golden among them;
- `cantus-engine`: `inst_halitus` 7/7, `halitus_image` 1/1, `inst_contract` 59/59 and
  `rt_memory`'s `halitus_never_allocates_on_the_audio_thread`;
- clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on the
  changed files are clean.

`cantus-ui` was not run here. Its Halitus tests exercise the unit through the app; the
integrator runs them.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row:
10 of 10. Halitus read 276–299 ns/frame (median 279, 1.34 % of a core) against Arcus's cello's
227–235 timed beside it, a ratio of 1.20–1.27 (median 1.22; ≤ 2 asked). Round 5 read 252 and
1.18 on a quieter machine; the cello is 7 % slower here too. `halitus_profile` tenor D3 mf
reads 282.7 ns/frame (1.36 %), against round 5's 280.7. Round 6 adds nothing per sample: the
push is set once a note, and the sag moved from one product to another.

## Round 7: the colour apart from the level (v31, DSP 29, 2026-12-20)

The owner saw a 7/10 and asked what Halitus still lacks. The coordinator listed five items from
round 6. Each was taken to the reference first (winds/w0 round 7, `docs/winds/analysis.md` §11,
v28–v31), one change at a time, against the takes; what held was ported. Numbers over seeds
are medians; the gate seed is seed 0 and was never chosen.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. Attack peaks over the takes (02 +4.2, 05 +4.1 dB re steady) | Two. (a) In the **reference**, the drift's draw started 2–4 rms from its mean (a zero-phase filter's edge), so the note began 1–2.4 dB over or under its steady level. The engine's drift is drawn stationary and never had this. (b) The colour followed every slow move of the breath and magnified it. What is left: the model speaks at full beating, the takes swell in over 0.3–1.5 s | v29 (the colour's share), v30 (the reference's drift) | Rust 8 seeds: 02 +3.87 → +3.65 dB (takes +0.5..+2.9), 05 +4.69 → +4.76 (its take +1.15; its crest is the take's, see below). Python 4 seeds: 02 +3.57 → +3.66 with the per-seed spread +1.7..+5.5 → +3.2..+3.8 |
| 2. Colour coupled to level 1.29 dB/dB (takes 0.5–0.6) | the law (9 dB an octave a unit of breath) followed the held breath's wander and drift whole | **v29**: the colour's breath carries `COLOUR_HOLD` = 0.4 of the held slow course; the attack, the accent and the release keep the whole law. v24's colour wander turns about the **cross-power** octave | Rust: 1.18 (r 0.81) → **0.61** dB/dB (r 0.47); alto 0.67, tenor 0.59. Takes: 0.57 (r 0.48), 0.51 (r 0.23), −0.41 (r −0.30) |
| 3. Tenor B♭4 (70) | the bore's second register: 2 f is 11.5 dB under the note (7.3 at 72), no mode within a quarter of it, the lower mode at 0.6 f level with the note's | none: a register vent nearer the mouthpiece moves no threshold | not fixed; see below |
| 4. Clip 05's ATTACK on seed 0 (340 ms) | the colour's slow course in the first second (item 2) | v29 | Rust: 340 → **78 ms**; 8 seeds 54–78 ms (take 74). ATTACK on 1/8 → 0/8 |
| 5. Tenor C3 / E3 f drier than VCSL | v23's leak points are the matched cells' (46, 50, 55); 48 and 52 fell between a point and "none" (−83 dB) | **v31**: their own points, C3 −35/−37 dB (low/hiss), E3 −44/−45, fitted to one VCSL take each | Python 4 seeds: C3 −47.4/−48.5/−43.5 → −35.9/−40.4/−38.3 dB at 0.2–1/1–2/2–4 kHz (take −37.3/−38.5/−36.3), no air gate; E3 −48.3/−46.8 → −43.0/−44.8 (take −41.7/−42.0) |

### What the engine takes

- `halitus_player.rs`: `rl: b8 * hold - 1.0` with `hold = 1 + COLOUR_HOLD ((1 + w8) drift − 1)`.
  One multiply-add a control tick.
- `halitus_data.rs` regenerated from v31 (`COLOUR_HOLD`; the tenor's leak rows at 47–54). The
  emitter asserts what the engine hard-codes: the sag on the level only (v28), the cross-power
  pivot (v29), a stationary drift (v30).
- `halitus_tuning.rs`: every entry's level and pivot measured again (`refinish_halitus.py`, new:
  the breath scales kept, two renders an entry at the entry's own breath, sag and leak off, as
  `tune_halitus.py` finishes an entry). Levels +0.35 dB median (−0.51 to +1.55), pivots +0.07
  octave median (−0.08 to +0.27). The pivot is now each band's cross-power with the whole
  (`held_terms`), as v29's `synth`.
- `DSP_VERSION` 29.

### Tried and not kept (numbers in `analysis.md` §11)

- **A colour drift of its own** (0.9 / 0.7 dB an octave rms, alto / tenor, at the drift's
  rate). It gave the brightness the takes' own motion (what the level does not explain: 0.21–0.27
  dB/s against the takes' 0.22–0.28; Halitus keeps 0.10), but every slow colour move in the first
  second is a loudness move: slow attacks came back (alto C♯4 ff 572 ms, tenor G3 mf 828), clip
  04 went over its gate on 2 of 4 seeds, the attack peaks rose 0.3–1.1 dB. Faded in over 1.25 s,
  the fade was the swell (650–880 ms on three of 28 renders). **Item 2's other half stays open:
  the brightness moves on its own half as much as the takes'.**
- **No tongue overshoot**: the peaks moved 0.0–0.3 dB.
- **A law share of 0.25** (0.81 dB/dB on the squared pivot) with less of the colour's life.

### Tenor B♭4 (70): the bore

The Python held at a fixed breath for 4 s (mf, two seeds; held = f0's energy 10 dB over 0.4–0.9
f0's): as it is, from 0.56; with a vent at 0.03 m (2 mm) or 0.045 m, from 0.56 too, and at 0.52
the 0.045 m vent fell to the lower mode (−23 dB). At 0.03 m the lower mode drops 5 dB but the note's
mode moves to 1.03 f and 2 f to −16.8 dB. Nothing here moves the breath the note needs. The next
step is the real neck's geometry, measured; until then the table borrows (tenor 69/70 f from ff).

### Clip 05's crest

05's attack peak (+4.8 dB re steady, its take +1.15) is mostly its waveform: crest 4.36 against
the take's 1.51. VCSL's tenor C3 f take reads 4.14 against the model's 2.59, so the crest follows
the take, not a fault of the model.

### The listener, DSP 28 against DSP 29

Rust, 8 seeds, the same takes (`battery-v20.json`); medians, and how many seeds fail a gate:

| Clip | peak re steady (dB) | rise (ms) | gates, DSP 28 | gates, DSP 29 |
|---|---|---|---|---|
| 01 alto A♭4 ff | 1.38 → 1.39 | 52 → 51 | 0/8 | 0/8 |
| 02 alto C♯4 mf | 3.87 → 3.65 | 39 → 40 | 0/8 | 0/8 |
| 02 with «Aire» +9 dB | 4.07 → 3.85 | 43 → 43 | AIR 8/8 (meant) | AIR 8/8 (meant) |
| 03 alto C♯4 pp | 2.53 → 2.51 | 52 → 53 | 0/8 | 0/8 |
| 04 alto A♭3 ff | 4.08 → 4.10 | 31 → 31 | GRAIN 2/8 | GRAIN 2/8 |
| 05 tenor D3 f | 4.69 → 4.76 | 63 → 61 | ATTACK 1/8 (seed 0, 340 ms) | **0/8** (seed 0: 78 ms) |
| 07 alto A♭4 ff, vibrato | 1.37 → 1.39 | 61 → 59 | DRY 8/8 (the take's), ATTACK 2/8 | DRY 8/8, ATTACK 2/8 (seed 2: 326 ms) |

The air bands moved under 0.3 dB on every clip. The gate seed's readings and the port's distance
to the Python are in `gates29.log` (below); the clips are in
`F:\projects\winds-analysis\escucha-rust\dsp29\`.

**The 33 matched cells** (Rust, 4 seeds each, 132 renders): DSP 28 67 gate failures, DSP 29 66.
On the seven cells whose takes rise in 30–220 ms (alto C♯4 and A♭4 ff, tenor B♭2 mf, D3 ff, G3 ff
and mf, F4 mf): 6 → 4, tenor D3 ff's 688 ms swell gone; tenor B♭2 mf still rises in 158–230 ms
on three seeds (its takes 56–100).

**Give-aways the battery still reads on the engine, not touched this round:**
- **alto F♯5 (78) mf**, every seed: AIR at 0.2–2 kHz (−33 to −34 dB at 1–2 kHz), GRAIN 0.26–0.36
  dB and rises of 86–112 ms. Its table entry plays at breath × 0.91 with +11.2 dB of level (f's
  +3.0, p's +2.3): the tuner's quietest breath that held 16 seeds. The reference passes the cell.
  The first candidate for round 8.
- tenor C4 (60) mf and pp: rises of 90–206 ms (takes faster), pp also DRY at 1–2 kHz.
- tenor B♭4 (70) pp: AIR on every band (the borrowed breath).
- alto A♭3 (56) mf: BLUNT and DRY at 1–2 kHz (as in round 6).

**G8** (`gate_halitus.py`, the shipped table, 8 s held, 16 seeds; round 6 read 4): the core 36
pass on every seed, with alto 73 pp and tenor 70 pp, which the reference fails, holding their
note. Of all 60, 59: **tenor B♭2 (46) f leaves its note on seed 14**, on DSP 28 and DSP 29 alike
with the same readings (+0.75 cents, the octave check), since round 7 changes nothing in the
loop. Round 6's 4 seeds never reached it; it goes on the list.

**The gate seed** (`lab.py listen`, the same takes): 01, 02, 03, 04 and 05 pass; 02 with «Aire»
is AIR at 0.2–1, 2–4 and 4–8 kHz (meant); 07 is DRY at 1–2 and 2–4 kHz (its take's own, as in
round 6). **The port's distance** to the Python renders of `escucha5\` (v27; the log labels
them with `LATEST`), median JND, DSP 28 → 29: 01 0.38 → 0.33, 02 1.90 → 2.25, 03 0.71 → 0.70, 04
0.34 → 0.27, 05 0.70 → 0.55, 07 0.37 → 0.42. 02 moves furthest because its colour moves least
now; the reference it is measured against is v27, not v31. Log:
`F:\projects\winds-analysis\rust-work\r7\gates29.log`.

### The golden, tests and cost

**The golden** moved, as it must: `CANTUS_GOLDEN_DUMP` against DSP 28's dumps. The alto phrase
reads −14.50 → −13.77 dBFS RMS, max |Δ| 0.058, the difference −35.4 dBFS (−20.9 dB re the
phrase). The tenor line reads −15.17 → −14.59 dBFS, max |Δ| 0.076, the difference −36.8 dBFS
(−21.6 dB re the line). Most of it is level: the table's levels moved +0.35 dB median so that
each note keeps its loudness under the new colour. `DSP_VERSION` 29; alto `0xc5f54032513f6add`, tenor `0x59a00d2a0c9d1939`.

**Tests** (Windows, on the final code):
- `cantus-dsp --lib -- halitus aula`: 41/41, the golden and the new
  `v29s_colour_follows_a_share_of_the_held_breath` among them (and v31's leak in
  `round_five_terms_are_the_references_tables`); `emit_halitus.py --check`: the same bytes;
- `cantus-engine`: `inst_halitus` 7/7, `halitus_image` 1/1, `inst_contract` 59/59,
  `null_tests` 26/26 and `rt_memory`'s `halitus_never_allocates_on_the_audio_thread`;
- clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on the
  changed files are clean;
- the reference (winds/w0): `run.py winds`, 72 tests, OK (1 skipped), `RoundSeven` among them.

`cantus-ui` was not run here; the integrator runs its Halitus tests.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot (no other build running): 10 of 10. Halitus read 267–274 ns/frame
(median 268, 1.29 % of a core) against Arcus's cello's 217–219 timed beside it, a ratio of
1.22–1.26 (median 1.23; ≤ 2 asked). Round 6 read median 279 and 1.22. Round 7 adds one
multiply-add per sample (the held share of the colour breath), which these runs cannot tell
from noise.

## Round 8: the second register's vents, the breath settling (v35, DSP 30, 2026-12-20)

The owner asked to keep improving Halitus toward a 10: the listener and the ratio unable to tell
it from the takes. Round 7 left four items. Each was taken to the reference first (winds/w0
round 8, `docs/winds/analysis.md` §12, v32–v35), one change at a time, against the same takes
(the 33 matched cells, the seven clips' takes in `battery-v20.json`); what held was ported.
Numbers over seeds are medians; the gate seed is seed 0 and was never chosen. UNSW's measured
impedances were read for diagnosis only (no licence): no number in the model or the engine
comes from them.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. Tenor B♭4 (70) needed f's breath for its second register | Two, both physical. (a) The register vent was **lossless**: it carried the radiation's resistance 0.25 (kb)² alone, where Keefe's open hole adds the chimney walls' α t and the edge's k d_v ln(2b/r_c)/4, about 35 times more in a 2 mm, 8 mm chimney. (b) A real saxophone has **two octave vents** under one key, the body's (written D5–G♯5) and the neck's (written A5 up); the model had one, moved with the fingering, ~8 cm under the top at tenor B♭4 | **v32**: the vent's losses; **v33**: the neck's vent from 11 open holes (alto 72, tenor 67) at 2 cm under the tenor's top, 3 cm the alto's (v35) | The margin of the note's impedance peak over the lower mode, tenor 66–70: v31 +4.3/+3.6/+2.7/+1.7/+0.2 dB → v33 +9.2/+11.3/+10.6/+9.6/+8.7 (a real tenor +4.9/+9.0/+9.2/+7.2/+6.2, diagnosis only). Held 4 s at mf: from breath 0.56 → 0.49. The engine's table, tuned again on 16 seeds over alto 65–80 and tenor 60–75: borrowed entries 19 → 6, tenor 66–70 at their own breath (70 pp borrows p), alto 79 and 80 on their own |
| 2. Attack peaks 0.6–2 dB over the takes | The model sat at its held level from 50 ms; the takes come in 0.8–1.9 dB under it at 25–100 ms and reach it by 200–400 ms (`onset.py`, 37 mf / 30 ff / 19 pp takes). The tongue's overshoot was not it (round 7) | **v34**: the level's breath × (1 − a e^(−t/τ)) from the tongue's release, mf a 0.206 (−2 dB) over 90 ms, f/ff 0.06 over 80, none at p/pp; the colour keeps its breath (a darker onset slowed the rises) | mf onset at 25–50/50–100/100–200 ms re the held note: v31 −1.1/+0.1/+0.2 dB → v35 −1.1/−0.3/−0.1 (takes −1.9/−0.8/−0.2); 2 ms peak 2.3 → 1.7 (takes 1.4). ff peak 2.9 → 2.3 (takes 1.4). Engine 8 seeds: 01 1.39 → 1.15 dB re steady (take 0.84), 02 3.65 → 3.07 (take 1.64), 04 4.10 → 3.89 (3.43), 07 1.39 → 1.15 (0.89) |
| 3. The brightness moves on its own half as much as the takes' | not found: the takes' brightness moves with the level and on its own (the player's voicing); a drift of the colour moves the loudness or the level with it | none kept (three colour drifts tried, below) | unchanged: residual 0.079 dB rms (takes 0.22–0.28) |
| 4. Failing cells | alto A♭3 mf: its takes peak 5.3–5.8 dB with −44.5..−46 dB of air at 1–2 kHz, the model 3.4 and −51; tenor B♭2 and C4 at pp/mf: slow rises, the low notes' resonances are too sharp (below) and only f/ff had the tongue's push; alto F♯5 mf, alto C♯5 and tenor B♭4: the air the vents moved | **v35**: the tongue's push (2.0) at every dynamic; the alto's low accent at mf; alto 56 mf's hiss −51 → −45 dB; v22's turbulence points at alto 73/78 and tenor 70 moved (−8 → −4, −16 → −12; 8.5 → 0.5, −8 → −15; 5.5 → 1.5), tenor B♭4 pp −10 dB with hiss −48 | Engine, 33 cells × 4 seeds: alto 56 mf 7 failures → 0; alto 78 mf 15 → 8 (AIR only; ATTACK and GRAIN gone); tenor 70 pp 15 → 1; tenor 60 pp 11 → 8 (BLUNT gone; ATTACK 64–76 ms against its one take's 26, DRY); tenor 46 pp 1 → 1 (rise 84–186 ms), tenor 46 mf 3 → 3 (94–238 ms, takes 56–100) |

**The alto's crack.** With the alto's neck vent at 1.6 cm (the tenor's 2 cm scaled), alto F♯5 pp
began on its lower register for 50–60 ms: an attack 9–10 dB over the note in the reference, 6–8
in the engine, which **no gate caught**, since BLUNT reads only an attack too weak (MODELLING
M64). From 3 cm it does not (2.0–2.7 dB; mf 1.6); 3 and 4.5 cm read alike over alto 72–80.

### What the engine takes

- `halitus_data.rs` and `halitus_rad.bin` regenerated from v35 (the bore's modes with the vents'
  losses and the neck's vent, `SETTLE`, `TONGUE_PUSH` 2.0 at every dynamic, the alto's
  `ACCENT_LOW` at mf, the per-note noise and leak points). `emit_halitus.py --check`: the same
  bytes. The emitter asserts the settle is on the level only.
- `halitus_player.rs`: `Articulation::settle`, two (dynamic, weight) pairs; at each control tick
  `b30 -= a · breath.settle(d, c)`. `halitus_bore.rs`: `Breath::settle`, the settle's course
  drawn once per dynamic as the accent's is. A multiply-add per tick.
- `halitus_tuning.rs`: alto 65–80 and tenor 60–75 tuned again (`tune_halitus.py`, 16 seeds, the
  scaled bore's lower-mode starts, `--repair`), the rest kept. On 16 seeds every entry holds
  but tenor/75/p (14) and tenor/75/pp (9). Borrowed: tenor/70/pp (p), tenor/71/mf, /71/p,
  /71/pp, /72/p, /72/pp (f): tenor C♯5–D5 at p/pp and C♯5 at mf play a multiphonic of the lower
  mode and the note (0.609 and 0.999 f) on their own breath, in the reference and the engine
  alike.
- `halitus_voice.rs`: **every note takes its radiation's convolver back to the stream's
  start** (`conv.reset()`, which clears nothing at rest). A note tongued shut by the next ends
  when its reed and its convolver are quiet, and the convolver keeps its block grid's phase
  while it rests: the voice's next note fell on other FFT blocks and rounded differently from
  a new unit's, by an ulp (`inst_contract`'s `at_rest::halitus` caught it on a random
  instrument, its trial with the denormals flushed, once round 8's notes moved the timing; the code
  was the same on DSP 29, whose renders there did not reach the path). The new
  `a_note_after_rest_is_a_new_units_note_to_the_bit` failed at frame 18 before the fix. No
  golden, clip or battery render moves (each starts on a new unit; the golden's phrases never
  reuse a voice that rested).
- `DSP_VERSION` 30.

### Tried and not kept (numbers in `analysis.md` §12)

- **The settle on the colour too** (S1, S5): the takes' onset is darker, but a darker onset is
  quieter and its 90 % point comes later; the battery 32 → 38–39 gate failures, clip 07 ATTACK
  on 4 seeds of 4.
- **The colour's smoothing critically damped** (S7): slower rises, 36 failures.
- **Three colour drifts of their own** (C1–C3, item 3): turned about the loudness octave the
  level moved against the colour (slope −1.73, −2.28 dB/dB); about the power octave (C3,
  0.5/0.4 dB an octave) the residual 0.079 → 0.176 and slope +0.37, but the battery +3 (tenor F4
  mf rose in 132 ms) and clips 04 AIR and 05 DRY on 2 seeds of 4.
- **The neck vent elsewhere**: 2, 3.5, 5 and 7 cm under the tenor's top, at 0.49 and 0.52 of
  the breath; no place holds tenor 70, 71, 72 and 75 at both; 2 cm keeps 70 and 75 best.
- **Keefe's losses on the open tone holes**: they move the peaks 0.1 dB.
- **More lower-mode starts and more breath for tenor E♭5 p/pp**: v33 moves the scaled bore's
  lower mode 1.79 → 1.71 and no start found it.

### The resonances are sharper than a real tenor's (not changed)

The first impedance peak's Q against a real tenor's (UNSW, diagnosis only): B♭2 77 against 34,
D3 74/42, E3 70/45, F♯3 67/43, A3 62/44, C4 58/46, D4 72/42, E4 69/45, F4 67/51, 1.3–2.2 times.
A mode's amplitude grows at a rate in proportion to its width, so the low notes speak slowly
near their threshold: what tenor B♭2 and C4's slow rises are, and the push stands in for. The
wall losses × 1.5 bring Q to 40–48, but every note's threshold, breath, level and air move, and
the factor must come from licensed measurements or the takes. It is the reference's first item
for the next round.

### The listener, DSP 29 against DSP 30

Rust, 8 seeds, the same takes (`battery-v20.json`); medians, and how many seeds fail a gate:

| Clip | peak re steady (dB), take | rise (ms), take | gates, DSP 29 | gates, DSP 30 |
|---|---|---|---|---|
| 01 alto A♭4 ff | 1.39 → 1.15, 0.84 | 51 → 54, 58 | 0/8 | 0/8 |
| 02 alto C♯4 mf | 3.65 → 3.07, 1.64 | 40 → 47, 176 | 0/8 | 0/8 |
| 02 with «Aire» +9 dB | 3.85 → 3.10 | 43 → 47 | AIR 8/8 (meant) | AIR 8/8 (meant) |
| 03 alto C♯4 pp | 2.51 → 2.86, −4.61 | 53 → 42, 271 | 0/8 | 0/8 |
| 04 alto A♭3 ff | 4.10 → 3.89, 3.43 | 31 → 32, 36 | GRAIN 2/8 | GRAIN 2/8 |
| 05 tenor D3 f | 4.76 → 4.68, 1.15 | 61 → 63, 74 | 0/8 | 0/8 |
| 07 alto A♭4 ff, vibrato | 1.39 → 1.15, 0.89 | 59 → 64, 46 | DRY 8/8, ATTACK 2/8 | DRY 8/8, ATTACK 3/8 (seeds 1, 2, 5; corrected in round 9) |

03 moved the other way: the tongue's push at pp brings its attack in 11 ms sooner and 0.35 dB
higher, where its take swells in over 271 ms (−4.6 dB). The pp takes as a whole peak 1.6 dB, the
model's 2.7 (§12.2), so the push is right for the slow low notes and too much for 03's.

**The 33 matched cells** (Rust, 4 seeds each, 132 renders): DSP 29 66 gate failures on 34 renders,
**DSP 30 39 on 30**. Gone: alto A♭3 mf (BLUNT, DRY), tenor B♭4 pp's AIR on every band (15 → 1),
alto F♯5 mf's ATTACK and GRAIN, tenor C4 pp's BLUNT. New: tenor B♭4 mf AIR at 0.2–1 kHz on one
seed and BLUNT on four (peaks 0.0–0.8 dB: its attack now under its takes'), alto C♯5 mf BLUNT on
two (0.3/0.6 dB), alto F♯5 pp AIR on one, tenor D3 mf BLUNT on two (as DSP 29: 2), tenor C4 mf
BLUNT for ATTACK. Alto F♯5 mf still reads AIR on every seed (−27.6..−33.5 dB at 1–2 kHz).

**G8** (`gate_halitus.py`, the shipped table, 8 s held, 16 seeds): the core 36 pass on every
seed; of all 60, 59: **tenor B♭2 (46) f** leaves its note on one seed with the same reading as
DSP 28 and 29 (+0.75 cents, the octave check). Round 8 does not touch that note's loop.

**The gate seed** (`lab.py listen`, the same takes): 01, 02, 03, 04 and 05 pass; 02 with «Aire»
is AIR at 0.2–1, 2–4 and 4–8 kHz (meant); 07 is DRY at 1–2 and 2–4 kHz (its take's own: the
take is breathier than clip 01's of the same note, which the model matches). **The port's
distance** to the Python renders (`escucha5\`, v27), median JND, DSP 29 → 30: 01 0.33 → 0.41,
02 2.25 → 2.23, 03 0.70 → 0.74, 04 0.27 → 0.35, 05 0.55 → 0.55, 07 0.42 → 0.37 (the reference
moved by four versions, so this reads the change, not a fault). Log:
`F:\projects\winds-analysis\rust-work\r8\gates30.log`; the clips in
`F:\projects\winds-analysis\escucha-rust\dsp30\`.

### The golden, tests and cost

**The golden** moved, as it must: `CANTUS_GOLDEN_DUMP` against DSP 29's dumps. The alto phrase
reads −13.77 → −13.77 dBFS RMS, max |Δ| 0.377, the difference −9.7 dB re the phrase. The tenor
line reads −14.59 → −14.53 dBFS, max |Δ| 1.057, the difference +4.1 dB re the line: its tongued,
breath-driven D3 attacks now have the push, so its waveform decorrelates from 29's. `DSP_VERSION`
30; alto `0xd29045028943392d`, tenor `0x298cd10538f29715`.

**Tests** (Windows, on the final code):
- `cantus-dsp --lib -- halitus aula`: 43/43, the golden, `v34s_breath_settles_on_the_level_only_and_not_at_pp`
  and `a_note_after_rest_is_a_new_units_note_to_the_bit` among them, and v35's push, accent,
  noise and leak points in `round_four_terms_follow_the_register_and_the_dynamic` and
  `round_five_terms_are_the_references_tables`; `emit_halitus.py --check`: the same bytes;
- `cantus-engine`: `inst_halitus` 7/7, `halitus_image` 1/1, `inst_contract` 59/59 (its
  `at_rest::halitus` failed before the convolver's fix, above), `null_tests` 26/26 and
  `rt_memory`'s `halitus_never_allocates_on_the_audio_thread`;
- clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on the
  changed files are clean;
- the reference (winds/w0): `run.py winds`, 75 tests, OK (1 skipped), `RoundEight` among them.

`cantus-ui` was not run here; the integrator runs its Halitus tests.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10. Halitus read 277–320 ns/frame (median 288, 1.39 % of a core)
against Arcus's cello's 227–257 timed beside it, a ratio of 1.12–1.28 (median 1.22; ≤ 2
asked). Round 7 read median 268 and 1.23. The machine was busier this time (another session's
whole-workspace test run outside the slots): the cello timed beside it also read 236 where it
read 218, so the ratio is the reading. Round 8 adds one multiply-add a control tick (the
settle); the convolver's reset at a note's start clears nothing at rest.

## Round 9: the onset's colour, the alto's soft swell (v36, DSP 31, 2026-12-21)

The coordinator's order from round 8's list: the onset's colour, then clip 03; the bore's Q from
the takes; the brightness's own motion; tenor C♯5–E♭5's soft breath and the cells. Each was
taken to the reference first (winds/w0 round 9, `docs/winds/analysis.md` §13, v36, w0 at
51fd4b659), one change at a time, against the same takes; what held was ported.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. The onset brighter than the takes' (mf +4.0 / +2.5 / +1.1 dB at 25–50 / 50–100 / 100–200 ms, model minus takes, brightness re the held note) | The takes' mf onsets come in 0.8–1.9 dB under their held level and darker (a softer reed motion is a darker one). The model's loop beats from 25 ms at its tuned breath: a 3–6 % dip of the mouth pressure after the tongue moved alto C♯4 / A♭4 mf's onset brightness under 0.1 dB and their level 0.0–0.2 dB. Saturated, the loop cannot carry the course; v34's settle lowered only the level after it | **v36**: the mf onset's tilt −3 e^(−t/80 ms) dB an octave from the tongue's release, turned about the note's power octave (the voice's `piv`, as v24's wander): the power holds, the loudness dips with the colour as the takes' does. A stand-in for the swell the loop cannot express | Engine, 33 cells × 4 seeds, mf: the brightness gap −0.2 / −0.4 / +0.1 dB; the level −1.1 / −0.2 / −0.1 dB re held (takes −1.9 / −0.8 / −0.2); the 2 ms attack peak 1.3 dB (takes 1.4; the reference's v35 1.7) |
| 1b. Clip 03 (alto C♯4 pp) peak +0.35 dB over DSP 29 | The alto's pp takes come in 6–13 dB under their held level at 25–50 ms (the tenor's at it); round 8's push at pp brought the model in at full level | **v36**: v34's settle per instrument, the alto's pp (and p) 0.75 over 100 ms, level only | Clip 03, 8 seeds: peak 2.86 → **1.14 dB** re steady (DSP 29 2.51; its take swells to −4.6), rise 42 → 99 ms (take 271). The alto's pp cells rise in 92–232 ms, no gate |
| 2. The bore's Q 1.3–2.2× a real tenor's | not measured from the takes: the release's last ring-down (`taildecay.py`) reads 54–1165 dB/s, scattered by source — the takes' ends are edited or still breath-driven, and none of the 500 is tongued shut | none | open: the rise, once the breath is refitted per wall-loss factor, is the next way |
| 3. The brightness's own slow motion | not this round | — | — |
| 4. Tenor C♯5–E♭5 soft breath; cells | not this round | — | battery 39 → 38 (tenor C4 mf BLUNT 3 → 2 seeds) |

**Tried and not kept** (`analysis.md` §13): the mouth pressure's own settle (`settle_gamma`,
3 and 6 %; no gain on a beating loop); no tongue overshoot (the same); the onset colour turned
about the **loudness** octave (oc1–oc3: 15 gate failures where v35 had 22 in the reference, by
raising the level 1–1.4 dB at 25–100 ms and the attack peak to 2.5 dB, over every class's takes:
four BLUNT cells hidden by an attack too loud, which no gate reads — MODELLING M67).

### What the engine takes

- `halitus_data.rs` from v36: `SETTLE` per instrument (`[[(a, ms); 5]; 2]`) and `ONSET_COLOUR`
  (A, tau per instrument and dynamic; mf only). `emit_halitus.py --check`: the same bytes; it
  asserts the pivot is the power one and that the mouth pressure does not settle.
  `halitus_rad.bin` unchanged.
- `halitus_player.rs`: `Articulation::onset` (the two neighbour dynamics' amplitudes),
  `Tick::oc` = −Σ a e^(−(t − t_rel)/τ), one `exp` a control tick at mf; the settle reads its
  instrument's table (`Breath::settle(inst, d, c)`).
- `halitus_voice.rs`: `ds += oc`, and the level turned about `piv` with the wander's
  (`exp2(−(cw + oc) · piv · log2(10)/20)`).
- No re-tune: both courses are gone (e^(−6)) before the tuner's held window.
- `DSP_VERSION` 31.

### The listener, DSP 30 against DSP 31

Rust, 8 seeds, the same takes (`battery-v20.json`); medians, and how many seeds fail a gate:

| Clip | peak re steady (dB), take | rise (ms), take | gates, DSP 30 | gates, DSP 31 |
|---|---|---|---|---|
| 01 alto A♭4 ff | 1.15 → 1.15, 0.84 | 54 → 54, 58 | 0/8 | 0/8 |
| 02 alto C♯4 mf | 3.07 → 3.07, 1.64 | 47 → 54, 176 | 0/8 | 0/8 |
| 02 with «Aire» +9 dB | 3.10 → 3.06 | 47 → 55 | AIR 8/8 (meant) | AIR 8/8 (meant) |
| 03 alto C♯4 pp | 2.86 → **1.14**, −4.61 | 42 → 99, 271 | 0/8 | 0/8 |
| 04 alto A♭3 ff | 3.89 → 3.89, 3.43 | 32 → 32, 36 | GRAIN 2/8 | GRAIN 2/8 |
| 05 tenor D3 f | 4.68 → 4.68, 1.15 | 63 → 63, 74 | 0/8 | 0/8 |
| 07 alto A♭4 ff, vibrato | 1.15 → 1.15, 0.89 | 64 → 64, 46 | DRY 8/8, ATTACK 3/8 | DRY 8/8, ATTACK 3/8 |

02's peak is its waveform's at 2 ms: the onset colour holds the power, so the peak stays; its
brightness at 25–100 ms is what moved (the battery above). 07's ATTACK is on seeds 1, 2 and 5
in both; round 8's table wrote 2/8 for DSP 30, a misreading of its own log (3/8).

**The 33 matched cells** (Rust, 4 seeds, 132 renders): DSP 30 39 gate failures, DSP 31 38.

**G8** (16 seeds): the core 36 pass on every seed; of all 60, 59, tenor B♭2 f on one seed as
before (+0.75 cents).

**The gate seed**: 01–05 pass; 02 «Aire» AIR (meant); 07 DRY (its take's). The port's distance
to the Python renders (`escucha5`'s, v27, fixed; the gate's log called them v36 until round 10
corrected its label): in `C:\projects\winds-archive\rust-work\r9\gates31.log`; the clips
in `C:\projects\winds-archive\escucha-rust\dsp31\` (on C: while F: is full; the round's other
logs beside the gates' log).

### The golden, tests and cost

**The golden**: `CANTUS_GOLDEN_DUMP` against DSP 30's dumps. The alto phrase −13.77 → −13.80
dBFS, max |Δ| 0.070, the difference −28.7 dB re the phrase; the tenor line −14.53 → −14.53 dBFS,
max |Δ| 0.012, −47.7 dB. Alto `0x5e9223f266d8eb35`, tenor `0x26319d3d69e05e49`.

**Tests** (Windows):
- `cantus-dsp --lib -- halitus aula`: 44 tests; 43 passed before the golden was re-pinned (the
  new `v36s_onset_colour_darkens_the_mf_onset_only` and the per-instrument settle among them),
  the golden failing as it must; after the re-pin 44/44.
- `cantus-engine`: `inst_halitus` 7/7, `halitus_image` 1/1, `inst_contract` 59/59, `null_tests`
  26/26 and `rt_memory`'s `halitus_never_allocates_on_the_audio_thread`;
- clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on the
  changed files are clean; `emit_halitus.py --check`: the same bytes;
- the reference (winds/w0): `run.py winds`, 77 tests, OK (1 skipped), `RoundNine` among them.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10. The machine was loaded (another project's whole CI ran beside
the slot): Halitus read 422–564 ns/frame (median 456) against Arcus's cello's 314–457 timed
beside it (median 374), a ratio of 1.10–1.35, **median 1.23** (round 8 1.22, round 7 1.23; ≤ 2
asked). The ratio is the reading; round 9 adds one `exp` a control tick at mf.

## Round 10: the colour law's ring; the bore's damping, the breath and the low tenor (v37, DSP 32, 2026-12-21)

The coordinator's order from round 9's list: the onset at ff and pp; the bore's Q sized from the
rises with the breath refitted per wall-loss factor, on held-out cells; the brightness's own
motion; tenor C♯5–E♭5's soft breath; the cells. Each was taken to the reference first (winds/w0
round 10, `docs/winds/analysis.md` §14, v37), one change at a time, against the same takes; what
held in the engine was ported.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. The onset at ff and pp brighter than the takes' at 50–200 ms | v7's 8 Hz Butterworth, run forward and back, overshoots a step 3.2 % about 80 ms after the tongue's release: every attack brightened ~0.3 dB an octave over its held colour, a filter's ring | **v37**: the colour law's smoothing critically damped (two real poles, −3 dB at 8 Hz as before, no overshoot); nothing fitted | Reference, 33 cells × 2 seeds, brightness gap at 25–50 / 50–100 / 100–200 ms: ff −0.2 / +1.4 / +0.5 → −0.7 / +0.8 / +0.5 dB, pp −0.2 / +1.7 / +1.9 → −0.0 / +1.2 / +1.9; per cell the alto ff's mean gap 1.60 → 1.28. Engine, 4 seeds, per cell against the takes: the 2 ms attack peak's mean error alto ff 0.58 → 0.38 dB, tenor ff 0.69 → 0.42, tenor pp 0.74 → 0.41 (alto mf 0.88 → 0.98); the rise's tenor mf 48 → 36 ms, tenor pp 38 → 26 |
| 1b. "The pp attack peak 0.6 dB against the takes' 1.6" | a class median over two instruments: the alto's pp takes swell (+1.0, IQR −4.3..+2.3), the tenor's do not (+2.7) | none: per instrument the model is inside both (alto −0.2, tenor +3.2) | — |
| 1c. The alto's onset 1–1.8 dB brighter than its takes' at every dynamic | not found: a later onset colour (ff, pp) and a longer one (mf), fitted on alto 56, 66, 73, gave the held-out 61, 68, 78 no gain (mean gap ff 1.03 → 1.00, mf 1.97 → 1.98, pp 0.73 → 1.70) and slowed the rises | not kept | — |
| 2. The bore's Q | **not sized by the rises**: with the held level kept, wall losses ×1.25–2 change the onset only through the breath they ask for. At ×1.5 tenor B♭2 mf asked ×1.19 the breath and rose in 70–76 ms (takes 56–100; the model 170); the control, that breath on the old bore, rose in 72–84, and ×1.5 at the old breath in 164 (analysis 14.4, MODELLING M68). ×2 loses B♭2 and D3 mf | none | open, and harmless to what the listener reads; round 8's M66 (the slow low notes are the bore) was wrong: they are the breath |
| 2b. Tenor B♭2's slow rise (the breath near threshold) | the reference's v38: +6 % at mf, +12 % at p/pp from A♭2 to B♭2 — its three cells 4 → 0 gate failures, mf 116–184 → 84–110 ms | **not ported**: the Rust voice, re-tuned on 16 seeds, kept +12.5 % / +18.8 % at B♭2 (its first tries did not hold); the rises came in (mf 122–242 → 78–108 ms) but the held level moved 0.25–0.39 dB at 2–20 Hz (GRAIN; takes ≤ 0.08), pp's air rose 4 dB over every take, and B♭2 p left its octave on G8's seeds: battery 38 → 40, G8 59 → 58 | the engine keeps DSP 31's breath at A♭2–B2 and the push; v38 waits for the engine's B♭2 to hold it as the reference does |
| 3. The brightness's own motion | the total colour motion (h2–h8 re the total, 0.3–2 Hz) matches: model 0.28 dB, takes 0.29 (33 cells); what is missing is the share apart from the level, which needs colour moved off the breath's law to a drive of its own at the same total | none | open |
| 4. Tenor C♯5–D5 soft | their pp's highest breath try is f's breath within 2 %, and on their own they play the bore's lower mode with the note: f's breath is already the softest that holds. The palm keys (side holes near the top that vent the lower mode) are what the model's row of holes lacks | none | open: the palm keys |

### What the engine takes

- `halitus_data.rs` from v37: `LAW_CRIT`. `emit_halitus.py --check`: the same bytes.
  `halitus_rad.bin` unchanged.
- `halitus_noise.rs`: `Biquad::crit` (the bilinear transform of wc²/(s² + 2wc s + wc²), wc =
  2π fc/√(√2 − 1), no prewarping, as scipy's `bilinear`) and `Biquad::law` (crit when
  `LAW_CRIT`, else v7's Butterworth).
- `halitus_bore.rs`: the attack's, the accent's and the release's 8 Hz breath tables through
  `filtfilt_law`; `halitus_player.rs`: the held breath's causal pair `w8` through `Biquad::law`.
- No re-tune (the colour is after the loop; the tuner's held window does not see it).
- `DSP_VERSION` 32.

### The listener, DSP 31 against DSP 32

Rust, 8 seeds, the same takes (`battery-v20.json`); medians, and how many seeds fail a gate:

| Clip | peak re steady (dB), take | rise (ms), take | gates, DSP 31 | gates, DSP 32 |
|---|---|---|---|---|
| 01 alto A♭4 ff | 1.15 → 1.05, 0.84 | 54 → 61, 58 | 0/8 | 0/8 |
| 02 alto C♯4 mf | 3.07 → 2.86, 1.64 | 54 → 64, 176 | 0/8 | 0/8 |
| 02 with «Aire» +9 dB | 3.06 → 2.89 | 55 → 63 | AIR 8/8 (meant) | AIR 8/8 (meant) |
| 03 alto C♯4 pp | 1.14 → 1.15, −4.61 | 99 → 102, 271 | 0/8 | 0/8 |
| 04 alto A♭3 ff | 3.89 → **3.43**, 3.43 | 32 → 35, 36 | GRAIN 2/8 | GRAIN 2/8 |
| 05 tenor D3 f | 4.68 → 4.69, 1.15 | 63 → 74, 74 | 0/8 | 0/8 |
| 07 alto A♭4 ff, vibrato | 1.15 → 1.04, 0.89 | 64 → 77, 46 | DRY 8/8, ATTACK 3/8 | DRY 8/8, ATTACK **5/8** |

The peaks come down toward the takes' (the ring had lifted the attack's loudness); the rises,
read on the loudness, lengthen by 3–13 ms for the same reason, nearer the takes' on 01 and 05
and further on 07, whose take rises faster (46 ms) than clip 01's take of the same note (58).

**The 33 matched cells** (Rust, 4 seeds, 132 renders): DSP 31 38 gate failures, DSP 32 39 (tenor
C4 mf BLUNT on one more seed: its peak 2.9–3.1 → 2.6–2.8 dB, takes 3.2–5.1).

**G8** (16 seeds): the core 36 pass on every seed; of all 60, 59, tenor B♭2 f on one seed as
in rounds 8 and 9 (+0.75 cents).

**The gate seed**: 01–05 pass; 02 «Aire» AIR (meant); 07 DRY (its take's). The port's distance
to the Python renders (`escucha5`'s, v27, fixed: they measure the voice's drift from round 5's
reference, not the port's error at v37), median JND, DSP 31 → 32: 01 0.41 → 0.41, 02 2.33 →
2.37, 02 «Aire» 2.19 → 2.33, 03 0.83 → 0.83, 04 0.35 → 0.35, 05 0.55 → 0.55, 07 0.37 → 0.37.
The gate's log had labelled those renders `m.LATEST`; round 10 corrected the label (round 9's
paragraph above too). The log is `C:\projects\winds-archive\rust-work\r10\gates32.log`, the
clips are in `C:\projects\winds-archive\escucha-rust\dsp32\`, and the round's other logs are
beside the gates' log.

### The golden, tests and cost

**The golden**: `CANTUS_GOLDEN_DUMP` against DSP 31's dumps. The alto phrase −13.80 → −13.83
dBFS, max |Δ| 0.113, the difference −31.4 dB re the phrase; the tenor line −14.53 → −14.53 dBFS,
max |Δ| 0.019, −45.4 dB. Alto `0x74ebbce30740c851`, tenor `0x3580900a6664ba49`.

**Tests** (Windows):
- `cantus-dsp --lib -- halitus aula`: 45 tests; 44 passed before the golden was re-pinned (the
  new `v37s_the_colour_law_rises_without_overshoot` among them), the golden failing as it must;
  after the re-pin 45/45.
- `cantus-engine`: `inst_halitus` 7/7 (block-size independence at 48 and 44.1 kHz, every key at its
  default touching no sample, the one-voice cost), `inst_contract` 59/59, `halitus_image` 1/1,
  `null_tests` 26/26, `rt_memory` halitus 1/1;
- clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on the
  changed files: clean; `emit_halitus.py --check`: the same bytes;
- the reference (winds/w0): `run.py winds`, 80 tests, OK (1 skipped), `RoundTen` among them.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10. Halitus read 256–362 ns/frame (median 259) against Arcus's cello's
219–261 timed beside it (median 220), a ratio of 1.16–1.39, **median 1.17** (round 9 1.23 on a
loaded machine; ≤ 2 asked). The 1.39 is the first run, cold. Round 10 changes no work per
sample: the critically damped law is the same biquad as the Butterworth, with other coefficients.

## Round 11: tenor B♭2 between Rust and Python; the mf note's bloom (v39, DSP 33, 2026-12-21)

The coordinator's order from round 10's list: find where the engine's tenor B♭2 differs from the
reference's at v38's firmer breath, fix the engine, and port v38 only if the battery and G8 hold;
the alto's onset (clip 07 rises in 77 ms, its take in 46); the palm keys (tenor C♯5–E♭5); the
colour's motion apart from the level. Each was taken to the reference first (winds/w0 round 11,
`docs/winds/analysis.md` §15, v39); what held in the engine was ported.

**The score against real playing** (Rust, DSP 32 → 33, the same takes):
- the 33 matched cells (4 seeds, 132 renders): **39 → 29 gate failures** (tenor B♭2 mf's slow
  attack and tenor D3 / C4 mf's blunt peak gone; tenor B♭4 mf 5 → 3; nothing new, no cell worse);
- the held mf note's course against its takes (level and brightness re 1.5–2.4 s, four windows
  0.2–1.8 s; mean |error|, dB), on the notes the change was **not** fitted on: alto 0.18 / 0.83 →
  0.21 / 0.37, tenor 0.89 / 1.25 → **0.15 / 0.25**; on the fitted notes alto 0.19 / 1.22 →
  0.14 / 0.55, tenor 0.67 / 1.25 → 0.24 / 0.36;
- the 12 mf cells: the 2 ms attack peak inside its takes' range 8 → 9 (mean distance to the
  takes' median 1.16 → 0.93 dB), the rise inside its takes' range 7 → 10 (mean distance 42 → 27
  ms);
- G8 as before (core 36/36 on 16 seeds, all 60 at 59); the clips: below.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. Tenor B♭2: the reference holds v38's firmer breath, the engine does not | **no Rust–Python difference.** The engine's trace (`examples/halitus_trace.rs`: one note's loop inputs and pressure at 96 kHz) fed to the reference's loop: the 31 modes' w, Q, C and d the same, the mouthpiece pressure within 1.1e-12 over 0.3 s; the inputs (push, opening, mouth pressure, embouchure, flow noise, detune) the same process (8 seeds swapped: the same rises and grain). v38 held in the reference only through its render's breath search (`GAMMA_TRIES`: mf seed 6 and pp seed 2 failed the octave check at the nominal breath and were rendered at ×0.97), and the note at that breath is a near-octave reed in both: odd partials re even −3.8 to −7.9 dB (reference), −2.8 to −6.3 (engine), where 15 takes read −0.7 to +7.2 and v37 +5.9 to +8.4. The octave check passes anything above −15 dB | **v38 withdrawn** (v39 resets the offsets to v37's); nothing to fix in the engine | — |
| 1b. B♭2's slow start at v37's breath (mf 116–232 ms, takes 56–100) | the reed's start at the lowest note, in both: a looser embouchure keeps the note's parity but rises in 110–174 ms; a stronger attack overshoot rises in 80–94 by landing near the octave. The bore's balance there is a real tenor's (research only) | none; part of the slow reading was the bloom's (item 2), which v39 gives: the engine's B♭2 mf 211 → 128 ms | open |
| 2. Clip 07 rises in 77 ms, its take in 46 | **not its attack**: its loudness reaches 0.82–0.92 of the steady by 100 ms and the later note is louder, so the 90 % point comes late; without vibrato the same seeds rise in 61 ms. Over Iowa's 24 alto ff notes played both ways, vibrato slows the takes' measured rise by 20 ms (median) and the engine's by 9; the engine's vibrato rises (59 ms) sit under the takes' (67): 07's take is a fast one | none at ff | ATTACK 5/8 as before |
| 2b. What the takes do that the model did not: **the mf note blooms** | against 1.5–2.4 s, the takes' held mf note is +0.7–1.5 dB louder and +0.9–1.8 dB brighter for about a second, gone by ~1.8 s (alto 18 takes, tenor 19); the model held both flat. Rounds 8–9 read the onset against 0.7–1.2 s, inside the bloom (MODELLING M70) | **v39** (`data::BLOOM`, `Articulation::bloom`): at mf the breath's level (tenor +7 %, alto 0) and its colour (both +8 %) flat from the tongue's release to t1 (alto 0.7 s, tenor 0.9) and a raised cosine to nothing at t2 (1.5 / 1.8 s); the loop untouched. Fitted on alto 56, 66, 73 and tenor 46, 55, 65, judged on 61, 68, 78 and 50, 60, 70 | above (the score) |
| 3. The palm keys | not reached this round | none | open |
| 4. The colour's motion apart from the level | not reached this round (the alto's bloom moves its colour without its level for a second, a slow share the 0.3–2 Hz reading does not see) | none | open |

Tried and not kept (numbers in `analysis.md` §15): v38 (above); the tongue's pivot at B♭2 (0.5–3.2:
1.8 best, the grain's residual 0.25–0.3 dB stays); a looser embouchure and a larger attack
overshoot (1b); four other blooms (b1–b3: more level for the alto, other windows: held-out
colour 0.28–0.43 against v39's 0.36 at more level error, or more mf gates); b5, the alto's onset
colour over 150 ms (the onset's colour nearer the takes', the rises 12–24 ms slower).

### What the engine takes

- `halitus_data.rs` from v39: `BLOOM` (level share, colour share, t1, t2 per instrument and
  dynamic; mf only). `emit_halitus.py --check`: the same bytes. `halitus_rad.bin` and the
  tuning table unchanged (the bloom is after the loop: the tuner's held window does not see it).
- `halitus_player.rs`: `Articulation::bloom` (the two dynamics a velocity sits between, as the
  settle's), the raised cosine on `b30` and `b8` in `tick()`; with the table at zero the voice
  renders DSP 32's golden to the bit.
- `examples/halitus_trace.rs`: one note's loop inputs and pressure, for the next Rust–Python
  comparison.
- `DSP_VERSION` 33.

### The listener, DSP 32 against DSP 33

Rust, 8 seeds, the same takes (`battery-v20.json`); medians, and how many seeds fail a gate:

| Clip | peak re steady (dB), take | rise (ms), take | gates, DSP 32 | gates, DSP 33 |
|---|---|---|---|---|
| 01 alto A♭4 ff | 1.05 → 1.05, 0.84 | 61 → 61, 58 | 0/8 | 0/8 |
| 02 alto C♯4 mf | 2.86 → 3.75, 1.64 | 64 → **51**, 176 | 0/8 | 0/8 |
| 02 with «Aire» +9 dB | 2.89 → 3.81 | 63 → 51 | AIR 8/8 (meant) | AIR 8/8 (meant) |
| 03 alto C♯4 pp | 1.15 → 1.15, −4.61 | 102 → 102, 271 | 0/8 | 0/8 |
| 04 alto A♭3 ff | 3.43 → 3.43, 3.43 | 35 → 35, 36 | GRAIN 2/8 | GRAIN 2/8 |
| 05 tenor D3 f | 4.69 → 4.69, 1.15 | 74 → 74, 74 | 0/8 | 0/8 |
| 07 alto A♭4 ff, vibrato | 1.04 → 1.04, 0.89 | 77 → 77, 46 | DRY 8/8, ATTACK 5/8 | DRY 8/8, ATTACK 5/8 |

Only clip 02 is at mf, so only 02 moves. Its attack peak rises 0.9 dB over its one take's (1.64),
and its colour blooms brighter at the start, as the takes' do. Its cell's three takes read
0.52 / 1.64 / 2.92 dB, and the cell (4 seeds) 2.07 → 2.75, still inside them. The peak's reading
is against the held note late on, and the bloom makes the start louder in loudness (sones)
through its brightness.

**G8** (16 seeds): the core 36 pass on every seed; of all 60, 59, tenor B♭2 f on one seed as in
rounds 8–10 (+0.75 cents).

**The gate seed**: 01–05 pass; 02 «Aire» AIR (meant); 07 DRY (its take's), no longer ATTACK on
seed 0. The port's distance to `escucha5`'s fixed v27 renders, median JND, DSP 32 → 33: 02 2.37 →
2.23, 02 «Aire» 2.33 → 2.19, the others unchanged (01 0.41, 03 0.83, 04 0.35, 05 0.55, 07 0.37).

Where things are:
- the gate log: `C:\projects\winds-archive\rust-work\r11\gates33.log`;
- the clips: `C:\projects\winds-archive\escucha-rust\dsp33\`;
- the round's other logs, beside the gate log: `b33-r33.txt`, `courses-r33.txt`,
  `mfpeaks-r33.txt` and `clips-r33.txt`.

### The golden, tests and cost

**The golden**: `CANTUS_GOLDEN_DUMP` against DSP 32's dumps (rendered with the bloom table at
zero, which reproduces 32's hashes to the bit).
- The alto phrase: −13.83 → −13.81 dBFS, max |Δ| 0.042, the difference −30.4 dB re the phrase.
- The tenor line: −14.53 → −14.40 dBFS, max |Δ| 0.074, −25.5 dB.
- The hashes: alto `0x82d7e22c5abd9ded`, tenor `0x02421910d93e44c5`.

**Tests** (Windows):
- `cantus-dsp --lib -- halitus aula`: 46 tests. Before the re-pin, 45 passed and the golden
  failed, as it must; the new `v39s_the_mf_note_blooms_then_relaxes` was among the 45. After
  the re-pin, 46/46.
- `cantus-engine`, 94/94:
  - `inst_halitus` 7/7: block-size independence at 48 and 44.1 kHz, every key at its default
    touching no sample, and the one-voice cost;
  - `inst_contract` 59/59;
  - `halitus_image` 1/1;
  - `null_tests` 26/26;
  - `rt_memory` halitus 1/1.
- Clean: clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on
  the changed files. `emit_halitus.py --check`: the same bytes.
- The reference (winds/w0): `run.py winds`, 81 tests, OK (1 skipped), `RoundEleven` among them.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10 pass.
- Halitus read 251–253 ns/frame against Arcus's cello's 211–218, timed beside it.
- The ratio was 1.16–1.19, **median 1.19** (round 10's was 1.17; at most 2 is asked).
- The bloom costs one cosine per control tick, at 3 kHz, at mf only.

The log is `r11\cpu33.log`.

## Round 12: the palm keys, the colour's own motion, B♭2's register, the cells (v40, DSP 34, 2026-12-21)

The coordinator's order from round 11's list:
1. The palm keys (tenor 71–75 played soft).
2. The colour's motion apart from the level, with the alto's bloom measured first by round 8's
   method.
3. Tenor B♭2's start: a path into the fundamental that avoids the near-octave reed, and an octave
   check that catches a balance under the takes'.
4. The cells, worst first.

Each item was taken to the reference first (winds/w0 round 12, `docs/winds/analysis.md` §16,
v40). What held was ported. The names: tenor 71–75 are concert B4–E♭5, written C♯6–F6. Rounds
8–11 called 71–72 "C♯5–D5"; the MIDI numbers were right.

**The score against real playing** (Rust, DSP 33 → 34, the same takes):
- **The 33 matched cells** (4 seeds, 132 renders): **29 → 26 gate failures**. Tenor B♭2 ff's
  GRAIN is gone (the level at 2–20 Hz 0.28 → 0.07–0.11 dB; takes 0.04–0.10), and no cell is
  worse.
- **B♭2's register:** its odd partials against the even read −6.1 to −4.1 at ff and −7.5 to −4.8
  at f; both now read +5.3 to +7.1. Its takes read +1.7 to +7.2; that was a near-octave reed.
- **The trade:** B♭2 ff's rise went 64–78 → 84–266 ms. Its takes rise in 34 and 46 ms, with one
  swell at 480. The fundamental starts slowly at the lowest note (item 3).
- **G8** (16 seeds): **60 of 60**, the core 36 on every seed. Tenor B♭2 f, which failed on one
  seed in rounds 8–11, now holds.
- **A note that was not one:** tenor E♭5 played at any velocity between mf and f sounded
  2–4 semitones off (738 / 489 / 557 Hz for 622). It is fixed (item 4). No gate saw it, because
  every gate plays the five dynamics only (MODELLING M71).
- **The seven clips:** byte-identical to DSP 33's. None plays these notes.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 1. The palm keys: tenor 71–72 p/pp borrow f's breath | At every sounding breath under 0.60 the loop's only regime is a multiphonic: 0.595 and 0.977 f and their sums; 71 sits +4.4 dB over its lower band, 72 +0.4, on every seed. A firmer start (overshoot to 0.35) and the embouchure (zeta, the reed's resonance and damping) leave it within 1 dB. The model's lower mode sits at 0.58–0.60 of the note where a measured tenor's sits at 0.51–0.54 (research only). A 1.2 mm register vent puts the model's margins on the measured ones and holds 71–72 clean, but loses 73 and 75; no vent and reed together hold 70–75. The real tenor plays F6 over a lower mode stronger than its note's, so the bore alone does not choose these notes. The player's side (the vocal tract's resonance, Chen, Smith & Wolfe 2008) is what the model lacks | none | open: a vocal tract in series with the reed |
| 2. The colour's motion apart from the level | Round 8's measure: the bloom moves the brightness more (0.093 → 0.126 dB/s) and on its own a little (residual 0.089 → 0.099 dB/s; takes 0.22–0.28). At the alto it moves the level with it: the slope on the level 0.56 → 1.24 dB/dB, takes 0.51–0.57 | none | open: the player's voicing (round 8's drifts moved the loudness or the level against the colour) |
| 3. B♭2's register and start | The octave check (odd over −15 dB) passed a near-octave reed. B♭2 f and ff were tuned at x1.03 / x1.00 (0.561 / 0.57), the near-octave zone, which reads −3 to −9 dB. The fundamental plays at 0.47–0.52 (+4.6 to +6.4 dB, and 1.5 dB louder). No global floor works, since real tenor C4 pp reads −10.2 (M72) | **v40**: `PARITY_FLOOR`, a floor per note where the takes set one (B♭2 −3 dB, 2.3 under its 15 takes' lowest), read by the reference's search, the tuner and G8. The table's B♭2 f and ff were tuned again on 16 seeds: x0.94 and x0.91 | the battery and G8 above. The start into the fundamental stays slow: at 0.519 it is 62–530 ms over 6 seeds whatever the breath. A firmer start lands in the octave (overshoot 0.2: −20 to −3 dB) and stays there, so every fast path still goes through the octave's side |
| 4a. Alto F♯5 mf AIR (1–2 kHz −28 to −34, takes −45 to −51) | Every dynamic of alto 78 plays the scaled bore's lower mode (scale 1.66, round 6's way to the top notes). Its note-mode resonance near 1.66 f = 1.23 kHz sits between the note's first two partials, where the breath's noise rings. On its own mode (scale 1.004, x0.94, which holds on 16 seeds at mf only) the air is −43.0, but the attack goes blunt (0.1 dB, takes 0.9–1.8) and slower (71 ms, takes 34–56) | none (the engine blends the scale between dynamics, and the others hold only at 1.66) | open |
| 4b. Tenor E♭5 between mf and f | mf plays the note's own mode (scale 0.98), f and ff the scaled bore's lower mode (1.71). The voice blended the scale with the velocity. f and ff tuned again from the note's own mode come back to 1.71 | **`voice::by_dynamic_start`**: a start between two dynamics whose scales differ by over 5 % takes the nearer one's breath, scale, pivot and held level whole, the level moved along the tuner's loudness law (`LAW_LUFS`). Every other place renders as before, to the bit (tested over the whole table every 0.05 of a dynamic; one pair qualifies) | between mf and f: the note, from the nearer anchor; mid-note controller moves unchanged (the scale stays the start's) |
| 4c. Tenor C4 pp ATTACK and DRY | one take (26 ms, a swell) | none on one take | — |
| 4d. Tenor B♭2 ff GRAIN | the near-octave reed (item 3) | v40 | gone |

### What the engine takes

- `halitus_tuning.rs`: tenor 46 f `[0.97547, 0.94, +5.64, −13.54, 0.89]` and ff
  `[0.97544, 0.91, +8.01, −10.63, 1.01]` (were x1.03 and x1.00; the pivot falls from 1.98 to
  0.89–1.01, since the near-octave reed had its power at 2 f). Every other cell is unchanged to
  the bit (`patch_tuning.py`).
- `halitus_voice.rs`: `by_dynamic_start`, `LAW_LUFS` and `REGISTER_JUMP`; `Voice::start` uses it.
  `move_dynamic` keeps the blend (the scale stays the start's). The trace and profile examples
  use it too.
- `halitus_data.rs`: the version string only (v40; `PARITY_FLOOR` is the tools').
- The tools: `tune_halitus.py` and `gate_halitus.py` read the floor through `modal_sax.in_octave`.
- `DSP_VERSION` 34.

### The listener, DSP 33 against DSP 34

The seven clips are byte-identical to DSP 33's: none plays tenor B♭2 f/ff or E♭5. The gate
seed's readings are unchanged (02 2.23, 02 «Aire» 2.19, 01 0.41, 03 0.83, 04 0.35, 05 0.55, 07
0.37 JND).

Where things are:
- the gate log: `C:\projects\winds-archive\rust-work\r12\gates34.log`;
- the clips: `C:\projects\winds-archive\escucha-rust\dsp34\`;
- the round's other logs, beside the gate log: `b33-r34.txt`, `hold-*.txt`, `lomode12.txt`,
  `unsw12.txt`, `coupling-py.txt`, `rise46-*.txt`, `oelow-*.txt`, `air78.txt` and
  `between75.txt`.

### The golden, tests and cost

**The golden** did not move: alto `0x82d7e22c5abd9ded`, tenor `0x02421910d93e44c5`, as in DSP 33.
The alto phrase plays 61, 66 and 56, the tenor line 50; neither plays tenor B♭2 f/ff or E♭5
between mf and f. `DSP_VERSION` is still bumped, because those notes sound otherwise.

**Tests** (Windows):
- `cantus-dsp --lib -- halitus aula`: 48/48. The two new tests are among them:
  `a_start_never_blends_two_registers_scales` and
  `v40s_b_flat_2_loud_breath_sits_under_the_near_octave_reed`. The golden is among them too,
  unchanged.
- `cantus-engine`, 94/94:
  - `inst_halitus` 7/7;
  - `inst_contract` 59/59;
  - `halitus_image` 1/1;
  - `null_tests` 26/26;
  - `rt_memory` halitus 1/1.
- Clean: clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on
  the changed files. `emit_halitus.py --check`: the same bytes.
- The reference (winds/w0): `run.py winds`, 83 tests. RoundTwelve's second test failed on a
  1.5 s render, where the near-octave reed has not yet settled (−2.5 dB). It renders 2.5 s now,
  as measured, and RoundTwelve passes 2/2.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10 pass.
- Halitus read 249–255 ns/frame against the cello's 209–218, timed beside it.
- The ratio was 1.16–1.21, **median 1.18**.
- The start rule runs once a note; nothing changes per sample.

The log is `r12\cpu34.log`.

## Round 13: the bottom octave's colour, B♭2's start, alto F♯5, the palm keys' tract (v41, DSP 35, 2026-12-21)

The coordinator's order:
0. Listening clips of the notes that changed, DSP 33 beside DSP 34 and 35 and a take: tenor B♭2 f,
   B♭2 ff, tenor E♭5 between mf and f (08–10), with a `NOTAS.txt` in Spanish.
1. B♭2's start into its fundamental, within its takes' 34–100 ms and never through the octave.
2. Alto F♯5 on its own mode at every dynamic.
3. The palm keys with a vocal tract in series with the reed, sized from published measurements
   only, off by default unless the battery improves.
4. The cells, worst first.

Each item was taken to the reference first (winds/w0 round 13, `docs/winds/analysis.md` §17,
v41). What held was ported.

**The score against real playing** (Rust, DSP 34 → 35, the same takes):
- **The bottom octave's colour, which no gate reads:** the held fundamental's share of the whole
  (dB; the partial within 6 % of f re the spectrum over 0.5 f, a 1 s window, 4 seeds):

  | | 44 soft / mid / loud | 46 soft / mid / loud | 50 mid / loud |
  |---|---|---|---|
  | DSP 34 | −1.1 / −2.6 / −1.6 | −2.1 / −3.8 / −3.1 | −3.2 / −4.0 |
  | **DSP 35** | **−6.2 / −9.6 / −13.1** | **−8.7 / −11.3 / −15.3** | **−5.7 / −8.1** |
  | the takes | −14.4 / −14.1 / −14.5 | −13.5 / −11.5 / −16.3 | −11.8 / −29.4 |

  (44: 7 takes, 46: 9, 50: 3; SaxTimbre, VCSL, Good-sounds; 44 was held out.) B♭2's centroid
  284–314 → 455–480 Hz (takes 609–615).
- **The 33 matched cells** (4 seeds, 132 renders): **26 → 26**, the same flags (tenor B♭2 pp
  ATTACK on one seed, tenor D3 ff AIR on one). Without item 4's turbulence step the colour fix
  alone read 34.
- **B♭2's rises** (4 seeds, ms): ff 84 / 190 / 266 / 122 → 82 / 166 / 130 / 116, mf 86 / 132 /
  134 / 124 → 82 / 118 / 110 / 108, pp 92 / 184 / 138 / 108 → 90 / 184 / 130 / 102. Its takes:
  ff 34 / 46 (one 480), mf 56–100, pp 26 / 116. Item 1 is not closed.
- **G8** (16 seeds): **60 of 60**, the core 36 on every seed; tenor 44–53 in their octave on 4
  seeds × 5 dynamics (`oct13.py`), before and after.
- **The clips:** 01–04 and 07 byte-identical to DSP 34's; 05 (tenor D3 f) moved with the bottom
  octave (below). 08–10 are new.

| Item | Cause | Change | Before → after |
|---|---|---|---|
| 0. Clips 08–10 | — | `escucha-rust\dsp35\`: 08 B♭2 f, 09 B♭2 ff, 10 E♭5 at velocity 0.6 (MIDI 76, between mf and f; 0.7 is MIDI 89, past f, where DSP 33 was already right), each as -dsp33 / -dsp34 / -dsp35 / -toma (SaxTimbre takes from the battery's cells), −23 LUFS | 08/09: the near-octave reed (33), its fundamental too loud (34), the takes' share (35). 10: 493 Hz (33), 621.4 Hz (34 and 35) |
| 1. B♭2's start | Deterministic ~114 ms (v40, 0.519): the fundamental grows last, h3–h4 lead the first 60 ms; the seed spread (62–530 ms) is the colour's wander (all wanders off: 112–114). The modal fit's Q at tenor 46 modes 1–3 is 40 / 48 / 71 (the line it fits 77 / 76 / 78; mode 1's capped by the 1 Hz grid near f / 3 Hz); the measured tenor's 34 / 40 / 39 (research only): the upper modes ring longer | none. Tried: the tongue's release, push, the pressure's ramp, the time behind the tongue, its leak (110–144 ms, none faster); **the reed's opening at rest** (`zeta_start` 0.2 over 60 ms): B♭2 84–88 ms, the reference's battery 18 → 17, but every start speeds alike and most already rise faster than their takes (median \|log rise ratio\| 0.303 → 0.314) | 104 ms (v41's colour) |
| 2. Alto F♯5 on its own mode | Round 12's search from the own mode came back to the scaled bore (1.66) | none. `tune_halitus.py --keep-start 0.1` holds every dynamic on its own mode on 16 seeds (×0.88–0.94), but the battery's alto 78 cells go 9 → 16: mf's 1–2 kHz air −28..−34 → −40..−45 (takes −45..−51), pp and ff 12–20 dB of air at 0.2–1 kHz over their takes, GRAIN at pp: the lower mode under the note | — (DSP 34's 1.66: one register at every dynamic, so the blend holds) |
| 3. The palm keys' tract | Chen, Smith & Wolfe (JASA 129, 415–426, 2011): in the standard range the tract is weak and not tuned to the note (tenor written D6, an expert: 9.2 MPa s m⁻³ at 1350 Hz; written D♯6: 3 at 1039 Hz against the bore's 62); only the altissimo and multiphonic selection tune a strong peak (15–33) | none: `tract` (a resonance in series with the reed) stays a reference trial, off. The published normal tract leaves 71–72 in the multiphonic; 3 at 1039 Hz fixes them at breath 0.55 and loses 75 at 0.49–0.52; a tuned 10 at 1.1 f loses 75 (−60 dB); altissimo strength breaks every note | the bore, not the tract, plays these notes (the lower mode's place, round 12) |
| 4. The bottom octave's colour | The tenor's calibration curve (v19) is +10..+13 dB at 112 Hz and +6..+7 at 141 Hz, points that reach only tenor 44–53's fundamentals. They were fitted on renders that did not play those fundamentals (v5: 50 mf/ff and 46 ff in the octave; v11/v12: 46 mf/ff the near-octave reed) and each later calibration moved the curve it had. Since v40 the fundamental is there and the curve lifts it (MODELLING M73) | **v41**: the tenor's curve held at its 178 Hz value below 178 Hz, pooled and per class (no number fitted; a per-class fit on 46 and 50 failed its held-out notes). With the fundamental down, the loudness law asks 0.7–6.5 dB more level of tenor 44–53 (`refinish_halitus.py --only tenor:44-53`), and v22's turbulence per note, fitted against the lifted whole, is moved down by that level per class | the share table above; battery 26 → 26 |

### What the engine takes

- `halitus_data.rs` (emitted, `VERSION` "v41"): the `TENOR_EQ` rows (112 and 141 Hz points equal
  to the 178 Hz one: pooled −0.35, mid +0.59, loud −2.70 dB) and the tenor's `noise_db` at
  44–54. The alto's rows are unchanged.
- `halitus_tuning.rs`: tenor 44–53's level (+0.7 to +6.5 dB, median +1.6), held level (0 to
  −0.8) and pivot (+0.03 to +1.30), measured again (`refinish_halitus.py --only tenor:44-53`);
  scale and gs unchanged; the alto untouched.
- The tools: `refinish_halitus.py --only inst:lo-hi` and `--state`; `tune_halitus.py
  --keep-start`; `emit_halitus.py` asserts v41.
- `DSP_VERSION` 35.

### The listener, DSP 34 against DSP 35

The seven clips at the gate seed: 01–04 and 07 read as DSP 34 (01 0.41, 02 2.23, 02 «Aire» 2.19,
03 0.83, 04 0.35, 07 0.37 JND; these are distances to escucha5's Python v27 renders). 05 (tenor
D3 f) 0.55 → 1.15 JND: escucha5's v27 had the lifted fundamental too. Against the takes, 05's
excess JNDs: h1 16.8 → 14.2, h3 3.0 → 1.9, h7 2.1 → 1.0, h9 5.8 → 4.7, the noise between partials
0.9 → 0.2; h2 4.3 → 5.4, h4 1.4 → 2.5, h5 4.1 → 5.2, h11 3.7 → 4.8. Its fundamental −3.9 → −8.0
dB re the whole (the note's takes −12 to −29), the centroid 353 → 442 Hz.

Clip 05 over 8 seeds (medians; gate seed): peak re steady 4.69 → 4.99 dB (4.31; take 1.15), rise
74 → 72 ms (96; take 74), air 0.2–1 / 1–2 / 2–4 / 4–8 kHz −45.6 / −47.0 / −44.4 / −53.6 → −45.3 /
−46.8 / −44.4 / −53.4 (takes −45.8 / −45.5 / −45.4 / −51.0); 0/8 seeds fail a gate, as before.

Where things are:
- the gate log: `C:\projects\winds-archive\rust-work\r13\gates35.log`;
- the clips and `NOTAS.txt`: `C:\projects\winds-archive\escucha-rust\dsp35\`;
- the round's other logs beside the gate log: `harm-*.txt`, `h1fit-*.txt`, `v12low.txt`,
  `vhist.txt`, `scan-*.txt`, `rise-wander.txt`, `oct34.txt`, `oct41.txt`, `b33-*.txt`,
  `tune78-keep.txt`, `tract-hold.txt`, `clips05-r3[45].txt`, `clips13-read35.txt`.

### The golden, tests and cost

**The golden:** the tenor's moved, the alto's did not. The tenor line plays 50 (tenor D3), one of
the notes v41 changes. Against DSP 34's dumps (`CANTUS_GOLDEN_DUMP`) it goes −14.40 → −14.32
dBFS RMS, with max |Δ| 0.121 and the difference −13.5 dB re the old. The new hash is
`0x5341c0bca27a03c9`, re-pinned with `DSP_VERSION` 35. The alto stays `0x82d7e22c5abd9ded`,
to the bit, since no alto number changed.

**Tests** (Windows):
- `cantus-dsp --lib -- halitus aula`: 50/50. Two of them are new:
  - `v41s_tenor_calibration_holds_below_178_hz_and_its_turbulence_follows_the_level`: the curve
    is flat below 178 Hz, the alto's rows are v19's, and the turbulence sits at its knots;
  - `v41s_tenor_b_flat_2_carries_its_fundamental_as_its_takes_do`: tenor 46 at mf and ff,
    through the voice, holds the fundamental's share between −18 and −8 dB re the whole, on its
    pitch and octave.

  The golden, re-pinned, is among them.
- `cantus-engine`, 94/94:
  - `inst_halitus` 7/7;
  - `inst_contract` 59/59;
  - `halitus_image` 1/1;
  - `null_tests` 26/26;
  - `rt_memory` halitus 1/1.
- Clean: clippy `-D warnings` on `cantus-dsp` and `cantus-engine`, all targets, and rustfmt on
  the changed files. `emit_halitus.py --check`: the same bytes.
- The reference (winds/w0): `run.py winds`, 85 tests OK (one skipped, as before). The new
  `RoundThirteen` has two tests:
  - v41 differs from v40 only in the calibration and the turbulence;
  - tenor notes over 53 move under 200 Hz only, by less than −25 dB, and the alto renders to the
    bit;
  - B♭2 mf's share is −6 dB or over at v40, and between −18 and −8 at v41.

**CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
inside the build slot: 10 of 10 pass.
- Halitus read 251–256 ns/frame against the cello's 210–214, timed beside it.
- The ratio was 1.18–1.20, **median 1.19** (round 12: 1.18).
- v41 changes numbers only, nothing per sample.

The log is `r13\cpu35.log`.

## Round 14: B♭2's upper partials, tenor 50 and 52, the palm keys' lower mode (nothing in the engine, DSP 35, 2026-12-21)

The coordinator's order:
1. The bottom octave's upper partials: B♭2's h5–h8 about 10 dB under the takes, from the bore's
   upper-mode losses or the reed's nonlinearity, sized from the takes or published data only.
2. Tenor 50 and 52: the fundamentals, and 52 ff's odd partials.
3. B♭2's start, if (1) changes it.
4. The palm keys: the bore's lower mode (0.58–0.60 against 0.51–0.54), UNSW's figure a diagnosis
   only.

Every item went to the reference first (winds/w0, `docs/winds/analysis.md` §18, port-plan §8.10).
**No change held** at the calibration notes and the held-out notes, both seeds, without a note
leaving its regime, so the engine is unchanged: no DSP bump, no golden moved, no table tuned again.
The gates, the battery and the CPU are round 13's.

What was found and tried, in the reference:
- **B♭2's gap is the loop's**, not the radiation's or the curve's: the reed is closed 15 % of the
  period (the apex's round trip), and h6–h7 sit in the notch of that pulse train.
- **The bore**, one change at a time, all rejected:
  - the wall losses ×1.5 gain 0.2 dB, inside the sets' own 2.7;
  - a smaller mouthpiece (1.0–1.3 × the missing apex, v41 1.4) helps tenor 46 and 50 but costs
    held-out 68 (+4 to +6 dB) and 52 ff; fitted again with its own curve (v43), tenor 70 pp
    leaves its note;
  - a lattice sized to the published 800 Hz cutoff changes nothing at the bottom;
  - a curved lay, the reed's resonance, a chambered mouthpiece and the bell change nothing there
    either.
- **The reed's own flow** (−S_r dy/dt, its volume from UNSW's published 3.25 ml tenor reed; v44) is
  the missing piece at B♭2. h6 and h7 come up 7–9 dB, and the 46 cells' residual falls from 6.0–7.1 to
  3.8–4.9 dB. But it is a loss at the reed's band:
  - tenor B♭4 mf stops beating;
  - the alto's top falls 20 dB off its takes;
  - the scores get worse (targets 5.57 → 6.28, held-out 6.32 → 7.25).

  It needs the reed sized per register (a stiffer reed up top, from a published lip-force
  measurement) and the breath law fitted again. That is the next round's first item; in the engine
  it is one multiply-add in `halitus_reed.rs`.
- **Tenor 52**: its takes disagree by 15 dB on the fundamental, and the model sits with Brett's.
- **The palm keys**: UNSW measures without the reed. The model's bore without its reed's share reads
  0.57–0.59, about a quarter of the gap; the register vent's geometry is left.

**For the ear** (not the engine): `C:\projects\winds-archive\escucha-rust\dsp36\` has the
reference with and without the reed's flow beside a take (B♭2 ff and f; tenor B♭4 mf, where it fails),
with `NOTAS.txt` in Spanish.

## Round 15: each note's reed under the lip, and its own flow (v47, DSP 36, 2026-12-21)

The coordinator's order: the reed's own flow with the reed sized per register from published
measurements, the breath law fitted again with it, taken only if the battery and G8 do not get
worse and the alto's top notes stay inside their takes; then B♭2's h9–h11 and h3–h4 if that
leaves them; the register vent's geometry if a published source turns up. The reference first
(winds/w0, `docs/winds/analysis.md` §19, port-plan §8.11, MODELLING M75).

**The score.**

| | DSP 35 (v41) | DSP 36 (v47) |
|---|---|---|
| The engine's battery (33 cells × 4 seeds, `battery33.py rust`, both builds) | 26 gate failures | **20** |
| G8 (60 notes × 16 seeds, 8 s) | 60 of 60 | **60 of 60** |
| The reference's battery (33 cells × 2 seeds) | 18 | 17 |
| Held-out notes, reference, absolute (cells median / mean) | tenor 6.36 / 6.39, alto 5.78 / 6.80 | tenor 6.08 / 6.19, alto 5.56 / 6.65 |
| Fresh notes (read once, after the pick) | tenor 8.09 / 8.01, alto 6.77 / 8.07 | tenor 7.48 / 7.99, alto 6.39 / 7.04 |
| Calibration notes, reference, seeds 7 / 8 (mean) | tenor 5.31 / 5.22, alto 6.12 / 6.17 | tenor 5.58 / 5.80, alto 5.90 / 5.83 |

The tenor's calibration notes lose (55, 60 mf, 65 by 0.5–1.3 dB; B♭4 pp on one seed); every other
set gains. The engine's battery: gone are alto G5's AIR (mf on 4 seeds, pp on 1), tenor D3 ff's,
tenor B♭4 mf's and pp's; new are alto C♯5 pp's AIR on 4 seeds (a note the reference sounds at no
breath, G8's named exception), alto A♭3 mf's DRY on 2 and one more tenor C4 pp ATTACK seed.

### What the engine takes

- **Each note's reed** (`NoteData::reed`, emitted from `modal_sax.reed_at`; `Reed::set_reed` at
  each note's start). v1–v44 had one reed for every note (2 kHz, q_r 0.6). Its resonance now rises
  from 1.53 kHz at the bottom note to 1.78 kHz at the top, as a published tenor reed's does under a
  lip loaded from 250 to 1000 g (Tonetti & Piana, Forum Acusticum 2025, CC BY 3.0; credited in
  *About* and THIRD-PARTY-NOTICES). Its damping is twice that foam lip's (q_r 0.22–0.31): with the
  measured damping alto E♭5 stopped sounding, its h3 at the reed's resonance. The load per register
  is a straight line over the published range; no measurement per note was found.
- **The reed's own flow** (`Reed::step`): −τ·sr·(x − x₋₁), added through W and to Bernoulli's root
  as the reference does. Its equivalent volume is 0.085 × the missing apex at 250 g, smaller as
  the reed stiffens. That size is the takes' (a scan: 0.06 / 0.085 / 0.11 / 0.15); UNSW's 3.25 ml,
  scaled from a bare reed to a lipped one, gives the same, as corroboration only. No flow while the
  reed is on the lay, or while the tongue holds it shut: a note tongued shut by the next had kept
  sounding through its reed's motion, and `a_note_after_rest_is_a_new_units_note_to_the_bit`
  caught it. The reference's tongue never closes fully, so its renders are unchanged by that rule.
- **v46's calibration**, fitted on v45. The tenor's curve is held flat under 178 Hz as v41's was
  (the fit had undone the hold and lifted B♭2 mf's fundamental to −7.7 dB of the harmonics), and
  the alto's change is held under 224 Hz, the bands under every calibration note's fundamental.
- **v47's breath**: tenor B♭4, B and C5 at mf +0.02 / +0.06 / +0.04 (`dgamma`). At the class's
  breath B♭4 played its bore's lower mode 19–28 dB over the note, in DSP 35 too.
- **The table tuned again whole** on the Rust voice: 320 entries, 6 seeds of 8 s for the breath;
  tenor B♭4 pp/p again on 16 seeds, the pitch on 8. The 6-seed search had kept a soft breath at
  +16/+21 dB of level, which G8 read 3–5 cents flat. Nine entries hold only on a neighbour
  dynamic's breath (alto G5 f, A♭5 p–ff; tenor B5/C6 p/pp); tenor 44–53's levels and pivots were
  measured again after the hold. **Tenor E♭5 now speaks on its own mode at pp–f** (scale 0.99,
  where 35 needed the bore's lower mode scaled ×1.79). Alto G5 pp/mf and tenor D5/E♭5 ff use the
  scaled mode; the start rule handles the four pairs.

### The listener, DSP 35 against DSP 36

`escucha-rust\dsp37\` (with `NOTAS.txt` in Spanish), each as -antes / -ahora / -toma:

- **Clips 01 and 07** (alto A♭4 ff): the hole at h6 closes (−38 → −20 dB re the whole; the take −22).
- **Clips 08 and 09** (tenor B♭2 f, ff): h7 −31 → −26 and h8 −28 → −26 (the takes −16/−21 and
  −27/−26). h5 is still −13 against −2/−3.
- **Clip 10** (tenor E♭5 between mf and f): from the scaled lower mode to its own. Fundamental
  −15 → −7 dB (the take −4), centroid h1–h8 1743 → 1242 Hz (the take 1260).
- **Clip 05**: the rise 96 → 72 ms (the take 70).
- **Clips 11 and 12** (tenor B♭4 mf, alto A♭5 mf): close to 35's.

### The golden, tests and cost

- **`DSP_VERSION` 36.** Both goldens moved (`CANTUS_GOLDEN_DUMP` against 35's dumps, rendered
  from round 14's commit in its own target folder, whose hashes are 35's):
  - the alto phrase −13.81 → −13.67 dBFS, max |Δ| 0.985, the difference +2.4 dB re the old;
  - the tenor line −14.32 → −14.96 dBFS, max |Δ| 1.067, −2.6 dB.

  The loop's noise takes another course, so the phrases decorrelate.
  `0x54b9_d187_c49b_dd01` / `0x71d3_bc2a_092a_79c1`.
- `cantus-dsp` Halitus 32/32. Tests changed:
  - `v41s_tenor_calibration_…` is replaced by `v47s_reed_follows_the_lip_and_its_breath_holds_the_palm_keys`
    (the reed at both ends, the flow shrinking, the alto's hold, v41's turbulence, the palm-key
    offsets);
  - `a_start_never_blends_two_registers_scales` now counts 78 places;
  - the loop test runs with v45's reed and flow (within 1e-9).
- `cantus-engine` (release): `halitus_image` 1/1, `inst_contract` 59/59, `inst_halitus` 7/7,
  `null_tests` 26/26, `rt_memory` halitus 1/1. Clippy `-D warnings` on dsp and engine, all targets:
  clean. `emit_halitus.py --check`: the same.
- The reference: `run.py winds`, 92 tests OK. The new `RoundFifteen` has 4 tests:
  - the reed's table and cavity;
  - the calibration's holds;
  - B♭4 mf over its lower mode;
  - B♭2's h7.
- **CPU.** `inst_halitus::one_voice_costs_no_more_than_twice_a_bowed_cello_s`, 10 runs in a row
  inside the build slot: 10 of 10 pass. Halitus read 264–288 ns/frame against the cello's 224–262,
  timed beside it; the ratio was 1.10–1.22, **median 1.18** (round 13: 1.19). The log is
  `r15\cpu36.log`.

## Round 16: what the takes agree on at B♭2 (nothing in the engine, DSP 36, 2026-12-21)

Every item went to the reference first (winds/w0, `docs/winds/analysis.md` §20, MODELLING M76).
Nothing held, so the engine, its goldens, gates and CPU are round 15's.

- **B♭2's three sets of takes disagree on h3–h5**: SaxTimbre's h5 is −2 dB re the whole, Brett's
  −13 with h3–h4 at −3/−6. The "strong h5, weak h3–h4" rounds 13–15 chased is one saxophone's; the
  model sits inside the sets' spread there, nearest Brett's. All three sets give h6 5–10 dB and
  h9–h10 8–15 dB over the model, a brightness over ~700 Hz the bottom octave lacks.
- **Where it is lost**: in the loop's mouthpiece pressure. The modal fit reproduces the bore within
  1–2 dB, and the bore's 9th–11th peaks barely change with the holes. A lighter lip at the bottom
  note (Tonetti & Piana's 0 g reed, its resonance at B♭2's h9–h10) moves h6 by only 2 dB. What is
  left needs a measured tenor's geometry (bore profile with the bow and the neck, the mouthpiece's
  interior), and none was found under a licence that lets a number ship.
- **The lip per register**: an alto study (Applied Acoustics 2022) reports the lip force rising with
  the pitch over the first register, v45's direction; its numbers were not reachable. **The vents**:
  no published sizes. **The tenor's calibration notes 55–65**: v46's −2 to −3 dB at 141–283 Hz was
  fitted on B♭2's second harmonic and reaches their fundamentals; one curve cannot serve both.

**For the ear**: `escucha-rust\dsp38\` puts DSP 36's B♭2 f beside the three real tenors' (SaxTimbre,
Brett, Good-sounds), with `NOTAS.txt` in Spanish: does it sound like one more tenor among them?

## Round 17: the geometry searched again, a calibration per register (nothing in the engine, DSP 36, 2026-12-22)

The reference first (winds/w0, `docs/winds/analysis.md` §21). Nothing held, so the engine is
round 16's.

- **The tenor geometry.** No measured tenor bore, bow, neck or mouthpiece interior turned up under
  a licence that lets a number ship:
  - OpenWInD (GPL-3.0) has no saxophone;
  - a CT-scanned Jupiter tenor (Jensch & Grothe, DAGA 2021) keeps its profile in an unpublished
    bachelor thesis. The paper's tone-hole ratio, 0.54 against v41's unsized 0.78, worsened the
    tenor (5.73 → 6.13 dB; 70 pp off its regime).

  A request to UNSW for their tenor impedance as a fitting target is drafted for the owner
  (`winds-archive\rust-work\r17\draft-request-unsw.txt`, not sent).
- **v48, a calibration per register** (round 16's trade-off between B♭2 and tenor 55–65), fitted
  on each register's calibration notes and blended by the note:
  - the tenor gains on every set (fresh notes 7.22 / 7.58 → 4.92 / 5.73 dB, 21 of 23 cells better);
  - the alto loses (fresh 6.39 / 7.04 → 7.08 / 7.43);
  - the reference's battery goes 17 → 27, because the curves move the air between the harmonics.

  **Not taken.** The engine's half (`EqBlend` per note in the kernels) was written and withdrawn;
  r51/sax builds at round 16's state.

  Next: the tenor's register curves together with its turbulence per note fitted again to the
  takes' air.

## Round 34: is the held note's life audible? (Python and files only, 2026-12-26)

**1. Round 33's vent arm fails its bar and the vent is closed for this round.** The present vents plus the
level resistance (Kh 0.5), the base's places, judged on all 124 held-out cells of the second register
(first counted on 122; the last two, tenor 75 p and f, changed nothing). The base re-run reproduces its
table on all 124.
- Silent cells: 10 -> 5. Out of the limit: 19 -> 16 (17 -> 14 on the first 122). Inside: 95 -> 103.
- Cured 10: alto 71 p, 75 pp/p/f, 80 p/f (silent to out), tenor 66 p/f, 73 pp/mf.
- Lost 5: alto 72 f, tenor 67 p/f, 68 p/f, each from out to silent.
- 5 lost against 10 cured is worse than the bar's one per three. The resistance silences the neck's
  out-of-limit cells at 0.03 / 0.02 as it did in round 32.

**2. Hybrids from the files** (`winds-archive\rust-work\r29\hyb82`). v64's renders were resynthesised from
their partial tracks and the residual of `psync.split`. Into each, the real sets' pooled statistics (not
one take's curves) were put for each of round 33's three features, one at a time and all together:
- (a) the partials' levels moving apart;
- (b) the phases and frequencies churning;
- (c) the noise re-coloured and gated by the period.

Checks:
- The control (v64 through the same resynthesis, unchanged) is identical to v64 to 6e-17.
- A real take through it keeps its features (harmonics at 48 dB SNR).
- Each hybrid reached its own target on the six notes used (alto 61 mf, 68 pp, 73 ff; tenor 50 mf,
  60 ff, 70 mf). The partials' levels and the bands that hold partials stayed within 0.75 dB, and the
  pitch within 0.04 cents.
- Known side effects:
  - hybrid (a) overshoots the per-partial 3-8 Hz motion by 4-8 dB on three notes;
  - the frequency coherence is only partly reached on three notes;
  - the cycle-event jitter rises where the gated noise is strong.
- Distance to the real pool over 14 features (in units of the gap between real sets): the control is
  1.37-2.10, all three together 0.22-0.37.

The blind page (`hyb82/page/index.html`; 8 trials, -23 LUFS, A / B / Igual, the key outside the page)
pits each against the unchanged control: all three twice, and each feature once on the alto and once on
the tenor. The measures predict the hybrid in every trial; the weakest predictions are trial 2 (b, alto
61 mf) and trial 7 (c, tenor 50 mf). The page decides the order of work, not whether the physics is right.

**3. The reed channel's turbulence: the model and the sources.**
- The loop's turbulence is gated in Python and Rust alike: it multiplies the flow coefficient, so it is
  zero with the reed shut (`modal_sax.py` 365, `halitus_reed.rs` 501).
  - It is band noise at 150-2500 Hz, 0.014 RMS before each note's trim: 0.09-2.5 % of the flow held, about
    9 % in the mf onset burst.
  - It is the main heard air in nearly every cell. A lip leak outside the loop fills pp at 1-4 kHz.
- Published:
  - Lorenzoni & Ragni 2012 (JASA 131:715, PIV in a tenor mouthpiece) give the only measured bound. The vena
    contracta varies under 10 % from cycle to cycle over the open phase, more near closure. 53 % of the
    fluctuating energy downstream is turbulent.
  - Chafe's period-locked "pulsed noise" (1990, 1993) is qualitative.
  - Smith (PASP) states that reed noise in synthesis has no firm basis in measurement.
  - STK's 0.2 noise gain and Smith's 0.1 % are modelling choices.
- Not published: the turbulent flow fluctuation at the channel as a share of the flow, its spectrum, its
  dependence on velocity, and its phase in the cycle. Today's level lies inside the one bound and is set
  by the takes' air.

**4. A phrase page.** The real phrases on disk under a licence we may use:
- ChoraleBricks alto (20 chorale lines with note CSVs and scores, CC BY 4.0, MIDI 55-74, never used);
- Good-sounds' legato scales, alto and tenor (no score; `scale25.py` transcribes them).

The engine's `halitus_phrase` example plays a note list with v64's data. The Python reference has no phrase
renderer. Missing:
- a real tenor melody with a score;
- an anechoic real phrase (the model is dry);
- a ChoraleBricks-to-note-list converter (a few lines). Written since: item 7.

**5. The vent arm recounted (no renders).** The bar was "fewer silent, no more out of the limit, at most one
lost per three cured", and "lost" was not defined. Item 1 counted any step down (out to silent) as lost.
Both readings, on the 124 held-out cells:
- (i) As counted in item 1: 10 cured, 5 lost. FAILS.
- (ii) Pass/fail only (a cell passes when it is inside: it speaks, |move| <= 300 and -50 <= move - K <= +25):
  - cells that passed and now fail: **0**;
  - cells that failed and now pass: 8 (alto 71 p, 75 pp/p/f; tenor 66 p/f, 73 pp/mf);
  - net +8 (95 -> 103 inside). The 5 "lost" cells (alto 72 f, tenor 67 p/f, 68 p/f) failed already (out of
    the limit) and still fail (silent). Alto 80 p/f went from silent to out: failing both times.
- The 36 diagnosis cells cannot be given: this arm (present vent size + Kh 0.5) never ran on them. Round 32's
  M2 rows there used the sourced sizes (0.85 / 1.4 mm, 4 mm chimneys), another arm.

The verdict written before the run stands for this round: the arm is not adopted. Since reading (ii) shows
no newly failing cell, it stays as an **open candidate**, with this bar for a confirmation run, written now:
- Cells: all 160 of the second register (the 124 held-out and the 36 diagnosis cells). Base and arm both
  run, on the turbulence that item 6's test keeps (in-loop noise can move these same cells), so the two
  changes are decided together.
- Seeds: two never used for the predictor (21 and 22), each a separate count. K is the median of the first
  register's mf moves in the same run.
- A cell passes when it is inside (as above); "newly failing" means the base passes and the arm fails on the
  same seed.
- The arm is confirmed only if, **on each seed**: newly failing = 0; silent cells arm <= base; and newly
  passing >= 4 (half the +8 seen). One newly failing cell on either seed ends the candidate.

**6. Step 3's test, written before it runs: the reed channel's turbulence, calibrated.** No source gives the
level, so it is calibrated, declared as such: "calibrated", not "sourced". Nothing renders until the owner
has answered the page. If he hears no difference in the two all-three trials (1 and 4), this waits and the
phrases come first. Otherwise the groups he heard (trials 2-3: b; 5 and 7: c; 6 and 8: a) are the primary
groups in the bar below. The other groups are still measured.

Arm T1 (v64 with only the loop's noise array changed):
- The relative flow fluctuation `noise` = sigma x a unit-RMS noise whose spectrum tilts by s dB per octave
  around 1 kHz, between fixed edges at 50 Hz and 10 kHz (second order; declared, not calibrated). It stays
  gated as today (it multiplies the flow coefficient).
- Two numbers for the whole instrument, alto and tenor alike: sigma (a share of the channel's flow) and s.
  - Per-note, per-dynamic and onset trims of the turbulence are removed: `noise_note_db`, `noise_trim_db`,
    `onset_noise`.
  - The jitter keeps v64's per-note value, so only the noise changes.
  - The lip leak (outside the loop) and everything else stay v64's.
- The grid, fixed now: sigma in {0.5, 1, 2, 3, 5, 8} % and s in {-3, 0, +3, +6} dB/octave. Every point is
  inside Lorenzoni & Ragni's < 10 %.
- Set on the alto's diagnosis half only: alto 56, 66, 73 at pp, mf, ff (9 cells), seeds 7 and 11.
  - The objective: the median over the 9 cells (each the mean of its two seeds) of the 14-feature distance
    to the real pool (`hyb82/summary.py` SCORE, in units of one real set's distance from the others).
  - Among the grid points that pass the guards on those cells, the lowest wins. Within 0.05 of it, the
    smaller sigma wins.
- Judged on the alto's held-out half (61, 68, 78 at pp, mf, ff) and on the whole tenor (46, 50, 55, 60, 65, 70
  at pp, mf, ff; never used to set it). Seeds 7 and 11 everywhere, v64 re-rendered on the same seeds.

Predicted signs (v64 against the real pool, round 33's table):
- (a): `coh_am_r` -, `coh_am_pc1` -, `psd_l_1` +, `psd_l_2` +.
- (b): `relphase` +, `coh_fm_r` -, `coh_fm_pc1` -.
- (c): `ns_250_500` -, `ns_630_1250` +, `lock_share` +.
- No sign is predicted for `ns_1600_3150`, `ns_4k_8k` or `nhr`: they go opposite ways on the alto and the
  tenor.
- The size I expect: (c) reaches its target, since the noise's colour is set directly. (b) closes more of its
  gap than (a): the limit cycle pulls the partials' levels back harder than their phases. `psd_l_1/2` are
  the least sure signs.

T1 passes if, on the held-out alto AND on the tenor separately:
1. The 14-feature distance falls by >= 0.25 units (median over cells, mean of the two seeds). If the owner
   heard some groups, their distance alone must also fall by >= 0.25.
2. At least 8 of the 10 signed features move the predicted way.
3. Guards (each cell is the mean of its seeds, against v64 on the same seeds):
   - **Looked at first, pp unlocking:**
     - no pp cell's `lock_depth` falls below the lowest real take's;
     - no pp cell's cycle-to-cycle jitter rises above the highest real take's;
     - tenor 70 pp keeps its regime: held level within 3 dB of v64's, f0 within 10 c, time to 90 % within
       10 ms (round 33's attack arm flipped it).
   - Every cell that speaks under v64 still speaks. The median pitch stays within 5 c of v64's.
   - The steady envelope distance to the takes: the median no worse than v64's by more than 0.3 dB, and no
     cell worse by more than 1.5 dB.
   - `hyb82`'s 10 guard features: their distance no worse than v64's by more than 0.25 units.
   - The air level (`air_db`): no fewer cells inside the takes' between-player range than v64 has.
   - The onset: the median pp time to 90 % no later than v64's by more than 5 ms. The median `onset_db`
     within 1.5 dB (this checks the removed onset burst).
4. The seeds agree: on the diagnosis cells, a feature whose two seeds differ by more than half a unit on more
   than 2 of the 9 cells leaves the distance, named in the report.

Arm T2, separate, after T1 (noise near the reed's closure):
- Lorenzoni & Ragni measured the largest spread near closure (30-50 %). Ours is a constant share of the flow
  there, so in absolute terms it vanishes as the flow does.
- T2 lets the share rise as the reed closes: sigma(h) = sigma1 + (0.30 - sigma1) (1 - h/h0)^2 for h < h0,
  sigma1 elsewhere. h is the opening and h0 the rest opening.
  - sigma1 and s are T1's.
  - 0.30 is Lorenzoni's lower end near closure (sourced).
  - No new number is calibrated.
- It is judged against T1, not v64: on the same cells and seeds, with the same guards, it must lower the
  distance by >= 0.15 more on the held-out alto and on the tenor.
- My prediction: it moves `lock_share` and `relphase` at ff, where the reed beats long, and nothing at pp
  (pp rarely closes).

Cost: about 600 Python renders (the grid 432, then held-out and tenor for v64, T1 and T2). That is about 2.5 h
on 4 workers. The Rust side needs nothing until a pass is heard: it gates the noise the same way.

**7. A phrase: the converter and one line.** `r32/chorale83.py` turns a ChoraleBricks alto line into
`halitus_phrase`'s note list.
- The `pitch` column is the sounding note (the f0 CSV reads G4 at 396.6 Hz).
- One rule, declared, not tuned on the model: a change of pitch after a gap under 0.10 s is slurred (held
  20 ms into the next note). The same pitch, or a gap of a breath, is tongued.
- Every note plays at mf (velocity 64/127): the takes mark no dynamic.
- `fine` is the median of the take's `pitch_dev_cents`.
- The line: Crüger, "Auf, auf, mein Herz, mit Freuden", soprano part, notes 0-14.
  - 11.9 s, MIDI 60-72 (both registers).
  - 13 slurred, 1 tongued, fine +7 c.
  - performer_04, AudioLabs Studio, Schoeps MK4. This is the drier room, and not the player of the other 18
    alto tracks.
- Its files: `winds-archive\rust-work\r29\phr83` (notes.txt, real.wav, meta.json).
- Credit line: "ChoraleBricks, Balke, Berndt & Mueller (AudioLabs Erlangen), CC BY 4.0".

It needs a build to render. The release examples in the sax target folder (`halitus_phrase.exe`,
`halitus_render.exe`) were built at 16:50-16:51 on 2026-12-25 with another bore's data. `halitus_data.rs` was
rewritten at 16:51:41, after them, and v65/v66 were recorded as refuted at 17:06. Measured on those binaries:
- alto 64 mf sounds at 347 Hz (+88 c);
- 72 sounds at 575 Hz (+161 c);
- 60 at +54 c and 67 at +28 c.
Today's source is not changed: the tree is clean at HEAD, and its engine test
(`a_held_note_sounds_its_pitch_in_its_octave_on_both_instruments`) holds alto 56 and 61 within 8 c. So the
binaries are not v64. Every engine render
waits for one rebuild of the examples (cargo, -j 1).

**8. The rebuild, a stamp on every binary, and the phrase on the engine.**

Where the wrong binaries came from:
- `winds-archive\rust-work\r29\build61.sh` built v66 (cavity 1.05, body vent 0.175 / 0.24) into the shared
  release folder and copied it to `exe13` for its trial.
- The data was put back afterwards; the shared folder kept v66.
- The v66 trial used its copy on purpose (round 31's refuted bores).

What used them afterwards: nothing.
- No script, log, `.info` or JSON written since 16:45 on 2026-12-25 calls `halitus_render`,
  `halitus_phrase` or the tuner and gate tools.
- Searched: `winds-archive`, `winds-analysis`, this tree's tools, the session's scratchpad.
- Rounds 31-34 are all Python: the predictor `sweep62.cell`, `deep.py`, `modal_sax.py`, the separation
  test and the hybrids.
- The owner's page (`escucha-sax-r34.html`, from `hyb82`) is made from round 30's deep renders. Those are
  `deep.py`'s `modal:v64` through `modal_sax.render`, written 10:24-11:40 on 2026-12-25, before that
  build.

The stamp. `halitus_render` and `halitus_phrase` print it with `--version`, and once on stderr at every
run: `halitus v64 dsp 51 src <FNV-1a 64> files <...>`.
- The hash covers every non-test `src/halitus*` file as compiled: the eleven `.rs` files and
  `halitus_rad.bin` (`examples/halitus_stamp/stamp.rs`).
- `port/engine_stamp.py` hashes the same files of the tree. It refuses a binary that has no stamp, has
  another hash, or names another list of files.
- `tune_halitus.Renderer` (so the tuner, the gate, refinish and retune) and `chorale83.py render` check it
  before the first request.
- A trial binary is accepted only when `HALITUS_TRIAL_SRC` names its exact hash. It is then reported as a
  trial.
- Out of the hash: `cantus_dsp::math` and the rest of the crate. `DSP_VERSION` is printed beside it.
- The old binaries are refused ("no stamp").

The build: one release build of the two examples, `-j 1`, in a build slot (`CANTUS_SLOTS=2`; the faces
worktree's `slot.sh`, which checks a holder by its Windows pid). 8 min 35 s, no warnings. Stamp
`src a39b6621f8127db4`, accepted. Alto mf on `halitus_render`, seed 7:
- 60 at -1.7 c;
- 64 at 0.0 c;
- 67 at +1.7 c;
- 72 at -0.4 c.
Every one is within 8 c (spectral peak of 0.6-1.6 s; the autocorrelation over four windows agrees within
3 c).

The phrase on the engine (`phr83/engine-seed7.wav`, `engine-seed11.wav`; `chorale83.py measure`).
- First, a fix: `real.wav` is now cut on notes.txt's time base. The take's first note starts at 0.145 s,
  inside the 0.3 s lead, and the first cut had been shifted by 0.145 s.
- Both seeds agree:

| | Real take | Engine |
|---|---|---|
| Pitch, median \|c\| (re the note at the take's fine +7 c) | 5.8 c (-10.5 to +15.5) | 0.5-0.8 c (max 2.3) |
| Pitch, engine - real per note | | rms 7.7-8.0 c |
| Level, note to note, re the line's mean | spread 10.5 dB | spread 5.7-5.8 dB |
| Level shape, engine against real | | correlation +0.85; rms 2.0 dB, max 3.8 dB |
| Long-term spectrum, engine - real, 100 Hz-6.3 kHz | | rms 3.1-3.7 dB |

- The spectrum in detail:
  - 2-6.3 kHz: the engine is 2-6 dB under at 2.0, 3.2, 4.0, 5.1 and 6.4 kHz;
  - 100-160 Hz: 4-6 dB over, all under the lowest note;
  - 800 Hz-1 kHz: -4 to -5 dB.
- Read with care: the take has a room and a microphone, the model is dry. Every note played at one
  velocity, so the level spread is the player's phrasing, which the note list does not carry.
- What the phrase shows that held notes do not: the engine plays every note dead in tune. The player
  moves 5-15 c from note to note (median 5.8 c). That is a phrase-level difference the held-note rounds
  could not see.


## Round 33: the attack (Python only, 2026-12-26)

**1. The attack's yardstick** (`r32/yard77.py`, files on disk only; v64 at mf on round 32's 12 notes,
against every take at mf). Median of each pairing:

| | alto | tenor |
|---|---|---|
| first 150 ms envelope, mean abs dB: same set | 4.3 | 5.2 |
| two sets | 7.0 | 6.9 |
| a take vs the other sets' pool | 6.7 | 5.7 |
| v64 vs the pool | 6.5 | 4.6 |
| fundamental's 10-90 % rise, abs ms: same set | 7 | 21 |
| two sets | 118 | 67 |
| a take vs the other sets' median | 118 | 64 |
| v64 minus the takes (signed) | -15.5 | -8.5 |
| 0.57-1.8 kHz partials' rise, abs ms: same set | 45 | 10 |
| two sets | 196 | 42 |
| v64 minus the takes (signed) | +6 | -2 |
| steady envelope, one set against one set: v64 (the EQ's part refitted without that set) | 6.2 | 5.3 |
| another set against that set | 5.4 | 5.1 |

- Round 32's 6.93 and 5.18 dB in the first 150 ms are the normal spread between players, not a gap: v64 is
  as close to the pool as one player's take is to the others'.
- The steady 3.71 was in-sample. Like with like (one set against one set, the EQ's part refitted without the
  judged set as a per-band correction over these notes, standing in for a real leave-one-set-out refit),
  v64 is 6.2 dB from a set against 5.4 between sets on the alto, and 5.3 against 5.1 on the tenor.
- One thing is systematic: the alto's fundamental rises 15 ms faster than the takes' median on all six
  notes (-4 to -24 ms). That is twice the within-player spread (7 ms) and far inside the spread between
  players (118 ms). The upper partials' rise has no consistent sign.

**2. What the model does at the attack today** (v64; the Rust engine is the same, `halitus_player.rs`
666-707, `halitus_data.rs` 31-44 and 133).
- The mouth pressure rises linearly from 0 to 1.08 g0 in `t_attack` = 25 ms, at every dynamic and on both
  instruments (`modal_sax.py` 1378-1381; `overshoot` 0.08, decaying with tau 40 ms after the release).
- The tongue pushes with twice the closing pressure until `tongue_ms` = 30 ms, then lets go in 4 ms
  (`tongue_open_ms`). The reed comes off at about 33 ms into a pressure already 8 % over the held value.
- The heard breath rises as a raised cosine over the same `t_attack` after the release (1410-1411).
- Published:
  - The saxophone's mouth pressure "increases quickly, typically in 40 ms", with an overshoot that decays
    to the sustain level (Gazengel & Dalmont 2011, an in-vivo saxophone, as cited by Bergeot, Almeida,
    Vergez, Gazengel & Ferrand 2014, JASA 135; the primary's figure could not be read as numbers).
  - The clarinet's attack (5-95 % of the mouthpiece pressure) is 29-52 ms, shorter at forte by 4-16 ms
    (Pàmies-Vilà, Hofmann & Chatziioannou 2018, Frontiers in Psychology 9:617, Table 1).
  - In portato the mouth pressure is held behind the tongue (the same paper, and Hofmann et al. 2012 on the
    alto). The alto's tongue contact lasts 25.5 ms (Hofmann & Goebl 2014, Frontiers in Psychology 5:690).
  - The tongue's opening time (6-20 ms) is published only by UNSW (Li et al. 2016): diagnosis only.
- What transfers from the clarinet: the player's gestures, as ratios (the pressure's rise time and shape,
  tongue timing). What does not: growth rates in dB/s, attack durations, pressures in kPa.
- So the model's ramp is about 1.6 times faster than the one saxophone figure, and its timing does not
  change with the dynamic, where the clarinet's attack is longer at piano.

**3. The test, written before it is run.** One arm only:
- `t_attack` 25 to 40 ms (Gazengel & Dalmont 2011 via Bergeot 2014), with the tongue still let go at
  30 ms, so the release now falls during the rise (0.81 g0 at the release, not 1.08). In this model the
  same constant also sets the heard breath's rise.
- The tongue-release arm is dropped: its only numbers are UNSW's.
- Diagnosis cells (used to look): alto 56, 64 and 68 at mf. Held out (used to judge): alto 61, 66 and 73
  at mf, every one of the 12 notes at pp and ff, and the tenor at mf.
- Predicted signs:
  - the fundamental's 10-90 % rise gets longer (+, toward the takes), by less than the 15 ms of the ramp,
    because the level's own rise is the same length as the ramp;
  - the 0.57-1.8 kHz partials rise later and are weaker in the first 150 ms (+ ms, - dB);
  - the time to 90 % grows by about 15 ms;
  - pp moves most and risks a late or silent start (0.81 g0 nearer the threshold); ff moves least.
- Guards:
  - no newly silent or unlocked cell, and the tuning limits as before;
  - the sustain unchanged within 0.1 dB per partial after 0.3 s (not to the bit: the loop's state differs
    after another onset);
  - the time to 90 % measured beside today's, for fast repeated notes and legato.
- Bar: the held-out fundamental's rise must improve by more than the within-player spread (7 ms on the
  alto). The early envelope already lies inside the spread between players.

**4. The result: the arm fails its bar and is dropped** (`r32/attack80.py`; v64 and the arm rendered by
`render` on the same cells; no intermediate value tried).
- Diagnosis cells, alto mf, fundamental's rise against the takes (v64 -> arm):
  - 56: 38 -> 27 (takes 53);
  - 64: 12 -> 12 (takes 36);
  - 68: 15 -> 16 (takes 27).
- Held out, alto (15 cells with takes): the median improvement of |rise - takes| is 0 ms against the
  7 ms bar.
  - mf: 0 to -1.
  - ff: +1 to +5, plus 56 ff at +92, where both renders are far (274 and 182 against 87).
  - pp: -4 to -6, a little faster, against the prediction.
- Predictions:
  - The fundamental's rise lengthens only at ff.
  - The time to 90 % grows 3-10 ms at mf and ff, not the 15 predicted.
  - At pp it shrinks 2-7 ms on the alto (90-480 ms, set by the settle) and grows 0-7 ms on the tenor.
  - The first 150 ms envelope moves under 1.3 dB, inside the spread between players.
- Guards:
  - Every cell speaks, and the sustain moves under 0.2 dB at mf and ff.
  - At pp: alto 61 and 64 move 0.5-0.6 dB.
  - Tenor 70 pp changes regime: 23 dB in the sustain, its time to 90 % 4.6 ms, the fundamental's rise
    31 -> 10 ms. That is an unlocked cell, and it alone fails the guard.
- In this model the measured rise is set by the heard-breath curve and the settle, not by the loop's ramp.
  A slower sourced ramp does not reach it.

**5. What the measures do not see** (a separation test on files on disk, `r29/sep81/`; v64's 36 renders
at the 12 target notes and pp/mf/ff against 86 takes, sets as the unit, leave-one-set-out, 73 features).
- How much each set differs from v64 (median of the others; z = v64's distance from the others' centre
  over the largest distance of a real set from the rest).
- A real set used as a pseudo-model also passes the lenient rule (both instruments, or both halves) on
  about 22 of 72 features. So the evidence is in the features where all 7 sets lie on one side of v64
  and v64 counts in all 12 reduced pools, which a real set rarely does.
- The three instrument features that hold:
  1. The partials' levels move as one block. AM coherence: median pairwise r 0.77-0.98 against
     0.19-0.74; first component 0.79-0.97 against 0.40-0.71; z 1.70 (alto) and 1.64-1.89 (tenor);
     7 of 7 sets. Not noise near the partials (top-SNR takes read 0.71 and 0.45), not the room (anechoic
     Iowa 0.42). The total level is 1-11 dB steadier at 3-20 Hz in all 7 sets.
  2. The cycle's shape is too fixed. The partials' phases churn 3-16 dB less than in every set (z 1.35
     and 1.04, both alto halves), and the partial frequencies move too much as one (first component
     0.89-0.99 against 0.62-0.90). Cycle jitter itself is inside.
  3. The breath noise has the wrong colour and is not gated by the period.
     - It is 3.5-11.7 dB too strong at 225-560 Hz and 1-8 dB too weak above 1 kHz (7 of 7).
     - Its share locked to the period is 0.05-0.24 against 0.13-0.46 (7 of 7; it holds on the tenor,
       z 2.9, and not on the alto).
- Recording, kept apart: v64 has a digital-silence floor where the takes sit 36-70 dB under the note.
  That counts everywhere, but the cure is a recording floor, not the instrument. The room's T60 and the
  edits are inside.
- Not separating:
  - the level-to-pitch coupling on held notes without vibrato (z 0.46 and 0.43);
  - the alto's 0.8 dB steady deficit (z 0.53, matched by condition).
- Not computable from the files: v64's spread from seed to seed (one render per cell) and the key noise.

## Round 32: the register vents from the sources (Python only, 2026-12-26)

**1. The base bore is a choice made after the table was seen.** Round 31's rule (fewest failing cells)
picked the node rule on body and neck (43 of 320). The coordinator took the node rule on the body only
(57: 16 not speaking, 41 out), with cavity 1.24 and the neck vent at 0.03 / 0.02. A note that does not
speak is worse than one bent too far, and body and neck together silence alto 72-74 at four of five
dynamics, in the middle of the compass. From now on silent cells are counted first, then
out-of-limit ones. v64 stays LATEST.

**2. What the sources say about the vents** (a literature pass; every source was opened unless marked).

- Diameter and chimney: nothing is published for alto or tenor.
  - The nearest measured saxophone is a soprano, measured by Buffet Crampon and the LMA lab: the neck
    (upstream) vent is radius 0.85 mm, the body (downstream) vent radius 1.4 mm, both with a 4.0 mm
    chimney (Szwarcberg, Colinot, Vergez & Jousserand 2025, Acta Acustica 9:57, Table 1).
  - UNSW's soprano note (about 2 mm, 6 mm deep; Chen, Smith & Wolfe 2009) is UNSW data: diagnosis only.
  - Our 2.0 mm radius and 8 mm chimney, one size for both vents, are larger and longer than every
    published value.
- Places, alto: Ukshini & Dirckx 2025 (Acoustics 7:15, Fig. 2, a Selmer Series II alto) give the neck
  vent about 140 mm and the body vent about 310 mm from the mouthpiece's tip, read from a figure (±10 mm).
  Their mode-2 valley at the body notes lies at 320-335 mm. Nothing is published for the tenor.
  - The design rule (Scavone 1997, p. 78): about half way from the cone's apex to the first open hole.
    Szwarcberg et al. 2025 find mode 2's node aligned with the downstream hole at F and the upstream hole
    at C.
- Level: a sharp-edged side hole's resistance grows with the acoustic velocity in it: Kh vRMS / c0 on the
  shunt, Kh = 0.5 (Dalmont et al. 2002, as printed by Szwarcberg et al. 2024, JASA 156:726, Eq. 11; the
  primary could not be opened).
  - On the clarinet a model without these losses never plays the second register (Szwarcberg 2024).
  - A narrow hole at high velocity acts as if closed (Szwarcberg et al. 2026, MSSP 254:114360).
  - No coefficient, onset or closing pressure is published for the saxophone. The clarinet's closing
    pressure, 5.168 kPa (the same paper), is carried.
- Ours has none of this: Keefe 1990's linear losses only.

**3. The test, written before it was run** (`vent71.py`). The vent models are:
- M0: the present vent;
- M1: the soprano's measured sizes (neck radius 0.85 mm, body 1.4 mm, chimneys 4.0 mm), linear;
- M2: M1 plus the Kh = 0.5 resistance at each cell's own level. One quasi-linear step: the mouthpiece
  pressure of the M1 run, x 5.168 kPa, carried to the vent through the bore at the note's first 8
  harmonics, then the vent's velocity solved with its resistance.

None is fitted to our cells. Each runs in two arms: the body node with the neck vent at 0.03 / 0.02, and
the body node with the neck vent at each neck fingering's node.

What the physics says beforehand:
- The vent's inertance per area, te / b², goes from about 2.7 /mm now to 7.2 (neck, x2.7) and 3.0
  (body, x1.1). A heavier vent is a weaker shunt: it lowers and damps mode 1 less, and moves mode 2 less.
- (a) M1, body notes: little change.
- (b) M1, neck at 0.03 / 0.02 (above mode 2's node): mode 2 is raised less, so the out-of-limit cells
  move toward K. Mode 1 is held down less, so some cells may stop speaking.
- (c) M1, neck at the node: mode 2 hardly moves. Mode 1 is held down less, so the silent cells stay
  silent or grow.
- (d) M2 against M1: the resistance damps mode 1's peak, and at high velocity the hole acts closed.
  At the node the playing frequency's pressure at the vent is smallest (about 5 m/s in the vent,
  against 22-37 m/s at 0.03 on alto 72). So M2 should move the node arm least, the 0.03 arm most, and
  ff more than pp.
- Limit: the loop is linear in the bore. M2 is one resistance per cell at that cell's level, and mode
  1's competition in the attack is not captured.

The cells chosen to judge, before the run: alto 71-74, 79 and 80, tenor 65-69 and 75, at pp, mf and ff.
The other 284 cells are held out for the full run (round 32 first wrote 248, a subtraction error).

**4. The result on the 36 cells** (`vent74.py`; silent first, then out of the limit re K, then the
median |move - K|):

| vent | neck place | silent | out | median |move - K| |
|---|---|---|---|---|
| M0 present | 0.03 / 0.02 (the base) | 6 | 22 | 79.1 c |
| M0 present | node | 16 | 8 | 11.9 c |
| M1 soprano sizes | 0.03 / 0.02 | 24 | 3 | 13.4 c |
| M1 soprano sizes | node | 25 | 0 | 9.6 c |
| M2 M1 + level resistance | 0.03 / 0.02 | 15 | 2 | 4.4 c |
| M2 M1 + level resistance | node | 14 | 2 | 11.5 c |

- (a) held: M1 leaves the body notes as they were (alto 71 speaks; tenor 66 silent).
- (b) and (c) held, and more strongly than written: the soprano's smaller neck vent brings the
  speaking cells to the limit (22 out became 3), but silences most of the neck notes (alto 72-74 off
  mf, 79, 80; tenor 68, 69, 75).
- (d) held in part: the resistance makes many of M1's silent cells speak again (24 became 15 at
  0.03, 25 became 14 at the node). M2 does not change the node arm least, against the prediction.
- Against the base (M0 at 0.03), M2 at 0.03:
  - cures 10 cells: tenor 66 at pp, mf and ff speaks inside the limit (-6, -4, +0 re K); alto 72 and
    73 at every tested dynamic and alto 74 mf come inside the limit.
  - turns 13 failing cells from out to silent: alto 79 pp and mf, tenor 67-69 and 75.
- By the fixed order (silent cells first), no sourced vent clearly helps: the base keeps the fewest
  silent cells (6). No full run was made.
- The vent model is still open. The sizes are a soprano's, the coefficient is a PVC tube's
  (Kh = 0.5), and the closing pressure is a clarinet's. The level resistance is what cured tenor 66,
  the counted defect, and alto 72-74; it has not been tested on the present vent's size.

**5. The ear check: no claim that the new tube sounds closer.** v64 and the base, the same 12 notes
at mf (alto 56, 61, 64, 66, 68, 73; tenor 46, 50, 55, 60, 65, 70), the present EQ, each tuned freely.
Partial levels re the note's total per third-octave band (100 Hz-12 kHz), against every take at mf:
- envelope mean |dB|: v64 3.91, base 3.99;
- attack (the fundamental's 10-90 % rise) mean |ms|: v64 28.4, base 22.0; medians 17.2 and 16.0.
The bore work is about notes speaking and tuning; the tone gap lives elsewhere.

**6. The yardstick, and where v64's tone gap sits** (`yard75.py`, files on disk only).
- Between real takes, steady part, same measure (median mean |dB|):
  - two takes of one set: 3.49;
  - two sets: 5.16;
  - a take against the pooled median of the other sets: 5.31;
  - v64 against the pooled takes: 3.71 (base 4.37).
- So v64's steady envelope is as close to the pool as two takes of one player are to each other. It is
  scored in-sample, because the EQ was fitted on these same sets (`deep.py calibrate-ex`).
- v64's steady error split into a part common to all six notes (a fixed filter: EQ or radiation) and
  a note-to-note part:
  - alto 3.59 dB: common 1.52, note-to-note 3.17;
  - tenor 4.00 dB: common 1.93, note-to-note 3.36;
  - the tenor's common part is +7.9 and +5.4 dB at 7.2 and 9 kHz.
- The first 150 ms (partials 1-10, the steady level plus the onset's mean deviation):
  - alto 6.93 dB: common 5.38, note-to-note 4.39. Partials at 0.57-1.8 kHz are +3 to +11 dB too
    strong early in every note, and the fundamental's rise is 12-24 ms shorter than the takes'.
  - tenor 5.18 dB: common 2.67, note-to-note 3.74.
- The largest part is the alto's attack, common to every note: the upper partials arrive too soon. The
  cause to test first is how the breath and the tongue build the note: the mouth pressure's rise and the
  tongue's release in real playing, as measured by Pàmies-Vilà, Hofmann & Chatziioannou 2018
  (Frontiers in Psychology 9:617, a clarinet: mouth pressure, mouthpiece pressure and reed bending in
  tongued attacks), against our tongued attack's ramp. Second, the tenor's common excess above 7 kHz:
  a radiation or EQ matter. Nothing is fitted here.

## Round 31: the vibrato's knee; the bend limit; what the second register's faults are (DSP 51, 2026-12-25)

**1. The vibrato's knee** (`halitus_player.rs`, `vib_swing`, `VIB_KNEE` (11, 2.4)). Round 30's level
swing grew in a straight line with the depth, and at the 40-cent maximum the tenor reached +2.8 dBFS
at 44-49. The takes' vibratos reach 11 cents. To 11 cents the swing is round 30's to the bit. Past
that it leaves the line with its slope and bends towards 2.4 dB, inside the largest swing the takes
show (alto ±1.64 dB, tenor ±3.66), so more vibrato still swings more. A new engine test
(`inst_halitus.rs`, `no_control_setting_takes_a_held_note_over_0_dbfs`) holds every key of both
saxophones for 2 s at full velocity, as heard. It plays each key plain, at the vibrato's 40-cent
maximum at 3 and at 7 Hz with «Aire» at its 12 dB maximum, and with the breath controller at full.
The loudest held note is -0.49 dBFS (tenor 44, 40 cents at 3 Hz, «Aire» 12).

Goldens: both alto phrases (no vibrato) are bit-identical. The tenor phrase (a 12-cent vibrato) moves
past the knee: its RMS stays at -22.54 dBFS, its peak goes from -9.01 to -9.03, and the difference is
-56.0 dB re the old (max |Δ| 0.001).

**2. The mode a note sounds on, beside every render** (`examples/halitus_render.rs`). Next to the
WAV, `<out>.info` holds:

- the tube's scale and its move in cents;
- the mode the note sounds on (the one whose frequency, times the scale, lies nearest the note);
- the fingering's own mode and register.

The oboe's D5 sounded on another register while every spectral reading was green. Any reading can
now tell when that happens.

**3. The bend limit** (`port/tune_halitus.py --bend DOWN,UP`; the tool only, no sample moved). The
tuner may move the tube only as far as a player can bend the note with the lips:

- -50 to +25 cents: Chen, Smith & Wolfe 2011 (JASA 129:415): lowering is easier than raising;
- Ukshini & Dirckx 2023 (Applied Acoustics 206:109309): one written D5 spans about 60 cents over the
  lip force.

A cell that needs more is clamped, and the tuner prints the cents left. Without `--bend` the table
is the same to the byte (alto 56 mf and tenor 61 p tuned with both versions of the tool).

Every note that cannot reach its pitch inside that limit (the stored tables, `bendmap54.py`):

| saxophone | notes | dynamics | move needed (cents) |
|---|---|---|---|
| alto | 49 | all | -53/-54 |
| | 63 | | +27..+30 |
| | 64 | | +46..+53 |
| | 65 | | -68..-71 |
| | 66 | | -56..-59 |
| | 71 | | +38..+44 |
| | 74 | pp, p, f, ff | +33..+35 |
| | 75 | | +41..+54 |
| | 76 | | +52..+58 |
| | 77 | | +56/+57 |
| | 78-80 | | +894..+977 (an octave up: these play on the lower mode) |
| tenor | 44 | | -54 |
| | 59 | | +26..+29 |
| | 60 | | -74..-77 |
| | 61 | | -67..-70 |
| | 62 | | -51..-54 |
| | 67 | | -107..-110 |
| | 68 | | -59..-63 |
| | 72 | | +31..+33 |
| | 73 | | +29..+31 |
| | 74, 75 | ff | +911, +946 |

That is 13 alto notes and 11 tenor notes. This list measures the next steps.

**4. On paper: why the second register needs those moves** (no sample moved; the scripts are in
`winds-archive\rust-work\r29`).

- **The register vent's place** (`paper54.py`). The vent raises the second mode at alto 65-71 by 22-71
  cents and at tenor 60-66 by 20-59. The UNSW tenor's octave key moves it -1 to +5 (diagnosis only).
  The vent sits at 0.2 of each fingering's sounding length, so for the low fingerings it sits far from
  the second mode's node. Placed once on the body, it gives written C♯5 about -20 cents under F♯5,
  where Ukshini & Dirckx 2023 measure about -20 (v64: -44.6). The place is fitted on the same paper's
  D5 (30-40 cents over F♯5): alto 0.205 m, tenor 0.286 m under the body's top. That is v65, an arm
  not yet rendered. The 2025 paper (Ukshini & Dirckx, Acoustics 7:15) holds half: the valve lies
  farthest from the node at G♯, as measured. The nearest note is E, where the paper finds D; D would
  need the vent at 0.243 m or more, against the 2023 calibration.
- **The bore's own second mode is flat** (vent closed, with the reed): alto -12 to -40 cents re twice
  the first, tenor -11 to -46. The UNSW tenor's bore reads +17 to +43 (bare). The mouthpiece's
  cavity is the lever: at alto 49-52, `mp_vol` 1.0 moves it +15 to +61, and 1.6 moves it -19 to -56.
  The alto's 49-52 second regime (7-9 cents flat) belongs to this, not to the vent. Its mode heights
  are as measured: the second mode is 4.7-5.3 dB over the first, the UNSW tenor 3.4-5.0.
- **The top notes: the start, not the tube** (`growth54.py`, `seeded54.py`, the oboe's method). At
  alto 78, 79 and tenor 74, 75 ff, the first mode grows as fast as the note's or faster, and from a
  normal start the note falls to it. With the note's own mode already ringing when the reed is
  released, it holds:

  | note | normal start | seeded start | move needed (cents) |
  |---|---|---|---|
  | alto 78 | | -58 c | +21 |
  | alto 79 | | -24 c | -26 |
  | tenor 74 | | -60 c | +10 |
  | tenor 75 | | -37 c | -12 |

  So the fault is the start. Alto 80 is different: it holds its own mode from either start, but 110-120
  cents sharp, past the limit. No register-vent size or place makes 79 or 80's mode grow first.

**5. The battery is read cut at the note-off** (`battery33.py`, `B33_CUT`), from this round on. Cut
there, DSP 49 and DSP 50 read 25 failures each, the same lines. The whole render had read 20 and 23,
because the release window was all of the difference.

**6. Two bores tried and refuted: v65 and v66** (`modal_sax.py`; neither is LATEST and no sample
moved; the data and logs are saved in `winds-archive\rust-work\r29\v65-save` and `v66-save`).

- **v65** places the body's vent at one place (alto 0.205 m, tenor 0.286 m). It was tuned with the bend
  limit (`tune_halitus.py --bend 50,25`) on alto 71 and tenor 66, then rendered at every dynamic on
  seeds 7 and 11-13. 39 of the 40 renders fail.
  - Alto 71 loses its octave at every dynamic (-28 to -183 cents).
  - Tenor 66 loses it at mf, p and ff. At f it sits clamped at +25 and plays aperiodic. At pp one seed
    of four passes (s12, the 40th render).
  - The paper's margin had read 3.6 dB at tenor 66; the 4 dB floor came from this.
- **v66** sets the mouthpiece's cavity from Chen, Smith & Wolfe 2009's middle (1.05 with the reed's
  0.085) and the body's vent by the D5 bar on that bore (alto 0.175 m, tenor 0.24 m). On paper it
  left 14 notes out of the bend limit against v64's 20. Its first render is alto 71 and tenor 66 at mf
  on seed 7.
  - Alto 71 reaches the -50 cent bound and still plays +15.7 cents sharp, in its octave. It needs about
    -65 cents; the paper predicted -11 to -17.
  - Tenor 66 does not speak: the tuner finds no scale (0 of 6 seeds, -250 cents at -95.6). The render
    plays +331 cents, aperiodic, out of its octave. The paper predicted that it speaks at -31 to -36.
- **What failed is the predictor.** The paper read the note's move from mode 2's shift alone. It missed
  v65 and missed v66 by 50 cents and more, calling tenor 66 the wrong way. The bore's geometry is not
  changed again until a predictor explains the renders already made (v64's top notes, v65's ten
  cells, v66's two), fitted on v64 and tested on v65 and v66.

**7. A predictor, a retune, and four bores on all 320 cells** (Python only; no candidate is LATEST, no
sample moved; scripts and logs in `winds-archive\rust-work\r29`).

- **Predictor (c)** runs the reference's own loop (`modal_sax.synth` with the tuner's corrections, seed
  7) on the cell and judges it like the tuner: |c| < 3, h > -3, f1 > -30, in its octave. On v65 and
  v66's renders it is 12 of 12 right on speak or fail; on v64's 58 tuned cells its median error is
  0.4 cents, the worst 3.0. The paper predictor (mode 2's shift alone) had missed by 50 cents.
- **Why v66's alto 71 was sharp.** Its mode 2 sits +96 cents over the note at scale 1 (v64 +14), and
  the reed's own flow pulls the note 25-53 cents flat of its mode; the modes near 2f and 3f move it 8
  cents or less.
- **The bend limit is judged after a retune.** One constant K per instrument: the median move of the
  first register at mf. A cell fails if it does not speak (or plays a disguised mode, |move| > 300)
  or lies past -50 / +25 cents re K. Under this rule v64 fails 27 of 160 cells in the first register
  (alto 63-64; tenor 56-59) and 89 of 160 in the second (17 not speaking, 72 out).
- **The retune is a maker's scaling of the whole bore**, not a mouthpiece pulled on the cork. The body
  scaled as a similar figure by s = 2^(-K/1200) (every radius, length, flare, chimney and vent place;
  the mouthpiece's cavity and the reed kept) moves its first six modes by 5 cents or less beyond x 1/s.
  Run through (c), tenor 60 mf needs -12.3 cents where the rule predicts -10.4, alto 71 mf -51.1
  where it predicts -43.2 (the alto's breath rises from x1.03 to x1.09). Both are under 10 cents.
- **The breath curve on v64 is closed.** At the four top notes with the curve kept inside the limit
  none of 16 cells speaks, and on the shipped tube the curve lost 73 cells of the race and won none.
- **The cavity.** Swept at 1.03, 1.135 and 1.24 (with the reed's 0.085) through (c): 1.24 brings the
  whole first register inside the limit. Its K is alto -32.8, tenor -46.6 (v64 -4.6 and -25.1).
- **The body's vent.** One place for every fingering (0.25 m alto, 0.34 m tenor) is set against a rule:
  an idealised vent per fingering, with no published place claimed; one rule computed from each
  fingering (the pressure node of its own mode 2, vent shut), not a table tuned note by note. This
  comparison was decided after a 4-cell result (the rule 3 of 4, tenor 66 failing), so the 70 cells
  below are not a blind test. On the body's 70 cells (alto 65-71, tenor 60-66, every dynamic): the
  single place fails 14 (alto 71 at four dynamics, tenor 65 and 66 at all, none speaking); the rule
  fails 6 (alto 71 p, tenor 66 at all, none speaking), with a median |move - K| of 5.9 cents against
  11.3.
- **The neck's vent.** No single neck place serves 72-80: the high places cure 72-77 and silence the
  top, the low ones the reverse. The same rule there (each neck fingering's own node, 0.125 m at alto
  72 down to 0.020 m at alto 80) fails 3 of 8 test cells at mf against 6 for 0.03 / 0.02. The top does
  not go silent at its node (alto 79's node is where 0.03 already is), so no second rule is used.
- **The four bores on all 320 cells, cavity 1.24 unless v64:**

  | bore | first register fails | second register fails | not speaking | out of limit |
  |---|---|---|---|---|
  | v64 (shipped) | 27 / 160 | 89 / 160 | 17 | 99 |
  | single places | 0 / 160 | 65 / 160 | 24 | 41 |
  | rule on the body | 0 / 160 | 57 / 160 | 16 | 41 |
  | rule on body and neck | 0 / 160 | 43 / 160 | 29 | 14 |

  The rule on body and neck fails fewest. Its failures are:
  - alto 71 p; alto 72-74 at pp, p, f and ff (only mf speaks at their nodes; started where mf starts,
    73 and 74 at pp and ff still fail); alto 79 ff;
  - alto 79 out (-74) and 80 out (-103);
  - tenor 66 at every dynamic, 67 f and ff, 68 at every dynamic, 69 mf, f and ff;
  - tenor 75 out (-58 to -73).
- **Open defects.** Tenor 66 is a counted defect with either body vent. The vent at its node silences it,
  as it does tenor 68 and 69 at the louder dynamics, and alto 72-74 away from mf. This points at the vent
  model itself (its size, its losses, its flow at playing level), none of them sourced. The top (alto 79
  and 80, tenor 75) is counted and not chased this round. Breath: the rule's cells off the table's breath
  run x0.91 to x1.09, and the soft top needs less breath (alto 78-80 x0.91-0.97). That runs against Fuks &
  Sundberg's rising pressure up high, so the players' breath curve is judged again on the winner as its
  own change.

**Gates.**

- dsp halitus 43/43 with the tenor's golden re-pinned (release).
- The engine:
  - `inst_halitus` 10/10; one voice costs 1.25 times Arcus's cello timed beside it (the gate is 2);
  - `rt_memory` 77/77, `null_tests` 26/26, `inst_contract` 59/59, `halitus_image` 1/1 (release).
- clippy (`-D warnings`) and rustfmt are clean; the emitter's `--check` gives the same files.
- G8 is 60/60 on 16 seeds (core 36/36), and its whole log matches DSP 50's line for line.
- The listening set is as in round 30, with 07's GRAIN accepted.
- The battery, cut at the note-off: 25 failures, the same lines as DSP 49 and DSP 50.
- The app's tests pass:
  - `halitus_e2e` 4/4;
  - `instrument_reference` 1/1: Reed -18.4 LUFS on the staging triad, inside its -18.7 ±4.5.

## Round 30: one reed, one note; the vibrato's level; the instrument's output level (DSP 50, 2026-12-25)

DSP 49's peaks over 0 dBFS (round 29b's last paragraph) came from two faults and a level. Each is fixed
on its own, and the held note does not change: before its note-off every note of both saxophones, at
every dynamic, is DSP 49's to the bit once the output constant is taken back (`tenor52.py`, seed 11,
held 1.5 s: 160 of 160 alto cells and 160 of 160 tenor cells), and as heard it is DSP 49's times
10^(-6.5/20) within 1.2e-7.
So the held-note score of record is DSP 49's.

**1. One reed, one note** (`halitus_unit.rs`). A tongued note used to start a second voice while the
last one's release still sounded, and the two summed. Now a new tongued note stops every sounding voice,
held or releasing; the reed closes under the tongue over 4 ms and the bore and the bell ring out. Slurs
(legato on, a note held) are as before.

- **The release, against the takes' ends.** First, which ends are natural: Good-sounds, Iowa 1997 pp
  and mf, VCSL and 14 of Iowa's 32 ff ends decay into the room. TinySOL is trimmed at most notes,
  Weresax ends above -20 dB and SaxTimbre is cut short, so they are left out. DSP 49's release held for
  255-475 ms after the note-off and fell 20 dB at 690-710 ms. The fade now starts at the takes' knee
  (`REL_START`, per class): from the note-off it stays within 3 dB for 40-90 ms and is 20 dB down at
  140-290 ms. The knee sits 110-250 ms before the -20 dB point; the takes' sits 100-260 ms before it
  (`rel52.py`).
- **No click at the cut** (`click52.py`, `click53.py`: ff, alto 49 and 80, tenor 44 and 75, the
  worst of 24 phases). Cutting a release (the new case): the largest sample step is 0.16-0.48 times
  the note's own, and the band over 10 kHz is 10-17 dB under the note's own brightest 5 ms. Cutting a
  held note (legato off, the path DSP 49 already had): 0.86-1.14 times, and over 10 kHz -1.6 to +1.0 dB
  against the note's brightest frames. Rendering the new note alone and subtracting it shows where that
  comes from: the new note is silent (-99 dB) for the first 20 ms after the cut, so the burst over 10 kHz
  is the old note's own reed closing under the tongue, not the new note's attack.
- **The note's meaning, end to end.** `inst_halitus.rs`: the sustain pedal changes no bit (Halitus
  reads it only as a modulation source); a slur starts no voice; a tongued note starts one; a repeat at
  the note-off sounds anew, its peak within 0.5 dB of the note alone and its body within 1.5 dB; a
  staccato line peaks at most 0.67 dB (alto) and 0.48 dB (tenor) over one of its notes alone.
  `halitus_e2e.rs` plays the same staccato line from a clip through `CantusApp` at 120 BPM. Chords do
  not exist: the unit is one voice (`one_voice`).
- **Open: a repeat sums with the last note's ring.** The tongued voice's bore and bell ring out on
  their own voice, so a repeat of the same key adds to that ring at the same pitch. The ring alone is
  3.5 dB under the note for the first 50 ms and 16 dB under at 50-200 ms (tenor 52, 0.2 s notes, the
  line less the repeat rendered alone). The repeat's body reads +0.5 dB over the note alone in the
  phrase tool and +1.2 dB in the engine's test, and its peak rises with it (+1.1 dB). Its peak over
  its own body does not rise (-0.1 dB), and the test holds that. A real saxophone has one air column,
  so the new note starts from the column's motion and does not stack on it. The plan: hand the cut
  voice's bore to the new voice at the same key, or damp it under the tongue.

**2. The vibrato's level** (`halitus_player.rs`, `VIB_AM`). Two readings had disagreed: tenor 47 ff
"swung ±3.5 dB at 10 cents", and "the depth is already right at 0.95 dB per 10 cents". The first was the
peak-to-peak of a 20 ms RMS on the tenor's lowest notes (6.7 dB = ±3.35); the second was the median,
over the alto's notes only, of the harmonic sum's swing at the vibrato's rate (an amplitude). Mapped per
note and dynamic on both saxophones (`vmap52.py`), DSP 49 swung alto mf/ff 0.45-2.34 dB and tenor ff
0.88-2.98 dB (amplitude, per 10 cents), and peak to peak the tenor ff 2.2-6.7 dB against its takes'
3.3-4.2.

The cause was the port, not the bore. DSP 49 tilted its colour with the vibrato (`VIB.2`, -1.6 per
unit of the wave) on the ladder of minimum-phase high shelves; moving a shelf's gain at the vibrato's
rate moves the phase of each harmonic, which reads as frequency modulation in quadrature with the
pitch. With the tilt off (`vibt52.py`) the pitch tracker reads 9.0 cents for 10 (it read 11-13 at the
low notes), and the bore's own level swing is only 0.11-0.15 dB per 10 cents, so the whole swing and
its -140° phase came from the tilt. The reference (`modal_sax.py`) tilts zero-phase bands. The idea of
a build-up lag (`VIB_LAG`) is dropped with its cause.

The fix: the colour tilt is off (`VIB_TILT` 0), and the breath's level follows the vibrato wave
(`VIB_AM`: dB per 10 cents, and its phase against the pitch), only when the vibrato is on. A trial
of the gain (`vama52.py`) lands the measured phase 8-12° after the gain's, and the depth 0.91 times
the gain's, the same at every note. Chosen from the vibrato takes:

| | gain (dB per 10 ct, phase) | engine, measured | takes |
|---|---|---|---|
| alto | 1.02, 153° | 0.93 dB, +159°; brightness 0.24 dB, +158° | 0.93 dB, +165° (Iowa anechoic ff, 32 notes) |
| tenor | 1.64, 145° | 1.53 dB, +151°; brightness 0.09 dB | 1.53 dB, +153° (SaxTimbre pp-ff, VCSL mf) |

Per note (`vmap52.py`, DSP 50, every third note, pp/mf/ff, seed 7, 10 cents), the harmonics' level at the
vibrato's rate and the 20 ms RMS peak to peak:

- alto: 0.73-1.55 dB at +154 to +168° at every note but two. 61 mf/ff (0.31, 0.02) and 76 mf/ff (0.54 at
  -177°, 0.45 at -61°), where the bore's own swing runs against the gain. Peak to peak 1.8-3.5 dB
  against Iowa's vibrato takes' 1.9 (their own plain takes 0.3-0.7; the engine's vibrato off 0.1-1.3);
- tenor: 0.95-1.76 dB at +141 to +165° at every note; peak to peak 2.2-4.4 dB against the takes'
  3.3-4.2 (DSP 49: 2.2-6.7, 47 ff the largest).

Open: the brightness swing. Without the tilt the engine's brightness moves alto 0.24 dB at +159°
(takes 0.66 at +168) and tenor 0.09 (takes 0.4-1.45). It needs a zero-phase tilt (linear-phase bands),
a plan item.

The vibrato off (the default) leaves every bit as it was.

**3. The output level** (`OUTPUT_DB`, -6.5 dB, the whole instrument, both saxophones). The project's
convention is `cantus-ui/tests/instrument_reference.rs`: each kind's new instance plays the staging triad
(C4 E4 G4, velocity 100, 2 s) at -18.7 LUFS ±4.5, and Reed is in the list. At 0 dB the triad read alto
-11.9 LUFS and tenor -13.4 (the engine's own triad, `halitus_level`, the same reading). The other sustained
kinds sit at -18.5 to -20.0 (Organ -18.5, Wavetable -18.7, Analog -19.2, Sampler -19.2, BowedString
-19.3, Fm -20.0; median -19.2). -6.5 dB puts the two saxophones at about -18.4 and -19.9, their mean at
that median, not at the tolerance's edge. The tuning table, the tests' levels and the analysis tools read
the voice on its law (`halitus_render` takes the constant back unless `out=1`).

The highest peaks left, as heard (`peak53.py`, seeds 7 and 11-13; held ff at velocity 127, the scales
at velocity 1.0), every control at its default:

- alto: held ff -7.1 dBFS (76's start), tongued scale -7.0, slurred -7.5;
- tenor: held ff -4.1 (48), tongued scale -4.2, slurred -4.6 (44-48).

With the vibrato: at 10 cents the alto -7.3, the tenor -2.4. At its 40-cent maximum the alto reaches -3.8
and the tenor +2.8 dBFS at 44-49 (crest 12 dB): the level's swing is linear in the depth, and the takes
only show 7-11 cents. That is an open item: the swing past the takes' depth needs a reading of a wide
vibrato before it is bent or capped.

Halitus has shipped in no release (master and every beta tag are schema 106 and hold no Halitus), so no
migration is needed.

**Gates.** dsp halitus 42/42 with the goldens re-pinned (the coverage map: 98 of 816 cases at the known
notes, as DSP 49); the engine's `inst_halitus`, `halitus_image`, `inst_contract`, `null_tests` and
`rt_memory`; clippy and rustfmt clean. G8 60/60 on 16 seeds (core 36/36).

- **The listening set** gains one FAIL: 07 (alto 68 ff, vibrato) GRAIN, its level moving 0.63 dB at
  2-20 Hz against 0.31 for its one take (Iowa's vibrato A♭4 ff). That take is the third stillest of
  Iowa's 32 vibrato takes (`grain53.py`: median 0.54, 90 % 0.77, largest 1.26 at 73). Its level swings
  0.33 dB per 10 cents against the 32 takes' median of 0.93, which `VIB_AM` follows. The engine's 0.63
  sits between the median and the 90th percentile of the 32.
- **The battery** goes from 20 to 23 failures on 4 seeds: alto 56 mf DRY (a third seed, -49.6 dB), alto
  78 ff AIR (one seed), tenor 60 mf BLUNT (one seed). The battery reads the whole render, release
  included, and the release is the one thing that changed before its window ends. Cut at the
  note-off, alto 56 mf, tenor 60 mf and alto 78 ff read the same in DSP 49 and DSP 50 to the
  hundredth: rise, attack peak, air 1-2 and 2-4 kHz. Read whole, DSP 49's long release had been
  counted as part of the steady note.
- **The app's tests** (`instrument_reference`, `halitus_e2e`) need `cantus-ui`, which builds only in the
  common queue. They were queued when this was committed, and their result is added below when they run.
- **CPU**: one voice 1.23 times Arcus's cello timed beside it (the gate is 2), on a loaded machine.

## Round 29b: the alto's level, note to note, from the takes (DSP 49, 2026-12-24)

**Why.** DSP 48's first build put mf above f at four notes, and every gate was still green. The cause
was the tuner's loudness law (-26/-21/-18/-15/-12 LUFS), which is flat across the range. The top
notes had drifted under it at every dynamic: 76 by 5-8 dB, 77 by 3-7, 74-75 and 78-80 by 2-4. Real
saxophones are not flat.

**The target** (`rust-work/r25/tools/levelpass29.py`). Every take and every render is read the same
way: integrated LUFS over the steady window. Each session (one player, one desk, one gain) gives a
note-to-note profile at one dynamic: TinySOL pp, mf and ff; Weresax p and f; GS Raúl mf; Iowa ff.
Each profile is set to zero mean and filled at its missing notes by straight lines: 49 pp, 50 p and
57 mf. The seven profiles are averaged, then smoothed over a semitone each side (1-2-1). One session
varies 2-4 dB from note to note. Sessions at neighbouring dynamics also disagree by more than the
law's 3 dB step: at 63, Weresax's p would stand over the mf of the other two. So one pooled profile
carries the shape and the law carries the steps. The law's steps sit inside what one session shows:
TinySOL pp to mf 3.1-17.9 dB (median 9.3), mf to ff 3.7-11.3 (6.0); Weresax p to f 1.5-6.0 (3.9).

The profile: -2.2 dB at 52, -1.5 across 55-63, up to +2.3 at 68-69, down to 0 at 72-73, then up to
+2.7 at 79. Each dynamic keeps its own loudness as a whole: the target is the law, plus the
engine's own median offset from it (this reading sees the tuned notes 0.5-1 dB over the whole
render's LUFS), plus the profile.

**The pass.** Every alto entry's level and held level move by the target less the engine's own,
read on tuning seed 7 (`relevel_cells.py`): -2.7 to +8.8 dB, 76 the most. This is gain only. The
tone, the noise and the start move together with the level, and no other number changes. The tenor
is untouched.

**Judged on seeds 11-13.** Held, the alto is now off the target by a median of 0.27 dB (90 % 0.76,
max 1.42); before the pass it was 1.76 (90 % 3.06, max 8.36). f > mf > p holds at every note, each
step 2.7-3.2 dB. The plan predicted these three figures from seeds 11-13 before the build, so what
is left is the spread between seeds, not the pass: 80 (+1.1 to +1.4), 59-60 (+0.7 to +1.3) and 64
(-0.6 to -0.9).

**As a phrase** (`scale29.py`: the scale up and down at each dynamic, tongued and slurred, seeds
11-13, each note's level against the scale's mean beside each take's own scale). No step of the
engine is larger than 1.7 dB. The takes jump 2-9 dB from one note to the next and change sign from
one session to another: at pp, TinySOL's 73→74 is +8.7 and 74→75 is -2.7. scale29 flags a step that
leaves the takes' range at its dynamic by more than 1 dB. It flags 25 tongued and 24 slurred, and
nearly all of them are a take's jump that the engine smooths. One step sticks out at every dynamic:
64→65 rises 1.2-1.7 dB. There, Weresax's p and f fall 2.3-2.8 dB and the mf takes rise 3.8-7.8. The
profile asks +0.9; on the judging seeds 64 lands 0.6-0.9 under it and 65 0.4-0.6 over it. 69→70
falls 0.9-1.0 dB against the takes' 2.9-5.7, because the profile's 1-2-1 smoothing softens it.

**76 at its new level** (`gain29.py`, DSP 48 against DSP 49, seed 11). Each render is the old one
times one gain, to the sample. At 76, 52, 69 and 79, at every dynamic, the 1st-99th percentile of the
ratio equals the table's step. 76 ff now peaks at -0.8 dBFS; 52 ff peaked at -0.5 before. 76's start
against the takes, at equal loudness:

- rise: pp 280 ms (TinySOL 298); mf 68 ms (GS 32-34, TinySOL 182); ff 30 ms (Iowa 22, TinySOL 48);
- attack peak against the steady tone: among the takes.

76's air at mf and ff sits within the takes from 0.2 to 4 kHz. At pp it is 20 dB over TinySOL at
0.2-1 kHz (-42 against -62) and 3-7 dB over at 1-4 kHz. A gain moves the air with the tone, so that
ratio was there before the pass. It is pp's breath noise, noted for later.

**The tenor is the same to the bit**: seed 11, every one of its 160 cells reads the same LUFS as DSP 48.

**The tenor, reported** (seeds 11-13, against its own takes' pooled profile: GS Raúl mf; VCSL mf and
f at every other note; SaxTimbre at eight notes for each dynamic). It is off by a median of 1.23 dB
(90 % 2.67, max 4.1). It is 3-4 dB under its takes at 44-45 and 1.5-4 dB over them at 56-60 and 72-74.
p < mf < f holds at every note, with steps of 2.8-3.2 dB. It is unchanged, as approved.

**New tests.**
- `halitus_level_tests.rs`: p < mf < f at every note of both saxophones, each step 0.75-9 dB. The
  bounds are half the smallest and half the largest two-step span within one session.
- The coverage map in Rust reads the octave as the analysis map does. A frame is the octave above
  when the waveform over half its period correlates above 0.80 (the map's YIN dip under 0.2;
  measured on DSP 48's renders, the map's octave-up frames read 0.79-0.85 and its on-note frames at
  most 0.80; round 29's 0.94 never saw alto 77). It is also the octave above when its odd partials
  (1, 3, 5, 7) are 15 dB under its even ones. The in-between velocities now run at every note.
  Beside a register or bore change they run on three seeds held 1.5 s.
- Alto 77 joins the known list. Between mf and f it goes up the octave for 60-440 ms on all 8
  seeds; DSP 47 does the same. It is round 30's first fault.
- At the map's threshold the test also sees what the Python map showed on DSP 48 (round 29's
  table, 8 seeds), and the old 0.94 never did: alto 55-57 at f and ff start an octave up for
  50-290 ms (55 ff on 7 seeds of 8, 56 ff on 6, 57 ff on 4), and alto 51 and 54 at mf-f leave the
  note for 60-80 ms (51 mf on 5 seeds of 8). They join the known list as open faults, not
  accepted behaviour: round 30 takes them after the second register's starts.

**Gates.** dsp halitus 41/41 (the coverage map with the in-between velocities, the level test);
G8 60/60 on 16 seeds (core 36/36, the same list as before); the battery 20 failures on 4 seeds,
the same cells and readings as DSP 48 (its readings do not see a gain); clippy and rustfmt clean;
the goldens re-pinned as above.

**The peaks** (`peak51.py`, `peak52.py`: every note at velocity 127 held, the scale tongued and
slurred at velocity 1.0, seeds 7 and 11-13). The pass lowers every alto peak: held ff +0.6 → -0.6
dBFS, slurred +1.2 → -1.0, tongued +5.7 → +5.1. But the model passes 0 dBFS, and did before: the
tenor's low notes at ff reach +2.4 held, a tongued scale +6.1, and the vibrato (off by default)
+7.8. Two faults make most of it, both older than this pass: a tongued note starts a second voice
while the last note's release still sounds (the two sum), and 10 cents of vibrato swing the level
±3.5 dB. Round 30's DSP 50 fixes both, then lowers the whole instrument by one constant.

## Round 29: the alto's partial-5 hole, the reed's rest opening; a map of every semitone (v64, DSP 48, 2026-12-24)

**Where the hole comes from** (winds/w0 analysis 39.2). At 72-75 mf, partial 5 sat 21-30 dB under every
take (ff 7-25). Each of the following was moved alone, watching the hole's depth (73 and 75, mf and ff,
the radiated partial 5): the register vent (3 dB or less), the radiation, the bore (neither the modal nor
the walked impedance has a zero near 5 f), the reed's resonance and the lip's load (under 1 dB), and a
softer closure (the lay; it deepens the hole, so the closed fraction's sinc zero is not the cause). The
mouthpiece volume moves the hole both ways but retunes the whole bore. Only the breath moves it one way:
x1.04 / 1.08 / 1.12 / 1.25 takes 73 mf from -33.4 to -29.0 / -25.8 / -23.8 / -19.0 dB, the reed closed 23
/ 25 / 27 / 32 % of the period. The hole is made at the source. Just past the beating threshold (gamma
0.55 at mf) the reed's flow is nearly an even function of the pressure: its odd partials cancel, and h2
is as strong as h1.

**The fix: the reed's rest opening** (`rest_open`). The embouchure is firmer: the same mouth pressure sits
a times nearer the closing pressure (gamma x a), the flow coefficient goes as the root of the opening
over its stiffness (zeta / sqrt a), and the sound comes out a times smaller. The mf at 70-77 does not have
to become ff for this: the operating point moves, not the breath. a = 1.18 is optimal at both mf and ff
on calibration 73 (seed 7: mf 11.94 -> 10.47, ff 14.33 -> 13.48), so there is no lift per dynamic. The
loaded mouth pressure lies inside Fuks & Sundberg's alto pressures (KTH, paper 1: 15-80 cm H2O, peaking
at E♭4-G4, 4-6 cm between dynamics). gamma 0.62-0.67 lies inside the model's playing range (beating from
1/2, extinction near 1). No published closed fraction for the alto's second register was found, and the
two-step closed time 2·x0·f/c does not apply here (it gives more than 0.5).

**The curve, and 77.** The first draw (1.18 from 71 to 76, down to 1.09 at 77) sent 77 mf onto the scaled
bore's lower mode (scale 1.65, where 78 plays), while its p, f and ff stayed on the note's own bore: a
change of instrument in the middle of a crescendo. The engine's register test caught it (116 places
between two registers instead of 78). 77 flips from a = 1.05 (1.04 holds; seeds 11-13). The curve now
comes down as it goes up: 1 at 69, 1.09 at 70, 1.18 from 71 to 75, 1.09 at 76, 1 at 77. **77 keeps its
partial-5 hole** (-28 dB re h1 at every a that holds its bore). mf only: the same curve at ff read worse
on held-out 70 and 72 ff at three seeds of four, so ff keeps v63's. The firmer reed left 73 mf's air
between the partials 0.6-3.8 dB lower (the listener's DRY at 1-2 kHz on two seeds of four), so 73 mf's
turbulence knot comes up 2 dB (-15 -> -13), the least that clears it.

| alto mf, the yardstick (JND), v63 -> v64 | seed 7 | seed 11 | seed 12 | seed 13 |
|---|---|---|---|---|
| calibration 73 | 11.94 -> 10.47 | 11.92 -> 10.26 | 11.78 -> 10.37 | 12.15 -> 10.94 |
| held out (70, 72, 75), median | 12.61 -> 10.88 | 12.56 -> 10.98 | 12.66 -> 10.80 | 12.89 -> 11.40 |
| spent fresh (71, 74, 76, 77), median | 13.25 -> 12.05 | 13.20 -> 12.05 | 13.30 -> 11.95 | 13.60 -> 12.50 |

70 mf alone: +0.02 / +0.09 / -0.01 / +0.12 (neutral to slightly worse). 77 mf: 15.9 / 15.8 / 15.8 / 16.0,
as v63. 76 mf (a = 1.09): 14.2 -> 13.2 at seed 7 (12.0 at 1.18). The fresh figures read before the curve
came down at 77 are dropped. **No untouched check exists for mf**: fresh2 has no mf take. The owner's
blind page decides (`escucha-saxo-r29.html`, held by the coordinator).

The partials the fit did not use (the first draw's 70-77 cells; `colour28.py`): h2 came down in 16 cells
of 16 and h3 rose in 15 of 16, as the cause predicts. h7 rose in only 10 of 16. h4 and h6 fell, where the
takes want them up: the operating point trades evens for odds, and the takes have both. The mf attack
(`onset25.py`, seeds 11-13) is better at 72, 73 and 75 on every seed, and 0.1-0.15 worse at 70. The
listener's battery at 73 mf: BLUNT on 4 seeds of 4 (v63: 3).

**h1 at ff from 75 up (item 2) has another cause.** No move of the source raises it more than 0.6-1.5 dB
(the takes want +6 to +9). In the mouthpiece h1 holds; the radiated sound loses it to the ff radiation
filter, 7 dB brighter at 2-4 f than mf's. Not this round.

**Alto G5 (79) p** played on its own bore (scale 0.98) between a pp and an mf on the scaled bore. It never
sounded its note in the map (an octave low on every seed, at p and halfway to mf). It is tuned again from
the scaled start (`retune_cells.py --starts 1.71`: scale 1.707, 6 seeds of 6), where the reference plays
it. The table's register pairs fall from four to two (tenor D5 and E♭5 f-ff).

**mf stays mf: the level** (`rust-work/r25/tools/lufs29.py`, `level29.py`; seeds 11-13). The retune put
the mf at 72-77 on the tuner's law (-18 LUFS held), but the p and f there sit 1-6 dB under the law, as in
DSP 47. Held, DSP 48 against 47: p and f equal to the bit, mf +0.9, +2.0, +2.2, +2.7, +5.7, +2.7 dB at 72-77,
so mf came out louder than f at 73 (-0.5), 75 (-0.4), 76 (-4.0) and 77 (-1.9). In a phrase at mf (each
note's K-weighted held level), 72-77 stood out from 69-71 and 78-80 by +0.4 to +0.9 dB; the takes (GS Raúl,
TinySOL) by -2.6 and -0.5, DSP 47 by -1.8 to -2.3. The mf level and held level at 72-77 are moved back to
DSP 47's loudness by exactly those amounts (`port/relevel_cells.py`: the gain only; every other number of
the table kept to the bit, the pivot does not depend on the gain). 76 is quiet at every dynamic (p -26.9, f
-21.9 LUFS held), as in DSP 47 and unlike the takes: the next pass (round 29b) sets the alto's level from
the takes' note-to-note loudness.

**Alto 73 mf's attack** (the battery's BLUNT on 3 seeds of 4, 2 before): the takes rise in 40 and 44 ms
(GS Raúl) and 88 ms (TinySOL); DSP 48 in 64-84 ms (DSP 47 52-66), inside their range. Its peak over the
held level is +0.5 to +1.0 dB (DSP 47 +0.8 to +1.2; the takes +0.9 to +3.4). A small known cost of v64,
taken into round 30 (the starts).

**The coverage map** (`rust-work/r25/tools/cover29.py`; every semitone of both ranges; pp, p, mf, f, ff and
halfway between each two; mf with the jaw's vibrato; 8 seeds; 1.5 s held; 5 120 renders. Slurs of a
semitone, a fifth and an octave across the register key and across the top's change of bore, up and back,
at mf; 192 notes). G8 reads twelve notes (alto 56 61 66 68 73 78, tenor 46 50 55 60 65 70) at five
dynamics; this map reads all 64. The real takes' starts at the register notes (`takeonset29.py`, 107
takes): only one starts an octave off for more than 40 ms (50 ms).

- **Slurs: 192 of 192 clean** (the wrong octave at most 10 ms; DSP 43's crossings hold).
- **The second register's first notes start in the first** (period 2T): alto 65 for 50-70 ms at every
  dynamic on every seed; tenor 60 for 120-150 ms, 61 for 80-110, 62 for 60-80, 72-73 for 90-150; and 74-75
  speak in 160-1 010 ms. The reference does the same. The cause is round 30's (below).
- **Alto, held notes leaving their octave**: 49, 51, 52, 54-57 at mf-ff on some seeds go to the octave
  above for 40-920 ms (52 mf seed 2 from 0.7 s on, odd/even -26 to -33 dB). 55 ff starts in the octave
  above for 110-370 ms on 6 seeds of 8. 76 f-ff and 77 at every dynamic take 60-110 ms to settle (voiced
  off the note). All of this was there before v64.
- **Tenor**: 66 pp/p leaves its note for 140 ms on 3 seeds of 8; 68 pp on 5; 71 mf on 2. These are
  reported, not changed.
- **The test** (`halitus_cover_tests.rs`): a smaller map runs in the normal suite. It reads one seed, the
  marks at every note, and the in-between dynamics, vibrato, a swell from p to ff, a bend of a semitone
  either way and the slurs beside every change of register or bore. It sits under a list of known faults
  (alto 65, tenor 60-62, 66, 74, 75). The list must shrink: a known note that passes fails the test.
  `CANTUS_HALITUS_COVER=full` reads 8 seeds and every case at every note. The top note bends down only (a
  semitone up is past the range; alto 80 lost its note for 310 ms there).

- **`DSP_VERSION` 48.** `NoteTerms::rest` and `zeta_mul` (emitted; 1 and 1 everywhere but alto mf 70-76);
  the player smooths the flow coefficient as it does the breath. The alto's mf at 69-77 and 79 p tuned
  again. No golden moved (alto 0x2496637ac28de035, tongued 0x2753cc8b1d9b7455, tenor 0x82ff52686c7af2e5):
  the phrases do not reach those cells. The tenor is bit-identical (its factors are 1 and 1).
- **Tests:** cantus-dsp halitus 40/40 (with the coverage test), cantus-core halitus 2, the engine's halitus_image 1,
  inst_contract 59, inst_halitus 7, null_tests 26, rt_memory 1; clippy and fmt clean; the CPU ratio 1.18 (1.07-1.25);
  G8 60/60 on 16 seeds (core 36/36); the battery 20 gate failures against DSP 47's 18 (alto 73 mf BLUNT on 3 seeds
  of 4 instead of 2, above); slurs across 70-78 clean on seeds 11-13; the winds suite 53/53. The map at 76-80 on
  8 seeds at every in-between velocity: 78-80 clean, 79 now at every velocity; 77 as in DSP 47 (every case starts
  through 100-110 ms of unclear pitch, and between mf and f it rises to the octave above for 60-440 ms on all 8
  seeds, which the Rust test's stricter octave reading does not see: round 30's); 76 between mf and f now starts
  as its f does (50-70 ms of unclear pitch before 70 ms, 6 seeds of 8), settling when DSP 47's did.

## Round 28: a new fresh set, the seeds, the p attack (v63, DSP 47, 2026-12-24)

**What is still unread** (winds/w0 analysis 38.1, written before any fit). Every alto note 49-80 had
been read; never read by any tool: Weresax's second round robin (`*_rr2_cnd`, p and f, all notes) and
Iowa's vibrato takes (their attack). They are the new fresh set, **fresh2**, at every note but the
calibration's (at the calibration's six, "cal2", for diagnosis and fitting). Its limit: no new player or
horn, only second performances of players already read.

**Seeds** (analysis 38.4). Every reference reading had rendered seed 7. On seeds 11, 12 and 13, fixed
before reading and paired: the yardstick (mf and ff) calibration 0.86 / 0.86 / 0.86 / 0.87, held out
0.96 / 0.97 / 0.95 / 0.97 (seeds 7 / 11 / 12 / 13); v62's pp gain on the spent fresh set 12.28 -> 8.79,
12.08 -> 9.12, 12.37 -> 9.55, 11.69 -> 8.35, 79 pp 12.7-13.0 -> 8.2-8.4 and 80 pp 13.1-13.6 -> 8.2-8.8 at
every seed. Round 27's figures hold. Candidates are judged paired on 11-13 from here.

**The p attack (v63).** Weresax, the only p source, rises in 16-50 ms from 61 up. Its files are cut at
the note, but every p take starts 26-43 dB under its held level, below the rise; both round robins and
both microphones agree; it overshoots +1 to +3 dB in 60 ms (tongued); and its p is 3.5-5 dB under its f
(a light mezzo-piano). So it is the player's, and the model's p (settle from 25 % over 100 ms: 143-187
ms) was too slow. The p settle is now 0.2 over 40 ms to 73 and v62's 0.75 over 100 ms at 78, straight
between (`data::SETTLE_NOTE`; 78's p colour, too bright, read worse heard sooner on calibration against
both round robins at every seed). What is left of the p attack is its colour, the same in every 30 ms
slice (66 and 73 p darker over 1-2 kHz, 78 p brighter at 2-4 kHz).

| alto p attack (median / mean), v62 -> v63 | seed 11 | seed 12 | seed 13 |
|---|---|---|---|
| calibration | 4.50 / 4.47 -> 4.12 / 4.14 | 4.51 / 4.46 -> 4.26 / 4.25 | 4.95 / 4.95 -> 4.45 / 4.52 |
| held out (9 cells) | 4.65 / 4.74 -> 4.49 / 4.53 | 4.57 / 4.73 -> 4.45 / 4.67 | 5.57 / 5.30 -> 5.10 / 4.91 |
| fresh2 (25 cells) | 5.63 / 5.66 -> 5.21 / 5.50 | 5.20 / 5.53 -> 5.09 / 5.45 | 6.03 / 6.06 -> 5.87 / 5.73 |

The held colour does not move; pp, mf, ff and the tenor render as v62's. The 78 knot rests on
calibration, but fresh2's top notes had been seen with the first candidate (0.2 / 40 ms everywhere)
before it was set.

**The upper register at mf and ff, 75-78** (analysis 38.3). Swaps on calibration and held-out cells
rank the held colour first in every cell (+16 to +32 % against another source's take; the attack 0 to
+15 %). Its cause is a hole at partial 5 at 72-75 (under every take by 21-30 dB at mf, 7-25 at ff).
Partial 5 +22 dB at 73-76 (fitted at 73) helped held-out mf and ff (75 mf 12.6 -> 11.4, 75 ff 15.3 ->
14.4) but **fresh2 refused it** at f and ff (the held colour against Weresax's second round robin 4.16 ->
4.37; 74 3.4 -> 5.0): not taken. The mf hole is deeper than the ff one; a lift per dynamic would need a
radiation per dynamic, which neither the reference nor the engine has, and fresh2 has no mf take to
judge it. Item 4 (73 pp's AIR gate) was not reached.

- **`DSP_VERSION` 47.** Data only (the emitter: `SETTLE_NOTE`'s p row, `ONSET_TAU`'s p). Both alto
  goldens moved (the phrase's first note is p): slurred -13.72 -> -13.71 dBFS, max |Δ| 0.029, -36.9 dB
  re the old; tongued -13.66 -> -13.65, max |Δ| 0.029, -37.0 dB. The tenor did not move, so the three
  approved cuts are bit for bit as they were.
- **Tests:** `cantus-dsp` halitus 38 of 38 (the p settle per note); `cantus-core` halitus 2;
  `cantus-engine` halitus_image 1, inst_contract 59, inst_halitus 7, null_tests 26, rt_memory's
  halitus 1; clippy `-D warnings` clean; CPU ratio 1.19 (10 runs, 1.16-1.29); the reference's winds
  tests 51 of 51. G8 (16 seeds) 60 of 60; the engine battery (4 seeds) 18 gate failures in the same cells as DSP 46 (its soft cells render pp). No ui code changed.

## Round 27: the upper register's motion, the top pp onsets (v62, DSP 46, 2026-12-24)

**The upper register is not too steady** (winds/w0 analysis 36). The held note's motion was taken
apart (the common level, each partial's own motion, the pitch, the noise's level, and their
couplings; drift, slow and fast bands), and each component of the model swapped for one take's,
the hybrid read against the *other* source's take of the same cell. No component closes the
distance against both sources but each partial's own motion at 78 ff (+12-14 % from TinySOL or
Weresax; from Iowa -21 %); a swap from a take that moves much takes the model 20-57 % further from
one that does not. On the calibration's upper cells the model is as far from a real alto as one
real alto is from another (78 ff 11.8 against 12.1 JND, 73 ff 14.5 / 14.4, 78 mf 12.2 / 12.0, 73 mf
12.0 / 12.5, 68 mf 10.6 / 14.1). So no motion parameter changed. Held out (72 and 75, mf and ff) the
1-16 Hz fluctuation is nearer the takes than they are to each other in all four cells, the
modulation spectrum in two; where 75 is farther in total it is its attack and held colour.

**The old "too steady" reading** (round 25: modulation depth -3 to -4 dB at 2-16 Hz) was the
model's depth against *the median* of the takes, on v57 with pp and p pooled: the loud class
under the middle take (about -4.6 dB at 65-78) while the three sources spread 10-16 dB among
themselves. On v61 with pp and p apart it is -0.9 dB from 68 up and inside the takes' range in 11
of the 12 cells with two or more sources; only **78 ff** sits under every source (4.1-9.0 dB), the
one cell where the partials' swap helped. The reading is kept with its limits: against the range,
never only the median; too steady only under every source; soft cells with pp and p apart.

**The top pp onsets (v62).** TinySOL's pp at 72-78 starts dark and lets its upper partials in
late (78: 29 ms after h1-h2, the model's 7); v61 started 22-29 dB brighter at 1-4 kHz over the
first 60 ms (73 pp all through the first 150). v60's pp onset darkening stopped at 64; it now
rises again from 70: 0 at 70, 24 dB an octave at 73 over 200 ms, at 78 over 80 ms, held above
(`NoteTerms::oc_db` / `oc_ms`; the emitter interpolates, 71 8 / 200 ... 77 24 / 104). The time at 78
is the take's loudness rise (142 ms; the 80 ms darkening rises in 148-152, 200 ms in 306-372). p,
mf, ff and the tenor are unchanged. Not taken: less turbulence at the release on the top pp notes
(the noise before the tone is the reed's start; 78 pp 10.27 -> 10.92).

| alto attack (JND, median / mean) | v61 / DSP 45 | **v62 / DSP 46** |
|---|---|---|
| calibration, every cell / the pp cells | 5.12 / 5.94, 9.96 / 9.13 | 5.06 / 5.56, 7.25 / 7.62 |
| held out, every cell / the pp cells | 5.52 / 6.21, 7.15 / 9.20 | **5.52 / 6.19, 6.88 / 9.10** |
| fresh (read once), every cell / the pp cells | 6.42 / 7.13, 12.28 / 11.32 | **6.42 / 6.94, 8.79 / 10.52** |

Calibration 73 pp 9.88 -> 4.85, 78 pp 10.27 -> 6.19; held out 72 pp 4.26 -> 3.89, 75 pp 7.76 -> 7.21;
fresh 71 6.23 -> 5.53, 76 15.14 -> 12.58, 77 19.14 -> 18.24, **79 12.73 -> 8.25, 80 13.25 -> 8.28**
(round 25's loss there more than undone), **74 7.53 -> 9.03, worse** (reported as it stands; that
set is read, so nothing was tuned on it). The held motion and spectrum do not move (the darkening
is gone by 0.3 s).

**The alto against one real alto from another** (the trombone's yardstick: per cell the median
over the takes of the model's distance, against the median over pairs of sources of one take's
distance from another; JND, swap25's total). mf and ff only; pp has no second pp source (its pairs
are TinySOL pp against Weresax p), so it is never pooled into the figure.

| alto, mf and ff (v61 = v62 there) | cells | model | real gap | ratio | cells farther |
|---|---|---|---|---|---|
| calibration | 12 | 10.13 | 11.75 | 0.86 | 5 |
| held out | 20 | 10.85 | 11.32 | 0.96 | 7 |
| fresh (read once, v62) | 31 | 10.71 | 11.23 | 0.95 | 13 |

By class: calibration mf 0.85, ff 0.85; held out mf 0.96, ff 0.91; fresh mf 0.95, ff 0.94. Under
the total the attack sits at the gap (0.99-1.07), the fluctuation and the modulation under it
(0.62-0.96). The fresh cells farthest past the gap are the top ones: 77 ff 17.6 against 11.3, 77 mf
15.9 / 11.9, 76 ff 16.2 / 12.4 (and 64 ff 11.2 / 7.7). pp apart, the model against TinySOL's pp
alone (the only pp source): calibration 11.3 (attack 9.4, v61), held out 11.5 (8.3, v61), fresh
13.4 (9.4, v62); against Weresax's p 20.9-22.7. No pp-to-pp gap exists to divide by.

- **`DSP_VERSION` 46.** No golden moved: the alto 0xae20cc2a01bdbf4d, the tongued alto
  0xf17b39220a368925, the tenor 0x82ff52686c7af2e5, as DSP 45 pinned them (neither phrase plays the
  alto's top notes at pp). Data only (the emitter's `halitus_data.rs`); the tenor did not move, so
  the three approved cuts are bit for bit as they were.
- **Tests:** `cantus-dsp` halitus 38 of 38 (the onset colour's rows above 70; pp against p at 56
  and 73); `cantus-core` halitus 2; `cantus-engine` halitus_image 1, inst_contract 59, inst_halitus
  7, null_tests 26, rt_memory's halitus 1; clippy `-D warnings` clean; CPU ratio to the cello 1.19
  (10 runs, 1.12-1.26, a busy machine; DSP 45 1.17). G8 (16 seeds) 60 of 60, as DSP 45; the
  engine's battery (4 seeds) 18 gate failures in the same cells as DSP 45 (73 pp's AIR gate as
  before); its 78 pp now rises in 142-198 ms (DSP 45 68-88; the take 142), its 73 pp in 380-454
  (DSP 45 184-360; the take's onset rise 624). The reference's winds tests 50 of 50. No ui code
  changed.
- **The owner's page:** `escucha-rust\escucha-sax-alto-r27.html` (its key apart, in
  `clave-sax-alto-r27.json`) — 73, 75, 78, 79, 80 and 74 pp, the real take against v61 and v62,
  blind; 58 mf, 68 ff and 76 mf of v62 against the real take. It replaces the round 25 pp page.

**Open:** 78 ff's partials move less than every source's; 73 pp's AIR gate at 0.2-1 kHz (v61's
too); 75's attack and held colour; the model's p rises in about 170 ms where Weresax's p rises in
20-50.

## Round 25, part 6: the alto's pp attack (v60, DSP 44, 2026-12-23)

**The swaps first** (winds/w0 analysis 35). At the alto's soft cells the held envelope closed 29 %
of the distance and the first 80 ms 16 %; at its upper register the envelope 14-52 % and the
amplitude motion up to 25 %.

**The soft class was two dynamics.** The measure had pooled TinySOL's pp and Weresax's p against
the model's pp render. Kept apart (the model rendered at each), the alto's p attack is already
near its takes (3.6-5.4 JND) and its pp far (7-18): TinySOL's pp swells in over 130-670 ms with its
upper partials later, where the model rose in 165-190 ms at every note.

**What changed (v60).** The pp settle per note (56 380 ms, 61 150, 66 60, 68 200, 73 200, 78 50;
`data::SETTLE_NOTE`, `bore::settle_at`, each note's curve built with the tables, the onset's v52
time following it) and a darker onset at the low pp notes alone (12 dB an octave over 250 ms at
56, 6 at 61, none from 64, where TinySOL's upper partials do not come late); p keeps its own
entries, unchanged (the reference's `dyn_entry`, the emitter reading the dynamic itself). Fitted
on the calibration cells, then held back by the engine's battery: the first fit (12 dB at every
note, 61 300 ms) read better in the reference (held-out attack 5.51 / 6.13, fresh 6.13 / 6.91) but
the engine, on its tuned breath, rose too slowly at 61 and 66 (ATTACK) and too bluntly at 78 pp.

| alto, pp and p apart (JND, median / mean) | DSP 43 | **DSP 44** |
|---|---|---|
| attack, held out | 5.60 / 7.23 | **5.60 / 6.40** |
| attack, fresh | 6.54 / 8.12 | **6.50 / 7.47** |
| the pp cells' attack, held out / fresh | 11.74 / 12.69, 14.46 / 14.45 | **7.78 / 9.46, 12.28 / 11.70** |
| held motion / held spectrum, held out | 3.27 / 3.52, 4.09 / 4.55 | 3.27 / 3.52, 4.09 / 4.55 |
| held motion / held spectrum, fresh | 3.45 / 3.69, 4.29 / 4.75 | 3.45 / 3.72, 4.39 / 4.77 |
| the reference's battery | 16 | 16 (the same cells) |
| the engine's battery (4 seeds) | 18 | **18** (the same cells) |
| G8 (16 seeds) | 60 of 60 | **60 of 60** |
| CPU ratio (10 runs) | 1.22 | 1.21 (1.10-1.30, a busy machine) |

The pp cells: held out 52 18.1 → 12.2, 58 13.2 → 5.5, 60 13.7 → 5.9; fresh 55 14.4 → 7.7, 57 20.1
→ 13.2, 59 15.5 → 8.3. Worse: fresh 79 and 80 pp (12.5 → 13.4, 12.4 → 13.9), and the fresh held
spectrum's median by 0.1. The tenor did not move; so the three approved cuts are as they were.

**The top notes' second partial (v61, DSP 45).** From 72 up every class's h2 sits 10-25 dB over
the takes' (h1 3-13 dB under). Partial 2's lobe 8 dB down from 73 to 76 and 4 at 78 (its h2 3-13 dB
over), none at 71 (`data::HTRIM`, in `bore::tilt_filter` beside the partials' calibration). Alone (v60a) it put alto C♯5's air over its
takes on the battery's AIR gate at mf and ff (its partials lower, its air re them higher); with
C♯5's turbulence 3 dB lower at mf and ff (`noise_note_db`) both batteries keep their cells (-8 at
78 had put the engine's F♯5 ff air over its takes; -4 does not).

| alto, against DSP 44 (JND, median / mean) | DSP 44 | **DSP 45** |
|---|---|---|
| attack, held out / fresh | 5.60 / 6.40, 6.50 / 7.47 | **5.52 / 6.21, 6.42 / 7.13** |
| held spectrum, held out / fresh | 4.09 / 4.55, 4.39 / 4.77 | **4.03 / 4.38, 3.81 / 4.38** |
| held motion, held out / fresh | 3.27 / 3.52, 3.45 / 3.72 | 3.43 / 3.51, 3.47 / 3.67 |
| the reference's battery / the engine's | 16 / 18 | 16 / 18 (the same cells) |
| G8 (16 seeds) | 60 of 60 | 60 of 60 |
| CPU ratio (10 runs) | 1.21 | 1.17 (0.98-1.33, a busy machine) |

The top cells, held out and fresh: 72-77 1-2.6 JND nearer in attack and held spectrum (first
fit, -8 to 80: fresh 74 ff 6.1 → 4.7, 76 ff 10.6 → 8.1), 78-80 less so with half the trim. The held motion's median on held-out notes is 0.16 worse (72 mf and ff),
its mean and the fresh notes' better: the steadiness is not this. No golden moved (neither phrase
reaches the alto's top notes); the tenor did not move.

**Not taken.**
- *The upper register's motion.* The second register's wander ×1.5 and ×2 read worse (motion
  3.42 → 3.64, 3.74 on the calibration cells) and left 78 unmoved: not the wander's amount.

- **`DSP_VERSION` 44.** Both alto goldens moved (the phrase's soft notes): slurred −13.62 → −13.72
  dBFS, max |Δ| 0.033, −30.5 dB re the old; tongued −13.66 → −13.66, max |Δ| 0.031, −32.3 dB (it
  no longer pins DSP 40's bits: the default sound moved under it). The tenor did not move.
- **Tests:** `cantus-dsp` halitus 37 of 37 (the settle per note, p's own onset colour);
  `cantus-engine` halitus_image 1, inst_contract 59, inst_halitus 7, null_tests 26, rt_memory's
  halitus 1; clippy `-D warnings` clean; the reference's winds tests 48 of 48 (its v60 class run again on the final values). No ui code changed.
- **The owner's page:** `escucha-rust\escucha-sax-alto-pp-r25.html` — six held-out and fresh pp
  notes, the real take against v59 and v60 (the reference's renders), blind.

## Future task: the per-mode radiation (written 2026-12-23; not scheduled)

**Why.** Each note radiates through its own measured response (`bore::tilt_filter`: 8 192 taps,
H = Z_t / Z_in from the reference's transmission-line walk, times the tilt, the calibration curve
and a comb that shapes the partials apart from the air between them). Under a slur nothing in that
response can move with the modes: DSP 42 feeds each response only its own fingering's pressure,
and a short level guard covers the overlap (parts 4 and 5). A radiation that follows the modes
would end both: each mode's state weighted by the bell's transfer at that mode (Z_t's residue
over Z_in's), the weights moving with the slide, a comb that follows the pitch.

**Feasibility, measured on the reference** (tenor 46, 52, 59, 64, 71; alto 61, 73): sampling H at
each partial's nearest mode, against H at the partial itself —

| note | modes (top) | below 2 kHz: median / worst | 2-8 kHz: median / worst |
|---|---|---|---|
| tenor 46 | 31 (4.9 kHz) | 1.0 / 5.3 dB | 2.4 / 5.9 dB |
| tenor 52 | 24 (5.0 kHz) | 1.5 / 7.7 | 2.1 / 6.1 |
| tenor 59 | 20 (4.8 kHz) | 1.7 / 13.8 | 3.1 / 7.4 |
| tenor 64 | 24 (5.0 kHz) | 1.9 / 6.3 | 2.3 / 7.7 |
| tenor 71 | 20 (4.8 kHz) | 3.0 / 14.1 | 3.1 / 6.2 |
| alto 61 | 17 (4.9 kHz) | 1.1 / 20.3 | 3.3 / 11.4 |
| alto 73 | 17 (4.9 kHz) | 1.2 / 6.2 | 3.1 / 10.9 |

Per-mode weights alone are 1-3 dB off at the median and up to 20 dB at a partial that falls
between modes, and nothing above ~5 kHz has a mode. It is therefore a new radiation, not a
setting of today's.

**The plan, in steps, each with its own gate:**
1. *In the reference (Python).* The modal output per mode (each mode's pressure, its quadrature
   from its two past values, weighted by H's magnitude and phase at the mode), plus a direct
   path for the non-resonant part. Measure on steady notes against today's renders: the
   spectral distance in JND per note and dynamic, the three approved cuts.
2. *A smooth per-note correction* (a short FIR or the shelf ladder) for what step 1 misses below
   the top mode, and a broadband path above it (today's response high-passed, or its smooth
   envelope).
3. *The comb that follows the pitch*: the partials-against-air shaping as a comb tuned by a
   fractional delay at the current pitch, instead of a comb baked at the note's.
4. *Fit* on the calibration notes (rule I: held-out and fresh notes both better, batteries no
   worse, the three cuts no worse), then slurs: the weights moving with the slide, no guard.
5. *The engine*: behind a switch (a spec parameter, off by default), its own goldens, the null
   proof (off = today's bits), split invariance, rt_memory, the CPU ratio (one voice's modes
   are already computed; the comb adds a delay line), memory (the tables may shrink: 21 MB of
   responses against per-mode weights and short corrections).
6. *The owner's ear*, blind against today's radiation, before it becomes the default.

## Round 25, part 5: slurs across the register key (DSP 43, 2026-12-23)

**What was wrong.** The slide moved each old mode to the new mode in the same place. Across the
register key the mode that plays changes place (tenor 59, first register, plays its first mode;
60, second register, its second, with the vent's own resonance under it), so the oscillation
followed the old first mode down to the vent's resonance: tenor 59 → 60, 58 → 61, 55 → 62 and
alto 64 → 71 played an octave low, or at half the pitch, for 100-350 ms (alto 64 → 71 held 153 Hz
for the whole note). The legato measure had silently dropped every slur up across the key (17 of
238 on each half: the model never reached the new note); the loud line's alto over-full-scale was
the same fault.

**What changed.** When the mode nearest each note's pitch has a different place (the register key,
or a scaled top note), the slide pairs the old modes with the new by the partial each carries
(`Reed::remap`: in order, a pair costing the log of the ratio of their frequencies over their
notes', a mode alone costing ln 1.22, `REMAP_ALONE`): the playing mode goes to the playing mode,
the old note's second partial's resonance to the new note's (not to the second register's
inharmonic resonance beside it, which seeded a regime at half the pitch), and the modes without a
partner fade out (old) or in from silence (new: the vent's resonance). Pairing by plain frequency
fixed 59 → 60 but left 58 → 61 and 55 → 62 at half the pitch for 70-140 ms; growing the vent's
resonance in more slowly made it worse. The tenor's crossings now land in the right octave in
14-42 ms (tracker, the slide included).
- **Sized on the takes' crossings:** a crossing slide of its own length (up 8-24 ms, down 3-8 ms)
  moved nothing measurable on the calibration crossings (up 4.66-4.79, down 4.53-4.60 JND); the
  8 ms slide stays.
- **The guard** now holds only while the two radiations overlap (the slide and the handover; DSP
  42: 80 ms); without any guard the loud lines peak 0.88 / 0.95, with it 0.86 / 0.75.
- **The noise rise** did not answer to the loss (0.9, 0.5, 0), the slide (5, 8, 12 ms), the breath
  dip (0, 0.15) or the old radiation's ring: +0.45 to +0.49 against the takes' +0.28. The held
  notes' aperiodicity is the takes' (median 0.002 both); the excess is the transition's peak. The
  old radiation now fades over 5 ms with no ring (DSP 42: rings 10, fades 10): the same
  excitation course, the tracker's transition 7.5 → 5 ms, the rise +0.47 → +0.45. Not solved.

| held out (odd scales) | DSP 42 | **DSP 43** | the takes |
|---|---|---|---|
| slurs across the key, down (17; JND) | 4.83 / 4.75 | **4.52 / 4.62** | |
| slurs across the key, up (17) | not measurable (wrong octave) | **4.68 / 4.61** | |
| the other slurs (204) | 3.87 / 4.00 | 3.87 / 3.99 | |
| all (238; 220 for DSP 42) | 3.92 / 4.06 | 3.97 / 4.08 | |
| the level's dip | −3.2 dB | **−3.7 dB** | −4.0 |
| the tracker's transition | 7.5 ms | 5.0 ms | 7.5 |
| the noise rise | +0.48 | +0.46 | +0.28 |

- **`DSP_VERSION` 43.** The slurred alto phrase re-pinned (its slurs cross the key): −14.06 →
  −13.62 dBFS, max |Δ| 0.982, +4.0 dB re the old; the tongued alto (the null proof) and the tenor
  did not move, so every single note is 42's (the batteries and G8 too). CPU ratio 1.22
  (1.20–1.26; the single-note path is unchanged).
- **Tests:** `cantus-dsp` halitus 37 of 37; `cantus-engine` halitus_image 1, inst_contract 59,
  inst_halitus 7, null_tests 26, rt_memory's halitus 1; clippy `-D warnings` on core, dsp and
  engine, clean. No ui code or string changed (the UI build skipped; DSP 42's e2e stands).
- **The owner's page:** `escucha-rust\escucha-sax-legato3-r25.html` — the two real scales (they
  cross the key) with DSP 42 against DSP 43, and six slurs across the key on tenor and alto, the
  pairing off against on, blind.

## Round 25, part 4: each radiation hears its own fingering (DSP 42, 2026-12-23)

**Why DSP 41's slur needed a fade and a guard.** A note's radiation is measured as the bell's
pressure over the mouthpiece's, H = Z_t / Z_in: its poles sit at its own fingering's Z_in zeros
(between that note's partials), where the pressure of that fingering has nothing to excite. Fed
the loop's pressure while the loop's modes move to another fingering, those poles no longer
cancel: the new note's H rang at the old note's partials (+22 dB at one of them), the old note's
coloured the new one, and every switch of the two convolvers left a swell. Each kernel also rings
for 10-20 ms (half its energy by 6-7 ms).

**What changed.** The radiation cannot be interpolated as it is stored (an 8 192-tap response per
note, its comb on that note's partials), so each radiation is fed only pressure its own fingering
makes:
- the fingering a slur leaves is held still (`halitus::reed::Shadow`: its modes and states as the
  loop had them) and driven by the reed's flow, which the loop gives out each sample; its pressure,
  decimated alike, is what the old note's radiation hears until the slide is through;
- the new note's radiation hears the loop's pressure from the end of the slide, where the loop's
  modes are its own, handed over in 10 ms; the old one rings out 10 ms and fades over 10, and the
  two convolvers trade places (`SPLIT`, `RING`, `RING_FADE`). DSP 41's output fade is gone;
- the guard stays, smaller: the louder note's held level itself (DSP 41: + 3 dB), for 80 ms from
  the slur. The two radiations overlap for 38 ms, and a slur across the register key (alto 64 ->
  71) leaves the old register sounding in the loop for some 60 ms; without a guard the loud line
  reached 1.05 (alto) and 1.43 (tenor);
- the breath dips 0.15 over twice the slide (`SLUR_DIP`), fitted with the new radiation on the
  even-numbered scales (0, 0.15, 0.2, 0.3: 0.15 kept the excitation course best).

| held-out scales (220 transitions) | DSP 41 | **DSP 42** | the takes |
|---|---|---|---|
| the transition's excitation course (JND, median / mean) | 4.02 / 4.16 | **3.92 / 4.06** | |
| the pitch tracker's transition (ms) | 22.5 | **7.5** | 7.5 |
| the level's dip (dB) | −1.9 | **−3.2** | −4.0 |
| the aperiodicity's rise | +0.51 | **+0.48** | +0.28 |
| the loud lines' peak (alto / tenor; tongued 0.90 / 0.70) | 0.96 / 0.96 | **0.86 / 0.72** | |

The calibration half: 3.92 / 4.10, −3.2 dB, 7.5 ms, +0.44. Tried and left (calibration): the
split centred on the slide with the loop's pressure on both sides (3.92 / 4.12, dip −1.7, but
1.45 on the loud tenor line); the new fingering held too, from the slur (its states carried, or
from silence: the dip −3.8 but the tracker 12.5 ms); a lower loss (no change in the noise).

- **Not done:** the guard does not go. The two radiations still overlap while the old one rings
  out, and the loop's own register change is slow; a radiation that moves with the modes would
  need the radiation as modes (the bell's transfer per mode, Z_t's residues) and a comb that
  follows the pitch, not a measured response per note: a new radiation, with its own goldens.
  The spare convolver stays (two radiations sound at once); each voice adds the held fingering
  (3 KB).

- **`DSP_VERSION` 42.** The slurred alto phrase re-pinned: −13.95 → −14.06 dBFS, max |Δ| 0.608,
  the difference −4.8 dB re the old; the tongued alto (40's hash, the null proof) and the tenor
  line did not move, so every single note renders 41's bits: the batteries and G8, which play
  single notes, are 41's (18 the same cells; 60 of 60). CPU ratio (10 runs) **1.21** (1.19–1.23;
  41: 1.20). A fork 1 003 → 1 016 KB.
- **Tests:** `cantus-dsp` halitus 37 of 37; `cantus-engine` halitus_image 1, inst_contract 59 (split
  invariance and the at-rest twins through slurs), inst_halitus 7 (the loud lines 0.86 / 0.72),
  null_tests 26, rt_memory's halitus 1; `cantus-ui` halitus_e2e 3 — overlapping notes from a clip
  through the app: slurred, the level dips 4.9 dB and settles at 311.16 Hz (+0.2 ct); tongued, 9.6
  dB; clippy `-D warnings` on core, dsp and engine, clean (no ui code or string changed).
- **The owner's page:** `escucha-rust\escucha-sax-legato2-r25.html` — the two real scales and
  Amazing Grace, DSP 41's legato against DSP 42's, blind.

## Round 25, part 3: the slur, the tenor's start (v59, DSP 41, 2026-12-22)

The reference first for the tenor's start (winds/w0 analysis 32); the slur is the engine's own.

**The slur.** A saxophonist's legato changes the fingering while the reed sounds on. The engine now
plays a note that starts while the last is held that way (`Settings::legato`, on by default; the
spec's `legato`, a switch in the editor's instrument card: *Tongued* / *Slurred*):
- the bore's modes slide from the old fingering's to the new one's over `SLUR_MS` (frequencies in
  log, Q and weights straight, a raised cosine), the reed, the flow and every mode's state carried on
  (`Reed::slur_to`, `Reed::slide`, once a control tick); mid-way the modes' Q dips to (1 − `SLUR_LOSS`)
  of the straight line (a tone hole half open radiates and rubs);
- the new note's radiation runs beside the old one from the slur and is crossfaded in 5–15 ms
  after it (a second convolver: the unit's one spare, lent to the voice that slurs — one reed,
  one slur at a time — and taken back by the next slur; a fork holds 1 003 KB, 800 before;
  past the fade the new radiation alone, to the bit, wherever a block ends), the shelves
  retuned with their states kept,
  the breath glides to the new note's (the player's 20 ms), the level crossfades over the slur,
  the round-5 terms move; no new attack, no onset;
- **a level guard** for the slur and 150 ms after it holds the output under the louder note's held
  level + 3 dB. Each note's radiation is its own (one note's kernel over another's differs by up to
  ±22 dB at that note's partials: tenor 52 → 59 −0.7, +21.9, −2.9, +13.6, −13.9 dB on partials
  1–5), and while the oscillation settles into the new bore its pressure still holds the old
  note's partials: a loud tenor fifth swelled to 3× its held level for ~100 ms with the radiation
  taken over at once (with the past convolved first, 4.7×), 1.45× crossfaded in early, and under
  1.0 with the guard (the headroom test's line, alto 0.96 and tenor 0.96 against tongued 0.90 and
  0.70).
- `examples/halitus_phrase.rs` plays a note list: a note that starts before the last one's end is
  slurred.

**Sized on real legato.** Good-sounds' 34 tenor legato scales (`rust-work\r25\tools\legato25.py`):
a transition takes 7.5 ms (median; IQR 5–12.5) and dips the level 4.0 dB. The engine played each
scale's notes in its time and tuning; the slide's length and loss fitted on the even-numbered
scales (with the radiation swapped level by level, before the fade and the guard), judged on the
others with the final voice:

| held-out scales | tongued (DSP 40) | slide alone (the fit) | **DSP 41** (fade + guard) |
|---|---|---|---|
| the transition's excitation course (JND, median / mean) | 8.46 / 8.48 | 4.23 / 4.38 | **4.02 / 4.16** |
| the level's dip (the takes −4.0 dB) | −8.3 | −1.5 | **−1.9** |
| the pitch's time between the notes (the takes 5 ms) | 7.5 | 2.5 | 2.5 |
| the pitch tracker's transition (the takes 7.5 ms) | 12.5 | 12.5 | 22.5 |
| aperiodicity's rise (the takes +0.28) | +0.30 | +0.37 | +0.51 |

The calibration half reads the same (4.07 / 4.22 with the final voice). The fade costs the
pitch tracker's reading: for 5–15 ms the old note's radiation colours the new note's partials
(by up to ±22 dB), and the track holds within 35 cents of the new note 10 ms later; a fade from
the slur on (0–5 ms) or 2.5–10 ms put the loud alto line over full scale (1.68, 1.29) even with
the guard, so 5–15 ms it is.

**The tenor's quiet start (v59).** Its burst at mf from 55 to 65, gone by 71 (the alto's rule: none
at f and ff). A♭2 ff, which v58's tenor burst lost, is untouched; held out and fresh the attack
4.74 / 5.32 → 4.68 / 5.27 and 5.33 / 6.20 → 5.26 / 6.15 JND; the approved cuts 12.58 / 11.30 /
11.67 → 12.58 / 10.48 / 11.67. From 50 the reference's battery lost a cell (tenor D3 mf's air): from
55 it keeps its 16.

**As good as new.** Every note now starts on a voice whose reed, player, shelves, guard and leak
are a new voice's (plain values, no allocation): a slurred voice brought to rest differed from a new
one's next note in the instrument contract's at-rest twins.

| | DSP 40 | DSP 41 |
|---|---|---|
| The engine's battery (33 cells × 4 seeds) | 18 | **18** (the same cells) |
| G8 (60 × 16 seeds) | 60 of 60 | **60 of 60** |
| The reference's battery | 16 | **16** (the same cells) |
| CPU ratio (10 runs) | 1.20 | **1.20** (1.14–1.25) |

- **`DSP_VERSION` 41.** The alto phrase (notes starting over the last) re-pinned slurred; the same
  phrase with legato off renders DSP 40's hash to the bit, pinned beside it (the null proof); the
  tenor line did not move (its one note is no mf note between 55 and 65): the alto −13.66 →
  −13.95 dBFS, max |Δ| 1.066, the difference +0.6 dB re the old (another phrase).
- **Tests:** `cantus-dsp` halitus 37 of 37 (new: a note over a held one is slurred, dips less
  than a tongued change and settles at its pitch, the first note's release does not stop it,
  blocks of 64 and 480 alike; notes that do not overlap are not moved; the burst's cells);
  `cantus-core` 2; `cantus-engine` halitus_image 1 (the fork 1 003 KB against 1 000),
  inst_contract 59 (split invariance and the at-rest twins with slurs: past the fade the new
  radiation alone, to the bit, wherever a block ends), inst_halitus 7 (the loud lines' headroom:
  0.96 / 0.96), null_tests 26, rt_memory's halitus 1 (the alto's line slurred, the tenor's
  tongued); `cantus-ui` halitus_e2e 3 — the new one plays overlapping notes from a clip through
  the app: slurred, the level dips 1.7 dB and settles at 311.16 Hz (+0.2 ct); the switch on
  *Tongued*, 9.6 dB — and i18n 7; clippy `-D warnings` on core, dsp, engine and the ui's lib
  and test, clean.
- **The owner's page:** `escucha-rust\escucha-sax-legato-r25.html`.

## Round 25, part 2: the attack and the held note's motion (v58, DSP 40, 2026-12-22)

**The owner's ear first.** On a blind page of swaps (the real take with one of the model's
components) he rated nearly everything "already the model" and said the sax **"ya suena casi igual
que el real"** on three tenor cuts (B♭2 f, B3 mf, B4 mf; DSP 37 = 39). From here every change must
stay at least as close on those cuts, and the bar is music (winds/w0 analysis 30-31).

**What changed (v58).** Measured on the takes and the model alike (`onset25.py`: the first 150 ms'
excitation course and the modulation filterbank's depths, in JNDs), fitted on the calibration notes:
- the alto's tongue lets a **burst of air** through at its release (mf: the turbulence +12 dB, gone in
  30 ms): its first 40 ms were too quiet and too dark against its takes. At f and ff as well it passed
  rule I but blunted the engine's alto A♭3 ff on one seed (BLUNT, the battery 18 → 19): kept to mf;
- the alto's **mf onset** darker and longer where its takes' upper partials arrive 60-150 ms after
  the low ones (6 dB an octave over 120 ms to its 70, v36's 3 / 80 ms by 73);
- the **colour's fast wander** x0.5 (tenor) and x0.6 (alto) in the first register, where the model's
  2-16 Hz modulation was 2-5 dB over its takes'.
- The engine: `NoteTerms` gains `oc_db`/`oc_ms` (the onset's colour per note, replacing
  `ONSET_COLOUR`) and `burst_db`/`burst_ms` (the player multiplies the flow noise from the start to
  12 time constants after the release; no cost after). The emitter writes them and scales
  `colour_fast` per register. With the old terms the voice renders DSP 39's goldens to the bit.
- `examples/halitus_phrase.rs`: the engine plays a phrase from a list of notes (for the owner's music
  page; tongued, as the instrument plays: it has no slur).

| | DSP 39 | DSP 40 |
|---|---|---|
| The alto's attack, held-out / fresh (JND, median / mean) | 7.05 / 8.32, 7.43 / 8.57 | **6.44 / 8.04, 6.90 / 8.35** |
| The alto's motion, held-out / fresh | 3.64 / 3.85, 3.64 / 4.01 | **3.26 / 3.52, 3.50 / 3.89** |
| The tenor's attack, held-out / fresh | 4.74 / 5.33, 5.33 / 6.21 | 4.74 / 5.32, 5.33 / 6.20 |
| The tenor's motion, held-out / fresh | 3.13 / 3.53, 4.36 / 4.53 | **2.69 / 3.17, 3.85 / 3.89** |
| The three approved cuts (reference, 3 seeds, JND) | 13.06, 11.45, 11.67 | **12.58, 11.30, 11.67** |
| The reference's battery | 16 | **16** (the same cells) |
| The engine's battery (33 cells × 4 seeds) | 18 | **18** (the same cells) |
| G8 (60 × 16 seeds) | 60 of 60 | **60 of 60** |
| CPU ratio (10 runs) | 1.21 | **1.20** (1.17–1.22) |

- **`DSP_VERSION` 40.** Both goldens moved: the alto phrase −13.66 → −13.66 dBFS, max |Δ| 0.090,
  the difference −28.1 dB re the old; the tenor line −14.78 → −14.78 dBFS, max |Δ| 0.036, −33.2 dB.
  With the old terms the voice renders DSP 39's hashes to the bit (the null proof).
- **Not taken:** the tenor's burst (its held-out attack's mean 5.33 → 5.37, one cell: A♭2 ff), a
  glide in, the tongue's leak, a slower alto pp swell, the breath's and lip's wander per register,
  the alto's second register's colour wander up.
- **Tests:**
  - `cantus-dsp` Halitus 35/35 (a new one: the burst, the onset per note, the null draw);
  - `cantus-engine` (release): `halitus_image`, `inst_contract` 59, `inst_halitus` 7, `null_tests` 26,
    `rt_memory` halitus;
  - clippy `-D warnings` on dsp and engine is clean; the reference's winds tests 101/101.
- **The owner's page:** `escucha-rust\escucha-sax-musica-r25.html` (real scales from Good-sounds
  played by the engine with the same notes and timing, six long notes with their release, the real
  legato beside the model's tongued notes, Amazing Grace on both saxophones; the current and the
  candidate blind as X / Y).

## Round 25: the breath inside one measure, alto F♯5's air (v57, DSP 39, 2026-12-22)

The reference first (winds/w0, `docs/winds/analysis.md` §29).

**The breath's source.** No published measurement sizes the turbulence in a single reed's channel
(Verge, Hirschberg et al., Wijnands, Chatziioannou & van Walstijn, Bilbao, da Silva, Fletcher &
Rossing: mechanisms, no spectrum against flow). The model's noise band widened at the source (2.5 →
5 and 9 kHz) was no better. So the fallback: **one measure** for fitting and judging, the
spectral residual's 17 third octaves with the battery's three air bands inside it.

**Where the air sits.** In that measure the takes' own sets sit 2.83 (tenor) and 3.00 dB (alto)
from their median; v54 sits 4.73 and 4.93. Split: the air is at the sets' spread on the alto (3.26
against 3.33) and 0.5 dB over it on the tenor (2.87 against 2.34); the excitation is 2.0–2.5 dB
over. What is left is in the partials, not the breath.

**What changed (v56, v57).**
- v56: v55's air curve between the partials, scaled per instrument and class on the calibration
  notes alone. Only the alto's loud class takes it (0.64 / 1.46 / −1.27 dB at 0.45 / 1.41 / 2.83
  kHz); the tenor's pick (its soft class) failed fresh. Alto held out 5.62 / 6.49 → 5.62 / 6.45,
  fresh 6.50 / 6.85 → 6.41 / 6.83 (8 of 10 and 13 of 16 loud cells better).
- v57: alto F♯5's air. The top notes the tuner plays on the scaled bore (alto 78–80, tenor 74–75
  ff) sound the fingering's lower mode; its own mode sits at ~1.7 f between the first two
  partials, where the real body has none, and the breath rang there (78 mf's 1–2 kHz air +16 dB
  over its takes). That mode −6 dB (fitted on 78 alone, two seeds): 78 mf's air +16.0 → +1.2;
  fresh, every one of the eight scaled cells nearer its takes.
- The engine: `AIR_SHAPE` and `AIR_BANDS` (the air curve in `tilt_filter`, between the partials,
  built with the kernels: no cost per sample); `SCALED_AT` and `SCALED_DB` (the voice copies the
  modes' weights into its own buffer at note-on when the tuned scale is over 1.3: no allocation).
- The table: alto 78–80 and tenor 74–75 ff tuned again on 16 seeds' rules (the pitch had moved
  +3 to +6 cents; alto 80 p–ff and tenor 75 ff from the scaled start, where the reference plays
  them). Every other alto f and ff level moved by what the air alone moves it, −0.23 dB median
  (the refinish measure on DSP 39's build less on DSP 38's, entry by entry: the alto's levels
  already read 0.1–0.5 dB off their target on DSP 38's own build, a drift left as it was).

| | DSP 38 | DSP 39 |
|---|---|---|
| The engine's battery (33 cells × 4 seeds) | 19 | **18** (alto 56 ff's AIR at 2–4 kHz gone) |
| G8 (60 × 16 seeds) | 60 of 60 | **60 of 60** (G9's listening set: the same four readings) |
| The scaled notes' pitch (alto 77–80, tenor 73–75, 16 seeds) | 3 fail (alto 77 f, 79 p, tenor 75 pp) | **2 fail** (79 p and 75 pp, the same as DSP 38's; every retuned entry within 3 cents) |
| The reference's battery | 16 | **16** (the same cells) |
| CPU ratio (10 runs) | 1.19 | **1.21** (1.12–1.31; no new work per sample) |

- **`DSP_VERSION` 39.** The alto phrase's golden moved (−13.67 → −13.66 dBFS, max |Δ| 0.025, the
  difference −35.7 dB re the old); with `AIR_SHAPE` and `SCALED_DB` empty the voice renders 38's
  hashes to the bit (the null proof); the tenor's did not move.
- **Tests:**
  - `cantus-dsp` Halitus 34/34 (a new one: the air curve between the partials, the data);
  - `cantus-engine` (release): `halitus_image`, `inst_contract` 59, `inst_halitus` 7, `null_tests` 26,
    `rt_memory` halitus;
  - clippy `-D warnings` on dsp and engine is clean; the reference's winds tests 99/99.
- **Clips:** `escucha-rust\dsp41\` (alto F♯5 mf, alto A♭3 ff; `NOTAS.txt`).
- **Not taken** (analysis §29): the source's band; the lip's own drift for the colour's motion
  apart from the level (residual 0.107 → 0.101–0.112 dB/s, the takes 0.22–0.28); three trials on
  the second register's h2 (the note's resonance, the voicing, the breath), which none moves.

## Round 23: tenor B♭2 pp's air (v54, DSP 38, 2026-12-22)

DSP 37's engine battery had two cells over DSP 36's, each on one seed of four:
- tenor 46 pp AIR at 0.2–1 kHz;
- tenor 50 ff AIR at 2–4 kHz.

Both are air, not a mode: the note stands 46–53 dB over the band under it. Both are also the
noise's shape:
- 46 pp is breathy under 1 kHz and 7 dB dry at 1–2 kHz;
- 50 ff is breathy at 2–4 kHz and has one loud take.

So the fit takes the least change, on the calibration data, that brings the failing band into the
takes' range: 46 pp's air −2.0 dB (`NoteTerms::air_db` −0.66 → −2.66), its 0.2–1 kHz median from
−41.2 to −42.2 dB, the takes' highest. 50 ff is left, as round 22 left 50's fundamental on one take.
The table's tenor 46 levels were measured again: pp +0.95 dB to keep its loudness.

| | DSP 37 | DSP 38 |
|---|---|---|
| The engine's battery (33 cells × 4 seeds) | 20 | **19** (46 pp's AIR gone) |
| G8 (60 × 16 seeds) | 60 of 60 | **60 of 60** |
| The reference's battery | 16 | **16** |
| Held-out and fresh | — | v53's (only 46 pp changed) |
| CPU ratio (10 runs) | 1.18 | **1.19** (1.07–1.21) |

- **`DSP_VERSION` 38.** Neither golden moved; they play tenor 50 and the alto.
- **Tests:**
  - `cantus-dsp` Halitus 33/33;
  - `cantus-engine` (release): `halitus_image`, `inst_contract` 59, `inst_halitus` 7, `null_tests` 26,
    `rt_memory` halitus;
  - clippy `-D warnings` on dsp and engine is clean.
- **Clips:** `escucha-rust\dsp40\` (tenor B♭2 pp, with `NOTAS.txt`). The take's 1–4 kHz "sss",
  13 dB over Halitus's, is what B♭2 pp still lacks.

## Round 22: the tenor's curves per register in the engine (v53, DSP 37, 2026-12-22)

The reference first (winds/w0, `docs/winds/analysis.md` §26, MODELLING M77).

**What changed.** Round 21's held port is now in, with v53's data:
- the tenor's calibration per register shapes only the partials;
- the air between them, and the onset, follow the partials' measured level;
- tenor B♭4 mf's air is refitted on its takes;
- **the low register's loud curve is held to the fundamental's share of the harmonics.** That is
  round 13's guard's own measure, applied to the takes at each one's own pitch. Tenor 46 f/ff read
  −19.6 dB at v52, under every loud take (−16.1 to −6.1). +3.5 dB at 112 Hz brings it to −16.5,
  the takes' quiet edge. 50 has one loud take, so it is left as fitted.
- No honest extra loud pairs exist in the low register: its other notes are all held out or fresh.

**The score.**

| | DSP 36 (v47) | DSP 37 (v53) |
|---|---|---|
| The engine's battery (33 cells × 4 seeds, both builds) | 20 | **20** |
| G8 (60 notes × 16 seeds) | 60 of 60 | **60 of 60** |
| The reference's battery (33 cells × 2 seeds) | 17 | **16** |
| Tenor held-out, reference, absolute (median / mean, dB) | 6.41 / 6.19 | **5.74 / 5.55** |
| Tenor fresh notes | 7.22 / 7.58 | **6.03 / 6.69** (20 of 23 better) |
| Round 13's B♭2 guard (f–ff fundamental re its harmonics ≥ −18) | passes | **passes** |
| CPU ratio to the cello (10 runs) | 1.18 | **1.18** (1.12–1.22) |

The engine's battery changes cell by cell:
- new: tenor 46 pp AIR at 0.2–1 kHz, tenor 50 ff AIR at 2–4 kHz;
- gone: tenor 70 mf's two BLUNTs, one tenor 60 pp ATTACK.

The alto is unchanged to the bit.

**The golden, tests and cost.**
- **`DSP_VERSION` 37.** The tenor's golden was re-pinned against DSP 36's dumps, rendered from round
  16's commit in its own target folder (it reproduces 36's hashes): −14.96 → −14.78 dBFS,
  max |Δ| 0.106, the difference −19.0 dB re the old; `0x28e9_1af9_ebd0_4559`. The alto's did not move.
- **The engine null proof.** At v47's data the new code renders both goldens of DSP 36 to the bit.
- **Tests:**
  - `cantus-dsp` Halitus 33/33, with the new `v52s_tenor_partials_take_their_register_curve_and_its_air_their_level`;
  - `cantus-engine` (release): `halitus_image`, `inst_contract` 59, `inst_halitus` 7, `null_tests` 26,
    `rt_memory` halitus;
  - clippy `-D warnings` on dsp and engine, all targets, is clean, and rustfmt touched only the
    changed files;
  - `emit_halitus.py` wrote the data.

**For the ear.** `escucha-rust\dsp39\` (with `NOTAS.txt` in Spanish) puts DSP 36 beside DSP 37 and a take:
- tenor B♭2 f and ff;
- the fresh notes that improved most: B3, A3, G♯3 mf, where the fundamental comes up 4–5 dB and
  the brightness comes down toward the takes, and B4 mf.

## Rounds 18–21: the tenor's curves per register (built, held; DSP 36, 2026-12-22)

The reference's §22–25 (winds/w0). The engine is unchanged.

**Round 21's v52 passes rule I in the reference:**
- the tenor's calibration curve per register shapes only the lobes at its partials;
- the air between the partials follows their measured level, the onset takes the same gain, and
  tenor 70 mf's air is refitted on its takes;
- the battery is 16 (v47 17);
- tenor held-out notes 6.41 / 6.19 → 5.74 / 5.56 dB, fresh notes 7.22 / 7.58 → 6.03 / 6.69.

**Its port is built** (`winds-archive\rust-work\r21\port-v52.patch`: `EqRegister` and `partial_comb` in
each note's kernels, `NoteTerms::air_db`/`onset_db`, `ONSET_TAU`, the onset gain in the voice):
- at v47's data it is null, both goldens DSP 36's to the bit;
- at v52's the alto's golden is unchanged and the tenor's line differs by −19.0 dB re the old.

**It is held.** Round 13's guard fails: tenor B♭2 between f and ff reads its fundamental −18.5 dB re
the harmonics, under −18 (the takes −10.5 to −17). The low register's loud curve takes it 3 dB down.
r51/sax stays at round 16's code.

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

`C:\projects\winds-archive\escucha-rust\dsp31\` (round 9, on C: while F: is full),
`F:\projects\winds-analysis\escucha-rust\dsp30\` (round 8) and `dsp29\` (round 7) hold the
same seven clips from their `DSP_VERSION` and table, made the same way.
`F:\projects\winds-analysis\escucha-rust\dsp28\`: the seven clips from `DSP_VERSION` 28 (round
6) and its table, seed 0, at their takes' held lengths, 24-bit, 48 kHz, −23.0 LUFS: 01 alto A♭4
ff, 02 alto C♯4 mf (and again with «Aire» at +9 dB), 03 alto C♯4 pp, 04 alto A♭3 ff, 05 tenor D3
f, 07 alto A♭4 ff with vibrato. DSP 27's seven stay in `escucha-rust\` and DSP 26's six in
`escucha-rust\dsp26\`.

## What is left, in order

What would still be changed, with the numbers that ask for it (the owner's bar: a 10 is the
listener and the ratio unable to tell it from the takes):

1. The owner's ear. `escucha-rust\dsp37\` (with `NOTAS.txt`) puts DSP 35 and 36 beside a take
   for 01–12: every note changed with each note's own reed, most of all alto A♭4 ff's h6 (01, 07)
   and tenor E♭5 (10), now on its own mode. Earlier sets: `dsp35\` (rounds 12–13), `dsp36\`
   (round 14's trial, the reference only).
2. **Tenor B♭2's start into its fundamental**: 82–166 ms at ff, 82–118 at mf (4 seeds), against
   the takes' 34/46 at ff and 56–100 at mf. The deterministic part (~100 ms) is the fundamental
   growing last while modes 3–4 lead; the modal fit's Q at the lowest modes is capped by its 1 Hz
   grid and its upper modes ring longer than a measured tenor's. Next: the upper modes' loss at
   the bottom notes from a published, licensed measurement. The reed's opening at rest speeds
   every start alike (round 13), so it is not the answer alone.
3. **The bottom octave's upper partials**: B♭2's h3–h5 differ between the sets of takes, and the
   model sits among them (round 16); what every set has and the model lacks is h6 (5–10 dB) and
   h9–h10 (8–15 dB), which needs a measured tenor geometry. Before round 16: B♭2 f/ff's strongest
   partial is still h3 where SaxTimbre's is h5. Round 15 took the reed's own flow at the size the takes allow (0.085, with each
   note's reed): h7–h8 came up 4–5 dB, h5–h6 did not (h5 −13 against −2/−3), and h9–h11 sit 11–15 dB
   under. No bore change or flow size answers h5–h6 without costing the top notes (rounds 14–15).
   Tenor 52's takes disagree by 15 dB, and the model sits with Brett's.
4. **The palm keys** (tenor 71–72 p/pp and 71 mf borrow f's breath): the published vocal tract
   (Chen, Smith & Wolfe 2011) is weak and untuned there and does not fix them (round 13). What is
   left is the bore: the lower mode sits at 0.58–0.60 of the note where a measured tenor's sits at
   0.51–0.54. UNSW measures without the reed; the model's bore without its reed's share reads
   0.57–0.59 (round 14). The register vent's geometry is what is left.
5. **Alto F♯5's air**: on its own mode at every dynamic it holds, but the lower mode then sounds
   under the note as air (round 13); on the scaled bore (1.66) mf's 1–2 kHz air is 15–20 dB over
   its takes.
6. The brightness's own motion apart from the level: residual 0.099 dB/s against the takes'
   0.22–0.28. Next: the player's voicing.
7. The parity of the upper notes, and cells (battery 26 failures on 132 renders, as round 12's):
   - alto F♯5 mf AIR on every seed (item 5);
   - tenor C4 pp ATTACK and DRY on every seed (one take, a swell);
   - alto C♯5 mf and tenor B♭4 mf BLUNT on 2 seeds;
   - AIR on a single seed: alto A♭3 ff, F♯5 pp, tenor D3 ff, B♭4 mf and pp;
   - tenor B♭2 pp ATTACK on one seed;
   - clip 02's attack peak 3.75 dB against its one take's 1.64; clip 05's 4.99 against 1.15;
   - clip 04 GRAIN on 2 of 8;
   - clip 07 DRY and ATTACK (its take is a fast one among Iowa's vibrato notes).
8. The bore's Q stays unsized (rounds 9–10).
9. The Linux check, at integration.
10. Not this pass: legato, growl, subtone, the altissimo; the design round's face and scene.

## Verified only by measurement

Nothing here has been judged by ear. The owner has not heard a Rust render of v27 or of rounds
6, 7, 8, 9 and 10. The
octave, the pitch, the attack and the distance to the Python are the estimators' readings.
The CPU figures were taken on this machine only (no other CPU was tried; round 8's beside another
session's test run, so its ratio is the reading). The
first pass's CPU cuts were judged by the size of the change (−133.8 dB re peak at worst), not
by ear. The breath accent was judged by the readings alone.
