---
name: round-43-integration
description: "Round 43 mid-round integration (owner-approved 2026-12-01): r43/integration in C:\\projects\\daw-r43\\arcus-ship, checkpoint 2a7f4b4ba green on Windows and Linux; not on master"
metadata:
  node_type: memory
  type: project
  originSessionId: 46310d93-8b9d-4995-a1a6-07dcc8fb61ce
  modified: 2026-12-02T10:32:53.298Z
---

On 2026-12-01 the owner approved a mid-round integration of round 43, with me as the integrator. He chose to include Arcus and to run it in parallel with the videos.

- **Branch:** `r43/integration`, in the worktree `C:\projects\daw-r43\arcus-ship`. The base was r43/arcus-ship.
- **Merged into it:** abx-arcus, shorts, tympanum and polish.
- **Checkpoint 2a7f4b4ba is green:**
  - Windows workspace suite 8 889/0 (on ea5ad9dbc).
  - Linux (WSL) 8 849/0 with clippy and fmt clean.
  - cantus-dsp + cantus-ui 4 777/0 and workspace clippy clean (on 2a7f4b4ba).
- **Report:** `docs/round43/integration.md` (5ce107ce0).
- **Not done:** nothing went to master or the public repo. Merging to master needs the owner's word.
- **Still to come in:** newer polish heads (9272c7129+: "1/8D" spelling, the start-page segmented rows) and newer tympanum heads.

**Why:** CLAUDE.md asks for an integrated-tree review mid-round, and beta.19 (with Arcus) builds from this.

**How to apply:**
- Merge newer heads at the next checkpoint and re-run cantus-dsp + cantus-ui + clippy.
- Run WSL before any push.
- Use a guarded, clean target for any full suite. See [[machine-f-drive-build-quirks]].
- Timing runs need a quiet window: ask cantus-97 and cantus-a3 to pause first.

Related: [[decision-arcus-in-next-release]], [[round-43-polish]], [[round-43-tympanum]].
