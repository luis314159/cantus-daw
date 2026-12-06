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
small for them (never text); the *Strum* field (down, up, the spread, a rhythm strip of ↓ ↑ ×
and rests filling the selection's span, one undo step).

**The technique map's editor** (`views/piano_roll_map.rs`). On a hosted instrument's track
the roll's toolbar has *Technique map* (beside `roll-views`' *Import Expression Map…*); it opens
a window drawn with the kit: a row for the note without a technique (the ordinario) and one per
mapped technique — the technique, what it sends (*Key*, *CC*, *Program*, a segmented choice),
its number and value (fields with ‹ ›, Shift an octave or ten), *Learn* and a × (remove). *Learn* arms the
row; the next key pressed (its key and velocity), controller moved (never a channel-mode
message) or program chosen on any MIDI port becomes its message — taken in the controllers'
frame before a mapping or a MIDI learn sees it — and the status line says what was learnt
(Esc or 15 s let go). *Add technique* lists every technique Cantus names that the map does not
map yet, by group; a switch hides the key-switch keys in the roll (the zone follows the keys).
**Every change is one undo step: the whole map through `SetTechMap`**; an empty map is no map.

## Tuning against the recordings

`tools/roll/listen.sh` renders each technique after the plain note it changes (Exemplar's nylon
preset, Arcus's violin); `tools/roll/measure.py` measures ours and a recording, each against its
own plain note, so the instruments' colours cancel: **brightness** (the first difference's
energy share over the first 100 ms), **decay** (dB from the first 50 ms to 0.4–0.5 s) and
**periodicity** (the normalised autocorrelation at the note's period over the first 30 ms). The
recordings (`F:\projects\cantus-refs\roll\SOURCES.md`) are Freesound previews (MP3) and one
Commons file; the guitar harmonic's figure is octave-corrected (the recorded 12th-fret harmonic
sounds an octave over its open string: ÷4).

| Sound | Target (recording) | T11 | T12 | Final (T13) | Tolerance |
|---|---|---|---|---|---|
| Palm mute, brightness | 0.30 | 0.17 | 0.21 | **0.30** | ±15 % |
| Dead note, brightness | 1.44 | 2.45 | 1.51 | **1.51** | ±15 % |
| Dead note, periodicity | none (open 0.98) | 0.09 | 0.10 | **0.10** | ≤ 0.2 |
| Guitar harmonic, brightness | 1.40 | 0.43 | 1.00 | **1.37** | ±15 % |
| Guitar harmonic, decay | −9.2 dB | +1.7 | −8.8 | **−9.1** | ±1.5 dB |
| Violin harmonic, brightness | 1.03 | 3.92 | 3.27 | **1.03** | ±15 % |
| Violin harmonic, periodicity | near arco's (0.82) | 0.45 | 0.10 | **0.89** | ≥ arco's − 0.1 |

Judged over time too, not one window: the violin harmonic from 0.1 s on was always periodic
(0.99) and arco-bright; **its whole fault was its attack** — Arcus computed the attack's force
from the stopped string's bowing and applied the touch only from the first step, so the touched
string was attacked far over its region (3.3 times as bright, periodicity 0.10, for 100 ms).
The attack is now the touched bowing's; the T12 "light bow" (the force at 0.4 of its place) only
hid that and went back to 1.0; the bow sits at `β·n^0.8` (a little nearer the bridge than
`n·β`, as a harmonic is drawn). The guitar's palm mute corner went to 13 × f0; its harmonic got a
tilt (0.85 of what lies under twice its pitch taken out) and τ 0.5 s. Spectrograms over the
whole notes and the part (`guitar-part.wav`) were looked at: the palm mute's upper partials die
first, the dead note is a short burst with no ringing partial, the harmonics have no pick
transient and the violin's no vibrato. **I cannot hear**: the owner's ear is the judge
(the listening page).

The constants are `GuitK` and `HarmK`, each tied to its measurement in a comment; a build with
`cantus-dsp`'s `tune` feature reads `CANTUS_GUIT` / `CANTUS_ARCH` over them, so a round tries
values without rebuilding (`cargo build --release -p cantus-ui --example roll_listen --features
cantus-dsp/tune`, then the example with the variables set; never a distributed build).

## The integrated review's DSP items (round 45, `review-roll-1.md`)

Each with a test that failed first: **A-M3** — a connected note ends the note on its own string
(`Pluck::string`, from the note's), else the nearest under a hammer-on, over a pull-off, at a
slide's start; never one starting with it (a double stop) — it used to end the latest note
sounding (a hammer-on on string 3 after a strum killed string 1); **A-M4** — a slur on Arcus
takes the new note's harmonic and wood and leaves the old one's (a slurred harmonic wavered
20.1 cents, now 2.4; a plain slur is unchanged); **A-L1** — release samples run none of the
attack's techniques; **A-L2** — slides and bends held to two octaves in the DSP (an absurd slide
overflowed the sample reader's position). ADR 0171's junction text was corrected to what
`Bowing::touched` does (the harmonic settles without one, measured above).

## Tests

Run on Windows in this session (round 45's second `roll` session; no whole-workspace suite, no
WSL check — the integrator's):

| Where | Tests | Result |
|---|---|---|
| `cantus-dsp` lib, whole (Arcus's and Exemplar's nulls among them) | 1 582 | green (122 ignored, as before) |
| — of them the techniques': `exemplar::art_pluck_tests` 12, `arcus::tests_r45` 5 | 17 | green; 6 of them written failing first (review A-M3 ×3, A-M4, A-L1, A-L2) |
| `cantus-engine` goldens: `null_tests` 7, `inst_pulsus` 26, `send_tap` 7 | 40 | green — **no golden moved, `DSP_VERSION` unchanged** |
| `cantus-engine`: `tech_map` 2, `rt_memory` 68 | 70 | green |
| `cantus-ui`: `roll_techniques_e2e` (the guitar part, the violin part, the strum tool, **the map's editor through `CantusApp::assemble`**) | 4 | green |
| `cantus-ui`: `kit_lint` 4; the lib's `i18n::` and `piano_roll` tests | 4 + 16 | green |
| `cargo clippy -p cantus-dsp -p cantus-engine -p cantus-ui --all-targets`, `-D warnings` | — | clean; `rustfmt --check` clean on every file touched |

Every note without techniques plays to the bit as before (Exemplar at block sizes 64, 37 and
512; Arcus at 256 and 61); the techniques' tests are tied to the recordings' measures and say so.

## The design sheet

`docs/round45/roll/`: 40 shots by `cargo run -p cantus-ui --example shoot_roll -- docs/round45/roll`
— the guitar and the violin parts near and far, and the hosted library's **technique map window**
(near; a row listening), each in Night and Paper, English and Spanish, at 100 and 125 %. Looked
at at real size: nothing crosses, cuts or collides (the map's kind column was widened for
*Programa*; its remove key is drawn, the faces having no ✕ — the strum strip's chuck is × for the
same reason). Measured (`tools/roll/contrast.py`, the lane's marks on their ground, the 90th
percentile of each mark's body): guitar 4.51:1 at weakest (Night) and 4.62:1 (Paper), violin
6.00:1 and 6.29:1 — every mark over 3:1. The map's shots: the lane under the dialog's scrim is
dimmed on purpose (not for reading); in the window, every word's ink measured against the
surface it sits on is at least 4.5:1 once the lead and the column heads were given full ink
(text_dim on the dialog's sheet read 4.1:1 in Night at 100 %). The kit's own secondary key in
Paper keeps its approved white-on-white outline (1.9:1; its word is what reads). A one-pixel speck
inside the window in every map shot (at the same place in every theme and language) is the CPU
rasteriser's, not the window's: nothing is drawn over the sheet there.

## Verified only in emulation

- A hosted instrument's technique map: sent to the hosted unit in the engine's tests (a
  key-switched Exemplar stands in for a library), never to a real key-switched library; its
  editor's *Learn* fed with MIDI messages built in the test, through the controllers' frame a
  real port's messages take, not from a keyboard.
- The held keys (M, X) are read from egui's input in the view; the e2e test draws through the
  same function the view calls, not through a real mouse and keyboard.
- The references are Freesound previews (MP3, ~180 kbps); the Strat palm-mute pair's mute type
  is unverified (palm or fretting hand), so its decay (+12.8 dB, a clipped short file) is not a
  target — only its brightness is used.
- The Commons violin file (CC BY 2.5, outside ADR 0042) is used only on this machine: it is in no
  repository file of this branch and on no published page (`SOURCES.md` says so).

## Left (the owner's)

- His ear and his hands on the listening page `F:\projects\cantus-work\listen\r45-roll\index.html`
  and the checklist (*Ronda 45 — el piano roll que se adapta*): whether the guitar's techniques,
  the strum and the violin's harmonic sound as he means them, and whether writing them is faster
  than in Cubase or Logic.
- A real key-switched library through the map's editor (checklist).
- The design sheet `docs/round45/roll/` (now with the map's window).
