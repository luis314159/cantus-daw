---
name: decision-r45-publish-beta21
description: "Owner 2026-12-06 — \"Publica el beta.21 y luego sigue con la ronda 46\": merge r45/integration to master, publish beta.21 (this release only), then hand him the round-46 prompt"
metadata:
  node_type: memory
  type: project
  originSessionId: 2bde5368-13f8-40a3-852b-513e7004bf3a
  modified: 2026-12-07T03:09:36.409Z
---

Owner, 2026-12-06, after round 45 closed green (Win 9 160/0, Linux 9 118/0): "Publica el beta.21 y luego sigue con la ronda 46. Dame el next sesion prompt, dime lo que se hizo en esta sesion y se hara en la 26 [46]".

**Why:** round 45 is done and green; he wants it released before round 46 starts.
**How to apply:** the ban on master/tags/public push is lifted for beta.21 only — follow docs/RELEASING.md fully (preflight file + green rehearsal of the same code). Round 46 starts in a new session from docs/next-session.md. Authorisation does not carry to later releases. See [[round-45]], [[decision-r44-integrate-publish]], [[feedback-release-lessons]].
