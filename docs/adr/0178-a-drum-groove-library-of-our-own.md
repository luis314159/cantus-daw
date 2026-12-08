# ADR 0178 — A drum groove library of our own, and saved grooves

**Status:** Accepted; the owner chose §1's word on 2026-12-07 (round 46, the `grooves` builder) ·
**Date:** 2026-12-06 · **Builds on:** ADR 0069 (the timing feel called «Groove»), ADR 0037
(linked clips), ADR 0101 (presets heard before chosen), ADR 0124 (Tympanum's pieces and keys),
ADR 0172 (the drum grid), ADR 0030 and 0042 (content and its licences) · **Used by:** ADR 0179
(song blocks) · **Schema:** 98 reserved and not used (§8)

## Context

BACKLOG §6n items 49 and 50: Superior Drummer and EZdrummer ship libraries of grooves a user
browses by style, tempo and feel, hears through the kit at the song's tempo and drags in; the
owner asked for preset rhythms to paste and his own rhythms saved to repeat. Cantus had no
pattern library: `write_drum_pattern` (MCP) writes a grid an agent spells out, pattern mode
plays the channel rack's patterns, and linked clips repeat a block that edits in one place.

One name was taken. `Clip::groove` / `cantus_core::groove` (ADR 0069) is a **timing feel**
(Ableton's groove pool, the MPC's swing) and its controls already read «Groove» in both
languages. A user must never meet two different things under one word.

## Decisions

### 1. The word (open — the owner chooses)

| | Today | What would be built |
|---|---|---|
| **A (recommended)** | The timing feel reads «Groove» | The library is **Grooves** / **Grooves** (the word Superior Drummer, EZdrummer, BFD and every drummer use); the timing feel is relabelled **Swing** / **Swing** (FL's own word for it; its built-in choices are already «Swing 8» and «Swing 16»): about thirty strings in `areas/notefx.*` and the manual's page — no model, file or schema change |
| B | same | The library is **Beats** / **Ritmos**; the timing feel keeps «Groove». No rename; but «Beat» is also the snap unit and a quarter's name in English |
| C | same | The library is **Drum patterns** / **Patrones de batería**; the timing feel keeps «Groove». No rename; but «Pattern» is the channel rack's (FL's patterns, pattern mode) |

Internally the code says **drum groove** (`cantus_core::drumgroove*`, `DrumGroove`) whatever
the owner picks, so the two never share an identifier either.

### 2. A groove is kit-independent: rows are roles

A [`Hit`] names a **role** — the kick; the snare's centre, rimshot, cross-stick, flam, drag and
buzz; the hi-hat closed, half-open, open, by the foot and the foot splash; four toms by height;
two crashes, splash, china; the ride's bow, bell and crash; and a few hand percussions (clap,
cowbell, tambourine, shaker, güiro, congas, bongos, timbales, agogô, claves). 37 roles, each
with a stable text id (`snare.cross`, `hat.open`, `tom3`) written forever once shipped.

Placement maps roles to keys through a `KitMap`:
- **Tympanum**: its pieces by kind and articulations by id (ADR 0124) — the toms by size
  (rack before floor, smaller first), the crashes in the kit's order;
- **General MIDI** (every role has a key; GM2's shaker);
- **a track's own drum names** (a sampler's pads, a hosted instrument's map, ADR 0172's
  names), read in English and Spanish.

A role a kit lacks takes a **drummer's stand-in** (a half-open hat → open; tom 4 → tom 3; a
cowbell part on the ride's bell; the clave on a cross-stick; a china → the second crash), and
a flam or drag the kit has no key for is written as graces before the stroke (24 ticks each).
A role with no stand-in is left out and **said** (`Placed::missing`) — never silently doubled
onto another piece.

### 3. A hit keeps its grid place and its feel apart

`Hit { at, shift, velocity, role }`: `at` is where it is written on its grid (a 16th, a
triplet), `shift` how many ticks early or late the drummer plays it — the style's swing, a
laid-back snare, a human hand. What sounds is `at + shift`. *Vary* (ADR 0179) and the
validator read the grid; placement plays the time. A hit played before the groove's start (a
pushed downbeat) sounds on it; nothing sounds past its end.

### 4. Metadata, and the lookups song blocks need

`GrooveMeta { style, meter, feel, tempo, kind, intensity, tags }`: the style's id (its name is
`grooves.style.<id>`), the metre (`TimeSignature`), the feel (straight; swing on 8ths or 16ths,
50–75 % by ADR 0069's MPC rule; shuffle, written in triplets), the tempo range it is written
for, the section kind (intro, verse, pre-chorus, chorus, bridge, fill, ending), an intensity
1–5, and free tags (`ghost-notes`, `four-on-the-floor`, `double-kick` — the limb rule reads
that one). A groove lasts whole bars; a **fill** lasts a `FillLength` — a beat (the metre's
pulse: a dotted quarter in 6/8 and 12/8), half a bar (in 3/4 its last two beats; in 6/8 the
same as a beat), a bar, or two.

`GrooveLib` answers:
- `grooves_of(style, kind)` — the grooves (not fills) of a style and section kind, calmest
  first;
- `fills_of(style, meter, length_ticks)` — the fills of a style, metre and length;
- `get(id)`, `styles()`, `search(&Filter)` (style, metre, feel, kind, intensity, tempo, tags,
  words, *Mine*);
- `GrooveLib::builtin()` — Cantus's own, parsed once; `with(saved)` joins a user's.

`SectionKind::from_section_name` reads a song section's name («Coro», "Verse 2", «Puente»)
for the song blocks' first guess.

### 5. A text format a person reads and diffs

A drummer's tab: file defaults (`style`, `meter`, `feel`, `tempo`, `human`), then each groove
— `groove <id> <name>`, `kind`, `intensity`, `bars` or `length`, `tags`, and its rows:

```text
hat          |X-s-x-s-x-s-x-s-|X-s-x-s-x-s-x---|
hat.open     |----------------|--------------s-|
snare +4     |----X--g----X---|----X--g-g--X---|
kick         |x------x--x-----|x-------x-x-----|
hit 2:4:360 hat.open 77 -5
```

One segment a bar; its characters divide it evenly (16 sixteenths, 12 eighth triplets, 24,
32…). A step is a rest (`-` `.`) or a dynamic: `g` ghost 30, `s` soft 55, `m` 75, `x` 95,
`X` accent 115, `!` 127, `1`–`9`. A row may carry a shift (`snare +4`, laid back). `human
<ticks> <velocity>` is a seeded hand: each hit's deviation is a SplitMix64 hash of the
groove's id, its role and its place — the same text gives the same notes on every machine,
and two grooves differ. A **hit line** is one stroke exactly (what a played part saved as a
groove needs): grid place, velocity, shift, nothing added.

The writer writes a role as a grid row when it can be one exactly (no shift, glyph
velocities), else as hit lines, so `parse(write(g)) == g` for every groove (the test holds
it on the whole library).

**Words a person typed** — a name, a style, a tag — are written with `%`, `#`, control
characters, white space at a name's ends and any white space in a tag as `%XX` (each UTF-8
byte), and read back exactly: « #» in «Funk #2» is never taken for a comment (review r46
#6; the test round-trips every printable ASCII character, Unicode, tabs and line breaks).
**Every metre a project can hold** reads — a numerator 1–255, a denominator 1, 2, 4, 8, 16 or
32, what `SetTimeSignature` accepts (#7). Hostile lines are refused, never a panic nor a
wrapped number: a hit line's place is checked arithmetic, a shift's range never `abs()`, the
hits counted as they come (#11; a seeded fuzz of 4 000 made-up files holds it). Every built-in file starts with `# SPDX-License-Identifier:
CC0-1.0`; a saved groove's file does not — it is the user's.

### 6. The library is ours, CC0, in the repository

The built-in grooves are text files under `crates/cantus-core/grooves/`, one a style, written
for Cantus by its contributors and dedicated to the public domain — **never** copied or
transcribed from a commercial library (Superior Drummer, EZdrummer, Groove Monkee, BFD…), not
even to start from. They are kilobytes of text, like the presets: compiled in, not a download
(ADR 0030's packs are for audio). Free forever (`decision-packs-always-free`).

At least 20 styles, each with an intro, two verse grooves, a chorus, a bridge, an ending and
four fills or more (a beat, half a bar, a bar, two bars), played as a drummer plays: four
limbs, ghost notes, hi-hat dynamics, accents, a human hand within the style's feel.

### 7. The validator

`drumgroove_check` (the library's test, `tools/grooves/check.sh`): every file parses and
carries its CC0 line; one metre a style; metadata complete (name, style, intensity 1–5,
tags, a tempo range); a groove lasts whole bars and sounds inside itself; a fill is one of
the four lengths and strikes in its last pulse, leading into the bar; nothing doubled on one
piece; the style has the set a song needs; and **four limbs can play it at the top of its
tempo range** — a search over every way to give each stroke a hand or a foot (hands at least
48 ms apart, feet 80; a flam or a buzz takes both hands; the kick is the right foot's, the
left's too with `double-kick`; the hi-hat pedal the left foot's), on the groove looped twice,
on a fill with the crash and kick it lands on.

### 8. The panel, the preview, placing, saved grooves, MIDI, MCP

- **The Grooves panel** (`views::grooves*`, `Pane::Grooves`, at the left like the browser):
  reached by mouse from the sound browser's «Grooves» tab (it opens as a tab beside the
  browser), *View ▸ Panels ▸ Grooves* (the View menu's page of panels — on a Mac the menu bar's
  View has the same page as a submenu, from the one list `transport_menus::PANELS_PAGE`) and *Open Grooves* in a
  drum track's clip menu and the piano roll's; the search with *My grooves* and *Import a
  .mid* beside it; the foot's *Heard on* list (the selected drum track, any drum track, or a new
  Tympanum); filters by metre, feel, the
  song's tempo, section and intensity; the styles on their shelves, an open style listed by
  section, each groove a row with its button, name (the built-in ones named in both
  languages, `grooves.name.<style>_<id>`), length, tempo range, intensity and a thumbnail of
  its strokes. The owner's mock-up (`docs/round46/grooves/panel-125.png`) is what it follows.
- **The preview** renders the groove, repeated to about 16 s, on a worker through the
  chosen drum track's own chain (its kit, its inserts; every clip taken out, every other
  track muted, a freeze thawed, and **the mixer's mute and solo cleared on every strip** —
  a soloed strip elsewhere or the drum track's own strip muted never silence it) — on a new
  Tympanum when no drum track is chosen — and plays it through the audition voice (ADR
  0101's), again and again.
  - **One tempo** (review r46 A4): the render is at a constant tempo, **the song's at the
    playhead** (what the foot shows); the tempo track and the metre changes are taken out of
    the preview's project, and a pass is the render's own length in samples — the loop never
    cuts short nor drifts, whatever the tempo map. Following the tempo map was weighed and
    left: a groove previewed is heard as it would sound where it would be placed, not
    stretched across a ramp.
  - **It stops** on its button, the transport's Stop, Esc, the panel closing, another
    project (which also forgets the track it was heard on: ids start again), and when
    another audition takes the voice (A2).
  - **One owner of the audition voice** (`audition_voice::Voice`, A3): the sample browser,
    the preset auditions, the groove preview, the mastering A/B and the audio editor share
    the engine's one voice. Whoever starts takes it at the click (not when its render is
    ready: the newest wish wins), and the one that held it is told — its state stops, what it
    waited for is dropped, a loop is not played again. A stop silences the voice only for its
    holder; the browser's level is only the sample's.
- **Placing** writes notes, one undo step each: a clip on the drum track under a drop on the
  arrangement — on its row **or any of its lanes** (takes, automation, pitch, song blocks;
  review C1) — (on any other row, or under the last lane, a new Tympanum track in the same
  step); into the edited clip at the bar under a drop on the piano roll or the drum grid; at
  the playhead on a double-click. No project state is added: **schema 98 is not used**.
  - **A clip never grows into its neighbour** (C2): a clip that does not repeat grows to hold
    the groove only up to the next clip on its track; what does not fit is left out (never
    written past the clip's end) and said — «the groove's last 4 beats did not fit before the
    next clip». Offering to replace the neighbour was weighed and left: a drop must never
    remove a clip the user made, and the drop is one undo step either way.
- **Saved grooves**: *Save as groove…* in the piano roll's menu (the selected notes, or the
  clip's) and the clip's menu; `drumgroove_capture` reads the notes back (keys through the
  kit, the nearest 16th or triplet, the rest kept as the hit's shift); written to
  `data_dir()/grooves/<name>.groove` (the format above; read back by file name, never by the
  folder's order), listed under *My grooves* in every project; edit, export, show, delete.
  A save is written to a temporary file of its process's own, read back to prove it loads,
  then put in place without overwriting: a name another groove holds takes the next number
  (two Cantus windows saving one name at once each get a file — a hard link, or a name taken
  with `create_new`), and past 999 the save fails with its reason. A name Windows reserves
  («con», «nul», «COM1»…) gets `-groove` added. A file in the folder that does not read is
  **listed under *My grooves* with its reason**, never dropped without a word.
- **MIDI** (`cantus_project::midi::groove`): a `.mid` becomes a groove (the drum channel's
  notes, else every channel's; from the first note's bar; in any metre a project holds — one
  no project can hold, a 64th-note beat, is refused saying so); a groove becomes a type 0 file on
  channel 10 at 960 a quarter.
- **MCP**: `find_grooves` (read) and `place_groove` (one undo step, a new Tympanum track when
  none is named, repeated as asked).

## Consequences

- A groove plays on any drum track: Tympanum, Pulsus, a GM sampler, a hosted kit with names.
- Song blocks (ADR 0179) build on the lookups and on the roles (*Vary* thins hats and ghosts by
  role, keeps the backbeat by role and grid place).
- The word for the timing feel may change in the interface (option A); its model does not.

## What the tests hold

`drumgroove_tests.rs`: roles' ids unique and round-tripping; section kinds from English and
Spanish names; fill lengths in 4/4, 3/4, 6/8 and 12/8; ADR 0069's swing arithmetic; the
glyphs; the format reads grids, row shifts, swing and hit lines, and refuses each malformed
line with its line number; the human hand is seeded, bounded and differs between grooves;
write then read gives every built-in groove back exactly, and a saved one without a licence
line; GM maps every role and reads keys back; Tympanum's studio kit maps its articulations,
toms by height and stand-ins; a track's own names are read; placement writes each hit on its
key, ends a note before its key's next stroke, writes a flam's grace and reports a missing
role; the limb search (two hands and feet at once, three hands refused, a flam's two hands,
16th kicks with one foot and 32nds only with two, the double kick taking the hi-hat foot);
the validator catches three hands, a fill that stops early and missing metadata; **the whole
library passes the validator**; the lookups by style and kind and by metre and length; the
filter and the user's own. After the mid-round review: every typed character in names,
styles and tags reads back; every metre a project holds reads back (1 530 of them); hostile
lines and a seeded fuzz never panic or hang.

`cantus-ui`'s `grooves` tests: reserved names, a save never overwriting (999 taken), eight
saves of one name at once keeping eight files, unreadable files listed with their reasons, a
point on any lane being its track's. `grooves_e2e`: a clip stopping at its neighbour; the
preview at one tempo through a muted strip with another soloed; one owner of the audition
voice; Stop and another project stopping the preview. `grooves_reach` (the whole window):
the browser tab, *View ▸ Panels ▸* from the bar and from the minimal bar's ≡ key, a drop on a
drum track's automation lane, Esc and the panel closing stopping the preview.
`cantus-project`'s `midi_groove`: files written byte by byte from the SMF specification in
7/32, 3/1, 255/16, 5/8 and 1/2 import, save and read back; 13/64 is refused.

## The owner's answers (2026-12-07)

§1: **A**. The library is «Grooves». ADR 0069's timing feel is now called «Swing» in both
languages, in the interface (`locales/areas/notefx.*`) and in the manual's section (*Swing*).
No project changes: only words. G2: the panel as built.
