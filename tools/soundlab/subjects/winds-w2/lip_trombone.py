"""A trombone sketch (`docs/winds/w2.md` sections 6 and 11.5): **one** lip, a modal bore, one
dynamic and a few notes, to learn what the lip needs, not a finished instrument. Python,
offline, deterministic; a research model, not product code.

**The bore** (from the lips): the mouthpiece's cup as a lumped volume (`cup_v`) at the throat,
the throat and the backbore, the leadpipe, the slide (a cylinder whose length the slide's
position adds to), the tuning slide and the bell's Bessel flare (`r = b / (s + s0)^eps`, s from
the mouth). Published orders of magnitude for a tenor trombone (Fletcher & Rossing ch. 14;
Campbell, Gilbert & Myers 2021), not one measured instrument. Its input impedance is fitted as
modes (`modal_sax.modes`, the reeds' fit, with `modal_clarinet.broad_line` above `f_modes`).
For each note the slide is moved (by bisection) until the chosen resonance stands at the note.

**The radiation** is the volume flow carried forward to the bell's mouth through the same
transfer matrices, radiated as a monopole (jw U): a stand-in for the bell's real directivity.

**The lip** (Adachi & Sato 1996's outward-striking valve, one mass, made dimensionless as the
reed's loop): x'' / w_l^2 + x' / (Q_l w_l) + x = x0 + k_l (gamma - p), the opening h = max(x, 0),
the flow u = zeta h sqrt(|gamma - p|) sign(gamma - p), the pressure from the modes (the same
implicit solve as `modal_sax.loop`). The mouth pressure opens the lips (the reed's closes the
reed): that sign is the whole difference.

**The player** (sketch): gamma rises from 0 over `t_tongue` (the tongue's release of the
pressure behind it), holds, falls over 60 ms; `lip_ratio` sets w_l against the wanted
resonance. Nothing else: no noise, no vibrato, no brassiness (the shock stage of §6 step 3).

    python -I lip_trombone.py probe                  # the bore: peaks of each position
    python -I lip_trombone.py scan <midi> [ratios]   # where the lip locks against lip_ratio
    python -I lip_trombone.py attack <midi> [key=value ...]   # the attack gates against the takes
    python -I lip_trombone.py render <midi> <out.wav> [key=value ...]
"""
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parents[1]))
import modal_sax as S  # noqa: E402
import modal_clarinet as MC  # noqa: E402

RHO, C = S.RHO, S.C
SR = S.SR
OS = 2

GEO = dict(cup_v=9.0e-6, r_throat=0.0034, throat_len=0.008, bb_len=0.075, r_bb=0.0046,
           lp_len=0.25, r_lp=0.00625, slide_len=1.30, r_slide=0.00625, tune_len=0.55, r_tune=0.0066,
           bell_len=0.90, r_bell=0.108, bell_eps=1.3, f_modes=1600.0, dx=0.005)
# the positions' semitones and the resonance used, per target (the usual slide chart)
CHART = {41: (5, 2), 46: (0, 2), 50: (3, 3), 53: (0, 3), 55: (3, 4), 58: (0, 4), 60: (2, 5), 65: (0, 6), 70: (0, 8)}


def profile(g, slide_len):
    """(x, r): the segments' radii from the throat to the bell, every `dx`."""
    parts = [(g["throat_len"], lambda u: g["r_throat"] + 0 * u),
             (g["bb_len"], lambda u: g["r_throat"] + (g["r_bb"] - g["r_throat"]) * u),
             (g["lp_len"], lambda u: g["r_bb"] + (g["r_lp"] - g["r_bb"]) * u),
             (slide_len, lambda u: g["r_slide"] + 0 * u),
             (g["tune_len"], lambda u: g["r_slide"] + (g["r_tune"] - g["r_slide"]) * u)]
    # the bell: r = b / (s + s0)^eps from the mouth back, joining r_tune at its throat
    L, eps, r0, r1 = g["bell_len"], g["bell_eps"], g["r_tune"], g["r_bell"]
    s0 = L / ((r1 / r0) ** (1 / eps) - 1)
    b = r1 * s0 ** eps
    parts.append((L, lambda u: b / ((1 - u) * L + s0) ** eps))
    xs, rs, ds, x = [], [], [], 0.0
    for ln, fn in parts:
        n = max(int(round(ln / g["dx"])), 1)
        u = (np.arange(n) + 0.5) / n
        rs.extend(fn(u))
        xs.extend(x + u * ln)
        ds.extend([ln / n] * n)
        x += ln
    return np.array(xs), np.array(rs), np.array(ds)


class Bore:
    def __init__(self, g=None, slide_len=None):
        self.g = dict(g or GEO)
        self.slide_len = self.g["slide_len"] if slide_len is None else slide_len
        self.x, self.r, self.dxs = profile(self.g, self.slide_len)
        self.Zc_in = RHO * C / (np.pi * self.g["r_throat"] ** 2)

    def walk(self, f):
        """Z at the lips (the cup's volume in parallel with the throat), and each segment's
        input impedance, mouth to throat (for the forward pass)."""
        Z = S.rad_impedance(f, self.r[-1]) * RHO * C / (np.pi * self.r[-1] ** 2)
        Zs = [None] * len(self.r)
        for i in range(len(self.r) - 1, -1, -1):
            Zc = RHO * C / (np.pi * self.r[i] ** 2)
            tn = np.tan(S.wavenumber(f, self.r[i]) * self.dxs[i])
            Z = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
            Zs[i] = Z
        Ycup = 1j * 2 * np.pi * f * self.g["cup_v"] / (RHO * C * C)
        return 1.0 / (1.0 / Z + Ycup), Zs

    def radiation(self, f):
        """The flow at the bell for a unit flow at the lips, radiated as a monopole (jw U)."""
        Zin, Zs = self.walk(f)
        p = Zin * 1.0
        U = p / Zs[0]                         # the cup takes its share
        for i in range(len(self.r)):
            Zc = RHO * C / (np.pi * self.r[i] ** 2)
            kl = S.wavenumber(f, self.r[i]) * self.dxs[i]
            p, U = p * np.cos(kl) - 1j * Zc * U * np.sin(kl), U * np.cos(kl) - 1j * p * np.sin(kl) / Zc
        return 1j * 2 * np.pi * f * U


def peaks(bore, fmax=1600.0):
    from scipy.signal import find_peaks
    f = np.arange(15.0, fmax, 0.5)
    Z, _ = bore.walk(f)
    m = 20 * np.log10(np.abs(Z) / bore.Zc_in)
    pk, _ = find_peaks(m, prominence=3.0)
    return f[pk], m[pk]


def slide_for(midi, g=None):
    """The slide length that puts resonance `mode` (counted from the lowest peak, the pedal's
    missing one included) at the note."""
    g = g or GEO
    pos, mode = CHART[midi]
    f = 440.0 * 2 ** ((midi - 69) / 12)
    lo, hi = 0.3, 4.0
    for _ in range(30):
        mid = 0.5 * (lo + hi)
        fp, _ = peaks(Bore(g, mid), f * 1.5)
        fm = fp[mode - 1] if len(fp) >= mode else 0.0
        if fm > f:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


class Voice:
    def __init__(self, midi, g=None):
        g = g or GEO
        self.midi, self.f = midi, 440.0 * 2 ** ((midi - 69) / 12)
        self.pos, self.mode = CHART[midi]
        self.slide = slide_for(midi, g)
        self.bore = Bore(g, self.slide)
        fg = np.arange(10.0, 8000.0, 0.5)
        Zin, _ = self.bore.walk(fg)
        Zn = Zin / self.bore.Zc_in
        self.w, self.Q, self.C, self.d, _ = S.modes(fg, Zn, g["f_modes"])
        self.w, self.Q, self.C, self.d = MC.broad_line(fg, Zn, self.w, self.Q, self.d, g["f_modes"])
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        fr[0] = 1.0
        H = self.bore.radiation(fr)
        H[0] = 0.0
        H = H * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        ir = np.fft.irfft(H, S.NFIR)
        tail = S.NFIR // 4
        ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.ir = ir / np.max(np.abs(ir))


def lip_loop(n, sr, w, Q, C, d, gamma, zeta, wl, ql, x0, kl=1.0):
    """`modal_sax.loop` with the lip: the drive's sign turned (gamma - p opens) and the opening
    max(x, 0) of a valve resting at x0. Returns (p, u, x)."""
    b0, b2, a1, a2 = S.biquads(w, Q, C, sr)
    V = float(b0.sum()) + d
    sb2 = float(b2.sum())
    T = 1.0 / sr
    c1 = 1.0 / (wl * wl * T * T)
    c2 = 1.0 / (ql * 2 * wl * T)
    den = c1 + c2
    p1 = np.zeros(len(w))
    p2 = np.zeros(len(w))
    u2 = x1 = x2 = pp = 0.0
    x1 = x2 = x0
    P, U, X = np.empty(n), np.empty(n), np.empty(n)
    for i in range(n):
        g = gamma[i]
        x = ((x0 + kl * (g - pp)) - x1 * (1.0 - 2.0 * c1) - x2 * (c1 - c2)) / den
        W = float(sb2 * u2 - np.dot(a1, p1) - np.dot(a2, p2))
        A = zeta * (x if x > 0.0 else 0.0)
        if A <= 0.0:
            u = 0.0
        else:
            A2 = A * A
            dg = g - W
            if dg >= 0.0:
                u = 0.5 * (-A2 * V + math.sqrt(A2 * A2 * V * V + 4.0 * A2 * dg))
            else:
                u = 0.5 * (A2 * V - math.sqrt(A2 * A2 * V * V - 4.0 * A2 * dg))
        pn = b0 * u + b2 * u2 - a1 * p1 - a2 * p2
        p = float(pn.sum()) + d * u
        p2, p1 = p1, pn
        u2 = u
        x2, x1 = x1, x
        pp = p
        P[i], U[i], X[i] = p, u, x
    return P, U, X


BASE = dict(gamma=0.35, zeta=0.25, kl=3.0, lip_ratio=0.9, ql=3.0, x0=0.02, t_tongue=0.015, t_release=0.06)
_VOICES = {}


def voice(midi):
    if midi not in _VOICES:
        _VOICES[midi] = Voice(midi)
    return _VOICES[midi]


def synth(midi, dur=1.5, **over):
    """(y at SR, pressure at the lips at SR, info) for one note at the sketch's one dynamic."""
    from scipy import signal
    p = dict(BASE, **over)
    v = voice(midi)
    sr2 = SR * OS
    n = int((S.PRE + dur + 0.3) * sr2)
    t = np.arange(n) / sr2 - S.PRE
    gam = p["gamma"] * np.clip(t / p["t_tongue"], 0, 1) * np.clip(1 - (t - dur) / p["t_release"], 0, 1)
    wl = 2 * np.pi * v.f * p["lip_ratio"]
    P, U, X = lip_loop(n, sr2, v.w, v.Q, v.C, v.d, gam, p["zeta"], wl, p["ql"], p["x0"], p["kl"])
    pm = signal.resample_poly(P, 1, OS)
    um = signal.resample_poly(U, 1, OS)
    y = signal.fftconvolve(um, v.ir)[:len(um)]
    a, b = int((S.PRE + 0.4) * SR), int((S.PRE + dur - 0.1) * SR)
    return y, pm, {"closed": float(np.mean(X[int((S.PRE + 0.4) * sr2):int((S.PRE + dur) * sr2)] <= 0.0)),
                   "rms": float(np.sqrt(np.mean(pm[a:b] ** 2)))}


def played(y, f):
    """(cents re the note, shs f0) of the held part."""
    from soundlab import octave
    import baselines
    fm = baselines.pitch_of(y, f)
    ok, f0, _ = octave.sounds_at(y, SR, f)
    return (1200 * np.log2(fm / f) if fm else None), f0, ok


def probe():
    for midi in sorted(CHART):
        sl = slide_for(midi)
        fp, mp = peaks(Bore(GEO, sl))
        f = 440.0 * 2 ** ((midi - 69) / 12)
        pos, mode = CHART[midi]
        base = fp[1] / 2
        print(f"{midi} pos {pos + 1} resonance {mode}: slide {sl:.3f} m; peaks " +
              " ".join(f"{x / base:.2f}({m:.0f})" for x, m in zip(fp[:10], mp[:10])) + f"  (note {f:.1f} Hz)", flush=True)


def scan(midi, ratios, **over):
    f = 440.0 * 2 ** ((midi - 69) / 12)
    for r in ratios:
        y, pm, inf = synth(midi, 1.0, lip_ratio=r, **over)
        c, f0, ok = played(y, f)
        print(f"  {midi} lip {r:.2f}: cents {None if c is None else round(c, 1)} shs {f0:.1f} sounds {ok} "
              f"closed {inf['closed']:.2f} rms {inf['rms']:.3g}", flush=True)


def attack(midi, **over):
    """The attack gates (`signature.sig`: the peak over steady, the -20 to -1 dB time, the upper
    band's lag; the harmonic slope) on a render, against the trombone's takes at mf/f."""
    import signature
    import w2common as W
    f = 440.0 * 2 ** ((midi - 69) / 12)
    y, pm, inf = synth(midi, 1.5, **over)
    c, f0, ok = played(y, f)
    import baselines
    if c is not None and abs(c) > 0.5:
        y = baselines.varispeed(y, 2 ** (c / 1200))
    m = signature.sig(y, f)
    rows = [mm for e, mm in signature.load(("trombone",)) if e["note"] == midi and W.DCLASS.get(e["dyn"]) in ("mid", "loud")] \
        if hasattr(signature, "load") else []
    print(f"  {midi} model: plays {None if c is None else round(c, 1)} cents, peak {m['atk_peak']:.1f} dB, rise {m['atk_ms']:.0f} ms, "
          f"upper lag {m['hi_lag_ms']:.0f} ms, slope {m['slope']:.1f} dB/oct, centroid {m['centroid']:.0f} Hz, closed {inf['closed']:.2f}")
    if rows:
        med = lambda k: float(np.nanmedian([r.get(k, np.nan) for r in rows]))  # noqa: E731
        print(f"  {midi} takes ({len(rows)}): peak {med('atk_peak'):.1f} dB, rise {med('atk_ms'):.0f} ms, upper lag "
              f"{med('hi_lag_ms'):.0f} ms, slope {med('slope'):.1f} dB/oct, centroid {med('centroid'):.0f} Hz")
    return y, m


def main(argv):
    over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv if "=" in a}
    if argv and argv[0] == "probe":
        probe()
        return 0
    if argv and argv[0] == "scan":
        rs = [float(u) for u in argv[2].split(",")] if len(argv) > 2 and "=" not in argv[2] else [0.8, 0.9, 1.0, 1.1, 1.2, 1.3]
        scan(int(argv[1]), rs, **over)
        return 0
    if argv and argv[0] == "attack":
        attack(int(argv[1]), **over)
        return 0
    if argv and argv[0] == "render":
        from soundlab import audio
        y, m = attack(int(argv[1]), **over)
        audio.write(argv[2], (0.5 * y / np.max(np.abs(y)))[:, None], SR)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
