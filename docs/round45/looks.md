# Round 45 — `looks`: the owner's FL answers, each a setting with the original kept

Builder `looks` (cantus-96's round 45; worktree `C:\projects\daw-r45\looks`, branch
`r45/looks` from `r45/contract`). The owner's answers are `docs/round45/fl-answers.md`; the
decisions are **ADR 0177**. No schema change (every choice is this machine's, `settings.json`'s
`look` object, flattened); no `DSP_VERSION`; no golden moves.

## What was built

| # | The owner's item | Setting (default first) | Where |
|---|---|---|---|
| 2 | Dry/wet knob on each insert row | *Mix knob on inserts*: Shown · Hidden | `views/mixer_mixknob.rs`; the inspector's rows (`inspector_channel.rs`, marked) and the insert panel (`mixer_inserts.rs`) |
| 3 | Strip headers of equal weight | *Strip heads*: Equal weight · Number band · Classic | `views/mixer_head.rs`, `mixer_strip.rs` |
| 5 | Culmen's knobs, a colour per section | *Culmen's knobs*: By section · Original row | `views/fx/maximizer_cards.rs` |
| 6 | Nitor's one knob as the hero | *Nitor's knob*: Large · Original dial | `views/fx/nitor_hero.rs`, `nitor.rs` |
| 7 | Each unit's face on its picker card | *Device picker cards*: The unit's face · A drawing per kind | `views/picker_grid.rs` (`subject`) |
| 8 | A calmer device title bar | *Device title bar*: Calm · Full | `kit/shell.rs` (marked), `views/device_chrome.rs`, the ⋯ menus of `views/fx/frame.rs` and `views/inst/frame.rs` (marked) |
| 9 | Sidechain from the selection | — (two rows of the strip's menu) | `views/mixer_keys.rs`, `mixer_menu.rs` |
| — | The arrangement's icons on the strips | *Strip icons*: The track's icon · Only a chosen icon | `views/mixer_desk.rs`, `mixer_strip.rs`, `mixer_head.rs` |
| — | Settings ▸ Appearance: what each changes, a live preview | every look row | `views/appearance_preview.rs`, `appearance_shows.rs`, `owner_look.rs`'s `choice`, `workspace_settings.rs` (faces, cables, fader, knobs; marked) |

Details and the rules (the strips' icons for no track or several, what a key lands on, what
Calm hides and what it keeps) are in ADR 0177.

**Seven notes for the integrator**

1. **`owner_look.rs` and polish's commit 6d0222ef3.** Polish adds `TagPlace::Beside`, `LightRing`
   and two rows to `settings_section`. Mine adds one flattened field at the top of
   `LookSettings`, routes `choice()` through the previews and deletes `CHOICE_W` and the
   `segmented` import (no row uses them now). Merging: keep both; polish's two rows already have
   their tiles here — `appearance_preview::painter_for` draws `owner_look.tags` by index (2 =
   *Beside the graph*) and `owner_look.ring` (0 glow, 1 crisp, the same recipe as polish's
   `ring_glow`); their what-lines are in `areas/looks.*` (`owner_look.tags.what`,
   `owner_look.ring.what`).
2. **Kit lines** (polish owns `kit/**`): `kit/shell.rs` only, all marked `r45:looks` and
   additive: `CALM_TITLE`, `QUIET`/`quiet`/`with_quiet`, `calm_mask`, `queue_event`, the mask at
   the end of `header_rects`, the quiet flag set around the header in `Shell::show`, and the size
   key drawn only when it is laid out. Under *Full* the bar is drawn as before.
3. **Other builders' files touched, marked:** `views/inspector_channel.rs` (the knob in the
   insert row), `views/fx/frame.rs` and `views/inst/frame.rs` (the Calm rows in ⋯, the size menu
   opened under ⋯ when its key is hidden), `views/workspace_settings.rs` (four rows as previews),
   `views/fx/nitor_corona.rs` (`voices` made `pub(crate)`), `views/fx/maximizer.rs` (one
   `pub use`). `i18n.rs`: the `areas/looks.*` lines.
4. **Strings** are all in the new area `areas/looks.{en,es}.txt` (no existing area's words changed).
5. **Culmen at 36 pt, not 40.** The approved mock-up drew 40 pt; the kit's sizes are 28 (S) and
   36 (M). 36 keeps the kit's geometry (the LED ring's beads, the hit area, the pill); a 40-pt
   size would be a new `KnobSize` through the kit. The owner judges it on the picture.
6. **The picker's faces were already made off the interface thread** (round 42's warm-up, in a
   scratch application — `picker_snap`'s `a_thumbnails_scratch_app_never_writes_the_users_files`
   holds that it never writes the user's files). The review renders the FL study used showed the
   drawings because those shots did not give the pictures time; `shoot_looks picker-fx` does.
   Tonsor has its picture like every other unit.
7. **`shoot_looks`** (new example) shoots each look under each choice; `tools/looks/mock_units.py`
   draws Comprimo's and Multiplex's mock-ups (`docs/DEVELOPING.md` §4).

## Round 45's second answers (built after the owner's word, `owner-answers-2.md`)

- **Comprimo by section** and **Multiplex by section**, the new look by default, the original a
  setting (*Comprimo's knobs*, *Multiplex's knobs*), each with its preview in Appearance.
  Comprimo's small knobs use the kit's new `KnobSize::Ml` (44 pt) in their M columns;
  Multiplex's go from S to M in their S columns (`controls::Cell::exact_width`).
- **Note names** (*C D E…* default, *Do Re Mi…*): `cantus_ui::note_names` (ADR 0177 §8), its
  preview (an octave from middle C named both ways), every call site outside roll's and
  roll-views' files swapped. The units' swaps are one commit, *note names: the units' call
  sites* (`6e0443ed8`), every changed line marked `r45:looks`.

**For `roll` and `roll-views`** (their files; they make the swap):

| File (as on `r45/roll`, `r45/roll-views`) | Line | Today | Make it |
|---|---|---|---|
| `views/piano_roll.rs` | 25 | `use cantus_core::{pitch_name, …}` | drop `pitch_name`; `use crate::note_names::name as pitch_name;` (or call `crate::note_names::name`) |
| `views/piano_roll.rs` | 249, 301, 306 | `pitch_name(…)` (the keys' and lanes' names) | `crate::note_names::name(…)` |
| `views/piano_roll.rs` | 344 | `NAMES.get_or_init(… pitch_name …)` — 128 names cached once | cache per system: two tables, chosen by `crate::note_names::current()` (else the keys never change) |
| `views/piano_roll.rs` | 1520, 1524–1525 | `crate::controllers::note_name` | nothing: it already goes through `note_names` |
| `views/piano_roll_scale.rs` | 13, 34 | `pitch_name` (the scale's notes) | `crate::note_names::name` |
| `views/piano_roll_scale.rs` | 174 | `notefx_ui::key_name` | nothing: already through `note_names` |
| `views/drum_grid.rs` (roll-views) | 101 | `cantus_core::pitch_name(key)` (an unnamed pad's name) | `crate::note_names::name(key)` |

Any text cached by a value (`sh.fmt.get(key, stamp, …)`) must put `note_names::solfege()` in
its stamp, as the inspector's pitch range now does. The score and the tablature name no pitch
(fret numbers, the staff); nothing to change there. `tests/note_names_e2e.rs`'s
`the_piano_rolls_keys_say_do4` is `#[ignore]` until roll's swap lands: the integrator lifts it.

## For the owner (pictures in `docs/round45/looks/`)

Each sheet puts the choices side by side (Night, 125 %, cut from `shoot_looks`):
`heads.png`, `strip-icons.png`, `insert-mix.png`, `title-bar.png`, `culmen.png`, `nitor.png`,
`picker-cards.png`, `settings-appearance.png`. All are built as settings with his pick as the
default; the questions are only about what he sees.

**Mock-ups waiting for his word before anything is built:**

- `comprimo-knobs.png` — Comprimo's Dynamics, Time and Output knobs a size up, each panel's
  arcs in its own colour (Dynamics its amber, Time sea-green, Output blue), the big Threshold
  as it is. *¿Lo construimos así en Comprimo (configurable, con el diseño original como
  opción), o prefieres otros colores o dejarlo como está?*
- `multiplex-knobs.png` — Multiplex's band card like Culmen's: ABOVE coral, BELOW sea-green,
  RESPONSE blue, KEY violet, from Multiplex's own band colours. *¿Lo construimos así en
  Multiplex (configurable, con el original como opción)?*
- `strip-icons.png` — the rule for the strips' icons (built, as a setting; his look decides
  it): *¿Te gusta que cada canal muestre el icono de su pista (el que elegiste, o el de su
  tipo, como en el arreglo), sin icono en buses y retornos, y el de la primera pista cuando
  varias suenan en el mismo canal?*
- `culmen.png` — *Culmen quedó con perillas de 36 pt (la talla M del kit) en sus columnas de
  siempre, no 40: ¿así está bien, o quieres el tamaño exacto del boceto?*

## Measured

- **The strips' icons on the glyph's body, every shipped theme (29), 100 % and 125 %**
  (`tools/looks/icon_contrast.sh`: each head's icon rectangle as drawn, ground and ink through
  `tools/polish/contrast.py`): the lowest in each theme is between **3.00:1** (Graphite, Blue
  Hour, Daylight, Ink & Gold, Parchment, Violet) and **3.07:1** (Slate Lapis Night) — every icon
  at the 3:1 floor or above. The type icons are held at 3:1 on what they sit on by
  construction (`mixer_strip::head_icon`), so the floor is where they land.
- **Equal weight**: every user colour at one OKLCH lightness and chroma in every theme
  (`mixer_head` tests); Percussion's red and Hats' ochre, 2.5× apart in chroma before, now
  within 1.15×.
- The head's words keep 4.5:1 on any head (`on_tile`, as before); under *Number band* the name
  is on the strip's ground in ink 1.

## Tests

Windows, `RUSTFLAGS=-D warnings`; clippy `-p cantus-ui --all-targets` clean.

- `cantus-ui --lib`: **696 passed**, 0 failed (new: `owner_look_more` 3, `mixer_head` 3,
  `mixer_mixknob` 2, `mixer_keys` 2, `device_chrome::calm_tests` 1).
- `tests/looks_e2e.rs` (new, through `CantusApp::assemble` on the demo song): **4 passed** —
  every round-45 look chosen by a click on its preview's name and found again after a
  restart; the inspector's mix knob dragged once sets the slot's mix to 0.6 and is one undo
  step, undone exactly; both sidechain rows from the strip's menu (right-click on the head)
  key what they say in one undo step each, undone exactly; a strip shows its routed track's
  type icon, none under *Only a chosen icon*.
- Related binaries run together (19 with the lib): 855 passed after the fixes below —
  `owner_look_e2e`, `appearance_settings_e2e`, `appearance_look`, `mixer_icon_e2e`, `device_ux`,
  `picker`, `picker_warm`, `fx_maximizer`, `fx_frame`, `inst_frame`, `nitor_e2e`,
  `slate_window_golden`, `mixer_desk`, `mixer_routing`, `inspector`, `inserts_copy_e2e`,
  `settings_scroll`, and in an earlier batch `mixer39_e2e`, `mixer_menu_sheet`, `mixer_targets`,
  `inspector_ids_e2e`, `inst_shell`, `picker_context_e2e`, `picker_header_fits`, `slate_e2e`,
  `slate_budget`, `frame_budget`, `boot_shell`, `device_drops_e2e`.
- **Tests changed on purpose** (the behaviour they held changed by the owner's answers):
  `device_ux` presses a window's keys with the pointer on the bar (Calm hides them at rest);
  `mixer_icon_e2e` expects the type's icon before one is chosen and after the undo;
  `appearance_settings_e2e` clicks a row's preview tiles (and wheels a row near the page's
  foot into view); `slate_window_golden` re-blessed (the note in its header: heads, type
  icons, the insert knob; the diffs' bounding boxes are the docked mixer and the inspector).
- No new `Command` (the sidechain rows are one `Command::Batch` of existing commands; the
  undo fuzz's batch arm holds them), no schema, no `DSP_VERSION`, no other golden.
- **After the second answers** (Comprimo, Multiplex, Note names): clippy `-p cantus-ui -p
  cantus-ai --all-targets` clean; 35 binaries, **951 passed, 0 failed** — the lib (with
  `note_names`' 3 tests), `cantus-ai`'s lib (its `words::note` test), `note_names_e2e`
  (1 passed, the roll's-keys test ignored until roll's swap), `looks_e2e`,
  `appearance_settings_e2e`, `owner_look_e2e`, `slate_window_golden`, `fx_compressor`,
  `fx_multiband`, `fx_anulus`, `fx_lapsus`, `fx_tonus`, `fractus_e2e`, `lapsus_e2e`, `libra_e2e`,
  `loquax_e2e`, `inst_analog`, `inst_bass`, `inst_epiano`, `inst_organ`, `inst_sampler`,
  `controllers`, `inspector`, `kit_gallery`, `kit_parts`, `kit_lint`, `pitch_editor`,
  `notefx_flows`, `tuning_face_e2e`, `tuning_whole`, `tuning_fixes`, `fx_frame`, `inst_frame`,
  `fx_maximizer`, `nitor_e2e`.
- **Not run here** (the integrator's): the whole workspace suite and the WSL check.

## Verified only in emulation

- Everything visual was judged on CPU renders (`shoot_looks`), not on the real window.

## Left (owner only)

- His word on the Comprimo and Multiplex mock-ups (then they are built, each as a setting).
- His eye on every sheet, and on the real window: the beta-checklist's *Ronda 45 — looks*.
- Culmen's knob size (36 pt as built, or the mock-up's 40 as a new kit size).
