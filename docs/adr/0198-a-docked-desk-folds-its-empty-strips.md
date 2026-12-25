# ADR 0198 — A desk docked under the arrangement folds its empty strips until the user chooses

**Status:** accepted (round 51) · **Date:** 2026-12-21 · **Schema:** none (a setting, `settings.json`)
· **Extends:** ADR 0184 (the desk; *Empty strips*), round 39's lo-mixer (FL's next inserts)

**Succeeded in part by ADR 0199**: how wide a docked desk's strips are, and where its folded ones
show («+N» over the add key, in one 40-pt column).

*Numbered on the `r51/w-desk` branch; the integrator renumbers it if another branch took 0198.*

## Context

Round 48 gave the desk *Empty strips: Show / Fold* (Settings ▸ Appearance), Show by default, and
round 39 fills the desk's width with FL's next empty places, painted only. Docked under the
arrangement in Compact, that is a row of 38 empty strips across half the screen. The owner approved
board 1b «Calma que se lee» (`docs/round51/window/mezclador-compacto-*.png`) on 2026-12-21: docked,
the empty strips fold into «+N», and the user's choice is kept.

## Decision

1. **Docked** means the arrangement was drawn this egui pass or the last and the mixer is not
   floating (`mixer_desk::docked`), set on the desk before each refresh. It is not read from the
   dock's tree: a test's bare mixer and a maximised one are not docked.
2. **`DeskLook::empty_docked: Option<EmptyStrips>`**, `None` until the user chooses.
   `DeskLook::empties(docked)` is what the desk does: docked and never chosen, **Fold**; not docked,
   `empty_strips` as round 48 left it (Show by default).
3. **Folding docked also stops the next places** (round 39's ghosts) after the last strip: the desk
   ends with the fold's column and the add key — the board's 28-pt boxed key while docked.
   *(At integration, 2026-12-22.)* The right dock is not folded: its places (a new song's last
   three, kept for returns, FL's right-docked inserts) stay pinned at the desk's right edge,
   empty or not, because they are where a send goes — `click_paths` p07 routes a send to strip 14
   in two clicks, which folding them broke.
4. **Settings shows the choice the desk on screen follows** (the mixer publishes whether it is
   docked, `owner_look_desk::seen_docked`), and **a choice there sets both** `empty_strips` and
   `empty_docked`. So a user who sees the docked desk folded can pick *Show* and have it, and his
   choice holds docked and not.

## Consequences

- **A deliberate «Show» from rounds 48–50 cannot be told from the default:** the settings file of
  those rounds wrote `empty_strips: "Show"` by value either way, and has no `empty_docked`. Such a user
  sees the docked desk fold until he picks *Show* once more; then it stays.
- With the mixer as the whole central view, nothing changes from round 48.
- No schema change: it is this machine's setting, never the song's.

## What the tests hold

- `tests/desk_mixer_e2e.rs`, `docked_the_empty_strips_fold_until_the_user_chooses`: through
  `CantusApp::assemble`, the mixer on its own shows the last unused strip; docked under the
  arrangement it is folded and the fold's key is there; *Show* chosen in Settings ▸ Appearance sets
  `empty_docked` and the docked desk shows it.
- `tests/click_paths.rs`, `p07_route_a_send`: docked, a send reaches the right dock's strip 14
  in two clicks.
- `tests/mixer_desk.rs`, `the_desk_fills_its_width_with_the_next_empty_strips`: the bare mixer (not
  docked) still fills its width with the next places.
- `tests/slate_window_golden.rs`: the docked desk folds 11–13 into «+3 more» (re-blessed on purpose).
