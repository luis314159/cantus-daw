"""How much one stroke differs from the next, through the kit (the same velocity twelve times,
four seconds apart): the level's spread and the spectrum's (third octaves of the first
200 ms, each stroke against the mean of all, the bands within 40 dB of the top), per piece.
The recorded kits' own, for the measure (`docs/round43/tympanum-plan.md` §3): a kick's level
0.21–0.34 dB from stroke to stroke, a tom's spectrum 0.85–1.5 dB, 1.4–2.0 dB in general.

    python -I variation.py [velocity, default 100]
"""
import sys, os
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import groove

SR = 48000
CS = 1000 * 2.0 ** (np.arange(-14, 12) / 3)
PIECES = [(36, 'kick'), (38, 'snare'), (48, 'tom 1'), (45, 'tom 2'), (41, 'tom 3')]


def thirds(x):
    S = np.abs(np.fft.rfft(x * np.hanning(len(x)), 1 << 15)) ** 2
    f = np.fft.rfftfreq(1 << 15, 1 / SR)
    return np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in CS])


if __name__ == '__main__':
    vel = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    for key, label in PIECES:
        x = groove.model(7, [(4.0 * i, key, vel) for i in range(12)])
        T = np.array([thirds(x[int(4.0 * i * SR):int(4.0 * i * SR) + int(0.2 * SR)]) for i in range(12)])
        lv = 10 * np.log10(np.sum(10 ** (T / 10), axis=1))
        keep = T.mean(axis=0) > T.mean(axis=0).max() - 40
        spec = np.sqrt(np.mean((T[:, keep] - T[:, keep].mean(axis=0)) ** 2))
        print(f'{label:6s} velocity {vel}: the level {np.std(lv):.2f} dB from stroke to stroke, the spectrum {spec:.2f} dB')
