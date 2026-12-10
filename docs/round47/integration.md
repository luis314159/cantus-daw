# Round 47: the integration (2026-12-08 to 2026-12-09)

One session (cantus-33) wrote the contract, launched three builders, put the owner's questions
on one page, merged each first delivery early, ran the integrated review mid-round, blessed the
goldens on purpose and ran the full Windows suite.

- **Where:** branch `r47/integration`, worktree `F:\projects\daw-r47\integration`. The builders'
  worktrees are `C:\projects\daw-r47\{inserts,recorder,drummer}`, their targets under
  `C:\projects\daw-r47\targets\`.
- **Base:** master `1bdd193c1` (beta.22's code), plus the contract `d9d78f4ee`.
- **Beta.22** was published meanwhile by cantus-49 (2026-12-09 08:36Z, tag on the public
  `098bb730`). This round touched no master, rc branch, tag or public repository. Master was
  merged in twice: `4fdba1f42` (the release workflow's split Windows suite) early, as
  `78efe5ec9`, and `2fc46872b` (beta.22's STATUS, preflight, RELEASING and memory) at the
  end, as `16ed3a99e`. Neither touched the product's crates (the first changed the workflow
  and its xtask test, the second only documents).

## The builders and what they brought

| Branch | Builder | What it brings |
|---|---|---|
| `r47/inserts` | inserts | ADR 0181, schema 101: no fixed chain length (`MAX_INSERTS` a 256 sanity bound; the engine's per-insert room sized off the audio thread, `chain_room.rs`), every door past ten (menus, clipboard, keys, DAWproject, MCP schemas, strings), the profiler at any length; the interface's own channel names (ASIO `ASIOGetChannelInfo`, a CANTUS PATCH in asio-sys and cpal); a strip's input and offset for agents (`set_track` through `ToolHost::strip_input`, `get_strip_inputs`/`set_strip_input`); **a strip straight to the interface's outputs** (`MixerStrip::device_out`, `SetStripDeviceOut`, `get_strip_outputs`/`set_strip_output`; the owner's addition of 2026-12-08); the owner's looks as settings (slots *Grow* by default, *Ten slots* and *Inspector only*; the input row in two lines by default, *Labelled* and *One line*); Settings ▸ Appearance fitted to every width; the whole-words sweep made honest |
| `r47/recorder` | recorder | ADR 0182, schema 102: **Memoria**, the recorder on the strip — an insert that passes the sound untouched (to the bit) and keeps the last minutes in a lock-free ring; takes in the project's pool (`EffectSpec::takes`, `SetRecTakes`), keep/trim/normalise/delete in one undo step each, the crash journal, *To arrangement* (where it was played, to the frame), the drag from a take's tab, *Create…* through ADR 0180's made clip, the memory cap in Settings ▸ Cache, MCP `list_strip_recorders`/`send_take_to_arrangement`, a face of its own |
| `r47/drummer` | drummer | ADR 0183, schema 103: flam, drag, ruff and roll as techniques of the drum profile (Tympanum's own figures, a hosted kit's map, else grace notes and roll strokes); each row's swing and humanise (`Project::drum_feel`, `SetDrumFeel`) shown as numbers beside the grid; note repeat writing real notes; the hi-hat openness lane (CC 4) with live = recorded; MusicXML's rudiments; MCP `set_drum_feel`/`repeat_notes`; the rudiments' look as a setting; the listening page `cantus-work/listen/r47-drummer/` |

Each builder's report is `docs/round47/<name>.md`, with its pictures in the folder beside it.

## Numbers

- **Schema:** 101 (inserts), 102 (recorder), 103 (drummer). `fixtures/v101.cantus`,
  `v102.cantus`, `v103.cantus`; v102 and v103 were written again by the merged writer, so the
  newest holds a strip on a device output, a recorder with its takes, the drum feel and the
  rudiments (v101 keeps the twelve-insert strip).
- **ADRs:** 0181, 0182, 0183.
- **Keymap:** `FILE_VERSION` 21, unchanged (neither 22 nor 23 was needed). **`DSP_VERSION`:**
  25, unchanged (no shipped sound moved).
- **MCP:** 111 tools (103 at the base): the inserts' four, the recorder's two, the drummer's
  two; `set_track` and `get_play_profile` grew fields. The tools-list golden was written again
  on purpose after each merge (`a95a4d225` last).

## The order of the merges

1. The first deliveries early (2026-12-08): inserts' steps 2–4 (`b204e9e35`), the drummer's
   model and engine (`dbea3c358`), master `4fdba1f42` (`78efe5ec9`), then inserts' device
   outputs (`2b24834a6`).
2. `fixtures/v103.cantus` written by the merged writer (`de0d6ddf4`), the recorder merged
   (`222884f8b`; every conflict additive), v102 and v103 written again, then the MCP golden
   (`a95a4d225`).
3. The integrated review's fixes, each builder on its own branch: drummer (`4a4c78b35`),
   recorder (`292b579da`), inserts (on its branch, which took the integration in at
   `f45c3dee3` and `51ceb33a6`; the integration then fast-forwarded to it at `99d7b2aab`).
   The integrator added one
   check the recorder asked for: the recorder fuzz asserts every take's file is in the pool
   after each step (`7990bd258`).
4. The owner's answers (`995a0be52`), then the looks built to them: the drummer's step 3
   (`d6d842608`), the inserts' looks (`299e3fb99`) and the Appearance page (`99d7b2aab`).
5. The window goldens, blessed twice on purpose (`CANTUS_BLESS=1`):
   - `dc2869d6f`: the inspector's insert count reads «2», not «2 / 10» (74–83 pixels in each
     of the six windows, nothing else);
   - `3ab7a3610`: the owner's two-line input row makes the inspector's row a line taller
     (3.2 % of pixels at night, 5.7 % on paper).
6. Master `2fc46872b` (`16ed3a99e`) and the suite's two reds (`4eafd2509`).

## The integrated review (mid-round)

Three read-only agents read the integrated tree with all three branches merged. They found
about twenty cross-feature bugs; each went back to the builder who owned the file, and all
are fixed:

- **Device outputs (inserts):**
  - `device_out` against the older routing paths: the mixer's *Output* submenu, the desk's
    gesture, a cable, the matrix, the recorder's send and MCP `set_strip` left a strip on its
    device output. `SetStripOutput` now clears it (its inverse puts it back), and
    `route_check` no longer says "already there".
  - `device_out` on Pad strips and named outputs: every strip with audio may have one, a VCA
    none.
  - The offline export ignored device outputs. Now only the device's processor plays them; a
    mixdown, a stem, a freeze or a fork plays the strip on the master, whatever pair it names.
    The cue carries the master's mix without them.
- **The recorder:**
  - a recorder on the master could send its take *through the strip*, into the master: a
    master's take always goes plain (nothing plays into the master);
  - two takes could race for one file name: each file is reserved at once (`create_new`);
  - the ring's writer gained its Release fences;
  - a frozen strip's recorder says so and records nothing;
  - a paste carried a recorder's takes with it: a pasted recorder starts empty;
  - comping counted a take's source as unused;
  - the recorder was exported as a plug-in by mistake. It is not (ADR 0182 §5, a test), and
    the bench's count is back to 100 (the null corpus: fifty kinds, 100 items).
- **Load repair** was missing for takes, the drum feel and device outputs; a file with them
  broken now opens repaired (`schema_r47_repair`).
- **The freeze key** knew none of the round's new state. It now holds the drum feel
  (`SetDrumFeel` is refused on a frozen track; a change and a re-freeze make a new key); a
  recorder's takes are left out of a strip's and the master's key; a frozen root's
  `device_out` and `delay_ms` stay live. The side fuzzes now
  meet frozen sounds and check `freeze::consistent` after every command, and found one more at
  once: a removed frozen track with a feel could not be undone (seed 23). Fixed in
  `RemoveTrack`'s inverse, in one undo step.
- **Early strokes** (a flam's grace, a humanised kick pulled early) before play or a loop's
  start never sounded. The compile keeps each early note's written tick
  (`TrackSnapshot::pulled`), and a start, seek, wrap or sync jump takes them up (ADR 0183 §5).
- **Duplicate track** now copies the drum feel, in the same undo step.
- **Paperwork:** ADR 0183, `docs/round47/inserts.md` and `docs/round47/drummer.md` were
  missing; written.
- **`ux_whole_words`** never reset the project between views. Past the old cap of ten, every
  effect view opened the tenth insert, so the faces of Fervor, Discrimen and Translatio had
  never been checked; in Spanish they were cut. The sweep now opens each face on the first
  track's chain, the three faces fit whole words, and the kit's shell gives way to a whole
  preset name (`kit::shell::give_way`).

## A lesson: one target-dir per worktree, never shared

For the review's fixes the integrator first gave the three fixers one shared cargo
`target-dir`. Every worktree builds the same workspace, so its path crates produce artifacts
with the same names; each build overwrote the others', and a test binary could hold another
branch's code. The tests passed or failed on code that was not the one under test. The inserts
builder caught it. Every fixer then ran its tests again in a target of its own (the
drummer's, `targets/fixes-drummer`, with every earlier result run again, is listed in
`drummer.md`).

**Rule:** never share a `target-dir` across worktrees, not even to save disk. Each worktree
has its own (`.cargo/config.toml` and `CARGO_TARGET_DIR` agree). It is now in
`docs/DEVELOPING.md` §4.

## The owner's answers and his ear

His answers of 2026-12-08 are in `docs/round47/owner-answers.md`; each look is a setting with
his pick as the default (ADR 0181 §6, ADR 0183 §7):

- the insert slots grow as they fill, with *Ten slots* and *Inspector only* as settings;
- the input row in two lines, with *Labelled* and *One line* as settings; the words as
  recommended;
- the recorder is **Memoria**, its face as built;
- the rudiments drawn where they sound, the score's sign as a setting; note repeat as real
  notes; each row's feel as numbers; the hi-hat's openness as a lane.

On the drummer's listening page he approved the swing, the humanise and the rudiments («Todo
bien el swing y todo»). He heard two faults in the kit, not in the page: **the hi-hats sound
like a tambourine** and **the snare lacks punch**. The drummer builder measured both with
`drummer_listen --measure` and found the page innocent (no lane on the hats, no choke by
length, a symmetric humanise, one gain a take, kick and snare at one velocity): the cause is
Tympanum. Two measured notes are in BACKLOG §8 under Tympanum. Tympanum was not tuned; this
round was forbidden to.

The round's looks for the insert panel and the drum grid are provisional: the owner asked on
the same day for every screen to be designed first in a design tool (BACKLOG §6o).

## The suites

The whole Windows suite ran package by package, cantus-ui in batches of 15 (`jobs` 2–3), on a
machine shared with other projects. It was paused once, when free virtual memory fell to
2.9 GB while another project compiled, and resumed after.

| Run | Tree | Result |
|---|---|---|
| Windows, every package but cantus-ui | `3ab7a3610` / `16ed3a99e` | 6 024 passed, 0 failed, 176 ignored |
| Windows, cantus-ui in batches of 15 | `3ab7a3610` / `16ed3a99e` | 3 436 passed, 2 failed, 60 ignored |
| **Windows, total** | | **9 460 passed, 2 failed, 236 ignored**; the two fixed in `4eafd2509` and their binaries green |
| Windows, clippy `--workspace --all-targets`, `-D warnings` | | clean |
| **Linux (WSL), total** | `4eafd2509` / `e9d3674ec` | **9 418 passed, 0 failed, 238 ignored** |
| Linux, clippy `--workspace --all-targets`, `-D warnings`; the plug-ins without their editor | `e9d3674ec` | clean |
| Linux, `cargo fmt --all -- --check` | `e9d3674ec` | three files, formatted since (the order of `mod` and `use` lines, and comment columns) |

`16ed3a99e` only merged master's documents into `3ab7a3610`; it changed no code.

The Linux run was cut and resumed more than once: F: filled with the WSL disk image,
and the owner was away when it needed compacting. Two things came of it:

- `tools/wsl/check.sh` now runs a big package's tests in batches of 15 and builds none of
  cantus-ui's 168 examples (49 GB), and deletes each batch's programs; the disk image did
  not grow at all. `guarded.sh` now stops check.sh as well as cargo.
- **Count the result lines after a resumed run.** The resumed run printed `failed 0` and
  exit 0, but six of cantus-rt's test programs had never reported: they were lost in the
  cut. Comparing the results with `cargo metadata`'s test targets found them; all six pass.

The two Windows failures, both made by this round's own look and caught by older tests:

- `font_coverage::every_character_the_interface_shows_has_a_glyph`: the *Inspector only*
  row's tip wrote «▸», which no face has. It now writes «›», as Settings › Developer does.
  `font_coverage` 4/0.
- `mixer_desk`: a test looked for «Slot 10», which the growing slots (the owner's N1 A) no
  longer draw: after the chain comes one empty «Add an effect» slot. `mixer_desk` 38/0.

## Verified only in emulation

- **Device outputs:** a fake eight-output interface (`EngineHandle::set_fake_outputs`, and 32
  outputs for the pictures) and processors played by the tests; no real interface was opened.
  The driver's channel names (the ASIO patch) are compiled and linted, not read from a real
  driver. KATANA's ASIO driver is installed here with its amplifier unplugged and was never
  loaded.
- **The recorder:** every take came from the fake input or a unit fed by a test; no
  microphone, no driver. The crash journal was tested with files written by the code, not a
  process killed mid-take. *Play* and *Loop* were checked by what the audition voice is given,
  not heard on a speaker.
- **The drummer:** hosted kits (Superior Drummer 3, Addictive Drums 2, EZdrummer) were a
  stand-in unit with maps from their documentation; the e-kit was a captured Roland TD-11 pedal
  (Groove MIDI Dataset, CC BY 4.0) through the MIDI input path; no module was connected.

Each is an item in `docs/beta-checklist.md`, *Ronda 47*, with its exact steps, for the owner.

## Left

- **The owner's checks** (`docs/beta-checklist.md`, the three *Ronda 47* sections): his
  interface's channel names and a strip on its outputs 3-4 (ASIO, then WASAPI), an export and
  the cue with it, a chain past ten of his own plug-ins; Memoria with his microphone, a real
  crash, *Through the strip*, *Play* and *Loop* by ear; the rudiments by ear, his e-kit and
  his plug-in kits, the grid's controls in use. The integrator added four of these items
  (the export and cue, WASAPI's outputs, the long chain, *Play*/*Loop*) to cover what was
  verified only in emulation, and noted the recorder's name as answered; none is ticked.
- **Tympanum's hat and snare** (BACKLOG §8): measured, not tuned; the hat belongs to the
  cymbal plan.
- **The looks' redesign** (BACKLOG §6o 57–64), design first in Penpot: Penpot is installed
  locally with its MCP server connected, and a design-system pass is under way.
- **Not done by the owner's rule:** Tympanum's cymbals and the blind rematch against FL.
- **Small, open:**
  - ~~`get_mixer` reported a strip on a device output as going to the master~~: fixed on
    integration — its `output` reads `{"device": "3-4"}` (`tools_device_out.rs`).
  - CoreAudio's per-element names and JACK's port aliases are not read (cpal does not expose
    them; no Mac here).
  - Effect windows title an insert «Inserto 3» in Spanish (`fx.frame.context`, shared by every
    effect), where the mixer and the checklist say «inserción». The recorder builder left the
    word to the integrator; it is unchanged.
- **Master and any beta.23** wait for the owner's word.

## The disk and the machine

- The builders' worktrees and targets were on C:, the integration on F:.
- Other projects shared the machine and its three build slots (`tools/build/slot.sh`); the
  suite paused once for memory (above).
- The shared target-dir of the review's fixes (above) cost one round of test runs.
