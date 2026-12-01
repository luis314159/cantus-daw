# The cymbals of model 7, as physical objects

design-physical, round 43, 2026-11-28. One of several designs written from one angle; this one
is **the physics to the end**. Every number is either measured by one of the nine research
agents (cited by agent), derived by a verifier, or computed by the five scripts in
`F:\projects\cantus-work\tympanum-r43\cymbals\design-physical\` (`d1_params.py`, `d2_hihat.py`,
`d3_film.py`, `d4_strike.py`, `d5_cost.py`, `params.json`).

## 0. The case for this angle, in five sentences

The owner's market advantage is that **the parameters are real**, so the design must be an
object and not a bank of fitted tables: a tapered, domed bronze shell on a felt, two of them
in a hi-hat meeting over an arc that the pedal grows, with air between them. The research
settled enough physics to do it: the plates' sizes and masses are pinned (gap-sizes), the mode
budget is **1 500 a plate and not 4 500** (gap-density), the hi-hat needs **no nonlinearity at
all** because every level-dependent thing measured on it lives at its two contacts (gap-speed),
and the crash's arrest ceiling is the law while its front-speed law is not (verify-theory).
What this buys that no lean model can: a hat that answers tightening the clutch because the
clutch is a gap in millimetres, a bell that is a bell because the shell is domed, a crash that
washes because its own waves exchange energy, and a closed hat that is *not* the open hat
damped because a ring of contacts changes the eigenproblem. **It costs 0.42 of a core at
48 kHz for all four voices** — seven times model 5's sampled cymbals, and constant over a
groove however busy, because a modelled plate costs per *plate* and a sampled one per *stroke*.
The honest price is elsewhere: the offline identification is a real piece of work (one
generalised eigenproblem per plate, run in `tools/`, never in `Bank::new`), and the whole set is
about thirty days.

---

## 1. The model, piece by piece

### 1.1 What every plate is

One **tapered, domed, free-edged bronze shell with a clamped centre hole**, carried as a modal
bank whose modes are the *real* shell's, solved offline. Five plates, four voices.

**The state, per plate** (all per-sample state f32, all coefficients f64, precomputed):

| state | size | what it is |
|---|---|---|
| `x[i], y[i]` | 2 N f32 | the i-th mode's exact-resonator pair (displacement, scaled velocity), mass-normalised: `∫ρh Φᵢ² dA = 1` |
| `s[c]` | C f64 | the c-th stress (Airy) channel's amplitude, `C = 8` |
| `psi` | 1 f64 | the SAV auxiliary, `ψ = √(2V)` |
| `ring[k]` | 2 K f32 | the k-th rim contact's gap and its rate (hi-hat only), `K = 64` |
| `an[n], bn[n]` | 2 n_max f32 | the bank collapsed into angular harmonics (the ring's scratch, `n_max = 68`) |
| `ctc` | 6 f64 | the beater's state while it is on the plate |

**The linear step, exactly** — the one decision that everything else rests on. Each mode is an
*exact* (impulse-invariant) second-order resonator, not a Verlet step:

```
        ω_d = √(ω_i² − σ_i²)                     (built offline, f64)
        a   = exp(−σ_i dt)
        c   = a·cos(ω_d dt)        s = a·sin(ω_d dt)
        per sample, per mode:
        x' = c·x − s·y + dt·f_i
        y' = s·x + c·y
        out += w_i · (ω_i² x' )                   (acceleration: see 1.5)
```

`f_i` is the total force on mode i this sample (contact + ring + stress channels + choke).
Four multiplies, four adds, two for the drive, two for the output weight: ~8 flops a mode a
sample, which is Cantus's own measured **0.0035 % of a core per mode** (the shipped f32 phasor
voice). Three reasons it must be this and not model 7's f64 Verlet:

1. **Verlet is wrong at the top of the band.** verify-theory's exact leapfrog relation gives
   **+88.5 cents at 16 kHz at oversampling 2** and instability at oversampling 1 (ω dt = 2.094).
   The exact resonator has *zero* frequency error at any ω below Nyquist, at any sample rate.
2. **Cost.** Verlet at 0.06 %/mode puts five plates at 3.7 cores *linear*; the exact resonator
   puts them at 0.21. gap-code reached the same conclusion from the cost side independently.
3. **The null tests become exact rather than approximate.** A fixed linear recurrence with
   precomputed coefficients is bit-identical under any chunking and under offline-equals-real-
   time by construction; there is nothing to tolerate.

**The parameters, per plate** (`d1_params.py`; diameter and mass are the only two inputs —
everything below is derived, and that is the point):

| | hat top | hat bottom | ride | crash L (B8) | crash R |
|---|---|---|---|---|---|
| model | 602 Medium | 602 Medium | 602 thin | Giant Beat | 602 thin |
| diameter | 14 in (alt 15) | 14 in | **20 in** (alt 18) | 18 in (alt 20) | 18 in (alt 16) |
| mass | 824 g | 1 005 g | 2 210 g | 1 314 g | 1 532 g |
| alloy, ρ | CuSn20, 8 573 | CuSn20 | CuSn20 | **CuSn8, 8 801** | CuSn20 |
| E (fit from the ladder) | 100 GPa (85–105) | 100 | 100 | 105 (100–110) | 100 |
| developed area S = 1.04πa² | 1 033 cm² | 1 033 | 2 108 | 1 707 | 1 707 |
| mean thickness h = m/ρS | 0.931 mm | 1.135 | 1.223 | 0.874 | 1.047 |
| harmonic mean (what dN/df sees) | 0.875 | 1.067 | 1.150 | 0.822 | 0.984 |
| taper h_c → h_e, law q | 1.65→0.67, q 1.5 | 2.03→0.81, 1.5 | 1.98→0.78, 1.0 | 1.41→0.56, 1.0 | 1.86→0.75, 1.5 |
| D = Eh³/12(1−ν²) | 7.54 N·m | 13.67 | 17.10 | 6.57 | 10.72 |
| Z = 8√(Dρh) | 62.0 N·s/m | 92.3 | 107.1 | 56.9 | 78.5 |
| dN/df (Weyl, multiplicity) | 56.5 /kHz | 46.3 | 87.8 | 98.3 | 83.1 |
| **modes under 16 kHz** | **904** | **742** | **1 405** | **1 573** | **1 329** |
| coincidence f_c | 19.3 kHz | 15.8 | 14.7 | 20.3 | 17.1 |
| shell ring f_ring | 516 Hz | 516 | 361 | 406 | 401 |
| dipole short circuit c₀/4a | 482 Hz | 482 | 338 | 375 | 375 |
| rim stiffness 3.25 D/a² | 0.77 kN/m | 1.41 | 0.86 | 0.41 | 0.67 |
| thermoelastic T60 floor | 27.1 s | 40.3 | 46.8 | 24.0 | 34.2 |
| sagitta / R_s | 15.1 / 1 053 mm | — | 21.6 / 1 505 | 19.4 / 1 354 | — |
| bell diameter (0.197 d) | 70 mm | 70 | 100 | 90 | 90 |

The taper is **refitted at the corrected masses** — plate-physics's profile fits predate
gap-sizes' page-by-page reading, which moved the ride's mass by 12–30 % — by constraining both
the measured mass and the harmonic-to-mean ratio 0.94 that the mode count requires. Every edge
thickness lands inside Nguyen & Touzé's calliper-measured 0.5–0.9 mm for a crash edge, which is
an **outside source** the fit was not given.

Two numbers to carry with their error, because the ear will notice one of them: a 2-inch size
error is **±5 % in every frequency, which the ear forgives, and ±30 % in Z, which it may not**
(gap-sizes). Diameter and mass are therefore exposed as the plate's two parameters, with the
alternates as presets, and the beta checklist's first step (ask DrumGizmo's authors, who
recorded the kit) retires the doubt for the cost of one message.

### 1.2 What is linear, and why the data demands it

**The plates are linear banks. All of the hi-hat's level dependence, and most of the ride's, is
at the two contacts.** This is not a simplification, it is what three independent measurements
force:

- **No tension nonlinearity anywhere.** 10 cents of drift at 1.85 kHz over 4.5 s on the hat,
  frequencies repeating stroke to stroke to **±1.5 cents**; the ride agrees to ±1.5 cents
  between its softest and hardest take (hihat-data, ride-data, both confirmed by verify-data).
  And Berger's one-tension reduction — the term model 7's drums already carry — *cannot feed a
  mode at rest*: its force on mode i is proportional to q_i (nonlinear-methods' algebra,
  confirmed by verify-theory). It is useless as a cymbal cascade and wrong as a glide. **Do not
  reuse the drum's tension term on a plate.**
- **T60 does not scale with velocity.** The open hat struck harder rings *longer* overall
  (Schroeder T30 7.20 → 7.51 s); the published 7.80 → 4.74 s was one slope fitted to a
  two-sloped decay (verify-data). So σ_i is fixed per mode, and the amplitude dependence belongs
  to the contacts.
- **The closed hat's brightening is the Hertz contact, full stop.** Over the measured ×10–12
  speed ladder the 8–16 kHz excess grows +1.0 to +7.1 dB measured, and the Hertz contact alone
  supplies +1.5 to +9.3 dB — it *brackets* the measurement, leaving 0 ± 3 dB for anything else
  (gap-speed). My own integration at the corrected impedances gives +1.1 to +1.3 dB over a ×10
  ladder on the close-microphone convention (`d4_strike.py`), which sits at the lower end of
  that bracket with the tip's along-grain stiffness.

So the only nonlinearity in the design is **geometric (von Kármán)**, it is switched on only
where the amplitude calls for it, and it is off on the hi-hat.

### 1.3 The nonlinearity: C rank-one stress channels, quadratised

The von Kármán plate couples transverse modes through the in-plane (Airy) stress function. The
full Galerkin tensor is O(N⁴) and out of the question (nonlinear-methods: 7.7×10¹² MAC/s at
800 modes). The reduction that keeps the physics is **C Airy modes carried explicitly**, which
is what nonlinear-methods ranked third and gap-methods costed as the only genuine von Kármán
option that fits real time. With each channel's coupling taken rank-one in the mode index
(`H^c_ij = u^c_i u^c_j`, which the free circle's own triad selection rule makes a good
approximation — the Airy angular index must equal |n_k ± n_l|, so a channel talks to a narrow
band of mode pairs), the whole nonlinearity is:

```
    gather      s_c = Σ_i u^c_i x_i                       (C·N MAC)
    potential   V   = ¼ Σ_c s_c⁴ / λ_c                    (C flops)
    gradient    ∂V/∂x_i = Σ_c (s_c³/λ_c) u^c_i            (C·N MAC)
```

`2CN` MAC a step, as gap-methods counted. Three properties that matter:

1. **The gradient is exact and trivial.** gap-methods' worry — that on a disc the pseudospectral
   `f1 = ∇V` identity fails and f1 must be written as the adjoint of f2 — **does not arise in the
   rank-one form**: V is an explicit quartic in the gathers, so `∂V/∂x` above *is* its gradient,
   to the last bit. That is a real reason to prefer this reduction over the pseudospectral
   scheme for the shipped voice, beyond its cost.
2. **The SAV quadratisation makes it non-iterative.** Carry `ψ = √(2V)` and `g_i = (1/ψ)∂V/∂x_i`;
   the update matrix is diagonal plus rank one and inverts in O(N) by Sherman–Morrison
   (Bilbao/Webb/Wang/Ducceschi DAFx23; Ducceschi/Bilbao/Webb ENOC 2022). One linear solve a
   sample, bounded work, no allocation — the real-time rules hold.
3. **The null is exact.** With `C = 0`, or every `u^c = 0`, ψ ≡ 0 and g ≡ 0, the rank-one update
   collapses to the identity and the recurrence is *exactly* the linear resonator. The null test
   passes **to the bit by construction**, not to a tolerance.

**The drift term goes in, and it is not the correctness proof.** gap-methods measured ψ's drift
at 0.47 % with the control and 0.55 % without over a 10 s four-strike ring, and the band
energies differing by 0.02 dB rms above 630 Hz — so the 2026 regulation term is an
*optimisation* (it does buy stroke-to-stroke repeatability of the glide: 29 cents on the fourth
strike). Build the cheap variant, regulated against `V(x^n)`, and say in the ADR what
gap-methods proved: **energy conservation is an identity of the SAV update and proves nothing
about the nonlinearity** — with the coupling scaled by 1.7 the conserved quantity still holds to
3×10⁻¹², while the 315 Hz band moves **+17.7 dB**. The two tests that do see it are in §7.

### 1.4 How a strike enters

**The contact is solved against two scalars, at a high internal rate, and its force is applied
to the modes at the output rate.** This is the design's cleanest economy and it is exact to the
extent the plate is a resistance — which verify-theory confirmed from its own eigenvectors
(`Re Y · Z = 1.0` at interior points, 3.9 at the free rim).

```
    the beater:  Hertz, F = k·d^1.5,  k = (4/3)E*√R
                 tip   (end grain, E_w 15.6 GPa, R 8 mm, m_eff 13.3 g):  k = 1.78e9
                 shank (side grain,  1.56 GPa, R 3 mm, m_eff 30.4 g):    k = 2.01e8
    the plate at the strike point:  a resistance Z_eff  in series with the bank's
                 truncation mass  Z/(2π f_max)   (plate-physics finding 7)
    Z_eff = Z/3.9 within a boundary layer of 0.6/k_b from the rim
            (24.9 mm at 250 Hz, 12.4 at 1 kHz, 3.1 at 16 kHz — FREQUENCY DEPENDENT;
             one Z_eff per zone over-darkens the edge, verify-theory)
    inner rate: OS 16–32 for the 135–680 µs the contact lasts
    the force is then a band-limited impulse train into every mode:  f_i = Φ_i(x_s)·F
```

Why the scalar is legitimate: over the contact pulse's own 5 kHz of bandwidth each of these
plates has **283–492 modes**, so the driving-point mobility's fluctuation about 1/Z is **4.5–5.9 %**
(`d5_cost.py`). The cost is 40 scalar flops × OS 32 × 33 samples a stroke — **0.0007 % of a
core** at eight strokes a second. And it means the bank itself is **never oversampled**, at any
sample rate.

What the contact produces, at the corrected impedances (`d4_strike.py`, tip along the grain):

| piece / zone | Z_eff | v = 0.6 m/s | v = 2.0 | v = 6.0 |
|---|---|---|---|---|
| hat bow | 62.0 | 34 N, −6 dB 178 µs | 117 N, 169 µs | 357 N, 163 µs |
| hat rim | 15.9 | 10 N, 603 µs | 32 N, 598 µs | 96 N, 595 µs |
| ride bow | 107.1 | 55 N, 136 µs | 189 N, 127 µs | 580 N, 121 µs |
| ride rim | 27.5 | 17 N, 356 µs | 53 N, 352 µs | 161 N, 348 µs |
| GB crash bow | 56.9 | 31 N, 191 µs | 106 N, 183 µs | 323 N, 178 µs |
| 602 crash bow | 78.5 | 41 N, 150 µs | 141 N, 141 µs | 434 N, 135 µs |
| ride bow, **shank** | 107.1 | 45 N, 378 µs | 163 N, 326 µs | 516 N, 292 µs |

Against the measured −6 dB widths — 90–340 µs on the hat (median 159), 90–290 on the crashes,
181–680 on the ride — every row lands inside. Against the literature's own choice of strike,
Ducceschi & Touzé use a raised cosine of 1 ms at 100 N and 0.8 ms at 300 N for a 1 mm plate:
the model's 2 m/s bow stroke is 117–189 N at 127–183 µs of −6 dB width, i.e. 0.5–0.9 ms at the
−40 dB convention their figure uses. Agreement, once the conventions are reduced to one
(verify-theory's arbitration; the apparent 10× disagreement across the reports was −40 dB
duration against −6 dB width plus one bronze stiffness used for a wooden tip).

**The velocity law comes from the impulse, never from the widths.** `J = m·v` exactly for a
resistance, so band energy below the contact corner goes as v², which gap-speed measured as a
monotone ladder (r 0.91–0.99, five microphones agreeing to ±5–20 %) with spans ×9.4 (hat open
tip) to ×19.7 (ride tip). Inverting the *widths* instead has a conditioning number of 10.5–26.7
and one 44.1 kHz sample of error is a factor 2.8–13.9 in velocity — the route is dead. So:

```
    v(vel) = v_min · (v_max/v_min)^((vel−1)/126),  span ×20–30,  0.3–8 m/s nominal
```

with **one absolute calibration constant left open** and named in the beta checklist (a stick
dropped onto the bow from 50 / 200 / 450 mm gives 0.99 / 1.98 / 2.97 m/s at a fixed gain; the
250 Hz–1 kHz 0–20 ms band energy of those three calibrates the whole table in m/s).

Two honesties about the contact. **The tip/shank grain split is not established**: gap-speed
found both pieces' absolute widths consistent with the *soft radial* stiffness, and the choice
swings the brightening the contact can supply from +1.5 to +9.3 dB. Carry both stiffnesses as
per-contact parameters and fit them, rather than asserting the split. And **the stick's own
bending modes are a live question** (its flexural impedance equals a 0.93 mm plate's at
1 143 Hz, so the collision is a two-body problem, and plate-physics's truncated beam-mode runs
did not converge). The resistance-plus-mass formulation above is the convergent one; the test
is in §7.

### 1.5 How the microphones are taken off it

A plate's surface is nearly inaudible: the near field of a subsonic bending wave has a 1/e
length of 12.6 mm at 1 kHz and 7.1 mm at 4 kHz, so at 5 cm it is −34 to −62 dB down
(plate-physics). **What radiates is the rim, the bell, the hole and the taper's gradient.** So:

```
    p_mic(t) = Σ_i G_i^mic · ẍ_i(t − r_mic/c₀)
    G_i^mic  = Φ_i(a)                      the mode's RIM amplitude (bell value for (0,s))
             · σ_rad(f_i)                  radiation efficiency, rising f²–f⁴ below f_c
             · H_dip(f_i)                  dipole high pass at c₀/4a (338–516 Hz, table §1.1)
             · (1/r_mic)                   one gain and one delay a microphone, shared
             · [1 ± d(f_i)]                a decorrelated share growing with frequency
    + N_close(f_i)                         the NEAR-FIELD term, close microphone only
```

Five things this gets right that model 5's tables could not:

- **The low end is a near-field effect of the close microphone, not a property of the plate.**
  verify-theory resolved the standing disagreement: the dipole short-circuit is a *far-field*
  law, and a microphone 5 cm from the rim sits inside the dipole's near field where the
  cancellation is partly defeated — which is exactly the 6–22 dB excess below 160 Hz that
  hihat-data measured on the close microphone at matched mid level, and why the hat's own
  structure reaches down to 95 Hz there. So the close lane gets `N_close` and the overheads do
  not, and plate-physics's warning that model 5's "+7 to +11 dB at 125–200 Hz" is bleed in the
  fit stands **for the overheads**. The 52–54 Hz stand and the 50 Hz mains are excluded.
- **Above 11–16 kHz the thick plates are supersonic radiators inside the audio band.** f_c is
  15.8 kHz for the hi-hat *bottom* and 14.7 for the ride (table §1.1), so verify-theory's
  correction of plate-physics's blanket "the whole band is below coincidence" must be in the
  damping law: it is a live loss mechanism exactly where the ride's 16 kHz dies in 0.6 s.
- **Two lanes, and the side lane is mandatory.** gap-code found what nobody else saw: for a
  piece with `width > 0`, a **mono** microphone path takes `main = 0.0, side = 1.0`
  (`tympanum_model_paths.rs:223-237`), and the studio kit's Hi-hat mic, Ride mic and Mono Room
  all have spread 0. The struck bank writes the same value into both lane channels, so its side
  is exactly zero — **a mono-lane plate would be silent in the hi-hat microphone, the ride
  microphone and the mono room**, and absent as bleed from every other piece's close mic. The
  plate writes `left = main + side`, `right = main − side`, which is the measured bank's own
  convention and which `ModelEngine` already decodes.
- **The decorrelated share is measured**: OH_L/OH_R coherence 0.17–0.34 above 1 kHz and 0.40–0.57
  at 500 Hz (crash-data, verify-data). So `d(f)` rises with frequency from near 0 to ~0.8,
  which is physically the rim being an extended line source whose parts stop being mutually
  coherent once the bending wavelength is small against the plate.
- **One gain per microphone is fitted above 630 Hz only.** It holds to 0.6–1.5 dB above 2 kHz
  and leaks 2–5 dB below 1 kHz *with a drift* of −0.12 to −0.48 dB per dB of stroke, because
  those bands are bleed and the stand (verify-data). The low end gets its own bleed source.

### 1.6 The damping law: per plate, and not one law

```
    σ_i = σ_te(h)  +  A·f_i^β  +  σ_mount(family)
    σ_te = Δ_E/(2τ),  Δ_E = Eα²T₀/(ρC_p) = 2.90e-3,  τ = ρC_p h²/(π²κ)
```

The thermoelastic floor is **flat in rate and scales as h²** (verify-theory re-derived it
exactly), and at the mass-derived thickness it carries **35 % (hat), 56 % (ride), 66–77 %
(crashes)** of the measured frequency-independent loss — not "nothing else", which plate-physics
obtained at a thickness 24 % below the mass's. The rest is radiation and the felt.

The measured ladders the fit must hit (verify-data's Schroeder T30, floor-subtracted, close
microphone), and they are **two different laws**:

| third octave | 198 | 397 | 794 | 1 587 | 2 520 | 4 000 | 6 350 | 10 079 | 16 000 Hz |
|---|---|---|---|---|---|---|---|---|---|
| open hat | 8.98 | 8.86 | 9.21 | 8.38 | 8.75 | 7.59 | 7.21 | 6.64 | 6.12 s |
| ride tip | 13.66 | 13.10 | 14.37 | 10.48 | 9.35 | 7.45 | 4.92 | 2.65 | **0.60** s |

**At 16 kHz the hi-hat rings ten times longer than the ride** — same maker, same room, same
estimator. The hat looks internally damped (β ≈ 0.09, a 1.5:1 ladder over six octaves) and the
ride radiation- or mounting-damped (β ≈ 0.58, 23:1). A model that fits one loss curve and reuses
it makes the hat's top two octaves die 5–10× too fast, and the hat's loudest third octave is
10 kHz. Cut the ride's published law at **10 kHz** and fit the top two bands separately: it
over-predicts 16 kHz by 1.3–2.2× (verify-data), which is the most audible possible error in a
ride.

**One honest consequence of my own arrest-ceiling work (§4): the band-T30 ladder is not the
per-mode law.** A band's T30 on a cascading plate is contaminated by the cascade still feeding
it, so the β fitted from the ladder is *flatter* than the true modal β. The arrest slope is a
second, independent constraint on the same β, and the two must be fitted jointly. That is a
testable prediction of this design and a discriminator between a linear bank (where band T30 =
per-mode T60) and a real plate (where it is not).

Per-mode scatter: at least **±40 %** about the band law (gap-density's per-line p10–p90 spans a
factor 2.0–2.6 in every band). Excitation scatter per mode: **sd 8.4 dB** about the band's level
law (hihat-data), with per-stroke randomisation of ~1 dB above 630 Hz and **none below 160 Hz**
— that movement is bleed, and a model must not randomise its own low end by decibels.

---

## 2. The hi-hat: one object, one signed gap

**The pedal is a gap in millimetres, and nothing else.** Closed, semi-open, open and the chick
are the same two plates with the same two banks and the same ring of contacts; what the pedal
moves is `g₀`, the gap at the touching point, signed. There is no crossfade, no table, no state
machine, and no second articulation.

```
    g₀(cc)   =  g_open · (1 − cc/127)^p  −  g_pre · (cc/127)^p'       mm, signed
    g_k      =  g₀ + a·θ·(1 − cos φ_k)   +  w_top(φ_k) − w_bot(φ_k)   the k-th contact's gap
```

Three physical controls, each a real quantity a player has:

| control | what it is | range | what it does |
|---|---|---|---|
| the pedal, CC4 | `g₀` | +3 mm … −5 µm | open → closed, continuously |
| the tilt adjuster | `θ` | 0.5–3° | how much of the rim is shut at a given `g₀` |
| the clutch height | an offset in `g₀` | ±2 mm | the preload at a given pedal position |

### 2.1 The ring: why `K = 64` and not two or three

verify-theory derived what plate-physics had guessed: `K_rim = 3.25 D/a²` for any small load
patch, because the per-harmonic compliance of a centre-clamped free-rim plate falls as
`0.90/n³` and the sum **converges** (0.81053 by n = 50). So **1 mm of rim deflection takes
0.8 N, not 4.8–14.4 N**, and at any realistic clamping force the shut region is tens of degrees
to the whole circumference. Two routes agree (`d2_hihat.py`):

| `g₀` | shut half-angle at θ = 1° | θ = 2° | θ = 3° |
|---|---|---|---|
| +1.0 mm | none | none | none |
| +0.3 | none | none | none |
| −0.2 | 23° | 16° | 13° |
| −0.5 | 36° | 25° | 21° |
| −1.0 | 52° | 36° | 29° |
| −3.0 | 100° | 65° | 52° |
| −5.0 | 180° | 90° | 72° |

and the force route (verify-theory's self-consistent `a·θ(1−cos φ) = F/K(φ)`) gives ±63° at 2 N
and ±118° at 10 N at 1° of tilt. **"Two or three rim points" is wrong by an order of magnitude.**

How fine the ring must be is set by the bending wavelength at the rim — a contact coarser than
the waves it is meant to scatter does not scatter them:

| | 500 Hz | 2 kHz | 8 kHz | 16 kHz |
|---|---|---|---|---|
| λ_bend at the rim | 110.5 mm | 55.3 | 27.6 | 19.5 |
| points needed round the whole rim | 10 | 20 | 40 | 57 |

So **`K = 64`**, which is 16× what the plan assumed. And it is affordable, for a reason that is
pure geometry:

> **Every contact sits at `r = a`, where each mode is a pure angular harmonic `cos nφ` or
> `sin nφ` times its own rim amplitude.** So do not gather `K × N`: collapse the bank into its
> `2 n_max` angular coefficients (N MAC — each mode adds into its own bucket) and evaluate those
> at the K azimuths by one small real DFT. Both ways round. At K = 64, N = 823, n_max = 68 that
> is **9.5 % of a core against a dense gather's 82.5 %, a factor 8.7** (`d5_cost.py`).

The contact itself is the shipped wires' law generalised exactly as nonlinear-methods and
Bilbao/Torin/Chatziioannou prescribe: one-sided, semi-implicit, one solve, no iteration —

```
    df_k = (f_eq + K_c(g_k − g_eq)(1 + µ_c(ġ_k))/stiff).max(0) − f_eq
    stiff = 1 + (½K_c dt² + K_c g_k µ_c dt)·G_kk
    G = Φ_top diag(1/m)Φ_topᵀ + Φ_bot diag(1/m)Φ_botᵀ      ← K×K, constant, SPD,
                                                              Cholesky-factorised in Bank::new
```

Four of the wires' five details change and the fifth is the reason to use it:
`g = 1/m + g_head` becomes the **K×K sum of both plates' mobility matrices with no 1/m term**;
one `ext` slice becomes two, with opposite signs; the points move from a diameter to a **ring
near the rim**; and `press`, fixed at build in the wires, becomes a **live gap** recomputing
`f_eq` and `gap_eq` in place (two multiplies a point). What transfers unchanged is the
pressed-rest formulation in which only `df` moves the body — which makes *a hat left alone is
silent* true by construction, and gives the exact null "lifted off, not there, to the sample".

`K_c` is bronze on bronze: `E* = E/2(1−ν²) = 56.5 GPa`, `k = 1.3–4.1×10⁹ N/m^1.5`, so 100 N
compresses only 8–18 µm — **7–15× stiffer than a wooden tip**, and essentially lossless. The
energy a closed hat loses therefore does **not** go into contact hysteresis (do not copy
Sekiguchi & Samejima's constants: they are 3/2 constants wearing a 3.0 exponent, and six to nine
orders out at 10–100 µm). It goes into the other plate and into the air.

### 2.2 The air between them is the pedal's damping law

This is the piece of physics the earlier reports left as "an order-of-magnitude speculation with
a fourth-power lever" (verify-theory's judgement on plate-physics's 107–267 N air lock, which
used the incompressible formula where its own squeeze number was already 1.68). Redone with the
validity bound beside every number (`d2_hihat.py`):

| patch L | gap | squeeze no. | viscous brake at 0.5 m/s | valid? |
|---|---|---|---|---|
| 10 mm | 1.00 mm | 0.001 | 0.000 N | yes |
| 10 mm | 0.10 mm | 0.067 | **0.43 N** | yes |
| 25 mm | 0.30 mm | 0.047 | 0.62 N | yes |
| 25 mm | 0.10 mm | 0.421 | 16.7 N | no (trapped) |
| 50 mm | 0.10 mm | 1.684 | 266.5 N | **no** — this is the published figure, and it is outside its own formula |

So at the patch a tilted rim actually traps, the film is a **cushion of a fraction of a newton
to tens of newtons, not a lock**. But it is the right cushion, and — this is the design's
central hi-hat claim — **it is the pedal's whole damping law**, because `R_film ∝ L⁴/g³`:

```
    R_eff(t) = 3πµL⁴ / (2 · max(g(t), g_rough)³),     g(t) = g₀ + w_top − w_bot
```

**One expression gives all three measured states and everything between them**, and it gives
*both signs* of the measured amplitude dependence with nothing fitted (`d3_film.py`, the
cycle-average of `1/g³`):

| static gap | slope of the loss against the stroke |
|---|---|
| shut, preload holds g at the roughness (`g₀ = −5 µm`) | **−0.08 dB per dB** |
| shut, light preload (`g₀ = 0`) | −0.08 |
| semi-open, 30 µm | **+0.75** |
| semi-open, 100 µm | +0.73 |
| open, 1 mm | +0.00 |

- **Shut, a louder stroke lifts the plates apart**, `⟨1/g³⟩` falls, and the hat rings **longer**.
  Converting at the measured added rate of 86.9 dB/s that is **−1.6 dB/s per dB**, against
  gap-speed's measured **−2.0 to −4.3**. Same sign, same order, the lower end — and the rest is
  supplied by the second lever the same geometry has: a hard stroke also **shrinks the shut
  arc**, because the preload is finite, so the number of engaged patches falls as well. That
  second lever is not in my cycle-average and it is why the figure is at the bottom of the
  measured range; §7 makes it an acceptance test rather than an assumption.
- **Open or semi-open, a louder stroke closes the gap** for part of each cycle and the film
  bites: **+0.73 to +0.75**, against gap-speed's measured **+0.4 to +1.0**.
- **The saturation is built in.** Once the amplitude falls back under the static gap the average
  returns to its small-signal value — which is exactly why the measured excess stops growing by
  ~150 ms.

gap-speed settled by energy conservation that this is *contact damping and not a transfer*
(every band super-linear at once, and the broadband sum 1.58 dB/dB). **The film is the contact
that does it.** One mechanism, both signs, continuous in the pedal over six decades.

Does it carry the measured pedal ladder? The three states' energy rates are 90.9 / 16.5 /
4.0 dB/s at 4 kHz (T30 0.33 / 1.82 / 7.45 s), so the film's share is +86.9 (closed) and +12.5
(semi-open), a ratio of 7.0. A *pure* `g⁻³` would need a gap ratio of only 1.91 between the two
states, which a visible semi-open gap cannot give — and the data already says why: the
**semi-open hat keeps the open hat's fine structure** (0.28–0.46 against a 0.35–0.52 control,
verify-data), so semi-open is the open plates meeting *intermittently*. The duty cycle is not a
parameter; it is what `g(t)` does. The measured ladder then needs a duty of 0.143 at semi-open
and 1.0 at closed, which is what sweeping `g₀` through a few tens of micrometres produces.

### 2.3 Why the closed hat is not the open hat damped

verify-data's hardest constraint: the closed hat matches the open hat's fine structure only
**0.09–0.20** where another open stroke reaches 0.35–0.52, with no consistent shift; the
semi-open matches as well as the control. The design meets it without a second bank and without
shaped noise:

- **A ring of 64 stiff contacts is a constraint, and a constraint changes the eigenproblem.**
  The shut pair's normal modes are neither plate's; with `K_c ~ 10⁹` the rim is effectively tied,
  and the two interleaved ladders (56.5 + 46.3 = 102.8 /kHz) mix. So *the closed hat's structure
  is different because the object is different*, not because a table says so. The semi-open
  state, where the contacts are engaged for a seventh of the time, keeps the free plates'
  structure — which is what was measured.
- **The noise statistics must come out, not be imposed.** hihat-data measured crest 8.9–10.8 dB
  against Gaussian's 11.3, kurtosis *below* a matched decaying-noise reference, event rate
  0.4–2.7×, and verify-data's KS distance 0.004–0.012 against a reference's 0.005–0.015. A
  constrained pair with disordered contact loading (the tilt makes every patch's preload
  different) radiates a sum of many weakly-correlated localised modes — which is Gaussian. §7
  makes that an acceptance test on the rendered output.
- The verifiers permitted shaped noise for the closed state ("defensible"). **This design
  declines it**, because shaped noise cannot answer the pedal continuously, cannot answer the
  clutch, and cannot produce the chick.

### 2.4 The chick, and what the pre-knock is

The chick is **the contact's own impact plus the film's**, not a burst. Two measurements pin it
and both come out of the mechanism:

**The 7 ms rise.** verify-data found that `Hihat_foot 06` needs **308 samples (7.0 ms)** to reach
−20 dB of its peak where every stick stroke needs 2–14. A foot closing at 0.2–1.0 m/s carries
0.165–0.824 N·s — 4–20× a stick tip's momentum — into the *whole rim arc at once and through the
film*. The film's `g⁻³` brake is what stretches the rise from microseconds to milliseconds. A
noise burst standing in for a cushioned rim collision is exactly model 5's measured error
("+3 to +5 dB above 12 kHz").

**The pre-knock is the air layer's own resonance, chirping upward.** hihat-data measured it at
**300–1000 Hz, starting about 2 ms before the plates meet, 20–35 dB over the floor on the FAR
microphones and absent from the close one** — and nobody offered a mechanism. The trapped
layer's stiffness per unit area is `γp_a/g`; against one plate's inertia per unit area `ρh` it
resonates at

```
    f_film(g) = √(γ p_a / (g · ρh)) / 2π
```

which for the 0.931 mm top plate is (`d3_film.py`):

| gap | 5 mm | 3 | 2 | 1 | 0.5 | 0.3 | 0.2 | 0.1 mm |
|---|---|---|---|---|---|---|---|---|
| f_film | 300 Hz | 388 | 474 | 671 | 949 | 1 225 | 1 500 | 2 122 |

Closing at a constant v the gap is `g = v(t_c − t)`, so **f_film rises as (t_c − t)^−½** and
sweeps the band 300 → 1000 Hz over a window that depends only on the closing speed:

| closing speed | time inside 300–1000 Hz | ends before contact |
|---|---|---|
| 0.2 m/s | 22.8 ms | 2.25 ms |
| 0.4 | 11.4 | 1.12 |
| 0.8 | 5.7 | 0.56 |
| 1.2 | 3.8 | 0.38 |

**The band and the window both come out; neither was tuned.** A chick closing at 0.2–0.4 m/s —
inside plate-physics's own estimated range — puts the sweep in the measured band ending about
1–2 ms before contact. And it is on the far microphones only for a reason that is about the
*files*, not the physics: every DRSKit file is cut **at** the contact (first sample exactly 0.0),
so `t < 0` is simply not in the close microphone's file, and the far microphones' 1.45 ms (OH_L)
to 9.25 ms (Amb_L) of flight is the only window in this kit that holds sound emitted before the
contact. **The model therefore radiates the pre-knock into the shared air** — the path where the
kit's pieces already hear each other, `p = ρ₀Q̇/4πd`, the bank's own units — **and not into the
hat's own close lane.** Which is also what a listener hears.

So the chick needs no generator at all: it is `g₀` driven negative fast, the film braking, the
ring closing, and the pair's modes rung by the impact. Its velocity is the pedal's closing
speed, which `Pulsus::controller` already computes (`40 + 70·fall`, clamped 1–127).

---

## 3. The ride: zones are a radius, the choke is a resistance

### 3.1 The zones

**One cymbal, one mode set, reweighted by where the stick lands** — which is what was measured,
against what the flat plate's shapes predict. plate-physics predicted that only the axisymmetric
`(0,s)` family has bell amplitude so a bell strike drives "the (0,s) ladder and little else";
ride-data measured the bell sharing the tip's and shank's strong lines **to ±1 Hz** (251.0, 296,
352, 361.9, 404.3, 441.2, 464.8, 537.8, 566.5 Hz) with weights differing up to 18 dB and the
bell's third-octave T60s matching the tip's, with a control that makes it readable (same zone
soft-to-soft 64–72 %, zone to zone 23–31 %, a *different* cymbal 0 %). The measurement wins, and
the reason it wins is physical: a real bell is a stiffened dome whose modes are not the flat
plate's `(0,s)`, and above the ring frequency the whole spectrum is shared.

So the zone is **the strike radius through the mode shapes**, `f_i = Φ_i(r_s, φ_s)·F`, which is
the drum voice's existing `LANDS × DISCS × n` machinery with `r_s` reinterpreted: nothing new to
build, and the shape table is already blended and interpolated there.

| zone | `r_s` | evidence |
|---|---|---|
| bell | **45–50 mm off axis**, on the dome's flank | gap-sizes' triangulation *forces* it (the bell/shank/rest triangle) and it matches a 90–100 mm bell. The `(n,0)` modes vanish at the centre, so this offset **decides the bell's drive** |
| bow (tip) | 0.45–0.85 a | a drummer's bow stroke; gap-sizes' zone separations bell–tip 188 mm |
| shank | 0.55–0.95 a | the stick's shoulder: `m_eff` 30.4 g against the tip's 13.3, and the side grain |
| edge | 0.80–1.00 a | **`Ride_rest` is an edge stroke** — gap-sizes settled it from the geometry (265 mm from the bell, 102 mm from the shank stroke), where ride-data had it as a guess with contrary evidence |

Two consequences worth stating. The edge stroke's `Z_eff = Z/3.9` is **frequency dependent**:
the softening lives in a boundary layer of `0.6/k_b` (24.9 mm at 250 Hz, 12.4 at 1 kHz, 3.1 at
16 kHz), so a strike within ~10 mm of the rim does see a long weak contact *below 2 kHz* while
its 8–16 kHz content, made in the first tens of microseconds, sees a 2–3 mm layer. **One `Z_eff`
per zone over-darkens the edge** (verify-theory) — carry `Z_eff(f)`, which in the
resistance-plus-mass contact formulation is one extra scalar. And `Ride_rest` couples 9 dB
*less* to 200–800 Hz than a tip stroke despite being nearer the edge, which the geometry cannot
explain; the remaining candidate is the stroke angle or a glancing contact, and it belongs in
the articulation table as a stated per-articulation contact angle.

### 3.2 The ride's own nonlinearity: one upward transfer with a sharp threshold

The ride is not a crash and must not be built as one. ride-data measured, and verify-data
confirmed to within a decibel on every take and three channels: **below about −21 dBFS peak the
cymbal is linear** (level law 1.04 dB/dB per partial, highs decaying faster than lows); above it
the `(>2 kHz less <1 kHz)` tilt at 300–400 ms **flips by 6 dB (close) / 8 dB (OH_R)** between
take 12 and take 13, with 500 Hz, 1.6 kHz and 2.5 kHz rising 8–11 dB and peaking **75–370 ms
after the stroke**. That threshold sits only **4 dB below the top of a 25 dB ladder**, so the
velocity map must put it in the same place or almost every stroke will sound linear.

In this design that is the same `C = 2` stress channels as the crash's, at a coupling the ride's
own `w/h` gives: `d4_strike.py` puts the ride's rim displacement at `w/h_e` of 0.37 / 1.24 /
3.72 at 0.6 / 2.0 / 6.0 m/s, so it crosses `w ≈ h` late in its ladder — which *is* the measured
threshold, from the plate's own geometry. And the swell peaking 150–370 ms after the contact is
the cascade's own time, not an envelope.

One correction to carry: the 2 kHz band is **not** room-only. ride-data excluded it as "the room,
not the cymbal" because the swell there is +8 to +11 dB on the Amb channels; verify-data found
the **close** microphone also swells at 2 kHz (+6.6 dB, peaking at 167 ms). Fit the cascade on
the close microphone alone and let the room be a send; excluding 2 kHz would under-build the
swell by about 6 dB in the band that carries it.

### 3.3 The re-strike, which is the whole reason a ride wants a model

A plate struck again while it rings is **the same state re-excited**: the contact meets a moving
surface, the new energy adds to what is there, and the cascade runs faster because it is already
loaded. Nothing has to be built for this — it is what a physical model *is*, and it is where the
sampled voice cannot follow (73 overlapping copies against one plate). The plan's test stands:
eight strokes at 200 ms never lose level against one stroke, on three seeds.

### 3.4 The choke as physics: one scalar with a known range

**A hand on the rim is a point resistance.** verify-theory supplied the number nobody had: with
`⟨Φ²⟩ = 4F/(Z·dN/df)` and `F = 3.9` at the rim,

```
    dσ_i = R · Φ_i(x_hand)² / 2
    ⟨Φ²⟩ = 4.73 (hat top), 3.19 (18 in crash), 2.29 (20 in ride)  kg⁻¹
```

so the `R` that gives the shipped `CHOKE_T60` of 50 ms is **58 / 87 / 121 N·s/m at the rim** —
squarely inside a hand's mechanical resistance of order 10–100 N·s/m — and 228–470 N·s/m at an
interior point, 4–20× too stiff for a hand. The ladder: `R = 10 → 292 ms`, `20 → 146`,
`50 → 58`, `100 → 29`, `200 → 15`.

So the choke is **one scalar, physically bounded, applied at the rim**, costing one multiply-add
a mode and *exactly nothing* at `R = 0` (the null). It is also the only route to a choke at all:
**DRSKit contains no choke take**, so there is nothing to fit and the physics must carry it.

A note on the existing UI while this is built: gap-code found the hat's **choke group 1 is
inert** (`trigger`'s choke loop runs over `self.voices`, and a model-5 pad returns before any
voice is allocated — and every pad of both modelled kits is model 5), and **two of the four
openness stops are dead** (`tight` and `half` match no articulation in either modelled kit).
Both are cheap repairs this work should not leave behind.

---

## 4. The crash: why a soft one is dark and a hard one is a wash

### 4.1 The mechanism, and why it is the one the measurements support

A crash is dark when soft and a wash when hard because **von Kármán coupling turns on when the
rim's displacement reaches its thickness**, and then the plate's own waves exchange energy
upward until the cascade's climb is overtaken by damping. Two laws follow, and the measurements
pick one and reject the other:

- **The arrest ceiling is the law.** Equating the cascade's time to reach ω (`ω³/K²`, with
  `K ∝ E_stroke`) to the damping time at ω (`1/γ₀ω^β`) gives `ω_max ∝ E^{2/(3+β)}`. Regressing
  crash-data's whole 10-take front table, the Giant Beat's f95 at 20 ms gives **+0.0566 decades
  of frequency per dB of stroke with r = +0.91**, against the law's prediction — and verify-theory
  called that a match to 2 % at the literature's β = 0.6. My own derivation, taking each plate's
  **own measured damping exponent** instead of the literature's (`d4_strike.py`):

  | plate | measured β from its T30 ladder | arrest exponent 2/(3+β) | decades of f per dB |
  |---|---|---|---|
  | crash left (Giant Beat) | +0.165 | 0.632 | **+0.0632** |
  | crash right (602) | +0.483 | 0.574 | +0.0574 |
  | ride | +0.580 | 0.559 | +0.0559 |
  | hat top | +0.088 | 0.648 | +0.0648 |

  Against a measured **+0.0566**, the Giant Beat's own law gives +0.0632 — agreement to 12 %. And
  note what the table says about the whole approach: the exponent lands between 0.056 and 0.065
  for *every* plate of this kit, so **the ceiling is robust to β** and does not need β pinned.
  That is a strong design result: the one nonlinear law the data confirms is also the one that
  does not depend on the loss law's least certain parameter.
- **The front-speed law is not.** The time for f95 to cross 1 / 2 / 4 kHz gives only
  −0.027 / −0.041 / −0.045 dec/dB against the `t ∝ E⁻²` law's −0.200 — **5–6× too shallow** — and
  verify-data showed why the measure itself is unusable: f95 exceeds 4 and 8 kHz in the *first*
  2.5 ms frame of every take of both crashes because the stick's click is broadband, so "the
  time to cross 4 kHz" depends entirely on where the measure is started. **Build the ceiling;
  do not build the t^⅓ front.** Fit to f95 at a *fixed* delay (20 ms) instead, and expect
  non-monotonicity of a whole octave from stroke to stroke (take 08's f95 sits below takes 07
  and 09).

And the ceiling is **not** a substitute for the transport. gap-methods tested exactly that: a
model with one universal spectral shape, the arrest ceiling and no transport fits the Giant
Beat's ten takes at **6.31 dB** against the fitted cascade's 3.79 and damping-only's 7.82,
because **43.9 % of the band cells grow by more than 3 dB after 15 ms** (median +10.8 dB at
6.3 kHz) and a static shape cannot grow. So the design carries both: the stress channels move
the energy, and the ceiling is where the climb stops.

### 4.2 Why the two crashes are two voices

Not a knob — geometry and mass. `d4_strike.py`, the rim's displacement over the contact
(impulse / `Z_rim`) against the taper refit's own edge thickness:

| piece | h_e | Z_rim | w/h_e at 0.6 m/s | at 2.0 | at 6.0 |
|---|---|---|---|---|---|
| **crash left (Giant Beat)** | 0.560 mm | 14.6 N·s/m | **0.97** | **3.22** | **9.65** |
| crash right (602 thin) | 0.750 mm | 20.1 | 0.53 | 1.76 | 5.28 |
| ride | 0.780 | 27.5 | 0.37 | 1.24 | 3.72 |
| hat top | 0.670 | 15.9 | 0.74 | 2.48 | 7.43 |

Two effects compound: the Giant Beat is **thinner at the rim** (0.56 against 0.75 mm, because it
is lighter at a similar diameter) **and has a lower rim impedance** (14.6 against 20.1), so at
the same stick speed its `w/h` is **1.85× the 602's**. Von Kármán is linear until `w ≈ h` and is
validated to "a few times the thickness"; Nguyen & Touzé measure a hard crash at `w/h` 3–10 at
its edge. So the Giant Beat crosses the threshold in the middle of a playable ladder while the
602 only brushes it at the top — which is exactly what was measured: the Giant Beat has a sharp
swell threshold between takes 05 and 06 (peaks −24.7 and −21.2 dBFS, about 4 dB under the middle
of its ladder) and the 602 **has no threshold at any level**, with dB/dB of 0.58–1.23. One
mechanism, one geometry, two voices, and the ordering falls out of the plates' own numbers.

The consequence for the build: the 602 crash is the **cheapest decisive test of the whole
design**, because the measurements say it needs almost nothing but a right linear plate. It goes
first (§9).

### 4.3 What the crash does *not* get

- **No two-subsystem topology.** crash-data read its own 23-parameter fit as "the loud struck
  397–630 Hz reservoir and the high wash behave as two separately-seeded subsystems", and
  flagged it as the claim most worth re-testing. gap-methods re-tested it: constraining the
  500 Hz flux to its neighbours' scaling costs **+0.31 dB (Giant Beat) and +0.26 dB (602)** —
  under the 0.5 dB rule, so the data do not distinguish one cascade from two. **Do not build
  it.** One smooth coupling.
- **No glide on the left crash.** crash-data measures +4 → +128 cents of hardening glide on the
  **right** crash's low partials relaxing over 0.6–1.5 s, and cannot order the left's sign;
  verify-data reproduced the left's negative, unordered traces. So glide is a per-plate scalar,
  set from the right crash's parameters and left at zero on the left. (It falls out of the stress
  channels anyway — a stiffening of the low modes while the stress is loaded, relaxing as it
  drains — which is why it must *not* be a separate Berger term: Berger glides every partial
  uniformly, the one thing a cymbal does not do.)
- **No band-level kurtosis cheat.** nonlinear-methods' sharpest test: the real plate reaches a
  curvature flatness of 8–9 and hyperflatness 250–300 where narrow-band filtered noise is 3 by
  construction. §7 makes band-pass kurtosis a gate, precisely so that nobody can pass the
  spectral test with a noise-pumped bank.

---

## 5. Cost: stated, not gated

The anchors are measured, not assumed: **0.0035 % of a core per mode** (Cantus's own shipped f32
phasor voice, the one per-mode figure in the tree that was timed), 45.5 GMAC/s f32 gemm and
12.5 GMAC/s for a 16×N matvec (gap-methods, on this machine). `d5_cost.py`.

| piece | modes | bank | ring (K=64) | stress C=8 | film | mics | **48 kHz** | 96 | 192 |
|---|---|---|---|---|---|---|---|---|---|
| hi-hat (two plates) | 1 646 | 5.76 | 9.52 | 2.78 | 0.08 | 0.35 | **18.49 %** | 36.98 | 73.96 |
| ride | 1 405 | 4.92 | — | 2.37 | — | 0.30 | **7.58 %** | 15.17 | 30.34 |
| crash left (Giant Beat) | 1 573 | 5.51 | — | 2.66 | — | 0.33 | **8.50 %** | 16.99 | 33.98 |
| crash right (602) | 1 329 | 4.65 | — | 2.24 | — | 0.28 | **7.18 %** | 14.36 | 28.71 |
| **a groove: a hat, a ride and two crashes ringing together** | 5 953 | | | | | | **41.75 % = 0.42 core** | 0.83 | 1.67 |

Reading it:

- **Operations a sample**: ~8 flops a mode for the exact resonator, `4(N + K·n_max) + K²` for the
  ring, `2CN` for the stress channels, 12 flops a patch for the film, `2N` for the two microphone
  lanes. Modes carried: 1 329–1 646 a voice, 5 953 in all. **Oversampling: none, anywhere in the
  bank** — only the contact runs at OS 16–32, against two scalars, for the 135–680 µs it lasts
  (0.0007 % of a core at eight strokes a second).
- **Against model 5**: its measured cymbals are 1.8–2.0 % each (ADR 0124), so a hat + ride +
  crash is 5.4–6.0 %, and the quality tier is about **7×** that.
- **And it does not grow with the groove.** A ten-second ride pattern on eighths needs
  `1.83·T60·rate ≈ 73` overlapping *sampled* voices and exactly **one** modelled plate. Cymbal
  cost is constant over any groove, which inverts the usual expectation and is most of why this
  is affordable at all.
- **96 and 192 kHz keep the same mode count and the same one step a sample.** An exact resonator
  has no frequency error at any rate, so a higher rate buys only the band above 24 kHz, which
  holds 0.003–0.057 % of the delivered energy. Offline render may still use 192 kHz; it buys the
  contact's own resolution, nothing else.
- **What `full_kit_cost` must report**, and the one measurement this phase is missing:
  `full_kit_cost` with `measured_gen = 7` timed **beside gen 5 in the same run** (gap-code: two
  lines of test code, and it has never been run at gen 7). Every figure above scales linearly
  with the answer.

**The economy tier** (designed only after the quality tier exists, and accepted only on a blind
ABX against it — plan §5), in the order I would drop things:

1. the stress channels from `C = 8` to `C = 2` on the ride and the 602 crash — the 602 measures
   0.58–1.23 dB/dB and the ride's swell is one upward transfer, not a full cascade. **−4.3 %**
2. the bank's top from 16 to 12 kHz **on the ride only** — above 10 kHz its modal bandwidth
   (1.08–1.38 Hz) exceeds any resolution a 10 s file gives, and that band holds 0.3 % of its
   0.5–2 s energy. **−1.8 %**
3. the ring from `K = 64` to `K = 16` — 2 kHz wants 20 points and 8 kHz forty, so this keeps the
   pedal's law and coarsens the sizzle's grain. **−7.1 %**
4. the second lane's per-mode weight, replaced by one filtered difference — the decorrelation
   must stay (coherence 0.17–0.34), its resolution need not. **−0.2 %**

**What I would not drop**: the hi-hat's mode count (its 8–16 kHz holds 18 % of its sustained
energy and its loudest third octave is 10 kHz), and the film (it *is* the pedal).

An economy tier at all four steps is **0.28 core** at 48 kHz, which is 5× model 5 rather than 7×.

---

## 6. Identification: from the recordings to the parameters

The pipeline is the drums' own — named partials and laws, then the whole fitted against
`cells.py`, then the field — with four corrections the research forced and one addition that is
the heart of this angle.

### S0. The files, honestly

De-fade every file (`g(t) = min(1, (T−t)/0.225T)`, exactly linear) and **stop at 0.9325 T**. On a
closed-hat take the fade begins 175–438 ms after the contact, so a raw 100–400 ms cell is already
part fade. No cymbal measurement survives without this. The first ~0.1 ms of every contact is
unrecorded (the file starts *at* the contact), so **no contact pulse shape can be fitted from
this kit** — the contact's velocity law must come from Hertz theory, which is what §1.4 does.

### S1. Two parameters, everything else derived (`tools/tympanum-phys/plate.py`)

Diameter and mass in; `S`, `h`, `h_harm`, the taper `(h_c, h_e, q)`, `D`, `Z`, `dN/df`, `f_c`,
`f_ring`, `f_dip`, `K_rim`, `σ_te` out. **Fit `E` from the measured ladder with `h` fixed by the
mass** rather than choosing it (E spans 85–105 GPa in the literature, ±5 % in every frequency and
in Z). Nothing in this stage touches the recordings except the ladder.

### S2. The real ladder: one offline generalised eigenproblem per plate (`shell_eigen.py`)

**This is the addition.** The lean route is a jittered lattice at the Weyl density. This design
solves the actual shell instead, because the taper and the dome are *why* a bell is a bell and a
crash explodes, and because Nguyen & Touzé state the thing that makes it cheap: **thickness
variation modifies only the linear operators** — the nonlinear terms are untouched. So one offline
eigenproblem per plate gives the true ladder, the true mode shapes (hence the zone weights and
the rim amplitudes the microphones need) and the Airy basis the stress channels need:

```
    Rayleigh-Ritz on the exact strain energy of a shallow spherical cap of thickness h(r)
    with a free outer edge and a clamped centre hole, basis  f(r) = Σ_j c_j r^(n+2j),
    one angular harmonic n at a time (the problem separates, because h = h(r) only)
    -> (ω_{n,s}, W_{n,s}(r)) for n ≤ 68, s ≤ 26: about 1 500 modes under 16 kHz
    -> the Airy basis as the eigenproblem of  Δ[(1/E h(r))Δ·]  with clamped-type conditions
```

verify-theory already built and validated exactly this solver for the flat case, in **exact
rational arithmetic**, reproducing plate-physics's 16 free-edge eigenvalues to ≤ 0.005 % and
Leissa SP-160's eight published values to ≤ 0.34 %. Adding `h(r)` and the cap's membrane term is
the work; the validation is free (set `h` constant and `R_s → ∞` and it must return the flat
table to the last digit — a **regression test against an outside source**).

**It runs in `tools/`, never in `Bank::new`.** gap-code's warning is correct: cyclic Jacobi is
O(n³) per sweep up to 60 sweeps — fine at the kick's ~40 modes, *minutes* at 1 500, which the
audio thread's constructor cannot pay. The solver emits a Rust data file exactly as the drums do
(`pulsus_struck_*_data.rs`), and `Bank::new` only reads tables.

What the solve must deliver, and what the measurements then check:

| it must produce | the measurement that checks it |
|---|---|
| the lowest well-radiating line | ride 251 Hz, right crash 93.2, left crash 174.1, hat ~95 (and the ones below are the stand at 52–54 Hz and the mains at 50, which must *not* be synthesised) |
| the line density | 56.5 + 46.3 /kHz (hat pair), 87.8 (ride): gap-density measured the ride at **63–129 lines/kHz up to 6 kHz**, which confirms the Weyl density *on the instrument* |
| `f_ring`, below which only inextensional modes survive | 361–516 Hz here (Sekiguchi's published `R_s = 0.8 m` gives 678 Hz for a 14 in — carry `R_s` as a parameter and fit it to the measured low lines) |
| the `(0,s)` and `(1,s)` families | plate-physics: a clamped centre lowers `(0,1)` by 57 % and `(1,1)` by 87 % while leaving `n ≥ 3` unchanged to < 0.03 %. **Treat only those two families as unreliable** and let the felt, hole and stand govern them |

### S3. Named partials, then generated — and the proportions are small

gap-density's gate is the one to use: a line is nameable only if it persists across two disjoint
windows of one decay **and** reappears in at least two *other* takes at the same frequency, with
the sliding control under 0.15. By that gate:

| piece | nameable lines | share of the budget |
|---|---|---|
| open hat | ~60 (only **four** under 1.5 kHz: 94.8, 561.9, 749.9, 1194.9 Hz) | 4 % |
| ride | ~157 (tip) / ~128 (rest); 20 under 1.5 kHz including **251.3 Hz**, which is ride-data's published 251.0 found again by an unrelated method | 10 % |
| left crash | ~40, half of them under 200 Hz | 3 % |
| right crash | ~17 | 1 % |

So: **pin those, generate the rest from the eigenproblem, and never judge a hat on a partial
list** — build its generator and judge it on per-band energy and decay. Two laws the generated
set must obey, both measured: frequencies come from a **jittered lattice and not a Poisson draw**
(sd/mean of the measured gaps is well under 1, and **zero** of 40 band cells has a gap under
0.5 Hz — that is level repulsion in a chaotic plate; a Poisson draw at 97/kHz would put 36–40 %
of modes within 1 Hz of a neighbour), and **every `m ≥ 1` mode is a split pair 0.2–0.9 Hz apart**
(0.02–0.09 %, 0.3–1.5 cents at 1 kHz — the hammering's asymmetry lifting a degenerate pair, and
already inside the Weyl count, so splitting adds no modes). The ride's split is 1–5 cents
(0.3–1.3 Hz) with a beat depth of 3.7–8.5 dB, and ride-data is explicit: **without them the hum
is dead**.

### S4. The loss law, per plate, fitted jointly with the arrest slope

Floor-subtracted Schroeder T30 per third octave with the fall available quoted beside every
number, then `σ(f) = σ_te(h) + A f^β + σ_mount` fitted to it — **per piece, two laws not one**
(§1.6). Three cautions: cut the ride's law at **10 kHz** (it over-predicts 16 kHz by 1.3–2.2×);
never fit a ride decay from the soft takes (their files end 25–45 dB above the floor); and fit
`β` jointly against the arrest slope, because the band ladder is contaminated by the cascade
still feeding the band and reads flatter than the per-mode law.

### S5. The velocity ladder from the impulse

`E ∝ v²` below the contact corner, measured monotone at r 0.91–0.99 with five microphones
agreeing to ±5–20 % (gap-speed): spans ×10.5 (closed tip), ×10.7 (closed shank), ×10.1
(semi-open), ×16.6 (open), ×9.4 (open tip), ×7.9 (each crash), ×19.7 (ride tip), ×18.9 (ride
shank), ×12.8 (ride bell). One absolute constant open, named in the beta checklist. **Never from
the contact widths** (conditioning 10.5–26.7; one sample of error is ×2.8–13.9 in velocity; and
the measured widths are not even monotone — mean Spearman +0.12 where the model demands −1).
The foot is **not** a stick: a harder chick is *darker* (+18.1 dB at 39 Hz against +3.8 at 4 kHz),
so its law is the pedal's closing speed through the film, not `E ∝ v²`.

### S6. The gain fit, above 630 Hz only

One gain and tilt per microphone holds to 0.6–1.5 dB above 2 kHz and leaks 2–5 dB below 1 kHz
*with a drift* of −0.12 to −0.48 dB per dB of stroke (verify-data). So the gain is fitted on the
bands above 630 Hz and the low end gets its own bleed source. This specifically rules out
`cells.py`'s 35–200 Hz gain anchor, which is the least stable part of the spectrum — a judge that
sets the gain on the hard stroke's low bands mis-scores every soft stroke by several decibels.

### S7. The judge, and the error to expect

`pair.py --plate` (stretches to 8 s, bands to 16 kHz). The bar, corrected by verify-data: above
630 Hz neighbouring takes of nearly equal level differ by only **0.95–1.48 dB rms per third
octave** (hat 1.41 / 0.95 / 1.01, ride 1.11, crashes 1.48 / 1.38), so

| piece | target, per third octave above 630 Hz | the low bands |
|---|---|---|
| hi-hat (each state) | **≤ 1.5 dB** | reported separately, scored against the bleed source, not the plate |
| ride (bow, bell, edge) | **≤ 1.5 dB** | same |
| crashes | **≤ 2.4 dB** | same |
| and per band group (`<160 / 160–630 / 630–2.5k / 2.5–8k / 8–16k`) the stroke-to-stroke residual the model must *reproduce*, not beat | hat 6.77/2.44/1.39/0.92/0.59; ride 2.63/1.90/1.05/0.77/1.51; crashes 4.55–4.77/1.49–2.05/1.62–1.70/2.13–2.43/2.14–2.93 dB | |

crash-data's 3.17–3.79 dB flux fit is therefore **about twice** the recordings' own scatter where
the cymbal lives and cannot be defended as "within the variation". And one honest note: that
1.0–1.5 dB is a *physical* scatter, not an audibility threshold. Nobody has measured the latter,
and the right instrument is verify-data's own proposal — resynthesise one cymbal's cells with a
known per-band error (0.5, 1, 2, 4 dB) and ABX it; the error at which detection falls to 75 % is
the real bar. That experiment is cheap and belongs in delivery D1.

---

## 7. Tests first

Written before the DSP, as the house rules ask. Thresholds are absolute where the physics makes
them absolute and ratios where a runner's speed could move them (`RELEASING` L3).

### 7.1 Nulls — every one of them *to the bit*

| test | what it holds |
|---|---|
| `plate_null_stress` | `C = 0` (or every `u^c = 0`) renders bit-identically to the linear bank. Exact by construction: ψ ≡ 0, g ≡ 0, the rank-one update collapses to the identity |
| `plate_null_choke` | `R = 0` touches no sample, to the bit |
| `plate_null_film` | `µ_film = 0` touches no sample; and the film's force is exactly 0 for `g > g_far` |
| `hat_null_open` | the gap fully open renders **exactly** the sum of two free plates rendered alone |
| `hat_null_silent` | a hat left alone, pedal swept over its whole range, is silent to the bit (the pressed-rest formulation makes this structural: only `df` moves the body) |
| `plate_null_defaults` | every control at its identified value touches no sample against the plate's own reference render |

### 7.2 The two tests that actually see a wrong nonlinearity

gap-methods proved that **passivity, determinism, golden hashes, the nulls, block-size
independence and offline-equals-real-time are all blind** to a coupling tensor scaled by 1.7 —
the conserved quantity still holds to 4×10⁻¹² (indeed with the nonlinearity switched off
entirely), while the 315 Hz band moves **+17.7 dB** and the glide doubles. So:

| test | threshold |
|---|---|
| `plate_vk_gradient` | `‖∂V/∂x − ∇V(x)‖ / ‖∇V‖ < 1e-6` by finite differences at 64 random states, per plate. Catches any mis-scaled, mis-indexed or mis-symmetrised coupling, deterministically, in microseconds, with no audio |
| `plate_vk_drift` | ψ's relative drift `< 2 %` over a 10 s four-strike ring (correct coupling: 0.47 %; ×1.7: 67.4 %) — a 50–130× separation |

**The ADR must say this in one sentence**: *energy conservation is an identity of the SAV update
and proves nothing about the nonlinearity; the coupling is gated by a finite-difference gradient
test and by a bound on ψ's drift.*

### 7.3 Block size, rates, determinism

| test | threshold |
|---|---|
| `plate_blocks` | chunks of 1 / 7 / 64 / 480 / 4096 / random render identical bits (tolerance **0**) |
| `plate_offline_eq_rt`, `plate_parallel_eq_serial` | identical bits |
| `plate_rates` | 44.1 / 48 / 96 / 192 kHz each stable and each with the **same** mode set; the exact resonator's frequency error is 0 by construction, asserted as `|f_rendered − f_i| < 0.1 cent` at 16 kHz (Verlet at OS 2 would be +88.5 cents — the assertion is what keeps anyone from "optimising" back to it) |
| `plate_rt_memory` | `rt_memory` counts zero allocations, locks and I/O in a four-voice cymbal render; the contact is one division, the ring one Cholesky solve of fixed size, the film one reciprocal — **no iteration to convergence anywhere** |
| `plate_determinism` | the same song renders the same bits on Windows, Linux and macOS (`cantus_dsp::math` only; every draw from a count and a salt) |

### 7.4 The energy law, written the way the real cymbal obeys it

| test | threshold |
|---|---|
| `plate_passive` | once the beater has left, the total **net** energy over every 50 ms stretch only falls, for every piece, velocity, tuning and sample rate |
| **not** frame-to-frame monotonicity | verify-data: the *real* cymbal's radiated total wanders **up** by 0.25–0.57 dB between consecutive frames well after the contact, from beating between near-degenerate modes. A test written on frame monotonicity would fail on the recording itself |

### 7.5 The pedal, which is this design's central claim

| test | threshold |
|---|---|
| `hat_pedal_continuity` | CC4 swept 0 → 127 in single steps moves T30 at 8 kHz **monotonically** between the closed and the open value with no step: `|ΔT30| < 8 %` per CC unit, and the whole range covered |
| `hat_pedal_ladder` | at the three measured anchors the rendered T30 at 4 kHz is **0.33 / 1.82 / 7.45 s ± 15 %**, and at 99 Hz **0.33 / 3.18 / 8.82 s** |
| `hat_pedal_factor_shape` | the open-to-semi-open damping factor is **frequency-shaped**, 2.5 at 198 Hz rising to 4.2 at 4 kHz and back to 3.1 at 16 kHz (±0.5) — a single scalar multiplier leaves the half-open hat ~1.5 dB too dark in the low mids |
| `hat_closed_own_structure` | the rendered closed state matched against the rendered open state by verify-data's own matched-comb statistic scores **0.09–0.20**, not 0.35–0.52. *The closed hat must not be the open hat damped* |
| `hat_closed_is_noise` | the rendered closed body above 2 kHz, envelope-normalised: KS distance against a normal **≤ 0.015**, kurtosis 2.94–3.12, crest 9.3–10.6 dB, envelope peak-to-median 14–25 dB — i.e. indistinguishable from a matched decaying-noise reference, **produced** rather than imposed |
| `hat_chick_is_not_noise` | the rendered chick's envelope peak-to-median is **31.9 dB at 4 kHz and 36.0 at 8 kHz** (±4) with kurtosis 3.40–3.67, i.e. discrete transients a noise burst does not have; and its close-microphone rise to −20 dB takes **~7 ms (308 samples)**, not 2–14 samples |
| `hat_preknock_band` | the pre-knock radiated into the shared air occupies 300–1000 Hz and begins 1–3 ms before the contact, at 20–35 dB over the floor on a far microphone and **0** in the hat's own close lane |
| `hat_contact_damping_sign` | over a 21 dB ladder: broadband 100–200 ms level law **1.5–1.6 dB/dB**, 0–10 ms **1.0–1.2**, every band ≥ 1.0 at 100–200 ms (a cascade would push one below), and `d(dL/dx)/dt = +2.1 to +2.9` per second. Four numbers that separate the right mechanism from the wrong one with no listener |

### 7.6 The crash and the ride

| test | threshold |
|---|---|
| `crash_arrest_slope` | f95 at a **fixed 20 ms** against stroke energy gives **+0.045 to +0.070** decades per dB on the Giant Beat (measured +0.0566, r 0.91) and **< +0.02** on the 602 |
| `crash_no_front_law` | *no* assertion on the time to cross 4 kHz — the measure is an artefact of excluding the click, and the test exists only as a comment saying so |
| `crash_growth` | the swell grows: ≥ 30 % of band cells rise more than 3 dB after 15 ms (measured 43.9 %, median +10.8 dB at 6.3 kHz) |
| `crash_kurtosis_gate` | band-pass kurtosis per octave of the rendered wash: 2.65–2.98 above 4 kHz (measured), **and** the curvature flatness of the plate's own field in the 8–9 range at ~1 cm scales. The second half is what stops a noise-pumped bank passing the spectral test |
| `crash_two_voices` | at the same velocity the Giant Beat's 20 ms f95 exceeds the 602's by the measured ordering, and the 602's dB/dB stays 0.58–1.23 |
| `ride_threshold_place` | the tilt flip of 6 dB (close) / 8 dB (OH_R) at 300–400 ms falls between the velocities whose peaks are −20.8 and −18.7 dBFS — i.e. **4 dB below the top of the ladder** |
| `ride_lows_ring` | T30 at 63–250 Hz ≥ 6 s (recorded 6.8–9.5 s; model 5 gave 0.3–3.0) |
| `ride_bell_is_modal` | the bell's 0.15–2.15 s residual against an exponential model ≤ 0.05 (measured 0.011 against the edge stroke's 0.58) — the bell must **not** be statistical |
| `ride_zones_share_lines` | the rendered bell, bow and edge share their strong lines to **±1 Hz** with weights differing up to 18 dB, and the bell's third-octave T60s match the bow's; a cross-piece control scores 0 |
| `ride_restrike` | eight strokes at 200 ms never lose level against one stroke, on three seeds |
| `choke_ladder` | `R = 10 / 20 / 50 / 100 / 200 N·s/m` gives T60 **292 / 146 / 58 / 29 / 15 ms ± 20 %** on the hat top |

### 7.7 Outside sources — the physics against published numbers, not our own fit

| what | source | threshold |
|---|---|---|
| free-edge circular plate eigenvalues | **Leissa, NASA SP-160**, eight published values | ≤ 0.5 % |
| the same, as a ratio set | 1 : 1.723 : 2.327 : 3.898 : 4.091 : 6.283 : 6.698 : 7.318 : 8.896 : 10.057 | exact to 4 digits |
| the flat limit of the shell solver | set `h` constant, `R_s → ∞` | returns the flat table to the last digit |
| mode indices of a free circular plate | **Ducceschi & Touzé 2015**: p = 846 / 881 / 715 for (0,18) / (24,8) / (50,0) | ≤ 4 % |
| alloys | **Paiste's own series pages**: Formula 602 = CuSn20, Giant Beat = CuSn8 | exact |
| masses | **cymbal.wiki**, thirteen pages, n and spread quoted | the model's mass is the published median |
| measured cymbal thicknesses | **Nguyen & Touzé 2019** (calliper, two Paris shops): crash edge 0.5–0.9 mm, centre 0.9–1.4, ride centre to 1.5 | the taper refit's `h_e` lands inside: 0.56–0.81 mm |
| the published strike | **Ducceschi & Touzé**: raised cosine 1 ms at 100 N, 0.8 ms at 300 N; **Kaselouris et al.**: 1 ms at 90 N | the model's 2 m/s bow stroke is inside, under one convention |
| Hertz on a rigid target | closed form `x_max = (5mv²/4k)^0.4`, `t_c = 2.9432 x_max/v`, FWHM/t_c = 0.549 | ≤ 1 % against direct integration |
| the squeeze film | the incompressible formula's own validity bound `σ = 12µωL²/(p_a g²) < 1` | asserted at every operating point the film is used at |
| the shell's curvature | **Sekiguchi & Samejima 2023** table 1: `R_s = 0.8 m` for a 14 in | the fitted `R_s` inside 0.8–1.5 m |
| the bell's geometry | **Kaselouris et al. 2022** CAD: bell 19.7 % of the diameter, 10 mm centre hole, 1.0 mm edge | used as the prior, stated as Zildjian's |

### 7.8 The gates that already exist, and the two assertions that must flip

- **The e2e spectral gate is `0.03`, not `0.1`.** gap-code read it: 4–12 kHz spectral flatness
  **> 0.03** for the crash (`tympanum_e2e.rs:542`, Hann, 4 Hz bins, mono sum, 0.15–0.40 s) and
  **> 0.15** for the closed hat (`:548`, 2.01–2.13 s). The 0.1 is the crash tail's **L/R
  correlation** (`:563`). DRSKit's own flatness is 0.12–0.24 and model 4's rejected cymbal was
  0.002. A design budgeted against 0.1 was budgeted against the wrong number by 5×.
- **Two e2e assertions must flip** (`tympanum_e2e.rs:742-751`): "the closed hat under model 3
  plays model 2's" and "the crash at model 3 equals model 1". They are the pin that says the
  cymbals are still measured; they come out in the delivery that replaces each table.
- **`inst_contract` already holds a plate the day it exists** (its six random specs draw `model`
  from 1–3): split invariance at blocks of 1 / 7 / 4096 / random, and rest within 60 s with a
  heavy chord that strikes every cymbal at once. Those laws cannot be deferred.
- **The level law**: `level_law_dump`'s 17 velocities, strictly growing, each within **1.5 dB** of
  the reference kit's law, for tables 1, 2 and 3 as well as 4–8.
- **`table % 16` is ruled out** for the jazz kit: 22 % 16 = 6 = tom 1, which breaks two existing
  assertions and would silently change the jazz kit's sound.
- **Zero golden hashes change.** No golden holds Tympanum's modelled kits, and Pulsus's own
  goldens are model 1/2/v14 kits whose pads have `measured == 0`. `DSP_VERSION` still moves for
  the row (it is 20), but the commit re-makes no hashes.
- **Schema**: 90 today, and a plate that replaces tables 1/2/3 under the existing model 3 stores
  nothing and needs **no bump**. A bump is forced the moment a user key is stored — a cymbal's
  diameter, thickness, bell, the hat's gap or tilt, openness becoming automatable — and then it
  carries a migration even if it writes nothing plus a new `fixtures/vN.cantus`, with every old
  fixture still loading. Since §5 of the plan promises those parameters to the player, **plan for
  the bump in the delivery that exposes them, not before.**
- **Locales**: `tympanum.{en,es}.txt` are line-for-line parallel, 270 lines each.
  `tympanum.model_7` and `model_7_tip` (`:269-270`) say "the other pieces play model 6" in **both**
  files and must be rewritten. The pedal card's keys are `:168-176`, and `:171` (`open.tight`) and
  `:173` (`open.half`) go when the two dead stops are fixed. Every new control — diameter,
  thickness, bell, taper, tilt, clutch, gap, choke resistance — needs both locales, and the i18n
  test requires every English key in Spanish.

---

## 8. Files

### 8.1 New, in `crates/cantus-dsp/src/`

| file | purpose | rough size |
|---|---|---|
| `pulsus_struck_plate.rs` | `struck::plate` — a **sibling of `kit`** inside `struck`, so it reaches every private the drum's module holds (`interp_loss`, `dot`, `LET_GO`, `DISCS`) **without one edit to `pulsus_struck.rs`**. Holds `Plate` (the bank, the exact resonator, the drive, the two lanes), `PlateSpec`, `Zone`, and the nine methods the bank calls | ~900 lines |
| `pulsus_struck_plate_vk.rs` | the `C` rank-one stress channels, `ψ`, the Sherman–Morrison update, the cheap drift term, `V` and its exact gradient | ~350 |
| `pulsus_struck_plate_ring.rs` | the hi-hat: the ring of `K` one-sided contacts, the **azimuthal collapse** (bank → angular harmonics → K azimuths and back), the constant `K×K` Cholesky, the live gap, the tilt | ~450 |
| `pulsus_struck_plate_film.rs` | the squeeze film: `R ∝ L⁴/g³` with its validity clamp, the layer's stiffness and its resonance, the radiated volume velocity into the shared air | ~250 |
| `pulsus_struck_hat_data.rs` … ×5 | the generated tables: per plate the mode list (ω, σ, the rim and bell amplitudes, the angular index), the zone shape table, the Airy basis's `u^c` and `λ_c`, the named lines pinned, `SPEED` at the law's 17 velocities | ~300 KB each, 1.5 MB in all |
| `pulsus_struck_plate_tests.rs` | §7.1–7.4 and §7.7 | ~1 200 lines |
| `pulsus_struck_hat_tests.rs` | §7.5 | ~600 |
| `pulsus_struck_cymbal_tests.rs` | §7.6 | ~700 |

Memory, computed from the table shapes: a mode is 6 f32 of state plus ~10 f32 of coefficient; a
1 600-mode plate is ~100 KB of state and the zone shape table dominates. gap-code sized that at
0.64 MB for 700 modes × 1 zone and 5.49 MB for 2 000 × 3 — so **keep `DISCS` at 8 and the shapes
in f32** (0.92 MB for 3 zones at 2 000 modes), and note that a bronze contact's Hertz disc grows
only 0.8–1.1 mm against the kick's 3 mm `r_c0`, so 24 tabulated radii is far more than a cymbal
needs. Five plates: **under 6 MB**, against the 1.42 MB the five drums allocate today.

### 8.2 New, in `tools/tympanum-phys/`

| file | purpose |
|---|---|
| `plate.py` | diameter + mass → every derived parameter (this design's `d1_params.py`, cleaned) |
| `shell_eigen.py` | the offline Rayleigh–Ritz shell solve (§S2), with the flat-limit regression against Leissa |
| `fit_plate.py` | the loss law per plate, fitted jointly against the T30 ladder **and** the arrest slope |
| `emit_plate.py` | the Rust data files, as `emit_kick.py` does for the drums |
| `film.py`, `ring.py` | the film's law and the ring's geometry, as checkable scripts (this design's `d2`/`d3`) |
| `pair.py` | **unchanged** — `--plate` already exists and is the judge |

Plus `docs/adr/0169-tympanum-the-struck-plate.md` (the decision, its consequences, and what the
tests hold), the two locale files, and `docs/beta-checklist.md` entries for the five
hardware-only measurements (§10).

### 8.3 Existing files touched, and what I need of whose

**`crates/cantus-dsp/src/pulsus_struck.rs` — NOT TOUCHED AT ALL.** This is the round's hottest
file and it keeps its single owner. Because `struck` is a private module of `pulsus` with
children `bessel`/`field`/`kit`/`uneven`/`wires`, a new `struck::plate` is a *sibling* of `kit`
and a *descendant* of `struck`, so Rust's ancestor rule gives it everything inside `struck`
including the module-privates — with no change to the drum's file. gap-code established this and
it closes the ownership risk.

**Two things I need, both in files the drum's owner does not own:**

1. **`pulsus_struck_kit.rs`** (the kit's file) — four edits:
   - `enum Voice { Drum(Drum), Plate(plate::Plate) }` with nine delegating arms (`new`, `voice`,
     `strike_at`, `active`, `wake`, `render_among`, `render_mix`, `reset`, `clone`). **An enum and
     not a trait**, because the hot loop borrows two pieces at a time (`kit.rs:319-345`) and
     `Bank` is `Clone + Debug` under `forbid(unsafe_code)`.
   - `Strike` grows **two** fields, not four: `openness: f32` and `foot: bool`. The pad already
     carries a ride's zone *in* `openness` (`tympanum_cache.rs:88-92`) and `HitCtx` already
     resolves the pedal override (`pulsus.rs:764-768`).
   - a **side lane**: `lane_s: Vec<f32>` + `side: bool` on `Piece`, emitted as
     `left = main + side`, `right = main − side`. **Not optional** — §1.5: a mono microphone path
     takes `main = 0, side = 1`, so a mono-lane plate is silent in the hi-hat mic, the ride mic
     and the mono room. A drum's path stays byte-for-byte today's (`side = false`).
   - `APART`/`HEARS` widen from `[5]` and every `.min(4)` goes, or a plate silently inherits
     Floor 2's distances **and** `hears[4] = 0.0`.
2. **`crates/cantus-dsp/src/pulsus.rs`** — five call sites: the two new `Strike` fields filled
   from the already-resolved context, and the foot hit no longer blocked before `strike_struck`
   (`:771`). Plus three live repairs this work should not leave behind: the inert choke group 1
   (`:735-741` iterates `self.voices`, which a model-5 pad never allocates), and the two dead
   openness stops in the UI card.

**If the answer to (1) is no**, the fallback is additive and costs nothing structural: put a
second bank — `plate::Bank` — beside `Drum`'s in `pulsus.rs`, routed by table before the struck
bank is asked, with its own air exchange. The cost is duplicating the 64-sample exchange and
losing the plates' ability to hear the drums through the *same* clock, which would have to be
re-established by giving both banks one shared `air` buffer. I would rather have (1); but the
round is not blocked without it.

**What I do not need**: struck-reuse's refactor 9 (lifting `Head`'s integrator into a shared
`Modal` type). **Do not take it this round.** A plate's integrator is a different scheme — exact
resonator against f64 Verlet — so the shared type would be a shared *name* over two different
kernels. Write `plate::Modal` fresh and revisit when both are known.

**What the field module needs, if it is reused** (`pulsus_struck_field.rs`, another owner's):
two named generalisations — one white draw serves both microphones today (`:180-183`), so a
plate's two sides need a second uncorrelated draw as the measured path has (one `u32` and one
`Third` a band); and the glow's feed `Σ(eh·stretch/t0)²` has no plate analogue and becomes a
bending-energy excess. **If the answer is no, the plate does not need the field at all** — its
`C` stress channels do the job the field's glow does on a drum, and the plate carries no band
field. That is the cleaner answer and it is the one I would take: ask for nothing.

---

## 9. Deliveries, in order

Each adds **exactly one mechanism** and is falsifiable on a piece the measurements say needs
nothing more. Each ends in `F:\projects\cantus-work\listen\tympanum-r43\dN\` with `escuchar.html`
(Spanish, named), the ABX zip (16 trials), the element page and the numbers before and after.
**Done = the element gate green and the owner under 12 right of 16.**

| # | delivery | what the owner hears | its tests | gate | days |
|---|---|---|---|---|---|
| **D1** | **The plate, linear, and the 602 crash** — the offline shell eigenproblem, the exact resonator, the contact against two scalars, the loss law, the two microphone lanes, the near-field term, the `Voice` enum and the side lane. Judged on the **602 thin crash**, the one piece the measurements call barely nonlinear (0.58–1.23 dB/dB, broadband within 7 ms at every level) | a crash with a real plate's body and decay instead of a fitted envelope, and — the point — no 125–200 Hz boom, because the plate has nothing there and the close lane's low end is a near-field term | §7.1 nulls, §7.3 blocks and rates, §7.7 outside sources (Leissa, the flat limit, the published strike, the masses, the alloys, the thicknesses), the e2e flatness **> 0.03**, the level law, `inst_contract` | its ABX under 12/16 against the recorded 602; **and** the per-band-error ABX of §S7 run once, to calibrate the bar for everything after | **9** |
| **D2** | **The ride** — zones by strike radius, the bell at its measured 45–50 mm offset, the frequency-dependent `Z_eff(f)` at the edge, `C = 2` stress channels at the ride's own `w/h` threshold, the choke as a rim resistance, the re-strike | a bow with a ping and not a harshness, a bell that is a note, lows that ring 7–10 s instead of dying in 0.3–3, a wash that builds under a jazz pattern, and a choke | §7.6's seven ride tests, `choke_ladder`, `ride_restrike`, plus D1's whole set | bow, bell and the pattern under 12/16 against DRSKit, Big Rusty, Virtuosity | **5** |
| **D3** | **The hi-hat** — two plates, the ring of `K = 64` with the azimuthal collapse, the film as the pedal's law, the live gap, the tilt and the clutch, the chick, the pre-knock into the shared air | closed, half-open sizzle, open and chick from **one** object; a 16th pattern opening and closing with no step; and a hat that answers tightening the clutch | §7.5 entire (nine tests), especially `hat_closed_own_structure`, `hat_closed_is_noise`, `hat_chick_is_not_noise`, `hat_pedal_continuity` and `hat_contact_damping_sign` | the five hat articulations under 12/16 against the four kits and Unruly's six openings | **8** |
| **D4** | **The Giant Beat crash** — `C = 8`, the arrest ceiling from the plate's own loss law, the SAV drift term, and the glide as a by-product | soft, medium and hard crashes that differ **in kind**: dark, then swelling, then a wash; and a crash struck twice that cascades faster the second time | §7.2's two gradient/drift tests, §7.6's five crash tests, `crash_kurtosis_gate` | pp/mf/ff and the double stroke under 12/16 against the three kits | **6** |
| **D5** | **The set, the cost and the economy tier** — the four economy steps, `full_kit_cost` at gen 7 beside gen 5, the physical parameters in the Kit view, the schema bump with its migration and fixture, both locales, the two e2e assertions flipped, the dead UI stops and the inert choke group repaired | the nine GMD grooves with everything generated; and the economy tier beside the quality tier | the whole suite, the cost ratio, the schema and fixture tests, the undo fuzz over the model switch, WSL clippy and fmt | each economy step under 12/16 **against the quality tier**; MUSHRA with a recorded kit as the hidden reference | **5** |

**33 days**, and I say that plainly rather than shading it: the offline eigenproblem is real work
and so is the hi-hat. The plan's §5 is explicit that excellence comes before speed, and the
owner's own words are *"primero calidad indiscutible"*. If the round must be shorter, **D1 and D2
alone are a defensible round**: they replace the ride and one crash with real plates, they prove
or kill the shared voice, and they leave the hat and the Giant Beat on their measured tables with
the two e2e assertions still pinned.

**Why this order and not the plan's E6→E7→E8.** The plan puts the hat first because it is the
busiest piece of a groove. But the hat is the *hardest* piece and the only one needing two plates
and a ring; and nonlinear-methods' sharpest observation is that **the ride's three measured
deficits are all LINEAR failures of model 5's bank** and may be most of the win. So the first
delivery should be the one that tests the shared linear plate against the piece the data says
needs nothing else — the 602 crash — because if the linear plate cannot pass *that* ABX, no amount
of nonlinearity afterwards will save the design, and we will know in nine days instead of
twenty-two.

---

## 10. Risks, each with the experiment that retires it

| # | risk | the experiment |
|---|---|---|
| 1 | **The shell eigenproblem does not converge, or is too slow even offline.** 1 500 modes of a tapered cap with a clamped hole, in a polynomial basis, is a dense solve per angular harmonic | Build it flat first and check the **flat limit against Leissa to ≤ 0.5 %** and against verify-theory's exact-rational table to ≤ 0.005 %; then add `h(r)` at one harmonic and watch the eigenvalue converge against basis size. Half a day, no audio. If it will not converge, fall back to the jittered lattice at the Weyl density with the measured splittings — the cost is the bell and the zone weights, and the design says so rather than pretending otherwise |
| 2 | **The size is wrong by two inches**, which is ±30 % in Z — hence contact time and attack brightness, which the ear may not forgive | gap-sizes' own cheapest decisive step, and it is an owner decision because it names the project to an outside party: **ask DrumGizmo's authors**, who recorded this kit. Second, and hardware-free: the hat's two plates are scaled copies whose frequency ratio equals `m_bot/m_top` — **1.220 at 14 in against 1.166 at 15 in** — so separating the two interleaved ladders in the open-hat recording settles 14 vs 15 inch **from the audio alone**. It is the one acoustic size test that is not degenerate |
| 3 | **The rim stiffness of a real curved tapered plate on a felt is not 3.25 D/a².** A felt annulus is softer (lowering `c`), the dome couples a rim load into membrane stretching (raising it by an unknown factor). If `c` is really 20–60 the shut arc is small again and the whole ring design changes | verify-theory's own: ten minutes with a real hi-hat and no instruments — rest the top plate on its stand, hang **100 / 200 / 500 g** from the rim, read the deflection against a fixed reference; repeat near the bell to separate the dome. `docs/beta-checklist.md`. The design is robust in one direction: at `c = 3.25` the arc is large and `K = 64` is right; if `c` turns out large, `K` falls and the model gets *cheaper*, not wrong |
| 4 | **The film's amplitude slope is too weak.** My cycle-average gives −1.6 dB/s per dB where the measurement wants −2.0 to −4.3, because the second lever (the shut arc shrinking under a hard stroke) is not in that average | It is already an acceptance test: `hat_contact_damping_sign` (§7.5) asserts the four numbers gap-speed derived. Run it on the first rendered closed hat; if the slope is short, the arc lever is measurable directly by counting the engaged contacts per sample against the stroke. No new data |
| 5 | **The closed hat does not come out as noise**, i.e. the constrained pair's radiated field stays too modal and the crest/kurtosis/KS tests fail | `hat_closed_is_noise` (§7.5) measures it on the render with verify-data's own statistics. The lever if it fails is the **disorder**: make every patch's preload different (the tilt already does, but the model may be too regular), and add the measured 8.4 dB per-mode excitation scatter. If it still fails, the verifiers' permission stands — shaped noise for the closed state only — and the design loses the clutch's response, which must then be said out loud |
| 6 | **The stick's own bending modes belong in the contact.** Its flexural impedance equals a 0.93 mm plate's at 1 143 Hz, and plate-physics's 2/4/6-mode runs gave 2.15 / 1.04 / 1.06 ms with no convergence and split the contact in two at six modes | Test against the data, not the model: hihat-data measured the **shank's 2–16 kHz still filling for 15–49 ms** and the chick for 30–39 ms, which is what a multi-contact bounce train looks like. Check whether that swell has the periodicity of a beam-mode bounce (a 339 Hz first mode gives 2.9 ms) in the existing `peaktime.json` envelopes — ~30 lines on data already on disk. If it does, the contact becomes the stick's modal mobility in series with the plate's, resolved at the stick's own CFL, and the "one contact pulse per stroke" structure needs rethinking |
| 7 | **The arrest ceiling is right and the transport is still wrong.** gap-methods showed the ceiling alone fits 2.5 dB worse than a fitted cascade; the `C`-channel transport is my substitute for that cascade and it has never been fitted to these recordings | Fit `C = 8` offline against crash-data's own cells (10 takes × 23 bands × 38 frames) and require **≤ 2.4 dB** mean absolute error — the fitted cascade reached 3.79 dB and damping-only 7.82, and the corrected bar is 2.0–2.4 for a crash. If the stress channels cannot reach the fitted cascade's error, the cascade becomes the economy tier and the pseudospectral SAV disc (12–31 cores, offline) becomes the reference the tier is judged against, exactly as plan §5 allows |
| 8 | **The glide's sign on the Giant Beat.** A glide term is cheap and audible if wrong in sign, and crash-data could not order the left crash's | Redo the ESPRIT trace on the **Amb** channels (where the left crash's 130–420 Hz is stronger relative to the overheads' aim) with a narrower band and a longer window, ordered by **stroke energy** rather than take number. If the sign still will not order, build the glide on the right crash's parameters only and leave the left at zero — it is one scalar per plate |
| 9 | **`E` and `R_s` are fitted to the same data the model is judged on.** Two free parameters that can absorb a wrong diameter | Fit them on the **named lines below 1.5 kHz only** (four on the hat, twenty on the ride) and then judge the model on the bands above 630 Hz, which the fit never saw. If the two disagree, the size is wrong and risk 2's experiment is the answer |
| 10 | **The 192 kHz path.** Nothing in the design needs it, but the exact resonator's coefficients are built per rate and the contact's OS is per rate | `plate_rates` (§7.3) asserts the same mode set and ≤ 0.1 cent at 16 kHz at all four rates. The risk is really a build-time one: five plates × four rates of coefficient tables, so build them **lazily per rate in `Bank::new`** from the f64 mode list, which is one `exp`, one `cos` and one `sin` a mode — 6 000 transcendentals, microseconds, and `cantus_dsp::math` only |
| 11 | **The round's two e2e assertions are a load-bearing pin.** Flipping them early leaves the cymbals half-measured and half-modelled across a release | Flip each one **in the delivery that replaces that table**, never earlier, and keep the other pinned. D1 flips the crash's (table 1), D3 the hat's (table 2). Between them the tree is always in a state where one cymbal is modelled and the rest are measured, and `inst_contract`'s split-invariance and 60 s rest hold over both |
