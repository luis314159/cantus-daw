---
name: desk-redesign-boards
description: Owner 2026-12-09 asked for mixer/arrangement/channel-rack improvements (knobs first); approved six Penpot «03 Desk» boards from the desk audit
metadata:
  node_type: memory
  type: project
  originSessionId: 27f01e3f-3b6b-46d4-8913-20400b220d90
  modified: 2026-12-10T15:51:01.561Z
---

On 2026-12-09 the owner asked: *"ve si puedes hacer mejoras para la mixer y arrangement y el channel rack (en especial los knobs)"*. An audit against FL is in `C:\projects\daw-r47\design\desk-audit\` (audit.md, compare-*.png, knob-idea-*.png).

The core finding: FL's knob is almost the same grey as its strip, sits in a sunk plate, and shows nothing at rest. Cantus's is a dark ball in a near-black dish with three marks at rest, and it is smaller. The rack's mini knob ignores the desk knob setting and draws its arc at rest.

He approved the six boards to be drawn in Penpot after the drum grid, on page «03 Desk», with exports in `design\desk\`:
1. a calm desk knob, as a third finish and a setting;
2. a plain rack knob;
3. the mixer strip head;
4. the whole mixer window (his decision board);
5. the arrangement headers and clips;
6. the rack rows.

Later the same day he approved board 4, the whole mixer window, as the direction (*"Me gusta"*). He asked that every theme be kept, so the redesign works through per-theme tokens and the new looks are settings beside the existing ones, never replacements.

His answers on 2026-12-09, from the HTML question page:
- He approved the arrangement and rack boards (5–6), adding: *"Piensa incluso si se puede mejorar más"*. So a second, better pass comes before code.
- Arrangement row height becomes an Appearance setting, with 44 pt as the default.
- The mixer knob is **Ø28**, FL's size.
- He approved drum-grid A final with the «Color de las notas» row ([[decision-drum-grid-a]]).
- On narrow pages, rows with tiles put the label above and one tile per line, for every such row.

His answers on 2026-12-10 (question page 2, all my picks):
- **v2 approved whole**, for the arrangement (5v2: fixed button slots, a record dot and a curve, mute at 30 % colour, header meter only while sounding, a comp label with fades and gain on the voice clip, a linked-clip hover, phrase shading, chord names) and the rack (6v2). The «motor» items (chord names) go in their own last phase.
- A **«Color de pista»** Appearance setting tints the mixer, the headers and the rack together; **10 %** by default.
- The compact-strip knob is **Ø20** (it was Ø18).
- Warm hues get **compensation**. The 14 % tint still read grey (amber over slate blue cancels out), so later on 2026-12-10 he chose the **fixed amber** (*"Sí, ambar fijo se ve mejor, sigamos lo que recomiendas"*) for the kit headers and strips: rest/hover #4D422E/#594B33 Calm, #4D422E/#584B33 Night, #E6D4BF/#DCC6AA Paper. The other themes' values are still to be derived (`design\desk\scripts\warm_alt.py`).
- Final exports and the coder's table are `design\desk\*` and `design\desk-tokens.md` (215 tokens). My own choices, not his: «Color de pista» tints only the rack's keys (told him, unconfirmed); a selected strip lifts its own colour with a blue outline. To settle while coding: the Paper green family reads blue-grey, the ink of a selected rack key at 18 %, hover vs selected at 18 % in Calm/Night, the selected rack row's blue tint.
- With that, the mixer, arrangement and rack design is approved. Code goes in the next round, once r47 closes.

**Why:** design-first ([[feedback-design-first]]) and FL's calm ([[feedback-desk-restraint]]).

**How to apply:**
- No code until he approves the boards.
- The rack, and the mixer in Night and Paper, need fresh captures before approval; the newest rack shot is from round 40.
- The green chosen-tool slab in the round-47 arrangement shot is the accent on a tint in that warm night theme, not a regression.
