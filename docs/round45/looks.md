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

## Tests

PENDING

## Verified only in emulation

- Everything visual was judged on CPU renders (`shoot_looks`), not on the real window.

## Left (owner only)

- His word on the Comprimo and Multiplex mock-ups (then they are built, each as a setting).
- His eye on every sheet, and on the real window: the beta-checklist's *Ronda 45 — looks*.
- Culmen's knob size (36 pt as built, or the mock-up's 40 as a new kit size).
