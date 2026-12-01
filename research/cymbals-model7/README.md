# The cymbals, measured: what a plate model for Tympanum must make

Round 43, 2026-11-28. Nine agents studied DRSKit 2.1's Paiste cymbals (a **Formula 602 Medium**
hi-hat, a **Giant Beat** crash left, a **Formula 602** crash right, and a **602 thin crash
played as the ride**) — three on the recordings, two on the physics, two on Pulsus's code and
on what model 7's drum voice can lend, and **two more whose only job was to measure and derive
it all again, independently**. The two verifiers overturned five load-bearing claims. Read
them first: `reports/verify-data.md` and `reports/verify-theory.md`.

Everything here is measured or derived, each number traceable to a script under
`F:\projects\cantus-work\tympanum-r43\cymbals\<agent>\`; nothing was taken on trust.

## Nine things that decide the design

1. **Every DRSKit file is faded out over its last 22.5 %**, exactly linearly (`g(t) =
   min(1, (T−t)/0.225T)`, the ratio following `u/0.225` to within 0.01 over 100+ files). On a
   closed-hat take that fade begins **175–438 ms after the contact**. Every decay and every late
   cell must divide it out and stop at `0.9325 T`. The drums' own fits were not touched by it
   (their files are long enough that the fade falls past the judge's last stretch), but no
   cymbal measurement survives without it.
2. **The closed hi-hat is noise, not clatter.** Crest 8.9–10.8 dB in 20 ms pieces against
   Gaussian noise's 11.3, kurtosis *below* a matched decaying-noise reference, event rate
   0.4–2.7× it. **No collisions need resolving in time** — which deletes the plan's §3.4
   two-plates-colliding machinery for the closed state and makes shaped noise defensible there.
3. **But "closed" is not "open, damped".** At equal resolution the *semi-open* hat matches the
   open hat's fine structure as well as another open stroke does (0.28–0.46 against a 0.35–0.52
   control) — so **semi-open = the open plates with 4.4× the damping**, by three independent
   routes. The *closed* hat matches only 0.09–0.20 with no consistent shift: it needs its own
   structure.
4. **The mode budget comes from plate theory, not from the files.** Peak counts rise as 1/T with
   no saturation at any window from 0.25 to 4 s, so 158–300 partials/kHz was a window's own
   peak density. Chance-corrected: **25–53/kHz** (open hat under 1.5 kHz), **92–97/kHz** (ride,
   200–1 000 Hz), **1–21/kHz** (crashes above 500 Hz). And the flat-plate Weyl density
   *independently confirms the thickness taken from the published mass* on the ride (0.86–1.06
   against 0.92–0.94 mm) — so it is usable to set `h`. The hi-hat's "2–5× the formula" rested on
   a thickness nothing supported.
5. **Damping is not one law, and it is not velocity-scaled.** The open hat's T30 is nearly flat
   with frequency (8.98 s at 198 Hz → 6.12 s at 16 kHz, 1.5:1); the ride's falls 23:1 (13.66 →
   0.60 s). At 16 kHz the hat rings **ten times** longer than the ride. And the open hat
   struck harder rings *longer* overall (Schroeder T30 7.20 → 7.51 s): the level-dependent
   damping lives **entirely in the first 300 ms** (−8 → −41 dB/s there, −7.7 → −6.1 dB/s past
   1.5 s). A bank whose T60 scales with velocity would be wrong — that belongs to a transient
   term.
6. **The hi-hat needs no tension nonlinearity**: 10 cents of drift at 1.85 kHz over 4.5 s, the
   same scatter on the softest take; frequencies repeat stroke to stroke to **±1.5 cents**.
   Every partial beats instead (depth 21 dB, rate 0.2–0.9 Hz → degenerate pairs split by
   0.02–0.09 %), which is a split twin, not two different plates.
7. **The two crashes are two different voices.** The Giant Beat is strongly nonlinear and its
   front obeys the wave-turbulence **arrest ceiling** to within 2 % (d log f₉₅/d(dB) measured
   +0.0566 against +0.0556 predicted, r = 0.91) — but its **front-speed** law does not hold
   (5–6× too shallow at 1–4 kHz), so build the ceiling and not the t^⅓ front. The 602 thin
   crash is barely nonlinear (0.58–1.23 dB/dB) and broadband within 7 ms at every level.
8. **The hi-hat's rim is 5–18× softer than assumed**, derived in exact rational arithmetic:
   `K ≈ 3.25 D/a²` for any small load patch (the per-harmonic compliance converges), i.e. 1 mm
   of rim deflection takes **0.8 N**, not 4.8–14.4 N. At any realistic clamping force the closed
   plates touch **nearly the whole circumference**, so "two or three rim points" is wrong. What
   a real domed, tapered plate on a felt does is open — ten minutes with a hi-hat, a known mass
   and a ruler settles it (`docs/beta-checklist.md`).
9. **The energy-conserving (SAV) scheme conserves an identity, not the physics.** With the
   coupling tensor scaled by 1.7 — or drawn at random every step — the conserved quantity still
   holds to 3e−12, so a passivity test would pass with the nonlinearity wrong. What breaks is
   the auxiliary variable: 1.4–11 % drift over a 10 s ring with the *correct* tensor. On a
   cymbal, the drift-regulation term is not optional.

## The bar, corrected

Above 630 Hz, neighbouring takes of nearly equal level differ by only **0.95–1.48 dB** rms per
third octave — so a 3–4 dB model error is twice the recordings' own scatter *where the cymbal
lives*. Below 160 Hz they differ by 2.6–6.8 dB, and that movement is bleed and the stand, not
the cymbal: the low bands come out of the gain fit (one gain a microphone holds to 0.6–1.5 dB
above 2 kHz and leaks 2–5 dB with a drift below 1 kHz). The judge is `pair.py --plate`
(stretches to 8 s, bands to 16 kHz).

## What is still unknown, in order

The verifiers' ranked list is in `reports/verify-theory.md`; the first three are cheap and come
out of data already measured: **the cymbals' diameters** (triangulate from the five
microphones' onset delays — every thickness, impedance, mode count and CPU figure hangs off an
unstated diameter), **the chance-corrected density on the close microphone**, and **the
take-number-to-metres-per-second ladder** (invert the measured contact widths; it decides
whether the hi-hat needs any nonlinearity at all).
