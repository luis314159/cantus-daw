# ADR 0177 — The looks from the FL study, each a setting with the original kept

Round 45 (`looks`). Accepted for the owner's look. Stands beside ADR 0024 (the hand-drawn kit),
ADR 0074 (the units' faces), ADR 0113 (the tracks' own icons) and ADR 0175 (`polish`: the
units' display rules). No schema change: every choice is this machine's, in `settings.json`.

## Context

The FL study (`docs/round45/fl-study.md`) put eight mock-ups beside the owner's FL Studio
screenshots. He answered on 2026-12-05 (`docs/round45/fl-answers.md`) and said one rule six
times: **a new look is a setting, and the original stays available** (*"configurable para
mantener los diseños originales si a alguien le gusta más"*). He also asked that Settings ▸
Appearance **show what each setting changes and a live preview** (*"así es más fácil para el
user ver qué"*), and, the same day, that a mixer strip show the icon of the arrangement track
routed to it.

## Decision

Round 45's choices live in `views::owner_look_more::MoreLooks`, flattened into the `look`
object of `settings.json` beside round 40's (a file from before reads the defaults; the
painters read a UI-thread copy published with the others, `owner_look::publish`). The owner's
pick is each default; the look before round 45 is always one of the choices.

1. **The insert row's mix knob** (*Mix knob on inserts*: Shown | Hidden). A 20-pt knob before
   each insert's lamp — the inspector's insert rows and the mixer's insert panel. At 100 % it
   is a plain cap with its pointer at the end of its travel: no arc, no figure. Off 100 % its
   arc runs from the start of the travel to the value in the accent (held at 3:1 on its row)
   and the value is written before it (*60 %*). It is the slot's own `mix` (`SetEffectMix`,
   merged on the mini view's key: a drag is one undo step, `EndGesture` at its end); a
   double-click puts 100 % back; the arrows step it with the focus on it; it is learnable as
   the mini view's row is (`MappingTarget::EffectMix`). `views/mixer_mixknob.rs`.
2. **The strips' heads** (*Strip heads*: Equal weight | Number band | Classic). *Equal weight*
   takes each user colour to one OKLCH lightness and chroma, its hue kept: L 0.40, C 0.07 on a
   dark theme (the mock-up the owner approved), and on a light one the lightness a mid grey's
   head has there, at C 0.06; a colour with C < 0.02 stays grey; a chroma the screen cannot
   show is taken down until it can. *Number band* colours only the 20 pt behind the number
   (FL's band), the name on the strip's ground. The selected head is as round 43 painted it
   (its colour at 78 %); a muted one veils the equal colour as round 43 veiled its own.
   `views/mixer_head.rs`.
3. **Culmen's knobs and Nitor's knob** (*Culmen's knobs*: By section | Original; *Nitor's
   knob*: Large | Original). Culmen's band card goes a kit size up (M, 36 pt, from S's 28 — the
   mock-up's 40 would be a new kit size; the owner judges it on the picture) and each group's
   LED rings and caption wear their section's colour, from Culmen's display family: ABOVE
   coral, BELOW sea-green, RESPONSE its sapphire (3:1 for the LEDs, 4.5:1 for the captions).
   The LED ring already lights only from the default to the value, so a knob at its default
   shows no arc, and the dotted ring stays. Nitor's *Amount* becomes a 170-pt hero (less where
   the corona's ring is tighter): a turned dark cap, a pointer, a ring of 32 segments lit from
   its dawn rose to its sun gold, the value in the rose and its name under it; the zones, ticks
   and words are untouched. Each unit keeps its own skin (memory `feedback-plugin-personality`).
   `views/fx/maximizer_cards.rs`, `views/fx/nitor_hero.rs`.
4. **The device's title bar** (*Device title bar*: Calm | Full). Calm is laid out as the full
   bar (nothing moves when its parts come back) and, while the pointer is off the bar, leaves
   out A/B, undo and redo, the size key, Swap, the pin and maximise — ten targets left: the
   menu, the name, the preset row, power, ⋯, minimise, close. A pinned or a maximised window
   keeps that key, which says so. Each hidden key is a row of the ⋯ menu of the effects' and
   the instruments' windows, sent to the shell as the key's own event
   (`kit::shell::queue_event`). The mask is `kit::shell::calm_mask` (lines marked
   `r45:looks` in `kit/shell.rs`, `views/fx/frame.rs`, `views/inst/frame.rs`).
5. **The strips' icons** (*Strip icons*: The track's icon | Only a chosen icon). The rule:
   **the first track that plays into the strip** — directly, or through its instrument's own
   outputs (a kit's pads) — **in the arrangement's order gives the strip its icon: the icon
   the user chose for it, else the one its instrument implies (`Track::icon()`), drawn as the
   arrangement draws it.** That is the same track that already gives an unnamed strip its
   name and colour, so the three never disagree. Several tracks with different icons: still
   the first's (the head's hover lists every track feeding it). **No track** (a bus, a return,
   an empty strip): no track icon — a return keeps its hook, a bus its *n in*. *Only a chosen
   icon* is round 44's rule (the first track that wears a chosen icon). `views/mixer_desk.rs`.
6. **Sidechain from the selection** (the strip's menu, FL's *Track routing* rows): *Sidechain
   the selected strips to this one* and *This strip to the selected ones*, one undo step each
   (one `Command::Batch` of `InsertEffect` and `SetEffectSidechain`, so the undo fuzz's batch
   arm covers it). For each source and host: the host's first insert that takes a key and has
   none yet (each used once); one already keyed from the source counts as done; with none
   left, a ducking Comprimo at the end of the chain (as the Alt-drag does); a pair the routing
   refuses (a loop, the master as a source, a full chain) is skipped. `views/mixer_keys.rs`.
7. **Settings ▸ Appearance shows what each look setting changes, with a live preview.** A look
   row is its name, then one tile per choice side by side — a small render of the element
   under that choice, in the theme showing now, by the element's own painter where it can be
   called alone (the head's colour, the mix knob, the kit's title bar, Culmen's encoder,
   Nitor's hero, the clock's glass and segments, a clip's body) — the chosen tile outlined in
   the accent, and under the tiles one line of what it changes. Round 40's and 44's rows
   (`owner_look`) go through the same row (`appearance_preview::routed`), so a choice added
   there (ADR 0175's *Beside the graph*, the light themes' ring) has its tile by its index.
   The picker's cards (*Device picker cards*: The unit's face | A drawing per kind) show
   Comprimo's own face in its tile once the picker has made its picture.

8. **Note names** (the owner's second answers, 2026-12-05: *C D E…* by default in both
   languages, *Do Re Mi…* a setting; "everywhere a note is named"). One function names a
   note for the user, `cantus_ui::note_names`: `name(60)` is `C4` or `Do4` (the octave as
   Cantus has always numbered it), sharps with `#` as before (`class`), a key or a chord's
   root with flats where the song's key spells them (`key_class`, `class_flat`), and
   `spelled` turns a letter-spelled name (`Eb3`, `C#m7`) into the user's. Every place that
   showed a name goes through it: the controllers' words, the inspector, the pitch editor, the
   EQ's note readouts, the key menus, the tuning window, the samples' keys and the units'
   readouts (Anulus, Fractus, Lapsus, Libra, Loquax, Multiplex, Nitor, Tonus; Analog, Bass,
   Chorda, the dancer, the electric piano, FM, the organ, the sampler, Tympanum). The piano
   roll's and the drum grid's are `roll`'s and `roll-views'` files (their call sites are
   listed in `docs/round45/looks.md`). What is written for programs keeps letters: a file's
   notes, `cantus_core::pitch_name`, the MCP's structured fields; the MCP's sentences name
   notes as the user does (`cantus_ai`'s `words::note`, published with the setting). The
   locale keys that named notes per language (`fx.tonus.key.*`, `nitor.note.*`) are no
   longer read: the language no longer decides it.
9. **Comprimo and Multiplex by section** (the same answers: the mock-ups' look by default,
   the original a setting). Comprimo's small knobs go a size up — the kit gains `KnobSize::Ml`,
   44 pt, between M and L (marked in `kit/knob.rs`, `cell.rs`, `knob_slate.rs`) — in the M
   columns they had; Dynamics keeps Comprimo's amber, Time is sea-green, Output blue.
   Multiplex's band row goes from S to M knobs in the columns it had (a window wide enough
   for M cells keeps them), ABOVE coral, BELOW sea-green, RESPONSE blue, KEY violet, from
   Multiplex's band colours, its captions in them at 4.5:1.

## Consequences

- Eight new choices, none in the project, none touching a sample; no golden moves.
- The kit gained `shell::calm_mask`, `with_quiet`, `queue_event` and `CALM_TITLE`: additive,
  marked; under Full the bar is drawn as before to the pixel.
- The insert row is one target busier (the knob), as FL's; under *Hidden* it is as before.
- A strip of a kit's pad now shows the kit's drum icon (it showed none unless chosen).
- The picker's faces were already made off the interface thread (round 42's warm-up, in a
  scratch application that never writes the user's files — `picker_snap`'s test); the setting
  only chooses whether the cards show them.

## What the tests hold

`owner_look_more` (defaults, a file from before, the flattened round trip); `mixer_head`
(OKLCH round trip; one lightness and chroma per theme, hue kept, greys grey; the 2.5× spread
gone); `mixer_mixknob` (100 % silent; the setting); `mixer_keys` (a free insert keyed, a bare
strip gets a ducker, the already-keyed and itself skipped); `device_chrome::calm_tests` (the ⋯
rows hold every hidden key; Full adds none); `tests/looks_e2e.rs` through `CantusApp::assemble`:
each setting clicked in Settings ▸ Appearance, stored and read back after a restart; the mix
knob dragged once is one undo step; both sidechain rows are one undo step each and undo
exactly; a strip shows its routed track's icon.
