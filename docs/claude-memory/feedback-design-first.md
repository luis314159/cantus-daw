---
name: feedback-design-first
description: "Owner 2026-12-08 — design screens in a design tool first (as professional teams do), then copy the approved design into code; never design directly in code"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 27f01e3f-3b6b-46d4-8913-20400b220d90
  modified: 2026-12-08T19:34:58.648Z
---

The owner, 2026-12-08, looking at round 47's mocks of the drum grid's Repeat-notes card and the insert panel: *"quisiera que diseñemos con alguna herramienta y luego ese diseño copiarlo al código y no directamente en código, así se sesgará menos y quedará más profesional"*. He wants the same for the transport buttons (play, stop, record, loop and the whole section), the arrangement's buttons, and a mixer redesign. Hand-drawn elements are fine (as FL does). The bar: *"calidad inigualable en el mercado"*.

**Why:** mocks rendered with the kit's painters are biased toward what the painters draw easily. Professional teams design in a visual tool, iterate, then build to the approved design.

**How to apply:**
- Recorded as BACKLOG §6o, items 57–62. The process comes first: tool, tokens/components, screens, hand-off, visual QA overlay.
- For new looks, mock in a design tool (Figma/Penpot or the claude-artifacts Design type), not in `shoot`. Then build, then diff the build against the design.
- Research done 2026-12-08: F:\projects\cantus-work\r47\design-research.md (34 sources). It recommends:
  - Owner references at the same scale.
  - tokens.json plus a kit component sheet in the claude.ai Design artifact (gate D0).
  - A pilot on the transport + arrangement toolbar: about 10 options from 3 agents with named directions, a blind judge scoring a rubric, the owner's page, a remix (gate D1).
  - The build: SVG to painter paths, a shoot geometry dump within ±0.5 px of spec.json, a masked pixel diff + SSIM, an overlay page (gate D2).
  - Figma (paid seat; Starter has only 6 MCP calls a month) or Penpot are optional.
  - Claude's vision is approximate, so the checks must be numeric.
- Applies on top of [[feedback-desk-restraint]], [[feedback-configurable-looks]] and [[ui-quality-bar]].
