# Round 46 — the builders' briefs

Read `docs/round46/BUILDING.md` first (ownership, numbers, rules), then `CLAUDE.md`, the BACKLOG
item your brief names, and the ADRs it cites. Each **done when** is the owner's bar; what only his
ears or eyes settle is handed to him through the integrator, never decided for him. The code
pointers below were found on master `85868117d`; check them, they drift.

## `input-well` — an input on every strip, by mouse, at a glance (ADR 0176; schema 97 if needed)

**The spec** is BACKLOG §6l.F item 43 (read it whole, including *"The owner asked again on
2026-12-04"*), with the owner's answers in `docs/round45/fl-answers.md` items 1 and 10, and the
approved mock-up `F:\projects\cantus-work\fl-research\r45\mocks\m1-input-well.png` (its FL
reference beside it; `docs/round45/fl-study.md` FL-1 to FL-3). The owner's words: *"Configurable si
el user así lo quiere, por default sin, y que salga en el inspector del channel seleccionado así
como en FL Studio."*

What exists (verify):
- `TrackInput { first, stereo, monitor, trim_db }` (`cantus-core/src/audio.rs`), `Track::input`,
  `armed`, `record_tap: RecordTap { BeforeFx (default), AfterFx }` (`rec_tap.rs`, ADR 0118 — **the
  pre/post pickup already exists per track**; its row is `inspector_taps::record_tap_row`);
  commands `SetTrackInput`, `SetTrackArmed`, `SetTrackRecordTap`, `SetTrackStrip`,
  `SetStripOutput`.
- Today a strip reaches its input only by right-click ▸ *Recording* ▸ *Input* (`mixer_menu.rs`,
  `Sub::Input`), and only with a track on it (`rec_track` picks the first track with an input).
  `input_choices` (`record_session.rs`) lists monos then pairs, ungrouped; names come from
  `audio_setup/names.rs` and *Channels & routing…* (`views/audio_routing.rs`).
- The FL-style insert panel is `views/mixer_inserts.rs` (behind `DeskPrefs::inserts`); the
  inspector's channel sheet is `inspector_channel.rs` / `inspector_record.rs`; routing and the
  plug-in delay readouts are in `inspector_sends::routing`.
- Recording latency: `RecordLatency` (`recorder.rs`), `DeviceLatency`, `Processor::strip_latency`.

Build:
1. **The selected strip's input, always** (FL's insert panel): at the top of the insert panel and
   in the inspector's channel sheet, one row reading as one unit — the **pickup** (before / after
   the effects; **before by default**; it sets the track's `RecordTap`), the **input menu**, the
   **delay compensation** beside it, and the **output menu** at the same panel's foot. Decide in
   ADR 0176 what "delay compensation" shows and does on a strip (the measured input + plug-in
   latency the recording is shifted by, and whether a per-strip manual offset in ms is worth a
   stored field — schema 97 only then); FL's own control is the reference.
2. **The input menu, grouped as FL's:** a band *"<driver> · estéreo"* over the pairs, *"<driver> ·
   mono"* over each channel, the user's channel names where set, an input already used shown dim
   with its strip's name (still choosable), *(ninguna)* and *Canales y ruteo…* at the foot. One
   menu, used by the panel, the inspector, the strip's well and the strip's right-click menu.
3. **The well on every strip — a setting, off by default** (Settings ▸ Appearance, with what it
   changes and a live preview, like round 45's looks in `owner_look_more.rs` /
   `appearance_shows.rs`): the m1 mock-up — the arm dot, a well showing *In 1*, *In 1-2*, *—* on an
   instrument's strip, *+ In* on an empty strip, and a 2-px input meter under it while armed.
4. **An empty strip's input** makes, in one undo step, an audio track routed to that strip with
   that input, armed, monitoring *Auto*, named after the input. Decide (ADR) what an input picked on
   a strip that only has instrument tracks does, and say it in your report so the integrator can
   ask the owner.
5. ***Add inputs…*** in the mixer's **+** menu and the add-track menu: tick several inputs (mono or
   pairs, grouped as the menu), get one strip and one armed audio track per input, named — the
   band and choir case. One undo step.
6. The first-start *Record on…* and the manual's §4 point to these.
7. **Fake devices tell the truth:** `attach_input` in tests must set what `input_channel_count()`
   reports, so the menus list what the engine has (today `demo_inputs` stands in).

**Done when:**
- an e2e test through `CantusApp::assemble` with a fake 8-input device picks four inputs on four
  strips (two empty, one by *Add inputs…*, one from the inspector), records, and each strip's take
  is its own input **to the sample**, compensated, both with the pickup before and after the
  effects (the after-effects take equals the strip's insert output to the bit);
- undo of each gesture is one step and exact; the strip-well setting survives a restart;
- shots of the panel, the inspector, the grouped menu and the strip well, in Night and Paper,
  English and Spanish, 100 % and 125 % (`docs/round46/input-well/`); **a first shot of the panel
  and inspector rows early**, so the integrator can show the owner before you polish;
- a tool in `tools/` that, on the real app, lists the active driver's inputs as the menu groups
  them and records a few seconds from chosen strips (for the integrator's real-driver check — **you
  do not load ASIO drivers**; the integrator tests ASIO and WASAPI in duplex with the interface
  that is plugged in);
- a *Ronda 46* item in `docs/beta-checklist.md` with what only the owner can confirm (his
  interface, a band recording several inputs at once).

## `grooves` — a groove library of our own, and saved grooves (ADR 0178; schema 98)

**The spec** is BACKLOG §6n items 49 and 50 (and its introduction: what Superior Drummer and
EZdrummer have). **Free forever** (memory `decision-packs-always-free`), **CC0, written by us**:
never copied or transcribed from a commercial library.

What exists (verify): no pattern library. `Clip.groove` / `core/groove.rs` (ADR 0069) is a
**timing feel** and its UI already uses the word «Groove» — ADR 0178 must name the new thing so a
user never meets two different things called the same (propose two or three namings with your
recommendation in your first report; the integrator asks the owner). The nearest models: user
instrument presets on disk (`views/inst/mod.rs` `user_preset_dir`), the preset browser (ADR 0101),
the clip browser's drag of a linked copy (`views/clip_browser.rs`, `ui/src/links.rs`
`place_linked_copy`), the sample browser's drop targets (`samples_drop.rs`), pattern mode's
`audition()` (`pattern.rs`, plays a window through the track's chain at the song's tempo), MCP's
`write_drum_pattern` (`cantus-ai/tools_notes2.rs`). Tympanum's pieces and articulations with their
keys: `KitDef` (`tympanum_kit.rs`, `tympanum_studio.rs`).

1. **ADR 0178 and the types first** (commit, then tell the integrator — `drum-song` builds its song
   blocks on them): a groove is **kit-independent** — rows are roles (kick, snare and its strokes,
   hi-hat closed / open / pedal, toms by height, crash, ride bow / bell, …) mapped at placement to
   the target track's kit (Tympanum's pieces and articulations, a GM map, the track's own drum
   names); steps carry ticks, velocity and micro-timing; metadata: style, meter (4/4, 3/4, 6/8,
   12/8 …), feel (straight, swing %, shuffle), tempo range, section kind (intro, verse, pre-chorus,
   chorus, bridge, fill, ending), intensity, bars, tags. A lookup the song blocks need: *the grooves
   of a style and kind*, *the fills of a style, meter and length*. A text format a person can read
   and diff.
2. **The library's content** (the heart of it; quality over count): at least 20 styles, each with
   an intro, two verse grooves, a chorus, a bridge, an ending and at least four fills (a beat, half
   a bar, a bar, two bars): worship (4/4 build and the 6/8 ballad), pop, rock, hard rock / metal
   (double kick), punk, funk, soul / R&B, gospel, hip-hop, trap, house, techno, drum and bass,
   reggae, ska, cumbia, bossa nova, samba, jazz swing, blues shuffle and 12/8, country train beat,
   march, waltz. Played as a drummer plays: four limbs, ghost notes, hi-hat dynamics, accents,
   humanised timing within a style's feel. **A validator** (a test) checks every groove parses,
   is playable by four limbs, its fills end on the bar, its metadata is complete, and its CC0
   header is there. **A listening page** per style, rendered through Tympanum (and a GM kit), for
   the owner (`F:\projects\cantus-work\listen\r46-grooves\`).
3. **The browser:** a *Grooves* panel (in the browser's tabs) filtered by style, meter, feel,
   section, intensity and tempo, with search and tags; **preview** through the selected drum
   track's kit at the song's tempo (looping, one click to stop); **drag** onto the arrangement (a
   clip on the drum track under the drop, or a new Tympanum track) and onto the piano roll / drum
   grid at the drop; double-click places it at the playhead on the selected track. A mock-up of
   the panel to the integrator first (it is a new look).
4. **Saved grooves:** *Save as groove* on a piano-roll selection and on a clip — a name, style,
   section kind and tags — into the user's library (`data_dir()/grooves`), across projects, under
   *Mine*; rename, delete, reveal. **MIDI in and out:** a `.mid` dropped in becomes a groove (keys
   mapped back to roles by the GM map or the kit), and a groove exports as a `.mid` — tested with
   a `.mid` written by another program (bytes from outside), never only by our writer.
5. **MCP:** find grooves and place one (the MCP golden list updated).

**Done when:** an e2e test through `CantusApp::assemble` finds a groove by style, previews it,
drops it on a Tympanum track, and the render's onsets land on the groove's ticks at the song's
tempo (and on a GM kit's keys for a GM track); a selection saved as a groove survives a restart and
places in a second project; a third-party `.mid` imports; undo is one step for every placement;
shots of the panel in both themes, both languages, 100 % and 125 %; the listening pages; the
validator green on the whole library.

## `drum-song` — articulations under their piece, and song blocks (ADR 0179; schema 99)

**The spec** is BACKLOG §6n items 51 and 55. Two parts; the first does not need `grooves`.

**Part A — the articulations grouped under their piece (item 55). A mock-up first.**
Today (`views/drum_grid.rs`, ADR 0172) each articulation is its own row, named «Pieza · Golpe» and
often cut (*"Tom 1 · ty…rt.center2"*); a row is only a MIDI key (`Row { key, name, used }`), and the
grouping exists in `KitDef.pieces[].articulations[]`.
1. **A large, sharp mock-up** (Python or a shot of a prototype; Night and Paper, 125 %, never a
   magnified small picture) of the grid with a **parent row per piece that folds**: unfolded, the
   children read as their stroke only («Centro», «Aro», «Flam»…); folded, the parent shows every
   child's notes (how each stroke reads on one row — glyph or shade — is the design question);
   drawing on a folded parent writes the piece's main stroke, and the technique brush picks
   another. Show today's grid beside it. **Hand it to the integrator and wait for the owner's word
   before changing the look** (build the model and the folding logic meanwhile).
2. Then build it, **as a setting** (grouped / one row per stroke), the owner's pick by default and
   today's kept; for Tympanum, Pulsus, GM kits (keys grouped by piece) and a track's own drum names.

**Part B — song blocks (item 51), on `grooves`' types.**
1. **ADR 0179:** the drum part of a song as **blocks over the arrangement's sections** (ADR 0113,
   `Project::sections`): each block a groove (library or saved) laid as linked clips over its
   section (ADR 0037), with **Vary** (simpler … busier, a seeded, deterministic transform) and
   **Fill every 4 / 8 bars** (off, 4, 8; the fill's length; a crash on the bar after a fill as an
   option). Changing a block re-lays its clips in one undo step; **a clip the user edited by hand
   is never overwritten in silence** (decide how it shows and what re-laying does to it).
2. **Vary that sounds like a drummer:** simpler drops ghost notes, thins the hats, straightens the
   kick; busier adds ghosts, hat sixteenths, kick pickups and open-hat accents; the backbeat and
   the downbeat stay. Tests on the invariants (backbeat kept; density monotonic in the amount; the
   same seed, the same notes).
3. **Fills every N bars** from the library's fills of the block's style, meter and length,
   replacing the end of each phrase; tests that they land where asked and end on the bar.
4. **The view:** *Drum part from sections* on a drum track, and the blocks shown and edited where
   the user sees the sections (a lane over the drum track, or the inspector — mock it beside Part
   A's for the owner).

**Done when:** an e2e test through `CantusApp::assemble` takes a song with intro / verse / chorus
sections, makes the drum part, renders it (onsets where the grooves put them), turns *Vary* and
*Fill every 4 bars* on a block and finds the change only there, edits one clip by hand and re-lays
without losing it, and undoes everything back to the bit; the grouped grid's setting survives a
restart; shots in both themes, both languages, 100 % and 125 %; a listening page of a song laid
with Vary and fills (`F:\projects\cantus-work\listen\r46-drum-song\`).

## `clip-make` — a clip from a selection, then *Make… riser* (ADR 0180; schema 100)

**The spec** is BACKLOG §6m item 47; read it whole.

What exists (verify): bounce (`cantus-ui/src/bounce.rs`: `Through { Source, Inserts, Strip }`,
`Range { Track, Clips, Time }`, `start` / `commit`, one `Batch` with `InsertAudioSource` + track +
`InsertClip`; `freeze_view::bounce_selection`); renders in `cantus-engine/src/freeze_render.rs`
(`render_tapped`, `TapOptions::bounce`); the audio editor's `to_new_clip` (`editor_act.rs`);
**a derived clip that keeps its source and re-renders already exists for pitch editing**
(`AudioRegion::pitch`, ADR 0054, `cantus-engine/src/pitch.rs` `PitchService`: the old render or the
source plays while a new one is made, never silence) — the model to follow. DSP:
`stretch.rs` (Repitch through a curved `stretch_map::Map`), `psola_offline.rs` (a time-varying
ratio with formants), `filter::Svf`, `reverb`, `delay::StereoDelay`, `latitudo` (width),
`lapsus` / `fractus` for the later generators. Sections and markers: `Project::sections`,
`Project::markers`. Tests: `cantus_dsp::pitch::testkit::measured_f0`, `stretch::measure::cents`.

1. ***Clip from selection*** (ADR 0180): a time range of audio clips (the arrangement's time
   selection, the audio editor's selection) or the **selected notes** of an instrument's clip
   becomes a new audio clip beside the source (on a new track by default), in one undo step. Notes
   render through their instrument and its strip's effects (bounce's `Through::Strip`), so what you
   hear is what you get. Reachable from the clip's menu, the time-selection menu, the piano roll's
   selection (the piano roll has no right-click menu — right-click erases; use its selection
   readout and overflow menu, do not change the right-click), the audio editor, and a key
   (`keymap.rs` `FILE_VERSION` 21).
2. ***Make… riser***, a **derived clip** that keeps its source and its settings (schema 100) and
   re-renders off the audio thread on a change, never playing silence meanwhile: the pitch rises
   over its length (semitones, a curve, formants kept or not), a filter opens, reverb and delay
   grow, the stereo widens, a hard cut at the end with an optional beat of silence; its length in
   bars, aimed to end on the next section, marker or the playhead. Presets; **the owner's ear
   decides the defaults** — a listening page of the presets on a few sources (a pad, a vocal, a
   drum loop) to `F:\projects\cantus-work\listen\r46-clip-make\`.
3. **A mock-up of the *Make…* panel** to the integrator first (it is a new look), then build it.
4. **Then, in the same model, as time allows and in this order:** reverse reverb swell,
   downlifter, reverse, tape stop, stutter / gate build. What is not built stays in BACKLOG §6m
   item 47 with the model ready for it.

**Done when:** e2e tests through `CantusApp::assemble`: an audio range and a note selection each
become a clip that nulls against bouncing the same range (to the bit, or the bounce's own tolerance
named); the riser's pitch at its end is within a cent of its setting, its filter opens (the
centroid rises), it ends on the next section's downbeat with silence after the cut **to the bit**;
changing a setting re-renders without a gap of silence; save, reload and undo exact; every
generator built has its own measured e2e; the shots; the listening page.
