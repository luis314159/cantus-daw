"""The deep analysis's PNGs (matplotlib, Agg): <out>/figs/*.png. Called by `deep.py figures`."""
from collections import defaultdict
from pathlib import Path

import numpy as np
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

import deep  # noqa: E402
from deep_figs import (REF_SETS, colour, get, nmed, per_set, FEATURES, attack_usable)  # noqa: E402

plt.rcParams.update({"figure.dpi": 110, "font.size": 9, "axes.grid": True, "grid.alpha": 0.3})


def _models(rows):
    """The baselines, the modal model's first step and its last (the steps between are in the
    tables: on the figures they would hide the references)."""
    ms = sorted({r["set"] for r, _ in rows if r["art"] == "model"})
    modal = sorted((m for m in ms if m.startswith("modal:")), key=lambda m: int(m.split(":v")[1]))
    keep = [m for m in ms if not m.startswith("modal:")] + (modal[:1] + modal[-1:] if len(modal) > 1 else modal)
    return keep


def _sets(rows, group):
    return [s for s in REF_SETS if any(r["set"] == s and r["group"] == group for r, _ in rows)]


def fig_envelope(rows, figs):
    """Partial levels re the note's total, against the partial's frequency, smoothed per third
    of an octave, per set: the radiated spectral envelope."""
    edges = 2 ** np.arange(np.log2(100), np.log2(12000), 1 / 3)
    fc = np.sqrt(edges[:-1] * edges[1:])
    fig, axs = plt.subplots(2, 2, figsize=(12, 8), sharey=True)
    for gi, group in enumerate(("alto", "tenor")):
        for di, dyns in enumerate((("pp", "p"), ("mf", "f", "ff"))):
            ax = axs[gi, di]
            for s in _sets(rows, group) + _models(rows):
                acc = defaultdict(list)
                for r, m in rows:
                    if r["set"] != s or r["group"] != group or r["dyn"] not in dyns:
                        continue
                    lv = np.array([np.nan if v is None else v for v in m["rel_total_db"]], float)
                    snr = np.array([np.nan if v is None else v for v in m["snr_db"]], float)
                    fk = m["f_med"] * np.arange(1, len(lv) + 1)
                    for f, l, q in zip(fk, lv, snr):
                        if np.isfinite(l) and q > 10:
                            j = np.searchsorted(edges, f) - 1
                            if 0 <= j < len(fc):
                                acc[j].append(l)
                if not acc:
                    continue
                js = sorted(acc)
                y = [np.median(acc[j]) for j in js]
                ls = "-" if s in REF_SETS else "--"
                lw = 1.2 if s in REF_SETS else 2.2
                ax.semilogx(fc[js], y, ls, color=colour(s), lw=lw, label=s)
            ax.set_title(f"{group}, {'/'.join(dyns)}: partial level re the note's total")
            ax.set_xlabel("partial frequency (Hz)")
            ax.set_ylim(-75, 5)
            ax.legend(fontsize=7)
    axs[0, 0].set_ylabel("dB")
    axs[1, 0].set_ylabel("dB")
    fig.tight_layout()
    fig.savefig(figs / "envelope.png")
    plt.close(fig)


def fig_dynamics(rows, figs):
    order = ["pp", "p", "mf", "f", "ff"]
    fig, axs = plt.subplots(1, 3, figsize=(13, 4))
    for ax, (key, lab) in zip(axs, (("slope", "harmonic slope (dB/oct)"), ("centroid", "centroid (Hz)"),
                                    ("odd_even", "odd/even (dB)"))):
        for s in REF_SETS + tuple(_models(rows)):
            for group, mk in (("alto", "o"), ("tenor", "s")):
                xs, ys = [], []
                for i, d in enumerate(order):
                    v = nmed([get(m, ["bright", key]) for r, m in rows if r["set"] == s and r["group"] == group and r["dyn"] == d])
                    if np.isfinite(v):
                        xs.append(i)
                        ys.append(v)
                if xs:
                    ax.plot(xs, ys, "-" + mk, color=colour(s), lw=1 if s in REF_SETS else 2.2,
                            label=f"{s} ({group})", ms=4)
        ax.set_xticks(range(5), order)
        ax.set_title(lab + " by dynamic")
    axs[0].legend(fontsize=6)
    fig.tight_layout()
    fig.savefig(figs / "dynamics.png")
    plt.close(fig)


def fig_features(rows, figs):
    """Every feature of the ranked table: each reference set's median (dots, one per group) and
    each model's (bars across)."""
    models = _models(rows)
    n = len(FEATURES)
    cols = 5
    rws = int(np.ceil(n / cols))
    fig, axs = plt.subplots(rws, cols, figsize=(16, 3 * rws))
    for ax, (key, label, unit, reader, room) in zip(axs.ravel(), FEATURES):
        ps = per_set(rows, key, reader)
        refs = [(s, g, v) for (g, s), v in ps.items() if s in REF_SETS and np.isfinite(v)]
        for i, (s, g, v) in enumerate(sorted(refs)):
            ax.plot(0, v, "o" if g == "alto" else "s", color=colour(s), ms=6)
        for j, mo in enumerate(models):
            v = nmed([vv for (g, s), vv in ps.items() if s == mo])
            if np.isfinite(v):
                ax.plot([0.5 + j * 0.4], [v], "D", color=colour(mo) if mo in ("stk", "cyclone") else plt.cm.autumn(j / max(len(models), 1)), ms=7)
                ax.annotate(mo.replace("modal:", "m:"), (0.5 + j * 0.4, v), fontsize=6, rotation=45)
        ax.set_xlim(-0.4, 0.6 + 0.4 * len(models))
        ax.set_xticks([])
        ax.set_title(f"{label}" + (" *room" if room else ""), fontsize=8)
        ax.set_ylabel(unit, fontsize=7)
    for ax in axs.ravel()[n:]:
        ax.axis("off")
    fig.suptitle("Each set's median (dots: alto o, tenor s) against each model (diamonds)")
    fig.tight_layout()
    fig.savefig(figs / "features.png")
    plt.close(fig)


def fig_psd(rows, figs):
    fig, axs = plt.subplots(1, 2, figsize=(12, 4))
    for ax, what, lab in ((axs[0], "cents", "pitch (cents^2/Hz, dB)"), (axs[1], "level", "level (dB^2/Hz, dB)")):
        for s in REF_SETS + tuple(_models(rows)):
            curves = [np.array(m["psd"][what], float) for r, m in rows if r["set"] == s and m.get("psd")
                      and r["art"] != "vib" and np.all(np.isfinite(np.array(m["psd"][what], float)))]
            fr = [np.array(m["psd"]["f"], float) for r, m in rows if r["set"] == s and m.get("psd")]
            if not curves:
                continue
            L = min(len(c) for c in curves)
            ax.semilogx(fr[0][1:L], np.median([c[1:L] for c in curves], axis=0), color=colour(s),
                        lw=1 if s in REF_SETS else 2.2, ls="-" if s in REF_SETS else "--", label=s)
        ax.set_title("fluctuation spectrum of the " + lab + ", non-vibrato takes")
        ax.set_xlabel("modulation frequency (Hz)")
        ax.legend(fontsize=6)
    fig.tight_layout()
    fig.savefig(figs / "fluctuation-psd.png")
    plt.close(fig)


def _pick(rows, s, group, prefer=("mf", "f", "ff", "p", "pp")):
    """One take of a set in a group, the middle target note at the first dynamic found."""
    mid = deep.TARGETS[group][len(deep.TARGETS[group]) // 2 - 1]
    for d in prefer:
        for r, m in rows:
            if r["set"] == s and r["group"] == group and r["dyn"] == d and r["midi"] == mid and r["art"] != "vib":
                return r, m
    for r, m in rows:
        if r["set"] == s and r["group"] == group:
            return r, m
    return None, None


def fig_onsets(rows, figs, which="onset_db"):
    for group in ("alto", "tenor"):
        sets = [s for s in _sets(rows, group) if which != "onset_db" or not s.startswith("saxtimbre")] + _models(rows)
        fig, axs = plt.subplots(1, len(sets), figsize=(3 * len(sets), 3.4), sharey=True)
        for ax, s in zip(np.atleast_1d(axs), sets):
            r, m = _pick(rows, s, group)
            if not m or not m.get(which):
                continue
            t = np.array(m[which]["t"]) * 1000
            for k, row in enumerate(m[which]["db"][:6]):
                ax.plot(t, row, lw=1.2, color=plt.cm.viridis(k / 6), label=f"h{k + 1}")
            ax.set_ylim(-60, 8)
            ax.set_title(f"{s}\n{r['midi']} {r['dyn']}", fontsize=8)
            ax.set_xlabel("ms")
        np.atleast_1d(axs)[0].set_ylabel("dB re steady")
        np.atleast_1d(axs)[0].legend(fontsize=6)
        fig.suptitle(("The attack" if which == "onset_db" else "The release") + f": partials 1-6, {group}")
        fig.tight_layout()
        fig.savefig(figs / f"{'attack' if which == 'onset_db' else 'release'}-{group}.png")
        plt.close(fig)


def fig_shape(rows, figs):
    fig, axs = plt.subplots(1, 2, figsize=(12, 4))
    for ax, group in zip(axs, ("alto", "tenor")):
        for s in _sets(rows, group) + _models(rows):
            r, m = _pick(rows, s, group)
            if not m:
                continue
            w = np.array(m["shape"]["wave"], float)
            ax.plot(np.arange(len(w)) / len(w), w, color=colour(s), lw=1 if s in REF_SETS else 2,
                    label=f"{s} crest {m['shape']['crest']:.2f}")
        ax.set_title(f"one period, {group} (note {deep.TARGETS[group][len(deep.TARGETS[group]) // 2 - 1]})")
        ax.legend(fontsize=6)
    fig.tight_layout()
    fig.savefig(figs / "period-shape.png")
    plt.close(fig)


def fig_noise(rows, figs):
    fig, axs = plt.subplots(1, 2, figsize=(12, 4), sharey=True)
    for ax, group in zip(axs, ("alto", "tenor")):
        for s in _sets(rows, group) + _models(rows):
            curves = [np.array(m["noise_spec"]["db"], float) for r, m in rows
                      if r["set"] == s and r["group"] == group and m.get("noise_spec")]
            if not curves:
                continue
            fc = np.array([m["noise_spec"]["fc"] for r, m in rows if r["set"] == s and m.get("noise_spec")][0], float)
            ax.semilogx(fc, np.median(curves, axis=0), color=colour(s), lw=1 if s in REF_SETS else 2.2,
                        ls="-" if s in REF_SETS else "--", label=s)
        ax.set_title(f"the noise (what is not harmonic) per third octave, re the harmonic power, {group}")
        ax.set_xlabel("Hz")
        ax.legend(fontsize=6)
    axs[0].set_ylabel("dB")
    fig.tight_layout()
    fig.savefig(figs / "noise-spectrum.png")
    plt.close(fig)


def fig_specvib(rows, figs):
    fig, ax = plt.subplots(figsize=(7, 4))
    seen = set()
    for r, m in rows:
        if not m.get("sv") or not (r["set"] == "iowa-alto-1997" and r["art"] == "vib" or r["art"] == "model-vib"):
            continue
        sl = np.array([np.nan if v is None else v for v in m["sv"]["slope"]], float) * 100
        fk = m["f_med"] * np.arange(1, len(sl) + 1)
        ax.semilogx(fk, sl, ".-", color=colour(r["set"]), lw=0.8, alpha=0.7,
                    label=r["set"] if r["set"] not in seen else None)
        seen.add(r["set"])
    ax.legend(fontsize=7)
    ax.set_title("spectral vibrato: each partial's dB per 100 cents of pitch (Iowa alto vib, anechoic; the model's jaw vibrato)",
                 fontsize=8)
    ax.set_xlabel("partial frequency (Hz)")
    ax.set_ylim(-150, 150)
    fig.tight_layout()
    fig.savefig(figs / "spectral-vibrato.png")
    plt.close(fig)


def all_figures(out):
    rows = deep.load_all(out)
    figs = Path(out) / "figs"
    figs.mkdir(parents=True, exist_ok=True)
    for fn in (fig_envelope, fig_dynamics, fig_features, fig_psd, fig_shape, fig_noise, fig_specvib):
        fn(rows, figs)
    fig_onsets(rows, figs, "onset_db")
    fig_onsets(rows, figs, "release_db")
    print("figures in", figs)
