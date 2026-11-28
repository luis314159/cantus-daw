"""Who rings after a stroke: the partials of a take's late part (100-700 ms) seen by every
microphone of the kit at once. A partial that stands highest on a tom's microphone is that
tom answering in sympathy; one on the overheads and the room microphones alone is the room.

    python -I who.py <mics dir> <articulation> <take> [fmax] [from ms] [to ms]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


if __name__ == '__main__':
    root, art, take = sys.argv[1:4]
    fmax = float(sys.argv[4]) if len(sys.argv) > 4 else 400
    t0 = float(sys.argv[5]) if len(sys.argv) > 5 else 100
    t1 = float(sys.argv[6]) if len(sys.argv) > 6 else 700
    mics = sorted(os.listdir(root))
    X, o = {}, None
    for m in mics:
        x, sr = sf.read(os.path.join(root, m, art, take + '.wav'), always_2d=True)
        X[m] = x
    own = [m for m in mics if m.lower().startswith(art[:3].lower())] or mics
    o = min(onset(X[m].mean(axis=1)) for m in own)
    N = 1 << 19
    f = np.fft.rfftfreq(N, 1 / sr)
    keep = (f > 30) & (f < fmax)
    S = {}
    for m in mics:
        x = X[m][:, 0] if X[m].shape[1] > 1 else X[m][:, 0]
        s = x[o + int(t0 * sr / 1000):o + int(t1 * sr / 1000)]
        S[m] = 20 * np.log10(np.abs(np.fft.rfft(s * np.hanning(len(s)), N)) / len(s) * 4 + 1e-12)[keep]
    f = f[keep]
    print(f'{art} take {take}, {t0:.0f}-{t1:.0f} ms; each microphone\'s level (dB FS of a partial); its own peaks marked *')
    allp = set()
    P = {}
    for m in mics:
        pk, _ = signal.find_peaks(S[m], prominence=8, distance=int(1.5 / (f[1] - f[0])))
        pk = [k for k in pk if S[m][k] > S[m].max() - 45]
        P[m] = pk
        allp.update(pk)
    # merge peaks within 1 Hz
    cl = []
    for k in sorted(allp):
        if cl and f[k] - f[cl[-1][-1]] < 1.0:
            cl[-1].append(k)
        else:
            cl.append([k])
    print('    Hz   ' + ' '.join(f'{m[:9]:>9}' for m in mics))
    for c in cl:
        lo, hi = c[0] - 2, c[-1] + 3
        cells = []
        for m in mics:
            v = S[m][lo:hi].max()
            cells.append(f'{v:8.0f}{"*" if any(lo <= k < hi for k in P[m]) else " "}')
        kc = max(c, key=lambda k: max(S[m][k] for m in mics))
        print(f' {f[kc]:6.1f}  ' + ' '.join(cells))
