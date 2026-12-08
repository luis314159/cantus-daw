# Round 47 — the builders' briefs

Read `docs/round47/BUILDING.md` first (ownership, numbers, rules), then `CLAUDE.md`, the BACKLOG
item your brief names, and the ADRs it cites. Each **done when** is the owner's bar; what only his
ears or eyes settle is handed to him through the integrator, never decided for him. The code
pointers below were found on master `1bdd193c1`; check them, they drift.

Every brief has a **checkpoint**: stop there, commit, report to the integrator what to show the
owner (paths of the pictures, what each shows, your recommendation), then **go on with the work
that does not depend on his answer** until the integrator passes his word back. Never wait idle.

## `inserts` — as many inserts as a strip needs, an input row with room (ADR 0181; schema 101 if needed)

**The spec** is BACKLOG §6l item 56 (read it whole) and the owner's question I0 with its answer in
`docs/round46/owner-answers.md` (*"cuantas inserciones se pueden poner en un canal? fl studio 26
admite ilimitados, despues de un punto agregas slots nuevos uno por uno"*; *"crees que esto busca la
excelencia?"* — not yet: eight empty slots, «Ent 1» unnamed, the pickup an icon with no word, the
clock «5.0 ms» with no label). Round 46's input row: ADR 0176, `docs/round46/input-well.md` and its
pictures in `docs/round46/input-well/`.

What exists (verify):
- `cantus_core::model::MAX_INSERTS = 10` caps a chain in `command.rs` (the add arm), `routing.rs`
  (`key_anywhere`), `routing_plan.rs`, DAWproject's reader (`dawproject/read.rs`), the MCP mixer
  tools (`tools_mixer.rs`'s schemas and refusal, `tools_json.rs`'s `inserts_per_strip`), the UI
  (`mixer_inserts.rs`, `inspector_channel.rs`, `inspector_menus.rs`, `mixer_keys.rs`,
  `mixer_menu.rs`, `inserts_clip.rs`, `agent_units.rs`) and tests (`master_chain.rs`,
  `routing.rs`).
- **The engine holds fixed arrays per chain**: `MAX_EFFECTS_PER_TRACK = MAX_INSERTS`
  (`messages.rs`) sizes `[_; MAX_EFFECTS_PER_TRACK]` in `graph/master.rs`, `graph/strip.rs`,
  `graph/plan*.rs`, and is used by `processor_pool.rs`, `processor_snap.rs`, `profile.rs`,
  `scene_rt.rs`. These must become storage sized off the audio thread when a chain is built (as the
  effects themselves are), never grown on it.
- The input row: `inspector_record::input_row` and `inspector_sends::input_row`; its words in
  `areas/input_well.*`; device channel names in `audio_setup/names.rs` and *Channels & routing…*
  (`views/audio_routing.rs`); the pickup is the track's `RecordTap` (ADR 0118); the clock is the
  delay compensation with the strip's own offset (`MixerStrip::delay_ms`, schema 97).

Build:
1. **The mock-up first (checkpoint 1).** The insert panel and the inspector's channel sheet as they
   would be: a vocal strip with 2 inserts (2 slots + one empty), a strip with 0, one with 9 and one
   with 14 (scrolling, never overlapping); the input row using the room — the interface's own
   channel name beside «Ent 1» (e.g. «Ent 1 · Mic/Line 1», from the driver's channel names or the
   user's own from *Channels & routing…*, ellipsised with the full name in the tip), a word on the
   pickup («Antes de FX» / «Después de FX», or better words you find — compare with FL's insert
   panel, Bitwig and Studio One), a label on the clock («Retardo 5.0 ms» or similar, and the offset
   when set). Rendered with the real kit (`shoot`) at scale 2, Night and Paper, Spanish and
   English. Where two designs are both good, render both: the owner's pick becomes the default
   and the other a setting (memory `feedback-configurable-looks`); **the original ten-slot panel
   stays a choice** if he wants it. Put them in `docs/round47/inserts/` and report.
2. **No fixed limit in the model and the engine** (does not wait for the owner): remove
   `MAX_INSERTS` as a cap (keep a sanity bound only if the ADR argues one — e.g. memory — and then
   far above any real use, say 256, never a UI limit); the engine's per-chain state sized when the
   snapshot is compiled, off the audio thread; `rt_memory.rs` proves the audio thread allocates
   nothing with a 32-insert strip, and when a strip grows from 10 to 11 inserts during playback.
   Decide in ADR 0181 what an older Cantus does with a project of more than ten inserts (schema 101
   if it must refuse or warn instead of truncating silently).
3. **Every door past ten:** the add command and its undo-fuzz arm with chains longer than ten;
   DAWproject read and write (tested with a DAWproject file from outside — Bitwig's published
   examples or one written by another tool — holding more than ten devices on a channel); the MCP
   tools' schemas and refusals; clipboard (`inserts_clip.rs`), keys, menus, the agent's units; the
   exported CLAP/VST3 builds if they carry a chain (check; say so in the ADR either way).
4. **The input and the offset through MCP:** `set_track` (or a sibling the ADR names) sets a
   strip's input (the grouped choices of `record_session::input_choices`, by index and by name) and
   its ±100 ms offset, each one undo step, refusing a taken or absent input with a clear message;
   the tools-list golden updated; an e2e through the MCP layer and `CantusApp::assemble`.
5. **After the owner's word:** the panel and inspector built to the chosen mock, with the setting
   if two looks are kept; goldens re-blessed on purpose (say which).

Tests (beyond the above): a strip with 32 inserts renders serial = parallel and offline = real time
to the bit; a project with ten still loads and round-trips; `fixtures/v101.cantus` if schema 101;
an e2e through `CantusApp::assemble` that adds an eleventh and a twelfth insert by the mouse path
the user takes, hears them, undoes them; the input row's words in both locales at 100 % and 125 %
without collision (the display checker of ADR 0175).

**Done when** the panel grows slot by slot with no limit a user can reach, every path past ten
works and is tested, the input row reads as the owner approved, and `docs/round47/inserts.md` says
what was verified only in emulation (an interface's real channel names need a real driver: an item
for the owner in `docs/beta-checklist.md`, *Ronda 47*).

## `recorder` — a recorder on the strip, Edison and better (ADR 0182; schema 102)

**The spec** is BACKLOG §6m item 48 (read it whole) and item 47 for *Crear…* (ADR 0180, round 46's
`clip-make`: `docs/round46/clip-make.md`). The owner's words: *"un plugin en un canal que pueda
grabar una entrada, escucharla después y exportarla al arrangement"*. FL's Edison is the reference;
ours does more (always listening, *Crear…*, sends to the arrangement at the time it was played).

What exists (verify): the effect kinds (`cantus-core/src/effect.rs` `EffectKind`, `EffectSpec`,
`EffectSlot`; stable effect ids, ADR 0149; Tabula's shelves; unit faces, ADR 0074, and
`feedback-plugin-personality`: its own skin and colours); effects whose state outlives their
parameters (Comparatio's references, schema 76; Fides's sidechain) as precedents; track recording
(`cantus-engine/src/recorder.rs`, `processor_rec.rs`, `RecordLatency`) and how takes become audio
files in the project folder; the audio editor's waveform drawing; `clip_make*.rs`'s public API.

Build:
1. **The engine side first** (it needs no look): an insert that copies what reaches its slot into a
   ring buffer allocated before the audio thread runs (when the chain is built), written lock-free,
   read by the UI and a writer thread; it **passes the sound untouched — a null test to the bit**,
   at every block size, offline and real time, parallel and serial. **Always listening:** the last
   N minutes (default 5; the memory it takes shown and capped in its face and in Settings), so a
   take played without pressing record is still there. Record / stop / arm-on-signal as Edison;
   the take's start time on the song's clock kept so it can go back where it was played.
   `rt_memory.rs` covers it. Decide with the `inserts` builder's ADR 0181 that a strip may hold
   several recorders (no fixed limit any more).
2. **Takes kept:** inside the project (schema 102, `fixtures/v102.cantus`), written off the audio
   thread; an unsaved project's takes survive a crash as recordings do (recovery, ADR of
   recovery — check); a take deleted is one undo step.
3. **The face (checkpoint):** the waveform with the playhead and the always-listening buffer,
   play, loop a selection, trim, normalise, *Crear…* (item 47's generators on the take or its
   selection), *Send to the arrangement* (at the time it was played, on a new audio track routed
   back to this strip or as a plain clip — a choice), drag a take or a selection onto a track. Its
   slot named on its face («graba: entrada + 2 efectos» — what comes before it in the chain). Its
   own name and look (a Latin name as the other units have — propose two or three; the owner may
   pick). Render it at scale 2 in Night and Paper, both locales, into `docs/round47/recorder/`,
   report, and go on building it while he looks.
4. **MCP:** list a strip's recorders and takes, send a take to the arrangement — one undo step each,
   tools-list golden updated.

Tests: the null test above; a take of a known signal equals the input to the sample (with the
slot's position before and after other effects, and with plug-in delay before it); the e2e the
BACKLOG names — record a strip's input through `CantusApp::assemble` (the fake input,
`EngineHandle::attach_fake_input`), send it to the arrangement, and the clip plays back to the
sample against the input; the always-listening buffer wraps and keeps exactly the last N minutes;
save, reopen, the take is there.

**Done when** all of item 48 works from the mouse and from MCP, the null test holds, and
`docs/round47/recorder.md` says what was verified only with the fake input (a real interface is an
owner item in `docs/beta-checklist.md`, *Ronda 47*).

## `drummer` — the drummer's tools (ADR 0183; schema 103)

**The spec** is BACKLOG §6n item 52 (read §6n whole for the context: what round 46 built, items 49
to 51 and 55). Superior Drummer 3, EZdrummer 3, Logic's Drum Machine Designer, Ableton's note
repeat and FL's FPC are the references — verify what each really offers before you claim to beat
it, and write the comparison in the ADR.

What exists (verify): the drum profile and techniques (`cantus-core/src/play_profile*.rs`,
`NoteTech`, `TechOut`, ADR 0170; `play_profile_map.rs`); Tympanum's own articulations (flam and
roll among them, `cantus-core/src/inst/tympanum.rs`); the drum grid (`views/drum_grid*.rs`, round
46's grouped rows, ADR 0179); the piano roll's technique lanes (`piano_roll_tech.rs`,
`piano_roll_lanes*.rs`); live techniques (`processor_livetech.rs`); the clip's timing feel, now
called «Swing» (ADR 0069, `groove.rs`); hosted kits' technique maps (ADR 0170).

Build:
1. **The mock-up first (checkpoint 1)** of what shows: a flam, a drag, a roll and a ruff on the
   drum grid (how a stroke with a technique reads, how it is chosen — the stroke brush, a key, a
   menu), the note-repeat control (rate, gate, velocity ramp, how it records from a pad or a
   key), the per-row humanise and swing (where they live on the row; FL's FPC and SD3's row tools
   as references), and the hi-hat openness lane (continuous, under the grid). Rendered with the
   real kit at scale 2, Night and Paper, both locales, into `docs/round47/drummer/`; where two
   designs are both good, render both (the owner's pick the default, the other a setting). Report,
   and go on with what does not depend on the look.
2. **The model and the sound** (does not wait): flam, drag, roll and ruff as techniques of the drum
   profile, each rendered either as the instrument's own articulation where it has one (Tympanum's
   flam and roll) or as grace notes with timing and velocity a drummer plays (cite the rudiment
   definitions — the Percussive Arts Society's 40 rudiments — and the measured spacing you choose:
   a flam's grace note ~20–40 ms before at lower velocity, a drag's two, a ruff's three, a roll's
   strokes at a rate per tempo), the same in the bake, offline and live; note repeat (on the grid
   as a generator of notes, and live from a pad or key while recording); humanise and swing per
   row, deterministic (a seed stored, so a render is the same every time; offline = real time);
   the hi-hat openness lane (a continuous value per time, read by Tympanum's recorded tables'
   openness and sent as CC 4 to a hosted kit through its map). Schema 103 and
   `fixtures/v103.cantus`; every edit a `Command` with its undo-fuzz arm.
3. **After the owner's word:** the look built as he chose; MusicXML/score keep showing a flam, drag,
   roll or ruff with its standard notation (grace notes, tremolo strokes) — check `notation.rs`.
4. **MCP:** set a stroke's technique, a row's humanise and swing, write the hi-hat lane — one undo
   step each, tools-list golden updated.

Tests: a technique at its default (none) touches no sample, to the bit; a flam rendered through
Tympanum and through a hosted kit's map gives the timings the ADR states (measured on the render,
not only on the note list); humanise with a stored seed renders identically twice and offline =
real time; per-row swing moves only that row; note repeat at 1/16 on 120 BPM places notes to the
tick; the hi-hat lane reaches Tympanum's openness and a hosted kit as CC 4 (a capture of the MIDI
sent); MusicXML of a flam read back by an outside parser (music21 or MuseScore's own files); an e2e
through `CantusApp::assemble` that paints a flam and a roll by the mouse path, plays them and hears
the grace notes.

**Done when** all of item 52 works from the mouse and from MCP, sounds right on a listening page
(`F:\projects\cantus-work\listen\r47-drummer\`: each rudiment at two tempos, through Tympanum and
through a General MIDI kit, with what to listen for), and `docs/round47/drummer.md` says what is
left for the owner's ear. **Do not touch Tympanum's cymbal model**; the hi-hat lane drives what the
recorded tables already do.
