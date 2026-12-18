"""The artificial listener: what gives a model's render away against real takes of the same
note, for any pitched instrument (MODELLING.md section F, the winds' round 2).

    python -I tools/soundlab/lab.py listen <manifest.json> [--out <report.txt>]

The manifest names, per note, the model's render, the real takes and the note:

    {"notes": [{"name": "alto A-flat 4 ff", "midi": 68, "model": "m.wav",
                "refs": ["iowa.wav", "tinysol.wav"], "anechoic": [true, false]}]}

(paths relative to the manifest; `f0` in Hz instead of `midi` for an unpitched scale;
`anechoic` per reference, default false: the release is read only on anechoic takes, because a
room's tail fakes a slow release - the v13 lesson.)

Every clip is matched to -23 LUFS and read through the lab's estimators:

- **gates**, checked before any comparison (a model that fails one is not that note, and its
  readings mean nothing):
  - pitch and octave: subharmonic summation and the odd/even balance (`octave.sounds_at`):
    the model must sound its note, in its octave, within 50 cents;
  - a slow attack: the model's loudness rise (10 to 90 % of steady) over 1.5x the slowest
    reference's and over it by 20 ms (the owner's "swell").
- **readings**, each in just-noticeable differences (`percept.JND`):
  - attack rise and the low and high groups' t50 (`percept.attack_release`), the order;
  - release fall of the low and high groups (anechoic references only);
  - harmonics 1-12 re the total, in the steady part (dB);
  - the excitation in bands (body 250-700 Hz, low-mid 0.7-1.5 kHz, upper-mid 1.5-3, presence
    3-5, top 5-12 kHz), loudness (sone) and sharpness (acum) at equal LUFS;
  - noise between the partials re on them (the breath, "aeroso").

The ranking is the model's distance from the median reference, in JNDs, less the null (the
median distance between two references): over 0, the model is further from the takes than
they are from each other. With one reference there is no null and the distance is ranked
alone (said in the report).
"""
import json
import sys
from pathlib import Path

import numpy as np

from soundlab import audio, loudness, octave, percept as P
from soundlab.notes import onset_end, steady_window

SR = 48000
NH = 12
REGIONS = (("body 250-700 Hz", 250, 700), ("low-mid 0.7-1.5 kHz", 700, 1500),
           ("upper-mid 1.5-3 kHz", 1500, 3000), ("presence 3-5 kHz", 3000, 5000),
           ("top 5-12 kHz", 5000, 12000))
# the JND of each reading's kind (percept.JND: excitation 1.5 dB, times 20 %, sharpness 6 %,
# loudness 0.5 dB of level)
JND_DB = P.JND["E_db"]


def jnd(key, u, v):
    """|u - v| in JNDs for reading `key`."""
    if u is None or v is None or not (np.isfinite(u) and np.isfinite(v)):
        return np.nan
    if key.startswith(("t:", "rise")):
        ref = max(abs(u), abs(v), 5.0)
        return abs(u - v) / (P.JND["time_rel"] * ref)
    if key == "sharp":
        return abs(u - v) / (P.JND["sharp_rel"] * max(abs(u), abs(v), 0.1))
    if key == "N":                      # sone -> level: N ~ I^ALPHA
        return abs(10 / P.ALPHA * np.log10(max(u, 1e-6) / max(v, 1e-6))) / P.JND["loud_db"]
    return abs(u - v) / JND_DB


def harmonics(x, sr, f0, a, b):
    """Harmonics 1..NH re the total of all of them (dB), in [a, b)."""
    seg = x[int(a * sr):int(b * sr)]
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 4 * len(seg))) ** 2
    fr = np.fft.rfftfreq(4 * len(seg), 1 / sr)
    lv = []
    for k in range(1, NH + 1):
        sel = np.abs(fr - k * f0) <= 0.03 * k * f0
        lv.append(S[sel].max() if sel.any() and k * f0 < sr / 2 else 1e-20)
    lv = np.array(lv)
    return 10 * np.log10(lv / lv.sum() + 1e-20)


def between_db(x, sr, f0, a, b, lo=200.0, hi=8000.0):
    """Energy between the partials re on them (dB), in [a, b), lo-hi Hz."""
    seg = x[int(a * sr):int(b * sr)]
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    fr = np.fft.rfftfreq(len(seg), 1 / sr)
    k = fr / f0
    on = np.abs(k - np.round(k)) < 0.1
    band = (fr > lo) & (fr < hi)
    return float(10 * np.log10(S[band & ~on].sum() / max(S[band & on].sum(), 1e-30)))


def readings(x, sr, f0, anechoic=True):
    """Every reading of one clip (mono, any level) as a dict, plus the pitch gate."""
    x = np.asarray(x, float)
    x = x * 10 ** ((-23.0 - loudness.lufs(x, sr)) / 20)
    _, _, t_on, t_end, _ = onset_end(x, sr)
    a, b = steady_window(x, sr, t_on, t_end)
    ok, f_heard, oe = octave.sounds_at(x, sr, f0, t0=a, t1=b)
    st = P.steady(x, sr, a, b)
    tc = P.timecourse(x, sr)
    ar = P.attack_release(tc, a, b)
    N, t = tc["N"], tc["t"]
    i_on = int(np.searchsorted(t, ar["t_on"])) if np.isfinite(ar["t_on"]) else 0
    r10 = P._cross(t, N, 0.1 * ar["N_steady"], i_on)
    r90 = P._cross(t, N, 0.9 * ar["N_steady"], i_on)
    out = {"_pitch": {"sounds": bool(ok), "heard_hz": float(f_heard), "odd_even_db": float(oe)},
           "rise_ms": float((r90 - r10) * 1000),
           "t:low_t50": ar["low_t50"], "t:high_t50": ar["high_t50"], "t:order": ar["order"],
           "N": float(st["N"]), "sharp": float(P.sharpness(st)),
           "noise between partials (dB)": between_db(x, sr, f0, a, b)}
    if anechoic:
        out["t:low_fall"], out["t:high_fall"] = ar["low_fall"], ar["high_fall"]
    E = 10 ** (st["E_db"] / 10)
    for name, lo, hi in REGIONS:
        sel = (st["fc"] >= lo) & (st["fc"] < hi)
        out["E:" + name] = float(10 * np.log10(E[sel].sum() / E.sum() + 1e-20))
    for k, v in enumerate(harmonics(x, sr, f0, a, b), 1):
        out[f"h{k} re total (dB)"] = float(v)
    return out


def compare(model, refs):
    """Per reading: (model value, median reference, distance in JNDs, null in JNDs)."""
    rows = {}
    for key in model:
        if key.startswith("_"):
            continue
        rv = [r[key] for r in refs if key in r and r[key] is not None and np.isfinite(r[key])]
        if not rv or model[key] is None or not np.isfinite(model[key]):
            continue
        med = float(np.median(rv))
        d = jnd(key, model[key], med)
        pairs = [jnd(key, u, v) for i, u in enumerate(rv) for v in rv[i + 1:]]
        null = float(np.median(pairs)) if pairs else np.nan
        rows[key] = (model[key], med, d, null)
    return rows


def gates(model, refs, f0):
    """The failures that make a comparison meaningless or a fault obvious (a list of text)."""
    out = []
    p = model["_pitch"]
    if not p["sounds"]:
        ratio = p["heard_hz"] / f0
        out.append(f"PITCH: heard {p['heard_hz']:.1f} Hz for {f0:.1f} ({ratio:.2f}x, odd/even "
                   f"{p['odd_even_db']:+.0f} dB) - not this note")
    slow = max(r["rise_ms"] for r in refs)
    if model["rise_ms"] > 1.5 * slow and model["rise_ms"] > slow + 20:
        out.append(f"ATTACK: rises in {model['rise_ms']:.0f} ms; the slowest take {slow:.0f} ms (a swell)")
    return out


def run(manifest, out=None):
    """Read the manifest, print and return (report text, failures)."""
    m = Path(manifest)
    spec = json.loads(m.read_text(encoding="utf-8"))
    lines, fails, excess = [], [], {}
    for n in spec["notes"]:
        f0 = n.get("f0") or 440.0 * 2 ** ((n["midi"] - 69) / 12)
        rd = lambda p: audio.read(m.parent / p, SR, channels=1)[0][:, 0]
        an = n.get("anechoic") or [False] * len(n["refs"])
        refs = [readings(rd(p), SR, f0, anechoic=a) for p, a in zip(n["refs"], an)]
        model = readings(rd(n["model"]), SR, f0, anechoic=any(an))
        g = gates(model, refs, f0)
        fails += [f"{n['name']}: {x}" for x in g]
        rows = compare(model, refs)
        lines.append(f"== {n['name']} ({len(refs)} takes{'' if len(refs) > 1 else ', no null'})")
        lines += [f"  !! {x}" for x in g]
        for key, (v, med, d, null) in sorted(rows.items(), key=lambda kv: -(kv[1][2] - np.nan_to_num(kv[1][3]))):
            lines.append(f"  {key:30s} model {v:9.2f}  takes {med:9.2f}  {d:5.1f} JND  null {null:5.1f}")
            excess.setdefault(key, []).append(d - np.nan_to_num(null))
    rank = sorted(excess.items(), key=lambda kv: -np.median(kv[1]))
    head = ["The artificial listener: what gives the model away (excess JNDs over the null, median "
            "over the notes; largest first)", ""]
    head += [f"  FAIL {x}" for x in fails] + ([""] if fails else [])
    head += [f"  {k:30s} {np.median(v):+6.1f}   per note " + " ".join(f"{e:+.1f}" for e in v) for k, v in rank]
    txt = "\n".join(head + ["", "per note (each reading's distance from the median take):"] + lines) + "\n"
    if out:
        Path(out).write_text(txt, encoding="utf-8")
    return txt, fails, rank


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    out = argv[argv.index("--out") + 1] if "--out" in argv else None
    txt, fails, _ = run(argv[0], out)
    print(txt)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
