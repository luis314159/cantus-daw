# Round 48 — the builders' briefs

Read `docs/round48/BUILDING.md`, `CLAUDE.md`, your boards (open the PNGs: they are the
specification), `docs/round48/design/desk-tokens.md`, and the ADRs your files cite (0024 the kit,
0111 the themes, 0175 the display rules). Code pointers are from master `1bd9f7ad7`.

## `desk` — the tokens, the knobs, the mixer (ADR 0184). Wave 1

Boards 1, 2, 3, 4 and `appearance-rows`; `design/desk-audit.md` §1–2 and §5 for the why.

**Deliver in this order, a commit and a note to the integrator after each: wave 2 waits for 2.**

1. *Before* pictures: the mixer, wide and compact, in Calm, Night and Paper; the rack in the same.
2. **The tokens and the two knobs** (the delivery wave 2 needs).
   - `kit/desk_tokens.rs`: every `desk.*` token derived from a theme (`desk_tokens.py` and
     `amber_rule.py` are the formulas; `design/scripts/tokens.json` the values to hold). Cached per
     theme: nothing is mixed per frame. Include the rack's and the arrangement's tokens: the
     wave-2 builders read them from here.
   - Tests: the approved values in the three looks; contrast in all `PRESETS`.
   - The calm knob as `KnobFinish`'s third finish, the new default on dark and light (board 1:
     plate, socket, one shadow, short pointer, the arc on the socket line, every state).
   - The plain mini knob (board 2) for the rack's rows and the mixer's send knobs, following the
     desk knob's setting: Glow and Crisp keep today's.
   - «Color de pista» as a preference, with its accessor.
3. **The strip head and the window** (boards 3 and 4): Ø28 / Ø20; ∅ ⇄ M S unboxed at rest, their
   hit areas kept; inserts as LEDs and names with one quiet «+»; the body's tint; selected =
   lifted + outline; the routed tick in place of the full-height orange outline; the master 1.5×
   with its gap and gold band; quiet empty strips, and *fold* as a choice; the fader cap «Studio —
   línea» (a new choice and, as on the approved board, the default; every other cap stays).
4. The Appearance rows with their live previews, both languages; the old-file test; a test that
   each row reaches the mixer through `CantusApp::assemble`.
5. The frame budget, measured against the base beside it; the goldens blessed on purpose, with the
   share of pixels that moved.

The knob row's tiles live in `views/appearance_preview.rs` (about line 529), `drum`'s file: your
lines there carry `// r48:desk`.

**Done when** the mixer at 100 % beside board 4 differs only where your report says why, in the
three looks; every preset passes the contrast test; and no state was lost (armed, automated, muted,
soloed, VCA, groups, cables, the recorder's mark, an insert bypassed).

## `drum` — the drum grid A and its note colours (ADR 0185). Wave 1

Boards `drum-grid/A-final-*`, `A-notes-*`, `appearance-row-*`; `design/drum-grid/note.md` (read
«Direction A», «The note tokens» and «A final»).

1. *Before* pictures: the drum grid in Calm, Night and Paper.
2. **The notes' colours:** `kit/note_colours.rs`, the 42 note tokens derived from the theme; the
   setting «Color de las notas» / «Note colours» with its four choices, Jewel the default; contrast
   in all `PRESETS`.
3. **The grid A:** 40-px rows; the flat row key with its 3-px mark; the one feel column; the glyphs
   for the articulations; notes filled by velocity, ghosts in outline, flam and roll marks; beat
   shading; the toolbar in three captioned groups with the rest in «…»; the lanes in the chosen
   row's bright edge, with the openness scale on the left. Round 47's rudiments, per-row feel,
   hi-hat lane and note repeat must all still be reached and drawn: list where each one went.
4. **The Appearance row** with its four live pictures, and **the narrow-page rule for every row of
   tiles** (`appearance_preview.rs`): the label above, one tile to a line, when a tile does not fit
   beside the label column. Test it at the smallest window in both languages;
   `tests/appearance_tiles_fit.rs` is the place.
5. If today's grid look is a whole, keep it as a choice («Rejilla: Filas serenas | Clásica») with
   its preview; if keeping it would double the painter, say so and keep the parts that cost little.

**Done when** the grid at 100 % beside `A-final-*` differs only where your report says why; every
gesture of today's grid still works (its tests green, none loosened); and the four colourings read
in every preset.

## `arrange` and `rack` — wave 2

Their briefs are written when `desk`'s tokens are merged. Boards `5v2-arrangement-*` and
`6v2-rack-*`; `design/desk-v2-ideas.md`.
