# ADR 0189 — A kit's rows in every room: their M and S, the rack's pads, and chord names on clips

**Status:** accepted (round 48, `kits`) · **Date:** 2026-12-11 · **Schema:** none of its own —
`RowFeel::mute` and `RowFeel::solo` are additive, absent when off · **Builds on:** ADR 0183 (the
drummer's feel), ADR 0185 (the drum grid), ADR 0186 (the calm arrangement), ADR 0187 (the calm
rack), ADR 0040 (note names) · **Supersedes:** ADR 0185's M and S, ADR 0187's *kits are Pulsus's*

## Context

Three gaps the round's first deliveries left:

1. **A grid row's M and S muted notes.** They wrote `muted` on each note of the row in the clip
   in front. A note drawn afterwards on a muted row sounded; another clip's did; a solo taken off
   un-muted what had been muted by hand.
2. **The rack folded only Pulsus.** A Tympanum or a sampled kit — the flagship drums — was one row
   of steps that all struck the same key, while the grid beside it showed twelve named rows.
3. **A clip of chords read as a block of notes.** The board's idea B6: the song's harmony on its
   clips, without opening them.

## Decision

### 1. A row's M and S are the row's (`cantus_core::drumfeel`)

`RowFeel { mute, solo }` live beside the row's swing and humanise, per track and key: the row is
muted in every clip of the track, whatever is drawn on it now or later. `silent_keys` is what
they come to, one bit a key:

- a muted row is silent; while any row is soloed, every row that is not is silent;
- S **adds** to the rows soloed already and M wins over S — exactly a track's;
- taking the last S off gives back what there was. Nothing was written over, so there is nothing
  to restore: a note muted by hand stays muted, through any number of solos.

`Snapshot::compile` leaves a silent key's notes and their expression out, as it does a muted
note; the DAWproject writer, which reads notes itself, does too. With no row muted or soloed the
mask is 0 and no event moves, to the bit.

*Only on a kit.* A track's feel outlives its instrument; a drum part sent to a piano is not left
with eleven silent keys nobody can find. `drumfeel::is_kit` is one answer for both.

*Old projects* open as they sounded: the notes round 47's M muted are muted notes, shown so, and
un-muted like any other. `RowFeel::is_default` counts M and S, so no sweep of straight rows drops
them, and *Reset the row* (`stilled`) keeps them: it resets how the row is played.

*What is played by hand sounds.* M and S are what the song plays; a pad struck live is heard.

### 2. One state, several keys

A Pulsus pad already had its own *muted* — the lamp of the rack, the key on its face. A second
mute in the feel would have let a pad be off with its lamp on. So:

| | M | S |
|---|---|---|
| a Pulsus pad's row | the pad's own `muted` | the feel's |
| any other kit's row | the feel's | the feel's |

The grid's M, the rack's lamp and Pulsus's face turn the same thing, and each shows what the
others did. A feel mute on a Pulsus key (MCP's `set_drum_feel` can write one) is heard, and
un-muting the row clears both.

A **lamp** says whether the row is heard, so clicking it is `toggle_heard`: a sounding row is
muted; a silent one is heard — un-muted and, where another row's solo keeps it out, soloed with
it. Right-click on a pad's lamp is its S. Each is one undo step.

### 3. Every kit in the rack

What the piano roll calls a kit, the rack does (`axis.pads()`): Pulsus, Tympanum, a sampled kit, a
hosted one whose keys the user named. Its rows are the grid's — same order, same names, same rows
added by hand — plus any the row's M or S is on, so no silent row is out of sight. A pad has:

- its **lamp** and, by it, M and S (§2);
- its **name**, on the grid's: a click picks it in the grid and strikes it;
- its **steps**, writing its key with the settings of the pattern's, and its lane (Alt+click);
- **«2 of 8»** on the kit's folded row: the pads that play in this pattern, of those it has.

What the instrument cannot do is not drawn: a Tympanum pad has no knobs and no mixer number (its
pieces are mixed inside it), and only a Pulsus pad is renamed here. Both looks: Classic gains the
rows, in its own drawing; on a song with none of these kits it paints what it painted.

### 4. Chord names on clips

`cantus_core::chord_name` reads a clip's notes into symbols (`Am7`, `Eb/G`), each where the
harmony changes: notes struck together or rolled, with whatever is held under them; a melody over
a held chord keeps its name, a bass that moves under it is a change. A line of single notes has
none. It is spelled in the song's key, and is the inverse of `harmony::parse_chord`: what it
writes, that reads, to the same notes — which is what its tests ask, over every kind and root.

On the clip: 10 pt, secondary ink, at each change, in the notation the user chose (letters or
solfège). **A name that would sit closer than 28 pt to the next** — by the clip as it is drawn —
**and the clip says its key instead** («La m»), or nothing when the song has none.

`arrange.chords` — *Chord names on clips*: **From 56-pt rows** (the default), **Off**,
**Always** (in a lower row, in its strip after the clip's name). Settings ▸ Appearance shows it on
its live example. Not on a kit's clips, nor a take lane's.

*Nothing at rest.* A clip's chords are found once per content of it and placed once per width;
a frame that draws them asks a table. A clip off the screen asks nothing.

## Consequences

- A round-47 song's silent rows become muted notes on M-less rows. That is how it sounded.
- The rack of a Tympanum song is taller. Its kit folds as Pulsus's does.
- `note_expr::compile_track` takes the silent keys.

## What the tests hold

| | |
|---|---|
| a muted row is silent whatever is drawn on it, in every clip; off, not one event differs | `drumfeel_tests` |
| a solo gives back what was muted, and a hand-muted note stays so | `drumfeel_tests`, `tests/drum_look.rs` |
| M, S and the lamp: one undo step each, exact inverse | `undo_invariants`, `drum_look.rs`, `rack_look.rs` |
| an older file opens with none, a new one keeps them | `cantus-project/tests/schema_r47_repair.rs` |
| the engine and a rendered file are silent | `drum_look.rs` |
| each kind of kit: its rows, lamp, key, steps and count, by the mouse | `rack_look.rs` |
| every symbol written parses to the notes it was read from | `chord_name_tests` |
| a clip says its chords, or its key, or nothing, by the room and the setting | `arrangement_chords_tests`, `arrange_look_e2e.rs` |
