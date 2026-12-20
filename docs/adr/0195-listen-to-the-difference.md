# ADR 0195 — Δ Listen to the difference: Tonsor's and Impetus's change, alone

**Status:** accepted (round 51, `faces`) · **Date:** 2026-12-20 · **Schema:** 107 → 108 (106 → 107 on its
branch; the sax branch's 107 came first, so this one was renumbered to 108 at integration) · **Extends:** ADR 0190
(a composition of its own for each unit), ADR 0055's null rules, the limiter's, the
maximiser's and Lenis's `delta` (the same word, the same key) · **Numbering:** written on
`r51/faces` after 0194; the integrator renumbers on a collision.

## Context

The owner approved the round-51 faces' «features beyond the face» (BACKLOG §6h item 3,
2026-12-20). The first: **listen to what a unit does, alone**. A clipper's and a transient
shaper's change is hard to hear inside the whole sound: a few dB of clipping or −40 % of
sustain sound like «a little different». FabFilter's Pro-L 2 and Pro-C 2, Oxford's Inflator
and every serious mastering clipper have a Δ (delta) switch for this. Cantus's limiter,
maximiser and Lenis already have one (`delta`); Tonsor and Impetus, the two units where the
change is the whole point, did not.

## Decision

1. **A parameter `delta`** on Tonsor and Impetus (0 off, 1 on; stepped, automatable,
   learnable, default off), as the limiter's: «Δ Listen to difference» / «Δ Escuchar
   diferencia». A model change: schema 108 (107 on its branch, renumbered after the sax branch's 107), a
   migration that writes nothing (an old file has no `delta` and reads off), its fixture.
2. **What it plays is the change, at the output's level**: `(wet − dry) × output`, the dry
   aligned to the wet sample for sample.
   - **Tonsor** — `dry` is the driven input (the drive is not part of «what is taken off»:
     it is what is fed to the curve). At 1× the difference is `shape(x) − x`; oversampled it is
     the decimated difference the unit already computes (`y = dry + d`, so Δ is `d` itself, to
     the bit — never `(dry + d) − dry`); with the true-peak guard on, the guard's output minus
     the dry carried through a line exactly `GUARD_LATENCY` long. The reported latency does not
     change: Δ is aligned with what the unit plays, so a project's delay compensation holds.
   - **Impetus** — no latency: `(g − 1) · x` in Full, `(g − 1) · band` in a split mode, then
     the output gain.
3. **Off touches no sample**: with `delta` at 0 the code path is the one before, to the bit
   (null tests in both units, and the goldens unchanged — no `DSP_VERSION` bump).
4. **A neutral setting is silence**: Tonsor with nothing over the ceiling, Impetus at attack
   and sustain 0 — Δ is exact zeros, whatever the drive or the output.
5. **The faces show it** as a lit key under the output («Δ» in the unit's accent), and the
   display says so with a badge («Δ You hear what is taken off» / «Δ You hear only the
   change»), so a user who forgot it on is told why the sound is thin. Classic shows it as a
   switch among the cards.

## Consequences

- One more parameter in two units' specs; old projects load unchanged.
- The automation of `delta` is a step (on/off), as any stepped parameter.
- A user can compare by ear in two clicks; the meters keep measuring the real output.

## What the tests hold

- `delta` off is the unit before, to the bit, at every split (dsp null tests).
- `delta` on, neutral setting: every sample is 0.0.
- Δ added back to the driven input, lined up with the latency and at the output's gain, is
  the sound within 2·10⁻⁶ per sample (float rounding), at 1×, 2× and 8×, guard on and off;
  for Impetus in every band mode.
- Block-size independence at tolerance 0 and offline equals real time with `delta` on.
- The undo fuzz sets and clears `delta`; the schema fixture loads; e2e: the key on the face,
  through `CantusApp::assemble` and the real engine, turns the difference on, undo turns it
  off, and the engine's output is the difference.
