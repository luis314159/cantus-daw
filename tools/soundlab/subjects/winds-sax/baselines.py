"""The W0 baselines rendered offline: STK's Saxofony (`stk_saxofony.py`, MIT, its notice in its
header) and Scavone's cyclone bore (`cyclone.py`). References for the judge — the "obviously a
model" end of the owner's first session (winds-design.md §5.1) — never product code.

    python -I baselines.py render <notes.json> <out dir> [--models stk,cyclone] [--no-tune]
    python -I baselines.py pitch <wav>...

`notes.json`: [{"name": "t58mf", "midi": 58, "dyn": "mf", "dur": 2.5}, ...]; each note is
written as `<model>-<name>.wav` (48 kHz, mono, 24-bit, peak -6 dBFS: the kit matches loudness
anyway). Every render is deterministic: the same note list gives the same bytes (each note's
noise seeded from its MIDI note and dynamic).

**Tuning (Cantus's addition, `--no-tune` for the faithful models).** Each note is rendered,
its pitch read by the lab's own track (`psync.track`, the median of the steady window), and
its frequency (STK) or bore length (cyclone) corrected by the ratio and rendered again, until
within half a cent or four corrections (the cyclone's pitch moves with the note's length, so
the render kept is the one measured):
the baselines land within a few cents of the asked note (`tests/test_winds_baselines.py`), so
the judge never hears a mistuning that no model in W1 will have.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))

from stk_saxofony import Saxofony  # noqa: E402
from cyclone import Cyclone  # noqa: E402
from soundlab import audio, psync  # noqa: E402

SR = 48000
# dynamic -> STK's noteOn amplitude, and the cyclone's mouth pressure
STK_AMP = {"pp": 0.35, "p": 0.5, "mf": 0.65, "f": 0.8, "ff": 1.0}
CYC_PM = {"pp": 0.66, "p": 0.72, "mf": 0.8, "f": 0.9, "ff": 1.0}


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def pitch_of(y, f_hint):
    try:
        _, _, fm = psync.track(y, SR, (f_hint / 2.5, f_hint * 2.5), nominal_hz=f_hint)
        return fm
    except ValueError:
        return None


def _seed(midi, dyn):
    return 1000 * int(midi) + sum(map(ord, dyn))


def varispeed(y, ratio):
    """y played `ratio` times slower (its pitch divided by ratio; FFT resampling)."""
    from scipy import signal
    return signal.resample(y, int(round(len(y) * ratio)))


def _tuned(run, f, start, update, tune, iters=4):
    """Render with `start`, read the pitch, correct by `update(param, measured / asked)`, until
    within 0.5 cent (at most `iters` corrections), keeping the closest render; what is left is
    taken out by a varispeed (`vari_cents` says how much: the cyclone's pitch jumps between
    regimes as its length moves — 8.6 to -15.4 cents across 0.2 % of length at B-flat 3)."""
    p = start
    y = run(p)
    if not tune:
        return y, p, 0.0
    best = None
    for _ in range(iters + 1):
        fm = pitch_of(y, f)
        if not fm:
            break
        c = 1200 * np.log2(fm / f)
        if best is None or abs(c) < abs(best[2]):
            best = (y, p, c)
        if abs(c) < 0.5:
            break
        p = update(p, fm / f)
        y = run(p)
    if best is None:
        return y, p, 0.0
    y, p, c = best
    if abs(c) >= 0.5:
        y = varispeed(y, 2 ** (c / 1200))
    return y, p, c


def render_stk(midi, dyn, dur, tune=True, seed=None, amp=None):
    f = midi_hz(midi)
    amp = STK_AMP[dyn] if amp is None else amp
    seed = _seed(midi, dyn) if seed is None else seed

    def run(fs):
        s = Saxofony(SR, seed=seed)
        s.note_on(fs, amp)
        a = s.render(int(dur * SR))
        s.note_off(amp)
        return np.concatenate([a, s.render(int(0.3 * SR))])
    y, f_set, vc = _tuned(run, f, f, lambda p, r: p / r, tune)
    return y, {"f_set": f_set, "amp": amp, "vari_cents": vc if abs(vc) >= 0.5 else 0.0}


def harmonic_share_db(y, f_hint, fundamental=False):
    """(pitch Hz, the share in dB of the energy under 3 kHz within 4 Hz of that pitch's
    harmonics) over 0.4-1.2 s: near 0 for a periodic note, far below for a note on another
    mode or one that does not oscillate. With fundamental=True, the share within 4 Hz of the
    pitch itself (the track is held near the asked note, so a note sounding an octave up reads
    the asked pitch; only its empty fundamental gives it away)."""
    fm = pitch_of(y, f_hint)
    z = y[int(0.4 * SR):int(1.2 * SR)]
    if fm is None or len(z) < SR // 4 or np.std(z) < 1e-4:
        return fm, -99.0
    S = np.abs(np.fft.rfft(z * np.hanning(len(z)), 4 * len(z))) ** 2
    fr = np.fft.rfftfreq(4 * len(z), 1 / SR)
    sel = fr < 3000
    near = np.zeros(len(fr), bool)
    for k in range(1, 2 if fundamental else int(3000 / fm) + 1):
        near |= np.abs(fr - k * fm) < 4.0
    return fm, float(10 * np.log10(S[sel & near].sum() / S[sel].sum()))


REGIMES = [(beta, cut) for beta in (0.3, 0.4, 0.2) for cut in (6.0, 4.0, 3.0, 2.5, 2.0, 1.5)]


def judge_note(y, f):
    """(cents off, harmonic share dB, fundamental share dB) of a render."""
    fm, h = harmonic_share_db(y, f)
    _, f1 = harmonic_share_db(y, f, fundamental=True)
    return (None if not fm else 1200 * np.log2(fm / f)), h, f1


def render_cyclone(midi, dyn, dur, tune=True, seed=None):
    """The first regime of REGIMES (beta, tone-hole cutoff factor) whose *tuned* render passes:
    within 3 cents of the note, periodic (harmonic share over -3 dB) and with its fundamental
    over -30 dB of the energy (a bore that overblows reads the note an octave up and plays its
    harmonics with the fundamental missing). If none passes, the most harmonic render whose
    fundamental is present, else the most harmonic; `info["ok"]` says which. A regime is judged
    after tuning because the length's correction can move the note onto another mode."""
    f = midi_hz(midi)
    pm = CYC_PM[dyn]
    seed = _seed(midi, dyn) if seed is None else seed
    n = int((dur + 0.3) * SR)
    tried = []
    for beta, cut in REGIMES:
        cutoff = min(0.3 * SR, max(300.0, cut * f))

        def run(scale):
            return Cyclone(f, SR, beta=beta, seed=seed, length_scale=scale, cutoff=cutoff).render(n, pm, hold=int(dur * SR))
        y, scale, vc = _tuned(run, f, 1.0, lambda p, r: p * r, tune)
        c, h, f1 = judge_note(y, f)
        ok = c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0
        info = {"length_scale": scale, "vari_cents": vc if abs(vc) >= 0.5 else 0.0, "beta": beta,
                "cutoff_hz": cutoff, "harmonic_db": h, "fundamental_db": f1, "ok": ok}
        if ok or not tune:
            return y, info
        tried.append((f1 > -30.0, h, y, info))
    tried.sort(key=lambda t: (t[0], t[1]))
    return tried[-1][2], tried[-1][3]


def _stk_judged(midi, dyn, dur, tune=True, seed=None):
    """STK's render at the dynamic's amplitude; if it sounds the octave (its fundamental under
    -30 dB: STK's 72 at p and 84 at ff do), the amplitude nudged by 10 %, 20 % and 30 % either
    way until one passes (`info["amp"]` says which; `ok` False if none did)."""
    a0 = STK_AMP[dyn]
    first = None
    for k in (0.0, -0.1, 0.1, -0.2, 0.2, -0.3, 0.3):
        amp = float(np.clip(a0 * (1 + k), 0.2, 1.0))
        y, info = render_stk(midi, dyn, dur, tune, seed, amp)
        c, h, f1 = judge_note(y, midi_hz(midi))
        info.update(harmonic_db=h, fundamental_db=f1,
                    ok=c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0)
        first = first or (y, info)
        if info["ok"] or not tune:
            return y, info
    return first


MODELS = {"stk": _stk_judged, "cyclone": render_cyclone}


def normalise(y, peak_db=-6.0):
    p = float(np.max(np.abs(y)))
    return y * (10 ** (peak_db / 20) / p) if p > 0 else y


def render(notes, out, models=("stk", "cyclone"), tune=True, log=print):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    made = []
    for m in models:
        for nt in notes:
            y, info = MODELS[m](nt["midi"], nt.get("dyn", "mf"), float(nt.get("dur", 2.5)), tune=tune)
            p = out / f"{m}-{nt['name']}.wav"
            audio.write(p, normalise(y)[:, None], SR)
            fm = pitch_of(y, midi_hz(nt["midi"]))
            cents = None if not fm else 1200 * np.log2(fm / midi_hz(nt["midi"]))
            made.append({"model": m, "note": nt, "file": p.name, "cents": cents, **info})
            log(f"  {p.name}: {'?' if cents is None else f'{cents:+.1f}'} cents")
    (out / "baselines.json").write_text(json.dumps(made, indent=1), encoding="utf-8")
    return made


def main(argv):
    if len(argv) >= 3 and argv[0] == "render":
        models = ("stk", "cyclone")
        if "--models" in argv:
            models = tuple(argv[argv.index("--models") + 1].split(","))
        render(json.loads(Path(argv[1]).read_text(encoding="utf-8")), argv[2], models, tune="--no-tune" not in argv)
        return 0
    if len(argv) >= 2 and argv[0] == "pitch":
        for p in argv[1:]:
            x, sr = audio.read(p, SR, channels=1)
            print(p, pitch_of(x[:, 0], 200.0))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
