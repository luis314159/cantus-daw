---
name: decision-vestigium-clone
description: "Vestigium — the drum-cloning unit the owner asked for (like Drumclone): the design, the measured numbers it rests on, and the decisions already taken; 2026-11-28"
metadata:
  node_type: memory
  type: project
  originSessionId: 4829f3c9-bec4-4bbb-a6ab-3957ae8fd6b3
  modified: 2026-11-29T03:27:16.875Z
---

The owner asked on 2026-11-28, mid-session, for "un plugin como el drumkit clone" (Rare DSP's
Drumclone: it pulls one drum hit out of audio and resynthesises it in editable layers; its beta
has a kick model only, no MIDI, no velocity, no kit).

Designed by a nine-agent workflow and **committed in the repo at
`research/clone-vestigium/`** (`DESIGN.md`, `BRIEF.md`, `reports/`, and a README with the
decisions). Read that before touching the subject again — this memory is only the pointer.

- **Name: Vestigium** (the trace a real thing left); fallback `Calco`. Owner's taste still
  unconfirmed.
- **The number that settles the architecture**: a free parametric fit of a recorded hit scores
  4.37 dB per cell — *worse than a different stroke of the same drum* (2.2–2.8 dB) — which is
  the rung the owner rejected twice; the same model with the strike kept verbatim (40 ms full
  band + the low band to the next onset, 6.3 kB) scores 0.99 dB with a bit-exact attack. So a
  clone keeps the strike and models the rest. Do not re-propose a purely parametric clone.
- **E1 decides the round before any Rust**: a blind test of four rungs (free fit / 20 ms kept /
  40 ms + low band to the next onset / the same at a flat 1 s) on eight single strokes and six
  groove hits. Built in `F:\projects\cantus-work\listen\clone-e1`.
- Scope split: D0–D2 one feature (12 days), D3 the kit and the performance (8), D4–D6 later.
- Rights: the source is named with its SHA-256 in every project and export, its audio never
  copied in; *Exactness 0 %* is the mode that holds no sample of it. Nobody in this field
  states anything (raredsp.com/terms is a 404). Wording still the owner's.
- A clone's fitted parameter file is **content, not code**: a user pack, `LicenseRef-user`,
  never redistributed — the gap between [[decision-cc-by-content]]'s ADR 0030 and
  [[decision-licensing-mpl-cla]]'s ADR 0047, to be stated in the unit's ADR.
- As Tympanum's builder I granted the one thing it asks of model 7:
  `pulsus_struck_uneven::eigen` may become `pub` at its contract commit (a deterministic
  symmetric eigensolver; no render, no golden hash moves). It takes the SVD off the critical
  path. See [[round-43-tympanum]].
- It must NOT chain to Tympanum's physical identification yet: model 7 is mid-flight and its
  decisive steps were an engineer's judgement on takes a user will not have.
