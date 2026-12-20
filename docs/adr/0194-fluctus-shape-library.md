# ADR 0194 — Fluctus's shape library: the factory's shapes, the user's own as files, one command to choose

**Status:** accepted (round 51, `faces`) · **Date:** 2026-12-20 · **Schema:** none · **Extends:**
ADR 0055 (the modulation family: Fluctus's drawn curve), ADR 0190 (a composition of its own for
each unit), ADR 0101 (presets as data) · **Numbering:** written on `r51/faces` after the sax
branch's 0193; the integrator renumbers on a collision.

## Context

The owner approved Fluctus's face A «Editor con audio» (2026-12-19). Its polish (2026-12-19)
gave it a real **shape library** at the editor's side: *Factory | Mine*, the shapes in groups,
each a small display of its own, and *Save shape* at the foot. LFO Tool, ShaperBox and Kickstart
all have one; Fluctus had only presets, which also set the depth, the length and the output —
a shape is the curve alone.

## Decision

1. **A shape is the curve's points and nothing else**: `[x, y, tension, segment shape]` each
   (`cantus_core::fx::fluctus_shapes::ShapePoint`), at most the curve's sixteen. Choosing one
   leaves the depth, the length, the offset, the smoothing and the output as they are.
2. **The factory's shapes are data in the core** (`fluctus_shapes::FACTORY`): Pump, Pump soft
   (group *Pump*), Gate, Trance (*Gate*), Swell, Fade out, Stutter, Wave (*Motion*). Their names
   are locale keys (`fluctus.lib.*`), in both languages.
3. **Choosing a shape is one command** with an exact inverse: a `Command::Batch` labelled
   `cmd.fluctus_shape` that sets every field of the shape's points and takes every other point
   away (cleared to its default, or switched off where its default is used — the pump's two),
   so a sparse spec stays small (`shape_edits`, `shape_command`). One step of undo; the undo
   fuzz chooses factory shapes and wild ones (out of range, too many points) on Fluctus and on
   other kinds (`undo_invariants.rs`).
4. **The user's own shapes are files**, as presets and grooves are: `data_dir()/shapes/fluctus/
   <name>.shape`, JSON `{"name", "points"}`, read in the files' names' order (never the
   folder's listing order), a file that does not read left out and counted, every point made
   safe on reading (`sanitize`). **Saving one changes no project**, so it is no command and no
   step of undo (as saving a preset is not); it is written whole beside its place and moved in,
   so a crash never leaves half a shape. A name is never taken twice (`My shape 2`). Right-click
   on one of *Mine* takes its file away.
5. **The shape the curve is now is ringed** in the library: found by comparing the curve's
   points with each shape's (within 10⁻⁴), so nothing is stored to say which was chosen — a
   curve edited after choosing simply matches none.
6. **No model change**: no new field, no schema bump; old projects and old Fluctus specs read as
   before, and a project made with a shape loads in a Cantus without the library (it is only
   points).

## Consequences

- The library works in every theme and both faces' builds; *Classic* has no library (it keeps
  its presets).
- Sharing a shape is copying its file; a later round may offer import/export from the library.

## What the tests hold

- `fluctus_shapes::tests`: every factory shape fits, starts at the cycle's start, is in range and
  in order; a shape names every point field once and switches the default-used points off;
  wild points are made safe.
- `fluctus_library::tests`: a shape saved reads back in the files' names' order, unique names,
  a broken file counted, points made safe, deletion.
- The undo fuzz (`undo_invariants.rs`): a shape chosen and undone restores the project exactly.
- `fluctus_face_e2e.rs` (through `CantusApp::assemble`): choosing a factory tile sets the curve
  in one step of undo; *Save shape* writes a file and shows it under *Mine*; choosing it puts it
  back after the curve was changed.
