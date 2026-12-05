---
name: decision-r44-tools-violets
description: "Owner 2026-12-03 (beta.19 notes): tools line icons + detail, transport polished, Violet Night + Ultraviolet Paper pairs, I/D in all Spanish — all done e78192141"
metadata:
  node_type: memory
  type: project
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-03T17:48:32.234Z
---

**Arrangement tool keys.** On 2026-12-03 the owner found the arrangement's tool keys in beta.19 "muy feo". The keys are pointer, pencil, scissors, eraser, mute and zoom; they were filled glyphs of mixed weights in one well. He chose mock-up **A**:
- all six become line icons with one stroke weight;
- no box around each tool;
- the chosen tool is drawn in the accent on a soft accent tint, the way FL's tool bar does and the way Cantus's top bar already marks the loop when it is on.

The mock-up sheet is the session scratchpad's `mockB/tools-sheet.png`; the script is `mockB/tools.py`.

**Violet themes.** Ultraviolet (neon magenta and cyan, a classic theme) and Violet Paper (lavender with amethyst and the logo's gold, round 42) are not twins. He asked for both:
- create **Violet Night**, the dark twin of Violet Paper;
- create a **light version of Ultraviolet**;
- show each as a pair (Night · Paper) on Settings ▸ Appearance.

The themes are generated: their specs go in `tools/themes/themes.py`, then run it with `--write`.

**Why:** he wants each family to read as one choice in two lights, as the other families do.

**How to apply:** measure the new themes like every theme (text 4.5:1, non-text 3:1). See [[feedback-themes-legible]] and [[round-44-polish]].

**Done (e78192141, 2026-12-03):** the tools are line icons. The scissors, eraser, magnifier and pencil got more detail after he said "les falta detalle" ("they lack detail"); he then said "mucho mejor" ("much better"). The transport icons are polished; he asked "pasa el transporte a la app" ("put the transport into the app"). Violet Night and Ultraviolet Paper are each shown as a pair.

**I/D:** he decided "I/D en todo el español" ("I/D throughout the Spanish") for every stereo side letter. The letters come from `i18n::side_left` and `i18n::side_right`, and the rule is in GLOSSARY. A typed pan reads both I/D and L/R. In Spanish, the limiter's loudness lanes read M · C · Int.

**Top bar numbers (2026-12-03).** The owner asked for FL's LCD treatment: placement, typography and detail of the digits.
- **Placement:** layout A. The position sits in its own sunken glass, with its legend as a superscript inside. The time sits beside it, with its own "MIN : S" legend.
- **Typography:** asked to pick one of three faces, he answered "los 3, configurable, máxima calidad y detalle para verse profesional" ("all three, configurable, maximum quality and detail so it looks professional").
- **The three faces:**
  - Gold: the theme's gold, finer. This is the default (my recommendation).
  - Fine: thin, tall digits in light ink, as FL does.
  - Segments: seven-segment digits with ghost 8s and a glow.
- **Where:** the choice lives in Settings ▸ Appearance, like the tags setting. It applies to the tempo display and the position display alike.
- The mock-up script is in the session scratchpad: `mockB/lcd2.py`.
