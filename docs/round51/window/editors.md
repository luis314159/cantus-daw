# Round 51 · the main window · editors builder (`r51/w-editors`)

Screens 4–7 and the owner's requests R1 and R2, built to the boards the owner approved on
2026-12-21 (`BUILDING.md`). The shots are `cargo run -p cantus-ui --example shoot_editors51 --
<dir>` (Calm, Night, Paper; 100 % and 200 %; Paper in Spanish); each board beside its shot is
`python tools/design/r51window/beside_editors.py <dir>` → `built/editors-*.png`.

## What was built

### R1 · Tempo by digit, FL's way (`views/transport_tempo.rs`)
- The tempo's number is four controls: the whole BPM, tenths, hundredths, thousandths
  (`tempo::Part`). Each part's place is measured from the face the clock is drawn in (Gold,
  Fine, Segments) and published (`TopBar::tempo_parts`, `metre_parts`).
- Under the hand: the part gets a 16 % lift and a 1.5-pt line in the accent (held at 3:1 on
  the glass). The wheel steps that part (1, 0.1, 0.01, 0.001 a notch, touchpad fractions add
  up); a drag steps it one per 4 pt (the whole BPM moves as before, 0.25 BPM a point); Shift
  makes any drag ten times finer. The other digits keep their values (`nudge_tempo_now` now
  adds the step and holds the result to thousandths, 20–999).
- While dragging, the app's value pill says the change (`+0.3`) at that part's decimals.
- Double-click types a value (`128`, `128,5`, `128.5 BPM`); Alt+double-click returns to 120.
  A click on «BPM» still taps.
- The metre: numerator (1–32) and note value (2, 4, 8, 16) each their own part, underlined
  under the hand, wheel and drag (one step per 8 pt) step them, one undo step a gesture; a
  click still opens its editor.
- Link: every gesture still goes through `sync::take_tempo_gesture`; one undo step per drag,
  per wheel run and per typed value.

### R2 · Every key named (`piano_roll_keys.rs`, `piano_roll_tech.rs`, `piano_roll_settings.rs`)
- `RollPrefs::key_names_all` (app settings, not the song), default off: only each C, as
  before. The roll's «•••» menu has the band «Key names on the keyboard» with «Only C» and
  «Every key» checked; Settings has a new page **Piano roll** with the same choice.
- With «Every key», white keys carry their names (held at 4.5:1 on the ivory) and black keys
  theirs on the key in a light ink, in the user's notation (`pitch_label` → `note_names`).

### 4 · Piano roll, A «Rejilla que se lee»
- `RollPrefs::roll_look`: **the board (default)** or **Round 45** (Settings ▸ Piano roll ▸
  Look). All the changes below are gated on it; Round 45 draws exactly as before.
- Toolbar in units with 1-px lines (what is edited · tools · grid and snap · what is seen ·
  key · actions); the app's own icons.
- Three line weights: bar 1.5 pt (2 px at least) and strong, beat at its ink, step fainter.
- Rows 16 pt by default (was 14); black-key rows a step darker and every C's line kept.
- Note names 11 pt where they fit (was 8.5). Notes keep the track's colour with velocity as
  brightness (round 43's ink, unchanged).
- Ghosts: every track's in its own colour, 13 % fill and an edge at 55 %, inset 2 pt.
- Velocity lane: lines at 0 / 64 / 127 (64 stronger), the numbers in the lane's head, stems
  with a round head 3.4 pt; the lane's + moves to the head's left for the scale.
- Playhead (grid, lanes, ruler mark) in the accent.

### 5 · Inspector, A «Ficha del canal» (`inspector_card51.rs`, `inspector_sheet.rs`)
- `LookSettings::inspector_layout`: **Card and tiles (default)** or **Rows (round 39)**
  (Settings ▸ Appearance).
- A strip's title is its card's band (the desk's bright band, `desk_tokens::band_of`), then
  the card tinted 10 % with its colour: a two-bar meter with its 0 dB mark, «Level» and its
  value in a well (drag, double-click resets), «Pan» on the calm mini knob with its value,
  M and S unboxed. A click on «Level» opens the Level section (width, VCAs, safe switches).
- The instrument row says «Open ›».
- Inserts carry their family colour as a 3-pt bar (a third as strong when bypassed) with
  their lamp.
- EQ: band names 11 pt, frequencies 12 pt in ink 1, Q 11; the axis labels 11 (was 9).
- «More»: the folded sections become tiles two to a row, each with its value («None»/«No»
  when empty) — Receives, Routing, Sidechain, Recording, Automation, Freeze, Modulators,
  Pre FX · Latency (the input row moved into this last tile). A tile opens its section in
  place, whose band folds it again; anything laid out between breaks the pairs cleanly.

### 6 · Browser, A «Formas de onda» (`samples_browser.rs`, `samples_paint.rs`, `samples_detail.rs`)
- Filters as chips as wide as their words, wrapping.
- The kit card a line shorter: title, then «pack · MB · licence» (CC BY keeps its credit on
  the line; the licence's sentence is on the hint).
- Sound rows 30 pt: the sound's own waveform 56 wide leads it (from the thumbnails' worker:
  read once from the file and cached, never on the audio thread); key and tempo as quiet
  tags; the length at the right.
- The player at the foot, the panel's width: name, «F♯ minor · 2.6 s · 48 kHz», the
  waveform in a 32-pt well (the heard part in the accent), play, loop, level, the numbers.

### 7 · Top bar, A «Estado que se lee» (`transport_perf.rs`, `transport_keys.rs`, `transport_meter.rs`)
- CPU: «CPU», a 34-pt gauge (green, amber when busy) and its number; RAM beside it in one
  well. The line graph stays in the More panel.
- MIDI and armed tracks as lamps; the armed count in the words («1 armed», «2 armadas»).
- Peak: lanes 4 pt, the 0 dB mark through both, the loudest peak in figures (integrated
  loudness in LUFS mode), in the clip colour when it clipped.
- The shown views: their glyph in ink 1 with a 16 × 2 line of the accent under it (no tint).

## Differences from the boards that remain, and why
- **Keyboard**: the roll keeps round 39's real-piano keyboard (white keys a piano's widths);
  the board draws one key per row. Names sit in the keys the same way.
- **Velocity lane**: its name «VELOCITY» stays in the lane (round 47's layout); the board puts
  «Velocidad ▾» in the head.
- **Roll toolbar**: the app's extra keys (brush, Scale, In key, tablature, drum grid, zoom)
  stay where the board has none; whose ghosts are stays a quiet word, not a «de … ▾» field.
- **Tempo pill**: the app's value pill rides beside the pointer (every control's) rather than
  above the well.
- **Inspector Level**: not a tile — it is on the card; its extra rows open from «Level».
- **Browser player**: play and loop are the kit's keys (not a disc); **«Follows the tempo» is
  not built**: it needs the preview to be time-stretched to the song's tempo in the engine
  (a DSP change with its null tests), outside this builder's files. Asked of the coordinator.
- **Top bar**: MIDI and armed stay their own group (the bar's customise panel moves and hides
  groups), beside the CPU's well rather than inside it.
- Black keys are named «C#» as the app's notation writes them; the board writes «C♯».
- **Note brightness in Night**: the board's loud notes are a bright pink with dark names; the
  owner ruled on 2026-12-06 that a note's name in Night is never dark, so round 43's measured
  note inks stay (names held at 4.8:1, light).
- **Top bar widths**: the peak's lanes are 66 (board 84) and its figure 11 pt, the inputs' lamps a little closer, so that MIDI and
  the armed tracks still fit a 1920 bar in Spanish beside the wider CPU well.

## Tests
- `tests/editors51_e2e.rs` (through `CantusApp::assemble`, real input events):
  the wheel steps each part of the tempo; a drag steps its part, Shift ten times finer, one
  undo step each; a double-click types («128,5»), Alt+double-click returns to 120; the
  metre's numerator and denominator take the wheel; typed words and metre steps; every key
  named from the roll's menu, kept in the settings file, never in the song, and back.
- Updated for the new gesture (aim at the whole BPM's part): `tempo_review2`,
  `tempo_review3_ui`.
- `owner_look` round-trip covers `inspector_layout`; the i18n test covers the six new areas.

## Counts
- `editors51_e2e`: 6 passed. `tempo_review2`: 9, `tempo_review3_ui`: 13 passed.
- lib, filtered `i18n owner_look samples_detail transport_perf`: 14 passed.
- `kit_lint` 4, `desk_tokens` 4, `frame_budget` 20 passed (8 timing ones ignored as always).

## Frame budget (after; `frame_budget -- --nocapture`)
- mixer64, whole window: 336 allocations, 235 KB a frame (median); 28 166 triangles, 68 draw
  calls (limits 121 000 and 96).
- mixer16 and a plain track, whole window: 321 allocations, 227 KB; 20 954 triangles, 71 draws.
- The new painters allocate nothing per frame where a string is cached (the armed words, the
  peak's figure, the tempo's parts measured through the text cache); the browser's player
  formats its line each frame as its card did before.

## Goldens
`slate_window_golden` changes on purpose (the top bar, the inspector and the roll are in all
six whole-window pictures): arrangement and mixer 5.7 % of pixels (Night) and 9.3 %
(Paper); the piano roll 8.4 % (Night) and 14.2 % (Paper). Looked at beside the boards;
re-blessed in one commit. The desk builder's work changes the same pictures: the integrator
re-blesses after the merge.
