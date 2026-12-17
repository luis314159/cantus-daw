# ADR 0191 — The notes of one track play another

**Status:** Accepted (round 50; the owner approved the boards on 2026-12-16) · **Date:**
2026-12-16 · **Builds on:** ADR 0022 (notes into effects, by outbox), ADR 0031 (the engine as a
graph), ADR 0064 (freezing), ADR 0068 (controllers), ADR 0069 (note effects), ADR 0080 (per-note
expression), ADR 0107 (parts given when used), ADR 0154 (an instrument's sidechain) ·
**Schema:** 105

## Context

A user asked for what every other workstation has: the notes of one track playing another, to
layer instruments from one keyboard part, and to play one instrument with the notes a plug-in on
another track generates. Until now a track's notes reached its own instrument and the inserts that
hear a track (ADR 0022). To double a part, the track was duplicated and every later edit made
twice. What a hosted plug-in sends out as notes was thrown away.

Three ways were looked at: a **send** on the source (Live's *MIDI To*, Logic's external
instrument), a **receive** on the destination (Live's *MIDI From*, Bitwig's note receiver), and a
**layer container** inside one track (Bitwig, Ableton racks). The receive was chosen: a layer is
something a track *is*, seen and changed where that track is, and one source can feed any number
of tracks with no list to keep on it. The container is a different feature (one strip, one
fader); this one gives each layer its own strip.

## Decision

- **The model.** `Track::notes_from: Option<NotesFrom>` (schema 105; absent — every older track —
  plays its own notes): the source track, where its notes are taken (`NoteTap`) and a
  transposition of ±48 semitones (a note that leaves the keyboard is not played). One source a
  track; what it takes **joins** the track's own notes and goes through its own note effects.
  - `Written`: before the source's note effects.
  - `Played`, the default: after them — an arpeggio's steps, a chord's notes.
  - `Generated`: what the source's hosted plug-in sends out. A source with no hosted plug-in
    gives `Played`, so swapping an instrument never silences a layer.
- **The command.** `SetTrackNotesFrom { track, from }`, its inverse the one before. Refused: a
  track that is not there, itself, one that takes this track's notes through any number of
  tracks (`CommandError::NotesCycle`), and — since an instrument may be keyed from a strip (ADR
  0154) and so run after it — an order that would close a loop through the strips. Every later
  route is checked by the same walk (`Project::downstream` follows the notes too). Removing the
  source lets its followers go in the same step; undo brings both back. A file edited by hand is
  repaired on opening.
- **Mute is the instrument's.** A muted source, or one a solo silences, still gives its notes, as
  it does to the inserts that hear it: a track can be only a source. Silencing a layered sound
  whole is a group's work.
- **The engine.** A track whose notes are taken keeps a **feed**: what it was given and what it
  played, each with the engine's sample, the song's position and where it was taken. The plan
  runs a follower after its source (and the source after its key's strip), so in one pass, on
  any number of threads, the follower finds the feed complete and plays each note **on the same
  sample** as its source, at every block size, live and offline alike. Clips, the keyboard,
  the sustain pedal, the wheel, bends, pressure and per-note expression all go through it. The
  feed is fixed memory, given to a track while something follows it (as ADR 0107's parts) and
  emptied of what was played once every pass is done; a full one drops and counts (`dropped_events`). A song with
  no follower holds none, compiles the same plan and plays the same samples.
- **Everything that ends a note reaches its followers**: a note cut behind the playhead, an
  instrument swapped under an arpeggio, a seek, a stop. A controller and a curve that meet on one
  sample are told in the order they were played.
- **A follower's voices are its own.** Taken notes carry a tag of their own, so a track's own note
  at the same key is another voice. When the source, the tap or the transposition changes, the
  track gives back **what it took and only that**: the notes it was given end, the pedal and the
  wheels it was given rest, and its own go on. When it begins to take notes, what it held from the
  keyboard is let go, for the keys reach it by another way from then on.
- **The keyboard plays a track once.** When the live track and the tracks armed beside it follow
  one another, the ones below hear the keys from the one above, not twice.
- **Recording.** An armed track that takes notes records **what it receives** — before its own
  note effects, where the source played it — and no second copy of the keyboard that plays its
  source. The take holds its notes and controllers, with the controllers already in force when it
  began, and the track then **lets go of its source in the same undo step**: the notes are its own,
  and would sound twice. A recording that kept no note lets nothing go (a punch that nothing played
  into).
  - The engine renders ahead of what is heard, so each note it reports says **the lap it was played
    in**: a loop's takes each hold their own, also the notes of the seam. Laps merged into one clip
    (*Overdub*, or a loop with its takes off) hold the song's notes once, and the keys of every lap.
  - Into a session slot it does the same, its first beat included; from the end of the recording the
    layer plays its own clip and no longer its source, once each (`TrackSnapshot::notes_until`).
  - Per-note curves are kept by *Write*, not by a recording. *Write the notes it receives* makes the
    same clips at once, without playing: what plays **in the arrangement**. Session clips play when
    they are launched; they are recorded, not written, and the status line says so.
- **Hosted plug-ins' notes.** CLAP's output notes (its note events and plain MIDI) and VST3's
  output events are read after each call and handed over with their offsets, through
  `InstrumentUnit::note_outs`. A source taken at `Generated` must run: it is not frozen on its
  own (`CannotFreeze::NotesGenerated`), and while a strip's render plays in its place the
  engine keeps it running.
- **Freezing** (ADR 0064). A follower's render holds its sources' notes: they are part of its key
  and cannot be edited while it is frozen. Their level, balance, mute, solo and strip are not
  (`Region::notes`). A source that would rest runs for its notes.
- **Modulators** that follow a track's notes hear the ones it takes.
- **Bouncing** a track that takes notes — or a strip with such tracks in it — writes them into it
  first, a step of its own: the audio holds them and nothing of them goes on sounding under it.
  The render then hears the notes and not their source, which may be armed. With nothing to write,
  the track's own part is bounced as any other's. A source something still follows is muted, never
  removed, and a stretch of it is not bounced (its clips would be muted). A take exploded to a track
  of its own takes nobody's notes.
- **Files with no place for the link** — MIDI as played, DAWproject — get the notes written into
  the track. What a plug-in generates cannot be, and DAWproject's report says so. A track
  template keeps its instrument and not whose notes it took.
- **For an agent**: `set_track`'s `notes_from_track_id`, `notes_from_tap` and
  `notes_from_transpose`, shown by the track's entry.
- **In the interface**: a row *Notes from* in the inspector's instrument section with the tap and
  the transposition below it, a blue note with the source's name in the track's header that opens
  the same menu, and *Add a layer…* in the track's menu: choose an instrument, and a track is
  made below that already takes the notes — one undo step.

## Consequences

- The plan's nodes are no longer "the tracks in order": a follower comes after its source. Sums
  are still made in the canonical order (ADR 0031 §1.3), so nothing heard depends on it.
- An insert that hears a track (ADR 0022) was given its edge by the track's number, not by its
  node: wrong since ADR 0154 whenever another track was keyed. Found here and corrected. The strips'
  order prefers that the track's strip comes first when the track waits for a key; where that would
  close a loop, the order of the sound wins (`Project::strip_order`).
- A pad's or an instrument's own output into the key of a track above it would close a loop through
  the notes: refused, like every other route (`check_own_output`).
- A technique (ADR 0170) travels with the note; an instrument that has no such technique ignores
  it, as it does one of its own.
- What a plug-in generates cannot be written without playing: *Write the notes it receives* says
  so and offers recording.

## What the tests hold

`cantus-core/tests/notes_from.rs` (refusals, removal, order, modulators, freezing) and its own
fuzz in `undo_invariants.rs`; `cantus-engine/tests/notes_from.rs` (a follower equals the same
notes written in it, to the bit, at several block sizes, serial and parallel, live and offline;
pedal, bend and expression; the keyboard; loops, stops and seeks leave nothing hanging; nothing
allocates; `notes_from/held.rs`: what is held when a link begins, ends or is cut); `cantus-host` (notes out of plug-ins, against the formats' published layouts);
`cantus-ui/tests/notes_from_e2e.rs` (through `CantusApp::assemble`: the menu, the layer, the
recording, the mark), `notes_from_record_e2e.rs` (loops, merged laps, a punch and a slot, with a
latency in the mix) and `notes_from_review_e2e.rs` (bounces, and the mark as part of its header);
`cantus-ai/tests/tools_notes_from.rs`.
