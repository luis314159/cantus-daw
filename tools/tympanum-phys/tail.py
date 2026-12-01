"""How long a drum rings, honestly: the decay of a recording (or of a render) in dB, the time
it crosses each level, and T20/T30 with the T60 they extrapolate to — per octave as well as
whole, and with a recorded file's **editorial fade** named rather than measured as physics.

    python -I tail.py <file.wav|dir> [more ...] [--fade 0.225] [--bands] [--csv out.csv]
    python -I tail.py --model <params.json[:key]> [--seconds 8] [--bands] [name=value ...]

Round 43 needs it for the kick: `bake_weight` found the modelled kick still over -60 dB at
nearly seven seconds, where a pillowed 22-inch kick is quiet well under a second. Before a
damping term is added anywhere, the target has to be a number measured on recordings — and
DRSKit's files are faded out linearly over their last 22.5 % (the cymbal study, round 43), so
nothing past that point says anything about the drum.
"""
import os
import sys

import numpy as np
import soundfile as sf
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# Octaves from a kick's fundamental to a cymbal's top. The five low ones are a drum's; the
# four above 1.4 kHz are where a plate's sound actually lives (the cymbal study: a ride's wash
# is 1-16 kHz, and reading a plate's decay off a drum's band set says nothing about it).
BANDS = [
    (45, 90),
    (90, 180),
    (180, 355),
    (355, 710),
    (710, 1400),
    (1400, 2800),
    (2800, 5600),
    (5600, 11200),
    (11200, 20000),
]
SR_MODEL = 48000


def env_db(x, sr, win=0.02):
    """The RMS envelope in dB below the peak, on `win`-second windows."""
    n = max(int(win * sr), 1)
    k = len(x) // n
    e = np.sqrt((x[: k * n].reshape(k, n) ** 2).mean(axis=1) + 1e-30)
    return 20 * np.log10(e / e.max()), np.arange(k) * win


def crossings(d, t, levels=(-20, -40, -60)):
    """When the envelope last falls below each level and stays there."""
    out = {}
    for L in levels:
        above = np.flatnonzero(d > L)
        out[L] = t[above[-1]] if len(above) else 0.0
    return out


def decay(d, t, lo=-5.0, hi=-25.0, until=None):
    """A straight line through the envelope between `lo` and `hi` dB: the slope in dB/s and the
    T60 it extrapolates to. `until`: ignore everything after this second (a file's fade)."""
    m = (d <= lo) & (d >= hi)
    if until is not None:
        m &= t < until
    if m.sum() < 4:
        return float("nan"), float("nan")
    a, _ = np.polyfit(t[m], d[m], 1)
    return a, -60.0 / a if a < 0 else float("nan")


def band(x, sr, lo, hi):
    """A fourth-order band, as second-order sections: a 45 Hz band as `b, a` coefficients
    overflows at 44.1 kHz (measured), which reads as a drum that never decays."""
    sos = signal.butter(4, [lo / (sr / 2), min(hi / (sr / 2), 0.99)], "bandpass", output="sos")
    return signal.sosfilt(sos, x)


def one(path, fade=0.225, bands=False):
    x, sr = sf.read(path, always_2d=True)
    x = x.mean(axis=1)
    honest = len(x) / sr * (1 - fade) if fade else None
    d, t = env_db(x, sr)
    c = crossings(d, t)
    _, t20 = decay(d, t, -5, -25, honest)
    _, t30 = decay(d, t, -5, -35, honest)
    row = dict(
        file=os.path.basename(os.path.dirname(path)) + "/" + os.path.basename(path),
        seconds=len(x) / sr,
        honest=honest,
        at20=c[-20],
        at40=c[-40],
        at60=c[-60],
        t20=t20,
        t30=t30,
    )
    if bands:
        for lo, hi in BANDS:
            db, tb = env_db(band(x, sr, lo, hi), sr)
            _, t = decay(db, tb, -5, -25, honest)
            row[f"t60_{lo}"] = t
    return row


def modelled(spec, extra, seconds, bands):
    """The same table for the **model**, rendered through the Rust voice (`rust.py`, so the
    voice must be built): one row a microphone a stroke, so it stands beside a recording's.
    No fade: a render has nothing an editor did to it."""
    import render_kick
    import rust

    p, sp = render_kick.params([spec] + list(extra))
    rows = []
    for name in ("pp", "mf", "ff"):
        if name not in sp:
            continue
        o = rust.render(p, sp[name], seconds)
        for side in ("batter", "resonant"):
            x = np.asarray(o[side], dtype=float)
            d, t = env_db(x, SR_MODEL)
            c = crossings(d, t)
            _, t20 = decay(d, t, -5, -25)
            _, t30 = decay(d, t, -5, -35)
            row = dict(
                file=f"model {name}/{side}",
                seconds=len(x) / SR_MODEL,
                honest=None,
                at20=c[-20],
                at40=c[-40],
                at60=c[-60],
                t20=t20,
                t30=t30,
            )
            if bands:
                for lo, hi in BANDS:
                    db, tb = env_db(band(x, SR_MODEL, lo, hi), SR_MODEL)
                    _, t60 = decay(db, tb, -5, -25)
                    row[f"t60_{lo}"] = t60
            rows.append(row)
    return rows


def files(args):
    for a in args:
        if os.path.isdir(a):
            for name in sorted(os.listdir(a)):
                if name.lower().endswith(".wav"):
                    yield os.path.join(a, name)
        else:
            yield a


def main(argv):
    args, fade, bands, csv, model, seconds = [], 0.225, False, None, None, 8.0
    i = 1
    while i < len(argv):
        a = argv[i]
        if a == "--fade":
            i += 1
            fade = float(argv[i])
        elif a == "--bands":
            bands = True
        elif a == "--csv":
            i += 1
            csv = argv[i]
        elif a == "--model":
            i += 1
            model = argv[i]
        elif a == "--seconds":
            i += 1
            seconds = float(argv[i])
        else:
            args.append(a)
        i += 1
    if not args and not model:
        print(__doc__)
        return 2
    rows = modelled(model, args, seconds, bands) if model else [
        one(p, fade, bands) for p in files(args)
    ]
    keys = list(rows[0])
    w = {k: max(len(k), *(len(fmt(r[k])) for r in rows)) for k in keys}
    print("  ".join(k.rjust(w[k]) for k in keys))
    for r in rows:
        print("  ".join(fmt(r[k]).rjust(w[k]) for k in keys))
    if len(rows) > 1:
        num = [k for k in keys if isinstance(rows[0][k], float)]
        med = {k: np.nanmedian([r[k] for r in rows]) for k in num}
        print("\nmedian:", "  ".join(f"{k} {med[k]:.2f}" for k in num))
    if csv:
        with open(csv, "w") as f:
            f.write(",".join(keys) + "\n")
            for r in rows:
                f.write(",".join(str(r[k]) for k in keys) + "\n")
        print("written", csv)
    return 0


def fmt(v):
    if isinstance(v, float):
        return "—" if v != v else f"{v:.2f}"
    return str(v)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
