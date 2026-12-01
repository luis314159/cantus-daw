"""What the struck drum does not make: per third octave from 400 Hz up and per stretch of
time (0-5, 5-20, 20-60, 60-200 ms), the recording's energy less the model's (dB re the
contact force's energy in that band, the model level-matched to the recording under 125 Hz),
on both microphones and at three strokes. If the numbers agree across the strokes, the
missing part is a linear path from the force (the click and the dense field it feeds).

    python -I residual.py <mics dir> <params.json[:key]> [name=value ...]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track

TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
CS = 1000 * 2.0 ** (np.arange(-4, 11) / 3)
WINS = [(0, 5), (5, 20), (20, 60), (60, 200)]


def band(x, sr, c):
    sos = signal.butter(3, [c / 2 ** (1 / 6), min(c * 2 ** (1 / 6), 0.45 * sr)], 'bandpass', fs=sr, output='sos')
    return signal.sosfilt(sos, x)


def energies(x, sr):
    return np.array([[np.sum(band(x, sr, c)[int(a * sr / 1000):int(b * sr / 1000)] ** 2) + 1e-30 for a, b in WINS] for c in CS])


def low(x, sr):
    sos = signal.butter(4, [40, 125], 'bandpass', fs=sr, output='sos')
    return np.sum(signal.sosfilt(sos, x[:int(0.3 * sr)]) ** 2)


def analyse(root, p, sp):
    """{(take, side): (residual energy [band, window] in the model's units, force energy [band], model's share)}"""
    out = {}
    for name, take in TAKES:
        o = rust.render(p, sp[name], 0.5)
        k = max(track.onset(o['batter']) - 24, 0)
        xs = {}
        for side, mic in head.REC.items():
            x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
            xs[side] = x.mean(axis=1)
        o0 = max(min(track.onset(x) for x in xs.values()) - int(0.0005 * sr), 0)
        ef = np.array([np.sum(band(o['force'], 48000, c) ** 2) + 1e-30 for c in CS])
        for side in ('batter', 'resonant'):
            m, r = o[side][k:], xs[side][o0:]
            g = low(m, 48000) / low(r, sr)          # the recording in the model's units
            em, er = energies(m, 48000), energies(r, sr) * g
            out[name, side] = (np.maximum(er - em, 1e-30), ef, em / er, g)
    return out


if __name__ == '__main__':
    p, sp = render_kick.params(sys.argv[2:])
    res = analyse(sys.argv[1], p, sp)
    for side in ('batter', 'resonant'):
        print(f'== {side}: the residual re the force, dB — pp / mf / ff per window {WINS} ms  (in brackets: the model\'s share of the recording, dB, at ff)')
        for i, c in enumerate(CS):
            cells = []
            for w in range(len(WINS)):
                cells.append('/'.join(f'{10 * np.log10(res[n, side][0][i, w] / res[n, side][1][i]):4.0f}' for n, _ in TAKES))
            sh = ' '.join(f'{10 * np.log10(res["ff", side][2][i, w]):+4.0f}' for w in range(len(WINS)))
            print(f' {c:6.0f}  ' + '   '.join(cells) + f'   [{sh}]')
