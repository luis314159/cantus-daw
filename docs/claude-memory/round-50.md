---
name: round-50
description: "Round 50 (notes from one track into another, an interface that stops, Monitor on the strip, community in About) - on master 2026-12-17; NOT published: beta.25 waits for the owner's word"
metadata:
  node_type: memory
  type: project
---

Worktree `C:\projects\daw-r50\integration`, branch r50/integration from de14c7f14; target in `C:\projects\daw-r50\targets\integration`. Account: `docs/round50/integration.md` there; next prompt: its `docs/next-session.md` (round 51).

- **The owner, 2026-12-16:** «Sí, apruebo las tres cosas» (the round's scope, commits on r50/integration, deleting the four r49 worktrees) and then «Haz todo como recomiendas y empieza el código» (the eight design questions as recommended). Neither covered master, a release or the public repository.
- **Done:** ADR 0191 (notes between tracks, schema 105), ADR 0192 (the interface's recovery), Monitor on the strip (schema 106), the community in About, RELEASING L13, Linux's release job split (not tried on GitHub yet). 30 review faults corrected.
- **Before beta.25:** two audio driver families (L13) or his written word for one; a rehearsal. `COMMUNITY.md` and About already say beta.25 for the notes between tracks.
- The engine's start memory grew 8.0 to 8.85 MB between rounds 39 and 49, unmapped: BACKLOG §4b.

- **The owner, 2026-12-17:** «Cuando Linux salga limpio, une la ronda a master» — done that day (Win 9 804 + 2 fixed, Linux 9 765 / 0). A release is not approved.
- An older fault found by looping the Linux failure under load: an empty `keymap.toml` left Delete and Space without a key; fixed in b891762a9.

**Why:** every release and every merge to master needs his word each time.
**How to apply:** the release of beta.25 is its own question; ask it. Order of later work: [[decision-orchestra-order]]; design first: [[feedback-design-first]].
