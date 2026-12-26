"""chorale83.py (round 34, item 4): a ChoraleBricks alto line to a note list for the engine's
`halitus_phrase` example, and the same stretch of the real take beside it.

ChoraleBricks (Stefan Balke, Axel Berndt, Meinard Mueller, International Audio Laboratories Erlangen,
TISMIR 8(1), 2025, DOI 10.5334/tismir.252; Zenodo 10.5281/zenodo.20849469), CC BY 4.0. Credit line for
anything made from it: "ChoraleBricks, Balke, Berndt & Mueller (AudioLabs Erlangen), CC BY 4.0".

The notes CSV (`start_sec;end_sec;dur_sec;pitch;...;pitch_dev_cents;midi_velocity`): `pitch` is the
sounding MIDI note (01_as G4 reads 396.6 Hz in its f0 CSV, 392 Hz + 20 c), `pitch_dev_cents` the player's
offset from A 440. The annotations leave 5-60 ms between notes the player joins; the line is marked a
legato chorale line. So the converter's one rule, declared, not tuned on the model:
  - a note followed by a DIFFERENT pitch within GAP_SLUR s is held 20 ms into the next (the engine slurs
    a note that starts before the last one ends);
  - a note followed by the SAME pitch, or after a longer gap (a breath), is tongued as written.
Every note plays at mf (velocity 64/127): the takes carry no dynamic marking and the velocity column is
100 throughout. The take's tuning: the median of `pitch_dev_cents`, passed to the engine as `fine`.

    chorale83.py survey
    chorale83.py make <song> <01|02> <first note> <last note> <out dir>

`survey` lists each alto track's phrases (runs between gaps of >= GAP_BREATH s) of 10-15 s.
`make` writes notes.txt (the engine's input), real.wav (the take's stretch, 0.3 s before the first note
to 1.0 s after the last, its own sample rate), and meta.json (fine cents, the rule's counts, the credit).

    chorale83.py render <out dir> <seed> [exe]
    chorale83.py measure <out dir> <render.wav>

`render` plays notes.txt on the engine (`halitus_phrase`, alto, the take's `fine`), after
`port/engine_stamp.py` has checked the binary was built from this tree. `measure` compares the render
with real.wav note by note (the same estimator on both, on each note's middle half): the pitch against
the note (cents), the level against the line's own mean (dB), and the long-term spectrum in third
octaves 100 Hz - 8 kHz (each re its own total). The take is a studio room with a microphone; the
model is dry: the spectrum's top and the notes' tails carry the room, not the instrument.
"""
import csv
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path("F:/projects/cantus-refs/winds/chorale-bricks/01_AudioAndAnnotations")
GAP_SLUR = 0.10      # s: under this, a change of pitch is a slur
GAP_BREATH = 0.25    # s: at or over this, a phrase boundary (a breath)
VEL = 64.0 / 127.0   # mf in `dyn_of_velocity`
LEAD = 0.3           # s of the take before the first note; the engine's list starts there too
CREDIT = "ChoraleBricks, Balke, Berndt & Mueller (AudioLabs Erlangen), CC BY 4.0"


def notes(song, part):
    with open(ROOT / song / "annotations" / f"{part}_as_notes.csv", encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter=";"))
    return [(float(r["start_sec"]), float(r["end_sec"]), int(r["pitch"]), float(r["pitch_dev_cents"]))
            for r in rows]


def phrases(ns):
    """Runs of note indices between breaths (gaps >= GAP_BREATH)."""
    out, s = [], 0
    for i in range(1, len(ns) + 1):
        if i == len(ns) or ns[i][0] - ns[i - 1][1] >= GAP_BREATH:
            out.append((s, i - 1))
            s = i
    return out


def survey():
    for song in sorted(p.name for p in ROOT.iterdir() if p.is_dir()):
        for part in ("01", "02"):
            if not (ROOT / song / "annotations" / f"{part}_as_notes.csv").exists():
                continue
            ns = notes(song, part)
            ph = phrases(ns)
            # joined runs of whole phrases, 10-15 s
            for a in range(len(ph)):
                for b in range(a, len(ph)):
                    i0, i1 = ph[a][0], ph[b][1]
                    dur = ns[i1][1] - ns[i0][0]
                    if 10.0 <= dur <= 15.0:
                        ms = [n[2] for n in ns[i0:i1 + 1]]
                        print(f"{song:40s} {part} notes {i0:3d}-{i1:3d} ({i1 - i0 + 1:2d}) {dur:5.1f} s "
                              f"MIDI {min(ms)}-{max(ms)} phrases {b - a + 1}")


def make(song, part, i0, i1, out):
    ns = notes(song, part)[i0:i1 + 1]
    t0 = ns[0][0] - LEAD
    lines, slurs, tongued = [], 0, 0
    for k, (on, off, midi, _) in enumerate(ns):
        if k + 1 < len(ns):
            nxt = ns[k + 1]
            if nxt[2] != midi and nxt[0] - off < GAP_SLUR:
                off = nxt[0] + 0.020
                slurs += 1
            else:
                tongued += 1
        lines.append(f"{on - t0:.3f} {off - t0:.3f} {midi} {VEL:.4f}")
    fine = float(np.median([n[3] for n in ns]))
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "notes.txt").write_text(
        f"# {song} {part}_as notes {i0}-{i1}; {CREDIT}\n" + "\n".join(lines) + "\n", encoding="utf-8")
    x, sr = sf.read(ROOT / song / "tracks" / f"{part}_as.wav", dtype="float32")
    a, b = int(round(t0 * sr)), int(min(ns[-1][1] + 1.0, len(x) / sr) * sr)
    # the same time base as notes.txt: silence before the take's start when the lead reaches past it
    y = np.concatenate([np.zeros(max(-a, 0), x.dtype), x[max(a, 0):b]])
    sf.write(out / "real.wav", y, sr, subtype="FLOAT")
    meta = dict(song=song, part=part, notes=[i0, i1], seconds=round(ns[-1][1] - ns[0][0], 2),
                midi=[min(n[2] for n in ns), max(n[2] for n in ns)], fine_cents=round(fine, 1),
                slurred=slurs, tongued=tongued, velocity=round(VEL, 4), credit=CREDIT,
                rule=f"slur if the next pitch differs and the gap < {GAP_SLUR} s; breath gap >= {GAP_BREATH} s")
    (out / "meta.json").write_text(json.dumps(meta, indent=1), encoding="utf-8")
    print(json.dumps(meta))


EXE = Path("C:/projects/daw-r51-targets-sax-c/release/examples/halitus_phrase.exe")


def render(out, seed, exe=EXE):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "port"))
    import engine_stamp  # noqa: E402
    stamp = engine_stamp.check(exe)
    out = Path(out)
    meta = json.loads((out / "meta.json").read_text(encoding="utf-8"))
    wav = out / f"engine-seed{seed}.wav"
    r = subprocess.run([str(exe), "alto", str(out / "notes.txt"), str(wav), "1.5", str(seed),
                        str(meta["fine_cents"])], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    if r.returncode != 0:
        raise SystemExit(r.stderr)
    (out / f"engine-seed{seed}.stamp").write_text(stamp + "\n", encoding="utf-8")
    print(stamp)
    print("wrote", wav)


def f0_frames(x, sr, f_want):
    """Frame-wise pitch (Hz) near f_want: the normalised autocorrelation's best lag within +-3
    semitones of the note (so neither estimator can jump an octave), 40 ms frames, 10 ms hop."""
    n, hop = int(0.04 * sr), int(0.01 * sr)
    lo, hi = int(sr / (f_want * 2 ** (3 / 12))), int(sr / (f_want * 2 ** (-3 / 12))) + 1
    out = []
    for a in range(0, len(x) - n - hi + 1, hop):
        s = x[a:a + n + hi] - np.mean(x[a:a + n + hi])
        e0 = np.dot(s[:n], s[:n])
        if e0 <= 0:
            continue
        r = np.array([np.dot(s[:n], s[k:k + n]) / np.sqrt(e0 * np.dot(s[k:k + n], s[k:k + n]) + 1e-30)
                      for k in range(lo, hi + 1)])
        k = int(np.argmax(r))
        if 0 < k < len(r) - 1 and r[k] > 0.8:
            d = 0.5 * (r[k - 1] - r[k + 1]) / (r[k - 1] - 2 * r[k] + r[k + 1])
            out.append(sr / (lo + k + d))
    return np.array(out)


def third_octaves(x, sr):
    f = np.fft.rfftfreq(8192, 1 / sr)
    p = np.zeros(len(f))
    w = np.hanning(8192)
    for a in range(0, len(x) - 8192, 4096):
        p += np.abs(np.fft.rfft(x[a:a + 8192] * w)) ** 2
    cs = [100 * 2 ** (k / 3) for k in range(0, 19)]          # 100 Hz .. 6.3 kHz centres
    b = np.array([p[(f >= c * 2 ** (-1 / 6)) & (f < c * 2 ** (1 / 6))].sum() for c in cs])
    return cs, 10 * np.log10(b / b.sum() + 1e-30)


def measure(out, name):
    out = Path(out)
    rows = [l.split() for l in (out / "notes.txt").read_text(encoding="utf-8").splitlines()
            if l and not l.startswith("#")]
    meta = json.loads((out / "meta.json").read_text(encoding="utf-8"))
    real, sr_r = sf.read(out / "real.wav", dtype="float64")
    eng, sr_e = sf.read(out / name, dtype="float64")
    src = notes(meta["song"], meta["part"])[meta["notes"][0]:meta["notes"][1] + 1]
    lines, per = [], []
    for (on, off, midi, _), (ron, roff, _, _) in zip(rows, src):
        on, off, midi = float(on), float(off), int(midi)
        off_written = on + (roff - ron)                     # the note as written, not the slur's overlap
        a, b = on + 0.25 * (off_written - on), on + 0.75 * (off_written - on)
        f_want = 440 * 2 ** ((midi - 69) / 12) * 2 ** (meta["fine_cents"] / 1200)
        row = {"on": round(on, 2), "midi": midi}
        for tag, x, sr in (("real", real, sr_r), ("eng", eng, sr_e)):
            seg = x[int(a * sr):int(b * sr)]
            f = f0_frames(x[int((a - 0.02) * sr):int((b + 0.03) * sr)], sr, f_want)   # frames centred in the middle half
            row[f"{tag}_c"] = float(np.median(1200 * np.log2(f / f_want))) if len(f) else np.nan
            row[f"{tag}_db"] = float(10 * np.log10(np.mean(seg ** 2) + 1e-30))
        per.append(row)
    for tag in ("real", "eng"):
        m = np.mean([r[f"{tag}_db"] for r in per])
        for r in per:
            r[f"{tag}_db"] -= m
    lines.append(f"{name} against real.wav ({meta['song']} {meta['part']}_as notes {meta['notes']}); "
                 f"pitch re the note at the take's fine {meta['fine_cents']:+.1f} c; level re the line's mean")
    lines.append("  on s   MIDI   real c   eng c  | real dB  eng dB  diff")
    for r in per:
        lines.append(f"  {r['on']:5.2f}  {r['midi']:4d}  {r['real_c']:+7.1f} {r['eng_c']:+7.1f}  | "
                     f"{r['real_db']:+6.1f}  {r['eng_db']:+6.1f}  {r['eng_db'] - r['real_db']:+5.1f}")
    rc = np.array([r["real_c"] for r in per])
    ec = np.array([r["eng_c"] for r in per])
    rd = np.array([r["real_db"] for r in per])
    ed = np.array([r["eng_db"] for r in per])
    ok = np.isfinite(rc) & np.isfinite(ec)
    lines.append(f"pitch: median |c| real {np.nanmedian(np.abs(rc)):.1f}, engine {np.nanmedian(np.abs(ec)):.1f}; "
                 f"engine max |c| {np.nanmax(np.abs(ec)):.1f}; engine - real median {np.median(ec[ok] - rc[ok]):+.1f} c, "
                 f"rms {np.sqrt(np.mean((ec[ok] - rc[ok]) ** 2)):.1f} c")
    lines.append(f"level shape: rms diff {np.sqrt(np.mean((ed - rd) ** 2)):.1f} dB, max {np.max(np.abs(ed - rd)):.1f} dB, "
                 f"correlation {np.corrcoef(rd, ed)[0, 1]:+.2f}; spread real {np.ptp(rd):.1f} dB, engine {np.ptp(ed):.1f} dB")
    cs, lr = third_octaves(real, sr_r)
    _, le = third_octaves(eng, sr_e)
    lines.append("long-term spectrum, engine - real (dB, each re its own total): " +
                 " ".join(f"{c:.0f}:{e - r:+.1f}" for c, r, e in zip(cs, lr, le)))
    lines.append(f"  rms over 100 Hz-6.3 kHz {np.sqrt(np.mean((le - lr) ** 2)):.1f} dB")
    txt = "\n".join(lines)
    (out / (Path(name).stem + "-measure.txt")).write_text(txt + "\n", encoding="utf-8")
    print(txt)


if __name__ == "__main__":
    if sys.argv[1] == "survey":
        survey()
    elif sys.argv[1] == "render":
        render(sys.argv[2], int(sys.argv[3]), Path(sys.argv[4]) if len(sys.argv) > 4 else EXE)
    elif sys.argv[1] == "measure":
        measure(sys.argv[2], sys.argv[3])
    else:
        make(sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]), sys.argv[6])
