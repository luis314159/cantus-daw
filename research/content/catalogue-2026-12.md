# Free instruments and sound packs from inside Cantus — the update and a proposal (December 2026)

*The owner's asks of 2026-12-03: (1) "they say this plugin called Player is an excellent free
drum kit — try it and check online how it works, to see if we integrate it with a download link
or as recommended"; (2) "more free recommended plug-ins / virtual instruments, linked for direct
download and installation from Cantus, and more sound packs, well grouped, with pictures".
This builds on round 20's research (`instruments.md`, `samples.md`, `storage.md` here), which
already verified most of the field and the legal frame, and on ADR 0030 (content) and ADR 0042
(CC0 and CC BY accepted). Research and a proposal only; nothing is built.*

## 1. "Player" is BFD Player

A free acoustic-drum instrument from BFD Drums (inMusic), built on their flagship BFD3 engine,
released in October 2023 and still offered.

| | |
|---|---|
| What you get | The free **Core** library (about 5 GB of acoustic drums: kits, grooves, mix setups); expansions sold separately (USD 29.99 each at launch) |
| Formats | VST3, VST2, AU, AAX, and a standalone app — **VST3 is what Cantus hosts** |
| Systems | Windows 10 22H2 or later; macOS (the vendor's own pages disagree: "Ventura and later" against "10.14–14"); Apple Silicon native |
| Account | **Yes.** On first launch it asks you to create (or log into) a free BFD account, confirm the e-mail, and it activates by syncing with that account |
| Disk / RAM | 2 GB minimum, 5.25 GB for all content; 4 GB RAM, 8 GB recommended |
| May Cantus download or install it? | **No — link only.** The installer sits behind the vendor's account and its terms grant no redistribution. Cantus may show a card that opens the vendor's page |

Sources: [BFD Player (vendor)](https://www.bfddrums.com/bfd-player), [MusicRadar](https://musicradar.com/news/free-bfd-player-drum-plugin),
[Production Expert](https://www.production-expert.com/production-expert-1/free-plugin-bfd-player?format=amp),
[Sound On Sound](https://www.soundonsound.com/news/bfd-release-free-bfd-player),
[Plugin Boutique](https://www.pluginboutique.com/products/11402-BFD-Player),
[KVR](https://kvraudio.com/news/bfd-drums-releases-bfd-player---free-drum-instrument-58989).

**Trying it in Cantus needs the owner's account** (the activation is personal), so it was not
installed this session. Once he has installed it, the test is quick and worth doing before it is
recommended: Cantus scans it, loads it on a track, plays a groove, renders it, saves and reopens the
song, and the result goes on the card ("tested with Cantus 0.1.0-beta.N").

**Against Tympanum.** BFD Player is a sampled kit — the kind of thing Tympanum's recorded tables
already are (DRSKit, the Muldjord and CrocellKit kits through Tympanum). It is worth recommending as
a second, different-sounding acoustic kit, not as a replacement.

## 2. The other free drum instruments, as of today

| | What it is | Gate | Cantus can |
|---|---|---|---|
| **MT Power Drum Kit 2** (Manda Audio) | The most recommended free acoustic kit for rock and pop; VST3 on Windows and macOS (Linux builds reported) | No account: a code shown on first launch is entered on the vendor's site; donationware with a nag screen. Download only from the vendor (antivirus complaints about mirrors) | Link only |
| **Steven Slate Drums 5.5 Free** | Acoustic kits; licence through PACE / iLok | iLok — a poor fit for "free" | Link only, low priority |
| **Geonkick** | Open-source drum **synthesizer** (kicks, snares, percussion), GPL-3, VST3 on Windows | None | **Install directly** (see §3) |

Sources: [Bedroom Producers Blog, free drums](https://bedroomproducersblog.com/free-vst-plugins/drums/),
[Amped Studio](https://ampedstudio.com/blog/best-free-vst-plugins/),
[Production Expert on MT Power Drum Kit 2](https://www.production-expert.com/production-expert-1/free-plug-in-mt-power-drumkit-2-from-manda-audio?format=amp),
[Geonkick (GitHub)](https://github.com/Geonkick-Synthesizer/geonkick).

## 3. The proposal: one catalogue, two kinds of card

Round 20 drew the line and nothing has moved it: **open-source plug-ins may be installed by
Cantus; freeware may only be linked.** The owner's "direct download and installation" is therefore
possible for the first kind and not for the second, and the catalogue should say which is which on
the card itself rather than hide it.

### 3.1 "Install" cards — open source, fetched from the author, installed by Cantus

Cantus downloads the author's own release file (never a re-hosted copy), checks a SHA-256 pinned in
Cantus's signed manifest, unpacks it into the user's plug-in folder, scans it, and offers it in the
instrument picker. Uninstall removes exactly what it put there. Each card carries the licence, the
version, the upstream page and the source link (the GPL's source duty is met by the author's
published source, and mirrored beside Cantus's release as round 20 recommends, because upstream
releases can vanish).

| Plug-in | What it fills | Licence | Formats | Already on this machine |
|---|---|---|---|---|
| **Surge XT** | Hybrid synth, 2 800+ patches — the flagship | GPL-3.0 | CLAP, VST3 | **yes** |
| **Odin 2** | Polished semi-modular analogue-style synth | GPL-3.0 | CLAP, VST3 | **yes** |
| **OB-Xf** | OB-X-style polysynth (never call it "Oberheim") | GPL-3.0+ | CLAP, VST3 | no |
| **Dexed** | DX7-style FM, loads DX7 banks (never "Yamaha DX7" as a name) | GPL-3.0 | CLAP, VST3 | no |
| **Geonkick** | Drum synthesis | GPL-3.0+ | VST3 (Windows) | no |
| Six Sines, Firefly Synth 2, JC303, RipplerX | Round 20's other CLAP-first picks | GPL-3.0 / MIT | CLAP, VST3 | no |

Two of these are installed here already, and the compatibility pass on them has been run (round
44, `cargo test -p cantus-host --test real_instruments -- --ignored` with `CANTUS_PLUGINS` on the
system's plug-in folders: each scanned in the separate scanner, loaded, a chord played, its state
saved and loaded into a fresh instance and every value compared, then put on a track through the
whole host, played, the song saved and reopened in a fresh host):

| Plug-in | Format | Load | Params | Chord peak | State round trip | In Cantus | Reopened | Editor |
|---|---|---|---|---|---|---|---|---|
| Odin 2 | CLAP | 289 ms | 258 | +3.3 dBFS | 258/258, same bytes | −10.2 dBFS | yes | yes |
| Odin 2 | VST3 | 202 ms | 2 339 | +3.3 dBFS | 259/259, same bytes | −10.2 dBFS | yes | yes |
| Surge XT | CLAP | 877 ms | 775 | −3.4 dBFS | 775/775, same bytes | −16.5 dBFS | yes | yes |
| Surge XT | VST3 | 781 ms | 2 855 | −4.9 dBFS | 775/775, same bytes | −16.5 dBFS | yes | yes |

**It found a Cantus bug first, and it is fixed.** Odin 2's CLAP build crashed the host process
(an access violation) every time a saved song with it was reopened. Narrowed step by step: not
the loader, not two hosts at once, not the order of state and activation, not the values the host
flushes after a state (a change that stopped resending them was made, measured not to matter, and
withdrawn). The cause: after its state, the hosted unit compares the song's 64-bit values with the
plug-in's own **bit for bit**, and Odin keeps its values in 32 bits, so five of them read back a
rounding apart (0.40007898 against 0.40007895) and were sent as changes in its first audio block,
where it fell. Two values of one parameter now count as the same within a millionth of their
size (`cantus_host::unit::same_value`, `unit::tests::a_value_back_from_32_bits_is_not_sent_again_and_a_real_change_is`);
a change a person can hear still goes at once. In the app's default isolation the crash would have
taken down the plug-ins' helper on every reopen, not Cantus itself — but every song with Odin 2
would have opened silent.

Notes for the cards: Odin 2's default patch peaks at **+3.3 dBFS** on a raw chord (over full scale
before Cantus's mixer); Surge XT's output is not repeatable from run to run nor the same at two
block sizes, which is its own modulation and is reported, not asserted.

### 3.2 "Get it" cards — freeware, opened in the browser

A card with the vendor's page, what the vendor requires (an account, an e-mail, an app, iLok), the
formats, whether it has been tested with Cantus, and why it is worth having. Cantus never downloads
these files.

| | Why | Requires |
|---|---|---|
| **BFD Player** | Acoustic drums, 5 GB, grooves | BFD account |
| **MT Power Drum Kit 2** | Acoustic drums for rock and pop | activation code (no account) |
| **sforzando** (Plogue) | SFZ player, one of the few freeware **CLAP** instruments | none known |
| **TyrellN6** (u-he) | Classic analogue-style synth, **CLAP** | none (no serial) |
| **Vital** (free tier) | Top wavetable synth | Vital account |
| **BBC Symphony Orchestra Discover** | A whole orchestra in 360 MB | Spitfire account |
| **Decent Sampler** + **Pianobook** | Thousands of free community libraries (Exemplar already reads `.dspreset`) | e-mail |
| **Ample Guitar M Lite / Bass P Lite** | Acoustic guitar and bass — Cantus's open gap | account not verified |

**Changed since round 20:** Spitfire's free LABS is reported discontinued on 31 October 2026 (round 20 had already found its site redirecting to Splice INSTRUMENT), its content
moved into Splice INSTRUMENT, which needs a Splice account
([Production Expert](https://www.production-expert.com/production-expert-1/spitfire-audio-labs-discontinued-2-packs-left-behind-in-the-move-to-splice-instrument));
it drops off the list. **sfizz** is archived (round 20 found it); Exemplar already covers SFZ.

### 3.3 Sound packs, grouped, with pictures

Cantus already offers 39 packs (`crates/cantus-content/manifest/content.json`), and only the nine
bitKlavier microphone packs have a picture. What the owner asks for is two things the manifest does
not have yet: **groups** (a shelf a person browses: *Pianos, Drums & percussion, Orchestra, Bass,
World, One-shots & loops, Spaces*) and **a cover for every pack**.

- **Covers are Cantus's own drawings**, in the kit's style, one per pack — never a vendor's logo or
  photograph (their marks are not ours to show, and a CC0 sample set's licence covers the sounds,
  not anyone's artwork). A cover is a small file next to the pack in the content repository, named
  in the manifest: a manifest format bump and a fixture, like every model change.
- **The next packs**, all CC0 or CC BY and all verified by round 20 unless marked: the rest of
  **VSCO 2 Community Edition** (brass, woodwinds, keys; Cantus has its percussion and strings),
  instruments from **VCSL** (world instruments, keys, mallets; CC0), **Freepats' electric and synth
  percussion** (CC0, SFZ), **SM Drums** (public domain, WAV), and the remaining **Karoryfer** CC0
  instruments. Out, as before: Salamander Drumkit (CC BY-SA), Sonatina (Sampling Plus), anything
  "royalty-free, do not redistribute", and Hydrogen kits without a stated licence.

Sources: [VSCO 2 CE](https://versilian-studios.com/vsco-community/),
[VCSL](https://github.com/sgossner/VCSL), [Freepats percussion](https://freepats.zenvoid.org/Percussion/electric-percussion.html),
[SFZ instruments, drums](https://sfzinstruments.github.io/drums).

## 4. What is the owner's to decide, and what is not

Mine to decide by the excellence bar (and decided above): link-only for freeware, install-from-the-
author for open source, Cantus's own covers, the groups.

**His:** creating the BFD account to test BFD Player (the activation is personal); and round 20's
still-open legal pair — whether Cantus mirrors the GPL plug-ins' source next to its own releases
(recommended) and whether a GPL-3 §7 additional permission is added for loading non-free plug-ins.

## 5. Size of the work

A round's feature, not an afternoon's: the catalogue view (both card kinds, the groups, covers),
the installer (download, verify, unpack, register, scan, uninstall, all through the proxy and
resumable, as ADR 0030's content manager already does for packs), the manifest bump, an ADR, both
locales, the end-to-end test that installs a real open-source plug-in through the app and plays it,
and the covers themselves. The compatibility pass on Surge XT and Odin 2 can start at once.
