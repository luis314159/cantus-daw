# ChoraleBricks (AudioLabs Erlangen): chorale lines played alone, with note and f0 annotations

- **URL:** https://zenodo.org/records/20849469 (version 1.1.0, 2026-06-25), DOI
  10.5281/zenodo.20849469; project page
  https://audiolabs-erlangen.de/resources/MIR/2025-ChoraleBricks; paper: Stefan Balke, Axel
  Berndt, Meinard Müller, "ChoraleBricks", TISMIR 8(1), 2025, DOI 10.5334/tismir.252.
  Only `01_AudioAndAnnotations.zip` (1 157 617 569 bytes) is used, read member by member
  through HTTP ranges.
- **Access date:** 2026-12-09.
- **Licence, verbatim:** Zenodo metadata `"license": {"id": "cc-by-4.0"}`; the project page:
  "licensed under a Creative Commons Attribution 4.0 International License". **Use:
  ship-credit.** Credit: ChoraleBricks, Stefan Balke, Axel Berndt, Meinard Müller
  (International Audio Laboratories Erlangen), TISMIR 2025.

## What was taken (426 files, 387 MB)

- Every saxophone, flute, oboe, clarinet and trumpet track (`<song>/tracks/NN_<inst>.wav`,
  98 WAV, mono 16-bit 44.1 kHz), each with its `annotations/NN_<inst>_notes.csv` and
  `_f0.csv`; each song's score files (`.mid`, `.musicxml`, `.csv`); the top-level metadata
  CSVs. The other instruments (strings, horns, tuba, euphonium, bassoon, and so on) were
  left out.
- `notes.tsv` (from `make_notes.py`) names each track's instrument, player, part, room and
  microphone, read from `metadata_tracks.csv` (`;`-separated: `song_id; part; instrument;
  path_audio; path_f0; path_notes; date; performer; room; microphone; comments`).

## Players, rooms and microphones (metadata_tracks.csv)

| Instrument | Tracks | Performer | Room | Microphone |
|---|---|---|---|---|
| alto saxophone | 18 | performer_10 | HdG Bödexen | Neumann KM184 |
| alto saxophone | 2 | performer_04 | AudioLabs Studio | Schoeps MK4 |
| baritone saxophone | 18 | performer_04 | AudioLabs Studio | Schoeps MK4 |
| clarinet | 20 | performer_05 | HdG Bödexen | Schoeps MK4 |
| flute | 10 | performer_07 | Stefan's Office | Schoeps MK4 |
| oboe | 10 | performer_08 | Stefan's Office | Schoeps MK4 |
| trumpet | 20 | performer_01 (2 rows spell it `performer_1`) | HdG Bödexen (2 in Stefan's office) | Schoeps MK4 |

The bass clarinet (12 tracks, performer_06) was not taken.

- **Each physical instrument weighs one:** two alto saxophones (performer_10's and
  performer_04's, assumed different horns because the rooms differ; the 2 performer_04 alto
  tracks are too few to weigh as a ladder), one baritone (performer_04).
- **What it is good for:** real **legato** lines (slurred chorale parts, one player alone,
  dry-ish rooms), with note onsets and f0 annotated: the slur and transition analysis the
  wind model needs. Dynamics are as played (no ladder); the parts sit in the middle of each
  horn's range. **Not anechoic**: the room is in every take, so M6 applies.
