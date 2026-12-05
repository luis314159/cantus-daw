---
name: round-43-integration
description: "Round 43 closed and PUBLISHED as 0.1.0-beta.19 on 2026-12-03 (Win+Linux+macOS, first-run green); public master 8f7559d3, private 4ab2c5dec; site on beta.19"
metadata:
  node_type: memory
  type: project
  originSessionId: 46310d93-8b9d-4995-a1a6-07dcc8fb61ce
  modified: 2026-12-03T09:49:31.432Z
---

On 2026-12-01 the owner approved a mid-round integration of round 43, with me as integrator, Arcus included. On 2026-12-02 he said "Dale a ambos" (close the round) and "Publica todo".

- **Branch:** `r43/integration` (worktree `C:\projects\daw-r43\arcus-ship`), merged into private master `31019b46b`, with the preflight `875d1e3b0` and STATUS "published" `4ab2c5dec`.
- **Merged final heads:** polish b42b8b288, tympanum 44d842542, arcus-fix 6c73c5c95, shorts e09b6888a, abx-arcus.
- **Last suites:** Windows 8 900/0 (8620221ec, package by package); Linux 8 858/0 (89f8064fb); clippy and fmt clean.
- **Beta.19 release:**
  - rehearsal 46986649300, green at the first run;
  - tag v0.1.0-beta.19 on public 8f7559d3;
  - release run 47033757938 green: test 198 min, linux 260, macos 270, package 110;
  - GitHub release with 143 assets;
  - public master fast-forwarded 94c00f89 → 8f7559d3;
  - Site run green, and cantusdaw.com shows beta.19.
- **Public master** lacks only 4ab2c5dec (docs only). The next publish.sh carries it.
- **Left for the owner:** Windows's in-app update beta.18 → beta.19 (beta-checklist), the Arcus ABX, Tympanum's listening pages.
- **Next:** round 44 (docs/next-session.md).

**Why:** this is the state the next session starts from.

**How to apply:**
- Round 44 works on r44/* branches from master.
- Run WSL before any push, and use a guarded clean target for full suites. See [[machine-f-drive-build-quirks]].

Related: [[decision-arcus-in-next-release]], [[round-43-polish]], [[round-43-tympanum]], [[decision-struck-drums-experimental]].
