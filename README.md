<p align="center">
  <img src="web/assets/logo.svg" width="112" alt="The Cantus mark: a gold C around an orange waveform">
</p>

<h1 align="center">Cantus™</h1>

<p align="center">
  <b>A free, open-source digital audio workstation for Windows, Linux and macOS (preview), in the spirit of FL Studio.</b><br>
  Thirteen instruments and forty-three effects of its own, a mixer you wire with cables, a recording
  mode for low buffers — and an engine whose export is what you heard, to the bit.
</p>

<p align="center">
  <a href="https://github.com/luis314159/cantus-daw/releases/latest"><img src="https://img.shields.io/github/v/release/luis314159/cantus-daw?include_prereleases&label=release" alt="Latest release"></a>
  <a href="#licences"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later%20%2B%20MPL--2.0-blue" alt="Licence: application GPL-3.0-or-later, engine MPL-2.0"></a>
  <a href="https://github.com/luis314159/cantus-daw/actions/workflows/ci.yml"><img src="https://github.com/luis314159/cantus-daw/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI on Windows and Linux"></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20preview-informational" alt="Platforms: Windows, Linux and macOS (preview)">
</p>

<p align="center">
  <a href="https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Download-Windows%20installer-1a2a66?style=for-the-badge" alt="Download the Windows installer"></a>
  <a href="https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-x86_64.AppImage"><img src="https://img.shields.io/badge/Download-Linux%20AppImage-1a2a66?style=for-the-badge" alt="Download the Linux AppImage"></a><br>
  <sub>Free, no account. <a href="https://cantusdaw.com">cantusdaw.com</a> plays its instruments and effects in your browser ·
  <a href="docs/manual/en/README.md">Manual</a> · <a href="docs/manual/es/README.md">Manual en español</a> ·
  Created by <b>Luis Ángel Almazán</b> · <a href="https://lalmazan.com">lalmazan.com</a></sub>
</p>

<!-- TODO(round 41, video): the 60–90 s demo video goes here, above or in place of the
     picture, once it is made (its plan is in docs/round41/video/). No embed until then. -->
<p align="center">
  <img src="docs/images/window-night.png" alt="Cantus playing its demo song Neon Tide in the Slate Lapis look: the sample browser, the arrangement, the mixer with its cables and the inspector">
</p>

**Why Cantus.** Finishing a song should not take a subscription, an account, or trust that
your tools will still be yours next year. Cantus is the whole DAW for free, with no account
and no telemetry, and open source, so it cannot be taken back. It is built to be measurably
good rather than to say so: it is [measured against FL Studio and REAPER](#how-it-compares),
and the row it loses is published beside the ones it wins.

> *"Whatever you do, work at it with all your heart."* — Colossians 3:23, the motto Cantus is
> built under.

I am a Christian, and that verse is why Cantus is made with excellence and honesty, completely
free for everyone, with the ambition to become one day the best DAW on the market. The verse
that greets you at start has a switch that turns it off for good: Cantus never asks you to
share the belief. [Why I'm building Cantus →](docs/WHY.md) — Luis Ángel Almazán

## Download

The newest beta is on the [releases page](https://github.com/luis314159/cantus-daw/releases/latest),
with SHA-256 sums. **It is a beta: save often and keep backups of your projects.**

| System | File | |
|---|---|---|
| **Windows 11** (x64) | [`Cantus-windows-x64-setup.exe`](https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-windows-x64-setup.exe) | installer, no administrator; a portable zip is on the releases page. WASAPI and ASIO. Not code-signed yet: SmartScreen asks once (*More info → Run anyway*) |
| **Linux** (x86-64, Ubuntu 22.04 or newer, or alike) | [`Cantus-x86_64.AppImage`](https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-x86_64.AppImage) | one file for every distribution: `chmod +x` and open it; it updates itself. PipeWire, JACK and ALSA |
| **macOS 11** or newer (Apple silicon and Intel) — **preview** | [`Cantus-macos-universal.dmg`](https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-macos-universal.dmg) | one universal disk image, built and tested on GitHub's Macs but **not yet opened on a real Mac, and not signed**: the first time, macOS blocks it (*System Settings → Privacy & Security → Open Anyway*). Core Audio. [Tell us how it went](https://github.com/luis314159/cantus-daw/issues) |

**On Windows 10?** Nobody has tried Cantus there yet. If you do,
[tell us whether it runs](https://github.com/luis314159/cantus-daw/issues/new?template=hardware_report.yml&title=%5BWindows%2010%5D%20)
— a short report is how Windows 10 joins the list. The same form takes any audio interface,
working or not.

## Highlights

- **The whole DAW, free.** Arrangement, piano roll, channel rack, mixer, recording and export
  to WAV, FLAC, MP3 and Ogg with loudness presets — nothing behind a paywall, no account, no
  telemetry, the source open ([licences](#licences)).
- **Thirteen instruments and forty-three effects of its own**, each with a face of its own and
  more than 750 factory presets you audition before they touch the song: **Chorda**, a
  modelled grand piano that also plays recorded pianos; **Tympanum**, an acoustic drummer
  with microphones you move; **Arcus**, a violin, viola, cello and double bass bowed by the
  physics; Unda (wavetable), Modulus (FM, reads DX7 banks), Arca (amp),
  Aula (convolution reverb) and the rest. [Hear them on the website](https://cantusdaw.com/#units);
  the effects also run in other DAWs as CLAP and VST3, bit-identical.
- **FL Studio's workflow, drawn by hand.** A channel rack where a step *is* a note, linked
  clips and a clip browser like FL's playlist, and a mixer you wire by dragging cables from
  port to port. Every knob and fader is a vector drawing, crisp from 75 % to 200 %, in
  twenty-four themes measured for contrast.
- **Record at a low buffer.** *Prepare to record* renders every strip that feeds the master
  and leaves only your take live: 64 tracks with effects went from 224–590 % of each audio
  block's time to 2–4 % on the development machine. Leaving gives the song back to the bit.
- **A professional studio.** VCA faders, mixer snapshots and scene cues; an audio editor
  with a spectrogram, noise reduction and declick; outboard synths and effects kept on time
  by a latency ping; Mackie Control and HUI surfaces; ARA 2 plug-ins on audio clips.
- **Perform and write.** A session view of clips and scenes, Ableton Link, MIDI clock and
  MTC, MPE from the controller to each note; any part engraved as a score, with MusicXML
  and PDF.
- **AI that works with you, on your computer.** Claude and other assistants operate Cantus
  through MCP — every change one undo step, edits asked first — plus stem separation, audio
  to MIDI and a mastering assistant, with models downloaded only when you ask.
- **An engine tested to the bit.** The audio thread never allocates, locks or waits; an
  offline render equals real-time playback sample for sample, on one core or many; more
  than 8 000 tests hold it, with golden images for the look and a frame budget for speed.

The rest is in the [tour](#a-tour), what the latest versions added is
[in depth](#in-depth-what-the-latest-versions-added), and every feature is in
[the full list](#everything-it-does).

## Your first song in five minutes

1. **Install** the file for your system (above) and open Cantus. The first time, it asks
   for your audio device: ASIO or WASAPI on Windows, PipeWire, JACK or ALSA on Linux.
2. **Hear what it does:** *File ▸ Demo songs…* (`Ctrl+Shift+N`) opens nine songs made only
   with Cantus's own instruments and effects. Open **Neon Tide** and press `Space`; take it
   apart.
3. **Start yours:** *File ▸ New from template…* opens the start page. Pick **Beat** — a drum
   kit in Pulsus II, Gravis on the bass, an electric piano and a reverb, at 92 BPM.
4. **Make it yours:** click steps in the **channel rack**, draw or play a melody in the
   **piano roll**, move faders and add an effect from the **inspector** (*Add an effect*).
5. **Export it:** *File ▸ Export audio…* (`Ctrl+Shift+E`) and the **Streaming** preset
   writes an MP3 at −14 LUFS, ready to upload.

The [quick-start manual](docs/manual/en/README.md) ([en español](docs/manual/es/README.md))
walks the whole path, from install to a mastered song.

## How it compares

Only what has been measured or documented in the project's
[scorecard](docs/scorecard/README.md), with its date. Cantus was measured as **beta 14**;
the download is newer and has not been measured again yet. Ardour was not part of the
measured runs.

| | Cantus | REAPER | FL Studio | Ardour |
|---|---|---|---|---|
| Window ready, median of five starts ¹ | **0.76 s** (empty song) · **0.77 s** (*Beat* starter) | 1.76 s (empty project) | 2.49 s (its template) | not measured |
| CPU at rest, one core's share ¹ | **1.1–1.5 %** (empty) · **1.7–2.0 %** (*Beat*) | 2.3–3.7 % | 6.6–6.7 % | not measured |
| Private memory after start ¹ | 140 MB (empty) · 143 MB (*Beat*) — **lost** | **62 MB** | **133 MB** | not measured |
| Price of the full edition ² | free | $60 discounted, $225 commercial | US$449 list (All Plugins) | binaries from $1, or $1–50 a month |
| Source ² | open: GPL-3.0-or-later app, MPL-2.0 engine | proprietary | proprietary | open: GPL v2 |
| Systems ² | Windows, Linux, macOS (preview) | Windows, macOS, Linux | Windows 10/11, macOS; no Linux | Windows, macOS, Linux |

¹ Same laptop (AMD Ryzen 7 7735HS, 31 GB, Windows 11, *High performance* plan, nothing else
running), same script, five starts after a warm-up: Cantus 0.1.0-beta.14 on 2026-11-11,
REAPER 7.85 and FL Studio 24.1.2 on 2026-11-09. Like against like: Cantus's empty song beside
REAPER's empty project, its *Beat* starter beside FL Studio's template. Method, raw results and
every earlier run: [`docs/scorecard/README.md`](docs/scorecard/README.md).
² From each vendor's own pages, read on 2026-11-04 for REAPER 7.84, FL Studio 2026 (26.1.7.5)
and Ardour 9.8: [`docs/scorecard/features.md`](docs/scorecard/features.md) and its
[matrix](docs/scorecard/matrix/). Prices change; check the vendor's page. FL Studio is a
trademark of Image-Line; REAPER of Cockos.

No capacity comparison (tracks or plug-ins before dropouts) is claimed until the live
DAWbench run is made on a real interface (the scorecard's *Capacity* section says why).

## A tour

Every picture here is the program itself, drawn by Cantus on its own demo songs — nothing
mocked up. Click a picture to see it full size.

<details>
<summary>How the pictures are made</summary>

`cargo run --release -p cantus-ui --example shoot_readme` ([how](docs/DEVELOPING.md#3-build-and-run))
draws them headless; the session view's, sync's and MPE's come from `shoot_session`,
`shoot_sync` and `shoot_mpe`; the AI pictures from `shoot_ai`, `shoot_mastering`,
`shoot_stems` and `shoot_transcribe`; the instruments and effects from `shoot_skins`; the
recording mode and the desk's VCAs from `shoot_showcase`; the editor's, external gear's and
ARA's from `shoot_editor`, `shoot_external` and `shoot -- <dir> 1 ara`.

</details>

### The recording mode — the whole song baked, only your take live

![Neon Tide in the recording mode: every strip that feeds the master baked, the armed vocal take live, the bar across the window](docs/images/record-mode.png)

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
  <img src="docs/images/record-ask.png" width="70%" alt="Prepare to record: the plan, the disk it may take, what stays live, master and mix choices, and the honest sentence">
</p>

**Measured** on the development machine (Windows, 16 logical cores): 64 tracks, each a synth
into EQ, compressor, delay and reverb; processor time per audio block against the block's
length, one thread ([every figure and the method](docs/round36/record.md)).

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

### The professional studio — VCAs, snapshots, an audio editor, outboard gear, surfaces, ARA

![The mixer with two VCA strips, the Snapshots menu open with a cue](docs/images/mix-vca-snapshots.png)

**VCA faders** move their members' gain at the gain stage: the members' own faders and
automation stay where you left them; a member can follow two VCAs, a VCA another, a group a
VCA. A VCA at 0 dB touches no sample (a null test holds it). **Mixer snapshots** capture the
whole desk or chosen channels — faders, pans, mutes, sends, inserts' bypass and parameters,
EQ — and recall them in one undo step, with recall-safe and solo-safe strips and an A/B
compare; a snapshot placed on the timeline is a **scene cue** that changes the mix on that bar.

![The audio editor: a voice's waveform over its spectrogram, a selection, markers, regions and loop points, and the level, joins, fades and noise reduction controls](docs/images/audio-editor.png)

**The audio editor** opens from any clip (*Edit in audio editor…*) and returns to it: cut,
paste, silence, fades with five curves, normalise to peak, RMS or LUFS, invert, reverse, DC,
remove silence — each edit a new file and one undo step, the original kept, joins smoothed at
zero crossings. A **spectrogram** where you select a region in time and frequency and turn it
down; **noise reduction by a learned profile**; **declick** and **repair**; markers, regions
and loop points saved with the file. In its tests: hiss 12 dB down or more with a voice
within 1 dB, clicks found and repaired.

<p>
  <img src="docs/images/external-gear.png" width="62%" alt="Settings, MIDI: an external instrument with its measured latency, an external effect waiting for its ping, and Mackie Control, an extender and a HUI">
  <img src="docs/images/ara-menu.png" width="22%" alt="A clip's ARA menu: the plug-in that renders it, open it, let it go, play the sources only, and the line saying it runs inside Cantus">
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

### Instruments

Twelve instruments with a face of their own — click a picture for it full size, or a name below for what it does.

<table>
<tr>
<td align="center" valign="top" width="33%"><a href="docs/images/units/unda-dark.png"><img src="docs/images/units/thumbs/unda.jpg" alt="Unda, its window"></a><br><b>Unda</b><br><sub>Wavetable synth</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/calor-dark.png"><img src="docs/images/units/thumbs/calor.jpg" alt="Calor, its window"></a><br><b>Calor</b><br><sub>Analog-modelling polysynth</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/modulus-dark.png"><img src="docs/images/units/thumbs/modulus.jpg" alt="Modulus, its window"></a><br><b>Modulus</b><br><sub>FM synth</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="docs/images/units/exemplar-dark.png"><img src="docs/images/units/thumbs/exemplar.jpg" alt="Exemplar, its window"></a><br><b>Exemplar</b><br><sub>Multisampler</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/gravis-dark.png"><img src="docs/images/units/thumbs/gravis.jpg" alt="Gravis, its window"></a><br><b>Gravis</b><br><sub>Bass instrument</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/organum-dark.png"><img src="docs/images/units/thumbs/organum.jpg" alt="Organum, its window"></a><br><b>Organum</b><br><sub>Tonewheel organ</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="docs/images/units/lamina-dark.png"><img src="docs/images/units/thumbs/lamina.jpg" alt="Lamina, its window"></a><br><b>Lamina</b><br><sub>Electric piano</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/chorda-dark.png"><img src="docs/images/units/thumbs/chorda.jpg" alt="Chorda, its window"></a><br><b>Chorda</b><br><sub>Modelled grand piano</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/tympanum-dark.png"><img src="docs/images/units/thumbs/tympanum.jpg" alt="Tympanum, its window"></a><br><b>Tympanum</b><br><sub>Acoustic drummer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="docs/images/units/fides-dark.png"><img src="docs/images/units/thumbs/fides.jpg" alt="Fides, its window"></a><br><b>Fides</b><br><sub>Physical-modelling resonator</sub></td>
<td align="center" valign="top" width="33%"><a href="docs/images/units/arcus-dark.png"><img src="docs/images/units/thumbs/arcus.jpg" alt="Arcus, its window"></a><br><b>Arcus</b><br><sub>Modelled bowed strings</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="docs/images/units/pulsus-dark.png"><img src="docs/images/units/thumbs/pulsus.jpg" alt="Pulsus II, its window"></a><br><b>Pulsus II</b><br><sub>Drum instrument</sub></td>
</tr>
</table>

<details>
<summary><b>Unda</b> — Wavetable synth. Three wavetable oscillators with additive and granular engines, and Serum and Surge table import.</summary>

<a href="docs/images/units/unda-dark.png"><img src="docs/images/units/unda-dark.png" alt="Unda — Wavetable synth, its window in Cantus"></a>

Unda has three oscillators, each with up to sixteen unison lanes and two warp slots, plus a sub and noise, two filters in series, in parallel or anywhere between, four envelopes and eight LFOs. Each oscillator can also run as an additive or a granular engine, and the same notes give the same samples live or bounced.

- 3 oscillators, up to 16 unison lanes each, two warps from 14 types
- Partes additive engine (up to 256 partials, stretch) and Grana granular engine
- Imports WAV wavetables (Serum, u-he and Surge markers) and Surge .wt files
- A zero-delay-feedback ladder that self-oscillates, plus state-variable modes
- Four DAHDSR envelopes, eight LFOs with drawable shapes, 85 modulation targets
- Aliasing of a full saw below −96 dB at the default 2× quality

<sub>26 factory presets — [hear them](https://cantusdaw.com/#unit-unda) · [light theme](docs/images/units/unda-light.png)</sub>

</details>
<details>
<summary><b>Calor</b> — Analog-modelling polysynth. Five self-oscillating filters and sixteen voice cards whose analog drift is reproducible.</summary>

<a href="docs/images/units/calor-dark.png"><img src="docs/images/units/calor-dark.png" alt="Calor — Analog-modelling polysynth, its window in Cantus"></a>

Calor is an analog-modelling polysynth with a fixed, readable signal path: three oscillators, a sub and noise into a mixer that drives the filter, a high-pass, five filter models in one slot, and the amplifier. Drift and voice-card variations come from the note and a seed, so the same notes give the same result live and rendered.

- Five zero-delay filters: ladder, cascade, diode, state-variable and Sallen-Key
- Every filter self-oscillates on its cutoff at 100 % resonance
- Sixteen voice cards with visible calibration errors, re-rolled one at a time
- Draft 1×, Good 2× or Best 4×: the same quality live and rendered
- Condition from Calibrated to Unruly; drift and variances in cents and dB
- Poly-mod, cross-mod, hard sync and a three-mode chorus

<sub>26 factory presets — [hear them](https://cantusdaw.com/#unit-calor) · [light theme](docs/images/units/calor-light.png)</sub>

</details>
<details>
<summary><b>Modulus</b> — FM synth. Eight-operator FM with a free matrix that reads and writes DX7 SysEx.</summary>

<a href="docs/images/units/modulus-dark.png"><img src="docs/images/units/modulus-dark.png" alt="Modulus — FM synth, its window in Cantus"></a>

Modulus has eight operators connected any to any through a matrix where every cell is an automatable, modulatable number. The 32 classic algorithms are templates, envelopes run in DX-style or time-breakpoint mode, and oversampling is chosen per voice so the quality setting changes the aliasing, never the timbre.

- 8 operators, any-to-any matrix; every cell automatable and modulatable
- Reads and writes DX7 SysEx, single voices and 32-voice cartridges
- 32 classic algorithm templates that leave every cell editable
- Auto oversampling per voice from Carson's rule; Tame keeps sidebands from folding
- Easy macros with Bake, and a four-corner morph pad
- An operator graph you drag to connect, and a spectrum of the patch's own sound

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-modulus) · [light theme](docs/images/units/modulus-light.png)</sub>

</details>
<details>
<summary><b>Exemplar</b> — Multisampler. A multisampler that reads SFZ, Decent Sampler and SF2/SF3, with alias-free resampling by default.</summary>

<a href="docs/images/units/exemplar-dark.png"><img src="docs/images/units/exemplar-dark.png" alt="Exemplar — Multisampler, its window in Cantus"></a>

Exemplar plays groups of zones mapped by key and velocity, with round robin, crossfades, release samples, loops and exclusive classes. Its resampler costs the same at any transposition, long samples stream from disk, and every edit, a thousand-zone import included, is one undo step.

- Imports WAV, AIFF, FLAC, Ogg, SFZ, Decent Sampler and SoundFont 2/3; exports SFZ
- High quality (default): spurious lines near −120 dBFS two octaves up
- Round robin in order, never the same sample twice in a row
- Loops forward, ping-pong or backward with crossfades; seam error shown in dB
- Long samples stream from disk, bit-identical to playback from memory
- Map editor: drag zones; dropped files are mapped by metadata or note names

<sub>32 factory presets — [hear them](https://cantusdaw.com/#unit-exemplar) · [light theme](docs/images/units/exemplar-light.png)</sub>

</details>
<details>
<summary><b>Gravis</b> — Bass instrument. One bass, three engines (808, synth and modelled string), with a drive that keeps the fundamental.</summary>

<a href="docs/images/units/gravis-dark.png"><img src="docs/images/units/gravis-dark.png" alt="Gravis — Bass instrument, its window in Cantus"></a>

Gravis is a bass instrument with three engines behind one mono/legato voice: an 808 with knock, click and exact harmonics; a synth with unison, ladder, diode and state-variable filters and an accent that climbs; and a physically modelled electric bass string with movable pickups and fret buzz.

- Drive adds harmonics while the fundamental moves less than 0.1 dB (measured)
- A sub one or two octaves down, locked to the main oscillator's phase
- String engine: 4–6 strings; finger, pick, slap, palm mute, hammer-ons, slides
- Two movable pickups set in millimetres, a piezo, fret buzz and a fretless option
- Synth accent with a sweep that climbs on runs of accented notes
- Glide by time or rate, a legato window and declick; pitch within 0.05 cent

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-gravis) · [light theme](docs/images/units/gravis-light.png)</sub>

</details>
<details>
<summary><b>Organum</b> — Tonewheel organ. A 91-wheel tonewheel organ with modelled key click and a rotary speaker, flat in CPU.</summary>

<a href="docs/images/units/organum-dark.png"><img src="docs/images/units/organum-dark.png" alt="Organum — Tonewheel organ, its window in Cantus"></a>

Organum is built the way the instrument is: 91 wheels that never stop, keys that close nine contacts each, drawbars, single-trigger percussion, a scanner vibrato and chorus, a preamp and a rotary speaker with a horn and a drum. Its cost does not depend on how many keys are held.

- Upper, lower and pedal drawbars; split points, or MIDI channels 2 and 3
- Key click modelled from contact bounce, seeded per note
- Single-trigger percussion: 2nd or 3rd harmonic, fast or slow decay
- Scanner vibrato and chorus, V1–V3 and C1–C3
- Rotary speaker: horn and drum with real spin-up, a brake and movable microphones
- Gear tuning within 0.71 cent of equal temperament below C8, or exact equal

<sub>24 factory presets — [hear them](https://cantusdaw.com/#unit-organum) · [light theme](docs/images/units/organum-light.png)</sub>

</details>
<details>
<summary><b>Lamina</b> — Electric piano. Tine and reed electric pianos modelled from hammer, tine or reed, and pickup, drawn to scale.</summary>

<a href="docs/images/units/lamina-dark.png"><img src="docs/images/units/lamina-dark.png" alt="Lamina — Electric piano, its window in Cantus"></a>

Lamina models two classic electric pianos from their parts: a hammer, a vibrating tine with its tone bar or a reed, and the pickup that hears the tip, whose nonlinearity makes the bark. Every geometric value is in millimetres and drawn at true scale in the editor.

- Tine and Reed engines; 73, 64 or 88 keys
- Pickup gap and offset dragged in millimetres; the bark grows with velocity
- Continuous sustain pedal with half-pedalling
- A key struck again while it rings is struck on the moving tine
- Tremolo as stereo pan or amplitude; preamp drive, bass and treble
- Hardness, decay and level curves across the keyboard

<sub>24 factory presets — [hear them](https://cantusdaw.com/#unit-lamina) · [light theme](docs/images/units/lamina-light.png)</sub>

</details>
<details>
<summary><b>Chorda</b> — Modelled grand piano. A grand piano played from its physics — strings, felt hammers, a soundboard, half pedalling — or a recorded piano with its own mixer.</summary>

<a href="docs/images/units/chorda-dark.png"><img src="docs/images/units/chorda-dark.png" alt="Chorda — Modelled grand piano, its window in Cantus"></a>

Chorda plays a grand piano from a physical model: each key's one to three strings struck by a felt hammer, meeting at a yielding bridge and ringing into a soundboard, with the other strings ringing in sympathy as their dampers allow. No sample excites anything; its numbers come from published measurements. It also plays recorded pianos — the Salamander Grand, bitKlavier's microphone images, Accurate-Salamander, two uprights, or your own SFZ, Decent Sampler or SF2 — each microphone and noise a named output in its own mixer, one click from a strip of its own, and the model's perspectives too. Its window is the piano in its room — drawn by default, photographic if you choose: the lid that opens, the microphones where they stand, the room chosen from a chip.

- Worst partial within 0.5 cent on the rendered sound, across all 88 keys
- Continuous sustain pedal with half-pedalling; the soft pedal shifts the hammers
- Sympathetic resonance of the other strings and a 40-mode soundboard
- Stretched tuning 0–200 %, string stiffness and A4 from 415 to 466 Hz
- Recorded pianos too: the Salamander, bitKlavier, two uprights or your own SFZ, Decent Sampler, SF2
- Its own mixer: each perspective a named output, one click from its own strip

<sub>33 factory presets — [hear them](https://cantusdaw.com/#unit-chorda) · [light theme](docs/images/units/chorda-light.png)</sub>

</details>
<details>
<summary><b>Tympanum</b> — Acoustic drummer. An acoustic kit in its room: modelled drums heard through microphones you move, or recorded multi-mic kits, every mic on a strip of its own.</summary>

<a href="docs/images/units/tympanum-dark.png"><img src="docs/images/units/tympanum-dark.png" alt="Tympanum — Acoustic drummer, its window in Cantus"></a>

Tympanum is Cantus's acoustic drummer, grown from Pulsus's engine. Its modelled kits — Studio Maple, and Jazz Birch measured off a public-domain recording — play at once, with nothing to download: modal voices heard through virtual microphones you move by pattern, distance and aim, where they stand in the picture of the kit in its room. Each hit is one draw shared by every microphone, so the kick, the overheads and the room agree; a bleed matrix sets how much of each piece each microphone hears, and each microphone goes to a strip of its own in one click. The hi-hat opens continuously on CC4. A Hybrid voice plays recorded attacks under the model, and six recorded multi-mic kits stream from disk, in their own room or in Cantus's — both downloaded on demand.

- Two modelled kits, instant, no download; their microphones moved by pattern, distance and aim
- The kit on a stage in its room, drawn or photographic: click a piece to play it, drag a microphone where it stands
- A bleed matrix: how much of each piece every microphone hears, cell by cell
- Each microphone to a strip of its own in one click; one draw per hit shared by every mic
- A Hybrid voice and six recorded multi-mic kits, downloaded on demand, streamed from disk
- The generated kit with every microphone at 7.3 % of a core; the hi-hat opened continuously by CC4

<sub>Two modelled kits on four grooves, through Vinculum, Tonsor and Terminus on its strip — [hear them](https://cantusdaw.com/#unit-tympanum) · [light theme](docs/images/units/tympanum-light.png)</sub>

</details>
<details>
<summary><b>Fides</b> — Physical-modelling resonator. Pluck, bow or strike strings, bars, plates, membranes, bells and glass: every note computed from the physics as you play.</summary>

<a href="docs/images/units/fides-dark.png"><img src="docs/images/units/fides-dark.png" alt="Fides — Physical-modelling resonator, its window in Cantus"></a>

Fides makes sound as acoustic instruments do: an exciter — a finger, a pick, a bow, a mallet, noise — sets an object ringing, and a body radiates it. Nothing is sampled, so each note answers to how hard, where and how long you play it; its window draws the instrument as a plan, and dragging on it moves where it is played. Marimba, vibraphone, kalimba, steel pan, harp, nylon guitar, a bowed cello and struck glass lead its presets.

- Five exciters: pluck, pick, a bow that sticks and slips, a mallet, and noise as a layer under any of them
- Twelve resonators — string, tube, pipe, bars, tine, plate, membrane, drumhead, bell, glass, steel pan — two at once, side by side or one into the other
- Seven bodies, from a guitar's and a cello's to a box and a shell, continuous in size and ring
- In tune: struck and plucked notes within 0.0014 cent from E1 to A6, at every bend
- MPE: pressure presses the bow, slide moves where it is played, a tuning per note
- The same notes give the same samples live and rendered, at any block size

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-fides) · [manual](docs/manual/en/fides.md) · [light theme](docs/images/units/fides-light.png)</sub>

</details>
<details>
<summary><b>Arcus</b> — Modelled bowed strings. A violin, a viola, a cello and a double bass computed from a bow on a string, played by a classical player or a country fiddler.</summary>

<a href="docs/images/units/arcus-dark.png"><img src="docs/images/units/arcus-dark.png" alt="Arcus — Modelled bowed strings, its window in Cantus"></a>

Arcus is a bowed string modelled from the physics: a bow that sticks and slips on a string, the string's twist under the bow and each instrument's measured body, nothing sampled. It plays arco, legato, détaché, staccato, spiccato, pizzicato, tremolo and the fiddler's chop, each note with its own articulation and bow from the piano roll. A classical player shapes every stroke, its vibrato and its intonation; the Fiddle character bows two strings at once, rings the open strings in sympathy and digs in near the bridge. Its window shows the instrument on a stand or in a player's hands. Hear it in the demo songs *Cedar Creek* and *Canon in D*.

- Violin, viola, cello and double bass; the bowed pitch within a cent across the range
- Arco, legato, détaché, staccato, spiccato, pizzicato, tremolo and the chop, per note from the piano roll
- A classical player that shapes each stroke, its vibrato and its intonation by itself
- The Fiddle character: one bow on two strings, sympathetic open strings, a steel set and grit
- Velocity, mod wheel, expression, breath, aftertouch or MPE move the bow
- The same notes give the same samples live and rendered, at any block size

<sub>39 factory presets · [light theme](docs/images/units/arcus-light.png)</sub>

</details>
<details>
<summary><b>Pulsus II</b> — Drum instrument. A drum instrument of synthesized and sampled pads: 808, 909 and modal voices, 16 layers per pad.</summary>

<a href="docs/images/units/pulsus-dark.png"><img src="docs/images/units/pulsus-dark.png" alt="Pulsus II — Drum instrument, its window in Cantus"></a>

Pulsus II is the drum instrument behind the channel rack: each pad is a kick, snare, metal, clap, tom/percussion or sample voice with its own envelope, pitch, filter, transient, drive and velocity section. Every choice a hit makes is seeded from the note, so a render from any bar equals the full render there.

- Kick models Pulsus, 808 and 909, tuned to F1 at Tune 0
- Modal snare, toms and percussion in five materials, and a modal cymbal
- Up to 16 sample layers per pad; round robin Stack, Cycle, Random or No repeat
- 16 choke groups with a fade time per pad; polyphony per pad
- Hi-hat pedal by MIDI controller opens the hat continuously and plays the chick
- Sixteen factory kits on the General MIDI map

<sub>16 factory kits — [hear them](https://cantusdaw.com/#unit-pulsus) · [light theme](docs/images/units/pulsus-light.png)</sub>

</details>

They share one modulation model — eight macros and a matrix you connect by dragging a
source onto a knob — one frame (Play · Edit · Matrix; Tympanum's Kit · Mixer · Matrix), and
the project's undo. Firmus, the simple synth every new track starts with, makes thirteen.

### Effects

Forty-three effects, each in a window with a face of its own; all of them are also CLAP and
VST3 plug-ins for other DAWs.
Seven of them can be heard with and without, on the same excerpt of a demo song, at
[cantusdaw.com](https://cantusdaw.com/#effects).

<table>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/aequalis-dark.png"><img src="docs/images/units/thumbs/aequalis.jpg" alt="Aequalis, its window"></a><br><b>Aequalis</b><br><sub>Equalizer</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/comprimo-dark.png"><img src="docs/images/units/thumbs/comprimo.jpg" alt="Comprimo, its window"></a><br><b>Comprimo</b><br><sub>Compressor</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/terminus-dark.png"><img src="docs/images/units/thumbs/terminus.jpg" alt="Terminus, its window"></a><br><b>Terminus</b><br><sub>Limiter</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/culmen-dark.png"><img src="docs/images/units/thumbs/culmen.jpg" alt="Culmen, its window"></a><br><b>Culmen</b><br><sub>Mastering maximizer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/multiplex-dark.png"><img src="docs/images/units/thumbs/multiplex.jpg" alt="Multiplex, its window"></a><br><b>Multiplex</b><br><sub>Multiband dynamics</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/sibilus-dark.png"><img src="docs/images/units/thumbs/sibilus.jpg" alt="Sibilus, its window"></a><br><b>Sibilus</b><br><sub>De-esser</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/porta-dark.png"><img src="docs/images/units/thumbs/porta.jpg" alt="Porta, its window"></a><br><b>Porta</b><br><sub>Gate and expander</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/tonsor-dark.png"><img src="docs/images/units/thumbs/tonsor.jpg" alt="Tonsor, its window"></a><br><b>Tonsor</b><br><sub>Clipper</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/impetus-dark.png"><img src="docs/images/units/thumbs/impetus.jpg" alt="Impetus, its window"></a><br><b>Impetus</b><br><sub>Transient processor</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/discrimen-dark.png"><img src="docs/images/units/thumbs/discrimen.jpg" alt="Discrimen, its window"></a><br><b>Discrimen</b><br><sub>Transient splitter</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/spatium-dark.png"><img src="docs/images/units/thumbs/spatium.jpg" alt="Spatium, its window"></a><br><b>Spatium</b><br><sub>Reverb</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/fervor-dark.png"><img src="docs/images/units/thumbs/fervor.jpg" alt="Fervor, its window"></a><br><b>Fervor</b><br><sub>Saturator</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/latitudo-dark.png"><img src="docs/images/units/thumbs/latitudo.jpg" alt="Latitudo, its window"></a><br><b>Latitudo</b><br><sub>Stereo imager</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/speculum-dark.png"><img src="docs/images/units/thumbs/speculum.jpg" alt="Speculum, its window"></a><br><b>Speculum</b><br><sub>Analyzer</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/tonus-dark.png"><img src="docs/images/units/thumbs/tonus.jpg" alt="Tonus, its window"></a><br><b>Tonus</b><br><sub>Pitch correction</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/concentus-dark.png"><img src="docs/images/units/thumbs/concentus.jpg" alt="Concentus, its window"></a><br><b>Concentus</b><br><sub>Chorus</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/flexus-dark.png"><img src="docs/images/units/thumbs/flexus.jpg" alt="Flexus, its window"></a><br><b>Flexus</b><br><sub>Flanger</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/phasis-dark.png"><img src="docs/images/units/thumbs/phasis.jpg" alt="Phasis, its window"></a><br><b>Phasis</b><br><sub>Phaser</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/tremor-dark.png"><img src="docs/images/units/thumbs/tremor.jpg" alt="Tremor, its window"></a><br><b>Tremor</b><br><sub>Tremolo and auto-pan</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/vibrans-dark.png"><img src="docs/images/units/thumbs/vibrans.jpg" alt="Vibrans, its window"></a><br><b>Vibrans</b><br><sub>Vibrato</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/anulus-dark.png"><img src="docs/images/units/thumbs/anulus.jpg" alt="Anulus, its window"></a><br><b>Anulus</b><br><sub>Ring modulator</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/translatio-dark.png"><img src="docs/images/units/thumbs/translatio.jpg" alt="Translatio, its window"></a><br><b>Translatio</b><br><sub>Frequency shifter</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/fluctus-dark.png"><img src="docs/images/units/thumbs/fluctus.jpg" alt="Fluctus, its window"></a><br><b>Fluctus</b><br><sub>Volume shaper</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/delay-dark.png"><img src="docs/images/units/thumbs/delay.jpg" alt="Delay, its window"></a><br><b>Delay</b><br><sub>Stereo delay</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/aula-dark.png"><img src="docs/images/units/thumbs/aula.jpg" alt="Aula, its window"></a><br><b>Aula</b><br><sub>Convolution reverb</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/cribrum-dark.png"><img src="docs/images/units/thumbs/cribrum.jpg" alt="Cribrum, its window"></a><br><b>Cribrum</b><br><sub>Auto filter</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/fragor-dark.png"><img src="docs/images/units/thumbs/fragor.jpg" alt="Fragor, its window"></a><br><b>Fragor</b><br><sub>Distortion pedals</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/lapsus-dark.png"><img src="docs/images/units/thumbs/lapsus.jpg" alt="Lapsus, its window"></a><br><b>Lapsus</b><br><sub>Time shaper</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/vetus-dark.png"><img src="docs/images/units/thumbs/vetus.jpg" alt="Vetus, its window"></a><br><b>Vetus</b><br><sub>Lo-fi</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/libra-dark.png"><img src="docs/images/units/thumbs/libra.jpg" alt="Libra, its window"></a><br><b>Libra</b><br><sub>Utility</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/tabula-dark.png"><img src="docs/images/units/thumbs/tabula.jpg" alt="Tabula, its window"></a><br><b>Tabula</b><br><sub>Pedalboard</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/saltus-dark.png"><img src="docs/images/units/thumbs/saltus.jpg" alt="Saltus, its window"></a><br><b>Saltus</b><br><sub>Pitch</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/arca-dark.png"><img src="docs/images/units/thumbs/arca.jpg" alt="Arca, its window"></a><br><b>Arca</b><br><sub>Amp</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/rota-dark.png"><img src="docs/images/units/thumbs/rota.jpg" alt="Rota, its window"></a><br><b>Rota</b><br><sub>Rotary speaker</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/loquax-dark.png"><img src="docs/images/units/thumbs/loquax.jpg" alt="Loquax, its window"></a><br><b>Loquax</b><br><sub>Vocoder</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/fractus-dark.png"><img src="docs/images/units/thumbs/fractus.jpg" alt="Fractus, its window"></a><br><b>Fractus</b><br><sub>Glitch sequencer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/caelum-dark.png"><img src="docs/images/units/thumbs/caelum.jpg" alt="Caelum, its window"></a><br><b>Caelum</b><br><sub>Shimmer reverb</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/vinculum-dark.png"><img src="docs/images/units/thumbs/vinculum.jpg" alt="Vinculum, its window"></a><br><b>Vinculum</b><br><sub>Bus compressor</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/lenis-dark.png"><img src="docs/images/units/thumbs/lenis.jpg" alt="Lenis, its window"></a><br><b>Lenis</b><br><sub>Resonance suppressor</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/cedo-dark.png"><img src="docs/images/units/thumbs/cedo.jpg" alt="Cedo, its window"></a><br><b>Cedo</b><br><sub>Ducker</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/purus-dark.png"><img src="docs/images/units/thumbs/purus.jpg" alt="Purus, its window"></a><br><b>Purus</b><br><sub>Repair</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/comparatio-dark.png"><img src="docs/images/units/thumbs/comparatio.jpg" alt="Comparatio, its window"></a><br><b>Comparatio</b><br><sub>Reference comparator</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/nitor-dark.png"><img src="docs/images/units/thumbs/nitor.jpg" alt="Nitor, its window"></a><br><b>Nitor</b><br><sub>One-knob enhancer</sub></td>
</tr>
</table>

<details>
<summary><b>Aequalis</b> — Equalizer. A 24-band EQ where the display is the control, in zero-latency, natural or linear phase.</summary>

<a href="docs/images/units/aequalis-dark.png"><img src="docs/images/units/aequalis-dark.png" alt="Aequalis — Equalizer, its window in Cantus"></a>

Aequalis is a 24-band equalizer with nine filter shapes, dynamic bands and per-band placement on stereo, left, right, mid or side. You create and shape bands directly on the analyser, key any band from another strip without routing, and match the tone of a reference with EQ match.

- 24 bands, 9 shapes, cuts from 6 to 96 dB/oct, each on stereo, L, R, mid or side
- Zero latency, natural phase (64 samples) or linear phase; latency always on screen
- Dynamic bands in dB and ms, acting above or below the threshold, keyed from any strip
- EQ match fits a reference into ordinary bands and states the remaining error
- Auto gain measured on K-weighted loudness, not estimated from the curve
- Spectrum Grab labels peaks in Hz or note and dB; pull one to make a bell there

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-aequalis) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/aequalis-light.png)</sub>

</details>
<details>
<summary><b>Comprimo</b> — Compressor. A compressor whose detector you can read: nine styles shown as numbers and a measured auto gain.</summary>

<a href="docs/images/units/comprimo-dark.png"><img src="docs/images/units/comprimo-dark.png" alt="Comprimo — Compressor, its window in Cantus"></a>

Comprimo is a feed-forward compressor with peak or RMS detection, a feedback blend, program-dependent and two-stage release, lookahead and 2× or 4× oversampling. The key can come from any strip through its own six-band EQ, and the transfer curve and level history are controls you drag.

- Nine styles, each a visible set of detector numbers, editable in an engine drawer
- Auto gain measured on gated short-term loudness; Compare at matched loudness
- Listen to Output, Wet, Key, Delta (what is taken away) or Compare
- Six-band key EQ and a sidechain from any strip, chosen in the editor, no routing
- Mix 0–200 %, dry gain for parallel compression, lookahead up to 20 ms
- Level history with bars and beats; drag the threshold on it

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-comprimo) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/comprimo-light.png)</sub>

</details>
<details>
<summary><b>Terminus</b> — Limiter. A true-peak limiter with conformance-tested loudness and a history kept in song time.</summary>

<a href="docs/images/units/terminus-dark.png"><img src="docs/images/units/terminus-dark.png" alt="Terminus — Limiter, its window in Cantus"></a>

Terminus is a two-stage mastering limiter, a look-ahead transient stage and a release stage, with true-peak detection checked against a 32× reference. It measures loudness to BS.1770-4 and EBU R128, judges it against delivery profiles in words, and keeps its gain reduction at each bar and beat of the song.

- Five styles (Clean, Punch, Loud, Bus, Safe), each printed as the numbers it sets
- True peak held at least 0.1 dB under the ceiling, verified by a 32× reference
- Song view stores reduction by bar; loudness of the whole song or a time selection
- Delivery profiles (streaming, EBU R128, ATSC A/85) with a written pass/fail verdict
- Monitor Out, 1:1, loudness-matched Match, or Δ (what the limiter takes away)
- 4× soft clipper, 0–12 dB knee, TPDF dither 16–24 bit, silent on digital silence

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-terminus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/terminus-light.png)</sub>

</details>
<details>
<summary><b>Culmen</b> — Mastering maximizer. Up to three bands plus a full band, each with a two-sided curve, into a true-peak brickwall.</summary>

<a href="docs/images/units/culmen-dark.png"><img src="docs/images/units/culmen-dark.png" alt="Culmen — Mastering maximizer, its window in Cantus"></a>

Culmen is a mastering maximizer: a band stage of up to three bands and a full band, each able to compress, expand or lift quiet parts, then a drive into a true-peak brickwall limiter. It meters loudness to EBU R128, and Learn drive sets the drive by measuring the output until it reaches your target.

- Learn drive: a closed loop that stops within 0.3 LU of the target, one undo step
- Two-sided curve per band: hold peaks and lift quiet parts at once, with numbers
- Crossovers: Dynamic (no latency), minimum phase or linear phase, 6–48 dB/oct
- Five delivery targets set target and ceiling in one step; verdict in words and shape
- Integrated, momentary, short-term, LRA, true peak, PLR and input loudness at once
- One time axis shows input, output, brickwall reduction and a lane per band

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-culmen) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/culmen-light.png)</sub>

</details>
<details>
<summary><b>Multiplex</b> — Multiband dynamics. Up to eight bands that compress and expand on both sides, with thresholds dragged on the spectrum.</summary>

<a href="docs/images/units/multiplex-dark.png"><img src="docs/images/units/multiplex-dark.png" alt="Multiplex — Multiband dynamics, its window in Cantus"></a>

Multiplex splits the spectrum into up to eight bands, each with an upper and a lower threshold, so one band can hold its peaks down and lift its quiet parts at once. Bands work on stereo, mid or side, listen to their own signal or a sidechain from any strip, and are edited directly on the display.

- Up to 8 bands; upper and lower sections, each with its own ratio and range
- Three modes: Dynamic (zero latency), Split (Linkwitz–Riley) and Linear phase
- Upper and lower thresholds drawn and dragged against each band's live level
- Attack and release in ms, ratios shown as 4.0:1 or 1:2.0, knee 0–24 dB
- Per-band lookahead 0–20 ms; latency is the largest in use, always shown
- Listen to output, delta or key; a history lane per band

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-multiplex) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/multiplex-light.png)</sub>

</details>
<details>
<summary><b>Sibilus</b> — De-esser. A de-esser that tells an 's' from a bright sound, with a detector you can see and check.</summary>

<a href="docs/images/units/sibilus-dark.png"><img src="docs/images/units/sibilus-dark.png" alt="Sibilus — De-esser, its window in Cantus"></a>

Sibilus turns sibilance down across the whole signal or only in its band. In Single vocal mode a classifier combines two measured features, the band's share of the energy and its spectral flatness, so bright vowels and tones are left alone. A key from any strip, lookahead and mid/side are built in.

- Single vocal and Allround detection; the classifier's confidence drawn per column
- Wide band, Split high or Split band (linear phase, leaves the air above alone)
- Band 1–20 kHz dragged on a spectrum; threshold dragged on the detector lane
- Learn threshold from a passage, in one undo step
- Lookahead 0–15 ms reported for compensation; L/R, M/S, mid only or side only
- Listen to Trigger or Removed; events, average and deepest cut per event

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-sibilus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/sibilus-light.png)</sub>

</details>
<details>
<summary><b>Porta</b> — Gate and expander. A gate and expander with real hysteresis, a MIDI trigger, and hits you can turn into MIDI.</summary>

<a href="docs/images/units/porta-dark.png"><img src="docs/images/units/porta-dark.png" alt="Porta — Gate and expander, its window in Cantus"></a>

Porta is a gate, a downward and upward expander and a ducker around one detector. The key can be its own input or any strip, filtered before the detector; the open and close thresholds are lines you drag on the level history, and it can also be opened by a track's MIDI notes.

- Hysteresis as a parameter: open and close thresholds dragged as lines
- Six styles (Classic, Clean, Vocal, Guitar, Upward, Ducking), each spelled out
- Key high- and low-pass at 12, 24 or 48 dB/oct, dragged on a spectrum
- Hear the gate, the key, or exactly what the gate removes
- Learn thresholds from a passage; hits become a MIDI clip on a new drum track
- Opens from a track's MIDI notes; lookahead 0–10 ms at a fixed 10 ms latency

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-porta) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/porta-light.png)</sub>

</details>
<details>
<summary><b>Tonsor</b> — Clipper. A clipper with a true-peak ceiling and up to 16× oversampling that leaves the rest untouched.</summary>

<a href="docs/images/units/tonsor-dark.png"><img src="docs/images/units/tonsor-dark.png" alt="Tonsor — Clipper, its window in Cantus"></a>

Tonsor cuts the peaks off a sound with a hard, soft or analog-style shoulder. Oversampling up to 16× keeps the harmonics it makes from folding back, and the true-peak ceiling also holds between the samples. The editor shows the curve, the reduction, the share of samples clipped and the overs between samples.

- Hard, Soft and Analog curves, with a 0–12 dB knee under the ceiling
- Oversampling 1× to 16×; samples the curve leaves alone pass to the bit
- True-peak guard: −0.045 dB re the ceiling where a plain clip went +1.88 dB over
- Gain match takes the drive back out after the curve
- Latency 0 at 1× without the guard, at most 1.9 ms at 48 kHz
- Aliasing of a hard-clipped 7 kHz sine: −15.9 dB at 1×, −84.7 dB at 16×

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-tonsor) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/tonsor-light.png)</sub>

</details>
<details>
<summary><b>Impetus</b> — Transient processor. Shapes attack and sustain from level differences, so there is no threshold to set.</summary>

<a href="docs/images/units/impetus-dark.png"><img src="docs/images/units/impetus-dark.png" alt="Impetus — Transient processor, its window in Cantus"></a>

Impetus makes the onsets of a sound louder or softer and its tails longer or shorter by comparing a fast envelope with a slow one, so a quiet hit and a loud one are shaped alike. A split band shapes only the highs or only the lows, and another strip's hits can drive it as a sidechain.

- Attack and sustain from −100 to +100 %, with no threshold
- Split band: Full, Highs or Lows, with a crossover from 40 Hz to 8 kHz
- Sidechain from any strip, chosen in the editor's Detect from field
- No latency; at 0 % the sound passes untouched
- Shows a test hit through the real DSP and the last three seconds
- Measured: attack at +100 % lifts the first 5 ms of each hit by 14.0 dB

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-impetus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/impetus-light.png)</sub>

</details>
<details>
<summary><b>Discrimen</b> — Transient splitter. Splits each hit into transient and body, each with its own gain, compressor and tilt.</summary>

<a href="docs/images/units/discrimen-dark.png"><img src="docs/images/units/discrimen-dark.png" alt="Discrimen — Transient splitter, its window in Cantus"></a>

Discrimen cuts a sound into its transient, the attack of every hit, and its body, everything else. Each part gets its own gain, one-knob compressor and tilt before they are summed back; left alone, the two parts add up to the input to the bit, so it can sit on any track.

- Transient and body sum back to the input to the bit
- Per part: gain ±24 dB, a one-knob compressor and a tilt around 1 kHz
- Zero-latency detection, or a 2 ms look-ahead that catches every onset
- Listen to both, the transient alone or the body alone
- Sensitivity and speed set what counts as a transient and how long it lasts

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-discrimen) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/discrimen-light.png)</sub>

</details>
<details>
<summary><b>Spatium</b> — Reverb. A reverb whose decay you draw in seconds per frequency, with the measured decay shown beside it.</summary>

<a href="docs/images/units/spatium-dark.png"><img src="docs/images/units/spatium-dark.png" alt="Spatium — Reverb, its window in Cantus"></a>

Spatium is a 16-line feedback delay network whose decay time is a curve you draw in seconds, with filters fitted so the tail follows it. The editor shows the curve you asked for, what the engine achieves and what was measured on the real tail, plus a time view with handles on the pre-delay, reflections and decay.

- Twelve named rooms morphed by one Space control; the decay follows, in seconds
- Four styles: Room, Plate, Vintage and Spring
- Decay EQ on a seconds axis; per-octave table of curve, engine and measured
- Measured spectrogram of the real tail with the curve's −30 and −60 dB lines
- Shapeable early reflections, six-band post EQ and freeze; no latency
- Ducking with threshold, range, attack and release, keyed from any strip

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-spatium) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/spatium-light.png)</sub>

</details>
<details>
<summary><b>Aula</b> — Convolution reverb. A real room's reverb from its impulse response, at zero latency, with the response drawn as you shape it.</summary>

<a href="docs/images/units/aula-dark.png"><img src="docs/images/units/aula-dark.png" alt="Aula — Convolution reverb, its window in Cantus"></a>

Aula convolves the sound with an impulse response: a recording of how a room answers a click. It plays fifteen rooms, chambers, halls, plates and springs made by Cantus itself, your own WAV, AIFF or FLAC files — mono, stereo or true stereo — and a free pack of eight real spaces from the OpenAIR library. Stretch, length, decay, a gate, damping and cuts reshape the response itself, and the editor draws it as it will sound.

- Zero latency: the first 64 taps in direct form, then partitions growing eightfold, each one's work spread evenly over the blocks before it is needed
- Within 0.000031 % of a direct convolution (−130 dB of the peak), the same bits at any block size
- Mono, stereo and true-stereo (four-channel) responses at 16, 24 or 32-bit float, any rate, up to 20 s
- Fifteen responses made by Cantus, and a free CC BY pack of eight real spaces, credited
- Stretch, length, attack, decay, a gate on the noise floor, low and high cuts, damping, reverse
- A new response swaps in whole without a click, the tail of what played kept

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-aula) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/aula-light.png)</sub>

</details>
<details>
<summary><b>Fervor</b> — Saturator. Seven saturation models, including a curve you draw, level-matched so louder never wins.</summary>

<a href="docs/images/units/fervor-dark.png"><img src="docs/images/units/fervor-dark.png" alt="Fervor — Saturator, its window in Cantus"></a>

Fervor bends a signal through tape, tube, overdrive, fuzz, clip, fold or a curve you draw, oversampled up to 8× with linear- or minimum-phase filters. A bias adds even harmonics, filters before and after shape the tone, and the editor measures the harmonics of a test tone, with aliasing shown in red.

- Tape, Tube, Overdrive, Fuzz, Clip, Fold and a drawn Curve of up to 16 points
- Oversampling 1× to 8×, linear phase (47–57 samples) or minimum phase (5–8)
- Static level match at −18 dBFS RMS: it never pumps, and the gain is shown
- Harmonics display: even and odd in two hues, aliasing in red, THD readout
- Bias, low cut before and high cut after the curve, tilt, bit and rate reduction
- Stereo, mid only or side only; dry/wet with the dry path delayed to match

<sub>13 factory presets — [hear them](https://cantusdaw.com/#unit-fervor) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/fervor-light.png)</sub>

</details>
<details>
<summary><b>Latitudo</b> — Stereo imager. Width, mono bass and mid/side tone in one device that never delays the signal.</summary>

<a href="docs/images/units/latitudo-dark.png"><img src="docs/images/units/latitudo-dark.png" alt="Latitudo — Stereo imager, its window in Cantus"></a>

Latitudo is the stereo tool for a strip or the master: width, mid and side gain, balance, rotation, swap and polarity; mono below a frequency through a phase-coherent crossover; width in three bands; mid/side shelving; and Haas widening. At its defaults it returns its input to the bit.

- Mono below 20–1000 Hz, phase-coherent: a hard-left source above stays hard left
- Width in three bands, crossovers dragged on a map of width over frequency
- Mid/side tone: low and high shelves on the mid and on the side
- Haas widening, classic or mono-safe (the mono sum stays the input's)
- Vectorscope with level rings; correlation overall, per band and input vs output
- Rotation ±45°, balance, swap and per-channel polarity; no latency

<sub>13 factory presets — [hear them](https://cantusdaw.com/#unit-latitudo) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/latitudo-light.png)</sub>

</details>
<details>
<summary><b>Speculum</b> — Analyzer. Spectrum, spectrogram, scope, vectorscope and R128 loudness in one pass-through analyser.</summary>

<a href="docs/images/units/speculum-dark.png"><img src="docs/images/units/speculum-dark.png" alt="Speculum — Analyzer, its window in Cantus"></a>

Speculum shows what is in a sound and never touches it: spectrum, spectrogram, an oscilloscope triggered or synced to the beat, a vectorscope with phase correlation, and loudness to EBU R128 with peak and RMS per channel. It floats or docks in the workspace, and several can be watched at once.

- Momentary, short-term and integrated LUFS, loudness range and true peak
- Spectrum: FFT 1k–16k, averaging, 0–6 dB/oct slope, peak hold, mid, side or L/R
- Oscilloscope free, triggered, or locked to 1/4 to 8 beats of the song
- A pure pass-through: renders bit-identically to no Speculum
- Docks as a resizable tab; three at once measured with no frame lost at 60 Hz
- Readings checked against the EBU Tech 3341 and 3342 test signals

<sub>8 factory presets — [its card](https://cantusdaw.com/#unit-speculum) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/speculum-light.png)</sub>

</details>
<details>
<summary><b>Tonus</b> — Pitch correction. Real-time pitch correction at a constant 2.7 ms latency, low enough to monitor while recording.</summary>

<a href="docs/images/units/tonus-dark.png"><img src="docs/images/units/tonus-dark.png" alt="Tonus — Pitch correction, its window in Cantus"></a>

Tonus hears a monophonic voice and moves it to a target note chosen from a key and scale, any set of notes, or the notes played on MIDI. The retune speed runs from the hard, stepped effect at 0 ms to a slow, natural pull, and the voice keeps its formants whatever the shift.

- Targets from 13 scales, a one-octave keyboard, MIDI notes or a MIDI melody
- Retune speed 0–400 ms, humanise, flex tolerance and amount
- Formants kept, or moved on purpose with throat ±12 semitones
- Latency 128 samples at 48 kHz (2.7 ms), the same at every setting
- Removes, keeps or doubles the singer's vibrato, or adds a created one
- Pitch display of the last three seconds over note lanes, with a cents meter

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-tonus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/tonus-light.png)</sub>

</details>
<details>
<summary><b>Concentus</b> — Chorus. Classic bucket-brigade chorus models and free voices, with a mono check as it plays.</summary>

<a href="docs/images/units/concentus-dark.png"><img src="docs/images/units/concentus-dark.png" alt="Concentus — Chorus, its window in Cantus"></a>

Concentus thickens and widens: three classic polysynth chorus modes (I, II and I+II, from the circuit's published measurements), four crossed-pair widening modes, and a Free mode of one to four voices, free or synced. The editor draws every voice's delay round one large wheel and checks the mono sum as it plays.

- Seven models plus Free: 1–4 voices, sine or triangle, free or synced to the song
- Mono check: correlation, the mono sum's loss and a verdict in words
- Every voice's delay drawn round a wheel, two cycles to a turn, exactly as the unit plays it
- Bucket-brigade style lines darkened by a 2–20 kHz tone filter
- Model changes glide over 40 ms, so switching while playing does not click

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-concentus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/concentus-light.png)</sub>

</details>
<details>
<summary><b>Flexus</b> — Flanger. A through-zero flanger that draws the comb you hear and reports its latency to compensation.</summary>

<a href="docs/images/units/flexus-dark.png"><img src="docs/images/units/flexus-dark.png" alt="Flexus — Flanger, its window in Cantus"></a>

Flexus mixes the signal with a copy read from a swept delay. The sweep follows an LFO (free or synced), the input's envelope, or a manual position for automation. Through zero, the dry path is delayed 5 ms so the moving copy passes through it, reaching the deep cancellation at the crossing.

- Through zero: dry delayed 5 ms, latency compensated even when automated
- Sweep by LFO (free or synced), by the input's envelope, or by a manual position
- Feedback ±95 % in either polarity; the wet can be inverted
- The comb drawn with the unit's own arithmetic, within 0.6 dB of what plays
- Stereo spread of 0–180° between the channels' LFOs

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-flexus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/flexus-light.png)</sub>

</details>
<details>
<summary><b>Phasis</b> — Phaser. A phaser of 2 to 12 stages with bounded feedback and the response drawn as it moves.</summary>

<a href="docs/images/units/phasis-dark.png"><img src="docs/images/units/phasis-dark.png" alt="Phasis — Phaser, its window in Cantus"></a>

Phasis runs the signal through a cascade of allpass stages and mixes it with the dry, so every two stages make a notch that the LFO sweeps between a low and a high bound. It syncs to the song and draws both the sweep and the response now.

- 2 to 12 allpass stages, a notch for every two
- Feedback of either polarity, bounded at ±95 %
- Six LFO shapes including a stepped random sweep, free or synced to the song
- Sweep bounds from 20 Hz to 16 kHz, moved on a log scale
- Response drawn with the unit's own arithmetic, within 0.3 dB of what plays

<sub>15 factory presets — [hear them](https://cantusdaw.com/#unit-phasis) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/phasis-light.png)</sub>

</details>
<details>
<summary><b>Tremor</b> — Tremolo and auto-pan. Tremolo, auto-pan and harmonic tremolo locked to the song position, with no clicks on a square.</summary>

<a href="docs/images/units/tremor-dark.png"><img src="docs/images/units/tremor-dark.png" alt="Tremor — Tremolo and auto-pan, its window in Cantus"></a>

Tremor moves a sound's level, its place between the speakers or, in harmonic mode, its lows against its highs, in time with the song. The LFO follows the song position, so a render from any bar hears what the full render hears there.

- Modes: Tremolo, Auto-pan (a balance that never raises a channel) and Harmonic
- Synced from 8/1 to 1/32 with dotted and triplet values, or free from 0.05 to 20 Hz
- Six shapes, with a soft edge on the square, the saws and the random steps
- Swing on synced cycles; stereo phase spread of 0–180°
- Draws the next two cycles with a playhead where the unit is now
- In another DAW, the plug-in follows that host's tempo and position

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-tremor) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/tremor-light.png)</sub>

</details>
<details>
<summary><b>Vibrans</b> — Vibrato. A vibrato set in cents, so the pitch swings exactly as far as the knob says at any rate.</summary>

<a href="docs/images/units/vibrans-dark.png"><img src="docs/images/units/vibrans-dark.png" alt="Vibrans — Vibrato, its window in Cantus"></a>

Vibrans makes the pitch waver by reading the sound from a delay line whose length moves. The depth is set in cents, a rise lets the vibrato arrive after each note as a performer's does, and lowering the mix turns it into a one-voice chorus.

- Depth from 0 to 100 cents, the same at any rate
- Rise 0–2000 ms: the vibrato fades in after each silence detected in the audio
- Free rates from 0.2 to 15 Hz, or synced from 8/1 to 1/32
- Sine or triangle; stereo phase spread of 0–180°
- The display draws the pitch, not the delay, over two cycles

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-vibrans) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/vibrans-light.png)</sub>

</details>
<details>
<summary><b>Anulus</b> — Ring modulator. A clean ring modulator with band-limited carriers and a display of what a tone becomes.</summary>

<a href="docs/images/units/anulus-dark.png"><img src="docs/images/units/anulus-dark.png" alt="Anulus — Ring modulator, its window in Cantus"></a>

Anulus multiplies the sound by a carrier, turning every partial into a pair of sum and difference frequencies: bell-like and metallic sounds or, at a few hertz, a tremolo through zero. The carrier is a band-limited sine, triangle or square, and an LFO can swing its frequency.

- Sine, triangle or square carrier from 1 Hz to 5 kHz, band-limited
- The carrier shown as a note with its cents
- No carrier or input bleed: the input's frequency stays below −80 dB
- An LFO swings the carrier up to two octaves either way, free or synced
- Draws every partial a 1 kHz tone becomes, within 1 dB of the DSP
- DC removed after the product; stereo carrier phase spread of 0–180°

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-anulus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/anulus-light.png)</sub>

</details>
<details>
<summary><b>Translatio</b> — Frequency shifter. A frequency shifter with 60 dB or more of sideband rejection from 20 Hz, and barber-pole feedback.</summary>

<a href="docs/images/units/translatio-dark.png"><img src="docs/images/units/translatio-dark.png" alt="Translatio — Frequency shifter, its window in Cantus"></a>

Translatio moves every partial by the same number of hertz, so a harmonic tone stops being harmonic: slow phasing, a detuned shimmer, bells or robots. It is a single-sideband shifter with up, down or both sidebands, feedback for barber-pole spirals and an LFO on the shift.

- Shift from −2000 to +2000 Hz; Up, Down, or Both (left up, right down)
- Other sideband ≥ 60 dB down from 20 Hz to 19.9 kHz (69.2 dB worst measured)
- Feedback up to 95 % stays bounded at any shift
- An LFO on the shift of up to ±1000 Hz, free or synced
- Draws what a harmonic 220 Hz tone becomes; no latency

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-translatio) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/translatio-light.png)</sub>

</details>
<details>
<summary><b>Fluctus</b> — Volume shaper. Draw the pump: a level curve of up to 16 points that repeats in time with the song.</summary>

<a href="docs/images/units/fluctus-dark.png"><img src="docs/images/units/fluctus-dark.png" alt="Fluctus — Volume shaper, its window in Cantus"></a>

Fluctus makes the level follow a drawn curve that repeats with the song: the sidechain pump without a key, gates, swells and chops. Each segment bends with the same six shapes and tension as the automation editor, and the cycle follows the song position.

- Up to 16 points per cycle; a cycle from 4/1 to 1/16 of the song
- Six segment shapes (curve, S, hold, stairs, pulse, wave) with tension
- Follows the song position: a render from any bar matches the full render
- Smoothing of 0–50 ms (2 ms by default) so a step never clicks
- Offset nudges the curve onto the kick

<sub>12 factory presets — [hear them](https://cantusdaw.com/#unit-fluctus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/fluctus-light.png)</sub>

</details>
<details>
<summary><b>Delay</b> — Stereo delay. A stereo echo whose window draws every repeat in time: drag them to set the time and the feedback.</summary>

<a href="docs/images/units/delay-dark.png"><img src="docs/images/units/delay-dark.png" alt="Delay — Stereo delay, its window in Cantus"></a>

Delay is Cantus's stereo echo: a time of up to two seconds or a note value that follows the tempo, feedback, a tone filter inside the feedback path so each repeat is darker than the one before, and ping-pong between the sides. Its window draws the echoes in time — each repeat at its time, on its side when ping-pong is on, falling by the feedback and cooling in colour as the tone takes its highs — and the drawing is the control: drag across for the time, up and down for the feedback. Beside it, what is heard: the repeats to −60 dB, the tail and what the tone takes from each repeat. A change of time glides through a fractional read head, so a sweep bends the pitch as tape does instead of clicking.

- Time from 1 ms to 2 s, or synced: 1/64 to 4/1, dotted and triplet, following every tempo change and the tempo track with no click
- Feedback up to 95 %, with a tone filter from 200 Hz to 20 kHz in the loop
- Ping-pong between left and right, or straight stereo repeats
- The echoes drawn in time and dragged: across for the time, up and down for the feedback
- Slapback, dotted eighth, dub spiral, tape echo, doubler and more, by style and role
- Also a CLAP and VST3 plug-in for other DAWs, following their tempo; its line grows with the note, never while it plays

<sub>13 factory presets — [hear them](https://cantusdaw.com/#unit-delay) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/delay-light.png)</sub>

</details>
<details>
<summary><b>Cribrum</b> — Auto filter. Two analog filters moved in time with the song, over a picture of the music they sieve.</summary>

<a href="docs/images/units/cribrum-dark.png"><img src="docs/images/units/cribrum-dark.png" alt="Cribrum — Auto filter, its window in Cantus"></a>

Cribrum (Latin for a sieve) is two analog-modelled filters — the same five circuits as Cantus's synths: state-variable, transistor ladder, OTA cascade, diode ladder and Sallen-Key — in series or in parallel, moved by an LFO on the song, an envelope follower on the track or a sidechain, and a curve you draw. Each source has its own depth onto the cutoff, the resonance and the vowel. Its window draws the music sieved: the spectrum as grains, lit where it passes and dimmed where it is held back, under both filters' responses as they move; drag a filter's handle across for its cutoff and up and down for its resonance.

- Five filter circuits, low/band/high-pass, notch, peak and a talking vowel filter, 12 or 24 dB/oct
- Resonance that sings in tune: self-oscillation within ±5 cents, measured
- An LFO from 1/64 to 8 bars on the song, an envelope follower with sidechain, a drawn curve
- Follows the song position: a render from any bar matches the full render, to the bit
- Two filters in series or parallel, a stereo spread, oversampling up to 4×
- Three envelope wahs, dub sweep, pump filter, talking lead, telephone, rising build, acid and more

<sub>18 factory presets — [hear them](https://cantusdaw.com/#unit-cribrum) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/cribrum-light.png)</sub>

</details>
<details>
<summary><b>Fragor</b> — Distortion pedals. Five distortion and fuzz pedals modelled from their circuits, up to three on a board in any order, an amplifier head above them whose twelve valves glow with the sound's harmonics.</summary>

<a href="docs/images/units/fragor-dark.png"><img src="docs/images/units/fragor-dark.png" alt="Fragor — Distortion pedals, its window in Cantus"></a>

Fragor is a pedalboard: a green overdrive, an op-amp distortion, a silicon distortion, a germanium fuzz and a triangle muff, each solved from its schematic every sample — so the knobs move the circuit itself and every position sounds as the pedal does. Chain up to three in any order, drag them to reorder, gate the noise before them, and watch one cycle of the note and its harmonics change as you play. Turn the fuzz's Bias down and its battery dies: notes sputter and gate as they fade.

- Circuits solved each sample (the DK method): every small-signal response within 0.1 dB of an independent analysis of the schematic
- Five pedals: overdrive, op-amp distortion with its slew rate, silicon distortion, germanium fuzz with a dying-battery Bias, triangle muff
- Up to three in any order; footswitches that never move the latency; a noise gate before the chain
- Oversampled 2×, 4× or 8× (aliasing −54 dB at the default 4×)
- One cycle in and out and the harmonics, odd and even, live
- Fifteen factory presets for guitar, bass, drums, synths and voice

<sub>15 factory presets — [hear them](https://cantusdaw.com/#unit-fragor) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/fragor-light.png)</sub>

</details>
<details>
<summary><b>Lapsus</b> — Time shaper. Tape stops, half time, stutters, reverse and scratches drawn on the beat: Gross Beat's job, exact to the sample.</summary>

<a href="docs/images/units/lapsus-dark.png"><img src="docs/images/units/lapsus-dark.png" alt="Lapsus — Time shaper, its window in Cantus"></a>

Lapsus (Latin for a slip) bends time and level to the beat. As Gross Beat does, it holds 36 time patterns and 36 volume patterns, chosen apart and played together by their knobs, their pads or a note of each bank's range. A time pattern draws how far behind the music it reads — flat is the music, a fall at the diagonal is the tape stopped, half that is half speed, steeper is reverse, a held step a repeat — and its window shows it over the music, with the slip from where the song is to where it is read.

- 36 time and 36 volume patterns, combined freely, each switched by notes or automation
- Draw them: points, tension, six segment shapes, a pencil snapped to the grid
- Every jump crossfaded (30× smoother than a hard join, measured); a 32-tap sinc read, −95 dB
- A tape stop ends on the bar to the sample at any tempo; a render from any bar matches the full render, to the bit
- Tape stop and start, half and quarter time, rolls, beat repeats, reverse, backspin, scratches, gates and pumps

<sub>17 factory presets — [hear them](https://cantusdaw.com/#unit-lapsus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/lapsus-light.png)</sub>

</details>
<details>
<summary><b>Vetus</b> — Lo-fi. A sound aged as an old medium ages it — bits, sample rate, wow and flutter, worn tape, crackle and the band of tape, radio, telephone or gramophone — with one knob that takes it back in time.</summary>

<a href="docs/images/units/vetus-dark.png"><img src="docs/images/units/vetus-dark.png" alt="Vetus — Lo-fi, its window in Cantus"></a>

Vetus is six modules in the order a recording travels: a cheap converter's bits and sample rate (raw, with its aliasing, or filtered), a tape's wow and flutter, dropouts and wear, crackle, hiss and hum, and the band of the medium that plays it back. Character ages every module that is on at once, and the label prints the year it takes you to. At the centre a cassette — or an LP, your choice — wears every module: the reels waver, the tape creases, dust sparks at the head; beside it the spectrum shows the converter's Nyquist, the bits' noise floor and the medium's band, dragged where you want them.

- Bits from 1 to 24 (rounding, truncation, μ-law, dither); 24 bits without dither passes the sound untouched
- Sample rate down to 1 kHz: raw (a 9 kHz tone at 8 kHz folds back at full level) or filtered (−54 dB)
- Wow and flutter in cents, the wow free or on the song, partly drifting as a tape's
- Crackle, hiss, hum, dropouts and wear fixed to the song: the same in any render, from any bar
- Tape, radio, telephone and gramophone bands, drawn exactly as they sound (within 0.1 dB)
- Fourteen factory presets: cassettes, lo-fi hip-hop, dusty drums, 8-bit, AM radio, telephone, gramophone, VHS

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-vetus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/vetus-light.png)</sub>

</details>
<details>
<summary><b>Libra</b> — Utility. A channel's everyday corrections — gain, balance, width, polarity, swaps and mono, mid and side, DC, a delay to align two microphones — under a brass balance that weighs left against right.</summary>

<a href="docs/images/units/libra-dark.png"><img src="docs/images/units/libra-dark.png" alt="Libra — Utility, its window in Cantus"></a>

Libra is the utility every channel needs. Swap, sum to mono, take one side or listen to the mid or the side alone; invert either channel's polarity; remove DC; delay each channel by whole samples to align two microphones; narrow or widen the image; balance it; set the gain. At its centre a brass balance tilts with the balance, its pans holding each channel's level, delay and polarity, the correlation along its foot; beside it a tuner and a goniometer.

- A wire at its defaults, to the bit; 0 dB exact
- Delays in whole samples, exact, shown in ms or samples
- Stereo, swap, mono, left or right to both, mid, side
- A tuner within ±1 cent on a sine, its reference A from 415 to 466 Hz
- A goniometer and the correlation
- Fourteen factory presets: mono check, polarity flips, alignment, Haas width, mid and side

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-libra) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/libra-light.png)</sub>

</details>
<details>
<summary><b>Tabula</b> — Pedalboard. Cantus's own effects as real pedals on a board — the valve amp with its cabinet, the rotary speaker and nearly every other, any size, in any order, split into two lanes and joined again — with cables that glow with the signal and eight macros over it all.</summary>

<a href="docs/images/units/tabula-dark.png"><img src="docs/images/units/tabula-dark.png" alt="Tabula — Pedalboard, its window in Cantus"></a>

Tabula is a pedalboard of Cantus's own effects: drives, the valve amp and its cabinet, filters, modulation, the rotary speaker, delays, reverbs, each the very effect, so one pedal on the board sounds exactly as that effect alone. Drag pedals to reorder them, drop one on lane A or B to split the chain into two that meet again in time, switch each by its footswitch without a click or a latency jump, and open any pedal's full editor in place. Eight macros move as many knobs as you map to them; Randomise rolls new settings within musical ranges. It starts on a guitar rig, and every preset is a whole board.

- A board of one pedal is that effect, to the bit
- Up to sixteen pedals — the amp with its cabinet and the rotary among them — five sizes, in rows when the board fills
- An A/B split whose lanes meet in time, to the sample
- Footswitches that never move the latency; no click on any change
- Eight macros with learn, and Randomise within musical ranges
- Sixteen boards for guitar, bass, synths, drums and voice; four hold the amp and its cabinet

<sub>16 factory presets — [hear them](https://cantusdaw.com/#unit-tabula) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/tabula-light.png)</sub>

</details>
<details>
<summary><b>Saltus</b> — Pitch. Shift, harmonise, octave and whammy in one unit — the note you play leaping to each voice across a keyboard, the music written on a staff above it as you play.</summary>

<a href="docs/images/units/saltus-dark.png"><img src="docs/images/units/saltus-dark.png" alt="Saltus — Pitch, its window in Cantus"></a>

Saltus moves the pitch of what it hears four ways. Shift adds two voices at fixed intervals, by a mono engine that keeps a voice's formants at 2.7 ms or a poly engine that moves whole chords and mixes. Harmony sings two voices a number of scale degrees from the note heard — in a key, in the chords another track holds, or the melody it plays — keeping the singer's own bends. Octave adds one and two octaves down and one up, from an analog-style divider with no latency or clean. Whammy sweeps a voice from heel to toe with a pedal you rock — or that a held note presses. The engine switch shows each engine's latency, and the factory presets come in both.

- Mono at 2.7 ms with the formants kept, or poly for chords at 85 ms
- Harmony in a key, on another track's chords, or singing its melody
- An analog octave down with no latency, or a clean one
- A whammy rocked by hand, by automation or by held notes
- The input delayed, to the bit, at its defaults; latency reported exactly
- Eighteen factory presets in both engines; choose its starting preset

<sub>18 factory presets — [hear them](https://cantusdaw.com/#unit-saltus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/saltus-light.png)</sub>

</details>
<details>
<summary><b>Arca</b> — Amp. Five valve amps modelled from their circuits and their cabinets — the valves glowing as hard as each one works, the microphone dragged across the speaker's cone.</summary>

<a href="docs/images/units/arca-dark.png"><img src="docs/images/units/arca-dark.png" alt="Arca — Amp, its window in Cantus"></a>

Arca solves each amp's schematic as a circuit, valve by valve: a clean amp, a crunch, a chiming class A, a four-stage high gain and a bass amp, with their tone stacks from their component values, their power amps pushing and pulling, the supply sagging under a loud chord. Its window is the amp: the chassis with its valves in the order the signal meets them, each glowing as hard as it works; the faceplate; and the cabinet, where the microphone is dragged across the cone and back from the grille, or your own impulse response plays. At its defaults — no amp, no cabinet — it passes the sound untouched.

- Five amps solved from their schematics, valve by valve, oversampled
- The supply sags under a loud chord; a sag knob from stiff to soft
- Five cabinets with the microphone's kind, place and distance, or your own impulse response
- The valves glow as hard as each one works
- For guitar, bass, keys and voice; a pedal on the pedalboard too
- Sixteen factory presets; nothing touched at its defaults

<sub>16 factory presets — [hear them](https://cantusdaw.com/#unit-arca) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/arca-light.png)</sub>

</details>
<details>
<summary><b>Rota</b> — Rotary speaker. A rotary cabinet for any track — its horn and drum turning in a cut-away walnut cabinet, ramping between slow and fast at their own pace.</summary>

<a href="docs/images/units/rota-dark.png"><img src="docs/images/units/rota-dark.png" alt="Rota — Rotary speaker, its window in Cantus"></a>

Rota is the rotary speaker of Cantus's organ as an effect for any track: a horn and a drum turning with the speeds and the spin-up and spin-down times measured on the real cabinets, the sound of each read at its Doppler delay, heard through two microphones you move round the cabinet and away from it, through the cabinet's valve amp. Stop, slow and fast — thrown by a click, by automation or by the notes a track plays. Its window draws the cabinet cut away, the rotors turning as the engine turns them, and each rotor's ramp.

- Horn and drum with the published speeds and ramps; a brake that parks them
- Two microphones moved round the cabinet and away from it
- The switch thrown by notes, to the sample
- The cabinet's valve amp, an open or closed back
- No latency; untouched at its defaults
- Thirteen factory presets; a pedal on the pedalboard too

<sub>13 factory presets — [hear them](https://cantusdaw.com/#unit-rota) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/rota-light.png)</sub>

</details>
<details>
<summary><b>Loquax</b> — Vocoder. A vocoder that makes any voice speak through a synthesiser played by your notes, through another track or both — the bands lit by the voice, the levels drawn with the mouse.</summary>

<a href="docs/images/units/loquax-dark.png"><img src="docs/images/units/loquax-dark.png" alt="Loquax — Vocoder, its window in Cantus"></a>

Loquax splits a voice into 8 to 64 bands, follows each band and lays it on the same band of a carrier: its own polyphonic synthesiser played by the notes of any track, another track's sound on the sidechain — a pad, a guitar for a talk-box, a loop — or both. The robot drones a note with no notes at all; the roles can be traded so drums speak; the consonants come through; the formants move without moving the notes; a hold freezes the vowel. Its window is a vocoder's deck: the voice speaking into a gooseneck, a talk-box's tube or a desk microphone, the bank's screen lit band by band where you draw each band's level, and the meter bridge's two needles. At its defaults it passes the sound untouched.

- 8 to 64 bands with slopes of order 4, 6 or 8, measured against the analytic response
- A polyphonic synthesiser played by any track's notes, or another track on the sidechain, or both
- A robot that needs no notes; the roles traded so drums talk
- Consonants through, formants moved, the vowel held
- The band levels drawn on the bank; a gooseneck, a talk-box tube or a desk microphone to speak into
- Fifteen factory presets; no latency; untouched at its defaults

<sub>15 factory presets — [hear them](https://cantusdaw.com/#unit-loquax) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/loquax-light.png)</sub>

</details>
<details>
<summary><b>Fractus</b> — Glitch sequencer. A glitch sequencer and grain cloud: stutters, reverses, tape stops, gates and throws painted on lanes in time with the song, played by your notes too.</summary>

<a href="docs/images/units/fractus-dark.png"><img src="docs/images/units/fractus-dark.png" alt="Fractus — Glitch sequencer, its window in Cantus"></a>

Fractus is ten effects on ten lanes of a step sequencer that follows the song: repeat (with the stutter build that halves each part), reverse, tape stop and start, shuffle, pitch jump, crush, filter sweep, gate, delay throw and the grain cloud. Paint a block with the mouse — its height is its amount, a stroke sets its chance — and it plays on its steps, every join smoothed so nothing clicks; or let held notes play the lanes, quantised to the grid or at once. Beside the lanes a cloud of grains reads the last seconds, pitched to a scale, spread in the stereo field, frozen with one switch. Its window is the machine itself: the pads lit to their amount, the playhead, the keys that play the lanes, and the grains drawn live on a scope. At its defaults it passes the sound untouched.

- Ten modules on ten lanes, 1/4 to 1/64 steps (triplets too), up to four bars, swing
- Repeats replayed to the bit, the stutter build, every join's splatter −62 to −71 dB where a hard cut's is −3 to −14
- Blocks painted with the mouse: height is the amount, a stroke sets the chance
- Held notes play the lanes, on the step or at once
- A grain cloud up to 200 grains a second, pitched to a scale, frozen with one switch
- Eighteen factory presets; no latency; untouched at its defaults

<sub>18 factory presets — [hear them](https://cantusdaw.com/#unit-fractus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/fractus-light.png)</sub>

</details>
<details>
<summary><b>Caelum</b> — Shimmer reverb. A shimmer reverb for spaces no building holds: tails that climb an octave at a time, washes that never end, a sound that swells in, freeze and ducking — under an observatory's night sky.</summary>

<a href="docs/images/units/caelum-dark.png"><img src="docs/images/units/caelum-dark.png" alt="Caelum — Shimmer reverb, its window in Cantus"></a>

Caelum is a tank of 8 or 16 delay lines whose loop carries two pitch-shifted voices: each pass trades part of the tail for itself an interval higher (or lower), so a chord rises into the sky as it rings — and the trade moves energy without making any, so the decay you set is the decay you hear, shimmer or not. Infinite holds the tail for good at the level it has, layering what you play next under a soft ceiling, and its Sustain decides whether the held wash keeps its tone for ever or lets the shimmer carry it away; Freeze holds what is in the tank and lets nothing in; Bloom swells the sound into the space over up to four seconds; the ducking steps the space aside while the dry plays, or while another track does. The pre-delay follows the song's tempo when you ask. Its window is an observatory at night: the tail glowing on the horizon over the tank's water, the shimmer's octaves rising band by band as it ages, the voices set on a brass astrolabe and the decay of each octave glowing in glass tubes. At its defaults it passes the sound untouched.

- 16 or 8 modulated lines; the decay within 3.1 % of the setting in every octave
- Two shimmer voices from −36 to +36 semitones that move energy and make none
- Infinite held for five minutes within 0.4 dB; Freeze within 0.15 dB
- Bloom, ducking by its own input or another track's, a pre-delay synced to the song
- The voices dragged on the astrolabe, the decay dragged on its tubes
- Nineteen factory presets; no latency; untouched at its defaults

<sub>19 factory presets — [hear them](https://cantusdaw.com/#unit-caelum) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/caelum-light.png)</sub>

</details>
<details>
<summary><b>Vinculum</b> — Bus compressor. The bus compressor that glues a mix, three ways — a console's VCA with its Auto release, a photocell leveller and a valve variable-mu — racked, its needles swinging, keyed by any track.</summary>

<a href="docs/images/units/vinculum-dark.png"><img src="docs/images/units/vinculum-dark.png" alt="Vinculum — Bus compressor, its window in Cantus"></a>

Vinculum is the compressor engineers reach for by name on a bus, three ways. The VCA is a console's feed-forward bus compressor on a published gain computer, its ratio, attack and release on stepped switches, with an Auto release of two time constants: a lone hit lets go in a tenth of a second, sustained work slowly, so the mix breathes without pumping. The opto is a photocell lit by the output — soft at first, about 3:1 at depth, near 10:1 in Limit — with the cell's slow memory: the longer it was lit, the longer it lets go. The vari-mu is a valve whose ratio rises as it works, from 1.5:1 to 4:1, or from 4:1 to 20:1 in Limit, its loop solved with no delay so it cannot ring, with the classic limiter's six time positions and an odd-harmonic valve colour you add as you like. Any track can be the key — the drums pressing the whole mix — through a high-pass so the low end does not pull it, and the mix knob makes it parallel. Its window is the unit in its rack: two backlit needle meters with a window on the model's gain element between them, the faceplate's switches and jewel lamps answering a click, and a screen with the transfer curve and eight seconds of reduction. No latency; at its defaults it passes the sound untouched.

- VCA, opto and vari-mu, each settling on its own law within 0.02 dB and reaching its published ratios
- The VCA's Auto release: a lone hit back in 0.1 s, sustained work slowly
- The vari-mu's ratio rising to 20:1 at 12 dB, its six time positions, a valve colour at 2×
- Keyed by any track through a side-chain high-pass; parallel by its mix
- The faceplate's switches and lamps answer a click; the key chosen from its lamp
- Fourteen factory presets; no latency; untouched at its defaults; a pedal on the pedalboard too

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-vinculum) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/vinculum-light.png)</sub>

</details>
<details>
<summary><b>Lenis</b> — Resonance suppressor. Smooths what rings: the whistles, the harsh peaks and the boxy build-ups that stand out of a sound's own spectrum, found moment by moment and taken down by a share — the notes and the tone left alone, on a bench analyser you can watch it work on.</summary>

<a href="docs/images/units/lenis-dark.png"><img src="docs/images/units/lenis-dark.png" alt="Lenis — Resonance suppressor, its window in Cantus"></a>

Lenis listens to a sound the way an engineer sweeps an equaliser for the frequency that hurts, only it does it on every frame. A low-delay analysis compares each frequency with the outline of the sound's own spectrum — an envelope drawn over its peaks, so a note's harmonics and a cymbal's wide sheen are not mistaken for rings — and takes away a share of whatever stands out: at 100 % a resonance comes down to the outline, at 50 % half way. Sharpness says whether only narrow rings count or broad build-ups too, selectivity how far a peak must stand out, and attack and release how fast it follows; the Soft curve barely touches a peak just over the line, the Hard one takes every peak by its share. The focus keeps it where you want it — two limits and six bands you drag on the screen to weight a region or leave it alone. Fast, Standard and Precise trade the frame's length (5, 11 or 21 ms of latency, compensated by the mixer) for detail in the low mids; linked, independent or mid and side; and Listen to what is removed plays only what it takes. Its window is a bench analyser: the input's spectrum as a glowing line with the cut hanging under it as a veil, a bar per frequency of how much is taken, the Depth dial and push keys beside it. At its defaults it passes the sound untouched, only delayed by its latency.

- A +12 dB ring on noise taken down 11.4 dB at full depth (Hard), its neighbours within 0.02 dB
- A note's harmonics are not resonances: a steady note's low partials untouched to 0.00 dB
- Follows a resonance in 8 ms at its fastest attack; three qualities, 5 to 21 ms of latency, compensated by the mixer
- A focus with two limits and six bands dragged on the screen; linked, independent or mid and side
- Listen to what is removed; flat noise barely touched — at half depth what it takes from pink noise is 50 dB under it
- Fourteen factory presets; the input delayed, to the bit, at its defaults; a pedal on the pedalboard too

<sub>14 factory presets — [hear them](https://cantusdaw.com/#unit-lenis) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/lenis-light.png)</sub>

</details>
<details>
<summary><b>Cedo</b> — Ducker. Makes room: the bass gives way to the kick, the music to the voice, or the whole track pumps on the beat in a shape you draw — sample-exact, on a Victorian beam engine whose cam is your shape.</summary>

<a href="docs/images/units/cedo-dark.png"><img src="docs/images/units/cedo-dark.png" alt="Cedo — Ducker, its window in Cantus"></a>

Cedo ducks a track three ways. By another track's sound: route a kick or a voice as its key, filter the key (a high-pass or a band-pass), set a threshold, and the duck attacks along an S, holds from the key's last sample over the line and lets go over exactly the release you set, with up to 10 ms of lookahead so it is down before the transient lands. By the song: a shape you draw over one cycle — a quarter, an eighth, a triplet, a bar — plays on the song's own sample grid, so the pump is the same in every render and from any bar, with swing and smoothed edges that never click. By notes: another track's MIDI fires the shape, its velocity scaling the depth if you like. It can duck the whole sound or only the lows or the highs, split at minimum phase with no latency or at linear phase with no phase turn — its latency an octave under the crossover by default, or a fixed floor if you need a constant one, compensated by the mixer. Its window is a Victorian beam engine: the cam on its flywheel is your shape turning, the beam squeezes a bellows as the track is ducked, and a dark screen shows the shape, what is ducked now and the last four seconds; drag the points, bend the curves, drag the envelope's handles and the threshold.

- Three triggers: another track's sound, the song's beat, another track's notes
- A shape you draw, on the song's sample grid: the same from any bar, swing and click-free edges
- Hold counted from the key's last sample over the threshold; up to 10 ms of lookahead
- Whole, lows or highs, minimum or linear phase; the latency follows the crossover or a fixed floor
- Drag the shape's points and bends, the envelope's handles, the threshold and the crossover
- Seventeen factory presets; untouched at its defaults; a pedal on the pedalboard too

<sub>17 factory presets — [hear them](https://cantusdaw.com/#unit-cedo) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/cedo-light.png)</sub>

</details>
<details>
<summary><b>Purus</b> — Repair. A restoration bench for a track as it plays: mains hum and its harmonics out, clicks and crackle rebuilt, a room's tail lifted off a voice — and what it takes out drawn in its own colour.</summary>

<a href="docs/images/units/purus-dark.png"><img src="docs/images/units/purus-dark.png" alt="Purus — Repair, its window in Cantus"></a>

Purus cleans a track while it plays, in three modules you switch on as you need them. Hum removal notches the mains at 50 or 60 Hz and up to sixteen harmonics, at the frequency you set, followed as the mains drift, or found by itself — or, gently, learns the hum and subtracts it, holding what it learned while a bass note sits on the same frequencies. Click and crackle removal rebuilds each click from the music around it and takes the crackle out of the high band. Room removal predicts a room's tail from the signal and takes it down, its decay set by hand or measured from the pauses. Each module has a key to hear only what it takes out; the latency is only the modules that are on, and Cantus compensates it. Its window is a restorer's bench: a spectrogram on dark glass with what is heard in a warm heat and what is taken out in a cool residue, the hum's harmonics as a comb of needles you drag, the room's tail before and after, three cartridges with their toggles. At its defaults every module is off and the sound passes untouched.

- Hum and up to 16 harmonics down 37–43 dB; fixed, followed within 2 Hz, or 50/60 found by itself
- Gentle de-hum: a bass on 50, 100 and 150 Hz loses under half a decibel
- Clicks rebuilt from the music around them; crackle taken out of the high band
- A room's tail taken down 12 dB and more, its decay set or measured
- Hear what each module removes; the hum's comb and the room's tail dragged on the screen
- Sixteen factory presets; latency only for the modules on; untouched at its defaults

<sub>16 factory presets — [hear them](https://cantusdaw.com/#unit-purus) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/purus-light.png)</sub>

</details>
<details>
<summary><b>Comparatio</b> — Reference comparator. Your mix beside the records you love, at the same loudness: switch without a click, see where the tone, the loudness, the dynamics and the stereo part ways, send the difference to an EQ, and test your ears blind.</summary>

<a href="docs/images/units/comparatio-dark.png"><img src="docs/images/units/comparatio-dark.png" alt="Comparatio — Reference comparator, its window in Cantus"></a>

Comparatio sits on the master's last insert and holds up to eight reference tracks, each a file read from your disk and never copied into the project. Press the big selector and you hear the reference instead of your mix, matched to your mix's loudness — by its integrated loudness, section by section, or by hand — through a crossfade too smooth to click; press it again and your mix is back, to the bit. Between the two decks, a dark screen draws both tonal balances (the reference's from its whole file, yours as it plays), their difference with how sure it is, and the match EQ that would bring yours toward it, sent to an Aequalis before Comparatio as editable bands with one click. The decks read short-term, integrated and momentary loudness, true peak and loudness range; the screen adds crest factor, peak to loudness, the two loudness histograms, and correlation and width in three bands. A blind drawer runs an ABX test and tells you the chance you were guessing. Renders, exports and freezes always hear your mix, never a reference. Its CLAP and VST3 plug-in loads references by path with their size and hash, and says plainly when a file is missing or changed.

- Matched within 0.1 LU (integrated, short-term or by hand); a switch at −94 dBFS of click
- Up to eight references, each with its own analysis; drop a file on it or load one
- Tonal balance and difference in thirds or sixths of an octave, with how sure it is
- Match EQ drawn before it is sent; Send to Aequalis puts editable bands before it
- EBU loudness, true peak, crest, histograms, correlation and width in three bands
- Blind ABX with the exact chance of guessing; renders never hear a reference

<sub>14 factory presets — [its card](https://cantusdaw.com/#unit-comparatio) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/comparatio-light.png)</sub>

</details>
<details>
<summary><b>Nitor</b> — One-knob enhancer. One knob makes a track or a mix shine, level-matched so you hear the colour and not the loudness.</summary>

<a href="docs/images/units/nitor-dark.png"><img src="docs/images/units/nitor-dark.png" alt="Nitor — One-knob enhancer, its window in Cantus"></a>

Nitor turns up one of five characters — Clear, Punch, Warm, Air, Loud — each a recipe of four-band dynamics, downward and upward, with what it adds to the highs and the lows. It brings any programme to one loudness before it acts and back after, so it does the same on a quiet stem as on a loud bus, and its output is matched to its input. On top of the knob: a sub an octave under the bass or on the song's key, the bass's harmonics for small speakers, and harmonics excited band by band.

- One knob over five characters: Clear, Punch, Warm, Air and Loud
- Level-matched: every character at full within 0.5 LU of the dry signal
- The same result at any input level: −20 dB in, the same bands and gains
- A sub that follows the bass an octave down, or sits on the song's key and follows it when it changes
- Harmonics only, by band (body, presence, air), even to odd, oversampled 4×
- No latency, and at 0 the signal untouched, to the bit; also a CLAP and VST3 plug-in

<sub>13 factory presets — [hear them](https://cantusdaw.com/#unit-nitor) · also a CLAP and VST3 plug-in for other DAWs, with the same face · [light theme](docs/images/units/nitor-light.png)</sub>

</details>

Plus the older **Reverb** (kept for the projects that use it), and any **CLAP or VST3** plug-in with a
generic editor or its own window. Every effect is a bit-exact wire at settings that do
nothing, and any strip can key any of them. Fervor, Latitudo and Culmen make the master
chain a mastering chain. Design notes and feature matrices: [docs/plugins/](docs/plugins/)
and [docs/instruments/](docs/instruments/).

### Controllers

Two modulators with windows of their own ([design: ADRs 0144 and 0145](docs/adr/)). They make no sound: they move
the parameters you link to them — an effect's, an instrument's, a hosted plug-in's, a
send's — as Cantus's other modulators do, each link with its own range, and their own axes
and knobs can be automated and learnt by a MIDI controller like any parameter.

<table>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/images/units/tactus-dark.png"><img src="docs/images/units/thumbs/tactus.jpg" alt="Tactus, its window"></a><br><b>Tactus</b><br><sub>X-Y pad controller</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/images/units/calculus-dark.png"><img src="docs/images/units/thumbs/calculus.jpg" alt="Calculus, its window"></a><br><b>Calculus</b><br><sub>Formula controller</sub></td>
</tr>
</table>

<details>
<summary><b>Tactus</b> — X-Y pad controller. Play two parameters at once with one hand, and keep the gesture as a path that loops with the song.</summary>

<a href="docs/images/units/tactus-dark.png"><img src="docs/images/units/tactus-dark.png" alt="Tactus — X-Y pad controller, its window in Cantus"></a>

Tactus is a modulator with a window of its own: a glass pad whose puck drives every parameter you link to its two axes, X and Y, each link with its own range and bend. The puck can glide after your hand, follow a path you draw or record while the song plays, and a gesture recorded as automation writes two lanes in one undo step.

- Two axes driving up to 32 parameters; a range and a bend per link
- Inertia: the puck glides after the hand, from at once to ten seconds behind
- Draw a path, or record one while the song plays; it loops in time with the song
- A recorded gesture writes two automation lanes, X and Y, in one undo step
- Each axis automatable and learnable by a MIDI controller, like any parameter
- Bake its moves into automation lanes, inertia and path included

<sub>4 factory presets · a modulator in Cantus's own matrix, not a plug-in · [light theme](docs/images/units/tactus-light.png)</sub>

</details>
<details>
<summary><b>Calculus</b> — Formula controller. Type a formula of the song's time and three knobs, and it moves any parameter, the same on every render.</summary>

<a href="docs/images/units/calculus-dark.png"><img src="docs/images/units/calculus-dark.png" alt="Calculus — Formula controller, its window in Cantus"></a>

Calculus is a modulator driven by a formula in FL Studio's syntax, typed on a calculator's display with a keypad of the language's words. Its plot shows the last four beats and the next four as the knobs a, b and c are now; a formula that does not compile shows its error at its character and never reaches the audio, and its random words are seeded so a render repeats.

- FL Studio's formula syntax: Sin, Cos, tri, saw, Round, If, Max, Min and more
- Three knobs a, b, c, each automatable, learnable or moved by another modulator
- A broken formula shows its error at the character and keeps the last good one playing
- A plot of four beats past and four ahead, now a lit bead
- Repeatable: time from the song, random words seeded; live equals offline to the bit
- Nine presets on one knob plan: a the rate, b the shape, c the depth

<sub>9 factory presets · a modulator in Cantus's own matrix, not a plug-in · [light theme](docs/images/units/calculus-light.png)</sub>

</details>

### The workspace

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
| ![Workspace, Slate Lapis Night](docs/images/window-night-720.png) | ![Workspace, Slate Lapis Paper](docs/images/window-paper-720.png) |

### Mixer, cables and routing

<p>
  <img src="docs/images/mixer.png" width="76%" alt="The mixer, Extra large, with every cable drawn">
  <img src="docs/images/inspector.png" width="20%" alt="The channel inspector">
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
  <img src="docs/images/matrix.png" width="49%" alt="The routing matrix">
</p>

The **routing matrix** (Alt+F9) shows every source against every destination: click a cell
to route, drag for the level.

### Arrangement, linked clips, piano roll, channel rack

![Linked clips and the clip browser](docs/images/linked.png)

Duplicate a clip, paste it or Alt-drag it and the copy is **the same clip**: edit one and
every copy follows, until *Make unique* (Alt+U). *Link to…* (Alt+N) makes a clip become
another; the inspector's *Link* row counts the copies. The **clip browser** (Alt+F5) lists
every clip as a tile — drag one onto the arrangement, or click it and paint copies along a
track with the **paint tool** (B).

| | |
|---|---|
| ![Piano roll](docs/images/pianoroll.png) | ![Channel rack](docs/images/rack.png) |

The arrangement holds **sections** (named spans of bars above the tracks), **folders** of
tracks, a mode per automation lane and a track's own icon (316, searchable in English and
Spanish), and a tool row — Select, Draw, Slice, Erase, Mute, Zoom — with **Follow** and a
grid menu in musical order with triplets; each clip draws its notes, hits or waveform at
four zooms. The piano roll has FL's seven tools, a keyboard drawn as a piano (ivory and
ebony at a real piano's widths, every C named), the other clips' notes as ghosts and a
velocity lane, and holds 20 000 notes on screen within its frame budget; in the channel
rack a step *is* a note, filled to its velocity, a kit's pads fold under its row, and a
melodic channel shows its pattern as a small roll.

### The score

![The piano roll with its score under it](docs/images/score-roll.png)

**Score** in the piano roll's toolbar (Alt+S) puts the clip's part under the roll as an
engraved staff that follows the playhead and shares the selection; the **Score** pane
(Alt+Shift+S) shows a whole track in systems. The notes are read for the score only — each
beat picks straight values or triplets — and written as Dorico or MuseScore would: ties
that show the beat, beams by the metre, a grand staff whose split follows the hands,
accidentals and courtesy accidentals in the song's key, tempo and metre changes, dynamics
from velocity, 8va lines, in the SMuFL font Bravura.

| The Score pane (Slate Lapis Paper) | A printed page (A4) |
|---|---|
| ![The Score pane](docs/images/score-pane.png) | ![A printed page](docs/images/score-page.png) |

Click a note to select it; ↑ ↓ move it a step of the key; **N** enters notes by letter and
value, as in MuseScore — each edit one undo step. Per track: clef, one staff or two,
transposition (B♭, E♭, F…), the reading grid, the part's name. **MusicXML 4.0** out (a part
or the whole song) and in, vector **PDF** (A4 or Letter, fonts embedded), **Print**.

### The session view, Link and MPE

![The session view: an 8 × 8 set playing, a clip's panel open](docs/images/session-night.png)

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
| ![The session view in Slate Lapis Paper](docs/images/session-paper.png) | ![The orange ring a Launchpad shows](docs/images/session-ring.png) |

A **Launchpad** (Mini MK3, X, Pro MK3) or an **APC** (mini mk2, APC40 mkII) is found when
it is plugged in: the pads launch and light in the clips' colours — green while playing,
flashing while queued, red while recording — and the arrows move the ring the grid shows.

<p>
  <img src="docs/images/sync-bar.png" alt="The top bar's sync group: LINK on with 2 peers and quantum 4, the tempo it follows">
</p>

**Ableton Link** is built in (a Rust implementation, wire-compatible with the SDK): turn on
LINK and the tempo, the beat and start/stop are shared with Live and every Link app on the
network, the peers counted in the top bar. Cantus follows **MIDI clock** or **MIDI time
code** from a port, or sends them, each output with its own offset.

<p>
  <img src="docs/images/midi-ports.png" width="49%" alt="Settings ▸ MIDI: each port's notes, controls, clock, time code, MPE mark and grid">
  <img src="docs/images/mpe-lanes.png" width="49%" alt="The piano roll's per-note lanes: bend, pressure and timbre">
</p>

Settings ▸ MIDI sets each port in one row: notes, controls, clock, time code, **MPE** and
the grid. A port marked MPE plays and records **per-note expression** — bend, pressure and
timbre — kept on each note and edited in the piano roll's lanes; Unda, Calor, Modulus and
Gravis play it, and an MPE plug-in gets it as note expressions or as MPE MIDI.

### AI that works with you — agents, stems, audio to MIDI, mastering

![Claude Code working in Cantus: the AI activity lists its calls, a card asks before a track is deleted](docs/images/ai-agent.png)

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
  <img src="docs/images/ai-settings.png" width="54%" alt="Settings ▸ AI: the AI area, external agents on 127.0.0.1 with a token, and Copy setup for six clients">
  <img src="docs/images/mastering-assistant.png" width="42%" alt="The mastering assistant: Spotify's target, the mix and the proposal measured, the octave balance, the proposed chain and why">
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

![A song separated into drums, bass, other and vocals: four tracks with the AI badge under a Mix stems bus](docs/images/stems-tracks.png)

**Separate stems…** splits a clip into drums, bass, vocals and the rest (or six parts) with
Meta's **HT-Demucs**, in a helper process on your computer through ONNX Runtime — the parts
on their own tracks under a bus, level-true to the original, in one undo step. Measured on
MUSDB18-HQ: **8.80 dB SDR**, the paper's own numbers. **Convert to MIDI…** writes what a
clip plays as notes: a melody by Cantus's pitch tracker, chords by Spotify's **Basic Pitch**
(note for note what Spotify's program gives), drums by Cantus's own detector and Magenta's
drum model.

<p>
  <img src="docs/images/stems-panel.png" width="44%" alt="Separate stems: four or six parts, Fast or Best, the model's licence, size and runtime before it downloads">
  <img src="docs/images/audio-to-midi.png" width="54%" alt="Convert to MIDI: melody, notes and chords or drums, sensitivity, shortest note, the instrument and the model">
</p>

Models are never in the installer: each is downloaded from its maker the first time, after
you see its licence, size and origin, checked by SHA-256 and removable in Settings ▸ Models.

### Sounds

<p>
  <img src="docs/images/packs.png" width="60%" alt="Sound packs: the Salamander Grand Piano, installed, with its credit">
</p>

Free sound packs download on demand from *Sound packs…* — each a cover drawn from what it
holds, with *Get*, its progress or *Installed* — kits, percussion, a TX81Z, the OpenAIR
impulse responses for Aula and the **Salamander Grand Piano** (a Yamaha C5 in 16 velocity
layers), which plays in Exemplar, streamed from disk through a sample cache. Packs are CC0,
or CC BY with the credit shown on the pack's page and in *Help ▸ Credits*; the music you
make with them is yours. In the browser a search groups its sounds by pack or folder, a
star keeps a sound among the **Favourites**, and the chosen sound's card plays, loops and
sets its level as it plays.

### Make it yours

<p>
  <img src="docs/images/appearance.png" width="40%" alt="The Appearance page">
  <img src="docs/images/themes.png" width="58%" alt="The twenty-four themes">
</p>

Dark, light or follow the system; hue, saturation, brightness, contrast, depth, roundness,
density and text size; every colour role named, searchable and resettable — or click any
element of the interface and recolour it on the spot. The taskbar icon is the Cantus mark,
in its own colours or one of eight others, changed live:

<p>
  <img src="docs/images/mark.png" width="70%" alt="The Cantus mark in its own colours and the eight icon colours, on a dark and a light taskbar">
</p>

## In depth: what the latest versions added

The highlights above, at full length. How to read the references: **ADR** numbers are the
decision records in [`docs/adr/`](docs/adr/) (one per structural choice, with its tests);
a **round** is one development cycle, recorded in [`docs/STATUS.md`](docs/STATUS.md); a
**beta** (beta.14, beta.15…) is a public release on the
[releases page](https://github.com/luis314159/cantus-daw/releases).

- **A new look, drawn by hand: Slate** (ADRs 0108, 0111). Three whole-window directions were
  drawn from blank sheets beside FL Studio, and Slate was chosen: a calm grey-blue room, panels
  set apart by value rather than lines, one azure accent spent only on state, your track
  colours as a stripe and a tint until a track is selected, Barlow Semi Condensed with
  figures that never shift. Every icon is drawn for each size it sits at; **316 track icons**
  in 17 families; a top bar in one row; the mixer and its inspector, the cables (four styles),
  the piano roll's keyboard, the rack and the browser redrawn; logo #03. **Slate Lapis** —
  Slate in a night-blue room, lapis on the selection and the logo's gold on the clock, the
  playhead and the loop — is the default; Slate itself, Graphite and gold and Studio ink sit
  beside it, each dark and light, with the ten themes of
  earlier versions redrawn in its system and four new ones — twenty-four, each measured easy
  to read. Delay has a window of its own. It costs no frames: the whole window draws no more
  than before, and nothing redraws at rest.
- **Easier every day** (ADRs 0109, 0110, 0113, 0114). A control moved by automation, a
  modulator, a controller or a VCA says so and how to take it back; the help line is never
  empty and no word is cut off; recent instruments and effects one right-click away; every
  area folds, maximises and is reached from the keyboard. The arrangement gains **sections**,
  **folders**, a mode per automation lane, a track's own icon, and a tool row — Select, Draw,
  Slice, Erase, Mute, Zoom — with **Follow**.
- **Sounds for every style, heard before you choose** (ADRs 0098–0101, 0104). **Factory
  presets** for every unit (more than 750 today), tagged by style and role, each one levelled and checked by a test, auditioned on
  a phrase or on your own clip before it touches the song — and **heard on the
  [website](https://cantusdaw.com/#units)** before you download anything.
  - **Chorda, model 2**: mics, lid and room, shown as a piano in its room rendered in 3-D.
  - **Sectio** slices a loop across Exemplar's keys.
  - **Pulsus** gives every pad its own output and effect chain.
  - **Two sound packs of our own**, public domain (CC0), downloaded when you ask.
- **Measured against FL Studio and REAPER, wins and losses alike** (ADRs 0102, 0106, 0107).
  On the same quiet laptop, like against like (beta.14): on an empty song Cantus's window is
  ready in **0.76 s** against REAPER 7.85's 1.76 s, on a beat starter in **0.77 s** against FL
  Studio 24.1.2's 2.49 s, and it is done working sooner. **At rest it uses less CPU than both**
  (1.1–1.5 % of a core against REAPER's 2.3–3.7 %, 2 % against FL Studio's 6.6 %): a channel
  whose effects hear silence stops running them, to the same bits. It still holds **more
  memory** than both. Round 39's engine makes its parts as the song needs them: beta.14 holds
  **140 MB** on an empty song and **143 MB** on the beat starter (237 and 239 in beta.13),
  against REAPER's 62 and FL Studio's 133: still behind both. The
  [scorecard](docs/scorecard/README.md) says so, with the method to repeat every number.
- **The recording mode** (ADR 0092). *Prepare to record* bakes every strip that feeds the
  master and leaves only what you record live, so a heavy song plays at a low buffer: on the
  development machine, 64 tracks with effects went from 224–590 % of each block's time
  live to 2–4 % in the mode, with no disk underrun in a minute at any buffer from 32 to 1024
  frames. Mix controls stay live; leaving gives the song back bit for bit.
  [More below](#the-recording-mode--the-whole-song-baked-only-your-take-live).
- **A professional studio** (ADRs 0093–0097). VCA faders, mixer snapshots and scene cues; an
  audio editor with a spectrogram, noise reduction by profile and declick; outboard synths
  and effects on time after an automatic latency ping; Mackie Control and HUI surfaces;
  ARA 2 plug-ins on audio clips.

- **A look drawn by hand, FL Studio first** (ADR 0024). Every knob, fader, meter, slot and
  window frame is painted by Cantus's own vector kit, crisp at any zoom from 75 % to 200 %
  and on 4K. Twenty-four themes, **Slate Lapis** by default (ADR 0111); the taskbar icon is the Cantus
  mark, in the colour you choose.
- **An FL-style mixer with cables.** Drag from a strip's port to another strip (a send, the
  only output with Ctrl, a sidechain key with Alt), pre- or post-fader sends, a routing
  matrix (Alt+F9), submixes, groups and a per-channel sheet in the inspector.
- **Linked clips and a clip browser.** A copied pattern stays the same clip until you make
  it unique; the clip browser (Alt+F5) shows every clip as a tile to drag in or paint with
  (B), as in FL's playlist.
- **Forty-three effects, two controllers and twelve instruments of its own** — now with
  **Fides**, the physical-modelling resonator (plucked, bowed and struck strings, bars,
  plates, membranes, bells and glass), **Nitor** (one-knob enhancer), **Tympanum**, the
  acoustic drummer (modelled kits with microphones you move, recorded
  multi-mic kits, each mic on its own strip), **Chorda** playing recorded pianos too, with its
  own mixer, **Cribrum** (auto filter), **Fragor** (distortion pedals), **Lapsus** (time
  shaper), **Vetus** (lo-fi), **Libra** (utility), **Tabula** (pedalboard), **Saltus**
  (pitch), **Arca** (amp), **Rota** (rotary speaker), **Loquax** (vocoder), **Fractus**
  (glitch sequencer), **Caelum** (shimmer reverb), **Vinculum** (bus compressor), **Lenis**
  (resonance suppressor), **Cedo** (ducker), **Purus** (repair) and **Comparatio** (reference
  comparator), the controllers **Tactus** (X-Y pad) and **Calculus** (formula), and **Aula**,
  a convolution reverb at zero latency (ADR 0112) — researched against the best on the market
  and measured — [each one shown below](#instruments), with what it does — plus free sound
  packs, among them the **Salamander Grand Piano**, streamed from disk.
- **Each unit wears its own face** (ADR 0074): its colour, material, controls and the
  display that tells its story, drawn in vectors in light and dark themes. The CLAP and
  VST3 versions wear the same face in any DAW; *Units wear their own faces* switches back
  to the plain look.
- **The score from the piano roll** (ADR 0075). A clip or a track as an engraved staff —
  spelled in the song's key, beamed and tied as an engraver would — beside the piano roll
  or in a pane of its own; edit on the staff, export **MusicXML** and vector **PDF**, print.
- **A session view, in sync, with per-note expression** (ADRs 0076–0080). Live's clip
  grid beside the arrangement (Tab), played from the keyboard, the mouse, MIDI learn or a
  Launchpad or APC; **Ableton Link**, **MIDI clock** and **MTC** in and out; **MPE** from the
  controller to the piano roll's per-note lanes and the instruments.
- **AI that works with you, on your computer** (ADRs 0081–0086). Claude and the other
  assistants drive Cantus through **MCP**, every change one undo step and edits asked
  first; **stem separation** and **audio to MIDI** by models downloaded from their makers
  when you ask; a **mastering assistant** that proposes a chain of our own effects per
  platform.
- **Works with the market's DAWs.** Hosts **CLAP and VST3** plug-ins; ships its own effects as
  **CLAP/VST3** for any other DAW, bit-identical to the native ones; **MIDI files**, **stems**
  and **DAWproject** in and out.
- **Fast, and tested to stay fast.** An audio thread that never allocates, nothing redrawn
  when nothing moves, and more than 8 000 tests — null tests that hold offline renders bit-identical
  to playback, golden images that hold the look, and a frame budget that fails the build
  when the UI gets slow.

## Everything it does

<details>
<summary>The full list, area by area</summary>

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
each mic on its own strip; ADR 0124), plus Firmus, the built-in polysynth.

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
pane, edited on the staff; MusicXML 4.0 in and out, vector PDF and printing.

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
and Bitwig; named layouts; twenty-four themes and the appearance settings above; one text field
everywhere (Enter or a click elsewhere keeps what you typed, Esc puts it back).

</details>

## Build from source

Three commands, once [Rust](https://rustup.rs) is installed (the repository pins its
compiler; `rustup` fetches it by itself):

```
git clone https://github.com/luis314159/cantus-daw.git
cd cantus-daw
cargo run --release -p cantus
```

On **Windows** the build needs the Visual Studio 2022 Build Tools (*Desktop development
with C++*) and LLVM; `cargo run -p xtask -- asio-sdk` fetches Steinberg's ASIO SDK, without
which Cantus builds with WASAPI only. On **Linux** (Ubuntu 22.04 or 24.04),
`bash packaging/linux/deps.sh` installs the packages. Everything else — tests, packaging,
the plug-in scanner and sandbox — is in [docs/DEVELOPING.md](docs/DEVELOPING.md).

More ways to run it:

```
cargo run --release -p cantus                     # build and open Cantus
cargo run --release -p cantus -- --locale es      # in Spanish
cargo run --release -p cantus -- song.cantus      # open a project
cargo run --release -p cantus -- --stress         # 160 000-note stress project
```

**A standalone `.exe`:**

```
cargo build --release -p cantus
```

It is written to `target\release\cantus.exe`, with the Cantus icon; fonts, logos and themes
are inside it, so the file can be copied anywhere and run.

**Our effects as plug-ins for other DAWs:**

```
cargo run -p xtask -- bundle          # target/bundled/Cantus <Name>.clap and .vst3
cargo run -p xtask -- bundle --v3     # a build for modern CPUs (AVX2), 15–25 % faster
```

Copy the `.clap` files to `%LOCALAPPDATA%\Programs\Common\CLAP` and the `.vst3` bundles to
`%LOCALAPPDATA%\Programs\Common\VST3`, then rescan in your DAW.

The compiler is pinned by `rust-toolchain.toml`; what each system needs is in
[docs/DEVELOPING.md §1](docs/DEVELOPING.md#1-install-the-tools-once-per-machine).

## Tests

```
cargo test --workspace                          # unit, property, null, golden-image and budget tests
cargo test -p cantus-engine -- --ignored        # real-device smoke test
cargo clippy --workspace --all-targets
```

The null tests in `crates/cantus-engine/tests/null_tests.rs` are the project's most important
guardrail: they fail if the engine ever produces different output for different block sizes,
or if a render stops matching playback, and they hold the line that a control at its default
must not touch a sample. The kit's golden images (`crates/cantus-ui/tests/golden/`) hold the
look, and `tests/frame_budget.rs` holds the speed.

## Layout

| Crate | License | Purpose |
|---|---|---|
| `cantus-core` | MPL-2.0 | musical time, project model, commands, undo/redo, snapshots |
| `cantus-dsp` | MPL-2.0 | every instrument's and effect's DSP, null-test harness |
| `cantus-engine` | MPL-2.0 | audio thread, transport, mixer graph, delay compensation, offline render |
| `cantus-project` | MPL-2.0 | project file format, migrations, MIDI files, DAWproject |
| `cantus-host` | GPL-3.0-or-later | hosting CLAP and VST3 plug-ins |
| `cantus-plugins` | GPL-3.0-or-later | Cantus's effects as CLAP and VST3 |
| `cantus-link` | GPL-3.0-or-later | Ableton Link in Rust, wire-compatible with the SDK |
| `cantus-ai` | GPL-3.0-or-later | `AiProvider` trait, the tool table, command bridge |
| `cantus-mcp` | GPL-3.0-or-later | the MCP server, written by hand: both protocol generations, permissions, jobs |
| `cantus-ml` | GPL-3.0-or-later | the machine-learning helper process: stem separation and transcription on ONNX Runtime |
| `cantus-video` | GPL-3.0-or-later | video export: MP4 from the system's H.264 and AAC, WebM (AV1 + Vorbis), a PNG MOV and frames for editors |
| `cantus-ui` | GPL-3.0-or-later | the interface, its design system and the hand-drawn kit |
| `cantus` | GPL-3.0-or-later | the binary |

## Licences

| What | Licence | Where |
|---|---|---|
| The engine: `cantus-core`, `cantus-dsp`, `cantus-engine`, `cantus-project`, `cantus-rt` | **MPL-2.0** — a modified file must be published; the engine can be used unchanged inside other programs | [LICENSE-MPL](LICENSE-MPL) |
| The application and every other crate | **GPL-3.0-or-later** — the program as distributed is one combined work under it | [LICENSE-GPL](LICENSE-GPL) |
| The music you make | **yours** — the GPL covers the program, not what you create with it | |
| Sound packs, downloaded on demand | **CC0** or **CC BY** with the credit shown in the pack and in *Help ▸ Credits* | each pack's licence file |
| The name and logos | trademarks of Luis Ángel Almazán: free to use to talk about Cantus truthfully | [TRADEMARKS.md](TRADEMARKS.md) |
| Contributions | merged with the contributor licence agreement | [CONTRIBUTING.md](CONTRIBUTING.md), [CLA.md](CLA.md) |

Which crate is which: [LICENSE](LICENSE) (a pointer to the two licences, so GitHub's sidebar
and some catalogues show the licence as unknown or "other"); why: [ADR 0001](docs/adr/0001-license.md) and
[ADR 0047](docs/adr/0047-licensing-revised.md). Third-party components:
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The bundled fonts
(in `crates/cantus-ui/assets/fonts/`) are licensed under the SIL Open Font License 1.1:
IBM Plex Sans, Sans Condensed and Mono ([licence](crates/cantus-ui/assets/fonts/LICENSE-OFL.txt)),
shipped unmodified — "IBM Plex" is a Reserved Font Name; Barlow Semi Condensed
([licence](crates/cantus-ui/assets/fonts/LICENSE-OFL-Barlow.txt)) and Sofia Sans
([licence](crates/cantus-ui/assets/fonts/LICENSE-OFL-Sofia-Sans.txt)), with tabular figures
by default and without hinting (`tools/fonts/build_faces.py`).

## Community

[**GitHub Discussions**](https://github.com/luis314159/cantus-daw/discussions) is where Cantus's
people meet, in English or Spanish: ask how to do something (*Q&A*), share a song you made
with Cantus (*Show and tell*), propose an idea (*Ideas*), and read what is coming
(*Announcements*). A GitHub account is all it takes.

## Feedback

A problem or a request goes through [GitHub issues](https://github.com/luis314159/cantus-daw/issues),
in English or Spanish: a [bug report](https://github.com/luis314159/cantus-daw/issues/new?template=bug_report.yml),
a [hardware report](https://github.com/luis314159/cantus-daw/issues/new?template=hardware_report.yml)
(how Cantus runs with your audio interface, working or not) or a
[feature request](https://github.com/luis314159/cantus-daw/issues/new?template=feature_request.yml).
Reports get answered and fixed: the first one, a window that flickered on many screens,
was reported on 14 November 2026, had its cause and a workaround three days later, and the
fix shipped in beta.15 ([closed issues](https://github.com/luis314159/cantus-daw/issues?q=is%3Aissue+is%3Aclosed)).

## Support

Cantus is free and stays free; everyone gets the same program, whatever they give, or
nothing at all. If it helps you make music, you can help keep it growing:
[Ko-fi](https://ko-fi.com/luisalmazan314159) ·
[Buy Me a Coffee](https://buymeacoffee.com/angel314159) ·
[Patreon](https://www.patreon.com/c/angel314159/membership) ·
[Liberapay](https://liberapay.com/lalmazan). Donations unlock nothing; the best help is
still to make a song and [tell us](https://github.com/luis314159/cantus-daw/issues) what
got in your way.

## Author

Cantus is designed and built by **Luis Ángel Almazán** — [lalmazan.com](https://lalmazan.com).
The logos are his own designs.
