"""vent71.py (round 32, step 2): the register vents from the sources, on the critical cells only.

THE VENT MODELS (each quantity beside its source; none fitted to our cells)
  M0  present: every vent radius 2.0 mm, chimney 8 mm, Keefe 1990's linear losses (v32). Unsourced. Its cells
      are the node-body and node-body+neck runs already made (node64-*, neck67-*, full62-*).
  M1  sourced geometry, linear: neck vent radius 0.85 mm, chimney 4.0 mm; body vent radius 1.4 mm, chimney
      4.0 mm (Szwarcberg, Colinot, Vergez & Jousserand 2025, Acta Acustica 9:57, Table 1: measured on a soprano;
      alto and tenor are not published, the soprano carried as the nearest). Keefe's linear losses kept.
  M2  M1 plus the level-dependent resistance of a sharp-edged side hole (Dalmont et al. 2002, as printed by
      Szwarcberg et al. 2024 JASA 156:726, Eq. 11): the shunt's specific resistance grows by Kh vRMS / c0,
      Kh = 0.5. vRMS, the acoustic velocity in the vent, is found per cell by one quasi-linear step: the
      mouthpiece pressure the M1 run plays (the loop's p, in closing-pressure units, x PM = 5.168 kPa: the
      clarinet's, Szwarcberg et al. 2026 MSSP 254:114360, carried; no saxophone value is published), taken to
      the vent through the bore at each of the note's first 8 harmonics (the walk with the vent open), then the
      vent's own velocity with its resistance solved to a fixed point. The series term (Ka Zc / 4) is left
      out: it scales with (b/a)^2, under 5 % of the shunt's here.
  The places are the arms': body vent at each fingering's mode-2 node (the base) for alto 65-71 / tenor 60-66;
  the neck vent at 0.03 / 0.02 m (arm "n03") or at each neck fingering's node (arm "nnode").

WHAT THE PHYSICS SAYS BEFORE THE RUN (written before any cell of this script was run)
  Inertance per unit area of the vent, te / b^2 (te = t + b (1.40 - 0.58 (b/a)^2)): present ~2.7 /mm;
  M1 neck ~7.2 /mm (x2.7), M1 body ~3.0 /mm (x1.1). A heavier vent is a weaker shunt: it lowers and damps
  mode 1 less, and shifts mode 2 less.
  (a) M1, body notes (alto 71, tenor 65-66): little change (x1.1); at most a few more silent cells.
  (b) M1, neck notes, arm n03 (vent above mode 2's node): mode 2 is raised less, so the cells sit less sharp
      and the out-of-limit cells (alto 72-74 at -80..-130, alto 79-80, tenor 67-69, 75) move toward K; but
      mode 1 is suppressed less, so some cells may stop speaking.
  (c) M1, neck notes, arm nnode (vent at the node): mode 2 hardly moves either way; mode 1 is suppressed
      less, so the silent cells (alto 72-74 off mf, tenor 67-69) are expected to stay silent or grow.
  (d) M2 against M1: the resistance damps mode 1's peak (what lets the clarinet's second register exist at
      all, Szwarcberg 2024) and, at high velocity, makes the narrow hole act closed. At the node the playing
      frequency's pressure at the vent is smallest, so M2 should change the nnode arm least and the n03 arm
      most; and more at ff than at pp (vRMS grows with level).
  Limits of the test: the loop is linear in the bore, so M2 is a resistance per cell at the cell's own level,
  not a time-varying one; mode 1's competition in the attack is not captured.

THE CELLS (chosen before the run; used to choose): alto 71-74, 79, 80; tenor 65-69, 75; at pp, mf, ff.
Alto 71 and tenor 65, 66 are body notes (the same in both arms). Everything else (the other 248 cells) is held
out for the full run.

    vent71.py <model M1|M2> <arm n03|nnode> <cells inst:midi,...> [dyns]
    (M2 runs M1 first on the same cell, for its pressure; both lines are printed.)
"""
import math
import sys
import time

import numpy as np

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import node64 as N  # noqa: E402

W, S = N.W, N.S
CAV = 1.24
NECK03 = {"alto": 0.03, "tenor": 0.02}
GEOM = {"neck": (0.00085, 0.0040), "body": (0.0014, 0.0040)}
KH, PM, RHO_C = 0.5, 5168.0, S.RHO * S.C
_last = {}
_loop = S.loop


def _rec_loop(*a, **k):
    out = _loop(*a, **k)
    _last["P"] = out[0]
    return out


S.loop = _rec_loop
_geometry = S.geometry


def _geom(inst, p=None):
    g = _geometry(inst, p)
    vm = (p or {}).get("_vent")
    if vm:
        g["reg_r"], g["reg_t"] = vm["r"], vm["t"]
        g["reg_xi_nl"] = vm.get("xi", 0.0)
    return g


S.geometry = _geom
_hole_z = S.Horn.hole_z


def _hz(self, f, b, a, is_open, t=None, vent=False):
    z = _hole_z(self, f, b, a, is_open, t, vent)
    if vent and is_open and self.g.get("reg_xi_nl"):
        z = z + RHO_C / (np.pi * b * b) * self.g["reg_xi_nl"]
    return z


S.Horn.hole_z = _hz


def is_neck(inst, midi):
    h = S.Horn(S.geometry(inst, W.V64))
    return h.note_holes(440.0 * 2 ** ((midi - 69) / 12), 2) >= S.NECK_FROM


def place_params(inst, midi, arm):
    base = dict(W.V64, mp_vol={"alto": CAV, "tenor": CAV})
    if not is_neck(inst, midi):
        x, *_ = N.node_m(dict(base, body_vent=None), inst, midi)
        return dict(base, body_vent={"alto": x, "tenor": x}), "body", x
    bx, *_ = N.node_m(dict(base, body_vent=None), inst, 65 if inst == "alto" else 60)
    base["body_vent"] = {"alto": bx, "tenor": bx}
    if arm == "n03":
        x = NECK03[inst]
    else:
        x, *_ = N.node_m(dict(base, body_vent=None), inst, midi)
    return dict(base, neck_at={**NECK03, inst: x}), "neck", x


def vent_velocity(p, inst, midi, P_loop):
    """vRMS (m/s) in the vent for the loop's mouthpiece pressure (closing-pressure units), M1's vent."""
    S._VOICES.clear()
    h = S.Horn(S.geometry(inst, p))
    f0 = 440.0 * 2 ** ((midi - 69) / 12)
    sr2 = S.SR * S.OS
    x = np.asarray(P_loop[int(0.45 * sr2):int(0.85 * sr2)], float) * PM
    win = np.hanning(len(x))
    X = np.fft.rfft(x * win) * 2 / np.sum(win)
    fr = np.fft.rfftfreq(len(x), 1 / sr2)
    k1 = int(np.argmax(np.abs(X[(fr > f0 * 0.8) & (fr < f0 * 1.25)]))) + int(np.searchsorted(fr, f0 * 0.8))
    f1 = fr[k1]
    harm = []
    for n in range(1, 9):
        j = int(round(n * f1 / (fr[1] - fr[0])))
        if j < len(X):
            harm.append((fr[j], abs(X[j - 2:j + 3]).max()))
    F = np.array([q[0] for q in harm])
    A = np.array([q[1] for q in harm])
    n_open = h.note_holes(f0, 2)
    zin, _, shunts = h.walk(F, n_open, 2)
    g = h.g                                                # the vent's index exactly as `Horn.walk` finds it
    if g.get("neck_from") is not None and n_open >= g["neck_from"]:
        reg_i = int(np.clip(round(g["neck_at"] / h.dx), 0, len(h.x) - 1))
    else:
        reg_i = int(np.clip(round(g["body_vent"] / h.dx), 1, len(h.x) - 1))
    r = h.g["r_in"]
    Zc = S.RHO * S.C / (np.pi * r * r)
    k = S.wavenumber(F, r)
    pr = np.ones(len(F), complex)
    U = pr / zin
    cs, sn = np.cos(k * h.mp_len), np.sin(k * h.mp_len)
    pr, U = cs * pr - 1j * Zc * sn * U, -1j * sn / Zc * pr + cs * U
    for i in range(reg_i):
        if shunts[i] is not None:
            U = U - pr / shunts[i][0]
        rr = h.r[i]
        Zc = S.RHO * S.C / (np.pi * rr * rr)
        k = S.wavenumber(F, rr)
        cs, sn = np.cos(k * h.dx), np.sin(k * h.dx)
        pr, U = cs * pr - 1j * Zc * sn * U, -1j * sn / Zc * pr + cs * U
    pv = np.abs(pr) * A                                    # the pressure amplitude at the vent, per harmonic
    b, t = h.g["reg_r"], h.g["reg_t"]
    a = h.r[reg_i]
    kk = 2 * np.pi * F / S.C
    te = t + b * (1.40 - 0.58 * (b / a) ** 2)
    z_lin = h.hole_z(F, b, a, True, t=t, vent=True) / (RHO_C / (np.pi * b * b))   # specific, re rho c
    xi = 0.0
    for _ in range(40):
        v = pv / (RHO_C * np.abs(z_lin + xi))
        vrms = float(np.sqrt(np.sum(v ** 2) / 2))
        xi = 0.5 * xi + 0.5 * KH * vrms / S.C
    return vrms, xi, float(np.abs(pr[0])), te, kk


def main(model, arm, cells, dyns):
    for inst, midi in cells:
        p0, which, x = place_params(inst, midi, arm)
        r, t = GEOM[which]
        p1 = dict(p0, _vent={"r": r, "t": t})
        for dyn in dyns:
            t0 = time.time()
            S._VOICES.clear()
            s1, _ = W.cell(p1, inst, midi, dyn)
            print(f"cav {CAV:.3f} M1-{arm} ({which} {x:.3f}) | {inst} {midi} {dyn} | {s1} | {time.time() - t0:.0f} s",
                  flush=True)
            if model == "M2":
                vrms, xi, tr1, *_ = vent_velocity(p1, inst, midi, _last["P"])
                p2 = dict(p0, _vent={"r": r, "t": t, "xi": xi})
                t0 = time.time()
                S._VOICES.clear()
                s2, _ = W.cell(p2, inst, midi, dyn)
                print(f"cav {CAV:.3f} M2-{arm} ({which} {x:.3f} vrms {vrms:.1f} xi {xi:.3f}) | {inst} {midi} {dyn} | "
                      f"{s2} | {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    model, arm = sys.argv[1], sys.argv[2]
    cells = [(c.split(":")[0], int(c.split(":")[1])) for c in sys.argv[3].split(",")]
    dyns = (sys.argv[4] if len(sys.argv) > 4 else "pp,mf,ff").split(",")
    main(model, arm, cells, dyns)
