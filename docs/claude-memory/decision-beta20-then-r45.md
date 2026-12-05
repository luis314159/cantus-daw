---
name: decision-beta20-then-r45
description: "Owner 2026-12-04 approved cutting beta.20 from the integrated round 44 before starting round 45, and round 45's order"
metadata:
  node_type: memory
  type: project
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-04T15:56:32.994Z
---

On 2026-12-04 the owner approved my recommendation: "Sí, sigamos tus recomendaciones, vamos". So 0.1.0-beta.20 is cut from the integrated round 44, and round 45 starts after it. Integrator: cantus-1e.

Conditions on beta.20:
- Both suites (Windows, Linux) are green. scene_vector's fixed 2 s gates become ratios (RELEASING L3).
- Chorda candidate 19 ships only if the owner's blind ABX (abx5-10a2aba846) approves it.
- A preflight with a green 3-OS rehearsal comes before the tag.

Round 45, two or three fronts:
1. The adaptive piano roll (waiting since r43).
2. Tympanum: the model-7 golden, then struck cymbals; Arcus sections if Tympanum waits.
3. The polish leftovers, the 9 fronts in docs/round44/polish.md "Moved to round 45".

**Why:** a big visible round should ship before the next one grows; cross-branch bugs pile up otherwise.

**How to apply:** the authorisation covers beta.20 only. Next round's release needs his word again. See [[round-44-polish]] and [[decision-round43-piano-roll-first]].
