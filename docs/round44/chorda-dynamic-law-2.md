# The dynamic law from C2 to C8, and a lead that is not Chorda's (round 44)

*Measurement only. The sweep was extended downward and rendered; no voice, parameter or fit was
changed.* `SWEEP_KEYS` now runs **C2 … C8** every minor third (25 keys × 14 velocities), because the
law lives in the bass and the middle (`docs/MODELLING.md` M37) and round 40 had built the sweep for
the treble's level curve. Chorda model 2 and the Salamander were rendered by the same binary through
the same engine.

## First, a correction to how this was read

The first table of `chorda-dynamic-law.md` used a split that **follows the note** (twice its
fundamental), introduced because a fixed 2 kHz split stops separating the fundamental from its
partials above about C6. Applied to the bass it answers a different question — at C4 "over 2×f0" is
nearly the whole spectrum and "under it" is the fundamental alone — and it reads 1.03–1.12 where the
fixed split reads 2.4. **The two are not comparable, and M37's piano numbers are the fixed split's.**
Each is right for its register: the fixed 2 kHz split from C2 to C5, the note-following one above it.
The same mistake twice in one day, in the same shape: *the measure's own parameter has to suit the
question asked of it.*

## Chorda against the reference, the comparable way

C2 … C5, the fixed 2 kHz split, the median of the twelve keys:

| | 0-20 | 20-60 | 60-150 | 150-400 | 400-900 ms |
|---|---|---|---|---|---|
| the Salamander, through the engine | 1.52 | 1.95 | 1.98 | 2.00 | 1.89 |
| Chorda model 2, through the engine | 1.76 | 1.92 | 1.98 | 1.92 | 1.99 |
| **Chorda less the reference** | **+0.24** | **−0.03** | **0.00** | **−0.08** | **+0.10** |

**Chorda matches the reference it is judged against, to within a tenth of a slope unit in four
windows of five.** On this measure Chorda is not the problem, in the bass and the middle any more than
in the treble. One small thing remains: C8 reads 0.74–0.95 where the piano reads 1.30–1.55 on the
note-following split, one key at the very top.

## The lead: the same library reads 2.5–3.4 from its own files and 1.5–2.0 through the engine

The two grands' **own layers**, on the same fixed split, read **2.51 to 3.36** at C2 … C4. The
Salamander *through the engine* reads **1.52 to 2.00**. Same instrument, same split, same recordings:
the path halves the law. The control says where it goes — the softest and hardest of C4:

| C4, first 400 ms | low band, dB | high band, dB | the balance |
|---|---|---|---|
| through the engine, softest | 25.6 | 19.6 | −6.0 |
| through the engine, hardest | 53.4 | 50.0 | −3.4 |
| its own file, softest | 44.7 | 38.7 | −6.1 |
| its own file, hardest | 61.9 | 58.5 | −3.4 |

**The engine reproduces the layers' brightness change exactly** — the balance shifts +2.6 dB through
the engine against +2.5 dB in the files, so nothing is lost or invented in the layer switching. What
differs is the **loudness span**: 27.8 dB through the engine against the files' own 17.2 dB. The same
+2.6 dB of brightness spread over ten more decibels of loudness is a shallower slope, and that is the
whole of the difference.

So the lead, stated as narrowly as the evidence allows: **about ten decibels of the rendered dynamic
range carry no brightness with them.** Whether that is a defect depends on a question this
measurement cannot answer — whether the extra span belongs there — and two readings of it are
possible:

- it is **right**, because a real piano played pp to ff spans far more than the 17 dB a library's
  layers were recorded over, and the velocity curve supplies the rest; or
- it is **a flattening**, because on a real piano loudness and brightness grow *together*, so span
  added without brightness makes an instrument that gets louder without opening up.

If the second is true it matters more than anything measured about Chorda today, and in a way no
listening test so far could have caught: **Chorda and its sampled reference are rendered through the
same path, so they are diluted together**, and an ABX between them is blind to it. That is the next
measurement — the brightness-per-decibel of a real piano recorded at a single point across its true
dynamic range, against what the engine makes of a layered library — and it belongs to whoever owns
Exemplar's velocity handling, not to Chorda.

## What this says about the method

It transfers, but not as a verdict on Chorda. It found that Chorda matches its reference and that the
reference may not match a piano — which is the shape of finding the drums' version produced too, and
the reason it is worth running on an instrument that already has judges: the judges compare a model
with a reference, and this compares the reference with the world.
