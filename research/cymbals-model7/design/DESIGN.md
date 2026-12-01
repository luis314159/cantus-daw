# The cymbals of model 7: one plate voice, four instruments

design (the judge), round 43, 2026-11-29. The spine is **design-engine**'s architecture, with
**design-lean**'s two discriminating tests and its per-strike nonlinearity, and
**design-physical**'s azimuthal collapse, arrest exponent and geometry argument grafted on.
Where they fight I decide and say why. Two of design-physical's headline novelties are
**rejected on physical grounds measured here** (§0.3), and one of design-lean's load-bearing
numbers is **corrected by a factor 2** (§0.2).

Every number below is traceable to a named report in `research/cymbals-model7/`, to an agent's
script under `F:\projects\cantus-work\tympanum-r43\cymbals\<agent>\`, or to one of my four
check scripts in `.../cymbals/design/`. Where the verifiers disagree with another report they
win. Where a design disagrees with my own re-measurement I show the number.

---

## 0. The judgment, and the four things it corrects

### 0.1 Where the three designs agree — and that agreement is the design

All three converged, independently, on five things. That convergence is the strongest signal
in the round and it is the spine:

1. **An exact (impulse-invariant) modal resonator, one step a sample, never Verlet.** Reached
   from three directions: Verlet is **+88.5 cents sharp at 16 kHz at OS 2** and unstable at
   OS 1 (verify-theory's corrected figure); at the drums' measured 6.5 ns a mode-step the five
   plates cost **3.56 cores at OS 1 and 7.12 at OS 2, linear** (my check 5), against **0.21**
   for an exact f32 resonator; and a fixed linear recurrence makes block-size independence and
   offline-equals-real-time **bit-exact by construction** rather than to a tolerance.
2. **One voice, parameterised** — `struck::plate::Plate`, a sibling of `struck::kit`, whose
   data file makes it a hat plate, a ride or either crash.
3. **Zones are strike radii through one mode set**, not three tables. ride-data measured the
   strong lines coinciding to ±1 Hz across tip/shank/bell with weights differing up to 18 dB
   and the bell's T60s matching the tip's, with a control that makes it readable (same zone
   soft-to-soft 64–72 %, zone to zone 23–31 %, a different cymbal 0 %).
4. **The hi-hat is one object and one signed gap**, from two free plates through the rattle to
   nearly the whole circumference closed — no crossfade, no table per state. And **the lever
   is the contact DUTY, not the point count**: design-physical reaches this in its own §C
   after its film fails to carry the ladder, which is where design-lean and design-engine start.
5. **The side lane is mandatory, not a refinement.** I verified it at source (§0.4).

### 0.2 The correction: design-lean's Δσ is a factor 2.07 too large

design-lean's §2.1 — the over-damping result its whole contact-ring design turns on — quotes
"the measured closed state allows only Δσ **14.6–27.7 /s**". That is `6.9078/T30`, i.e. **T30
read as T60**: exactly the factor-2 slip verify-theory caught in hihat-data ("15–23 1/s is an
ENERGY rate read off T30 as if it were T60"). From verify-data's own Schroeder T30 ladder, with
`T60 = 2·T30` and `σ = 6.9078/T60` (my check 1):

| | 198 Hz | 794 | 4 000 | 16 000 | range |
|---|---|---|---|---|---|
| σ closed | 7.675 | 10.466 | 10.466 | 14.391 | — |
| σ open | 0.385 | 0.375 | 0.455 | 0.564 | — |
| **Δσ closed (correct)** | **7.29** | **10.09** | **10.01** | **13.83** | **7.3 – 13.8 /s** |
| **Δσ semi-open (correct)** | **0.58** | **1.05** | **1.44** | **1.65** | **0.58 – 1.65 /s** |
| design-lean's quoted value | 15.35 | 20.93 | 20.93 | 28.78 | 14.6 – 27.7 |

Everything downstream moves by 2: the required duty is **1.6–3.1 % at K = 8** (not lean's
3.5–6.6 %) and **0.8–1.5 % at K = 16**; a single rigid rim point over-damps the median band by
**×4.1–7.7** (not ×2), eight points by **×32–62** and sixty-four by **×259–492**. So lean's
*conclusion* survives and in fact strengthens — a rigid ring over-damps by one to two orders of
magnitude, the lever is the duty — while its *numbers* must not be built from.

**design-engine's derivation is exactly right.** Its `mech.py` gives N·R = 4.229 N·s/m (closed,
4 kHz) and 0.606 (semi-open); I reproduce **4.233 and 0.610** independently. Those are the
numbers to build. (One refinement: `<Φ²> = 4F/(Z·dN/df)` with gap-sizes' corrected density
56.3/kHz and Z = 62.3 gives **4.45 /kg** for the hat top, not verify-theory's 4.73, which used
its own 53.2/kHz and Z = 62.0. design-lean's 4.45 is the correct recomputation. The target
N·R rises 6 % to 4.50 and 0.65 N·s/m.)

Also corrected here: the frequency trend of the closed state's **excess** rises **×1.90** from
198 Hz to 16 kHz and the semi-open's **×2.84** (the ratio is convention-independent, so lean's
×1.9 is right), and the closed/semi ratio of the excess falls **12.6 → 8.4** across the band
(design-engine's figure, confirmed).

### 0.3 The rejections: design-physical's squeeze film and air-layer chirp

Both are its headline novelties. Both fail on physics I measured here.

**(a) The squeeze film cannot be the hi-hat's damping — it is 3 to 5 orders out, and in the
wrong regime, and its frequency trend has the wrong sign.** `R = 3πμL⁴/(2g³)` (my check 3):

| patch L | g = 3 µm | 10 µm | 30 µm | 100 µm | 0.3 mm | 1 mm |
|---|---|---|---|---|---|---|
| 5 mm | 1 974 | 53.3 | 1.97 | 0.053 | 0.0020 | 5.3e−5 |
| 10 mm | 3.16e4 | 853 | 31.6 | 0.853 | 0.032 | 8.5e−4 |
| 25 mm | 1.23e6 | 3.33e4 | 1 234 | 33.3 | 1.23 | 0.033 |

The closed hat needs **0.39–0.73 N·s/m per point at K = 8** (§0.2). At the gaps design-physical
uses (3–10 µm) with its patches (10–25 mm) the film delivers **Δσ of 1.5e4 to 5.6e5 /s** where
7.3–13.8 is wanted. And wherever the magnitude is right the formula is void: the squeeze number
`σ_sq = 12μωL²/(p_a g²)` is **2.7 at L = 10 mm, g = 10 µm, 200 Hz** and **599 at g = 3 µm,
4 kHz** — the air is trapped and acts as a *spring*, not a damper. Finally the sign: in the
valid incompressible regime a viscous film is a resistance, so `Δσ = R⟨Φ²⟩/2` is **flat in
frequency** (predicted trend ×1.00 against a measured ×1.90); in the trapped regime its loss
falls as 1/ω (×0.012 over that span). Both are the wrong sign, as is a compliance in series
(1/ω²). design-physical's `d3_film.out` reports `⟨R⟩` only **relative to R₀** — "only the SHAPE
of the law matters" — which is exactly what hides the magnitude failure.

What survives: the *shape* of its two-sign saturating law. But that shape is what a duty
`Q(gap/u_rms)` gives for free, with the right magnitude, by construction. So the film is not
built, and its one real contribution is the reminder that the saturation must be built in.

**(b) The pre-knock is not the air layer's resonance.** `f_film = √(γp_a/(g ρh))/2π` is
arithmetically right (300 Hz at 5 mm, 671 at 1 mm — I reproduce it), and the upward chirp over
the measured window is elegant. But for `γp_a/g` to be a **stiffness** the air must be trapped,
i.e. `σ_sq ≫ 1`. Over the whole 300–1000 Hz band the gap is 0.45–5 mm, and σ_sq at the plate's
own radius (178 mm) is **0.005 at 5 mm, 0.051 at 2 mm, 0.286 at 1 mm, 1.62 at 0.5 mm** (my
check 7): the air vents freely and there is no air spring. Trapping begins at a gap under
~0.2 mm, where `f_film` is already above 1.5 kHz — outside the measured band. design-physical's
own table labels σ_sq < 0.3 "valid", conflating the validity of the *incompressible* assumption
with the existence of a *spring*; under that assumption `γp_a/g` is not a stiffness at all.

**What is built instead** (design-lean's and design-engine's reading, and it answers three
measurements with one source): the pre-knock is the **stand and pedal assembly**, driven by the
footboard's force before the plates touch. The evidence is verify-data's, independent of any
model: the Hihat channel's 49.6 Hz third octave reads **−45.2 dBFS under a semi-open stroke,
−55.5 open, −72.5 closed, but −101.7 under a *ride* stroke and −77.0 under a crash** — so the
50–60 Hz content is *driven by the hat's own stroke* and is an assembly resonance, not a room
mode. Build a two-pole 300–1000 Hz resonance plus the measured 52.1–53.8 Hz line, driven by the
stroke's and the pedal's force, radiated into the shared air and **not** into the hat's close
lane. Its absence from the close microphone's file needs no acoustic hypothesis: that file was
trimmed to the plates' onset, so t < 0 is simply not in it (verify-data states this directly).

### 0.4 The bug, verified at source

A struck plate would be **silent in its own close microphone**. Confirmed line by line in
`F:/projects/daw-r43/tympanum`:

- `crates/cantus-dsp/src/tympanum_model_paths.rs:223-238` — for `ch == 2 && g.width > 0.0 &&
  self.measured[p]` the path takes `side = 1.0` and `pth.main = 0.0`.
- `crates/cantus-dsp/src/pulsus_struck_kit.rs:370-373` — the struck bank writes
  `left.copy_from_slice(&p.lane[..n]); right.copy_from_slice(&p.lane[..n])`: **left == right
  exactly**.
- `crates/cantus-dsp/src/tympanum_model_paths.rs:406-409` — the engine decodes
  `src += 0.5*(x+y)`, `src_s += 0.5*(x-y)`, with the code's own comment: *"A mono voice's side
  is exactly nothing."*

Every cymbal piece carries `width = 0.7` and a model-5 pad sets `measured[p]`, and the studio
kit's Hi-hat mic, Ride mic and Mono Room all have spread 0. So a struck plate would be absent
from all three and from every other piece's close-mic bleed, audible only through the stereo
overheads. **No test in the suite catches it.** A drum is unaffected (`width = 0`, and its two
lanes carry the same number anyway), so the fix is additive and the drums' paths stay
byte-for-byte today's. `APART: [[f32; 5]; 5]` (`:76`) and `HEARS: [f32; 5]` (`:87`) with
`.min(4)` at `:325, :328, :341, :344` must widen too, or a plate silently inherits Floor 2's
distances and `hears[4] = 0.0`.

This is **blocking for L1** and it is the first item of the brief.

### 0.5 The scores

| design | realism | physics | cost | testability | feasibility | risk | verdict |
|---|---|---|---|---|---|---|---|
| design-engine | 8 | 8 | 8 | 9 | 10 | 8 | **the spine** |
| design-lean | 7 | 8 | 9 | 10 | 9 | 8 | the tests and the nonlinearity |
| design-physical | 7 | 7 | 6 | 8 | 5 | 4 | three grafts, two rejections |

---

## 1. The model, piece by piece

### 1.1 What every plate is

One voice, `cantus_dsp::pulsus::struck::plate::Plate`. `struck` is `pub(crate) mod struck`
(`pulsus.rs:67`) with children `bessel/field/kit/uneven/wires` (`pulsus_struck.rs:28-36`), so
`struck::plate` is a **descendant of `struck`** and Rust's privacy rule gives it `LET_GO`
(`:53`), `DISCS` (`:55`), `LANDS` (`:59`), `interp_loss` (`:202`) and `dot` (`:546`) — all
module-private or `pub(crate)` — **with one line added to `pulsus_struck.rs`**
(`pub(crate) mod plate;`) and nothing else. All three designs said "zero edits"; it is one
line, and saying so saves a builder half a day.

```rust
pub(crate) struct Plate {
    n: usize, all: usize,              // live modes, modes built
    zr: Vec<f32>, zi: Vec<f32>,        // the state
    pr: Vec<f32>, pi: Vec<f32>,        // the pole, rounded once from f64
    w:  Vec<f32>, v:  Vec<f32>,        // the two observation weights (main, side)
    hz: Vec<f32>, sig: Vec<f32>,       // for re-poling (voice, glide, choke)
    band: Vec<u8>,                     // which third octave
    an: Vec<f32>, bn: Vec<f32>,        // the bank collapsed into angular harmonics (the ring)
    shape: Vec<f32>,                   // ZONES * LANDS * DISCS * all, f32
    gdisc: Vec<f64>,                   // sum phi^2/m per shape row
    stick: BeaterSpec, on: bool, y: f64, vy: f64, x: f64, force: f64,
    field: field::Field,               // the drum's own band field, two noise draws
    flux: Vec<f32>, mix: Vec<f32>,     // c_b per band; the band's modal share
    ceiling: (f64, f64),               // f_ref, E_ref  (exponent fixed at 0.5556)
    turb: (f64, f64),                  // E_knee, m     (0 = linear, bit-exact null)
    glide: f64, glide_to: usize,       // beta, and the modes under 400 Hz
    grab: f64,                         // R, N s/m, at the rim; 0 = nothing
    ring: Option<ClutchRing>,          // the hi-hat only
    peak: f64, samples: u64, strokes: u32, rng: u32,
}
```

Allocated by `Plate::new` with the kit. A strike, a pedal move, a choke and a render allocate
nothing, lock nothing and iterate a bounded number of times.

### 1.2 The bank, as it will be coded

```
built offline, f64, rounded once into f32:
    omega_d = sqrt(omega_i^2 - sigma_i^2)
    a  = exp(-sigma_i/fs);   pr[i] = a*cos(omega_d/fs);   pi[i] = a*sin(omega_d/fs)

per mode i, once per output sample:
    zr' = pr[i]*zr[i] - pi[i]*zi[i] + g[i]*F        (4 mul, 3 add)
    zi' = pi[i]*zr[i] + pr[i]*zi[i]                 (2 mul, 1 add)
    main += w[i]*zr'                                (1 fma)
    side += v[i]*zr'                                (1 fma)
```

> **Amended in code, 2026-12-01.** `g*F` goes into **`zi`**, not `zr`. Fed into the real
> part the lane answers an impulse with `g a^n cos(n theta)` where the mode answers with a
> sine: in quadrature, so `sqrt(2)` of the peak away from the continuous mode at every
> frequency (measured 1.412-1.420, +3.0 dB, flat 79 Hz to 11.2 kHz), and every mode starts
> at full amplitude on the first sample of force instead of rising over its own first
> quarter period - on a 167-mode plate, +5.5 dB over the whole plate's peak. The imaginary
> feed is the impulse-invariant one and is a flop cheaper.
> `pulsus_struck_plate_bank_tests.rs::the_force_lane_is_the_impulse_invariant_one`.

**14 flop a ringing mode with both lanes**, 10 when no force feeds it. Zero frequency error at
any ω below Nyquist at any sample rate, so **96 and 192 kHz carry the same mode count and the
same one step a sample**; only the contact wants a higher internal rate. `voice(ratio, ring)`
scales the stored `hz`/`sig` and re-poles; at 1, 1 the stored poles come back **bit for bit**,
which is what makes the splash a retuned crash for free (table 1 serves five pads of three
kinds — Crash 1 16″ key 49 tune 0, Crash 2 18″ key 57 tune 0, Splash 10″ key 55 tune +10.17
decay 0.556, China 18″ key 52 — so the voice must cover 10″–18″ through `ratio` alone).

**The one price, and the test for it** (design-engine's catch, which nobody else made): f32
poles drift ~6e−8 a step, so over a 13 s ride (624 000 steps) the decay drifts ~0.33 dB = a
**0.55 % T60 error**, deterministic, far inside the 1.0–1.5 dB bar. Test T‑12 measures the
rendered T60 against the specified to 2 %; if it fails the poles go to f64 at about +25 % cost.

### 1.3 The parameters, and the values the measurements give

Two numbers a plate — **diameter and mass** — and everything else derived. gap-sizes' corrected
table (plate-physics's ride and crash masses were 12–30 % low, which moved Z by 29 %):

| | model | d | alt | m (g) | h̄ (mm) | h_harm | ρ | Z (N·s/m) | f_c (kHz) | dN/df (/kHz) | modes < 16 kHz |
|---|---|---|---|---|---|---|---|---|---|---|---|
| hat top | 602 Medium HH | 14″ | 15″ | 824 | 0.931 | 0.875 | 8573 (CuSn20) | 62.3 | 19.3 | 56.3 | **901** |
| hat bottom | 602 Medium HH | 14″ | 15″ | 1005 | 1.135 | 1.067 | 8573 | 92.6 | 15.8 | 46.2 | **739** |
| ride | 602 thin | 20″ | 18″ | 2210 | 1.223 | 1.150 | 8573 | 107.5 | 14.7 | 87.5 | **1399** |
| crash L | Giant Beat | 18″ | 20″ | 1314 | 0.874 | 0.822 | **8801 (CuSn8)** | 57.1 | 20.3 | 98.0 | **1567** |
| crash R | 602 thin | 18″ | 16″ | 1532 | 1.047 | 0.984 | 8573 | 78.8 | 17.2 | 82.8 | **1324** |

**Kit total 5 930 modes in four systems, five plates**; 4 447 under 12 kHz, 2 965 under 8 kHz.

Derived in the generator, never at run time: `S = 1.04 π a²`, `h = m/(ρS)`, `h_harm = 0.94 h`,
`D = Eh³/12(1−ν²)`, `dN/df = (S/2h_harm)√(12ρ(1−ν²)/E)`, `f = λ/(2πa²)√(D/ρh)`,
`Z = 8√(Dρh)`, `f_c = 17.9/h[m]`. **`E` is the one FITTED elastic constant**, from the
identified lines below 1.5 kHz with `h` fixed by the mass (85–105 GPa for B20, 100 nominal:
±5 % in every frequency and in Z); `ν = 0.33`. Alloys from **Paiste's own series pages**, read
in this round: Formula 602 = CuSn20, Giant Beat = CuSn8 — the first time that assignment has a
source.

**The eigenvalue ladder** is verify-theory's exact-rational Rayleigh-Ritz table, which agrees
with plate-physics's independent solver to ≤ 0.005 % and with **Leissa SP‑160 to ≤ 0.34 %**. The
ratio set is exact and diameter- and thickness-independent, so one scale per plate gives every
partial:

```
1 : 1.723 : 2.327 : 3.898 : 4.091 : 6.283 : 6.698 : 7.318 : 8.896 : 10.057
(2,0) (0,1) (3,0) (1,1) (4,0) (5,0) (2,1) (0,2) (6,0) (3,1)
```

The `(0,s)` and `(1,s)` families are **not trusted** — a clamped centre lowers them 43–87 % —
and are replaced by the identified lows.

### 1.4 The mode set: generated, not tabulated

Only **4–13 %** of the lines are nameable (gap-density's gate: a line persists across two
disjoint windows of one decay *and* reappears in ≥ 2 other takes, sliding control ≤ 0.15). So
`Plate::new` **generates** the set from a law plus the pinned lines, seeded from the piece's id
through `cantus_dsp::math` only, with a test pinning a hash of the built ladder. 1 400 lines of
`(f, T60, weight, split)` a plate would be 5 600 lines of generated Rust and make every re-fit
a large diff — design-engine's call, and it is right.

Two laws the generated set must obey:

- **A jittered lattice, ±40 % of the mean spacing — never a Poisson draw.** The measured gap
  distributions have sd/mean well under 1 and **zero gaps under 0.5 Hz in 40 of 40 band cells**
  (level repulsion in a chaotic plate); a Poisson draw at 97/kHz would put 36–40 % of modes
  within 1 Hz of a neighbour.
- **Every m ≥ 1 mode is a split pair 0.2–0.9 Hz apart** (0.02–0.09 %, 0.3–1.5 cents at 1 kHz).
  That is what makes the open hat beat at 0.2–0.9 Hz with 21 dB of depth and the ride's hum
  wobble 3.7–8.5 dB at 1–5 cents of split. The splitting is **already inside the Weyl count**,
  so it adds no modes. ride-data is explicit: without them the hum is dead.

### 1.5 Damping: per plate, and not one law

```
sigma_i = sigma_te(h) + A f_i^beta + sigma_mount(family)
sigma_te = Delta_E/(2 tau),  Delta_E = E alpha^2 T0/(rho Cp) = 2.9049e-3,
tau = rho Cp h^2/(pi^2 kappa)      -- flat in rate, scales as h^2
```

At the mass-derived thickness the thermoelastic floor carries **35 % (hat), 56 % (ride), 66–77 %
(crashes)** of the measured frequency-independent loss — not "nothing else", which
plate-physics obtained at a thickness 24 % below the mass's. Mounting and radiation carry the
rest, and above `f_c` (14.7–20.3 kHz) the thick parts are **supersonic radiators inside the
audio band**, which belongs in the loss law (verify-theory's correction).

One curve on log frequency **per piece**, through the drum's `interp_loss` unchanged. The
measured ladders (verify-data's Schroeder T30, close mic, floor-subtracted, at
198/397/794/1587/2520/4000/6350/10079/16000 Hz):

| piece | T30 (s) | law | fitted β |
|---|---|---|---|
| open hat | 8.98 8.86 9.21 8.38 8.75 7.59 7.21 6.64 6.12 | `T60 = 8.6(f/200)^-0.072`, scatter ±1.3 s | **+0.088** |
| ride tip | 13.66 13.10 14.37 10.48 9.35 7.45 4.92 2.65 **0.60** | `1/T60 = 0.0671 + 2.342e-7 f^1.54` **to 10 kHz only** | **+0.580** |
| ride rest | — 18.14 17.73 10.06 5.69 2.94 1.28 0.72 | the same ×1.3–1.5 under 2 kHz | — |
| crash L | 7.81 4.71 5.10 5.55 3.93 3.68 5.53 2.22 | ~5.2 s flat under 3 kHz, 2.2–3.7 s above 6 | **+0.196** |
| crash R | 14.75 9.27 8.89 9.07 4.76 2.79 2.00 1.80 | 9–15 s under 2 kHz, ~`f^-0.8` above | **+0.552** |

**At 16 kHz the hi-hat rings ten times longer than the ride** — same maker, same room, same
estimator (verify-data's largest single finding). Cut the ride's published law at **10 kHz** (it
over-predicts 16 kHz by 1.3–2.2×: law 1.30 s against a measured 0.60) and fit the top two bands
separately, or the sizzle rings twice too long — the most audible possible error in a ride.
Never fit a ride decay from a soft take (their files end 25–45 dB above the floor; the 125 Hz
T30 reads 5.98 s soft against 15.2 s hard purely because the soft file is 3.3 s long).
**Per-mode scatter about the band law: at least ±40 %** (gap-density's per-line p10–p90 spans a
factor 2.0–2.6 in every band). Excitation scatter: sd **8.4 dB** per mode.

**One prediction this makes, and it is a discriminator** (design-physical's, and worth keeping):
a band's T30 on a *cascading* plate is contaminated by the flux still feeding it, so β fitted
from the band ladder reads flatter than the true modal β. The arrest slope is a second,
independent constraint on the same β — fit them **jointly** (§6 stage 4). On a linear bank
band-T30 equals per-mode T60; on a real plate it does not.

### 1.6 How a strike enters

`strike_at(v0, zone, land)`, the drum's apparatus reused verbatim
(`pulsus_struck.rs:998-1050`) with the plate's shapes:

```
x  = y - sum_i phi_i(zone, land, disc) * q_i
(xe, slope) = skin>0 ? (sqrt(x^2+s^2) - s, x/r) : (x, 1)
kappa  = k*xe^alpha + k_lin*xe
dkappa = (alpha*k*xe^(alpha-1) + k_lin)*slope
G      = 1/m + gdisc[row]
F      = kappa*(1 + mu*xdot) / (1 + (0.5*dkappa*dt^2 + kappa*mu*dt)*G)
```

One division, no iteration, semi-implicit in spring and damper — which is why the tip does not
chatter. `alpha = 3/2` (Hertz, no felt), `k = (4/3)E*√R`, `E* = 1.19e10`.

**The tip/shank split is the effective MASS, not the grain's stiffness.** verify-theory and
gap-speed jointly showed the measured absolute widths (tip median 159 µs, shank 181 µs) sit
where the **soft radial** stiffness puts *both*, so plate-physics's and struck-reuse's "tip =
end grain (k = 1.78e9), shank = radial (k = 2.01e8)" is unsupported — and the choice swings the
brightening the contact can supply from +1.5 to +9.3 dB. The measured rise is **136 µs (tip)
against 227–249 µs (shank)**, a factor 1.7, and `t_c ~ m/Z`, so **`m_shank ≈ 1.7 m_tip`**
(13.3 g and ~22.6 g). Physical, testable, and it needs no second stiffness table. Carry `k` as
one fitted number per piece inside 2.0e8–1.8e9.

The rule for the contact's length is verify-theory's corrected one, **`t_-6dB ≈ (0.9–1.25)
m_eff/Z_eff`** — never the old `4.5 m/Z`, which is a −40 dB threshold of a pulse that, against a
resistance, never mechanically ends.

**The bank must reach 16 kHz FOR THE CONTACT, not for the spectrum**: truncating at `f_max`
makes the plate look to the contact like an added mass `Z/(2π f_max)` — 3.3 g on the hat top at
3 kHz against a 13.3 g stick, and 4.96 g at 2 kHz, which collapses the collision to a 0.16 ms
bounce with 2.2× the force.

The contact runs at **OS_C = 16** for the 100–300 µs it lasts, the modes stepped at `dt/16` with
their own sub-sample poles (exact, so this costs time and not accuracy): **0.0016–0.0048 core**
at eight strokes a second.

**The brightening is the contact and nothing else.** gap-speed settled it: over the attack
(0–10 ms, floor-gated, base 630 Hz–1.26 kHz) the measured 8–16 kHz excess across the hat's whole
ladder is **+1.0 to +7.1 dB**, and the Hertz contact predicts **+1.5 dB (tip stiffness) to
+9.3 dB (radial)** — it brackets the measurement. Of the ~28–30 dB of total growth at 16 kHz,
**21.5 dB is the impulse, +4 to +6 dB is the contact's shortening, and 0 ± 3 dB is left for
anything else**. verify-theory's +8.4 dB figure is ~4.8 dB too big because its 125 Hz base is
bleed and the stand (that band grows at only 0.92 dB/dB).

### 1.7 The velocity law: from the impulse, never from a width

`J = m v` exactly for a resistance, so band energy below the contact's corner goes as `v²`.

```
v(vel) = v_min * (v_max/v_min)^((vel-1)/126)      m/s, span x20-30, 0.3-8 m/s nominal
```

gap-speed's measured ladders per articulation are the fit targets — closed tip ×10.5, closed
shank ×10.7, semi-open ×10.1, open ×16.6, open tip ×9.4, each crash ×7.9, ride tip ×19.7, ride
shank ×18.9, ride bell ×12.8 — monotone at r = 0.91–0.99, five microphones agreeing per take to
±5–20 %. **One absolute calibration constant stays open** and goes on the beta checklist.

**The width inversion is forbidden.** Its conditioning number is 10.5–26.7; one 44.1 kHz sample
(22.7 µs) is ×2.8–13.9 in velocity and every measured width is quantised to exactly one sample;
and the measured widths are **non-monotone with a mean Spearman of +0.12 where the model demands
−1**. Where a contact time must be checked against data, check the attack **colour** instead:
the first-2-ms tilt rises **+0.09 to +0.26 dB/octave per dB** on all five pieces (r = 0.24–0.77),
about +5 dB/octave across a 24 dB ladder, which a Hertz contact does for free.

**The foot is not a stick.** A harder chick is *darker* (+18.1 dB at 39 Hz against +3.8 at
4 kHz over its 10.4 dB span), so `E ~ v²` need not hold; its law is the pedal's closing speed
through the ring's arc, and `Pulsus::controller` already computes it
(`clamp(40 + 70·fall, 1, 127)`).

### 1.8 The microphones, and why the side lane is physics

Two observation weights, and design-engine's derivation is the cleanest in the round: two
directions at azimuths differing by Δ see the **same** modes with different signs — mode `(n,s)`
contributes `cos(nθ)`, so its contribution correlates as `cos(nΔ)` — and averaged over a band
that goes to zero as the band's typical `n` rises, which it does with frequency because
`λ(n,0) ≈ 1.34 n²`. That **is** the measured curve: inter-microphone coherence **0.40–0.57 at
500 Hz falling to 0.17–0.34 above 1 kHz**. One extra weight vector, one extra fma a mode-sample,
and the shape falls out instead of being fitted.

```
p_mic(t) = sum_i G_i^mic * zddot_i(t - r_mic/c0)
G_i = Phi_i(a)         the mode's RIM amplitude (its bell value for the (0,s) family)
    * sigma_rad(f_i)   rising f^2-f^4 below f_c, efficient above it
    * H_dip(f_i)       dipole high pass at c0/4a = 338-482 Hz, per plate
    * 1/r_mic          one gain and one delay a microphone, shared by every piece
    * [1 +- d(f_i)]    the decorrelated share, = cos(n_i * Delta) by 1.8
  + N_close(f_i)       THE NEAR-FIELD TERM, CLOSE MICROPHONE ONLY
lanes: left = main + side, right = main - side   (the measured bank's own convention)
```

Five things this gets right, each measured:

- **A close microphone cannot hear the surface.** The near field of a subsonic bending wave
  falls to −34 dB at 5 cm at 1 kHz and −62 dB at 8 kHz, so what radiates is the **rim, the
  bell, the hole and the taper's gradient**. The per-mode weight is built from the mode's rim
  amplitude, not its surface amplitude.
- **The low end of the close microphone is a near-field term, not a property of the plate.**
  verify-theory resolved the standing disagreement: the dipole short-circuit is a *far*-field
  law, and a mic 5 cm from the rim sits in the dipole's near field where the cancellation is
  partly defeated — which is the measured **6–22 dB excess below 160 Hz** and why the hat's
  structure reaches 95 Hz there. The close lane gets `N_close`; the overheads do not, and
  plate-physics's warning that model 5's "+7 to +11 dB at 125–200 Hz" is bleed stands **for the
  overheads**. The flat free plate puts `(2,0)` at 13–31 Hz and those modes radiate nothing, so
  **the bank needs no truncation at the bottom and the model must not be given a boom.**
- **The stand is a real, stroke-driven radiator and it belongs to the hat** (§0.3b). Three to
  five stand modes driven by the rim force, with their own T60, named as fitted.
- **Three line sets must never be synthesised as plate modes**: 96.4/115.5/157.1 Hz (the ride's
  stand, floor and room), 50 Hz (mains), and crash-data's 114/122/148/179/239/287/296 Hz room
  and sympathy set — which includes the left crash's **loudest** low peak at 148.7 Hz.
- **One gain a microphone, fitted ABOVE 630 Hz only.** It holds to 0.6–1.5 dB above 2 kHz and
  leaks 2–5 dB below 1 kHz **with a drift of −0.12 to −0.48 dB per dB of stroke**. This rules
  out `cells.py`'s 35–200 Hz anchor, the least stable part of the spectrum.

The field module needs **two additive generalisations**, both null at zero: a **second
uncorrelated noise draw** (one white sample feeds both microphone shares today, and a plate's
two lanes must decorrelate — one more `u32` and one more `Third` a band, exactly as the measured
path already does), and the **cascade as a fourth feed** in `tick` (§4.3). The glow's feed
`nl_power = Σ(eh·stretch/t0)²` has no plate analogue; it is **nulled first** and allowed only
the residue the element gate still misses (risk 8).

### 1.9 Where noise is the physics, not a shortcut

Three measurements, three methods, one answer, and the per-band modal share `mix_b` is the knob
that unifies them (design-engine's, and the single best idea in that design):

- the **closed hat's body above 2 kHz** is statistically decaying band-limited noise: crest
  8.9–10.8 dB against Gaussian's 11.3, excess kurtosis *below* a matched reference, event rate
  0.4–2.7×, and verify-data's independent **KS distance 0.004–0.012 against the reference's
  0.005–0.015** — indistinguishable on every statistic, three takes, three articulations;
- the **crashes' wash above 4 kHz** is Gaussian (kurtosis 2.65–2.98 at every level, early and
  late);
- the **ride's late wash above 1.5 kHz** likewise (2.9–3.5);
- but the **ride's bell is 99 % modal** (residual 0.011 against the edge stroke's 0.58) and must
  **not** be noise, and the **chick is not noise** (envelope peak-to-median 31.9 dB at 4 kHz and
  36.0 at 8 kHz against a reference's 21.6 and 21.1, kurtosis 3.40–3.67 against 3.04–3.16).

`mix_b` is **measured, not guessed**: the sd of `10·log10|X|²` inside a band reads 11.0–11.5 dB
for a pure continuum, 12–14 for an equal mixture, 15–18 for modes 10 dB over a continuum and
29–52 for modes alone; the pieces measure **15–20 (open hat), 18–27 (ride), 14–34 (crashes)**.
One number a band a piece, 27 a piece; `mix_b = 1` everywhere is the all-modal null.

crash-data's rule applies to the fine structure: waveform correlation between strokes is
0.06–0.36 (chance) while envelope correlation is 0.4–0.89 rising with frequency — so **draw the
fine structure fresh each stroke and keep the envelope deterministic**.

**I decide against design-physical's refusal of shaped noise for the closed state.** Its
argument — a ring of stiff contacts is a constraint, a constraint changes the eigenproblem, so
the shut pair's modes are neither plate's — is true and is in fact *why* the closed hat correctly
does not keep the open hat's partials (measured match 0.09–0.20 against a 0.35–0.52 control).
But it does not follow that those modes are *audible as modes*: every statistic three agents
applied says noise, and the ring damps hardest exactly the modes with the largest rim amplitude,
which are the modes that radiate. So the closed state's high bands are carried by the field's
noise with `mix_b` fitted low, **and** design-physical's good instinct is kept: the noise
statistics become an **acceptance test on the render** (T‑19) as well as an input.

### 1.10 What is linear, what is not

| mechanism | in the audio path? | the measurement that demands it |
|---|---|---|
| modal bank, per-mode damping, split twins | linear | §1.5; gap-density's lattice statistics |
| the stick's Hertz contact | **nonlinear, bounded, one division** | it supplies the whole measured brightening (0 ± 3 dB left over) |
| the clutch ring (hat), statistical between events | **nonlinear, bounded, K divisions** | Δσ 7.3–13.8 /s, the noise statistics, and the **sign flip** (§2.3) |
| the choke | linear (a per-mode loss while a hand is on) | verify-theory's derived R = 58/87/121 N·s/m at the rim |
| the crashes' and the ride's turbulent fraction + ceiling | **nonlinear but OUTSIDE the audio path** (per strike) | the proven transfer of §4.1; f₉₅ ~ E^0.556 |
| a band cascade with FEEDBACK in the audio path | **not built** | §4.2: a nearest-neighbour chain cannot reach the measured movement at any rate |
| tension modulation / uniform glide | **not built** on hat or ride | 10 cents over 4.5 s at 1.85 kHz; ±1.5 cents stroke to stroke |
| a SAV / energy-conserving scheme | **not built** | nothing in the audio path needs it, so gap-methods' two tests are not owed — but the ADR states them (§11) |

---

## 2. The hi-hat: one object, one signed gap

### 2.1 The object

Two linear modal plates (top 901 modes identified, **bottom 739 driven through the contact and
not counted** — gap-density found only the struck plate's lines resolvable, so the measured
25–53/kHz is one plate's worth of the pair's 96.8–102.5/kHz), joined by a **ring of K contact
points just inside the rim**. One number carries the whole pedal: the clutch displacement `d`.

```
g0(cc)   = g_open*(1 - cc/127)^p  -  g_pre*(cc/127)^p'            mm, SIGNED
gap_k    = g0 + a*theta*(1 - cos(phi_k - phi_0)) + u_top(x_k) - u_bot(x_k)
F_k      = (f_eq + K_c*(gap_k - gap_eq)*(1 + mu_c*gdot_k)/stiff).max(0) - f_eq
stiff    = 1 + (0.5*K_c*dt^2 + K_c*gap_k*mu_c*dt) * G_kk
G        = Phi_top diag(1/m) Phi_top^T + Phi_bot diag(1/m) Phi_bot^T
           -- K x K, constant, SPD, Cholesky-factorised once in Bank::new
```

This is `wires.rs`'s **pressed-rest formulation** — `f_eq`, `gap_eq`, only `df` moving the body
— which makes "a hat left alone is silent" true *by construction* and gives the exact null
"lifted off, not there, to the sample" (`wires.rs:123`). Four of its five details change:
`g = 1/m + g_head` becomes the K×K sum of **both** plates' mobilities with **no 1/m term**
(plate on plate has no ground); one `ext` slice becomes two with opposite signs; the points move
from a diameter with sine twins zeroed to a **ring**; and `press`, **fixed at build**
(`wires.rs:113-123`), becomes a **live gap** recomputing `f_eq`/`gap_eq` in place — two
multiplies a point, allocation-free.

`K_c` is bronze on bronze (`E* = 56.5 GPa`, `k = 1.3–4.1e9`, so 100 N compresses 8–18 µm,
7–15× stiffer than a wooden tip and essentially lossless), so the energy a closed hat loses does
**not** go into contact hysteresis — it goes into the second plate.

Three physical controls a player gets: the **pedal** (`g0`, +3 mm to −5 µm), the **tilt
adjuster** (`theta` 0.5–3°, how much of the rim is shut at a given `g0`), and the **clutch
height** (an offset in `g0`, ±2 mm). Closed, semi-open, open and the chick are four ranges of
one continuous gap; there is **no crossfade, no table and no state machine**.

### 2.2 How many points, and why the ring is affordable

verify-theory's derived rim stiffness closes plate-physics's biggest admitted guess: `K ≈ 3.25
D/a²` for any small patch (the per-harmonic compliance falls as 0.90/n³ and the sum **converges**
to 0.81053 by n = 50), so **1 mm of rim deflection takes 0.8 N**, not 4.8–14.4. The
self-consistent arc at 1° of tilt: 2 N closes ±63°, 5 N ±91°, 10 N ±118°, 20 N ±153°. So
"closed" is nearly the whole circumference and **"two or three rim points" is wrong by an order
of magnitude**. The bending wavelength at the rim says the same from a second route: λ is
110.5/55.3/27.6/19.5 mm at 500 Hz/2 kHz/8 kHz/16 kHz, needing 10/20/40/57 points round the
whole rim.

**K = 16 is the quality tier and 64 the reference** — and the reason it is affordable is
design-physical's, which I confirmed and which design-engine missed: **every contact sits at
r = a, where each mode is a pure angular harmonic**, so collapse the bank into its `2·n_max`
angular coefficients (N MAC, each mode adding into its own bucket) and evaluate those at the K
azimuths by **one small real DFT, both ways round**. My check 6, at the measured
9.6–18.9 GFLOP/s for work of this shape:

| K | dense K×N gather | **azimuthal collapse** | ratio |
|---|---|---|---|
| 8 | 0.067–0.101 core | **0.022–0.034** | 3.0× |
| 16 | 0.134–0.203 core | **0.028–0.043** | 4.7× |
| 64 | 0.545–0.825 core | **0.071–0.108** | 7.7× |

So **design-engine's ring cost (0.098 core at K = 16) is right arithmetic on the wrong
algorithm**, and its "largest single economy saving" (K 16 → 4, 19 % of the total) largely
evaporates: with the collapse, K = 16 costs 0.028–0.043 core and K = 64 costs 0.071–0.108.
Build the collapse, build K = 16, and keep K = 64 as the reference the economy tier is judged
against.

### 2.3 Why the damping comes out right, with no state machine

`dσ_i = R·φ_i(x)²/2`, so N touching points add `σ_c = N·R·⟨φ²⟩/2`. With `⟨φ²⟩ = 4F/(Z·dN/df)`
= **4.45 /kg** at the hat top's rim (§0.2) and the **corrected** Δσ of §0.2:

| state | T30 @4 kHz | Δσ (/s) | **N·R needed (N·s/m)** | R at K = 16 |
|---|---|---|---|---|
| open | 7.45 | 0 | **0** | 0 |
| semi-open | 1.82 | 1.44 | **0.65** | 0.041 |
| closed shank | 0.44 | ~7.4 | **3.33** | 0.208 |
| closed | 0.330 | 10.01 | **4.50** | 0.281 |
| chick | 0.239 | ~14.0 | **6.29** | 0.393 |

A **hand** is 10–100 N·s/m; a touching plate's own driving-point resistance is Z = 92.6 N·s/m,
or **Z/3.9 = 23.7** at its free rim. So the closed hat needs **4.5 N·s/m in total at the rim —
5 to 22 times less than a hand**, which is exactly what bare bronze on bronze should be, and the
semi-open state needs **14 % of the closed figure**: the same resistance over a seventh of the
arc. **The three measured states are one mechanism at three contact areas, and the resistance
per point is a physical number inside a physical range.** That is design-engine's result and it
is the strongest single piece of physics in the three designs.

**The required duty** follows, at `Z_rim = 23.7` (my check 2, corrected):

| K | closed | semi-open |
|---|---|---|
| 4 | 3.25 – 6.17 % | 0.26 – 0.74 % |
| 8 | 1.63 – 3.08 % | 0.13 – 0.37 % |
| 16 | **0.81 – 1.54 %** | **0.06 – 0.18 %** |
| 64 | 0.20 – 0.39 % | 0.02 – 0.05 % |

A **rigid** ring over-damps by **×4.1–7.7 for one point, ×32–62 for eight, ×259–492 for
sixty-four**. So the duty carries the physics and the point count carries the texture.

**The duty is computed, not tabulated.** It is a slow quantity, so it is evaluated once per the
kit's existing **64-sample air exchange** (`AIR = 64`, whose clock counts every sample sounding
or not, which is what makes any chunking bit-identical). At each exchange the rim's narrow-band
displacement statistic is formed with the drum's own `dot`, and for a narrow-band Gaussian
displacement the duty has a closed form in `gap_k / u_rms`:

```
u_rms(x_k) = sqrt( sum_i phi_i(x_ring)^2 * |z_i|^2 )
duty_k = Q(gap_k / u_rms)            gap_k > 0  (separated at rest: contact when u exceeds it)
duty_k = 1 - Q(|gap_k| / u_rms)      gap_k < 0  (preloaded: contact unless u lifts it)
sigma_i += ( sum_k duty_k * Z_rim * phi_i(x_k)^2 ) / 2
```

`Q` is one tabulated curve in `cantus_dsp::math` (never std's transcendentals). The pedal moves
the gap, the gap moves the duty, the duty moves every mode's loss: **continuous by construction,
with no step and no table to blend.** And because the term is `φ_i(x_ring)²`, its frequency
dependence comes for free — `φ_rim²` is large for the edge-hugging s = 0 family and small for
interior modes — which answers verify-data's warning that a single scalar multiplier leaves the
half-open hat ~1.5 dB too dark in the low mids (the measured factor runs 2.5 at 198 Hz to 4.2 at
4 kHz to 3.1 at 16 kHz).

**One honest gap.** The measured **excess** rises ×1.90 (closed) and ×2.84 (semi-open) to
16 kHz, and no candidate mechanism *derives* that trend: a squeeze film is flat or falling
(§0.3a), a compliance in series falls as 1/ω². Intermittency has the right sign — `u_rms/gap`
grows and `⟨φ_rim²⟩` is larger for the high modes — but the *size* is fitted. So the hat carries
**one fitted curve on log frequency** for the contact's effective rim resistance, with three
measured anchors, and it is named as fitted. All three designs fit it; none derives it.

### 2.4 The sign flip: the mechanism's one parameter-free prediction

This is the design's strongest falsifiable claim, because nothing is fitted to produce it. With
`gap > 0` the plates are apart at rest, so a louder stroke makes the rim exceed the gap **more**
often — the duty rises and the state damps **more**. With `gap < 0` they are pressed together,
so a louder stroke lifts them apart **more** often — the duty falls and the state damps
**less**. The data has it both ways (gap-speed's `dR/dx`, dB/s per dB of stroke):

| state | gap | predicted | measured |
|---|---|---|---|
| closed tip | < 0 | negative | **−2.67** (250 Hz–1 kHz), −1.97 (1.5–6.5 k), **−3.61** (8–16 k) |
| closed shank | < 0 | negative | −2.37, −3.08, **−4.30** |
| semi-open | > 0 | positive | **+0.58** (close), **+1.01** (OH_L), 1.5–6.5 kHz, 20–200 ms |
| open | none | zero | **+0.02 to +0.04** |

And the **size** matches too: over 21 dB of ladder the measured excess falls by Δσ ≈ 2.6 /s out
of 7.3–13.8, i.e. the duty falls by about a third, which is what `Q` gives for a ×11 change in
`u_rms` at a duty of one to three per cent. The saturation is built in: once the amplitude falls
under the static gap the average returns — which is why the measured excess stops growing by
~150 ms.

gap-speed settled by **energy conservation** that this is contact damping and not a transfer: at
100–200 ms every band *and the broadband sum* are super-linear at once (1.58 / 1.51 / 1.51 dB/dB
on three microphones against 1.00–1.18 over 0–20 ms), and a cascade conserves the total — so
nothing was moved, less was dissipated. The hat therefore needs **no cascade, no SAV scheme and
no coupling tensor**, and the acceptance test for the whole mechanism is four numbers no listener
is needed for (T‑17, T‑18).

### 2.5 The chick

The chick is **not a strike**: `d` moves at the pedal's rate and the two rims meet, through the
same contact law, with the tilt rolling the contact around the arc so the points fire **in
sequence** over several milliseconds. That single mechanism gives all four measured signatures:

- **a 7 ms close-microphone rise** — verify-data's correction: `Hihat_foot 06` needs **308
  samples** to reach −20 dB where a stick stroke needs 2–14. "The chick is a click" was wrong.
- **discrete high-frequency transients that noise does not have** (envelope peak-to-median 31.9
  dB at 4 kHz and 36.0 at 8 kHz against a reference's 21.6 and 21.1; kurtosis 3.40–3.67).
- **a falling first-3 ms tilt** (−3.2 to −3.9 dB/octave, where every stick stroke rises): a
  plate-on-plate contact over a wide arc is soft and milliseconds long, hence dark.
- **harder is darker**: +18.1 dB at 39 Hz against +3.8 at 4 kHz over its 10.4 dB span, because a
  faster close engages a wider arc.
- and its decay is **D30 0.239 s, not the published 0.15** — a foot state tuned to 0.15 s dies
  visibly early.

The chick is the one place where the collisions **are** resolved in time — one event per pedal
stroke, ~10 ms, at the drum's own elevated contact rate — which costs ~0.006 core amortised at
eight strokes a second. Between events the ring is statistical.

### 2.6 What the pedal controller must become

Three mechanisms kill a ringing measured hat and a plate must answer all three: a less-open or
foot stroke (`closing = t.hat && (h.foot || h.openness < o.openness - 0.2)`, the bank swapped at
`CHOKE_T60 = 0.05 s`); the pedal moving with no stroke (`Bank::pedal(open)`, called on **every**
CC value); and the chick (`before >= 0.35 && open < 0.1`). In this model all three are the same
thing: `d` moves. So the plate provides `open(d)` with a **live** gap, a stroke's own
`openness`/`foot`, `grab(R)` for note-off, and a struck twin of `m.ringing`.

`Strike` has six fields today (`table, bus, vel, ratio, decay, gain` —
`pulsus_struck_kit.rs:58-67`) and grows **exactly two**: `openness: f32` and `foot: bool`.
Not four: the pad already carries a ride's zone *in* `openness` and `HitCtx` already resolves
the pedal override.

**Two live repairs this round should not leave behind**: two of the four UI openness stops
(`tight`, `half`) match no articulation in either modelled kit and do nothing; and the hat's
choke group 1 is inert, because `trigger`'s choke loop runs over `self.voices` and a model-5 pad
returns before any Pulsus voice is allocated — and every pad of both modelled kits is model 5.

---

## 3. The ride: zones as geometry, the choke as physics

### 3.1 Zones

One cymbal, one mode set, **one bank**. A zone is a strike radius through the mode shapes — the
drum's existing `LANDS × DISCS × n` machinery with `r_s` reinterpreted, so nothing new is built:

```
phi_i(zone, land, disc) = R_{n_i,s_i}(r_zone) * cos(n_i*(theta_zone - theta_0))
                          * 2*J1(k_i*r_c)/(k_i*r_c)        [the tip's own disc]
```

Four zones, radii **triangulated by gap-sizes** from 336 takes × 13 channels (zone-fit rms
0.193 ms over 24 dof; separations known to ±25 %):

| zone | key | radius | what it must do (measured) |
|---|---|---|---|
| **bell** | 53 | **≥ 45–50 mm OFF AXIS** — forced by the bell/shank/rest triangle, matching the flank of a 90–100 mm bell | lifts 198–300 Hz and 1.6–5 kHz by **13–18 dB** over 0–20 ms; its 0.15–2.15 s sound is **99 % modal** (residual 0.011) |
| **bow, tip** | 51 | 0.45–0.85 a; 188 mm from the bell | the reference stroke; the law is fitted on it |
| **bow, shank** | — | 0.55–0.95 a; 102 mm from `rest` | `m_eff` ≈ 1.7 `m_tip`, so rise 227–249 µs against 136; drives 79–250 Hz by **+20 to +34 dB** from 20 ms on |
| **edge** | 59 | **0.80–1.00 a**: `Ride_rest` is the farthest zone from the bell, 265 mm | the only stroke driving 79–250 Hz; rings 1.3–1.5× longer |

That the bell sits **off axis** matters: the `(n,0)` modes vanish at the centre, so a bell strike
on the axis would drive only the axisymmetric family — exactly the wrong prediction
plate-physics made and ride-data refuted.

Today key 59 resolves to `zone 0.0` — the bow — which must be fixed
(`cantus-core/src/inst/tympanum_voicing.rs`); otherwise the ride ships with two zones.

Two cautions the measurements force. **The rim's softening is a boundary layer, not a number**:
`Z/3.9` holds exactly at `r = a` but the factor exceeds 2 only out to ~0.6/k_b — 24.9 mm at
250 Hz, 12.4 at 1 kHz, 3.1 at 16 kHz — so a strike within ~10 mm of the rim sees the softened
impedance **below 2 kHz** while its 8–16 kHz content, made in the first tens of microseconds,
sees a 2–3 mm layer. **One `Z_eff` per zone over-darkens the edge.** Because the contact is
integrated against the modal mobility rather than against a number, the frequency dependence
falls out for free. And **`Ride_rest` couples 9 dB LESS to 200–800 Hz than a tip stroke** despite
being nearer the edge, with 1.3–1.5× the ring — which the geometry alone does not give. A
glancing contact (lower effective mass, shallower angle) is one parameter in the articulation
table.

**`Ride_rest` is the architecture's acceptance test, not a parameter** (design-engine's point,
and the right one): a glancing contact would lose *all* bands equally and the soft rim would make
it *darker*, not brighter. A selective 9 dB loss in one band with a longer ring is a mode-shape
effect, and one mode set with per-zone weights **predicts** it. If it does not come out, the zone
mechanism is wrong and no fitted weight may hide that.

### 3.2 The choke, as physics

A hand on the rim is a **point resistance**, and verify-theory derived the value nobody had:

```
dsigma_i = R * phi_i(x_hand)^2 / 2,     <phi^2> = 4F/(Z dN/df),  F = 3.9 at the rim
```

giving `⟨φ²⟩` = 4.45 (hat top), 3.19 (18″ crash), 2.29 (20″ ride) /kg, so the R that gives the
shipped `CHOKE_T60` of 50 ms is **58 / 87 / 121 N·s/m at the rim** — squarely inside a hand's
10–100 N·s/m — and **228–470 N·s/m at an interior point, 4–20× too stiff for a hand**. So the
choke is one scalar with a known range and it **must be applied at the rim**. The ladder on the
hat top: R 10 → T60 292 ms, 20 → 146, **50 → 58**, 100 → 29, 200 → 15.

Two consequences that beat an envelope: because the term is `φ_i(x)²` the choke is
**frequency-shaped by the mode shapes themselves** (the high modes are edge-hugging, so they die
first — which is what a hand on a cymbal sounds like); and because it is a resistance rather
than a gain ramp, a plate **re-struck while choked** behaves correctly. One multiply-add a live
mode while a hand is on, and **exactly nothing at R = 0**.

**DRSKit contains no choke take at all**, so this derivation is the only route to one, and its
only test is the published hand resistance — an outside source, as the house rules require.

### 3.3 The ride's own nonlinearity, and why "the ride is linear" is overstated

The ride's "one audible nonlinearity with a sharp threshold" is the strongest nonlinear claim in
the corpus and verify-data reproduced it on three channels to within a decibel: below a peak of
~−21 dBFS the cymbal is linear (1.04 dB/dB per partial); above it the `(>2 kHz less <1 kHz)`
tilt at 300–400 ms **flips by 6 dB (close) / 8 dB (OH_R)** between take 12 (−20.8 dBFS) and take
13 (−18.7), with 500 Hz, 1.6 kHz and 2.5 kHz rising 8–11 dB and peaking **75–370 ms after** the
stroke.

**design-lean claims the ride is linear. Its own script says otherwise, and I side with the
script.** `out_p7.txt`'s VERDICT line reads, verbatim:

```
         ride: A RUNNING NONLINEARITY IS PROVEN   (worst violation +0.37 dB/dB, 1 bands)
```

The design text reports only the 100–400 ms window (+0.19) and calls the ride linear; the
20–100 ms window gives **+0.37 dB/dB at 500 Hz**, and by the script's own criterion (worst
> ~0.2 — which is how it separates `ride_bell`, 1 band at +0.17, "linear", from `crashR`, 2
bands at +0.25, "proven") the ride fails. design-lean discloses the residue in its risk 4; its
headline does not.

How big is it? Over the ride's 25.8 dB ladder, +0.19 to +0.37 dB/dB is **+4.9 to +9.5 dB of band
movement at 500 Hz**. The 500 Hz band sits in the 160–630 Hz group, whose own stroke-to-stroke
residual on the ride tip is 1.90 dB — so a 5–10 dB systematic there is **2.5–5× the scatter** and
is not inside the noise. It must be built or shown to be bleed.

**What it is, and the decision.** The ride's **total** conserves (0.94 / 0.94 / 0.99 / 1.08
dB/dB, r ≥ 0.99), so whatever moves at 500 Hz is a **transfer**, not a loss — and a transfer that
moves one band while every other stays inside the attack's envelope is exactly a **very-low-knee
version of the crashes' mechanism**. So: **the ride gets the crashes' one static nonlinearity
with `E_knee` below the softest recorded stroke**, which is one scalar, costs nothing, and is
bit-exactly null at `f_turb = 0`. Do **not** claim the ride is linear; do **not** give it a
feedback cascade.

Three further cautions. **The threshold sits only 4 dB below the top of a 25 dB ladder**, so the
velocity map must put it in the same place or almost every stroke will sound linear. **The 2 kHz
band is not room-only**: ride-data excluded it because the Amb channels swell +8 to +11 dB, but
verify-data measured the **close** mic swelling too (+6.6 dB, peaking at 167 ms), so excluding
it would under-build the swell by ~6 dB in the band that carries it — **fit on the close
microphone alone and let the room be a send**. And the swell must reach **real modes** where
`mix_b` says the band is modal (the ride is 63–129 resolvable lines/kHz to 6 kHz), or the fine
structure dies.

### 3.4 The re-strike

A plate struck again while it rings is **the same state re-excited**: the contact meets a moving
surface, the new energy adds to what is there. Nothing has to be built; it is what a physical
model *is*, and it is where the sampled voice cannot follow (a 10 s ride on eighths with a 13 s
T60 needs ~73–190 overlapping sampled voices against **one** modelled plate).

**One thing is unmeasured and therefore not built**: whether a re-strike cascades *faster*
because the plate is already loaded. DRSKit has single strokes only. The hook is one term in the
same static expression — `E_eff = E_stroke + kappa·E_ringing`, evaluated once per strike, still
outside the audio path, bit-exactly null at `kappa = 0` — and it is **the first thing to put in
front of the owner's ear in L4**.

---

## 4. The crash: why a soft one is dark and a hard one a wash

### 4.1 What the measurements prove, with two tests

design-lean's two tests are the best new work in the round and they are the design's spine for
the crashes. Both were run on all eight articulations.

**(a) The conservation test.** A transfer conserves the total, so it can make one band
super-linear only by making another sub-linear; a loss that falls with amplitude lifts every band
**and the total** together. dB of band-group energy per dB of stroke energy, r = 0.76–1.00:

| piece | group | 0–20 ms | 20–100 | 100–400 | 400–900 |
|---|---|---|---|---|---|
| **ride** | 400 Hz–1.26 k | 1.10 | 1.14 | 1.02 | 0.99 |
| | 1.6–6.3 k | 0.81 | 0.88 | 1.00 | 1.12 |
| | 8–16 k | 0.98 | 0.87 | 0.84 | 0.85 |
| | **total** | **0.94** | **0.94** | **0.99** | **1.08** |
| **hat open** | **total** | **0.95** | **1.01** | **0.94** | **0.83** |
| **hat semi** | **total** | **1.05** | **0.97** | **0.90** | **1.08** |
| **hat closed** | 400 Hz–1.26 k | 1.15 | 1.18 | 1.23 | — |
| | 1.6–6.3 k | 1.14 | 1.45 | 1.64 | — |
| | 8–16 k | 1.30 | 1.51 | 1.87 | — |
| | **total** | **1.22** | **1.47** | **1.72** | — |
| **crash L** | 400 Hz–1.26 k | 1.02 | 0.72 | **0.58** | **0.42** |
| | 1.6–6.3 k | 1.57 | 2.09 | 1.73 | 1.37 |
| | 8–16 k | 1.11 | 1.77 | **2.30** | **2.27** |
| | **total** | **1.06** | **1.09** | **1.24** | **1.10** |
| **crash R** | 400 Hz–1.26 k | 0.91 | 0.80 | 0.77 | 0.66 |
| | 1.6–6.3 k | 0.75 | 1.29 | 1.45 | 1.23 |
| | 8–16 k | 0.78 | 0.87 | **1.53** | **1.80** |
| | **total** | **0.85** | **0.94** | **1.23** | **1.08** |

Read it: the **open and semi-open hi-hat are linear**; the **closed hat has a LOSS that falls
with amplitude** (the total rises 1.22 → 1.72 with every group moving together — gap-speed got
1.58 broadband at 100–200 ms by an independent route); **both crashes have a conservative
TRANSFER** (total 1.06–1.24 while the lows fall to 0.42–0.66 and the top octaves reach
1.80–2.30).

**(b) The linear-envelope test** — a proof, not a fit, and it needs no base band. If the strike
injects `I_j(E)` into band j by **any** static law and the plate propagates it **linearly**, then
`E_b(t) = Σ_j K_bj(t) I_j(E)` with `K` independent of level, so every band's level law at every
instant is a **convex combination, with non-negative weights, of the injection laws** — and the
injection laws are what the 0–20 ms window measures. Hence **a late band law outside the range of
the attack's band laws cannot be produced by any static injection into any linear plate, whatever
the transport.** Floor bias runs the safe way (a floor-limited soft take reads high, which
*flattens* the fitted law), so every violation is a lower bound.

| piece | attack laws (≥ 400 Hz) | worst, 20–100 ms | worst, 100–400 | worst, 400–900 | verdict |
|---|---|---|---|---|---|
| hat open | 0.64 – 1.15 | −0.01 (0/16) | **+0.03 (0/16)** | +0.08 (0/16) | **linear suffices** |
| hat semi | 0.69 – 1.51 | +0.06 (0/16) | **+0.02 (0/16)** | −0.22 (0/16) | **linear suffices** |
| ride bell | 0.66 – 1.41 | +0.10 (0/16) | +0.17 (1/16) | +0.07 (0/16) | linear suffices |
| ride tip | 0.71 – 1.26 | **+0.37 (1/16)** | +0.19 (1/16) | +0.08 (0/16) | **a transfer, at 500 Hz** |
| hat closed shank | 0.93 – 1.30 | −0.00 (0/16) | +0.20 (3/16) | +0.47 (6/7) | the LOSS of (a) |
| hat closed tip | 1.01 – 1.40 | +0.18 (2/16) | **+0.90 (11/15)** | — | the LOSS of (a) |
| **crash L** | 0.79 – 2.04 | +0.25 (4/16) | **+0.36 (7/16)** | **+0.78 (9/16)** | **a running transfer** |
| **crash R** | 0.73 – 1.49 | +0.02 (0/12) | **+0.25 (2/16)** | **+0.88 (6/16)** | **a running transfer** |

**Two tests together are what make this decisive**: the envelope test says *something runs*, the
conservation test says *whether it moves energy or loses less of it*. Neither alone separates
the closed hat from the crashes.

**One correction to the README** (design-lean's, and it is right): finding 7's "the 602 thin
crash is barely nonlinear" is true of its **total** band growth (0.58–1.23 dB/dB) and **false**
of its time-resolved transfer, which is **two-thirds of the Giant Beat's** — 8–16 kHz goes
0.78 → 0.87 → 1.53 → 1.80 dB/dB while 400 Hz–1.26 kHz falls 0.91 → 0.66, and 6 of 16 bands leave
the attack's envelope by up to +0.88. Both crash-data and the README read it from total growth.

### 4.2 Why the cascade does NOT go in the audio path

Two negative results, both load-bearing, and together they overturn the plan's §3.6.

**(i) A nearest-neighbour chain cannot reach the measured movement at any rate** (design-lean's
p2/p3). Fitting `dE_b/dt = -E_b/tau_b + Phi_{b-1} - Phi_b` to the ride and both crashes, each
take initialised from its **own** measured 20 ms band vector (so any level dependence already in
the attack is carried in): a free **per-take rate scale** — the upper bound on what *any*
level-dependent rate law of that family could buy — bought **0.014 dB** of mean error, and `p`
free preferred **p = 1.00 exactly** (0.7 → 2.81, 1.0 → 2.79, 1.3 → 2.89, 1.6 → 3.01, 2.0 → 3.13
dB). Worse, fitted to the **tilt** rather than the mean, the chain **saturates**: the hardest
take wants **+7.3 dB** of late tilt and the chain reaches **+1.25 even at ×58**, because a faster
chain empties its own donors. **It is the wrong topology, not the wrong exponent.**

**(ii) The metric that said "p = 1, level-independent" cannot see the question.** On the ride the
feature that moves 10 dB of tilt costs **0.4 dB** of mean band error (M0 3.20, M1 2.79, M3 2.78
dB). So crash-data's conclusion must **not** be read as "the crash is linear" — test (b) proves
the opposite on the same files. Same blindness class as gap-density's partial detector and
gap-methods' energy identity.

**(iii) And the ceiling alone is not enough either** (gap-methods' refit): one universal spectral
shape scaled by `f_max(E)` with no transport fits the Giant Beat at **6.31 dB** against the fitted
cascade's 3.79 and damping-only's 7.82, because **43.9 % of the band cells grow by more than
3 dB after 15 ms** (median +10.8 dB at 6.3 kHz) and a static shape cannot grow. So a transport is
needed — it just must not be a **feedback loop** in the audio path.

**Three more things the measurements rule out:**

- **the `t^(1/3)` front-speed law** — the time for f₉₅ to cross 1/2/4 kHz gives −0.027/−0.041/
  −0.045 dec/dB against −0.200 predicted, 5–6× too shallow; and verify-data showed the measure
  itself is unusable, because **f₉₅ exceeds 4 and 8 kHz in the first 2.5 ms frame of every take**
  (the stick's click is broadband). Fit to f₉₅ at a **fixed 20 ms delay**, never to a crossing
  time, and expect non-monotonicity of a whole octave stroke to stroke (take 08's f₉₅ at 20 ms is
  1 260 Hz, below takes 07 and 09).
- **the two-subsystem topology** — gap-methods' constrained refit costs only **+0.31 dB** (Giant
  Beat) and **+0.26 dB** (602) under the 0.5 dB rule, so the data do not distinguish one cascade
  from two. And the 500 Hz cell is the worst-fitted band either way (11.8 and 9.6 dB against a
  2–4 dB typical), so its coefficient was never load-bearing.
- **a cubic flux** `Phi ~ E^3` — p = 1 fits all 23 bands at 3.79/3.17 dB and p free gives
  1.359/1.156 for 0.1–0.4 dB.

### 4.3 The mechanism this design builds

**One static nonlinearity per strike, in the excitation stage, plus a fixed level-independent
chain in the field's band bank.**

```
per strike (and per re-strike), once, in scalars:
  E_stroke = (1/2) m_eff v^2                            from the contact, exactly
  f_turb   = (E/E_knee)^m / (1 + (E/E_knee)^m)          the turbulent fraction, 0..1
  E_direct = (1 - f_turb) * E_stroke   -> the modal bank, through the contact
  E_wash   = f_turb * E_stroke         -> the band chain
  f_max    = f_ref * (E_stroke/E_ref)^0.5556            the ARREST CEILING
  b_top    = the band containing f_max                  the chain's reach this stroke

per band b, per lane, once a sample, INSIDE field::Band as a fourth feed:
  phi_b   = (f_b < f_max) ? c_b * inv_sr * E[b] : 0.0
  E[b]    = E[b]*k[b] + f_b*f_b + phi_prev - phi_b
  phi_prev = phi_b
  the arriving flux is split between the band's modes and its noise by mix_b
```

**Three flops a band a lane**: 27 bands × 2 lanes = **0.0008 core, unmeasurable**. Passive by
construction (`Σ_b (Φ_{b−1} − Φ_b) = −Φ_last ≤ 0`, nothing entering the bottom). `c_b = 0` is
bit-identical to today. And it lives in a module that **already exists**: `field::Band` already
holds `E_b ← E_b·k_b + f²` with the band's measured τ (design-engine's find, and the cheapest
correct home in the whole design).

Note what is and is not a loop: the chain is a **feed-forward** nearest-neighbour transport with
**fixed** rates, fed by a **per-strike** scalar. There is no level-dependent feedback, so §4.2(i)
does not apply to it, there is no stability question, no energy identity to prove and nothing to
oversample.

**Why this and not something else:**

- **It produces exactly the measured pattern and nothing more.** The donors lose `f_turb·E` and
  grow sub-linearly; the receivers gain it and grow super-linearly; **the total is conserved
  exactly**, which is the measurement (total 1.06–1.24 dB/dB while the bands move by over a
  dB/dB).
- **The slope is inside the mechanism's reach, but only just, and the builder must know that.**
  `f_turb·E` grows at `1 + m` dB/dB **near the knee** and at 1.0 well above it. So m ≥ 1.30
  reaches the Giant Beat's 2.30 and m ≥ 0.53 the 602's 1.53. But my check 11 places the knees as
  measured and reads the **local** slope across the ladder: `m = 1.3, knee at −8 dB` gives
  1.14 – 2.25 (mean 1.76) and `m = 0.7, knee at −26 dB` gives 1.01 – 1.17 (mean 1.07). **The
  Giant Beat's 2.30 is at the high end of what one static fraction can do**, reached only within
  a few dB of the knee. So **fit `m` and `E_knee` to the slope PROFILE across the ladder, not to
  a single number**, and report the profile at L4. This is the design's most likely place to need
  a second pass.
- **It is the threshold the data measured, stated as physics.** The Giant Beat's is sharp (f₉₅ at
  20 ms is 630 Hz for takes 02–05 and 2.5–10 kHz for 06–11, the step falling between peaks of
  −24.7 and −21.2 dBFS — confirmed to the take by verify-data); the 602's is absent (broadband
  within 7 ms on all ten takes, slopes +0.006 to +0.011 with r ≤ 0.25). One knee each, one high
  and one low.
- **The ceiling is measured to 2 % and its exponent is robust to the loss law's least certain
  parameter.** Measured on the Giant Beat over all ten takes: **+0.0566 dec/dB, r = +0.91**,
  against +0.0556 predicted at β = 0.6. And **design-physical's graft**, which I confirmed (check
  8): taking each plate's **own** fitted β from its measured T30 ladder gives exponents of
  0.6476 (hat), 0.5587 (ride), **0.6258 (Giant Beat)**, 0.5630 (602) — i.e. **+0.0559 to +0.0648
  dec/dB for every plate of this kit**, and `d/dβ of 2/(3+β)` is only −0.17 per unit β, so even a
  ±0.4 error in β moves the exponent by ±12 %. **The one nonlinear law the data confirms is also
  the one that does not depend on the loss law's least certain parameter.** Fix the exponent at
  0.5556 and fit only `f_ref`.
- **The wash's character is the cascade's own.** The flux pumps each band with narrow-band noise,
  which is what the wash measures as: Gaussian at every level, flutter 35 Hz at 2.5 kHz rising to
  ~90 Hz at 10 kHz and unchanged over the decay, OH_L/OH_R coherence 0.17–0.34 — which is why the
  second noise draw per microphone is not optional.
- **A soft crash is dark for two reasons at once**, both physical: `f_turb → 0`, so almost nothing
  reaches the high bands; and the contact's own spectrum is darker at low speed.

### 4.4 Why the two crashes are two voices: geometry and mass, not a knob

design-physical's argument, **re-derived here without its unpublished taper law** (check 10). The
rim's displacement over the contact against the plate's thickness, `w/h ≈ 3.9·m_stick·v/(Z·h)`,
needs only the published mass and diameter:

| piece | Z_rim | h (mm) | w/h at 0.6 / 2.0 / 6.0 m/s |
|---|---|---|---|
| crash L (Giant Beat) | 14.64 | 0.874 | 0.62 / **2.08** / 6.24 |
| crash R (602 thin) | 20.21 | 1.047 | 0.38 / **1.26** / 3.77 |
| ride (20″) | 27.56 | 1.223 | 0.24 / 0.79 / 2.37 |
| hat top | 15.97 | 0.931 | 0.54 / 1.79 / 5.37 |

Two effects compound — the Giant Beat is **thinner** (lighter at the same diameter) **and** has a
**lower rim impedance** — so at the same stick speed its `w/h` is **1.65×** the 602's.
design-physical quotes 1.85× using a fitted edge thickness; the published mass alone gives the
same conclusion to within 10 %, so **graft the argument and drop the taper refit**. Von Kármán is
linear until `w ≈ h` and is validated to a few times the thickness (Nguyen & Touzé measure a hard
crash at w/h 3–10 at its edge), so the Giant Beat crosses mid-ladder and the 602 only brushes it
at the top — exactly what was measured. **One mechanism, one geometry, two voices, and the
ordering falls out of the plates' own numbers.** The ride's `w/h` crosses 1 only late in its
ladder, which is its measured threshold 4 dB below the top.

### 4.5 The glide

```
omega_i(t) = omega_i,0 * sqrt(1 + beta * E_plate(t)/E_0),     f_i < 400 Hz only
```

re-poled once per control step (~20 modes on the ride, 6 and 15 on the crashes, **0 on the hat**)
— 0.000025 GFLOP/s, nothing. **`beta = 0` is bit-identical.** Values: the **right crash only**,
+4 cents soft to +20…+128 cents hard at 211–317 Hz, relaxing over 0.6–1.5 s, which `E(t)`'s own
decay supplies; the **left crash 0** until its sign is resolved (crash-data could not order it
and verify-data reproduced its negative, unordered traces — a glide wrong in sign is immediately
audible); the ride and the hat **0**.

The reconciliation that justifies the 400 Hz cut: nonlinear-methods said a real cymbal barely
glides (`Γ_l → 0`) and crash-data measured +128 cents. Both are true — `Γ_l → 0` describes a mode
in **steady** oscillation while crash-data measured a **transient** relaxing over 0.6–1.5 s — and
the glide is confined to the low partials of a hard crash stroke in the first few hundred
milliseconds, absent on the ride and hat, absent everywhere after ~0.5 s. (verify-data's own
+35 cents is a lower bound; its method under-reads +128 as +50.)

**Berger's one-tension reduction, which the drums already carry, must NOT be reused on a plate.**
It glides every partial uniformly, which is exactly what these cymbals do not do; and it cannot
feed a mode at rest anyway, because the force on mode i is `−λ_i (dT/m) q_i`, proportional to
`q_i`. That is nonlinear-methods' single most useful negative result.

---

## 5. Cost: stated, not gated

At 48 kHz, one core = 1.00. **No build was run** (the rules forbid it and the slot belongs to
other sessions), so these are state counts against measured per-mode anchors. Anchors: Cantus's
own shipped **f32 phasor voice at 0.0035 % of a core per mode**; model 7's **f64 Verlet at 0.06 %
per mode-step**; gap-methods' measured single-thread throughput on this machine (**45.5 GMAC/s**
peak f32 gemm, **16.8** at transform size, **4.8–18.9** for K × 1500 matvecs).

| item | modes / states | OS | ops a sample | **core** |
|---|---|---|---|---|
| hat top bank, two lanes | 901 | 1 | 14 flop/mode | 0.032 |
| hat bottom bank | 739 | 1 | 14 | 0.026 |
| **the clutch ring, K = 16, azimuthal collapse** | 1 640 + 16 azimuths | 1 | `4(N + K·n_max) + K²` | **0.028 – 0.043** |
| the ring at K = 64 (the reference) | — | 1 | — | 0.071 – 0.108 |
| the resolved chick, ~10 ms, 8 strokes/s | K = 16 | 16–32 | — | 0.006 amortised |
| ride | 1 399 | 1 | 14 | 0.049 |
| crash L | 1 567 | 1 | 14 | 0.055 |
| crash R | 1 324 | 1 | 14 | 0.046 |
| a stick contact, while it lasts (100–300 µs) | one weighted modal sum | 16 | — | 0.0016 – 0.0048 |
| the band chain, 27 bands × 2 lanes, per piece | 27 states | 1 | 3 flop/band | 0.0008 |
| the flux into the modes, per 16-sample step | 5 930 | 1/16 | 3 | 0.006 |
| `field.rs` click/glow/tail, per piece | 13–27 bands × 3 sections × 2 mics | 1 | — | 0.004 |
| the glide, 41 modes under 400 Hz, per step | 41 | 1/16 | 20 | 0.0003 |
| the choke, while a hand is on | one fma per live mode | 1 | — | 0.001 |
| the cull, per 64 samples | 5 930 | 1/64 | 2 | 0.001 |
| **the four systems together** | **5 930 modes** | **1** | | **≈ 0.31 – 0.33 core** |
| the same with the ring at K = 64 | — | | | ≈ 0.36 – 0.40 |

**Reconciling the three designs' totals** (0.24 / 0.42 / 0.52), which was the one place their
arithmetic looked irreconcilable. My check 5 settles it: **the linear bank is 0.21–0.26 core for
the whole kit on every route that uses an exact f32 resonator** (0.208 at Cantus's own shipped
anchor; 0.063–0.237 by flop count depending on which measured throughput applies). The spread is
entirely in **what each design adds on top** — lean adds almost nothing (statistical ring 0.002),
engine adds a **dense** K = 16 ring (0.098), physical adds a collapsed K = 64 ring (0.095) **and**
C = 8 von Kármán stress channels (0.100). Both additions are real design choices, not
disagreements about arithmetic. This design takes the collapsed ring at K = 16 and no stress
channels, which lands at **0.31–0.33 core**.

**A GROOVE COSTS THE SAME.** A physical model costs **per plate, not per stroke**: one plate
struck repeatedly is one state re-excited. A sampled ride on eighths at 120 bpm with a 13 s T60
needs **73–190 overlapping voices**; the modelled one needs **one system**, whatever the density.
Against model 5's measured 1.8–2.0 % a cymbal and 7.7–7.9 % for a busy full kit (ADR 0124), this
is about **4× the cost and constant in the groove**.

**Sample rate**: the same mode count and the same one step a sample at 96 and 192 kHz (an exact
resonator has zero frequency error at any rate), so ×2 and ×4 exactly — 0.62–0.66 and 1.24–1.32
core. Only the contact wants the higher internal rate and it already has it. A higher rate buys
only the band above 24 kHz, which holds 0.003–0.057 % of the delivered energy.

**And `full_kit_cost` has NEVER run at `measured_gen = 7`** — every published per-piece figure in
every report is generation 5. Two lines of test code, timed **beside** generation 5 in the same
run and reported as a **ratio, never fixed milliseconds** (RELEASING L3). It is the first thing
L1 should do after it sounds.

**The economy tiers, in the order I would drop them** (my check 12; each judged blind against the
reference, the reference staying in the build as the truth):

| tier | what it removes | saving | audible cost |
|---|---|---|---|
| 1 | the ring K = 64 → 16 | 0.04 – 0.07 | the arc's texture on the semi-open sizzle alone |
| 2 | the ride's 10–16 kHz as a statistical band | 0.018 | **free** — gap-density showed it is unresolvable in principle there (modal bandwidth 1.08–1.38 Hz against the best resolution a 10 s file gives) and it holds 0.3–0.6 % of the ride's 0.5–2 s energy. Arguably belongs in the reference. |
| 3 | 12 kHz on the ride and both crashes only | 0.038 | 4–7 % of those attacks, 3 % of their tails |
| 4 | the split twins above 3 kHz (one line instead of two) | 0.052 | the 0.2–0.9 Hz beating — audible on an open hat and a ride hum, probably not on a crash |
| 5 | the ring K = 16 → 4 | 0.01 – 0.02 | almost nothing; do it only if the ABX says the arc is inaudible |
| 6 | the second noise draw above 8 kHz | small | the top octaves' stereo width |
| **refused** | **12 kHz on the hi-hat** | — | **its 8–16 kHz carries 18 % of its sustained energy and its loudest third octave is 10 kHz** |
| **refused** | **8 kHz anywhere** | — | **10–28 % of every attack and 8–18 % of the hat's and left crash's tail** |

Tiers 1 + 2 + 3 give **≈ 0.25 core**; all six **≈ 0.20**.

**Culling is nearly worthless on a plate and must not be counted on.** `LET_GO` retires a mode at
**1.83 × T60**, and with the open hat's 4.77 s that is 8.7 s of a 5–10 s life: 0–25 % against the
drum's 50–70 % inside 0.3 s. So the cull is by **masking** — a mode is retired when it falls more
than M dB under its own band's loudest live mode (M starting at 45, set by ABX) — which the
measured per-mode excitation spread of sd 8.4 dB warrants, since it puts a band's modes over a
~40 dB range.

**Memory** is not a constraint but the shape table nearly is. A bronze contact's Hertz disc grows
only 0.8–1.1 mm against the kick's 3 mm `r_c0`, so the spatial low-pass cuts far above 16 kHz and
**`DISCS` can be 8 for a plate instead of the drum's 24**: 4 zones × 3 lands × 8 discs × 1 400
modes in f32 is **537 kB a plate, 2.7 MB for five**, against 1.6 MB a plate at `DISCS 24`. The
banks themselves are ~56 kB a plate.

---

## 6. Identification: from the recordings to the parameters

A new tool family, `tools/tympanum-phys/plate/`, off line, in the `cantus-refs` venv. FITTED and
DERIVED marked at every stage, because the owner's direction is that real physical parameters
are the point.

**Stage 0 — the file.** De-fade by `g(t) = min(1, (T−t)/0.225T)`, exactly linear (confirmed to
0.36–0.51 dB rms against three rival shapes losing by 1.6–16 dB), and **stop at 0.9325 T**.
`t = 0` is the first sample on every channel. On a closed-hat take the fade begins 175–438 ms
after the contact. **The first ~0.1 ms of every contact is unrecorded, so no contact pulse shape
can be fitted from this kit** — the contact's velocity law comes from Hertz theory.

**Stage 1 — the geometry (derived; one solve a piece).** Diameter and mass in; `S`, `h`,
`h_harm`, `D`, `Z`, `dN/df`, `f_c`, `f_dip`, `K_rim`, `σ_te` and the eigenvalue ladder out, by
closed form from §1.3. **`E` is the one fitted elastic constant**, from the identified lines
**below 1.5 kHz only** — so that the bands above 630 Hz, which the judge scores, were never seen
by the fit.

**Stage 2 — the named lines (fitted, per piece).** gap-density's gate: a line is nameable only if
it persists across two disjoint windows of one decay **and** reappears in ≥ 2 **other** takes at
the same frequency, with a sliding chance control under 0.15. By that gate the corpus supports
~60 lines on the hat, ~157 (tip) / ~128 (rest) on the ride, ~40 on the left crash and ~17 on the
right — **4 % to 13 % of the bank**. So the rule is **generate, do not name**, with these pinned:

- **hi-hat, under 1.5 kHz: 94.8, 561.9, 749.9, 1194.9 Hz** — only four survive three takes, so a
  named list cannot carry the hat and it must be **generated from 80 Hz up**. (561.9 Hz is
  hihat-data's 561.82 Hz, their longest-ringing line at T60 14.46 s, found again by an unrelated
  method.)
- **ride, under 1.5 kHz:** 96.5, 116.0, 157.0, **251.3**, 362.6, 413.1, 453.5, 669.8, 690.2,
  842.3, 1027.6, 1070.4, 1192.9, 1204.5, 1238.2, 1242.5, 1291.7, 1303.6, 1399.6, 1454.8 Hz.
  Named **200 Hz – 6 kHz**, generated above, **statistical above 10 kHz**. (251.3 Hz is
  ride-data's published 251.0, recovered by a method with nothing in common.)
- **right crash:** 93.2, 105.4, 137.7, 158.3, 167.1, 190.8, 211.0, 219.2, 251.7, 264.3, 308.7,
  317.0, 325.6, 341.0, 377.9 Hz. Named below 500 Hz, generated above — its 500–1500 Hz yields
  **zero** nameable lines and a chance-corrected count of about zero: it is a wash.
- **left crash:** 174.1, 241.40, 243.32, 248.9, 346.27, 348.28 Hz (two near-degenerate doublets
  split ~2 Hz = 10–14 cents). Named below 500 Hz, generated above.
- **never synthesised as plate modes:** 96.4/115.5/157.1 Hz (ride stand/floor/room), 50 Hz
  (mains), and 114/122/148/179/239/287/296 Hz (room and kit sympathy, including the left crash's
  loudest low peak at 148.7 Hz). The hat's 52.1–53.8 Hz belongs to the **assembly source**,
  because it is driven by the stroke.

**Two measurement rules the pipeline must carry**, both paid for in this round:

- **Never validate a partial detector below the density you then claim.** hihat-data's estimator
  was self-tested at 40/kHz and used to claim 300/kHz; run on **decaying band noise containing no
  partials at all**, at the open hat's own 75 dB signal-to-floor ratio, it keeps **356
  partials/kHz, 427 of 427 spurious**. The gate that saved its self-test rejected 428 of 441
  candidates at 49 dB SNR and **0 of 429** at 75 dB.
- **Use a window whose side lobes are below the material's floor.** Hann (−31 dB) recovered
  **278 ± 12** per kHz from a 50/kHz bank; Blackman-Harris (−92 dB) returns **50 ± 3**. A factor
  **5.6** from the window alone.

**Stage 3 — the loss curve (fitted, per piece, per third octave).** Floor-subtracted Schroeder
T30 with **the fall actually available quoted beside every value**, on the close microphone and
one overhead, at the softest, middle and hardest take. Never the raw file past 0.9325 T; never a
ride decay from a soft take. The ride's law is cut at 10 kHz and the top two bands fitted
separately. **β is fitted jointly against the arrest slope** (§1.5).

**Stage 4 — the modal share (measured).** `mix_b` from the sd of `10·log10|X|²` per band against
its own synthetic references (§1.9).

**Stage 5 — the zones (derived).** The mode shapes at each triangulated strike radius. The
measured zone weights must come out as **predictions**: the bell's +13 to +18 dB at 198–300 Hz
and 1.6–5 kHz over 0–20 ms; the shank's +20 to +34 dB at 79–250 Hz from 20 ms; `Ride_rest`'s
−9 dB at 200–800 Hz with 1.3–1.5× the ring.

**Stage 6 — the contact and the velocity law (fitted, two numbers an articulation).** The tip's
stiffness and effective mass from the attack **colour**, never from a width. The velocity law
from gap-speed's impulse ladder, with one absolute anchor left open.

**Stage 7 — the gains (fitted, above 630 Hz only).** One gain and tilt a microphone. This rules
out `cells.py`'s 35–200 Hz anchor; the low bands come out of the fit and get their own bleed and
assembly source.

**Stage 8 — the judge.** `pair.py --plate` (stretches to 8 s, bands to 16 kHz), then `cells.py`
with the plate's own gain anchor at **2–8 kHz over 20–200 ms**, then the field.

### The bar, and the error to expect

**The bar, corrected by verify-data**: above 630 Hz two strokes of nearly equal energy differ by
only **0.95–1.48 dB** rms per third octave (hat 1.41/0.95/1.01, ride 1.11, crashes 1.48/1.38).
Below 160 Hz they differ by 2.6–6.8 dB and **that movement is bleed and the stand** — those bands
come out of the gain fit and out of the score. "2–3 dB per band is within the recordings'
scatter" was too lenient by a factor two.

| piece | bar above 630 Hz | expected at the first delivery | where the error sits |
|---|---|---|---|
| ride, bow, soft (linear) | 1.5 dB | **1.5 – 2.5** | the top two octaves (the published law is refuted there) |
| ride, bell | 2.4 dB | **1.2 – 2.0** | the easiest win: 99 % modal, T60s are the tip's |
| ride, hard (above threshold) | 1.5 dB | **2.0 – 3.0** | the swell's timing and the 2 kHz band's share |
| ride, edge | 3.5 dB | **2.5 – 4.0** | `Ride_rest` is a prediction; three takes only |
| open hat | 1.5 dB | **1.5 – 2.5** | the best-measured decay in the corpus (73–81 dB of fall at 16 kHz) |
| semi-open hat | 1.5 dB | **2.0 – 3.0** | the fitted frequency-shaped contact resistance, three anchors |
| closed hat | 1.5 dB | **2.5 – 4.0** | its own take-to-take D30 scatter is **1.8×** between neighbours, which IS the floor |
| chick | 1.5 dB | **2.5 – 4.0** | six takes, a 7 ms rise nobody has modelled |
| crash R (602) | 2.4 dB | **2.2 – 3.2** | mostly the **linear** plate — the best diagnostic in the kit |
| crash L (Giant Beat) | 2.4 dB | **2.5 – 3.5** | the largest gap; the published cascade's own floor is 3.79 dB |

**design-lean's own fits of its exact form to the same files** give 2.98 dB (ride, 14 takes × 19
bands × 117 frames), 3.71 (crash R) and 4.56 (crash L) — against a fitted level-independent
cascade's 2.79–2.82 and 4.18. So **the honest expectation is at the bar above 4 kHz, 1 dB over it
in the mids, and 1–2 dB over it on the Giant Beat at the first delivery**, before the
identification is fitted piece by piece rather than by three-parameter shapes. That is the number
each delivery must beat, and **the gap is where the days go.**

**One honesty about the bar itself**, which is verify-data's owed experiment and belongs in L1:
1.0–1.5 dB is a **physical** scatter, not an audibility threshold, and nobody has measured the
latter. Resynthesise one cymbal's cells with a **known** per-band error (0.5, 1, 2, 4 dB, random
per band, fixed per trial) and ABX against the recording; the error at which detection falls to
75 % is the real bar. The cells are on disk and the `abx_kit` page exists — it is cheap, and it
would tell the round whether 2.5 dB on a closed hat is a failure or a floor.

---

## 7. Tests, written first

### 7.1 Nulls — every one bit-exact, tolerance 0

| test | threshold |
|---|---|
| T‑1 `c_b = 0` (the chain) | the linear plate, **bit-identical** |
| T‑2 `f_turb`'s `E_knee = inf` | **bit-identical** to the linear plate |
| T‑3 the arrest ceiling above 16 kHz | **bit-identical** to no ceiling |
| T‑4 `beta = 0` (the glide) | **bit-identical** |
| T‑5 `R_grab = 0`, and a choke that never arrives | **not one sample touched** |
| T‑6 `mix_b = 1` | the field's noise contributes exactly nothing |
| T‑7 **the hi-hat's gap beyond the pedal's travel** | the voice equals **two free plates rendered alone and summed, bit-identical**: at `d ≥ gap_open` no contact is ever evaluated |
| T‑8 **a hat left alone, pedal swept over its whole range** | **silent to the bit** — structural, because only `df` moves the body |
| T‑9 `ratio = 1, ring = 1` | `voice()` reproduces the stored poles **bit for bit** |
| T‑10 the assembly/stand source at 0 | **bit-identical** |
| T‑11 the second noise draw with the same seed | reproduces the one-draw path exactly, so the change is provable |
| T‑12 `sympathy = 0` | each plate alone, to the bit |
| T‑13 every control at its identified value | touches no sample |
| T‑14 `model` 1 and 2 with the plate in the build | **no golden hash moves** — no golden holds Tympanum's modelled kits, and Pulsus's own goldens are model 1/2/v14 kits whose pads have `measured == 0`. `DSP_VERSION` still gains a row with the measured size of the change. |

### 7.2 The laws the engine must obey

| test | threshold |
|---|---|
| T‑15 block size | 1, 7, 64, 480, 4 096 and random render the **same bits, tolerance 0** |
| T‑16 offline = real time; parallel = serial | **bit-identical** |
| T‑17 rates | 44.1 / 48 / 96 / 192 kHz each stable with the **same mode set**, and the rendered frequency within **0.1 cent at 16 kHz** — the assertion that stops anyone "optimising" back to Verlet (+88.5 cents at OS 2) |
| T‑18 the rendered T60 | within **2 %** of the specified, per third octave — the f32-pole test |
| T‑19 determinism | the same bits on Windows, Linux and macOS (`cantus_dsp::math` only; every draw from a count and a salt) |
| T‑20 real time | `rt_memory` counts **zero** allocation, lock and I/O; every loop bounded — the contact is one division, the ring one Cholesky solve of fixed size plus one tabulated `Q` a point per 64 samples, the chain 27 states. **Nothing iterates to convergence.** |
| T‑21 **passivity on the NET energy over a stretch** | once every contact has left, the total never rises over any 64-sample stretch. **Never frame to frame**: verify-data measured the real cymbal's radiated total wandering **up by 0.25–0.57 dB** between consecutive frames, 0.17–0.47 dB of it after 40 ms, from beating between near-degenerate modes — a monotonicity test would fail **on the recording itself** |
| T‑22 the chain's bookkeeping | `Σ_b (Φ_{b−1} − Φ_b) = −Φ_last` to 1e−12, and the energy injected into the modes equals the energy removed from the reservoir to 1e−12 |
| T‑23 rest | exact silence and stays (`LET_GO` 1e−11 while the beater is off; rest 1e−14 with both fields quiet), inside 600 blocks of 4 800 = 60 s |
| T‑24 the level law | 17 velocities through the engine's render, monotone on three seeds, each step within **±1.5 dB** of the reference's, for tables **1, 2 and 3** added to 4–8. (`table % 16` is **ruled out** for the jazz kit: 22 % 16 = 6 = tom 1, which breaks two existing assertions.) |

### 7.3 The tests that would catch a wrong mechanism

These are the design's real gates and **none of them needs a listener.**

| test | threshold, from the measurement |
|---|---|
| T‑25 **conservation** (§4.1a, rendered over a 20 dB ladder) | hat open and semi-open **total 0.85–1.10** dB/dB in every window with no group outside 0.8–1.1; ride total **0.90–1.10** with groups inside 0.8–1.15; **closed hat total rising to 1.4–1.8** at 100–400 ms with every group moving together; each crash's total **1.0–1.3** while 8–16 kHz reaches 1.5–2.3 and 400 Hz–1.26 kHz falls to 0.4–0.8 |
| T‑26 **the linear envelope** (§4.1b, rendered) | hat open/semi: **0 of 16** bands outside the attack's range in every window. Ride: **≤ 1 of 16**, worst +0.2 to +0.4 at 500 Hz. Each crash: **2–7** bands outside at 100–400 ms, growing to **+0.78 / +0.88** by 400–900 ms |
| T‑27 **the hat's sign flip, from ONE signed gap with nothing fitted per state** | `dR/dx` **negative** (−2.0 to −4.3 dB/s per dB) for closed and closed-shank, **positive** (+0.4 to +1.0) for semi-open in the 20–200 ms window, **zero** (±0.1) for open. **The delivery's real gate.** |
| T‑28 **gap-speed's four numbers** | over a 21 dB closed-hat ladder: broadband 100–200 ms **1.5–1.6** dB/dB, 0–10 ms **1.0–1.2**, **every** band ≥ 1.0 at 100–200 ms (a cascade would push one below), `d(dL/dx)/dt = +2.1 to +2.9` per second |
| T‑29 **the pedal's continuity** | CC4 swept 0 → 127 in 128 steps moves T30 at 8 kHz **monotonically** between the closed (0.24–0.33 s) and open (6.1–7.5 s) values, with **no step over 1.5 dB of decay rate** and **no third-octave step over 0.5 dB** between neighbours. The test the three measured anchors cannot provide. |
| T‑30 the pedal's three anchors | T30 at 4 kHz **0.33 / 1.82 / 7.45 s** (a 1 : 5.5 : 22.6 span) and at 99 Hz **0.33 / 3.18 / 8.82 s**, each within **15 %** |
| T‑31 the damping factor's shape | open-to-semi-open **frequency-shaped**: 2.5 at 198 Hz → 4.2 at 4 kHz → 3.1 at 16 kHz, ± 0.5 |
| T‑32 the closed hat does not keep the open hat's partials | the rendered closed state matched against the rendered open state scores **0.09–0.20** by verify-data's matched-comb statistic, **not** 0.35–0.52 |
| T‑33 the closed hat is noise | KS against a normal ≤ **0.015** after envelope normalisation, kurtosis **2.94–3.12**, crest **9.3–10.6 dB**, envelope peak-to-median **14–25 dB**, event rate 0.4–2.7× a matched reference |
| T‑34 **the chick is NOT noise** | envelope peak-to-median **31.9 dB at 4 kHz and 36.0 at 8 kHz** (±4), kurtosis **3.40–3.67**, a close-microphone rise to −20 dB taking **7 ± 2 ms** (308 samples, not 2–14), a **falling** first-3 ms tilt (−3.2 to −3.9 dB/octave), and darker when harder (dB/dB ~1.7 under 100 Hz against ~0.4 at 4 kHz) |
| T‑35 the pre-knock | **300–1000 Hz, beginning 1–3 ms before contact, 20–35 dB over the floor on a far microphone, and 0 in the hat's own close lane** |
| T‑36 the over-damping sweep, before any listening | preload 1–10 N at K = 4/8/16: the fitted duty lands at **0.8–3.1 %** and the frequency trend of the excess **rises ×1.9** (a compliance in series would fall as 1/ω², a viscous film would be flat — this one measurement separates intermittency from softness) |
| T‑37 the ride's threshold | the tilt at 300–400 ms flips by **6 dB (close) / 8 dB (OH_R)** between the velocities whose peaks are −20.8 and −18.7 dBFS |
| T‑38 the swell's shape | the 1.6 kHz band's rise over its own 20 ms value grows from 0.8–2 dB at the softest to 7–13 dB at the hardest, **peaking 90–370 ms after the contact** |
| T‑39 the ride's lows ring | T30 at 63–250 Hz **≥ 6 s** (recorded 6.8–9.5; model 5 gave 0.3–3.0) |
| T‑40 the bell is modal | its 0.15–2.15 s residual against an exponential ≤ **0.05** (measured 0.011 against the edge's 0.58) |
| T‑41 the zones share lines | bell, bow and edge share their strong lines to **±1 Hz** with weights differing up to 18 dB, the bell's third-octave T60s matching the bow's, a cross-piece control at **0** |
| T‑42 `Ride_rest` as a prediction | **−9 dB at 200–800 Hz against an equal-peak tip stroke, with 1.3–1.5× the ring** — not a fitted weight |
| T‑43 the re-strike | eight strokes at 200 ms never lose level against one, on three seeds |
| T‑44 the arrest ceiling | f₉₅ at a **fixed 20 ms** rises **+0.0566 ± 0.015 dec/dB** with r ≥ 0.85 on the Giant Beat and **+0.006 ± 0.015** on the 602. **No assertion on the time to cross 4 kHz** — only a comment saying the measure is an artefact of excluding the broadband click |
| T‑45 the crash grows after the attack | **≥ 30 %** of band cells rise more than 3 dB after 15 ms (measured 43.9 %, median +10.8 dB at 6.3 kHz) |
| T‑46 the wash's character | envelope-normalised kurtosis **2.65–2.98** at every level early and late; flutter **35 Hz at 2.5 kHz rising to ~90 Hz at 10 kHz** and unchanged over the decay; OH_L/OH_R coherence **0.17–0.34**; waveform correlation between strokes at chance (0.06–0.36) with envelope correlation 0.4–0.89 rising with frequency |
| T‑47 the two crashes are two voices | at the same velocity the Giant Beat's top-octave slope is **1.5–2.3** dB/dB and the 602's **1.0–1.2**, with the Giant Beat's knee inside the ladder and the 602's below it |
| T‑48 the choke's ladder | R = 10/20/50/100/200 N·s/m at the rim gives T60 **292/146/58/29/15 ms**, ±20 % |
| T‑49 stroke to stroke | third-octave spectrum of the first 200 ms varies **1.0–1.5 dB** rms above 630 Hz (hat, ride) and 2.0–2.4 (crashes), with **nothing below 160 Hz randomised** and **frequencies fixed to ±1.5 cents** |

### 7.4 What an outside source pins

| quantity | outside source | tolerance |
|---|---|---|
| the free-edge eigenvalue ladder | **Leissa, NASA SP‑160**, eight published values | ≤ 0.4 % |
| the same, independently | Ducceschi & Touzé 2015's mode indices 846/881/715 for (0,18)/(24,8)/(50,0) | ≤ 4 % |
| the mode count | Weyl, `N(λ) = λ/4 + 0.853√λ − 1.21`, leading term exact | 2 modes in 665 at λ = 2 500 |
| the alloys | **Paiste's own series pages**: Formula 602 = CuSn20, Giant Beat = CuSn8 | exact |
| the sizes offered | Paiste: 602 Medium Hi-Hat is **14 or 15 in only**; no Giant Beat crash below 18 in | exact |
| the masses | **cymbal.wiki**, 13 model pages, with n and spread | medians, n = 1–28 |
| measured thicknesses | **Nguyen & Touzé 2019** (calliper): crash edge 0.5–0.9 mm, centre 0.9–1.4, ride to 1.5 | bracket |
| Hertz contact time | the closed form `x_max = (5mv²/4k)^0.4`, `t_c = 2.9432 x_max/v`, `FWHM/t_c = 0.549` | 3 digits |
| the published strike | raised cosine 1 ms at 100 N, 0.8 ms at 300 N (Ducceschi & Touzé); Kaselouris 1 ms at 90 N | bracket |
| thermoelastic loss | `Δ_E = Eα²T₀/ρC_p = 2.9049e−3`, `T60 = 13.8τ/Δ_E` — and the honest share: 35 % (hat), 56 % (ride), 66–77 % (crashes) | derivation |
| the shell's ring frequency | `f_ring = c_p/(2πR_s)` = 562–873 Hz, above which a flat free plate is fair | bracket |
| the choke's resistance | a hand's mechanical resistance, 10–100 N·s/m, against the derived 58/87/121 at the rim | order |
| the arrest exponent | wave turbulence, `w_max ~ E^{2/(3+β)}`, β = 0.6 → 0.5556; and 0.559–0.648 from each plate's own β | **2 %** |
| the squeeze film's own validity | `σ_sq = 12μωL²/(p_a g²) < 1` — asserted at every operating point any film term is ever used at | derivation |

### 7.5 End to end, through `CantusApp::assemble`

| test | threshold |
|---|---|
| T‑50 | a new Tympanum at `model` 3 plays **every cymbal pad of both kits**; CC4 moves the hat; the ride's four articulations differ; a note-off chokes the crash; live = offline at blocks 512 and 333 |
| T‑51 **the mono-microphone test** | the hi-hat's and the ride's own close microphones (mono channels) **receive the plate** — assert each lane is not silent. **This is the test that would have caught §0.4, and nothing in the suite does today.** |
| T‑52 the flatness gate | crash 4–12 kHz over 0.15–0.40 s **> 0.03** (`tympanum_e2e.rs:541`); closed hat over 2.01–2.13 s **> 0.15** (`:548`). The **target is DRSKit's own 0.12–0.24**, not the gate — treat anything under 0.10 as a fail by this design's own standard even though the test passes (model 4's rejected cymbal was 0.002). And the **0.1 at `:563` is the crash tail's L/R correlation**, which must stay > 0.1 with the side lane live. |
| T‑53 the two assertions that must flip | `tympanum_e2e.rs:742-746` ("the closed hat under model 3 plays model 2's") and `:747-751` ("the crash") become inequalities — **each in the delivery that replaces that table, never earlier** |
| T‑54 `inst_contract`, already live | its six random specs draw `model` from 1–3, so a plate is under split invariance at blocks of 1/7/4096/random and under "rest within 60 s with a heavy chord striking every cymbal at once" **the day it exists** |
| T‑55 the paperwork | schema with a migration even if it writes nothing, `fixtures/vN.cantus`, every old fixture still loading, the undo fuzz over the model switch, both locales line-for-line parallel with the i18n test green |
| T‑56 the cost | `full_kit_cost` at `measured_gen 7` timed **beside** gen 5 in the same run, reported as a **ratio** |

---

## 8. Files, and who owns which

**New, under `crates/cantus-dsp/src/`:**

| file | purpose | ~lines |
|---|---|---|
| `pulsus_struck_plate.rs` | `struck::plate::Plate`: the exact resonator, the two observation weights, the zone shape table, the stick contact, the choke, the glide, the cull, the chain hook, `voice(ratio, ring)` | 640 |
| `pulsus_struck_plate_ring.rs` | the hi-hat's clutch ring: the live gap, the arc geometry, the **azimuthal collapse**, the constant K×K Cholesky, the duty statistic and its `Q`, the resolved chick, the assembly source | 420 |
| `pulsus_struck_plate_wash.rs` | the turbulent fraction, the arrest ceiling, the band chain's fourth feed, `mix_b` and the flux into the modes | 240 |
| `pulsus_struck_plate_hat_data.rs` | generated: the hat pair's mode laws, pinned lines, loss curves, ring geometry, assembly source | 260 |
| `pulsus_struck_plate_ride_data.rs` | generated: the ride's lines, zones, loss curve, knee, `mix_b` | 240 |
| `pulsus_struck_plate_crash_l_data.rs`, `..._crash_r_data.rs` | generated: each crash's lines, loss curve, knee, ceiling, chain rates, glide | 220 each |
| `pulsus_struck_plate_tests.rs` | §7.1–7.3 as tests | 560 |

The data files stay ~250 lines because **the mode set is generated in `Plate::new`** from a law
plus the pinned lines, not tabulated (§1.4).

**New, under `tools/tympanum-phys/plate/`:** `plate.py` (the Python twin of the Rust voice, as
`head.py` is the drum's), `ident_plate.py` (§6's eight stages), `emit_plate.py` (the Rust data
files, as `emit_kick.py` does), `zone_fit.py`, `ring.py`. `pair.py` **unchanged** — `--plate`
already exists and is the judge.

**New, elsewhere:** `docs/adr/0169-tympanum-the-struck-plate.md` (~180 lines);
`crates/cantus-ui/locales/areas/tympanum_plate.{en,es}.txt` (~40 lines each, line-for-line
parallel); `docs/beta-checklist.md` entries (§11).

**Existing, and what I need of each owner. `pulsus_struck.rs` needs ONE line** — the round's
hottest file keeps its single owner:

| file | owner | what I need | if the answer is no |
|---|---|---|---|
| `pulsus_struck.rs` | the drum's | **one line**: `pub(crate) mod plate;` beside `:28-36`. Nothing else: `struck::plate` is a descendant of `struck` and reaches `LET_GO` (`:53`), `DISCS` (`:55`), `LANDS` (`:59`), `interp_loss` (`:202`), `dot` (`:546`) by Rust's ancestor rule | — |
| `pulsus_struck_kit.rs` | the kit's | **four edits, ~90 lines.** (a) `enum Voice { Drum(Drum), Plate(plate::Plate) }` with **nine** delegating arms (`new, voice, strike_at, active, wake, render_among, render_mix, reset, clone`) — an **enum, not a trait**, because the hot loop borrows two pieces at a time (`:319-345`) and `Bank` is `Clone + Debug` under `forbid(unsafe_code)`. (b) `Strike` grows **two** fields, `openness: f32` and `foot: bool`. (c) **the side lane**: `lane_s: Vec<f32>` + `side: bool` on `Piece` (1 KB a piece), emitted as `left = main + side`, `right = main − side`, with a drum's path byte-for-byte today's (`side = false`). (d) **`APART`/`HEARS` widened from `[5]`** and every `.min(4)` removed (`:76-87, :325, :328, :341, :344`) | (a) a second `plate::Bank` beside the drums', +260 lines and two clocks to keep in step, losing cross-piece sympathy. **(c) has NO fallback** — without it a plate is silent in its own close microphone (§0.4), so it must be agreed **before L1 starts**. (d) without it a plate silently inherits Floor 2's distances and `hears[4] = 0.0` |
| `pulsus_struck_field.rs` | shared with the drums | **two additive generalisations, ~40 lines**, both null at zero: a **second uncorrelated noise draw** (one `u32` and one `Third` a band) and **the chain as a fourth feed** in `tick` (3 flops a band) | a `pulsus_struck_plate_field.rs` copy, +190 lines, duplicating a module I would rather share — and then the drums never get the chain if they ever want it |
| `pulsus.rs` | — | **five lines**: the two new `Strike` fields filled from the already-resolved context (`ctx.openness`, `s.measured & MEASURED_FOOT != 0`), dropping the guard that blocks a foot hit before `strike_struck` (`:771`), and routing `controller`/`note_off` to the struck bank's `pedal(d)` and `grab(R)`; plus a struck twin of `m.ringing` | the hat has no pedal and the cymbals no choke: not shippable |
| `cantus-core/src/inst/tympanum_voicing.rs` | — | the ride's `"edge"` must stop resolving to `zone 0.0` (the bow) — it is a distinct zone, 265 mm from the bell | the ride ships with three zones instead of four |
| `cantus-ui/.../tympanum_cards.rs` | the UI's | two live repairs: the openness card's `tight` and `half` stops match no articulation and do nothing; and show the **live CC** rather than the articulation last played | leave them; they are not this design's to force |
| `locales/areas/tympanum.{en,es}.txt` | — | rewrite `:269-270` in **both** 270-line files — `model_7` and `model_7_tip` still say "the other pieces play model 6" / "Las demás piezas tocan el modelo 6" | — |
| `cantus-project/src/format.rs` | — | **the schema bump, in L5 and not before** (§11) | the parameters stay derived from the piece id and the player loses them |
| `crates/cantus-ui/tests/tympanum_e2e.rs` | — | T‑51 added; `:742-746` and `:747-751` flipped per delivery | — |
| `pulsus_struck_kit_tests.rs` | — | tables 1, 2, 3 added to the law, chunk and rest tests | — |
| `docs/round43/tympanum.md`, `docs/BACKLOG-excellence.md` | — | the round's log and the economy tiers | — |

**Nothing is modified in `field.rs`'s existing behaviour, `wires.rs`, `uneven.rs` or
`bessel.rs`**, and no file outside `crates/cantus-dsp`, `crates/cantus-core`,
`crates/cantus-ui`, `cantus-project`, `docs/` and `tools/` is touched.

**Two things I do NOT need.** struck-reuse's refactor 9 (lifting `Head`'s integrator into a
shared `Modal` type): **do not take it this round** — a plate's integrator is a different scheme
(exact resonator against f64 Verlet), so the shared type would be a shared **name** over two
different kernels; write `plate::Modal` fresh and revisit when both are known. And
`uneven::eigen`: cyclic Jacobi is O(n³) per sweep up to 60 sweeps, fine at the kick's ~40 modes
and **minutes at 1 400**, which `Bank::new` cannot pay. Use it for the 20–40 identified lines
under 250 Hz only, and a one-line statistical split law above.

**One thing worth saying plainly about the blast radius**: `room_send` gives a struck piece 0.15
instead of 0.6 because it is keyed on the pad's `model == 5` and a modelled kit's pads stay
model 5 — so a struck plate inherits a recording's room share although it carries no room. The
drums already live with this; for the plates it should be a deliberate choice, and it is one line.

---

## 9. Deliveries, in order

Each adds **exactly one mechanism** and ends in
`F:\projects\cantus-work\listen\tympanum-r43\eN\` with `escuchar.html` (Spanish, named), the
piece before (model 1 or 2) and after beside the four recorded kits at pp, mf and ff plus one
groove at one loudness, `ABX-Tympanum-eN.zip` (16 trials), the element page rerun and the numbers
before and after. **Done = the element gate green and the owner under 12 right of 16.**

**I propose one change to the plan's E6 → E7 → E8 order: the ride's bow first, not the hi-hat.**
The plan put the hat first because it is the busiest piece of a groove — a cost argument, written
before these measurements. All three designs independently proposed starting elsewhere, and the
reason is sound: the hat is the **hardest** piece and the only one needing two plates and a ring,
while **nonlinear-methods' sharpest observation is that the ride's three measured deficits are all
LINEAR failures of model 5's bank** and may be most of the win. Between design-lean's and
design-engine's "the ride's bow" and design-physical's "the 602 crash", I take **the ride's bow**:
it has the **best-measured decay law in the corpus** (±16 % from 250 Hz to 10 kHz over 113
points), **157 nameable lines** against the 602 crash's 17, the clearest zone evidence, and it
sits below its own threshold. The 602 crash's own fit floor is 3.17 dB, so a miss there is
ambiguous between the bank and the identification; on the ride's bow it is not.

| # | delivery | what the owner hears | the gate | days |
|---|---|---|---|---|
| **L1** | **The plate voice, linear, on the ride's bow.** One plate, one zone, the exact resonator, the stick contact, **both lanes**, the bank wiring, the e2e path, the generated mode set, the loss law | a soft ride tip beside DRSKit's takes 02–08 (all below the threshold) at pp and mf, heard through the Ride mic, the overheads **and the mono room** — so the two lanes are audible as what they are; lows that ring 13 s where model 5's die in 0.3–3 s | **T‑51 first** (a plate silent in its own close mic fails before anything else is judged), then T‑1…T‑24, T‑49, T‑52, T‑54, T‑56 and §7.4's outside sources. `pair.py --plate` **≤ 2.5 dB** above 630 Hz; rendered T60 within 2 %; ABX **< 12/16**. Plus verify-data's owed per-band-error ABX, run once, to calibrate the bar for everything after | 5 |
| **L2** | **The ride whole: four zones, the bell, the edge, the choke, the re-strike, and one very-low-knee turbulent fraction** | a bell ping, a bow, a shank, an **edge**; a hand coming down on the rim mid-ring; eight strokes at 200 ms against one; the swell appearing at the threshold rather than by interpolation | T‑37…T‑43, T‑48, T‑25, T‑26 (ride: ≤ 1 band outside). **The real gate is T‑42**: `Ride_rest`'s −9 dB at 200–800 Hz with 1.3–1.5× the ring must come out as a **prediction** of one mode set with per-zone weights, not as a fitted weight. Bell ≤ 2.0 dB; ABX < 12/16 on bow, bell and a jazz pattern | 5 |
| **L3** | **The hi-hat: two plates, the clutch ring, the continuous pedal, the chick** | CC4 swept slowly from shut to open with the stick playing sixteenths through it — one continuous instrument, no step anywhere; the hat ringing **longer** when hit harder closed and **shorter** semi-open; a chick with a real 7 ms cushioned rise; the pre-knock on the room mics and absent from the hat mic | **T‑36 before any listening** (the duty must land at 0.8–3.1 % and the frequency trend rise ×1.9), then T‑7, T‑8, T‑27…T‑35, T‑25 (closed total rising to 1.4–1.8), T‑26 (hat open/semi: **0 of 16**). **The real gate is T‑27**: both signs from one signed gap **with no coefficient changed between states**. The three anchors within 15 %; closed-hat flatness > 0.15. ABX < 12/16 on each of closed, semi-open, open and the chick. `:742-746` flips here | 7 |
| **L4** | **The two crashes: one static nonlinearity each, two data files** | soft = dark, hard = a wash on the Giant Beat; the 602 barely moving between the same two velocities; a crash struck twice; the 602's lows starting a little sharp and relaxing over about a second, the Giant Beat's not gliding at all | T‑44…T‑47, T‑2, T‑3, T‑4, T‑25, T‑26 (2–7 bands outside, growing to +0.78/+0.88). **Fit `m` and `E_knee` to the SLOPE PROFILE across the ladder, not to a single number** (§4.3), and report the profile. ≤ 2.4 dB over 23 bands × the ladder; flatness reported beside DRSKit's 0.12–0.24. ABX < 12/16 on each crash separately. The **re-strike question put in front of the owner's ear here**, since nothing in the corpus measures it. `:747-751` flips here | 5 |
| **L5** | **The set, the economy tiers, the cost, the paperwork** | the nine GMD grooves with every cymbal generated, beside the recorded kits; each cymbal's diameter, mass, thickness and bell and the hat's gap live in the Kit view, with the identified value as the null; the same grooves at each economy tier | the whole suite; each of the six tiers blind **against the quality tier** (< 12/16) or it is not shipped, with the quality tier staying in the build as the truth; `full_kit_cost` at gen 7 beside gen 5 in the same run as a **ratio**; the schema bump with its migration, `fixtures/vN.cantus` and every old fixture loading; both locales green; the dead openness stops and the inert choke group repaired; the MUSHRA with the commercial instruments the owner can install | 5 |

**27 days.** L1 and L2 merge into the round's integration branch as their tests go green, and
**the integrated-tree review runs after L3** — when the ring and the two-plate coupling are in
the tree, which is where the cross-feature bugs live. **L1 and L2 alone are a defensible round**:
they replace the ride with a real plate and prove or kill the shared voice, leaving the hat and
the crashes on their measured tables with both e2e assertions still pinned.

**One sequencing discipline**: flip each e2e assertion **in the delivery that replaces that
table and never earlier**. Between L1 and L5 the tree is always in a state where some cymbals are
modelled and the rest are measured, and `inst_contract`'s split invariance and 60 s rest hold over
both.

---

## 10. Risks, each with the experiment that retires it

| # | risk | the experiment |
|---|---|---|
| **R‑1** | **The crash's wash sounds too orderly.** The nonlinearity is static per strike, so the chain's timing is identical at every level and from stroke to stroke. If the owner's ear wants the wash to **churn**, a running term is needed — and the crash is where this design was always most at risk. | Measure before listening: render the Giant Beat at ff beside DRSKit and compare the **flutter rate** (35 Hz at 2.5 kHz rising to ~90 Hz at 10 kHz, unchanged over the decay) and the envelope-normalised kurtosis (2.65–2.98). If the rate is right and the distribution Gaussian and it **still** sounds orderly, the next term is a slow random modulation of the chain's rates — one `u32` a band from the hit's salt, still outside any loop, still with an exact null. Only if that fails does a per-sample nonlinearity become necessary, and then it arrives with the two tests of §11. |
| **R‑2** | **The Giant Beat's 2.30 dB/dB is beyond one static fraction.** My check 11 shows `1 + m` is reached only within a few dB of the knee; averaged over a 20 dB ladder a single `f_turb` gives 1.5–2.0. | Fit `m` and `E_knee` to the measured **slope profile** (the local dB/dB at each rung) rather than to the peak slope, offline, before any Rust — one afternoon on `wash.json`, which is already on disk. If no `(m, E_knee)` reproduces the profile to 0.3 dB/dB, the fraction gains one more static term (a second knee, or `f_max` feeding back into the split), still per strike. |
| **R‑3** | **The clutch ring over-damps or under-damps the closed hat.** The window is narrow: a rigid point is ×4.1–7.7 too much, eight points ×32–62, sixty-four ×259–492 (§2.3). If the real contact is stiffer or more continuous than ~1–3 % of duty, the closed hat comes out dead. | T‑36, rendered, before any listening. Then the hardware step, which is **the only direct test**: press a real hat's rim with 100/200/500 g and read the deflection against a fixed reference, and repeat near the bell to separate the dome's contribution. The design is robust in one direction: if the real `c` is larger than 3.25 then K **falls** and the model gets cheaper, not wrong. |
| **R‑4** | **The ×1.9 frequency trend of the closed hat's excess is fitted, not derived.** No candidate mechanism predicts it with the right sign (§2.3). | Measure the trend's own mechanism: render with the duty's `φ_rim²` weighting alone and read how much of the ×1.9 it supplies. If it supplies most of it the curve is nearly flat and the fit is cosmetic; if it supplies little, the remaining candidate is micro-slip at the contact, which is one more scalar and belongs in the ADR as the hat's one named fitted curve. |
| **R‑5** | **A re-strike may not cascade faster.** Nothing in DRSKit measures it (single strokes only), and a drummer's ride pattern and a double-stroke crash are nothing but re-strikes. The largest hole the corpus cannot close. | Strike a crash twice at 200 ms and measure whether f₉₅ at 20 ms after the **second** stroke exceeds what the second stroke's own energy predicts through the ceiling. If it does, `E_eff = E_stroke + kappa·E_ringing` — one more term in the same static expression, still per strike, null at `kappa = 0`. **First thing in front of the owner's ear in L4**; if a recording can be made (one cymbal, two strokes, six intervals) it settles the coefficient too. |
| **R‑6** | **The ride's 500 Hz residue may be the plate, not bleed** (§3.3). | Re-measure that band three ways with the bleed separated: on `Ride_rest` (an edge stroke, which drives the lows 20–34 dB harder), on the two overheads (whose bleed share differs from the close mic's by 8–13 dB), and against the kick and snare takes on the same channel (ride-data measured everything under 200 Hz on the ride mic during a ride stroke as 20–30 dB below what a kick or snare puts there). If the residue survives all three, the knee it already has is the answer and only its value moves. |
| **R‑7** | **A generated lattice may sound synthetic.** 96 % of the hat's modes and 87 % of the ride's are generated. | Synthesise one ride twice in `plate.py` — a pure jittered lattice against the 157 named lines pinned with the lattice between — and compare both with verify-data's **matched-comb z-score** against DRSKit's own fine-structure stability (0.23–0.28), then ABX. No build; half a day. |
| **R‑8** | **The field's glow has no plate analogue**, and replacing it with a fitted bending-energy excess is the one fitted quantity in the audio path with no physical anchor — exactly what the owner rejected in the table-based generations. | **Null it first**: render with the glow at zero and measure the element gate with the modal bank and the contact alone. The glow is then allowed only the residue the gate still misses, and its share of each band is reported at the delivery. If the residue is already under the bar, **drop the glow entirely** — a real possibility, since the plate's 1 400 modes carry structure the drum's sparse bank never had. |
| **R‑9** | **The side lane may break the e2e L/R correlation gate** (`corr > 0.1` on the crash's tail) — a green-to-red flip on an existing test caused by a fix, the worst kind of mid-round surprise. | Compute the master-bus correlation from the measured per-band coherence (0.40–0.57 at 500 Hz, 0.17–0.34 above 1 kHz) through the studio kit's own microphone geometry, in Python, **before any Rust is written**. The headroom is known in one direction: the shipped measured voice passes that gate today with a side described as "as loud, uncorrelated". |
| **R‑10** | **The pre-knock may be audible on the close microphone**, which the recording cannot settle because its file starts at the contact. | Render it at the level the overheads need and measure its close-microphone level against the chick's — expected 45–60 dB down, since the knock is 20–35 dB over the floor and the chick follows 2 ms later. ABX only if within 30 dB. If audible, the knock needs a second emission point a piece, which is another owner's file and a real change — **settle it before L3, not during it**. |
| **R‑11** | **The sizes.** gap-sizes **proved** the acoustics cannot give the diameter (the Weyl density and the mode ladder both depend on `a⁴/m`, so they are one measurement, and Paiste's weights scale as `a^3.0–3.5`, which moves the predicted density by only 5–11 % per 2 inches against a ±26 % measurement). A 2-inch error is ±5 % in every frequency and **±30 % in impedance** — the frequencies the ear forgives, the impedance it may not, since Z sets the contact time and so the attack's brightness. | **Ask DrumGizmo's authors**, who recorded the kit — four diameters and four weights retire the largest common-mode uncertainty in the whole study for the cost of one message (an **owner decision**: it names the project to an outside party). Meanwhile ship diameter and mass as stored parameters with gap-sizes' alternates as presets, and make L2's ABX include the 18-inch ride beside the 20-inch at the same gain: if the owner cannot tell them apart the risk is retired by irrelevance, and if he can, his preference **is** the measurement. |
| **R‑12** | **The hat's bottom plate** is driven through the contact and never identified. If the open hat's beating needs two **interleaved** ladders, the bank is wrong in a way no band measurement would show. | The one acoustic size test that is **not** degenerate, and it needs no hardware: the two plates are scaled copies of the same diameter, so their partial ladders stand in the ratio `m_bot/m_top` — **1.220 at 14 in against 1.166 at 15 in**. Separating the two interleaved ladders in the open-hat recording tests the assumption **and** settles 14 against 15 inch from the audio alone. |
| **R‑13** | **`full_kit_cost` has never run at `measured_gen 7`**, so every cost figure here and in both code reports is generation 5 divided by a computed mode count. | Two lines of test code, gen 7 **beside** gen 5 in the same run, as a ratio. The first thing L1 does after it sounds; every number then firms or moves by a known factor. |
| **R‑14** | **The closed hat is 2.5–4.0 dB against a 1.5 dB bar**, and the owner's ear is the judge, not the number. Its own take-to-take D30 scatter is **1.8×** between neighbouring takes of the same loudness, so the number may be at its floor while the sound is right — or wrong in a way the thirds cannot see. | verify-data's owed experiment, and it calibrates **every** gate in this design: resynthesise one cymbal's cells with a **known** per-band error (0.5, 1, 2, 4 dB, random per band, fixed per trial) and ABX against the recording; report the error at which detection falls to 75 %. Cheap — the cells are on disk and the `abx_kit` page exists — and it belongs in **L1**. |
| **R‑15** | **Two of my own corrections rest on gap-speed's impulse ladder.** If its ×7.9–19.7 spans are wrong, every dB/dB in the conservation table scales inversely. | The spans are cross-checked across five microphones to ±5–20 % and rest on the one exactly-known property of the contact (`J = m v`), with r = 0.91–0.99. More to the point, the **signs** and the **growths** this design turns on are invariant under any monotone rescaling, and the linear-envelope test is invariant under any **affine** rescaling because it compares laws measured on the same axis. The absolute scale is pinned by the beta checklist's dropped-stick calibration. |
| **R‑16** | **The stick's own bending modes may belong in the contact.** A 5A's flexural impedance equals a 0.93 mm plate's at 1 143 Hz, so the collision is a two-body problem, and plate-physics's 2/4/6-mode runs gave 2.15/1.04/1.06 ms with **no convergence**, splitting the contact in two at six modes. A non-convergent contact is a non-starter for a golden-hash DSP. | Test against the data, not the model: hihat-data measured the **shank's** 2–16 kHz still filling for 15–49 ms and the chick for 30–39 ms, which is what a multi-contact bounce train looks like. Check whether that swell has the periodicity of a beam-mode bounce (a 339 Hz first mode gives 2.9 ms) in the existing `peaktime.json` envelopes — ~30 lines on data already on disk. If it does, the contact becomes the stick's modal mobility in series with the plate's, and "one contact pulse per stroke" needs rethinking. |

---

## 11. The decisions this design asks of the round

1. **Build the ride's bow first (L1), then the ride whole, then the hi-hat, then the crashes** —
   against the plan's E6 → E7 → E8. My recommendation; see §9 for the reasoning. **A decision for
   the round's owner.**
2. **The side lane in `pulsus_struck_kit.rs` is load-bearing, not a refinement, and must be
   agreed with that file's owner BEFORE L1 starts.** There is no fallback (§0.4). The same edit
   carries the `APART`/`HEARS` widening and the two new `Strike` fields. **Recommendation: agree
   it, and add T‑51 in the same commit.**
3. **ADR 0169** (`docs/adr/0168-tympanum-model-7-the-struck-drum.md` is the last). **No schema
   bump before L5**: a plate that only replaces tables 1/2/3 under the existing `model` 3 stores
   nothing, and schema 90 is pinned by `schema_90_keeps_tympanum_s_model_3`. The bump — **91**,
   or whatever the integrator renumbers it to — is forced the moment a user key is stored (a
   cymbal's diameter, thickness or bell, the hat's gap, or `openness` becoming automatable), and
   the plan's §5 promises those to the player, so **plan it for the delivery that exposes them**
   with a migration that writes nothing, a new `fixtures/vN.cantus` and every old fixture still
   loading. **Recommendation: L5, stated explicitly rather than by omission.**
4. **No nonlinearity in the audio path beyond the two contacts** — and therefore **none of
   gap-methods' two new tests is owed by this round**. But the ADR must carry them anyway, as the
   rule for a future round, because this is what stops someone minting a golden hash on a wrong
   tensor. **The sentence to write**: *"Energy conservation is an identity of the SAV update and
   proves nothing about the nonlinearity: gap-methods showed the conserved quantity holds to
   4e−12 with the coupling scaled by 1.7 and with the nonlinearity switched off entirely, while
   ×1.7 moves the 315 Hz band by +17.7 dB, and determinism, golden hashes, the nulls, block-size
   independence and offline-equals-real-time are all blind to it. Any quadratised nonlinearity
   added later is gated by a finite-difference gradient test (`‖f1(q,ψ(q)) − ∇V(q)‖/‖∇V‖ <
   1e−6` at random states) and by a bound on the auxiliary variable's relative drift (< 2 % over
   a 10 s ring, against 67 % at ×1.7). If the nonlinearity is written in a rank-one reduced form,
   `f1` is implemented as the exact adjoint of `f2`, not as a second collocation evaluation."*
5. **Run `full_kit_cost` at `measured_gen = 7` once**, timed beside generation 5 in the same run,
   before any delivery reports a cost. Two lines of test code. Until then the honest statement is
   **≈ 0.31–0.33 core for the four-system set at 48 kHz, constant in a groove's density because a
   physical model costs per plate and not per stroke.**
6. **Treat the e2e flatness gate as a floor, not a target.** It is 0.03 for the crash and 0.15
   for the closed hat; DRSKit's own is 0.12–0.24 and model 4's rejected cymbal was 0.002. Report
   the measured flatness beside DRSKit's at every delivery and **treat anything under 0.10 as a
   fail by this design's own standard** even though the test passes.
7. **For `docs/beta-checklist.md`** — owner-only or hardware-only, cheapest first:
   (1) **ask DrumGizmo's authors** for the four diameters and weights (an owner decision; it
   names the project to an outside party, and it retires the largest common-mode uncertainty in
   the whole study for one message); (2) **weigh a real 602 Medium hi-hat's two plates
   separately** (`m_bot/m_top` = 1.220 at 14 in against 1.166 at 15 in — the one acoustic size
   test that is not degenerate, and it needs no hardware beyond the scale); (3) **ten minutes with
   a calliper and a kitchen scale** — diameter, mass, thickness at the edge / 0.5 R / 0.8 R /
   beside the bell at four azimuths, bell diameter and height, profile height from the rim plane
   (none of which Paiste publishes, and all of which feed `h_c`, `h_e` and `R_s`);
   (4) **press a real hat's rim with 100/200/500 g and read the deflection**, then repeat near the
   bell — the only direct test of §2.2's over-damping result and of whether the dome restores the
   rim stiffness; (5) **the clutch's force**, with a luggage scale (tighten to a normal playing
   feel and measure the force needed to lift the top rim); (6) **a stick dropped from 50/200/450
   mm at a fixed gain** (0.99/1.98/2.97 m/s), which calibrates the whole velocity ladder in m/s
   and closes the one open constant in §1.7; (7) **a real hi-hat at 8 pedal positions measured
   with a dial gauge**, 5 levels each, reporting T30 per third octave and the rattle rate — the
   only thing that can replace T‑29's continuity test with a measurement, and the one gap
   verify-data named that no analysis of DRSKit can close.
