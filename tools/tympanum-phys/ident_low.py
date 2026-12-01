"""Identify a two-head drum's low structure from decompose.py's table: the heads' tensions
and masses and the shell's depth that put the m = 0 system's modes (heads, the air spring,
the air column's axial modes as masses; no port) on the recorded partials — at rest and,
with each head's tension raised by a free factor, on the hard stroke's first partials.

Five numbers for five rest frequencies fit in more than one way (a tight batter with a loose
resonant head, or the mirror), so both families are fitted and what was NOT used decides:
each head's own m >= 1 modes against the partials seen on that head's microphone, the depth
against a real shell's, the factors against their bounds.

    python -I ident_low.py [out.json]        (DRSKit's kick: the targets below)
"""
import sys, os, json
import numpy as np
from scipy import linalg, optimize, special
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head

A = 0.279
# DRSKit's kick, soft take (decompose.py): the m = 0 partials (Hz, weight)
M0 = [(44.1, 100), (65.6, 100), (100.3, 40), (118.2, 40), (145.0, 40)]
# the hard take's first 50 ms (ESPRIT): the two lowest partials
HARD = (60.9, 85.5)
# partials seen on one side's microphone only (not used in the fit): Hz, the side
ONE_SIDE = [(45.9, 'resonant'), (89.9, 'resonant'), (96.7, 'batter'), (104.7, 'batter')]


def modes(v, nmodes=10, nax=4, gb=1.0, gr=1.0):
    """The m = 0 system's frequencies and shapes: `nmodes` Bessel modes a head, `nax` axial
    modes of the column. Returns f, X and (mb, mr, k0, S, jz, ib, ir)."""
    a = A
    jz = special.jn_zeros(0, nmodes)
    area = np.pi * a * a
    norm = special.jv(1, jz) ** 2
    vol = 2 * special.jv(1, jz) / jz
    k0 = area * norm * (jz / a) ** 2
    S = area * vol
    mb = (v['sigma_b'] + 2 * head.RHO0 * a / jz) * area * norm
    mr = (v['sigma_r'] + 2 * head.RHO0 * a / jz) * area * norm
    kair = head.RHO0 * head.C0 ** 2 / (area * v['depth'])
    n = 2 * nmodes + nax
    M = np.zeros(n); K = np.zeros((n, n))
    ib, ir = slice(0, nmodes), slice(nmodes, 2 * nmodes)
    M[ib], M[ir] = mb, mr
    K[ib, ib] = np.diag(gb * v['T_b'] * k0); K[ir, ir] = np.diag(gr * v['T_r'] * k0)
    s = np.zeros(n); s[ib] = S; s[ir] = -S
    K += kair * np.outer(s, s)
    for q in range(1, nax + 1):
        wn = np.pi * head.C0 * q / v['depth']
        sg = (-1.0) ** q
        u = np.zeros(n); u[ib] = S; u[ir] = -sg * S; u[2 * nmodes + q - 1] = -1.0
        K += 2 * kair * np.outer(u, u)
        M[2 * nmodes + q - 1] = 2 * kair / wn ** 2
    w2, X = linalg.eigh(K, np.diag(M))
    return np.sqrt(np.maximum(w2, 0)) / (2 * np.pi), X, (mb, mr, k0, S, jz, ib, ir)


def f_mn(T, sig, j):
    """A head's own (uncoupled) mode at the Bessel zero `j`, the air's mass on it."""
    return j / (2 * np.pi * A) * np.sqrt(T / (sig + 2 * head.RHO0 * A / j))


def cost(x, names, parts=False):
    v = {n: float(np.exp(xi)) for n, xi in zip(names, x)}
    f, _, _ = modes(v)
    p = {f'm{hz:.0f}': w * abs(np.log(f[i] / hz)) for i, (hz, w) in enumerate(M0)}
    fh, _, _ = modes(v, gb=v['g_b'], gr=v['g_r'])
    p['h1'] = 100 * abs(np.log(fh[0] / HARD[0])); p['h2'] = 100 * abs(np.log(fh[1] / HARD[1]))
    return p if parts else sum(p.values())


def show(v):
    f, X, (mb, mr, k0, S, jz, ib, ir) = modes(v)
    print('   m = 0 modes:', np.round(f[:8], 1))
    fh, _, _ = modes(v, gb=v['g_b'], gr=v['g_r'])
    print('   hard stroke:', np.round(fh[:6], 1))
    for i in range(5):
        x = X[:, i]
        kb, kr = np.dot(mb, x[ib] ** 2), np.dot(mr, x[ir] ** 2)
        print(f'   {f[i]:6.1f} Hz: kinetic energy batter {kb:.2f}, resonant {kr:.2f}, air {1 - kb - kr:.2f}; '
              f'volume batter {np.dot(S, x[ib]):+.3f}, resonant {np.dot(S, x[ir]):+.3f}')
    zs = [('(1,1)', 3.8317), ('(2,1)', 5.1356), ('(3,1)', 6.3802), ('(1,2)', 7.0156), ('(4,1)', 7.5883), ('(2,2)', 8.4172)]
    own = {}
    for nm, T, s in (('batter', v['T_b'], v['sigma_b']), ('resonant', v['T_r'], v['sigma_r'])):
        own[nm] = [f_mn(T, s, j) for _, j in zs]
        print(f'   {nm}: ' + '  '.join(f'{z} {x:.1f}' for (z, _), x in zip(zs, own[nm])))
    miss = [min(abs(np.log(np.array(own[side]) / hz))) * 100 for hz, side in ONE_SIDE]
    print('   one-side partials ' + ', '.join(f'{hz} ({side})' for hz, side in ONE_SIDE)
          + ': nearest own mode off by ' + ', '.join(f'{m:.1f} %' for m in miss))
    return float(np.mean(miss))


if __name__ == '__main__':
    names = ['T_b', 'T_r', 'sigma_b', 'sigma_r', 'depth', 'g_b', 'g_r']
    out = {}
    for label, tb, tr in (('tight batter', (900, 8000), (100, 900)), ('tight resonant', (100, 900), (900, 8000))):
        bounds = dict(T_b=tb, T_r=tr, sigma_b=(0.25, 2.5), sigma_r=(0.18, 2.5), depth=(0.30, 0.56),
                      g_b=(1.0, 6.0), g_r=(1.0, 6.0))
        bb = [(np.log(bounds[n][0]), np.log(bounds[n][1])) for n in names]
        r = optimize.differential_evolution(cost, bb, args=(names,), seed=1, maxiter=200, tol=1e-7, popsize=16)
        v = {n: float(np.exp(x)) for n, x in zip(names, r.x)}
        print(f'== {label}: cost {r.fun:.2f}  ' + ' '.join(f'{k}={x:.4g}' for k, x in v.items()), flush=True)
        miss = show(v)
        v.update(port_r=0.0, port_mix=0.0)
        out[label] = dict(cost=float(r.fun), one_side_miss=miss, params=v)
    if len(sys.argv) > 1:
        json.dump(out, open(sys.argv[1], 'w'), indent=1)
