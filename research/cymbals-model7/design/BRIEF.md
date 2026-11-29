# Builder's brief: the struck plate, deliveries L1 and L2

Round 43/44, the cymbals of model 7. This brief covers **only the first two deliveries** — the
plate voice proved linear on the ride's bow, then the ride whole. L3 (the hi-hat), L4 (the two
crashes) and L5 (the set) get their own brief after L2's ABX.

The design is `F:\projects\cantus-work\tympanum-r43\cymbals\design\DESIGN.md`. Read §0 first:
it names four things the research got wrong, two of which would otherwise be built.

Worktree: `F:/projects/daw-r43/tympanum` (branch `r43/tympanum`). Never the main tree, never
`master`. Untracked `.cargo/config.toml` with `[build] jobs = 4` and `debug = 0` for dev and
test. `df -h /f /c` before any workspace build.

---

## 0. The one thing that must be agreed before L1 starts

**A struck plate would be silent in its own close microphone.** Verified at source:

- `crates/cantus-dsp/src/tympanum_model_paths.rs:223-238` — for `ch == 2 && g.width > 0.0 &&
  self.measured[p]` the path takes `side = 1.0` and `pth.main = 0.0`.
- `crates/cantus-dsp/src/pulsus_struck_kit.rs:370-373` — the struck bank writes
  `left.copy_from_slice(&p.lane[..n]); right.copy_from_slice(&p.lane[..n])`: **left == right**.
- `crates/cantus-dsp/src/tympanum_model_paths.rs:406-409` — the engine reads
  `src += 0.5*(x+y)`, `src_s += 0.5*(x-y)`, with the code's own comment *"A mono voice's side is
  exactly nothing."*

Every cymbal piece carries `width = 0.7`; the studio kit's Hi-hat mic, Ride mic and Mono Room
all have spread 0. So a struck plate would be absent from all three and from every other piece's
close-mic bleed. **No test in the suite catches it**, and there is **no fallback**: without the
side lane the ride is inaudible in the Ride mic.

So the **first commit of L1** is the kit-file contract (§2 below), agreed with that file's owner,
and the **first test written** is T‑51. A drum is unaffected (`width = 0`, and its two lanes
carry the same number anyway), so the change is additive and the drums' paths must stay
byte-for-byte today's.

---

## 1. The types and signatures

### 1.1 The new module

**One line in `crates/cantus-dsp/src/pulsus_struck.rs`**, beside `:28-36`:

```rust
pub(crate) mod plate;
```

Nothing else in that file. `struck` is `pub(crate) mod struck` (`pulsus.rs:67`), so
`struck::plate` is a **descendant** of `struck` and Rust's privacy rule gives it every private
item `struck` holds: `LET_GO` (`:53`), `DISCS` (`:55`), `LANDS` (`:59`), `interp_loss` (`:202`),
`dot` (`:546`), and the `bessel` / `field` / `uneven` / `wires` submodules. The round's hottest
file keeps its single owner.

### 1.2 `pulsus_struck_plate.rs` — the voice

```rust
/// One cymbal: a linear modal bank with two observation points, struck through the
/// drum's own Hunt–Crossley contact. Its data file makes it a hi-hat plate, a ride or
/// either crash.
pub(crate) struct Plate {
    n: usize,              // live modes (the cull's head)
    all: usize,            // modes built
    zr: Vec<f32>, zi: Vec<f32>,   // the state
    pr: Vec<f32>, pi: Vec<f32>,   // the pole, f64 -> f32 once in new()
    w:  Vec<f32>, v:  Vec<f32>,   // the two observation weights: main, side
    hz: Vec<f32>, sig: Vec<f32>,  // for re-poling (voice, glide, choke)
    g:  Vec<f32>,                 // 1/M_i, the mass normalisation
    band: Vec<u8>,                // which of the 27 third octaves
    shape: Vec<f32>,              // ZONES * LANDS * PDISCS * all, f32
    gdisc: Vec<f64>,              // sum phi^2/m per shape row
    stick: BeaterSpec,            // the drum's own spec, unchanged
    on: bool, y: f64, vy: f64, x: f64, force: f64,
    field: field::Field,
    flux: Vec<f32>,               // c_b per band, 1/s           (L4; 0.0 in L1-L2)
    mix:  Vec<f32>,               // the band's modal share, 0..1 (L2)
    ceiling: (f64, f64),          // f_ref Hz, E_ref J           (L4; exponent fixed 0.5556)
    turb: (f64, f64),             // E_knee J, m                 (L2 for the ride, L4 crashes)
    glide: f64, glide_to: usize,  // beta, and the modes under 400 Hz  (L4; 0.0 before)
    grab: f64,                    // R, N s/m, at the rim; 0.0 = nothing   (L2)
    peak: f64, samples: u64, strokes: u32, rng: u32,
}

/// How many strike radii a piece carries. The ride needs four; a crash one; a hat plate two.
pub(crate) const ZONES: usize = 4;
/// A plate's contact disc is 0.8-1.1 mm against the kick's 3 mm r_c0, so the spatial
/// low-pass cuts far above 16 kHz and 8 radii is far more than a cymbal needs.
pub(crate) const PDISCS: usize = 8;

/// Everything a plate is, generated offline by tools/tympanum-phys/plate.
#[derive(Clone, Debug)]
pub(crate) struct PlateSpec {
    pub name: &'static str,
    pub diameter_m: f64, pub mass_kg: f64, pub rho: f64, pub young_pa: f64, pub nu: f64,
    /// Derived in new() from the two above; stored so the UI can show them.
    pub thickness_m: f64, pub z: f64, pub density_per_hz: f64,
    /// The pinned lines (Hz), and the frequency above which the lattice takes over.
    pub named: &'static [f32], pub generate_from_hz: f32,
    /// The loss curve on log frequency, through interp_loss. Per piece, never shared.
    pub loss: &'static [(f32, f32)],          // (Hz, T60 s)
    pub loss_top: Option<(f32, f32, f32)>,    // (cut Hz, T60 at 12.7k, T60 at 16k)
    pub zones: &'static [Zone],
    pub bands: &'static [BandSpec],           // tau_b, mix_b, direct, tail, per third octave
    pub speed: [f32; 17],                     // the velocity law, m/s
    pub stick_tip: BeaterSpec, pub stick_shank: BeaterSpec,
    pub turb: (f64, f64), pub ceiling: (f64, f64), pub glide: f64,
    pub cull_mask_db: f32,                    // 45.0 to start; set by ABX in L5
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Zone {
    /// Strike radius as a fraction of a, and the azimuth offset.
    pub r: f32, pub theta: f32,
    /// Which stick spec, and the contact's angle factor (1.0 = square on).
    pub shank: bool, pub glancing: f32,
}
```

The nine methods the bank calls, and **only** these nine (`strike`, `in_contact` and `render`
are `#[cfg(test)]` on the drum and need no twin):

```rust
impl Plate {
    pub(crate) fn new(spec: &PlateSpec, sr: f64) -> Self;
    pub(crate) fn voice(&mut self, ratio: f32, ring: f32);
    pub(crate) fn strike_at(&mut self, vel: f32, zone: usize, land: usize);
    pub(crate) fn active(&self) -> bool;
    pub(crate) fn wake(&mut self);
    pub(crate) fn render_among(&mut self, out: &mut [f32], side: &mut [f32],
                               air: &[f32], hears: f32);
    pub(crate) fn render_mix(&mut self, out: &mut [f32], side: &mut [f32]);
    pub(crate) fn reset(&mut self);
    // Clone is derived.
    /// L2 onward: a hand on the rim. R in N s/m; 0.0 touches no sample.
    pub(crate) fn grab(&mut self, r: f64);
}
```

`render_among` and `render_mix` **gain a `side` slice**; the drum's signatures do not change
(the enum's arms pass a scratch slice the drum ignores, or the drum's arms take `_side`).

### 1.3 `pulsus_struck_kit.rs` — four edits, ~90 lines, that file's owner

```rust
/// A struck piece is a drum or a plate. An ENUM, not a trait: the hot loop borrows two
/// pieces at a time (kit.rs:319-345) and Bank is Clone + Debug under forbid(unsafe_code).
#[derive(Clone, Debug)]
pub(crate) enum Voice { Drum(Drum), Plate(plate::Plate) }
```

with nine delegating arms (`new, voice, strike_at, active, wake, render_among, render_mix, reset,
clone`).

```rust
pub(crate) struct Strike {
    pub table: u8, pub bus: u8, pub vel: f32,
    pub ratio: f32, pub decay: f32, pub gain: f32,
    /// NEW. 0.0 shut .. 1.0 open for a hat; a ride's zone for tables 3 and 5.
    pub openness: f32,
    /// NEW. The pedal with no stick.
    pub foot: bool,
}
```

**Two** new fields, not four: the pad already carries a ride's zone *in* `openness`
(`tympanum_cache.rs:88-92`) and `HitCtx` already resolves the pedal override
(`pulsus.rs:764-768`).

```rust
struct Piece {
    // ... as today ...
    /// NEW. The plate's second observation point; 256 f32 = 1 KB a piece.
    lane_s: Vec<f32>,
    /// NEW. false for a drum, and then its path is byte-for-byte today's.
    side: bool,
}
```

and in `render_mix`'s tail (`:370-373`), replacing the two identical copies:

```rust
if p.side {
    for i in 0..n { left[i] = p.lane[i] + p.lane_s[i]; right[i] = p.lane[i] - p.lane_s[i]; }
} else {
    left[..n].copy_from_slice(&p.lane[..n]);
    right[..n].copy_from_slice(&p.lane[..n]);
}
```

That is the measured bank's own convention (`pulsus_measured_tick.rs:1111-1117`), which
`ModelEngine` already decodes at `tympanum_model_paths.rs:406-409`.

And the fourth edit, which is **not optional**:

```rust
const APART: [[f32; 9]; 9] = [ /* widened from [5]; the new rows are the plates' */ ];
const HEARS: [f32; 9]      = [ /* widened from [5] */ ];
```

with **every `.min(4)` removed** (`:325, :328, :341, :344`). Without it a plate silently inherits
Floor 2's distances and `hears[4] = 0.0`, i.e. the plates appear not to answer the other pieces.

### 1.4 `pulsus_struck_field.rs` — two additive generalisations, ~40 lines, shared with the drums

```rust
pub(crate) struct Band {
    // ... as today ...
    /// NEW. A second, uncorrelated white draw for the plate's second lane. One u32 and
    /// one Third a band. With the same seed, the one-draw path is reproduced exactly.
    rng_s: u32, third_s: Third,
    /// NEW (L4). The chain's fourth feed, beside direct, tail and glow. 0.0 is
    /// bit-identical to today.
    flux_in: f32, flux_rate: f32,
}
```

Both default to zero and both carry a bit-exact null (T‑6, T‑11).

### 1.5 `pulsus.rs` — five lines

The two new `Strike` fields filled from the already-resolved context (`ctx.openness`,
`s.measured & MEASURED_FOOT != 0`); the guard that blocks a foot hit before `strike_struck`
(`:771`) dropped; `controller`/`note_off` routed to the struck bank's `pedal(d)` and `grab(R)`;
and a struck twin of `m.ringing` so a ringing open hat can be killed. **L1 needs only the two
fields and `grab`**; the pedal arrives with L3.

---

## 2. Who owns which file

| file | owner | L1/L2 touches it? |
|---|---|---|
| `crates/cantus-dsp/src/pulsus_struck_plate.rs` | **you** | new |
| `crates/cantus-dsp/src/pulsus_struck_plate_ride_data.rs` | **you** | new (generated) |
| `crates/cantus-dsp/src/pulsus_struck_plate_tests.rs` | **you** | new |
| `tools/tympanum-phys/plate/{plate,ident_plate,emit_plate,zone_fit}.py` | **you** | new |
| `docs/adr/0169-tympanum-the-struck-plate.md` | **you** | new |
| `crates/cantus-ui/locales/areas/tympanum_plate.{en,es}.txt` | **you** | new |
| `crates/cantus-dsp/src/pulsus_struck.rs` | the drum's | **one line** (`pub(crate) mod plate;`) |
| `crates/cantus-dsp/src/pulsus_struck_kit.rs` | the kit's | **four edits** (§1.3) — agree before L1 |
| `crates/cantus-dsp/src/pulsus_struck_field.rs` | shared | **two additions** (§1.4) |
| `crates/cantus-dsp/src/pulsus.rs` | — | **two lines in L1** (`Strike`'s fields, `grab`) |
| `crates/cantus-core/src/inst/tympanum_voicing.rs` | — | **L2 only**: the ride's `"edge"` must stop resolving to `zone 0.0` |
| `crates/cantus-ui/tests/tympanum_e2e.rs` | — | **T‑51 added in L1**; `:742-751` stay pinned |
| `crates/cantus-dsp/src/pulsus_struck_kit_tests.rs` | — | table 3 added to the law/chunk/rest tests |
| `docs/round43/tympanum.md` | — | the round's log, at each delivery |

**Do not touch, beyond what is asked above:**

- **`pulsus_struck.rs` past the one `mod` line** — no refactor, no lifting of `Head`'s
  integrator into a shared `Modal` type (struck-reuse's refactor 9). A plate's integrator is a
  **different scheme** (exact resonator against f64 Verlet), so a shared type would be a shared
  *name* over two different kernels. Write `plate::Modal` fresh.
- **`pulsus_struck_wires.rs`, `pulsus_struck_uneven.rs`, `pulsus_struck_bessel.rs`** — read
  them, copy their formulations into `plate`, change nothing in them. (`wires.rs`'s pressed-rest
  formulation is the model for L3's ring; it is not needed in L1/L2.)
- **`tools/tympanum-phys`'s drum pipeline** — `head.py`, `emit_kick.py`, `cells.py`, `onset.py`,
  `grooves.py`, `numbers.json`. The plate's pipeline goes in a **new `plate/` subfolder** and
  reuses `pair.py --plate` **unchanged**. One exception, and it is a read-only one: copy
  `emit_kick.py`'s emitter shape and `cells.py`'s band conventions; do not edit either.
- **the shared UI views** — `tympanum_cards.rs`, the Kit view, the mixer. The physical parameters
  reach the UI in **L5**, not L1/L2. The two dead openness stops and the inert choke group are
  real repairs but they are **L3's and L5's**, not yours.
- **`crates/cantus-project/src/format.rs`** — no schema bump in L1 or L2 (§5).
- **the drums' goldens** — none of them holds Tympanum's modelled kits, and none may move.

---

## 3. Numbers for the integrator

| item | value | note |
|---|---|---|
| ADR | **0169** | `0168-tympanum-model-7-the-struck-drum.md` is the last; renumber on a collision |
| schema | **no bump in L1–L2**; **91** planned for L5 | `SCHEMA_VERSION = 90` (`format.rs:10`), pinned by `schema_90_keeps_tympanum_s_model_3`. A plate replacing tables 1/2/3 under the existing `model` 3 stores nothing. The bump is forced the moment a user key is stored (a cymbal's diameter, thickness or bell; the hat's gap; `openness` becoming automatable) and then carries a migration even if it writes nothing plus `fixtures/v91.cantus`, with every old fixture still loading |
| `DSP_VERSION` | **gains one row**, no hash re-made | no golden holds Tympanum's modelled kits; Pulsus's own goldens are model 1/2/v14 kits whose pads have `measured == 0`. The row states the measured size of the change |
| locale areas | **`tympanum_plate.{en,es}.txt`**, empty in the contract commit, line-for-line parallel | the i18n test requires every English key in Spanish |
| locale repair | `tympanum.{en,es}.txt` **`:269-270`** in **both** files | `model_7` and `model_7_tip` still say "the other pieces play model 6" / "Las demás piezas tocan el modelo 6". Both files are 270 lines; keep them parallel |
| the e2e assertions | **stay pinned in L1 and L2** | `tympanum_e2e.rs:742-746` (the closed hat) and `:747-751` (the crash) flip in L3 and L4 |
| the flatness gate | crash `> 0.03` (`:541`), closed hat `> 0.15` (`:548`) | the **0.1 at `:563` is the L/R correlation**, not flatness. DRSKit's own flatness is 0.12–0.24 — report yours beside it and treat under 0.10 as a fail by this design's standard |
| `table % 16` | **ruled out** | 22 % 16 = 6 = tom 1 for the jazz kit, which breaks two existing assertions. Match the exact table id |

---

## 4. The tests to write FIRST, with thresholds

Write these before any DSP. Full statements in `DESIGN.md` §7; the L1/L2 subset:

### 4.1 L1, before anything sounds

| # | test | threshold |
|---|---|---|
| **T‑51** | **the mono-microphone test** | the ride's own close microphone (a mono channel) receives the plate: assert its lane is **not silent**. **Write this one first** (§0) |
| T‑7 | the plate alone | two plates rendered alone and summed are **bit-identical** to the pair's render (relevant in L3; in L1 the single plate's trivial form) |
| T‑9 | `voice(1.0, 1.0)` | reproduces the stored poles **bit for bit** |
| T‑5 | `grab(0.0)`, and a choke that never arrives | **not one sample touched** |
| T‑1…T‑4, T‑6, T‑10…T‑13 | `c_b = 0`, `E_knee = inf`, the ceiling above 16 kHz, `beta = 0`, `mix_b = 1`, the assembly at 0, the second noise draw with the same seed, `sympathy = 0`, every control at its identified value | each **bit-identical**, tolerance 0 |
| T‑14 | `model` 1 and 2 with the plate in the build | **no golden hash moves** |
| T‑15 | block size | 1, 7, 64, 480, 4 096 and random render the **same bits, tolerance 0** |
| T‑16 | offline = real time; parallel = serial | **bit-identical** |
| T‑17 | rates | 44.1 / 48 / 96 / 192 kHz, **same mode set**, rendered frequency within **0.1 cent at 16 kHz**. This is the assertion that stops anyone "optimising" to Verlet (+88.5 cents at OS 2) |
| T‑18 | the rendered T60 | within **2 %** of the specified, per third octave. (f32 poles drift ~6e−8 a step = ~0.33 dB over a 13 s ride = a 0.55 % T60 error. If this fails, the poles go to f64 at ~+25 % cost.) |
| T‑19 | determinism | the same bits on Windows, Linux and macOS; `cantus_dsp::math` only; every draw from a count and a salt |
| T‑20 | real time | `rt_memory` counts **zero** allocation, lock and I/O; the contact is **one division**; **nothing iterates to convergence** |
| T‑21 | **passivity on the NET energy over a 64-sample stretch** | once the contact has left, the total never rises. **Never frame to frame** — the real cymbal wanders **up by 0.25–0.57 dB** between frames, 0.17–0.47 dB of it after 40 ms, from modal beating; a monotonicity test would fail on the recording itself |
| T‑23 | rest | exact silence and stays, inside 600 blocks of 4 800 = 60 s |
| T‑24 | the level law | 17 velocities through the engine's render, monotone on three seeds, each step within **±1.5 dB**, for table 3 added to 4–8 |
| T‑39 | the ride's lows ring | T30 at 63–250 Hz **≥ 6 s** (recorded 6.8–9.5; model 5 gave 0.3–3.0) |
| T‑49 | stroke to stroke | third-octave spectrum of the first 200 ms varies **1.0–1.5 dB** rms above 630 Hz, **nothing below 160 Hz randomised**, frequencies fixed to **±1.5 cents** |
| T‑52, T‑54, T‑56 | the flatness gate, `inst_contract` (already live — its six random specs draw `model` from 1–3, so the plate is under split invariance and 60 s rest **the day it exists**), and `full_kit_cost` at `measured_gen 7` beside gen 5 **in the same run, as a ratio** | — |
| §7.4 | the outside sources | Leissa SP‑160's eight eigenvalues ≤ **0.4 %**; the exact ratio set to 4 digits; the Weyl count; Paiste's own alloy and size pages; cymbal.wiki's masses with their n; the Hertz closed forms `x_max = (5mv²/4k)^0.4`, `t_c = 2.9432 x_max/v`, `FWHM/t_c = 0.549` to 3 digits |

### 4.2 L2

| # | test | threshold |
|---|---|---|
| **T‑42** | **`Ride_rest` as a PREDICTION — the delivery's real gate** | **−9 dB at 200–800 Hz against an equal-peak tip stroke, with 1.3–1.5× the ring.** A glancing contact would lose *all* bands equally; the soft rim would make it *darker*, not brighter. A selective loss in one band with a longer ring is a mode-shape effect, so one mode set with per-zone weights must **predict** it. **If it does not come out, the zone mechanism is wrong and no fitted weight may hide that** |
| T‑41 | the zones share lines | bell, bow and edge share their strong lines to **±1 Hz** with weights differing up to 18 dB, the bell's third-octave T60s matching the bow's, a **cross-piece control at 0** |
| T‑40 | the bell is modal | its 0.15–2.15 s residual against an exponential ≤ **0.05** (measured 0.011 against the edge's 0.58) |
| T‑38 | the swell's shape | the 1.6 kHz band's rise over its own 20 ms value grows from 0.8–2 dB at the softest to 7–13 dB at the hardest, **peaking 90–370 ms after the contact** |
| T‑37 | the ride's threshold | the `(>2 kHz less <1 kHz)` tilt at 300–400 ms flips by **6 dB (close) / 8 dB (OH_R)** between the velocities whose peaks are −20.8 and −18.7 dBFS. **Fit on the close microphone alone** — the Amb channels add +13 to +17 dB of room, but the close mic also swells at 2 kHz (+6.6 dB, peaking at 167 ms), so excluding that band would under-build the swell by ~6 dB |
| T‑43 | the re-strike | eight strokes at 200 ms never lose level against one, on three seeds |
| T‑48 | the choke's ladder | R = 10/20/50/100/200 N·s/m **at the rim** gives T60 **292/146/58/29/15 ms**, ±20 %. (DRSKit has **no choke take**, so this derivation is the only anchor; the outside source is a hand's published 10–100 N·s/m against the 121 a 50 ms T60 needs on a 20″ ride, and the 228–470 an interior point would need, 4–20× too stiff for a hand) |
| T‑25 | conservation, rendered over the ride's 25.8 dB ladder | total **0.90–1.10** dB/dB in every window, groups inside 0.8–1.15 |
| T‑26 | the linear envelope, rendered | **≤ 1 of 16** bands outside the attack's law range, worst **+0.2 to +0.4** at 500 Hz |
| T‑45 | growth after the attack | the swell must be a transfer, not creation: see T‑25 |
| T‑22 | the chain's bookkeeping | `Σ_b (Φ_{b−1} − Φ_b) = −Φ_last` to 1e−12, and the energy injected into the modes equals the energy removed from the reservoir to 1e−12 |

---

## 5. What "done" means

**L1 — the plate voice, linear, on the ride's bow. 5 days.**

*Built:* one plate, one zone (bow-tip), the exact resonator, the generated mode set with the 20
pinned lines under 1.5 kHz, the per-piece loss curve, the stick contact at OS 16, **both
lanes**, the cull by masking, the bank wiring, the e2e path, `tools/tympanum-phys/plate`.

*The owner hears:* a soft ride tip beside DRSKit's `Ride_tip` takes 02–08 (every one below the
measured threshold) at pp and mf, and the same stroke through the **Ride mic**, the two overheads
and the **mono room** — so the two lanes are audible as what they are. Lows that ring 13 s at
250 Hz where model 5's die in 0.3–3 s.

*Done:* every test of §4.1 green; `pair.py --plate` **≤ 2.5 dB** rms a third octave above 630 Hz
over the four early stretches (the recordings' own scatter there is 1.11 dB on the ride tip);
the rendered T60 within 2 % of the law; a blind 16-trial ABX on a soft ride tip with **fewer
than 12 right**.

*And one experiment that calibrates every later gate, run once here:* resynthesise one cymbal's
cells with a **known** per-band error (0.5, 1, 2, 4 dB, random per band, fixed per trial) and
ABX against the recording; report the error at which detection falls to 75 %. The cells are on
disk and the `abx_kit` page exists. **That number, not the recordings' stroke-to-stroke scatter,
is the bar the round should be judged against, and nobody has measured it.**

**L2 — the ride whole. 5 days.**

*Built:* four zones as strike radii on the **same** mode set (bell **≥ 45–50 mm off axis**,
bow-tip 0.45–0.85 a, bow-shank 0.55–0.95 a with `m_eff ≈ 1.7 m_tip`, edge 0.80–1.00 a); the
glancing-contact parameter for `Ride_rest`; the frequency-dependent `Z_eff` at the edge (the
softening lives in a boundary layer 24.9 mm wide at 250 Hz and 3.1 mm at 16 kHz, so **one `Z_eff`
per zone over-darkens the edge**); the choke as a point resistance at the rim; `mix_b` per band;
**one very-low-knee turbulent fraction** for the ride (`E_knee` below the softest recorded
stroke — §3.3 of the design: the ride is **not** linear, 500 Hz leaves the attack's envelope by
+0.19 to +0.37 dB/dB = 5–10 dB over the ladder, 2.5–5× the band's own scatter).

*The owner hears:* a bell ping, a bow, a shank and an **edge**, each from the same plate with
nothing changed but where the stick lands; a hand coming down on the rim mid-ring; eight strokes
at 200 ms against one single stroke; and the swell appearing **at** the threshold rather than by
interpolation.

*Done:* every test of §4.2 green, **T‑42 above all**; the bell **≤ 2.0 dB** above 630 Hz; the
bow, the bell and a jazz ride pattern each ABX **< 12/16** against DRSKit, Big Rusty and
Virtuosity.

Both deliveries leave `F:\projects\cantus-work\listen\tympanum-r43\e1\` and `...\e2\` with
`escuchar.html` (Spanish, named), `ABX-Tympanum-eN.zip` (16 trials), the element page rerun and
the numbers before and after. **Merge into the round's integration branch as soon as the tests
are green**; the integrated-tree review runs after L3.

---

## 6. The twelve numbers to build the ride from

Everything else is in `DESIGN.md` §1, §3 and §6.

1. **Geometry** (gap-sizes' corrected table; plate-physics's masses were 12–30 % low):
   20 in (alt 18), **2 210 g**, h̄ = 1.223 mm, h_harm = 1.150, ρ = 8573 (CuSn20, verified on
   Paiste's own page), Z = **107.5 N·s/m**, f_c = 14.7 kHz, dN/df = **87.5 /kHz**, **1 399 modes
   under 16 kHz**. `E` is the one fitted elastic constant (85–105 GPa, 100 nominal), fitted on
   the lines **below 1.5 kHz only** so the judged bands were never seen by the fit.
2. **The eigenvalue ladder**, exact and diameter-independent:
   `1 : 1.723 : 2.327 : 3.898 : 4.091 : 6.283 : 6.698 : 7.318 : 8.896 : 10.057` for
   (2,0)(0,1)(3,0)(1,1)(4,0)(5,0)(2,1)(0,2)(6,0)(3,1). `(0,s)` and `(1,s)` are **not trusted**
   (a clamped centre lowers them 43–87 %) and are replaced by the identified lows.
3. **The 20 pinned lines under 1.5 kHz**: 96.5, 116.0, 157.0, **251.3**, 362.6, 413.1, 453.5,
   669.8, 690.2, 842.3, 1027.6, 1070.4, 1192.9, 1204.5, 1238.2, 1242.5, 1291.7, 1303.6, 1399.6,
   1454.8 Hz. Named 200 Hz–6 kHz (~157 lines), **generated above**, **statistical above 10 kHz**.
   (251.3 Hz is ride-data's published 251.0, recovered by an unrelated method.)
4. **Never synthesised as plate modes**: 96.4 / 115.5 / 157.1 Hz (stand, floor, room) and 50 Hz
   (mains).
5. **The lattice**: a **jittered lattice, ±40 % of the mean spacing — never a Poisson draw**
   (measured gap sd/mean well under 1, and **zero gaps under 0.5 Hz in 40 of 40 band cells**).
   Every m ≥ 1 mode a **split pair, 1–5 cents apart** (beat depth 3.7–8.5 dB) — already inside
   the Weyl count, so it adds no modes. **Without them the hum is dead** (ride-data).
6. **The loss curve**: `1/T60 = 0.0671 + 2.342e−7 f^1.54` **to 10 kHz only**, then the measured
   **1.34 s at 12.7 kHz and 0.60 s at 16 kHz** fitted separately. The published law
   **over-predicts 16 kHz by 2.2×** (1.30 s against 0.60) and that is the most audible possible
   error in a ride. Per-mode scatter about the band law: **at least ±40 %**.
7. **Measured T30 to hit** (close mic, Schroeder, floor-subtracted, at 198/397/794/1587/2520/
   4000/6350/10079/16000 Hz): **13.66 / 13.10 / 14.37 / 10.48 / 9.35 / 7.45 / 4.92 / 2.65 /
   0.60 s** for `Ride_tip 15`; `Ride_rest` rings **1.3–1.5×** the tip under 2 kHz (19.79 / 18.79
   / 17.60 / 17.73 / 13.24 / 10.06 / 5.69 at 250–4000 Hz). **Never fit from a soft take** — their
   files end 25–45 dB above the floor, and the 125 Hz T30 reads 5.98 s soft against 15.2 s hard
   purely because the soft file is 3.3 s long.
8. **The velocity law**: `v(vel) = v_min (v_max/v_min)^((vel−1)/126)`, span ×20–30, 0.3–8 m/s.
   Fit to **gap-speed's impulse ladder** — ride tip **×19.7**, shank ×18.9, bell ×12.8, monotone
   at r = 0.91–0.99, five microphones agreeing per take to ±5–20 %. **The contact-width inversion
   is forbidden** (conditioning ×10.5–26.7; one 44.1 kHz sample is ×2.8–13.9 in velocity; the
   measured widths are non-monotone with a mean Spearman of **+0.12 where the model demands −1**).
   One absolute anchor stays open.
9. **The contact**: `alpha = 3/2`, `k = (4/3)E*√R`, `E* = 1.19e10`, `k` one fitted number inside
   2.0e8–1.8e9. **The tip/shank difference is the effective MASS, not the grain's stiffness**:
   the measured rise is 136 µs (tip) against 227–249 µs (shank), a factor 1.7, and `t_c ~ m/Z`,
   so `m_shank ≈ 1.7 m_tip` (13.3 g and ~22.6 g). The rule for the length is
   **`t_-6dB ≈ (0.9–1.25) m_eff/Z_eff`**, never the old `4.5 m/Z`. Carry the bank to 16 kHz **for
   the contact**: truncating at `f_max` makes the plate look like an added mass `Z/(2π f_max)`.
10. **The zones**, triangulated by gap-sizes from 336 takes × 13 channels (zone-fit rms 0.193 ms
    over 24 dof, separations ±25 %): bell–rest 265 mm, bell–tip 188, tip–rest 197, bell–shank
    166, tip–shank 161, rest–shank 102. **The bell sits ≥ 45–50 mm OFF AXIS** — the `(n,0)` modes
    vanish at the centre, so the offset decides the bell's drive. **`Ride_rest` is an EDGE
    stroke** (the farthest zone from the bell), which gap-sizes settled where ride-data had it as
    a guess. Today key 59 resolves to `zone 0.0` — the bow — and must be fixed.
11. **The microphones**: the per-mode weight from the mode's **rim** amplitude (a close mic
    cannot hear the surface: the near field falls to −34 dB at 5 cm at 1 kHz and −62 dB at
    8 kHz); the second lane's weight `= cos(n_i·Δ)`, which reproduces the measured coherence
    (0.40–0.57 at 500 Hz falling to **0.17–0.34** above 1 kHz) **by itself**; a dipole high pass
    at `c0/4a = 338 Hz`; a **near-field term on the close lane only** (the measured 6–22 dB excess
    below 160 Hz); **one gain a microphone fitted ABOVE 630 Hz only** (it holds to 0.6–1.5 dB
    above 2 kHz and leaks 2–5 dB below 1 kHz **with a drift of −0.12 to −0.48 dB per dB of
    stroke**, which rules out `cells.py`'s 35–200 Hz anchor). **The bank needs no truncation at
    the bottom and the model must not be given a boom**: the flat plate puts `(2,0)` at 16.6 Hz
    and those modes radiate nothing.
12. **The file conventions**: de-fade by `g(t) = min(1, (T−t)/0.225 T)`, exactly linear, and
    **stop at 0.9325 T**; `t = 0` is the file's first sample on every channel. Mic delays
    (`Ride_tip`): Ride 0, OH_R 1.54 ms, OH_L 2.87, Amb_R 7.62, Amb_L 8.87. **The first ~0.1 ms of
    every contact is unrecorded**, so no contact pulse shape may be fitted from this kit.
    Partial counting uses a **Blackman-Harris** window (−92 dB side lobes), never Hann (−31 dB):
    Hann recovered **278 ± 12** per kHz from a 50/kHz bank where Blackman-Harris returns 50 ± 3,
    **a factor 5.6 from the window alone**.

---

## 7. House rules that bite here

- **Tests first.** Nulls before DSP; a control at its default touches no sample, to the bit;
  block-size independence at tolerance 0; offline = real time; parallel = serial.
- **The audio thread never allocates, locks, blocks or does I/O** (`rt_memory.rs` counts it);
  `cantus-engine` is `forbid(unsafe_code)`; OS and unsafe code live only in `cantus-rt`.
- **DSP calls `cantus_dsp::math::*`, never std's transcendentals** (clippy
  `disallowed-methods` enforces it). The duty's `Q`, every `exp`, `cos`, `sin` and `powf` in the
  generator included.
- **Every mutation is a `Command` with an exact inverse** (ADR 0004); new commands get arms in
  `crates/cantus-core/tests/undo_invariants.rs` and `cmd.*` strings.
- **Strings go in both locales**, one area file per feature, line-for-line parallel.
- **A feature is done only with an end-to-end test** that reaches it the way a user does —
  through `CantusApp::assemble` and the real engine wiring, not only unit tests of its parts.
  Round 36's lesson: an external instrument had dozens of green tests and never sounded.
- **Protocols and formats are tested with bytes from outside sources** — here, the published
  eigenvalues, Paiste's own pages, the analytic Hertz forms. Never only against our own fit.
- **Tests that pass on a runner too**: a timing test compares with a reference timed beside it,
  never a fixed ms (`full_kit_cost` at gen 7 **beside** gen 5, as a ratio); nothing depends on
  `read_dir`'s order; one binary's timing tests take turns.
- **CI is Windows and Linux with `RUSTFLAGS=-D warnings`** and `cargo fmt --all -- --check`.
  Before pushing: `cargo fmt --all`, then `tools/wsl/check.sh <branch> clippy|test`.
- **Commit only when the owner asks**; stage by explicit path (`git add <files>`), never
  `git add -A` or a whole folder.
- **Licences (ADR 0047)**: `cantus-dsp` is **MPL-2.0** — never copy GPL code into it.
- **Build with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`**, and check `df -h /f /c`
  before a workspace build. A full-debug `target/` reached 100 GB in round 36.
- **The Bash tool is Git Bash**: a heredoc delimited by `EOF` fails to parse — use `XEOF`, or
  write scripts with the Write tool.
- **Report in `docs/round43/<name>.md`** and say plainly what was verified only in emulation.
  What only a device, a driver or a user can confirm goes in `docs/beta-checklist.md` with the
  exact steps (DESIGN.md §11 item 7 lists the seven for the cymbals).
