# Round 45 — `fix-engine`: the engine's, model's and formats' findings of the roll's first review

Branch `r45/fix-engine` from `r45/integration` 67113be92. The list is
`docs/round45/review-roll-1.md`, every row whose owner is `fix-engine`. Each finding has a test
that reproduced it first (it failed before the fix, for the reason the review gave), then the
fix; no golden moved. The tests whose files call new API (A-M5's `TechId::own`, B-M2's
`default_tuning`, C-3's `Skip`) could not run on the unfixed tree; every other one was run there
and failed (the engine's 9 with the engine unfixed, core's 6 and score's 5 with their sources
put back to the base for the run).

Commits: `74d5be10f` (engine: A-H1, A-H2, A-H3, A-H4, A-M1, A-M2, A-L5, A-L6), `4a06f0c6f` (core:
A-M5, A-L2/C-4, C-5, C-7, A-L3, B-M2's model), `440652bfe` (MusicXML: C-1, C-2, C-6, C-7, C-8),
`e01886ded` (Expression Maps: C-3; A-L3's load check).

## Findings

| Id | Verdict | The test (failing before) | What changed |
|---|---|---|---|
| A-H1 | confirmed | `tech_live::a_live_technique_reaches_the_instrument_through_note_effects` (with note effects the note-on had no technique) | `TrackSlot::live_note_on`: every live path — straight, through note effects, MPE — hands the zone's technique before the note |
| A-H2 | confirmed (engine side) | `tech_live::every_change_of_the_live_choice_is_reported` (nothing was said outside recording) | `EngineEvent::LiveChoice { track, latched, pedal }` at every change, recording or not, and once when a zone first reaches the engine; `EngineHandle::take_live_choices()`, `live_choice(track)`. `fix-ui` syncs `LiveTech` from it |
| A-H3 | confirmed | `rt_memory::a_technique_map_is_never_freed_on_the_audio_thread` (4 heap events when the slot was taken) | the vanished slot lets go of its map while the old snapshot holds it; a slot always takes the new snapshot's `Arc` |
| A-H4 | confirmed | `tech_map::a_map_left_after_a_swap_to_a_native_instrument_plays_nothing`; `tech_live::a_restarted_hosted_instrument_hears_the_map_again` | the snapshot compiles a map only for `InstrumentSpec::External`; a new unit (swap, restart) sends again at the next note |
| A-M1 | confirmed | `tech_live::an_edit_that_keeps_the_map_sends_nothing_again` (sent twice) | the slot compares the map by content (`opt_map_eq`) |
| A-M2 | confirmed | `tech_live::live_notes_on_a_mapped_hosted_track_send_the_map_for_the_zone_s_choice` | a track with a live zone sends its map for the zone's choice before live notes; without a zone nothing (`…leave_the_library_s_own_key_switches_alone`) |
| A-M5 | confirmed | `play_profile_review2::a_track_s_own_technique_keeps_its_group` (new call: did not compile before) | an own technique's number carries its group (`TechId::own`), `TechMap::check` holds them equal, the Expression Map import numbers them so |
| A-L2/C-4 | confirmed | `play_profile_review::a_technique_s_value_outside_its_range_is_refused`, `set_note_tech_refuses_a_value_outside_its_range` | `NoteTech::check` — the one check: `from_words` (MCP, UI) and `SetNoteTech` refuse; a stored song's values are repaired on load |
| A-L3 | partly disproved | `play_profile_review::a_tuning_past_the_limits_fingers_nothing_and_never_panics` (panicked: index 10 of 10); `cantus-project` `tab_load_review` (passes on the base: the load drops such a tuning) | every way a tuning arrives already validates it (a command, the load's repair, MusicXML's `read_tuning`); the panic was reachable only from code that builds a `Tuning` itself. `finger`/`open_key` now refuse an invalid tuning |
| A-L5 | confirmed | `tech_live::mpe_notes_take_the_live_zone` (the zone key sounded) | MPE member-channel notes take the zone: its keys latch, its notes carry the choice and send the map |
| A-L6 | confirmed | `tech_live::a_reused_slot_starts_at_the_ordinario` (the old track's palm mute) | the choice is reset when a slot is freed or taken |
| C-1 | confirmed | `musicxml_tech_review::ord_nat_and_normal_cancel_the_bow_s_position` | *ord./ordinario/normal/nat.* end sul pont., sul tasto, flautando; a mute stays |
| C-2 | confirmed | `musicxml_tech_review::a_bowed_chord_is_written_with_its_bow_and_a_strum_with_its_arpeggio` | `<arpeggiate>` only for a fretted part |
| C-3 | confirmed | `expressionmap_review::*` (three) | `Imported::left_out` (slot + `Skip`); the hidden zone is the largest run of key-switches |
| C-5 | confirmed | `play_profile_review::a_short_marcato_is_martellato…`, `a_variation_and_core_sounds_part_2…` | martellato `0x11/0x7`; variation fallback; `0x10/0x1` sustain |
| C-6 | confirmed | `musicxml_tech_review::a_wavy_line_marks_every_note_under_it` (W3C 32a), `a_trill_line_is_not_read_as_vibrato` | a wavy line's run; a trill's line is no vibrato |
| C-7 | confirmed | `musicxml_tech_review::strings_are_read_as_written`, `play_profile_review::string_seven_is_any_other_string` | `<string>` 1–9 as written; MIDI 2.0's 7 is "other" both ways |
| C-8 | confirmed | (licence text) | `SOURCES.md`: GPL-3.0-only, checked against MuseScore's `SPDX-License-Identifier` |
| B-M2 (model) | done | `play_profile_review2::gravis_s_string_engine_offers_the_tab_and_nothing_it_does_not_play` | Gravis's String engine: `Family::Plucked`, its strings and its DSP tuning (`PlayProfile::tuning`, `default_tuning()`), the strum tool, no technique, no direction |

## The A-H2 contract (agreed with `fix-ui` through the integrator)

`EngineEvent::LiveChoice { track: TrackId, latched: TechId /* NONE = ordinario */, pedal: bool }`
— pushed on the event ring (no allocation) every time a slot's latch or pedal changes, recording
or not, and once when a track's zone is first compiled into a slot. The zone's `NoteInput` and
`ControlInput` reports while recording stay as they were. The handle keeps them:
`take_live_choices() -> Vec<LiveChoice>` (oldest first, the newest 1 024 when nobody takes them)
and `live_choice(track) -> Option<LiveChoice>` (the last said).

## Verified only in emulation

A hosted library is a probe unit that writes down what it hears (`tests/tech_live.rs`); a real
library's key-switches live is in `docs/beta-checklist.md` (Ronda 45, `fix-engine`).

## For the other builders (through the integrator)

- **`fix-ui`:** (1) `LiveTech` syncs from `take_live_choices()`/`live_choice(track)` (above); the
  MPE take's notes (`ExprInput`, recorded by channel) should take the same choice. (2) The tab
  lane's default tuning: `views/tab_view.rs` builds `Tuning::standard(p.strings)` — use
  `p.default_tuning()` so Gravis's tab is its own tuning (a 6-string Gravis is B E A D G C, not a
  guitar). (3) The Expression Map's status line: `roll_views.emap.done_skipped` says "combined
  articulations" for every slot left out; `Imported::left_out` gives each slot's reason
  (`Skip::Combined`, `Full`, `Channel { channel }`, `Unsendable { status }`, the last two kept in
  part) — the words are the UI's.
- `crates/cantus-engine/src/processor.rs` on `r45/integration` is not rustfmt-clean (its `mod`
  order and one trailing comment); left alone here, since `roll` owns it.

## Added at the integrator's word (2026-12-06)

- **Gravis plays the string the tab names (B-M2).** `Gravis::name_string(id, string)` (the
  unit's `note_tech` hands the note's `NoteTech::string`): the String engine plays the note on
  that string when the string sounds it (open to the last fret), else on its own fingering's
  choice; a string the bass does not have, or no string, changes nothing (`choose_named` is
  `choose` to the bit). `cantus-engine/tests/gravis_named_string.rs`, through the engine:
  D2 named on the A string sounds from string 1 (Gravis's telemetry; it reported 2, the open
  D, before the fix), on the E string from 0, and the audio differs from the open D; a string
  that cannot sound the note, or a fifth string on a four-string bass, renders to the bit as
  without it; a technique without a string moves no sample; block sizes 61–1 024 to the bit.
  Every Gravis test and the DSP's whole suite unchanged; no golden moved.
- **The intermittent `inst_stream_review` failure (RELEASING L12), found.** `set_cache_dir`
  spawns the start sweep on its own thread; scheduled late (a loaded machine), after the first
  cache file made the folder, it opens `.sweep.lock` there, and the test counted every entry
  (2). `a_late_start_sweep_leaves_its_lock_beside_the_cache_files` makes the sweep late at will
  (`Hub::hold_sweeps`) and prints the folder: `[".sweep.lock", "<id>.cstream"]`. The test now
  counts `.cstream` files and its `cache_here` waits for the start sweep. The product never
  counts that way: the sweep, `size_of` (Settings' cache band) and every other reader filter
  by extension.

## The second review (`docs/round45/review-roll-2.md`, E1–E5)

Merged `r45/integration` 183991d4e first (a fast-forward). Each item's test failed on that tree
for the reason the review gave, then passed with its fix; no golden moved.

| Id | The test (failing before) | Commit |
|---|---|---|
| E1 | `exemplar_named_string::a_hammer_on_ends_the_note_on_its_own_string` — through the engine, the strings heard (Goertzel): before, the A string's C3 rang on (61.5) and the D string's D3 ended (1.4) | `91f801dd4` |
| E2 | `tech_live::an_echo_track_plays_its_own_zone_s_choice` (keyboard and MPE): before, the echo's note carried the live track's pizzicato | `012c7ddfc` |
| E3 | `cantus-project` `tech_map_repair` (a hand-made schema-94 song): before, `own` kept `n: 0` for a colour | `21aa3f1fe` |
| E4 | `play_profile_review::a_stored_note_s_words_never_fail_a_load`: before, "bad string: string.300" | `8ed0145f0` |
| E5 | `tech_live::a_live_choice_the_full_ring_dropped_is_said_again` (a 16-slot event ring): before, nothing at the next block | `aba6694f4` |

- **E2's rule:** each echo track plays with its own zone's choice, or none. A key of its own zone
  latches there (a `LiveChoice` is said; no note is reported) and never sounds there; its own pedal
  holds there; its live notes send its own map. The live track's zone keys choose on it alone and
  sound nowhere.
- **E4:** what cannot be read is dropped with a `log` warning (`cantus-core` takes the facade):
  an unknown word, a second technique of one group, a direction no bow has, a string no tuning
  has. Digits past any integer are clamped to the range's end on their side; a value that is not
  a number becomes the technique's default.
- **E3:** `play_profile_map::repair_own_numbers` runs in the loader after the score's repair.

Suites on the fixed tree: `cantus-core` 1 030, `cantus-project` 240 and `cantus-engine` 1 564
passed, none failed. Clippy `-D warnings --all-targets` is clean on core, engine and project.
