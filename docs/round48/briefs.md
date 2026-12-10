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

## Before wave 2 starts

Base: `r48/integration` with `desk`'s delivery 2 and `drum` merged. Read `kit/desk_tokens.rs` and
its test first, `docs/round48/desk.md` and `drum.md` after. A token you need and it lacks: derive it
there with the same functions, marked `// r48:<name>`; never a literal in a view. `desk` goes on
with the mixer meanwhile: rebase on nothing, the integrator merges.

Board items tagged MOTOR are left out whole: no greyed control, no badge, no menu entry that does
nothing. What `design/desk-v2-ideas.md` marks *drawing* is yours; *core* and *engine* are not.

## `arrange` — the arrangement's headers and clips (ADR 0186). Wave 2

Board `5v2-arrangement-{calm,night,paper}`; ideas A1–A8, B1–B5; `design/desk-audit.md`'s
arrangement section. Not B6 to B10.

1. *Before* pictures at 100 %: a song of ten tracks dressed as the board's (kit of three, a muted
   lane, a muted clip, a chosen clip, a comped vocal, linked and looped clips, an automation lane),
   at rest and playing, in the three looks.
2. **The headers.** Body tinted by «Color de pista» through `desk`'s accessor (the mixer and you read
   the same preference: one test, through `assemble`, that changing it reaches the headers); the
   number, name and the subline that informs (A8); four fixed slots M · S · record · automation, a
   badge lit where it was clicked; their hit areas no smaller than today's. Every state of the
   board's strip of eight. **«Botones de pista»**: when on (default) · on hover · always.
   **«Medidores en cabecera»**: thin 3 pt (default) · off · wide 6 pt; nothing drawn at rest.
   **«Alto de fila»**: 44 pt by default, the steps the app already has; find today's row-height
   setting first and grow that one, do not add a rival.
3. **The clips** (A2, A4, A7, B2–B5): names as typed, 11 pt, pinned to the view's edge, cut with «…»
   and whole on hover; muted with 30 % of its hue, and the speaker on a clip-level mute; fades, gain,
   gain line, warp ticks and comp seams, each only where it differs from its default; «Comp A · 3 de
   5 tomas» with its menu in place; the chain mark and the copies underlined on hover; loop notches;
   automation filling its height, no dots at rest, the value in its unit on hover.
4. **The grid and the drag** (A3, A5): beat lines at 40 % of the bar's, the phrase's lift following
   the metre and the sections; the dashed ghost, the pill in the ruler with the delta, the snap line.
5. The Appearance rows (beside `desk`'s; the narrow-page rule is done); both languages; the old-file
   test.
6. The frame, calm against classic, timed in turns, at 10 tracks and at 200; playing costs no
   repaint of what did not change (`docs/adr/` on the quiet window; the r38 gates must stay green).

Every old look stays as a choice, as `drum` did it (`views/drum_grid_look.rs` is the pattern): one
branch in the painter, the old one's shot byte for byte as before.

**Done when** the app beside board 5v2 differs only where your report says why, in the three looks,
at 44 and 56 pt; every gesture of today's arrangement works with its tests unloosened; and the
presets' contrast test covers headers, clips, muted clips, meters and the automation line.

## `rack` — the channel rack's rows (ADR 0187). Wave 2

Board `6v2-rack-{calm,night,paper}`; ideas RA1–RA6, RB3; the lane of RB1 **only for velocity and
release**. Not RB2, RB4 to RB7.

1. *Before* pictures at 100 %: `desk` took the rack's; reuse them if the fixture is the board's.
2. **The rows** (RA1, RA2): LED, the plain mini knobs, number and key in one column for kits and
   pads, the tree line; the kit's merged hits and «2 de 8»; notes as a mini roll in the arrangement
   clip's note token; Alt+click for the root's steps. Today's kit summary and note previews
   (`channel_rack_paint.rs`) are the start, not to be lost.
3. **The steps** (RA3, RB3): the one playing column; velocity as the fill; beat bands; flam, drag,
   ruff and roll from `Note::tech`; Paper's lit step from the tokens.
4. **The header** (RA5) and **the lane** under any row, several at once, velocity and release only.
   Find what FL's graph editor equivalent already is in `channel_rack.rs` and grow it.
5. **«Color de pista» on the keys**, in one function, so that the owner may later tint the rows.
   **«Color de los pasos»**: accent (default) · channel. Rows here, live previews, both languages.
6. More steps than fit (32, 64): the area scrolls and shows that it does; nothing is cut (G8).

The same two rules: the old look stays as a choice, byte for byte; the frame is timed in turns, with
16 channels and with 100.

**Done when** the app beside board 6v2 differs only where your report says why, in the three looks;
every gesture of the rack works with its tests unloosened; the presets' contrast test covers the
keys, steps, previews and lane.

## The MOTOR phase (last, its own brief)

Chord names on clips; per-step probability, repeat, pan and fine pitch; and from `drum`'s report,
**the drum grid's M and S as the row's own state** (beside its swing and humanise) in place of
muting each note: a note drawn later on a muted row must stay silent, and a solo must give back
what the user had muted by hand.
