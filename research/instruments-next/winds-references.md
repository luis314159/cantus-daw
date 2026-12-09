# Winds: the reference recordings (W0, saxophone first)

Written 2026-12-09 for W0 of `winds-design.md` (§4 and §7.1). Every licence below was read on
the source's own page or API that day and is quoted in the set's `SOURCE.md`
(`tools/sound-refs/sources/winds/<set>/`); every file is catalogued in
`tools/sound-refs/catalog.toml` (`winds-*` sets, with `[[set.instruments]]` naming each
physical instrument) and listed with its instrument, player, articulation, note and dynamic
in the set's `notes.tsv` (`sources/winds/make_notes.py` writes them). The audio lives under
`$CANTUS_REFS/winds/` (F:\projects\cantus-refs\winds), never in the repository.

Labels as in the design study: **[M]** measured or read at the source, **[I]** inferred, **NV**
not verified.

## 1. The owner's decisions of 2026-12-09

1. **Iowa MIS ships with credit.** Its terms ("Since 1997, these recordings have been freely
   available on this website and may be downloaded and used for any projects, without
   restrictions") are accepted like CC BY by ADR 0042's amendment of 2026-12-09. Every Iowa
   set in the catalogue (Arcus's cello, bass, violin and viola too) is now `ship-credit`.
2. **"Busca bien"**: search hard for saxophone recordings (§3).
3. **Good-sounds is treated as CC BY 4.0**, ship-credit, from now on: *"Yo me hago cargo de lo
   que pase"* (the owner, 2026-12-09). The conflicting texts stay quoted beside the ruling
   (§4); ADR 0042's amendment records it as a ruling on this record only, revisited if MTG
   answers otherwise. The owner sends the e-mail of §4.3 himself.

## 2. What was downloaded

[[DOWNLOADED]]

## 3. What the search found

Three searches ran in parallel (Freesound's pages; dataset repositories and university
databases; sample makers, archives and stem sites), each licence read on the item's own page.
Verdicts: **ship** (CC0, public domain), **ship-credit** (CC BY, or Iowa's terms),
**measure** (analysis only), **out**.

### 3.1 The finds that matter

| Find | What it gives the saxophone | Licence (quoted) | Verdict | Taken |
|---|---|---|---|---|
| **SaxTimbre** (Carvalho et al., INESC TEC; doi:10.7910/DVN/WSFBIJ, 2026) | Tenor: long tones with and without vibrato and quarter-tones on a **five-step dynamic ladder** (VerySoft–VeryLoud) at eight pitches, low B♭ to **altissimo** C; growl (8), subtone (4), slap (39), flutter (7), bisbigliando (8), multiphonics (5); 191 files, 143 MB | Dataverse: "CC0 1.0" | ship | all |
| **ChoraleBricks** (Balke, Berndt, Müller; AudioLabs Erlangen; Zenodo 20849469, v1.1.0, 2025) | **Legato chorale lines** played alone: alto sax 20 tracks, **baritone sax 18**, with note and f0 annotations; flute, oboe, clarinet, trumpet and other winds; a Schoeps MK 4 at about 2 m in a treated room ("rather than the dry sound", the paper) | Zenodo "cc-by-4.0"; the site: "licensed under a Creative Commons Attribution 4.0 International License" | ship-credit | sax, flute, oboe, clarinet, trumpet tracks |
| **clruwe on Freesound** (packs 7489, 7499, 7599–7607) | One player's **tenor** sustains, **down-bends, falls, growl, smears, staccato, trills, multiphonics**; **alto** sustains (velocities 31–127), smears, growls; **baritone** sustains at three velocities, scoops ("Ups"), falls; dry, 44.1 kHz/16-bit stereo | each sound's page: "Attribution 4.0" | ship-credit | HQ previews (originals need a login) |
| **rockwehrmann on Freesound** | Alto (tagged Howie Smith's horn): **subtone** ×3 (8–18 s), breath, multiphonics, slap, alternate-fingering trills, glissandi, flutter, straight tones (a few files processed, marked) | "Creative Commons 0" | ship | HQ previews |
| **uauaua on Freesound** (packs 700, 2975) | Soprano (Yanagisawa, Selmer S80 B*, Marca 1½; coincident cardioids): 83 **multiphonics** numbered as in Kientzy, 34 melodic fragments | "Creative Commons 0" | ship | HQ previews |
| **Dry phrases on Freesound** | DieRechnug 607303 (1:56, 96 kHz, "dry", unedited, horn not stated), HenKonen's tenor riffs and solos, Hockinfinger's Conn tenor (Brilhart 6, MXL 2001), xserra's alto ballad phrase, omegagroove's dry tenor phrases, mistakeless's 6-min legato alto scale, Toprak Barut's 25+ min of scale improvisations (emirdemirel's Chord-Scale Dataset), Kataguruma's soprano lines | "Creative Commons 0" / "Attribution 4.0" / "Attribution 3.0" per sound | ship / ship-credit | HQ previews |
| **URMP** (Rochester; Dryad doi:10.5061/dryad.ng3r749) | 12 sax parts in 11 pieces (sax kind not stated), each played alone in an **anechoic sound booth** (AT2020, 48 kHz/24-bit) | Dryad: `"license": "https://spdx.org/licenses/CC0-1.0.html"` (the lab's own pages state none) | ship | **no**: one 12.1 GB `Dataset.tar.gz`, no part can be read alone |
| **Register control in saxophone playing** (Ruiz, Eguia et al.; Zenodo 22141453) | 14 alto players' blowing pressure and lip force (675 sensor files), a **measured alto input impedance**; the 280 WAVs look like a real-time model driven by the sensors, not an acoustic sax (NV) | repository LICENSE: "licensed under the Creative Commons Attribution 4.0 International License (CC BY 4.0)" for the data; Zenodo field "mit-license" | ship-credit (data) | no (461 MB zip; the impedance and sensor files are worth taking for W1's bore check) |
| **GenImpro** (Trump; Zenodo 5205838) | Soprano sax free improvisation, one player per channel of a duo (48 files, 566 MB; the partner may bleed in, NV) | "cc-by-4.0" | ship-credit | no |
| **TU Berlin anechoic database** (Weinzierl et al. 2017) | Modern alto and **tenor**, chromatic pp and ff, **anechoic**, 32-mic sphere (1.9 and 1.7 GB zips) | 2017 item: no licence; the 2024 SOFA release: "CC BY-SA 4.0" | measure | no (worth one e-mail to the authors asking for CC BY on the tenor) |
| **Public-domain 78s** (Library of Congress National Jukebox on archive.org) | Rudy Wiedoeft's *Saxarella* (1923) and *Saxema* (1924), Clyde Doerr's *Saxanola* (1922), with piano: phrasing, vibrato, slap | "Public domain. Sound recording first published 1923; statutory protection ended per Music Modernization Act, 17 U.S.C. sec. 1401 …"; PD Mark 1.0 | ship (measure in practice: acoustic-era band) | yes (MP3) |

### 3.2 Checked and out, or measure only

| Item | Why |
|---|---|
| simondsouza's tenor/alto/soprano packs on Freesound (very popular) | "Attribution NonCommercial" |
| PhonosUPF's CC0 sax clips | the pages say "processed" or "band filtered remix" |
| Saxophone Trills Dataset (ISMIR 2025, 5 tenor players) | "CC BY-NC-SA 4.0": measure |
| PRAIG saxophone-a2s (alto and tenor melodies, scales) | "cc-by-nc-sa-4.0": measure |
| JazzSAMBA (sax stems in a quintet) | "cc-by-nc-sa-4.0": measure |
| MedleyDB, IRMAS | CC BY-NC-SA; IRMAS is commercial excerpts: out |
| Medley-solos-DB (tenor clips) | its CC BY rests on MedleyDB (NC-SA) and commercial solos: measure, as the study had it |
| Filosax | "may only be used for non-commercial research purposes": out (confirmed) |
| Charlie Parker Omnibook stems | separated from commercial records: out |
| Bach10 | no licence, a form to download: measure |
| OrchideaSOL | audio under the Ircam Forum licence: measure if its terms allow |
| Philharmonia, Cambridge-MT, Looperman, Pianobook, Decent Samples | no redistribution, educational only, or no terms: out |
| Wikimedia Commons sax files other than *Sax_growl.ogg* | CC BY-SA, CC BY 2.5, GPL, or a living composer's piece: out |
| ccMixter | most sax stems BY-NC; the CC BY ones are tiny or synthetic: out |
| Musical Artifacts sax soundfonts | labels unreliable ("I do NOT own the … saxophones"): out |
| MTG Solo Sax SFZ (sfzinstruments) | the same Good-sounds notes trimmed and looped: not taken (the originals are) |
| NSynth reed family | CC BY 4.0 but 16 kHz and unnamed sources: low value |
| BYU directivity (tenor, baritone) | CSV directivity only, "available for general usage": measure (radiation) |
| UNSW saxophone acoustics (Wolfe) | "© Joe Wolfe", no licence: measure (impedance and fingerings) |

## 4. Good-sounds: the licence conflict

### 4.1 What each source says (read 2026-12-09)

| Source | Date | Where | Text, verbatim |
|---|---|---|---|
| Zenodo record 820937 (doi:10.5281/zenodo.820937), API `zenodo.org/api/records/820937` | created 2017-06-29, modified 2021-03-08 | `metadata.license` | `{"id": "cc-by-4.0"}` |
| the same | | `metadata.description`, under "License:" | "This work is licensed under the Creative Commons Attribution-NonCommercial 4.0 International License. To view a copy of this license, visit http://creativecommons.org/licenses/by-nc/4.0/ or send a letter to Creative Commons, PO Box 1866, Mountain View, CA 94042, USA." |
| Zenodo record 4588740, version "1.1" (the latest; the concept record 820936 redirects to it) | created 2021-03-08 | `metadata.license` and the description | the same two texts; files `good-sounds.zip` (the same 13 906 331 564 bytes), `sounds.json`, `takes.json`, `packs.json`, `ratings.json` |
| CORA, Repositori de Dades de Recerca (CSUC), doi:10.34810/DATA2314, API `dataverse.csuc.cat/api/datasets/:persistentId/?persistentId=doi:10.34810/DATA2314` | deposited 2025-06-01, published 2025-06-05, version 1.0; contact Xavier Serra | `license` | `{"name": "CC BY 4.0", "uri": "http://creativecommons.org/licenses/by/4.0"}` |
| the same, `Good-sounds-dataset-readme.txt` | "This file has been created on 10-06-2025 by Xavier Serra." | "ACCESS INFORMATION" | "1. Creative Commons License of the dataset: Creative Commons Attribution 4.0 International (CC BY 4.0)" (its abstract names only flute, clarinet, trumpet, violin and cello; its `sounds.json` lists the saxophones, oboe, piccolo and bass too; its zip is truncated at 2.17 GB) |
| MTG's page, https://www.upf.edu/web/mtg/good-sounds (where `mtg.upf.edu/download/datasets/good-sounds` leads) | undated; links to Zenodo 4588740 | "Conditions of Use" | "Dataset compiled and authored by Oriol Romani Picas, Hector Parra Rodriguez, Giuseppe Bandiera, Dara Dabiri & Xavier Serra. Copyright © 2016 Music Technology Group, Universitat Pompeu Fabra. All Rights Reserved. The Good-sounds.org dataset is provided with a CC BY-NC 4.0 license" (links `creativecommons.org/licenses/by-nc/4.0/`) |
| Freesound, user MTG, packs 20239–20242 and 20247–20254 ("Sax Alto single notes" … "Sax Baritone single notes (played badly)"; 20243–20246 do not exist) | uploaded 2016-09-16 | each pack page "License: Attribution"; each sound page, e.g. 358431 "Sax Alto - A#4" | "Attribution 3.0 — You are free to share … and to remix … as long as you credit the author of the sound" (`creativecommons.org/licenses/by/3.0/`); the description: "Recorded in the context of the good-sounds.org project from the Music Technology Group, Universitat Pompeu Fabra, Barcelona. Part of the Good-sounds dataset …" |
| mirdata's loader, `mirdata/datasets/good_sounds.py` (master) | | `license_info` | "Creative Commons Attribution Share Alike 4.0 International." (a third party's reading) |

**Which is most authoritative and newest.** The newest statement made by the rights holder
is CORA's: deposited in June 2025 by Xavier Serra, MTG's director and one of the dataset's
authors, in UPF's institutional research-data repository, with **CC BY 4.0** in both the
record's licence field and the readme he wrote. Zenodo's own licence field agrees; its
description (2017, copied into 2021's version) and MTG's web page (copyright 2016) say BY-NC;
the Freesound copies MTG uploaded say CC BY 3.0. **The most authoritative and newest source
is CC BY 4.0** [M], with two caveats [I]: CORA's abstract names five instruments only (the
saxophones are in its metadata but not in its text), and MTG's page still says BY-NC.

### 4.2 The ruling

The owner, 2026-12-09: treat the full Good-sounds dataset (Zenodo 820937) as **CC BY 4.0**
and use it now, ship-credit, not measure-only — *"Yo me hago cargo de lo que pase."* It is in
ADR 0042's amendment of that date (a ruling on this record only, revisited if MTG answers
otherwise), in the catalogue's `winds-good-sounds` set (licence, terms, use) and in its
`SOURCE.md`, with every text above quoted beside it. The two string sets taken in round 42
(`study-good-sounds-cello`, `-violin`) were already catalogued CC BY 4.0 from CORA's readme.

### 4.3 The e-mail to MTG (a draft; the owner sends it himself)

To: mtg-info@upf.edu (the contact on MTG's page) · Cc: xavier.serra@upf.edu (the contact of
the CORA record)

> **Subject:** Which licence applies to the Good-sounds dataset?
>
> Dear MTG team, dear Professor Serra,
>
> I develop Cantus, a free and open-source digital audio workstation. We are building
> physical models of wind instruments, and we judge them blind against real recordings. The
> Good-sounds dataset is one of the best references we have found: thank you for recording
> it and for making it public.
>
> Before we use it, we would like to be sure of its licence, because the sources we found
> disagree:
>
> - Zenodo records 820937 and 4588740: the licence field says CC BY 4.0, but the
>   description says "Creative Commons Attribution-NonCommercial 4.0".
> - MTG's page (upf.edu/web/mtg/good-sounds): "provided with a CC BY-NC 4.0 license".
> - The CORA re-deposit of June 2025 (doi:10.34810/DATA2314): CC BY 4.0, in the record and in
>   its readme.
> - The notes MTG uploaded to Freesound (the saxophone packs 20239–20254): CC BY 3.0.
>
> Could you tell us which licence applies today to the whole dataset, and in particular to
> the saxophone, flute, clarinet, oboe and trumpet recordings? If it is CC BY 4.0, we would
> credit it as "Good-sounds dataset, Oriol Romaní Picas, Héctor Parra Rodríguez, Dara Dabiri
> and Xavier Serra, Music Technology Group, Universitat Pompeu Fabra (CC BY 4.0)", or in any
> other way you prefer.
>
> We may use short excerpts in listening tests and demonstrations distributed with Cantus,
> always with that credit. Cantus is free, and a paid edition may exist in the future, so a
> non-commercial licence would mean we keep the recordings for our own analysis only.
>
> One more thing you may want to know: the `good-sounds.zip` in the CORA record is 2.17 GB
> and ends in the middle of the clarinet files, without the zip's central directory; the
> Zenodo zip is complete (13.9 GB).
>
> Thank you very much for your time.
>
> Kind regards,
> Luis Ángel Almazán
> Cantus

## 5. The gaps that remain

[[GAPS]]
