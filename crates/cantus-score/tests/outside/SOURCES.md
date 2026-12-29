# MusicXML files from outside Cantus (round 45, ADR 0172)

The techniques' reader and writer are tested with bytes Cantus did not write: the W3C Music
Notation Community Group's test suite and MuseScore Studio's own exporter's files. Each file is
kept byte for byte as downloaded on 2026-12-05.

| File | Source | Licence |
|---|---|---|
| `32a-Notations.musicxml` | W3C Music Notation CG, MusicXML test suite (the LilyPond suite, Reinhold Kainhofer; Michael Scott Asato Cuthbert's fork): <https://github.com/w3c-cg/musicxmlTestSuite/blob/main/xmlFiles/32a-Notations.musicxml> | MIT (© 2016–2026 Michael Scott Asato Cuthbert; the repository's `LICENSE`) |
| `32d-Arpeggio.musicxml` | same suite, `xmlFiles/32d-Arpeggio.musicxml` | MIT |
| `71e-TabStaves.musicxml` | same suite, `xmlFiles/71e-TabStaves.musicxml` | MIT |
| `24a-GraceNotes.musicxml` | same suite, `xmlFiles/24a-GraceNotes.musicxml` (round 47, `drummer`, ADR 0183: downloaded 2026-12-08) | MIT |
| `33c-Spanners-Slurs.musicxml` | same suite, `xmlFiles/33c-Spanners-Slurs.musicxml` (round 51, the conductor's score, ADR 0202: downloaded 2026-12-28) | MIT |
| `43i-MultiStaff-StaffChange-SingleVoice.musicxml` | same suite, `xmlFiles/43i-MultiStaff-StaffChange-SingleVoice.musicxml` (round 51: downloaded 2026-12-28) | MIT |
| `testHammerPull.xml` | MuseScore Studio's MusicXML tests: <https://github.com/musescore/MuseScore/blob/main/src/importexport/musicxml/tests/data/testHammerPull.xml> | GPL-3.0-only (MuseScore Studio's `SPDX-License-Identifier`; test data only — `cantus-score`, GPL-3.0-or-later, links none of it, and GPL-3.0 is among the licences "or later" allows) |
| `testGuitarBends_ref.xml` | same, `testGuitarBends_ref.xml` (MuseScore's export of its `testGuitarBends.mscx`) | GPL-3.0-only |
| `testInferredTechnique.xml` | same, `testInferredTechnique.xml` (`<software>MuseScore 4.4.0</software>`) | GPL-3.0-only |
| `testVoiceMapper2.xml` | same, `testVoiceMapper2.xml` (the voice numbering of Sibelius 7.0.0, as its description says; round 51: downloaded 2026-12-28) | GPL-3.0-only |
| `testArticulationCombination_ref.xml` | same, `testArticulationCombination_ref.xml` (MuseScore's export) | GPL-3.0-only |

No Guitar Pro export under a permissive licence was found (Guitar Pro's own sample files are not
published under one); the MuseScore files carry the same guitar elements (`<string>`, `<fret>`,
`<hammer-on>`, `<pull-off>`, `<bend>`).
