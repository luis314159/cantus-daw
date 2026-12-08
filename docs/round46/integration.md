# Round 46: the integration (2026-12-07)

One session (cantus-49) wrote the contract, launched four builders, put the owner's questions
on one page, merged each first delivery early, ran the integrated review mid-round, checked the
input well on real drivers, and ran the full suites.

- **Where:** branch `r46/integration`, worktree `F:\projects\daw-r46\integration`; its target is
  `F:\projects\daw-r46\targets\integration` (the suite's: `C:\projects\daw-r46\targets\suite`).
- **Base:** master `85868117d` (beta.21's code), plus the contract `20237c0c9`.
- **Beta.21** was finished meanwhile by cantus-75 (rehearsal 2 green, tag on the public
  `db534193`); this round touched no master, rc branch, tag or public repository.

## The builders and what they brought

| Branch | Builder | What it brings |
|---|---|---|
| `r46/input-well` | input-well | ADR 0176: the selected strip's input row (insert panel and inspector), one grouped input menu (stereo pairs, mono channels, taken inputs dimmed with their strip), the strip well as a setting (off by default), *Add inputs…* in one undo step, an input picked on a strip with no audio track makes an armed one, the pickup before/after the effects, a manual per-strip offset (`MixerStrip::delay_ms`, ±100 ms, schema 97) planned by delay compensation, `EngineHandle::attach_fake_input`, `tools/input-well/` |
| `r46/grooves`, `r46/grooves-2` | grooves | ADR 0178: our own drum-groove library — 448 grooves in 25 styles, written for Cantus, CC0 — with names in both languages; the Grooves panel (a browser tab and View ▸ Paneles ▸), a looping preview through a chosen drum track's chain, drag and drop to the arrangement and the piano roll, saved grooves on disk, MIDI import/export tested with bytes from `mido` and the SMF spec, MCP `find_grooves`/`place_groove`, one owner of the audition voice at a time; the macOS bar's Panels submenu. No schema (98 unused) |
| `r46/drum-song`, `r46/drum-song-2` | drum-song | ADR 0179: the drum grid's strokes grouped under their piece (a setting; round 45's grid kept), song blocks laid from the sections as linked clips with *Vary* −3…+3 and *Fill every 4/8 bars*, clips edited by hand kept («a mano»), one kit map with the panel, parts that follow renames, ripple and track deletion, load repair with bounds (schema 99: `ScoreSettings::drum_folds`, `Project::drum_parts`) |
| `r46/clip-make` | clip-make | ADR 0180: *Clip from selection* (Alt+Shift+C, keymap 21) through bounce's own path, and made clips that keep their source and settings (`AudioRegion::make`, schema 100) re-rendered off the audio thread (never silence): riser, reverse swell, downlifter, reverse, tape stop and stutter, 17 presets and the user's own, the panel drawn to the owner's mock |

## Numbers

- **Schema:** 97 (input-well), 98 unused (reserved for grooves, which needed none), 99
  (drum-song), 100 (clip-make). `fixtures/v97.cantus`, `v99.cantus`, `v100.cantus` (the newest
  holds the offset, the folds, a drum part and a made clip).
- **ADRs:** 0176, 0178, 0179, 0180 (0177 was round 45's looks).
- **Keymap:** `FILE_VERSION` 21. **`DSP_VERSION`:** unchanged (no shipped sound moved).

## Real drivers (the input well)

No external interface was plugged in; KATANA's ASIO driver is installed but its amplifier was
unplugged, so it was never loaded.

- **WASAPI**, the built-in microphone array (2 inputs, 48 kHz), and **ASIO via FlexASIO** on
  the same microphone (44.1 kHz, buffer 882), each in duplex: inputs 1, 2 and the pair 1-2
  record; the pair is In 1 left and In 2 right **to the sample**
  (`tools/input-well/compare_pair.py`).
- **ASIO4ALL** opens in duplex but delivers exact silence from this machine's digital
  microphone (its WDM-KS path does not reach it); FlexASIO does. Not a Cantus fault.
- The check found and fixed two bugs: a pass started in the frame its tracks were armed
  recorded nothing (the recorder armed from a stale snapshot; `input_well_e2e` test), and
  `tools/input-well/check.sh` built without the `asio` feature, so an asked ASIO driver quietly
  opened WASAPI (it now builds with it and fails when the driver opened is not the one asked).
- The owner's interface with its own ASIO driver is in `docs/beta-checklist.md` (*Ronda 46*).

## The integrated review (mid-round)

Three read-only lenses on the tree with input-well, drum-song and grooves merged:

- **A, engine and recording:** 7 findings. A1 was the integrator's own: `start_recording`
  called `sync_engine`, which runs the session conductor, which may itself be starting the
  pass — a slot recording at its boundary recursed until the stack overflowed. Fixed by
  splitting the snapshot send (`send_snapshot`). A6 (an offset alone asked no compensation
  lines), A7 (the monitored figure ignored the offset), B9's offset clamp on load: fixed in
  this tree with tests. A2–A5 (the groove preview) went to grooves.
- **B, model, undo, files:** 12 findings — drum-song's laying (doubled hits after remove and
  remake, renames, splits, deletions, ripple), the groove text format (« #», metres, overflow),
  the kit maps, orphaned parts, the fixture, long names. Fixed on `r46/drum-song-2` and
  `r46/grooves-2`.
- **C, the UI where features meet:** 9 findings — drops on lanes making new tracks, a groove
  growing over a block's fill, the ≡ menu's Panels, the block popup outliving its track, English
  clip names, Spanish terms («Estrofa», «Preestribillo», «Estribillo»; «Coro» is the choir), a
  rename orphaning a block, a list that did not scroll. Fixed on the `-2` branches.

## A timing test hunted (RELEASING L3, L12)

`sync_midi::the_out_thread_sends_on_time` failed 29/30 in clip-make's tree under three
builds (medians 0.5–4.9 ms against a fixed 500 µs). The merged binary and the pre-merge one,
alternated 15 times each beside one build, both gave 2 µs medians, 15/15: no change of ours;
the cause is CPU starvation under load. The test now runs a sibling thread waiting for the
same moments the same way at the same time, and bounds by the quiet floor or three times
what that reference saw. 30/30 after it, two runs at 2–3 ms medians under load.

## The suites

| Run | Tree | Result |
|---|---|---|
| Windows (package by package, cantus-ui in batches) | 98225c77d | 9 310 passed, 3 failed, 236 ignored; the three fixed in the next commit and green (below) |
| Linux (WSL), `fmt --check` and clippy | `a631fb851` | clippy clean (the plug-ins without the editor too); `fmt --check` found three `lib.rs` files the merges left unsorted, formatted in `9e5d10ea7` |
| Linux (WSL), test | `9e5d10ea7` | 9 271 passed, 0 failed, 238 ignored |

`a631fb851` is beta.21's master (`36749f58a`: STATUS, the release workflow's limits, the
preflight) merged into the round; it changed no code. `rustfmt --check` passes on all 144
Rust files the round added or changed. `xtask notices --check`: 547 crates, every one
noticed.

The three Windows failures, none intermittent (each failed again alone), all cross-branch:

- `library_fixes::the_audition_is_a_job_stop_stops_it_…` — **a user bug**: grooves-2 gave
  the audition voice one owner (review A3), and Stop silences only its holder, but the MCP
  tool `audition_preset` played without taking the voice; an agent's audition went on after
  Stop (peak 0.55 after the fade). It now takes the voice as the browser does.
- `locale_isolation::no_test_writes_the_process_language` — drum-song-2's new test set the
  process's language; it sets its thread's.
- `font_coverage::every_character_the_interface_shows_has_a_glyph` — grooves-2's Mac menu
  test had «▸» in an `expect` message, a glyph the fonts lack; written «>».

Those three binaries and every test of the audition voice (`audition_cancel`, `grooves_e2e`,
`preset_browser_review`, `drum_song_e2e`) pass after the fix. The macOS submenu (AppKit, in
`cantus-launch`) compiles only on a Mac: the release's macOS job is its first build.

## The disk and the machine

- F: reached 19 MB free once (another project's builds plus this round's targets); the
  integrator deleted its test executables, Fabrum its incremental cache. The Windows suite
  then built on C:.
- One cantus-ui compile and one `menus_audit` run failed with "Allocation failed" while
  another project compiled in release; `menus_audit` alone passed (190 s, 0.17 GB).
- Merged builders' targets were deleted as each branch merged.
- The API's five-hour limit cut all builders twice; each resumed where it stopped.
- `git add` "Permission denied" on objects happened to builders again; a retry works.
