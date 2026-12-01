"""The Rust voice as the tools' renderer: the same physics as head.py, some hundred times
faster (`crates/cantus-dsp/src/pulsus_struck.rs`, through its ignored test
`render_from_a_parameter_file`). Build it once, through the build slot:

    bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck

    python -I rust.py <params.json[:key]> [name=value ...]     (checks it against head.py at ff)
"""
import sys, os, glob, subprocess, tempfile
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
TEST = 'pulsus::struck::tests::render_from_a_parameter_file'


def exe():
    """The newest cantus-dsp release test binary, in `target` or `target-dsp` (a build of the
    voice alone beside a workspace build that holds `target`:
    CARGO_TARGET_DIR=target-dsp bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck)."""
    c = []
    for t in ('target', 'target-dsp'):
        d = os.path.join(ROOT, t, 'release', 'deps')
        c += glob.glob(os.path.join(d, 'cantus_dsp-*.exe')) + [p for p in glob.glob(os.path.join(d, 'cantus_dsp-*')) if '.' not in os.path.basename(p)]
    if not c:
        raise SystemExit('build the voice first: bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck')
    return max(c, key=os.path.getmtime)


def render(p, v0, seconds, _exe=[]):
    """head.Drum(p).render's twin: {'batter', 'resonant', 'force'} at 48 kHz."""
    if not _exe:
        # a copy of its own, so that a long fit does not hold the file a build must replace
        import shutil
        src = exe()
        own = os.path.join(tempfile.mkdtemp(prefix='struck-exe-'), os.path.basename(src))
        shutil.copyfile(src, own)
        _exe.append(own)
    d = tempfile.mkdtemp(prefix='struck-')
    par, out = os.path.join(d, 'p.txt'), os.path.join(d, 'o.f32')
    lines = [f'v0={float(v0)!r}', f'seconds={float(seconds)!r}']
    for k, v in p.items():
        if isinstance(v, (list, tuple, np.ndarray)):
            lines.append(f'{k}=' + ','.join(repr(float(x)) for x in v))
        elif isinstance(v, (int, float, np.floating)):
            lines.append(f'{k}={float(v)!r}')
    open(par, 'w').write('\n'.join(lines) + '\n')
    env = dict(os.environ, CANTUS_STRUCK_PARAMS=par, CANTUS_STRUCK_OUT=out)
    r = subprocess.run([_exe[0], '--ignored', '--exact', TEST], env=env, capture_output=True, text=True,
                       stdin=subprocess.DEVNULL)
    if r.returncode != 0 or not os.path.exists(out):
        raise RuntimeError(r.stdout[-2000:] + r.stderr[-2000:])
    x = np.fromfile(out, dtype='<f4').reshape(-1, 5).astype(float)
    os.remove(par); os.remove(out); os.rmdir(d)
    return dict(batter=x[:, 0], resonant=x[:, 1], force=x[:, 2], power=x[:, 3], wire=x[:, 4])


if __name__ == '__main__':
    import time
    import head, render_kick
    p, sp = render_kick.params(sys.argv[1:])
    t = time.time(); a = render(p, sp['ff'], 0.3); ta = time.time() - t
    t = time.time(); b = head.Drum(dict(p)).render(sp['ff'], 0.3); tb = time.time() - t
    for k in ('batter', 'resonant', 'force'):
        e = np.abs(a[k] - b[k]).max() / (np.abs(b[k]).max() + 1e-30)
        print(f'{k}: the greatest difference {20 * np.log10(e + 1e-30):.0f} dB re the peak')
    print(f'Rust {ta:.2f} s, Python {tb:.1f} s')
