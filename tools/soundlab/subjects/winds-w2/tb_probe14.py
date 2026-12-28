"""Round 14 (`docs/winds/w2-brass.md` section 14): is the bore's flat second resonance a fault?

Braden (PhD thesis, Edinburgh 2006, Fig. 8.4) measured the Conn 88H's input impedance with BIAS
(slide in, F = 58.3 Hz) and computed it from the same bore (table 5.1, which `SEGS_88H` follows):
the equivalent fundamental pitch EFP(n) = 1200 log2(f_n / (n F)) of each peak. His peak 2 is
flat of peaks 3-4 in the measurement too ("for each trombone the second peak is rather flat",
section 7.2.1); his experiment VII moves it from 112.0 to 115.0 Hz as a design change.

    python -I tb_probe14.py efp                 # the model's EFP in first position against Braden's
    python -I tb_probe14.py suspects            # peak 2 - peak 4 as the three suspects move
    python -I tb_probe14.py positions           # the slide lengths of positions 1-7, EFP per position
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import lip_trombone as T  # noqa: E402

F_REF = 58.3
# Braden 2006 Fig. 8.4, read by eye (+-3 cents; his error bars +-5): peaks 2-13, cents re n x 58.3 Hz
BRADEN_MEAS = {2: -53, 3: 6, 4: 10, 5: 44, 6: 28, 7: 25, 8: 34, 9: 37, 10: 47, 11: 60, 12: 47, 13: 57}
BRADEN_CALC = {2: -68, 3: 5, 4: 1, 5: 9, 6: 21, 7: 8, 8: 0, 9: 26, 10: 40, 11: 35, 12: 40, 13: 45}


def efp(g, slide_len, F=F_REF, n_max=13):
    """{peak number: cents re n F}; peak 1 is the bore's lowest (the pedal's missing one)."""
    fp, _ = T.peaks(T.Bore(g, slide_len), (n_max + 1) * F * 1.1)
    return {n: 1200 * np.log2(fp[n - 1] / (n * F)) for n in range(2, min(n_max, len(fp)) + 1)}, fp


def show(tag, e, ref=4):
    r = e[ref]
    print(f"{tag:34s} " + " ".join(f"{e[n] - r:+4.0f}" for n in sorted(e)))


def cmd_efp():
    g = T.geometry("88h", 4.3e-6)
    e, fp = efp(g, g["slide_len"])
    print("relative to peak 4 (cents), peaks 2..13")
    show("Braden measured (BIAS)", BRADEN_MEAS)
    show("Braden calculated (11 modes)", BRADEN_CALC)
    show("model, Braden's slide 1.394 m", e)
    print("peak 2 Hz: model %.1f; Braden calculated (spherical) 112.0" % fp[1])


def cmd_suspects():
    g0 = T.geometry("88h", 4.3e-6)
    L = g0["slide_len"]

    def p24(g):
        e, _ = efp(g, L, n_max=6)
        return e[2] - e[4], e[3] - e[4], e[5] - e[4]

    def segs_with(i, **kw):
        s = [list(x) for x in g0["segs"]]
        for k, v in kw.items():
            s[i][{"len": 2, "r0": 3, "r1": 4, "eps": 5}[k]] = v
        return dict(g0, segs=tuple(tuple(x) for x in s))

    print("peak 2, 3, 5 re peak 4 (cents); Braden measured -63, -4, +34")
    print("%-44s %+5.0f %+5.0f %+5.0f" % (("as built",) + p24(g0)))
    for cv in (2e-6, 6e-6, 9e-6):
        print("%-44s %+5.0f %+5.0f %+5.0f" % ((f"cup volume {cv * 1e6:.0f} cm3",) + p24(dict(g0, cup_v=cv))))
    # the mouthpiece and leadpipe split (Braden's element 1 is one measured list, 26.145 cm)
    for bb_len, bb_r1 in ((0.050, 0.0045), (0.085, 0.0055), (0.068, 0.0060)):
        g = segs_with(1, len=bb_len, r1=bb_r1)
        g = dict(g, segs=tuple(tuple(x) if i != 2 else (x[0], x[1], 0.2525 - 0.007 - bb_len, bb_r1, x[4], x[5])
                               for i, x in enumerate(g["segs"])))
        print("%-44s %+5.0f %+5.0f %+5.0f" % ((f"backbore {bb_len * 100:.1f} cm to r {bb_r1 * 1e3:.1f} mm",) + p24(g)))
    # the bell's low end: the first Bessel section's flare and the throat cone
    for eps in (0.9, 1.6):
        print("%-44s %+5.0f %+5.0f %+5.0f" % ((f"bell section 11 flare {eps}",) + p24(segs_with(8, eps=eps))))
    for eps in (0.7, 1.1):
        print("%-44s %+5.0f %+5.0f %+5.0f" % ((f"bell section 12 flare {eps}",) + p24(segs_with(9, eps=eps))))
    for r in (0.0100, 0.0115):
        print("%-44s %+5.0f %+5.0f %+5.0f" % ((f"bell throat r {r * 1e3:.1f} mm",) + p24(segs_with(7, r0=r, r1=r + 0.0005))))


def position_len(g, pos, F=58.27):
    """The slide length that tunes peak 4 to 4 F 2^(-pos/12): a position set by its B-flat 3-class
    resonance (Braden: the fourth is the one players tune by)."""
    tgt = 4 * F * 2 ** (-pos / 12)
    lo, hi = 0.5, 4.0
    for _ in range(40):
        mid = 0.5 * (lo + hi)
        fp, _ = T.peaks(T.Bore(g, mid), tgt * 1.6)
        if fp[3] > tgt:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def cmd_positions():
    g = T.geometry("88h", 4.3e-6)
    print("position: slide m (extension per side cm); peaks 2..8 re peak 4 (cents)")
    L1 = None
    for pos in range(7):
        L = position_len(g, pos)
        L1 = L1 or L
        e, _ = efp(g, L, F=58.27 * 2 ** (-pos / 12), n_max=8)
        print(f"{pos + 1}: {L:.3f} m ({(L - L1) / 2 * 100:5.1f}) " + " ".join(f"{e[n] - e[4]:+4.0f}" for n in sorted(e)))


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    {"efp": cmd_efp, "suspects": cmd_suspects, "positions": cmd_positions}[argv[0]]()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
