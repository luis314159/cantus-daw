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
6. **The other generators** (`cantus_dsp::makes`, after the integrator's word: item 47 is the
   whole set): the **reverse swell** («Crecida invertida»: the tail before the note, the note
   dry), the **reverse** («Invertir», to the bit), the **tape stop** («Parada de cinta»: the
   window, then the fall to its depth over its last beats) and the **stutter / gate build**
   (the first slice on a halving grid, gated, aimed like a riser) — each with its presets
   (`make_kinds.rs`), its tab, its DSP tests and one e2e. The six kinds' tabs are the
   mock-up's, in its order; a tab lays its kind for the same selection
   (`clip_make::lay_kind`, `window_at`).
7. **The panel, rebuilt to the mock-up** (`views/clip_make_panel.rs`, `_rows.rs`, `_more.rs`,
   `_picture.rs`; the integrator's eight points): the title carries the source; the picture
   draws the render's waveform (the source's while the first render waits) over a bar ruler,
   the curve with its values and a draggable middle handle (one undo step a drag), the
   target as a badge, the cut, silence, onset or stop marked; *Oír: Resultado / Fuente*,
   which *Escuchar* follows; the big length field with − +, *Termina en* as a list, the
   target and the start under it; knobs with their words («Tardía», «Abierto»), the delay's
   *Nota* list, *Final · desde 100 %*, «tiempo» under the silence; the preset list with
   *Guardar…* (user presets per kind in `data_dir()/make-presets`, surviving a restart); the
   status with its dot. A kit dialog window over the scrim: movable, resizable, never smaller
   than its groups (`MIN`, shot at that size and judged by ADR 0175's checker). Comparison
   with the mock: `docs/round46/clip-make/compare-night-es-125.png`.
8. **The listening page**: `cargo run -p cantus-engine --example riser_listen` →
   `F:\projects\cantus-work\listen\r46-clip-make\index.html` — every preset of all six kinds
   (17) on a synthetic pad, sung line and drum loop, through the engine's own render.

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

- `cantus-dsp` riser: 10/10. `cantus-ui` `clip_make_e2e`: 5/5 — an audio range and a note
  selection each **null against bouncing the same range to the bit**; the riser's pitch at
  the cut **within 1 cent** of +12 st and a beat of **silence zero to the bit**, ending on the
  Chorus's downbeat; its filter opens (rms frequency ×4 on noise); a setting changed with the
  worker rendering compiles with the last render playing (never silence); save/reload keeps
  the settings; undo/redo exact; the downlifter falls to −12 st within a cent and closes.
- `cantus-core` (687 lib, undo fuzz 23/23 with the made-clip arm on a stream of its own),
  `cantus-project` (92 lib, the v100 fixture), `cantus-engine` and `cantus-dsp` whole suites:
  green (`--no-fail-fast`). Clippy `--all-targets -D warnings`: clean on cantus-dsp, -core,
  -engine, -project and cantus-ui. The whole cantus-ui suite in batches
  (`tools/test/ui-batches.sh`, lib and 439 test files): **3 525 passed, 0 failed, 68 ignored**.
- **A bug the fuzz found**: a make set on a clip linked to an ARA-bound copy reached the bound
  one (a shared edit; the binding is each clip's own), and its unbinding could then not be
  undone. `SetClipMake` now refuses a link group with a bound clip, as `SetClipPitch` does.
- The listening page peaks: every render under −1 dBFS but *Lavado* on the voice, turned down
  and labelled in the page (the space adds on the dry; the dry now gives way, half at a full
  reverb, 30 % at a full delay).

### The second delivery (the integrator's points A and B)

- `cantus-dsp` `makes_tests.rs` (6): the reverse to the bit; the swell's note dry to the bit
  after a tail that rises into the onset (its last tenth ×3 over its first); the tape stop
  the window to the bit until its stop, then an octave down within a cent at the stop,
  ending where set; the stutter's quarter → thirty-second grid with every repeat the slice
  to the bit and silence after its gate; each deterministic; a stop of no beats the window.
- `cantus-ui` `clip_make_e2e.rs`: 10/10 — the five above plus one per new generator through
  `CantusApp::assemble` (the swell's note equal to the original's mix to the bit from its
  onset, its tail rising before; the reverse the original's mix backwards to the bit; the
  tape stop as the original until its two beats, then 220 Hz within a cent at the stop; the
  stutter laid on bars 4–5 ending on the chorus, its repeats the original's first frames to
  the bit on the 24 000 / 12 000 / 6 000 / 3 000-frame grid), and a user's preset that
  survives a restart. `clip_make_presets` unit test (replace by name, fresh names, a damaged
  file is no presets).
- The undo fuzz with every kind (its own stream): it found that a refusal of make with pitch,
  warp or ARA made an inverse fail; no combination is refused now and the make plays first
  (attached last). 23/23.
- ADR 0175's display checker on the panel (`shoot_clip_make … check`: the riser in Night and
  Paper, every other kind, and the window at its least size, English and Spanish — 16 shots,
  73 words each on the riser): **0 findings** (contrast, crossed, cut, collision).
- The comparison: `docs/round46/clip-make/compare-night-es-125.png` and `-paper-`.

## Verified only in emulation

Everything: the e2e tests run on the manual engine (no device). The riser's sound on a real
voice, the panel at the owner's screen, and *Clip from selection* with hosted plug-ins are the
owner's (`docs/beta-checklist.md`, *Ronda 46 — un clip de la selección*).

## Not built

Nothing of BACKLOG §6m item 47: its six generators are built. Item 48 (the recorder on the
strip) was not this builder's.

## Left (owner only)

- ADR 0180's nine questions, the mock-up (`docs/round46/clip-make/`).
- The riser's defaults by ear (the listening page).
- The other five generators' defaults by ear (the same page, a table each).
- A new question: a reverse, a tape stop and a swell are laid where the selection plays, on
  their own track, and the original still plays there (as *Clip from selection*'s copy, Q1):
  mute the original's range, start the made clip muted, or leave it as it is (today).
