# Round 45: the integration (2026-12-05 to 12-06)

One session (cantus-96, later cantus-75) wrote the contract, launched the builders, merged their branches, ran two integrated reviews of the piano roll and the full suites, and relayed the owner's answers.

- **Where:** branch `r45/integration`, worktree `F:\projects\daw-r45\integration`; its target is `C:\projects\daw-r45\targets\integration`.
- **Base:** master `e0c499e64`, plus the contract `7b634ccec`.

## The builders and what they brought

| Branch | Builder(s) | What it brings |
|---|---|---|
| `r45/roll` | roll (two sessions) | ADR 0170: the playing profile. `Note::tech`, an open set of TechIds on MIDI 2.0's codes, schema 91–92 (art → tech, `Track::tech_map`). ADR 0171: the techniques in the instruments. Exemplar's guitar plays palm mute, dead note, harmonic, slide, bend, hammer-on and pull-off; Arcus plays the touched harmonic and col legno. All four sounds are tuned to recordings: palm mute 0.30, dead note pitchless, guitar harmonic 1.37/−9.1 dB, violin harmonic 1.03. The roll: the technique brush, held M/X, the technique lane, the marks, the strum tool, and the hosted technique-map editor with Learn |
| `r45/roll-views` | roll-views | ADR 0172: the tab lane (fingering, tuning, capo, typing frets), the drum grid's named rows, the score's technique marks, MusicXML techniques (tested against W3C and MuseScore files), three MCP tools, live techniques (key-switch zone and pedal, keys silent), Cubase Expression Map import; schema 93 (placeholder) and 94 |
| `r45/tab-staff` | tab-staff | The rhythmic tab staff in the score, PDF and MusicXML: «Notación», with «Pentagrama + tablatura» as the default for fretted parts (schema 96) |
| `r45/tympanum` | tympanum (three sessions) | ADR 0173: model 7's golden and `DSP_VERSION` 25; the default kit pinned for the first time. ADR 0174: the struck ride, then the bell family (off). After the owner's blind test (he told the plate from the recording every time), cymbals under model 7 play the recorded tables, the plate is built only on request (−306 KB per kit), and the new plan is `research/cymbals-model7/next-plan.md` |
| `r45/polish` | polish (three sessions) | ADR 0175: the units' display rules and the checker. Sweep 2 → 6: contrast 1 412 → 0, crossed 217 → 0, cut 8 → 0. Tabula's gestures; one theme lock; the knobs (Crisp with the fine line on light themes); figures that agree with their knobs; the «í» rule (`role::legible`); spare room shared; Spanish, one word per concept |
| `r45/looks` | looks | ADR 0177: the FL study's approved looks as settings (mix knob, heads, Culmen, Nitor, Comprimo and Multiplex by section, picker faces, the Calm title bar, sidechain from the selection, strip icons), every look setting with a live preview, the Note names setting |
| `r45/fix-engine`, `r45/fix-ui` | fixers | The first and second integrated reviews' findings (`review-roll-1.md`, `review-roll-2.md`), each with a failing test first |
| (in this tree) | int-fix | The 25 cross-branch failures of the first full suite, and the owner's three follow-ups (Night note names, «Hi-hat», Glow on dark themes) |

`fl-study` wrote `fl-study.md` with no branch of its own.

## Numbers

- **Schema:** 91, 92 (roll); 93 (placeholder), 94 (roll-views); 95 (fix-ui, `ScoreSettings::tab_open`); 96 (tab-staff).
- **ADRs:** 0170–0175 and 0177. ADR 0176, the input well, is unused: the input well did not fit this round.
- **`DSP_VERSION`:** 25.

## The reviews

- **First integrated review** (three read-only lenses): about 40 findings, fixed by fix-engine, fix-ui and roll's second session.
- **Second review** (the delta, two lenses): 23 more findings, fixed.
- **Clippy** `-D warnings` on the workspace: clean after each merge.

## The suites

| Run | Tree | Result |
|---|---|---|
| Windows, first | 208678ba2 | rest 5 815 passed / 0 failed; cantus-ui 3 300 passed / **25 failed** (cross-branch) |
| Windows, after int-fix, tympanum and tab-staff | 833987e03 | **rest 5 831 passed, cantus-ui 3 329 passed, 0 failed** (236 ignored); clippy clean |
| Linux (WSL), clippy and test | 833987e03 | **9 118 passed, 0 failed** (238 ignored); clippy clean. `fmt --check` flagged four files the merges left unformatted; they were formatted in the next commit |

## The disk

- Other projects' builds filled F: twice: a `.pdb`-heavy Ventia target, and once to 4 KB free.
- Each time, the other session freed its own space when asked.
- Merged builders' targets were deleted as each branch merged.
- The owner said *"No borres los videos"*: `F:\projects\video-work` stays until he uploads them.

## Machine incidents

- **A runaway script:** a builder's `python -` rewrite script looped forever (a `find` returning −1 never advanced) and took 25 GB of memory. Ventia's session found it, and the integrator stopped it after checking its command line. Since then, every brief requires guarded scripts and prefers the Edit tool.
- **A transient error:** "Permission denied" when writing a git object happened three times. A retry always worked.
