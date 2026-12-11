# Round 48 — `kits`: a row's own M and S, every kit in the rack, chord names on clips

Branch `r48/kits`, off `r48/integration` at 664be4c83. Design: ADR 0189. No schema bump: `RowFeel`'s
two fields are additive and absent when off.

## Built

- **A row's M and S** (`cantus_core::drumfeel`). Per track and row, not per note: a muted row is
  silent in every clip, whatever is drawn on it later; the last S taken off gives back what there
  was; notes muted by hand are never touched. Heard by the engine, the rendered file and the
  DAWproject; MCP's `set_drum_feel` takes and reads them. A Pulsus pad's M *is* its own *muted*, so
  the rack's lamp, its face and the grid say one thing.
- **Every kit in the rack.** Tympanum, sampled kits and any instrument whose keys the user named fold
  out into pads like Pulsus: lamp (click: silent or heard; right-click: solo), key (chooses the
  row in the grid, plays it), steps, lane, «2 de 8». Calm and Classic.
- **Chord names on clips** (`cantus_core::chord_name`, `views/arrangement_chords.rs`). *Nombres de
  acordes en los clips*: desde filas de 56 pt, no, siempre.
- **The review's findings**, below.

## Pictures (`kits/`)

| | |
|---|---|
| `rack-{calm,night,paper}.png` | a Tympanum with its open hat muted, a sampled kit, Pulsus, a bass |
| `grid-{calm,night,paper}.png` | the drum grid with its kick muted by M (*Bombo*): its notes outlined, none of them changed |
| `rack-classic-calm.png` | the same in the old look |
| `chords-{calm,night,paper}.png` | rows of 56 pt |
| `chords-far-calm.png` | from far: the key, notes named Do Re Mi («La m») |
| `chords-always-calm.png` | rows of 44 pt with *Siempre*: in the strip |
| `settings-calm.png` | its row in Settings ▸ Appearance |

## Differences from the brief, and why

| Brief | Built | Why |
|---|---|---|
| a kit's pads have «number» | only Pulsus's pads | a Tympanum's or a sampler's pieces have no mixer track of their own: what it cannot do is not drawn |
| M on any kit in the feel | on Pulsus, the pad's own *muted* | two mutes for one pad would let its lamp be lit and the pad silent |
| at 44 pt, the chords in the strip | after the clip's name; one whose place the name covers is not written | a word on a word |
| chords «at each change» | a clip with no chords in it says nothing, not its key | a bass line's clip would say «La m» for no reason |

## The review's findings

Each has a test. All were seen to fail on the code before its fix but the two marked.

| Finding | Was | Test |
|---|---|---|
| a row scrolled under the rack's head took clicks | confirmed | `rack_look::a_row_scrolled_under_the_head_takes_no_click` |
| «…» over a long track name started a rename | confirmed | `arrange_look_e2e::a_long_name_leaves_more_its_click` |
| two passages of a comp shared a menu; none in rows of 24 and 32 | confirmed | `every_comped_passage_has_its_menu` |
| an erase went on to higher notes | confirmed | `rack_look::an_erasing_stroke_keeps_to_the_note_it_began_on` |
| another project kept the last one's views; Classic took the over mark's clicks | confirmed | `another_project_starts_with_nothing_of_the_last_one_s`, `the_over_mark_s_place_is_the_calm_dress_s_alone` |
| Alt+wheel over a channel's notes changed velocities; a recording hid its steps | confirmed | `the_wheel_over_a_channels_notes_leaves_their_velocities`, `a_channel_with_notes_and_a_recording_shows_its_steps` |
| the swing's arrow key came back to where it was | confirmed by reading (a) | `an_arrow_key_turns_the_swing_a_step` |
| — by a fine drag or the wheel | **not so**: the drag adds up in the knob; this one has no wheel | — |
| the swing at 0 dropped the groove's accents; a notch moved velocity 11; gone rows' lanes took room | confirmed | `a_swing_taken_to_nought_…`, `a_notch_over_…`, `lanes_of_rows_that_are_gone_…` |
| a muted clip in low or narrow clips looked like another | confirmed | `a_muted_clip_s_mark_fits_where_its_strip_does_not` |
| a curve's «Frec.» became «Frec,» | confirmed | `a_curve_s_value_keeps_its_parameter_s_name` |
| «2 of 8» kept the last language | confirmed | `a_kit_s_count_follows_the_language` |
| the grid's *Fold* worked out each frame | confirmed by reading (a) | `drum_look::at_rest_the_toolbar_works_nothing_out` |
| an audio clip's badge written twice a frame, allocating | confirmed by reading; once, into its buffer | no test of its own |

(a) The test was written with the fix and not run without it.

## What ran (Windows, by name; no whole suite, nothing in WSL)

- `cantus-core --lib` 772, `undo_invariants drum` 2, `freeze_r47` 4; `cantus-project` `drummer_file` 2,
  `schema_r47_repair` 7; `cantus-ai` `tools_drummer` 6; `cantus-engine` `drummer` 13.
- `cantus-ui --lib` 797 (2 ignored); `rack_look` 20, `arrange_look_e2e` 15, `drum_look` 10,
  `appearance_settings_e2e` 1, `appearance_tiles_fit` 4, `note_names_e2e` 2, `idle_repaint_e2e` 2,
  `views_budget` 1, `kit_lint` 4, `app_flows` 74, `quick_gestures` 23, `roll_fix_ui` 32 and eighteen
  more that touch these views: all green.
- `clippy -D warnings` on the three crates and what is listed; `rustfmt` on every file changed.
- Not run: Linux, the whole suites, `frame_cost_of_the_two_looks` (a measurement).
