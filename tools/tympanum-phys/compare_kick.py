"""A parameter set's kick beside the recording, on both microphones and at three strokes:
third octaves (model less recording, each level-matched over 40 Hz-10 kHz), and the level
steps from the soft take. Rendered by the Rust voice.

    python -I compare_kick.py <mics dir> <params.json[:key]> [name=value ...] [--wav <dir> <tag>]
"""
import sys, os
import numpy as np, soundfile as sf
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track

TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
CS = 1000 * 2.0 ** (np.arange(-14, 11) / 3)


def thirds(x, sr, secs=0.6):
    x = x[:int(secs * sr)]
    S = np.abs(np.fft.rfft(x, 1 << 17)) ** 2
    f = np.fft.rfftfreq(1 << 17, 1 / sr)
    return np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in CS])


if __name__ == '__main__':
    args = sys.argv[2:]
    wav = None
    if '--wav' in args:
        i = args.index('--wav'); wav = (args[i + 1], args[i + 2]); args = args[:i] + args[i + 3:]
    p, sp = render_kick.params(args)
    print('       ' + ' '.join(f'{c:5.0f}' for c in CS))
    lv = {}
    for name, take in TAKES:
        o = rust.render(p, sp[name], 1.5)
        k = track.onset(o['batter'])
        f = o['force']; on = np.nonzero(f > 0)[0]
        xs = {}
        for side, mic in head.REC.items():
            x, sr = sf.read(os.path.join(sys.argv[1], mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
            xs[side] = x.mean(axis=1)
        o0 = min(track.onset(x) for x in xs.values())
        for side in ('batter', 'resonant'):
            a, b = thirds(o[side][k:], 48000), thirds(xs[side][o0:], sr)
            lv[name, side] = (10 * np.log10(np.sum(10 ** (a / 10))), 10 * np.log10(np.sum(10 ** (b / 10))))
            d = (a - lv[name, side][0]) - (b - lv[name, side][1])
            print(f'{name} {side[:3]}: ' + ' '.join(f'{x:+5.0f}' for x in d) + f'   rms {np.sqrt(np.mean(d[:22] ** 2)):.1f} dB')
            if wav:
                y = o[side]
                sf.write(os.path.join(wav[0], f'kick-{wav[1]}-{name}-{side}.wav'), y, 48000, 'FLOAT')
        print(f'   {name}: v0 {sp[name]:.2f} m/s, contact {(on[-1] - on[0]) / 48:.1f} ms, peak force {f.max():.0f} N')
    for side in ('batter', 'resonant'):
        print(f'steps from pp, {side}: ' + ', '.join(
            f'{n} model {lv[n, side][0] - lv["pp", side][0]:+.1f} / recording {lv[n, side][1] - lv["pp", side][1]:+.1f} dB' for n in ('mf', 'ff')))
