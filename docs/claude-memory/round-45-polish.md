---
name: round-45-polish
description: "Round 45 polish builder — C:\\projects\\daw-r45\\polish (r45/polish); ADR 0175 display rules + checker, Tabula gestures, theme lock, knob finish/line settings (Crisp default, item 45 done), beside-graph; strip icons/Culmen/Nitor moved to looks"
metadata:
  node_type: memory
  type: project
  originSessionId: 2bde5368-13f8-40a3-852b-513e7004bf3a
  modified: 2026-12-06T05:11:51.214Z
---

Round 45's `polish` builder (integrator cantus-96) works in `C:\projects\daw-r45\polish`, branch
`r45/polish` from `r45/contract` 7b634ccec. Last commits: 59084d4b8 (hairline mock-up),
2e222fb3f (item 45 done).

**The owner's answers (docs/round45/fl-answers.md, owner-answers-2.md on r45/integration):**
strip icons, Culmen's and Nitor's faces → `looks`; words off the graphs is a SETTING (*Beside
the graph*). Item 45 final: two settings kept per light/dark theme — Knob style (Crisp/Glow) and
Line round the light (none/Fine 1 1.6:1/Fine 2 1.9:1); defaults light Crisp+Fine1, dark Crisp
alone (`kit::knob_slate::KnobChoice`, `LookSettings::knobs(dark)`); previews are `looks`' via
`views::mixer::preview_knob` + `PREVIEW_PAN`. Spanish Glow = «Resplandor» (Brillo = brightness).
Note names became a `looks` setting. Item 8 (blind rematch) cannot start.

**Tools:** `tools/shots/shoot_units.sh <dir> [zoom…]`, `check_displays.py`, `ring_sheet.py
[--set=light|dark]` (close-ups of panned strips 3–4), example `font_hinting` (no hinting mode
fixes small SemiBold «í»). Shots: build once and run `target/debug/examples/shoot_polish.exe`
directly — a `cargo run` per shot waits for a build slot each time (64 shots took hours).

**Gotchas:** git add may fail once with "Permission denied" on F:/.git/objects — retry.
Python heredocs with `\u{…}` in strings break: write the script with the Write tool, raw strings.
The kit gallery's Slate/Paper tokens are the CLASSIC system: recessed parts (the mixer sphere)
need Slate Lapis tokens. High contrast themes draw the classic knob.
