"""Snare wires: what the snares add, measured from paired recordings of one drum with its
snares on and off (Virtuosity Drums: snaremic + overheads, centre hits; VSCO 2: Snare2 HitSN
vs HitNS). Paired by the stick's first 1.5 ms (before any wire can answer).

usage: python -I study.py <virtuosity root> <vsco2 root> <out.json>
"""
import json, sys, os, glob, re
import numpy as np
import soundfile as sf

V, S, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
EDGES = [63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]  # octave band edges
HOP_MS = 2.0
WIN_MS = 4.0


def load(p):
    x, sr = sf.read(p, always_2d=True)
    return x.mean(axis=1), sr


def onset(x):
    a = np.abs(x)
    thr = a.max() * 10 ** (-30 / 20)
    return int(np.argmax(a > thr))


def early_db(x, sr, i0):
    seg = x[i0: i0 + int(0.0015 * sr)]
    return 20 * np.log10(np.sqrt(np.mean(seg ** 2)) + 1e-12)


def bands(x, sr, i0, dur=1.0):
    """Octave-band power envelopes (dB), frames HOP_MS apart from the onset."""
    hop, win = int(HOP_MS * sr / 1000), int(WIN_MS * sr / 1000)
    n = int(dur * sr)
    seg = np.zeros(n)
    s = x[i0: i0 + n]
    seg[: len(s)] = s
    nf = (n - win) // hop
    w = np.hanning(win)
    F = np.fft.rfftfreq(win, 1 / sr)
    out = np.zeros((len(EDGES) - 1, nf))
    for k in range(nf):
        sp = np.abs(np.fft.rfft(seg[k * hop: k * hop + win] * w)) ** 2
        for b in range(len(EDGES) - 1):
            m = (F >= EDGES[b]) & (F < EDGES[b + 1])
            out[b, k] = sp[m].sum()
    return 10 * np.log10(out + 1e-20)


def t_ms(k):
    return k * HOP_MS


def decay_t60(db, k0, k1):
    """T60 (s) from a line fit of dB over frames k0..k1."""
    t = np.arange(k0, k1) * HOP_MS / 1000
    y = db[k0:k1]
    m = np.isfinite(y)
    if m.sum() < 5:
        return None
    slope = np.polyfit(t[m], y[m], 1)[0]
    return float(-60 / slope) if slope < 0 else None


def pair_metrics(on, off):
    xo, sr = load(on)
    xf, sr2 = load(off)
    assert sr == sr2
    io, iff = onset(xo), onset(xf)
    eo, ef = early_db(xo, sr, io), early_db(xf, sr, iff)
    # level-match on the stick's first 1.5 ms
    g = 10 ** ((eo - ef) / 20)
    Bo, Bf = bands(xo, sr, io), bands(xf * g, sr, iff)
    n = min(Bo.shape[1], Bf.shape[1])
    Bo, Bf = Bo[:, :n], Bf[:, :n]
    d = Bo - Bf  # dB on over off, per band and frame
    hf = slice(5, 8)  # 2-16 kHz
    lin = lambda B: 10 * np.log10((10 ** (B / 10)).sum(axis=0) + 1e-20)
    hf_on, hf_off = lin(Bo[hf]), lin(Bf[hf])
    exc = 10 * np.log10(np.maximum(10 ** (hf_on / 10) - 10 ** (hf_off / 10), 1e-20))
    k20, k200 = int(20 / HOP_MS), int(200 / HOP_MS)
    # onset of the buzz: the first frame the highs on stand 3 dB over the highs off
    over = np.where(hf_on - hf_off > 3.0)[0]
    buzz_on = float(t_ms(over[0])) if len(over) else None
    tot = lambda B: 10 * np.log10((10 ** (B / 10)).sum() + 1e-20)
    k500 = int(500 / HOP_MS)
    peak = int(np.argmax(exc[: k200]))
    return {
        "on": os.path.basename(on),
        "off": os.path.basename(off),
        "stick_db_on": round(eo, 1),
        "stick_db_off": round(ef, 1),
        "level_on_over_off_db_0_500ms": round(tot(Bo[:, :k500]) - tot(Bf[:, :k500]), 2),
        "hf_on_over_off_db_20_200ms": round(
            10 * np.log10((10 ** (hf_on[k20:k200] / 10)).sum() / (10 ** (hf_off[k20:k200] / 10)).sum()), 2),
        "band_on_over_off_db_20_200ms": [round(float(np.mean(d[b, k20:k200])), 1) for b in range(d.shape[0])],
        "buzz_onset_ms": buzz_on,
        "buzz_peak_ms": float(t_ms(peak)),
        "buzz_t60_s": decay_t60(exc, peak + 2, min(peak + int(250 / HOP_MS), len(exc))),
        "hf_off_t60_s": decay_t60(hf_off, k20, int(250 / HOP_MS)),
        "low_t60_on_s": decay_t60(Bo[2], k20, int(400 / HOP_MS)),
        "low_t60_off_s": decay_t60(Bf[2], k20, int(400 / HOP_MS)),
    }


def vnum(p):
    return int(re.search(r"_vl(\d+)", p).group(1))


res = {"bands_hz": EDGES, "virtuosity": {}, "vsco2": []}
for mic in ["snaremic", "oh"]:
    offs = sorted(glob.glob(f"{V}/Samples/{mic}/snareoff/{mic}_snareoff_center_vl*.flac"), key=vnum)
    ons = sorted(glob.glob(f"{V}/Samples/{mic}/snare/{mic}_snare_center_vl*.flac"), key=vnum)
    if not offs or not ons:
        res["virtuosity"][mic] = "missing"
        continue
    early_on = []
    for p in ons:
        x, sr = load(p)
        early_on.append(early_db(x, sr, onset(x)))
    rows = []
    for p in offs:
        x, sr = load(p)
        e = early_db(x, sr, onset(x))
        j = int(np.argmin(np.abs(np.array(early_on) - e)))
        rows.append(pair_metrics(ons[j], p))
    res["virtuosity"][mic] = rows
for v in [1, 3, 5]:
    for rr in [1, 2]:
        on = f"{S}/Percussion/Snare2-HitSN_v{v}_rr{rr}_Sum.wav"
        off = f"{S}/Percussion/Snare2-HitNS_v{v}_rr{rr}_Sum.wav"
        if os.path.exists(on) and os.path.exists(off):
            res["vsco2"].append(pair_metrics(on, off))
json.dump(res, open(OUT, "w"), indent=1)
print("written", OUT)
