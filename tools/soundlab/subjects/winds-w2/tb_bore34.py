"""Round 34, ruling D (`docs/winds/w2-brass.md` 34.7): is the second resonance at the extended
positions a bore fault? On paper, before any render.

    python -I tb_bore34.py peaks     # resonances 1-8 at 1st, 3rd and 6th position against the
                                     # harmonic series, beside the published measured peaks
    python -I tb_bore34.py parts     # peak 2 re peak 4 in 1st and 6th position as one dimension
                                     # of the bore moves at a time (the oboe's Strasser method)

Published peaks (each read from the source text, not from a figure unless said):

- Braden 2006 (PhD thesis, Edinburgh), Fig. 8.4: the Conn 88H, slide in, BIAS, +-5 cents (his
  error bars), read by eye +-3 cents. Cents re n x 58.3 Hz. Slide in only: "Impedance
  measurements are here taken only with the slide closed in first position" (section 7.1).
- Boutin, Fletcher, Smith, Wolfe 2013 (SMAC, "Lip motion, the playing frequency of the trombone
  and the upstream and downstream impedances"), section 3: a Yamaha YBL 321 (a bass trombone,
  valve off), slide in, tuning slide out 18 mm; peaks 2, 3, 4 "fall within the ranges 113.0 -
  113.9 Hz, 170.9 - 172.1 Hz, and 227.7 - 229.4 Hz" over all playing conditions; repeated dry
  measurements within 0.26 % (+-4.5 cents). Slide in only.
- Myers 1998 (PhD thesis, Edinburgh), Fig. 4.4: a Huschauer tenor (Vienna 1794, 10.8 mm bore),
  the effective cone length L_n of each peak, (a) slide in, (b) slide out 500 mm; f_n = n c /
  (2 L_n), so peak n re peak 4 = 1200 log2(L_4 / L_n). No error stated; L to 1 mm (< 1 cent).
  The only published measurement found with the slide out.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import lip_trombone as T  # noqa: E402

F1 = 58.27
POS = (0, 2, 5)                      # 1st, 3rd, 6th
BRADEN = {2: -53, 3: 6, 4: 10, 5: 44, 6: 28, 7: 25, 8: 34}            # re n x 58.3 Hz, +-5
BOUTIN = {2: (113.0, 113.9), 3: (170.9, 172.1), 4: (227.7, 229.4)}     # Hz, +-0.26 %
MYERS_IN = {1: 5089, 2: 3282, 3: 3099, 4: 2951, 5: 2947, 6: 2961, 7: 2942, 8: 2947}
MYERS_OUT = {1: 6972, 2: 4495, 3: 4288, 4: 4083, 5: 3970, 6: 3958, 7: 3975, 8: 3988}


def c(x):
    return 1200 * np.log2(x)


def model_peaks(g, pos, n=8):
    L = T.position_len(g, pos)
    F = F1 * 2 ** (-pos / 12)
    fp, _ = T.peaks(T.Bore(g, L), (n + 1) * F * 1.15)
    return L, F, fp[:n]


def re4(fp):
    """{n: cents of peak n re n x (peak 4 / 4)}."""
    return {n + 1: c(fp[n] / ((n + 1) * fp[3] / 4)) for n in range(len(fp))}


def row(tag, d, ns=range(1, 9)):
    print(f"{tag:46s} " + " ".join(f"{d[n]:+5.0f}" if n in d else "    ." for n in ns))


def cmd_peaks():
    g = T.geometry("88h", 4.3e-6)
    print("A. resonances 1-8, cents re n x the position's F (58.27 Hz x 2^(-pos/12)); Hz below")
    res = {}
    L1 = None
    for pos in POS:
        L, F, fp = model_peaks(g, pos)
        L1 = L1 or L
        res[pos] = fp
        row(f"model pos {pos + 1} ({(L - L1) / 2 * 100:4.1f} cm out per side)",
            {n + 1: c(fp[n] / ((n + 1) * F)) for n in range(len(fp))})
        print(f"{'':46s} " + " ".join(f"{x:5.0f}" for x in fp))
    print("\nB. the same re peak 4 (n x peak4/4), beside the published")
    row("Braden 88H measured, slide in (+-5)", {n: v - BRADEN[4] for n, v in BRADEN.items()})
    bm = {n: 0.5 * sum(v) for n, v in BOUTIN.items()}
    row("Boutin YBL321 bass, slide in (+-5)", {n: c(bm[n] / (n * bm[4] / 4)) for n in bm})
    lo = c(BOUTIN[2][0] / (2 * BOUTIN[4][1] / 4))
    hi = c(BOUTIN[2][1] / (2 * BOUTIN[4][0] / 4))
    print(f"{'':46s}  peak 2 range over playing {lo:+.0f} to {hi:+.0f}")
    my_in = {n: c(MYERS_IN[4] / v) for n, v in MYERS_IN.items()}
    my_out = {n: c(MYERS_OUT[4] / v) for n, v in MYERS_OUT.items()}
    row("Myers Huschauer 1794, slide in", my_in)
    row("Myers Huschauer 1794, slide out 500 mm", my_out)
    for pos in POS:
        row(f"model pos {pos + 1}", re4(res[pos]))
    up = lambda d: np.mean([d[n] for n in (5, 6, 7, 8)])  # noqa: E731
    print("\nC. the slide's trend: peak 2 re peak 4, and re the mean of peaks 5-8")
    m1, m6 = re4(res[0]), re4(res[5])
    print(f"  Huschauer in -> out 500 mm: re 4 {my_in[2]:+.0f} -> {my_out[2]:+.0f} ({my_out[2] - my_in[2]:+.0f});"
          f" re 5-8 {my_in[2] - up(my_in):+.0f} -> {my_out[2] - up(my_out):+.0f}"
          f" ({(my_out[2] - up(my_out)) - (my_in[2] - up(my_in)):+.0f})")
    print(f"  model 1st -> 6th:           re 4 {m1[2]:+.0f} -> {m6[2]:+.0f} ({m6[2] - m1[2]:+.0f});"
          f" re 5-8 {m1[2] - up(m1):+.0f} -> {m6[2] - up(m6):+.0f}"
          f" ({(m6[2] - up(m6)) - (m1[2] - up(m1)):+.0f})")
    print(f"  Huschauer peak 4 in -> out: {c(MYERS_IN[4] / MYERS_OUT[4]):+.0f} c;"
          f" model 1st -> 6th: {c(res[5][3] / res[0][3]):+.0f} c")


def _with(g0, i, **kw):
    s = [list(x) for x in g0["segs"]]
    for k, v in kw.items():
        s[i][{"len": 2, "r0": 3, "r1": 4, "eps": 5}[k]] = v
    return dict(g0, segs=tuple(tuple(x) for x in s))


def p24(g):
    """(peak 2 re 4 in 1st, in 6th, the trend) for a bore; positions re-found on it."""
    T._POS_LEN.clear()
    a = re4(model_peaks(g, 0, 4)[2])[2]
    b = re4(model_peaks(g, 5, 4)[2])[2]
    return a, b, b - a


def cmd_parts():
    g0 = T.geometry("88h", 4.3e-6)
    print("peak 2 re peak 4 (cents): 1st, 6th, trend   [Braden 1st -63 +-5; Huschauer trend +18]")
    out = lambda tag, g: print("%-46s %+5.0f %+5.0f %+5.0f" % ((tag,) + p24(g)))  # noqa: E731
    out("as built", g0)
    for cv in (2e-6, 7e-6):
        out(f"cup volume {cv * 1e6:.0f} cm3", dict(g0, cup_v=cv))
    for bb_len, bb_r1 in ((0.050, 0.0045), (0.085, 0.0055)):
        g = _with(g0, 1, len=bb_len, r1=bb_r1)
        g = _with(g, 2, len=0.2525 - 0.007 - bb_len, r0=bb_r1)
        out(f"backbore {bb_len * 100:.1f} cm to r {bb_r1 * 1e3:.1f} mm", g)
    for r in (0.0062, 0.0075):
        out(f"slide radius {r * 1e3:.2f} mm", _with(g0, 3, r0=r, r1=r))
    for r in (0.0068, 0.0080):
        out(f"neck radius {r * 1e3:.2f} mm", _with(g0, 4, r0=r, r1=r))
    for eps in (0.9, 1.6):
        out(f"bell section 9 flare {eps}", _with(g0, 8, eps=eps))
    for eps in (0.6, 1.4):
        out(f"bell section 12 flare {eps}", _with(g0, 11, eps=eps))
    for r in (0.0100, 0.0115):
        out(f"bell throat r {r * 1e3:.1f} mm", _with(g0, 7, r0=r, r1=r + 0.0005))


def ext_geo(g0, ext, r_out=None, scale=1.0):
    """The 88H with the slide out `ext` m per side, built as a player's slide: the closed slide
    (Braden's 1.394 m at the inner radius) split at the bow, and the two outer-slide legs of
    `ext` each at `r_out` between, with a step at each end. `scale` multiplies every radius."""
    segs = []
    for tag, kind, ln, r0, r1, eps in g0["segs"]:
        if tag == "slide":
            ri = r0 * scale
            ro = (r_out or r0) * scale
            segs.append(("mp_slide", "CYL", ln / 2, ri, ri, 0.0))
            if ext > 0:
                segs.append(("mp_slide", "CYL", 2 * ext, ro, ro, 0.0))
            segs.append(("mp_slide", "CYL", ln / 2, ri, ri, 0.0))
        else:
            segs.append((tag, kind, ln, r0 * scale, r1 * scale, eps))
    return dict(g0, segs=tuple(segs), r_throat=g0["r_throat"] * scale)


def ext_peaks(g0, ext, n=8, **kw):
    g = ext_geo(g0, ext, **kw)
    fp, _ = T.peaks(T.Bore(g, g0["slide_len"]), 12 * F1 * 1.15)  # slide_len unused: no "slide" tag
    return fp[:n]


def cyl_bell(L_cyl, r_cyl, bell_scale):
    """A plain cylinder of `L_cyl` at `r_cyl`, the 88H's mouthpiece in front, its bell (radii x
    `bell_scale`, the throat joined by a cone) behind."""
    s = T.SEGS_88H
    bell = [(t, k, ln, r0 * bell_scale, r1 * bell_scale, e) for t, k, ln, r0, r1, e in s if t == "bell"]
    segs = list(s[:2]) + [("lp", "CONE", 0.05, s[1][4], r_cyl, 0.0), ("mp_slide", "CYL", L_cyl, r_cyl, r_cyl, 0.0),
                          ("tune", "CONE", 0.15, r_cyl, bell[0][3], 0.0)] + bell
    return dict(T.GEO_88H, segs=tuple(segs))


def huschauer_like(L_cyl, r_end=0.050, Lf=None):
    """Myers 1998 / Heyde on EUCHMI 3205: bore 10.8 mm, seven-ninths cylindrical and two-ninths
    flaring, and the bore one bell diameter deep is 3.5 x the cylinder's (37.8 mm). The bell's
    mouth is not printed: `r_end` is a guess (a 10 cm baroque bell). One Bessel flare of 2/9 of
    the length, fitted through those three radii."""
    from scipy.optimize import brentq
    r0, rd = 0.0054, 0.0189
    Lf = Lf or L_cyl * 2 / 7
    d = 2 * r_end

    def gap(eps):  # s0 from the mouth to D3, then the throat's radius it gives
        k = (r_end / rd) ** (1 / eps)
        s0 = d / (k - 1)
        return r_end * (s0 / (s0 + Lf)) ** eps - r0

    eps = brentq(gap, 0.2, 5.0)
    s = T.SEGS_88H
    segs = list(s[:2]) + [("lp", "CONE", 0.05, s[1][4], r0, 0.0), ("mp_slide", "CYL", L_cyl, r0, r0, 0.0),
                          ("bell", "BESS", Lf, r0, r_end, eps)]
    return dict(T.GEO_88H, segs=tuple(segs), dx=0.0025)


def cmd_check():
    """The coordinator's check: does our code give Myers' Huschauer trend on a Huschauer-like
    bore? And does building the extension as two outer legs (with steps) change ours?"""
    g0 = T.geometry("88h", 4.3e-6)
    my_in = {n: c(MYERS_IN[4] / v) for n, v in MYERS_IN.items()}
    my_out = {n: c(MYERS_OUT[4] / v) for n, v in MYERS_OUT.items()}
    up = lambda d: np.mean([d[n] for n in (5, 6, 7, 8)])  # noqa: E731
    print("re peak 4 (cents), peaks 1..8; then peak 2 re 4 and re 5-8, slide in -> out")

    def pair(tag, a, b):
        da, db = re4(a), re4(b)
        row(tag + " in", da)
        row(tag + " out", db)
        print(f"{'':46s}  peak 4 {c(b[3] / a[3]):+5.0f} c; peak 2 re 4 {da[2]:+.0f} -> {db[2]:+.0f}"
              f" ({db[2] - da[2]:+.0f}); re 5-8 {da[2] - up(da):+.0f} -> {db[2] - up(db):+.0f}"
              f" ({(db[2] - up(db)) - (da[2] - up(da)):+.0f})")

    row("Myers Huschauer in", my_in)
    row("Myers Huschauer out 500 mm", my_out)
    print(f"{'':46s}  peak 4 {c(MYERS_IN[4] / MYERS_OUT[4]):+5.0f} c")
    # 0. the code's own path (one slide segment made longer) against the split build, same radius
    L1 = T.position_len(g0, 0)
    a = T.peaks(T.Bore(g0, L1), 12 * F1 * 1.15)[0][:8]
    b = T.peaks(T.Bore(g0, L1 + 1.0), 12 * F1 * 1.15)[0][:8]
    pair("88H code path, +500 mm/side", a, b)
    g1 = dict(g0, segs=tuple((t, k, (L1 if t == "slide" else ln), r0, r1, e) for t, k, ln, r0, r1, e in g0["segs"]))
    pair("88H split build r 6.95", ext_peaks(g1, 0.0), ext_peaks(g1, 0.5))
    for ro in (0.00735, 0.0076):
        pair(f"88H outer legs r {ro * 1e3:.2f} mm", ext_peaks(g1, 0.0, r_out=ro), ext_peaks(g1, 0.5, r_out=ro))
    # 1. a Huschauer-like bore: every radius x 10.8 / 13.9 (Myers: bore 10.8 mm)
    sc = 10.8 / 13.9
    pair("88H radii x 0.777 (Huschauer bore)", ext_peaks(g1, 0.0, scale=sc), ext_peaks(g1, 0.5, scale=sc))
    # 2. a plain cylinder + bell, the cylinder's length set so peak 4 is Myers' (f = 4 c / (2 L4))
    f4 = 4 * T.C / (2 * MYERS_IN[4] / 1000)
    for bs in (0.5, 0.777):
        lo, hi = 0.5, 3.5
        for _ in range(30):
            mid = 0.5 * (lo + hi)
            fp = T.peaks(T.Bore(cyl_bell(mid, 0.0054, bs), 1.0), 6 * f4 / 4)[0]
            lo, hi = (mid, hi) if fp[3] > f4 else (lo, mid)
        a = T.peaks(T.Bore(cyl_bell(lo, 0.0054, bs), 1.0), 12 * F1 * 1.15)[0][:8]
        b = T.peaks(T.Bore(cyl_bell(lo + 1.0, 0.0054, bs), 1.0), 12 * F1 * 1.15)[0][:8]
        pair(f"cylinder r 5.4 mm {lo:.2f} m + bell x {bs}", a, b)
    # 3. the Huschauer's own proportions (Heyde, in Myers 1998 2.x), the bell's mouth guessed
    for r_end in (0.045, 0.060):
        lo, hi = 0.8, 3.5
        for _ in range(30):
            mid = 0.5 * (lo + hi)
            fp = T.peaks(T.Bore(huschauer_like(mid, r_end), 1.0), 6 * f4 / 4)[0]
            lo, hi = (mid, hi) if fp[3] > f4 else (lo, mid)
        a = T.peaks(T.Bore(huschauer_like(lo, r_end), 1.0), 12 * F1 * 1.15)[0][:8]
        b = T.peaks(T.Bore(huschauer_like(lo + 1.0, r_end, lo * 2 / 7), 1.0), 12 * F1 * 1.15)[0][:8]
        pair(f"Huschauer 7/9 cyl {lo:.2f} m, mouth r {r_end * 1e3:.0f} mm", a, b)


class Bore2(T.Bore):
    """The same walk with a second method's parts: `cup="dist"` the cup as its own hemisphere
    (25.4 mm rim to the 7.0 mm throat, the lumped volume off); `bell="cap"` the bell's wavefronts
    as spherical caps (area pi (r / cos(theta/2))^2 at the wall's angle theta, the path from cap
    apex to cap apex): Benade's and Caussé, Kergomard & Lurton's (1984) spherical-wave horn,
    against the plane-wave steps."""

    def __init__(self, g, slide_len, cup="lumped", bell="plane"):
        g = dict(g)
        if cup == "dist":
            g["cup_v"] = 0.0
        super().__init__(g, slide_len)
        x, r, d = self.x.copy(), self.r.copy(), self.dxs.copy()
        if bell == "cap":
            tags = T.profile_segs(self.g, self.slide_len)[3]
            sl = np.abs(np.gradient(r, x))
            th = np.arctan(sl)
            ib = tags == "bell"
            r_eff = np.where(ib, r / np.cos(th / 2), r)
            xa = x + np.where(ib, r * np.tan(th / 2), 0.0)
            ds = np.diff(np.concatenate([[xa[0] - d[0]], xa]))
            d = np.where(ib, np.maximum(ds, 1e-4), d)
            r = r_eff
        if cup == "dist":
            R, rt, n = 0.0127, g["r_throat"], 12
            z = np.linspace(0, np.sqrt(R * R - rt * rt), n + 1)
            zc = 0.5 * (z[1:] + z[:-1])
            r = np.concatenate([np.sqrt(R * R - zc * zc), r])
            d = np.concatenate([np.diff(z), d])
        self.r, self.dxs = r, d


def peaks2(bore, fmax):
    from scipy.signal import find_peaks
    f = np.arange(15.0, fmax, 0.25)
    Z, _ = bore.walk(f)
    m = 20 * np.log10(np.abs(Z))
    pk, _ = find_peaks(m, prominence=3.0)
    return f[pk]


def cmd_methods():
    """The low peak 2 by a second method on the same bores."""
    g0 = T.geometry("88h", 4.3e-6)
    fmax = 9 * F1 * 1.15
    meths = [("plane, lumped cup (as built)", "lumped", "plane", g0),
             ("plane, dx 2.5 mm", "lumped", "plane", dict(g0, dx=0.0025)),
             ("plane, distributed cup", "dist", "plane", g0),
             ("spherical caps, lumped cup", "lumped", "cap", g0),
             ("spherical caps, distributed cup", "dist", "cap", g0)]
    print("88H at Braden's slide 1.394 m: peaks 2..8 re peak 4 (cents)")
    row("Braden measured (BIAS +-5)", {n: v - BRADEN[4] for n, v in BRADEN.items()}, range(2, 9))
    row("Braden calculated", {n: v - 1 for n, v in {2: -68, 3: 5, 4: 1, 5: 9, 6: 21, 7: 8, 8: 0}.items()},
        range(2, 9))
    L1, L6 = T.position_len(g0, 0), T.position_len(g0, 5)
    hb = huschauer_like(2.06, 0.045)
    hb_out = huschauer_like(3.06, 0.045, 2.06 * 2 / 7)
    res = []
    for tag, cup, bell, g in meths:
        a = peaks2(Bore2(g, g0["slide_len"], cup, bell), fmax)[:8]
        row(tag, re4(a), range(2, 9))
        p1 = re4(peaks2(Bore2(g, L1, cup, bell), fmax)[:8])[2]
        p6 = re4(peaks2(Bore2(g, L6, cup, bell), fmax * 0.75)[:8])[2]
        h_in = re4(peaks2(Bore2(dict(hb, dx=g["dx"]), 1.0, cup, bell), fmax)[:8])[2]
        h_out = re4(peaks2(Bore2(dict(hb_out, dx=g["dx"]), 1.0, cup, bell), fmax * 0.75)[:8])[2]
        res.append((tag, p1, p6, h_in, h_out))
    print("\npeak 2 re peak 4: 88H 1st, 6th, trend | Huschauer-like in, out, trend (Myers -184, -166, +18)")
    for tag, p1, p6, h_in, h_out in res:
        print(f"{tag:46s} {p1:+5.0f} {p6:+5.0f} {p6 - p1:+5.0f} | {h_in:+5.0f} {h_out:+5.0f} {h_out - h_in:+5.0f}")


def legs_geo(r_out):
    g = T.geometry("88h", 4.3e-6)
    return dict(g, slide_closed=T.position_len(g, 0), slide_outer=r_out)


def cmd_legs():
    g0 = T.geometry("88h", 4.3e-6)
    print("peaks 2..8 re peak 4 by position: one cylinder (as built) and two outer legs")
    for pos in range(7):
        for tag, g in (("one cylinder", g0),) + tuple((f"legs r {r * 1e3:.2f}", legs_geo(r))
                                                       for r in (0.00737, T.SLIDE_OUTER_R, 0.00762)):
            L = T.position_len(g, pos)
            fp, _ = T.peaks(T.Bore(g, L), 9 * F1 * 1.15)
            row(f"pos {pos + 1} {tag} ({L:.3f} m)", re4(fp[:8]), range(2, 9))


def cmd_bends():
    """Each chart note's own resonance and its cooperative regime on the position's bore, as
    built and with the outer legs: how far the note moves before the slide's tuning, which is
    the bend the tuning would no longer have to make."""
    old = T.geometry("88h", 4.3e-6)
    rows = []
    for r_out in (T.SLIDE_OUTER_R,):
        new = legs_geo(r_out)
        print(f"\nouter legs r {r_out * 1e3:.2f} mm. midi pos.partial: own peak re note old new (move);"
              " coop old new; the regime's move")
        for midi in sorted(set(T.CHART) | set(T.CHART_SEMI)):
            pos, mode = T.chart_of(midi)
            f = 440.0 * 2 ** ((midi - 69) / 12)
            out = []
            for g in (old, new):
                v = T.Voice(midi, g, T.position_len(g, pos))
                own = 1200 * np.log2(v.w[v.i_note] / (2 * np.pi) / f)
                out.append((own, T.coop_cents(v)))
            (o0, c0), (o1, c1) = out
            mv = (o1 + c1) - (o0 + c0)
            rows.append((r_out, midi, o1 - o0, mv))
            print(f"  {midi} {pos + 1}.{mode}: {o0:+6.0f} {o1:+6.0f} ({o1 - o0:+4.0f}); {c0:+4.0f} {c1:+4.0f};"
                  f" {mv:+4.0f}" + ("   <- moves" if max(abs(o1 - o0), abs(mv)) >= 5 else ""))


def peak_shape(bore, f0):
    """(frequency, height dB re Zc, Q by the 3 dB bandwidth) of the peak nearest f0, on a 0.05 Hz grid."""
    f = np.arange(f0 * 0.85, f0 * 1.15, 0.05)
    Z, _ = bore.walk(f)
    m = 20 * np.log10(np.abs(Z) / bore.Zc_in)
    i = int(np.argmax(m))
    lo = i
    while lo > 0 and m[lo] > m[i] - 3.0:
        lo -= 1
    hi = i
    while hi < len(m) - 1 and m[hi] > m[i] - 3.0:
        hi += 1
    return f[i], m[i], f[i] / max(f[hi] - f[lo], 1e-9)


def cmd_heights():
    """34.15: peaks 1-6 at every position (1st-7th): frequency re n x the position's F, height
    (dB re Zc) and Q; then each re 1st position. Beside Myers's measured direction (King 3B, slide
    out 500 mm: the first six to eight peaks lower, the higher ones raised) and his Huschauer
    frequencies (the only published numbers with the slide out)."""
    g = T.geometry("88h")
    rows = {}
    for pos in range(7):
        L = T.position_len(g, pos)
        F = F1 * 2 ** (-pos / 12)
        fp, _ = T.peaks(T.Bore(g, L), 7 * F * 1.15)
        b = T.Bore(g, L)
        rows[pos] = [peak_shape(b, x) for x in fp[:6]] + [None] * max(0, 6 - len(fp[:6]))
        print(f"pos {pos + 1} (slide {L:.3f} m)  " + "  ".join(
            f"p{n + 1} {c(r[0] / ((n + 1) * F)):+5.0f}c {r[1]:5.1f}dB Q{r[2]:5.1f}" for n, r in enumerate(rows[pos]) if r))
    print("\nre 1st position: height change (dB) and Q ratio, peaks 1-6")
    for pos in range(1, 7):
        print(f"pos {pos + 1}  " + "  ".join(
            f"p{n + 1} {rows[pos][n][1] - rows[0][n][1]:+5.1f}dB Q x{rows[pos][n][2] / rows[0][n][2]:.2f}"
            for n in range(6) if rows[pos][n] and rows[0][n]))
    print("\npeak 2 and 3 re peak 4 (cents), model by position; Huschauer in / out 500 mm (about 6th)")
    for pos in range(7):
        r = rows[pos]
        print(f"pos {pos + 1}: p2 {c(r[1][0] / (2 * r[3][0] / 4)):+5.0f}  p3 {c(r[2][0] / (3 * r[3][0] / 4)):+5.0f}")
    for tag, Lm in (("Huschauer in ", MYERS_IN), ("Huschauer out", MYERS_OUT)):
        print(f"{tag}: p2 {c(Lm[4] / Lm[2]):+5.0f}  p3 {c(Lm[4] / Lm[3]):+5.0f}")


def cmd_suspects():
    """34.15: the coordinator's two suspects for peak 2's slide-out trend, each pushed far on paper:
    the long slide's wall losses (x0, x2, slide only and everywhere) and the slide's join to the bell
    section (no step at the neck; the neck and tuning cone at the slide's radius; the tuning cone
    twice as long). Peak 2 and 3 re peak 4 in 1st and 6th position, and the trend."""
    import modal_sax as MS
    base_k = MS.wavenumber
    g0 = T.geometry("88h")

    def with_loss(fac_slide, fac_rest):
        def k(f, r):
            w = 2 * np.pi * f
            a = 3e-5 * np.sqrt(np.maximum(f, 1.0)) / r
            fac = fac_slide if abs(r - 0.00695) < 1e-9 else fac_rest
            return w / MS.C + (1 - 1j) * a * fac
        return k

    def segs_with(**ch):
        segs = []
        for s in g0["segs"]:
            tag, kind, ln, r0, r1, e = s
            if tag == "neck" and "neck_r" in ch:
                r0 = r1 = ch["neck_r"]
            if tag == "tune" and kind == "CONE":
                if "tune_r0" in ch:
                    r0 = ch["tune_r0"]
                ln = ln * ch.get("tune_scale", 1.0)
            segs.append((tag, kind, ln, r0, r1, e))
        return dict(g0, segs=tuple(segs))

    cases = [("as built", g0, None),
             ("lossless everywhere", g0, (0.0, 0.0)),
             ("slide lossless, rest as built", g0, (0.0, 1.0)),
             ("slide losses x2", g0, (2.0, 1.0)),
             ("losses x2 everywhere", g0, (2.0, 2.0)),
             ("neck at the slide's radius (no step)", segs_with(neck_r=0.00695), None),
             ("neck and tuning cone from the slide's radius", segs_with(neck_r=0.00695, tune_r0=0.00695), None),
             ("tuning cone twice as long", segs_with(tune_scale=2.0), None)]
    print("peak 2 / peak 3 re peak 4 (cents): 1st position, 6th position, trend; Huschauer measured: "
          f"p2 {c(MYERS_IN[4] / MYERS_IN[2]):+.0f} -> {c(MYERS_OUT[4] / MYERS_OUT[2]):+.0f}, "
          f"p3 {c(MYERS_IN[4] / MYERS_IN[3]):+.0f} -> {c(MYERS_OUT[4] / MYERS_OUT[3]):+.0f}")
    for tag, g, loss in cases:
        T._POS_LEN.clear()
        MS.wavenumber = with_loss(*loss) if loss else base_k
        T.S.wavenumber = MS.wavenumber
        try:
            out = []
            for pos in (0, 5):
                L = T.position_len(g, pos)
                fp, _ = T.peaks(T.Bore(g, L), 5 * F1 * 2 ** (-pos / 12) * 1.15)
                out.append((c(fp[1] / (2 * fp[3] / 4)), c(fp[2] / (3 * fp[3] / 4))))
        finally:
            MS.wavenumber = base_k
            T.S.wavenumber = base_k
        (a2, a3), (b2, b3) = out
        print(f"  {tag:46s} p2 {a2:+5.0f} -> {b2:+5.0f} ({b2 - a2:+4.0f})   p3 {a3:+5.0f} -> {b3:+5.0f} ({b3 - a3:+4.0f})")


def cmd_joinfit(n=300, seed=34):
    """34.15-34.16: the join between the slide and the bell section, and the mouthpiece and
    leadpipe, drawn within what the published 88H allows. Braden (thesis, Table 5.1) measured the
    88H and built the template our "88h" is; his reconstruction from the instrument's measured
    impedance (experiment VI, section 9.2) landed within 0.5 mm of that geometry along the
    instrument (discontinuities placed to about 3 mm). So: every radius of the neck, the tuning cone,
    the sleeve and the bell's first cone within +-0.5 mm; their lengths within +-3 mm. The mouthpiece
    and leadpipe were a preset in his template (not fitted); here the cup's volume +-25 % and the
    leadpipe's two radii +-0.3 mm show their weight on peak 2. Each draw is read in 1st position
    against Braden's measured EFP re peak 4 (peaks 2-8, +-5 c) and in 6th for the slide-out trend."""
    rng = np.random.default_rng(seed)
    g0 = T.geometry("88h")
    meas = {k: v - BRADEN[4] for k, v in BRADEN.items()}
    S = [list(x) for x in g0["segs"]]
    rows = []
    for i in range(n):
        s = [list(x) for x in S]
        d = lambda: rng.uniform(-0.0005, 0.0005)  # noqa: E731
        dl = lambda: rng.uniform(-0.003, 0.003)   # noqa: E731
        rn = S[4][3] + d()
        s[4][2] += dl(); s[4][3] = s[4][4] = rn                       # neck
        t0, t1 = S[5][3] + d(), S[5][4] + d()
        s[5][2] += dl(); s[5][3], s[5][4] = t0, t1                    # tuning cone
        s[6][2] += dl(); s[6][3] = s[6][4] = t1                       # sleeve
        b0 = S[7][3] + d()
        s[7][3] = b0                                                  # the bell's first cone
        l0, l1 = S[2][3] + rng.uniform(-0.0003, 0.0003), S[2][4] + rng.uniform(-0.0003, 0.0003)
        s[1][4] = l0; s[2][3], s[2][4] = l0, l1                       # leadpipe
        cv = g0["cup_v"] * rng.uniform(0.75, 1.25)
        g = dict(g0, segs=tuple(tuple(x) for x in s), cup_v=cv)
        T._POS_LEN.clear()
        try:
            a_ = re4(model_peaks(g, 0, 8)[2])
            b_ = re4(model_peaks(g, 5, 4)[2])
        except Exception as e:  # noqa: BLE001
            print(f"  {i}: failed ({e})", flush=True)
            continue
        err = {k: a_[k] - meas[k] for k in range(2, 9)}
        ok28 = all(abs(err[k]) <= 5 for k in range(2, 9))
        ok23 = abs(err[2]) <= 5 and abs(err[3]) <= 5
        rows.append((ok28, ok23, a_, b_, err))
        print(f"  {i:3d} {'2-8' if ok28 else ('2-3' if ok23 else '   ')} 1st err p2..8 " + " ".join(f"{err[k]:+4.0f}" for k in range(2, 9))
              + f" | trend p2 {b_[2] - a_[2]:+4.0f} p3 {b_[3] - a_[3]:+4.0f}"
              + "   neck %.2f, cone %.2f-%.2f, bell %.2f, lp %.2f-%.2f, cup %.1f cm3" % (
                  rn * 1e3, t0 * 1e3, t1 * 1e3, b0 * 1e3, l0 * 1e3, l1 * 1e3, cv * 1e6), flush=True)
    tr = np.array([r[3][2] - r[2][2] for r in rows])
    e2 = np.array([r[4][2] for r in rows])
    print(f"{len(rows)} drawn within the published 88H's tolerance (radii +-0.5 mm, lengths +-3 mm, cup +-25 %, leadpipe +-0.3 mm)")
    print(f"as built 1st-position error p2..8 vs Braden: see `peaks`; drawn: p2 error {e2.min():+.0f} to {e2.max():+.0f} c")
    print(f"peak 2's trend 1st -> 6th over all draws: {tr.min():+.0f} to {tr.max():+.0f} c (as built -101; Huschauer +18)")
    for tag, k in (("peaks 2-8 within 5 c", 0), ("peaks 2 and 3 within 5 c", 1)):
        kt = np.array([r[3][2] - r[2][2] for r in rows if r[k]])
        print(f"kept, {tag}: {len(kt)}" + (f"; trend {kt.min():+.0f} to {kt.max():+.0f} c (median {np.median(kt):+.0f})" if len(kt) else ""))
    if len(rows) > 2:
        print(f"correlation of 1st-position p2 error with the trend {np.corrcoef(e2, tr)[0, 1]:+.2f}")


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    if argv[0] == "suspects":
        cmd_suspects()
        return 0
    if argv[0] == "joinfit":
        cmd_joinfit()
        return 0
    {"peaks": cmd_peaks, "parts": cmd_parts, "check": cmd_check, "methods": cmd_methods,
     "legs": cmd_legs, "bends": cmd_bends, "heights": cmd_heights}[argv[0]]()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
