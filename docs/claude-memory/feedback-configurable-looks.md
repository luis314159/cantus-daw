---
name: feedback-configurable-looks
description: "Owner rule (firm since 2026-12-05): every new look is a user setting with the original kept as a choice, and Settings > Appearance shows each setting with what it changes and a live preview"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 9497e129-9698-4cbf-bf99-38702c272213
  modified: 2026-11-28T21:42:12.830Z
---

When the owner is shown several versions of a look and likes one, he tends to ask for it to be the user's choice with his pick as the default, rather than fixing one.

- 2026-11-06 (round 37, the mixer's fader): "los dos estan chidos, ¿configurable?" -> Appearance setting Fader: Classic (default) / Metal.
- 2026-11-28 (round 43, clip colour strengths): "me gusta la tercera ... puedes hacerlo configurable para el user? asi el puede escoger pero la tercera por default" -> Settings > Appearance, Clip colour: The theme's own / Soft / Medium / Vivid.

**Why:** (my reading) he wants Cantus to respect users' taste the way it respects their beliefs, and a good second option is not thrown away.

**How to apply:** when showing him alternatives of a look, say which I recommend and offer the setting in the same breath; build it as a choice of the machine (`settings.json`, `views::owner_look::LookSettings`), with an end-to-end test that clicks it and a restart that keeps it. **Now a standing rule (2026-12-05, round 45 FL answers, docs/round45/fl-answers.md):** he wrote "configurable" on six of ten items, including "configurable para mantener los diseños originales si a alguien le gusta más" and "default original" for words-off-graphs. So every new look ships as a setting, the original stays a choice (sometimes the default), and he asked that Settings ▸ Appearance show what each setting changes with a live preview ("así es más fácil para el user ver qué"). Also: the input well on every strip is a setting OFF by default, the input always in the selected strip's inspector, as FL. See [[ui-quality-bar]], [[round-43-polish]].
