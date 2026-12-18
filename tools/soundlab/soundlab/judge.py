"""The perceptual judge (winds W0; `research/instruments-next/winds-design.md` §5.1): from the lab's
features of a pair (a variant or a model, and the recording) to a prediction of the owner's
answer to "which one is the recording?" — calibrated on his answers to the degradation ladder
before any wind model is tuned, so the model's gates measure what he hears (the cymbals' lesson:
every spectral test green, and he told them apart every time).

**The model.** Each trial's pair gives a vector of feature distances d (per lab key: |a - b| over
that key's spread across the recordings, `scales`). The chance of a right identification is a
2AFC psychometric function, p = 1/2 + 1/2 sigmoid(w . d + b): a pair he cannot tell apart sits at
chance, not at 0. Fitted by maximum likelihood with an L2 penalty (`fit`); "I can't tell" counts
as half right (the soft target 1/2). A catch question (one clip under two names) is no trial: it
checks the listener (`read_results`); nor is a pair of two recordings (the study's catch:
"which is the recording?" has no right answer), reported apart.

**The split.** A trial is held out when SHA-256 of its key (the note's file and the step's tag)
falls in the last third (`held_out`): 2/3 to fit, 1/3 to judge the fit. `evaluate` gives the
held-out AUC (does p order the trials where he named the recording above those where he could
not?), the log-loss against a constant rate, and the accuracy of p > 3/4; the study's bar is
AUC >= 0.8. **Why the page asks "don't guess".** In a forced choice a pair he cannot hear is
still right half the time, and those coin flips cap any AUC on right/wrong (a listener who
hears 1 trial in 8 and guesses the rest caps it near 0.6: `tests/test_winds_judge.py`). "I can't
tell" makes an inaudible pair say so; the bar is reachable only on a listener who uses it.

    python -I tools/soundlab/subjects/winds-sax/kitgen.py judge <calibration-kit-key dir> <results.json>... [--stage <dir>]

Features are read from the staged clips (`<root>/stage-calibration/{variant,recording}`, the
kit's input before matching) and cached in `<key dir>/features.json`.
"""
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import minimize

GATE_AUC = 0.8


# ---- the split

def held_out(key, salt="winds-w0"):
    h = hashlib.sha256(f"{salt}|{key}".encode("utf-8")).digest()
    return int.from_bytes(h[:8], "big") % 3 == 2


# ---- features to distances

def flatten(feats, prefix=""):
    """{feature: {key: value}} -> {"feature.key[i]": float}: scalars and the numbers of lists."""
    out = {}
    for k, v in feats.items():
        if k.startswith("_"):
            continue
        name = f"{prefix}{k}"
        if isinstance(v, dict):
            out.update(flatten(v, name + "."))
        elif isinstance(v, (list, tuple)):
            for i, u in enumerate(v):
                if isinstance(u, (int, float)) and u is not None and np.isfinite(u):
                    out[f"{name}[{i}]"] = float(u)
        elif isinstance(v, (int, float)) and not isinstance(v, bool) and np.isfinite(v):
            out[name] = float(v)
    return out


def scales(recordings, floor=1e-6):
    """Each key's spread across the recordings (1.4826 MAD, or the std where the MAD is 0)."""
    keys = sorted({k for r in recordings for k in r})
    out = {}
    for k in keys:
        v = np.array([r[k] for r in recordings if k in r])
        if len(v) < 2:
            continue
        s = 1.4826 * np.median(np.abs(v - np.median(v)))
        out[k] = float(max(s if s > 0 else np.std(v), floor))
    return out


def distances(a, b, sc, keys):
    """The pair's distance vector over `keys` (0 where either side lacks the key)."""
    return np.array([abs(a[k] - b[k]) / sc[k] if (k in a and k in b and k in sc) else 0.0 for k in keys])


# ---- the psychometric fit

def predict(X, w, b):
    return 0.5 + 0.5 / (1.0 + np.exp(-(X @ w + b)))


def fit(X, y, l2=1.0, weights=None):
    """(w, b) maximising the Bernoulli likelihood of y (1 right, 0 wrong, 0.5 "can't tell") under
    p = 1/2 + 1/2 sigmoid(X w + b), less l2 |w|^2 / 2. The columns are standardised inside (the
    weights returned are on X's own scale)."""
    X = np.asarray(X, float)
    y = np.asarray(y, float)
    wt = np.ones(len(y)) if weights is None else np.asarray(weights, float)
    mu, sd = X.mean(axis=0), X.std(axis=0)
    sd = np.where(sd > 1e-12, sd, 1.0)
    Z = (X - mu) / sd

    def loss(th):
        w, b = th[:-1], th[-1]
        p = np.clip(predict(Z, w, b), 1e-9, 1 - 1e-9)
        ll = np.sum(wt * (y * np.log(p) + (1 - y) * np.log(1 - p)))
        return -ll + 0.5 * l2 * np.sum(w * w)
    th0 = np.zeros(Z.shape[1] + 1)
    r = minimize(loss, th0, method="L-BFGS-B")
    w = r.x[:-1] / sd
    b = r.x[-1] - float(np.sum(r.x[:-1] * mu / sd))
    return w, b


def auc(score, truth):
    """The probability a right trial scores above a wrong one (ties half); None without both."""
    s, t = np.asarray(score, float), np.asarray(truth, float)
    pos, neg = s[t == 1], s[t == 0]
    if not len(pos) or not len(neg):
        return None
    gt = (pos[:, None] > neg[None, :]).sum() + 0.5 * (pos[:, None] == neg[None, :]).sum()
    return float(gt / (len(pos) * len(neg)))


def evaluate(X, y, keys_held, w, b):
    """The held-out report: n, AUC of p against "told" (the recording named; "can't tell" and a
    wrong pick are "not told"), log-loss of the fit and of a constant at the held-out trials' own
    mean, accuracy of p > 3/4 as "told"."""
    X, y = np.asarray(X, float), np.asarray(y, float)
    m = np.asarray(keys_held, bool)
    if not m.any():
        return {"n": 0}
    p = np.clip(predict(X[m], w, b), 1e-9, 1 - 1e-9)
    t = y[m]
    ll = float(-np.mean(t * np.log(p) + (1 - t) * np.log(1 - p)))
    c = float(np.clip(t.mean(), 1e-6, 1 - 1e-6))
    ll0 = float(-np.mean(t * np.log(c) + (1 - t) * np.log(1 - c)))
    told = (t == 1).astype(float)
    a = auc(p, told)
    acc = float(np.mean((p > 0.75) == (told == 1)))
    return {"n": int(m.sum()), "auc": a, "logloss": ll, "logloss_constant": ll0, "accuracy": acc,
            "passes": a is not None and a >= GATE_AUC}


# ---- the owner's answers

def read_results(path, tokens):
    """{trial id: target} from one results file (the page's own JSON, or an export holding it
    under `results`), and the catch questions passed / asked. Target: 1 the recording chosen, 0
    the other, 0.5 "can't tell"; an unanswered trial is left out."""
    d = json.loads(Path(path).read_text(encoding="utf-8"))
    d = d.get("results", d)
    out, catch = {}, [0, 0]
    for q in d.get("pref", []):
        va, vb = tokens.get(q["one"]), tokens.get(q["two"])
        if va == vb:
            catch[1] += 1
            catch[0] += q.get("choice") == "same"
            continue
        ch = q.get("choice")
        if ch is None:
            continue
        if ch == "same":
            out[q["phrase"]] = 0.5
        else:
            out[q["phrase"]] = 1.0 if (va if ch == "one" else vb) == "recording" else 0.0
    return out, catch


# ---- one calibration kit, end to end

def trial_features(key_dir, stage, subject_path, log=print):
    """{trial id: {"variant": flat features, "recording": flat features}}, cached in
    <key_dir>/features.json (a recording heard in several trials analysed once)."""
    from . import audio
    from .features import Note, analyse
    from .subject import Subject
    key_dir, stage = Path(key_dir), Path(stage)
    cache_p = key_dir / "features.json"
    cache = json.loads(cache_p.read_text(encoding="utf-8")) if cache_p.exists() else {}
    s = Subject(subject_path)
    names = s.features("*")
    lad = json.loads((key_dir / "ladder.json").read_text(encoding="utf-8"))["trials"]
    by_hash, out = {}, {}
    for it, k in sorted(lad.items()):
        if it in cache:
            out[it] = cache[it]
            continue
        row = {}
        for v in ("variant", "recording"):
            p = stage / v / f"{it}.wav"
            h = hashlib.sha256(p.read_bytes()).hexdigest()
            if h not in by_hash:
                x, sr = audio.read(p, 48000, channels=1)
                note = Note(x[:, 0], sr, "sustained", s.f_range, k["note"]["note"])
                by_hash[h] = flatten(analyse(note, names))
            row[v] = by_hash[h]
        out[it] = cache[it] = row
        log(f"  features {it}")
        cache_p.write_text(json.dumps(cache), encoding="utf-8")
    return out


def assemble(feats, answers, ladder_trials, exclude=()):
    """(X, y, held-out mask, trial ids, keys) over the answered trials."""
    sc = scales([f["recording"] for f in feats.values()])
    keys = sorted(k for k in sc if not any(k.startswith(e) for e in exclude))
    ids = sorted(t for t in answers if t in feats)
    X = np.array([distances(feats[t]["variant"], feats[t]["recording"], sc, keys) for t in ids])
    y = np.array([answers[t] for t in ids])
    held = np.array([held_out(f"{ladder_trials[t]['note']['path']}|{ladder_trials[t]['tag']}") for t in ids])
    return X, y, held, ids, keys


def report(X, y, held, keys, l2=1.0, top=12):
    w, b = fit(X[~held], y[~held], l2)
    ev = evaluate(X, y, held, w, b)
    ev["fit_n"] = int((~held).sum())
    sd = X[~held].std(axis=0) if (~held).any() else np.ones(len(keys))
    order = np.argsort(-np.abs(w * sd))
    ev["weights"] = [{"key": keys[i], "w_per_sd": float(w[i] * sd[i])} for i in order[:top]]
    ev["bias"] = float(b)
    return ev


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    key_dir = Path(argv[0])
    stage = Path(argv[argv.index("--stage") + 1]) if "--stage" in argv else key_dir.parent / "stage-calibration"
    res = [a for a in argv[1:] if a.endswith(".json") and a != str(stage)]
    key = json.loads((key_dir / "key.json").read_text(encoding="utf-8"))
    lad = json.loads((key_dir / "ladder.json").read_text(encoding="utf-8"))["trials"]
    subject_path = Path(__file__).resolve().parents[1] / "subjects" / key["subject"] / "subject.json"
    feats = trial_features(key_dir, stage, subject_path)
    answers, catch = {}, [0, 0]
    for r in res:
        a, c = read_results(r, key["tokens"])
        answers.update(a)
        catch = [catch[0] + c[0], catch[1] + c[1]]
    # two recordings against each other have no right answer: reported, never fitted
    pairs = {t: a for t, a in answers.items() if lad.get(t, {}).get("kind") == "recording_pair"}
    answers = {t: a for t, a in answers.items() if t not in pairs}
    X, y, held, ids, keys = assemble(feats, answers, lad, exclude=("loudness.", "room."))
    ev = report(X, y, held, keys)
    ev["catch"] = {"passed": catch[0], "asked": catch[1]}
    ev["recording_pairs"] = {t: {"answer": a, "heard_as_recording": lad[t]["note"]["path"]} for t, a in pairs.items()}
    ev["per_cue"] = {}
    for t, yy in zip(ids, y):
        c = lad[t].get("cue") or lad[t].get("model")
        e = ev["per_cue"].setdefault(c, {"n": 0, "right": 0.0})
        e["n"] += 1
        e["right"] += float(yy)
    print(json.dumps(ev, indent=1))
    (key_dir / "judge.json").write_text(json.dumps(ev, indent=1), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
