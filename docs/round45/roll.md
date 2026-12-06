# Round 45 — `roll`: one piano roll that adapts to each instrument

ADRs 0170 (the playing profile) and 0171 (the techniques in the instruments); schema 91 (the
note's techniques) and 92 (a hosted instrument's technique map). Research:
`research/ui/playing-profile-verified.md`.

## What was built

**The model (ADR 0170).** A note holds its *techniques* (`Note::tech: Option<NoteTech>`): one
per exclusive group — eight: stroke, colour, harmonic, connection, pitch, bow start, bow part,
accent — its
direction (the bow's or the pick's) and its string. Ids are an open set (`TechId`): the MIDI 2.0
orchestral articulation profile's own codes (classification·subclass·variation, so a code *is*
the Note On attribute), a Cantus range for what the profile lacks (palm mute, dead note, bend,
slide, hammer-on, pull-off, the chop, the bow's start and part), and a track's own (a hosted
map's). Stored by name (`"tech": ["palm_mute", "bend=200", "dir.down", "string.6"]`).
`NoteTech` is `Copy` (36 bytes: one slot for each of the eight groups, the direction, the string) and rides in the snapshot to the instrument without allocating.
The seven articulations, the bow, its start and part and the string of rounds 42–43 are the
bowed and recorded-string profiles' techniques; `NoteTech::art()` is their exact typed view, so
every reader of articulations (Arcus, Exemplar's zones, MusicXML, the MCP server, DAWproject's
report) reads what it read before. `Command::SetNoteTech` (replacing `SetNoteArt`) and
`Command::SetTechMap`, each with its exact inverse and its undo-fuzz arm.

**The profiles.** Arcus is *bowed* (the seven, col legno battuto and tratto, the harmonic, the
bow's marks; a direction; four strings); Exemplar is *recorded strings* (zones with
articulations), *plucked* (zones on the built-in plucks, or its `profile` value) or *plain*;
Chorda the *piano* (its pedals stay controllers); Tympanum and Pulsus *drums* (key names: the
kit's pads, General MIDI's for Tympanum); the synths *plain*; a hosted instrument offers its
map. Copy and paste between instruments keeps what the target offers and reports the rest on
the status line.

**The instruments (ADR 0171).** `InstrumentUnit::note_tech` (default: the bowed view to
`note_art`, as before). Exemplar's plucked string plays palm mute, dead note, natural harmonic,
slide, bend (and the released bend), hammer-on and pull-off — a gated per-layer stage and the
layer's glide, its constants (`GuitK`) measured against recordings (*Tuning* below); Arcus plays the touched harmonic (the node a node: the bridge-to-node segment
bowed at `n·β`, no vibrato) and col legno (battuto: the stick's wood strikes at the bow point;
tratto: the wood drawn, under half the force, its scrape). A hosted instrument's map sends its
key-switch, CC or program change before a note, only when it changes.

**The piano roll.** The toolbar's *Technique* field (the brush: every note drawn or painted
takes it, and it stays chosen); **M** (palm mute) and **X** (dead note) held while drawing — the
roll takes the mixer's bare M only while the pointer is over its grid with a drawing tool, on an
instrument with a palm mute; the technique lane (the articulation lane, widened: every
technique's mark, and with a brush a drag paints it across the notes, one undo step); each
note's techniques as marks at its right end, or a corner in the technique's colour on a note too
small for them (never text); the *Strum* field (down, up, the spread, a rhythm strip of ↓ ↑ ✕
and rests filling the selection's span, one undo step).

**The technique map's editor** (`views/piano_roll_map.rs`). On a hosted instrument's track
the roll's toolbar has *Technique map* (beside `roll-views`' *Import Expression Map…*); it opens
a window drawn with the kit: a row for the note without a technique (the ordinario) and one per
mapped technique — the technique, what it sends (*Key*, *CC*, *Program*, a segmented choice),
its number and value (fields with ‹ ›, Shift an octave or ten), *Learn* and ✕. *Learn* arms the
row; the next key pressed (its key and velocity), controller moved (never a channel-mode
message) or program chosen on any MIDI port becomes its message — taken in the controllers'
frame before a mapping or a MIDI learn sees it — and the status line says what was learnt
(Esc or 15 s let go). *Add technique* lists every technique Cantus names that the map does not
map yet, by group; a switch hides the key-switch keys in the roll (the zone follows the keys).
**Every change is one undo step: the whole map through `SetTechMap`**; an empty map is no map.

## Tests

(Filled in below as they ran.)

## Verified only in emulation

- A hosted instrument's technique map: sent to the hosted unit in the engine's tests, never to a
  real key-switched library.
- The held keys (M, X) are read from egui's input in the view; the e2e test draws through the
  same function the view calls, not through a real mouse and keyboard.

## Left (the owner's)

- His ear and his hands on the listening page and the checklist (*Ronda 45 — el piano roll
  que se adapta*): whether the guitar's techniques and the strum sound as he means them, and
  whether writing them is faster than in Cubase or Logic.
- The design sheet `docs/round45/roll/`.
