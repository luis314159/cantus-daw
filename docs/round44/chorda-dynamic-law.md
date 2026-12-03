# Chorda's dynamic brightness law, measured (round 44, first look)

*Measurement only: nothing here renders a new voice, fits anything or changes a parameter.*

Round 43 built a measure for the drums that no band-by-band judge could see — **how much brighter an
instrument gets as it is played harder**, as the slope of the energy over a split frequency against
the energy under it, across a ladder of dynamics, window by window (`docs/MODELLING.md` M37). 1.0 is
an instrument that only gets louder; above 1 is one that gets brighter as well. It is worth asking
of a piano because brightness with velocity is what separates a piano from a sampler stuck on one
layer, and because the owner's own ABX against the Salamander says something systematic is missing.

## What a real piano does

Two independent grands, sixteen velocity layers a note, each the other's control (the numbers and
their agreement are in M37): **2.5–3.4 in the bass and the middle**, fading to **1.2–1.5 by C7**, and
unlike a drum's it **holds past 900 ms**.

Two consequences for how Chorda can be asked the same question:

- the law lives in the bass and the middle, and `chorda_kit/phrases.rs`'s `vsweep` covers **C5 and
  up** — round 40 built it for the treble's level curve, a different question;
- so a free look can only see the register where the effect is smallest, and that is what this is.

## What was measured

`chorda_compare`'s `vsweep`: 13 keys (C5 … C8 every minor third) at 14 velocities, 2 s apart, held
1.5 s. **Chorda model 2 and the Salamander were rendered by the same binary through the same
engine**, so the comparison is of two instruments and not of two measuring paths. (The binary is the
lab's prebuilt `chorda_compare_base.exe`; Chorda's DSP has not changed since 2026-11-26, and that
change was neutral to the bit over the shipped voicing.)

## The first reading was wrong, and its own control says so

With the drums' fixed 2 kHz split, Chorda read **4.28** at C8 against the piano's 1.30, and its C7
sustain collapsed to **0.48** against 1.50. Both are artefacts: C8's fundamental is 4 186 Hz, *above*
the split, so "the energy under 2 kHz" is no longer the fundamental and its low partials but whatever
is left below them, and the ratio of two near-empty bands explodes. Re-measured with the split
following the note — twice its fundamental — on the same renders:

| the slope, by window | 0-20 | 20-60 | 60-150 | 150-400 ms |
|---|---|---|---|---|
| Salamander, C5 | 1.47 | 1.42 | 1.34 | 1.22 |
| Salamander, C6 | 1.51 | 1.85 | 1.83 | 2.08 |
| Salamander, C7 | 1.06 | 1.34 | 1.18 | 1.32 |
| Salamander, C8 | 1.30 | 1.54 | 1.55 | 1.41 |
| **Salamander, the 13 keys' median** | **1.29** | **1.43** | **1.40** | **1.34** |
| Chorda, C5 | 1.54 | 1.55 | 1.59 | 1.57 |
| Chorda, C6 | 1.88 | 1.68 | 1.67 | 1.56 |
| Chorda, C7 | 1.21 | 1.18 | 1.24 | 1.49 |
| Chorda, C8 | **0.74** | **0.77** | **0.81** | **0.95** |
| **Chorda, the 13 keys' median** | **1.54** | **1.55** | **1.51** | **1.57** |
| Chorda less the piano | +0.26 | +0.13 | +0.11 | +0.23 |

A measurement's own parameter has to suit the question it is asked, and the fixed split would have
sent somebody chasing a 4.28 that does not exist.

## What it says

- **In the treble Chorda is not the problem.** It tracks the reference within 0.1–0.3 of slope, and
  slightly *steeper* rather than flat — a sampler stuck on one layer would read near 1.0.
- **The top octave is inverted.** At C8 Chorda reads 0.74–0.95 where the piano reads 1.30–1.55: its
  topmost notes get relatively *darker* as they are struck harder, where a piano gets brighter. One
  key, so it is a lead and not a verdict; the keys below it are fine.
- **The law's own home is still unmeasured.** The bass and the middle, where two grands read 2.5–3.4,
  are not in this sweep. That is the measurement worth making, and it needs `SWEEP_KEYS` extended
  downward and a cold build of `chorda_compare` (about 10 GB of target and twenty minutes) — worth
  asking for a disk and machine window rather than taking one.

## A cross-check worth keeping

The Salamander measured *through the engine* reads a median 1.29–1.43 in the treble; measured
straight off its own FLAC layers it reads 1.54–2.35 at C6 and C7. The same instrument, two paths,
the same order and the engine's a little lower — which is the reassurance that the engine path is
not inventing or destroying the law it is being used to measure.
