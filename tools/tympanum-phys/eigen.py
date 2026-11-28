"""The drum's linear modes without rendering: the heads' m = 0 modes, the shell's air spring
and the port as one mass-spring system (its eigenfrequencies and each one's share on the
batter head, the resonant head and the port), and the batter's uncoupled m >= 1 modes — to
set beside decompose.py's table of a recorded drum.

    python -I eigen.py [fit.json]
"""
import sys, os, json
import numpy as np
from scipy import linalg
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head


def linear_modes(p, fmax=260.0):
    d = head.Drum(dict(p))
    b, r = d.b, d.r
    ib = np.nonzero(b.m == 0)[0]
    nb, nr = len(ib), len(r.j)
    port = d.Ap > 0
    n = nb + nr + (1 if port else 0)
    M = np.zeros(n); K = np.zeros((n, n)); s = np.zeros(n)
    M[:nb] = b.mass[ib]; M[nb:nb + nr] = r.mass
    K[np.arange(nb), np.arange(nb)] = b.T0 * b.k0[ib]
    K[np.arange(nb, nb + nr), np.arange(nb, nb + nr)] = r.T0 * r.k0
    s[:nb] = b.S[ib]; s[nb:nb + nr] = -r.S
    if port:
        M[-1] = d.mp; s[-1] = -d.Ap
    K += d.kair * np.outer(s, s)
    w2, V = linalg.eigh(K, np.diag(M))
    out = []
    for k in range(n):
        f = np.sqrt(max(w2[k], 0)) / (2 * np.pi)
        if f > fmax:
            break
        e = M * V[:, k] ** 2
        out.append((f, e[:nb].sum() / e.sum(), e[nb:nb + nr].sum() / e.sum(), (e[-1] / e.sum()) if port else 0.0))
    others = sorted((f, int(m)) for f, m in zip(b.f0, b.m) if m > 0 and f < fmax)
    return out, others


if __name__ == '__main__':
    p = dict(head.KICK)
    if len(sys.argv) > 1:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import fit_kick
        v = {n: s for n, s, *_ in fit_kick.PARAMS}
        v.update(json.load(open(sys.argv[1]))['params'])
        p = fit_kick.kick_params(v)
    sym, others = linear_modes(p)
    print('m = 0 system:   Hz   batter  resonant  port (energy shares)')
    for f, eb, er, ep in sym:
        print(f'              {f:6.1f}   {eb:5.2f}    {er:5.2f}   {ep:5.2f}')
    print('batter m >= 1:', ' '.join(f'{f:.0f}(m{m})' for f, m in others))
