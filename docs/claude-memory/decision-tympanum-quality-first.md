---
name: decision-tympanum-quality-first
description: "Owner 2026-11-27 — Tympanum's generated kit: indisputable realism first, CPU optimisation and economy modes afterwards"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 4829f3c9-bec4-4bbb-a6ab-3957ae8fd6b3
  modified: 2026-11-28T02:26:12.520Z
---

Owner, 2026-11-27, on reading `docs/round43/tympanum-plan.md` (the model 7 plan, see [[decision-tympanum-generated]]): *"Para mí es prioridad que suene con mucha mucha calidad y luego vemos cómo optimizar o tener modos de ahorro de CPU, pero primero calidad indiscutible"*. A generated kit that sounds truly real, with real physical parameters of every kind to play with, is the market advantage he wants.

**Why:** realism is what sells the modelled kit; a CPU ceiling set early would trade away the thing that matters.

**How to apply:** in the Tympanum work, build each piece at reference quality with no CPU budget gate (real-time rules still hold: no allocation/locks on the audio thread, playable live); measure and report the cost, never let it decide a quality choice; add economy modes later, each accepted only by a blind ABX against the reference; expose the physical parameters (head size/tension, beater, wires, cymbal dimensions). My interpretation: this is about Tympanum's sound engine, not a licence to ignore the project-wide performance goal elsewhere.

Owner, same day: he believes a generated kit that passes for a recording is possible and wants **Cantus to be the first** to do it (no generated kit has reached 50 % on "recording or synthesis?"). He also suggested reverse-engineering the recordings (time–frequency decomposition, attributing each component to a physical element); adopted as the identification method: decompose first (partials, contact transient, diffuse field, room/bleed; across mics and across velocities), fit each physical part to its own component, read the residual for missing physics.
