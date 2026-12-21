"""amber_rule.py: every amber of the kit (strip tints, selected, rack keys) by one rule: the mean OKLab lightness and
chroma of the cool families' colour for the same part, in amber's own hue. Night takes Calm's chroma."""
import math, notes as N, desk_tokens as T
from warm_alt import lab, hexc, COOL, D
m = N.mix


def cools(look):
    t = T.BASE[look]; dark = t["dark"]; X = {**D[T.SETS[look][0]]["base"], **D[T.SETS[look][0]]["derived"]}
    st = X["accent.selection_tint"]; sa = int(st[7:9], 16) / 255
    P = {k: [] for k in ("t10", "t18", "t26", "t10_sel", "t18_sel", "top", "foot", "sub", "top18", "foot18", "sub18", "beat")}
    for f in COOL:
        hue = X["hue." + f][:7]
        a, b, c = (m(t["strip"], hue, w) for w in ((0.10 if dark else 0.08), 0.18, 0.26))
        P["t10"].append(a); P["t18"].append(b); P["t26"].append(c)
        P["t10_sel"].append(m(a, st[:7], sa)); P["t18_sel"].append(m(b, st[:7], sa))
        top = m(t["panel"], hue, 0.34); P["top"].append(top)
        P["foot"].append(m(t["panel"], hue, 0.24) if dark else m(top, t["inner"], 0.35))
        P["sub"].append(m(t["panel"], hue, 0.17))
        top = m(t["panel"], hue, 0.42); P["top18"].append(top)  # the rack's keys at «Color de pista» 18 %
        P["foot18"].append(m(t["panel"], hue, 0.32) if dark else m(top, t["inner"], 0.35))
        P["sub18"].append(m(t["panel"], hue, 0.25))
        P["beat"].append(T.values(look)[f"desk.rack.beat.{f}"])
    return P, lab(X["hue.dynamics"])


def mean(hs):
    L = [lab(h) for h in hs]
    return sum(x[0] for x in L) / len(L), sum(math.hypot(x[1], x[2]) for x in L) / len(L)


def amber(look):
    P, am = cools(look); hue = math.atan2(am[2], am[1])
    cal = {k: mean(v)[1] for k, v in cools("calm")[0].items()}
    o = {}
    for k, hs in P.items():
        L, C = mean(hs)
        if look == "night": C = cal[k]
        if k.endswith("_sel"): C = cal[k[:3]] if look != "paper" else mean(P[k[:3]])[1]  # the blue tint's own chroma left out
        while not hexc(L, C, hue)[1]: C -= .0005
        o[k] = (hexc(L, C, hue)[0], round(L, 3), round(C, 3))
    return o


if __name__ == "__main__":
    for k in T.SETS:
        print(k, amber(k))
