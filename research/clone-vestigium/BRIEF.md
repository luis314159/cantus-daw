# Vestigium — the builder's brief, deliveries 1 and 2

Read `DESIGN.md` beside this file first; this brief is the **contract** for D0, D1 and D2 only.
Everything after D2 (the kit, the part, the families' editing surface, the full mix, the ALL
commit) is designed in `DESIGN.md` §9 and is **not** contracted here, except where the contract
commit must reserve a key for it.

`NN` anywhere below is a placeholder the integrator fills: **ADR `01NN`** (the unit) and
**ADR `01NN+1`** (the exactness layer); **`SCHEMA_VERSION` = `SN`** (90 on `r43/tympanum`
today, so 91 unless the integrator renumbers a collision). Nothing in the code may hard-code a
number the integrator has not given.

---

## 0. Standing rules, before any line

1. **Run experiment E1 first** (`DESIGN.md` §10). It needs no Rust, costs under a day, and it
   decides whether this design is built at all. Do not open an editor until it has run and the
   owner has answered.
2. **No audio reaches the owner before `tools/tympanum-phys/cells.py` and `pair.py` have judged
   it** (ADR 0168's rule).
3. **Tests before DSP**, in the order of §4 below. A null test that cannot fail is not a test.
4. **Write files in pieces under ~300 lines per tool call**; commit WIP often.
5. **Stage by explicit path.** Never `git add -A`, never a whole folder.
6. Before pushing: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
   and the Linux check in WSL (`tools/wsl/check.sh <branch> clippy|test`). Check `df -h /f /c`
   before a workspace build and build with `CARGO_PROFILE_DEV_DEBUG=0
   CARGO_PROFILE_TEST_DEBUG=0`.

---

## 1. What must not be touched

| path | rule |
|---|---|
| `crates/cantus-dsp/src/pulsus*.rs` | **do not edit.** One exception, and it is a *request*, not a change you make: `pulsus_struck_uneven::eigen` is `pub(crate)` at `:136` and we want it `pub`. The Tympanum builder owns the file; the orchestrator asks him in the contract commit. **If the answer is no, `vestigium_modal.rs` carries its own 60-line copy of the same 60-sweep cyclic Jacobi and nothing is blocked** — and the file header says the duplication was *chosen*, with the date and the reason, so no reviewer thinks it was overlooked. |
| `tools/tympanum-phys/` | **read and call, never edit.** `cells.py` and `pair.py` are the house judge and the gate; our own `tools/vestigium/judge.py` *drives* them and our Rust judge is tested *against* them. |
| `crates/cantus-dsp/src/chorda.rs`, `chorda_modekit.rs` | **do not edit** except, again as a request: lifting `mod modekit` out of `#[cfg(test)]` (it is at `chorda.rs:143–145`) makes its complex Jacobi, complex solve and Durand-Kerner rooting usable. No render changes and no golden hash moves, but it is the Chorda owner's to grant. Fallback: our own copies in `vestigium_modal.rs`. |
| `crates/cantus-dsp/src/{stretch_hpss,onset_drums}.rs` | do not edit, do not promote. We bring our own bank, detector and judge. |
| shared UI views and the kit's widgets (`crates/cantus-ui/src/kit/**` beyond our own skin sheet, `views/inst/**` beyond our own files) | **registration only** — the module line, the slug map, the five `frame.rs` dispatch arms, the per-project cleanup line, one `skin/instruments.rs` table arm, one `picker_catalog.rs` row, two `i18n.rs` `include_str!` lines, one `samples_drop.rs` `Target` variant, the `inst_choices.rs` words, the slug in `shoot_inst_faces.rs`'s `UNITS`, the two picture files in `fx_lint.rs`'s list. **Nothing else, and no new shared widget.** |
| every other instrument's files | untouched. |
| `DSP_VERSION` | **must not move.** We call other modules' *public* functions and add our own; Fides proved that route. The check at every commit: `git diff --stat` shows no `pulsus`, `tympanum`, `stretch_hpss` or `onset_drums` file changed, and every existing golden hash green. |

---

## 2. D0 — the contract commit (the orchestrator's, 1 day)

One commit, before any builder branches. Nothing sounds; everything exists.

- **ADR numbers reserved**: `docs/adr/01NN-vestigium-the-drum-clone.md`,
  `docs/adr/01NN+1-the-exactness-layer.md` — stubs with Context / Decision / Consequences /
  *What the tests hold*.
- **`SCHEMA_VERSION` = `SN`** in `crates/cantus-project/src/format.rs`, plus
  `migrate_90_to_SN` that **writes nothing**, with a doc comment saying so and saying that an
  older build must *refuse* the file rather than drop the field; plus
  `crates/cantus-project/fixtures/vSN.cantus` from
  `cargo run -p cantus-project --example write_fixture`. Every older fixture must keep loading.
- **`InstrumentKind::Clone`** with `READY = false`, **not** in `InstrumentKind::ALL`, and its
  `dispatch!` arm plus arms in `stored_versions`, `automatable`, `has_outputs`, `sounds`,
  `is_text_key`, `is_asset_key`.
- **The whole key model reserved on day one**, even though D1 ships one piece: the `p{n}.` and
  `o{n}.` families, the per-piece named outputs, the `clone`/`src.*` texts and the ten read-only
  measured numbers (`DESIGN.md` §1, §5.1). Keys are forever; retro-fitting pads into a shipped
  one-pad instrument would be a second bump.
- **Silent stubs** with every registration point wired: `cantus_dsp::vestigium`,
  `cantus_engine::inst::vestigium`, `views/inst/vestigium.rs` with the five `frame.rs` arms
  (`FACTORY_PRESETS`, `body`, `play`, `preview`, `demo_setup`) and the slug map, a first skin
  sheet and its `instruments.rs` arm, the agents' `INSTRUMENTS` row and `native_id` arm, the
  bench name arm, the `samples_drop::Target::Clone { track, pad }` variant.
- **Empty locale area files** `crates/cantus-ui/locales/areas/vestigium.{en,es}.txt` with their
  two `include_str!` lines in `i18n.rs` (~:181 English, ~:338 Spanish). Empty, with only the
  area header comment — the builders fill them. The areas and their key prefixes are fixed here
  (`DESIGN.md` §6): `src`, `ticks`, `piece`, `menu`, `rung`, layers, `modes`, `hon`, `job`,
  `say`, `preset`.
- **`docs/round4N/BUILDING.md`** naming **one owner per hot file**:
  `cantus-core/src/inst/mod.rs`, `cantus-engine/src/inst/mod.rs`,
  `cantus-ui/src/views/inst/frame.rs`, `cantus-ui/src/kit/skin/instruments.rs`,
  `cantus-ui/src/i18n.rs`, `cantus-project/src/format.rs`,
  `cantus-core/tests/undo_invariants.rs` (appends at the end of the file only),
  `cantus-ai/src/tools_args.rs`, `web/src/units_data.rs`.

**Done** when: the workspace builds, `clippy --workspace --all-targets -- -D warnings` is clean,
`cargo fmt --all -- --check` passes, every fixture loads, the new fixture is at
`SCHEMA_VERSION`, and nothing has joined `ALL`.

---

## 3. The types and signatures

These are the contract. Names and shapes do not change without the orchestrator.

### 3.1 `crates/cantus-dsp/src/vestigium.rs` — the public surface

```rust
/// How much of the source a rung holds, and over what span.  All measured, all printed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
    /// `E_wide`'s length in samples: `min(40 ms, 0.75 * gap_to_next_onset)`.
    pub wide: u32,
    /// `E_low`'s length in samples: `min(1000 ms, gap - 10 ms, tail_floor)`; 0 = off.
    pub low: u32,
    /// `E_low`'s band edge, Hz (200 kick, 400 snare/tom); 0 when `low == 0`.
    pub f_lo: f32,
    /// `E_low`'s stored rate, Hz (2.6 * f_lo).
    pub low_rate: f32,
}

/// What a partial is, and what we decided it belongs to.
#[derive(Clone, Copy, Debug)]
pub struct Partial {
    pub hz: f32,
    pub tau: f32,
    pub amp: f32,
    pub phase: f32,
    /// Chirp rate, Hz/s, over the first ~100 ms; 0 when none was fitted.
    pub glide: f32,
    pub family: Family,
    /// This mode's decay in dB against the damping law's prediction.
    pub tau_residual_db: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// A head's mode, `(m, n)`.
    Head { m: u8, n: u8 },
    /// One of a split twin pair of the same `(m, n)`.
    Twin { m: u8, n: u8 },
    Axial,
    Cross,
    Wire,
    /// The room, or another piece.  Rendered in the Room layer, never as the drum.
    Foreign,
    Unknown,
}

/// One strength of one drum: a whole decomposition of its own.
#[derive(Clone, Debug)]
pub struct Rung {
    /// The stroke's own peak, dBFS — the ladder's axis.
    pub peak_db: f32,
    pub partials: Vec<Partial>,
    /// `(sigma0 /s, beta)` of `sigma(f) = sigma0 (f/1kHz)^beta`.
    pub damping: (f32, f32),
    /// `B` bands x `ENV_PTS` points, dB, on `ENV_GRID`.
    pub bands: Vec<[f32; ENV_PTS]>,
    /// Per band: `(gain, driver exponent p, click amp, click tau)` — `E(t)`'s driver.
    pub driver: Vec<(f32, f32, f32, f32)>,
    pub extent: Extent,
    /// `E_wide`, full rate, mono.
    pub wide: Vec<f32>,
    /// `E_low`, decimated to `extent.low_rate`.
    pub low: Vec<f32>,
    pub measured: Measured,
}

pub const ENV_PTS: usize = 16;         // 24 for a plate
pub const MAX_PARTIALS: usize = 16;
pub const MAX_BANDS: usize = 30;
pub const CTRL: usize = 16;            // the control grid, counted from the stream's start

/// Everything the unit publishes about a clone.  Written by the fit, never by hand.
#[derive(Clone, Copy, Debug, Default)]
pub struct Measured {
    pub fit_db: f32,
    pub alone_pct: f32,
    pub clean_db: f32,
    pub explained_pct: f32,
    pub snr50_db: f32,
    pub crest3_db: f32,
    pub crest20_db: f32,
    pub rise_pct: f32,
    pub corr5: f32,
    pub bytes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class { Kick, Snare, Tom, Hat, Ride, Crash, Other }

#[derive(Clone, Debug)]
pub struct Piece {
    pub class: Class,
    pub key: u8,
    /// Sorted by `peak_db`, ascending.  D1 ships one; D2 many.
    pub rungs: Vec<Rung>,
    /// Per judge cell: `(a_c, s_c)` of `L_c(p) = a_c + s_c p`, after shrinkage.
    pub law: Vec<(f32, f32)>,
    pub law_kind: LawKind,
    /// The strength range actually heard, dB relative to the loudest rung.
    pub honest: (f32, f32),
    /// Per third octave, the measured take-to-take spread in dB — the variation's bound.
    pub spread: Vec<f32>,
    pub measured: Measured,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawKind { ShrunkPerCell, GlobalSlope, ClassPrior }

#[derive(Clone, Debug)]
pub struct Clone {
    pub rate: f32,
    pub pieces: Vec<Piece>,
    pub source: Source,
}

#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub bytes: u64,
    pub sha256: [u8; 32],
    pub frames: u64,
}

/// What the caller asks the fit for.  Every field has a stated default in `DESIGN.md` §1.
#[derive(Clone, Copy, Debug)]
pub struct FitOpts {
    pub class: Class,
    /// 0 = decide from the class (400 Hz kick, 1200 Hz snare/tom, off for plates).
    pub tonal_hz: f32,
    /// 0..=1; 1 keeps the full extent, 0 keeps nothing of the source.
    pub exactness: f32,
    /// The next onset, in samples after this one; `u32::MAX` when the hit stands alone.
    pub gap: u32,
    pub max_order: usize,          // <= 32
    pub env_pts: usize,            // ENV_PTS, or 24 for a plate
}

/// Fit one hit.  Pure, deterministic, allocation is permitted here (off the audio thread).
/// `x` starts 0.5 ms before the onset.  `cancel` is checked between stages.
pub fn fit_rung(
    x: &[f32],
    rate: f32,
    opts: &FitOpts,
    cancel: &dyn Fn() -> bool,
    stage: &mut dyn FnMut(Stage, f32),
) -> Result<Rung, FitError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { Read, Onset, Isolate, Group, Modal, Families, Bands, Exact, Ladder, Measure }

/// Every failure has a name, because every failure gets a sentence on the face.
#[derive(Clone, Debug, PartialEq)]
pub enum FitError {
    NoOnset,
    TooShort { frames: u32 },
    /// The fit ran away: a layer held more energy than the hit.  Carries the ratio.
    RanAway { ratio: f32 },
    /// Fewer than this share of partials got a family.
    Unexplained { pct: f32 },
    /// The hit is not alone enough to clone.  Carries the cleanliness, dB.
    Crowded { clean_db: f32 },
    /// A ghost: a strength reading only.
    TooQuiet { under_db: f32 },
    Cancelled,
}
```

### 3.2 `vestigium_exact.rs` — the exactness layer

```rust
/// The extent rule (`DESIGN.md` §4.5).  `clean_db` is the cleanliness census's
/// 30..400 Hz figure for this hit; `tail_floor` is where the source comes within 10 dB
/// of its own noise floor, in samples.
pub fn extent(rate: f32, gap: u32, clean_db: f32, tail_floor: u32, class: Class, exactness: f32)
    -> Extent;

/// `E_wide` and `E_low` from the residual.  `r = x - x_T`.
pub fn split(r: &[f32], rate: f32, e: Extent) -> (Vec<f32>, Vec<f32>);

/// The power-complementary window: 1 over `0..wide/2`, then a cosine to 0 over `wide/2`.
pub fn window(n: u32, wide: u32) -> f32;

/// The tilt operator.  `T[e] = e_d + SUM_b (r_b - 1) (h_b * e)`, linear-phase FIRs,
/// `e_d` delayed by the FIR's centre.  **Must be bit-identical to `e_d` when every
/// ratio is 1, and must not run at all in that case.**
pub struct Tilt { /* preallocated FIR states, one per band */ }
impl Tilt {
    pub fn new(bands: usize, rate: f32) -> Self;
    pub fn latency(&self) -> u32;          // 0 while every ratio is 1
    pub fn is_wire(&self) -> bool;
    pub fn apply(&mut self, e: &mut [f32], ratios: &[f32]);
}
```

### 3.3 `vestigium_voice.rs` — the real-time voice

```rust
/// One voice.  Nothing allocates after `new`.  Control changes land on the fixed
/// `CTRL`-sample grid counted from the stream's start, never per `process` call.
pub struct Voice { /* rotators, bank, cursors, Room, the counter PRNG */ }

impl Voice {
    pub fn new(max_partials: usize, max_bands: usize, rate: f32) -> Self;
    pub fn strike(&mut self, piece: &Piece, velocity: u8, stroke: u64, settings: &Settings);
    /// Adds into `out`; returns whether it wrote.
    pub fn process(&mut self, out: &mut [f32], frame: u64, settings: &Settings) -> bool;
    pub fn at_rest(&self) -> bool;
    pub fn reset(&mut self);
    pub fn approx_bytes(rate: f32, voices: usize) -> usize;
}

/// The editable state, read from the spec by `settings_from`, so the editor draws with
/// the same function the voice renders with (Arcus's shape).
#[derive(Clone, Copy, Debug)]
pub struct Settings { /* one field per automatable key of `DESIGN.md` §1 */ }
```

### 3.4 `vestigium_store.rs` — the `VES1` container

```rust
pub const MAGIC: [u8; 4] = *b"VES1";
pub const VERSION: u16 = 1;

pub fn encode(c: &Clone) -> Vec<u8>;
pub fn decode(bytes: &[u8]) -> Result<Clone, StoreError>;

#[derive(Clone, Debug, PartialEq)]
pub enum StoreError {
    NotOurs,
    Truncated { want: usize, got: usize },
    FutureVersion(u16),
    BadHash,
    WrongRate { want: f32, got: f32 },
}
```

**The field table is published in the ADR and the reference reader of test 19 is written from
the table, never from this encoder** (round 36's HUI tables are the recorded failure).

### 3.5 `crates/cantus-core/src/vestigium_ops.rs` — the batches

```rust
/// Pure.  Each returns one `Command::Batch` whose inverse is exact by construction.
pub fn clone_landed(track: TrackId, c: &CloneSummary) -> Command;
pub fn tick_moved(track: TrackId, i: usize, frame: u64) -> Command;
pub fn ladder_refit(track: TrackId, piece: usize, s: &PieceSummary) -> Command;

/// What the UI hands `cantus-core`: numbers and texts only, never DSP types.
pub struct CloneSummary { /* the model path, the source, per piece the keys of §5.1 */ }
```

`cantus-core` must not depend on `cantus-dsp` types here; the UI converts.

### 3.6 `crates/cantus-engine/src/inst/vestigium.rs`

The `InstrumentUnit`, Arcus's shape: `values(spec) -> [f32; COUNT]`, `settings(spec)`,
`settings_from(&values)`, plus `configure`, `note_on`, `note_off`, `all_notes_off`, `reset`,
`process`, `process_par`, `active_voices`, `fork`, `at_rest`, `skip`, `snap`, `set_tuning`,
`latency`, `telemetry` (own numbers from slot 8). The model arrives as an `Arc<Clone>` through
the asset channel; **a missing file is silence with the reason reported, never an error on the
audio thread.** `UnitKind::Clone { pieces, voices }` is built off the audio thread.

---

## 4. The tests to write first, with their thresholds

In this order. D1's are 1–9 and 12, 16–24, 27; D2 adds 10, 11 and its own.
Numbering follows `DESIGN.md` §7, which holds the full wording.

| order | test | file | threshold |
|---|---|---|---|
| 1 | a new instance is silent and `at_rest` | `cantus-dsp/tests/vestigium_null.rs` | bit silence |
| 2 | every control at its default touches no sample | same | bit-identical over 10 clones; moved and moved back returns the same bits |
| 3 | **the gate**: the untouched clone against its source | `vestigium_outside.rs` | over `0..R/2` **bit-identical**; judge **<= 1.39** kick / **1.10** snare / **1.35** tom1 / **3.08** plates; **SNR₅₀ >= 20 dB membranes, >= 12 dB plates**; attack peak and crest of the first 3 and 20 ms **= 0.0 dB**; first-5-ms correlation **>= 0.9999** |
| 4 | block-size independence, **tolerance 0** | `vestigium_bits.rs` | blocks 1, 7, 37, 64, 256, 333, 512, 4096 and ragged splits |
| 5 | offline equals real time | same | the bit |
| 6 | parallel equals serial, and backwards | same | the bit |
| 7 | rest, and as good as new (the three parts) | `cantus-engine/tests/inst_vestigium.rs` | a ringing band, a glide in flight, a held controller: none at rest |
| 8 | **`T[e]` is a wire at its fixed point** | `vestigium_null.rs` | bit-identical to `e_d`; `latency()` **0** at defaults, 127 samples once the bank runs; ±1 st round trip within −60 dB |
| 9 | `vary = 0` repeats to the bit; `vary > 0` stays inside the source's spread | `vestigium_vary.rs` | 64 hits inside **1.0–2.9 dB** per third octave, never 0 |
| 12 | **the extent rule** | `vestigium_outside.rs` | on a built groove with known times, `R` and `extent` never reach past the next onset and **no stored `E_low` sample holds energy from a later hit (0.0 %)**; the judge against the **isolated** stroke reported |
| 16 | the maths against published numbers | `vestigium_modal_tests.rs` | ESPRIT on synthetic damped sinusoids: f **0.05 Hz**, tau **1 %**, a **1 %**, phi **0.05 rad** at 20 dB SNR; `J_m` zeros against Fletcher & Rossing / Abramowitz & Stegun (**1.84118, 3.05424, 4.20119, 5.31755**) |
| 17 | **outside source**: 10 DRSKit 2.1 strokes (CC BY 4.0) | `vestigium_outside.rs` | test 3 on each; the WAV reader against DRSKit's own **24-bit bytes**. Fixtures are **paths into the installed pack plus their SHA-256**, never committed audio |
| 18 | **outside source**: 14 instants of `ritmo-figura-grabado.wav` | same | Fit **<= 2.0 dB mean, <= 3.0 dB worst**; correlation 1.000 on every one; plus test 12 |
| 19 | **outside source**: the container | `vestigium_store_tests.rs` | byte round trip; read by a **separately written reference reader driven from the published field table**; truncated / hash-broken / future-version / wrong-rate each refused with **its own** error |
| 20 | our judge equals `pair.py` | `vestigium_judge_tests.rs` | within **0.05 dB** on the same files; **plus a harness guard that the judge scores a time-reversed attack at 0.00 dB** |
| 21 | the three attack measures computed and asserted | everywhere | as test 3 |
| 22 | three rates, and the decimation | `vestigium_outside.rs` | the same hit at 44.1/48/96 kHz within **0.3 dB**; the Rust Kaiser decimation agrees with the prototype's before the fixture is blessed |
| 23 | the checkpoint image | `cantus-engine/tests/vestigium_image.rs` | `fork()`'s real bytes within **10 %** of `approx_bytes` at three rates, **the figure stated in the contract, not 2 KB** |
| 24 | `rt_memory` | `cantus-engine/tests/rt_memory.rs` (append) | no allocation across configure-again / play-from-stop / stop / play; a model swapped while playing allocates nothing |
| 26 | the Commands' exact inverses | `cantus-core/tests/undo_invariants.rs` (**append at the end only**) | one seeded test a gesture; `AutoTarget::command` the exact inverse of `value_of_command` for every new key |
| 27 | the job | `cantus-ui/tests/vestigium_clone_e2e.rs` | progress monotone; cancel **between blocks**; a panic becomes a failure; **Stop leaves the project exactly as it was**; another project mid-job drops it; a missing or moved source **said**; two processes sharing a data folder leave each other alone |
| 29 | **e2e: the pick** | `cantus-ui/tests/vestigium_pick_e2e.rs` | the `fides_pick_e2e.rs` template; **written in D1 and `#[ignore]`d** until the kind joins `ALL` |
| 30 | **e2e: the clone flow** | `vestigium_clone_e2e.rs` | a real file dropped through the real drop path with `dropped_files` **cleared**; the result **heard**; one Ctrl+Z restoring the project exactly; the model moved away giving silence with the reason and the path, and *Find again…* restoring it |
| 10 | **D2**: the ladder morphs, never sums | `vestigium_ladder_tests.rs` | level **monotone over 17 velocities through `CantusApp::assemble`**; a rung's own velocity renders that rung within **0.1 dB** |
| 11 | **D2**: the law beats rescaling, and only where it should | same | the shrunk law **<= the nearest-hit-rescaled baseline** on kick/snare/tom over DRSKit's ladder (**3.34 / 2.63 / 4.10** against 3.83 / 2.72 / 4.58); at **one** anchor the law is **not** claimed to beat a gain change |
| — | **D2**: the held-out rung | same | predict a stroke the ladder was not given; held to the measured ceiling (a real stroke 3–6 dB away costs **2.9–3.8 dB**) and **never allowed to claim better** |

---

## 5. D1 — one hit, cloned exactly (6 days)

### What the owner does and hears

Drops a recorded kick, then a snare, on the unit. Hears the clone **beside the original** with
one keystroke: A/B, gain-matched, same key. He is asked to try to tell them apart. The card
reads *Fit 0.9 dB · Kept 40 ms full band + 1.0 s under 200 Hz · 6.3 kB · Clean −30 dB · learnt
from 1 stroke · honest −6…+3 dB*.

### What is built

`vestigium.rs` (the types and `fit_rung`), `vestigium_modal.rs` (**the narrowband route only**:
heterodyne, decimate, order 2–4 per peak, a 12x12 covariance -> a 24x24 real symmetric Jacobi,
the two guards, prune with a refit), `vestigium_bands.rs` (the third-octave bank, the per-band
frame lengths, the envelope pack/unpack, the `E(t)` driver stored but not yet edited),
`vestigium_exact.rs` (`E_wide`, `E_low`, the extent rule, the power-complementary windows, the
`Tilt` operator), `vestigium_store.rs` (`VES1`), `vestigium_voice.rs`, `vestigium_judge.rs`, the
core model, the engine unit, a **minimal Pads view with one tile, the honesty card and A/B**,
the drop target, the job with its stages and Stop, the store's folder discipline, the skin
sheet, both locale files filled for what exists.

Not in D1: the wideband modal path (D4, and E3 gates it), the families' *editing* surface (D4 —
but the labels are computed and stored from D1, because the foreign test is what keeps the room
out of the fit), grouping, separation, the ladder, the part, the full mix.

### Done means

1. Tests 1–9, 12, 16–24, 26, 27, 30 green; test 29 written and `#[ignore]`d.
2. **The gate met on 10 named DRSKit strokes and 14 groove instants** (test 3's thresholds, and
   the plate thresholds separately — do not let a hat fail a membrane's SNR gate).
3. E6's runaway census run: every runaway produces a **named `FitError`**, never a clone.
4. `cargo fmt --all`, `clippy -D warnings`, and the WSL Linux check green.
5. The listening page built by `tools/vestigium/listen.py` and judged by `cells.py`/`pair.py`
   **before** the owner hears it; then **the ABX: fewer than 12 of 16**.
6. `docs/round4N/vestigium.md` says plainly what was verified only in emulation, and the
   `fork()` byte figure is stated rather than left at a stub.

---

## 6. D2 — the strength ladder (5 days)

### What the owner does and hears

Drops a whole snare track. The pad answers velocity across exactly the range it heard. The
ladder shows every found stroke by strength — kept ones filled, refused ones hollow with the
reason under each (*too close to its neighbour*, *below the take's floor*, *a ghost: a strength
reading only*, *crowded*). The card reads *learnt from 7 strokes · honest −19…+3 dB*. Outside
that range the meter goes amber and the readout says **extrapolated**.

### What is built

`vestigium_find.rs` (the band-wise flux detector with the consensus rule, **the backwards onset
refinement**, and the cleanliness census — the census is needed by D1's extent rule and is
written in D1 if D1 needs it, otherwise here), `vestigium_ladder.rs` (rung selection, the morph,
the shrunk law with `w = n/(n+6)`, `LawKind` per class, the clamp past 10 dB, the variation draw,
the honest range), `vestigium_priors.rs` (the measured class prior tables), the ladder on the
face with its reasons, the amber meter and the `extrapolated` readout, the `vary` default
switching to 100 % when more than one take was found.

### Done means

1. Tests 10, 11 and the held-out-rung test green, plus 9 against the kit's own spread.
2. **The detector**: on a groove built from DRSKit strokes with known times, recall **100 %**
   including **100 % of ghosts** at `need = 2`, and the refined instant within **median 2 ms,
   worst 6 ms** (E4b). The gate is the timing, not the judge.
3. The law's margin re-derived independently by `tools/vestigium/judge.py` so the published
   figure cannot drift from the renderer; and the **one-anchor** case stated as **+0.02 dB**, not
   as a win.
4. An ABX of the law at 100 % against level-only on a crescendo (snare and tom). **If the owner
   cannot hear it, keep the law** — it costs nothing and it is measurably right — **but move the
   banner** to the exactness and the honesty, and list the law as a measured detail.
5. `fmt`, `clippy -D warnings`, WSL green; D1+D2 merged into integration so the
   **integrated-tree review runs after D2**, not at the end of the round.

---

## 7. The order of work

1. **E1** (the ABX). Nothing else starts until the owner has answered.
2. **D0**, the contract commit, by the orchestrator. The two visibility requests go out with it.
3. Tests 1, 2, 4, 5, 6, 8 **written against stubs and failing** — the nulls before any DSP.
4. `vestigium_judge.rs` and test 20, so the gate exists before the sound does.
5. `vestigium_store.rs`, the published field table in the ADR, and test 19's reference reader.
6. `vestigium_modal.rs` narrowband + test 16. **E8** (determinism, Windows vs WSL) before the
   fixture is blessed.
7. `vestigium_bands.rs`, `vestigium_exact.rs` + tests 3, 12, 17, 18, 22. **E6** and **E7** here.
8. `vestigium_voice.rs` + tests 4–9, then the engine unit + tests 7, 23, 24.
9. `vestigium_ops.rs` + test 26; the job + test 27; the face, both locales, the drop; test 30.
10. The listening page, `cells.py`/`pair.py`, **then the owner**. D1 closes on the ABX.
11. **D2**: the detector and the census + E4b; the ladder and the law + tests 10, 11; the face's
    ladder; the crescendo ABX. Merge into integration.

**If E1 fails** — the owner still tells the clone apart with the strike kept — stop and report
rather than carrying on. The budget then moves to a longer `E_wide` (the cost is linear and
known, 96 B a millisecond) and to R9's seam measure, before any face is drawn.
