# Round 46 — `grooves`: a drum groove library of our own, and saved grooves

**Branch** `r46/grooves` (from `r46/contract` 20237c0c9) · **ADR** 0178 (draft: the word
waits for the owner) · **Schema** 98 reserved, not used (placing a groove writes notes; no
new project state) · BACKLOG §6n items 49 and 50.

## What was built

**The model** (`cantus-core`, MPL): `drumgroove` (37 kit-independent roles with stable ids;
`Hit { at, shift, velocity, role }` — the grid place and the feel apart; section kinds,
read from a section's name in English or Spanish; feel, tempo range, fill lengths by the
metre's pulse), `drumgroove_text` (a drummer's tab a person reads and diffs: grid rows, row
shifts, swing, a seeded human hand, exact hit lines; `parse(write(g)) == g`),
`drumgroove_kit` (the roles on Tympanum's pieces and articulations, General MIDI, or a
track's own drum names; a drummer's stand-ins; flams and drags as graces; placement),
`drumgroove_lib` (the built-in library compiled in; the lookups song blocks need:
`grooves_of(style, kind)`, `fills_of(style, meter, length)`; the filter), `drumgroove_check`
(the validator), `drumgroove_capture` (played notes back into a groove, the feel kept).

**The library** (`crates/cantus-core/grooves/*.groove`): **448 grooves in 25 styles**, written
for Cantus, CC0 — never copied or transcribed from a commercial library. Every style has
intros, verses, a pre-chorus, choruses, bridges, endings and at least five fills covering a
beat, half a bar, a bar and two bars: worship (4/4 build) and worship-68 (the 6/8 ballad),
gospel, pop, rock, metal (double kick), punk, country (train beat, two-beat), funk, soul /
R&B, hip-hop, trap, house, techno, drum and bass, reggae (one drop, rockers, steppers),
ska, cumbia, bossa nova, samba, jazz swing, blues shuffle, slow blues in 12/8, march
(rudiments) and waltz. Ghost notes, hi-hat dynamics, accents, laid-back snares, swing and
triplet feels, a seeded human hand.

**The validator** (`tools/grooves/check.sh`): every file parses and carries its CC0 line;
one metre a style; complete metadata; a groove whole bars and inside itself; a fill one of
the four lengths, striking in its last pulse; nothing doubled on one piece; the style's set;
and four limbs play it at the top of its tempo range (a search over every hand and foot
assignment; hands ≥ 48 ms apart, feet ≥ 80; a flam or buzz takes both hands; the left foot
plays kicks only with `double-kick`). It caught real mistakes while the library was written
(a tambourine needing a third hand, a kick too fast into a fill's landing).

**The application** (`cantus-ui`): the Grooves panel (`views/grooves*.rs`, the kit; shelves of
styles, filters by metre, feel, the song's tempo, section and intensity, search by words and
tags, a thumbnail of each groove's strokes); the preview through the selected drum track's
own chain at the song's tempo, looping, one click to stop (`grooves_preview.rs`, a worker
render played by the audition voice); drag onto the arrangement (a clip on the drum track
under the drop, else a new Tympanum track) and onto the piano roll / drum grid (into the
edited clip at the bar under the pointer); double-click at the playhead; each one undo step.
*Save as groove…* in the piano roll's menu (the selection) and the clip's menu (the clip):
name, style, section, tags; saved in `data_dir()/grooves` as text, under *My grooves* in
every project; edit, export as `.mid`, show the file, delete. A `.mid` imported (button or
drop) becomes one of the user's grooves. MCP: `find_grooves` and `place_groove`.
The panel opens by mouse from the sound browser's «Grooves» tab (beside the browser, a tab in
its leaf), from *View ▸ Panels ▸ Grooves* (the View menu now has a *Panels ▸* page, the kit's
way: Routing, Controllers, Score, Session, the devices panel, the clip browser and Grooves;
the menu fits a 900-pt window whole), from «Abrir Grooves» in a drum track's clip menu and the
piano roll's menu, and from the command palette. «Escuchar en» at the foot is a list — a new
Tympanum or any drum track of the song; choosing one while a groove plays hears it again
through that chain. Searching matches
both languages' names, styles, sections (with their synonyms: «estribillo», "hook",
«remate») and tags, accents aside — the panel's and `find_grooves`'. Strings in both
locales, the 448 groove names and 92 tags in Spanish
(`tools/grooves/locale.py` from `names_es.tsv` and `tags_es.tsv`).

**MIDI** (`cantus-project/src/midi/groove.rs`): `read_groove` / `write_groove`, tested with
bytes from outside — a drum file written by the `mido` library
(`tests/outside/mido-drums.mid`, `tools/grooves/make_outside_mid.py`) and the example file of
the SMF 1.0 specification — and our writer read back.

## Tests and results

- `cargo test -p cantus-core --lib drumgroove` — **22 passed** (the model, the format and its
  round trip on all 448 grooves, the kit maps, placement, the limb search, the validator on
  the whole library, the lookups, capture).
- `cargo test -p cantus-project --test midi_groove` — **3 passed** (a `mido`-written drum file,
  the SMF 1.0 specification's example file, our writer read back).
- `cargo test -p cantus-ui --test grooves_e2e` — **3 passed**, through `CantusApp::assemble`:
  rock/verse-a found by style and kind; previewed (rendered through the Tympanum track, not
  silent, a click again stops it); dropped on the Tympanum track (one undo step, every hit a
  note) and rendered offline: each loud kick and snare (≥ 90, ≥ 60 ms apart) starts on its
  tick at 100 BPM (energy at least doubles within 6 ms of the tick and not 4–14 ms before);
  undone; on a GM track exactly General MIDI's keys; a new Tympanum track in one undo step; a
  clip saved as a groove read back after a restart and placed in a second project with its
  feel (a kick 5 ticks late stays 5 ticks late); a `mido`-written `.mid` imported into *My
  grooves*; dropped into an edited clip at its bar 3 (one undo step, the clip grown to hold
  it).
- `cargo test -p cantus-ui --test grooves_reach` — by mouse in the whole window: the browser's
  «Grooves» tab opens the panel in the browser's leaf; *View ▸ Panels ▸ Grooves* opens and
  closes it; *‹ Back* returns to the first page and a menu opened again starts on it. With it
  green: `menus_audit`, `menus_in_window`, `keyboard_reach`, `menus_at_scale`,
  `menus_opaque_themes`, `themes_whole_words`, `ux_whole_words`, `ux_help_line`,
  `dancer_show_e2e`, `samples_browser`, `app_flows`, `workflow`; lib 735/0.
- `grooves_e2e`'s fourth test: «Escuchar en» — the selected drum track by default; another
  chosen while the groove plays renders again through it (a Pulsus kit after a Tympanum:
  another sound; the preview project holds the groove on the chosen track alone); a new
  Tympanum on request.
- `cargo test -p cantus-ui --test grooves_agent` — `find_grooves` by style and kind, metre and
  fill length, and `place_groove` repeated on a drum track (one undo step) and on a new
  Tympanum track, through the MCP dispatcher with the app as host; an unknown groove refused.
- `cargo test -p cantus-ui --lib grooves` — the user library on disk (names, numbers,
  rename, delete, read back by file name), the list's rows, every name, tag, style and role
  in both languages.
- `cargo test -p cantus-ui --test ai_mcp_boot` with the golden list regenerated: two tools
  added (`find_grooves`, `place_groove`), nothing else moved.
- **The whole cantus-ui suite in batches** (`tools/test/ui-batches.sh`, once): lib **734
  passed, 0 failed**; integration binaries **341, 2 731 passed, 3 failed** — all three mine
  and fixed the same day, then rerun green: `menus_in_window` (the View menu had no room for
  a Grooves row in a 900-pt window: since restructured with its *Panels ▸* page),
  `ux_help_line` (the section chips and shelf rows gave the help line no sentence) and
  `ux_whole_words` (the placing hint cut in English; and the pane, docked at the root,
  squeezed the inspector until «Del proyecto» and "Q 0.71" were cut — it now docks at the
  left of the arrangement's column, full height). The first 100 binaries' detailed record
  was overwritten by another builder's run writing to the same scratch file (the scratch
  folder is shared by every builder of the session); my monitor saw no failure in them, and
  the run was resumed from binary 100 into files of its own.
- Clippy `-D warnings --all-targets` on `cantus-core`, `cantus-project`, `cantus-ui`: clean.
  rustfmt on every file touched: clean.
- Shots: `docs/round46/grooves/grooves-{panel,drag,fills,save}-{en,es}-{night,paper}-{100,125}.png`
  (32), `tools/grooves/shots.sh`. Listening pages: `F:\projects\cantus-work\listen\r46-grooves\`
  (`tools/grooves/listen.sh`), 25 styles × Tympanum Studio and a GM kit (Pulsus Studio), MP3.
- No CPU claim is made (the panel's list is rebuilt per frame from 448 grooves; the
  integrator measures quiet).

## After the mid-round integrated review (r46/grooves-2)

Each finding, what it became, and the test that holds it (written before the fix):

- **#6 « #» cut on reload** — the writer escapes what a person typed (name, style, tags:
  `%`, `#`, control characters, white space at a name's ends and in a tag, as `%XX` of each
  UTF-8 byte); the reader undoes it. `every_character_a_person_can_type_reads_back_in_names_styles_and_tags`
  (every printable ASCII character, Unicode, tab, line breaks, «#fav»),
  `a_saved_name_with_a_hash_reads_back_exactly`.
- **#7 metres dropped** — the parser takes every metre `SetTimeSignature` holds (1–255 over
  1, 2, 4, 8, 16, 32: `drumgroove_text::metre_held`); a save is read back before it is put in
  place; a file that does not read is listed under *My grooves* with its reason
  (`read_user_dir`, `Row::Unreadable`); a `.mid` in a metre no project holds is refused with
  `MidiError::Metre`. `every_metre_a_project_can_hold_reads_back` (1 530 metres),
  `a_file_that_does_not_read_is_listed_with_its_reason`,
  `a_file_in_any_metre_a_project_holds_reads_saves_and_loads_back` (bytes written from the
  SMF spec: 7/32, 3/1, 255/16, 5/8, 1/2; 13/64 refused).
- **#11 overflow** — a hit line's place in checked arithmetic, a shift's range without
  `abs()` (`i64::MIN`), hits counted as they come. `hostile_lines_are_refused_without_a_panic_or_a_hang`
  (33 hostile lines, 4 000 seeded made-up files, 64 rows of 3 840 steps).
- **Saving** — a name Windows reserves gets `-groove`; the temporary file is the process's
  own (`.<stem>.<pid>-<n>.groove.tmp`); a name is taken atomically (a hard link, else
  `create_new`), never overwritten; past 999 the save fails and says why.
  `a_name_windows_reserves_gets_a_safe_file_name`, `a_save_never_overwrites_another_groove`,
  `saves_of_one_name_at_once_keep_every_groove` (eight threads).
- **A2 the preview's stops** — Stop, Esc, the panel closing, another project (which resets
  *Heard on*). `stop_and_another_project_stop_the_preview` (e2e),
  `esc_and_closing_the_panel_stop_the_preview` (the whole window).
- **A3 one audition voice** — `audition_voice::Voice`: whoever starts takes the voice at the
  click, the one that held it is told; a stop silences only its holder; the browser's level
  only its sample. Wired in the sample browser, the preset auditions, the mastering A/B, the
  audio editor and the groove preview. `the_audition_voice_has_one_owner_at_a_time`.
- **A4 the tempo map** — chosen: **one constant tempo, the song's at the playhead** (shown at
  the foot); the preview's project has no tempo track or metre changes, and a pass is the
  render's own length. In ADR 0178 §8. `the_preview_keeps_one_tempo_and_sounds_through_a_muted_or_unsoloed_strip`.
- **A5 mute and solo** — every strip's mute and solo cleared in the preview's project, every
  other track muted. Same test (the drum strip muted, another soloed: heard).
- **C1 drops on lanes** — `views::grooves::track_row_at` counts a track's takes,
  automation, pitch and song-block lanes; a new track's ghost starts at `geo.bottom()`.
  `a_point_on_any_lane_of_a_track_is_that_track_s` (every lane kind),
  `a_groove_dropped_on_a_drum_track_s_lane_lands_on_that_track` (the whole window, the
  automation lanes open).
- **C2 growing into a neighbour** — chosen: **stop at the next clip and say how much was left
  out** (never a note past the clip's end; replacing the neighbour was left: a drop never
  removes a clip the user made). In ADR 0178 §8.
  `a_clip_grows_to_hold_a_groove_but_never_into_the_next_clip`.
- **C3 View ▸ Panels from ≡** — the ≡ key's View submenu closes on a click outside only (its
  rows close it as they run); the page is forgotten whenever View was not drawn the pass
  before, from every place it opens. `view_panels_works_from_the_menu_key_of_the_minimal_bar`.
- **The Mac's menu bar** (the integrator's leftover): its View now mirrors the window's —
  the main areas and History, then *Panels ▸* as a submenu (`macmenu::Entry::Submenu`,
  built recursively in `cantus-launch`) from the same `PANELS_PAGE` list, Grooves and the
  devices panel by a `Pick::Pane`. `macos::tests::the_bar_s_view_has_the_window_s_panels_page`
  (en and es: every row, its words, its key, its order, the separator, and the spec AppKit
  gets). The AppKit code compiles only on a Mac: not built here (the release's macOS job).
- **C6 the words** — «Estrofa», «Preestribillo», «Estribillo» for the kinds, the names
  («Estribillo en el ride», «Subida al estribillo»…), «Medio compás» / "Half bar"; «coro» and
  «verso» still find them in a search. GLOSSARY.md rows and a rule in
  `spanish_says_one_word_per_concept` for `grooves.*`.

Results on r46/grooves-2 (Windows, `-j 3`, the grooves-2 target): `cantus-core` drumgroove
25/25 (the three new ones seen **red** on the old `drumgroove_text.rs` first: an overflow
panic, «Funk #2» cut, 4/1 refused); `cantus-project` `midi_groove` 4/4 and its `midi` unit
tests 6/6; `cantus-ui` lib 759/0 (2 ignored), `grooves_e2e` 8/8, `grooves_reach` 6/6,
`grooves_agent`, `samples_browser` 18, `audition_cancel`, `ai_listen` 3, `editor` 32,
`menus_in_window`, `menus_audit`, `menus_at_scale`, `topbar_menus_sizes`, `keyboard_reach` 6,
`ux_whole_words`, `ux_help_line`, `workflow` 21 — all green. Clippy `-D warnings` on
`cantus-core`, `cantus-project`, `cantus-ui` (`--lib --tests --examples`): clean; rustfmt on
every file touched. No whole-workspace suite or WSL check (the integrator's).

## Verified only in emulation

- The preview and the drop were driven through the app's functions and the shot example's
  synthetic pointer, not by a hand on a mouse.
- `.mid` files from other DAWs: only `mido`'s writer and the specification's example.
- A hosted drum plug-in's key names: only test names.
- The one audition voice and the preview heard through a muted strip: held by the engine's
  manual handle and offline renders, not by ear on a device (`docs/beta-checklist.md`, *Una
  sola escucha a la vez*). The ≡ menu, Esc and the lane drops: the whole-window rig's pointer.

## Left (the owner's)

- **The word** for the library (ADR 0178 §1: A recommended — «Grooves» and the timing feel
  relabelled «Swing»).
- **The look**: the mock-up `docs/round46/grooves/panel-125.png` and the shots.
- **The library by ear**: `F:\projects\cantus-work\listen\r46-grooves\index.html` — which
  grooves are not idiomatic, which are missing.
- `docs/beta-checklist.md`, *Ronda 46 — grooves*: the panel by mouse, a saved groove across a
  restart, a `.mid` from another DAW, a drum plug-in with names.
