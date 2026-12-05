---
name: catalogue-free-instruments
description: "Owner's 2026-12-03 ask for free plug-ins/instruments installable from Cantus and grouped packs with pictures; BFD Player is link-only and needs his account; proposal on r44/catalog"
metadata:
  node_type: memory
  type: project
  originSessionId: 4829f3c9-bec4-4bbb-a6ab-3957ae8fd6b3
  modified: 2026-12-03T16:35:09.959Z
---

The owner asked (2026-12-03) about a free drum plug-in "Player" and for more free instruments to
download/install directly from Cantus, plus more sound packs grouped with pictures.

- "Player" is **BFD Player** (free ~5 GB acoustic kit, VST3; **needs a BFD account** at first
  launch): link only. Testing it in Cantus needs **his** account — asked, not done.
- Proposal (`research/content/catalogue-2026-12.md` on `r44/catalog`, commit 1b45a1aa1, plus a
  BACKLOG §5 entry): one catalogue, **Install** cards for open-source plug-ins fetched from the
  author with a pinned SHA-256 (Surge XT, Odin 2, OB-Xf, Dexed, Geonkick…), **Get it** cards for
  freeware that only open the vendor page (BFD Player, MT Power Drum Kit 2, sforzando, TyrellN6,
  Vital, BBC SO Discover, Decent Sampler/Pianobook, Ample Lite). Packs: shelves + a cover each
  **drawn by Cantus** (never vendor marks); manifest format bump. Spitfire LABS gone to Splice.
- Builds on round 20's `research/content/instruments.md` / `samples.md` (open owner decisions there:
  GPL source mirroring, GPL §7 permission).
- Surge XT and Odin 2 are installed on the build machine; `cantus-host --test real_instruments`
  (`CANTUS_PLUGINS`) is the compatibility harness. **Run 2026-12-03: all four builds pass after a
  host fix** — Odin 2 CLAP crashed on every reopened song because ParamSync compared 64-bit song
  values with its 32-bit ones bit for bit and sent 5 rounding "changes" in its first block;
  `unit::same_value` (a millionth relative) fixed it, r44/catalog 8dde697ba (not on master; WSL
  check not run). A first fix (not resending values after a state) was measured useless and withdrawn.

Related: [[decision-cc-by-content]], [[feedback-backlog-ideas]].
