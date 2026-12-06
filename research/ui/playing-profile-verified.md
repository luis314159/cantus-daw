# An instrument's playing profile: what the industry does, verified

Research for round 45 (piano roll): how Cubase, Logic, Studio One, Reaticulate, Spitfire UACC and
the MIDI 2.0 Note-On Orchestral Articulation Profile name, combine, show and send playing
techniques — and what Cantus should copy. Gathered 2026-12-05.

**How to read this file.** Every claim is marked **verified** (source URL, with section / table /
page where there is one) or **not verified** (what could not be reached, and why). Nothing in a
table below was filled from memory. Where a page was read through a summarising fetch rather than
as raw text, it says so. Downloads used (outside the worktree): `F:\projects\daw-r45\downloads\roll\`
(`M2-123-UM.pdf`, `M2-104-UM_v1-1-1.pdf`, `csp.pdf`, `img\fig1.png`, `img\fig2.png`).

---

## 1. MIDI 2.0 Note-On Orchestral Articulation Profile (M2-123-UM v1.0)

**Source — verified.** The full published document is public on AMEI's GitHub Pages:
<https://amei-music.github.io/midi2.0-docs/amei-pdf/M2-123-UM_v1-0_Note-On_Orchestral_Articulation_Profile.pdf>
(downloaded, starts with `%PDF-1.7`, 48 pages). Title page: "MIDI-CI Profile for Note On Selection
of Orchestral Articulation", MIDI Association Document M2-123-UM, Version 1.0, draft 2024-03-28,
published 2024-04-05, by The MIDI Association and AMEI. I did not try midi.org's own copy (midi.org
specs usually need a free login — **not verified** for this one; not needed, AMEI's copy is the
same document number and version).

Page numbers below are the printed page numbers. **Caveat, verified:** the table of contents
numbers tables one higher than the captions in the body (the TOC still counts a draft "Document
Change History" table, shown as "Error! Bookmark not defined."). I cite the **body captions**.

### 1.1 Identity — verified (§3, p. 13, body Table 4)

- Single Channel Profile (§3.1).
- Profile ID bytes: `0x7E` (standard defined profile), `0x21` (Note On Orchestral Articulation
  Profile bank), `0x01` (profile number), `0x01` (version 1.0), `0x01` (level 1).

### 1.2 The Note On layout — verified (§4.1, p. 14, Figure 1; Tables 5–6, pp. 14–15)

Figure 1 is a vector drawing with no extractable text; I rendered it from the PDF's own paths
(`img\fig1.png`) and measured the bit cells (each cell is 1 bit, 32 per row):

```
word 0: mt=4 (4) | group (4) | opcode 1001 (4) | channel (4) | r (1) note number (7) | attribute type (8)
word 1: velocity (16) | subclass (4) | variation (4) | dir (2) | reserved (2) | rrr (1) | string (3)
                        \______________ 16-bit Attribute Data, MSB first ______________/
```

So the **16-bit Attribute Data** is: bits 15–12 **Subclass**, 11–8 **Variation**, 7–6
**Direction**, 5–4 reserved, 3 **Reset Round Robin**, 2–0 **String Assignment**. The
**Attribute Type** byte carries the **Classification** (`0x10`–`0x1F`).

- Classification shown to users as "Attribute Classifications 1 to 16"; Subclass as "Articulation
  Subclasses 1 to 16"; Variation as "Articulation Subclass Variations 1 to 16" (§4.1 text).
- Up to 16 Variations per Subclass ("multiple sounds that fit into this Subclass"); the normal
  articulation of `0x10` spans Subclasses 0x0 and 0x1 so it gets 32 Variations (§4.1).
- **Direction** (Table 5): `0` receiver decides; `1` down stroke / right-hand pizzicato /
  right-hand strike; `2` up stroke / left-hand pizzicato / left-hand strike; `3` reserved.
- **Reset Round Robin**: the note plays the first round-robin sound and restarts the cycle.
- **String Assignment** (Table 6): `0` none (receiver decides); `1` first, highest string (E on
  guitar, E on violin) … `6` sixth string (E on guitar); `7` other string. For non-string
  instruments 1–7 "may be used to indicate alternate fingering or any other variation". The note
  says per-string-channel MIDI guitars might not use it.
- **Note Off** (§7.1, p. 28, Figure 2 rendered as `img\fig2.png`): same word 0 with opcode
  `1000`; word 1 = release velocity (16) | subclass (4) | variation (4) | reserved (5) | string (3).
  Note Off Attribute Type (Table 16): `0x00` none, `0x01` manufacturer specific, `0x10` profile
  endings. Note Off Subclass (Table 17): `0x0` no note-off sample, `0x1` soft ending, `0x2` hard
  ending, `0x3` pitch rise ("doit"), `0x4` pitch fall, `0x5`–`F` reserved. Release velocity sets
  release time: `0x0000` longest, `0x8000` default (senders that cannot vary it shall send
  `0x8000`), `0xFFFF` immediate (p. 29).

### 1.3 Semantics: per note, never "from here on" — verified (§5.1, p. 16)

"A Note does not inherit an articulation from prior Notes. Therefore, while the Profile is active,
a Sender should send Note On Orchestral Articulation Attribute data in every note. In many cases
the Sender is a DAW, so the DAW should put Attribute data in every note sent." A note with no
articulation may be sent with Attribute Type `0x00`; any type outside `0x10`–`0x1F` lets the
receiver decide. Goal 4 (§2.2, p. 12, "Atomic Message"): the articulation stays attached to the
note when it is moved or transposed.

**Combined articulations — verified by absence.** The Note On carries exactly **one**
Classification + Subclass (+ Variation). The document has no rule or field for stacking two
articulations on one note (searched the full text for combin/layer/simultan: only "layering
sounds from … libraries" in §2.1). What it offers instead:

- some combinations are **named Subclasses**: e.g. `0x12/0x1` "Growl / Razz" lists "Strings: Sul
  Ponticello Fast Tremolo"; `0x12/0x2` "Other Coloristic Tremolo" lists "Strings: Con Sordino
  Tremolo"; `0x11/0x3` "Accented Staccato"; `0x10/0x8`–`0x9` senza/con vibrato variants;
- orthogonal **fields**: Direction, String, Round-Robin reset (§4.1);
- orthogonal **controllers** (§8, pp. 30–32): Orchestral **Mute Type** (Registered Controller
  `0x20/0x22`, 32 sub-ranges: none, straight/standard, practice, cup, three Harmon positions,
  plunger, bucket, mica, solotone, whisper, hat, hand, stopped, into the stand, reserved,
  6 manufacturer-specific — Table 19); Orchestral **Mute Amount** (RC `0x20/0x23`, 0 open …
  `0xFFFFFFFF` fully muted, default fully muted); **Playing Position** (Registered **Per-Note**
  Controller `0x0C`, Table 20): `0x00000000` at the bridge / drum centre, `0x80000000` normal
  (default), `0xFFFFFFFF` at the nut / rim; "Sul Ponticello might typically be in the range of
  0x00000000 to 0x10000000" (p. 32).

So **con sordino is a controller state** (mute type), **sul ponticello / sul tasto are a
per-note continuous position**, not articulation codes.

### 1.4 Classifications (Attribute Type) — verified (§5.1, p. 16, body Table 7)

| Attr. type | User number | Classification |
|---|---|---|
| `0x00` | — | No attribute data |
| `0x10` | 1 | Core Sounds — Sustains and Strikes |
| `0x11` | 2 | Staccatos and Shorts |
| `0x12` | 3 | Same Note Trills/Repeats |
| `0x13` | 4 | Intervallic Trills |
| `0x14` | 5 | Additional Colors — Sustained |
| `0x15` | 6 | Pitch and Dynamic Gestures |
| `0x16` | 7 | Scales, Runs, and Arpeggios |
| `0x17` | 8 | Effects and Noises |
| `0x18`–`0x19` | 9–10 | Reserved — shall not be used |
| `0x1A`–`0x1F` | 11–16 | Custom, library- or device-specific (§5.2.10: manufacturer indexes the Subclass freely; Variation/Direction/RR/String keep their meaning) |

**Eight classifications vs. "eight instrument categories" — verified discrepancy.** The
executive summary (§2.1, p. 11) says the profile "supports articulation equivalence across eight
instrument categories", but Appendix A's Table 26 (p. 38) lists **nine** instrument types:
Str Strings, Ww Woodwinds, Brs Brass, NoP Non-Pitched Percussion, TuP Tuned Percussion, Gui
Guitar / Plucked, Hrp Harp, Kbd Keyboard / Organ, Chr Choir / Vocals. What is eight is the number
of defined **classifications** (`0x10`–`0x17`). Appendix A is explicitly non-normative ("Nothing
described in this appendix is mandatory", p. 38). The applicability dots of Tables 28–35 did not
survive text extraction reliably, so I do not reproduce which instrument gets which dot.

Fallback (§6.1, p. 27, verified): missing Variation → another Variation of the same Subclass;
missing Subclass → Subclass `0x00` of the same Classification; neither → "Classification 0x01
with Subclass 0x00" — the text says `0x01`, which is not a classification value; it can only mean
`0x10` (Core Sounds), which §5.2.1 requires every conforming library to fill at Subclass 0x0,
Variation 0x0. **Treat as an erratum** (my reading; not confirmed by MA/AMEI).

Discovery (§9, pp. 33–36, verified): a Profile Details Inquiry reply carries optional-feature
bits (mute type, mute amount, playing position, note-off release time, manufacturer-sound
discovery) and, per Classification, the number of Variations (0–16) of each Subclass — so a
sender can learn exactly which techniques a receiver can sound.

### 1.5 Subclass codes — verified (§5.2, pp. 17–25, body Tables 8–15; cross-checked with Appendix A Tables 28–35, pp. 39–46)

Written as `class/subclass`. "Notes" are the profile's own hints, which it calls "descriptive
hints only and … not normative" (§5, p. 16). Reserved subclasses are omitted.

**`0x10` Core Sounds — Sustains and Strikes** (Table 8; Appendix Table 28 gives the same order):
`0` Normal Sustains & Strikes (part 1) · `1` Normal Sustains & Strikes (part 2) · `2` Legato and
Legato Slurred · `3` Molto Legato · `4` Glissando (hint: what libraries call string
"portamento") · `5` Detaché · `6` Marcato (Appendix: "Marcato and Accented"; hint: "all manner of
accented-attack, sustained notes") · `7` Martelé · `8` Senza Vibrato · `9` Con Vibrato · `A`
Synchronized Vibrato ("a classic big band effect").

**`0x11` Staccatos and Shorts** (Table 9): `0` Normal Staccato Off String · `1` Normal Staccato
On String · `2` Slurred Staccato · `3` Accented Staccato · `4` Staccatissimo ("dampened or
otherwise shortened") · `5` Spiccato · `6` Sautillé · `7` Martellato · `8` Long Staccato (mezzo
staccato / louré) · `9` Portato · `A` Pizzicato · `B` Bartok Pizzicato (also "Plucked:
variations of short, hard-attack sounds on Guitar …") · `C` Col Legno Battuto · `D` Col Legno
Gestrichen · `E` String Hand Tap ("Pitched") · `F` Jeté.

**`0x12` Same Note Trills/Repeats** (Table 10): `0` Tremolo / Flutter tongue (strings tremolo,
percussion single-note rolls, harp bisbigliando, plucked repeats) · `1` Growl / Razz (strings:
sul ponticello fast tremolo) · `2` Other Coloristic Tremolo (strings: con sordino tremolo) · `3`
One Note Trills · `4` 2 Repeats (percussion: grace/flam) · `5` 3 Repeats (drags, ruffs) · `6` 4
Repeats · `7` 5 Repeats · `8` 6 Repeats · `9` Faster Repeats.

**`0x13` Intervallic Trills** (Table 11): `0` Half Step (Classical) · `1` Half Step (Baroque) ·
`2` Whole Step (Classical) · `3` Whole Step (Baroque) · `4` Minor 3rd · `5` Major 3rd · `6`
Perfect 4th · `7` Tritone · `8` Perfect 5th · `9` Minor 6th · `A` Major 6th · `B` Minor 7th ·
`C` Major 7th · `D` Octave. (Classical starts on the note, Baroque on the upper note; 4–D are
called "tremolos", §5.2.4.)

**`0x14` Additional Colors — Sustained** (Table 12): `0` Harmonics — Natural · `1` Harmonics —
Artificial · `2` Col Legno Tratto · `3` Flautando · `4` Polyphony: multiple octaves · `5`
Polyphony: intervals, chords · `6` Cuivré · `7` Lontano · `8` Singing into Instrument.
**Verified inconsistency:** Appendix Table 32 (p. 43) has `7` Singing into Instrument and no
Lontano. The normative body (Table 12) wins; flag it before relying on `0x14/7–8`.

**`0x15` Pitch and Dynamic Gestures** (Table 13): `0` Pitch Fall End (falls at end; "String
Slides") · `1` Pitch Fall Start (falls into the note) · `2` Pitch Rise End (doits, rips) · `3`
Pitch Rise Start (scoops, rises into the note) · `4` Blue Note Down (bends down and back) · `5`
Blue Note Up (bends up and back) · `6` Grace Notes "Classical" (starts below; "Also Guitar Hammer
Ons, Koto Bends") · `7` Grace Notes "Baroque" (starts above; "Also Guitar Pull Offs") · `8`
Shakes ("Electric Guitar: Whammy Bar FX") · `9` Crescendo · `A` Decrescendo · `B` Cresc →
Decresc · `C` Decresc → Cresc · `D` Sfz Crescendo.

**`0x16` Scales, Runs, and Arpeggios** (Table 14): `0`–`2` playable runs / tremolos /
glissando, `3`–`F` pre-recorded scale types (major … chromatic, other).

**`0x17` Effects and Noises** (Table 15): `0` Assorted noises/air/effects — sustained · `1`
Behind the Bridge — sustained · `2` Random Pizz — sustained · `3` Harmonic Glissando · `4`
Random Glissando · `5` Air sound, chiffs/squeak/lip-pizz — short · `6` Mechanical — sustained ·
`7` Mechanical — short · `8` Finger Glide · `9` Fret Buzz/Noise · `A` Thump · `B` Knock · `C`
Slap ("open hand slap on body") · `D` Pop · `E` Tap ("finger tap on body") · `F` Click.

The profile's scope note (§2.4, p. 12, verified): it does **not** fully address "dynamics,
multi-note gestures, legato and portamento, modulation, and tuning" — those need mechanisms
"that go beyond a single note".

### 1.6 Context: MIDI 2.0 UMP Note On Attribute Type (M2-104-UM) — verified

<https://amei.or.jp/midistandardcommittee/MIDI2.0/MIDI2.0-DOCS/M2-104-UM_v1-1-1_UMP_and_MIDI_2-0_Protocol_Specification.pdf>
(v1.1.1, 2023-07-19), §7.4.14, Table 8, p. 58: `0x00` no attribute data (sender sets data to
`0x0000`, receiver ignores it); `0x01` manufacturer specific (also "unknown data type"); `0x02`
profile specific (meaning set by the active MIDI-CI Profile; the spec says MA/AMEI should give
widely used or shared properties, such as a "Position", their own dedicated type instead); `0x03`
Pitch 7.9 (§7.4.15.3: note number becomes "a Note Index only", pitch is "a Q7.9 fixed-point unsigned integer that
specifies a pitch in HCUs"); `0x04`–`0xFF`
reserved in that version. The orchestral profile (2024) takes `0x10`–`0x1F` from that reserved
space. **Not verified:** whether the later UMP revision v1.1.2 lists `0x10`–`0x1F` in its own
Table 8 (midi.org's copy needs a login; not tried). A MIDI 1.0 Note On translated to MIDI 2.0
gets Attribute Type `0x00` (M2-104-UM, translation section — verified in the text).

---

## 2. Steinberg Cubase — Expression Maps

Sources: Cubase Pro 14 help on steinberg.help (read through a summarising fetch; quotes are
short). The archived v8–v13 pages (`archive.steinberg.help`) answered **403 Forbidden** to both
the fetch tool and curl ("Request forbidden by administrative rules"), so nothing from them is
marked verified.

- **What an articulation is — verified.** "Articulations define how specific notes are performed
  on an instrument"; they can also set relative volume or pitch changes.
  <https://www.steinberg.help/r/9_A2jNxlDJdZgViRgyezjA/dBt4gNujBvxJRqi2dFKr_w?section=expression_maps_arcticulations_about_c>
- **Attribute vs Direction — verified (same page).** A **Direction** is "valid for all notes from
  their insert position to the insert position of the next direction" (example: pizzicato); an
  **Attribute** (accents, staccato) applies to single notes. The Articulations section's **Type**
  column chooses one or the other per articulation; **Art.** chooses a symbol or a text string;
  **Description** holds the long name; **Group** sorts and prioritises.
  <https://www.steinberg.help/r/cubase-pro/14.0/en/cubase_nuendo/topics/expression_maps/expression_maps_articulations_editing_r.html>
- **Groups — verified (exclusivity and priority).** "The groups themselves are exclusive.
  Articulations that are in the same group cannot be used together" (example: arco and pizzicato
  share a group); group 1 has the highest priority; if several sound slots match, the one that
  also matches the next group wins.
  <https://www.steinberg.help/r/cubase-pro/14.0/en/cubase_nuendo/topics/expression_maps/expression_maps_groups_c.html>
  **Group count — partly verified.** The current page does not state a number ("group 1 … group 2
  … and so on"). What is verified is that a **sound slot combines at most four articulations**:
  columns **Art. 1** to **Art. 4**, "to combine several single articulations into one complex
  articulation" (<https://www.steinberg.help/r/9_A2jNxlDJdZgViRgyezjA/ogT8jF37vbRYys6JqQNOpg?section=expression_maps_sound_slots_adding_t>).
  "One to four groups" appears only in a search-engine snippet of the archived v9 groups page,
  which I could not open (403) — **not verified** first-hand; forum users say 4 (secondary).
- **Combination model — verified.** Output belongs to the **sound slot**, not to the single
  articulation: each slot = up to 4 articulations → one output mapping. "If no sound slot is found
  that matches the articulations used in the part, the closest match is used" (adding-sound-slots
  page). Consequence (secondary, Steinberg forum threads): every playable combination needs its
  own slot, i.e. the cross-product is written by hand or generated.
- **Output — verified.** Output Mapping per slot: **Status** (note-on, program change or
  controller), **Data 1/Data 2** (key switch number/value), **Channel**, **Length**,
  **Transpose**, **Velocity**, **Min./Max. Pitch**, **Min./Max. Velocity**; several output events
  per slot via "Add Slot".
  <https://www.steinberg.help/r/9_A2jNxlDJdZgViRgyezjA/iZeZPduxZaCH_foH2CxI4A?section=expression_maps_output_mapping_r>
  Remote Settings: remote keys or program changes trigger slots from a MIDI input; the slot's
  **Remote** column holds its key; a **Col** column colours the slot for colouring events.
- **Editor display — verified.** Key, Drum and In-Place editors: controller lane
  **"Articulations/Dynamics"**; each articulation of the map has its own row; "groups are
  separated by lines" and articulations of a group share a colour; an **attribute** drawn there
  "is now automatically connected to the corresponding note" (deleting it deletes the note; use
  the **info line**'s Articulations field to remove it alone). The Score Editor shows map
  articulations (Sound On Sound, Jan 2010, secondary).
  <https://www.steinberg.help/r/cubase-pro/14.0/en/cubase_nuendo/topics/expression_maps/expression_maps_inserting_articulations_on_controller_lanes_t.html>
- **`.expressionmap` XML — not verified.** Steinberg documents no schema. Forum users say the
  files are XML (<https://forums.steinberg.net/t/expression-map-xml-format/681973>) but the thread
  only links a zip. GitHub repositories I tried (`r-koubou/KeySwitchManager`,
  `willardjansen/cubby-articulations`) answered 404 through the API and the fetch tool from this
  machine; I found no public sample to quote. Do not design an importer from memory of its tags.

## 3. Apple Logic Pro — Articulation Sets

Source: Logic Pro for Mac User Guide (version selector shows 13.0), raw HTML downloaded and read.

- **What an articulation is — verified.** An Articulation Set holds the articulations; each has
  a **Name**, an **Articulation ID**, a **Channel** ("-" for all) and a **Symbol** for the Score
  Editor. For Sampler instruments the ID selects sample groups; for others the IDs "can be
  arbitrary" and an **output transformation** turns them back into key switches.
  <https://support.apple.com/guide/logicpro/manage-articulations-articulation-set-editor-lgcp33a49091/mac>
- **Per note — verified.** "When you record a performance, each note will be recorded with its
  respective articulation" (<https://support.apple.com/guide/logicpro/articulation-editing-overview-lgcp8c1f6f14/mac>).
  The Event List shows an **Articulation** column "showing articulation IDs for each MIDI note
  event. When no Articulation Set is chosen, values between 1–255 can be selected"
  (<https://support.apple.com/guide/logicpro/edit-articulation-ids-for-note-events-lgcp7ab9f068/mac>).
- **Combining — verified by absence.** One articulation ID per note; the editor has no group or
  layer column (three panes only). The Output pane's **Activate Multiple Outputs** sends "up to
  three MIDI messages" for *one* articulation (e.g. a category message plus an articulation
  message) — that is a compound output, not two techniques on one note.
- **Switches (input) — verified.** Types: Note On, Note Off, Poly Aftertouch, Controller, Program,
  Aftertouch, Pitch Bend, Velocity; Selector; Value Start/End; **Mode**: Permanent, Permanent
  (Retrigger), Permanent (Trigger), Momentary (+ Retrigger, Trigger), Toggle (+ Retrigger,
  Trigger). Toggle's own example: "toggle between two articulations, such as sustained notes and
  palm muting". MIDI Remote on/off, MIDI channel and Octave Offset (±10 octaves) for key switches.
- **Output — verified.** Per articulation: Type (Note On, Note Off, Poly Aftertouch, Controller,
  Program, Aftertouch, Pitch Bend), **Channel** ("useful when third party sample libraries use
  specific MIDI channels"), Selector, Value Start/End, Activate Multiple Outputs (≤ 3).
- **Editor display — verified.** Piano Roll: an **Articulation pop-up menu** for selected notes
  (visible only if the editor is tall enough) and a note shortcut menu; "You can also change the
  color of notes by articulation"
  (<https://support.apple.com/guide/logicpro/change-note-articulations-lgcpe29fd26a/mac>). Smart
  Controls has a **Keyswitches** view (a keyboard showing which keys switch which articulation)
  (<https://support.apple.com/guide/logicpro/manage-articulations-for-software-instruments-lgcpa041b9bd/mac>).
  No dedicated articulation lane is described in these pages.

## 4. Studio One / Fender Studio Pro — Sound Variations

Source: Fender Studio Pro manual 8.2 (the renamed Studio One),
<https://fenderstudiopromanual.fender.com/en/Content/Editing_Topics/Sound_Variations.htm>, read
through a summarising fetch (two passes, quotes short). PreSonus's Studio One 6/7 manual pages
were not reached — **not verified** for older versions.

- **Note vs direction — verified.** "There are two different methods of assigning Sound
  Variations: note or direction based." Note based "are attached directly to individual notes";
  direction based "are inserted at a point of time and affect any notes that occur during their
  duration". A note-based variation takes precedence over an active direction "but switch[es]
  back once the note has finished".
- **One per onset — verified.** For notes that start together "the topmost note's Sound Variation
  will take precedence", so "you won't be able to hear multiple articulations simultaneously"
  (the page's example: a chord cannot mix Hammer-on on top and Open below).
- **Combining — verified by absence.** No group concept; **folders** only organise the list.
  "You can apply multiple articulations simultaneously" refers to **musical symbols** in the
  Musical Symbols lane (several symbols on the same notes), and "Multiple symbols can be assigned
  in the Sound Variations music symbols column at one time" — i.e. a variation can be triggered by
  a set of symbols. A symbol conflicting with a variation at the same position wins.
- **Lane — verified.** Variations show "in the Automation Lane, not the Note Editor": upper part
  per-note (dark "ghost" copies of the notes, click to pick), lower part direction based (a
  coloured bar "stretches until the next Sound Variation Event"). Each variation has a **name**
  and a **colour**. They do not appear as notes in the Score Editor; symbols do render on notes at
  higher zoom.
- **Activation / output — verified.** "Activation Sequences" can output "Note On / Off messages
  alongside MIDI CC data, and program/bank changes"; triggered by a key switch, a musical symbol
  or a note-based variation. Editor fields include Input (pitch), **Default Variation**, **Attack
  Compensation** (ms offset for slow attacks), and **Momentary**: checked → "return to the
  previous Sound Variation after the Note Off"; unchecked → stays until the next key switch.
  Instruments that report their variations (e.g. Presence) show names automatically. MIDI channel
  output is **not mentioned** on the page. **"Direct" vs "Latched": not verified** — those words
  do not appear in this manual; the latch-like control found is **Momentary**.

## 5. Reaticulate (REAPER)

Sources: <https://reaticulate.com/>, <https://reaticulate.com/reabank/>,
<https://reaticulate.com/usage/> (summarising fetch).

- **What an articulation is — verified.** A MIDI **program** in a REAPER bank: Reaticulate
  "extend[s] the semantics of a program change to trigger custom events". Program numbers are
  unique within a bank; Reaticulate assigns the bank's MSB/LSB (bank line `Bank * * <name>`).
- **Direction, per channel — verified.** Articulations are inserted into items as **program
  change events** — at the first note of each contiguous run of selected notes, or at the edit
  cursor — and "are chased and clearly labeled on the piano roll". REAPER chases the last program
  change per channel, so an articulation holds from its event on: a direction, not a per-note
  attribute (my inference from program-change semantics; the site does not use the word).
- **Groups — verified.** "Reaticulate also supports up to 4 'articulation groups' per bank. A
  group is a set of articulations that are mutually exclusive within the group"; attribute `g`
  = 1–4, default 1; group 1 recommended for the main set.
- **Format — verified.** `//!` metadata lines above the bank (`g` menu path, required; `n`; `id`;
  `off` default program; `m` message; `f` default flags `chase`, `antihang`, `antihangcc`,
  `nobank`, `toggle`, `hidden`; `chase` CC list, default `1,2,11,64-69`) and above each program
  (`i` icon, `n`, `c` colour — a named colour such as `short-dark` or `#rrggbb`, `f`, `g`, `o`
  required output, `spacer`, `transpose` −127…127, `velocity` 0.00–10.00, `pitchrange`,
  `velrange`, `m`). Example from the page:
  `//! c=legato i=legato o=cc:32,20` then `20 legato`.
- **Output — verified.** Events separated by `/`, each `[-][type][@channel[.bus]][:arg1[,arg2]][%filter_program]`;
  types `program`, `cc`, `note` (velocity default 127), `note-hold` (note-off deferred until the
  next articulation), `pitch`, `art` (another articulation of the bank). `@channel` routes the
  event **and subsequent MIDI** to that channel (a routing-only articulation is just `o=@2`);
  `-` prefix: no routing change; `%program` emits only if that program is active in another group
  on the same channel — Reaticulate's way to express a combination.

## 6. Spitfire Audio — UACC and UACC KS

Primary source: Spitfire Chamber Strings Professional user manual, Appendix E "UACC", p. 22,
<https://www.spitfireaudio.com/cdn/shop/files/Chamber_Strings_Pro.pdf> (downloaded, text
extracted). Spitfire's support pages confirm CC32 and a few values
(<https://support.spitfireaudio.com/en/articles/11816123>: pizzicato on Chamber Strings Violins 1
"set CC#32 to the value 56"; <https://support.spitfireaudio.com/en/articles/11816188-using-expression-maps-with-uacc>:
Long #1, Staccato #40). Spitfire's current support table is an **image** — **not verified**
against this older "v2" list.

- **UACC — verified.** "UACC … utilises the same CC as above": articulation is selected by
  setting **CC32** to a value; it is the same across supported libraries ("setting CC32 to 52 will
  change to Marcato regardless of the library or patch"); "it does not support articulation
  layering" (manual) / "You can select only one articulation at a time" (support).
- **UACC KS — verified.** A **single key switch** whose **velocity** is the UACC value
  ("pressing the keyswitch at velocity 70 would switch to the Trill (minor 2nd) … at velocity 56
  … Short Pizzicato"); "you can layer articulations by overlaying the keyswitch's notes".
- **Value table ("latest (v2) spec") — verified with one caveat.** The PDF's text layer
  interleaves the columns; I re-assembled it by counting names against numbers and checked it
  against every example the manual and support pages give (1 = Long, 26 = Legato Muted, 40 =
  Short/Staccato, 52 = Short Marcato, 56 = Short Pizzicato, 70 = Trill minor 2nd) — all agree.
  The "Various" block (110–112) has three numbers for three names but ambiguous placement.

| Range | Block | Values |
|---|---|---|
| 1–19 | Long (sustain) | 1 Generic · 2 Alternative · 3 Octave · 4 Octave muted · 5 Small (1/2) · 6 Small muted · 7 Muted · 8 Soft (flaut/hollow) · 9 Hard (cuivre/overb) · 10 Harmonic · 11 Tremolo/flutter · 12 Tremolo muted · 13 Tremolo soft/low · 14 Tremolo hard/high · 15 Tremolo muted low · 16 Vibrato (molto vib) · 17 Higher (sul tasto/bells up) · 18 Lower (sul pont) · 19 Lower muted |
| 20–36 | Legato | 20 Generic · 21 Alternative · 22 Octave · 23 Octave muted · 24 Small · 25 Small muted · 26 Muted · 27 Soft · 28 Hard · 29 Harmonic · 30 Tremolo · 31 Slow (port/gliss) · 32 Fast · 33 Run · 34 Detache · 35 Higher · 36 Lower |
| 40–61 | Short | 40 Generic · 41 Alternative · 42 Very short (spicc) · 43 Very short (soft) · 44 Leisurely (stacc) · 45 Octave · 46 Octave muted · 47 Muted · 48 Soft (brush/feather) · 49 Hard (dig) · 50 Tenuto · 51 Tenuto Soft · 52 Marcato · 53 Marcato Soft · 54 Marcato Hard · 55 Marcato Long · 56 Plucked (pizz) · 57 Plucked hard (bartok) · 58 Struck (col leg) · 59 Higher · 60 Lower · 61 Harmonic |
| 70–76 | Decorative | 70 Trill (minor 2nd) · 71 Trill (major 2nd) · 72 Trill (minor 3rd) · 73 Trill (major 3rd) · 74 Trill (perfect 4th) · 75 Multitongue · 76 Multitongue muted |
| 80–82 | Synced | 80 120 bpm · 81 150 bpm · 82 180 bpm (trem/trill) |
| 90–99 | FX | FX 1 … FX 10 |
| 100–105 | Phrases & Dynamics | 100 Up (rips/runs) · 101 Downs (falls/runs) · 102 Crescendo · 103 Decrescendo · 104 Arc · 105 Slides |
| 110–112 | Various | Disco up (rips) · Disco down (falls) · Single string (Sul C/G/etc.) — most likely 110, 111, 112 in that order |

Note what UACC does: it encodes **combinations as single values** (e.g. 12 "Tremolo muted",
26 "Legato muted"), exactly like the MIDI 2.0 profile's named combos — no stacking.

## 7. FL Studio and Ableton Live: no articulation system found

- **FL Studio — verified by absence in the manual page.** The Piano roll chapter
  (<https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/pianoroll.htm>)
  mentions no articulation, key switch or expression map. Per-note properties it names: colour
  (= MIDI channel for wrapped plug-ins), pan, velocity, release, Mod X, Mod Y, pitch, slide and
  portamento flags. Users rely on a third-party plug-in ("BRSO Articulate", Image-Line forum,
  secondary); an Image-Line forum thread (Aug 2025) asks for key-switch editing — unanswered
  officially (secondary).
- **Ableton Live 12 — verified by absence in the MPE chapter.**
  <https://www.ableton.com/en/manual/editing-mpe/> covers five per-note expression dimensions
  (pitch, slide, pressure, velocity, release velocity) and no articulations. Spitfire documents
  UACC in Live through a Max for Live helper because Live hides CC32
  (<https://support.spitfireaudio.com/en/articles/11816172-uacc-keyswitching-with-max-for-live>,
  title only — secondary). An Ableton forum request for articulation maps exists (2021–22,
  secondary). I did not read every Live chapter, so "none" is strong but not exhaustive.

## 8. Guitar technique names: MusicXML 4.0 and Guitar Pro 8

**MusicXML 4.0 — verified** (W3C reference, <https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/technical/>).
`<technical>` children, in schema order: up-bow, down-bow, **harmonic**, open-string,
thumb-position, **fingering**, **pluck**, double-tongue, triple-tongue, stopped, snap-pizzicato,
**fret**, **string**, **hammer-on**, **pull-off**, **bend**, **tap**, heel, toe, fingernails, hole,
arrow, handbell, brass-bend, flip, smear, open, half-muted, harmon-mute, golpe,
**other-technical**.

- `<bend>` "is used in guitar notation and tablature": required `<bend-alter>`, then optional
  `<pre-bend>` or `<release>`, optional `<with-bar>`; attributes `shape` (angled/curved),
  `first-beat` (default 25 % of the note), `last-beat` (default 75 %)
  (<https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/bend/>). `<bend-alter>`
  "indicates the number of semitones in the bend, similar to the `<alter>` element"; fractions
  are microtones; negative values for pre-bends/releases
  (<https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/bend-alter/>).
- `<harmonic>`: optional `<natural>` or `<artificial>`, then optional `<base-pitch>`,
  `<touching-pitch>` or `<sounding-pitch>` (…/elements/harmonic/).
- **Palm mute: no element — verified by absence.** Not in the `<technical>` list; the escape
  hatch is `<other-technical>` ("any technical indications not yet in the MusicXML format", with
  an optional `smufl` glyph-name attribute) (…/elements/other-technical/). Exporters commonly
  write "P.M." as text with a line (MuseScore forum, secondary).
- **Dead / muted note: no element — verified by absence.** The nearest is notehead value `x`
  (in the `notehead-value` list, undescribed) (…/data-types/notehead-value/). `half-muted` and
  `harmon-mute` exist but belong to brass mutes by name (the reference page does not say which
  instruments; my reading).
- `<slide>` and `<glissando>` (notations, not technical) were **not checked** this round.

**Guitar Pro 8 — verified** (<https://www.guitar-pro.com/docs/gp8/playeffects> and sub-pages).
Categories and effects: *Touch*: Legato, Hammer-On / Pull-Off, Tapping; Slides; Bends; Vibratos;
Tremolo Picking. *Dynamics & tone*: Palm Mute; Let Ring; Dead Notes and Ghost Notes; Accents,
Staccato, Crescendo, Decrescendo; Fade In/Out, Volume Swell. *Ornaments*: Grace Notes; Trills and
Turns; Mordents. *Gestures*: Natural and Artificial Harmonics; Slap, Pop, Golpe; Pick Scrape;
Rasgueado, Brush, Arpeggio. *Pedals*: Sustain, Wah. Details that matter for parameters:

- **Palm mute** shows "PM" plus dashes over the tab; intensity is a track-level slider "from very
  light to very strong muffling" (…/dynamic-tone-effects/palm-mute). Whether it combines with
  harmonics is not stated.
- **Slides** (6): Legato Slide, Shift Slide (both target the next note), Slide from Below, Slide
  from Above (into the note), Slide Out Downwards, Slide Out Upwards (no target)
  (…/touch-effects/slides).
- **Bends** (7): Bend, Release, Bend/Release, Hold, Prebend, Prebend/Bend, Prebend/Release; range
  "1/4 to 3 tones"; editable curve of points over the note's duration (…/touch-effects/bends).
- **Harmonics** (6): Natural, Artificial (A.H.), Tapped (T.H.), Pinch (P.H.), Semi (S.H.),
  Feedback (…/harmonics-percussive-effects/harmonics).
- **Dead note**: a cross (x) on the tab, short percussive sound (search summary of
  …/dead-ghost-notes — secondary-grade, page not opened).

---

## 9. What this means for Cantus

### (a) One adaptive editor with per-instrument maps is the industry pattern — verified

- **Cubase**: one Key/Drum/In-Place editor; the map is chosen per track; techniques live in the
  "Articulations/Dynamics" controller lane, one row per articulation, groups separated by lines
  (§2).
- **Logic**: one Piano Roll; the Articulation Set is chosen in the Track inspector; an
  Articulation pop-up for selected notes, notes coloured by articulation, Event List column (§3).
- **Studio One / Studio Pro**: one Note Editor; variations in its automation lane (per-note upper
  half, direction lower half), names and colours from the instrument's variation list (§4).
- **Reaticulate**: REAPER's own MIDI editor, program-change lane labelled with names (§5).
- **FL Studio and Live**: no articulation system in the manual pages read (§7). Cantus would be
  the first FL-shaped DAW with one — the profile is a real gap to fill, not a copy.

None of the big three has a separate editor per instrument family; the *map* adapts, the editor
does not. Recommendation: one piano roll; the instrument's playing profile fills a **technique
lane** (rows = techniques, grouped and coloured like Cubase), a per-note chip/colour (Logic), and
the key-name column (drums) — the profile is data, the editor is one.

### (b) Per-note attribute is the canonical model; direction is an editing convenience

- MIDI 2.0: "A Note does not inherit an articulation from prior Notes"; the DAW "should put
  Attribute data in every note sent"; articulation must survive moves and transposition (§1.3).
- Logic stores one articulation per note (§3). Studio One stores per-note *and* direction, note
  wins and reverts after the note (§4). Cubase has both types per articulation (§2).
- Reaticulate and UACC are direction-only (program change / CC32 state per channel), and UACC KS
  is the only one of them that can layer (§5, §6).

Recommendation: store the **effective technique set on each note** (moves, copies, transposes
with it; undo is a per-note `Command`). Offer **direction events** in the lane as a writing tool
("pizz. from here") whose meaning is: notes without an explicit technique of that group take it,
until the next direction of the same group — Studio One's precedence rule (note beats direction).
Resolve to per-note values before playback and before MIDI 2.0 export, so the engine and the
export see one model. Key-switch / CC / program output (hidden key-switch zone) is generated from
the resolved per-note set, never stored as notes.

### (c) Simultaneous techniques

| Product | Techniques at once on one note | Mechanism | Status |
|---|---|---|---|
| Cubase | up to 4 per sound slot (Art. 1–4); groups mutually exclusive, group 1 highest priority | slot = combination; closest match if none | 4 columns verified; "four groups" not opened first-hand |
| Logic | 1 articulation ID | up to 3 output messages per articulation | verified |
| Studio One / Studio Pro | 1 per onset (topmost note of a chord wins) | symbols may map to a variation | verified |
| Reaticulate | 1 per group, 4 groups | `%program` filters emit combos | verified |
| UACC / UACC KS | 1 (CC32) / layered key-switch notes | combos are named values (12 Tremolo muted …) | verified |
| MIDI 2.0 profile | 1 Classification+Subclass, plus Direction, String, RR fields; mute and playing position as controllers | named combo subclasses (con sord. tremolo, sul pont. tremolo) | verified |

Recommendation: an instrument declares **exclusive groups** (Cubase/Reaticulate's model,
max 4 to match both), e.g. guitar: *attack* (normal, palm mute, dead, harmonic…),
*connection* (hammer-on, pull-off, slide…), *pitch gesture* (bend with amount, release, vibrato),
*ornament* (trill, tremolo picking). Strings: *articulation* (arco, pizz., col legno…), *mute*
(senza/con sordino), *position* (ordinario/pont./tasto — continuous, see (d)), *ornament*
(tremolo, trill). A combination is just one technique per group; the instrument says which
combinations it can actually sound and which fall back (the MIDI 2.0 fallback order, §1.4, is a
good model: variation → subclass 0 → core sound).

### (d) MIDI 2.0 codes to reuse — every row from §1.5 (verified); "none" means the profile lacks it

| Cantus technique | M2-123-UM code (class/subclass) | Comment |
|---|---|---|
| sustain / ordinario | `0x10/0x0` | the mandatory core sound (§5.2.1) |
| legato | `0x10/0x2` | Legato and Legato Slurred; molto legato `0x10/0x3` |
| staccato | `0x11/0x0` | "Normal Staccato Off String" (= normal staccato for non-strings; the fallback subclass); on-string `0x11/0x1` |
| staccatissimo | `0x11/0x4` | |
| spiccato | `0x11/0x5` | non-strings: same as staccatissimo |
| pizzicato | `0x11/0xA` | Bartók/snap `0x11/0xB` |
| tremolo | `0x12/0x0` | also flutter tongue, single-note rolls |
| col legno | `0x11/0xC` battuto · `0x11/0xD` gestrichen · `0x14/0x2` tratto | three distinct codes |
| harmonic | `0x14/0x0` natural · `0x14/0x1` artificial | applies to guitar too (Appendix A) |
| sul ponticello | **none as articulation** | Playing Position per-note RC `0x0C`, ~`0x00000000`–`0x10000000` (§8.2); "sul pont. fast tremolo" hinted at `0x12/0x1` |
| sul tasto | **none as articulation** | Playing Position toward the nut (> `0x80000000`; the profile gives no value); flautando `0x14/0x3` ("used with Sul Tasto") |
| con sordino | **none as articulation** | Mute Type RC `0x20/0x22` = straight/standard `0x08000000`–`0x0FFFFFFF`; con sord. tremolo hinted at `0x12/0x2` |
| marcato | `0x10/0x6` | short marcato = martellato `0x11/0x7` |
| accent | `0x10/0x6` (Appendix: "Marcato and Accented") · short: `0x11/0x3` Accented Staccato | no separate "accent" subclass |
| trill | `0x13/0x0` half step · `0x13/0x2` whole step (classical; baroque `0x1`/`0x3`) | wider intervals `0x13/0x4`–`0xD` |
| vibrato | `0x10/0x9` con vibrato · `0x10/0x8` senza | |
| tapping (guitar) | `0x11/0xE` String Hand Tap ("Pitched") | |
| hammer-on | **no true code** — hint only: `0x15/0x6` Grace Notes "Classical" ("Also Guitar Hammer Ons") | a hammer-on connects two notes; the profile excludes legato/multi-note gestures (§2.4) |
| pull-off | **no true code** — hint only: `0x15/0x7` Grace Notes "Baroque" ("Also Guitar Pull Offs") | same caveat |
| slide | **partial**: into the note `0x15/0x1` / `0x15/0x3`, out of it `0x15/0x0` / `0x15/0x2` (hints: "String Slides"); `0x10/0x4` Glissando | no target-note parameter; note-to-note slide is a multi-note gesture |
| bend | **none with an amount**; `0x15/0x4`/`0x5` Blue Note (bend down/up and back); `0x15/0x8` Shakes ("whammy bar") | amount = per-note pitch bend, outside the profile (tuning is out of scope, §2.4) |
| palm mute | **none** | Mute Type has no palm/hand-damp entry for strings ("Hand" is in the brass list) |
| muted / dead note | **none** | nearest noises: `0x17/0x9` Fret Buzz, `0x17/0xB` Knock — not equivalent |
| let ring, ghost note, pinch harmonic | **none** | pinch could be a Variation of `0x14/0x1` (library's choice) |

**Cantus range.** The profile's own escape is Attribute Types `0x1A`–`0x1F` "Custom, Library
Specific, or Device Specific Sounds", where the manufacturer indexes the Subclass freely and the
Variation/Direction/RR/String fields keep their meaning (§5.2.10); `0x18`–`0x19` "shall not be
used" (§5.2.9). Recommendation: keep Cantus's ids as **strings in an open namespace** (e.g.
`m2:11.A` for profile codes, `cantus:palm-mute`, `cantus:dead`, `cantus:bend`,
`cantus:hammer-on`, `cantus:slide`) — the model needs ids that outlive any byte layout — and emit
`0x1A`+ only to receivers that declared them through Profile Details Inquiry (§9.2). For guitar,
also fill the profile's real fields: **String Assignment** (1–6, 7 other) and **Direction**
(down/up stroke) from the note.

**Parameters** (bend amount, slide target, position) have no slot in the 16-bit attribute: they
travel as per-note controllers (Playing Position `0x0C`, per-note pitch bend) or Cantus-internal
data. MusicXML's `<bend-alter>` (semitones, fractions allowed, negative for release) and Guitar
Pro's ¼-tone-to-3-tones range are good bounds for the bend parameter; Guitar Pro's six slide types
are a good enum for the slide's target (§8).

### (e) Things a builder should not rely on

- The `.expressionmap` XML layout (§2) — not documented, no sample read.
- "Direct"/"Latched" in Studio One (§4) — not found; Studio Pro 8.2 has **Momentary** only.
- Cubase's group count stated as a number on a current Steinberg page (§2) — not found; the
  4-column sound slot is the verified limit.
- `0x14/7–8` (Lontano vs Singing into Instrument) and the fallback "Classification 0x01" — the
  profile contradicts itself; prefer the body tables and read `0x01` as `0x10` (§1.4–1.5).
- UACC values against Spitfire's *current* image table (§6) — only the manual's "v2" list was read.
