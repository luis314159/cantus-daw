"""The kit's amber alternative (NOT approved): the lightness and OKLab chroma of the cool families' tints, in amber's own hue.
warm_alt.py -> values and contrasts; alt(look) -> {token: hex}."""
import math, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import notes as N, desk_tokens as T
COOL = ("modulation", "tone", "space", "source")
D = json.load(open(os.path.join(HERE, "tokens.json")))


def lab(h):
    r, g, b = [(c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4) for c in (int(h[i:i+2], 16) / 255 for i in (1, 3, 5))]
    l = (.4122214708*r + .5363325363*g + .0514459054*b) ** (1/3); m = (.2119034982*r + .6806995451*g + .1073969566*b) ** (1/3); s = (.0883024619*r + .2817188376*g + .6299787005*b) ** (1/3)
    return (.2104542553*l + .793617785*m - .0040720468*s, 1.9779984951*l - 2.428592205*m + .4505937099*s, .0259040371*l + .7827717662*m - .808675766*s)


def rgb(L, a, b):
    l = (L + .3963377774*a + .2158037573*b) ** 3; m = (L - .1055613458*a - .0638541728*b) ** 3; s = (L - .0894841775*a - 1.291485548*b) ** 3
    return [4.0767416621*l - 3.3077115913*m + .2309699292*s, -1.2684380046*l + 2.6097574011*m - .3413193965*s, -.0041960863*l - .7034186147*m + 1.707614701*s]


def hexc(L, C, h):
    lin = rgb(L, C * math.cos(h), C * math.sin(h))
    ok = all(-.0005 <= c <= 1.0005 for c in lin)
    f = lambda c: max(0, min(255, round(255 * (12.92*c if c <= .0031308 else 1.055 * max(c, 0) ** (1/2.4) - .055))))
    return "#%02X%02X%02X" % tuple(f(c) for c in lin), ok


def chroma(h):
    a = lab(h); return math.hypot(a[1], a[2])


def alt(look, cmax=None, verbose=False):
    v = T.values(look); t = T.BASE[look]; X = {**D[T.SETS[look][0]]["base"], **D[T.SETS[look][0]]["derived"]}
    am = lab(X["hue.dynamics"]); hue = math.atan2(am[2], am[1]); o = {}
    for q in ("t10", "t18"):
        cs = [lab(v[f"desk.strip.{f}.{q}"]) for f in COOL]
        L = sum(c[0] for c in cs) / 4; C = sum(math.hypot(c[1], c[2]) for c in cs) / 4
        if cmax: C = min(C, cmax[q] if isinstance(cmax, dict) else cmax)
        want = C
        while not hexc(L, C, hue)[1]: C -= .0005
        o["desk.strip.dynamics." + q] = hexc(L, C, hue)[0]
        if verbose: print(look, q, f"cool L {L:.3f} C {want:.3f}", "in gamut" if C == want else f"gamut holds C {C:.3f}", "hue %.0f" % math.degrees(hue), o["desk.strip.dynamics." + q], f"(14 %: {v['desk.strip.dynamics.'+q]} L {lab(v['desk.strip.dynamics.'+q])[0]:.3f} C {chroma(v['desk.strip.dynamics.'+q]):.3f})")
    return o


def report(look, o):
    X = {**D[T.SETS[look][0]]["base"], **D[T.SETS[look][0]]["derived"]}; st = X["accent.selection_tint"]; sa = int(st[7:9], 16) / 255
    rest, hov = o["desk.strip.dynamics.t10"], o["desk.strip.dynamics.t18"]; sel = N.mix(rest, st[:7], sa)
    c = lambda a, b: round(N.contrast(X[a][:7], b), 2)
    print("  ", look, rest, hov, "selected", sel,
          "| name", c("text.primary", rest), c("text.primary", hov), c("text.primary", sel),
          "| secondary rest/hover/sel", c("text.secondary", rest), c("desk.strip.ink_t18", hov), c("desk.strip.ink_sel", sel),
          "| amber edge", c("hue.dynamics", rest), c("hue.dynamics", hov), c("hue.dynamics", sel), "| meter", c("desk.meter.header", rest), c("desk.meter.header", hov), c("desk.meter.header", sel),
          "| EQ/+ placeholder", c("text.placeholder", rest), "sel ink", c("desk.strip.ink_sel", sel), "| LEDs", min(c("hue." + f, rest) for f in ("tone", "dynamics", "space", "modulation", "output", "source")), min(c("hue." + f, sel) for f in ("tone", "dynamics", "space", "modulation", "output", "source")))


if __name__ == "__main__":
    for k in T.SETS:
        o = alt(k, verbose=True); report(k, o)
        v = T.values(k); print("   14 % now:"); report(k, {n: v[n] for n in o})
        for f in COOL: print("     ", f, v[f"desk.strip.{f}.t10"], round(chroma(v[f"desk.strip.{f}.t10"]), 4))
