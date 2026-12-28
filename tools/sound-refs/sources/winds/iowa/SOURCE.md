# University of Iowa MIS: alto and soprano saxophone (anechoic)

- **URLs:**
  - https://theremin.music.uiowa.edu/MISaltosaxophone.html and `MISsopranosaxophone.html`
    (the pre-2012 pages; files under `sound files/MIS/Woodwinds/{altosaxophone,sopranosaxophone}/`)
  - https://theremin.music.uiowa.edu/MIS-Pitches-2012/MISEbAltoSaxophone2012.html and
    `MISBbSopranoSaxophone2012.html` (the "Post-2012" pages; files under
    `sound files/MIS Pitches - 2014/Woodwinds/{Eb Alto Saxophone,Bb Soprano Saxophone}/`)
  - The four pages are saved in `pages/`.
- **Access date:** 2026-12-09.
- **Terms, verbatim** (`MIS.html`, read 2026-12-09):

  > Since 1997, these recordings have been freely available on this website and may be
  > downloaded and used for any projects, without restrictions.

  **Use: ship-credit** under ADR 0042's amendment of 2026-12-09 (terms explicitly free and
  without restrictions). Credit: University of Iowa Electronic Music Studios, Musical
  Instrument Samples, by Lawrence Fritts; saxophonist Michael Giles (1997).

## Content

- **`alto-1997/`, `soprano-1997/`:** every per-range file of the pages: vibrato and
  non-vibrato at pp, mf and ff; alto D♭3–A♭5 in three files per layer (`Db3B3`, `C4B4`,
  `C5Ab5`), soprano A♭3–E♭6 in four (`Ab3B3`, `C4B4`, `C5B5`, `C6Eb6`), plus
  `SopSax.ambient.silence.aiff` (the chamber's noise floor). Each file is a chromatic run,
  one note at a time with silence between.
- **`alto-pitches/`, `soprano-pitches/`:** the "Post-2012" pages' single-note files, ff only,
  vibrato and not (`AltoSax.NoVib.ff.A3.stereo.aif`, `SopSax.vib.ff.C6.stereo.aif`, …),
  **stereo, 24-bit, 44.1 kHz** (read from the files), so not the 1997 mono DAT: they are the
  post-2012 session ("Beginning in 2012, instruments are being recorded at 24/96 with three mics", the pages), delivered at 44.1 kHz.
  The pages' header table still names the 1997 session (Michael Giles, KM 84), so the
  player and horn of these files are **not stated**: until `pair.py --match` and listening
  say otherwise, count them as a second alto and a second soprano (M5). The pages' zips
  (`*.stereo.zip`, 13–16 MB each; by their size the same 44.1 kHz notes, NV) were not taken.
- **Recording (1997):** "Anechoic Chamber", "5 feet", "Neumann KM 84 Cardioid", Mackie
  1402-VLZ, Panasonic SV-3800 DAT, "16 bit, 44.1 kHz, mono"; performer Michael Giles,
  November 1997; the horns' makes "NA".
- **Each physical instrument weighs one:** the 1997 alto and soprano (Michael Giles), and, until shown to be the same, the post-2012 alto and soprano as two more.
- **Format:** AIFF.

## W2 (2026-12-19): the other woodwinds and the brass, pre-2012 runs

- **URLs:** the pre-2012 pages `MISBbclarinet.html`, `MISflute.html`, `MISoboe.html`,
  `MISbassoon.html`, `MISFrenchhorn.html`, `MISBbtrumpet.html`, `MIStenortrombone.html`,
  `MIStuba.html` (saved in `pages/`, with the `MIS-Pitches-2012/*2012.html` pages of the same
  instruments, which hold **ff only**). Files under `sound files/MIS/Woodwinds/<inst>/` and
  `sound files/MIS/Brass/<inst>/`; the trombone's four ff files are linked from the page
  without a folder and were served from the site's root (`/TenorTrombone.ff.E2B2.aiff`, ...).
- **Access date:** 2026-12-19. 104 AIFF files, 358 MB (Content-Length summed; each file checked
  to start with `FORM`, none replaced by a proxy page).
- **Terms:** as above (MIS.html, "without restrictions"); ship-credit under ADR 0042's amendment.
- **What was taken:** every pp / mf / ff run of the B-flat clarinet, oboe, bassoon, horn, tuba
  and tenor trombone; the flute's non-vibrato runs at pp / mf / ff and its vibrato runs at mf;
  the B-flat trumpet's non-vibrato runs at pp / mf / ff and its vibrato runs at mf. Not the
  zips, the ambient files, nor the other vibrato dynamics.
- **Folders:** `runs-Bbclarinet/`, `runs-flute/`, `runs-oboe/`, `runs-bassoon/`,
  `runs-frenchhorn/`, `runs-Bbtrumpet/`, `runs-tenortrombone/`, `runs-tuba/` (the file names
  as served, spaces removed).
- **Recording:** each page's table: anechoic chamber; 16-bit 44.1 kHz mono (the pre-2012
  sessions); players as each page names them.
- **Cut into notes** by `tools/soundlab/subjects/winds-w2/refs_w2.py` (offsets kept in its
  catalogue; nothing written here). Since 2026-12-20 each note is cut at its tone, not its
  level (`tone_trim`): several runs hold up to 2 s of the chamber's hiss around each note inside
  a digital gate, which the level cut kept.
- **Players and instruments** (each page's table, read 2026-12-19): clarinet Christine Bellomy
  (Buffet R13, Glenn Bowen B4 mouthpiece, Mo(o)rre 2 3/4 reed; 1998-08-03); flute Sonja Feig
  (instrument NA; 2000-04); oboe Kira Wharton (Howarth S5; 1997-07-23); bassoon Max Wharton (Fox
  601, Heckel CC2 bocal; 1997-07-23); horn Jessica Wiskus (NA; 1997-07-27); B-flat trumpet Aren
  Van Houzen (Bach 180S37 Stradivarius; 2003-05-16); tenor trombone NA (1997-07-27); tuba David
  Spies (Miraphone 1865U CC; 2003-11, Earthworks microphone, downsampled from 96 kHz). All in
  the anechoic chamber at 5 feet, Neumann KM 84 except the tuba.
