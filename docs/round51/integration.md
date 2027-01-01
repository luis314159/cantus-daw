# Round 51: the integration (2026-12-20)

The three finished branches of round 51 merged into one tree, the schema collision renumbered,
and the whole suite run on Windows and on Linux. The round is not closed: STATUS waits.

- **Where:** branch `r51/integration`, worktree `C:\projects\daw-r51\integration`, target
  `C:\projects\daw-r51-targets\integration` (its own, `.cargo/config.toml`, untracked: two
  jobs, no debug info, no incremental cache).
- **Base:** master `7121d095a`, under beta.25's rehearsed tag. Master is untouched; nothing is
  tagged or pushed.

## What was merged

| Order | Branch | Head | What it brings |
|---|---|---|---|
| 1 | `r51/sax` | `c21cdd58b` | Halitus, the saxophone (ADR 0193): `DSP_VERSION` 27, one golden change, schema 107 |
| 2 | `r51/faces` | `3c603d402` | Faces for Tremor, Tonsor, Impetus, Vibrans and Fluctus; Δ listen (ADR 0195); Fluctus's trigger and draw tools (ADR 0196); the shape library (ADR 0194) |
| 3 | `r51/design` | `bff8970a3` | The design tools (`tools/design/r51/`) and the sheets (`docs/round51/design/`) |
| 4 | `r51/sax` again | `7137a1089` | Halitus's round 6: `DSP_VERSION` 28, the golden re-pinned (merge `4560c2030`, no conflict) |
| 5 | `r51/sax` a third time | `1bf0db4a0` | Halitus's round 7: `DSP_VERSION` 29, the golden re-pinned (merge `7e4a46905`, no conflict) |

The sax branch moved twice after the first merge. Each time its head was merged again, and
what it touches was run again (see «After the sax's rounds 6 and 7» below).

ADR numbers: the sax 0193, the faces 0194–0196, the design branch none. No collision.

**The design branch and third-party photographs.** Every image the branch ever added
(`docs/round51/design/*.jpg`, `q/*.jpg`, in every commit) was looked at: each is a render of
Cantus's own sax and players or a capture of the app. The Wikimedia Commons photographs the
designers measured against stay in `F:\projects\cantus-refs\sax-photos`. The two scripts that
read them (`contra_fotos.py`, `correcciones.py`) write their sheets (08, 09) to the work
folder, not to `docs/`, and say so in their headers. `hands-photos.json` holds only paths
and crop boxes.

## The conflicts

Only the sax and the faces touched the same files, and only two conflicted. `lib.rs` of
cantus-dsp, `i18n.rs` and `shoot_skins.rs` merged by themselves (each side added different
lines).

| File | Conflict | Resolution |
|---|---|---|
| `crates/cantus-project/src/format.rs` | 12 hunks, all the number 107: `SCHEMA_VERSION`, the migration list, `migrate_106_to_107` and its doc, eight tests of the newest fixture | the sax's side in the merge commit, then the renumbering below |
| `crates/cantus-project/fixtures/v107.cantus` | add/add | the sax's (what its build wrote). The faces' `v108.cantus` was left out of the merge and written again below |

## The renumbering (`9c151280d`)

The faces' schemas follow the sax's 107: **107 → 108** (Δ on Tonsor and Impetus) and
**108 → 109** (Fluctus's trigger). `SCHEMA_VERSION` is 109.

- `format.rs`: the constant and its comment, `migrate_107_to_108` and `migrate_108_to_109`
  (both write nothing, their docs renumbered), the eight newest-fixture tests reading
  `v109.cantus`. The sax's own fixture test also reads the newest, because a migrated file
  is not integrity-checked, and checks that `v107.cantus` still holds the Halitus track.
- Fixtures: `v107.cantus` stays the sax branch's, with no `delta`. `v108.cantus` is
  `write_fixture 108` and `v109.cantus` is `write_fixture`. Every older fixture loads
  (`cantus-project`: 178 tests green).
- ADR 0195 (status line, decision 1), ADR 0196 (status line, decision 6), BACKLOG §6h item 3
  and `faces.md` («Built») give the merged numbers.

## What the integrated suite found, and the fixes

The first Windows run (`9c151280d`) had **9 872 pass, 14 fail, 238 ignored**. Neither
builder had run the whole suite: each ran its own tests. Every failure was hunted to its
cause the same day. None is quarantined.

| Test | Cause | Fix |
|---|---|---|
| `cantus-engine` `fx_snap` (Fluctus) | in *Notes* and *Audio* the cycle runs free, and `set` restarted it only when the mode changed: a unit moved between two settings of one retriggered mode kept the cycle of the offset it was made at | `eecb96eab`: its snap starts the cycle at its offset and clears the detector. *Sync* is unchanged |
| `fx_snap` (Lapsus, TimeShaper) | **older than the round**, found because the faces' new parameters moved the test's random draws for every kind after them. Lapsus's snap landed the mix and the output but not the volume's level. A unit whose lookahead moved (132 → 112 ms) kept gliding from the old output position: 7e-15 off (1e-5 relative) at frame 5 362. A probe changed one setting at a time (only `ahead` mattered) and the history's size (no effect) | `eecb96eab`: the snap lands the level as a reset does |
| `cantus-plugins` `text` (2), `pane_words` | the faces' words for `delta`, `trigger` and `thresh` live in `areas/face_delta` and `areas/face_fluctus`, which the plug-ins' word list did not read: a host would have shown `fx.fluctus.trigger` | `5b86df8b2`: both files read, in both languages |
| `cantus-ui` `font_coverage` | Vibrans's ribbon wrote sharps as U+266F, which no interface font has | `fd4939f16`: `#`, as `note_names` writes it |
| `ux_help_line` | seven of Fluctus's keys gave the help line nothing: the library's two tabs and the five lengths | `fd4939f16`: each names itself and says what it does (three keys, both languages) |
| `ux_whole_words` (Spanish) | «REJILLA» (Fluctus's grid label, 40 pt), «SOBREMUESTREO» (Tonsor, 96 pt) and the tile «Bombeo suave» were cut | `fd4939f16`: the grid label 60 pt (clear of the draw tools), Tonsor's label 112 pt with its keys from 436, the tile «Suave» under its group «Bombeo». Checked in Spanish with `shoot_skins` |
| `preset_render` | Halitus's four presets sat 6.3–7.1 LU over the lead's target | `edf501229`: each trimmed by `gain` (−6.5 the altos, −7.0 the tenors). This is a gain stage only: no timbre changes and the default patch is untouched |
| `ai_mcp_boot` | the MCP tool list gained `halitus` | `edf501229`: the golden dumped again; the diff is those lines only |
| `demos`, `instrument_reference`, `preset_audit` | Halitus is in no demo; its new instance sits 4.7 LU over the reference (one reed plays the staging triad's last note at forte); it has 4 presets of the 24 an instrument owes | `edf501229`: **named in each test's own list**, as Tympanum's demo and Chorda's and Fides's levels are, with the reason: they wait for the owner's ear on DSP 29 (`sax.md`, «What is left» 1). Each list fails once its item is done |
| `cantus-host` `clap_window` (2) | **the machine, not the code**: the PC was locked. The failing assertion's other window, `0x760e68`, is LockApp's *Windows Default Lock Screen* (a topmost CoreWindow over the whole screen), found with `WindowFromPoint` at the screen's middle. They failed 30 of 30 runs alone, in their binary and with `--test-threads=1`. `cantus-host` did not change in round 51 | none needed. They must be run again with the desktop unlocked before the round closes |

After the fixes, these were run again green: `cantus-dsp` (1 679 pass), `cantus-engine`
(1 691), `cantus-plugins` (119), `cantus-project`, the nine cantus-ui programs that failed,
and the 21 face and effect programs of cantus-ui (62).

**For the owner and the sax builder:** the three listed items are Halitus's remaining work,
not integration faults: a demo, its default level, and twenty presets. The presets' `gain`
trims and the Spanish tile name «Suave» are the integrator's. They are his to change.

## Linux (WSL)

`tools/wsl/guarded.sh` at `79d5a4410`: **fmt, clippy (`-D warnings`) and the plug-ins built
without their editor all clean.** The tests, package by package: **9 842 pass, 2 fail, 240
ignored.** Neither failing file changed in round 51, and both passed on Windows. Each was
looped (RELEASING L12) alone, in its whole binary and with `--test-threads=1`, 30 runs each,
then probed:

| Test | Loops | Cause | Fix |
|---|---|---|---|
| `cantus-ui` `save_async` `a_recording_pass_that_ends_during_a_save_stays_in_the_journal` | 1 of 30 alone, 0 of 30 in its binary, 0 of 30 on one thread | **the test read the journal file without waiting for the journal's writer thread.** A probe (60 runs) read the file before and after `Session::flush`: in one run the file still held the journal before the pass (0 passes) and the flush waited **1.94 s** for an fsync; after it, the pass (1). The app was right | `749712d41`: the test flushes the session before it reads the file |
| `cantus-engine` `inst_stream_review2` `live_a_damaged_block_cuts_one_note_and_the_next_plays_as_in_memory` (line 246, `"recovered"`) | 0 of 30 in each mode; then 0 of 20 with no load, 0 of 20 under 16 busy loops, 0 of 20 under a 256 MB fsync loop | **a fixed wait** (RELEASING L3): the second note was played 500 ms after the first, while the source's decode runs on its own thread, and that thread may first wait for the cache writers' byte bound (`reserve`). The suite's one failure is the decode not done in 500 ms; the same day's 1.94 s fsync in WSL shows the stalls it waits behind | `749712d41`: the test waits for the recovery to end (`stream::recoveries_running`, a new accessor for tests beside `recoveries`), 30 s at most |

Nothing is quarantined.

## After the sax's rounds 6 and 7

Merged as `4560c2030` (round 6, `DSP_VERSION` 28) and `7e4a46905` (round 7, `DSP_VERSION`
29), neither with a conflict. The sax's changes touch only `cantus-dsp`'s Halitus files, its
docs and its Python tools. Each time these were run again, one cargo at a time:

- After round 6: the whole of `cantus-dsp`'s lib (1 662 pass, 126 ignored: Halitus, Aula and
  the goldens), its doc tests, the whole of `cantus-engine` (174 programs, **1 691 pass, 0
  fail**, 27 ignored, the stream fix in), and ten cantus-ui programs one by one:
  `halitus_e2e`, `instrument_reference`, `preset_render`, `preset_audit`, `demos`,
  `inst_faces`, `inst_shell`, `instruments_narrow_e2e`, `ai_mcp_boot` and `save_async`
  (39 pass, 0 fail, 4 ignored). The presets' `gain` trims still hold.
- After round 7: `cantus-dsp`'s lib (**1 663 pass, 0 fail**, 126 ignored), its doc tests,
  the Halitus-touching programs of `cantus-engine` (`inst_halitus`, `halitus_image`,
  `inst_contract`, `rt_memory`, `null_tests`, `tuning_instruments`, `tuning_null`: 182 pass,
  0 fail, 1 ignored) and the same ten cantus-ui programs one by one (39 pass, 0 fail, 4
  ignored). Clippy `-D warnings` on `cantus-dsp`, `cantus-engine` and `cantus-ui` with every
  target: clean. On Linux (`73916f9a1`): fmt, clippy and the plug-ins without their editor
  clean; `cantus-dsp`'s lib and the whole of `cantus-engine`, **175 programs, 3 355 pass, 0
  fail**, 153 ignored (the stream test's new wait included).
  The ten cantus-ui programs on Linux: 39 pass, 0 fail, 4 ignored (`save_async` with its
  fix). The Windows target was then deleted (C: under its floor).

## Numbers

- **Schema** 109 (107 Halitus, 108 Δ, 109 Fluctus's trigger). **`DSP_VERSION`** 29.
  **ADRs** 0193–0196.
- **Windows**, first run (`9c151280d`, package by package, cantus-ui in batches of 20):
  9 872 pass, 14 fail, 238 ignored, in 960 test programs. After the fixes, the packages and
  programs above are green. The whole suite was not run a second time.
- **Clippy** (Windows, whole workspace, `--all-targets -D warnings`, at `79d5a4410`): clean.
  At `7e4a46905` (round 7 merged): `cantus-dsp`, `cantus-engine` and `cantus-ui` clean.
- **Linux (WSL)**, at `79d5a4410`: fmt and clippy clean; 9 842 pass, 2 fail (both fixed
  above), 240 ignored.
  At `73916f9a1` (round 7 and both fixes in): fmt and clippy clean, `cantus-dsp`'s lib,
  the whole of `cantus-engine` and the ten cantus-ui programs green (above). The whole
  Linux suite was not run a second time.

## Part 2: the faces' batches 3–8 merged (2026-12-28)

| Order | Branch | Head | What it brings |
|---|---|---|---|
| 6 | `r51/faces` | `31d7be4d1` | Batches 3–8 of the faces and the second-pass faces (Delay, Tonsor, Impetus, Tremor, Vibrans, Fluctus); Tympanum's Spread and Wires heard (ADR 0200, from `r51/tympanum-knobs`); Aula's rooms with the air. Merge `b0a3fbda9` |

Eight conflicts; the merge commit says how each one was settled. In short:

- **`DSP_VERSION` 31.** The integration's 26–29 (Halitus) stay; the faces' 26 (Aula's air)
  is 30 and their 27 (Tympanum's Spread) is 31, each entry noting its branch number. The
  faces' citations follow (the Aula golden, Tympanum's tests, ADRs 0022 and 0200,
  `aula-bands.md`, `faces2.md`).
- **Schema 110.** The two 109s are different changes. The integration's 109 is Fluctus's
  trigger (the faces' old 108, renumbered at the first merge). The faces' 109 is Tympanum's
  Spread and Wires (a migration that writes every older Tympanum's spread as 0 and its
  wires back to 1). The integration's 107–109 stay; the knobs' change becomes
  `migrate_109_to_110` with its own fixture. `fixtures/v110.cantus` is the integration's
  v109 with the hybrid kit's `p1.spread` 0.5 and `p1.wires` 1.4, which is what
  `write_fixture` writes at 110. Its integrity was computed as `format.rs` computes it; the
  same script reproduces both v109s' stored hashes. It has not yet been re-run through
  `write_fixture`: no build was allowed. Every older fixture is unchanged.
- **The words and the two editors.** The newer faces are kept, and the integration's fixes
  (`fd4939f16`) were checked one by one:
  - the Factory / Mine tabs' help line is ported to `fluctus_shelf.rs`;
  - the length's help line now leads the polished face's cycle time;
  - «REJILLA» and «SOBREMUESTREO» are measured or given room by the new faces;
  - «Suave» and Vibrans's `#` sharps merged by themselves.
- **ADRs.** No collision: the integration has 0190–0196, and the faces bring 0200.
- **Not built yet.** No build was allowed this turn. Before anything else:
  - `cargo check -p cantus-project -p cantus-dsp -p cantus-core`;
  - then `write_fixture` once, to compare its v110 with the one committed;
  - then the integrated suite.

## The next merges, rehearsed (not merged)

Each branch was rehearsed against `b0a3fbda9` (`git merge-tree`), in the order they are to
come. None is merged: they are still moving.

| Order | Branch | Head | Conflicts | Schema | `DSP_VERSION` | ADRs |
|---|---|---|---|---|---|---|
| 7 | `r51/theme` (holds `r51/window`) | `e5cba361a` | `kit/brush.rs` (both add at the end: the faces' `Brush::grid` and the theme's `joint_tests`, keep both); six window goldens (`tests/golden/window/{arrangement,mixer,pianoroll}-slate_{night,paper}.png`, made again after the merge) | none (its 109 is the base's) | none | 0197, 0198, 0199, 0201 (no collision with 0200) |
| 8 | `r51/faces-b` | `0dcbe7335` | `docs/round51/faces7.md` (prose: keep the faces-b side, which marks the shared-scene items done and adds the `check_titles.py` note) | none | none | none |
| 9 | `r51/tonsor-guard` | `948645495` | `cantus-dsp/src/lib.rs` (`DSP_VERSION`) | none | its 27 (Tonsor's true-peak guard) → **32**, its 28 (Terminus's and Culmen's true-peak stage) → **33** | none new (amends 0056, 0026) |
| 10 | `r51/sax` | `60304ff32` | `cantus-dsp/src/lib.rs` (`DSP_VERSION`); `tools/build/slot.sh` (keep the integration's, `28a60f775`, which supersedes the sax's copy of `2e6a6723c`) | none | its 30–51 (Halitus's rounds 8–31, 22 entries) → **34–55**; `sax.md`, ADR 0193 and the golden's notes follow | none |
| 11 | `winds/w2-brass` | `6f511aceb` | `tools/build/slot.sh` (as above); the sax's Python reference: `soundlab/battery.py`, `subjects/winds-sax/{modal_sax,listen}.py`, `tests/{test_battery,test_winds_modal}.py` (still in conflict against `r51/sax` after it: both branches carried `modal_sax.py` on, so their authors must say which is kept) | none | none | none |
| — | `r51/tympanum-knobs` | `7851f7682` | already in, through `r51/faces` (0 commits ahead) | — | — | — |

**Merged on 2026-12-28**, in another order: 8 (`019b9210e`, at `005c39d37`), 9 (`8dd030339`), 10
(`7ddcbb8ca`), 11 (at `230a52a9b`); 7 is last, once its two red tests are green. What was decided:

- **11's five Python files are the sax's.** The trombone branch held older copies of them (its last
  change to each is of 2026-12-19). The trombone's model imports none; the helpers its studies borrow
  from `modal_sax.py` are the same in both. The one change it will see is a stricter gate in
  `battery.py` (DRY), so a trombone judged from here can fail where 34.26 and before could not.
- **10's version numbers** are shifted by four in the code; `sax.md` and ADR 0193 keep the branch's
  own, and say so at the top.
- **Two words cut at 150 % in Spanish**, found by `ux_whole_words` on Tonsor's rehearsal, are mended
  (`75e9311eb`): Calor's *Asentado* and Comprimo's feedback line.

- **r51/theme** (`9b1a88cb6`): the five themes, their light and track colours (ADR 0201). By hand:
  `kit/brush.rs` keeps both ends (`Brush::grid`, the joints' test); the six window goldens are the
  theme branch's for now and are **looked at and pinned again on the merged build**. Green on its
  branch: 216 of the interface's own tests, `mixer_desk`, `mixer_names_e2e`, `roll_views`,
  `roll_lane_names_e2e`, `drum_look`, `slate_window_golden`; its clippy was cut twice for memory and
  is owed to the merged tree's.

Then `r51/theme` (`d5ac0e5f8`: the five themes, ADR 0201; `brush.rs` keeps the grid and the joints)
and `r51/tympanum-ear` (`7ceb80de9`, `545ffe313`: Spread by the drum's own modes on the jazz drums,
loose wires on soft strokes; ADR 0200 amended, `DSP_VERSION` 56), 2026-12-28.

After all of them: schema **110**, `DSP_VERSION` **56**, ADRs to **0201**. Clippy of the whole
workspace, every target, `-D warnings`: clean on Windows at `77e0ff5fa`.

**From GitHub, while it closed** (2026-12-28): discussion #7, "Make the window resizable". On X11 the
main window kept the splash's 520 x 320 as its largest size (winit stores a fixed window's size as
its largest when it is made); `da54c4aa3` clears it. To be seen on a real X11 window.

## The three rehearsals on GitHub (2026-12-29 and 30)

Merged for the release after the list above: `r51/timing`, `r51/halitus-face` (`baea074a4`:
Halitus's window), `r51/conductor` (`5cd4029ff`: the conductor's score, ADR 0202, public issue
#4) and `r51/showcase` (the site's cover, the short README, the tour). Schema **111**, version
0.1.0-beta.26 (`1e5585943`). Public issue #8 is discussion #7's fault and is fixed with it.

| | Run | Private commit | What it found |
|---|---|---|---|
| 1 | 52668681014 | `2a44fc52f` | Linux's disk filled while it built 548 test programs: the suite runs in parts now (`tools/ci/suite.sh`) |
| 2 | not kept here | before `1bd61d7e3` | start-up's stack, her cuff, Calor's words, the wide strips' time, and the round's own test faults |
| 3 | 52861011569 | `1e5585943` | five: two of xtask's (the score's pictures in the manual, a picture under `docs/` that a test reads), the start-up test that read the old function, her cuff by a sliver, Vibrans's note watch over its limit on the Mac; and the wide strips' time again on Linux |

What they taught, beyond the fixes:

- **A closed window went on drawing the picker's pictures.** In a test program that opens a
  window a test, two dozen such threads ran at once; a frame took five times as long, and the
  times measured beside them wandered (the strips' ratio: 1.41, then 1.26, for the same work).
  A user's program ends with its window, so there it cost little. `Runner` stops them.
- **A ratio of times is not a machine's constant either.** The wide strips draw 1.22 times the
  corners; a processor that spends more of its frame drawing reads nearer to that. The gate
  counts what is drawn, the same everywhere, and the time only stands behind it.

## Left

- `clap_window`'s two tests on an unlocked desktop (Windows).
- Halitus's three listed items (above), with the owner's ear on `DSP_VERSION` 29.
- The whole suite, on Windows and on Linux, once more on the final head (only what each
  change touched was run again).
- The fourth rehearsal was green (run 52905550280). The owner tried its build on 2027-01-01 with a
  UMC404HD and found two faults, mended on `r52/small`: a free strip's input was out of sight in the
  inspector (ADR 0176), and the interface, plugged in again, stayed silent once in three (Windows
  refused every device for 49 seconds; ADR 0192, its last section). With them went in the window that
  stayed up after Alt+F4 and Aula's thumbnail.
- The fifth rehearsal, on that code (run 53132404248), failed on one test of 10 700: `rec_fixes` looked
  for the word "Input" where the inspector's Recording section now names the input, "In 1". The test
  was old, not the program; the test programs run here before the push had not included it. What to
  learn: after a change of words, search `tests/` for the screen that says them, not only for the key.
- The sixth, on the same program and that test mended, with the suites split in three jobs on each
  system (`r52/ci`); then the owner's cable test on its build.
- While it ran, issue #9 came in (2027-01-01): on Windows a plug-in that prints through the C library
  broke its helper's protocol. `SetStdHandle` was all we did, and the shared C library had kept the
  pipe since start-up. The reporter had found the cause. Mended for both helpers in
  `cantus_rt::stdio` (`r52/pipes`), so a seventh rehearsal is needed. What to learn: the promise stood
  in ADR 0063 since round 29 with no test; our test plug-ins never printed. One does now
  (`cantus-sandbox/tests/printing_plugin.rs`).
- The sixth was green whole (53161348838). The owner tried the cable on its build: the interface came
  back by itself, but without its input and on another pair of outputs (ADR 0192, points 8 to 10). The
  log said so; he had not noticed. Mended before the seventh was started. What to learn: the mend of the
  day before was tested by calling it, not by asking as the engine asks; and after a test by hand, the log is
  read before the box is ticked.
