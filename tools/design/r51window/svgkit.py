import re
"""SVG drawing kit for the Penpot design system: each component variant is one SVG (geometry
only, plain hex from the default look) plus a list of text specs the JS creates as real
Penpot texts. Every element carries an id (its layer name) and the token it stands for, kept
in a side map for an optional later token-binding pass."""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
D = json.load(open(os.path.join(HERE, "tokens.json")))
LOOK = "Slate Lapis Calm"


def tok(name, look=LOOK):
    """Hex (#RRGGBB) and alpha (0..1) of a token in a look; name without the 'color.' prefix."""
    t = D[look]
    v = t["base"].get(name) or t["derived"].get(name)
    if v is None:
        raise KeyError(name)
    a = int(v[7:9], 16) / 255 if len(v) == 9 else 1.0
    return v[:7], a


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")


_G = [0]


def _gid():
    """Gradient ids unique across pictures (an HTML preview holds many SVGs in one document)."""
    _G[0] += 1
    return f"g{_G[0]}"


class Pic:
    """One SVG canvas: w × h at 1×, with a margin M round it for rings and shadows."""

    M = 6

    def __init__(self, name, w, h):
        self.name, self.w, self.h = name, w, h
        self.els, self.defs, self.texts, self.binds = [], [], [], []
        self.n = 0

    # -- helpers
    def _paint(self, token, opacity=1.0):
        if token.startswith("#"):
            return token[:7], opacity
        c, a = tok(token)
        return c, a * opacity

    def _id(self, name, token=None, prop="fill", op=1.0):
        self.n += 1
        if token and not token.startswith("#") and abs(op - 1.0) < 1e-6:
            self.binds.append([name, "color." + token, prop])
        return name

    def X(self, x):
        return round(x + self.M, 3)

    def Y(self, y):
        return round(y + self.M, 3)

    # -- shapes
    def rect(self, name, x, y, w, h, fill, r=0, opacity=1.0, stroke=None, sw=1.0, sopacity=1.0):
        attrs = f'id="{esc(name)}" x="{self.X(x)}" y="{self.Y(y)}" width="{w}" height="{h}"'
        if r:
            attrs += f' rx="{r}" ry="{r}"'
        if fill:
            c, a = self._paint(fill, opacity)
            attrs += f' fill="{c}"' + (f' fill-opacity="{round(a, 3)}"' if a < 1 else "")
            self._id(name, fill, "fill", opacity)
        else:
            attrs += ' fill="none"'
        if stroke:
            c, a = self._paint(stroke, sopacity)
            # inner stroke: inset the rect by half the stroke
            attrs = attrs.replace(f'x="{self.X(x)}" y="{self.Y(y)}" width="{w}" height="{h}"',
                                  f'x="{self.X(x + sw / 2)}" y="{self.Y(y + sw / 2)}" width="{w - sw}" height="{h - sw}"')
            if r:
                attrs = attrs.replace(f'rx="{r}" ry="{r}"', f'rx="{max(r - sw / 2, 0)}" ry="{max(r - sw / 2, 0)}"')
            attrs += f' stroke="{c}" stroke-width="{sw}"' + (f' stroke-opacity="{round(a, 3)}"' if a < 1 else "")
            self._id(name, stroke, "strokeColor", sopacity)
        self.els.append(f"<rect {attrs}/>")

    def rrect_top(self, name, x, y, w, h, fill, r):
        """A rect with only its top corners rounded (a tab)."""
        c, a = self._paint(fill)
        X, Y = self.X(x), self.Y(y)
        d = f"M {X} {Y + h} L {X} {Y + r} Q {X} {Y} {X + r} {Y} L {X + w - r} {Y} Q {X + w} {Y} {X + w} {Y + r} L {X + w} {Y + h} Z"
        self.els.append(f'<path id="{esc(name)}" d="{d}" fill="{c}"/>')
        self._id(name, fill)

    def disc(self, name, cx, cy, r, fill, opacity=1.0):
        c, a = self._paint(fill, opacity)
        self.els.append(f'<circle id="{esc(name)}" cx="{self.X(cx)}" cy="{self.Y(cy)}" r="{round(r, 3)}" fill="{c}"' +
                        (f' fill-opacity="{round(a, 3)}"' if a < 1 else "") + "/>")
        self._id(name, fill, "fill", opacity)

    def ring(self, name, cx, cy, r, stroke, sw, opacity=1.0):
        c, a = self._paint(stroke, opacity)
        self.els.append(f'<circle id="{esc(name)}" cx="{self.X(cx)}" cy="{self.Y(cy)}" r="{round(r, 3)}" fill="none" stroke="{c}" stroke-width="{sw}"' +
                        (f' stroke-opacity="{round(a, 3)}"' if a < 1 else "") + "/>")
        self._id(name, stroke, "strokeColor", opacity)

    def path(self, name, d_fn, stroke, sw, opacity=1.0, cap="round", fill=None):
        """d_fn(X, Y) returns the d string, given the coordinate mappers."""
        c, a = self._paint(stroke, opacity)
        f = "none"
        if fill:
            f, _ = self._paint(fill)
        self.els.append(f'<path id="{esc(name)}" d="{d_fn(self.X, self.Y)}" fill="{f}" stroke="{c}" stroke-width="{sw}" stroke-linecap="{cap}" stroke-linejoin="round"' +
                        (f' stroke-opacity="{round(a, 3)}"' if a < 1 else "") + "/>")
        self._id(name, stroke, "strokeColor", opacity)

    def arc(self, name, cx, cy, r, a0, a1, stroke, sw, opacity=1.0, cap="round"):
        def d(X, Y):
            p = lambda a: (X(cx + r * math.cos(math.radians(a))), Y(cy + r * math.sin(math.radians(a))))
            x0, y0 = p(a0)
            x1, y1 = p(a1)
            large = 1 if abs(a1 - a0) > 180 else 0
            return f"M {x0:.3f} {y0:.3f} A {r} {r} 0 {large} 1 {x1:.3f} {y1:.3f}"
        self.path(name, d, stroke, sw, opacity, cap)

    def line(self, name, x0, y0, x1, y1, stroke, sw, opacity=1.0, cap="round"):
        self.path(name, lambda X, Y: f"M {X(x0):.3f} {Y(y0):.3f} L {X(x1):.3f} {Y(y1):.3f}", stroke, sw, opacity, cap)

    def grad_rect(self, name, x, y, w, h, r, stops, vertical=True):
        gid = _gid()
        x2, y2 = ("0", "1") if vertical else ("1", "0")
        st = "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in stops)
        self.defs.append(f'<linearGradient id="{gid}" x1="0" y1="0" x2="{x2}" y2="{y2}">{st}</linearGradient>')
        self.els.append(f'<rect id="{esc(name)}" x="{self.X(x)}" y="{self.Y(y)}" width="{w}" height="{h}" rx="{r}" ry="{r}" fill="url(#{gid})"/>')

    def grad_disc(self, name, cx, cy, r, stops, radial=None):
        gid = _gid()
        st = "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in stops)
        if radial:
            fx, fy, rr = radial
            self.defs.append(f'<radialGradient id="{gid}" cx="{fx}" cy="{fy}" r="{rr}">{st}</radialGradient>')
        else:
            self.defs.append(f'<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1">{st}</linearGradient>')
        self.els.append(f'<circle id="{esc(name)}" cx="{self.X(cx)}" cy="{self.Y(cy)}" r="{round(r, 3)}" fill="url(#{gid})"/>')

    # -- text (created as real Penpot text by the JS)
    def text(self, name, chars, role, ink, x, y, w, h, align="center", opacity=1.0):
        c, a = self._paint(ink)
        self.texts.append({"name": name, "chars": chars, "role": role, "color": c, "opacity": round(a * opacity, 3),
                           "x": x, "y": y, "w": w, "h": h, "align": align,
                           "token": None if ink.startswith("#") or abs(opacity - 1.0) > 1e-6 else "color." + ink})

    # -- output
    def svg(self):
        W, H = self.w + 2 * self.M, self.h + 2 * self.M
        defs = f"<defs>{''.join(self.defs)}</defs>" if self.defs else ""
        return f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{defs}{"".join(self.els)}</svg>'

    def spec(self, props):
        return {"name": self.name, "w": self.w, "h": self.h, "m": self.M, "svg": self.svg(),
                "texts": self.texts, "props": props, "binds": self.binds,
                "layers": [re.search(r' id="([^"]*)"', e).group(1).replace("&amp;", "&") for e in self.els]}


# ---------------------------------------------------------------- recessed well (cap.rs)
def well(p, x, y, w, h, fill, r=4):
    p.rect("Edge", x, y, w, h - 1, "control.edge", r)
    p.rect("Floor", x + 1, y + 1, w - 2, h - 3, fill, max(r - 1, 0))
    p.rect("Lip", x + 0.6 * r, y + h - 1, w - 1.2 * r, 1, "control.lip")


def focus_ring(p, x, y, w, h, r, sw=1, opacity=1.0):
    p.rect("Focus ring", x, y, w, h, None, r, stroke="accent.focus", sw=sw, sopacity=opacity)


ICONS = {
    "pencil": lambda ox, oy, X, Y: f"M {X(ox+3)} {Y(oy+13)} L {X(ox+3.6)} {Y(oy+10.2)} L {X(ox+10.8)} {Y(oy+3)} L {X(ox+13)} {Y(oy+5.2)} L {X(ox+5.8)} {Y(oy+12.4)} Z M {X(ox+9.4)} {Y(oy+4.4)} L {X(ox+11.6)} {Y(oy+6.6)}",
    "follow": lambda ox, oy, X, Y: f"M {X(ox+3)} {Y(oy+3)} L {X(ox+3)} {Y(oy+13)} M {X(ox+6)} {Y(oy+8)} L {X(ox+13)} {Y(oy+8)} M {X(ox+10)} {Y(oy+5)} L {X(ox+13)} {Y(oy+8)} L {X(ox+10)} {Y(oy+11)}",
    "chevron_down": lambda ox, oy, X, Y: f"M {X(ox)} {Y(oy)} L {X(ox+3.5)} {Y(oy+4)} L {X(ox+7)} {Y(oy)}",
    "chevron_up": lambda ox, oy, X, Y: f"M {X(ox)} {Y(oy+4)} L {X(ox+3.5)} {Y(oy)} L {X(ox+7)} {Y(oy+4)}",
    "chevron_left": lambda ox, oy, X, Y: f"M {X(ox+4)} {Y(oy)} L {X(ox)} {Y(oy+3.5)} L {X(ox+4)} {Y(oy+7)}",
    "chevron_right": lambda ox, oy, X, Y: f"M {X(ox)} {Y(oy)} L {X(ox+4)} {Y(oy+3.5)} L {X(ox)} {Y(oy+7)}",
    "plus": lambda ox, oy, X, Y: f"M {X(ox-3.5)} {Y(oy)} L {X(ox+3.5)} {Y(oy)} M {X(ox)} {Y(oy-3.5)} L {X(ox)} {Y(oy+3.5)}",
}


def icon(p, name, kind, ox, oy, ink, sw=1.2, opacity=1.0):
    p.path(name, lambda X, Y: ICONS[kind](ox, oy, X, Y), ink, sw, opacity)
