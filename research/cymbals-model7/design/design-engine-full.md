# The cymbals of model 7: one plate engine, four instruments, and the kit that holds them

design-engine, round 43, 2026-11-28. The architecture *is* the design: one voice,
`cantus_dsp::pulsus::struck::plate`, whose parameters make it a hi-hat, a ride or a crash;
zones as strike positions on one mode set; a mode budget split between named and generated
lines; collisions reused from the snare's wires; one cascade living in a band bank that is
already built. Optimised for what ships, is testable, and can be improved piece by piece
without a rewrite.

Every number here is traceable to a report in `research/cymbals-model7/reports/`, to the
five gap experiments, or to the two scripts beside this file
(`cost.py`/`cost.out`, `mech.py`/`mech.out`). No file of either repository was changed and
nothing was built or run.

---

## 0. The thirteen decisions, first

| # | decision | why, in one line |
|---|---|---|
| 1 | **One voice `plate::Plate`**, parameterised; the kit holds `enum Voice { Drum, Plate }`, not a trait | the hot loop borrows two pieces at a time and `Bank` is `Clone + Debug` under `forbid(unsafe_code)` |
| 2 | **An exact modal resonator at one step a sample**, never Verlet | f64 Verlet is **3.70 cores** for the five plates *linear* at 48 kHz against **0.26–0.42**; and it is +88.5 cents sharp at 16 kHz at OS 2 (verify-theory). Both reasons alone are decisive |
| 3 | **The mode set is generated in `Plate::new`** from a law plus the pinned named lines, not tabulated | only 4–13 % of the lines are nameable (gap-density); generating keeps the data files at ~200 lines and the build deterministic |
| 4 | **Zones are strike radii on one mode set** — bell, bow-tip, bow-shank and edge are one cymbal | measured: the strong lines coincide to ±1 Hz across tip/shank/bell with weights differing up to 18 dB, and the bell's T60s are the tip's (ride-data) |
| 5 | **The cascade lives in `field::Band` as a fourth feed.** One chain, no two-subsystem split | the band reservoir `E_b ← E_b k_b + f²` already exists; and forcing a neighbour-scaled flux through the 500 Hz band costs only +0.26–0.31 dB (gap-methods), under the 0.5 dB rule, so the data do **not** support two subsystems |
| 6 | **The arrest ceiling is a limit on which bands receive flux**, not an envelope | the ceiling matches to 2 % (+0.0566 against +0.0556 dec/dB, r = 0.91); the ceiling *alone* fits 6.31 dB against the cascade's 3.79, so the transport stays (gap-methods) |
| 7 | **The front-speed law is not built** | measured 5–6× too shallow at 1–4 kHz (verify-theory) |
| 8 | **The hi-hat is ONE object with a live gap.** No crossfade, no table per state | one clutch displacement `d` maps continuously to a contact arc; at `d ≥ gap_open` no contact is ever evaluated, which is the bit-exact null |
| 9 | **The hi-hat gets NO plate nonlinearity** — no cascade, no SAV, no coupling tensor | gap-speed settled it: the late super-linearity is contact damping (every band *and* the broadband sum are super-linear at once, 1.58 dB/dB — a cascade conserves the total), and the Hertz contact alone brackets the measured brightening |
| 10 | **The choke is a point resistance at the rim**, one scalar | `dσ_i = R φ_i(x)²/2`; R = 58 / 87 / 121 N·s/m gives the shipped 50 ms T60, inside a hand's 10–100 (verify-theory 6) |
| 11 | **Each plate emits two lanes, main and side, as a second observation point** | not optional: a cymbal piece has `width 0.7`, so a mono mic takes `main = 0, side = 1`; the kit bank writes `left == right`, the engine reads `side = (L−R)/2`, so a struck plate would be **silent in its own close microphone** |
| 12 | **The cull is by masking, not by absolute energy** | `LET_GO` retires a mode at 1.83 T60 = 8.7 s on an open hat; culling saves 0–25 % on a plate against 50–70 % on a drum (gap-code) |
| 13 | **Zero edits to `pulsus_struck.rs`** | `struck::plate` is a sibling of `struck::kit` and a descendant of `struck`, so it reaches `interp_loss`, `dot`, `LET_GO`, `DISCS`, `LANDS`, `field`, `bessel` and `uneven` with no change to the drum's file — the round's hottest file keeps one owner |

Two further calls that belong here: **16 kHz on every plate** (8 kHz throws away 10–28 % of
every piece's attack and 15–18 % of the hat's and left crash's *tail*; 16 kHz costs
0.4–2.1 %), with **the ride's 10–16 kHz statistical** (its modal bandwidth there, 1.08–1.38 Hz,
exceeds the best resolution a 10 s file gives, and it holds 0.3 % of the late energy); and
**do not take struck-reuse's `Modal` lift** — a plate's integrator is a different scheme, so
the shared type would be a shared name over two different kernels.

---

## 1. The engine, in one page

```
                 ┌──────────────────────────────────────────────────────────┐
  Strike ──────► │  plate::Plate                                           │
  (vel, zone,    │                                                         │
   openness,     │  ┌─ contact ──────────┐   ┌─ bank ───────────────────┐  │
   foot)         │  │ stick: Hertz mass  │──►│ N exact resonators       │  │
                 │  │   on the bank      │◄──│  z ← p z + g F           │  │
  pedal (CC) ──► │  │ OS_C 16 while on   │   │  p = e^{−σ/fs} e^{jω/fs} │  │
                 │  └────────────────────┘   │  one step a sample       │  │
  choke (R) ───► │  ┌─ clutch (hat) ─────┐   │  f64 poles, f32 state    │  │
                 │  │ K rim points, live │◄─►│                          │  │
                 │  │ gap from one `d`   │   └──────────┬───────────────┘  │
                 │  └────────────────────┘              │ w_i, v_i          │
                 │  ┌─ field (27 bands) ─┐              │ (two directions)  │
                 │  │ E_b ← E_b k_b + f² │◄─ force      ▼                   │
                 │  │   + Φ_{b−1} − Φ_b  │       main ─┐ ┌─ side            │
                 │  │ Φ_b = c_b E_b      │─ flux ─────►│ │                  │
                 │  │ ceiling f_max(E)   │             ▼ ▼                  │
                 │  └────────────────────┘     left = m+s, right = m−s      │
                 └──────────────────────────────────────┬──────────────────┘
                                                         ▼
                            struck::kit::Bank ── out(bus, left, right)
                            (the AIR exchange, the clock, the lanes)
                                                         ▼
                            ModelEngine: main = (L+R)/2, side = (L−R)/2
                            → the mics, the room, the pads
```

Four instruments come out of one object by parameter, not by branch:

| | mode set | contact | clutch | cascade | glide | zones |
|---|---|---|---|---|---|---|
| **hi-hat** | two plates, 901 + 739 | stick (tip, shank) + the clutch's own | **yes**, the whole pedal | **no** | no | bow tip / bow shank |
| **ride** | 1399 | stick (tip, shank, bell, edge) | no | weak, above a threshold | no | 4 |
| **crash left** (Giant Beat, B8) | 1567 | stick (shank) | no | **strong**, with the ceiling | unresolved → 0 | 1–2 |
| **crash right** (602 thin) | 1324 | stick (shank) | no | ~5× weaker, no threshold | +20…+128 cents under 400 Hz | 1–2 |

The hi-hat is the only piece with two plates, and the clutch is the only part that is not
shared. Everything else is the same code with different numbers — which is what makes a
delivery improvable piece by piece.

---

## 2. The model, piece by piece

### 2.1 The state

```rust
pub(crate) struct Plate {
    // the bank
    n: usize,            // live modes
    all: usize,          // modes built
    zr: Vec<f32>, zi: Vec<f32>,        // the state, f32
    pr: Vec<f32>, pi: Vec<f32>,        // the pole, r cos th and r sin th (rounded once from f64)
    w: Vec<f32>, v: Vec<f32>,          // the two observation weights (main, side)
    hz: Vec<f32>, sig: Vec<f32>,       // the mode's frequency and its loss, for re-poling
    band: Vec<u8>,                     // which third octave it belongs to
    // what a strike needs
    shape: Vec<f32>,                   // ZONES * LANDS * DISCS * all  (f32)
    gdisc: Vec<f64>,                   // Sum phi^2 / m per shape row
    // the contact
    stick: BeaterSpec, on: bool, y: f64, vy: f64, x: f64, force: f64,
    // the field, the glide, the choke
    field: field::Field,
    flux: Vec<f32>,                    // c_b, per band
    ceiling: (f64, f64),               // f_ref, E_ref   (exponent fixed at 0.5556)
    glide: f64, glide_to: usize,       // beta, and the modes under 400 Hz it touches
    grab: f64,                         // R, N s/m, at the rim; 0 = nothing
    // the housekeeping the drums already have
    peak: f64, samples: u64, strokes: u32, rng: u32,
}
```

Allocated by `Plate::new` with the kit, never on the audio thread. A strike, a pedal move, a
choke and a render allocate nothing, lock nothing, and iterate a bounded number of times.

### 2.2 The bank: the equation as it will be coded

```
per mode i, once a sample:
    zr' = pr[i]*zr[i] - pi[i]*zi[i] + g[i]*F        (4 mul, 3 add)
    zi' = pi[i]*zr[i] + pr[i]*zi[i]                 (2 mul, 1 add)
    main += w[i]*zr'                                (1 mul, 1 add)
    side += v[i]*zr'                                (1 mul, 1 add)
with
    pr[i] = exp(-sigma_i/fs) * cos(omega_i/fs)      [cantus_dsp::math, f64, rounded once]
    pi[i] = exp(-sigma_i/fs) * sin(omega_i/fs)
```

**14 flop a ringing mode with both lanes**, 10 when no force is feeding it. Why this and not
the drum's Verlet:

* **It is exact at any rate.** The pole *is* `e^{(−σ+jω)/fs}`, so the rendered frequency and
  decay are the specified ones at 44.1, 48, 96 and 192 kHz and no oversampling is needed for
  the bank. Verlet's leapfrog relation `cos(ω̃ dt) = 1 − (ω dt)²/2` puts a 16 kHz mode
  **+88.5 cents** sharp at OS 2 and is unstable at OS 1 (verify-theory). A cymbal's whole
  character sits at 4–16 kHz — the hat's loudest third octave is 10 kHz — so that error is
  the one error a cymbal cannot carry.
* **It is the only affordable kernel.** 5 930 modes at the drums' own measured 6.5 ns a
  mode-step is **1.85 cores at OS 1 and 3.70 at the drums' free-running OS 2**, at 48 kHz,
  *linear*. One 1 399-mode ride alone is 0.87 core. Against that, the shipped f32 phasor
  voice's own measured anchor (0.729 ns a mode-sample) puts the whole five-plate set at
  **0.26 core** with the second lane, and the flop count puts it at 0.11–0.42 depending on
  how well the loop vectorises. An exact resonator is not an optimisation here; it is the
  entry ticket.
* **It keeps `voice(ratio, ring)` exact.** Store `hz` and `sig`; `voice` scales them and
  re-poles. `ratio = 1, ring = 1` reproduces the stored poles bit for bit, which is what
  makes the splash a retuned crash for free (five pads, three kinds, one table — §2.7).

The one price: `pr`/`pi` in f32 give a relative amplitude error of ~6e−8 a step, so over a
13 s ride (624 000 steps) the decay drifts by ≈0.33 dB — a **0.55 % T60 error**, deterministic,
far inside the 1.0–1.5 dB bar. A test measures it (§7, T-12); if it fails, the poles go to
f64 and the cost rises by about a quarter.

### 2.3 The parameters, with units and the values the measurements give

Two numbers per plate; everything else derived (gap-sizes' corrected table — the earlier
ride and crash masses were 12–30 % low, which moved Z by 29 %):

| | model | d | m (g) | h̄ (mm) | h_harm | ρ (kg/m³) | Z (N·s/m) | f_c (kHz) | dN/df (/kHz) | modes < 16 kHz |
|---|---|---|---|---|---|---|---|---|---|---|
| hat top | 602 Medium | 14″ | 824 | 0.931 | 0.875 | 8573 (CuSn20) | 62.3 | 19.3 | 56.3 | **901** |
| hat bottom | 602 Medium | 14″ | 1005 | 1.135 | 1.067 | 8573 | 92.6 | 15.8 | 46.2 | **739** |
| ride | 602 thin | 20″ (alt 18″) | 2210 | 1.223 | 1.150 | 8573 | 107.5 | 14.7 | 87.5 | **1399** |
| crash L | Giant Beat | 18″ (alt 20″) | 1314 | 0.874 | 0.822 | 8801 (CuSn8) | 57.1 | 20.3 | 98.0 | **1567** |
| crash R | 602 thin | 18″ (alt 16″) | 1532 | 1.047 | 0.984 | 8573 | 78.8 | 17.2 | 82.8 | **1324** |

Derived as `S = 1.04 π a²`, `h̄ = m/(ρS)`, `h_harm = 0.94 h̄`, `D = E h³/12(1−ν²)`,
`Z = 8√(Dρh)`, `f_c = 17.9/h[m]`, `dN/df = (S/2h_harm)√(12ρ(1−ν²)/E)`. `E` is **fitted**
from the measured ladder with `h` fixed by the mass (85–105 GPa for B20, 100 nominal;
±5 % on every frequency and on Z), `ν = 0.33`. Alloys are Paiste's own published figures
(602 = CuSn20, Giant Beat = CuSn8), read this session by gap-sizes — the first time that
assignment has a source.

**Kit total: 5 930 modes in four systems, five plates.** 4 447 under 12 kHz, 2 965 under 8 kHz.
This is 1 500 a plate, not the 3 000–5 000 hihat-data's inflated count implied — and it is
now confirmed twice over: by the mass-derived thickness and by gap-density's measured
63–129 lines/kHz on the ride, which saturates at the Weyl value.

Per plate, besides the geometry:

| parameter | unit | where it comes from |
|---|---|---|
| `hz[i]`, `sig[i]` | Hz, 1/s | the eigenvalue ladder × one scale `K`; the loss law per third octave (§6) |
| `w[i]`, `v[i]` | — | `ω_i² ρ_i cos(n_i(θ_m − θ_0))` for each of two directions; `ρ_i` the mode's radiation gain from the law plus its own **8.4 dB sd** draw (hihat-data, measured) |
| `mix_b` | 0…1 | the band's modal share, from the log-spectral variance (11 dB = pure continuum, 29–52 = modes alone; hat 15–20, ride 18–27, crashes 14–34) |
| `tau_b`, `direct_b`, `tail_b` | s, —, — | the field's, as today, from the band T60s |
| `c_b` | 1/s | the cascade's flux rate, crash-data's own p = 1 fit over 15–400 ms |
| `f_ref`, `E_ref` | Hz, J | the arrest ceiling's anchor; the exponent is fixed at 0.5556 |
| `beta` | — | the glide, modes under 400 Hz only |
| `k`, `alpha`, `mu`, `k_lin`, `skin`, `radius`, `mass` | SI | the stick, from wood-on-bronze Hertz — nothing fitted |
| `R_grab` | N·s/m | the choke, 10–100 (a hand), 50 nominal |
| `K_rim`, `theta_tilt`, `gap_open` | N/m, rad, m | the clutch (hat only); `K_rim = 3.25 D/a²` = **0.78 kN/m** top, **1.40** bottom |

### 2.4 How a strike enters

Exactly as the drum's, and the apparatus transfers whole. `strike_at(v0, zone, land)`:

1. `v0` from the piece's `SPEED[17]` table, interpolated logarithmically between the level
   law's velocities — the **impulse** ladder, not the contact width. gap-speed settled this:
   `J = m v` exactly for a resistance, so band energy over 0–20 ms at 250 Hz–1 kHz goes as
   `v²`; the measured spans are ×10.5 (closed hat), ×10.1 (semi-open), ×16.6 (open),
   ×19.7 (ride tip), ×7.9 (each crash), monotone with r = 0.91–0.99 and agreeing across five
   microphones to ±5–20 %. The contact-width inversion is **unusable** and must not be used:
   its conditioning is ×10.5–26.7, one 44.1 kHz sample is ×2.8–13.9 in velocity, and the
   measured widths trend the *wrong way* (mean Spearman +0.12 where the model demands −1).
   The absolute anchor stays one open calibration constant (§10, R-7); `v(vel) = v_min
   (v_max/v_min)^((vel−1)/126)` with a ×20–30 span and 0.3–8 m/s reproduces every measured
   span.
2. The zone picks a block of the shape table; `land` wanders within it from the piece's own
   stroke count (`draw(strokes, table)`, the drums' deterministic hash).
3. The mass `y = 0, vy = v0`, the contact arms, the cull set revives, the field reseeds.
4. **A re-strike needs nothing extra.** The plate is one state; the contact meets a moving
   plate and the force differs by itself, which is the ride's whole re-strike behaviour.

The contact, verbatim from the drum (`pulsus_struck.rs` lines 998–1050), with the plate's
mode shapes in place of the head's:

```
x  = y - Sum_i phi_i(zone, land, disc) * q_i          [the compression]
(xe, slope) = skin>0 ? (sqrt(x^2+s^2) - s, x/r) : (x, 1)
kappa  = k*xe^alpha + k_lin*xe
dkappa = (alpha*k*xe^(alpha-1) + k_lin) * slope
G      = 1/m + gdisc[row]                              [Sum phi^2/m, tabulated]
F      = kappa*(1 + mu*xdot) / (1 + (0.5*dkappa*dt^2 + kappa*mu*dt)*G)
```

One division, no iteration, semi-implicit in both the spring and the damper — which is why
the tip does not chatter. For a **wooden tip on bronze**: `alpha = 3/2` (Hertz, no felt),
`k = (4/3)E*√R ≈ 2.0e8` at `E_w 1.56 GPa, R 8 mm`. Note what verify-theory and gap-speed
jointly settled: the measured widths (tip median 159 µs, shank 181 µs) sit where the **soft
radial** stiffness puts *both*, so the "tip = end grain, shank = radial" split that two
reports used is **not supported**. The tip/shank difference is the effective **mass**: the
measured rise is 136 µs (tip) against 227–249 µs (shank), a factor 1.7, and `t_c ∝ m/Z`, so
`m_shank ≈ 1.7 m_tip`. Physical, testable, and it needs no second stiffness.

The contact runs at **OS_C = 16** for the 100–300 µs it lasts; the bank's modes are stepped
at `dt/16` over that window with their own sub-sample poles (exact, so this costs only time,
not accuracy). The whole stick-contact bill at 8 strokes a second is **0.0016–0.0048 core**.
The bank must be carried to 16 kHz *for the contact*, not for the spectrum: truncating at
`f_max` makes the plate look to the contact like an added mass `Z/(2π f_max)` — 3.3 g at
3 kHz on the hat top against a 13 g stick, which would be a different stroke.

### 2.5 How the microphones are taken off it

Two observation weights, and they are physics rather than a trick. Two directions at azimuths
differing by Δ see the **same** modes with different signs: mode `(n,s)` contributes
`cos(nθ)`, so its contribution to the two correlates as `cos(nΔ)`. Averaged over a band's
modes the correlation goes to zero as the band's typical `n` rises, and `n` rises with
frequency because `λ(n,0) ≈ 1.34 n²`. That is exactly the measured curve: inter-microphone
coherence **0.40–0.57 at 500 Hz** falling to **0.17–0.34 above 1 kHz** (crash-data, ride-data,
verify-data). One extra weight vector, one extra multiply-add a mode-sample, and the shape
falls out instead of being fitted.

The lanes then follow the measured voice's own convention — `left = main + side`,
`right = main − side` — because the model engine reads `main = (L+R)/2` and
`side = (L−R)/2` (`tympanum_model_paths.rs`). **This is not a refinement.** A cymbal piece
carries `width = 0.7` and a model-5 pad sets `measured[p]`, so for `ch == 2` (every mono
microphone: the Hi-hat mic, the Ride mic, the Mono Room, and every other piece's close mic
as bleed) the path takes `main = 0, side = 1`. The struck bank today writes
`left == right`, hence `side == 0` exactly — a struck plate would be **inaudible in its own
close microphone**. A drum is unaffected because `width = 0` sends it down the other branch
and its two lanes carry the same number anyway, so the drums' paths stay byte for byte
today's.

Three further things the microphone model needs, all measured:

* **The low end is a radiation threshold, not a spectral edge.** The flat free plate puts
  `(2,0)` at 13–31 Hz, and the unbaffled plate is a dipole below 338–482 Hz where σ_rad falls
  40–80 dB a decade. So the bank carries those modes and they radiate nothing — which is
  precisely why the measured "lowest partials" are 95 Hz (hat), 251 (ride), 174 and 93
  (crashes), 7–20× above the plate's own bottom. **The model does not need its mode set
  truncated at the bottom, and it must not be given a boom.** The close microphone's extra
  6–22 dB below 160 Hz is the dipole's near field, a term on the close path only.
* **The stand is a real, stroke-driven radiator** and belongs to the hat. verify-data's spot
  check: the Hihat channel's 49.6 Hz third octave reads −45.2 dBFS under a semi-open stroke
  and −101.7 dBFS under a *ride* stroke — so 50–60 Hz is driven by the hat's own stroke, not
  a room mode. Three to five stand modes driven by the rim force, with their own T60. Named
  as fitted.
* **The room's and the kit's shared lines must not be synthesised**: 52.1–53.8 Hz (the
  stand, present under every articulation *and* under the crashes), 50 Hz (mains), and
  114/122/148/179/239/287/296 Hz (shared with the snare, tom and closed hat; the left
  crash's loudest low peak, 148.7 Hz, is one of them).

### 2.6 What is linear and what is not, and why the data demands it

| piece | linear? | the evidence |
|---|---|---|
| **hi-hat** | **entirely** | three independent closures. (a) No tension nonlinearity: 10 cents of drift at 1.85 kHz over 4.5 s, frequencies repeating stroke to stroke to ±1.5 cents. (b) The late super-linearity is **not** a transfer: at 100–200 ms every band *and the broadband sum* are super-linear at once (1.58 / 1.51 / 1.51 dB/dB on three microphones against 1.00–1.18 over 0–20 ms) — a cascade conserves the total, so nothing was moved, less was lost; dividing each take by its own exponential removes the whole effect on the closed shank (1.41 → 0.95); and it exists **only where the plates touch** (open and semi-open are 0.91–1.17 dB/dB and flat in time). (c) The brightening is the contact: the measured 8–16 kHz attack excess over a 630 Hz–1.26 kHz base is +1.0 to +7.1 dB over a ×10–12 ladder, and the Hertz contact gives +1.5 (tip stiffness) to +9.3 dB (radial) — it **brackets** the measurement, leaving 0 ± 3 dB for anything else |
| **ride** | linear below a sharp threshold at ≈−21 dBFS peak; above it, one upward transfer | the tilt at 300–400 ms flips by 6 dB (close) / 8 dB (OH_R) between take 12 (−20.8 dBFS) and 13 (−18.7); 500 Hz, 1.6 kHz and 2.5 kHz rise 8–11 dB and peak **75–370 ms after** the stroke, on every microphone. Confirmed to a decibel by verify-data on three channels. No glide (±1.5 cents softest to hardest) |
| **crash L** (Giant Beat) | strongly nonlinear | a hard threshold at a peak of ≈−23 dBFS; f95 at 20 ms goes 630 Hz → 10 kHz over the ladder; the **arrest ceiling** matches wave turbulence to 2 %; the high bands grow at 1.8–2.4 dB/dB while the struck 250–630 Hz fall to 0.25–0.5 dB/dB late |
| **crash R** (602 thin) | barely | 0.58–1.23 dB/dB, broadband within 7 ms at *every* level including the softest, and no threshold at all (slopes +0.006 to +0.011, r ≤ 0.25). Its only nonlinearity is a +20…+128 cent hardening glide on the partials under 400 Hz, relaxing over 0.6–1.5 s |

Two things the data forbids: **a T60 that scales with velocity** (the open hat struck harder
rings *longer* overall — Schroeder T30 7.20 → 7.51 s; the level-dependent damping lives
entirely in the first 300 ms), and **a uniform hardening glide on every partial** (Berger's
form), which is exactly what these cymbals do not do.

### 2.7 One table, five pads

Table 1 serves **five pads of three kinds**: Crash 1 (16″, key 49), Crash 2 (18″, key 57),
Splash (10″, key 55, tune +10.17, decay 0.556), China (18″, key 52, decay 1.0). Both crashes
get `tune 0` whatever their diameter, because `PieceKind::Crash` is not retuned while
Splash/China/Stack are. So the plate voice must cover **10″ to 18″ through `ratio` alone**,
and `voice(ratio, ring)` must stay exact at 1, 1. Table 3 must make bell, bow and edge from
one piece — and today "edge" is bow (`zone 0.0` for both), which §4 fixes. Table 2 is the
hat, with `foot` for the "pedal" articulation.

---

## 3. The hi-hat: one object, a continuous pedal, no table

### 3.1 The mechanism

Two modal banks (top 901 modes, bottom 739) joined by a ring of `K` contact points at a
radius just inside the rim. One number carries the whole pedal: the **clutch displacement**
`d`, with `d > 0` an open gap and `d < 0` the interpenetration the contact resolves as a
preload. The top plate hangs at a small tilt `θ` (its clutch is never exactly square), so the
rest gap at azimuth `φ_i` is

```
gap_rest(i) = d + a * theta * (1 - cos(phi_i - phi_0))
gap(i)      = u_top(x_i) - u_bot(x_i) - gap_rest(i)
```

and a contact exists only where `gap(i) > 0`. That single geometry — verify-theory's own
self-consistent contact arc — gives the whole pedal lane continuously:

| `d` | arc (θ = 1°) | force | what it is |
|---|---|---|---|
| ≥ gap_open | none | 0 | **open**: two free plates, and no contact is ever evaluated → the bit-exact null |
| 0.5 mm → 0 | none at rest | 0 | the rattle's edge: only a hard stroke brings them together, and only near `φ_0` |
| −0.02 mm | ±7° | 0.02 N | **semi-open**, soft |
| −0.10 mm | ±15° | 0.08 N | semi-open |
| −0.30 mm | ±25° | 0.23 N | semi-open, firm |
| −1.0 mm | ±47° | 0.78 N | closing |
| (2 / 5 / 10 / 20 N) | ±63 / 91 / 118 / 153° | | **closed** — nearly the whole circumference |

The last row is why **"two or three rim points" is wrong**: the rim is 5–18× softer than
plate-physics assumed (`K = 3.25 D/a²`, derived in exact rational arithmetic, so 1 mm of rim
deflection takes **0.8 N**, not 4.8–14.4), and at any realistic preload the plates touch
almost all the way round. The design therefore carries **K = 16 points** as the quality tier
(0.098 core) and 64 as the reference (0.393), not 2–4.

### 3.2 Why the damping comes out right, with no state machine

The contact's resistance adds `dσ_i = R φ_i(x)²/2` to each mass-normalised mode, so `N`
touching points add `σ_c = N R ⟨φ²⟩/2`. With the hat top's `⟨φ²⟩ = 4.73 kg⁻¹` (verify-theory's
mobility identity) and the **measured** Schroeder T30 ladder, the resistance the three states
need is:

| state | T30 at 4 kHz | T60 | σ (1/s) | σ_c needed | **N·R (N·s/m)** | R at K = 16 |
|---|---|---|---|---|---|---|
| open | 7.45 s | 14.90 | 0.464 | 0 | **0** | 0 |
| semi-open | 1.82 s | 3.64 | 1.898 | 1.434 | **0.606** | 0.038 |
| closed | 0.330 s | 0.660 | 10.466 | 10.003 | **4.229** | 0.264 |
| closed shank | 0.440 s | 0.880 | 7.850 | 7.386 | **3.123** | 0.195 |
| chick | 0.239 s | 0.478 | 14.451 | 13.988 | **5.915** | 0.370 |

A **hand** is 10–100 N·s/m. The closed hat needs **4.2 N·s/m in total at the rim — 2 to 24
times less than a hand**, which is what bare bronze on bronze should be, and the chick needs
5.9 (the plates slam, so the arc is wider and the force higher — consistent). The semi-open
state needs **14 % of the closed figure**: the same resistance over a seventh of the arc, and
14 % of ±153° is ±21°, which 0.02–0.05 mm of displacement gives. **So the three measured
states are one mechanism at three contact areas, and the resistance per point is a physical
number inside a physical range.** That is the hi-hat's whole pedal, derived rather than
tuned.

**And the measured level law falls out with no coefficient at all.** gap-speed measured
`dR/dx` — how the decay rate moves with the stroke — and its *sign is the state's signature*:
−2.0 to −4.3 dB/s per dB wherever the plates touch, +0.02 to +1.01 wherever they do not. One
mechanism gives both:

* **closed** (under preload): a harder stroke lifts the plates apart for longer, *reducing*
  the mean contact area → less damping → longer ring. Negative. And it **saturates** once the
  stroke's amplitude exceeds the preload's deflection — measured to saturate by ≈150 ms.
* **semi-open** (gap just open): a harder stroke makes points meet that otherwise would not →
  *more* contact → more damping → shorter ring. Positive.
* **open**: no contact, no effect. Zero.

gap-speed asked for "one signed coefficient driven by the contact area". This design needs
**none**: the contact area is a state of the object. That is the hi-hat's strongest
falsifiable prediction and it is test T-19.

One thing the arc alone cannot carry: the ratio closed/semi-open is **12.6 at 198 Hz falling
to 6.9–8.4 at 4–16 kHz**, and σ_c rises with frequency in both states (closed 7.3 → 13.8 /s,
semi-open 0.58 → 1.65 /s from 198 Hz to 16 kHz). So the contact's resistance needs **one
curve on log frequency per piece** — exactly the shape `interp_loss` already interpolates,
with three measured anchors. Why it rises is open: the squeeze film, micro-slip and the rim's
own boundary layer each predict the wrong sign or no slope. This is the hat's one genuinely
fitted curve, and it is named as such. (It also answers verify-data's correction that the
semi-open factor is frequency-dependent, 2.5 at 198 Hz to 4.2 at 4 kHz, so a single scalar
multiplier would leave the half-open hat ≈1.5 dB too dark in the low mids.)

### 3.3 The chick, and the pre-knock

The chick is **not a strike**. When the pedal closes, `d` moves at the pedal's own rate and
the two rims meet at relative speed `ḋ`; the sound is the contact's own impact, through the
same law. Four measured things it then gets for free:

* **A falling first-3 ms tilt** (−3.2 to −3.9 dB/octave, where *every* stick stroke rises):
  a plate-on-plate contact over a wide arc is soft and milliseconds long, hence dark.
* **A 7 ms close-microphone rise** (verify-data corrected hihat-data here: `Hihat_foot 06`
  needs **308 samples** to reach −20 dB where a stick stroke needs 2–14) — the soft arc
  building, not a click. "Give the foot a real contact event" is exactly this.
* **Harder pedal = darker**: +18.1 dB at 39 Hz against +3.8 at 4 kHz over its 10.4 dB span.
  A faster close engages a wider arc (the force-to-arc table), so more low and barely more
  high.
* **The shortest decay of the set**, D30 0.24 s — *not* the published 0.15; verify-data's
  Schroeder measurement is 60 % longer, and a foot state tuned to 0.15 s will die visibly
  early.

Statistically the chick is the one hi-hat articulation that is **not** noise: envelope
peak-to-median 31.9 dB at 4 kHz and 36.0 at 8 kHz against a matched reference's 21.6 and
21.1, kurtosis 3.40–3.67 against 3.04–3.16. A ring of discrete contacts over a widening arc
is precisely a train of discrete high-frequency transients. The closed *body*, by contrast,
is indistinguishable from decaying band noise on every statistic (KS 0.004–0.012 against a
reference's 0.005–0.015), so the closed state's high bands may be carried by the field's
noise with the modal share `mix_b` fitted low — **no collisions need resolving in time for
the closed state**, which is where the plan's §3.4 machinery was going to be spent.

**The pre-knock** (300–1000 Hz, beginning ≈2 ms before the plates meet, 20–35 dB over the
floor on the far microphones, absent from the close file) is in my model **the pedal's
mechanism**, not the plates: a short 300–1000 Hz burst in the field, triggered by `ḋ` 2 ms
ahead of the first contact, at a level fitted on the overheads.

Its one architectural worry retires itself. The engine has one emission point per piece, so
the knock cannot be placed at the stand's foot (0.7 m nearer Amb_L) — it would reach the
close microphone too. But the close microphone's file **starts at the contact**: there is no
evidence the knock is absent there, only that it is unrecorded. verify-data says so directly
("the close microphone's file is trimmed past it"). At 20–35 dB over the floor the knock is
45–60 dB under the chick that follows 2 ms later, so putting it in the main lane is inaudible
on the close path and correct on the far ones. No change to another owner's path builder.

### 3.4 What the pedal controller must become

Today `openness` lives in eleven places and the struck bank can see none of them: `Strike`
carries no `openness` and no `foot`, `Bank` has no `pedal`, no `choke_bus` and no `ringing`,
and a foot hit is blocked *before* `strike_struck` (`pulsus.rs`:771). Three mechanisms kill a
ringing measured hat and a plate must answer all three:

1. **A less-open or foot stroke** — `closing = t.hat && (h.foot || h.openness < o.openness − 0.2)`,
   the bank swapped at `CHOKE_T60 = 0.05 s`.
2. **The pedal moving with no stroke** — `Bank::pedal(open)`, called on *every* CC value.
3. **The chick** — `before ≥ 0.35 && open < 0.1`, velocity `clamp(40 + 70·fall, 1, 127)`.

In my model all three are the same thing: `d` moves. (1) and (2) are one continuous motion of
the gap, and (3) is that motion fast enough that the rims meet with speed. So the plate needs
`open(d)` with a **live** gap — unlike the wires, whose `press` is fixed at build
(`pulsus_struck_wires.rs`:113–123) — plus a stroke's own `openness`/`foot`, and `grab(R)` for
note-off. `Strike` grows exactly **two** fields, `openness: f32` and `foot: bool`, because the
pad already carries a ride's zone *in* `openness` and `HitCtx` already resolves the pedal
override.

Two live repairs the round should not leave behind, both in the hat's own UI: two of the four
openness stops (`tight`, `half`) match no articulation in either modelled kit and do nothing;
and the hat's choke group is inert, because a model-5 pad returns before any Pulsus voice is
allocated and every pad of both modelled kits is model 5.
---

## 4. The ride: four zones on one mode set, and a choke that is physics

### 4.1 The zones

One mode set, reweighted by where the stick lands. That is not a design preference, it is the
measurement: the strong lines coincide to **±1 Hz** across tip, shank and bell with weights
differing by up to **18 dB**, and the bell's third-octave T60s match the tip's — with a
control that makes it readable (the same zone soft-to-soft shares 64–72 % of its lines,
zone to zone 23–31 %, a *different* cymbal 0 %). The physics claim that "a bell strike drives
the (0,s) ladder and little else" is true of the flat plate's shapes and false of the real
bell, whose dome is not the flat plate's `(0,s)`; above the ring frequency the whole spectrum
is shared.

So the zone is a row of the shape table:

```
phi_i(zone, land, disc) = R_{n_i,s_i}(r_zone) * cos(n_i * (theta_zone - theta_0))
                          * 2*J1(k_i*r_c)/(k_i*r_c)          [the tip's disc]
```

Four zones, with the radii gap-sizes **triangulated** from 336 takes × 13 channels (the only
cymbal in the kit struck in several places, so the only one whose extent the recordings can
see; zone-fit rms 0.193 ms over 24 dof, separations known to ±25 %):

| zone | key | radius | what it must do (measured) |
|---|---|---|---|
| **bell** | 53 | **≥ 45–50 mm off axis** — forced by the bell/shank/rest triangle and matching the flank of a 90–100 mm bell | lifts 198–300 Hz and 1.6–5 kHz by **13–18 dB** in the first 20 ms; its 0.15–2.15 s sound is **99 % modal** (residual 0.011 against an edge stroke's 0.58) |
| **bow tip** | 51 | 188 mm from the bell | the reference stroke; the one the law is fitted on |
| **bow shank** | — | 102 mm from `rest`, 166 from the bell | rise 227–249 µs against the tip's 136 (the effective mass, ×1.7), and it drives 79–250 Hz by +20 to +34 dB from 20 ms on |
| **edge** | 59 | `Ride_rest`: **the farthest zone from the bell, 265 mm** | ride-data had this as a guess with contrary evidence; the geometry settles it. Today key 59 plays `zone 0.0` — *the bow* — which §9 fixes |

That the bell stroke sits **off axis** matters and is the kind of thing only this geometry
gives: the `(n,0)` modes vanish at the centre, so a bell strike placed on the axis would
drive nothing but the axisymmetric family — which is exactly the wrong prediction the physics
made and the measurement refuted.

**`Ride_rest` is the architecture's acceptance test, not a parameter.** It couples **9 dB
less** to 200–800 Hz than a tip stroke and rings **1.3–1.5×** longer, and it is a single
repeatable bright stroke — not a choke and not damped (there is no choke anywhere in
DRSKit's ride). A glancing contact would lose *all* bands equally; the rim's softened
impedance would make it *darker*, not brighter. A selective 9 dB loss in one band with a
longer ring is a mode-shape effect, and a design with one mode set and per-zone weights
**predicts** it without being told. If it does not come out, the zone mechanism is wrong and
no fitted weight should be allowed to hide that.

### 4.2 The choke

A hand on the rim is a point resistance `R`, adding `dσ_i = R φ_i(x_hand)²/2` to each
mass-normalised mode — one multiply-add per live mode while the hand is on, and **exactly
nothing at R = 0**. verify-theory supplies the number from the mobility identity its own
plate solver confirmed (`⟨φ²⟩ = 4F/(Z dN/df)`, `F = 3.9` at the rim):

| piece | ⟨φ²⟩ (kg⁻¹) | R for a 50 ms T60, **at the rim** |
|---|---|---|
| hat top | 4.73 | 58.4 N·s/m |
| 18″ crash | 3.19 | 86.6 N·s/m |
| 20″ ride | 2.29 | 120.7 N·s/m |

and the whole curve on the hat top: R 10 → T60 292 ms, R 20 → 146, **R 50 → 58**, R 100 → 29,
R 200 → 15. A hand's mechanical resistance is of order **10–100 N·s/m**, so R 50 at the rim
reproduces the `CHOKE_T60 = 0.05 s` the shipped measured voice already uses — and the *same*
T60 at an interior point would need 228–470 N·s/m, 4–20× a hand. **So the choke is one
scalar, with a known physical range, and it must be applied at the rim.**

Two consequences that make this better than an envelope. Because the term is `φ_i(x)²`, the
choke is **frequency-shaped by the mode shapes themselves**: the high modes are edge-hugging
(large `φ` at the rim), so they die first, which is what a hand on a cymbal sounds like. And
because it is a resistance rather than a gain ramp, a plate that is **re-struck while choked**
behaves correctly — the hand is still there. DRSKit contains no choke take at all, so this is
the only route to one, and its only test is the published hand resistance (§8, T-23): an
outside source, as the house rules require.

### 4.3 The ride's cascade

The ride's nonlinearity is the sharpest single measurement in the corpus and it is one
threshold, not a continuum: below ≈−21 dBFS peak the cymbal is linear (per-partial level law
1.04 dB/dB, highs decaying faster than lows); above it the `(>2 kHz less <1 kHz)` tilt at
300–400 ms **flips by 6 dB** on the close microphone and 8 dB on OH_R between take 12
(−20.8 dBFS) and take 13 (−18.7), with 500 Hz, 1.6 kHz and 2.5 kHz rising 8–11 dB and peaking
**75–370 ms after** the stroke on every microphone. verify-data reproduced every take and
three channels to within a decibel.

So the ride uses the same cascade as the crash (§5) with small `c_b` and the arrest ceiling's
anchor placed so the threshold lands between takes 12 and 13. Two cautions the data forces:

* **The threshold sits only 4 dB below the top of a 25 dB ladder**, so the model's velocity
  map must put it in the same place or almost every stroke will sound linear.
* **The 2 kHz band is not room-only.** ride-data excluded it as reverberant build-up because
  the Amb channels swell +8 to +11 dB there; but verify-data measured the **close** microphone
  swelling too (+6.6 dB, peaking at 167 ms). Excluding 2 kHz would under-build the swell by
  about 6 dB in the band that carries it. Fit the cascade on the close microphone alone and
  let the room be a send.

---

## 5. The crash: what makes a soft one dark and a hard one a wash

### 5.1 The three parts, and which the measurements support

| part | form | what it answers | the evidence that it is this and not something else |
|---|---|---|---|
| **the contact** | Hertz, wood on bronze | the attack's brightening with velocity | measured consistently on all five pieces: the first-2-ms spectral tilt rises **+0.09 to +0.26 dB/octave per dB** of stroke (≈+5 dB/oct over a 24 dB ladder), and the left crash's 6.3 kHz over 0–2 ms grows **1.6 dB/dB**. A Hertz contact does this for free; nothing else needs to |
| **the arrest ceiling** | `f_max = f_ref (E/E_ref)^0.5556`, imposed as *the highest band that receives flux* | how high the wash reaches | regressed over the whole 10-take table rather than two endpoints: f95 at 20 ms gives **+0.0566 dec/dB, r = +0.91**, against the wave-turbulence prediction **+0.0556** — ratio 1.02 |
| **the transport** | `dE_b/dt = −E_b/τ_b + Φ_{b−1} − Φ_b`, `Φ_b = c_b E_b` (p = 1, level-independent) after 15 ms | the swell: energy climbing over 15–400 ms | fits all 23 bands over all 10 takes at **3.79 dB** (left) / 3.17 (right) against **7.82 / 6.15** for damping alone; `p` free gives 1.359/1.156 and buys only 0.1–0.4 dB; the per-take error is flat across the whole 20 dB ladder |

And three things that are **not** built, each because a verifier or an experiment killed them:

* **The `t^⅓` front-speed law.** The time for f95 to cross 1/2/4 kHz gives only −0.027 /
  −0.041 / −0.045 dec/dB against the law's −0.200 — **5–6× too shallow** — and only the 8 kHz
  crossing gets within a factor two. Worse, verify-data showed the crossing time is not even a
  measurement a model can be tuned to: f95 exceeds 4 and 8 kHz in the *first* 2.5 ms frame of
  every take because the stick's click is broadband, so "time to cross 4 kHz" depends entirely
  on where the measure is started. **Fit the rate to f95 at a fixed delay (20 ms), never to a
  crossing time**, and expect non-monotonicity of a whole octave from stroke to stroke (take
  08's f95 at 20 ms is 1 260 Hz, below takes 07 and 09).
* **The ceiling without the transport.** gap-methods built exactly that model — one universal
  spectral shape scaled by `f_max(E)`, 21 free parameters against the cascade's 23 — and it
  fits **6.31 dB**, recovering only 1.5 dB of the 4.0 dB that separates a linear plate from the
  cascade. The reason is measurable: **43.9 % of the (take, band) cells grow by more than 3 dB
  after 15 ms** and 30.4 % by more than 6, with a median growth of +10.8 dB at 6.3 kHz — and a
  static shape with exponential decay cannot grow. Imposing the ceiling even makes that family
  fit *worse* than not imposing it (5.53 dB at β = 0). The ceiling is a law about where the
  front stands at ≈20 ms; it is not a ceiling on the whole ring.
* **Two separately-seeded subsystems.** crash-data's own top open question — the fitted flux
  out of the 500 Hz band is ≈0 — was retired by gap-methods' constrained refit: forcing a
  neighbour-scaled flux (9.32 /s) through that band costs **+0.31 dB** on the Giant Beat and
  **+0.26 dB** on the 602, under the 0.5 dB rule. The data do not distinguish one cascade from
  two, so **the simple chain is what gets built** — and the 500 Hz cell is the worst-fitted
  band either way (11.8 and 9.6 dB per-band error against a 2–4 dB typical), so its
  coefficient was never load-bearing.

### 5.2 Why the mechanism is the one the measurements support

Put the three parts together and the soft/hard difference is not interpolated, it is caused:

* **A soft crash is dark** because the contact's own force spectrum is dark (low velocity →
  longer contact → less high-frequency content) *and* because the arrest ceiling sits low
  (`f_max ∝ E^0.556`: 630 Hz at the bottom of the measured ladder), so the transport has
  almost nowhere to carry energy to. Below the Giant Beat's threshold, f95 stays at
  615–759 Hz at 20 ms and needs 82–157 ms to reach 4 kHz at all.
* **A hard crash is a wash** because the contact starts bright, the ceiling opens to 10 kHz,
  and the transport then fills everything under it over 15–400 ms. f95 at 20 ms is 2.1–10 kHz.
* **The level dependence lives entirely in the first 15 ms**, which is why the transport's
  rates can be fixed and level-independent — crash-data's measurement and gap-methods'
  confirmation, and it is also what my contact result predicts.
* **The two crashes are the same voice with two parameter sets.** The 602 thin's `c_b` is
  scaled down and its ceiling anchor placed above the whole ladder, which *is* "broadband
  within 7 ms at every level and no threshold". One voice, two data files.

### 5.3 The cascade as it will be coded

Inside `field::Band`, a fourth feed beside `direct`, `tail` and `glow`:

```
per band b, per lane m, once a sample:
    f_b   = band.force.tick(force + 1e-30)            [as today]
    phi_b = (f_b_hz < f_max) ? c_b * inv_sr * E[b][m] : 0.0      [the ceiling]
    E[b][m] = E[b][m] * k[b][m] + f_b*f_b + phi_prev - phi_b
    phi_prev = phi_b
```

Three flops a band a lane. **27 bands × 2 lanes = 0.0008 core, unmeasurable.** Passive by
construction: `Σ_b (Φ_{b−1} − Φ_b) = −Φ_last ≤ 0` with no flux entering the bottom, so the
chain can only lose. And the null is exact: `c_b = 0` makes the expression bit-identical to
today's, which is the plan's own `c_b = 0` test.

**Where a band is modal, the flux pumps the modes rather than the noise.** The crash is the
easy case — crash-data measured that only 6 (left) / 15 (right) partials below ≈400 Hz are
resolvable at all, and above 400 Hz "a per-third-octave energy state with random fine
structure" *is* the measured architecture, not a compromise. The ride is the opposite (63–129
resolvable lines/kHz up to 6 kHz), so its 500 Hz and 1.6 kHz swell must reach real modes or
the fine structure dies. One mechanism covers both: per band, a **modal share `mix_b`**, and
the arriving flux is split between the band's modes and the band's noise in that ratio. The
modal part is injected once per 16-sample control step as a force into the modes of that
band, with the energy actually added accumulated and **subtracted from the reservoir**, so
the law is exact rather than statistical. 0.006 core for the whole set.

`mix_b` is measured, not guessed: the standard deviation of `10 log₁₀|X|²` inside a band is
**11.0–11.5 dB for a pure continuum, 12–14 for an equal mixture, 15–18 for modes 10 dB over a
continuum and 29–52 for modes alone** (gap-density's own references on the same spectra), and
the pieces measure **15–20 dB (open hat), 18–27 (ride), 14–34 (crashes)**. That is one number
per band per piece, 27 per piece, with a measured estimator — and `mix_b = 1` everywhere is
the all-modal null.

### 5.4 The glide

One scalar per piece, on the modes under 400 Hz only:

```
omega_i(t) = omega_i,0 * sqrt(1 + beta * E_plate(t) / E_0),   f_i < 400 Hz
```

re-poled once per control step (≈20 modes on the ride, 6 and 15 on the crashes, **0 on the
hat**), which is 0.000025 GFLOP/s — nothing. `beta = 0` is bit-identical. Values: the right
crash +4 cents soft to +20…+128 hard, relaxing over 0.6–1.5 s, which `E(t)`'s own decay
gives; the **left crash 0 until its sign is resolved** (crash-data could not order it,
verify-data reproduced its negative, unordered traces); the ride and hat **0** (±1.5 cents
between the softest and hardest take).

The reconciliation that justifies the 400 Hz cut: nonlinear-methods said a real cymbal barely
glides and crash-data measured +128 cents. Both are true — `Γ_l → 0` describes a mode in
steady oscillation while crash-data measured a transient relaxing over 0.6–1.5 s — and the
glide is confined to the **low partials of a hard crash stroke in the first few hundred
milliseconds**, absent on the ride and the hat, and absent everywhere after ≈0.5 s. A model
that glides uniformly on every partial is wrong; one with no glide at all misses one measured
crash feature.

---

## 6. Cost

Measured throughput on this machine, one thread (gap-methods): f32 gemm peak 45.5 GMAC/s,
16.8 at transform size, **4.8–18.9 GMAC/s for K × 1500 matvecs** — so 9.6–37.8 GFLOP/s for
work of this shape. The shipped f32 phasor voice's own anchor is 0.729 ns a mode-sample. Both
routes are reported; neither is a guess, and no build was run.

### 6.1 Per piece and for the groove, at 48 kHz

| | modes | OS | ops a sample | **core** |
|---|---|---|---|---|
| hat top, two lanes | 901 | 1 | 14 flop/mode | 0.063 |
| hat bottom | 739 | 1 | 14 | 0.052 |
| the clutch's ring, K = 16, modes under 3 kHz, every sample | 307 × 16 | 1 | 4 MAC/point/mode | 0.098 |
| **the hi-hat whole** | 1 640 | | | **0.213** |
| ride | 1 399 | 1 | 14 | 0.098 |
| crash left | 1 567 | 1 | 14 | 0.110 |
| crash right | 1 324 | 1 | 14 | 0.093 |
| the stick contacts, 8 strokes/s, OS 16, 100–300 µs | all | 16 | | 0.0016–0.0048 |
| the cascade, 27 bands × 2 lanes | | 1 | 3 flop/band | 0.0008 |
| the flux into the modes, per 16-sample step | 5 930 | 1/16 | 3 | 0.0056 |
| the glide (41 modes under 400 Hz), per step | 41 | 1/16 | 20 | 0.0003 |
| the cull, per 64 samples | 5 930 | 1/64 | 2 | 0.0009 |
| **the whole set, four plates ringing at once** | **5 930** | | | **0.52 core** (0.26 at the shipped anchor; the flop count's own range is 0.13–0.52) |

**A groove costs the same.** This is the structural fact that makes a physically modelled
cymbal affordable, and it inverts the usual expectation: a physical model costs **per plate,
not per stroke**. One plate struck repeatedly is one state re-excited. A sampled ride on
eighths at 120 bpm with a 13 s T60 needs **190 overlapping voices**; the modelled one needs
**one system**, whatever the density. So a hat, a ride and two crashes ringing together is
the figure above, and a busier groove is the same figure.

At the other rates: 0.83–1.04 core at 96 kHz and 1.66–2.08 at 192 kHz for the bank — and
**the mode count and the oversampling do not change with the rate**, because the resonator is
exact and the top of the bank is 16 kHz, not Nyquist. Only the contact wants the higher
internal rate, and it is already paying for it.

For comparison, the drums' own kernel on the same budget: **1.85 core at OS 1 and 3.70 at
OS 2**, at 48 kHz, linear, before any nonlinearity — 7.4 and 14.8 at 96 kHz. That is the
whole argument for decision 2.

### 6.2 What I would drop first, in order

1. **The clutch's point count: 16 → 4.** 0.098 → 0.025 core, the single largest saving in the
   set (19 % of the total), and it costs the semi-open rattle's texture rather than any
   level or decay. Judge blind on the semi-open articulation alone.
2. **The top band: 16 → 12 kHz.** 5 930 → 4 447 modes, 0.415 → 0.311 core. It costs **3–5 %
   of the hat's and left crash's late energy** and 4–7 % of every piece's attack. Audible on a
   hat, probably not on a ride.
3. **The cull's masking threshold**, 45 dB under the band's loudest, down to 35. Free in code,
   and the only cut whose price is not predictable from the band energies — it must be set by
   ABX.
4. **The ride's 10–16 kHz as a pure statistical band** (no modes at all). The resolution gate
   says it must be anyway: its modal bandwidth there, `2.198/T60` = 1.08–1.38 Hz, exceeds the
   best resolution a 10 s file gives, and it holds 0.3 % of the late energy.
5. **Never**: 8 kHz. It throws away 10–28 % of every piece's attack and 15–18 % of the hat's
   and left crash's *tail*, and the hat's loudest third octave is 10 kHz.

The economy tier's shape is therefore 12 kHz + K = 4 + a 35 dB cull ≈ **0.24 core**, under
half the quality tier, and it is accepted only if a blind ABX against the quality tier cannot
tell them apart. The quality tier stays in the build as the truth it is judged by.

### 6.3 Memory

The shape table is the only thing worth sizing. For a plate the contact disc barely grows —
a bronze Hertz contact's radius goes 0.8–1.1 mm against the kick's 3 mm `r_c0`, so the
spatial low-pass `2J₁(k r_c)/(k r_c)` cuts far above 16 kHz — so **`DISCS` can be 4–8 for a
plate instead of the drum's 24**. With 4 zones × 3 lands × 8 discs × 1 400 modes in f32 that
is **537 kB a plate, 2.7 MB for five**, against 1.6 MB a plate at `DISCS 24`. The banks
themselves are ~10 f32 arrays × 1 400 = 56 kB a plate. Nothing here is a constraint, but the
`DISCS` choice is worth stating because it is free.
---

## 7. Identification: one pipeline, four plates

One method, run four times with different inputs. `tools/tympanum-phys/plate.py` is the
model (the Python twin of the Rust voice, as `head.py` is the drum's); `ident_plate.py` runs
the stages; `emit_plate.py` writes the Rust data file. What is **fitted** and what is
**derived** is marked at every stage, because the owner's direction is that real physical
parameters are the point.

| stage | what it does | fitted or derived | the expected residual |
|---|---|---|---|
| **0. the file** | de-fade `g(t) = min(1, (T−t)/0.225T)`, stop at **0.9325 T**; de-noise nothing; take `t = 0` at the file's first sample | — | the fade is confirmed to **0.36–0.51 dB** rms against three rival shapes losing by 1.6–16 dB. Nothing survives without it |
| **1. the geometry** | diameter and mass → `S`, `h̄`, `h_harm`, `D`, `Z`, `f_c`, `dN/df` | **two inputs**, everything derived; `E` fitted from the ladder with `h` fixed by the mass | the two routes to `h` agree to ≈10 % (mass 1.05–1.22 mm against density 0.94–1.16 on the ride). The **diameter cannot be found in the sound and that is provable**: `dN/df = S²ρC/2m` and `f ∝ λKm/(ρ·1.04πa⁴)` both depend on `a⁴/m`, so they are one measurement, and Paiste's own weights scale as `m ∝ a³·⁰–³·⁵`, which moves the predicted density only 5–11 % per 2 inches against a ±26 % measurement |
| **2. the ladder** | the free-edge eigenvalues `λ(n,s)` × one scale `K` per plate, from verify-theory's exact-rational table | **derived**, one scalar fitted | the ratio set `1 : 1.723 : 2.327 : 3.898 : 4.091 : 6.283 : 6.698 : 7.318 : 8.896 : 10.057` is exact and diameter- and thickness-independent, so one scale gives every partial. ≤0.005 % against plate-physics's independent solver, ≤0.34 % against Leissa SP-160 |
| **3. the named lines** | pinned where they survive two disjoint windows **and** reappear in ≥2 other takes with a sliding chance control ≤0.15 | **measured** | hat **~60** lines (only four under 1.5 kHz: 94.8, 561.9, 749.9, 1194.9 Hz); ride **~157** (tip) / 128 (rest), 20 under 1.5 kHz including **251.3 Hz**, which is ride-data's published 251.0 found again by an unrelated method; crash L **~40**, crash R **~17**. That is **4–13 % of the budget**, so the rest is generated |
| **4. the lattice** | the remaining modes from the density law: a **jittered lattice**, ±40 % of the mean spacing, every `m ≥ 1` mode a **split pair 0.2–0.9 Hz apart** | **derived**, seeded from the piece's id | not Poisson: the measured gap distributions have sd/mean well under 1 and **zero gaps under 0.5 Hz in 40 of 40 band cells**. A Poisson draw at 97/kHz would put 36–40 % of modes within 1 Hz of a neighbour, which the data excludes. The splitting is already inside the Weyl count, so a split pair adds no mode. Without the splits the hum is dead: measured beat depth 3.7–8.5 dB (ride), 21 dB (hat), rate 0.2–0.9 Hz |
| **5. the loss law** | Schroeder T30 per third octave, the band's own noise subtracted, truncated 10 dB over it; then one curve on log frequency through `interp_loss`, **per piece** | **measured**, per band | **two laws, not one.** Open hat `T60 = 8.6 (f/200)^−0.072 s` (1.4 : 1 over six octaves, flat); ride `1/T60 = 0.0671 + 2.342e−7 f^1.54` up to **10 kHz only** (it over-predicts 16 kHz by 2.2×: 1.30 s against a measured 0.60). At 16 kHz the hat rings **ten times** longer than the ride. Per-mode scatter **±40 %** about the band law (measured p10–p90 spans a factor 2.0–2.6). Cut the ride's law at 10 kHz and fit the top two bands or the sizzle rings twice too long — the most audible possible error in a ride |
| **6. the modal share** | `mix_b` from the sd of `10 log₁₀\|X\|²` per band against its own references | **measured** | hat 15–20 dB, ride 18–27, crashes 14–34, against 11.0–11.5 for a pure continuum and 29–52 for modes alone |
| **7. the zones** | the mode shapes at each strike radius, the radii triangulated | **derived** | the measured zone weights must come out: bell **+13 to +18 dB** at 198–300 Hz and 1.6–5 kHz over 0–20 ms; the shank's 79–250 Hz **+20 to +34 dB** from 20 ms on; `Ride_rest`'s **−9 dB** at 200–800 Hz with 1.3–1.5× the ring, as a *prediction* |
| **8. the contact** | wood-on-bronze Hertz: `k = (4/3)E*√R`, `α = 3/2`; the velocity ladder from the **impulse** | **derived**, one absolute anchor open | the measured band-energy ladders are monotone at r = 0.91–0.99 and agree across five microphones to ±5–20 %. The attack's tilt must rise **+0.09 to +0.26 dB/octave per dB**. The width inversion is forbidden (§2.4) |
| **9. the field and the cascade** | `τ_b` from the band T60s; `c_b` by least squares on the dB residual over 15–400 ms, p = 1; the ceiling exponent fixed at 0.5556, `f_ref` fitted | `τ_b` measured, `c_b` fitted (23 a piece) | **3.17–3.79 dB** over 23 bands × 10 takes × 15–400 ms is what the published fit achieves, against 6.15–7.82 for damping alone |
| **10. the gains** | **one gain a microphone, fitted on the bands above 630 Hz only** | fitted | this replaces `cells.py`'s 35–200 Hz anchor and it matters: one gain holds to **0.6–1.5 dB above 2 kHz** and leaks **2–5 dB below 1 kHz** *with a drift of −0.12 to −0.48 dB per dB of stroke*, because those bands are bleed, stand and room. A judge that sets its gain on the low end mis-scores soft strokes by several decibels |
| **11. the judge** | `pair.py --plate` (stretches to 8 s, bands to 16 kHz), then `cells.py`, then the field | — | §7.1 |

### 7.1 The expected error per piece, in the judge's own terms

The bar, corrected by verify-data: above 630 Hz neighbouring takes of nearly equal level
differ by only **0.95–1.48 dB** rms a third octave (hat 1.41 / 0.95 / 1.01, ride 1.11,
crashes 1.48 / 1.38). Below 160 Hz they differ by 2.6–6.8 dB and **that movement is bleed and
the stand, not the cymbal**, so those bands come out of the gain fit and out of the score. So
"2–3 dB per band is within the recordings' scatter" was too lenient by a factor two.

| piece | bar above 630 Hz | what I expect | where the error will sit |
|---|---|---|---|
| **ride, bow, linear** (below the threshold) | 1.5 dB | **1.5–2.5 dB** | the top two octaves, where the published law is refuted and must be refitted; and the 157 named lines' own excitation spread |
| **ride, bell** | 2.4 dB | **1.2–2.0 dB** | the easiest win in the set: 99 % modal, residual 0.011, and the bell's T60s are the tip's |
| **ride, hard** (above the threshold) | 1.5 dB | **2.0–3.0 dB** | the swell's timing (75–370 ms) and the 2 kHz band's share between plate and room |
| **ride, edge** | 3.5 dB | **2.5–4.0 dB** | `Ride_rest` is a prediction, not a fit; three takes only |
| **crash left** | 2.0–2.4 dB | **2.5–3.5 dB** | the published cascade fit's own floor is 3.79 dB; the contact plus the ceiling should take some of that back, and 15–400 ms is where it lives |
| **crash right** | 2.0–2.4 dB | **2.2–3.2 dB** | the 602's fit floor is 3.17 dB and it is nearly linear, so most of the error is the linear plate's |
| **open hat** | 1.5 dB | **1.5–2.5 dB** | the flat T30 is the best-measured decay in the corpus (73–81 dB of fall at 16 kHz) |
| **semi-open hat** | 1.5 dB | **2.0–3.0 dB** | the frequency-shaped contact resistance, fitted on three anchors |
| **closed hat** | 1.5 dB | **2.5–4.0 dB** | its own take-to-take D30 scatter is **1.8× between neighbouring takes of the same loudness**, which is the floor; and its structure is noise, so only the per-band energy and decay are judged |
| **chick** | 1.5 dB | **2.5–4.0 dB** | six takes, a 7 ms rise nobody has modelled, and the pre-knock fitted on the overheads |

Two measurement rules the pipeline must carry, both learned the hard way by the gap
experiments. **Never validate a partial detector below the density you then claim** —
hihat-data's estimator was self-tested at 40/kHz and used to claim 300, and on decaying noise
containing no partials at all, at the hat's own 75 dB signal-to-floor ratio, it reports
**356/kHz**, every one spurious. And **use a window whose side lobes are below the material's
floor**: Hann (−31 dB) recovered 278 ± 12 per kHz from a 50/kHz bank where
Blackman-Harris (−92 dB) returns 50 ± 3 — a factor **5.6** from the window alone.

---

## 8. Tests first

Written before the DSP, as the house rules ask. Thresholds are stated; everything with a
number is from a report.

### Nulls — bit-exact, tolerance 0

| | test | what it holds |
|---|---|---|
| T-1 | `c_b = 0` for every band | the render equals the linear plate's, to the bit (the plan's own cascade null) |
| T-2 | `beta = 0` | bit-identical: the glide touches no sample |
| T-3 | `R_grab = 0`, and a choke that never arrives | bit-identical |
| T-4 | **the pedal at full open** | the two plates rendered alone and summed are bit-identical to the hat's render: no contact is ever evaluated |
| T-5 | `mix_b = 1` everywhere | the field's noise contributes exactly nothing |
| T-6 | `sympathy = 0` | each plate alone, to the bit (the drums' existing law, extended to the plates) |
| T-7 | `ratio = 1, ring = 1` | `voice()` reproduces the stored poles bit for bit |
| T-8 | `model` 1 and 2 | render the same bits with the plates in the build. **No golden hash moves**: no golden holds Tympanum's modelled kits, and Pulsus's own goldens are model 1/2/v14 kits whose pads have `measured == 0`, so they never reach either bank. `DSP_VERSION` still gains a row |

### The bits, however they are cut

| | test | threshold |
|---|---|---|
| T-9 | chunks of 1, 7, 64, 480, 4 096 and random | identical, tolerance **0** — the plate counts its own clock as the drums' bank does, so who answers a stretch is settled at `phase == 0` from the whole previous stretch, never from where a call ends |
| T-10 | offline = real time; parallel = serial | identical |
| T-11 | Windows, Linux, macOS | identical. `cantus_dsp::math` only (clippy `disallowed-methods` enforces it); every draw from a count and a salt |
| T-12 | **the rendered T60 against the specified** | within **2 %** per third octave. This is the f32-pole test: 13 s of ring is 624 000 steps and f32 rounding gives ≈0.33 dB of decay drift = a 0.55 % T60 error. If it fails, the poles go to f64 |
| T-13 | `rt_memory` over a model 7 kit's render | zero allocation, zero lock, zero I/O; every loop bounded (the contact is one division, the clutch `K` points, the cascade 27 bands) |

### Energy, and the tests that catch a wrong nonlinearity

| | test | threshold |
|---|---|---|
| T-14 | **passivity, on the net over a stretch** | once every contact has left, the total (modal + reservoirs + glide potential) never rises over a 64-sample stretch. **Not frame to frame**: the real cymbal fails frame-to-frame monotonicity by 0.25–0.57 dB because near-degenerate modes beat, and 0.17–0.47 dB of that occurs after 40 ms, far outside any filter ring-up |
| T-15 | the cascade's bookkeeping | `Σ_b (Φ_{b−1} − Φ_b) = −Φ_last` to 1e−12, and the energy injected into the modes equals the energy removed from the reservoir to 1e−12 (which is why the injection accumulates what it added rather than trusting a random draw) |
| T-16 | **the gradient test**, if any quadratised nonlinearity is ever used | `‖f1(q,ψ) − ∇_q V(q)‖ / ‖∇_q V‖ < 1e−6` at random states. **This is the test that earns its place in the ADR**: gap-methods showed that the SAV energy identity is conserved to 4e−12 with the coupling tensor **scaled by 1.7 and with it switched off entirely**, while ×1.7 moves the 315 Hz band by **+17.7 dB** — and determinism, golden hashes, null tests and block-size independence are all blind to it |
| T-17 | the auxiliary variable's drift, same condition | `< 2 %` over a 10 s ring (measured 0.47 % with a correct tensor against 67.4 % at ×1.7 — a 50–130× separation) |

### The pedal

| | test | threshold |
|---|---|---|
| T-18 | **continuity**: CC4 swept 0 → 127 in 128 steps | T30 at 8 kHz moves monotonically with **no step**, and the rendered third-octave spectrum between adjacent CC values differs by **< 0.5 dB** in every band. The three anchors must be hit within 15 %: T30 at 4 kHz **0.33 / 1.82 / 7.45 s** (closed / semi-open / open, a 1 : 5.5 : 22.6 span) and at 99 Hz **0.33 / 3.18 / 8.82 s** |
| T-19 | **the level law's sign, from one mechanism** | the closed state must give `dR/dx` **negative** (−2.4 to −2.7 dB/s per dB at 250 Hz–1 kHz, −2.0 to −3.1 at 1.5–6.5 kHz, −3.6 to −4.3 at 8–16 kHz) and the semi-open and open states **positive** (+0.4 to +1.0), **with no coefficient changed between them**. If both signs do not come out of the contact area alone, the mechanism is wrong |
| T-20 | **gap-speed's four numbers, no listener needed** | over a 21 dB ladder on the closed hat: broadband 100–200 ms **1.5–1.6 dB/dB**; 0–10 ms **1.0–1.2**; **every** band ≥ 1.0 at 100–200 ms (a cascade would push one below); `d(dL/dx)/dt = +2.1 to +2.9` per second |
| T-21 | the chick | D30 **0.24 s** (not the published 0.15), a **falling** first-3 ms tilt (−3.2 to −3.9 dB/octave), a close-microphone rise of ≈7 ms, and growth weighted to the low end (+18 dB at 39 Hz against +3.8 at 4 kHz over a 10.4 dB span) |

### The level law and the spectrum

| | test | threshold |
|---|---|---|
| T-22 | 17 velocities through the engine's render | monotone on three seeds, each step within **±1.5 dB**; and the per-band span matching the measured growth (closed hat 21.9 / 16.9 / 23.1 / 26.6 / 23.9 / 23.9 / 26.0 / 28.7 dB at 125 Hz–16 kHz over a 24.9 dB energy span; left crash 13.6 → 35.8; right crash 10.4 → 20.0) |
| T-23 | the judge, `pair.py --plate` | the per-piece figures of §7.1 |
| T-24 | stroke to stroke | **≈1 dB above 630 Hz and nothing below 160 Hz**: the model must *not* randomise its own low end by several decibels, because the measured 2.6–6.8 dB there is bleed and the stand. Per-partial excitation spread sd **8.4 dB**; partial frequencies fixed to **±1.5 cents** |
| T-25 | the ride's threshold | the tilt at 300–400 ms flips by 6 dB (close) / 8 dB (OH_R) between the equivalents of takes 12 and 13, and the swell peaks **75–370 ms** after the contact |
| T-26 | the crash's ceiling | f95 at **20 ms** (never a crossing time) regressed over the ladder gives **+0.057 ± 0.01 dec/dB** on the Giant Beat and **≈0** on the 602 |

### Outside sources — the physics against published numbers, never only our own fit

| | test | the source |
|---|---|---|
| T-27 | the free-edge eigenvalue ladder | **Leissa SP-160** (≤0.34 %), and the exact ratio set, both independent of our solver |
| T-28 | the alloys and the masses | **Paiste's own series pages** (602 = CuSn20 → ρ 8573; Giant Beat = CuSn8 → ρ 8801) and the catalogue's own size list (**602 Medium Hi-Hat is 14 or 15 inch only**; no Giant Beat crash below 18 inch); cymbal.wiki masses with their n (824 g n=15, 1005 g n=15, 1532 g n=3, 1314 g n=20) |
| T-29 | the Hertz contact | the closed forms `x_max = (5mv²/4k)^0.4`, `t_c = 2.9432 x_max/v`, `FWHM/t_c = 0.549`, and `t_−6dB ≈ (0.9–1.25) m/Z` |
| T-30 | the choke | a hand's mechanical resistance, **10–100 N·s/m**, against the 58 / 87 / 121 N·s/m a 50 ms T60 needs at the rim |
| T-31 | the arrest exponent | `2/(3+β) = 0.556` at β = 0.6, a wave-turbulence result, against the measured +0.0566 dec/dB |
| T-32 | the Weyl density against the mass | two independent routes to `h` agreeing to ≈10 % |

### End to end, through `CantusApp::assemble`

| | test | threshold |
|---|---|---|
| T-33 | a new Tympanum at `model` 3 | every cymbal pad of **both** kits sounds; CC4 moves the hat; the ride's three articulations differ from each other; a note-off chokes the crash; live = offline at blocks 512 and 333 |
| T-34 | the flatness gate | crash 4–12 kHz over 0.15–0.40 s **> 0.03**, closed hat over 2.01–2.13 s **> 0.15** — and the *target* is DRSKit's own **0.12–0.24**, not the gate. (The 0.1 in that test is the crash tail's **L/R correlation**, which must stay **> 0.1** with the side lane live) |
| T-35 | **the mono-microphone test** | the hi-hat's own close microphone (a mono channel) receives the plate: assert its lane is not silent. **This is the test that would have caught the side-lane bug**, and nothing in the suite does today |
| T-36 | the two flipping assertions | `tympanum_e2e.rs`: "the closed hat under model 3 plays model 2's" and "the crash at model 3 == model 1" must become inequalities, piece by piece as each delivery lands |
| T-37 | `inst_contract`, already live | its six random specs already draw `model` from 1–3, so a plate is under split invariance at blocks of 1/7/4096/random and under "rest within 60 s with a heavy chord striking every cymbal at once" **the day it exists** — not when model 3 becomes the default |
| T-38 | rest | the whole kit at rest inside 600 blocks of 4 800 (60 s) |
| T-39 | the law test's shape | copy `pulsus_struck_kit_tests.rs`'s own: the first-80 ms RMS within 1.5 dB of the measured generation's at each of the 17 `LAW_VELS` and strictly growing, for tables **[1, 2, 3]** added to [4, 5, 6, 7, 8]. **A `table % 16` lookup for the jazz kit is ruled out**: 22 % 16 = 6 = tom 1, which breaks two existing assertions |

### The paperwork

| | test | threshold |
|---|---|---|
| T-40 | schema | **90 needs no bump** while the plate only replaces tables 1/2/3 under the existing `model` 3 — it stores nothing. A bump is forced by the *player's* parameters (diameter, thickness, bell, the hat's gap) or by `openness` becoming automatable: then a migration even if it writes nothing, a new `fixtures/vN.cantus`, and every old fixture must keep loading |
| T-41 | locales | `tympanum.model_7` and `model_7_tip` (line 269–270 of **both** files, which are line-for-line parallel) say "the other pieces play model 6" and must be rewritten; every new control in both locales; the i18n test requires every English key in Spanish |
| T-42 | undo | any new command gets arms in `undo_invariants.rs` and a `cmd.*` string; the model switch is already covered |
| T-43 | the cost | `full_kit_cost` for model 7 timed **beside** model 5 in the same run — a ratio, never fixed milliseconds. **And the one measurement this phase is missing**: `full_kit_cost` has never run at `measured_gen 7`, so every published per-piece figure is generation 5. Two lines of test code, and every number in §6 firms up or moves by a known factor |

---

## 9. Files

### New

| file | purpose | lines |
|---|---|---|
| `crates/cantus-dsp/src/pulsus_struck_plate.rs` | `PlateSpec`, `Plate`: the bank, the two observation weights, the zone shape table, the stick contact, the choke, the glide, the cull, the cascade hook | ~620 |
| `crates/cantus-dsp/src/pulsus_struck_clutch.rs` | the hat's two plates and the contact ring: the live gap from one displacement, the arc geometry, the plate-on-plate mobility, the chick, the pre-knock | ~240 |
| `crates/cantus-dsp/src/pulsus_struck_plate_tests.rs` | T-1…T-21 at the unit level | ~520 |
| `crates/cantus-dsp/src/pulsus_struck_hat_data.rs` | the hi-hat's two plates, identified | ~230 |
| `crates/cantus-dsp/src/pulsus_struck_ride_data.rs` | the ride, with its four zones | ~210 |
| `crates/cantus-dsp/src/pulsus_struck_crashl_data.rs` | the Giant Beat | ~200 |
| `crates/cantus-dsp/src/pulsus_struck_crashr_data.rs` | the 602 thin | ~200 |
| `docs/adr/0169-tympanum-the-struck-plate.md` | the decision: one plate voice, the exact resonator, the generated mode set, the cascade's home, the two lanes, and **the two tests that stand between a right nonlinearity and a 17.7 dB error** | ~140 |
| `tools/tympanum-phys/plate.py` | the model's Python twin (as `head.py` is the drum's) | ~400 |
| `tools/tympanum-phys/ident_plate.py` | stages 0–10 of §7 | ~450 |
| `tools/tympanum-phys/emit_plate.py` | the Rust data file | ~220 |
| `tools/tympanum-phys/zone_fit.py` | the zone weights against the measured per-zone band lifts | ~160 |

The data files stay at ~200 lines because **the mode set is generated in `Plate::new`** from
the law plus the pinned lines rather than tabulated — 1 400 lines of `(f, T60, weight, split)`
per plate would be 5 600 lines of generated Rust and would make every re-fit a large diff.
The generator uses `cantus_dsp::math` and a seeded hash, so it is deterministic and the same
on every machine; a test pins its output (a hash of the built ladder) so a change is visible.

### Existing, touched — and what I would do if an owner says no

| file | what I need | if refused |
|---|---|---|
| `pulsus_struck.rs` (**the drum's own file, another owner**) | **nothing.** `struck::plate` is a sibling of `struck::kit` and a descendant of `struck`, so Rust's privacy rule gives it `interp_loss`, `dot`, `LET_GO`, `DISCS`, `LANDS` and the `field`/`bessel`/`uneven` submodules with no edit at all | — |
| `pulsus_struck_kit.rs` (the kit's file) | **four edits, ~80 lines.** (a) `enum Voice { Drum(Drum), Plate(Plate) }` with nine delegating arms — `new`, `voice`, `strike_at`, `active`, `wake`, `render_among`, `render_mix`, `reset`, `clone`; (b) `Strike` grows `openness: f32` and `foot: bool`; (c) `Piece` grows `lane_s: Vec<f32>` and the render emits `left = main + side`, `right = main − side`, a drum's path byte for byte today's; (d) **`APART` and `HEARS` widen from `[5]` and every `.min(4)` goes** — otherwise a plate silently inherits Floor 2's distances and `hears[4] = 0.0`, and the plates would appear not to answer the other pieces | (d) is not optional; (c) is not optional (§2.5). If the file is locked, the plates get their own `plate::kit::Bank` beside the drums' and the two are summed — +260 lines and two clocks to keep in step, which is worse |
| `pulsus_struck_field.rs` (**shared with the drums**) | **two generalisations, ~40 lines.** (i) a **second uncorrelated noise draw** — today one `white` sample feeds both microphone shares, and a plate's two lanes must be decorrelated: one more `u32` and one more `Third` a band; (ii) the **cascade as a fourth feed** in `tick`, three flops a band. Both are additive and both are null at zero | a `pulsus_struck_plate_field.rs` copy, +190 lines, duplicating a module I would rather share — and then the drums never get the cascade if they ever want it |
| `pulsus.rs` | **5 lines**: the two new `Strike` fields (`ctx.openness` and `s.measured & MEASURED_FOOT != 0` are already computed at the call site), dropping the `MEASURED_FOOT == 0` guard that blocks a foot hit before `strike_struck`, and routing `controller`/`note_off` to the struck bank's `pedal(d)` and `grab(R)` | the hat has no pedal and the cymbals no choke; not shippable |
| `crates/cantus-ui/tests/tympanum_e2e.rs` | the two assertions flip per delivery (T-36); **T-35 added** (the mono-microphone test) | — |
| `pulsus_struck_kit_tests.rs` | tables 1, 2, 3 added to the law test's list and to the chunk and rest tests | — |
| `crates/cantus-ui/locales/areas/tympanum.{en,es}.txt` | lines 269–270 rewritten in both; the two dead openness stops (`open.tight`, `open.half`) either wired to real articulations or removed with their keys | — |
| `crates/cantus-core/src/inst/tympanum_voicing.rs` | the ride's `"edge"` articulation must stop resolving to `zone 0.0` (the bow) — it is a distinct zone, 265 mm from the bell | the ride ships with two zones instead of four |
| `docs/round43/tympanum.md`, `docs/STATUS.md` | the round's log and the handoff | — |

Two things worth saying plainly about the blast radius. **`room_send` gives a struck piece
0.15 instead of 0.6**, because it is keyed on the pad's `model == 5` and a modelled kit's pads
stay model 5 — so a struck plate inherits a recording's room share although it carries no
room. The drums already live with this; for the plates it should be a deliberate choice, and
it is one line. And the `measured[p]` flag is what puts a cymbal down the mono-microphone
branch at all, so it cannot simply be cleared for model 7 without changing the measured
voice's own paths.

---

## 10. Deliveries, in order

The order is chosen so that **the engine is proved on the most linear, best-measured plate
before any nonlinearity exists**. Each delivery leaves
`F:\projects\cantus-work\listen\tympanum-r43\eN\` with `escuchar.html`, the ABX zip and the
element page, as the plan requires; "done" is **fewer than 12 of 16 right**.

| | what it is | what the owner hears | its tests | gate | days |
|---|---|---|---|---|---|
| **E1** | **the ride's bow, linear.** One plate, one zone, the exact resonator, the stick contact, both lanes, the bank wiring, the e2e path | a soft ride tip beside DRSKit's `Ride_tip` takes 02–08 (all below the nonlinear threshold), pp / mf, and the same stroke in the Ride mic, the overheads and the mono room | T-1…T-14, T-22, T-27…T-29, T-32…T-35, T-37…T-39, T-43. **T-35 first**: a plate that is silent in its own close microphone fails before anything else is judged | `pair.py --plate` **≤ 2.5 dB** above 630 Hz over the four early stretches; the rendered T60 within 2 % of the law; ABX on a soft ride tip **< 12/16** | 4 |
| **E2** | **the ride whole: four zones, the choke, the re-strike** | a bell ping, a bow, a shank, an edge; a hand on the rim; eight strokes at 200 ms against one | T-23, T-30; the zone weights of §7 stage 7 | the bell **≤ 2.0 dB** and ABX **< 12/16** (99 % modal, the easiest win); and **`Ride_rest`'s −9 dB at 200–800 Hz with 1.3–1.5× the ring must come out as a prediction**, not a fit; eight strokes at 200 ms never lose level against one, on three seeds | 3 |
| **E3** | **the cascade and the arrest ceiling**, on the ride first — its threshold is the sharpest measurement in the corpus | a soft ride against a hard one: the swell appearing at the threshold and not by interpolation | T-1 again (the null must still hold), T-14, T-15, T-25; and the fine structure must survive the pumping (the matched-comb statistic against the linear render) | the tilt flip of **6 dB** (close) / 8 dB (OH_R) in the right place on the ladder; the swell peaking **75–370 ms** after the contact; ABX on a hard ride **< 12/16** | 4 |
| **E4** | **the two crashes from one voice, two data files** | soft = dark, hard = a wash, and the 602 barely moving between them; both crashes beside DRSKit at pp, mf, ff | T-26, T-23, T-14; the glide's null (T-2) and its +20…+128 cents on the 602 only | **≤ 2.4 dB** over 23 bands × the ladder; the ceiling's **+0.057 ± 0.01 dec/dB** on the Giant Beat and ≈0 on the 602; the flatness gate at DRSKit's own 0.12–0.24, not at 0.03; ABX **< 12/16** on each crash separately | 4 |
| **E5** | **the hi-hat: two plates and the clutch.** The pedal continuum, the chick, the pre-knock, the semi-open rattle, the closed state | CC4 swept slowly from shut to open with the stick playing through it; a chick; a semi-open sizzle; a closed hat; the foot alone | T-4 (the open null), T-18…T-21, T-24; and T-20's four numbers, which need no listener | the three T30 anchors within **15 %**; continuity with **no step > 0.5 dB** per band; **T-19's signs from one mechanism with no coefficient changed** — the delivery's real gate; ABX **< 12/16** on each of closed, semi-open, open and the chick | 6 |
| **E6** | **the kit: four plates in a groove.** The cull, the economy tier, the measured cost, the pads of both kits | a full groove with hat, ride and crash ringing together; the quality tier against the economy tier, blind | T-33, T-36, T-38, T-43 with `measured_gen 7` beside 5 in the same run; `grooves.py` on the nine GMD performances | the groove's crest, loudness range and octave balance inside the recorded kits'; the **economy tier indistinguishable** from the quality tier (**< 12/16**) or it is not shipped; rest inside 60 s; the cost **reported**, a gate only for the economy tier | 4 |

**25 days of builder work**, which is two or three builders over one round under the parallel
rules — and the round stays small because the five plates are one feature, not four. The
mid-round integrated review falls after **E3**: by then the engine, the zones and the cascade
are all in the integrated tree and the cross-feature bugs (the lanes, the clock, the pads,
the mic paths) are findable.

One sequencing note that matters. **E1 must not wait for the hi-hat.** The hat is the piece
with two plates, the richest mode budget, the only clutch and the only fitted damping curve;
the ride's bow is one plate, below its own nonlinear threshold, with the best-measured decay
law in the corpus (±16 % from 250 Hz to 10 kHz over 113 points) and 157 nameable lines. If
the engine is wrong, the ride's bow says so in four days.

---

## 11. Risks, each with the experiment that retires it

| | risk | the experiment |
|---|---|---|
| **R-1** | **A generated lattice sounds synthetic** where a real plate's lines cluster. 96 % of the hat's modes and 87 % of the ride's are generated, not measured | Synthesise one ride twice — a pure jittered lattice against the 157 named lines pinned with the lattice between — and compare both with verify-data's **matched-comb z-score** against DRSKit's own fine-structure stability (0.23–0.28), then ABX. No build: `plate.py` renders both. Half a day |
| **R-2** | **The closed hat's 22 : 1 damping will not come out of the contact arc** at any plausible preload, and the hat gains a fitted damper after all | Already half retired here (`mech.py`): the closed state needs **4.2 N·s/m in total at the rim**, 2–24× *less* than a hand, and the semi-open 14 % of it — both physical. What is left is the **frequency slope** (σ_c rises 7.3 → 13.8 /s from 198 Hz to 16 kHz and the closed/semi ratio falls 12.6 → 8.4), which no candidate mechanism predicts with the right sign. The experiment: press a real hi-hat's rim with 100 / 200 / 500 g and read the deflection (verify-theory's priority 4, ten minutes, `docs/beta-checklist.md`), which settles whether the dome restores the stiffness factor; and fit the slope on the three measured states meanwhile |
| **R-3** | **The truncated contact set** (modes under 3 kHz for plate-on-plate) makes the chick too bright and too short | The closed form is known: a bank cut at `f_max` looks to the contact like an added mass `Z/(2π f_max)` — 3.3 g (hat top) and 4.9 g (bottom) at 3 kHz. Integrate the plate-plate contact in `plate.py` with the full bank and with the truncated bank plus that mass, and compare the pulse's −6 dB width and its first-3 ms tilt against the measured 7 ms rise and −3.2 to −3.9 dB/octave. No build, one afternoon |
| **R-4** | **The side lane breaks the e2e L/R correlation gate** (`corr > 0.1` on the crash's tail) | Compute the master-bus correlation from the measured per-band coherence (0.40–0.57 at 500 Hz, 0.17–0.34 above 1 kHz) through the studio kit's own microphone geometry, in Python, **before any Rust is written**. The measured voice already passes with an equally loud side, so the headroom is known |
| **R-5** | **The masking cull is audible** on a ringing ride | Render one ride stroke with all 1 399 modes and with the cull at 35 / 45 / 55 dB under each band's loudest; measure the per-band error over 0–8 s and ABX. This is also how the economy tier's threshold is set |
| **R-6** | **Pumping the modes loses the fine structure** the ride's modal region needs | The matched-comb z-score of a cascaded render against its own linear render (the structure must survive) and against DRSKit. If it does not, the flux goes to the band's noise and `mix_b` carries the loss — a parameter change, not a rewrite |
| **R-7** | **The ride is 18″, not 20″** — ±30 % in impedance (hence contact time and attack brightness) and ±5 % in every frequency. Three weak arrows point at 20″ and 18″ is inside every error bar | Build both as presets and ABX. Cheaper and decisive: **ask DrumGizmo's authors**, who recorded the kit (an owner decision — it names the project to an outside party, so it goes on the beta checklist). And the one acoustic size test that is *not* degenerate: the hat's two plates are scaled copies whose ladder ratio equals `m_bottom/m_top` — **1.220 at 14″ against 1.166 at 15″** — so separating the two interleaved ladders in the open-hat recording settles 14 against 15 inch from the audio alone |
| **R-8** | **The crash's 15–400 ms growth is the room, not the plate**, in which case the cascade's rates shrink and the ceiling must carry more. gap-methods owes this caveat, and Nguyen & Touzé say a tapered cymbal reaches its maximal frequency right after the strike | Re-measure the growth on the **close** microphone alone and on a de-reverberated overhead. The signs are mixed: verify-data showed the close mic swells too at 2 kHz (+6.6 dB, peaking at 167 ms) while the Amb channels add +13 to +17 dB. Half a day on existing envelopes, and it must happen before E4 |
| **R-9** | **The economy tier fails blind**, and the quality tier is too dear for a live kit on the owner's machine | The gate is the experiment. The quality tier stays in the build as the truth, and the ordered drop list of §6.2 gives four steps before anything audible is lost. The hard number: 0.52 core for four plates ringing at once, of which the clutch's K = 16 → 4 alone returns 19 % |
| **R-10** | **The pre-knock is audible on the close microphone**, which the recording cannot settle because its file starts at the contact | Render it at the level the overheads need and measure its close-microphone level against the chick's — expected 45–60 dB down. ABX only if within 30 dB. If it is audible, the knock needs a second emission point per piece, which is another owner's file and a real change |
| **R-11** | **`full_kit_cost` has never run at `measured_gen 7`**, so every cost figure in §6 — and in both code reports — rests on one sentence of the round log divided by a computed mode count | Two lines of test code: run it at gen 7 beside gen 5 **in the same run** (a ratio, never fixed milliseconds). It is the first thing E1 should do after it sounds, and every number here then firms up or moves by a known factor |
| **R-12** | **The hat's closed state is 2.5–4.0 dB** against a 1.5 dB bar, and the owner's ear is the judge, not the number | Its own take-to-take D30 scatter is **1.8× between neighbouring takes of the same loudness**, so the number may be at its floor while the sound is right — or wrong in a way the thirds cannot see. The experiment is verify-data's own owed one: resynthesise a cymbal's cells with a **known** per-band error (0.5, 1, 2, 4 dB, random per band, fixed per trial) and ABX against the recording, to find the error at which detection falls to 75 %. **That number, not the stroke-to-stroke scatter, is the bar the round should be judged against** — and nobody has measured it |
