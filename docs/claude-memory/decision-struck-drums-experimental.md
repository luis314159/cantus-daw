---
name: decision-struck-drums-experimental
description: "Owner 2026-12-02: the struck drums ship in beta.19 as an opt-in marked experimental; the recorded tables stay the default"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 4829f3c9-bec4-4bbb-a6ab-3957ae8fd6b3
  modified: 2026-12-02T16:08:09.976Z
---

Asked whether Tympanum's struck drums (model 7, reached by the unit's `model` key at 3) should ship
in beta.19 and how they should be presented, the owner answered, verbatim: **«Opcional, marcado
experimental»** — relayed through the integrator on 2026-12-02. So model 1 (the recorded tables)
stays what every new kit plays, model 3 stays selectable and carries the word *experimental* in the
picker, and the struck cymbals are selectable nowhere (round 44 by plan).

**Why:** his last word on the drums themselves was *"aun le falta mucho al snare"* the same day, and
the measurement agrees — against the recordings the struck pieces read 3.39 dB (kick) to 5.02 dB
(snare) of mean band error, where a recorded table reads zero by construction. He has not given a
verdict on the two listening pages left for him (`F:\projects\cantus-work\listen\r43-click-ab\` and
`...\r43-tom2-ab\`), and that verdict is the only thing that would change the wording.

**How to apply:** do not make model 7 a default, and do not describe it to a user as finished, until
he says so by ear — the gates are not enough on their own. If the label or the default ever moves,
say so in `docs/round43/tympanum.md` and ADR 0168; two tests hold them (`i18n.rs`'s locale test for
the word, and `tympanum_tests.rs`'s end-to-end test for the default being 1.0). Round 43's Tympanum
closed at **44d842542** on `r43/tympanum`; the final integration is `8620221ec`, green on Windows
(8 900 passed, clippy clean). **DSP_VERSION 22 is Arcus's, not Tympanum's** — the struck voice is held
by its internal-consistency tests and nulls and by **no golden at all**, which is the first thing
round 44 owes it, before anything else of it is tuned. Related: [[round-43-tympanum]],
[[feedback-configurable-looks]], [[decision-tympanum-quality-first]].
