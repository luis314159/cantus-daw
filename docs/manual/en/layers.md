# Layers: one track's notes on several instruments

*Cantus 0.1.0-beta.25 · [Leer en español](../es/layers.md) · back to the [manual](README.md)*

A track can play **another track's notes** with its own instrument. Write or play a part once
and hear it on a piano, strings and a pad together; change a note in the part and every layer
changes with it. It also works the other way round: let a plug-in that generates notes — an
arpeggiator, a sequencer — play one of Cantus's instruments.

## Add a layer

Right-click the track ▸ **Add a layer…** and choose an instrument. Cantus makes a track under it
that already takes its notes, with its own colour, level and mixer strip. It is one undo step.

To use a track you already have, select it and choose the part's track in the inspector, under
its instrument: **Notes from**. **This track** gives it its own notes again. A track that would
make a loop — it already takes its notes from this one — is greyed, and says from whom.

A blue note in the track's header names the track it takes its notes from. Click it to choose
another.

## What it takes

- **Takes** — where along the other track:
  - **Before its effects**: the notes as they are written or played in.
  - **After its effects**: what its instrument plays — an arpeggio's steps, a chord's notes.
  - **What its plug-in generates**: the notes a CLAP or VST3 plug-in on that track sends out.
    It is there when the track's instrument is a plug-in.
- **Transpose** — up to 48 semitones up or down. A note that leaves the keyboard is not played.

The notes of the other track **join** the track's own: you can add to a layer what only it
plays. They go through the layer's own note effects. The sustain pedal, the wheels, pressure
and per-note expression go with them.

## Mute, solo and the mixer

Mute silences an instrument, not its notes: **a muted track still feeds its layers**, so a track
can be there only to give the notes. Each layer has its own strip; to move them together, send
them to one bus.

## Make the notes its own

- **Record.** Arm the layer and record: it keeps the notes it hears, and then plays them alone.
  It is the way to keep what a plug-in generates, and what session clips play. Around a loop,
  each time round is a take with all its notes.
- **Write the notes it receives**, in the track's menu, does the same at once, without playing,
  for what plays in the arrangement.

Either way the track stops taking the other's notes, so no note sounds twice. Undo brings
everything back in one step.

## Good to know

- A MIDI file exported as played, and a DAWproject, carry the layer's notes written out.
- Freezing a layer freezes the notes it takes too: to edit the part, unfreeze the layer first.
- Bouncing a layer, or a strip with layers in it, writes the notes into them first.
- An audio track has no notes, and is not offered.
