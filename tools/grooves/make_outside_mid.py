"""Round 46, `grooves` (ADR 0178): a drum `.mid` written by another program — the `mido`
library (MIT), not Cantus's writer — for the test that reads a third-party file as a groove
(`crates/cantus-project/tests/midi_groove.rs`, its file `tests/outside/mido-drums.mid`). CLAUDE.md: formats are tested with bytes
from outside sources, never only against our own writer.

Usage (mido in its own venv, outside the repository):
    python -m venv <dir>/venv && <dir>/venv/Scripts/python -m pip install mido
    <dir>/venv/Scripts/python -I tools/grooves/make_outside_mid.py <out.mid>

The file: type 1, 96 ticks a quarter (not Cantus's 960), a tempo track (100 BPM, 4/4) and a
drum track on channel 10 with note-offs written as note-ons of velocity 0 (mido's running
status packs them): one bar — eighth hats (42), an open hat on the last "and" (46), the
kick on one, three and the "and" of three (36), the snare on two and four (38), the last
snare two ticks late (20 of Cantus's), and a triangle (81) no drum role knows.
"""
import sys

import mido


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(2)
    ppq = 96
    f = mido.MidiFile(type=1, ticks_per_beat=ppq)
    tempo = mido.MidiTrack()
    tempo.append(mido.MetaMessage("set_tempo", tempo=mido.bpm2tempo(100), time=0))
    tempo.append(mido.MetaMessage("time_signature", numerator=4, denominator=4, time=0))
    tempo.append(mido.MetaMessage("end_of_track", time=4 * ppq))
    f.tracks.append(tempo)
    hits = []
    for i in range(8):
        if i != 7:
            hits.append((i * ppq // 2, 42, 80 if i % 2 else 100))
    hits.append((7 * ppq // 2, 46, 90))
    for t in (0, 2 * ppq, 2 * ppq + ppq // 2):
        hits.append((t, 36, 110))
    hits.append((ppq, 38, 115))
    hits.append((3 * ppq + 2, 38, 118))
    hits.append((3 * ppq, 81, 60))
    events = []
    for t, k, v in hits:
        events.append((t, 1, mido.Message("note_on", channel=9, note=k, velocity=v)))
        events.append((t + ppq // 8, 0, mido.Message("note_on", channel=9, note=k, velocity=0)))
    events.sort(key=lambda e: (e[0], e[1]))
    drums = mido.MidiTrack()
    drums.append(mido.MetaMessage("track_name", name="Drums", time=0))
    now = 0
    for t, _, m in events:
        drums.append(m.copy(time=t - now))
        now = t
    drums.append(mido.MetaMessage("end_of_track", time=0))
    f.tracks.append(drums)
    f.save(sys.argv[1])
    print("written", sys.argv[1])


if __name__ == "__main__":
    main()
