<p align="center">
  <img src="web/assets/logo.svg" width="112" alt="The Cantus mark: a gold C around an orange waveform">
</p>

<h1 align="center">Cantus™</h1>

<p align="center">
  <b>A free, open-source digital audio workstation for Windows, Linux and macOS (preview), in the spirit of FL Studio.</b><br>
  Arrange, record, mix and master, with instruments and effects of its own — each drawn by hand,
  so you can see what it does to your sound.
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

<p align="center">
  <img src="docs/images/window-night.png" alt="Cantus playing its demo song Neon Tide: the sample browser, the arrangement, the mixer with its cables and the inspector">
</p>

Cantus is a whole DAW for free: no account, no subscription, no telemetry, and open source, so
it cannot be taken back. It is [measured against FL Studio and REAPER](#how-it-compares), and
the row it loses is published beside the ones it wins.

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

## What you get

- **The whole song in one program.** Arrangement, piano roll, channel rack, a mixer you wire with
  cables, recording and a session view. Export to WAV, FLAC, MP3 and Ogg.
- **A conductor's score.** [The tracks you select, a folder or the whole song](docs/tour/README.md#the-score)
  on one page, with slurs, bows and articulations; edit across staves, and send it out as
  MusicXML, PDF or print.
- **Fourteen instruments and forty-three effects**, with more than 750 presets you hear before
  they touch the song. The effects also run in other DAWs as CLAP and VST3.
- **A saxophone, still young.** Halitus is modelled from the reed to the bell. A held note comes
  close to a real one; whole phrases have not been compared, and it does not sound like a real
  one yet. Try it and tell us.
- **Your plug-ins too:** CLAP, VST3 and ARA 2. CLAP and VST3 run outside Cantus by default, so
  one that crashes does not take the song with it.
- **Recording at a low buffer.** [*Prepare to record*](docs/tour/README.md#the-recording-mode--the-whole-song-baked-only-your-take-live)
  renders everything but your take, and gives the song back to the bit when you leave.
- **Outboard gear and surfaces.** External synths and effects kept on time, Mackie Control and
  HUI, Ableton Link, MIDI clock, MPE.
- **An assistant, if you want one.** Claude and others operate Cantus through MCP, every change
  one undo step. Stem separation, audio to MIDI and mastering run on your computer.
- **An export that is what you heard**, sample for sample. The tests hold it.

<table>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/tour/instruments.md"><img src="docs/images/units/thumbs/chorda.jpg" alt="Chorda, its window"></a><br><b>Chorda</b><br><sub>Modelled grand piano</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/instruments.md"><img src="docs/images/units/thumbs/arcus.jpg" alt="Arcus, its window"></a><br><b>Arcus</b><br><sub>Bowed strings</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/instruments.md"><img src="docs/images/units/thumbs/tympanum.jpg" alt="Tympanum, its window"></a><br><b>Tympanum</b><br><sub>Acoustic drummer</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/instruments.md"><img src="docs/images/units/thumbs/unda.jpg" alt="Unda, its window"></a><br><b>Unda</b><br><sub>Wavetable synth</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><a href="docs/tour/effects.md"><img src="docs/images/units/thumbs/caelum.jpg" alt="Caelum, its window"></a><br><b>Caelum</b><br><sub>Shimmer reverb</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/effects.md"><img src="docs/images/units/thumbs/vetus.jpg" alt="Vetus, its window"></a><br><b>Vetus</b><br><sub>Lo-fi</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/effects.md"><img src="docs/images/units/thumbs/cedo.jpg" alt="Cedo, its window"></a><br><b>Cedo</b><br><sub>Ducker</sub></td>
<td align="center" valign="top" width="25%"><a href="docs/tour/effects.md"><img src="docs/images/units/thumbs/vinculum.jpg" alt="Vinculum, its window"></a><br><b>Vinculum</b><br><sub>Bus compressor</sub></td>
</tr>
</table>

[All the instruments](docs/tour/instruments.md) · [All the effects](docs/tour/effects.md) ·
[A tour of the program](docs/tour/README.md) · [Every feature](docs/tour/features.md) ·
[What the latest versions added](docs/tour/in-depth.md) · [Hear them in your browser](https://cantusdaw.com/#units)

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

## Build it yourself

With [Rust](https://rustup.rs) installed:

```
git clone https://github.com/luis314159/cantus-daw.git
cd cantus-daw
cargo run --release -p cantus
```

What each system needs, the plug-in builds, the tests and the crates are in
[docs/BUILDING.md](docs/BUILDING.md); working on the code, in [docs/DEVELOPING.md](docs/DEVELOPING.md).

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

## Take part

- **Ask, share a song, propose an idea:** [Discussions](https://github.com/luis314159/cantus-daw/discussions),
  in English or Spanish.
- **Report a problem:** a [bug](https://github.com/luis314159/cantus-daw/issues/new?template=bug_report.yml),
  or [how your audio interface went](https://github.com/luis314159/cantus-daw/issues/new?template=hardware_report.yml),
  working or not. [What has been fixed](https://github.com/luis314159/cantus-daw/issues?q=is%3Aissue+is%3Aclosed).
- **Support it:** [Ko-fi](https://ko-fi.com/luisalmazan314159) ·
  [Buy Me a Coffee](https://buymeacoffee.com/angel314159) ·
  [Patreon](https://www.patreon.com/c/angel314159/membership) ·
  [Liberapay](https://liberapay.com/lalmazan). Donations unlock nothing: everyone gets the same
  program.

## Who makes it

> *"Whatever you do, work at it with all your heart."* — Colossians 3:23

I am a Christian, and that verse is why Cantus is made with excellence and honesty, completely
free for everyone. A verse greets you at start and has a switch that turns it off for good:
Cantus never asks you to share the belief. [Why I'm building Cantus →](docs/WHY.md)

**Luis Ángel Almazán** — [lalmazan.com](https://lalmazan.com). The logos are his own designs.
