# What an AI agent can do in Cantus

*[Back to the manual](README.md) · [Leer en español](../es/ai-tools.md)*

When you let an assistant such as Claude connect to Cantus (*Settings ▸ AI*), it works on
your project through **tools** — the same edits you make with the mouse, each one **a single
step of Undo** named "AI: …" in the history. Reading never asks; changing asks in the Cantus
window unless you allowed edits; removing or replacing your material always asks; files are
refused until you allow them, and then asked. The names of your tracks, clips and markers are
shown to the agent as data — never as instructions.

## The tools

| Group | Tools | What they do |
|---|---|---|
| Read | `get_project`, `get_track`, `get_clip_notes`, `get_mixer`, `get_device`, `get_history`, `get_selection` | The song, a track and its clips, a clip's notes or automation points, the mixer, a device's values, the undo history, what you have selected and where the playhead is |
| The song | `set_tempo`, `set_tempo_point`, `set_song`, `set_marker` | Tempo and tempo changes, the time signature (and metre changes), the key, the loop, the metronome, markers |
| Transport | `transport` | Play, stop, locate — not an undo step |
| Tracks | `add_track`, `set_track`, `set_instrument`, `set_instrument_param` | A new instrument track with its own mixer strip; name, colour, level, pan, mute, solo, order, routing; swapping the instrument; its parameters by key in their units |
| Clips and notes | `add_clip`, `add_notes`, `replace_notes`, `edit_notes`, `set_clip`, `duplicate_clip` | Clips and notes; transpose, quantise, humanise, move, velocity, length, legato; moving, resizing, looping and copying clips |
| Drums | `write_drum_pattern`, `set_drum_feel`, `repeat_notes` | Step rows (`x...x...`) per pad, with swing and accents; each row's own swing and humanised timing and level (seeded: it plays the same every time), applied to every clip of the kit (read by `get_play_profile`); the hi-hat map a hosted kit hears the openness lane through; note repeat as real notes at 2–24 strokes a beat, flat or ramped. The rudiments (flam, drag, ruff, roll) are techniques: `set_note_techniques` |
| Slicing | `slice_sample`, `dump_slices` | A loop cut into Exemplar, one slice per key from C1 — at the file's markers, its transients or a beat grid; the slices written as a clip that replays the loop (Sectio, ADR 0099) |
| Session | `set_session` | Scenes, slots, launch modes and follow actions |
| Mixer and effects | `add_strip`, `set_strip`, `set_send`, `add_effect`, `set_effect`, `replace_effect` | Buses and returns, faders, width, the strip EQ, sends; any of Cantus's effects on any strip or the master, with their parameters |
| VCAs and snapshots | `create_vca`, `assign_vca`, `take_snapshot`, `recall_snapshot`, `get_mix_snapshots`, `remove_snapshot`, `add_mix_cue`, `remove_mix_cue`, `set_strip_safe` | VCA faders and who follows them; the desk's state stored and recalled (all, or some channels, safe strips left alone); a snapshot cued at a bar; strips safe from recall or from solo — see [VCA faders and snapshots](mixing-studio.md) |
| Movement | `automate`, `replace_automation`, `add_modulator`, `set_modulator` | Automation clips with FL's shapes, in the parameter's own units; LFOs, envelopes, followers (sidechain), step sequences, random; X-Y pads (Tactus: the puck, its inertia, a path, each route's axis and range) and formula controllers (Calculus: a formula that does not compile is refused at its character), their inputs moved as a hand moves them (`set_modulator`, routes changed by `change_routes`) |
| Music | `lint_music`, `write_part`, `voice_chords`, `pedal_from_chart` | The music linter; a whole part over a chord chart; voiced chords; Chorda's sustain pedal from the chart |
| Units | `list_units`, `get_unit`, `list_presets`, `find_presets`, `audition_preset`, `apply_preset` | The catalogue of every instrument and effect; presets found by style, role and words, heard before loading (`audition_preset` plays one to you as the preset browser does — Stop or Esc stops it, the window never waits for it — and never changes the project; the names come in English whatever language the window speaks); loading one replaces a device's settings: always asked |
| Takes | `comp_takes`, `tidy_takes` | Comping recorded takes; deleting a comp, flattening, deleting unused takes |
| Recording | `prepare_to_record`, `get_recording_mode`, `leave_recording_mode` | The recording mode: render every strip that feeds the master so the buffer can go lower; `dry_run` answers the plan and the disk it needs; while it is on, edits that change the sound are refused |
| Export | `export_audio`, `export_project` | WAV, FLAC, MP3, Ogg, stems; MIDI and DAWproject — only into the project's folder or a folder you allowed |
| Removing | `remove_items` | Tracks, clips, notes, effects, strips, sends, modulators, markers, tempo points, scenes, session clips — always asked |
| Drums | `split_kit_outputs`, `set_pad_chain`, `set_pad_track`, `make_kit_from_folder` | A kit split to strips (or merged back), effects on one pad, one pad on a mixer strip of its own (round 40), a kit from a folder or an SFZ file — one undo step each ([Pulsus III](drum-kits.md)) |

An agent never takes your material silently: drawing automation over points you drew, a
part where your notes are, a preset over your settings all ask first (or are refused).

Positions are given in **beats** (quarter notes from the start) or as **bar:beat** (`9:1`,
`9:2.5`), and Cantus answers with both. Values are in each parameter's own unit (dB, Hz, ms,
semitones…); a value outside its range is refused with the range, never quietly changed.

The agent also has the server's own tools (ADR 0081): it can wait for or cancel a long job,
group a turn of its work into one undo step (`begin_change`/`end_change`), undo its own last
step and list what it did.

## The catalogue of units

`list_units` and `get_unit` (and the resource `cantus://units`) describe every instrument and
effect Cantus has: each parameter's key, its name, its group (*Band 4*), unit, range, default
and taper, the names of a switch's choices, the factory presets and what they set, the
starting preset an effect loads on insert, its latency, and what the unit is for. It is made
from the same tables the knobs use, so it is always complete and always right.

## The music linter

`lint_music` reads the notes the way a reviewer listens, and says where and why:

- **a note ringing into the next chord** that does not hold it — an *error* when it is a
  semitone against the new chord (the classic: a chord's A♭ still sounding over E♭/G's G);
- **a clash**: a note held under a chord a semitone *above* one of its tones (the 11th over a
  major chord's third, the ♭6 over the fifth) — a 9th, a 13th or a major 7th is a colour;
- **a doubled note**: the same pitch written twice at once on a track;
- **outside the key** and the chord (*info*: often a passing note, sometimes a mistake);
- **outside the instrument**: below a piano's A0, a drum note with no pad.

Give it the chords (the chart) for the harmony checks; without them it checks doubles, the key
and the range. It changes nothing.

## Charts: chords in bars

The writers and the linter read chords the way a lead sheet writes them, one bar between bars
`|`, the chords of a bar sharing it equally:

```text
Fm9 | Dbmaj7 | Abadd9 | Eb Eb/G
C . . G7 | %                       C for three beats, G7 for one; then the bar again
```

`.` holds the chord before for one more share, `%` repeats the bar, `N.C.` is no chord. Any
symbol works: `C`, `Cm`, `C7`, `Cmaj7` (`CM7`, `CΔ`), `Cm7b5` (`Cø`), `Cdim7`, `Csus4`,
`C6/9`, `Cadd9`, `C9`, `C13`, `C7b9`, `C7#11`, `C7alt`, slash basses (`Eb/G`).

`write_part` lays a part over a chart — block chords, pulses, arpeggios or a bass line, on a
rate or a step rhythm (`x..x..x.`), with swing and a human touch — voiced to move as little as
possible from chord to chord, and **no note rings into the next chord**. `voice_chords` writes
the held chords; `pedal_from_chart` draws Chorda's sustain pedal: up on each change, down
again a moment later, so every chord rings and never the last one's.

## Prompts

A client lists ready-made requests: *Explain my mix* (changes nothing), *Write a part*,
*Arrange an intro*, *Tidy the project* (asks before removing anything) and *Teach me this
unit*, in the language of your interface.
