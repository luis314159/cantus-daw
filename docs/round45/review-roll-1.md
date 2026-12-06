# Round 45: the piano roll's first integrated review (2026-12-06)

Three read-only reviewers looked at `r45/integration` at 77b68acd0. That tree held `roll` up to 3d922032d, all of `roll-views`, `looks`, `tympanum`, `polish` and the integration's note-name swaps.
- **A:** correctness and real time.
- **B:** reachability and tests.
- **C:** formats, interfaces and words.

Nothing was run, and every finding is from reading the code. **The fixer confirms each one with a failing test first**, then fixes it. A finding the test disproves is written down as such, never silently dropped. The owner's bar is *"el piano roll dinámico necesita una calidad excelente"*, so every confirmed finding is fixed this round (no leftovers).

## Who fixes what

- **`fix-engine`** (branch `r45/fix-engine` from r45/integration): engine, core, project and score items.
- **`fix-ui`** (branch `r45/fix-ui` from r45/integration): the piano roll's, tab's, drum grid's, clipboard's and live zone's UI items.
- **`roll` (second session)**, on r45/roll after its tuning: the DSP items, since it owns those files.

## A: correctness and real time

| Id | Finding | Where | Owner |
|---|---|---|---|
| A-H1 | A live technique is lost on a track with note effects. `TrackSlot::sound`'s `m.live` branch calls `note_on` without `note_tech`, so the take carries the technique but what is heard does not. | graph/track.rs:517 | fix-engine |
| A-H2 | The live latch is set before recording, but the UI clears its state at record start, so what is heard and what is recorded split. The engine reports latches only while recording. | processor_livetech.rs:42-70, record_session.rs:586, live_tech.rs:65-81 | fix-engine (engine report) + fix-ui (UI sync) |
| A-H3 | The audio thread frees memory: a vanished slot keeps `tech_map`, and its reuse drops the last Arc on the audio thread (ADR 0005). | processor_snap.rs:85-91, 135, 184-200 | fix-engine |
| A-H4 | A map left after an instrument swap sends key-switch notes into a native instrument. Compile the map only for `InstrumentSpec::External` (and/or clear it on swap). | track.rs:285-325, snapshot.rs:497 | fix-engine |
| A-M1 | "Only on change" is broken: a new Arc per compile means `opt_arc_eq` is always false, so key-switch/CC/PC are re-sent after any edit. Offline and real time then differ. | snapshot.rs:497, processor_snap.rs:135 | fix-engine |
| A-M2 | Live notes on a hosted mapped track never send the map. The Expression Map's remote keys become a live zone that swallows the library's own key-switches. | processor_msg.rs:609-612, expressionmap.rs:204-210 | fix-engine |
| A-M3 | Hammer-on, pull-off or slide ends the wrong note in a chord: it ignores `NoteTech::string`. | exemplar_art.rs:407-426 | roll |
| A-M4 | Arcus carries a harmonic or col legno tratto across a slur (`glide_to` never updates `harm`/`wood`). | arcus_voice_run.rs:174-179, 490+ | roll |
| A-M5 | A track's own technique is always treated as Stroke; `OwnTech::group` is never read. | play_profile.rs:60-69 | fix-engine |
| A-L1 | Plucked techniques are applied to release-trigger layers (the dead note's scrape repeats at note-off). | exemplar_trigger.rs:119, 302-305, 380-383 | roll |
| A-L2 / C-4 | Technique values are never range-checked (`bend=30000` reaches the DSP; exp2 overflow). Clamp or refuse against `Param::range` in `from_words`/`apply`/MCP, one check for all. | play_profile.rs:802-813, tools_tech.rs:231 | fix-engine (parse); roll (a DSP guard too) |
| A-L3 | Tab tuning from a file is unvalidated: more than 9 strings panics `finger_chord`, and a capo over 24 underflows. Validate on load. | tab.rs:93-99, 217-303 | fix-engine |
| A-L4 | Pasting or moving clips between tracks skips `PlayProfile::keep` (`user:N` ids mean another technique on the target). | clipboard.rs:559, 612-650 | fix-ui (with B-M1) |
| A-L5 | MPE input skips the live zone. | mpe_live.rs:325 | fix-engine |
| A-L6 | `live_choice[slot]` is never reset when the slot is reused. | processor_snap.rs:85-91 | fix-engine |
| A-doc | ADR 0171 describes a scattering junction with a dashpot that the code does not have. Correct the ADR, or build it if the violin harmonic needs it. | arcus_voice.rs:160 | roll |

## B: reachability and tests

| Id | Finding | Owner |
|---|---|---|
| B-H1 | The drum grid shrinks to one row after the first note (used-rows only by default). You cannot draw a new piece, rows shift on delete, and arrow-key transpose and fit-on-open still use the full kit's axis. **Fix:** an empty or near-empty part shows the whole kit (or the kit's standard pieces); used rows plus a visible "+ row" affordance; `note_axis` uses the same axis as the screen. Draw into an empty kit in an e2e. | fix-ui |
| B-H2 | The brush follows you to other tracks and stamps techniques the target does not have (hidden field on piano or synth). The brush must be per profile: inactive or filtered when the track does not offer it, and visible. e2e through `interact`. | fix-ui |
| B-H3 | There is no way to remove a technique, and the per-note menu is the old bowed one for every instrument. Its `set_art` wipes a strummed note's direction and string. **Fix:** a per-note technique menu built from the track's profile, with toggles that can remove; brush/lane painting toggles; `set_art` must not wipe dir/string. | fix-ui |
| B-M1 | The paste report happens only in the piano roll, and only on the status line. The brief asks for a toast; the arrangement paste is silent. | fix-ui |
| B-M2 | The bass (Gravis) gets no tablature. Fretted basses must offer the tab. | fix-ui (profile line with fix-engine) |
| B-M3 | Strumming a selection of several chords collapses them into one. Strum each chord (group by start). | fix-ui |
| B-M4 | Spec items not built: drawn-line strum; strum accent and humanise as controls; technique parameters (bend amount, slide target) editable in the UI; the live zone's keys hidden in the roll. | fix-ui |
| B-M5 | Holding X for a dead note raises the typing piano's octave. Resolve the key conflict. | fix-ui |
| B-L1 | M can stop muting a mixer strip after the roll closes (stale `grid_rect` and profile). | fix-ui |
| B-L2 | A typed 0/1/2 in the tab waits for a repaint. The typing path has no tests. | fix-ui |
| B-L3 | Live techniques are applied to every armed track. | fix-ui |
| B-L4 | The pedal menu's label is blank for a hosted map's own technique. | fix-ui |
| B-L5 | The brush, strum settings and the tab lane's open state are lost on restart ("the last technique stays chosen"), and one `tab_open` switch covers every track. | fix-ui |
| B-L6 | Tab numbers overlap when zoomed out. | fix-ui |

## C: formats, interfaces and words

| Id | Finding | Owner |
|---|---|---|
| C-1 | "ord."/"nat."/"normal" do not cancel sul ponticello, sul tasto or flautando on MusicXML import. | fix-engine |
| C-2 | A bowed chord of three or more notes is exported as `<arpeggiate>` instead of its bow mark. Write `<arpeggiate>` only for plucked or strummed parts. | fix-engine |
| C-3 | Expression Map import drops slots by channel and status 0xA0/0xD0/0xE0 without telling the user. A wide hidden range can hide the playing range. The "skipped" message is wrong. | fix-engine |
| C-5 | MIDI 2.0: a short marcato is sent as accented staccato (should be Martellato 0x11/0x7). The variation nibble breaks pizzicato and others. 0x10/0x1 is not read as sustain. | fix-engine |
| C-6 | A vibrato wavy line over several notes marks only the first; trill lines import as vibrato. | fix-engine |
| C-7 | Strings are clamped to 1..7, and MIDI 2.0's string 7 ("other") is read as the seventh. | fix-engine |
| C-8 | SOURCES.md should say GPL-3.0-only for the MuseScore files. | fix-engine |
| C-9 | Spanish, one word per concept: «Ataque» (stroke) clashes with envelope attack; «Ligado» group against «Legato»; «Tablatura»/«Tab»; «Chop (golpe)»/«Chop»; «Sin» → «Sin cejilla». Update GLOSSARY.md. | fix-ui |
