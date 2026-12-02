---
name: decision-arcus-in-next-release
description: "Owner 2026-11-30 — Arcus ships in the next release (beta.19) with two demo songs (fiddle and classical); he does the ABX in session cantus-57 and the results only tune it, they no longer gate it"
metadata:
  node_type: memory
  type: project
  originSessionId: 46310d93-8b9d-4995-a1a6-07dcc8fb61ce
  modified: 2026-12-01T01:28:11.666Z
---

On 2026-11-30 the owner asked whether the latest release (beta.18) had Arcus. It did not: the code is in, but it is not in the picker or in any demo song. He answered:

> "En esta sesión haré la prueba ABX así que contempla como que sí estará en el próximo release por favor, ve lo poniendo ya, dependiendo la prueba ajustamos pero próxima sesión sale con arcus"

**What changes:**
- Arcus goes into `InstrumentKind::ALL` and the picker for the **next release**, beta.19.
- It ships with **two demo songs**: one fiddle, one classical.
- The ABX no longer decides *whether* Arcus ships, only how it is tuned.

**How to apply:**
- Start the picker entry and the two songs now.
- Prepare an ABX package the owner can take in session cantus-57.
- Adjust Arcus by what the ABX finds.
- Never present Arcus as finished beyond what the ABX shows.

This replaces the gate in docs/next-session.md §2 ("Arcus enters only after the ABX verdicts"). See [[decision-arcus-sections]] and [[decision-round43-piano-roll-first]].
