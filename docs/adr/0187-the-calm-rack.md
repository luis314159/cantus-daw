# ADR 0187 — The calm rack: rows, one playing column, lanes under a row

**Status:** accepted (round 48, `rack`) · **Date:** 2026-12-10 · **Schema:** none (a look is this
machine's) · **Builds on:** ADR 0011 (the rack), ADR 0117 (a pad's own mixer track), ADR 0175
(marks and words), ADR 0184 (the calm desk) · **Serves:** BACKLOG §6o

> The design: `docs/round48/design/desk/6v2-rack-{calm,night,paper}.png`, approved by the owner on
> 2026-12-10, ideas RA1–RA6, RB3 and RB1 (velocity and release only).

## Context

Beside FL's, Cantus's rack was busy at rest: two knobs with a lit arc, a selector, a number and a
boxed key on every row; a key's colour in three places; the playing step an outline on every row;
and a step that said on or off when the note under it has a velocity and, since ADR 0170, a drum
technique. A melodic channel showed sixteen empty caps for a part that is not on the root.

## Decision

### 1. One rack, two faces

The layout, the hit test and the commands of `views/channel_rack.rs` serve both looks; only the
painters part. `look.rack.rows` is *Calm* (the default) or *Classic* (round 39's, byte for byte),
in `settings.json`: a machine's, not a song's. A file from before opens on Calm.

### 2. A row (`channel_rack_rows.rs`)

LED, the two plain mini knobs, the number and the key stand in one column for channels, kits and
pads; a pad's key is indented by a tree line. The rows stay plain; the **key alone** takes «Track
colour» (`Desk::key_at`, one function, so the rows could be tinted later from one place).

A **chosen** row is its ground lifted past the hover's, its key lifted and outlined 1 pt in the
highlight. The key's face is no lighter than its words can be read on (4.5:1), whatever the hue. The board's blue tint is not built: the owner's later rule is that a chosen thing lifts
its own colour.

A folded **kit** shows its pads' hits merged, each as tall as its velocity, and «2 of 8»: the pads
that play in this pattern. A **melodic** channel's notes are a mini roll in the arrangement clip's
note ink, as soon as one of them is not on the root; Alt+click on it shows the root's steps
instead, until the next Alt+click. No step is edited where no step is seen.

### 3. A step (`channel_rack_calm.rs`)

- **Velocity is the fill**, from the foot up, over a pale ghost of the cap: linear, 1 to 127.
- **Flam, drag, ruff and roll** are read from `Note::tech` and drawn on the cap. Nothing writes
  them from here.
- **Beats are bands** under the caps, from the tempo map's own beats, so 6/8 and 3/4 band right.
- **One playing column**: a tick at the foot of the head and a band down the rows. Stopped, the
  tick alone.
- **The colour of the steps** is the accent (default) or the channel's (`look.rack.steps`).

### 4. Lanes (`channel_rack_lane.rs`)

An arrow on a row, under the hand, opens a lane under it; several may be open at once. A lane is
of one kind: **velocity** or **release** (`Note::off_velocity`). Dragging across draws, one undo
step a stroke; a right click gives the default back. Which lanes are open is the window's, not the
song's.

### 5. The head (`channel_rack_head.rs`)

Label and value, and it wraps rather than cut. The Swing knob *is* the pattern's groove: a built-in
swing's amount, or a pool groove's timing. It is not a second swing over the groove.

### 6. Longer patterns

The grid scrolls; the bar, a fade at the edge and (past one bar) a strip of bar numbers say so.

## Consequences

- The FL selector mark is not drawn; its place between key and steps still takes the click.
- What the board draws and the engine cannot do yet (probability, ratchets, shift) is left out
  whole: no greyed control, no badge.
- *Calm* fits as many whole bars to the window as stand at the board's step or wider; its scroll
  bars show where there is more to see, or under the pointer.
- A pad's number shows when the pad has a mixer track of its own, or under the hand.

## What the tests hold

`tests/rack_tokens.rs`: keys, steps, previews, lane and words on their grounds in every preset; a
chosen key lighter than a hovered one; a chosen row not blue. `tests/rack_look.rs`: through
`CantusApp::assemble`, both looks, steps, kits, previews, lanes, head, scrolling, words in both
languages, colours on screen, rudiments. `tests/rack_foot_e2e.rs` holds the classic rows.
