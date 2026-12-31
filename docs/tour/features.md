# Everything Cantus does

[Cantus](../../README.md) · [The tour](README.md) · [Instruments](instruments.md) · [Effects](effects.md) · [Every feature](features.md) · [In depth](in-depth.md)

**Engine.** Real-time audio on WASAPI / CoreAudio / ALSA through `cpal`, with an audio thread
that never allocates, locks or panics (ADR 0005). Offline WAV export bit-identical to
playback. Plug-in delay compensation per routing edge (ADR 0018); the playhead and recording
follow what is heard; a bypassed latent effect keeps its latency (ADR 0022). A recorder on
every strip and the master.

**Instruments** (ADR 0023). Unda (wavetable, additive and granular; imports Serum and Surge
tables), Calor (five self-oscillating zero-delay filters, seeded voice cards), Modulus
(8-operator FM that reads and writes DX7 SysEx), Exemplar (SFZ, Decent Sampler, SF2/SF3,
WAV/AIFF/FLAC/Ogg), Gravis (808, 303-style and string bass), Organum (tonewheels and rotary
speaker), Lamina (tine and reed electric piano), Pulsus II (layers, round robin, 808/909 and
modal voices, 16 choke groups), Chorda (a modelled grand piano, or recorded pianos with their
own mixer and a strip per microphone; ADRs 0123, 0125), Tympanum (an acoustic drummer: modelled
kits heard through microphones you move, six recorded multi-mic kits on demand, a bleed matrix,
each mic on its own strip; ADR 0124), Fides (a physical-modelling resonator; ADR 0150), Arcus
(modelled bowed strings; ADR 0157), Halitus (a modelled saxophone, in its first version; ADR
0193), plus Firmus, the built-in polysynth.

**Editing.** Arrangement with per-track heights, icons, time selection and clip editing
(split, glue, trim, slip, repeat, per-clip mute, colour and name); linked clips, the clip
browser and its paint tool (ADR 0037); copy and paste between projects (ADR 0036). Piano
roll with FL-style tools, clipboard, quantize, slicing and a velocity lane. A channel rack
where a step *is* a note. MIDI recording with one undo step per take; the computer keyboard as a MIDI
controller; hardware MIDI in.

**Mixer** (ADRs 0014–0016, 0041–0045). Strips, buses, sends before or after the fader,
cables drawn under the desk, the routing matrix, solo with connected routes, a three-band
channel EQ, a dry/wet per insert slot, ten slots per strip, multi-selection with ganged
faders, submixes, docks, groups with colours, a pan law per project, width and polarity.

**Effects** (ADRs 0017–0018, 0026). The forty-three above, each in a window with presets, A/B, a display
that is the control and a face of its own (ADRs 0074, 0115), plus the older Reverb, edited in the inspector;
design notes in `docs/plugins/`.

**Recording mode** (ADR 0092). *Prepare to record*: every strip that feeds the master (a bus
with what it sums, a return with its sends) rendered after its inserts, sends and effect
automation and before its fader, streamed from disk by a reader thread with no I/O on the
audio thread; armed tracks, monitored tracks and outboard gear stay live; master live or
baked; mix controls live or locked; low-latency monitoring forced on; an edit lock that
names what it refuses; never an undo step, never saved; agents `prepare_to_record`,
`get_recording_mode`, `leave_recording_mode`.

**Studio mixing** (ADR 0093). VCA strips (nested, two per member, a group's VCA; mute and solo
follow), mixer snapshots (all or chosen channels, recall-safe and solo-safe strips, A/B,
update), scene cues on the timeline compiled into ordinary automation.

**Audio editor** (ADR 0096). Destructive edits as new content-addressed files, one undo step
each: cut/copy/paste/delete, trim, silence, fades (five curves), gain, normalise (peak, RMS,
LUFS), invert, reverse, DC, remove silence, noise reduction by profile, spectral region
attenuation, declick, repair; zero-crossing joins with a 3 ms crossfade; markers, regions and
loop points saved with the file; selection to a new clip; *Remove unused audio…*.

**External gear and surfaces** (ADRs 0094–0095). External instrument and effect units with an
automatic latency ping measured to the sample and fed to delay compensation; Mackie Control
(with extenders) and HUI, byte-exact codecs, motor faders, V-Pots, banks, scribble strips,
meters and the timecode display, a virtual unit of each for testing.

**ARA 2** (ADR 0097). ARA 2 plug-ins bound to audio clips (VST3), each rendering its region on
a render thread, the plug-in's editor opened from the clip, each edit gesture one undo step,
archives saved with the project; in Cantus's own process.

**Session** (ADRs 0076–0077). Clip slots and scenes beside the arrangement, launched on the
song's grid; gate, legato, follow actions, per-clip envelopes, scene tempo and metre;
capture, arrangement record; the keyboard, MIDI learn, Launchpad Mini MK3 / X / Pro MK3,
APC mini mk2 and APC40 mkII.

**Sync** (ADRs 0078–0079). Ableton Link (tempo, beat, start/stop), MIDI clock and MTC in
and out, a per-port offset.

**MPE** (ADR 0080). Per-note bend, pressure and timbre from the controller, recorded on each
note, edited in the piano roll, played by the native instruments and sent to MPE plug-ins.

**AI** (ADRs 0081–0086). An MCP server (both protocol generations, a door on `127.0.0.1`
off by default, the `cantus-mcp` bridge) with about sixty tools, each change one undo step:
the unit catalogue, the music linter, part and chord writers, listening with numbers and
masking, mix targets; the mastering assistant (nine platforms, A/B at matched loudness);
stem separation by HT-Demucs and audio to MIDI by Basic Pitch, our pitch tracker and our
drum detector, in the `cantus-ml` helper process on ONNX Runtime.

**Score** (ADR 0075). A clip's or a track's part engraved beside the piano roll or in its own
pane, edited on the staff; MusicXML 4.0 in and out, vector PDF and printing. The pane reads
several tracks, a folder or the whole song as a conductor's score (ADR 0202).

**Sounds** (ADRs 0030, 0042, 0050). Sound packs downloaded on demand and checked by SHA-256,
CC0 or CC BY with credit; long samples streamed from disk through a sample cache.

**Standards** (ADRs 0019–0021). CLAP and VST3 hosting with a crash-proof scanner, the
plug-ins out of process by default (ADR 0063); our effects
as CLAP/VST3 (`crates/cantus-plugins`); MIDI files, stems and DAWproject.

**Project.** One command bus for every change, with unlimited undo/redo and an audit log
(ADR 0004). Versioned JSON projects with SHA-256 integrity, schema migrations, atomic saves
and autosave (ADR 0006).

**Interface** (ADRs 0007, 0009, 0010, 0024, 0046). English and Spanish, names in any script;
every shortcut rebindable in `keymap.toml`, with presets modelled on FL Studio, Ableton Live
and Bitwig; named layouts; thirty-four themes and the appearance settings above; one text field
everywhere (Enter or a click elsewhere keeps what you typed, Esc puts it back).
