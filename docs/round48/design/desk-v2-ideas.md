# Desk v2: making boards 5 and 6 better than FL, Ableton, Bitwig, Logic and Studio One

*2026-12-10. The owner approved boards 5 (arrangement headers and clips) and 6 (rack rows), then
asked: «Piensa incluso si se puede mejorar más». This file holds a review of both boards with
fresh eyes, the ideas ranked, and a list of at most eight changes for the designer to draw as
v2 beside v1. It contains no code. Nothing here has been built.*

**Files in this folder**

| File | What it shows |
|---|---|
| `idea-arrangement-{calm,night,paper}.png` | Board 5's 44-pt part at 1:1: v1 on the left, a v2 mock on the right (draw-list items 2, 4, 5 and 6, and item 7's chain mark). |
| `idea-arrangement-calm-2x.png`, `idea-arrangement-calm-2x-voz.png` | The v2 headers and the vocal clip at 2×. |
| `idea-rack-{calm,night,paper}.png` | Board 6 at 1:1: v1 on the left, a v2 mock on the right (draw-list items 1 and 3). |
| `idea-rack-calm-2x.png` | The v2 rack at 2×. |
| `scripts/` | The PIL scripts that made the mocks (`mock_arr.py`, `mock_rack.py`) and the contrast probe. |

The mocks are paint-overs of the approved PNGs, made to show the idea and its weight at 100 %.
They are not designs: the designer draws v2 in Penpot with the `desk.*` tokens.

**Legend**

- **Cost:** S is a board and a painter change. M adds new UI state or a cache. L is a feature.
- **Work:** *drawing* means the model and the engine already hold the data. *core* means
  `cantus-core` model work (a schema bump, commands, the undo fuzz). *engine* means
  `cantus-engine` playback changes.
- **Calm risk:** how much the idea adds to the «marks at rest» count (audit §5). The count is
  what the owner's word *calm* measures.

## 0. Flaws in the v1 boards

Coordinates are pixels of the exported PNGs (1 px = 1 pt at 100 %). Colours and ratios were
measured on the exports (`scripts/probe.py`).

### Board 5 (arrangement)

| # | Where | What is wrong | Fix (idea) |
|---|---|---|---|
| F1 | header, x 128–202 | **The lit button jumps.** Under the hand the glyphs sit at M x 130–135, S 152–154, ring 168–177 and A 191–194 (y 166). Every lit state lands in one 18-pt badge at x 184–201 (rows 3, 4, 7 and 8). A click on M at x 133 lights a badge 59 pt to the right. Two lit states at once (muted and armed) have no defined place. | A1 |
| F2 | header, x 168–194 | **Letters that mislead.** The arm glyph is a ring that reads as the letter «O». The automation glyph is the letter «A», which a Spanish reader takes as *Armada*; the board's own legend says «8 armada». | A1 |
| F3 | Hi-hat lane 212–875 × 188–231; Lead clip 212–357 × 320–363 | **Muted means "hue gone", in two places at once.** A track mute (Hi-hat) and a clip mute (Lead, bars 1–2) are pixel-identical in every theme: body (36, 43, 56) and strip (50, 58, 72) in Calm, (18, 31, 63) and (31, 47, 86) in Night, (236, 239, 250) and (218, 224, 245) in Paper. On the empty lane they stand at 1.21:1 (Calm) and 1.12:1 (Paper). The muted kit lane stops reading as part of the kit, and on Paper the muted clip nearly vanishes. | A2 |
| F4 | empty lanes, e.g. 212–358 × 144–320 | **No grid hierarchy.** Beat lines and bar lines are the same 1–2 px at 1.12:1, every 18.4 pt (x 228, 247, 265, 284 …). The empty lanes' fence is the busiest texture on the board, busier than the clips. | A3 |
| F5 | every clip's name strip, e.g. «VOZ TOMA 3» at 372, 409 | **Smallest text on the board.** Names are set in capitals of about 8 pt in a 12-pt strip. The user typed «Voz toma 3», not «VOZ TOMA 3». Accented capitals (COMPÁS, ESTRIBILLO) crowd the strip. | A4 |
| F6 | ghost 360–505 × 453–495 | **The ghost looks selected.** The legend says the gap left by the drag is dotted («su hueco queda punteado»), but it is a solid 1-pt outline. It has the same weight as the selected clip's outline on Acordes (655–875 × 276–318), so "where it was" reads as "selected". | A5 |
| F7 | pill 591–651 × 450–463 | **The «Compás 5» pill overlaps.** It straddles the lifted clip's top edge and the row line at y 451. | A5 |
| F8 | headers, rows 1–3 | **The kit's headers carry no kit hue.** They are cool grey (65, 69, 72). Bajo (55, 69, 88), Lead (60, 66, 88) and Pad (49, 70, 83) are tinted. The kit's amber lives only in the 4-pt edge at x 18–22, so the tint rule is not applied evenly. | A6 |
| F9 | header numbers, x 25–29 | The track number is the smallest ink on the header (about 8 pt) and floats like a superscript above the name's baseline. | A6 |
| F10 | Voz header, «Audio · 48 kHz» | The second line is spent on the sample rate, which is the same for the whole project. The input and the comp are what a user needs here. | A8 |
| F11 | «Corte · Filtro», y 512–530 of 496–539 | The automation curve uses the bottom 35 % of its lane, so a filter sweep reads as a flat line. | A7 |
| F12 | the whole board | **Nothing plays.** There is no playhead and no playing state. The owner judges whole windows both at rest and playing, and meters, progress and the playing clip cannot be judged on a still board. | B1 (draw-list item 5) |

### Board 6 (rack)

| # | Where | What is wrong | Fix (idea) |
|---|---|---|---|
| G1 | pad rows, 24–118 × 130–198 | **The pad rows break the columns.** The LED moves from x 27–36 to 43–52 and the knobs from 46–61 / 68–83 to 62–77 / 84–99. The second knob runs 8 pt into the number column (92–113). FL keeps every column and indents nothing but the name. | RA1 |
| G2 | step area of the kit, Acordes, Lead and Arpa rows | **Two of Cantus's leads are lost.** The audit said to keep them («ahead of FL, keep (G)»): melodic rows that preview their notes, and the kit row that sums up its pads. In v1, Acordes, Lead and Arpa draw 16 one-pitch steps, which cannot hold a chord, and the kit row puts a sentence («2 de 8 pads abiertos», 290–365 × 105–120) where its music should be. Today's build and FL both do better here. | RA2 |
| G3 | column 7, x 438–459, every row | **Seven marks for one fact.** The playing step is outlined once per row. | RA3 |
| G4 | Paper, lit steps | **Saturated slabs on the light theme.** Lit steps (36, 67, 168) sit at 5.66:1 on the off steps. That makes 34 navy squares, the heaviest mass on the page. The dark themes sit at 3.56:1. | RA4 |
| G5 | header, y 79 | **Irregular spacing in the header.** The gap from label to value is 44, 48, 64, 45 or 37 pt (Patrón→Estribillo, Rejilla→1/16, Velocidad→100, Groove→Ninguno, Swing→knob). The gaps between units run from 25 to 60 pt. | RA5 |
| G6 | «Rejilla» 203–259 | It is the only boxed control in a header shown at rest. It is the hover state, but the board does not say so. | RA5 |
| G7 | lit steps | Every channel lights in the same accent. That is calm, and the right default, but the channel's identity lives only in its key and its tinted beats. | RA6 |
| G8 | x 697–709 | **No right edge.** Nothing shows what happens with 32 or 64 steps, a row of another length, or scrolling. | RB4 (or a note) |

## 1. Arrangement (board 5)

### 1A. Look refinements of the approved board

**A1 · Fixed button slots and true glyphs** (F1, F2)
- *What:* the four buttons keep one slot each, measured from the header's right edge: M at −77,
  S −58, arm −38 and automation −18 pt (x 133, 152, 172 and 192 on a 190-pt header).
  - Under the hand, each slot shows its glyph in the secondary ink: «M», «S», a filled dot Ø7
    for arm, and a 10 × 6 pt step curve, 1.6 pt, for automation.
  - When on, only that slot becomes a 16-pt badge, radius 3: M amber, S green, automation
    violet with the curve in the badge ink; arm is a red dot Ø10.
  - The order is the mixer's M S of board 3. Mock: `idea-arrangement-*`, note 1.
- *Similar:* Ableton and Bitwig keep fixed buttons, always shown. FL shows one LED.
- *How ours beats them:* FL's calm at rest with Ableton's fixed places. A state lights where
  it was clicked, and several states never collide.
- *Benefit:* the M you click lights under the pointer.
- *Cost:* S, drawing.
- *Calm:* better. No letters that are not words; at most four badges, each in its own place.

**A2 · Muted clips keep their identity** (F3)
- *What:* a muted clip (a muted track, or a muted clip) keeps 30 % of its family's hue:
  `desk.clip.muted.body = mix(muted.body, family.body, 0.30)`, and the same for the strip.
  - Notes in `desk.clip.muted.note`, lifted by `ensure_contrast` to ≥ 3:1. The mock reached
    2.98 on Calm's hi-hat, so the token must rise one step.
  - A clip-level mute also gets a 9-pt «speaker off» glyph at the right of its strip. A track
    mute already shows its M badge in the header, so the two read differently.
- *Similar:* FL dims a muted clip and keeps its colour. Ableton greys deactivated clips to
  neutral. Logic dims regions.
- *How ours beats them:* the kit stays a kit when one lane is muted, and *why* it is silent
  (the track or the clip) is visible without a click.
- *Benefit:* you see what you muted, and what it was.
- *Cost:* S, drawing.
- *Calm:* none. It is a quieter state, not a new mark.

**A3 · Grid hierarchy in empty lanes** (F4)
- *What:*
  - Bar lines keep today's step (≈ 1.15:1).
  - Beat lines drop to 40 % of that step (≈ 1.05:1) and vanish below 14 pt per beat.
  - Every other 4-bar phrase lifts the empty lane by 2 % lightness. It follows the time
    signature and the section starts, not a fixed 4.
- *Similar:* FL and Ableton shade alternate bars.
- *How ours beats them:* the phrase, not the bar, is the unit. You count 4-bar phrases at a
  glance, as a producer thinks.
- *Benefit:* the song's grid reads in phrases; empty lanes go quiet.
- *Cost:* S, drawing.
- *Calm:* better. Measured in the mock: the fence goes.

**A4 · Clip names: sentence case, larger, sticky** (F5)
- *What:*
  - The name is shown as typed, at 11 pt semibold. The strip is 13 pt at 44-pt rows and
    14 pt at 56.
  - When a clip starts left of the view, its name pins to the view's left edge until the clip
    leaves.
  - A clip narrower than its name shows the name truncated with «…» and the whole name on
    hover; it never overflows into the next clip.
- *Similar:* Logic and Bitwig pin names; FL and Ableton do not.
- *Benefit:* every visible clip says what it is, even when scrolled.
- *Cost:* S, drawing.
- *Calm:* none.

**A5 · Drag feedback that does not collide** (F6, F7)
- *What:*
  - The ghost is a dashed outline, 1 pt, 3 on and 3 off, at 50 % ink.
  - The position pill moves into the ruler, on the snap line, and adds the delta:
    «Compás 5 · +2».
  - A 1-pt snap line in the accent at 60 % runs through every lane.
- *Similar:* Logic's help tag over the region, Ableton's snap line.
- *How ours beats them:* the pill never covers content, and the delta answers "how far",
  not only "where".
- *Benefit:* you know where it lands before you let go.
- *Cost:* S, drawing.
- *Calm:* none (only during the drag).

**A6 · One tint rule for every header and row** (F8, F9)
- *What:*
  - Every header is the header value mixed 10 % toward its hue: kits toward the kit's hue,
    the same `desk.strip.tint` as board 4's bodies. One Appearance setting drives the mixer
    bodies, the arrangement headers and the rack rows: *Track colour: band only | band and
    body 10 % (default) | 18 %*.
  - The number becomes 10 pt tabular figures in the secondary ink, on the name's baseline.
- *Similar:* FL tints strips and playlist tiles separately; none of the others ties three
  views to one setting.
- *Benefit:* a track has one colour story in the mixer, the arrangement and the rack.
- *Cost:* S, drawing.
- *Calm:* none.

**A7 · Automation clips use their height** (F11)
- *What:*
  - The parameter's range maps to the body minus the strip.
  - The area under the curve is filled at 20 % of the line's colour.
  - Points show only on hover.
  - The value appears on hover in the parameter's unit: «Corte 2,4 kHz».
- *Similar:* FL fills the curve.
- *How ours beats it:* fewer marks at rest (no point dots), and the real unit instead of %.
- *Benefit:* a sweep looks like a sweep.
- *Cost:* S, drawing.
- *Calm:* better (the dots go).

**A8 · A header subline that informs** (F10)
- *What:*
  - MIDI tracks: «instrument · preset» (Fides · Bajo sub).
  - Audio tracks: «input · channels», or the comp once comped («Entrada 1 · mono»,
    «Comp A»).
  - Automation tracks: their target («Pad › Corte»).
  - The sample rate goes to the inspector.
- *Benefit:* the second line answers "what is this" and "where does it come from".
- *Cost:* S, drawing (the data exists).
- *Calm:* none.

### 1B. New capabilities shown in the view

**B1 · An activity meter in every header, and a playing variant of the board** (F12)
- *What:*
  - A 3-pt vertical meter on the header's right edge, 6 pt from the top and 6 pt from the
    bottom. At rest it draws nothing.
  - Its colour is the mixer meter's green, lifted until it reaches ≥ 3:1 on the darkest
    header. The mock needed +20 % toward white in Calm, +22 % in Night and −28 % toward black
    in Paper, and reached 3.04:1.
  - A 2-pt red cap marks a clipped peak until it is clicked.
  - A track silenced by another track's solo shows no meter, so a solo's effect is visible.
  - The board gains a playing variant: a playhead and the meters of the tracks sounding
    under it. Mock: note 3.
- *Similar:* Ableton, Bitwig, Logic and Studio One show meters in their track headers. FL's
  playlist does not.
- *How ours beats them:* zero marks when stopped, which they all draw (an empty meter slot
  per track). The solo case is explicit.
- *Benefit:* "which track is making that sound" without opening the mixer.
- *Cost:* S, drawing. The strip meters exist; a track maps to its strip.
- *Calm:* low (it moves only while playing). Setting: *Header meters: off | thin, 3 pt
  (default) | wide, 6 pt*.

**B2 · Audio clips show what was done to them**
- *What:* the rule is that only what differs from the default is drawn at rest.
  - Fades as equal-power curves (their real `FadeCurve`), with the wave shaped under them.
  - The clip gain in the strip's right end when it is not 0 dB («−2,5 dB»).
  - The gain envelope as a 1-pt line only when it is not flat.
  - Warp markers as 3-pt ticks on the strip's bottom edge.
  - Comp seams with a small cross-fade bow (round 28's seams).
  - The 6 × 6 pt fade and gain handles appear at the top corners on hover only.
  - Mock: the Voz clip, note 4.
- *Similar:* Ableton draws fades and warp markers; Studio One and Logic draw fades and a gain
  line; FL's playlist shows none.
- *How ours beats them:* all of it in one vocabulary, invisible when default. The others draw
  their handles at all times.
- *Benefit:* you see which clips were edited, and how, from the arrangement.
- *Cost:* S–M, drawing. `AudioRegion` already holds fade_in/out and their curves, `gain_env`,
  `xfade` and the warp.
- *Calm:* low.

**B3 · Comps and takes in the clip**
- *What:* a comped clip's strip reads «Voz · Comp A · 3 de 5 tomas».
  - «Comp A ▾» is a quiet inline menu that switches between the alternate comps (Logic's
    A/B/C), adds one, or renames one.
  - The take each region came from shows as a 7-pt number at the start of the region, on hover
    only.
- *Similar:* Logic's take-folder header (comp name and menu); Studio One's layers.
- *How ours beats them:* no folder to open to see the comp's sources, and the switch is in the
  clip.
- *Benefit:* compare two comps of a vocal in one click, in place.
- *Cost:* M, drawing. `Track::comps`, `active_comp` and `SetTrackComps` exist (comp.rs).
- *Calm:* low.

**B4 · Linked clips: a mark and their siblings**
- *What:*
  - A linked clip (ADR 0037) carries a 10 × 6 pt chain mark after its name.
  - Hovering one draws a 2-pt accent line under the strip of every sibling in the song, and
    the tooltip says «4 copias enlazadas».
  - Ctrl+click on the mark selects all the siblings.
- *Similar:* FL's pattern clips are shared by nature. Cubase marks shared copies with an
  italic name, and Studio One has shared duplicates. None that I know of lights the siblings.
- *Benefit:* before an edit you see everywhere it will land.
- *Cost:* S, drawing.
- *Calm:* low (the mark is 10 pt; the siblings line shows on hover only).

**B5 · Loop seams**
- *What:* a clip whose length runs past its content draws a 1-pt notch in its strip and a seam
  at 20 % in its body at each repetition.
- *Similar:* Ableton draws loop repetitions.
- *Benefit:* you can tell a loop from a long clip.
- *Cost:* S, drawing (`content_length`).
- *Calm:* low.

**B6 · Chord names on chord clips**
- *What:*
  - A note clip whose notes form chords shows their symbols at each change («C · Am · F · G»),
    in 10 pt secondary ink: in the strip at 44-pt rows, and at the top of the body at 56.
  - Names are shown only where each chord has at least 28 pt of width; otherwise the clip
    shows the key («La m»).
  - The symbols are spelled by `harmony_chord.rs` (which parses and spells today). It needs a
    recogniser from notes to a symbol, cached per clip.
- *Similar:* Studio One, Logic and Cubase have a *chord track*, a separate lane that drives
  the harmony.
- *How ours beats them:* none of them labels each clip from its own notes. Ours says what the
  music *is*, with nothing to set up.
- *Benefit:* read the harmony of the whole song without opening a piano roll.
- *Cost:* M. **core**: a recogniser and a cache, no schema.
- *Calm:* medium (text). Setting: *Chord names on clips: off | on* (default **on** at 56 pt
  and above, off at 44 — the owner's call).

**B7 · The section lane as an arranger**
- *What:*
  - Each section carries a 3-pt tick in a section colour at its start, a «×2» badge when the
    next section repeats it, and a loop on click.
  - Dragging a section moves the song: the ripple of ADR 0113, which BACKLOG §3 records and
    the owner places in a round.
- *Similar:* Studio One's arranger track and scratch pads; Cubase's arranger track.
- *Benefit:* rearrange a song by its sections.
- *Cost:* M–L. **core** (ripple of clips, automation, tempo and markers).
- *Calm:* low.

**B8 · A song overview strip**
- *What:*
  - A 16-pt strip above the ruler shows every lane as a 2-pt line in its hue where it has
    clips, the sections as bands, and the visible window as a 1-pt frame.
  - Click or drag on it to move; drag the frame's edges to zoom.
- *Similar:* Ableton's overview.
- *How ours beats it:* it carries the hues and the sections, so you jump to «the second
  chorus' vocal» by sight.
- *Benefit:* navigate a 5-minute song in one gesture.
- *Cost:* S–M, drawing.
- *Calm:* low (one quiet strip).

**B9 · Track versions** (Logic's track alternatives, Studio One's layers)
- *What:* the header's subline shows «Versión B ▾» when a track has versions; switching swaps
  its clips in place, and the versions are A/B'd in the loop.
- *Benefit:* try a new bass line without losing the old one.
- *Cost:* L. **core** (schema: versions per track, commands, undo fuzz).
- *Calm:* low. Recorded, not for v2.

**B10 · Other ideas, lower in the list**
- *A kit's lanes fold into one row* of merged hits (the rack's summary, RA2), with «3
  carriles ▸» in the header. Cost M, drawing.
- *A groove badge* («Sw 12 %») in a clip's strip when the clip has its own groove
  (`ClipGroove`). Cost S, drawing.
- *Alt-hover peek:* a 3× popover of a note clip's notes with their pitch names, without
  opening the editor. Cost M, drawing.

## 2. Channel rack (board 6)

### 2A. Look refinements of the approved board

**RA1 · Pads keep the columns** (G1)
- *What:*
  - The LED and both knobs stay in their columns (x 27–36, 46–61 and 68–83). Only the name key
    indents, by 16 pt.
  - A 1-pt tree line in the secondary ink at 45 % joins the kit key to its pads: x 127 from the
    kit key's foot, with 7-pt ticks into each pad key.
  - The number column stays empty for pads (they follow the kit's mixer track).
  - Mock: note 1.
- *Similar:* FL keeps the columns.
- *How ours beats it:* FL has no tree at all, so its layered and kit channels are not grouped.
- *Benefit:* one column of volume knobs to sweep down, kit or not.
- *Cost:* S, drawing.
- *Calm:* better.

**RA2 · The rows show their music again** (G2) — *the most important item on this board*
- *What:*
  - **The kit row** draws its pads' hits merged: one 3-pt tick per step, 5 + 17 × velocity pt
    tall, in the kit's hue lifted to ≥ 3:1 (mock: 5.9:1 Calm, 5.4:1 Paper), on a 1-pt baseline
    at 18 %. «2 de 8» moves into the key, right-aligned, in the key's ink at 75 %.
  - **Melodic rows** (any channel whose pattern has pitches other than its root) draw their
    notes as a mini piano roll: 3-pt bars, the pattern's own pitch range mapped to the row
    minus 8 pt.
    - Their colour is **the same token as the arrangement clip's notes**
      (`desk.clip.<family>.note`; the mock reaches 8.3:1 Calm and 4.9:1 Paper), so a channel's
      music looks the same in both views.
    - The beat bands stay, at 45 % of the tinted beat.
    - A muted row's notes take the muted ink.
  - A click on a preview opens the piano roll. Alt+click shows steps (the root's steps) in
    place, so a melodic channel can still be stepped.
  - Mock: notes 2 and 3.
- *Similar:* FL shows a mini piano roll for a piano-rolled channel. Today's Cantus shows note
  previews and a kit summary (round 40, comparison #9 went to Cantus).
- *How ours beats them:* the same note drawing and colour as the arrangement, the kit summary
  FL lacks, and the beat bands kept under the notes.
- *Benefit:* a chord row shows chords; a kit row shows its groove when folded.
- *Cost:* S, drawing. The previews existed in round 40.
- *Calm:* low (it replaces 16 cells with a few bars).

**RA3 · One playhead column** (G3)
- *What:*
  - The playing column gets a band 6 % toward the accent across every row, and a 2-pt accent
    tick at the foot of the header band.
  - The cells keep their state drawing: no outlines.
- *Similar:* FL lights a position LED row.
- *Benefit:* the beat is followed with the eye, and the cells stay readable.
- *Cost:* S, drawing.
- *Calm:* better (seven outlines become one band).

**RA4 · Paper's lit steps at the dark themes' weight** (G4)
- *What:*
  - Paper's lit step is the accent mixed about 25 % toward the off step, aiming at 3.6–4:1
    (the dark themes are at 3.56).
  - It gets a 1-pt darker top edge, so velocity's level still reads.
  - The partial-velocity steps follow the same ratio.
- *Benefit:* the light theme is as calm as the dark ones.
- *Cost:* S, tokens (`desk.rack.step.lit` in Paper).
- *Calm:* better.

**RA5 · The header on one rhythm** (G5, G6)
- *What:*
  - Labels at 11 pt in the secondary ink and values at 12 pt in the primary ink, with a fixed
    6-pt gap from label to value and 20 pt between units.
  - «Pasos 16» is right-aligned to the step grid's end (x 697), so the step count sits over
    the steps it counts.
  - The board shows Rejilla at rest, and its hover box in the state key.
- *Cost:* S, drawing.
- *Calm:* better.

**RA6 · Step colour as a setting** (G7)
- *What:* *Appearance ▸ Step colour: accent (default) | channel*. With *channel*, lit steps
  take `desk.clip.<family>.note`, the same colour as the row's notes in RA2 and its clips in
  the arrangement.
- *Similar:* FL's steps are uniform. Bitwig colours by clip.
- *Benefit:* those who sort by colour can.
- *Cost:* S, tokens.
- *Calm:* the default keeps v1's calm.

### 2B. New capabilities shown in the view

**RB1 · A per-step lane under any row**
- *What:*
  - Alt+click a key, or the ▾ that appears at the row's right on hover, to open a 40-pt lane
    under that row.
  - At the left, a label/value unit «Carril  Probabilidad ▾» (11 pt label, 12 pt semibold
    value) chooses what it edits: **Velocidad, Probabilidad, Paneo, Tono fino, Liberación,
    Repetición**, or any automatable parameter of the channel (a *step lock*).
  - At the right, one 10-pt bar per lit step, drawn from a 1-pt baseline: 100 % in the accent,
    below 100 % in the accent mixed 35 % toward the lane (≥ 3:1: the mock measured 3.04 Calm
    and 3.24 Paper). A value label at 10 pt appears only where it differs from the default
    («60 %»).
  - Off steps draw nothing.
  - Several rows may have their lanes open at once. The lane groups with its row: its
    background is the panel mixed 55 % toward the row's band.
  - Mock: note 4.
- *Similar:*
  - FL's graph editor: one channel at a time, a separate mode below the rack.
  - Ableton 12: velocity and chance lanes in the clip view, per clip.
  - Bitwig: operators in the inspector, for the selected notes.
  - Elektron: parameter locks per step, on a small screen.
- *How ours beats them:* in place, under any row, several rows at once, with the same lane
  drawing as the piano roll's controller lanes (ADR 0068), and any parameter lockable per step.
- *Benefit:* shape a groove's details without leaving the rack.
- *Cost and work, by property:*
  - **Velocity and release:** S, drawing (`Note::velocity`, `Note::release`).
  - **Fine pitch and pan:** M. **core**: per-note values through `note_expr` or new fields.
  - **Probability and repetition:** M–L. **core + engine**: `Note` has no such fields today.
    BACKLOG §C item 18 (Bitwig's operators) records it: a schema bump, deterministic by seed,
    offline = real time to the bit.
  - **Step locks of any parameter:** L. **engine**: per-note parameter values reaching the
    instrument at the note's start.
- *Calm:* low. Closed by default; open lanes are the user's choice.

**RB2 · Chance, conditions and repeats readable in the step**
- *What:*
  - **Chance below 100 %:** a 7 × 7 pt triangle cut from the top-right corner *of the lit
    fill* (at the fill's top on a low-velocity step), in the off-step colour.
  - **Repeats (ratchets):** the lit fill split into 2–4 sub-blocks with 1-pt gaps.
  - **Conditions** («1:2», «Relleno», «No 1.º») as 9-pt text in the lane only, never in the
    cell.
  - Mock: the notches on Bajo's steps 8 and 14.
- *Similar:* Elektron trig conditions and retrigs, Bitwig's chance, repeats and recurrence,
  Ableton 12's note chance.
- *How ours beats them:* visible across every row at once, and composed with velocity in one
  cell.
- *Benefit:* you see which hits are uncertain or rolled without opening anything.
- *Cost:* M, drawing once RB1's model exists. **core + engine**, as RB1.
- *Calm:* low (a notch, only where chance < 100 %).

**RB3 · Rudiments shown in the steps**
- *What:* round 47's flam, drag, ruff and roll techniques (`Note::tech`, ADR 0183) appear in
  the cell:
  - a flam as a 3-pt grace tick before the fill;
  - a drag or ruff as two or three grace ticks;
  - a roll as RB2's sub-blocks.
- *Similar:* no rack I know of shows rudiments.
- *Benefit:* the drummer's figures appear where they play.
- *Cost:* S, drawing (the model exists).
- *Calm:* low.

**RB4 · Rows of their own length (polymeter)** (G8)
- *What:*
  - A 4-pt handle at the end of each row sets its length.
  - Steps past the length draw at 40 %, and the row wraps on its own cycle.
  - Patterns longer than 16 steps page with a 16-pt page strip under the header (1 · 2 · 3 · 4),
    or scroll in 16-step blocks. That answers G8 even without polymeter.
- *Similar:* Elektron's per-track length.
- *Benefit:* 3-against-4 hats in two drags.
- *Cost:* L. **core + engine** (a pattern row's own cycle).
- *Calm:* low. Recorded, not for v2 (the page strip alone is S).

**RB5 · Pattern chips with previews**
- *What:* «Patrón Estribillo ▾» opens a list of the song's patterns, each with a one-line
  preview of its notes in the hues of its channels (FL's pattern picker,
  `fl-look-2026-11/notes.md`). The header shows the three most recent as chips.
- *Benefit:* switch patterns by sight, not by name.
- *Cost:* M, drawing.
- *Calm:* medium (chips in the header). Hover only, or a setting.

**RB6 · Which sample is it, from the key**
- *What:* a sample channel's key carries a silhouette of its waveform at 12 % of the key ink,
  in its right third, under the name. The name keeps ≥ 4.5:1 because the silhouette sits
  below the name's line.
- *Similar:* FL shows an icon. Nobody shows the sound.
- *Benefit:* tell «Kick 3» from «Kick 4» without auditioning.
- *Cost:* S, drawing (the browser's waveform cache).
- *Calm:* medium. Setting: *Waveform in sample keys: off | on*.

**RB7 · Swing and humanise per row**
- *What:* round 47's per-row feel (`SetDrumFeel`) shows in the rack as «Sw 12 · Hu 4» at the
  right of the steps, on hover, and as a 3-pt dot in the key when it is set.
- *Cost:* S–M, drawing, if a rack row maps to a drum row's feel; else core.
- *Calm:* low.

## 3. Settings this file proposes (Settings ▸ Appearance)

Each one has the owner's pick, or this file's proposal, as its default. Each one is drawn on
its board as a label/value unit, as board 4 does.

| Setting | Choices (default first) | Views |
|---|---|---|
| Track colour | band and body 10 % · band only · band and body 18 % | mixer bodies (M1), arrangement headers (A6), rack rows. One setting, three views. |
| Header meters | thin 3 pt · off · wide 6 pt | arrangement (B1) |
| Chord names on clips | on at 56-pt rows and above · off · always | arrangement (B6) |
| Step colour | accent · channel | rack (RA6) |
| Waveform in sample keys | off · on | rack (RB6) |
| Track buttons (audit A1) | when on · on hover · always | arrangement. A1's fixed slots apply to all three. |

## 4. Draw in v2 (ranked)

The designer adds these to boards 5 and 6 as a v2 frame beside v1, in Calm, Lapis Night and
Paper, and at 1:1. Items 1 and 3 change board 6; the rest change board 5, except item 8.

1. **Board 6 · The rows show their music; pads keep the columns (RA2 + RA1).**
   - Kit row (y 96–130): the merged-hits lane in place of «2 de 8 pads abiertos», and «2 de 8»
     inside the key.
   - Acordes (y 232–266) and Lead (y 266–300): mini piano rolls in `desk.clip.<family>.note`.
     Lead's notes are in the muted ink, because Lead is muted on the board.
   - Arpa stays in steps, labelled «Alt+clic: pasos», to show that a melodic row can be
     stepped.
   - The pad rows' LED and knobs move back to x 27 / 46 / 68, and the tree line is added.
   - Start from `idea-rack-*.png`.
2. **Board 5 · Fixed button slots and muted with identity (A1 + A2).**
   - The 44-pt rows and the state gallery (y 574–616) are redrawn with slots at x 133, 152,
     172 and 192, the dot and the curve glyph, and 16-pt badges.
   - The gallery gains an eighth state, «silenciada y armada», to prove that two lit states do
     not collide.
   - The muted Hi-hat lane and the muted Lead clip take 30 % hue; the clip mute gets its
     speaker glyph.
   - Check the badge tokens against board 3's toggles (M amber, S green).
3. **Board 6 · The per-step lane, chance and repeats (RB1 + RB2).**
   - Bajo's lane open with *Probabilidad*. Two steps below 100 % carry the notch.
   - One step split into a ×2 repeat.
   - The lane's chooser is open in a second small frame, listing Velocidad · Probabilidad ·
     Paneo · Tono fino · Liberación · Repetición · Bloquear parámetro…
   - Mark the frame «necesita modelo (BACKLOG §C 18)».
4. **Board 5 · The vocal clip says what was done to it (B2 + B3).**
   - 44-pt row: fades, «Comp A · 3 de 5 tomas», «−2,5 dB», two warp ticks.
   - The 56-pt crop (x 1050–1258, y 268–323) shows its hover state: the corner handles, the
     gain line pulled down over the gap at bar 5, and the «Comp A ▾» menu open with A, B and
     «Nuevo comp».
5. **Board 5 · A playing variant with header meters (B1).**
   - A second frame of the 44-pt rows, playing at bar 5.6. Meters on the tracks under the
     playhead, none on the muted Hi-hat. A red peak cap on Voz.
   - The Header meters setting is shown as a label/value unit in the board's top band, as board
     4 shows its settings.
6. **Board 5 · The grid, the names and the drag, quieter (A3 + A4 + A5 + A7).**
   - Beat lines at 40 % of bar lines, and a phrase band on bars 5–8.
   - Sentence-case names at 11 pt in 13-pt strips, and one clip scrolled half out of view
     with its name pinned.
   - A dashed ghost, the pill «Compás 5 · +2» in the ruler, and the snap line through the
     lanes.
   - The automation clip uses its full height, with a 20 % fill and no dots at rest.
7. **Board 5 · Linked, looped and harmonic clips (B4 + B5 + B6).**
   - The Arpa clips with the chain mark, and the hover state with the siblings' underline.
   - Pad's long clip with loop notches.
   - In the 56-pt crop, Acordes labelled «C · Am · F · G» at the top of its body.
8. **Board 6 · Rack polish (RA3 + RA4 + RA5 + RB3).**
   - One playhead column (a band and a tick) instead of seven outlines.
   - Paper's lit steps at about 3.8:1.
   - The header on its 6/20-pt rhythm, with «Pasos 16» right-aligned over x 697.
   - A flam on Caja's step 12 and a roll on Bombo's step 16, drawn in their cells.

**Sitting beside board 4.** Every item reuses board 4's tokens: the strip tint (A6), the meter
green (B1, lifted to 3:1 for headers), the M/S colours of board 3 (A1) and the glass LED of
board 6. Nothing in this list adds a saturated slab. Colour stays in the headers, the LEDs and
the content, as board 4 has it.

**Marks at rest (audit §5) after v2.**

| Unit | v1 | v2 |
|---|---|---|
| Arrangement header | 4 (edge, number, name, subline), plus lit states | 4, plus lit states |
| Rack row before the steps | 5 | 5 |
| Rack, playing column | 7 outlines | 1 band and 1 tick |

The meters, the lanes, the handles and the siblings' line appear only while playing, on demand
or on hover.

## 5. What needs engine or model work

| Idea | Work | Why |
|---|---|---|
| RB1/RB2 probability, repeats, conditions | **core + engine** (schema bump) | `Note` has no chance or repeat fields (BACKLOG §C 18). Playback must be deterministic by seed, offline = real time. |
| RB1 step locks of any parameter | **engine** (L) | Per-note parameter values must reach the instrument at the note's start. |
| RB1 fine pitch and pan per step | **core** (M) | Through `note_expr` or new note fields. |
| RB4 rows of their own length | **core + engine** (L) | A pattern row's own cycle. |
| B6 chord names | **core** (M, no schema) | A recogniser from notes to a symbol and a per-clip cache. Spelling exists in `harmony_chord.rs`. |
| B7 sections that move the song | **core** (M–L) | The ripple of ADR 0113 (BACKLOG §3; the owner places it). |
| B9 track versions | **core** (L, schema) | Versions per track, with commands and the undo fuzz. |

**Drawing only (the model holds the data):**
- A1–A8;
- B1 (the strip meters);
- B2 (fades, gain envelope, xfades and warp in `AudioRegion`);
- B3 (`Track::comps`, `active_comp`, `SetTrackComps`);
- B4 (links, ADR 0037);
- B5 (`content_length`);
- B8;
- RA1–RA6;
- RB3 (`Note::tech`);
- RB5 and RB6;
- RB1 for velocity and release.

## 6. Caveats

- The mocks paint over PNG exports, not the Penpot boards. Their colours are sampled from the
  exports, and the contrast figures are computed by WCAG on the mock's own colours. The
  designer re-checks them on the tokens.
- What other DAWs do is from my knowledge and the screenshots in `research/ui/`, not from
  running them. B4's «none that I know of» and RB3's «no rack I know of» are the claims most
  worth checking.
- No `shoot` render was made: the brief forbids cargo on this machine.
