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
  - noise between partials re on them (the breath, "aeroso"), pooled and **per band** (0.2-1,
    1-2, 2-4, 4-8 kHz: the pooled reading is ruled by the band where the partials are weakest,
    and hid a model 6 dB airier at 0.2-1 kHz in every alto set - the winds' round 4);
  - body against brightness: the excitation at 200-800 Hz over 1-4 kHz (dB);
  - the motion of the sustain by rate (`m:`): the level's grain at 2-20 Hz, the colour's and
    the pitch's slow wander at 0.3-2 Hz (a model can be too grainy and too still at once);
  - the attack's peak over the steady level and its time from -20 to -1 dB (the "golpe").
- three more gates, each a fault the owner heard that the medians hid (round 4): AIR (a band's
  floor over every take by 3 dB), GRAIN (the level's 2-20 Hz motion over twice every take's),
  BLUNT (the attack's peak 2 dB under the pair's take and 1 dB under the median's).
- DRY (round 5), AIR's mirror: a band's floor under every take by 3 dB, at 0.2-4 kHz only
  (above, a quiet take's floor is often its recording's hiss). A breath trimmed for one note
  must not leave another drier than every take.

The ranking is the model's distance from the median reference, in JNDs, less the null (the
median distance between two references): over 0, the model is further from the takes than
they are from each other. With one reference there is no null and the distance is ranked
alone (said in the report). A second ranking reads the distance from **the pair's take** (the
first reference, the one the listener hears beside the model in a blind A/B), less the same
null: the ear judges the pair, and a reading can sit inside the spread of the other sets while
the take it is heard against is far on one side (the winds' round 4: the body of Iowa's alto ff).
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
    if key.startswith("m:"):            # a motion's size: relative, 25 %
        return abs(u - v) / (0.25 * max(abs(u), abs(v), 0.02))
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


AIR_BANDS = ((200, 1000), (1000, 2000), (2000, 4000), (4000, 8000))
DRY_KEYS = tuple(f"air {lo / 1000:g}-{hi / 1000:g} kHz (dB)" for lo, hi in AIR_BANDS if hi <= 4000)


def air_band(x, sr, f0, a, b, lo, hi):
    """The floor between the partials (more than 0.3 f0 from any) per Hz, times the band's
    width [lo, hi) Hz, re the power of all the partials from 50 Hz to 12 kHz (dB). Re all of
    them and not the band's own: a darker tone with the same breath is not breathier."""
    seg = x[int(a * sr):int(b * sr)]
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    fr = np.fft.rfftfreq(len(seg), 1 / sr)
    k = fr / f0
    on = np.abs(k - np.round(k)) < 0.12
    off = np.abs(k - np.round(k)) > 0.3
    band = (fr >= lo) & (fr < hi)
    allp = on & (fr >= 50) & (fr < 12000)
    if not (band & off).any() or not allp.any():
        return np.nan
    return float(10 * np.log10(S[band & off].mean() * band.sum() / max(S[allp].sum(), 1e-30)))


def _smooth(v, k):
    k = max(int(k), 1)
    if len(v) <= k:
        return np.full_like(v, np.mean(v))
    return np.convolve(np.r_[np.full(k, v[0]), v, np.full(k, v[-1])], np.ones(k) / k, "same")[k:-k]


def motion(x, sr, f0, a, b, nh=10, n=2048, hop=480):
    """The sustain's motion by rate, from harmonic tracks every 10 ms in [a, b): the level's
    std at 2-20 Hz (dB: what is left after a 0.5 s mean), the colour's (h2-h8 re the total,
    median over the harmonics) and the pitch's at 0.3-2 Hz (the 0.5 s mean less its line)."""
    w, N = np.hanning(n), 8 * n
    fr = np.fft.rfftfreq(N, 1 / sr)
    F, H = [], []
    for s0 in range(int(a * sr), int(b * sr) - n, hop):
        S = np.abs(np.fft.rfft(x[s0:s0 + n] * w, N))
        est = []
        for k in range(1, 5):
            sel = np.abs(fr - k * f0) <= 0.03 * k * f0
            if sel.any():
                i = np.flatnonzero(sel)[np.argmax(S[sel])]
                est.append((fr[i] / k, S[i]))
        f = sum(e * m for e, m in est) / max(sum(m for _, m in est), 1e-30)
        F.append(f)
        H.append([10 * np.log10(S[np.abs(fr - k * f) <= 0.02 * k * f + 3].max() ** 2 + 1e-20)
                  for k in range(1, nh + 1)])
    if len(F) < 60:
        return np.nan, np.nan, np.nan
    F, H = np.array(F), np.array(H)
    L = 10 * np.log10((10 ** (H / 10)).sum(axis=1))

    def fast_slow(v):
        sl = _smooth(v, 50)
        t = np.arange(len(sl))
        return float(np.std(v - sl)), float(np.std(sl - np.polyval(np.polyfit(t, sl, 1), t)))
    grain = fast_slow(L)[0]
    colour = float(np.median([fast_slow(H[:, k] - L)[1] for k in range(1, 8)]))
    pitch = fast_slow(1200 * np.log2(F / np.median(F)))[1]
    return grain, colour, pitch


def attack_shape(x, sr, t_on, a, b):
    """(peak re steady dB within 150 ms of reaching -20 dB, ms from -20 to -1 dB) of a 2 ms
    RMS envelope (0.5 ms hop) re the steady level."""
    h, wl = int(0.0005 * sr), int(0.002 * sr)
    i0 = max(int((t_on - 0.05) * sr), 0)
    seg = x[i0:int((t_on + 0.4) * sr)] ** 2
    env = np.sqrt(np.convolve(seg, np.ones(wl) / wl, "same"))[::h]
    e_db = 20 * np.log10(env / np.sqrt(np.mean(x[int(a * sr):int(b * sr)] ** 2)) + 1e-9)

    def cross(th):
        k = np.flatnonzero(e_db >= th)
        return k[0] * 0.5 if len(k) else np.nan
    t20, t1 = cross(-20), cross(-1)
    if not np.isfinite(t20):
        return np.nan, np.nan
    return float(e_db[int(t20 / 0.5):int((t20 + 150) / 0.5)].max()), float(t1 - t20)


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
    for lo, hi in AIR_BANDS:
        out[f"air {lo / 1000:g}-{hi / 1000:g} kHz (dB)"] = air_band(x, sr, f0, a, b, lo, hi)
    out["m:grain, level 2-20 Hz (dB)"], out["m:colour 0.3-2 Hz (dB)"], out["m:pitch 0.3-2 Hz (cents)"] = \
        motion(x, sr, f_heard if ok else f0, a, b)
    out["atk peak re steady (dB)"], out["t:atk -20 to -1 dB"] = attack_shape(x, sr, t_on, a, b)
    if anechoic:
        out["t:low_fall"], out["t:high_fall"] = ar["low_fall"], ar["high_fall"]
    E = 10 ** (st["E_db"] / 10)
    for name, lo, hi in REGIONS:
        sel = (st["fc"] >= lo) & (st["fc"] < hi)
        out["E:" + name] = float(10 * np.log10(E[sel].sum() / E.sum() + 1e-20))
    band = lambda lo, hi: E[(st["fc"] >= lo) & (st["fc"] < hi)].sum()  # noqa: E731
    out["body/bright 200-800 Hz re 1-4 kHz (dB)"] = float(10 * np.log10(band(200, 800) / band(1000, 4000)))
    for k, v in enumerate(harmonics(x, sr, f0, a, b), 1):
        out[f"h{k} re total (dB)"] = float(v)
    return out


def compare(model, refs):
    """Per reading: (model value, median reference, distance in JNDs, null in JNDs, distance
    from the pair's take - the first reference - in JNDs)."""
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
        p0 = refs[0].get(key)
        dp = jnd(key, model[key], p0) if p0 is not None and np.isfinite(p0) else np.nan
        rows[key] = (model[key], med, d, null, dp)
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
    fin = lambda vs: [v for v in vs if v is not None and np.isfinite(v)]  # noqa: E731
    for key in [k for k in model if k.startswith("air ")]:
        rv = fin([r.get(key) for r in refs])
        if rv and np.isfinite(model[key]):
            spread = np.median([abs(u - v) for i, u in enumerate(rv) for v in rv[i + 1:]]) if len(rv) > 1 else 0.0
            if model[key] > max(rv) + 3.0 and model[key] > np.median(rv) + max(3.0, spread):
                out.append(f"AIR: {key} {model[key]:.1f} over every take (at most {max(rv):.1f}; "
                           f"median {np.median(rv):.1f}) - breathier than the takes")
            # DRY (round 5): the mirror, under 4 kHz only (above it a quiet take's floor is often
            # the recording's hiss, not the breath): a breath taken out until the note is drier
            # than any take (the winds' v16 left alto 78 ff and A-flat 3 5-9 dB under theirs)
            if key in DRY_KEYS and model[key] < min(rv) - 3.0 and model[key] < np.median(rv) - max(3.0, spread):
                out.append(f"DRY: {key} {model[key]:.1f} under every take (at least {min(rv):.1f}; "
                           f"median {np.median(rv):.1f}) - drier than the takes")
    key = "m:grain, level 2-20 Hz (dB)"
    rv = fin([r.get(key) for r in refs])
    if rv and np.isfinite(model[key]) and model[key] > 2 * max(rv) and model[key] > max(rv) + 0.1:
        out.append(f"GRAIN: the level moves {model[key]:.2f} dB at 2-20 Hz; the takes at most {max(rv):.2f}")
    key = "atk peak re steady (dB)"
    rv = fin([r.get(key) for r in refs])
    pk = model.get(key)
    if rv and pk is not None and np.isfinite(pk) and np.isfinite(refs[0].get(key, np.nan)) \
            and pk < refs[0][key] - 2.0 and pk < np.median(rv) - 1.0:
        out.append(f"BLUNT: the attack peaks {pk:+.1f} dB over the steady; the pair's take "
                   f"{refs[0][key]:+.1f}, the median {np.median(rv):+.1f} (not 'de golpe')")
    return out


def run(manifest, out=None):
    """Read the manifest, print and return (report text, failures)."""
    m = Path(manifest)
    spec = json.loads(m.read_text(encoding="utf-8"))
    lines, fails, excess, excess_p = [], [], {}, {}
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
        for key, (v, med, d, null, dp) in sorted(rows.items(), key=lambda kv: -(kv[1][2] - np.nan_to_num(kv[1][3]))):
            lines.append(f"  {key:38s} model {v:9.2f}  takes {med:9.2f}  {d:5.1f} JND  null {null:5.1f}"
                         f"  pair {dp:5.1f} JND")
            excess.setdefault(key, []).append(d - np.nan_to_num(null))
            if np.isfinite(dp):
                excess_p.setdefault(key, []).append(dp - np.nan_to_num(null))
    rank = sorted(excess.items(), key=lambda kv: -np.median(kv[1]))
    head = ["The artificial listener: what gives the model away (excess JNDs over the null, median "
            "over the notes; largest first)", ""]
    head += [f"  FAIL {x}" for x in fails] + ([""] if fails else [])
    head += [f"  {k:38s} {np.median(v):+6.1f}   per note " + " ".join(f"{e:+.1f}" for e in v) for k, v in rank]
    rank_p = sorted(excess_p.items(), key=lambda kv: -np.median(kv[1]))
    head += ["", "Against the pair's take (the one heard in the blind A/B), less the same null:", ""]
    head += [f"  {k:38s} {np.median(v):+6.1f}   per note " + " ".join(f"{e:+.1f}" for e in v) for k, v in rank_p[:12]]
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
