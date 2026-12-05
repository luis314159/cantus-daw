---
name: decision-r44-polish-answers
description: "Owner's verdicts 2026-12-03 on round 44 polish mock-ups (JSON from the review page + 3 answers) — Spanish terms Ratio/Liberación/Anticipación/Transición, tall editors rule B, tags rule, empty cards, audio labels"
metadata:
  node_type: memory
  type: project
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-03T02:52:25.979Z
---

The owner gave these answers on 2026-12-03. They came as JSON from the review page https://claude.ai/artifact/TGbgyNwvpgqTWZuoaFooMT, plus three answers to questions.

**Approved:**
- Tasks 1-5 as mocked. Multiband and Culmen with changes, the rest as shown.
- Group captions over the cells.

**Spanish terms**, one word per concept:
- ratio = **Ratio**;
- release = **Liberación**;
- lookahead = **Anticipación**;
- knee = **Transición**. "Rodilla" is out: he finds it ugly.

**Tall editors:** rule **B**. Text and controls always stay at 125 %; the unit's display gives up its height until the editor fits.

**Vetus tags:** configurable. The proposed placement is the default, the old one is an option ([[feedback-configurable-looks]]).

**Also approved:**
- De-esser, Comparatio, Multiband (gains only while a band is touched) and Shimmer tags;
- Aula's IR list, Nitor in one row, Tremor's modes strip;
- the Audio page's labels and one device name.

**Why:** these are the owner's calls on look and wording. The terms go into `locales/GLOSSARY.md` so they hold.

**How to apply:** use these words in every Spanish string. Implement on r44/polish ([[round-44-polish]]); before/after shots in Night and Paper at 125 % go to him once each item is done.
