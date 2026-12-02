---
name: round-42
description: "Round 42 (2026-11-22 → 2026-11-30, session cantus-57): closed and published as 0.1.0-beta.18 on 2026-11-29 after eight rehearsals; public master 94c00f89, private master 777647152; site with Plug-ins live"
metadata:
  node_type: memory
  type: project
  originSessionId: 46310d93-8b9d-4995-a1a6-07dcc8fb61ce
  modified: 2026-11-30T13:58:13.053Z
---

Round 42 ran in session cantus-57, from 2026-11-22. Its worktree was F:\projects\daw-r42\integration (branch r42/integration). The merged builders' worktrees were removed on 2026-11-28 with the owner's OK; their branches are kept, and the owner's reference photos were copied to F:\projects\cantus-work\arcus-upper-refs.

**Released:** 0.1.0-beta.18, published 2026-11-29 21:38Z for Windows, Linux and macOS (preview), with 143 assets. That includes 43 plug-in zips per system plus an all-in-one zip, all listed in SHA256SUMS.
- The tag v0.1.0-beta.18 sits on cantus-daw 5288ba64 (branch rc/0.1.0-beta.18).
- The tag run's macOS job was re-run once, for a flaky sandbox load-time limit; it is reported in next-session §3.
- Private master is 777647152 and public master is 94c00f89.
- The site's /plugins/ pages are live. Their buttons are on and their hashes match the release's sums.

**Contents:** tuning (Scala and MTS-ESP), Arcus (still out of the picker until the owner's ABX), Chorda c18 with voicing and 8 presets, Tympanum model 6 (experimental, opt-in; a new kit defaults to model 1, schema 89), the updater fixes, Violet Paper, and the plug-in zips (ADR 0167).

**What the eight rehearsals found and fixed:**
- macOS redo keys;
- memory_e2e, re-based to 6.5 MB; the 0.8 MB rise is round 43's to explain;
- a render that lost a plug-in without saying so — a real race, fixed with `fate()`;
- every Linux plug-in zip held Nitor (`bundle --no-build`), now refused by `distinct_programs` and recorded as RELEASING L10's paid-for;
- settings now saved by write-then-rename; owner_look_e2e's restart checks are quarantined on macOS, dated 2026-11-29;
- fixed-ms timing tests turned into ratios.

The preflight (docs/releases/v0.1.0-beta.18.preflight.md) lists every rehearsal.

**Next:** docs/next-session.md (round 43). Tympanum (cantus-0a, r43/tympanum) and polish (cantus-a3, r43/polish) are already running in parallel sessions.

Related: [[decision-r42-publish-all]], [[feedback-release-lessons]], [[round-43-tympanum]], [[round-43-polish]].
