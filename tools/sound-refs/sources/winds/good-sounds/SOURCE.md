# Good-sounds dataset (MTG–UPF): the saxophones, and the oboe, flute, clarinet and trumpet

- **URLs:**
  - Zenodo, the audio's source: https://zenodo.org/records/820937 (doi:10.5281/zenodo.820937),
    `good-sounds.zip`, 13 906 331 564 bytes. Version 1.1 is https://zenodo.org/records/4588740
    (the same zip, plus the JSON files); the concept record 820936 points at it.
  - CORA (CSUC) re-deposit, metadata only: https://doi.org/10.34810/DATA2314 (its zip is
    truncated at 2.17 GB; see `sources/study/good-sounds/SOURCE.md`).
  - MTG's page: https://www.upf.edu/web/mtg/good-sounds (reached from
    `mtg.upf.edu/download/datasets/good-sounds`).
  - MTG's copies on Freesound: packs 20239–20242 and 20247–20254 (user MTG).
- **What was taken:** range-read from the Zenodo zip, CRC-32 checked, every member under
  `good-sounds/sound_files/<pack>/neumann/` for the four saxophones' packs (alto `saxo_raul`,
  `sax_alto_scale_raul`, `sax_alto_scale_2_raul`; tenor `saxo_tenor_raul`,
  `sax_tenor_tenor_scales_raul`, `sax_tenor_tenor_scales_2_raul`; soprano `saxo_soprane_raul`;
  baritone `saxo_bariton_raul`), then the oboe (`oboe_marta`), the flute (`flute_almudena_*`),
  the clarinet (`clarinet_pablo_reference`, `_dynamics_stability`, `_pitch_stability`) and the
  trumpet (`trumpet_ramon_*`), Neumann only; `README.txt` and `database.sqlite`. The iPhone,
  AKG and Sony takes and the other packs were left (sizes in
  `research/instruments-next/winds-references.md`).
- **Per-file notes:** `notes.tsv` (instrument, player, pack, note, dynamics, the
  dataset's `klass` tag, the Freesound id where MTG uploaded the note), from CORA's
  `sounds.json`, `takes.json` and `packs.json` (the copies under `study/good-sounds/meta`).
- **Access date:** 2026-12-09.

## Licence: what each source says (read 2026-12-09)

| Source | Where it says it | Text, verbatim |
|---|---|---|
| Zenodo 820937 (2017-06-29, modified 2021-03-08) | `metadata.license` (API) | `{"id": "cc-by-4.0"}` |
| Zenodo 820937 | description, "License:" | "This work is licensed under the Creative Commons Attribution-NonCommercial 4.0 International License. To view a copy of this license, visit http://creativecommons.org/licenses/by-nc/4.0/ …" |
| Zenodo 4588740, version 1.1 (2021-03-08), the latest | `metadata.license` and description | the same two texts as 820937 |
| CORA DATA2314 (deposited 2025-06-01, published 2025-06-05, by Xavier Serra) | `license` (Dataverse API) | `{"name": "CC BY 4.0", "uri": "http://creativecommons.org/licenses/by/4.0"}` |
| CORA DATA2314 | `Good-sounds-dataset-readme.txt` ("created on 10-06-2025 by Xavier Serra") | "1. Creative Commons License of the dataset: Creative Commons Attribution 4.0 International (CC BY 4.0)" |
| MTG's page (upf.edu/web/mtg/good-sounds; links to Zenodo 4588740) | "Conditions of Use" | "Copyright © 2016 Music Technology Group, Universitat Pompeu Fabra. All Rights Reserved. The Good-sounds.org dataset is provided with a CC BY-NC 4.0 license" |
| Freesound, user MTG, every sax note read (e.g. 358431, "Sax Alto - A#4", 2016-09-16) | the sound's licence | "Attribution 3.0" (creativecommons.org/licenses/by/3.0/) |
| mirdata's loader (`good_sounds.py`, master) | `license_info` | "Creative Commons Attribution Share Alike 4.0 International." |

The newest statement by the rights holder is CORA's (June 2025, Xavier Serra, MTG's head):
**CC BY 4.0**. CORA's abstract names only flute, clarinet, trumpet, violin and cello, but its
`sounds.json` lists the four saxophones, oboe, piccolo and bass too.

## The owner's ruling (2026-12-09)

> Treat the full Good-sounds dataset (Zenodo 820937) as CC BY 4.0 and start using it now:
> ship-credit, not measure-only. — "Yo me hago cargo de lo que pase."

ADR 0042's amendment of 2026-12-09 records it as a ruling on this record only, to be
revisited if MTG answers otherwise (the draft e-mail is in
`research/instruments-next/winds-references.md`).

**Credit:** Good-sounds dataset, Oriol Romaní Picas, Héctor Parra Rodríguez, Dara Dabiri,
Xavier Serra — Music Technology Group, Universitat Pompeu Fabra (doi:10.5281/zenodo.820937;
doi:10.34810/DATA2314), CC BY 4.0. The saxophonist is "raul" in the database (all four
saxes); oboe "marta", flute "almudena", clarinet "pablo", trumpet "ramon".

## Content

- **Recording:** the UPF / Phonos studio, Barcelona (a room, not anechoic); Neumann U87;
  48 kHz mono WAV, 24-bit (Zenodo's description says ".flac … 32 bits"; the files are
  24-bit WAV).
- **Each physical instrument weighs one** (ADR 0160): one alto, one tenor, one soprano and one
  baritone, all played by the same saxophonist; the horns' makes are not stated.
- **Articulations:** single notes across the range (`good-sound` and the labelled faults
  `bad-attack`, `bad-dynamics`, `bad-pitch`, `bad-timbre`, `bad-richness`), and on alto and
  tenor one-octave scales up and down, `scale-good-legato`, `scale-good-staccato`, minor and
  rhythmic variants, and their `scale-bad-*` twins. Annotated onsets, decay, sustain and
  release in samples.
- **Dynamics:** not labelled for the saxophones (the field is empty).
