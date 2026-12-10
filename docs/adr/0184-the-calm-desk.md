# ADR 0184 — The calm desk: tokens from the theme, the calm knob, track colour

**Status:** accepted for §1–§4 (round 48, `desk`, deliveries 1–2); the mixer itself (§5 on)
follows in deliveries 3–5 · **Date:** 2026-12-10 · **Schema:** none (a look is this
machine's) · **Builds on:** ADR 0024 (the kit), ADR 0111 (the themes), ADR 0175 (marks and
words), ADR 0177 (look choices) · **Serves:** BACKLOG §6o

> The design: `docs/round48/design/desk/` (the boards the owner approved on 2026-12-10),
> `docs/round48/design/desk-tokens.md`, `docs/round48/design/desk-audit.md` (the why).

## Context

Beside FL's, Cantus's desk lost on calm: a knob's light surround and white pointer read as a
hole with a tick, twenty times across; the rack drew another knob, its arc lit on every row;
every strip's body was one grey. The owner approved six boards in three looks (Slate Lapis
Calm, Intense, Paper). Cantus ships 29 presets and users make their own.

## Decision

### 1. The desk's tokens are derived, never written (`kit/desk_tokens.rs`)

Each of the 215 approved tokens is a formula of the theme's own tokens (mixes, and a contrast
floor where words or marks sit), so every theme has its desk. `desk_tokens::of(&tokens)`
keeps one `Desk` per theme's colours; `Desk::track(colour)` keeps one `Track` per track
colour: nothing is mixed per frame. A family's token in the design is `track` of that
family's hue; a user's own colour goes through the same formulas.

**Warm colours** (HSL hue 0–70°) go grey when mixed into a slate. Their bodies and keys are
instead the mean OKLab lightness and chroma of the cool families' for the same part, in the
warm colour's own angle, the chroma capped at Calm's on a dark theme. The board's rule names
the kit's amber; a user's red or yellow takes the same rule in its own hue.

**Selected** is the body's own colour lifted, with the highlight's outline and no tint of the
accent. Where a theme's selection tint is clear, the lift is the one 18 % of the accent gives.

### 2. The calm knob (`kit/knob_calm.rs`) is the sphere's third finish and the default

`KnobFinish::Calm`, on dark and light themes; Glow and Crisp, with their lines, stay choices.
Ø28 on wide strips, Ø20 on compact ones, in a socket on a plate. At rest one mark; off the
default two. The high-contrast pair and themes with raised keys keep the classic knob.

Under the hand it does not grow the 8 % the kit's other knobs do (round 44): the boards draw
it at one size, and a compact strip's socket would leave its plate.

A settings file from before round 48 wrote the old default by value. It opens on Calma when
its finish is that default, and keeps any other (`owner_look_desk::settle`).

### 3. The plain mini knob follows the desk's

`knob_calm::with_mini(ground, ..)` round a knob's `show` draws it plain while the desk's knobs
are calm: the rack's rows and the mixer's sends. With another finish or design they draw as
before.

### 4. «Track colour» is one setting (`TrackColour`: 0, 10, 18 %)

In `settings.json` (`look.desk.track_colour`), 10 % by default. `Desk::face` gives a strip's
or a header's body and inks at it; `Desk::key` a rack key's. **The rack uses it only there**:
its rows stay plain.

## Consequences

- A theme editor's change of a token moves the desk with it.
- The socket and the body's edge are form, under 3:1 by design (ADR 0175 §4); *Crisp* is there
  for who wants an edge at 3:1.
- An automated knob keeps its dot at six o'clock beside its violet (ADR 0109: never colour
  alone), on the mini knob too, where the board draws colour alone.

## What the tests hold

`tests/desk_tokens.rs`: the 215 approved values in the three looks, ±2 a channel; words at
4.5:1 and marks at 3:1 in every preset, for the families and a wheel of user colours; a
theme's desk made once. `tests/desk_calm_e2e.rs`: through `CantusApp::assemble`, the mixer
and the rack draw the calm knobs, follow the finish chosen, keep the classic knob in high
contrast, and the track colour survives a restart. `owner_look_desk`'s unit test: the old
settings file.
