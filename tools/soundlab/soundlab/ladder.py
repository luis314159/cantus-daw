"""The degradation ladder (winds, W0; `research/instruments-next/winds-design.md` §5.1).

A real note made worse in **one** cue at a time, in graded steps, so the owner's answers to
"which one is the recording?" say how far each cue can move before he hears it — the scale the
perceptual judge is calibrated on before any wind model is tuned (the cymbals' lesson: every
spectral test green, and the owner told them apart every time).

Every variant is a function `(ctx, strength) -> y` of the note's context (`prepare`); strength
0 returns the note itself, to the bit (`tests/test_winds_ladder.py` holds it). The cues:

| cue              | what changes                                                         | steps        |
|------------------|----------------------------------------------------------------------|--------------|
| `noise`          | the breath noise r scaled: h + g r (`psync.split`)                   | -3 -6 -12 -inf dB |
| `vibrato_freeze` | the pitch's movement 2-12 Hz (the vibrato) taken out by alpha        | 0.5 1        |
| `vibrato_regular`| the vibrato's depth and rate made smooth (their slow contours kept)  | 0.5 1        |
| `jitter`         | the pitch's movement over 12 Hz (flutter, jitter) taken out by alpha | 0.5 1        |
| `attack_swap`    | the first T ms after the onset replaced by steady cycles under the    | 30 60 100 ms |
|                  | original level envelope (a 10 ms crossfade back)                      |              |
| `attack_smooth`  | the swap over the whole rise, the rise itself a raised cosine         | 1            |
| `demod`          | the noise's period-locked envelope divided out per band, by alpha     | 0.5 1        |
| `static_env`     | each cycle's harmonic spectrum shape pulled to the note's mean shape  | 0.5 1        |
|                  | (its level kept), in the steady part                                  |              |
| `tilt`           | the spectrum tilted above 1 kHz                                       | +-1 +-2 +-4 dB/oct |
| (`dynamic_law`)  | the loud note's harmonic shape pulled to a softer note's (a pair)     | 0.5 1        |

The pitch cues (`vibrato_*`, `jitter`) re-time the note by its own phase: a new instantaneous
frequency f' = f - alpha d is integrated into phi', and the output at n reads the note (a cubic
spline over it upsampled 4x) where phi = phi'(n). The noise moves with the tone, as a played
note's would; the vibrato's amplitude modulation stays (a frozen vibrato keeps its AM — the
study asks for the pitch cue alone). The dynamic law flattened needs a pair (a loud note and a
softer one of the same pitch and horn): `v_dynamic_law(ctx, alpha, soft)`, outside CUES. Not in
W0: the slur turned into a crossfade (it needs slurred pairs; W1).

**Limits, measured (`tests/test_winds_ladder.py`).** "Noise off" removes the noise between the
harmonics: the third of its power the split's smoother keeps in h (within about f0 / 7 of each
harmonic) stays, so the lab reads the note's noise 12-13 dB down, not gone. The jitter cue
reaches what the split's phase follows (to about f0 / 6); a cycle-to-cycle jitter faster than
that is in r and goes with the noise cues. The attack swap keeps the original's level envelope,
so `rise_10_90_ms` stays put by design; the burst and the harmonics' build order go.
"""
import numpy as np
from scipy import signal
from scipy.interpolate import CubicSpline

from . import psync
from .features import Note

CUES = {
    "noise": [-3.0, -6.0, -12.0, float("-inf")],
    "vibrato_freeze": [0.5, 1.0],
    "vibrato_regular": [0.5, 1.0],
    "jitter": [0.5, 1.0],
    "attack_swap": [30.0, 60.0, 100.0],
    "attack_smooth": [1.0],
    "demod": [0.5, 1.0],
    "static_env": [0.5, 1.0],
    "tilt": [-4.0, -2.0, -1.0, 1.0, 2.0, 4.0],
}
# the strength that leaves the note as it is (noise: 0 dB of change)
NULL = {c: 0.0 for c in CUES}
SLOW_HZ = 12.0      # vibrato and drift under, jitter over
PAD = 0.03          # s of the note before its onset kept in the split
RAMP = 0.08         # s over which a steady-part change fades in and out


def _lp(v, sr, hz, order=2):
    sos = signal.butter(order, hz, fs=sr, output="sos")
    return signal.sosfiltfilt(sos, v)


class Ctx:
    """A note ready for the ladder: x (mono), sr, the lab's analysis of it (`Note.base`), and the
    pitch-synchronous split of its sounding part [a, b) in samples."""

    def __init__(self, x, sr, f_range, nominal=None):
        self.x = np.asarray(x, float)
        self.sr = int(sr)
        self.f_range = f_range
        self.nominal = nominal
        note = Note(self.x, sr, "sustained", f_range, nominal)
        b = note.base()
        if not b:
            raise ValueError("the note was not analysed (no steady part)")
        self.base = b
        self.t_on, self.t_end = b["t_on_s"], b["t_end_s"]
        self.steady = tuple(b["steady_s"])
        self.a = max(int((self.t_on - PAD) * sr), 0)
        self.b = min(int(self.t_end * sr), len(self.x))
        self.sp = psync.split(self.x[self.a:self.b], sr, f_range=note.f_range)

    def seg_t(self):
        return (self.a + np.arange(self.b - self.a)) / self.sr

    def weight(self, span="steady"):
        """Per segment sample: 1 over the steady part (span="steady") or over the sounding note
        less 50 ms at either end ("note"), 0 outside, raised-cosine ramps of RAMP s (50 ms for
        "note") at both ends."""
        t = self.seg_t()
        if span == "note":
            ramp = 0.05
            s0, s1 = self.t_on + 2 * ramp, self.t_end - 2 * ramp
        else:
            ramp = RAMP
            s0, s1 = self.steady
        up = np.clip((t - (s0 - ramp)) / ramp, 0, 1)
        dn = np.clip(((s1 + ramp) - t) / ramp, 0, 1)
        w = np.minimum(up, dn)
        return 0.5 - 0.5 * np.cos(np.pi * w)

    def put(self, seg):
        """x with its segment [a, b) replaced by seg."""
        y = self.x.copy()
        y[self.a:self.b] = seg
        return y


def reader(x):
    """x at fractional positions (psync's 4x spline); outside [0, len) read as 0."""
    f = psync._reader(x)
    return lambda q: np.nan_to_num(f(np.clip(q, 0, len(x) - 1)))


def rephase(ctx, d, w):
    """The segment re-timed so its instantaneous frequency is f - w d (d, w per sample; d's
    weighted mean taken out first so the note ends where it did)."""
    sp, sr = ctx.sp, ctx.sr
    dd = w * (d - np.sum(w * d) / max(np.sum(w), 1e-12))
    f_new = sp["f"] - dd
    phi = sp["phi"]
    phi_new = phi[0] + np.concatenate([[0.0], np.cumsum(f_new[:-1]) / sr])
    n = np.arange(len(phi), dtype=float)
    q = np.interp(phi_new, phi, n)
    return reader(ctx.x[ctx.a:ctx.b])(q)


def _pitch_parts(ctx):
    """(slow, vibrato, jitter) parts of the segment's f(t) in Hz: slow = under 2 Hz, vibrato =
    2 to SLOW_HZ, jitter = over SLOW_HZ."""
    f = ctx.sp["f"]
    slow = _lp(f, ctx.sr, 2.0)
    lo = _lp(f, ctx.sr, SLOW_HZ)
    return slow, lo - slow, f - lo


def v_vibrato_freeze(ctx, alpha):
    if alpha == 0:
        return ctx.x.copy()
    _, vib, _ = _pitch_parts(ctx)
    return ctx.put(rephase(ctx, alpha * vib, ctx.weight("note")))


def regular_sine(v, sr, w, smooth_hz=0.7):
    """v made regular cycle by cycle: its analytic signal's amplitude and instantaneous rate
    each low-passed at smooth_hz (the depth's and the rate's slow contours kept, their
    irregularity from one cycle to the next taken out), the phase re-integrated from the smooth
    rate and set where w > 0.5 to v's own mean phase."""
    z = signal.hilbert(v)
    sel = w > 0.5
    if np.sum(sel) < sr // 10:
        return v.copy()
    ph = np.unwrap(np.angle(z))
    # outside w's span (the onset, the release, the analytic signal's ends) and where the
    # depth passes near zero the phase is not the vibrato's: held at the span's median there
    amp, rate = np.abs(z), np.gradient(ph) * sr
    a_med, r_med = np.median(amp[sel]), np.median(rate[sel])
    amp = _lp(np.where(sel, amp, a_med), sr, smooth_hz)
    rate = _lp(np.where(sel, np.clip(rate, 0.5 * r_med, 1.5 * r_med), r_med), sr, smooth_hz)
    ph_s = np.concatenate([[0.0], np.cumsum(rate[:-1]) / sr])
    d = np.angle(np.sum(np.exp(1j * (ph[sel] - ph_s[sel]))))
    return amp * np.cos(ph_s + d)


def v_vibrato_regular(ctx, alpha):
    if alpha == 0:
        return ctx.x.copy()
    _, vib, _ = _pitch_parts(ctx)
    w = ctx.weight("note")
    reg = regular_sine(vib, ctx.sr, w)
    return ctx.put(rephase(ctx, alpha * (vib - reg), w))


def v_jitter(ctx, alpha):
    if alpha == 0:
        return ctx.x.copy()
    _, _, jit = _pitch_parts(ctx)
    return ctx.put(rephase(ctx, alpha * jit, ctx.weight("note")))


def v_noise(ctx, db):
    if db == 0:
        return ctx.x.copy()
    g = 0.0 if np.isneginf(db) else 10 ** (db / 20)
    sp = ctx.sp
    return ctx.put(sp["h"] + g * sp["r"])


# ---- the attack

def rms_env(v, sr, win):
    """A centred moving rms over `win` s."""
    n = max(int(win * sr), 1)
    return np.sqrt(np.maximum(np.convolve(v * v, np.ones(n) / n, mode="same"), 0.0))


def _swap(ctx, T, shape=None):
    """The note with its first T s after the onset read from the steady part (shifted by a
    whole number of its own cycles, so the crossfade back is in phase), under the original's
    level envelope (or `shape(n)`, a target envelope over the T s); a 10 ms crossfade back."""
    sr, sp = ctx.sr, ctx.sp
    seg = ctx.x[ctx.a:ctx.b]
    phi = sp["phi"]
    nn = np.arange(len(seg), dtype=float)
    i_on = int(ctx.t_on * sr) - ctx.a
    i_x = min(i_on + int(T * sr), len(seg) - 1)
    xf = int(0.010 * sr)
    i_s = int(ctx.steady[0] * sr) - ctx.a
    m = np.ceil(phi[min(i_s + (i_x - i_on), len(phi) - 1)] - phi[i_x])
    D = float(np.interp(phi[i_x] + m, phi, nn)) - i_x
    if i_x + xf + D >= len(seg):
        raise ValueError("the steady part is too short to swap the attack from")
    win = max(0.005, 3.0 / sp["f_med"])
    idx = np.arange(i_on, i_x + 1)
    src = reader(seg)(idx + D)
    e_src = rms_env(reader(seg)(np.arange(len(seg)) + D), sr, win)[idx]
    e_dst = rms_env(seg, sr, win)[idx] if shape is None else shape(idx - i_on, len(idx))
    out = seg.copy()
    new = src * np.minimum(e_dst / np.maximum(e_src, 1e-9), 10.0)
    c = np.clip((idx - (i_x - xf)) / xf, 0.0, 1.0)
    out[idx] = (1 - c) * new + c * seg[idx]
    return ctx.put(out)


def rise_time(ctx):
    """s from the onset until the level (3-period rms) is within 1 dB of the steady median."""
    sr = ctx.sr
    seg = ctx.x[ctx.a:ctx.b]
    e = 20 * np.log10(rms_env(seg, sr, max(0.005, 3.0 / ctx.sp["f_med"])) + 1e-12)
    i_on = int(ctx.t_on * sr) - ctx.a
    s0, s1 = (int(s * sr) - ctx.a for s in ctx.steady)
    top = float(np.median(e[s0:s1]))
    up = np.nonzero(e[i_on:s0] >= top - 1.0)[0]
    return (up[0] if len(up) else s0 - i_on) / sr


def v_attack_swap(ctx, ms):
    if ms == 0:
        return ctx.x.copy()
    return _swap(ctx, ms / 1000.0)


def v_attack_smooth(ctx, alpha):
    """The swap over the whole rise (at least 30 ms), its envelope a raised cosine from 0 to
    the level at the rise's end."""
    if alpha == 0:
        return ctx.x.copy()
    T = max(rise_time(ctx), 0.03) + 0.010
    seg = ctx.x[ctx.a:ctx.b]
    i_on = int(ctx.t_on * ctx.sr) - ctx.a
    top = rms_env(seg, ctx.sr, max(0.005, 3.0 / ctx.sp["f_med"]))[i_on + int(T * ctx.sr)]
    return _swap(ctx, T, lambda k, n: top * (0.5 - 0.5 * np.cos(np.pi * np.minimum(k / max(n - 1, 1), 1.0))))


# ---- the noise's period lock, the spectral envelope, the tilt

def _to_samples(sp, G):
    """A K x P array read back at each segment sample's phase (1 outside the cycles)."""
    wi = (sp["phi"] - sp["c0"]) * sp["P"]
    out = np.ones(len(wi))
    cov = sp["cover"]
    out[cov] = np.interp(wi[cov], np.arange(G.size, dtype=float), G.ravel())
    return out


def demod_bands(sp, sr):
    lo = max(1000.0, 2.5 * sp["f_med"])
    return [lo] + [e for e in (2000.0, 4000.0, 8000.0) if e > 1.2 * lo and e < 0.45 * sr] + [0.5 * sr]


def v_demod(ctx, alpha, cycles=31):
    """Each band of the noise over max(1 kHz, 2.5 f0) divided by its own period-locked power
    profile (folded by phase, averaged over `cycles` cycles and 1/16 of a cycle) to the power
    alpha / 2, in the steady part; the bands are differences of low-passes, so they sum to the
    noise exactly and the noise under the first edge is untouched."""
    if alpha == 0:
        return ctx.x.copy()
    from scipy.ndimage import uniform_filter1d
    sp, sr = ctx.sp, ctx.sr
    r = sp["r"]
    edges = demod_bands(sp, sr)
    lows = [_lp(r, sr, e, 6) if e < 0.5 * sr else r for e in edges]
    w = ctx.weight()
    out = lows[0].copy()
    for lo, hi in zip(lows[:-1], lows[1:]):
        band = hi - lo
        E = psync.warp(np.abs(signal.hilbert(band)) ** 2, sp["pos"], sp["K"], sp["P"])
        E = uniform_filter1d(E, cycles, axis=0, mode="nearest")
        E = uniform_filter1d(E, max(sp["P"] // 16, 1), axis=1, mode="wrap")
        g = (E.mean(axis=1, keepdims=True) / np.maximum(E, 1e-30)) ** 0.5
        gs = _to_samples(sp, np.clip(g, 0.2, 5.0))
        out += band * gs ** (alpha * w)
    return ctx.put(sp["h"] + out)


def _rebuild_h(sp, H, x_seg):
    """h read back from a (changed) K x P harmonic part, as psync.split does."""
    wi = (sp["phi"] - sp["c0"]) * sp["P"]
    cov = sp["cover"]
    h = x_seg.copy()
    spl = CubicSpline(np.arange(H.size, dtype=float), H.ravel(), extrapolate=False)
    h[cov] = spl(wi[cov])
    return h


def cycle_times(ctx):
    sp = ctx.sp
    n = np.arange(len(sp["phi"]), dtype=float)
    return (ctx.a + np.interp(sp["c0"] + np.arange(sp["K"]) + 0.5, sp["phi"], n)) / ctx.sr


def _shapes(ctx):
    """(C, L, S, steady mask): each cycle's harmonic spectrum (rfft of its row of H), level and
    shape (the spectrum over its level), and which cycles lie in the steady part."""
    C = np.fft.rfft(ctx.sp["H"], axis=1)
    A = np.abs(C)
    L = np.sqrt(np.sum(A * A, axis=1, keepdims=True))
    t = cycle_times(ctx)
    return C, L, A / np.maximum(L, 1e-30), (t >= ctx.steady[0]) & (t <= ctx.steady[1])


def mean_shape(ctx):
    _, _, S, sel = _shapes(ctx)
    return S[sel].mean(axis=0)


def _reshape(ctx, alpha, target):
    """Each cycle's harmonic spectrum pulled to `target` (a shape over harmonic numbers 0, 1,
    ...; cut or padded to this note's) by alpha, weighted in by `Ctx.weight`; its level and
    phases kept, the noise kept."""
    sp = ctx.sp
    C, L, S, _ = _shapes(ctx)
    tgt = np.zeros(S.shape[1])
    n = min(len(target), len(tgt))
    tgt[:n] = target[:n]
    tgt /= max(np.sqrt(np.sum(tgt * tgt)), 1e-30)
    a = alpha * np.interp(cycle_times(ctx), ctx.seg_t(), ctx.weight())[:, None]
    M = (1 - a) * S + a * tgt[None, :]
    M /= np.maximum(np.sqrt(np.sum(M * M, axis=1, keepdims=True)), 1e-30)
    H2 = np.fft.irfft(L * M * np.exp(1j * np.angle(C)), n=sp["P"], axis=1)
    seg = ctx.x[ctx.a:ctx.b]
    h2 = _rebuild_h(sp, H2, seg)
    return ctx.put(np.where(sp["cover"], h2 + sp["r"], seg))


def v_static_env(ctx, alpha):
    """Each cycle's harmonic spectrum (|rfft| of its row of H) pulled to the steady part's mean
    shape by alpha (its level and phases kept), weighted in by `Ctx.weight`; the noise kept."""
    if alpha == 0:
        return ctx.x.copy()
    return _reshape(ctx, alpha, mean_shape(ctx))


def v_dynamic_law(ctx, alpha, soft):
    """The dynamic law flattened (winds-design.md §5.1): the loud note (ctx) with its harmonic
    spectrum pulled by alpha to the mean shape of a softer note of the same pitch (`soft`, a
    Ctx), its own level, phases, noise and movement kept — at matched loudness, "a soft note
    played loud". Not in CUES: it needs the pair."""
    if alpha == 0:
        return ctx.x.copy()
    return _reshape(ctx, alpha, mean_shape(soft))


def harmonic_tilt_db(ctx, nh=12):
    """The steady part's harmonic slope: the least-squares dB per octave of harmonics 1..nh
    (those within 50 dB of the strongest) — what the dynamic law moves."""
    S = mean_shape(ctx)[1:nh + 1]
    db_ = 20 * np.log10(np.maximum(S, 1e-12))
    k = np.arange(1, len(S) + 1)
    live = db_ > db_.max() - 50
    return float(np.polyfit(np.log2(k[live]), db_[live], 1)[0])


def v_tilt(ctx, db_oct):
    if db_oct == 0:
        return ctx.x.copy()
    x = ctx.x
    X = np.fft.rfft(x)
    fr = np.fft.rfftfreq(len(x), 1 / ctx.sr)
    # over 1 kHz, held from 16 kHz up (4 octaves: +-16 dB at most)
    g = 10 ** (db_oct * np.log2(np.clip(fr, 1000.0, 16000.0) / 1000.0) / 20)
    return np.fft.irfft(X * g, n=len(x))


VARIANTS = {"noise": v_noise, "vibrato_freeze": v_vibrato_freeze, "vibrato_regular": v_vibrato_regular,
            "jitter": v_jitter, "attack_swap": v_attack_swap, "attack_smooth": v_attack_smooth,
            "demod": v_demod, "static_env": v_static_env, "tilt": v_tilt}


# ---- what each cue moves, measured before and after

def jitter_pct(x, sr, f0, t0, t1):
    """The local jitter (mean |T(k+1) - T(k)| / mean T, %) of the periods between upward zero
    crossings of x band-passed around f0 (0.6 to 1.5 f0), over [t0, t1] s."""
    sos = signal.butter(2, [0.6 * f0, 1.5 * f0], "bandpass", fs=sr, output="sos")
    v = signal.sosfiltfilt(sos, x[int(t0 * sr):int(t1 * sr)])
    i = np.nonzero((v[:-1] < 0) & (v[1:] >= 0))[0]
    if len(i) < 8:
        return None
    z = i + v[i] / (v[i] - v[i + 1])
    T = np.diff(z)
    return float(100 * np.mean(np.abs(np.diff(T))) / np.mean(T))


def flutter_cents(ctx):
    """The rms (cents) of the pitch's movement over SLOW_HZ in the steady part, as the split's
    phase reads it (the track follows to about f0 / 6: a cycle-to-cycle jitter faster than that
    is read as noise, not here)."""
    slow, vib, jit = _pitch_parts(ctx)
    t = ctx.seg_t()
    sel = (t >= ctx.steady[0]) & (t <= ctx.steady[1])
    c = 1200 * np.log2((slow + vib + jit)[sel] / (slow + vib)[sel])
    return float(np.sqrt(np.mean(c * c)))


def vibrato_shape(ctx, smooth_hz=0.7):
    """In the steady part, from the split's phase: the vibrato's rms (cents, 2-12 Hz), and its
    irregularity from cycle to cycle — the rms of its analytic amplitude's and instantaneous
    rate's movement faster than smooth_hz, re their means."""
    slow, vib, _ = _pitch_parts(ctx)
    c = 1200 * np.log2(1 + vib / slow)
    t = ctx.seg_t()
    sel = (t >= ctx.steady[0]) & (t <= ctx.steady[1])
    z = signal.hilbert(c)
    amp = np.abs(z)
    rate = np.gradient(np.unwrap(np.angle(z))) * ctx.sr / (2 * np.pi)
    out = {"vib_rms_cents": float(np.sqrt(np.mean(c[sel] ** 2)))}
    for k, v in (("depth_irregularity", amp), ("rate_irregularity", rate)):
        med = float(np.median(v[sel]))
        v = np.where(sel, np.clip(v, 0.0, 2 * med) if med > 0 else v, med)
        fast = (v - _lp(v, ctx.sr, smooth_hz))[sel]
        out[k] = float(np.sqrt(np.mean(fast * fast)) / max(abs(med), 1e-9))
    return out


def shape_std_db(ctx, nh=10):
    """How much the harmonic spectrum's shape moves over the steady cycles: the std across
    cycles of each of the first nh harmonics' level re the cycle's total (dB), averaged over the
    harmonics within 40 dB of the strongest."""
    C = np.abs(np.fft.rfft(ctx.sp["H"], axis=1))[:, 1:nh + 1]
    t = cycle_times(ctx)
    sel = (t >= ctx.steady[0]) & (t <= ctx.steady[1])
    if sel.sum() < 8:
        return None
    lv = 20 * np.log10(np.maximum(C[sel], 1e-12))
    lv -= 10 * np.log10(np.sum(C[sel] ** 2, axis=1, keepdims=True))
    live = lv.mean(axis=0) > lv.mean(axis=0).max() - 40
    return float(np.mean(np.std(lv[:, live], axis=0)))


def measure(cue, y, sr, f_range, nominal=None):
    """The lab's reading of what `cue` moves, on y (None where it cannot be read)."""
    from .features import analyse
    note = Note(y, sr, "sustained", f_range, nominal)
    out = {}
    if cue == "noise":
        out["nhr_db"] = analyse(note, ["psync"]).get("psync", {}).get("nhr_db")
    elif cue == "demod":
        out["locked_share"] = analyse(note, ["psync"]).get("psync", {}).get("locked_share")
    elif cue in ("vibrato_freeze", "vibrato_regular"):
        v = analyse(note, ["vibrato"]).get("vibrato", {})
        out = {k: v.get(k) for k in ("extent_pp_cents", "rate_jitter", "extent_jitter")}
        out.update(vibrato_shape(Ctx(y, sr, f_range, nominal)))
    elif cue == "jitter":
        b = note.base()
        out["jitter_pct"] = jitter_pct(note.m, sr, b["f0_hz"], *b["steady_s"]) if b else None
        out["flutter_cents"] = flutter_cents(Ctx(y, sr, f_range, nominal))
    elif cue in ("attack_swap", "attack_smooth"):
        a = analyse(note, ["attack"]).get("attack", {})
        out = {k: a.get(k) for k in ("rise_10_90_ms", "burst_db", "noise_burst_db_over_steady", "build_order_rho")}
    elif cue == "static_env":
        out["shape_std_db"] = shape_std_db(Ctx(y, sr, f_range, nominal))
    elif cue == "dynamic_law":
        out["harmonic_tilt_db_oct"] = harmonic_tilt_db(Ctx(y, sr, f_range, nominal))
    elif cue == "tilt":
        out["centroid_hz"] = analyse(note, ["centroid"]).get("centroid", {}).get("mean_hz")
    return out


def name_of(cue, step):
    """A step's file-name tag: noise-6db, noise-off, tilt+2, attack_swap60ms, demod0.5."""
    if cue == "noise":
        return "noise-off" if np.isneginf(step) else f"noise{step:+.0f}db"
    if cue == "tilt":
        return f"tilt{step:+g}"
    if cue == "attack_swap":
        return f"attack_swap{step:g}ms"
    return f"{cue}{step:g}"


def build(ctx, cues=None, measured=True):
    """Every step of every cue (or of `cues`: {cue: [steps]}) on the note: yields (cue, step,
    tag, y, key entry). The key entry carries the step's parameter and, if measured, the target
    cue's reading on the note and on the variant."""
    cues = cues or CUES
    for cue, steps in cues.items():
        before = measure(cue, ctx.x, ctx.sr, ctx.f_range, ctx.nominal) if measured else None
        for step in steps:
            y = VARIANTS[cue](ctx, step)
            entry = {"cue": cue, "step": None if np.isneginf(step) else step,
                     "step_text": "-inf" if np.isneginf(step) else f"{step:g}"}
            if measured:
                try:
                    after = measure(cue, y, ctx.sr, ctx.f_range, ctx.nominal)
                except ValueError as e:
                    after = {"error": str(e)}
                entry["measured"] = {"before": before, "after": after}
            yield cue, step, name_of(cue, step), y, entry
