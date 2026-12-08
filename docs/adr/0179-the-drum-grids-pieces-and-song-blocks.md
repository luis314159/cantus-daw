# ADR 0179 — The drum grid's strokes under their piece, and song blocks for drums

**Status:** Accepted (round 46, the `drum-song` builder). The owner answered the mock-up's
seven questions on 2026-12-07, each as built (`docs/round46/owner-answers.md`). · **Date:** 2026-12-07 · **Builds on:**
ADR 0172 (the drum grid), ADR 0170 (the playing profile), ADR 0113 (sections), ADR 0037
(linked clips), ADR 0178 (the drum groove library) · **Schema:** 99

## Context

BACKLOG §6n asks for drum programming that beats Superior Drummer. Two of its items are
this ADR's.

- **Item 55.** Superior Drummer and EZdrummer group a kit's articulations under a parent
  row per piece, and the row folds. Round 45's grid gave each key its own row, named
  «Pieza · Golpe» and ordered by MIDI note. On Tympanum's kit that put the snare's strokes
  in five places.
- **Item 51.** A drummer's part follows the song: an intro, a verse, a chorus, a fill
  before each phrase. Superior Drummer's song track lays grooves over named parts. Cantus
  has the sections (ADR 0113), linked clips (ADR 0037) and now a groove library (ADR 0178).

## Decision

### 1. The strokes grouped under their piece (`views/drum_grid_groups.rs`, `_pieces`, `_axis`, `_paint`)

**Where the pieces come from**, first to last:

1. Tympanum's `KitDef`: its pieces and their articulations, the main stroke first.
2. A track's own drum names written «Piece · Stroke» (or with « - »), grouped by the
   piece's word, in the order the user wrote them. The first one written is the main
   stroke.
3. General MIDI's keys, grouped as a drummer groups them:
   - kick 36/35; snare 38/40/37; hi-hat 42/44/46; ride 51/53;
   - the high conga's open and mute; the whistle, güiro, cuíca and triangle pairs.

   A group of which the kit names a single key stays a single piece. Every other named key
   is a piece of its own, and so is a key the part plays that nothing names.

**Each piece has a stable id**: `p<n>` for a Tympanum piece, `gm:hihat`, `u:<word>` for
a user's own. The fold is kept by that id.

**The rows, top down.**
- A piece of one stroke is one row, named by the piece («Crash 1», «Base 1»).
- A folded piece is one row holding every stroke's notes.
- An unfolded piece is a head (its name and the fold mark; no notes are drawn on it)
  with a row per stroke under it, indented and named by the stroke alone («Golpe de aro»,
  «Flam»). Unfolded, the piece shows all its strokes, played or not.
- Which pieces are shown is round 45's rule (its standard pieces, the used ones,
  *All rows*, *+ Row*), read by piece.
- **The drummer's order**, bottom up: kick, snare, hi-hat, the floor toms, the rack toms,
  the ride, the crashes, the effects cymbals, the rest. Within one kind, the lower key
  stands lower.

**On a folded row:**
- Drawing writes the piece's main stroke. The **stroke brush** (the toolbar's
  «Golpe: …», `RollPrefs::drum_stroke`, kept across sessions) writes the stroke of that id
  when the piece has it: the rim shot of any kit's snare, the bell of any ride.
- Moving a note along its row keeps its stroke (`Axis::moved` by 0 rows keeps the key).
- **How a stroke reads** is `STROKE_LOOK`:
  - **A, the mark** (provisional default): the main stroke is plain. Every other stroke
    carries a short mark from the locale (`drum_song.mark.<id>`: «Ar», «F», «Ab»;
    «RS», «F», «O»), whole or not at all. The marks a row holds are listed on its key.
  - **B, a shade**: hollow, lighter, striped or half full.
  - **C, drum notation's sign** (the open hi-hat's circle, the rim shot's slash, the
    flam's grace note…).

**The setting and the fold.**
- *By piece* («Por pieza», `RollPrefs::drum_by_piece`, default `BY_PIECE_DEFAULT`) is the
  setting. Off is round 45's grid, kept whole.
- A piece starts folded (`START_FOLDED`). A click on its key's fold mark (or anywhere on a
  head) folds or unfolds it. That is one undo step, kept with the song:
  `ScoreSettings::drum_folds`, the piece's id and whether it is open.
- A kit of single pads (Pulsus's) looks the same either way.

**The roll's axis** gains grouped lanes (`Axis::grouped`, `group`, `is_head`):
- `lane_of` finds a stroke's key on its piece's folded lane or on its own.
- `pitch` of a folded lane is the brush's key.
- `piano_roll` asks `drum_grid_groups::axis` first.

### 2. Song blocks (`cantus_core::drumsong`, `drumsong_vary`; `views/drum_blocks*.rs`)

**The model.** `Project::drum_parts: Vec<DrumPart>`, one per drum track, sorted by track.
- A part holds its `blocks` and `laid`, the clips it laid. Each laid clip keeps its id,
  block, kind (groove, fill, crash), start, length and the hash of its notes as laid.
- A **block** is keyed by its sections' name, trimmed and in any case. Two «Estribillo»
  share one block (provisional, question 7).
- A block holds:
  - a **copy** of its groove (the song sounds as laid even if the library changes);
  - `vary`, −3 … 3;
  - a `seed`;
  - `fill`: every 0, 4 or 8 bars, its `FillLength`, a crash after it;
  - the fills it plays in turn (copies, at most four: its style's of that length in the
    song's metre, else any style's).
- The part lives on the project, not on the track or the clip. That way no struct
  literal across the workspace changes.

**Laying** (`plan`, `lay_command`) is pure, and one `Command::Batch` is one undo step:
- The clips laid before and not edited are removed.
- The new clips are inserted:
  - Each section of a block's name gets the groove, *Varied*, as **linked clips**
    (ADR 0037). Each copy is a window onto the groove's content, cut where a fill starts
    or where the section ends.
  - With fills on, a fill clip replaces the end of every `every`-bar phrase from the
    section's start (while the phrase fits) and ends on the phrase's bar.
  - With the crash on, a one-beat crash clip goes on the downbeat after each fill, where
    the song goes on. If the groove already opens with a crash there, none is added.
- `SetDrumPart` sets the part with its new list. It is refused for a part that is not
  valid or that names another track; its inverse is the old part.
- Notes are placed through ADR 0178's `KitMap`: Tympanum's kit, else the track's or the
  instrument's names, else General MIDI. Roles the kit lacks are reported, not guessed.
- Laying one block (`only`) touches only its clips, so the rest of the song stays to the
  bit.

**A clip edited by hand is never overwritten in silence** (provisional, question 6):
- A laid clip whose notes, start or length differ from what was laid is "edited by hand".
  Laying its block again leaves it exactly as it is, and no new clip is laid over its span.
- It shows «a mano» in its header, and an amber dot on its block.
- Its menu offers *Back to the block's groove* (laid again from the block, one undo step)
  and *Take out of the block* (the part forgets it; the clip stays).
- Editing one linked copy edits every copy (ADR 0037), so all of them read as edited.
  *Make unique* first edits just one.

**Vary** (`drumsong_vary::vary`) is seeded and deterministic. It reads the written grid
(`Hit::at`):
- **Simpler** drops in tiers:
  1. ghost notes and the hats' and kick's sixteenths;
  2. the hats' and kick's off-beat eighths, and the toms' and hand percussion's
     off-pulse strokes;
  3. every kick off the bar's strong pulses, and every snare stroke that is not the
     backbeat.
- **Busier** adds, each a seeded share that grows with the amount:
  - ghost notes on the snare's free off-pulse sixteenths;
  - the time-keeping cymbal's sixteenths between its eighths;
  - kick pickups on the sixteenth before a pulse;
  - from 2, an open hi-hat on the bar's last off-beat eighth.
- **Always kept:** the downbeat (every hit on the bar's first tick) and the backbeat
  (snare strokes of full velocity on the bar's even pulses).
- The hit count never falls as the amount rises: each tier's set holds the one before,
  and the seed orders the choices once.

**The view.**
- *Drum part from sections…* is on a drum track's menu. It makes a block per section name,
  the groove its name suggests (`SectionKind::from_section_name`) in the default style:
  the calmest for an intro, verse or ending, the busiest for a chorus, pre-chorus or
  bridge. Blocks the part already has are kept. *Remove the drum part* is there too.
- The blocks lane is **under** the drum track, after its take, automation and pitch lanes
  (`TrackRow::blocks`).
  - One block over every section, with its groove, its words («Variar +1 · Relleno cada
    8 · Crash») and the amber dot.
  - A click opens the block's settings under it: the groove (the style's, with ‹ ›),
    *Vary* −3 … +3, *Fill every* No / 4 / 8, the length, the crash. Every change lays the
    block again in one undo step.
  - The mock-up drew the lane *over* the track. Putting it under follows the other lanes
    and leaves the track's own row as it is.

## Consequences

- Schema 99:
  - `ScoreSettings::drum_folds` and `Project::drum_parts`, both empty for an older song,
    so the migration writes nothing. An older build refuses the file.
  - `fixtures/v99.cantus` keeps two folds.
  - In drum-song's branch, 97 and 98 are placeholders (input-well's and grooves'
    numbers); the integrator renumbers.
- `Command::SetDrumPart` has an undo-fuzz arm:
  `drum_parts_laid_from_sections_undo_and_redo_among_the_others`. It covers sections
  added, parts laid, blocks changed and laid again, parts taken away, and invalid parts
  refused, with the linked clips checked after every step.
- The freeze guard classes `SetDrumPart` as changing no sample (its batch's clip commands
  are classed as they are).
- Round 45's grid tests (`roll_fix_ui`) hold the one-row-per-stroke setting explicitly.

## What the tests hold

**`cantus-ui` lib `drum_grid_groups`** (8 tests):
- Tympanum's pieces, main stroke first, every key once.
- The brush's key on a folded piece.
- The drummer's order and folding.
- An unfolded piece's head and strokes.
- General MIDI's groups; a user's «Piece · Stroke» names; a hosted GM kit.
- A key nothing names.

**`cantus-ui` e2e `drum_grouped`**, through `CantusApp::assemble` and the roll's own
`show`:
- Folded rows hold every stroke's notes; the legend.
- Drawing writes the main stroke or the brush's; moving keeps the stroke.
- The fold mark unfolds in one undo step; a head takes no note and folds.
- Undone to the bit.
- One row per stroke is round 45's grid.
- The setting and the brush survive a restart.
- A hosted GM kit groups its hats.

**`cantus-core` `drumsong`** (8 tests):
- Vary keeps the backbeat and the downbeat on every built-in groove at every amount; is
  monotonic in density; gives the same seed the same notes; drops ghosts simpler and
  adds them busier.
- A part from sections covers the song with no gap; same-named sections share one link
  group.
- Fills every four bars, of a bar and of a beat, end on each phrase's bar, with the crash
  after.
- A hand-edited clip is kept and *Back to the block's groove* lays it again.
- Laying is one undo step back to the bit.
- Invalid parts are refused.

**`cantus-core` undo fuzz:** the arm above.

**`cantus-project` `format`:** schema 99 keeps the folds; every older fixture loads.

**`cantus-ui` e2e `drum_song_e2e`**, through `CantusApp::assemble` and the engine's
offline render:
- The part is made from intro, verse and chorus sections.
- The kicks' and snares' onsets are heard where the grooves put them.
- *Vary* and *Fill every 4 bars* on the verse change only the verse: the intro's notes
  and the chorus's are the same, and the intro's sound is the same to the bit.
- A chorus clip edited by hand survives laying its block again.
- *Back to the block's groove* and its undo work.
- Everything undone back to the bit.
- The part round-trips through the file format.

## Amendment — the integrated review (round 46, `drum-song-2`, 2026-12-07)

The mid-round review found that laying a part saw only its own records, so it doubled drums
over anything else on the track. The rules are now these (`drumsong_lay.rs`,
`drumsong_records.rs`).

**Laying a slot**
- **A slot holds what is there.** Every clip on the track's playing lane that the lay does
  not take away stays exactly where it is. That covers a clip made by hand, a pasted one, the
  right half of a split, a block's clip edited by hand, a clip grown into its neighbour, and
  the clips a removed part left behind.
- New clips are laid only in the free time around those clips. Each window (groove or fill)
  is trimmed to the free spans, and its content offset follows, so the groove stays on the
  grid. A sliver under a sixteenth is not laid, and a crash is laid whole or not at all.
- What could not be laid is reported (`Plan::held`), and the interface says so.
- A crash after a fill gives way only to what the user made or edited (and to holes). It
  still goes over the next bar's groove, by design.

**Who owns a clip**
- **A laid clip the user deleted is a hand edit.** Its record stays as a *hole*, and its span
  is held. Only *Volver al groove del bloque* fills it again, either for the clip (its menu)
  or for the whole block (the settings' *Volver al groove del bloque (n editados)*, which also
  re-lays the block's clips edited by hand).
- **A clip belongs to the block of the section it lies in now**, by the section's current
  name. Laying that block takes away its unedited clips, even ones another block laid before
  the section was renamed.
- A section whose name has no block keeps its clips: nothing is taken away unless something
  is laid in its place.
- *Volver al groove del bloque* lays the block of the clip's section, never another block's
  part.

**Where a record lives**
- A record keeps its place **from its section's start** (`LaidClip::section`, `offset`), not
  as an absolute tick.
- A section dragged, or time inserted before it (ripple, ADR 0116), moves the section and its
  clips together, so the records follow without being rewritten.
- Time inserted *inside* a section moves the clips after the insertion point but not the
  section's start, so those clips read as edited by hand. That is what the edit did to them.

**Commands**
- **Renaming a section carries its blocks** (`drumsong::rename_section`): the section's
  rename and every part's change are one batch.
  - If the new name already has a block, the section joins it.
  - Otherwise, if the old block still plays under other sections, a copy of it (its groove,
    *Vary* and fills) takes the new name.
  - Otherwise the block itself is renamed.
  - The section's records follow it to the new block's name.
- **Removing a part takes its unedited clips with it** (`remove_command`, one batch). Clips
  edited by hand stay, as the user's own.
- **Removing a track takes its part with it**: the inverse is a batch that brings both back.
  `SetDrumPart` with no part is accepted for a track that is gone, so an older build's
  leftover can always be removed.

**Validation and naming**
- **Validation** (`DrumPart::refusal`, `SongBlock::refusal`) says *why* a part is refused,
  as a locale key that the interface shows; a lay is never refused silently. A groove or
  fill must be between a sixteenth and 64 bars long. A part keeps at most 20 000 records,
  and one lay may lay at most 20 000 clips.
- **A file is repaired on load** (`drumsong::repair`, from `cantus-project`'s load repairs):
  - parts of missing tracks are dropped, and so is a second part for the same track;
  - the parts are sorted;
  - each block a command would refuse is dropped on its own (no quadratic pass);
  - records are capped.
  So a crafted file never makes a lay hang.
- `lay_command` never returns an empty batch. It returns `None`, with the reason in the plan.
- **Names:** a block is matched to a section by the section's name trimmed, in lower case and
  cut to 80 characters, so a longer section name still finds its block. Laid clips are named
  by the caller (`Naming`): the interface uses the Grooves panel's localised clip names
  («Rock · …») and «Crash».

**One kit map** (`drumgroove_kit::for_track`) is used by the Grooves panel and song blocks
alike:
- Tympanum's kit if the track has one;
- else the track's (or its instrument's) drum names, when they name a kick or a snare;
- else General MIDI, with whatever roles the names do give on their own keys.

**In the interface**
- A block's settings close when their part or block is gone, and when another song comes in
  (they are keyed by the app's project epoch).
- The groove list scrolls inside the window.

**The tests:**
- `cantus-core` `drumsong_review_tests`, one per finding:
  - a part removed and made again;
  - a section renamed by a plain command;
  - a split clip put back;
  - a deleted clip as a hole;
  - ripple before a section;
  - a clip grown over a fill;
  - a long section name;
  - a deleted track's part and its undo;
  - a block carried through two renames;
  - a section with no block;
  - the caller's names;
  - one kit map;
  - a one-tick groove refused and repaired.
- The undo fuzz also lays *Remove the drum part* and checks that no part outlives its
  track.
- `cantus-project` `format`:
  - the v99 fixture carries a drum part (blocks, a fill with a crash, records) that loads
    and lays again identically;
  - a crafted file is repaired.
- `cantus-ui` `drum_song_e2e`:
  - the settings close with their part and with another song;
  - clip names in English and Spanish;
  - the panel and the blocks share one kit map;
  - a sixty-groove list scrolls.

## The owner's answers (2026-12-07)

D1 «Por pieza» by default, round 45's grid kept as the other choice · D2 A, the short mark ·
D3 folded on opening · D4 the drummer's order · D5 A2, the lane under the track · D6 kept and
marked «a mano» · D7 sections of one name share a block. All as built.
