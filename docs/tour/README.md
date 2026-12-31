# A tour of Cantus

[Cantus](../../README.md) · [The tour](README.md) · [Instruments](instruments.md) · [Effects](effects.md) · [Every feature](features.md) · [In depth](in-depth.md)

Every picture here is the program itself, drawn by Cantus on its own demo songs — nothing
mocked up. Click a picture to see it full size.

<details>
<summary>How the pictures are made</summary>

`cargo run --release -p cantus-ui --example shoot_readme` ([how](../DEVELOPING.md#3-build-and-run))
draws them headless; the session view's, sync's and MPE's come from `shoot_session`,
`shoot_sync` and `shoot_mpe`; the AI pictures from `shoot_ai`, `shoot_mastering`,
`shoot_stems` and `shoot_transcribe`; the instruments and effects from `shoot_skins`; the
recording mode and the desk's VCAs from `shoot_showcase`; the editor's, external gear's and
ARA's from `shoot_editor`, `shoot_external` and `shoot -- <dir> 1 ara`.

</details>

## The recording mode — the whole song baked, only your take live

![Neon Tide in the recording mode: every strip that feeds the master baked, the armed vocal take live, the bar across the window](../images/record-mode.png)

A heavy song and a low buffer do not mix: every plug-in has to finish before the next
block. **Prepare to record** (in the record menu, or `prepare_to_record` for an agent)
renders every strip that feeds the master — its effects, sends and automation, before its
fader — and plays the renders back as streams read ahead from disk. Armed tracks stay live
with their own effects; the master chain stays live or is baked too. While you play, the
computer only reads and sums, so the buffer can go down without dropouts.

- **Mix while you record.** Fader, pan, mute and solo keep working on every baked strip that
  goes straight to the master (fader and pan on one that feeds others only before its
  fader) — or lock them. Anything else waits behind *Recording mode — leave it to edit*.
- **A bar you cannot miss**: the buffer, the round trip, the CPU before and now, the strips
  baked, what low-latency monitoring leaves out, and **Leave**.
- **Bit-exact when you leave.** The baked mix equals the live mix to the bit, at every block
  size (the tests hold it); the mode is never an undo step and never written into the
  project, and going back in renders only what changed.
- **Optional, never automatic.** The question first says what will be rendered, how much
  disk it may take and what stays live; a plug-in that cannot render offline is named and
  stays live, or stops the preparation.

<p>
  <img src="../images/record-ask.png" width="70%" alt="Prepare to record: the plan, the disk it may take, what stays live, master and mix choices, and the honest sentence">
</p>

**Measured** on the development machine (Windows, 16 logical cores): 64 tracks, each a synth
into EQ, compressor, delay and reverb; processor time per audio block against the block's
length, one thread ([every figure and the method](../round36/record.md)).

| | buffers 32–512 frames |
|---|---|
| Live (the machine shared with other builds) | **224–590 %** — it could not play at any buffer |
| In the mode, 64 strips streamed from disk | **2–4 %** mean |
| In the mode, the master baked too | **0.4–0.9 %** mean |
| Disk underruns, one-minute real-time runs at 32–1024 frames, 64 and 128 streams | **0** |
| Lowest buffer with no block over budget in a minute, this machine | **64 frames** for 64 streams, 128 for 128 |

What it does **not** do: it does not shorten your interface's own round trip — the
converters and the driver set that, and the bar shows it as the driver reports it. It lowers
the work per block so a lower buffer holds; the lowest stable buffer is your machine's to
find, and Cantus gives you the numbers.

## The professional studio — VCAs, snapshots, an audio editor, outboard gear, surfaces, ARA

![The mixer with two VCA strips, the Snapshots menu open with a cue](../images/mix-vca-snapshots.png)

**VCA faders** move their members' gain at the gain stage: the members' own faders and
automation stay where you left them; a member can follow two VCAs, a VCA another, a group a
VCA. A VCA at 0 dB touches no sample (a null test holds it). **Mixer snapshots** capture the
whole desk or chosen channels — faders, pans, mutes, sends, inserts' bypass and parameters,
EQ — and recall them in one undo step, with recall-safe and solo-safe strips and an A/B
compare; a snapshot placed on the timeline is a **scene cue** that changes the mix on that bar.

![The audio editor: a voice's waveform over its spectrogram, a selection, markers, regions and loop points, and the level, joins, fades and noise reduction controls](../images/audio-editor.png)

**The audio editor** opens from any clip (*Edit in audio editor…*) and returns to it: cut,
paste, silence, fades with five curves, normalise to peak, RMS or LUFS, invert, reverse, DC,
remove silence — each edit a new file and one undo step, the original kept, joins smoothed at
zero crossings. A **spectrogram** where you select a region in time and frequency and turn it
down; **noise reduction by a learned profile**; **declick** and **repair**; markers, regions
and loop points saved with the file. In its tests: hiss 12 dB down or more with a voice
within 1 dB, clicks found and repaired.

<p>
  <img src="../images/external-gear.png" width="62%" alt="Settings, MIDI: an external instrument with its measured latency, an external effect waiting for its ping, and Mackie Control, an extender and a HUI">
  <img src="../images/ara-menu.png" width="22%" alt="A clip's ARA menu: the plug-in that renders it, open it, let it go, play the sources only, and the line saying it runs inside Cantus">
</p>

**Outboard gear on time.** *External instrument* and *External effect* units send MIDI and
audio out of your interface and bring the result back; **Ping** sends a burst out and listens
for it, the trip measured to the sample, stored with the unit and used by delay
compensation. An unplugged interface is said, never loaded blindly; export and freeze
refuse a track with outboard gear and say why (hardware cannot render offline).

**Mackie Control and HUI.** A Mackie Control with its extenders, or a HUI, drives the mixer —
motor faders that never fight your hand, V-Pots, transport and jog, banks and flip, scribble
strips, meters and the timecode display — set up in two clicks, beside generic MIDI mapping.
Tested byte for byte against a built-in emulation of both protocols, written from their
published notes; trying it on real surfaces is still to come.

**ARA 2 hosting.** Cantus hosts ARA 2 plug-ins on audio clips: bind a clip, open the
plug-in's editor from it, and each edit gesture is one undo step; the plug-in renders the
region and Cantus plays the render, so fades, clip gain and offline export keep working.
ARA plug-ins run **inside Cantus's own process**, not isolated like other plug-ins, and the
clip menu says so. ARA hosting is new: tell us which plug-ins you tried.

## Controllers

Two modulators with windows of their own ([design: ADRs 0144 and 0145](../adr/)). They make no sound: they move
the parameters you link to them — an effect's, an instrument's, a hosted plug-in's, a
send's — as Cantus's other modulators do, each link with its own range, and their own axes
and knobs can be automated and learnt by a MIDI controller like any parameter.

<table>
<tr>
<td align="center" valign="top" width="25%"><a href="../images/units/tactus-dark.png"><img src="../images/units/thumbs/tactus.jpg" alt="Tactus, its window"></a><br><b>Tactus</b><br><sub>X-Y pad controller</sub></td>
<td align="center" valign="top" width="25%"><a href="../images/units/calculus-dark.png"><img src="../images/units/thumbs/calculus.jpg" alt="Calculus, its window"></a><br><b>Calculus</b><br><sub>Formula controller</sub></td>
</tr>
</table>

<details>
<summary><b>Tactus</b> — X-Y pad controller. Play two parameters at once with one hand, and keep the gesture as a path that loops with the song.</summary>

<a href="../images/units/tactus-dark.png"><img src="../images/units/tactus-dark.png" alt="Tactus — X-Y pad controller, its window in Cantus"></a>

Tactus is a modulator with a window of its own: a glass pad whose puck drives every parameter you link to its two axes, X and Y, each link with its own range and bend. The puck can glide after your hand, follow a path you draw or record while the song plays, and a gesture recorded as automation writes two lanes in one undo step.

- Two axes driving up to 32 parameters; a range and a bend per link
- Inertia: the puck glides after the hand, from at once to ten seconds behind
- Draw a path, or record one while the song plays; it loops in time with the song
- A recorded gesture writes two automation lanes, X and Y, in one undo step
- Each axis automatable and learnable by a MIDI controller, like any parameter
- Bake its moves into automation lanes, inertia and path included

<sub>4 factory presets · a modulator in Cantus's own matrix, not a plug-in · [light theme](../images/units/tactus-light.png)</sub>

</details>
<details>
<summary><b>Calculus</b> — Formula controller. Type a formula of the song's time and three knobs, and it moves any parameter, the same on every render.</summary>

<a href="../images/units/calculus-dark.png"><img src="../images/units/calculus-dark.png" alt="Calculus — Formula controller, its window in Cantus"></a>

Calculus is a modulator driven by a formula in FL Studio's syntax, typed on a calculator's display with a keypad of the language's words. Its plot shows the last four beats and the next four as the knobs a, b and c are now; a formula that does not compile shows its error at its character and never reaches the audio, and its random words are seeded so a render repeats.

- FL Studio's formula syntax: Sin, Cos, tri, saw, Round, If, Max, Min and more
- Three knobs a, b, c, each automatable, learnable or moved by another modulator
- A broken formula shows its error at the character and keeps the last good one playing
- A plot of four beats past and four ahead, now a lit bead
- Repeatable: time from the song, random words seeded; live equals offline to the bit
- Nine presets on one knob plan: a the rate, b the shape, c the depth

<sub>9 factory presets · a modulator in Cantus's own matrix, not a plug-in · [light theme](../images/units/calculus-light.png)</sub>

</details>

## The workspace

Panels dock, split, float, fold to their tab and remember their size; a double-click on a
tab maximises its area, and Ctrl+F6 moves between areas. F5 / F6 / F7 / F9 bring up the
arrangement, channel rack, piano roll and mixer, Alt+F8 the sample browser, I the
inspector. The top bar is one row — the transport, a large clock, the tempo, the meters and
the windows — and what a narrow window cannot hold waits in **More**, each shortcut under
its key. The help line names whatever is under the pointer, and what drives it. The
interface's size follows the screen until you choose one. English and Spanish, and
names in any script.

| Slate Lapis Night (dark, the default) | Slate Lapis Paper (light) |
|---|---|
| ![Workspace, Slate Lapis Night](../images/window-night-720.png) | ![Workspace, Slate Lapis Paper](../images/window-paper-720.png) |

## Mixer, cables and routing

<p>
  <img src="../images/mixer.png" width="76%" alt="The mixer, Extra large, with every cable drawn">
  <img src="../images/inspector.png" width="20%" alt="The channel inspector">
</p>

Each strip reads top to bottom in signal order — its head with the track's icon, the
inserts, its own EQ curve, polarity and swap, pan, M | S and the arm, the fader with its
meter, the sends as small knobs, the output — in three widths (Compact, Wide, Large), with
no label column and no "−∞" at rest; the desk's controls share the workspace's tab row.
**Cables**: drag from a strip's jack to another, or click one and then the other; each
send taps before or after the fader; four styles — Patch, **Flow** (a light runs along a
cable while sound goes through it), Subway and Jack — and a pointed cable lights its whole
route to the master. The inspector shows the selected channel as a signal-flow sheet:
source, inserts with a mini view, the EQ with its band table, sends and receives, then
routing, sidechain, recording, automation (*Show in the arrangement*), **Level** and
**Freeze**, each folded to one line until opened.

<p>
  <img src="../images/matrix.png" width="49%" alt="The routing matrix">
</p>

The **routing matrix** (Alt+F9) shows every source against every destination: click a cell
to route, drag for the level.

## Arrangement, linked clips, piano roll, channel rack

![Linked clips and the clip browser](../images/linked.png)

Duplicate a clip, paste it or Alt-drag it and the copy is **the same clip**: edit one and
every copy follows, until *Make unique* (Alt+U). *Link to…* (Alt+N) makes a clip become
another; the inspector's *Link* row counts the copies. The **clip browser** (Alt+F5) lists
every clip as a tile — drag one onto the arrangement, or click it and paint copies along a
track with the **paint tool** (B).

| | |
|---|---|
| ![Piano roll](../images/pianoroll.png) | ![Channel rack](../images/rack.png) |

The arrangement holds **sections** (named spans of bars above the tracks), **folders** of
tracks, a mode per automation lane and a track's own icon (316, searchable in English and
Spanish), and a tool row — Select, Draw, Slice, Erase, Mute, Zoom — with **Follow** and a
grid menu in musical order with triplets; each clip draws its notes, hits or waveform at
four zooms. The piano roll has FL's seven tools, a keyboard drawn as a piano (ivory and
ebony at a real piano's widths, every C named), the other clips' notes as ghosts and a
velocity lane, and holds 20 000 notes on screen within its frame budget; in the channel
rack a step *is* a note, filled to its velocity, a kit's pads fold under its row, and a
melodic channel shows its pattern as a small roll.

## The score

![The Score pane: a string section and a piano on one page, following the playhead](../images/score-conductor.png)

The **Score** pane (Alt+Shift+S) reads one track, the tracks you select, a folder or the whole
song, one staff over another, in the song's order or an orchestra's (ADR 0202). Slurs, bows and
articulations come from the piano roll's *Techniques* lane, notes of different lengths get
voices of their own, and notes chosen on several staves move together in one undo step. It has
no staff for percussion, no hairpins and no lyrics yet. The manual says more:
[A conductor's score](../manual/en/score.md).

![The piano roll with its score under it](../images/score-roll.png)

**Score** in the piano roll's toolbar (Alt+S) puts the clip's part under the roll as an
engraved staff that follows the playhead and shares the selection; in the pane, the systems
wrap to its width. The notes are read for the score only — each
beat picks straight values or triplets — and written as Dorico or MuseScore would: ties
that show the beat, beams by the metre, a grand staff whose split follows the hands,
accidentals and courtesy accidentals in the song's key, tempo and metre changes, dynamics
from velocity, 8va lines, in the SMuFL font Bravura.

| The Score pane (Slate Lapis Paper) | A printed page (A4) |
|---|---|
| ![The Score pane](../images/score-pane.png) | ![A printed page](../images/score-page.png) |

Click a note to select it; ↑ ↓ move it a step of the key; **N** enters notes by letter and
value, as in MuseScore — each edit one undo step. Per track: clef, one staff or two,
transposition (B♭, E♭, F…), the reading grid, the part's name. **MusicXML 4.0** out (a part
or the whole song) and in, vector **PDF** (A4 or Letter, fonts embedded), **Print**.

## The session view, Link and MPE

![The session view: an 8 × 8 set playing, a clip's panel open](../images/session-night.png)

**Tab** puts the **Session** pane in front of the arrangement and back. Each track has a
column of slots, each scene a row; launch a clip or a scene on the next bar (or the clip's
own quantise), hold it as a gate, record into an armed track's empty slot. A clip's panel
sets its launch, loop, **follow actions** (two, with a chance and a count, as in Live 12)
and **envelopes**; a scene can set the tempo and the metre. *Capture* copies what plays into
a new scene; *Arr. record* writes the launches into the arrangement as you play them; *Back
to arr.* hands every track back to it. Enter, the arrows and the clipboard work on the grid;
a pad, a key or a note learnt on a slot or a scene launches it.

| Slate Lapis Paper | A Launchpad's ring |
|---|---|
| ![The session view in Slate Lapis Paper](../images/session-paper.png) | ![The orange ring a Launchpad shows](../images/session-ring.png) |

A **Launchpad** (Mini MK3, X, Pro MK3) or an **APC** (mini mk2, APC40 mkII) is found when
it is plugged in: the pads launch and light in the clips' colours — green while playing,
flashing while queued, red while recording — and the arrows move the ring the grid shows.

<p>
  <img src="../images/sync-bar.png" alt="The top bar's sync group: LINK on with 2 peers and quantum 4, the tempo it follows">
</p>

**Ableton Link** is built in (a Rust implementation, wire-compatible with the SDK): turn on
LINK and the tempo, the beat and start/stop are shared with Live and every Link app on the
network, the peers counted in the top bar. Cantus follows **MIDI clock** or **MIDI time
code** from a port, or sends them, each output with its own offset.

<p>
  <img src="../images/midi-ports.png" width="49%" alt="Settings ▸ MIDI: each port's notes, controls, clock, time code, MPE mark and grid">
  <img src="../images/mpe-lanes.png" width="49%" alt="The piano roll's per-note lanes: bend, pressure and timbre">
</p>

Settings ▸ MIDI sets each port in one row: notes, controls, clock, time code, **MPE** and
the grid. A port marked MPE plays and records **per-note expression** — bend, pressure and
timbre — kept on each note and edited in the piano roll's lanes; Unda, Calor, Modulus and
Gravis play it, and an MPE plug-in gets it as note expressions or as MPE MIDI.

## AI that works with you — agents, stems, audio to MIDI, mastering

![Claude Code working in Cantus: the AI activity lists its calls, a card asks before a track is deleted](../images/ai-agent.png)

The assistant you already use — **Claude Code, Claude Desktop, Cursor, VS Code, Gemini CLI,
LM Studio** — can work in Cantus through the **Model Context Protocol**. It brings its model;
Cantus brings about sixty tools made for music: tracks, notes and chords, the mixer, effects
and instruments in their own units, automation, the session, export — and a catalogue of
every unit, a **music linter** that finds a note ringing across a chord change, and writers
that turn a chord chart into a part (`write_part`, `voice_chords`, `pedal_from_chart`).
**Every change is one step of the undo history**, named *AI: …*; edits ask first on a card,
and removing your material, undoing and files always ask. The agent chip in the top bar
opens the **AI activity**: every call, *Undo all of its changes*, *Disconnect*.

<p>
  <img src="../images/ai-settings.png" width="54%" alt="Settings ▸ AI: the AI area, external agents on 127.0.0.1 with a token, and Copy setup for six clients">
  <img src="../images/mastering-assistant.png" width="42%" alt="The mastering assistant: Spotify's target, the mix and the proposal measured, the octave balance, the proposed chain and why">
</p>

**Settings ▸ AI** holds one switch for the whole area; external agents are **off** until you
allow them, and then reach a door on `127.0.0.1` only, with a token per client — *Copy
setup for…* gives each client its lines. An agent can **listen**: `audition` answers with
loudness per section, true peak, the spectrum against a genre's curve and a WAV, and after
an edit near the end renders only the end — from a checkpoint, identical to the whole song
to the sample. The **mastering assistant** on the master proposes a chain of Cantus's own
effects for Spotify, Apple Music, YouTube, TIDAL, Amazon Music, SoundCloud, CD, Club or
EBU R 128, says why each setting is there, compares by A/B at the same loudness and applies
in one undo step (on the demo songs: within 0.07 LU of the target, never over the ceiling).

![A song separated into drums, bass, other and vocals: four tracks with the AI badge under a Mix stems bus](../images/stems-tracks.png)

**Separate stems…** splits a clip into drums, bass, vocals and the rest (or six parts) with
Meta's **HT-Demucs**, in a helper process on your computer through ONNX Runtime — the parts
on their own tracks under a bus, level-true to the original, in one undo step. Measured on
MUSDB18-HQ: **8.80 dB SDR**, the paper's own numbers. **Convert to MIDI…** writes what a
clip plays as notes: a melody by Cantus's pitch tracker, chords by Spotify's **Basic Pitch**
(note for note what Spotify's program gives), drums by Cantus's own detector and Magenta's
drum model.

<p>
  <img src="../images/stems-panel.png" width="44%" alt="Separate stems: four or six parts, Fast or Best, the model's licence, size and runtime before it downloads">
  <img src="../images/audio-to-midi.png" width="54%" alt="Convert to MIDI: melody, notes and chords or drums, sensitivity, shortest note, the instrument and the model">
</p>

Models are never in the installer: each is downloaded from its maker the first time, after
you see its licence, size and origin, checked by SHA-256 and removable in Settings ▸ Models.

## Sounds

<p>
  <img src="../images/packs.png" width="60%" alt="Sound packs: the Salamander Grand Piano, installed, with its credit">
</p>

Free sound packs download on demand from *Sound packs…* — each a cover drawn from what it
holds, with *Get*, its progress or *Installed* — kits, percussion, a TX81Z, the OpenAIR
impulse responses for Aula and the **Salamander Grand Piano** (a Yamaha C5 in 16 velocity
layers), which plays in Exemplar, streamed from disk through a sample cache. Packs are CC0,
or CC BY with the credit shown on the pack's page and in *Help ▸ Credits*; the music you
make with them is yours. In the browser a search groups its sounds by pack or folder, a
star keeps a sound among the **Favourites**, and the chosen sound's card plays, loops and
sets its level as it plays.

## Make it yours

<p>
  <img src="../images/appearance.png" width="40%" alt="The Appearance page">
  <img src="../images/themes.png" width="58%" alt="The shipped themes">
</p>

Dark, light or follow the system; hue, saturation, brightness, contrast, depth, roundness,
density and text size; every colour role named, searchable and resettable — or click any
element of the interface and recolour it on the spot. The taskbar icon is the Cantus mark,
in its own colours or one of eight others, changed live:

<p>
  <img src="../images/mark.png" width="70%" alt="The Cantus mark in its own colours and the eight icon colours, on a dark and a light taskbar">
</p>
