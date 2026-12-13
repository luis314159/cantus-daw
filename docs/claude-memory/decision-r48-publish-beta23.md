---
name: decision-r48-publish-beta23
description: "DONE 2026-12-12 (tag on public 04f6d06d9, run 48938985503, 143 assets). Owner 2026-12-11: «Dale» merge round 48 to private master + prepare beta.23, then «Publicalo» — publish beta.23 (this release only)"
metadata:
  type: project
---

2026-12-11 the owner answered «Dale» (merge r48 to private master, prepare beta.23) and then «Publicalo» to the question naming the rc branch on cantus-daw, the rehearsal and the tag v0.1.0-beta.23.

- Done the same day: private master cf4849111 → 327debb96 (version + notes, docs/releases/v0.1.0-beta.23.md, rounds 47+48), pushed; rc/0.1.0-beta.23 on public 7f358cb9b; rehearsal run 48893874663.
- 2026-12-12 ~05:30Z: rehearsal green (Mac job 342/360!); preflight 3afa6f52c private / 04f6d06d9 public; tag v0.1.0-beta.23 pushed on 04f6d06d9; release run 48938985503. Still: watch it, then publish public master (fast-forward, plain publish.sh --push), STATUS/memory.
- Then (planned): preflight (docs/releases/v0.1.0-beta.23.preflight.md, only docs/releases/ changed), publish, tag on the rc branch, then publish public master (fast-forward) and the STATUS/memory after.

**Why:** his explicit word for this release.

**How to apply:** covers beta.23 only; a beta.24 needs a new word. See [[round-48]], [[decision-r46-publish-beta22]].

**Outcome 2026-12-12:** release run 48938985503 green (Mac job 338/360 — split it before beta.24), published 11:44Z, latest, 143 assets; public master fast-forwarded after.
