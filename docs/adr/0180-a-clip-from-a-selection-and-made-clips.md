# ADR 0180 — A clip from a selection, and *made* clips that keep their source

**Status:** accepted (round 46, `clip-make`; the owner answered on 2026-12-07 — below) · **Date:**
2026-12-06 · **Schema:** 100 · **Keymap:** `FILE_VERSION` 21 · **Builds on:** ADR 0004
(commands), ADR 0025 (audio clips), ADR 0054 (the pitch editor: a render played in the source's
place), ADR 0061 (warp renders), ADR 0064 (freeze and bounce in place), ADR 0083 (one render
path), ADR 0113 (sections), ADR 0129 (Lapsus) · **Serves:** BACKLOG §6m item 47, §4c.2

> Measurements and tests: `docs/round46/clip-make.md`. Pictures: `docs/round46/clip-make/`.

## Context

The owner (2026-12-05): *"seleccionar un fragmento de audio o notas si es un instrumento y
generar un clip del fragmento"* — and, asking about vocal risers, what to make of that clip.
Cantus already has every half of it apart:

- **Bounce** (`cantus-ui/src/bounce.rs`, ADR 0064 §6) renders a track, its clips or a time
  range — through its source, or through its strip's inserts — offline, played from tick 0,
  the latency kept, and lays the file on a new track under the original, muting or removing
  the original.
- **The audio editor's *To new clip*** (`editor_act::to_new_clip`,
  `editor_commit::place_new_clip`) writes a selection of one file as a file of its own and
  imports it on a new track under the clip's, where the selection plays now, the original
  untouched.
- **A clip that plays a render of itself, its source kept**: the pitch editor (ADR 0054 §5,
  `PitchService`, `pitch_attach.rs`), warp (ADR 0061), ARA (ADR 0097,
  `clip_renders.rs`). The sample cache attaches the render in the snapshot in place of the
  source; while a new one is made the clip plays the newest render it had at the engine's
  rate, or its source — **never silence** — and `SampleCache::loading()` holds an export
  until it lands. Offline = real time and bounce = playback to the bit, because one snapshot
  serves all three.
- The DSP a riser needs: `stretch` (Repitch through a curved `stretch::Map`: pitch *is*
  speed, sample-exact), `psola_offline` (a time-varying pitch ratio with formants kept, for a
  voice), `filter::Svf`, the reverbs, `delay::StereoDelay`, `latitudo` (width).

What is missing is a **selection of notes** as something to render, the gesture in the
places a user selects, and a clip **made by a generator** (a riser, …) that keeps its source
and its settings and renders again when they change.

## Decision

### 1. *Clip from selection* (`cantus-ui/src/clip_make.rs`)

A **time range of audio** (the arrangement's time selection over audio clips, the audio
editor's selection) or the **selected notes of an instrument's clip** becomes a new audio
clip, in **one undo step**.

- **Audio** renders through bounce's `Through::Source` (clip gain, fades, gain envelope,
  pitch edits, warp, reverse — what the clip plays before the track's level), the range cut
  at its edges as a bounce's time range is (`bounce::start` with `Range::Time`). *[Q4: or
  through the strip's effects too.]*
- **Notes** render through their instrument **and its strip's inserts** (bounce's
  `Through::Inserts`: this track alone through its strip's chain up to the width), only the
  selected notes playing — a new range, `bounce::Range::Notes(ClipId, Vec<NoteId>)` (marked
  `// r46:clip-make` in `bounce.rs`): the track's other clips and the clip's other notes are
  taken out of the render's project; the song plays on through the tail, which is kept until
  it rings out (bounce's rule). What you hear is what you get.
- **The render is bounce's**: one offline pass (`render_tapped`, `TapOptions::bounce`), played
  from tick 0, trimmed to the grid, its latency kept as the new track's `Track::lateness`;
  hosted plug-ins through `render_units` / `render_instruments`; the same refusals (a live
  input, a missing file, a latency that moves). It runs on bounce's worker with its card
  and **Stop**; nothing changes until it lands.
- **Where it goes** *[Q1]*: proposed — a **new audio track right under the source's**, at
  the time the selection plays now (the audio editor's *To new clip* rule), named after the
  clip (*"Voz · parte"*), feeding the source's strip for audio (*Through::Source*), or a new
  strip that takes the old one's output for notes (the bounce's rule: its effects are in the
  file). The original is **not** touched; the new clip is placed **muted** so nothing plays
  twice (*[Q1]*), selected, ready to be dragged.
- **Reached from**: the arrangement's clip menu (*Clip from selection*, with the time
  selection or the clip's selected notes), the time-selection menu, the audio editor (its
  *To new clip* already lays the selection on a new track under the clip, as this does; it
  gains *Make… riser* beside it), the piano roll's "⋯" overflow menu with notes selected
  (the piano roll's right-click erases and stays so), and
  a key: **Alt+Shift+C** *[Q8]* (beside bounce's Alt+Shift+B; Ctrl+Alt+C is taken) (`Action::ClipFromSelection`, `NEW_IN_V21`).

### 2. A **made** clip (schema 100, `cantus_core::make`)

`AudioRegion::make: Option<Box<Make>>` — `None` on every clip before and on every clip not
made. A made clip **plays a render of its settings over its source**, the source kept:

```text
Make { kind: MakeKind, from: (i64, i64) /* source frames, [first, end) */,
       seconds: f64 /* the render's length */, beat_s: f64 /* a beat where it was made */ }
MakeKind::Riser(RiserSettings) | Swell(SwellSettings) | Downlifter(RiserSettings)
        | Reverse | TapeStop(TapeStopSettings) | Stutter(StutterSettings)   // all built (§6)
```

- **Its source** is the region's own `source` and the window `from` of it: the file *Clip
  from selection* wrote, or — when the selection is a plain window of one file (no gain,
  fades, envelope, pitch, warp, reverse inside it) — that file itself, no copy written.
- **A made clip is audio** (as built): the render's frame 0 is its content's first frame,
  `seconds` long, played at its natural speed as an unwarped clip plays its file — so split,
  trim, slip, fades, loops and linked copies work on it as on any audio clip, and two halves
  of a split read one render. `seconds` and `beat_s` are set from the tempo map where it is
  made (and by the panel's *Length* and *Aim again*); a later tempo change does not render
  it again, as it does not stretch an unwarped clip. (The draft had the render follow the
  window's length: a split would have made two risers.)
- **Where a made clip is aimed** is a gesture, not a stored link: *Make…* places the clip to
  **end on the next section's downbeat** after the selection (else the next marker, else the
  playhead if it is after, else right after the selection) *[Q3]*; the panel's *Aim* re-aims
  it (one undo step). Moving the clip later moves it; nothing re-aims in silence.
- **Every change is a command**: `Command::SetClipMake { track, clip, make, merge }` (the
  inverse is the old value; a drag of one knob is one undo step through the bus's merge key,
  `exec_merging`; `cmd.make.*`). Refused on a note clip and for settings out of range.
  Making a clip is a `Batch` of the existing track/clip inserts. Fuzz arm in
  `undo_invariants.rs` on a stream of its own (every kind; set, changed, cleared, refused).
- **A made clip plays its make, whatever else its region holds**: the sample cache attaches
  the make's render last, laid from the content's origin. No command refuses a combination
  of make with pitch edits, warp or an ARA binding (as built: the first delivery refused
  them, and the undo fuzz found an inverse refused — a region given a warp through
  `SetClipAudio`, then its make cleared, could not have the make back). The interface does
  not offer pitch editing, warping or an ARA binding on a made clip (its menu leaves them out).
- Linked copies (ADR 0037) share the make (it is audio content).

### 3. The render, played in the source's place (`cantus_engine::make`)

The pitch editor's model, word for word (ADR 0054 §5):

- `MakeService` (one worker thread) renders `(file, from, make, frames, tempo at the clip,
  rate)` → `SampleData` at the engine's rate; a newer render for a clip replaces a waiting
  one (a knob drag asks every frame; only the newest is made).
- `SampleCache::attach_audio` attaches it (marked `// r46:clip-make` in `samples.rs`) before
  the ARA and warp renders. **While a render is on its way the clip plays the newest render
  it had at the engine's rate; with none, its source window** — never silence — and
  `loading()` is true, so an export, a stem or a bounce waits for it
  (`compile_for_render`).
- **Renders are cached on disk by content** (`<data>/cache/make/<key>.f32`, the key a hash of
  the file's name, size and time, `from`, the settings, the frames, the tempo, the rate and
  `MAKE_VERSION`), so a project opened again plays its made clips at once. Cantus's cache
  limit applies (ADR 0064 §5: the oldest go).
- Each clip's last three renders are kept (undo and redo play theirs at once), and the
  panel's *A/B* (the source as it was) switches without rendering.
- The DSP is `cantus_dsp::make::*` (`riser.rs` and siblings, MPL-2.0): pure, deterministic
  (`cantus_dsp::math`), allocating, never on the audio thread. A setting at its null is the
  identity where one exists (a riser of 0 st, filter open, no space, width 100 %, no level
  ramp, no cut: the source window, looped, to the bit).

### 4. *Make… riser*

Over the clip's length *L*, with *x = t / L* from 0 to 1 and *c(x)* the curve
(*[Q2]*: linear, rising late — the default proposed — or an S; one tension knob):

- **Pitch** rises from 0 to `semitones` (−24 … +24, default **+12** *[Q2]*) along *c*.
  *Tape* *[Q5]* reads the source at the ratio `2^(c(x)·st/12)` (Repitch through a
  `stretch::Map` sampled every 64 frames from the ratio's integral — the pitch is the speed,
  every partial and formant moves, the classic riser); *Voice* keeps the formants
  (`psola_offline` with the ratio curve and a 0 formant shift; the time map plain), for a
  sung line.
- **A source shorter than the riser** *[Q6]*: *Tape* loops the window (a 10 ms equal-power
  crossfade at each wrap); *Voice* can also stretch it to fit (the time map).
- **The filter opens**: a 12 dB/oct `Svf` low-pass from `filter_from` (default 300 Hz) to
  `filter_to` (default 20 kHz, open) along *c*, resonance 0 … 0.9; cutoff glided per sample
  in log frequency.
- **Space grows**: reverb wet from `reverb_from` to `reverb_to` (0 → 45 %), a tempo-synced
  ping-pong delay wet 0 → 30 % at ⅛ (feedback 45 %), both along *c*.
- **The stereo widens**: `latitudo` width from 100 % to `width_to` (160 %), mid kept.
- **The level** rises from `level_from` (−12 dB) to 0 dB along *c*.
- **The end**: a **hard cut** at the clip's end — the reverb and delay tails cut with it, a
  0.5 ms ramp to zero so the cut does not click — and **an optional silence** before it
  (none, ½ beat, 1 beat — default none *[Q2]*): the sound stops that long before the clip's
  end (the rise reaches its end values at the cut) and the frames after it are **zero to the bit**, so the riser ends on the section's
  downbeat with the silence before it.
- **Presets** (`MakePreset`, per kind, ADR 0101's store): *Classic 4 bars*, *Vocal lift*
  (Voice, +7 st, 1 bar), *Pre-drop* (1 beat of silence), *Wash* (space to 70 %), *Tight*
  (no space, 1 bar). The defaults and the presets' values are **the owner's ear's**: a
  listening page renders each preset on a pad, a vocal and a drum loop.
- **The measurements it is held to** (each estimator pinned first on a signal whose answer is
  known — MODELLING M1): the pitch in its last 40 ms before the cut within **1 cent** of the
  setting (a sine source; `pitch::testkit::measured_f0` pinned on a synthetic glide with the
  same slope); the spectral centroid rising over its length (the filter opens); the frames
  after the cut zero to the bit; the null settings the source to the bit.

### 5. The *Make…* panel (a new look — mocked up for the owner first)

A kit window (movable, resizable, the effect windows' frame) opened by *Make…* from the same
places as §1 and by double-clicking a made clip *[Q7]*:

- the **title** carries the source («Hacer…  de «Voz principal», 5.1 – 6.1 · 1,9 s · mono»);
- the **kinds** as tabs, the mock-up's six in its order; a tab lays that kind for the same
  selection (`clip_make::lay_kind`, one undo step);
- **presets** in a list — the kind's factory presets, then the user's — and *Save…*, which
  keeps the settings as a user preset of the kind in `data_dir()/make-presets/<kind>.json`
  (across projects and restarts);
- the **picture** (`views/clip_make_picture.rs`): the render's waveform (its peaks; the
  source window's, dimmed, while the first render is on its way) in the track's colour over a
  bar ruler; the kind's curve with its values at both ends and its middle point as a handle
  that shapes it (one undo step a drag); the target section as a badge in its colour; the cut
  («corte seco en el 9.1»), the silence hatched, a swell's onset or a stop marked;
- *Hear* **Result / Source** beside the window's line, which *Listen* follows (the render or
  the source window, through the preview voice);
- the **settings** in sections: *Length* (bars, and *Aim*: next section, next marker,
  playhead), *Pitch* (semitones, curve, Tape/Voice), *Filter*, *Space*, *Width*, *End*
  (cut, silence, the start level);
- the status line with its dot («Listo.» / «Rehaciendo… mientras, suena la versión
  anterior.»), *Listen*, and *Cancel* (a fresh clip: its making undone) / *Create*.

The window is a kit dialog window over the dialogs' scrim: movable, resizable, never smaller
than its groups (`MIN`, shot at that size and judged by ADR 0175's display checker). Every
change applies as it is made, each one undo step. A made clip's own menu offers *Make…
settings* (the panel). Plain audio of a made clip is *Clip from selection* over it (its render,
as a file); the source is kept, so nothing needs making again.

### 6. The other generators (built, `cantus_dsp::makes`)

- **Reverse swell** («Crecida invertida»): the window backwards through a reverb, fully wet,
  its tail past the reversed note turned forwards — it rises into the onset over `beats`
  (default 2) — then the note itself, dry (or the tail alone). Laid so the note plays where
  the selection plays, the tail before it.
- **Downlifter**: the riser's mirror (pitch and filter fall, space and level fade).
- **Reverse** («Invertir»): the window backwards, sample for sample; nothing to set. Laid
  where the selection plays.
- **Tape stop** («Parada de cinta»): the window as it is, then over its last `beats`
  (default 1) the speed — and the pitch — falls along a curve to `depth` (default −36 st),
  where the clip ends. Laid where the selection plays.
- **Stutter / gate build**: the window's first slice repeated on a grid whose step halves
  `steps − 1` times over the length (¼ → ⅛ → 1/16 → 1/32 by default), each repeat gated to
  `gate` of its step (silence after it, to the bit), an optional level ramp. Measured in bars
  and aimed like a riser (ending on the next section).

Each has its presets (a row each in `make_kinds.rs`); the defaults are provisional, the
owner's ear's. A window-long kind (reverse, tape stop, swell) is laid for the selection the
clip was made for (`clip_make::window_at`: where a clip of the song plays its window).

## Consequences

- A riser is one gesture from any audio or notes, stays editable for ever, and costs no CPU
  while it plays (a render, like a frozen track — §4c.2's *rendered track* for one clip).
- A made clip's render lives in memory (a 4-bar stereo riser at 48 kHz and 120 BPM is 3 MB)
  and on disk in Cantus's cache; the project stores only the settings.
- A made clip's source must stay: *Remove unused audio* counts the made clips' sources as
  used.
- DAWproject and stems export a made clip as its render (the snapshot's data).

## Open questions for the owner (the integrator's page)

Q1 where *Clip from selection* puts the clip and whether it starts muted · Q2 the riser's
default length, curve, semitones and silence · Q3 where *Make…* aims the riser · Q4 audio
through its track's effects or dry · Q5 *Tape* or *Voice* by default · Q6 a short source:
loop or stretch · Q7 the panel as a window or in the editor's place · Q8 the key.

## What the tests hold

- `cantus-dsp` `riser_tests.rs` (10): the end-frequency estimator pinned on three known
  glides to 0.1 cent (a quadratic phase fit over the last 12 crossings) and the rms-frequency
  on sines to 0.2 %; the pitch at the cut within a cent of +12 st (late curve), +7 st
  (linear) and a −12 st fall; the silence before the cut zero to the bit with every effect
  on; the null the source to the bit but for the cut's 0.5 ms ramp; the filter opens (rms
  frequency ×4) and a fall closes it; space and level grow; a render deterministic; a loop's
  wraps step no more than the source does (linear crossfade: a loop joins correlated
  material); Voice mode rises (the mean over the window measured, within 10 cents of the
  glide's mean there).
- `cantus-core`: the fuzz arm `make_command` (set, changed, cleared, out of range).
- `cantus-project`: `schema_100_keeps_a_made_clip`; every older fixture loads with no make.
- `cantus-ui` `clip_make_e2e.rs` (through `CantusApp::assemble` and the manual engine): an
  audio range and a note selection each null against bouncing the same range, to the bit;
  the original untouched, the copy muted, one undo step exact; a riser made of a plain window
  ends on the next section's downbeat at +12 st within a cent with a beat of silence zero to
  the bit; its filter opens on noise; a change compiles with the last render playing (never
  silence); save and reload keep the settings; undo/redo exact; the downlifter falls to
  −12 st within a cent and its filter closes.
- The fuzz found that a make reached an ARA-bound linked copy; `SetClipMake` refuses a link
  group with a bound clip (as pitch edits are refused).

## The owner's answers (2026-12-07)

C0 the panel as built, titled **«Crear…»** in Spanish (*Make…* in English) · C1 (Q1) **A**:
a new track under the source, muted · **C10 A**: a reverse, a tape stop or a reverse swell,
laid where its selection plays, starts muted; moved back before the next section (a riser, a
downlifter, a stutter) it sounds again; within one place the user's own mute stays
(`clip_make::lay_kind`, one undo step; `clip_make_e2e::a_kind_laid_where_the_selection_plays_starts_muted`)
· C2–C6 (Q2–Q6) as built, his ear on the listening page may still move the defaults · C7–C9
(Q7, Q8 and the tabs' names) as built.
