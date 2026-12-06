"""r45:roll — the guitar's and the violin's techniques measured beside recordings (ADR 0171).

    $CANTUS_PY -I tools/roll/measure.py <renders dir> <refs dir> [out.md]

<renders dir> is what `tools/roll/listen.sh` wrote; <refs dir> is `$CANTUS_REFS/roll`
(`SOURCES.md` there lists each recording and its licence). For each technique the same
features are measured on our note and on a recording, each against the plain note it changes
(so the instruments' own colour cancels out):

- decay: dB lost from the first 50 ms to 0.4-0.5 s (a palm mute and a dead note lose more);
- brightness: the energy share of the first difference over the first 100 ms (darker: lower);
- clarity: the normalised autocorrelation at the note's period over the first 30 ms (a dead
  note's click: low).

Prints a Markdown table (and writes it to out.md when given). Needs numpy and soundfile
(libsndfile >= 1.1 reads MP3); `requirements.txt` of tools/sound-refs pins them.
"""

import sys
from pathlib import Path

import numpy as np
import soundfile as sf


def load(path):
    x, sr = sf.read(str(path), always_2d=True)
    return x.mean(axis=1).astype(np.float64), sr


def onset(x, sr):
    """The first sample over 5 % of the peak."""
    peak = np.max(np.abs(x)) or 1.0
    idx = np.argmax(np.abs(x) > 0.05 * peak)
    return x[idx:]


def rms(x):
    return float(np.sqrt(np.mean(x * x))) if len(x) else 0.0


def db(v):
    return 20.0 * np.log10(max(v, 1e-12))


def feats(x, sr, hz=None):
    x = onset(x, sr)
    a, b = int(0.05 * sr), (int(0.4 * sr), int(0.5 * sr))
    decay = db(rms(x[b[0]:b[1]])) - db(rms(x[:a]))
    head = x[: int(0.1 * sr)]
    d = np.diff(head)
    bright = float(np.sum(d * d) / max(np.sum(head * head), 1e-20))
    clar = None
    if hz:
        lag = int(round(sr / hz))
        w = x[: int(0.03 * sr) + lag]
        u, v = w[:-lag], w[lag:]
        clar = float(np.sum(u * v) / max(np.sqrt(np.sum(u * u) * np.sum(v * v)), 1e-30))
    return decay, bright, clar


def split_render(path, sr_expect=48_000):
    """Our renders: the plain note at 0-1.5 s, the technique at 2-3.5 s (60 BPM)."""
    x, sr = load(path)
    return x[: int(1.6 * sr)], x[int(2.0 * sr) : int(3.6 * sr)], sr


def main():
    renders, refs = Path(sys.argv[1]), Path(sys.argv[2])
    out = Path(sys.argv[3]) if len(sys.argv) > 3 else None
    g = refs / "guitar"
    rows = []
    # (technique, our render, reference plain, reference technique, fundamental Hz)
    cases = [
        ("palm mute", "guitar-palm-mute.wav", g / "fs56127_strat_G_note.mp3", g / "fs56128_strat_G_note_mute.mp3", 110.0),
        ("dead note", "guitar-dead-note.wav", g / "fs8403_nylon_G3_open_pluck.mp3", g / "fs8594_nylon_strum_mute_down.mp3", 110.0),
        ("harmonic", "guitar-harmonic.wav", g / "fs8394_nylon_E4_open_pluck.mp3", g / "fs8392_nylon_E1st_12th_harmonic.mp3", 329.6),
        # The violin: one player's G4 arco and G4 harmonic, one session (Poppy Crum, CC0).
        ("violin harmonic", "violin-harmonic.wav", refs / "violin" / "fs10659_poppy_G4_arco_pp_norm.mp3", refs / "violin" / "fs10658_poppy_G4_harmonic.mp3", 880.0),
    ]
    for name, ours, rp, rt, hz in cases:
        plain, techn, sr = split_render(renders / ours)
        o_p, o_t = feats(plain, sr, hz), feats(techn, sr, hz)
        xp, srp = load(rp)
        xt, srt = load(rt)
        r_p, r_t = feats(xp, srp, None), feats(xt, srt, None)
        rb = r_t[1] / r_p[1]
        if name == "harmonic":
            # The recorded 12th-fret harmonic sounds an octave over its open note; the first
            # difference's energy grows with the square of the pitch, so the octave is 4x.
            rb /= 4.0
        rows.append((name, o_t[0] - o_p[0], r_t[0] - r_p[0], o_t[1] / o_p[1], rb, o_t[2], o_p[2]))
    lines = [
        "| technique | decay vs plain, ours (dB) | recording (dB) | brightness vs plain, ours | recording | clarity ours (technique / plain) |",
        "|---|---|---|---|---|---|",
    ]
    for name, od, rd, ob, rb, ct, cp in rows:
        clar = f"{ct:.2f} / {cp:.2f}" if ct is not None else "-"
        lines.append(f"| {name} | {od:+.1f} | {rd:+.1f} | {ob:.2f} | {rb:.2f} | {clar} |")
    text = "\n".join(lines)
    print(text)
    if out:
        out.write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
