# Round 48 — the MOTOR phase

What the boards tagged MOTOR, now for real: per-step chance, repeat, pan and fine pitch; chord
names on clips; the drum grid's M and S as the row's own state; every kit in the rack. Two
builders, off `r48/integration`. `BUILDING.md`'s rules apply word for word (one cargo build at a
time: `export CANTUS_SLOTS=1; nice -n 15 bash tools/build/slot.sh cargo …`; jobs = 2; stop under
4 GB of free virtual memory, 10 GB free on C: or 8 GB on F:; rustfmt per file; commit often on
your branch, never push).

| | `motor` | `kits` |
|---|---|---|
| Worktree | `C:\projects\daw-r48\rack` | `C:\projects\daw-r48\arrange` |
| Branch | `r48/motor` | `r48/kits` |
| Target | `targets\rack` (warm) | `targets\arrange` (warm) |
| ADR | 0188 | 0189 |
| Schema | **104**, the bump and its fixture | 104 too: additive fields, no bump of its own |
| Owns | `cantus-core/src/model.rs` (`Note`), `snapshot.rs`, the engine's note path, `views/channel_rack_lane.rs`, the notch and the sub-blocks in `channel_rack_paint.rs` | `cantus-core/src/drumfeel.rs`, a new `chord_name.rs`, `views/drum_grid*.rs`, `views/channel_rack.rs` and `_rows.rs` (the kits' rows), `views/arrangement_calm*.rs` (the names) |

## `motor`: a step's chance, repeat, pan and fine pitch

1. **The model.** One field on `Note`: `step: Option<NoteStep>` (`Copy`, not written when `None`),
   with `chance` 0–100 (100), `repeat` 1–8 (1), `pan` −100…100 (0), `fine` −100…100 cents (0), and
   all at their defaults = `None`. A command sets it, with its exact inverse, over a selection in
   one undo step; arms in the undo fuzz; everything that copies, splits, glues, transposes, humanises
   or makes a note keeps it. Schema 104, a migration that writes nothing, `fixtures/v104`.
2. **Chance** is a pure function, as `drumfeel::humanise` is: of a seed, the note's voice tag, where
   it is heard **and which pass of a loop this is** (counted from the start of playing, 0 in an
   export), so that an export is bit-identical each time and equals playing from the top, and a
   looped pattern varies from pass to pass. A note that does not play sends no note-off either, and
   does not move a round robin's ordinal that the others count on. Say in the ADR what a play
   started mid-song does, and test it.
3. **Repeat** splits the note's length into equal strikes, when the song is compiled, before groove
   and humanise.
4. **Fine pitch** goes by the road per-note expression already has (ADR 0080), added to a bend
   drawn by hand. **Pan** goes to the voice at its start: Pulsus, Exemplar and Tympanum at least,
   CLAP's and VST3's pan expression where a hosted instrument takes it, and the other native
   instruments where the voice already has a pan. Null tests first: a song with no step is the same
   **to the bit**, in every instrument, on both the parallel and the serial path.
5. **The rack's lane** (board 6 v2, `desk-v2-ideas.md` RB1–RB2): «Probabilidad», «Repetición»,
   «Paneo» and «Tono fino» join «Velocidad» and «Liberación» in the lane's chooser. A choice the
   channel's instrument cannot play **is not offered** (no greyed word). Bars of 10 pt; a number only
   where it is not the default; pan and pitch from a centre line. The step shows its chance as the
   7-pt notch and its repeats as 2–4 sub-blocks with 1-pt gaps. No «REQUIERE MOTOR» anywhere.
   «Condiciones» and step locks are **not** in this round.
6. **The same property everywhere a note is edited:** the piano roll's lanes and the drum grid read
   and set it (the smallest honest form: the same four choices in their lane choosers), or the report
   says why not. MIDI export plays repeats and pitch as they are heard and leaves chance as 100 %
   with a warning if there is a place for one; DAWproject, the score and the MCP tools: keep it or
   say so.
7. An end-to-end test for each of the four: set in the rack as a user does, heard in the engine's
   output, undone, saved and loaded.

## `kits`: rows with their own M and S, every kit in the rack, chord names

1. **The drum grid's M and S are the row's own state**, beside its swing and humanise
   (`Project::drum_feel`'s `RowFeel`: `mute`, `solo`). Today M mutes each note: a note drawn later on
   a muted row sounds, and a solo loses what the user had muted by hand. New: a muted row stays
   silent whatever is drawn on it; a solo gives back what was muted; notes muted by hand stay so; M
   and S on a row are one undo step each; an old project opens as it sounded. Beware
   `RowFeel::is_default` and every place that drops a row at its defaults. The rack's pads have their
   own lamp: say in the ADR how the two compose, and make the same key mean the same thing.
2. **Every kit in the rack.** Two findings of `rack`'s: Tympanum is one melodic row, not a kit of
   pads; a sampler kit's pads show a lamp and a key that do nothing (`pad_controls` returns early
   unless the instrument is Pulsus). Both become a kit of pads that work: the lamp, the key, the
   steps, the number, «2 de 8». What an instrument cannot do is not drawn. The old look too.
3. **Chord names on clips** (`desk-v2-ideas.md` B6): a recogniser in core from notes to a symbol,
   spelled by `harmony_chord.rs` in the song's key, tested against chords written by hand (not only
   by our own speller): triads, sevenths, ninths, sus, 6, slash chords, inversions, rolled chords,
   a bass alone (no name), a melody (no names). Cached per clip; nothing computed at rest. Drawn at
   each change, 10 pt, secondary ink, only where each has 28 pt, else the key («La m»). Setting
   *Chord names on clips*: **on from 56-pt rows** (default) · off · always, with a live preview, in
   both languages, and the notes named as the user chose (`note_names.rs`).
4. An end-to-end test for each, and pictures in `docs/round48/kits/` in the three looks.

Both finish with `docs/round48/<name>.md`, an ADR, a «Ronda 48» item in `docs/beta-checklist.md` (in
Spanish, unticked) and a report: what is built, what ran and what did not, and what was found.
