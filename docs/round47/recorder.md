# Round 47 — `recorder`: a recorder on the strip (Memoria), FL's Edison and better

Branch `r47/recorder` · ADR 0182 · schema 102 (`fixtures/v102.cantus`) · locale area
`strip_recorder.*` · BACKLOG §6m item 48 · pictures in `docs/round47/recorder/`.

Its name is the owner's to choose (the integrator's page offers **Memoria** — recommended —
*Scriba* and *Testis*); it lives in one place, `strip_recorder.name` and
`picker.dev.recorder.name` in both locales, so it changes in one line each.

## What was built

**The unit** (`cantus-core/src/fx/strip_rec.rs`, `cantus-engine/src/fx/strip_rec*.rs`): an
insert in any slot of any strip or the master, as many as wanted, that copies what reaches
it into a lock-free ring built off the audio thread and passes the sound **untouched, to the
bit**. Always listening to the last 5 minutes (1–30), *Record* / *Stop* / *Arm* (starts at
the first sample past −40 dB), the song's clock kept with each frame so a take knows where
it was played — to the frame, as fractional ticks. Only the live engine gives a recorder
memory: a render, a freeze, a stem or an export never records (and, once answered *no*,
never asks again — the bug that hung `render()` at the checkpoint). Every recorder's memory
together is capped (2 GiB by default; Settings ▸ Cache ▸ *Recorders on the strip*, 64 MB –
16 GB, with *Default* and the memory held now).

**The takes** (schema 102): files in the project's audio pool, written by a writer thread,
listed in the effect (`EffectSpec::takes`); keep (the last 30 s, a selection of the buffer,
or a take recorded), trim, normalise, delete — one undo step each (`SetRecTakes`, in the
undo fuzz). A take being written is in the crash journal from its first frame; a kept one
asks for an autosave at once and leaves the journal when an autosave or save holds it; the
recovery offer brings it back onto its recorder, else onto a new track where it was played.

**The face** (`cantus-ui/src/views/strip_rec*.rs`, a unit face of its own: a counter
window's cyan beside the recording red): the state line with what the slot hears («Graba:
entrada + 2 efectos») and the memory line (this recorder's minutes and MB, all recorders'
total against the cap); the display (the buffer with the takes kept on it, or a take with
its trim handles, its selection and the playhead while it plays); the takes' tabs (click
to show, **drag onto a track's lane** to lay it there); three cards — *Record* (Arm level,
Record, Arm, Stop), *Listening* (Always on, Minutes, Keep last 30 s, Keep selection), *Take*
(Send as, Play, Loop, Normalise, Create…, To arrangement, Delete).

- **Play / Loop**: the take or its selection through the one audition voice, at its gain;
  the loop seamless. The key is lit while it plays; pressed again, it stops.
- **To arrangement**: where it was played (a take never on the clock: at the playhead), on a
  new track under the recorder's, in its colour, one undo step. *Through the strip* routes
  the new track's strip into the recorder's (a strip added if none is free); *Plain clip*
  goes to the master; *Auto* is *Through* when the recorder is first in the chain.
- **Create…**: a made clip (ADR 0180's `clip_make::made_clip`, the first riser preset) over
  the take or its selection, on a new track; the make panel opens on it.
- **MCP**: `list_strip_recorders`, `send_take_to_arrangement` (auto / through / plain, or
  `track_id` + `at` as a drag); the tools-list golden updated.

The integrator's three fixes at the checkpoint: the *Listening* card's toggle says *Always
on* / *Siempre activa* (no word twice); the default is 5 minutes and the pictures show it
(«Minutos 5», «Memoria 5 min · 110 MB»); the window's title says «Inserto 3» because that is
the shared `fx.frame.context` string every effect window uses in Spanish (`effects.es.txt`,
not this builder's) — «Inserción» appears only in automation and performance strings; the
integrator decides whether to change the shared one.

## Tests (Windows)

(filled at the end of the round's runs: see below)

## Verified only in emulation

- Every recording here came from the **fake interface** (`EngineHandle::attach_fake_input`)
  or a unit fed in a test: no microphone, no driver. The latency, the level and the names
  of a real interface, ASIO or WASAPI in duplex, are the owner's item in
  `docs/beta-checklist.md`, *Ronda 47 — el grabador en el canal*.
- The crash journal's way back was tested with files and a journal written by the code,
  not with a process killed mid-take.
- Play / Loop were heard by no one: the audition voice is the one the browser and the audio
  editor use, and the test checks what it is given, not a speaker.

## Left (owner only)

- The name (Memoria, Scriba, Testis).
- The *Ronda 47* checklist item: a real interface, a real crash, the ear on *Through the
  strip*.
