# The drummer's tools — what the others really offer (checked 2026-12-08)

Research for ADR 0183 (BACKLOG §6n item 52). Each line cites the page it rests on; "(snippet)"
marks a claim read in a search result whose page would not render; "not found" means the
manual does not document it, never that the product lacks it. Toontrack's manuals for
Superior Drummer 3 and EZdrummer 3 sit behind a login, so their lines come from product pages
and release notes.

## Flam, drag, ruff, roll

- **FL Studio**, piano roll *Tools ▸ Flam* (Alt+F): Time (the grace's length), Absolute or
  tempo-based, Before (before the note's start), Velocity, Group notes. The graces become
  ordinary notes; no glyph, no drag, ruff or roll tool (Chop is the nearest to a roll).
  <https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/pianoroll_flam.htm>
- **Ableton Live 12**, MIDI Transformation *Ornament*: Flam (position as % of the grid, before or
  after; velocity relative) or Grace Notes (pitch, position, velocity, chance, amount). Grid
  percentages, never ms; the result is ordinary notes; no roll, drag or note repeat
  transformation. <https://www.ableton.com/en/live-manual/12/midi-tools/>
- **Superior Drummer 3**: flam is a recorded snare **articulation** of some kits (MusicRadar's
  review: "eight articulations (Centre, Rimshot, Flam, etc)"); no flam or roll **tool** in the
  Grid Editor found in any public source or in the release notes to 3.4.4.
  <https://www.musicradar.com/reviews/toontrack-superior-drummer-3>,
  <https://www.toontrack.com/release-notes/superior-drummer-3/>
- **EZdrummer 3**: not found (its documented snare articulations: centre, rim shot, edge, side
  stick, rim).
- **Cubase 15** Pattern Editor: a per-step *Repeats* lane (up to 10) acts as a roll or ratchet
  (snippet); no flam tool found.
  <https://www.steinberg.help/r/cubase-pro/15.0/en/cubase_nuendo/topics/pattern_editor/pattern_editor_step_lanes_r.html>
- **Bitwig 5** *Repeats* operator: a note divided into 2–128 or at a beat rate, a curve, a
  velocity end (snippet). <https://www.bitwig.com/userguide/latest/operators/>

**Nobody documents** a per-note flam with its spacing in ms, a drag or ruff tool, or a rudiment
that stays one note and is played by the instrument's own articulation where it has one.

## Note repeat

- **Ableton Push 3**: Repeat with intervals 1/4 … 1/32 and triplets, pressure sets the repeats'
  volume, swing 0–100 %, latch on a quick press, recorded as even notes.
  <https://www.ableton.com/en/push/manual/>
- **Maschine**: rate 1 bar … 1/128, normal/triplet/dotted, gate 0–200 %, Hold latches, pressure
  varies the velocity, repeats follow the master, group and sound swing.
  <https://docs.native-instruments.com/online-guides/maschine-mk3-manual/en/playing-on-the-controller>
- **Akai MPC**: 1/4 … 1/32T, swing 50–75 %, Shift latches, Full Level (snippet).
- **Logic**: Note Repeat with rate, velocity (as played or fixed), gate; the Step Sequencer has a
  per-step Note Repeat 1–16 with a velocity ramp (snippet).
  <https://help.apple.com/logicpro/mac/10.2.1/en.lproj/lgcp86a128e4.html>,
  <https://support.apple.com/guide/logicpro/step-sequencer-inspector-lgcp8efada20/mac>
- **Bitwig** *Note Repeats*: timebase × rate, gate or hold, velocity decay, chance, burst/Euclid.
  <https://www.bitwig.com/userguide/latest/note_fx/>
- **FL Studio**: none built in (not in FPC's manual; the FLkey keyboards do it in hardware).
  <https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/plugins/FPC.htm>

## Swing and humanise per row

- **Cubase 14/15** Pattern Editor: each lane its own Swing and Offset, its own resolution and
  length, a dice per parameter lane — the strongest per-lane model found.
- **Maschine**: swing per sound (per pad), per group and master.
- **FL Studio**: a channel's *Swing mix* is a multiplier of the rack's one swing, not its own;
  the piano roll's Randomize has a **seed** (the only documented seeded random).
  <https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/chansettings_misc.htm>,
  <https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/pianoroll_random.htm>
- **Logic** Step Sequencer: swing per pattern, not per row.
  <https://www.soundonsound.com/techniques/logic-pro-step-sequencer>
- **Ableton**: grooves per clip; no per-pad groove (the manual's workaround extracts a chain).
  <https://www.ableton.com/en/live-manual/12/using-grooves/>

## The hi-hat's openness

- **Superior Drummer 3**: "Closed Tight value (127)" (release note 3.1.4): 127 is closed; a CC
  editor in the grid (3.2.5). **Addictive Drums 2**: the other way — "0 is closed, 127 is fully
  open" on CC 4.
  <https://support.xlnaudio.com/hc/en-us/articles/11720576066973-E-drum-hihat-setup-for-Addictive-Drums-2>
- **Roland V-Drums** (TD-02): CC 4 0–90, open to closed — its top is 90, not 127 (snippet); the
  TD-50X lets the pedal be CC 2, 4 or 16.
  <https://static.roland.com/assets/media/pdf/TD-50X_MIDI_Imple_eng02_W.pdf>
- **Logic** Drummer: a Hi-Hat Opening slider (iPad guide).
- So there is no one direction: the lane stores openness 0–1 and each kit's map says its CC, its
  closed value and its open value.

## The rudiments, and the spacing chosen

- PAS's 40 International Drum Rudiments: #20 the flam ("a quieter grace note followed by a louder
  primary stroke on the opposite hand"), #31 the drag; the three- and four-stroke ruffs are not on
  the PAS sheet (the drag "has eclipsed" the ruff). <https://pas.org/resources/rudiments>,
  <https://en.wikipedia.org/wiki/Drum_rudiment>
- Measured flam intervals: about **30 ms** in jazz (Iyer 2002, pp. 400–401), about 50 in samba
  (Gerischer 2003), jembe flams 15–85 ms (Polak, *Music Theory Online* 16.4).
  <https://mtosmt.org/issues/mto.10.16.4/mto.10.16.4.polak.html>
- MIDI 2.0 Orchestral Articulation Profile, Table 10 (`research/ui/playing-profile-verified.md`):
  `0x12/0x4` "2 Repeats (percussion: grace/flam)", `0x12/0x5` "3 Repeats (drags, ruffs)",
  `0x12/0x6` "4 Repeats", `0x12/0x0` "percussion single-note rolls".
