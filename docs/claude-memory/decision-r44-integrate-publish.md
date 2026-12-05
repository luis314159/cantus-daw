---
name: decision-r44-integrate-publish
description: Owner 2026-12-04 chose me (cantus-52, the r44/polish session) to integrate round 44 and publish beta.20; lifts the master/tags/release ban for beta.20 only
metadata:
  type: project
---

On 2026-12-04, cantus-1e said it was not integrating (it is on the shorts). The owner then answered "Tú integras y publicas". So cantus-52, the r44/polish session, merges every round-44 branch into r44/integration, runs Windows plus WSL, rehearses release.yml on all three OSes, and publishes 0.1.0-beta.20 once everything is green.

**Why:** nobody else was integrating, and this session already has round 44's context.

**How to apply:** the lift of my brief's ban on master, tags, releases and the cantus-daw push covers beta.20 only. Follow RELEASING L1–L11 and a preflight file. Ask each branch's session for its final SHA before merging. Related: [[decision-beta20-then-r45]], [[round-44-polish]].
