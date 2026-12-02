---
name: feedback-desk-restraint
description: "Owner 2026-11-30 on the mixer's knobs/faders - FL wins by restraint; mock up in Python and get a verdict before coding a redesign; he rejected a \"more gloss, bigger\" pass"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 9497e129-9698-4cbf-bf99-38702c272213
  modified: 2026-11-30T17:01:05.935Z
---

On the mixer's look (round 43 polish, 2026-11-29/30) the owner rejected several of my passes in a row: the first hand-drawn cap ("no me gusta los fader"), then a brighter, bigger, glossier pass ("me gustaba más el antes, FL aún se ve mucho mejor"). What he kept: four fader designs and five knob designs as settings (Graphite / Graphite-with-light by default) and FL's knob shadow ("salen muy bonitas").

Compared at the same scale (research/ui/fl-look-2026-11/screenshots/fl-mixer.png, 2x), FL's quality is restraint: a big plain dark knob in a sunk socket plate, no arc at rest, a small silver glossy cap on a thin groove, a calm slate strip, colour only in headers and LEDs. Asked what he values, he chose all four of those.

**Why:** adding detail (ridges, glow, gloss bands) to a busy navy desk did not close the gap; the gap is composition and calm.
**How to apply:** for a look change of this size, draw a mockup in Python first (scratchpad scripts fader_designs.py, knob_designs.py, strip_v3.py did this) beside FL's real screenshot at the same scale, send it, and wait for his word before coding; when several looks are liked, make them a setting ([[feedback-configurable-looks]]). See [[ui-quality-bar]], [[round-43-polish]].
