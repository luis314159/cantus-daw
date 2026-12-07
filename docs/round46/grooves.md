# Round 46 — `grooves`: a drum groove library of our own, and saved grooves

**Branch** `r46/grooves` (from `r46/contract` 20237c0c9) · **ADR** 0178 (draft: the word
waits for the owner) · **Schema** 98 reserved, not used (placing a groove writes notes; no
new project state) · BACKLOG §6n items 49 and 50.

## What was built

**The model** (`cantus-core`, MPL): `drumgroove` (37 kit-independent roles with stable ids;
`Hit { at, shift, velocity, role }` — the grid place and the feel apart; section kinds,
read from a section's name in English or Spanish; feel, tempo range, fill lengths by the
metre's pulse), `drumgroove_text` (a drummer's tab a person reads and diffs: grid rows, row
shifts, swing, a seeded human hand, exact hit lines; `parse(write(g)) == g`),
`drumgroove_kit` (the roles on Tympanum's pieces and articulations, General MIDI, or a
track's own drum names; a drummer's stand-ins; flams and drags as graces; placement),
`drumgroove_lib` (the built-in library compiled in; the lookups song blocks need:
`grooves_of(style, kind)`, `fills_of(style, meter, length)`; the filter), `drumgroove_check`
(the validator), `drumgroove_capture` (played notes back into a groove, the feel kept).

**The library** (`crates/cantus-core/grooves/*.groove`): **448 grooves in 25 styles**, written
for Cantus, CC0 — never copied or transcribed from a commercial library. Every style has
intros, verses, a pre-chorus, choruses, bridges, endings and at least five fills covering a
beat, half a bar, a bar and two bars: worship (4/4 build) and worship-68 (the 6/8 ballad),
gospel, pop, rock, metal (double kick), punk, country (train beat, two-beat), funk, soul /
R&B, hip-hop, trap, house, techno, drum and bass, reggae (one drop, rockers, steppers),
ska, cumbia, bossa nova, samba, jazz swing, blues shuffle, slow blues in 12/8, march
(rudiments) and waltz. Ghost notes, hi-hat dynamics, accents, laid-back snares, swing and
triplet feels, a seeded human hand.

**The validator** (`tools/grooves/check.sh`): every file parses and carries its CC0 line;
one metre a style; complete metadata; a groove whole bars and inside itself; a fill one of
the four lengths, striking in its last pulse; nothing doubled on one piece; the style's set;
and four limbs play it at the top of its tempo range (a search over every hand and foot
assignment; hands ≥ 48 ms apart, feet ≥ 80; a flam or buzz takes both hands; the left foot
plays kicks only with `double-kick`). It caught real mistakes while the library was written
(a tambourine needing a third hand, a kick too fast into a fill's landing).

**The application** (`cantus-ui`): the Grooves panel (`views/grooves*.rs`, the kit; shelves of
styles, filters by metre, feel, the song's tempo, section and intensity, search by words and
tags, a thumbnail of each groove's strokes); the preview through the selected drum track's
own chain at the song's tempo, looping, one click to stop (`grooves_preview.rs`, a worker
render played by the audition voice); drag onto the arrangement (a clip on the drum track
under the drop, else a new Tympanum track) and onto the piano roll / drum grid (into the
edited clip at the bar under the pointer); double-click at the playhead; each one undo step.
*Save as groove…* in the piano roll's menu (the selection) and the clip's menu (the clip):
name, style, section, tags; saved in `data_dir()/grooves` as text, under *My grooves* in
every project; edit, export as `.mid`, show the file, delete. A `.mid` imported (button or
drop) becomes one of the user's grooves. MCP: `find_grooves` and `place_groove`.
Strings in both locales, the 448 groove names and 92 tags in Spanish
(`tools/grooves/locale.py` from `names_es.tsv` and `tags_es.tsv`).

**MIDI** (`cantus-project/src/midi/groove.rs`): `read_groove` / `write_groove`, tested with
bytes from outside — a drum file written by the `mido` library
(`tests/outside/mido-drums.mid`, `tools/grooves/make_outside_mid.py`) and the example file of
the SMF 1.0 specification — and our writer read back.

## Tests and results

(filled at the end of the round: see the final report)

## Verified only in emulation

- The preview and the drop were driven through the app's functions and the shot example's
  synthetic pointer, not by a hand on a mouse.
- `.mid` files from other DAWs: only `mido`'s writer and the specification's example.
- A hosted drum plug-in's key names: only test names.

## Left (the owner's)

- **The word** for the library (ADR 0178 §1: A recommended — «Grooves» and the timing feel
  relabelled «Swing»).
- **The look**: the mock-up `docs/round46/grooves/panel-125.png` and the shots.
- **The library by ear**: `F:\projects\cantus-work\listen\r46-grooves\index.html` — which
  grooves are not idiomatic, which are missing.
- `docs/beta-checklist.md`, *Ronda 46 — grooves*: the panel by mouse, a saved groove across a
  restart, a `.mid` from another DAW, a drum plug-in with names.
