"""A groove through the kit itself (Pulsus with the studio kit's pads: the same voice the app
plays, strokes falling on heads that still ring, the pieces hearing each other), under
model 7 and under model 6, beside the same groove put together from DRSKit's recorded
strokes (each piece's close microphones summed, the take nearest each velocity).

    python -I groove.py <mics dir> <out dir> [ritmo|redoble]

Writes <name>-figura-{grabado,modelo7,modelo6}.wav, each at the recorded one's RMS.
"""
import sys, os, subprocess, tempfile
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust

SR = 48000
TEST = 'pulsus::struck::kit::tests::groove_render'
# key: (articulation, microphones, takes: lowest and highest file number)
REC = {36: ('Kdrum_without_contact', ('Kdrum_front', 'Kdrum_back'), 3, 29), 38: ('Snare', ('Snare_top', 'Snare_bottom'), 4, 29),
       48: ('Tom1', ('Tom1',), 2, 27), 45: ('Tom2', ('Tom2',), 3, 30), 41: ('Tom3', ('Tom3',), 2, 30)}
BPM = 96.0
# (sixteenth, key, velocity): two bars of a rock beat with ghost notes and a fill
PATTERN = [(0, 36, 118), (4, 38, 112), (6, 36, 70), (7, 38, 30), (8, 36, 115), (10, 36, 92), (12, 38, 115), (14, 38, 26), (15, 38, 36),
           (16, 36, 118), (19, 36, 88), (20, 38, 112), (22, 38, 28), (23, 38, 40), (24, 36, 115), (26, 38, 96),
           (28, 48, 108), (29, 48, 96), (30, 45, 112), (31, 41, 116), (32, 36, 124), (32, 38, 120),
           (36, 38, 60), (38, 38, 80), (40, 36, 110), (40, 48, 100), (42, 45, 104), (44, 41, 110), (46, 41, 118), (48, 36, 126)]

# a roll: thirty-second notes on the snare swelling over a bar, then down the toms, and a kick
ROLL = ([(i * 0.5, 38, int(30 + 80 * i / 31)) for i in range(32)]
        + [(16 + i * 0.5, 48, 96 + 2 * i) for i in range(6)] + [(19 + i * 0.5, 45, 100 + 2 * i) for i in range(6)]
        + [(22 + i * 0.5, 41, 104 + 2 * i) for i in range(4)] + [(24, 36, 124), (24, 38, 118)])
PATTERNS = dict(ritmo=PATTERN, redoble=ROLL)


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def model(gen, pattern):
    d = tempfile.mkdtemp(prefix='groove-')
    pat, out = os.path.join(d, 'p.txt'), os.path.join(d, 'o.f32')
    open(pat, 'w').write('\n'.join(f'{t:.6f} {k} {v}' for t, k, v in pattern) + '\n')
    env = dict(os.environ, CANTUS_STRUCK_OUT=out, CANTUS_GROOVE=pat, CANTUS_GROOVE_MODEL=str(gen))
    r = subprocess.run([rust.exe(), '--ignored', '--exact', TEST], env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    if r.returncode != 0 or not os.path.exists(out):
        raise RuntimeError(r.stdout[-1500:] + r.stderr[-1500:])
    return np.fromfile(out, dtype='<f4').astype(float)


def recorded(root, pattern, n):
    y = np.zeros(n)
    for t, key, vel in pattern:
        art, mics, lo, hi = REC[key]
        take = int(round(lo + (hi - lo) * (vel - 1) / 126.0))
        x = None
        for m in mics:
            a, sr = sf.read(os.path.join(root, m, art, f'{take:02d}.wav'), always_2d=True)
            a = a.mean(axis=1)
            x = a if x is None else x[:min(len(x), len(a))] + a[:min(len(x), len(a))]
        if sr != SR:
            x = signal.resample_poly(x, SR, sr)
        x = x[max(onset(x) - 24, 0):]
        at = int(t * SR)
        y[at:at + len(x)] += x[:n - at]
    return y


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[2]
    name = sys.argv[3] if len(sys.argv) > 3 else 'ritmo'
    s16 = 60.0 / BPM / 4
    pattern = [(i * s16, k, v) for i, k, v in PATTERNS.get(name, PATTERN)]
    seven, six = model(7, pattern), model(6, pattern)
    rec = recorded(root, pattern, len(seven))
    rms = lambda x: np.sqrt(np.mean(x ** 2))
    files = dict(grabado=rec, modelo7=seven * rms(rec) / rms(seven), modelo6=six * rms(rec) / rms(six))
    peak = max(np.abs(x).max() for x in files.values())
    os.makedirs(out, exist_ok=True)
    for kind, x in files.items():
        sf.write(os.path.join(out, f'{name}-figura-{kind}.wav'), x / peak * 0.89, SR, 'PCM_24')
    print('written', out, {k: round(20 * np.log10(rms(v) + 1e-12), 1) for k, v in dict(recorded=rec, model7=seven, model6=six).items()})
