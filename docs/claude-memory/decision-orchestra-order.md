---
name: decision-orchestra-order
description: "Owner 2026-12-09 — the road to an orchestra: Arcus sections → winds study → sax first → other woodwinds → brass → orchestra instrument; the judge before the model"
metadata:
  node_type: memory
  type: project
  originSessionId: 27f01e3f-3b6b-46d4-8913-20400b220d90
  modified: 2026-12-09T20:53:01.883Z
---

On 2026-12-09 the owner asked whether Arcus could become an orchestra. On the order I suggested, he said *"vamos como sugieras para hacer las cosas excelentes"*. The order, recorded in BACKLOG under item "2. Winds":
1. Arcus's sections (the design approved 2026-11-25, [[decision-arcus-sections]]).
2. The winds design study: research only, `research/instruments-next/winds-design.md`. It was started 2026-12-09 by an agent of cantus-33, written in the r47 integration worktree, not committed.
3. The winds' engine: **saxophone first** (the owner, 2026-11-25), then the other woodwinds, then brass.
4. The orchestra instrument last, as a layer over the sections (the shared stage and auto-orchestration).

**2026-12-09, later:**
- The owner accepted the **Iowa MIS** recordings for use (an amendment to ADR 0042 for explicitly free terms "without restrictions").
- He asked for a harder search for saxophone references, and said to go ahead with the modelling research ("vamos").
- W0 started in the worktree `C:\projects\daw-winds\w0`, branch `winds/w0`, from r47/integration e9d3674ec. Two agents work there: references (to `F:\projects\cantus-refs\winds`) and the judge tooling (Python only, no cargo).
- The Good-sounds e-mail to MTG is drafted for the owner to send himself.
- **Good-sounds is treated as CC BY 4.0** (the owner, 2026-12-09: "Yo me hago cargo de lo que pase"). Use it now, credit it, and revisit only if MTG answers otherwise.

**Why:** the sections build the player layer and the stage that every family plugs into. The cymbals showed spectral tests are necessary but not enough ([[decision-cymbals-new-plan]]).

**How to apply:** every new wind starts with a perceptual judge calibrated on the owner's blind answers, before any model tuning. Never propose clarinet or flute ahead of the saxophone.
