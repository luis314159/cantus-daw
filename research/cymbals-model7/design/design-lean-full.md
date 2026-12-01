# The cymbals of model 7, built with as little nonlinearity as the measurements demand

design-lean, round 43, 2026-11-28. One of several competing designs; this one takes the
leanest angle and argues it on measurement, not on taste. Every number below is traceable
either to a named report in `research/cymbals-model7/` or to one of my own eight scripts in
`F:\projects\cantus-work\tympanum-r43\cymbals\design-lean\` (`p1`–`p9`, each with its
`out_*.txt` and JSON). Where the two verifiers disagree with another report they win, and
where my own measurement disagrees with a report I say so and show the number.

---

## 0. The case, in one page

Every nonlinearity costs CPU, stability, years of debugging and — the point the round should
care about most — **testability**. gap-methods proved that an energy-conserving scheme
conserves its identity with the coupling tensor scaled by 1.7 or drawn at random, so Cantus's
passivity, determinism, null, block-size and golden-hash tests are *all blind* to a wrong
nonlinearity that moves a band by 17.7 dB. A nonlinearity in the audio path therefore has to
carry two new tests nobody has written, and a wrong one ships silently.

So I asked the data, piece by piece and window by window, where a nonlinearity is actually
*proved*. Two tests do it, both run here for the first time on all eight articulations:

**(a) The conservation test** (gap-speed's method, extended to every piece — `p8`). A
transfer between bands conserves the total, so it can make one band super-linear only by
making another sub-linear; a loss that falls with amplitude lifts every band *and the total*
together. dB of band-group energy per dB of stroke energy, on gap-speed's own impulse ladder:

| piece | group | 0–20 ms | 20–100 ms | 100–400 ms | 400–900 ms |
|---|---|---|---|---|---|
| **ride** (tip) | 400 Hz–1.26 kHz | 1.10 | 1.14 | 1.02 | 0.99 |
| | 1.6–6.3 kHz | 0.81 | 0.88 | 1.00 | 1.12 |
| | 8–16 kHz | 0.98 | 0.87 | 0.84 | 0.85 |
| | **total** | **0.94** | **0.94** | **0.99** | **1.08** |
| **hat open** | 400 Hz–1.26 kHz | 0.90 | 0.96 | 0.82 | 0.72 |
| | 1.6–6.3 kHz | 0.92 | 1.04 | 0.96 | 0.81 |
| | 8–16 kHz | 1.00 | 1.04 | 0.99 | 0.94 |
| | **total** | **0.95** | **1.01** | **0.94** | **0.83** |
| **hat semi-open** | **total** | **1.05** | **0.97** | **0.90** | **1.08** |
| **hat closed** | 400 Hz–1.26 kHz | 1.15 | 1.18 | 1.23 | — |
| | 1.6–6.3 kHz | 1.14 | 1.45 | 1.64 | — |
| | 8–16 kHz | 1.30 | 1.51 | 1.87 | — |
| | **total** | **1.22** | **1.47** | **1.72** | — |
| **crash L** (Giant Beat) | 400 Hz–1.26 kHz | 1.02 | 0.72 | **0.58** | **0.42** |
| | 1.6–6.3 kHz | 1.57 | 2.09 | 1.73 | 1.37 |
| | 8–16 kHz | 1.11 | 1.77 | **2.30** | **2.27** |
| | **total** | **1.06** | **1.09** | **1.24** | **1.10** |
| **crash R** (602 thin) | 400 Hz–1.26 kHz | 0.91 | 0.80 | 0.77 | 0.66 |
| | 1.6–6.3 kHz | 0.75 | 1.29 | 1.45 | 1.23 |
| | 8–16 kHz | 0.78 | 0.87 | **1.53** | **1.80** |
| | **total** | **0.85** | **0.94** | **1.23** | **1.08** |

All correlations 0.76–1.00; the ride's and the hat's are 0.97–1.00. Read it:

* **the open and semi-open hi-hat are LINEAR** — every group and the total sit at 0.8–1.1
  dB/dB in every window;
* **the ride is LINEAR** — total 0.94–1.08, with only ±0.3 dB/dB of *conservative* movement
  between its groups;
* **the closed hi-hat has a LOSS that falls with amplitude** — the total rises 1.22 → 1.72
  with every group moving together, which is exactly gap-speed's independent result (they
  measured 1.58 broadband at 100–200 ms; I get 1.47 at 20–100 and 1.72 at 100–400). Nothing
  was transferred; less was dissipated;
* **both crashes have a conservative TRANSFER** — the total stays at 1.06–1.24 while the
  bands move by more than a whole dB/dB, the low groups falling to 0.42–0.66 (donor
  depletion) and the top octaves rising to 1.80–2.30.

**(b) The linear-envelope test** (`p7`), which needs no base band and is a proof rather than a
fit. If the strike injects `I_j(E)` into band `j` by *any* static law and the plate propagates
it **linearly**, then `E_b(t) = Σ_j K_bj(t) I_j(E)` with `K` independent of level, so every
band's level law at every instant is a convex combination of the injection laws — and the
injection laws are what the 0–20 ms window measures. Hence **a late band law outside the
range of the attack's band laws cannot be produced by any static injection into any linear
plate, whatever the transport.**

| piece | attack laws (≥ 400 Hz) | bands outside at 100–400 ms | worst violation | verdict |
|---|---|---|---|---|
| ride tip | 0.71 – 1.26 | 1 of 16 (500 Hz) | +0.19 | linear suffices |
| ride bell | 0.66 – 1.41 | 1 of 16 | +0.17 | linear suffices |
| hat open | 0.64 – 1.15 | **0 of 16** | +0.03 | linear suffices |
| hat semi-open | 0.69 – 1.51 | **0 of 16** | +0.02 | linear suffices |
| hat closed shank | 0.93 – 1.30 | 3 of 16 | +0.20 | small, and it is the loss of (a) |
| hat closed tip | 1.01 – 1.40 | 11 of 15 | +0.90 | the loss of (a) |
| **crash L** | 0.79 – 2.04 | **7 of 16** | +0.36 → **+0.78** at 400–900 ms | **a running transfer is proven** |
| **crash R** | 0.73 – 1.49 | **2 of 16** | +0.25 → **+0.88** at 400–900 ms | **a running transfer is proven** |

Floor bias runs the safe way: a soft take whose top band is floor-limited reads *high*, which
*flattens* the fitted law, so every violation above is a lower bound.

**The design that follows.** One mechanism per piece, each proved, each measured, and only
one of them inside the audio path at all:

| piece | the one nonlinearity | where it lives | what it is measured to be |
|---|---|---|---|
| hi-hat, open and semi-open | **none** | — | total 0.83–1.08 dB/dB, 0 bands violating |
| hi-hat, closed and chick | the plate-on-plate **contact** | a one-sided contact ring, statistical between events | Δσ 14.6–27.7 /s; dR/dx −2.0 to −4.3 dB/s per dB |
| ride, all zones | **none** | — | total 0.94–1.08; 1 of 16 bands violating by +0.19 |
| crash, both | a **saturating turbulent fraction + arrest ceiling**, per strike | the excitation stage, *not* the audio path | the slope budget in (a); f₉₅ ∝ E^0.556, r 0.91, 2 % |

Everything else is a linear modal bank with the measured damping law, a physical stick
contact that supplies the brightening, and shaped noise where the data says the sound *is*
noise. No cascade in the audio path, no SAV scheme, no coupling tensor, no auxiliary variable
to regulate, no drift to bound, no CFL, no oversampling for stability — and therefore none of
the untestable surface gap-methods warns about.

**What this cannot do** is in §10, stated before anything else is claimed: a re-strike on a
ringing crash will not cascade faster than a first strike (unmeasured in this corpus, so by
this design's rule it is not built), the ride's 500 Hz band keeps a +0.19 dB/dB residue the
linear path cannot reach, and if the owner's ear finds the hard crash's wash too orderly the
turbulent fraction has to grow a running term and the lean claim fails there — with the
linear bank still underneath as the fallback.

---

## 1. The model, piece by piece

### 1.1 What every plate is

One voice, `cantus_dsp::pulsus::struck::plate`, a **sibling of `struck::kit`** and a
descendant of `struck`, which by Rust's ancestor rule reaches every private item `struck`
holds (`interp_loss`, `dot`, `LET_GO`, `DISCS`) **without one edit to `pulsus_struck.rs`**
(gap-code). The drum's file keeps its owner.

**State per plate** (f32 for the statistical mass, f64 for the identified lows):

```rust
struct Plate {
    // the linear bank: an EXACT modal resonator per mode
    zr: Vec<f32>, zi: Vec<f32>,      // the complex state z_i
    pr: Vec<f32>, pi: Vec<f32>,      // the pole p_i = r_i e^{j theta_i}
    r0: Vec<f32>,                    // the free-ring radius, before any added loss
    g:  Vec<f32>,                    // 1/M_i, the mass normalisation
    phi_s: Vec<f32>,                 // the shape at the strike point, rebuilt per strike
    phi_rim: Vec<f32>,               // the shape at the rim ring (contact, choke, radiation)
    lo: Vec<f64>, lo_p: Vec<Complex64>,   // the identified lows, in f64
    // the contact (the drum's own apparatus, unchanged)
    beater: BeaterSpec, contact: ContactState,
    // the microphones and the statistical top (the drum's own field.rs)
    field: [field::Bank; 2],
    // the piece's own small extras
    ring: ContactRing,               // the hi-hat only
    wash: [WashBand; 23],            // the crashes only; zero-cost when the gain is zero
    hand: f32,                       // the choke's point resistance, 0 when no hand
}
```

**The update, as it will be coded.** Per output sample, per mode, one step — never Verlet.
The exact resonator is a *correctness* requirement reached twice over: struck-reuse's
frequency error (verify-theory's corrected figure: **+88.5 cents at 16 kHz at OS 2**, +20.2 at
OS 4, unstable at OS 1) and gap-code's cost table (one 720-mode plate at OS 4 is 90 % of a
core; the hat is two plates).

```
z_i[n+1] = p_i * z_i[n] + g_i * phi_i(x_s) * F[n]           (complex, one mul + one fma)
p_i      = exp(-sigma_i / fs) * exp(j * 2 pi f_i / fs)       (precomputed; rebuilt only
                                                              when sigma_i changes)
y_mic[n] = sum_i w_mic,i * Im{z_i[n]} * omega_i^2            (fused into the same sweep,
                                                              as the drum fuses six terms)
```

Zero frequency error at any sample rate, so **96 and 192 kHz carry the same mode count and the
same one step a sample**; only the contact wants a higher internal rate (§5).

**Physical parameters** (gap-sizes' settled set; diameter and mass are the two parameters a
player gets and everything else is derived):

| | hat top | hat bottom | ride | crash L | crash R |
|---|---|---|---|---|---|
| model | 602 Medium HH | 602 Medium HH | 602 thin crash | Giant Beat | Formula 602 |
| alloy | B20 CuSn20 | B20 | B20 | **B8 CuSn8** | B20 |
| ρ (kg/m³) | 8573 | 8573 | 8573 | 8801 | 8573 |
| diameter | 14 in (alt 15) | 14 in | **20 in** (alt 18) | 18 in (alt 20) | 18 in (alt 16) |
| mass | 824 g | 1005 g | 2210 g | 1314 g | 1532 g |
| mean h | 0.931 mm | 1.135 mm | 1.223 mm | 0.874 mm | 1.047 mm |
| harmonic-mean h | 0.875 | 1.067 | 1.150 | 0.822 | 0.984 |
| Z = 8√(Dρh) | 62.3 N s/m | 92.6 | 107.5 | 57.1 | 78.8 |
| f_c | 19.3 kHz | 15.8 | 14.7 | 20.3 | 17.2 |
| dN/df | 56.3 /kHz | 46.2 | 87.5 | 98.0 | 82.8 |
| modes < 16 kHz | 901 | 739 | 1399 | 1567 | 1324 |

Derived, in the generator, never at run time:
`S = 1.04 π a²`, `h = m/(ρS)`, `D = E h³/12(1−ν²)`, `dN/df = (S/2h_harm)√(12ρ(1−ν²)/E)`,
`f = λ/(2πa²)·√(D/ρh)`, `Z = 8√(Dρh)`, `f_c = c₀²/(2π)·√(ρh/D)`.
**E is fitted from the measured ladder with h fixed by the mass** (85–105 GPa for B20 moves
every frequency and Z by ±5 %), as gap-sizes instructs; ν 0.33.

**Mode set.** ~1 500 per plate to 16 kHz, from the flat-plate Weyl density, which gap-density
confirmed *on the instrument* (the ride measures 63–129 resolvable lines/kHz against a
theoretical 87.5) and which verify-theory confirmed from the mass. Cut at 16 kHz: 12 kHz
costs 4–7 % of the attack and 3–5 % of the hat's tail; 16 kHz costs 0.4–2.1 %; 8 kHz throws
away 10–28 % of every piece's attack and **18 % of the hat's sustained energy** — its loudest
third octave is 10 kHz. Frequencies from a **jittered lattice** (±40 % of the mean spacing),
never a Poisson draw: gap-density measured sd/mean well under 1 and **zero gaps under 0.5 Hz
in 40 of 40 band cells**, which is level repulsion, and a Poisson draw at 97/kHz would put
36–40 % of modes within 1 Hz of a neighbour. Every m ≥ 1 mode is a **split pair 0.2–0.9 Hz
apart** (0.02–0.09 %, 0.3–1.5 cents at 1 kHz) — that is what makes the hat beat at 0.2–0.9 Hz
with 21 dB of depth and the ride's hum wobble 3.7–4.4 dB rms at 1.75–4.3 Hz, and the
splitting is already inside the Weyl count so it adds no modes. The exact free-edge ratio set
is diameter- and thickness-independent and is used as the ladder's spine:
`1 : 1.723 : 2.327 : 3.898 : 4.091 : 6.283 : 6.698 : 7.318 : 8.896 : 10.057`
for (2,0) (0,1) (3,0) (1,1) (4,0) (5,0) (2,1) (0,2) (6,0) (3,1) — verify-theory's exact
rational Rayleigh–Ritz, agreeing with plate-physics to 0.005 % and Leissa to 0.34 %. The
(0,s) and (1,s) families are *not* trusted (a clamped centre lowers them 43–87 %); they are
replaced by the identified lows.

**Damping.** Per mode, from the piece's own loss curve on log frequency, through the drum's
`interp_loss` **unchanged** — and this is where the pieces differ most, so one curve per
piece is not an implementation detail but the finding:

| piece | law | measured |
|---|---|---|
| hi-hat | `T60 = 8.6 (f/200)^−0.072 s`, band scatter ±1.3 s | 8.98 s at 198 Hz → 6.12 s at 16 kHz (**1.5 : 1**) |
| ride | `1/T60 = 0.0671 + 2.342e−7 f^1.54` **to 10 kHz only**, then the measured 1.3 s (12.7 kHz) and 0.60 s (16 kHz) | 13.66 → 0.60 s (**23 : 1**); the published law over-predicts 16 kHz by 2.2× |
| crash L | ~5.2 s flat under 3 kHz, 2.2–3.7 s above 6 kHz | 7.81/4.71/5.10/5.55/3.93/3.68/5.53/2.22 s |
| crash R | 9–15 s under 2 kHz, ~`f^−0.8` above | 14.75/9.27/8.89/9.07/4.76/2.79/2.00/1.80 s |

At 16 kHz **the hi-hat rings ten times longer than the ride**, same maker, same room, same
estimator (verify-data's largest single finding). Per-mode scatter about the band law: **at
least ±40 %** (gap-density's per-line p10–p90 spans a factor 2.0–2.6 in every band).

**How a strike enters.** The drum's whole contact apparatus, reused unchanged: `BeaterSpec`,
the `LANDS × DISCS × n` shape table, `gdisc = Σφ²/m`, the blended shapes, the one-division
semi-implicit Hunt–Crossley with `skin` and `k_lin`, and `felt_work` (which is how passivity
is checked under a skin). A mass on a Hertz spring against the plate's own modal mobility:

```
F[n]   = max(0, k * d[n]^1.5 + lambda * d[n]^1.5 * d'[n])      (the drum's law, as written)
d[n+1] = d[n] + dt * (v_tip[n] - u'_plate(x_s)[n])              (semi-implicit, one division)
k      = (4/3) E* sqrt(R_tip)
```

with `E* = 1.19e10` and `R_tip = 3–8 mm` giving `k = 2.0e8` (across the grain) to `1.78e9`
(along it). **The grain split is not assumed**: gap-speed showed the measured absolute widths
(tip median 159 µs, shank 181 µs) sit where the *radial* model puts both, so tip and shank
differ by effective mass and tip radius, and the stiffness is one fitted number per piece
within 2.0e8–1.8e9. The rule for the contact's length is verify-theory's corrected one,
`t_−6dB ≈ (0.9–1.25) m_eff/Z_eff`, never the old `4.5 m/Z` (that is a −40 dB threshold of a
pulse that, against a resistance, never mechanically ends). The bank is carried to 16 kHz
**for the contact, not for the spectrum**: truncating at 2 kHz makes the plate look like a
4.96 g mass and collapses the collision to a 0.16 ms bounce with 2.2× the force.

**The brightening is the contact and nothing else.** gap-speed settled it: over the attack
(0–10 ms, floor-gated, base 630 Hz–1.26 kHz) the measured 8–16 kHz excess across the hat's
whole ladder is +1.0 to +7.1 dB, the Hertz contact predicts +1.5 dB (tip stiffness) to +9.3 dB
(radial), and of the ~28–30 dB of total growth at 16 kHz **21.5 dB is the impulse, +4 to +6 dB
is the contact's shortening, and 0 ± 3 dB is left for anything else**. The old +8.4 dB figure
was ~4.8 dB too big because its 125 Hz base is bleed and the stand.

**Velocity.** `v(vel) = v_min (v_max/v_min)^((vel−1)/126)` in metres per second, span ×20–30
(0.3–8 m/s reproduces every measured span), the level law *checked* and never tabulated.
gap-speed's measured ladders per articulation — closed tip ×10.5, closed shank ×10.7,
semi-open ×10.1, open ×16.6, open tip ×9.4, crash L ×7.9, crash R ×7.9, ride tip ×19.7, ride
shank ×18.9, ride bell ×12.8 — are the fit targets; the absolute anchor is the one open
calibration constant and goes on the beta checklist (a stick dropped from 50/200/450 mm).
**Contact widths are not evidence**: gap-speed showed the inversion's conditioning number is
10.5–26.7, one 44.1 kHz sample is ×2.8–13.9 in velocity, and the measured widths are
non-monotone with a mean Spearman of +0.12 where the model demands −1.

**The microphones, taken off it.** The drum's `field.rs` per third octave per microphone,
unchanged in shape, with two named generalisations (gap-code):

1. **a second, uncorrelated noise draw** — one white draw serves both microphones today, and a
   plate's two sides need two, as the measured path already does (one `u32` and one `Third`
   per band);
2. **the glow's feed** `nl_power = Σ(eh·stretch/t0)²` has no plate analogue and becomes a
   *bending-energy excess*, fitted per piece, which `FieldSpec` already allows.

The per-mode microphone weight is built from the mode's **rim** amplitude, not its surface
amplitude: a close microphone cannot hear the surface (the near field of a subsonic bending
wave falls to −34 dB at 5 cm at 1 kHz and −62 dB at 8 kHz), so what radiates is the rim, the
bell, the hole and the taper's gradient. Above `f_c` (14.7–20.3 kHz) the thick parts radiate
efficiently and that belongs in the loss law, not excluded by a blanket statement
(verify-theory's correction of plate-physics). The low end a *close* microphone hears is real
and must be modelled as a near-field term **on the close microphone only** (the measured
6–22 dB excess below 160 Hz at matched mid level); the far microphones keep the dipole
short-circuit. **And the side lane is not a refinement but a plate's only route into a mono
microphone**: gap-code found that for a piece with `width > 0` and `measured[p]` true a mono
path takes `main = 0.0, side = 1.0`, and the struck bank writes the same value into both lane
channels, so a struck hi-hat would be **silent** in the hi-hat microphone, the ride
microphone, the mono room and every other piece's close-mic bleed.

**Where noise is the physics, not a shortcut.** Three measurements, three different methods,
all saying the same thing: the closed hat's body above 2 kHz is statistically decaying
band-limited noise (crest 8.9–10.8 dB against 11.3 expected, excess kurtosis *below* a matched
reference, event rate 0.4–2.7×, and verify-data's independent KS distance 0.004–0.012 against
the reference's 0.005–0.015 — indistinguishable on every statistic, on three takes and three
articulations); the crashes' wash above 4 kHz is Gaussian (envelope-normalised kurtosis
2.65–2.98 at every level, early and late); the ride's late wash above 1.5 kHz likewise
(kurtosis 2.9–3.5). So those parts are **band reservoirs driven with shaped noise**, with
crash-data's rule: waveform correlation between strokes is 0.06–0.36 (chance) while envelope
correlation is 0.4–0.89 rising with frequency, so **draw the fine structure fresh each stroke
and keep the envelope deterministic**. The ride's bell is the opposite and must not be noise:
its 0.15–2.15 s sound is 99 % modal (residual 0.011 against the edge stroke's 0.58).

### 1.2 What is linear, what is not, and why the data demands it

| mechanism | in the audio path? | the measurement that demands it |
|---|---|---|
| modal bank, per-mode damping, split twins | linear | §1.1's damping table; gap-density's lattice statistics |
| the stick's Hertz contact | **nonlinear, bounded, one division** | it supplies the whole measured brightening (0 ± 3 dB left over) |
| the plate-on-plate contact ring (hat) | **nonlinear, bounded, K divisions** | the closed state's Δσ 14.6–27.7 /s, its noise statistics, and the **sign flip** of §2.3 |
| the choke | linear (a per-mode loss while a hand is on) | verify-theory's derived R = 58/87/121 N s/m at the rim |
| the crashes' turbulent fraction + ceiling | **nonlinear but OUTSIDE the audio path** (per strike) | the proven transfer of §0(a) and (b); f₉₅ ∝ E^0.556 |
| a band cascade in the audio path | **not built** | §4.2: a nearest-neighbour chain cannot reach the measured movement at any rate, and the metric that said it could is blind |
| tension modulation / glide | **not built** on hat or ride | 10 cents over 4.5 s at 1.85 kHz; ±1.5 cents stroke to stroke; ride ±1.5 cents soft to hard |
| a SAV / energy-conserving scheme | **not built** | nothing in the audio path needs it, so the two tests gap-methods demands are not owed |

---

## 2. The hi-hat: one object, a continuous pedal, no crossfade

### 2.1 The object

Two linear modal plates (top 901 modes identified, **bottom 739 driven through the contact and
not counted** — gap-density found only the struck plate's lines resolvable, so the measured
25–53/kHz is one plate's worth of the pair's 96.8–102.5/kHz), joined by a **ring of K
one-sided contact points near the rim**:

```
gap_i(pedal, tilt) = g0(pedal) + a * theta_tilt * (1 - cos phi_i)      (phi_i = 2 pi i / K)
d_i                = u_top(x_i) - u_bot(x_i) + gap_i                   (one-sided: force only
                                                                        where d_i < 0)
F_i                = k_c * (-d_i)^1.5 * (1 + lambda_c * (-d_i)')       (semi-implicit, one
                                                                        division per point)
g_i                = sum_top phi^2/m + sum_bot phi^2/m                 (NO 1/m term: plate on
                                                                        plate has no ground)
```

`g0(pedal)` is **negative** (a preload) when the pedal is down and positive when it is up.
This is `wires.rs`'s pressed-rest formulation — `f_eq`, `gap_eq`, and only `df` moving the
body — which is what makes *a hat left alone is silent* true by construction and is exactly
what a preloaded closed hat needs; with four differences gap-code names: `g` loses its `1/m`
and gains the second plate's sum, one `ext` slice becomes two, the points sit on a **ring near
the rim** rather than on a diameter with sine twins zeroed, and `press` stops being fixed at
build and becomes a **live gap** (two multiplies per point to recompute `f_eq`/`gap_eq` in
place, allocation-free).

**How many points, and the number nobody had.** verify-theory's derived rim stiffness
(`K ≈ 3.25 D/a²`, so 1 mm of rim deflection takes 0.8 N, 5–18× softer than plate-physics
assumed) says that at any realistic clamping force "closed" is nearly the whole
circumference — 8 to 64 points, not two or three. But a ring that *transmits rigidly*
**over-damps the closed hat by one to two orders of magnitude**, and I can put a number on it
(`p9`). A rigid point adds `Δσ_i = R φ_i(x)²/2` with the band-mean `⟨φ²⟩ = 4F/(Z dN/df) =
4.45 kg⁻¹` at the rim, and the resistance a touching plate presents is its own driving-point
resistance, 92.3 N s/m, or 23.7 at its free rim. The measured closed state needs
`Δσ = 14.6–27.7 /s` (from verify-data's T30 of 0.45 s at 198 Hz to 0.24 s at 16 kHz). So:

| K points | duty a rigid ring would need, closed | semi-open |
|---|---|---|
| 4 | 6.9–13.1 % | 1.2 % |
| 8 | 3.5–6.6 % | 0.6 % |
| 16 | 1.7–3.3 % | 0.3 % |
| 64 | 0.4–0.8 % | 0.07 % |

**One rigid rim point already over-damps the median band by ×2, eight points by ×20, and the
64 the soft rim implies by ×160.** That flips the design question: the lever is not the point
count (which verify-theory's result made look decisive) but **how much of the time the
contacts actually transmit** — a few per cent. Which is the same thing as saying the closed
hat is a sparse, random train of micro-collisions, which is exactly why it measures as noise
on every statistic three agents applied to it. **So K stays small (4–8) and the duty carries
the physics.** That is a CPU saving taken from the measurement, not from the budget.

The frequency trend confirms the mechanism and rules out the obvious alternative: the measured
excess loss **rises** ×1.9 from 198 Hz to 16 kHz (and the semi-open's ×2.8), while a
compliance in series with the second plate would fall as 1/ω². It is intermittency, not
softness.

### 2.2 Closed, semi-open, open and the chick, from one object

Nothing is crossfaded and there is no state machine; the four articulations are four ranges of
one continuous gap:

* **Open** — `g0 > ~3 mm` (a hard strike moves the rim 0.5–2.2 mm, so the whole useful range
  of CC4 is the first 3 mm of travel). No point ever closes, the ring contributes exactly
  nothing, and the voice *is* two free plates summed. **This is the null test, to the bit.**
* **Semi-open** — `g0` 0.05–1 mm. The points nearest the lowest gap close briefly and often;
  the duty is 0.3–1.2 % and the added loss `Δσ = 1.2–3.3 /s` reproduces the measured ×2.5
  (198 Hz) to ×4.2 (4 kHz) damping factor, **with its frequency dependence for free** because
  the ring's resistance is mode-shape weighted (`φ_rim²` is large for the edge-hugging s = 0
  family and small for interior modes) rather than a scalar multiplier. verify-data's warning
  that "a single scalar damping multiplier will leave the half-open hat too dark in the low
  mids by about 1.5 dB of decay rate" is answered by construction. The fine structure stays
  the open hat's, which is what the measurement demands (match 0.28–0.46 against a 0.35–0.52
  control, shift under 4.5 Hz; verify-data's independent matched-comb z-score reaches
  0.4–6.4, *as high as the control*).
* **Closed** — `g0` negative, 1–5 N of preload. Duty a few per cent, `Δσ = 14.6–27.7 /s`,
  T60 falling to 0.33 s at 4 kHz: the measured 1 : 5.5 : 22.6 ladder comes out of one
  continuous parameter. And the closed hat correctly does **not** keep the open hat's
  partials (measured match 0.09–0.20, half the control, best shift wandering −75 to +40 Hz),
  for a reason the object supplies: the ring damps hardest exactly the modes with the largest
  rim amplitude, and those are the modes that *radiate* (the near-field argument says the rim
  is what a microphone hears). Closing the hat therefore removes the radiating structure and
  leaves the dense interior residue plus the contact's own noise — which is what the
  statistics measure, and which is why shaped noise is defensible there without being a
  shortcut.
* **The chick** — the pedal closing with no stick. The ring delivers the impulse itself: the
  top plate arrives with the pedal's speed and the tilt rolls the contact around the arc, so
  the points fire **in sequence** over several milliseconds. That single mechanism gives all
  three measured signatures at once: the close microphone's **7 ms rise** (verify-data's
  correction — the chick needs 308 samples to reach −20 dB where a stick stroke needs 2–14,
  so "the chick is a click" was wrong); the **discrete high-frequency transients** that noise
  does not have (envelope peak-to-median 31.9 dB at 4 kHz and 36.0 at 8 kHz against a
  reference's 21.6 and 21.1, kurtosis 3.40–3.67 against 3.04–3.16); and **harder is darker**
  (+18.1 dB at 39 Hz against +3.8 at 4 kHz over its 10.4 dB span), because a faster pedal
  closes more of the arc at once and so delivers more low-frequency force. The chick is the
  one place where the collisions **are** resolved in time — one event per pedal stroke, ~10 ms,
  at the drum's own elevated contact rate, which costs nothing (§5). Between events the ring
  is statistical.

**The continuity, and why the duty is computed and not tabulated.** The duty is a slow
quantity, so it is evaluated once per the kit's existing **64-sample air exchange** (`AIR =
64`, whose clock counts every sample sounding or not, which is what makes any chunking
bit-identical — gap-code). At each exchange the rim's narrow-band displacement statistic
`u_rms(x_i) = sqrt(Σ_i φ_i(x_ring)² |z_i|²)` is formed with the drum's own `dot`, and for a
narrow-band Gaussian displacement the duty has a closed form in `gap_i / u_rms`:

```
duty_i = Q(gap_i / u_rms)          gap_i > 0  (separated at rest: contact when u exceeds it)
duty_i = 1 - Q(|gap_i| / u_rms)    gap_i < 0  (preloaded:        contact unless u lifts it)
sigma_i += (sum_k duty_k * Z_c * phi_i(x_k)^2) / 2
```

`Q` is one tabulated curve in `cantus_dsp::math` (never std's transcendentals). The pedal moves
the gap, the gap moves the duty, the duty moves every mode's loss: **continuous by
construction, with no step and no table to blend.**

### 2.3 The sign flip: the mechanism's one parameter-free prediction

This is the strongest argument in the design, because nothing is fitted to produce it.

With `gap > 0` the plates are apart at rest, so a louder stroke makes the rim exceed the gap
*more* often — the duty **rises** with amplitude and the state damps **more** when struck
harder. With `gap < 0` the plates are pressed together, so a louder stroke lifts them apart
*more* often — the duty **falls** and the state damps **less** when struck harder.

The data has it both ways, exactly:

| state | gap | predicted dR/dx | measured dR/dx |
|---|---|---|---|
| closed tip | < 0 | negative | **−2.67** (250 Hz–1 kHz), −1.97 (1.5–6.5 k), **−3.61** (8–16 k) |
| closed shank | < 0 | negative | −2.37, −3.08, **−4.30** |
| semi-open | > 0 | positive | **+0.58** (close mic), **+1.01** (OH_L), 1.5–6.5 kHz, 20–200 ms |
| open | none | zero | **+0.02 to +0.04** |

(gap-speed's table, dB/s per dB of stroke.) The closed hat rings ×1.25–2.06 longer when
struck harder and the semi-open shorter, from one signed number — and `p9` shows the sizes
match too: over 21 dB of ladder the measured excess loss falls by 6.2 /s (250 Hz–6.5 kHz) and
9.5 /s (8–16 kHz) out of a total excess of 14.6–27.7 /s, i.e. the duty falls by about a third,
which is what `Q` gives for a ×11 change in `u_rms` at a few per cent duty.

gap-speed's conclusion — *"every level-dependent thing measured on the hi-hat lives at the two
contacts"* — is therefore not only true but **constructive**: the hat needs no cascade, no SAV
scheme and no nonlinear coupling tensor, and the acceptance test for the whole mechanism is
four numbers no listener is needed for (§7).

### 2.4 The pre-knock

300–1000 Hz, starting ~2 ms before the plates meet, 20–35 dB over the floor **on the far
microphones only** and absent from the close microphone's file, with Amb_L arriving 2 ms
earlier than the hat's flight time allows on three of six takes.

In this model it is **not the plates**. It is the **stand and pedal assembly**: one resonant
source, 300–1000 Hz, driven by the footboard's force before the plates touch, radiating
through the room path with a small near-field share. Three measurements place it there:

* it precedes the plates' contact, so no plate motion can have caused it;
* the close microphone's file was trimmed to the *plates'* onset, so anything 2 ms earlier is
  outside the file — which explains its absence without any acoustic hypothesis;
* the same assembly is independently visible: 52.1–53.8 Hz appears under closed, closed-shank,
  open, open-tip, semi-open, ride-shank and crash-left strokes alike and survives the hat
  being clamped shut, and verify-data found the Hihat channel's 49.6 Hz third octave is
  **driven by the stroke** (−45.2 dB semi-open, −55.5 open, −72.5 closed, but −101.7 under a
  ride stroke and −77.0 under a crash) — so it is the hat's own assembly resonance, not a room
  mode.

So one source serves three measured facts and struck-reuse's requested "pedal/stand thump":
a two-pole 300–1000 Hz resonance plus a 52 Hz one, driven by the stick's and the pedal's
force, routed mostly to the room path. It must **not** be a plate mode (the plan's §3.4 "thud
under the chick" and model 5's +6 to +11 dB at 100–200 Hz were bleed fitted as part of the
plates), and 50 Hz mains must never be synthesised.

---

## 3. The ride: zones as geometry, the choke as physics

### 3.1 Zones

One cymbal, one mode set, **one bank** — never three tables. ride-data's measurement is
unambiguous and beat plate-physics's prediction: the strong lines coincide to ±1 Hz across
tip, shank and bell with weights differing up to 18 dB, and the bell's third-octave T60s match
the tip's (control: same-zone soft-to-soft shares 64–72 %, zone to zone 23–31 %, **a different
cymbal 0 %**). So a zone is a **strike radius through the mode shapes**, and the weight of
mode *i* is `φ_i(r_s, θ_s)` low-passed by the tip's size, `2J₁(k r_c)/(k r_c)`:

| zone | r_s | what the geometry gives, and the measurement it must reproduce |
|---|---|---|
| **bow, tip** | 0.45–0.85 a | the reference zone; a narrow, bright contact (median width 159 µs) |
| **bow, shank** | 0.55–0.95 a | the same radius band with 2.3× the effective mass and a larger tip radius: a longer, darker contact (181 µs) and a 15–49 ms swell as the contact keeps acting |
| **bell** | **45–50 mm off axis** | gap-sizes' triangulation forces it (the bell/shank/rest triangle), and it matters because the (n,0) modes vanish at the centre: the bell lifts 198–300 Hz and 1.6–5 kHz by 13–18 dB in the first 20 ms |
| **edge** (`Ride_rest`) | 0.80–1.00 a | gap-sizes settled that `Ride_rest` is an **edge** stroke (265 mm from the bell, 102 mm from the shank), which is why it is the only stroke that drives 79–250 Hz (+20 to +34 dB from 20 ms on) — the rim modes' amplitude is largest there |

Two cautions the measurements force. The rim's softened impedance (`Z/3.9` exactly at `r = a`)
lives in a **boundary layer** of width ~0.6/k_b — 14.9 mm at 250 Hz, 7.5 at 1 kHz, 3.7 at
4 kHz, 1.9 at 16 kHz — so a single `Z_eff` per zone **over-darkens the edge**: the contact's
energy below 2 kHz does see the soft rim, but its 8–16 kHz content is made in the first tens of
microseconds and sees a 2–3 mm layer. The model uses a frequency-dependent effective
impedance (which falls out for free, since the contact is integrated against the *modal*
mobility rather than against a number). And `Ride_rest` couples 9 dB *less* to 200–800 Hz than
a tip stroke despite being at the edge, which the geometry alone does not give: it is a
glancing contact (a lower effective mass and a shallower angle), one parameter in the
articulation table.

### 3.2 The choke, as physics

A hand on the rim is a **point resistance**, and verify-theory derived the value nobody had:

```
d sigma_i = R * phi_i(x_hand)^2 / 2
```

With `⟨φ²⟩ = 4F/(Z dN/df)` at the rim — 4.73 (hat top), 3.19 (18″ crash), 2.29 (ride) kg⁻¹ —
the R that gives the shipped `CHOKE_T60` of 50 ms is **58 / 87 / 121 N s/m at the rim**,
squarely inside a hand's mechanical resistance of order 10–100 N s/m, and **228–470 N s/m at
an interior point, 4–20× too stiff for a hand**. So a choke is one scalar with a known range
and it must be applied **at the rim**: R 10 → 292 ms, R 20 → 146, R 50 → 58, R 100 → 29,
R 200 → 15 ms. DRSKit contains no choke take at all, so this derivation is the only route to
one — which also means the choke cannot be judged against a recording and must be judged by
ear and against the published resistance range.

Implementation: one multiply-add per mode while a hand is on, through the **same shape table**
a strike uses (`φ_rim` is already carried), and **exactly nothing at R = 0** — the null. Note
also gap-code's live repair: the hat's choke group 1 is inert today, because `trigger`'s choke
loop runs over `self.voices` and a model-5 pad returns before any Pulsus voice is allocated,
and every pad of both modelled kits is model 5.

### 3.3 Why the ride needs no nonlinearity

The ride's "one audible nonlinearity with a sharp threshold" is the strongest nonlinear claim
in the corpus (ride-data's finding 5, confirmed to a decibel by verify-data on three
channels). My two tests say it is not a nonlinearity of the plate:

* the **total** energy's level law is 0.94 / 0.94 / 0.99 / 1.08 dB/dB across the four windows
  (r 0.99–1.00) — nothing is created and nothing extra is lost;
* **every band's own law** sits inside 0.71–1.30 dB/dB in every window, and the
  linear-envelope test finds **1 band of 16** outside the attack's range, by +0.19 dB/dB, at
  500 Hz;
* the famous **tilt flip** (+0.364 dB/dB with level, r 0.70) survives, but with an honest base
  it is mostly the *low* bands' behaviour, not an upward transfer: the ≥ 2 kHz excess over a
  630 Hz–1.26 kHz base is +0.13 dB/dB at the attack and +0.05 at 100–400 ms — it **does not
  grow** (−0.08). The same for the bell (+0.25 → +0.13, growth −0.12). This is the same trap
  verify-data caught in the hat's "+8.4 dB tilt": a base band that under-grows manufactures a
  tilt.

What *is* real and must be built is the **swell as a shape**: the 1.6 kHz band rises 0.8 dB on
the softest take and 12.8 dB on the hardest, peaking 90–370 ms after the contact, and the
difference across the ladder is just the 1.6 kHz band's own law being 0.84 at the attack and
1.22 at 100–400 ms (+0.38) with 2.0–2.5 kHz at +0.19/+0.26 and 4 kHz at +0.23. That is ±0.4
dB/dB of **conservative** movement, inside the linear envelope, and it is realised by the two
sources every band of a real plate has — the contact's direct injection and the plate's own
slow redistribution — both scaling together. `p4` fits exactly that two-source form per band
and reaches **2.98 dB** mean absolute error over 14 takes × 19 bands × 117 frames, against
2.79–2.82 dB for a *fitted, level-independent* cascade and 3.20 dB for damping alone: the
cascade and the delayed source fit the ride within 0.2 dB of each other, and only one of them
has a feedback loop.

---

## 4. The crash: why a soft one is dark and a hard one a wash

### 4.1 What the measurements support, and what they do not

| claim | verdict | number |
|---|---|---|
| the **arrest ceiling** `f_max ∝ E^{2/(3+β)} = E^0.556` | **build it** | measured +0.0566 decades of f₉₅ per dB against +0.0556 predicted, r = +0.91 — a 2 % match over all 10 takes |
| the **front-speed** law `t ∝ E^−2` | **do not build it** | the time to cross 1/2/4 kHz gives −0.027/−0.041/−0.045 dec/dB against −0.200 predicted: 5–6× too shallow. And the crossing time is not even a measurable (f₉₅ exceeds 4 kHz in the first 2.5 ms frame of every take, because the stick's click is broadband) |
| "the 602 thin crash is barely nonlinear" | **corrected here** | its *total* band growth is mild (0.58–1.23 dB/dB), but its **time-resolved transfer is two-thirds of the Giant Beat's**: 8–16 kHz goes 0.78 → 1.53 → 1.80 dB/dB while 400 Hz–1.26 kHz falls 0.91 → 0.77 → 0.66, and 6 of 16 bands leave the attack's envelope by up to +0.88 |
| the **two-subsystem** topology (a separate 397–630 Hz reservoir) | **do not build it** | gap-methods' constrained refit costs only +0.31 dB (Giant Beat) and +0.26 (602), under the 0.5 dB rule: the data do not distinguish it |
| a cubic flux `Φ ∝ E^3` | **do not build it** | crash-data's p = 1 fits all 23 bands at 3.79/3.17 dB and p free gives 1.359/1.156 for 0.1–0.4 dB |
| the **ceiling alone**, with no transport | **not enough** | gap-methods: 6.31 dB against the cascade's 3.79, because 43.9 % of the cells *grow* by more than 3 dB after 15 ms (median +10.8 dB at 6.3 kHz) and a static shape cannot grow |

### 4.2 Why the cascade does not go in the audio path

Two findings of mine, both negative, both load-bearing:

**(i) A nearest-neighbour chain cannot reach the measured movement at any rate.** `p2`/`p3`
fit the plan's §3.6 chain `dE_b/dt = −E_b/τ_b + Φ_{b−1} − Φ_b` to the ride and both crashes,
initialising each take from its *own* measured 20 ms band vector (so any level dependence
already in the attack is carried in), with `c_b` and `τ_b` fitted. Then I fitted a free rate
scale **per take** — the upper bound on what any level-dependent rate law of that family could
buy. On the ride it bought **0.014 dB** of mean error, and p free preferred **p = 1.00
exactly** (0.7 → 2.81, 1.0 → 2.79, 1.3 → 2.89, 1.6 → 3.01, 2.0 → 3.13 dB). Worse, when I
fitted the scale to the *tilt* rather than to the mean, the chain **saturated**: the hardest
take wants +7.3 dB of late tilt and the chain reaches +1.25 even at ×58, because a faster
chain also empties its own donors. The chain is the wrong topology, not the wrong exponent.

**(ii) The metric that said "p = 1, level-independent" cannot see the question.** On the ride
the feature that moves 10 dB of tilt costs **0.4 dB** of mean band error. crash-data's
conclusion that "the cascade after 15 ms is linear with fixed rates" is a statement about a
mean that is blind to the transfer — the same kind of blindness gap-density found in a partial
detector and gap-methods found in an energy identity. It must not be read as "the crash is
linear": my §0(b) test proves the opposite on the same files.

### 4.3 The mechanism this design builds

**One static nonlinearity per strike, in the excitation stage, and a fixed linear chain.**

```
E_stroke      = (1/2) m_eff v^2                         from the contact, exactly
f_turb        = (E/E_knee)^m / (1 + (E/E_knee)^m)       the turbulent fraction, 0..1
E_direct      = (1 - f_turb) * E_stroke                 -> the modal bank, through the contact
E_wash        = f_turb * E_stroke                       -> the band chain, shaped by
f_max         = f_ref * (E_stroke/E_ref)^0.556          the ARREST CEILING (measured)
b_top         = the band containing f_max               the chain's reach this stroke
dE_b/dt       = -E_b/tau_b + c_{b-1} E_{b-1} - c_b E_b  level-INDEPENDENT rates, b <= b_top
```

Two scalars per piece (`E_knee`, `m`) plus the measured ceiling and the measured `c_b`, `τ_b`.
Everything is evaluated **once per strike** (and once per re-strike), so the audio path is a
linear bank plus 23 band reservoirs driven with shaped noise. No feedback loop, no stability
question, no energy identity to prove, nothing to oversample.

**Why this and not something else:**

* **It produces exactly the measured pattern and nothing more.** The donors lose `f_turb·E`
  and so grow sub-linearly; the receivers gain it and so grow super-linearly; the **total is
  conserved exactly**, which is the measurement (total 1.06–1.24 dB/dB while the bands move by
  over a dB/dB).
* **The required slope is inside the mechanism's reach.** `f_turb·E` grows at `1 + m` dB/dB in
  the knee region and at 1 above saturation. The Giant Beat's top octaves need 2.27–2.30
  dB/dB at 100–400 ms, so `m ≈ 1.3`; the 602 needs 1.53–1.80, so `m ≈ 0.6–0.8` with a lower
  knee. Those two numbers are the whole difference between the two voices — which is the right
  shape of answer, because they are two plates of two alloys and two thicknesses, not two
  mechanisms.
* **It is the threshold the data measured, stated as physics.** Below threshold a plate is
  linear and no cascade runs; above it a growing share of the stroke feeds the cascade. The
  Giant Beat's threshold is sharp (f₉₅ at 20 ms is 630 Hz for takes 02–05 and 2.5–10 kHz for
  06–11, the step falling between a peak of −24.7 and −21.2 dBFS — confirmed to the take by
  verify-data) and the 602's is absent (broadband within 7 ms on all ten takes, including the
  softest). One knee each, one high and one low, reproduces both.
* **The wash's character is the cascade's own.** The flux arriving in a band pumps that band
  with narrow-band noise, which is what the measurement says the wash *is* (Gaussian at every
  level, flutter 35 Hz at 2.5 kHz rising to ~90 Hz at 10 kHz and unchanged over the decay,
  OH_L/OH_R coherence 0.17–0.34 — so the two microphones' fine structure must be drawn
  separately, which is why §1.1's second noise draw is not optional).
* **A soft crash is dark for two reasons at once**, both physical: `f_turb → 0` so almost
  nothing reaches the high bands, and the contact's own spectrum is darker at low speed
  (+1.5 to +9.3 dB of 8–16 kHz tilt across a ×10 ladder, from Hertz alone). A hard one is a
  wash because `f_turb → 1` and the ceiling has moved up 0.0566 decades per dB.

**The glide.** The right crash's low partials start high and relax: +4 cents soft, +20 to
+128 cents hard at 211–317 Hz, relaxing over 0.6–1.5 s (crash-data; verify-data reproduced the
monotone relaxation and reports its own +35 cents as a lower bound, its method under-reading
+128 as +50). The left crash's sign is genuinely unresolved (negative, unordered traces,
reproduced). So: **one scalar glide per piece, on the identified lows only, fitted on the 602
and zero on the Giant Beat**, relaxing with a 0.6–1.5 s time constant. It is a per-mode
frequency offset driven by a once-per-exchange energy sum — the drum's own energy-glide
machinery with `β` per piece and `β = 0` as the null. Berger's uniform hardening on every
partial is exactly what these cymbals do *not* do (nonlinear-methods' negative result,
confirmed by measurement on three pieces), and it cannot feed a mode at rest anyway: the force
on mode *i* is `−λ_i (dT/m) q_i`, proportional to `q_i`.

---

## 5. Cost, stated per piece and for a groove

At 48 kHz, one core = 1.00, on the owner's machine. **No build was run** (the rules forbid it
and the slot belongs to other sessions), so these are state counts against measured per-mode
anchors, not wall-clock: Cantus's own shipped f32 phasor voice at **0.0035 % of a core per
mode** and model 7's f64 Verlet at **0.06 %** (gap-code reconciles both to ~6.5 ns a
mode-step), with gap-methods' measured single-thread throughput on this machine (45.5 GMAC/s
peak f32 gemm, 4.8–18.9 for 4–64 × 1500 matvecs).

| item | modes / states | oversampling | ops a sample | fraction of a core |
|---|---|---|---|---|
| hat top plate | 901 | 1 | ~4 MAC/mode | 0.032 |
| hat bottom plate | 739 | 1 | ~4 MAC/mode | 0.026 |
| hat contact ring, statistical | K = 8 × 1 640 `φ²` terms per 64 samples | — | ~26 MAC | 0.002 |
| hat contact ring, resolved (chick only, ~10 ms) | K = 8 one-sided contacts | 16–32 | 2KN per step | 0.006 amortised at 8 strokes/s |
| ride | 1 399 | 1 | ~4 MAC/mode | 0.049 |
| crash L | 1 567 | 1 | ~4 MAC/mode | 0.055 |
| crash R | 1 324 | 1 | ~4 MAC/mode | 0.046 |
| a stick contact, while it lasts (67–273 µs) | one weighted modal sum | 16–32 | — | 0.006 at 8 strokes/s |
| the band chain + reservoirs, per piece | 23 states + 23 × 3 biquads × 2 mics | 1 | ~8 flop/band | 0.003 |
| `field.rs` click/glow/tail, per piece | 13–23 bands × 3 sections × 2 mics | 1 | — | 0.004 |
| the choke, while a hand is on | one fma per mode | 1 | — | 0.001 |
| **the four systems together (hat pair, ride, 2 crashes)** | **5 930 modes** | **1** | | **≈ 0.24** |
| **a groove where a hat, a ride and a crash ring together** | the same four systems | | | **≈ 0.26–0.30** |

**A physical model costs per plate, not per stroke** (gap-methods' structural point, and the
single most important cost fact in the round): one plate struck repeatedly is one state
re-excited, so a 10 s ride on eighths that would need ~73 overlapping *sampled* voices needs
exactly **four** modelled systems. The cymbal cost is therefore **constant over any groove**
and independent of its density — which inverts the usual expectation and is most of why this
is affordable at all. Today's measured model-5 cymbals are 1.8–2.0 % each and a busy full kit
is 7.7–7.9 % (ADR 0124); this design's whole cymbal set is ≈ 24 % of one core, and it does not
grow with the groove.

Sample rate: **the same mode count and the same one step a sample at 96 and 192 kHz** (an
exact resonator has zero frequency error at any rate), so ×2 and ×4 exactly — 0.48 and 0.96
core for the set. Only the contact wants the higher internal rate, and it already has it.

**What I would drop first, in order** (each an economy tier, each judged blind against the
reference, the reference staying in the build):

1. the ring's point count, 8 → 4 (saves ~0.002 core — i.e. drop it only if the ABX says the
   arc's texture is inaudible, since it costs almost nothing);
2. the split twins above 3 kHz, one line instead of two: −25 % of the bank, ≈ 0.06 core, and
   the thing it removes is the 0.2–0.9 Hz beating, which is audible on an *open* hat and a
   ride hum and probably not on a crash;
3. the bank's top octave, 16 → 12 kHz: −25 % of the bank, ≈ 0.06 core, at 4–7 % of the attack
   and 3–5 % of the tail — allowed on the ride and the crashes, **refused on the hi-hat**,
   whose 8–16 kHz carries 18 % of its sustained energy and whose loudest third octave is
   10 kHz;
4. the ride's 10–16 kHz as a statistical band rather than modes: it holds 0.3–0.6 % of the
   ride's 0.5–2 s energy and gap-density showed it is **unresolvable in principle** there
   (modal bandwidth 1.08–1.38 Hz against the best resolution a 10 s file gives), so this one
   is free and should arguably be in the reference;
5. the second noise draw per microphone above 8 kHz (saves one `u32` and one `Third` a band).

Culling is nearly worthless on a plate and must not be counted on: a mode retires at 1.83 ×
T60, and with the open hat's 4.77 s that is 8.7 s of a 5–10 s life — 0–25 % against the drum's
50–70 % inside 0.3 s.

---

## 6. Identification: from the recordings to the parameters

A new tool family under `tools/tympanum-phys/plate/`, off line, in the `cantus-refs` venv.
Five stages; what is **fitted** and what is **derived** is marked at each.

**Stage 1 — the plate's geometry (derived, one solve per piece).** Diameter and mass are the
two parameters; `S`, `h`, `h_harm`, `D`, `Z`, `f_c`, `dN/df` and the eigenvalue ladder follow
by closed form (§1.1). The free-edge eigenvalues come from verify-theory's exact-rational
Rayleigh–Ritz table (`eig_table.npy`), the (0,s) and (1,s) families marked unreliable. `E` is
the one **fitted** elastic constant, from the identified lows with `h` fixed by the mass.
Taper: plate-physics's profile fit holds for the hi-hat (same masses, `h_c` 1.2 → `h_e`
0.74 mm) and **must be refitted for the ride and both crashes at gap-sizes' corrected
masses** — their old fits used masses 12–30 % low.

**Stage 2 — the named lines (fitted, per piece).** A *named* line is one that persists across
two disjoint windows of one decay **and** reappears in at least two other takes at the same
frequency with a sliding chance control under 0.15 (gap-density's gate). By that gate the
corpus supports ~60 lines on the hat, ~157 (tip) and ~128 (rest) on the ride, ~40 on the left
crash and ~17 on the right — **4 % to 13 % of the bank**. So the rule is **generate, do not
name**, with these pinned:

* hi-hat, under 1.5 kHz: **94.8, 561.9, 749.9, 1194.9 Hz** (561.9 is hihat-data's 561.82 Hz,
  their longest-ringing line at T60 14.46 s, found again by an unrelated method);
* ride, under 1.5 kHz: 96.5, 116.0, 157.0, **251.3**, 362.6, 413.1, 453.5, 669.8, 690.2,
  842.3, 1027.6, 1070.4, 1192.9, 1204.5, 1238.2, 1242.5, 1291.7, 1303.6, 1399.6, 1454.8 Hz
  (251.3 is ride-data's published 251.0, recovered by a method with nothing in common);
* right crash: 93.2, 105.4, 137.7, 158.3, 167.1, 190.8, 211.0, 219.2, 251.7, 264.3, 308.7,
  317.0, 325.6, 341.0, 377.9 Hz; left crash: 174.1, 241.40, 243.32, 248.9, 346.27, 348.28 Hz
  (two near-degenerate doublets split by ~2 Hz).

**Three lines must never be synthesised as plate modes**: 96.4/115.5/157.1 Hz (ride — stand,
floor, room), 52.1–53.8 Hz (the hat's stand/assembly — but see §2.4, it *is* driven by the
stroke and belongs to the assembly source), 50 Hz (mains), and crash-data's 114/122/148/179/
239/287/296 Hz room-and-sympathy set, including the left crash's loudest low peak at 148.7 Hz.

**Where the law takes over, per piece:** the hi-hat is **generated from 80 Hz up** (only four
lines survive three takes, so a named list cannot carry it); the ride is named 200 Hz–6 kHz,
generated above, and **statistical above 10 kHz**; the crashes are named below 500 Hz and
generated above (the right crash's 500–1500 Hz yields zero nameable lines and a corrected
count of about zero — it is a wash, as its own statistics said).

**Stage 3 — the loss curve (fitted, per piece, per third octave).** Floor-subtracted Schroeder
T30 with the fall actually available quoted beside every value, on the close microphone and
one overhead, at the softest, middle and hardest take. Never the raw file past `0.9325 T`, and
never a ride decay from a soft take (their files end 25–45 dB above the floor, and the ride's
125 Hz T30 reads 5.98 s soft against 15.2 s hard purely because the soft file is 3.3 s long —
that difference is the editor). The ride's law is cut at 10 kHz and the top two bands fitted
separately (the published law over-predicts 16 kHz by 2.2×, the most audible possible error in
a ride).

**Stage 4 — the contact and the velocity law (fitted, two numbers per articulation).** The
tip's stiffness and effective mass from the attack **colour**, never from a contact width
(§1.1). The velocity law from gap-speed's impulse ladder, with one absolute anchor left open.

**Stage 5 — the whole piece against the field (fitted jointly, then judged).** `cells.py`
with the plate's own gain anchor: **2–8 kHz over 20–200 ms**, never `cells.py`'s 35–200 Hz
over the first 100 ms, where a crash is 24–30 dB down and where verify-data measured the
gain drifting −0.12 to −0.48 dB per dB of stroke. The low bands come **out of the gain fit**
and get their own bleed/assembly source. The judge is `pair.py --plate` (stretches to 8 s,
bands to 16 kHz).

**Expected error, in the judge's own terms.** The bar, corrected by verify-data: above 630 Hz
two strokes of equal energy differ by only **0.95–1.48 dB** rms per third octave (hat
1.41/0.95/1.01, ride 1.11, crashes 1.48/1.38), so the bar is ~1.5 dB per band for the hat and
ride and 2.0–2.4 dB for the crashes — *not* the 2–3 dB that was adopted from the low bands'
2.6–6.8 dB of movement, which is bleed and the stand. What I expect this design to reach, from
my own fits of its exact form to the same files:

| piece | my fitted form's mean \|dB\| (20–600 ms, per band, per frame) | the bar | the gap |
|---|---|---|---|
| ride, two sources per band | **2.98** | 1.5 | 1.5 dB |
| ride, worst band (250 Hz) | 5.7 | — | the struck low reservoir, where bleed also lives |
| ride, 4–16 kHz | **1.0–1.9** | 1.5 | at the bar |
| crash R | **3.71** | 2.4 | 1.3 dB |
| crash L | **4.56** | 2.4 | 2.2 dB |

So the honest expectation is **at the bar above 4 kHz, 1.5 dB over it in the mid bands, and
2 dB over it on the Giant Beat** at the first delivery — before the identification is fitted
piece by piece rather than by my 3-parameter shapes. That is the number each delivery must
beat, and the gap is where the days go.

---

## 7. Tests, written first

### 7.1 Nulls — every nonlinearity off equals the linear plate to the bit

| test | threshold |
|---|---|
| the hi-hat's gap beyond the pedal's travel | the voice equals two free plates summed, **bit-identical** (`wires.rs`'s "lifted off, not there, to the sample") |
| `f_turb = 0` on a crash | equals the linear plate, **bit-identical** |
| the arrest ceiling above 16 kHz | **bit-identical** to no ceiling |
| the choke's `R = 0` | **not one sample touched** |
| the glide's `β = 0` | **bit-identical** to the fixed bank |
| the assembly/stand source at 0 | **bit-identical** |
| the second noise draw with the same seed | reproduces the one-draw path exactly, so the change is provable |
| `model` 1 and 2 with model 7's plate in the build | the golden hashes do not change (and gap-code establishes that **no** golden holds Tympanum's modelled kits, so this delivery mints none; `DSP_VERSION` still moves for its row) |

### 7.2 The laws the engine must obey

| test | threshold |
|---|---|
| block size | blocks of 1, 7, 64, 480, 4096 and random render the same bits, **tolerance 0** |
| offline equals real time; parallel equals serial | **bit-identical** |
| determinism | the same bits on Windows, Linux and macOS (`cantus_dsp::math` only; every draw from a count and a salt) |
| real time | `rt_memory` counts no allocation, lock or I/O in a model 7 kit's render; the contact is one division per point, the duty one tabulated `Q` per point per 64 samples, the chain 23 states — **nothing iterates to convergence** |
| passivity | once the stick has left, total energy never rises, for every piece, velocity, tuning and at 44.1/48/96 kHz. Written on the **net energy over a stretch**, never on frame-to-frame monotonicity — verify-data measured the real cymbal's radiated total wandering *up* by 0.25–0.57 dB between frames well after the contact (beating between near-degenerate modes), so a monotonicity test would fail against the recording itself |
| rest | the voice reaches exact silence and stays (`LET_GO` 1e−11 while the beater is off; rest 1e−14 with both fields quiet), inside 600 blocks of 4800 = 60 s, which `inst_contract` already enforces **the day the plate exists** |
| the level law | 17 velocities through the engine's render, monotone on three seeds, each step within ±1.5 dB of the reference's; the first-80 ms RMS within 1.5 dB of generation 6 at each of the 17 `LAW_VELS` and strictly growing, for tables 1, 2 and 3 as well as 4–8 |
| the e2e gate | 4–12 kHz spectral flatness **> 0.03** for the crash and **> 0.15** for the closed hat (gap-code's correction: the 0.1 everyone quoted is the crash tail's L/R **correlation**, not the flatness; a design budgeted against 0.1 was budgeted against the wrong number by 5×). DRSKit's own flatness is 0.12–0.24 and model 4's rejected cymbal 0.002 |
| end to end | a new Tympanum at `model` 3 through `CantusApp::assemble` plays every cymbal pad of both kits; and the two assertions that must now **flip** are `tympanum_e2e.rs:742-746` and `:747-751` ("the closed hat under model 3 plays model 2's bits", "the crash at model 3 equals model 1") |

### 7.3 The tests that would catch a wrong mechanism — my two, plus the pedal's

These are new, they are cheap, and they are the ones that separate this design from a wrong
one. Each is a rendered measurement with no listener.

| test | threshold, from the measurement |
|---|---|
| **conservation** (`p8`'s table, rendered) | over a 20 dB ladder: the hat open and semi-open **total** 0.85–1.10 dB/dB in every window with no group outside 0.8–1.1; the ride total 0.90–1.10 with its groups inside 0.8–1.15; the closed hat total rising to **1.4–1.8** at 100–400 ms with every group moving together; each crash's total **1.0–1.3** while 8–16 kHz reaches 1.5–2.3 and 400 Hz–1.26 kHz falls to 0.4–0.8 |
| **the linear envelope** (`p7`, rendered) | the hat open/semi-open and the ride: **0–1 bands of 16** outside the attack's law range at 100–400 ms; each crash: 2–7 bands outside, worst +0.25 to +0.40, growing to +0.78/+0.88 by 400–900 ms |
| **the hat's sign flip** | `dR/dx` **negative** (−2.0 to −4.3 dB/s per dB) for closed and closed-shank, **positive** (+0.4 to +1.0) for semi-open in the 20–200 ms window, and **zero** (±0.1) for open — all from one signed gap, with nothing fitted per state |
| **the pedal's continuity** | CC4 swept 0 → 127 in 128 steps moves T30 at 8 kHz **monotonically** between the closed (0.24–0.33 s) and open (6.1–7.5 s) values with **no step over 1.5 dB** of decay rate between neighbours, and the third-octave spectrum's step under 1.0 dB — the test the three measured anchors cannot provide (verify-data: "the half-open continuum has three points and the model needs a curve") |
| **the swell's shape** | the 1.6 kHz band's rise over its own 20 ms value grows from 0.8–2 dB at the softest to 7–13 dB at the hardest, peaking 90–370 ms after the contact (ride, 14 levels) |
| **the arrest ceiling** | f₉₅ at 20 ms rises **+0.0566 ± 0.015 decades per dB** of stroke energy on the Giant Beat with r ≥ 0.85, and **+0.006 ± 0.015** on the 602 thin (no dependence) |
| **the chick** | a 7 ± 2 ms rise to −20 dB on the close path; envelope peak-to-median **≥ 28 dB** at 4 kHz (a noise burst gives 21.6); kurtosis **> 3.3**; and darker when harder (dB/dB ≈ 1.7 under 100 Hz against ≈ 0.4 at 4 kHz) |
| **the closed hat is noise** | crest 8.9–10.8 dB in 20 ms pieces, excess kurtosis at or below a matched decaying-noise reference, KS distance against a normal ≤ 0.015 after envelope normalisation, event rate 0.4–2.7× the reference |
| **stroke to stroke** | third-octave spectrum of the first 200 ms varies **1.0–1.5 dB** rms above 630 Hz (hat, ride) and 2.0–2.4 (crashes), with **~1 dB above 630 Hz and nothing below 160 Hz** randomised (the low bands are a separate bleed source — a model must not randomise its own low end by several dB), and **frequencies must not vary** (±1.5 cents) |

### 7.4 What an outside source pins

Not one of these is our own emulation, and none is our own writer.

| quantity | outside source | tolerance |
|---|---|---|
| the free-edge eigenvalue ladder | **Leissa, NASA SP-160**, eight published values | ≤ 0.4 % |
| the same, independently | Ducceschi & Touzé 2015's mode indices 846/881/715 for (0,18)/(24,8)/(50,0) | ≤ 3.5 % |
| the mode count | Weyl, `N(λ) = λ/4 + 0.853√λ − 1.21`, leading term exact | 2 modes in 665 at λ = 2500 |
| the alloys | **Paiste's own series pages**: Formula 602 = CuSn20, Giant Beat = CuSn8 | exact |
| the masses | **cymbal.wiki**, 13 model pages, with n and spread | medians, n = 1–28 |
| measured thicknesses | **Nguyen & Touzé 2019** (calliper, two Paris shops): crash edge 0.5–0.9 mm, centre 0.9–1.4, ride up to 1.5 | bracket |
| Hertz contact time | the analytic rigid-target closed form `x_max = (5mv²/4k)^0.4`, `t_c = 2.9432 x_max/v`, FWHM/t_c = 0.549 | 3 digits |
| thermoelastic loss | `Δ_E = Eα²T₀/ρC_p = 2.90e−3`, `T60 = 13.8τ/Δ_E` — and the honest share: **35 %** (hat), 56 % (ride), 66–77 % (crashes) of the measured frequency-independent floor, not "nothing else" | derivation |
| the shell's ring frequency | `f_ring = c_p/(2πR_s) = 562–873 Hz`, above which a flat free plate is fair; `R_s = 0.8 m` for a 14″ hi-hat from **Sekiguchi & Samejima 2023** | bracket |
| the choke's resistance | a hand's mechanical resistance, order 10–100 N s/m, against the derived 58/87/121 N s/m at the rim | order |
| the arrest exponent | wave turbulence, `w_max ∝ E^{2/(3+β)}`, β = 0.6 → 0.556 | **2 %** |

**What goes on `docs/beta-checklist.md`** (owner-only or hardware-only, cheapest first):
(1) ask DrumGizmo's authors for the four diameters and weights — it retires the largest
common-mode uncertainty in the whole study for one message, and it is an owner decision
because it names the project to an outside party; (2) weigh a real 602 Medium hi-hat's two
plates separately (`m_bot/m_top` = 1.220 at 14″ against 1.166 at 15″, and the two ladders are
scaled copies in exactly that ratio, so separating them in the open-hat recording would settle
14 against 15 inch **from the audio alone** — the one acoustic size test that is not
degenerate); (3) ten minutes with a calliper and a kitchen scale (diameter, mass, thickness at
the edge / 0.5 R / 0.8 R / beside the bell at four azimuths, bell diameter and height, profile
height); (4) **press a real hat's rim with 100/200/500 g and read the deflection** — this one
is mine to ask for, because it is the only direct test of §2.1's over-damping result; (5) the
clutch's force, with a luggage scale; (6) a stick dropped from 50/200/450 mm at a fixed gain,
which calibrates the whole velocity ladder in m/s.

---

## 8. Files

**New, all under `crates/cantus-dsp/src/dsp/`** (sizes are the file's own, in lines):

| file | purpose | ~lines |
|---|---|---|
| `pulsus_struck_plate.rs` | `plate::Plate`: the exact modal resonator, the strike, the zones, the choke, the rest/cull, `voice(ratio,ring)` | 520 |
| `pulsus_struck_plate_ring.rs` | the hi-hat's contact ring: the live gap, the duty statistic and its `Q`, the resolved chick, the two-plate coupling | 300 |
| `pulsus_struck_plate_wash.rs` | the band chain, the turbulent fraction, the arrest ceiling, the shaped-noise reservoirs | 220 |
| `pulsus_struck_plate_hat_data.rs` | generated: the hat pair's two mode tables, loss curves, ring geometry, assembly source | 900 |
| `pulsus_struck_plate_ride_data.rs` | generated: the ride's modes, zones, loss curve | 800 |
| `pulsus_struck_plate_crash_l_data.rs`, `..._crash_r_data.rs` | generated: each crash's modes, loss curve, knee, ceiling, chain rates | 700 each |
| `pulsus_struck_plate_tests.rs` | §7's laws as tests | 450 |
| `tools/tympanum-phys/plate/{geometry,lines,loss,contact,emit}.py` | §6's five stages | 1 100 |
| `docs/adr/0169-tympanum-model-7-the-struck-plate.md` | the decision: what is linear, what is not, and the two tests that gate it | 180 |
| `crates/cantus-ui/locales/**/tympanum_plate.{en,es}.txt` | the new controls, both locales, line-for-line parallel | 40 each |

**Existing, touched — and the drum's own file is not among them.** `pulsus_struck.rs` needs
**zero edits**: a `struck::plate` sibling reaches every private it holds. What I need of other
owners:

| file | what I need | if the answer is no |
|---|---|---|
| `dsp/pulsus_struck_kit.rs` (the kit's owner) | four edits: (a) `enum Voice { Drum(Drum), Plate(Plate) }` with nine delegating arms — not a trait, because the hot loop borrows two pieces at a time and `Bank` is `Clone + Debug` under `forbid(unsafe_code)`; (b) a **side lane** (`lane_s: Vec<f32>` + `side: bool`, 1 KB a piece), emitted as left = main + side and right = main − side, the measured bank's own convention, with a drum's path byte-for-byte today's; (c) **`APART`/`HEARS` widened from `[5]`** and every `.min(4)` removed; (d) nothing else | (a) a second `Bank` beside the first, costing one more air exchange and losing cross-piece sympathy between drums and cymbals; (b) **there is no fallback** — without the side lane a plate is silent in its own close microphone, so this one is load-bearing and must be agreed before E6 starts; (c) without it a plate silently inherits Floor 2's distances and `hears[4] = 0.0`, i.e. the plates appear not to answer the other pieces |
| `dsp/pulsus.rs` | two new `Strike` fields (`openness: f32`, `foot: bool`) and five call sites; a struck twin of `m.ringing` so a ringing open hat can be killed | pass openness through an existing field and lose the ride's zone, which costs the bell |
| `dsp/tympanum_model_paths.rs` | nothing, if the side lane lands: it already decodes left/right at `:406-409` | — |
| `cantus-ui/src/.../tympanum_cards.rs` | two live repairs gap-code found: the openness card's `tight` and `half` stops match no articulation in either modelled kit and do nothing; and show the **live** CC rather than the articulation last played | leave them; they are not this design's to force |
| `cantus-project/src/format.rs` | **schema 91**: a migration that writes nothing, `fixtures/v91.cantus`, every old fixture still loading. Needed because this design *stores* real parameters — a cymbal's diameter, mass, thickness, bell and the hat's gap, which is the owner's own direction ("the real parameters of every kind can be played with") | keep the parameters un-stored and derived from the piece id; the player then cannot change them, and the advantage the owner names is lost |
| `locales/**/tympanum.{en,es}.txt` | rewrite `:269-270` in **both** files — `model_7` and `model_7_tip` still say "the other pieces play model 6" | — |
| `docs/round43/tympanum.md`, `docs/BACKLOG-excellence.md` | the round's log and the economy tiers | — |

No file outside `crates/cantus-dsp`, `crates/cantus-ui/locales`, `cantus-project`, `docs/` and
`tools/` is touched, and nothing in `pulsus_struck.rs`, `field.rs`, `wires.rs` or `uneven.rs`
is modified — `field.rs` gains its second noise draw as an **additive** `FieldSpec` option, so
the drums' bits do not move.

---

## 9. Deliveries, in order

Each ends in `F:\projects\cantus-work\listen\tympanum-r43\eN\` with `escuchar.html` (Spanish,
named), the piece before (model 1) and after (model 7) beside the four recorded kits at pp, mf
and ff plus one groove at one loudness, `ABX-Tympanum-eN.zip` (16 trials), the element page
rerun and the numbers before and after. **Done = the element gate green and the owner under
12 right of 16.**

**I propose one change to the plan's order: the ride first, not the hi-hat.** The plan put the
hat first because it is the busiest piece of a groove — a cost argument, written before these
measurements. The ride is now the piece my two tests show is **purely linear**, it has the most
named lines (157 against the hat's 60), the clearest zone evidence (one mode set, three radii)
and the cleanest decay law, so it proves the entire plate machinery — bank, contact, zones,
field, side lane, the judge — **with no nonlinearity at all**. If the plate voice is wrong,
L1 says so in six days with nothing else in the way. The hat then adds exactly one mechanism
(the ring) and the crashes exactly one more (the turbulent fraction). Under "quality first" and
"close every gap a feature leaves in the same round", that ordering is strictly better. It is a
decision for the round's owner, not mine, so it is listed in §11.

| # | delivery | what the owner hears | tests | gate | days |
|---|---|---|---|---|---|
| **L1** | **the plate voice, proved on the ride** — the contract (`model` 3's plate, schema 91, ADR 0169, locale keys, the `Voice` enum, the side lane, `APART`/`HEARS`), the exact modal resonator, the bank generator, the stick contact, zones by strike radius, the loss curve, `field.rs` with its second draw | the ping of the bow, the bell's note and the edge's body, a jazz ride pattern whose wash builds; a ride that rings 13 s at 250 Hz and 0.6 s at 16 kHz | §7.1 nulls; §7.2 all; conservation (total 0.90–1.10 dB/dB); the linear envelope (≤ 1 band of 16); the swell's shape; stroke-to-stroke 1.0–1.5 dB above 630 Hz | element gate green on bow, bell and edge; ABX against DRSKit, Big Rusty and Virtuosity **under 12/16** | 6 |
| **L2** | **the hi-hat** — two plates, the contact ring with its live gap and computed duty, the continuous pedal, the resolved chick, the assembly source and the pre-knock | closed, half-open sizzle, open and the pedal's chick from one object; a 16th-note pattern opening and closing with no step; the hat ringing longer when hit harder and the semi-open shorter | §7.1 (the gap beyond travel = two free plates, bit-identical); the **sign flip** (negative closed, positive semi-open, zero open); the **pedal's continuity** (128 steps, no step over 1.5 dB); the chick's four numbers; the closed hat is noise | the three measured anchors hit (T30 at 4 kHz 0.33 / 1.82 / 7.45 s); ABX on four articulations against the four kits and Unruly's six openings **under 12/16** | 6 |
| **L3** | **the two crashes** — the turbulent fraction, the arrest ceiling, the band chain and its reservoirs, the 602's glide | soft, medium and hard crashes that differ in kind and not only in level; a Giant Beat that turns to wash above its threshold and a 602 that is broadband at every level; a crash struck twice | §7.1 (`f_turb = 0` = the linear plate, bit-identical; the ceiling off, bit-identical); conservation (total 1.0–1.3 while 8–16 kHz reaches 1.5–2.3); the linear envelope (2–7 bands out, worst +0.25 to +0.40); the arrest ceiling's slope | element gate at 2.0–2.4 dB per band; ABX pp/mf/ff and the double stroke against the three kits **under 12/16** | 5 |
| **L4** | **the set, the choke and the economy tiers** — the choke at the rim on all four pieces, the inert choke group and the two dead UI stops repaired, the physical parameters in the Kit view, the economy tiers of §5 each blind against the reference, `full_kit_cost` for model 7 **timed beside model 5 in the same run** | the nine GMD grooves with generated cymbals; a choked crash and a choked ride; the same grooves at each economy tier | the whole suite; the cost reported as a ratio, never fixed milliseconds; each tier blind against the reference | every tier at chance against the reference; the set's cost stated per piece and for the groove | 4 |

**21 days.** The first three merge into the round's integration branch as their tests go green,
so the integrated-tree review runs mid-round rather than at the end.

---

## 10. Risks, each with the experiment that retires it

| # | risk | the experiment |
|---|---|---|
| 1 | **The crash's wash sounds too orderly.** My one nonlinearity is static per strike; if the owner's ear wants the wash to *churn*, a running term is needed and the lean claim fails on the crash. | L3's ABX is already the test. Before it: render the Giant Beat at ff beside DRSKit and measure the flutter rate (35 Hz at 2.5 kHz rising to ~90 Hz at 10 kHz, unchanged over the decay) and the envelope-normalised kurtosis (2.65–2.98). If the rate is right and the kurtosis Gaussian and it still sounds orderly, the next term is a slow random modulation of the chain's rates — one `u32` a band, still outside the feedback loop. |
| 2 | **The contact ring over-damps or under-damps the closed hat.** §2.1 shows the window is narrow: a few per cent of duty, and one rigid point is already ×2 too much. | Rendered, before any listening: sweep the preload over 1–10 N at K = 4, 8, 16 and read T30 per third octave against the measured 0.45 → 0.24 s. The prediction is that the fitted duty lands at 2–7 % and that the **frequency trend rises ×1.9**, which a compliance in series cannot give. Then (4) on the beta checklist settles the real rim stiffness. |
| 3 | **A re-strike on a ringing plate does not cascade faster.** Nothing in DRSKit measures it (single strokes only), so by this design's rule it is not built — and a drummer's ride pattern is nothing but re-strikes. | Record one, or accept the published physics: strike a crash twice at 200 ms and measure whether f₉₅ at 20 ms after the *second* stroke exceeds what the second stroke's own energy predicts. If it does, `f_turb` takes the plate's *current* energy as well as the stroke's — one more term in the same static expression, still outside the audio path. This is the first thing to put in front of the owner's ear in L3. |
| 4 | **The ride's 500 Hz residue.** One band of 16 leaves the linear envelope by +0.19 to +0.37 dB/dB, and it is the band carrying the struck reservoir. | Re-measure that band with the 250–500 Hz bleed separated: the same regression on `Ride_rest` (an edge stroke that drives the lows) and on the overheads, where the bleed's share differs. If the residue survives on both, the ride gets the crashes' mechanism with a very low knee — one scalar, no new code. |
| 5 | **The hat's bottom plate.** gap-density says only the struck plate's lines are resolvable, so I drive the bottom plate through the contact and never identify it. If the open hat's beating needs two *interleaved* ladders, the bank is wrong. | The beta checklist's test (2): the two plates' ladders are scaled copies in the ratio `m_bot/m_top`, so separating them in the open-hat recording tests the assumption *and* settles 14 against 15 inch. No hardware. |
| 6 | **The sizes.** A 2-inch error is ±5 % in every frequency and **±30 % in impedance** — frequencies the ear forgives, impedance it may not (it sets the contact time and the attack's brightness). | Ask DrumGizmo (owner decision). Meanwhile ship diameter and mass as stored parameters with gap-sizes' alternates as presets, and make L1's ABX include the 18″ ride beside the 20″: if the owner cannot tell, the risk is retired by irrelevance. |
| 7 | **Over-damping by the choke, or a choke that cannot be judged.** DRSKit has no choke take, so the only anchor is a derived resistance. | Render R = 10/20/50/100/200 N s/m and check T60 against verify-theory's table (292/146/58/29/15 ms); then one listening pass. If the owner wants it faster, R is one scalar and the range is published. |
| 8 | **The field's glow has no plate analogue.** I replace `nl_power` with a bending-energy excess, fitted — which is the one place a fitted quantity enters the audio path with no physical anchor. | Null it first (glow 0) and measure the element gate with the modal bank alone; the glow is allowed only the residue the gate still misses, and its share is reported. If the residue is under the bar, drop the glow entirely. |
| 9 | **Two of my own measurements rest on gap-speed's ladder.** If its ×7.9–19.7 spans are wrong, every dB/dB in §0 scales inversely. | The spans are already cross-checked across five microphones to ±5–20 %, and the *signs* and *growths* my design turns on are invariant under any monotone rescaling of the ladder. The beta checklist's dropped-stick calibration (6) pins the absolute scale. |
| 10 | **The e2e flatness gate at 0.03 is a floor, not a target.** DRSKit is 0.12–0.24; a bank of 1 500 modes plus noise could pass 0.03 and still sound synthetic. | Report the measured flatness beside DRSKit's at every delivery, and treat anything under 0.10 as a fail by this design's own standard even though the test passes. |

---

## 11. The decisions this design asks of the round

1. **Build the ride first** (L1), then the hat, then the crashes — against the plan's E6/E7/E8
   order. Reason in §9.
2. **The side lane in `pulsus_struck_kit.rs` is load-bearing**, not a refinement: without it a
   plate is silent in its own close microphone and in every mono path. It must be agreed with
   the kit's owner before L1 starts.
3. **Schema 91**, because this design stores the real physical parameters the owner asked to be
   able to play with. If the round would rather not bump, the parameters stay derived and the
   player loses them.
4. **No nonlinearity in the audio path beyond the two contacts**, and therefore none of
   gap-methods' two new tests. If a later round adds a von Kármán term, those tests come with
   it — a finite-difference gradient test and a drift bound — and so does the ADR sentence
   gap-methods drafted: *energy conservation is an identity of the update and proves nothing
   about the nonlinearity.*
5. **`full_kit_cost` has never run at `measured_gen = 7`.** Two lines of test code make every
   cost figure in §5 firm or move it by a known factor; it should be run once, by whoever owns
   the build slot, before L4 reports a cost.
