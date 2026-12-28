"""Halitus's generated data (docs/winds/port-plan.md section 7, step 1; MODELLING M31): what
the engine's saxophone reads from the Python reference (`modal_sax.py`), written once here and
never edited by hand.

    python -I tools/soundlab/subjects/winds-sax/port/emit_halitus.py [--check]

Writes, beside the voice in `crates/cantus-dsp/src/`:

- `halitus_data.rs`: per instrument and note, the bore's modes as fitted (`Voice.w`, Q, C, d,
  the note's own mode, the register; v45's reed there, `reed_at`) **before** the voicing and
  the first-register balance,
  which the engine applies itself from v25's constants (`VOICE_TOP`, `FIRST_DB`: fitted to the
  free takes alone, no UNSW number since v25); the calibration curves per dynamic (v46),
  resolved as `load_eq` resolves them; the moving tilt's shelf ladder per note (positions and
  gains, fitted here against `tilt_bands`' response); the player's constants; round 5's
  per-note terms (v21-v24) resolved per instrument, note and dynamic; v27's release.
- `halitus_rad.bin`: per note the radiation H (`Voice.H`, 4 097 bins at 48 kHz, f32 pairs) and
  the normaliser `max|irfft(H)|` (f64), little endian.

`--check` regenerates in memory and fails if the files on disk differ (the test M31 asks for).
"""
import argparse
import json
import io
import math
import struct
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import modal_sax as m  # noqa: E402

ROOT = HERE.parents[4]
OUT_RS = ROOT / "crates/cantus-dsp/src/halitus_data.rs"
OUT_BIN = ROOT / "crates/cantus-dsp/src/halitus_rad.bin"
RANGE = {"alto": (49, 80), "tenor": (44, 75)}
DYNS = ("pp", "p", "mf", "f", "ff")
# The moving tilt's ladder: high shelves every SHELF_STEP octaves from SHELF_FROM below the note
# to SHELF_PAST over TILT_TOP; their gains fitted per note at each DS_GRID tilt (dB an octave)
SHELF_STEP = 0.5
SHELF_FROM = -1.0
SHELF_PAST = 1.0
SHELF_S = 1.0
DS_GRID = (-10.0, -6.0, -3.0, -1.0, 1.0, 3.0)
FIT_F = np.geomspace(30.0, 16000.0, 600)
# The engine's own additions (not in the reference; `docs/round51/sax.md`, round 6), emitted
# here beside what the reference gives so the data file stays generated (M31):
# - the low notes' tongue push at every dynamic, per instrument (push, MIDI where full, MIDI
#   where gone): v18's push is the f/ff attack's; without it the lowest notes at pp-mf start
#   near the reed's threshold and swell (tenor 44 pp never reached -1 dB of its steady level in
#   400 ms, tenor 46 mf rose in 284 ms, alto 49 mf in 325; the soft SaxTimbre takes of tenor
#   B-flat 2 and C3 rise in 62-162 ms with a peak +1.5..+6.4 dB) and catch the octave on most
#   seeds (tenor 44 mf held 1 seed of 6; with the push and a breath x0.94, 16 of 16)
ENGINE = {"low_push": {"alto": (2.0, 49.0, 52.0), "tenor": (2.0, 48.0, 50.0)},
          # round 25: the slur's length, ms (the engine's own: the reference plays single notes),
          # sized on Good-sounds' legato scales (`rust-work\\r25\\tools\\legato25.py`)
          "slur_ms": {"alto": 8.0, "tenor": 8.0},
          "slur_loss": {"alto": 0.9, "tenor": 0.9},
          # round 25 part 4: the breath dip fitted with the split radiation (calibration takes)
          "slur_dip": {"alto": 0.15, "tenor": 0.15},
          # round 30 (DSP 54): the release starts at the takes' knee, s into v27's breath curve
          # per class (soft, mid, loud): the anechoic and natural ends (Iowa 1997 mf/pp, Iowa ff,
          # GS, VCSL; `rust-work\\r29\\rel52.py`) ease off 0.2-0.7 s before they stop, and
          # turn faster than 30 dB/s 100-260 ms before they are 20 dB down; the ease is the
          # player's diminuendo, inside the note; the note-off is the stop
          "rel_start": (0.44, 0.56, 0.575),
          # round 30: the vibrato's colour tilt on the ladder (dB an octave per instrument), in place
          # of the reference's: the ladder's moving shelves bend the pitch (`rust-work\r29\vibt52.py`)
          "vib_tilt": {"alto": 0.0, "tenor": 0.0},
          # round 30: the vibrato's swing of the level (dB per 10 cents, phase re the pitch's wave), a
          # gain: the takes' (`rust-work\\r29\\vib52.py`): Iowa 1997's anechoic alto ff 0.93 dB per 10
          # cents at +165 degrees (32 notes); the tenor's six source-dynamic rows (SaxTimbre pp-ff, VCSL
          # mf) median 1.53 at +153; less the 12 (alto) and 8 (tenor) degrees the bore's build-up adds
          # (`vama52.py`: the phase read is the gain's + 8-12) and the tracker's 0.91 per 1.0
          "vib_am": {"alto": (1.02, 153.0), "tenor": (1.64, 145.0)},
          # round 31: the swing past the takes' depth. Their vibratos reach 11 ct (Iowa's alto 90 %
          # 12.3, the tenor's 14.7) and their level swings at most +-1.64 dB (alto, Iowa 73 ff) and
          # +-3.66 (tenor, SaxTimbre 60 f; `rust-work\r29\vceil53.py`); the gain stays the straight
          # line to 11 ct, then bends with the same slope towards 2.4 dB (the coordinator's ruling:
          # tenor 44 ff at 40 ct as heard -1.1 dBFS, inside the takes' swing)
          "vib_knee": (11.0, 2.4),
          # round 30: the whole instrument's output, dB (both saxophones alike): the staging triad
          # (instrument_reference.rs, -18.7 LUFS +-4.5) read -11.9 (alto) and -13.4 (tenor) at 0;
          # the sustained kinds sit at -18.5 to -20.0 (median -19.2); -6.5 puts the pair's mean there
          "output_db": -6.5}


def g_exact(f, f0, ds):
    """`tilt_bands`' gain at f (amplitude) for a tilt ds: its triangular weights, summed."""
    x = np.log2(np.clip(f, f0, max(m.TILT_TOP, f0)) / f0)
    top = int(np.ceil(np.log2(max(m.TILT_TOP, f0) / f0)))
    g = np.zeros_like(f)
    for L in range(top + 1):
        w = np.clip(1.0 - np.abs(x - L), 0.0, 1.0)
        if L == top:
            w = np.where(x >= L, 1.0, w)
        g += w * 10 ** (ds * L / 20)
    return g


def shelf_db(f, fc, gdb, sr=m.SR, S=SHELF_S):
    """RBJ's high shelf (Audio EQ Cookbook), its response in dB."""
    A = 10 ** (gdb / 40)
    w0 = 2 * np.pi * fc / sr
    cs, sn = np.cos(w0), np.sin(w0)
    al = sn / 2 * np.sqrt((A + 1 / A) * (1 / S - 1) + 2)
    sa = 2 * np.sqrt(A) * al
    b0 = A * ((A + 1) + (A - 1) * cs + sa)
    b1 = -2 * A * ((A - 1) + (A + 1) * cs)
    b2 = A * ((A + 1) + (A - 1) * cs - sa)
    a0 = (A + 1) - (A - 1) * cs + sa
    a1 = 2 * ((A - 1) - (A + 1) * cs)
    a2 = (A + 1) - (A - 1) * cs - sa
    z = np.exp(-1j * 2 * np.pi * f / sr)
    return 20 * np.log10(np.abs((b0 + b1 * z + b2 * z * z) / (a0 + a1 * z + a2 * z * z)))


def shelf_positions(f0):
    xm = math.log2(max(m.TILT_TOP, f0) / f0)
    return np.arange(SHELF_FROM, xm + SHELF_PAST + 1e-9, SHELF_STEP)


def fit_shelves(f0):
    """Per DS_GRID tilt, the shelves' gains (dB) whose cascade best matches `tilt_bands`'
    response in dB on FIT_F: least squares on the 1 dB shelves' shapes (a shelf's dB is nearly
    proportional to its gain), with a small ridge so neighbours do not trade large gains."""
    pos = shelf_positions(f0)
    fcs = f0 * 2.0 ** pos
    ok = fcs < 0.45 * m.SR
    pos, fcs = pos[ok], fcs[ok]
    B = np.stack([shelf_db(FIT_F, fc, 1.0) for fc in fcs], 1)
    lam = 0.02
    A = np.vstack([B, lam * np.eye(len(fcs))])
    rows = []
    for ds in DS_GRID:
        tgt = 20 * np.log10(g_exact(FIT_F, f0, ds)) / ds
        c, *_ = np.linalg.lstsq(A, np.concatenate([tgt, np.zeros(len(fcs))]), rcond=None)
        rows.append(ds * c)
    return pos, np.array(rows)


def shelf_error(f0, pos, rows):
    """The worst third-octave error (dB) of the fitted ladder against `tilt_bands`, per DS_GRID
    tilt, from 40 Hz to 14 kHz."""
    f = np.geomspace(30.0, 16000.0, 4000)
    out = []
    for ds, gains in zip(DS_GRID, rows):
        e = sum(shelf_db(f, f0 * 2 ** p, g) for p, g in zip(pos, gains)) - 20 * np.log10(g_exact(f, f0, ds))
        worst = 0.0
        for c in 2 ** np.arange(np.log2(40), np.log2(14000), 1 / 3):
            s = (f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))
            worst = max(worst, abs(float(e[s].mean())))
        out.append(worst)
    return out


def fl(x):
    """A float as Rust reads it back to the bit (Python's repr round-trips)."""
    r = repr(float(x))
    if "e" in r or "E" in r:
        mant, ex = r.lower().split("e")
        if "." not in mant:
            mant += ".0"
        return f"{mant}e{int(ex)}"
    return r if ("." in r or "inf" in r or "nan" in r) else r + ".0"


def arr(xs):
    return "&[" + ", ".join(fl(x) for x in xs) + "]"


def eq_curves(inst, which, midi=None):
    """The calibration per dynamic: the whole range's (`midi` None), or a register's (v48 on: far
    under the span the low curve, far over it the high one)."""
    out = {}
    for dyn in DYNS:
        fc, db = m.load_eq(inst, which, dyn, midi)[:2]
        out[dyn] = (fc, db)
    return out


def eq_span(inst, which):
    """(from, to) of the curves per register, MIDI; None for a file with one curve."""
    d = json.loads(m.eq_file(which).read_text(encoding="utf-8")).get(inst) or {}
    br = d.get("by_register")
    return (float(br["from"]), float(br["to"])) if br else None


def note_terms(p):
    """Round 5's per-note terms (v21-v24), resolved per instrument, note and dynamic: each table
    is [(midi, value...)] per class, straight lines between the points and flat past the ends; p
    reads pp's row and f ff's (`synth`'s lookup)."""
    LEAK_BANDS = ((100.0, 800.0), (1000.0, 4000.0))
    out = io.StringIO()
    w = out.write
    w("/// Round 5's terms of one note at one dynamic (v21-v24; `modal_sax.synth`).\n")
    for inst in ("alto", "tenor"):
        lo, hi = RANGE[inst]
        w(f"/// The {inst}'s, {lo} to {hi}, per dynamic (pp, p, mf, f, ff).\n")
        w(f"pub const {inst.upper()}_TERMS: &[[NoteTerms; 5]] = &[\n")
        for midi in range(lo, hi + 1):
            cells = []
            for d in DYNS:
                key = {"p": "pp", "f": "ff"}.get(d, d)

                def row(name):
                    return (p[name] or {}).get(inst, {}).get(key)

                def at(rows, j, default=0.0):
                    return float(np.interp(midi, [r[0] for r in rows], [r[j] if len(r) > j else default for r in rows]))
                g = row("gamma_note")
                dg = at(g, 1) if g else 0.0
                nn = row("noise_note_db")
                nd = at(nn, 1) if nn else 0.0
                wn = row("wander_note")
                wz, wg = (at(wn, 1), at(wn, 2)) if wn else (1.0, 1.0)
                cw = row("colour_wander")
                cf, cs = (at(cw, 1), at(cw, 2)) if cw else (0.0, 0.0)
                leak = [-200.0, -200.0]
                for lo_, hi_, pts in (row("lip_leak") or []):
                    j = LEAK_BANDS.index((lo_, hi_))
                    v = float(np.interp(midi, [q[0] for q in pts], [q[1] for q in pts]))
                    leak[j] = v if v > -100.0 else -200.0
                cr = (p.get("cwander_reg") or {}).get(inst)
                if cr:                    # v58: the colour's fast wander per register
                    cf *= cr[0] if m.voice(midi, inst, p).register == 1 else cr[1]
                oc = m.dyn_entry((p.get("onset_colour") or {}).get(inst), d)   # v60: p apart from pp
                if oc and isinstance(oc[0], (list, tuple)):   # v58: per note
                    oc = (at(oc, 1), at(oc, 2))
                oc = tuple(oc) if oc and oc[0] else (0.0, 50.0)
                onz = p.get("onset_noise") or {}
                onz = onz.get(inst, {}) if inst in onz else onz
                bu = onz.get(d)           # `controls` reads the dynamic itself (no p -> pp)
                if bu and isinstance(bu[0], (list, tuple)):
                    bu = (at(bu, 1), at(bu, 2))
                bu = tuple(bu) if bu and bu[0] else (0.0, 30.0)
                air = m.air_db(p, inst, midi, d) if p["eq_partials"] else 0.0
                ons = m.partials_db(p, inst, midi, d) if p["onset_follow"] and p["air_db"] else 0.0
                ro = m.rest_open(p, inst, midi, d)     # v64: the reed's rest opening (1: none)
                zm = 1.0 / math.sqrt(ro) if ro != 1.0 else 1.0
                cells.append(f"NoteTerms {{ dgamma: {fl(dg)}, noise_db: {fl(nd)}, wander_z: {fl(wz)}, "
                             f"wander_g: {fl(wg)}, colour_fast: {fl(cf)}, colour_slow: {fl(cs)}, "
                             f"leak_db: [{fl(leak[0])}, {fl(leak[1])}], air_db: {fl(air)}, onset_db: {fl(ons)}, "
                             f"oc_db: {fl(oc[0])}, oc_ms: {fl(oc[1])}, burst_db: {fl(bu[0])}, burst_ms: {fl(bu[1])}, "
                             f"rest: {fl(ro)}, zeta_mul: {fl(zm)} }}")
            w("    [\n" + "".join(f"        {c},\n" for c in cells) + "    ],\n")
        w("];\n\n")
    w(f"/// v23's two leak bands (Hz): the low breath and the bright hiss.\npub const LEAK_BANDS: [(f64, f64); 2] = "
      f"[{', '.join(f'({fl(a)}, {fl(b)})' for a, b in LEAK_BANDS)}];\n\n")
    return out.getvalue()


def build():
    p = m.params(m.LATEST)
    rs = io.StringIO()
    w = rs.write
    w("// @generated by tools/soundlab/subjects/winds-sax/port/emit_halitus.py from modal_sax.py\n")
    w(f"// ({m.LATEST}). Do not edit by hand (MODELLING M31): change the reference or the emitter and\n")
    w("// run it again; `--check` is what the test of the same name holds.\n")
    w("//! Halitus's data, generated from the Python reference (`docs/winds/port-plan.md` §2).\n\n")
    w("#![allow(clippy::excessive_precision, clippy::approx_constant, clippy::unreadable_literal)]\n\n")
    w("use super::{EqCurve, NoteData, NoteTerms, ShelfLadder};\n\n")
    w(f"/// The reference version these numbers come from.\npub const VERSION: &str = \"{m.LATEST}\";\n")
    w(f"/// The loop's rate over the output's.\npub const OS: usize = {m.OS};\n")
    w(f"/// The output rate the radiation was computed at.\npub const SR: f64 = {fl(m.SR)};\n")
    w(f"/// The radiation's FIR length.\npub const NFIR: usize = {m.NFIR};\n")
    from scipy import signal
    h = signal.firwin(2 * 10 * m.OS + 1, 1.0 / m.OS, window=("kaiser", 5.0))
    w(f"/// `resample_poly(x, 1, {m.OS})`'s filter (scipy: firwin, Kaiser beta 5, {len(h)} taps): y[k] = sum h[i] x[{m.OS}k + {10 * m.OS} - i].\npub const DECIM: [f64; {len(h)}] = [{', '.join(fl(x) for x in h)}];\n")
    w(f"/// The tilt's top (held flat above it), Hz.\npub const TILT_TOP: f64 = {fl(m.TILT_TOP)};\n")
    w(f"/// The shelf ladder's slope (RBJ S).\npub const SHELF_S: f64 = {fl(SHELF_S)};\n")
    w(f"/// The tilts (dB an octave) the ladder's gains were fitted at.\npub const DS_GRID: [f64; {len(DS_GRID)}] = [{', '.join(fl(x) for x in DS_GRID)}];\n")
    for k in ("zeta", "wr_hz", "qr", "voicing", "seed_noise", "t_attack", "t_release", "noise",
              "fluct_gamma", "fluct_zeta", "fluct_cents", "fluct_hi", "fluct_lp", "flutter_cents",
              "jitter_cents", "tongue_ms", "tongue_open_ms", "tongue_leak", "overshoot", "gain_follow",
              "tilt_law", "law_hi", "drift_db", "drift_hz", "drift_slope"):
        w(f"pub const {k.upper()}: f64 = {fl(p[k])};\n")
    w("/// v37: the colour's smoothing critically damped (two real poles, -3 dB at `LAW_HI` once)\n"
      "/// in place of the Butterworth, whose step overshoots.\n"
      f"pub const LAW_CRIT: bool = {'true' if p.get('law_crit') else 'false'};\n")
    # v28-v30 (round 7): what the engine hard-codes about the colour and the drift is checked here
    assert p["sag_colour"] is False, "the engine's sag rides the level only (v28; the engine's round 6)"
    assert p["piv_cross"] is True, "the tuner measures the pivot from the cross-power (v29)"
    assert p["drift_lead"] >= 10.0, "the engine's drift is stationary (a causal filter run 10 s first; v30)"
    w("/// v29: of the held note's slow course (the breath's wander and the drift) the colour follows\n"
      "/// this share of the law; the attack, the accent and the release keep all of it.\n"
      f"pub const COLOUR_HOLD: f64 = {fl(p['colour_hold'])};\n")
    # v34 (round 8): the breath settles after the tongue's release, on the level only; v36
    # (round 9): per instrument
    assert not p["settle"] or p["settle_colour"] is False, "the engine's settle rides the level only (v34)"
    assert not p.get("settle_gamma"), "the engine's mouth pressure does not settle"

    def per_inst(tab):
        tab = tab or {}
        return {i: (tab[i] if i in tab else tab) for i in ("alto", "tenor")}
    sti = per_inst(p["settle"])
    w("/// v34: the breath settles after the tongue lets it go, on the level only: per instrument\n"
      "/// (alto, tenor) and dynamic (pp, p, mf, f, ff) the share a missing at the release and its\n"
      "/// time constant (ms); the level's breath is times 1 - a e^(-t / tau) from the release (v36:\n"
      "/// per instrument, the alto's pp swells in).\n"
      "pub const SETTLE: [[(f64, f64); 5]; 2] = [\n")
    def per_note(v):
        return isinstance(v, (list, tuple)) and len(v) > 0 and isinstance(v[0], (list, tuple))
    for i in ("alto", "tenor"):
        sts = [m.dyn_entry(sti[i], d) or (0.0, 50.0) for d in DYNS]
        # v60: a dynamic's settle per note goes to SETTLE_NOTE; here its first point (unused)
        sts = [(v[0][1], v[0][2]) if per_note(v) else v for v in sts]
        w("    [" + ", ".join("(" + fl(a) + ", " + fl(b) + ")" for a, b in sts) + "],\n")
    w("];\n")
    w("/// v60: a dynamic's settle per note, (MIDI, a, ms) straight between the notes and flat past\n"
      "/// the ends, per instrument (alto, tenor) and dynamic; empty: [`SETTLE`]'s.\n"
      "pub type SettleNote = &'static [(f64, f64, f64)];\n"
      "pub const SETTLE_NOTE: [[SettleNote; 5]; 2] = [\n")
    for i in ("alto", "tenor"):
        cells = []
        for d in DYNS:
            v = m.dyn_entry(sti[i], d)
            cells.append("&[" + ", ".join(f"({fl(q[0])}, {fl(q[1])}, {fl(q[2])})" for q in v) + "]" if per_note(v) else "&[]")
        w("    [" + ", ".join(cells) + "],\n")
    w("];\n")
    # v36: the onset's colour, now per note (`NoteTerms::oc_db`, `oc_ms`; v58)
    oci = p.get("onset_colour") or {}
    assert not oci or p.get("onset_pivot") == 0.0, "the engine turns the onset's colour about the power pivot"
    # v39 (round 11): the mf note blooms, then relaxes
    bli = p.get("bloom") or {}
    w("/// v39: the held note's bloom per instrument and dynamic: (the level's share, the colour's\n"
      "/// share, t1 ms, t2 ms); from the tongue's release the level's breath is times 1 + a b(t) and\n"
      "/// the colour's times 1 + c b(t), b flat at 1 to t1 and a raised cosine to 0 at t2.\n"
      "pub const BLOOM: [[(f64, f64, f64, f64); 5]; 2] = [\n")
    for i in ("alto", "tenor"):
        bl = [(bli.get(i) or {}).get({"p": "pp", "f": "ff"}.get(d, d)) or (0.0, 0.0, 1000.0, 2000.0) for d in DYNS]
        w("    [" + ", ".join("(" + ", ".join(fl(x) for x in b) + ")" for b in bl) + "],\n")
    w("];\n")
    w(f"pub const NOISE_BAND: (f64, f64) = ({fl(p['noise_band'][0])}, {fl(p['noise_band'][1])});\n")
    w(f"/// The mouth pressure per dynamic (pp, p, mf, f, ff), before the tuned scale.\npub const GAMMA: [f64; 5] = [{', '.join(fl(p['gamma'][d]) for d in DYNS)}];\n")
    w(f"/// The static tilt per dynamic, dB an octave.\npub const TILT: [f64; 5] = [{', '.join(fl(p['tilt'][d]) for d in DYNS)}];\n")
    w(f"/// The jaw's vibrato when on (`VIB`): cents, Hz, the colour's antiphase tilt.\npub const VIB: (f64, f64, f64) = ({fl(m.VIB['vib_cents'])}, {fl(m.VIB['vib_rate'])}, {fl(m.VIB['vib_tilt'])});\n")
    # v27: the release is the breath's curve per class (REL_IOWA_BREATH), carried to -70 dB
    assert p["release"] == "curve" and p["rel_table"] == "iowa", "the engine's release is v27's"
    w("/// v27's release: the breath's (dB, s after the note-off) knots per dynamic class (soft, mid,\n"
      "/// loud), `REL_IOWA_BREATH` carried on at its last slope to -70 dB (`rel_curve`); the breath\n"
      "/// is cut at the last knot and the loop let go 20 ms later.\n"
      "pub const REL_BREATH: [&[(f64, f64)]; 3] = [\n")
    for d in ("pp", "mf", "ff"):
        kd, ks = m.rel_curve(d, None, "iowa")
        w("    &[" + ", ".join(f"({fl(a)}, {fl(b)})" for a, b in zip(kd, ks)) + "],\n")
    w("];\n")
    w(f"/// The dynamic's class (0 soft, 1 mid, 2 loud) for pp, p, mf, f, ff.\npub const CLASS_OF: [usize; 5] = "
      f"[{', '.join(str({'soft': 0, 'mid': 1, 'loud': 2}[m.CLASS[d]]) for d in DYNS)}];\n")
    # v25: the bore's two voicing constants per instrument, from the free takes alone
    vt, fd = p["voice_top"], p["first_db"]
    assert isinstance(vt, dict) and isinstance(fd, dict), "v25 sets the voicing per instrument"
    w("/// v25: where the voicing stops (Hz) and the note's own resonance against the next in the\n"
      "/// first register (dB), per instrument (alto, tenor); fitted to the free takes alone.\n")
    w(f"pub const VOICE_TOP: [f64; 2] = [{fl(vt['alto'])}, {fl(vt['tenor'])}];\n")
    w(f"pub const FIRST_DB: [f64; 2] = [{fl(fd['alto'])}, {fl(fd['tenor'])}];\n")
    assert not p["soft_reed"], "v26's soft reed is not ported (rejected)"
    # round 4 (v16-v20): what the engine hard-codes about the new terms is checked here
    assert p["shimmer_db"] == 0.0, "the engine has no shimmer stage (v16 took it out)"
    assert tuple(p["fluct_lp_on"]) == ("gamma", "cents"), "the engine low-passes the breath's and the pitch's wander"
    assert p["eq"] in ("v46", "v53"), "the engine's calibration is v46's or v53's (the tenor's curves per register, its low register's loud fundamental held to its takes)"
    w("/// v50: the curve per register shapes only the partials (lobes of `PARTIAL_LOBE` f at k f),\n"
      "/// the whole range's the air between them, raised by the note's `air_db`.\n"
      f"pub const EQ_PARTIALS: bool = {'true' if p['eq_partials'] else 'false'};\n"
      f"pub const PARTIAL_LOBE: f64 = {fl(m.PARTIAL_LOBE)};\n")
    # v61: partial k's own lobe moved per note (`htrim`)
    ht = p.get("htrim") or {}
    w("/// v61: partial k's own lobe (`PARTIAL_LOBE`) moved by dB per note: (k, [(MIDI, dB)]) per\n"
      "/// instrument (alto, tenor), straight between the notes and flat past the ends.\n"
      "pub type PartialTrim = (u32, &'static [(f64, f64)]);\n"
      "pub const HTRIM: [&[PartialTrim]; 2] = [\n")
    for i in ("alto", "tenor"):
        rows = (ht.get(i) or {})
        w("    &[" + ", ".join(f"({int(k)}, &[" + ", ".join(f"({fl(a)}, {fl(b)})" for a, b in pts) + "])"
                            for k, pts in rows.items()) + "],\n")
    w("];\n")
    taus = []
    for inst in ("alto", "tenor"):
        st = (p["settle"] or {}).get(inst) or {}
        # (v60: a settle per note has its own time, `SETTLE_NOTE`; here its first point's)
        taus.append([((lambda v: (v[0][1], v[0][2]) if per_note(v) else v)(m.dyn_entry(st, d) or (0.0, 90.0)))[1] / 1000.0
                     for d in DYNS])
    w("/// v52: the onset's level follows the partials' (`NoteTerms::onset_db`), gone with this time\n"
      "/// constant (s) per instrument (alto, tenor) and dynamic: the breath's settle, 90 ms where none.\n"
      "pub const ONSET_TAU: [[f64; 5]; 2] = [" + ", ".join("[" + ", ".join(fl(x) for x in r) + "]" for r in taus) + "];\n")
    w("/// v56: the air's own curve between the partials (`air_shape`), dB at [`AIR_BANDS`] (Hz; held\n"
      "/// beyond, straight between in log frequency), per instrument (alto, tenor) and dynamic; None:\n"
      "/// none.\n"
      f"pub const AIR_BANDS: [f64; 3] = [{', '.join(fl(x) for x in m.AIR_BANDS)}];\n"
      "pub const AIR_SHAPE: [[Option<[f64; 3]>; 5]; 2] = [\n")
    for inst in ("alto", "tenor"):
        row = []
        for d in DYNS:
            ash = m.air_shape(p, inst, d)
            row.append("None" if ash is None else "Some([" + ", ".join(fl(x) for x in ash[1]) + "])")
        w("    [" + ", ".join(row) + "],\n")
    w("];\n")
    sdb = p["scaled_db"] if isinstance(p["scaled_db"], dict) else {"alto": p["scaled_db"], "tenor": p["scaled_db"]}
    w("/// v57: on the scaled bore (a tuned scale over `SCALED_AT`: the top notes' lower mode plays the\n"
      "/// note) the fingering's own mode's weight, dB, per instrument (alto, tenor); 0: untouched.\n"
      "pub const SCALED_AT: f64 = 1.3;\n"
      f"pub const SCALED_DB: [f64; 2] = [{fl(sdb['alto'])}, {fl(sdb['tenor'])}];\n")
    trims, accents = [], []
    for inst in ("alto", "tenor"):
        row = []
        for d in DYNS:
            t = (p["noise_trim_db"] or {}).get(inst, {}).get(d, 0.0)
            row.append(tuple(t) if isinstance(t, (tuple, list)) else (t, -1.0, 0.0))
        trims.append(row)
        a = (p["accent_low"] or {}).get(inst)
        accents.append((a[0], a[1], a[2], a[3], [1.0 if d in a[4] else 0.0 for d in DYNS]) if a
                       else (0.0, 50.0, 0.0, 1.0, [0.0] * 5))
    w("/// v16's turbulence trim per instrument (alto, tenor) and dynamic: (dB, MIDI, MIDI), none at\n"
      "/// the first MIDI and under, all of it from the second up, straight between.\n"
      "pub const NOISE_TRIM: [[(f64, f64, f64); 5]; 2] = [\n")
    for row in trims:
        w("    [" + ", ".join(f"({fl(a)}, {fl(b)}, {fl(c)})" for a, b, c in row) + "],\n")
    w("];\n")
    w(f"/// v18's tongue push on the reed per dynamic (the mouth pressure's units).\n"
      f"pub const TONGUE_PUSH: [f64; 5] = [{', '.join(fl((p['tongue_push'] or {}).get(d, 0.0)) for d in DYNS)}];\n")
    sm = ENGINE["slur_ms"]
    w("/// Round 25 (the engine's own): a slur's length per instrument (alto, tenor), ms: the bore's\n"
      "/// modes slide from the old fingering's to the new one's while the reed sounds on.\n"
      f"pub const SLUR_MS: [f64; 2] = [{fl(sm['alto'])}, {fl(sm['tenor'])}];\n"
      "/// Mid-slur the modes' Q falls to (1 - this) of the straight line, per instrument (a tone\n"
      "/// hole half open radiates and rubs).\n"
      f"pub const SLUR_LOSS: [f64; 2] = [{fl(ENGINE['slur_loss']['alto'])}, {fl(ENGINE['slur_loss']['tenor'])}];\n"
      "/// Over twice the slur the mouth pressure dips to (1 - this) at its middle, per instrument\n"
      "/// (the takes' level dips 4 dB as the fingering changes).\n"
      f"pub const SLUR_DIP: [f64; 2] = [{fl(ENGINE['slur_dip']['alto'])}, {fl(ENGINE['slur_dip']['tenor'])}];\n")
    rst, vt = ENGINE["rel_start"], ENGINE["vib_tilt"]
    w("/// Round 30 (the engine's own): the release starts this far into `REL_BREATH`, s, per class\n"
      "/// (soft, mid, loud), the breath taken up to its level there: the takes' knee, where their\n"
      "/// fall turns faster than 30 dB/s; before it the takes ease off as the player's diminuendo.\n"
      f"pub const REL_START: [f64; 3] = [{', '.join(fl(x) for x in rst)}];\n"
      "/// Round 30 (the engine's own): the vibrato's colour tilt on the ladder per instrument (alto,\n"
      "/// tenor), in place of the reference's `VIB.2`. The reference tilts zero-phase bands; the\n"
      "/// ladder's shelves, their gains moved at the vibrato's rate, also move the harmonics' phase,\n"
      "/// a frequency swing in quadrature that bent the heard pitch (10 cents read 11-13) and set\n"
      "/// the level's swing 40-60 degrees off the takes'. The level's swing is `VIB_AM` instead.\n"
      f"pub const VIB_TILT: [f64; 2] = [{fl(vt['alto'])}, {fl(vt['tenor'])}];\n"
      "/// Round 30 (the engine's own): the vibrato's swing of the level, per instrument (alto, tenor):\n"
      "/// dB per 10 cents and its phase re the pitch's wave, degrees; a gain on the output.\n"
      f"pub const VIB_AM: [(f64, f64); 2] = [({fl(ENGINE['vib_am']['alto'][0])}, {fl(ENGINE['vib_am']['alto'][1])}), "
      f"({fl(ENGINE['vib_am']['tenor'][0])}, {fl(ENGINE['vib_am']['tenor'][1])})];\n"
      "/// Round 31 (the engine's own): past `VIB_KNEE.0` cents the swing's gain leaves the straight\n"
      "/// line with its slope and bends towards `VIB_KNEE.1` dB (the takes' vibratos reach 11 cents).\n"
      f"pub const VIB_KNEE: (f64, f64) = ({fl(ENGINE['vib_knee'][0])}, {fl(ENGINE['vib_knee'][1])});\n"
      "/// Round 30 (the engine's own): the whole instrument's output, dB, both saxophones alike.\n"
      f"pub const OUTPUT_DB: f64 = {fl(ENGINE['output_db'])};\n")
    lp = ENGINE["low_push"]
    w("/// Round 6 (the engine's own, not the reference's): the low notes' tongue push at every dynamic,\n"
      "/// per instrument (alto, tenor): (push, MIDI where full, MIDI where gone); the note's push is\n"
      "/// the larger of this and the dynamic's.\n"
      f"pub const LOW_PUSH: [(f64, f64, f64); 2] = [{', '.join('(' + ', '.join(fl(x) for x in lp[i]) + ')' for i in ('alto', 'tenor'))}];\n")
    w("/// v18's low notes' accent per instrument (alto, tenor): (dB, decay ms, MIDI where full, MIDI\n"
      "/// where gone, on per dynamic).\n"
      "pub const ACCENT_LOW: [(f64, f64, f64, f64, [f64; 5]); 2] = [\n")
    for a in accents:
        w(f"    ({fl(a[0])}, {fl(a[1])}, {fl(a[2])}, {fl(a[3])}, [{', '.join(fl(x) for x in a[4])}]),\n")
    w("];\n\n")
    w(note_terms(p))
    blob = io.BytesIO()
    blob.write(b"CALR")
    entries = []
    worst = 0.0
    for inst in ("alto", "tenor"):
        lo, hi = RANGE[inst]
        notes = []
        for midi in range(lo, hi + 1):
            v = m.voice(midi, inst, p)
            pos, rows = fit_shelves(v.f)
            err = shelf_error(v.f, pos, rows)
            worst = max(worst, max(e for ds, e in zip(DS_GRID, err) if abs(ds) <= 3.0))
            ir0 = np.fft.irfft(v.H, m.NFIR)
            norm = float(np.max(np.abs(ir0)))
            entries.append((inst, midi, v.H, norm))
            notes.append((midi, v, pos, rows))
            print(f"{inst} {midi}: {len(v.w)} modes, register {v.register}, shelf err "
                  + " ".join(f"{e:.2f}" for e in err), flush=True)
        for midi, v, pos, rows in notes:
            w(f"const {inst.upper()}_{midi}_W: &[f64] = {arr(v.w)};\n")
            w(f"const {inst.upper()}_{midi}_Q: &[f64] = {arr(v.Q)};\n")
            w(f"const {inst.upper()}_{midi}_C: &[f64] = {arr(v.C)};\n")
            w(f"const {inst.upper()}_{midi}_SHELF: &[f64] = {arr(pos)};\n")
            w(f"const {inst.upper()}_{midi}_GAINS: &[f64] = {arr(rows.reshape(-1))};\n")
        w(f"\n/// The {inst}'s notes, {lo} to {hi}, in order.\npub const {inst.upper()}: &[NoteData] = &[\n")
        for midi, v, pos, rows in notes:
            U = f"{inst.upper()}_{midi}"
            w(f"    NoteData {{ midi: {midi}, register: {v.register}, i_note: {v.i_note}, f: {fl(v.f)}, "
              f"f_mode: {fl(v.f_mode)}, w: {U}_W, q: {U}_Q, c: {U}_C, d: {fl(v.d)}, "
              f"reed: ({', '.join(fl(x) for x in m.reed_at(p, inst, midi, v.horn.x0))}), "
              f"shelf: ShelfLadder {{ pos: {U}_SHELF, gains: {U}_GAINS }} }},\n")
        w("];\n\n")
        span = eq_span(inst, p["eq"])
        for name, midi_at, what in (("EQ", None, "the whole range's"), ("EQ_LOW", -1000, "the low register's"),
                                    ("EQ_HIGH", 1000, "the high register's")):
            cur = eq_curves(inst, p["eq"], midi_at if span else None)
            w(f"/// The {inst}'s calibration ({p['eq']}, {what}) per dynamic (pp, p, mf, f, ff), resolved as `load_eq` does.\n")
            w(f"pub const {inst.upper()}_{name}: [EqCurve; 5] = [\n")
            for dyn in DYNS:
                fc, db = cur[dyn]
                w(f"    EqCurve {{ fc: {arr(fc)}, db: {arr(db)} }},\n")
            w("];\n")
        sp = f"Some(({fl(span[0])}, {fl(span[1])}))" if span else "None"
        w(f"/// v48: the {inst}'s curves per register: the low one to the first MIDI, the high from the\n"
          f"/// second, straight between; None: one curve.\npub const {inst.upper()}_EQ_SPAN: Option<(f64, f64)> = {sp};\n\n")
    blob.write(struct.pack("<II", 1, len(entries)))
    for inst, midi, H, norm in entries:
        blob.write(struct.pack("<BBHId", 0 if inst == "alto" else 1, midi, 0, len(H), norm))
        blob.write(np.stack([H.real, H.imag], 1).astype("<f4").tobytes())
    print(f"shelf ladder: worst third-octave error within |ds| <= 3: {worst:.2f} dB")
    return rs.getvalue(), blob.getvalue()


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    rs, blob = build()
    if a.check:
        same = OUT_RS.read_text(encoding="utf-8").replace("\r\n", "\n") == rs and OUT_BIN.read_bytes() == blob
        print("same" if same else "DIFFERENT")
        return 0 if same else 1
    OUT_RS.write_text(rs, encoding="utf-8", newline="\n")
    OUT_BIN.write_bytes(blob)
    print(f"wrote {OUT_RS} and {OUT_BIN} ({len(blob)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
