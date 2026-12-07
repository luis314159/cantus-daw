# Round 46 — `clip-make`: a clip from a selection, and *Make… riser*

Builder `clip-make`, branch `r46/clip-make`, ADR 0180, schema 100, keymap 21. The spec is
BACKLOG §6m item 47; the brief is `docs/round46/briefs.md` § `clip-make`.

## What was built

1. ***Clip from selection*** (`cantus-ui/src/clip_make.rs`, bounce's `Range::Pick` in
   `bounce.rs`, marked `r46:clip-make`). A time range of audio or the selected notes of an
   instrument's clip become a new audio clip in one undo step, rendered by bounce's own path
   (offline, from tick 0, the latency kept): audio before its track's level (`Through::Source`),
   notes through their instrument and the strip's inserts (`Through::Inserts`, the selected
   notes alone, the clip ending with the last of them). The copy lands on a new track right
   under the source, where the selection plays, **muted** (provisional Q1) so nothing plays
   twice; the original is untouched. Reached from the arrangement's clip menu, the time
   selection's menu, the piano roll's "⋯" menu with notes selected (its right-click still
   erases), and **Alt+Shift+C** (`Action::ClipFromSelection`, `NEW_IN_V21`). The audio editor
   keeps its *To new clip* (the same placement) and gains *Make… riser*.
2. **The made clip** (`cantus_core::make`, schema 100): `AudioRegion::make` — the generator,
   its settings, the source window it reads, the render's length and a beat's length. A made
   clip is audio (split, trim, fades, loops work on its render as on a file). Every change is
   `Command::SetClipMake` (exact inverse, a knob's drag one undo step, fuzz arm
   `make_command`); pitch edits, warp and ARA are refused on a made clip, and a made clip on
   a warped/edited/bound one.
3. **The render service** (`cantus_engine::make`): `MakeService` renders on its own worker,
   `SampleCache` attaches the render in place of the source; while one is on its way the clip
   plays its last render at the engine's rate, else its source — never silence — and
   `loading()` holds an export (`compile_for_render` waits for them, `wait_make`). Renders are
   cached on disk by content in `<data>/cache/make/<key>.f32` (set in `CantusApp::assemble`).
4. **The riser DSP** (`cantus_dsp::riser`, MPL-2.0): Tape (Repitch through `stretch`'s
   band-limited reader along the ratio's integral) or Voice (`psola`'s offline renderer,
   formants kept); a source shorter than the riser loops with a 10 ms linear crossfade; a
   12 dB/oct low-pass glided in log frequency; reverb and a ping-pong delay growing from
   nothing; mid/side width; the level from its start to 0 dB; a hard cut (0.5 ms ramp) and an
   optional silence before it, zero to the bit. The **downlifter** is its mirror (`fall`).
5. ***Make… riser*** (`CantusApp::make_riser`): a plain stretch of one file is read where it
   is (no copy); anything else is rendered first through *Clip from selection*'s path. The
   riser lands on a new track under the source, 2 bars long, ending on the next section's
   downbeat (else marker, else playhead — `make::aim_end`), and its panel opens.
6. **The panel** (`views/clip_make_panel.rs`, `views/clip_make_rows.rs`), per the mock-up:
   kinds, presets (a field with ‹ ›), the picture (bars, the rise, the cut on its target, the
   silence, the level's outline), the source line, and Length / Pitch / Filter / Space / Width /
   End. A fresh riser's *Cancel* undoes its making; *Create the clip* keeps it; *Listen* plays
   from its start. Look changes wait for the owner's word: the picture draws the outline, not
   yet the render's waveform, and the presets are a stepper field rather than a list.
7. **The listening page**: `cargo run -p cantus-engine --example riser_listen` →
   `F:\projects\cantus-work\listen\r46-clip-make\index.html` (five presets and the downlifter
   on a synthetic pad, sung line and drum loop).

## Provisional answers to ADR 0180's questions (one constant or preset row each)

| Q | Provisional | Where |
|---|---|---|
| 1 where the copy goes | new track under the source, same time, copy muted | `clip_make::NEW_CLIP_MUTED` |
| 2 riser defaults | 2 bars, +12 st, late curve (tension 0.6), no silence, −12 dB start | `make::PRESETS[0]`, `RiserSettings::default` |
| 3 aim | next section, else marker, else playhead | `make::DEFAULT_AIM` |
| 4 audio through effects | no (before the track's level) | `clip_make::AUDIO_THROUGH_EFFECTS` |
| 5 formants | Tape | `RiserSettings::default().voice` |
| 6 short source | loop (10 ms crossfade) | `riser::LOOP_XFADE_S` |
| 7 panel | floating window | `views::clip_make_panel` |
| 8 key | Alt+Shift+C | `keymap.rs` V21 |
| 9 tab names | Riser · Downlifter (built ones only) | `areas/clip_make.*` |

## Measured (tests)

See ADR 0180 § *What the tests hold*. Every estimator was pinned first (MODELLING M1): the
end-frequency fit to 0.1 cent on three known glides; the rms frequency to 0.2 % on sines.

## Verified only in emulation

Everything: the e2e tests run on the manual engine (no device). The riser's sound on a real
voice, the panel at the owner's screen, and *Clip from selection* with hosted plug-ins are the
owner's (`docs/beta-checklist.md`, *Ronda 46 — un clip de la selección*).

## Not built (BACKLOG §6m item 47, the model ready)

Reverse swell, reverse, tape stop, stutter/gate build: each a `MakeKind` variant on the same
render path.

## Left (owner only)

- ADR 0180's nine questions, the mock-up (`docs/round46/clip-make/`).
- The riser's defaults by ear (the listening page).
