---
name: round-44-integration
description: "beta.20 PUBLISHED 2026-12-05 from integrated round 44; tags, commits, what the integration found, what is left for the owner and round 45"
metadata:
  node_type: memory
  type: project
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-05T16:04:49.385Z
---

0.1.0-beta.20 was published on 2026-12-05 by cantus-52, from round 44 integrated (`r44/integration`, worktree F:\projects\daw-r44\polish).

- **Tag:** v0.1.0-beta.20 is on public 5eb4a8ed; the private preflight commit is 440ba5a3c.
- **Rehearsals:**
  - 47470681534 failed Linux fmt on film.rs;
  - 47473957153 was green.
- **Release run:** 47507939363 was green at the first run, with 143 assets.
- **Public master and site:** public master was fast-forwarded to 5eb4a8ed, and cantusdaw.com shows beta.20.
- **Private master:** ae705a70b, the merge of r44/integration with STATUS and next-session.md. Later moved to cbfa01c1d (cantus-52, 2026-12-05): base new branches on it.
- **Tests:**
  - Windows: 8 917 passed, 1 failed, then fixed;
  - Linux (WSL): 8 877 passed, 0 failed.
- **A real user bug was found:** since beta.18 the picker's thumbnail scratch app wrote default settings over the user's settings.json. It is fixed by `CantusApp::scratch` (a21144581). The macOS quarantine of owner_look_e2e was lifted. That episode became RELEASING L12; see [[feedback-no-quarantine-without-cause]].
- **Other projects' builds filled F: twice** (fabrum, ventia). That became RELEASING L11.6: ask every session on the machine before a suite.
- **Left for the owner:**
  - the Windows in-app updates beta.18→19→20;
  - the Mac settings-restart check;
  - the OK to delete video-work (72 GB), daw-r42 (36 GB) and daw-r43 (F: 5 GB, C: 6 GB).
- **Round 45** follows docs/next-session.md. The order is [[decision-beta20-then-r45]]. BACKLOG §6l.G gained item 44 (the owner's FL screenshots in C:\Users\luis1\Downloads\fl_fotos, never commit them) and item 45 (the mixer knob's ring of light blurs in light themes, fix in passing). §6l.F item 43 is the mixer input well.
- **The authorisation was this release only.** [[decision-r44-integrate-publish]] covered beta.20; the master/tag ban returns for later work unless the owner says otherwise.
