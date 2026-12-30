# Third-party notices

**Cantus** — a free, open-source digital audio workstation. Created by Luis Ángel
Almazán — [lalmazan.com](https://lalmazan.com). Source: <https://github.com/luis314159/cantus-daw>.

Cantus is built from the work of many people. This file names every part of a Cantus
release that someone else made, the licence it is under and the notices those licences
ask us to carry. Nothing here limits the rights each licence gives you.

- [Cantus itself](#cantus-itself)
- [Patched crates: cpal and asio-sys](#patched-crates-cpal-and-asio-sys)
- [Patched crate: egui-baseview](#patched-crate-egui-baseview)
- [Patched crate: eframe](#patched-crate-eframe)
- [The Steinberg ASIO SDK](#the-steinberg-asio-sdk)
- [Trademarks](#trademarks)
- [Maths: libm and musl](#maths-libm-and-musl)
- [Fonts](#fonts)
- [Bible translations (the verse at start)](#bible-translations-the-verse-at-start)
- [Drivers Cantus links to but does not include](#drivers-cantus-links-to-but-does-not-include)
- [The installer](#the-installer)
- [The Rust toolchain](#the-rust-toolchain)
- [Microtuning: test data and the formats' sources](#microtuning-test-data-and-the-formats-sources)
- [Content](#content) — the sound packs Cantus downloads when you ask, and their
  credits, generated from the content manifest
- [Rust crates](#rust-crates) — every crate compiled into the program, generated from
  `Cargo.lock`
- [Licence texts](#licence-texts) and [standard texts](#standard-texts)

## Cantus itself

Copyright © 2026 Luis Ángel Almazán and the Cantus contributors.

| Part | Licence |
|---|---|
| The application — `cantus` (the program), `cantus-ui`, `cantus-ai`, `cantus-host`, `cantus-content`, `cantus-update`, `cantus-plugins` (the CLAP and VST3 plug-ins), `xtask` | GPL-3.0-or-later (`LICENSE-GPL`) |
| The engine crates — `cantus-core`, `cantus-dsp`, `cantus-engine`, `cantus-project`, `cantus-rt` | MPL-2.0 (`LICENSE-MPL`; each crate's `LICENSE` carries the licence's Exhibit A notice — ADR 0047) |

The program as distributed is a combined work under the **GNU General Public License,
version 3 or later** (ADR 0001). Its complete corresponding source is the Git tag of the
release at <https://github.com/luis314159/cantus-daw>, plus the two inputs that are not
committed there: the Steinberg ASIO SDK (below: where it comes from and its pinned
SHA-256) and the crates from crates.io that `Cargo.lock` names (each listed below). The
logos, icons, the interface's drawings, the factory presets and the demo songs are
original work of the project, under the same licence as the crate that holds them.

## Patched crates: cpal and asio-sys

`third_party/cpal` (cpal 0.18.2) and `third_party/asio-sys` (asio-sys 0.4.0) are the
crates.io releases of the RustAudio project, <https://github.com/RustAudio/cpal>, with
Cantus's ASIO fixes marked `CANTUS PATCH` (`third_party/README.md` lists every change).

- Licence: **Apache License 2.0** — `third_party/cpal/LICENSE`. asio-sys's crate ships
  without the file, so the same project's text is copied to `third_party/asio-sys/LICENSE`.
- Copyright © the cpal and asio-sys authors (RustAudio). Modified by the Cantus
  contributors in 2026, as Apache-2.0 §4(b) asks us to say: the changes are in
  `src/host/asio/` and `src/host/mod.rs` of cpal and in `build.rs`, `src/lib.rs` and
  `src/bindings/mod.rs` of asio-sys.

## Patched crate: egui-baseview

`third_party/egui-baseview` (egui-baseview 0.7.2) is the crates.io release by Billy
Messenger and its contributors, <https://codeberg.org/BillyDM/egui-baseview>, with one change
marked `CANTUS PATCH` (files dragged onto a plug-in's window reach egui: `src/drop.rs`, and
the call in `src/window.rs`; `third_party/README.md`). It is compiled into the Cantus
plug-ins' editors.

- Licence: **MIT OR Apache-2.0**, taken under either — `third_party/egui-baseview/LICENSE-MIT`
  and `third_party/egui-baseview/LICENSE-APACHE`.
- Copyright © the egui-baseview authors. Modified by the Cantus contributors in 2026, as
  Apache-2.0 §4(b) asks us to say: the changes are in `src/drop.rs` (new), `src/window.rs`
  and `src/lib.rs`.

## Patched crate: eframe

`third_party/eframe` (eframe 0.36.1) is the crates.io release of the egui project,
<https://github.com/emilk/egui/tree/main/crates/eframe>, with two changes for several
windows marked `CANTUS PATCH` (`third_party/README.md`): each due window painted in turn on
Windows, and each window's winit handle for the application.

- Licence: **MIT OR Apache-2.0**, at your choice — `third_party/eframe/LICENSE-MIT` and
  `third_party/eframe/LICENSE-APACHE` (the crate ships without the files; the texts are the
  standard ones, the MIT one carrying the egui project's copyright line).
- Copyright © 2018-2021 Emil Ernerfeldt and the egui contributors. Modified by the Cantus
  contributors in 2026: the changes are in `src/native/run.rs`,
  `src/native/glow_integration.rs`, `src/native/mod.rs`, `src/lib.rs` and the new
  `src/native/cantus_windows.rs`.

## The Steinberg ASIO SDK

Cantus's ASIO support is built with the **Steinberg ASIO SDK 2.3.4** (October 2025), which
Steinberg licenses under the proprietary Steinberg ASIO License **or** the GNU General
Public License version 3, at the developer's choice. **Cantus uses it under the GPL-3.0
option.** The SDK's host files (`common/asio.cpp`, `host/asiodrivers.cpp`,
`host/pc/asiolist.cpp` and their headers) are compiled into `cantus.exe` by `asio-sys`.

- Copyright © 2025 Steinberg Media Technologies GmbH. All Rights Reserved.
- The SDK is not committed to Cantus's repository. `cargo run -p xtask -- asio-sdk`
  downloads it from Steinberg,
  <https://download.steinberg.net/sdk_downloads/ASIO-SDK_2.3.4_2025-10-15.zip>, and checks
  its SHA-256, `d5ebf0c20dd2c5f43771fd0c1418f4b361bf52434ee670097cfa6b3a335e2eca`.
- The SDK's `LICENSE.txt` says, in part: *"This Software Development Kit is licensed under
  the terms of the Steinberg ASIO License, or alternatively under the terms of the General
  Public License (GPL) Version 3. You may use the Software Development Kit according to
  either of these licenses as it is most appropriate for your project on a case-by-case
  basis (commercial or not)."* The SDK is provided by Steinberg "as is", without warranty.

## Trademarks

- **ASIO** is a registered trademark of Steinberg Media Technologies GmbH. (ASIO® — the
  *Steinberg ASIO Usage Guidelines* ask for this attribution in product credits and
  documentation.) Cantus uses the word only to say which audio drivers it works with, and
  does not use the ASIO logo.
- **VST** is a registered trademark of Steinberg Media Technologies GmbH. Cantus hosts
  VST3 plug-ins and exports its own effects as VST3 plug-ins through the MIT-licensed
  `vst3` crate (coupler-rs); it does not use the VST logo.
- **CLAP** is the CLever Audio Plug-in API by Bitwig and u-he (MIT licence).
- **World English Bible** is a trademark of eBible.org (see below).
- Windows is a trademark of the Microsoft group of companies. GitHub is a trademark of
  GitHub, Inc. Other names are the trademarks of their owners and are used only to
  describe compatibility.
- "Cantus" is the project's name; a trademark search is pending (ADR 0001).

## Maths: libm and musl

Every transcendental function in Cantus's audio code goes through `libm` 0.2.16 (pinned,
`cantus_dsp::math`), a Rust port of musl's maths library. Its `LICENSE.txt` is printed in
full under [Licence texts](#licence-texts) (look for `libm 0.2.16`): MIT for the crate
(Copyright © 2018 Jorge Aparicio), musl libc's notice (Copyright © 2005–2020 Rich
Felker, et al.), and the notices musl carries from FreeBSD and Sun Microsystems
(Copyright © 1993, 2004 Sun Microsystems).

## Fonts

| Font | Where | Copyright | Licence |
|---|---|---|---|
| IBM Plex Sans, Sans Condensed and Mono (ExtraLight, Light, Regular, Medium, SemiBold, SemiBold Italic, Condensed Italic) | Cantus's interface (`crates/cantus-ui/assets/fonts/`), as IBM publishes them (unmodified: "Plex" is a Reserved Font Name; Mono SemiBold from IBM/plex at commit 73100777cf169aeaf7a71a2648dbc936d1defbaf, sha256 f04d7c488ddf7d1fa99f2574efc3406ea4cbe17bb1af3a1ab960f84d0c96a172) | © 2017 IBM Corp., with Reserved Font Name "Plex" | SIL Open Font License 1.1 — `crates/cantus-ui/assets/fonts/LICENSE-OFL.txt`, printed below |
| Barlow Semi Condensed 1.408 (ExtraLight, Light, Regular, Medium, SemiBold) | the Slate themes' interface, round 39 (`crates/cantus-ui/assets/fonts/`); modified by `tools/fonts/build_faces.py` — tabular figures by default, hinting removed (the licence allows it: no Reserved Font Name) | © 2017 The Barlow Project Authors (https://github.com/jpt/barlow) | SIL Open Font License 1.1 — `crates/cantus-ui/assets/fonts/LICENSE-OFL-Barlow.txt`, printed below |
| Sofia Sans 4.101 (Semi Condensed 500, 600, 650; Condensed 600; Extra Condensed 200, 300) | the Graphite and gold themes' interface, round 39 (`crates/cantus-ui/assets/fonts/`); static instances of the variable fonts made by `tools/fonts/build_faces.py`, with tabular figures by default and no hinting (no Reserved Font Name) | © 2019 The Sofia Sans Project Authors (https://github.com/lettersoup/Sofia-Sans) | SIL Open Font License 1.1 — `crates/cantus-ui/assets/fonts/LICENSE-OFL-Sofia-Sans.txt`, printed below |
| Bravura 1.482 (SMuFL) | the score's music font: the screen, MusicXML's engraving and the PDF, which embeds a subset (`crates/cantus-score/assets/`) | © 2015 Steinberg Media Technologies GmbH, with Reserved Font Name "Bravura" | SIL Open Font License 1.1 — `crates/cantus-score/assets/LICENSE-Bravura-OFL.txt`, printed below |
| Noto Music 2.004, subset to ♭ ♮ ♯ | the music signs in note names, before the emoji fallback in every font chain, round 51 (`crates/cantus-ui/assets/fonts/NotoMusic-Signs.ttf`, and `-Barlow` and `-Sofia` for those faces); modified by `tools/fonts/music_signs.py` — subset to those three characters, which are scaled and moved to stand beside letters and figures, with the ascent and descent of the face they follow (the licence allows it: no Reserved Font Name) | SIL Open Font License 1.1 — `crates/cantus-ui/assets/fonts/LICENSE-OFL-Noto-Music.txt`, printed below |
| emoji-icon-font | the symbol fallback after every Plex face (`crates/cantus-ui/assets/fonts/`, as egui distributed it) | © 2014 John Slegers | MIT — `crates/cantus-ui/assets/fonts/LICENSE-emoji-icon-font.txt`, printed below |

Fonts are bundled with the program; they are not sold by themselves. egui's other default
fonts (Ubuntu Light, Hack, Noto Emoji) are not built into Cantus (round 26). For names in
scripts these fonts lack (Japanese, Korean, Hindi, Arabic…), Cantus reads your operating
system's own fonts from its font folder when they are first needed; they are neither
bundled nor distributed with Cantus.

<!-- font-licences -->

The IBM Plex licence, as `LICENSE-OFL.txt` begins: *"Copyright © 2017 IBM Corp. with
Reserved Font Name "Plex". This Font Software is licensed under the SIL Open Font
License, Version 1.1."*

## Bible translations (the verse at start)

Cantus shows a Bible verse when it starts (on by default; *Settings ▸ General ▸ Show a
verse at start* turns it off). The texts are in `crates/cantus-ui/locales/verses/`; how
they were taken is in that folder's `README.md`. They are data under their own terms, not
under the GPL.

- **Reina-Valera 1960** (`es.txt`) — **not in this build**: Cantus neither carries nor
  shows it until its publisher's written permission is granted, and the file is kept
  privately until then. With the permission, its notice, word for word, will be:

  > Reina-Valera 1960 © Sociedades Bíblicas en América Latina, 1960. Renovado © Sociedades
  > Bíblicas Unidas, 1988. Utilizado con permiso.
- **Reina-Valera 1909** (`es-1909.txt`, the Spanish text Cantus shows) — public domain;
  text from eBible.org.
- **World English Bible** (`en.txt`, the *Updated* edition) — public domain; text from
  eBible.org. "World English Bible" is a trademark of eBible.org; the text is unmodified.

## Demucs (the HT-Demucs graphs) <!-- r34:stems -->

Cantus's stem separation (round 34, ADR 0085) runs Meta's Hybrid Transformer Demucs. The
graphs Cantus carries (`crates/cantus-content/models/htdemucs*.onnx.gz`, no weights in
them), the script that made them (`crates/cantus-ml/tools/export_htdemucs.py`) and the
spectrogram code around them (`crates/cantus-ml/src/stft.rs`, `demucs.rs`) are adapted from
`demucs/htdemucs.py`, `demucs/spec.py` and `demucs/apply.py` of
<https://github.com/facebookresearch/demucs> at commit e976d93e, under this licence:

```text
MIT License

Copyright (c) Meta Platforms, Inc. and affiliates.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The weights are not part of Cantus: they are downloaded from Meta
(`dl.fbaipublicfiles.com`) when a user installs a model, with this licence shown first,
and kept beside the model with it.

## Basic Pitch's note creation, ported to Rust <!-- r34:transcribe -->

Cantus's audio to MIDI (round 34, ADR 0086) re-implements in Rust
(`crates/cantus-ml/src/transcribe_notes.rs`, the windowing in `transcribe.rs`) the note
creation and inference windowing of Spotify's Basic Pitch — `basic_pitch/note_creation.py`
and `basic_pitch/inference.py` of <https://github.com/spotify/basic-pitch> at commit
fa5997af — which is under the Apache License, Version 2.0 (the text is the root's
`LICENSE-APACHE`). The changes: written in Rust; the largest remaining energy of the
Melodia step found through a heap instead of a scan (the same note list). Basic Pitch's
NOTICE file:

```text
Basic Pitch
Copyright 2022 Spotify AB

This product includes software developed at
Spotify AB (http://www.spotify.com/).

This product includes software from Librosa (ISC).
* Copyright (C) 2013--2017, librosa development team.

This product includes software from mir_eval (MIT)
* Copyright (C) 2014 Colin Raffel

This product includes software from numpy (BSD)
* Copyright (C) 2005-2022, NumPy Developers.

This product includes software from pretty-midi (MIT)
* Copyright (C) 2014 Colin Raffel

This product includes software from resampy (ISC)
* Copyright (C) 2016, Brian McFee

This product includes software from scipy (BSD)
* Copyright (C) 2001-2002 Enthought, Inc. 2003-2022, SciPy Developers

This product includes software from tensorflow (Apache 2.0)
* Copyright (C) 2019 Google, LLC <packages@tensorflow.org>

The tests for `basic-pitch` include audio files from the
Vocadito dataset liscened under Creative Commons
Attribution 4.0 International. The dataset can be found at:
https://zenodo.org/record/5578807#.YnRm5vPMKDU
```

Basic Pitch's model (`nmp.onnx`) and Magenta's Onsets and Frames Drums (as converted to
ONNX by a third party, Apache-2.0) are not part of Cantus: they are downloaded when a user
installs them, their licences shown first and kept beside them.

## ONNX Runtime (downloaded with a model) <!-- r34:stems -->

The inference runtime, ONNX Runtime by Microsoft (MIT), is not part of Cantus's
installers: it is downloaded with the first model a user installs, its `LICENSE`,
`ThirdPartyNotices.txt` and `Privacy.md` kept beside it. Its telemetry is turned off.

## The Microsoft Visual C++ runtime (Windows) <!-- r34:stems -->

Beside `cantus-ml.exe` the Windows installer puts Microsoft's C++ runtime libraries
(`vcruntime140.dll`, `vcruntime140_1.dll`, `msvcp140.dll`, `msvcp140_1.dll`), which ONNX
Runtime needs. They are Microsoft's redistributable files, distributed app-locally as
the Visual Studio licence's *Distributable Code* terms allow
(<https://learn.microsoft.com/visualstudio/releases/2022/redistribution>). They stay
under Microsoft's terms — the Microsoft Visual C++ Redistributable licence,
<https://visualstudio.microsoft.com/license-terms/> — and are not under the GPL or any
licence of Cantus's; Cantus only places them beside its helper, unchanged and signed by
Microsoft. Copyright (c) Microsoft Corporation.

## Drivers Cantus links to but does not include

- **FlexASIO** by Etienne Dechamps (MIT licence), <https://github.com/dechamps/FlexASIO>.
  Not bundled. The installer's optional, unticked *FlexASIO driver (downloaded now)*
  component downloads its latest release from GitHub and runs its own installer; the app's
  *Get a low-latency driver* window only opens its release page.
- **ASIO4ALL** by Michael Tippach. Not bundled and never downloaded by Cantus (its licence
  does not allow redistribution): the app opens <https://asio4all.org> in your browser.
- The interface makers' own drivers: links to their pages only.

## The installer

`Cantus-<version>-windows-x64-setup.exe` is made with **NSIS** 3.11
(<https://nsis.sourceforge.io>): NSIS is under the zlib/libpng licence (Copyright ©
1999–2025 NSIS Contributors); its LZMA decompressor, which the installer contains, is
under the Common Public License 1.0, and NSIS's source code is available from that site.

## The Linux AppImage

`Cantus-<version>-x86_64.AppImage` begins with the **AppImage type 2 runtime**
(<https://github.com/AppImage/type2-runtime>, MIT licence), a separate, statically linked
program that mounts the image and starts Cantus; it is not linked with Cantus. It is built
with musl (MIT), squashfuse (BSD-2-Clause), libfuse 3 (its library under the LGPL-2.1: the
runtime's source and build scripts are at that address, so it can be rebuilt with a
modified libfuse), zstd (BSD) and zlib (zlib licence). The image's
`usr/lib/fallback/pipewire/libpipewire-0.3.so.0` is Cantus's own stand-in and holds no
PipeWire code; `usr/lib/fallback/xkb` carries **libxkbcommon-x11** (MIT, Copyright © the
xkbcommon authors, <https://xkbcommon.org>) and **libxcb-xkb** (X11/MIT, Copyright © the
XCB authors, <https://xcb.freedesktop.org>), used only where the system has none. On Linux Cantus uses the system's own libraries, none of them bundled: the GNU C
library (LGPL-2.1), ALSA's libasound (LGPL-2.1), libpipewire (MIT), and libjack (LGPL-2.1)
when it is installed — opened at run time.

## The Rust toolchain

`cantus.exe` and the plug-ins contain the Rust standard library (`std`, `core`, `alloc`),
Copyright © The Rust Project Developers, under MIT OR Apache-2.0
(<https://github.com/rust-lang/rust>), and link to the Microsoft C runtime that Windows
provides (on Linux, the system's C library).

## ARA 2 bindings (Celemony) <!-- r36:ara -->

`crates/cantus-ara/src/sys.rs` is generated from the C header `ARAInterface.h` of **ARA_API**
release 2.3.0 (<https://github.com/Celemony/ARA_API>), Copyright (c) 2012-2025 Celemony
Software GmbH, published under the **Apache License, Version 2.0** (text: `LICENSE-APACHE` in
the repository). The bindings are marked as generated from it. "ARA" is Celemony's name;
Cantus claims no endorsement by, or partnership with, Celemony Software GmbH.

## Microtuning: test data and the formats' sources <!-- r42:tuning -->

Cantus's Scala reader is tested with files from Surge's **tuning-library**
(<https://github.com/surge-synthesizer/tuning-library>, `tests/data`), kept in
`crates/cantus-core/tests/data/tuning-library/` and not part of any build. They are under the
**MIT License**:

```text
Copyright 2019-2020, Paul Walker

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

The Scala scale archive (Manuel Op de Coul, huygens-fokker.org) is read by a test tool from
its download (`tools/test/scala-archive.sh`); none of its files is in Cantus. The MIDI Tuning
Standard is the MIDI Manufacturers Association's; ODDSound's MTS-ESP client (0BSD) was read
for its behaviour, and a test ports its decoding as an independent oracle. The historical
temperaments are built from their published construction rules.

## Arcus's realistic musicians (MakeHuman) <!-- r42:arcus-upper -->

The realistic woman and man who may hold an Arcus instrument
(`crates/cantus-ui/assets/figures/{woman,man}.fig`) are built by
`tools/arcus-figures/build_figures.py` from **MakeHuman 1.x**'s assets, dedicated to the
public domain under **CC0 1.0** (<https://creativecommons.org/publicdomain/zero/1.0/>): the
base mesh, its macro and face targets, the default skeleton and its weights
(<https://github.com/makehumancommunity/makehuman>, `makehuman/data`; its LICENSE.md §C), the
suit `male_elegantsuit01`, the shoes `shoes04`, the skins `young_caucasian_female/male` (also
as the skin's fine detail, `{woman,man}_skin.png`), the hair `ponytail01` and `short02`, the
brows `eyebrow001` and `eyebrow010` and the lashes `eyelashes01` (their textures as
`{woman,man}_{hair,brow,lash}.png`; the hair's as its strands' maps), the eyes' textures
`bluegreen_eye.png` and `brownlight_eye.png` (cropped round the iris as
`{woman,man}_eye.png`) (`makehuman_system_assets_cc0.zip`,
files.makehumancommunity.org; each asset's licence CC0 in its pack manifest). CC0 asks for no credit;
it is given gladly, here and in *Help ▸ About Cantus*. No MakeHuman code (AGPL) is used: the
converter reads the assets' plain-text formats itself. The faces are original (generic
averages and modifiers chosen by eye), not any person's.

## Halitus's pictures (Cantus's own) <!-- r51:halitus -->

The saxophones of Halitus's window (`crates/cantus-ui/assets/halitus/*.png`) are Cantus's own
work: the instruments are modelled in `tools/design/r51halitus/` (`sax_model.py`,
`sax_build.py`) and rendered by `render_sax.py` and `curtain.py`; no photograph and no
generated image is in them. `assets/halitus/SHA256SUMS` holds the hash of each, and a test
holds the files to it. Mitsuba 3 (BSD-3-Clause) made the renders; none of it is in Cantus. The
fingerings shown are read from the published chart named in
`crates/cantus-ui/src/views/inst/halitus_fingers.rs`.
