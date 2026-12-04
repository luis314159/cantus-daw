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

## The lead: the same library reads 2.5–3.4 from its own files and flatter through the engine

The two grands' **own layers**, on the same fixed split, read **2.51 to 3.36** at C2 … C4, and the
Salamander *through the engine* reads flatter. That much held. Two things in this section did not,
and the measurement the owner asked for next — a real piano across its own dynamic range — settled
both: **[`piano-dynamic-law.md`](piano-dynamic-law.md) is the corrected account, and what follows
here is kept only so the correction has something to point at.**

- **The control table below is withdrawn.** Its numbers (a balance of −6.0 dB at the softest C4,
  shifting +2.6 dB; spans of 27.8 against 17.2 dB) cannot be the bands this measurement defines:
  measured properly, the engine's softest measurable rung at C4 has its high band **52 dB** under
  its low band and the balance opens by **31 dB**. The table was computed inline and not kept, so
  which quantity it printed cannot be recovered — which is the lesson.
- **The slopes 1.52–2.00 included a rung that is not a note.** The sweep strikes every two seconds
  and a piano rings far longer, so each key's first rung sits inside the previous key's hardest
  stroke: at velocity 20 the high band is 4 to 27 dB *under* the tail before it. Without that rung
  the engine reads 2.14–2.39 at C2–C5.
- **The ten decibels are real, and they are the library's own.** Salamander's sfz carries
  `amp_veltrack=73`; Exemplar applies SFZ 1's formula for it, which is 10.8 dB of gain flat in
  frequency. Taking it back out restores the files' own law to within 0.1–0.4. The engine is
  faithful, and our own piano packs ask for none of it (`amp_veltrack=0`).

The part of the lead that survived is the part about Chorda, and it grew teeth: Chorda reads
1.87–2.21 at C2–C5 where a real piano reads 2.4–3.4 at C2–C4, and it is within 0.2 of the
reference it is judged against — so **an ABX between them is blind to this by construction**.

*The withdrawn table, kept for the record:*

| C4, first 400 ms | low band, dB | high band, dB | the balance |
|---|---|---|---|
| through the engine, softest | 25.6 | 19.6 | −6.0 |
| through the engine, hardest | 53.4 | 50.0 | −3.4 |
| its own file, softest | 44.7 | 38.7 | −6.1 |
| its own file, hardest | 61.9 | 58.5 | −3.4 |

## What this says about the method

It transfers, but not as a verdict on Chorda. It found that Chorda matches its reference and that the
reference may not match a piano — which is the shape of finding the drums' version produced too, and
the reason it is worth running on an instrument that already has judges: the judges compare a model
with a reference, and this compares the reference with the world.
