"""A small SVG kit for round 51's face mock-ups (design first; no production code).

Every element here is one the app's hand-drawn kit (ADR 0024, ADR 0074) can paint: filled
paths and circles, linear and radial gradients (the kit's `Brush`/`Fill`), strokes, rounded
rects, text in the bundled faces (IBM Plex Sans / Condensed / Mono, Barlow Semi Condensed,
Sofia Sans). No bitmaps, no blur filters except one soft drop shadow, which the kit draws
as its `light` recipe's shadow rings.

Render with tools/design/render.py (headless Edge with the app's fonts).
"""
import base64
import math
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RENDER = ROOT / "tools" / "design" / "render.py"

SANS = "IBM Plex Sans"
COND = "IBM Plex Sans Condensed"
MONO = "IBM Plex Mono"
BARLOW = "Barlow Semi Condensed"
SOFIA = "Sofia Sans Semi Condensed"


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


class Svg:
    def __init__(self, w, h, bg=None):
        self.w, self.h = w, h
        self.defs = []
        self.body = []
        self._ids = 0
        if bg:
            self.rect(0, 0, w, h, fill=bg)

    # ---- ids and defs ----
    def uid(self, p="g"):
        self._ids += 1
        return f"{p}{self._ids}"

    def lin(self, stops, x1=0, y1=0, x2=0, y2=1, units=None):
        i = self.uid("lg")
        u = f' gradientUnits="{units}"' if units else ""
        st = "".join(
            f'<stop offset="{o}" stop-color="{c}"' + (f' stop-opacity="{a}"' if a is not None else "") + "/>"
            for o, c, a in [(s + (None,))[:3] for s in stops]
        )
        self.defs.append(f'<linearGradient id="{i}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"{u}>{st}</linearGradient>')
        return f"url(#{i})"

    def rad(self, stops, cx=0.5, cy=0.5, r=0.5, fx=None, fy=None):
        i = self.uid("rg")
        f = (f' fx="{fx}"' if fx is not None else "") + (f' fy="{fy}"' if fy is not None else "")
        st = "".join(
            f'<stop offset="{o}" stop-color="{c}"' + (f' stop-opacity="{a}"' if a is not None else "") + "/>"
            for o, c, a in [(s + (None,))[:3] for s in stops]
        )
        self.defs.append(f'<radialGradient id="{i}" cx="{cx}" cy="{cy}" r="{r}"{f}>{st}</radialGradient>')
        return f"url(#{i})"

    def shadow(self, dy=2, blur=3, op=0.5):
        i = self.uid("sh")
        self.defs.append(
            f'<filter id="{i}" x="-30%" y="-30%" width="160%" height="160%">'
            f'<feDropShadow dx="0" dy="{dy}" stdDeviation="{blur}" flood-color="#000" flood-opacity="{op}"/></filter>'
        )
        return f"url(#{i})"

    def grain(self, base, speck, n=900, size=96, seed=7, rmax=0.9, op=0.5):
        """A seamless speckle tile (the kit's procedural tiles, skin/textures.rs): vinyl
        covering, hammered paint, carbon. Returns a fill url."""
        import random
        rnd = random.Random(seed)
        i = self.uid("pt")
        dots = "".join(
            f'<circle cx="{rnd.uniform(0, size):.1f}" cy="{rnd.uniform(0, size):.1f}" r="{rnd.uniform(0.25, rmax):.2f}" '
            f'fill="{speck if rnd.random() < 0.6 else "#000000"}" opacity="{rnd.uniform(0.15, op):.2f}"/>'
            for _ in range(n))
        self.defs.append(f'<pattern id="{i}" width="{size}" height="{size}" patternUnits="userSpaceOnUse">'
                         f'<rect width="{size}" height="{size}" fill="{base}"/>{dots}</pattern>')
        return f"url(#{i})"

    def clip(self, inner):
        i = self.uid("cp")
        self.defs.append(f'<clipPath id="{i}">{inner}</clipPath>')
        return f"url(#{i})"

    # ---- primitives ----
    def raw(self, s):
        self.body.append(s)

    def _attrs(self, fill=None, stroke=None, sw=None, op=None, filt=None, extra=""):
        a = f' fill="{fill}"' if fill is not None else ' fill="none"'
        if stroke:
            a += f' stroke="{stroke}"'
        if sw is not None:
            a += f' stroke-width="{sw}"'
        if op is not None:
            a += f' opacity="{op}"'
        if filt:
            a += f' filter="{filt}"'
        return a + extra

    def rect(self, x, y, w, h, r=0, fill=None, stroke=None, sw=None, op=None, filt=None, extra=""):
        self.body.append(f'<rect x="{x:.2f}" y="{y:.2f}" width="{w:.2f}" height="{h:.2f}" rx="{r}"'
                         + self._attrs(fill, stroke, sw, op, filt, extra) + "/>")

    def circle(self, cx, cy, r, fill=None, stroke=None, sw=None, op=None, filt=None, extra=""):
        self.body.append(f'<circle cx="{cx:.2f}" cy="{cy:.2f}" r="{r:.2f}"' + self._attrs(fill, stroke, sw, op, filt, extra) + "/>")

    def line(self, x1, y1, x2, y2, stroke, sw=1, op=None, cap="round", dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        o = f' opacity="{op}"' if op is not None else ""
        self.body.append(f'<line x1="{x1:.2f}" y1="{y1:.2f}" x2="{x2:.2f}" y2="{y2:.2f}" stroke="{stroke}" '
                         f'stroke-width="{sw}" stroke-linecap="{cap}"{d}{o}/>')

    def path(self, d, fill=None, stroke=None, sw=None, op=None, filt=None, extra=""):
        self.body.append(f'<path d="{d}"' + self._attrs(fill, stroke, sw, op, filt, extra) + "/>")

    def poly(self, pts, fill=None, stroke=None, sw=None, op=None, closed=False, join="round"):
        d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in pts) + (" Z" if closed else "")
        self.path(d, fill, stroke, sw, op, extra=f' stroke-linejoin="{join}" stroke-linecap="round"')

    def text(self, x, y, s, size=12, fill="#fff", family=SANS, weight=400, anchor="start", track=0.0,
             op=None, italic=False, upper=False):
        if upper:
            s = s.upper()
        ls = f' letter-spacing="{track * size:.2f}"' if track else ""
        o = f' opacity="{op}"' if op is not None else ""
        it = ' font-style="italic"' if italic else ""
        self.body.append(f'<text x="{x:.2f}" y="{y:.2f}" font-family="{family}" font-size="{size}" '
                         f'font-weight="{weight}" fill="{fill}" text-anchor="{anchor}"{ls}{o}{it}>{esc(s)}</text>')

    def image(self, x, y, w, h, png_path):
        data = base64.b64encode(pathlib.Path(png_path).read_bytes()).decode()
        self.body.append(f'<image x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="none" '
                         f'href="data:image/png;base64,{data}"/>')

    def group(self, inner_fn, transform=None, clip=None, op=None):
        t = f' transform="{transform}"' if transform else ""
        c = f' clip-path="{clip}"' if clip else ""
        o = f' opacity="{op}"' if op is not None else ""
        self.body.append(f"<g{t}{c}{o}>")
        inner_fn()
        self.body.append("</g>")

    def open(self, transform=None, clip=None, op=None):
        t = f' transform="{transform}"' if transform else ""
        c = f' clip-path="{clip}"' if clip else ""
        o = f' opacity="{op}"' if op is not None else ""
        self.body.append(f"<g{t}{c}{o}>")

    def close(self):
        self.body.append("</g>")

    def svg(self):
        return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" '
                f'viewBox="0 0 {self.w} {self.h}"><defs>{"".join(self.defs)}</defs>{"".join(self.body)}</svg>')

    def save(self, path, png=True, scale=1.0, png_out=None):
        path = pathlib.Path(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(self.svg(), encoding="utf-8")
        if png:
            out = pathlib.Path(png_out) if png_out else path.with_suffix(".png")
            out.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run([sys.executable, str(RENDER), str(path), str(out), str(scale)], check=True,
                           capture_output=True)
            return out
        return path


# ---------- geometry helpers ----------
A0, A1 = math.radians(135), math.radians(405)  # knob travel: 7 o'clock to 5 o'clock


def ang(v):
    return A0 + (A1 - A0) * v


def pt(cx, cy, r, a):
    return cx + r * math.cos(a), cy + r * math.sin(a)


def arc(cx, cy, r, a0, a1):
    x0, y0 = pt(cx, cy, r, a0)
    x1, y1 = pt(cx, cy, r, a1)
    large = 1 if abs(a1 - a0) > math.pi else 0
    sweep = 1 if a1 > a0 else 0
    return f"M{x0:.2f},{y0:.2f} A{r:.2f},{r:.2f} 0 {large} {sweep} {x1:.2f},{y1:.2f}"


def sector(cx, cy, r_in, r_out, a0, a1):
    """An annular sector's closed path (the kit's ring segment)."""
    x0, y0 = pt(cx, cy, r_out, a0)
    x1, y1 = pt(cx, cy, r_out, a1)
    x2, y2 = pt(cx, cy, r_in, a1)
    x3, y3 = pt(cx, cy, r_in, a0)
    large = 1 if abs(a1 - a0) > math.pi else 0
    return (f"M{x0:.2f},{y0:.2f} A{r_out:.2f},{r_out:.2f} 0 {large} 1 {x1:.2f},{y1:.2f} "
            f"L{x2:.2f},{y2:.2f} A{r_in:.2f},{r_in:.2f} 0 {large} 0 {x3:.2f},{y3:.2f} Z")


def mix(c1, c2, t):
    a = [int(c1[i:i + 2], 16) for i in (1, 3, 5)]
    b = [int(c2[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(a, b))


def lum(c):
    def ch(v):
        v = v / 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (int(c[i:i + 2], 16) for i in (1, 3, 5))
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def contrast(a, b):
    la, lb = lum(a), lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


# ---------- knobs (each maps onto a kit::skin::KnobShape) ----------
def socket(s, cx, cy, r, plate="#1b1f25"):
    """FL's sunk socket plate: a ring a shade darker than the deck, lit on its lower lip
    (kit: `well` + the light recipe's lower rim)."""
    s.circle(cx, cy, r, fill=s.lin([(0, mix(plate, "#000000", 0.45)), (1, mix(plate, "#ffffff", 0.06))]))
    s.circle(cx, cy, r - 1, fill=plate)


def knob_plain(s, cx, cy, r, v, accent="#e8a33d", arc_at_rest=False, ticks=0, body="#2a3038",
               pointer="#f2f4f6", default=0.0, scale_ink="#8a94a3"):
    """FL's plain knob: big dark body, soft top light, white pointer; the value arc only
    when it moves from its default (kit: KnobShape::Plain / knob_slate)."""
    if ticks:
        for i in range(ticks):
            a = ang(i / (ticks - 1))
            x0, y0 = pt(cx, cy, r + 4, a)
            x1, y1 = pt(cx, cy, r + 8, a)
            s.line(x0, y0, x1, y1, scale_ink, 1.2)
    if arc_at_rest or abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.5, ang(min(v, default)), ang(max(v, default))), stroke=accent, sw=2.2,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy, r, fill="#0b0d10", op=0.55, filt=s.shadow(2, 2.2, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(body, "#ffffff", 0.16)), (0.55, body), (1, mix(body, "#000000", 0.35))]))
    s.circle(cx, cy, r - 1.2, fill="none", stroke=mix(body, "#ffffff", 0.22), sw=0.8, op=0.6)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.30, a)
    x1, y1 = pt(cx, cy, r * 0.86, a)
    s.line(x0, y0, x1, y1, pointer, max(1.6, r * 0.11))


def knob_cap(s, cx, cy, r, v, accent, skirt="#1d2128", cap_metal=("#f4f5f6", "#9aa1aa", "#5d646d"), ticks=11,
             scale_ink="#9aa3b0", arc_on=True, default=0.0):
    """A dark knurled skirt under a small silver cap (FL's silver cap; kit KnobShape::Cap)."""
    if ticks:
        for i in range(ticks):
            a = ang(i / (ticks - 1))
            x0, y0 = pt(cx, cy, r + 4, a)
            x1, y1 = pt(cx, cy, r + (9 if i in (0, ticks - 1, ticks // 2) else 7), a)
            s.line(x0, y0, x1, y1, scale_ink, 1.1)
    if arc_on and abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.2, ang(min(v, default)), ang(max(v, default))), stroke=accent, sw=2.4,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy, r, fill="#000", op=0.6, filt=s.shadow(2.5, 2.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(skirt, "#ffffff", 0.18)), (1, mix(skirt, "#000000", 0.4))]))
    # knurling
    n = int(r * 1.6)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 0.8, a)
        s.line(x0, y0, x1, y1, mix(skirt, "#ffffff", 0.12), 0.7, op=0.8)
    cr = r * 0.62
    hi, mid, lo = cap_metal
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.5)
    s.circle(cx, cy, cr, fill=s.rad([(0, hi), (0.55, mid), (1, lo)], cx=0.38, cy=0.3, r=0.85))
    s.circle(cx, cy, cr, fill="none", stroke="#ffffff", sw=0.6, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.15, a)
    x1, y1 = pt(cx, cy, r - 1.5, a)
    s.line(x0, y0, x1, y1, "#111317", max(1.6, r * 0.09))


def knob_chicken(s, cx, cy, r, v, body="#17181b", pointer="#f1ead8", ticks=11, labels=None, scale_ink="#d9d2c0",
                 fs=9, family=None):
    """A chicken-head over a printed scale (kit KnobShape::ChickenHead)."""
    family = family or COND
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 3, a)
        x1, y1 = pt(cx, cy, r + 8, a)
        s.line(x0, y0, x1, y1, scale_ink, 1.3)
        if labels:
            lx, ly = pt(cx, cy, r + 16, a)
            s.text(lx, ly + fs * 0.35, labels[i], fs, scale_ink, family, 500, "middle")
    s.circle(cx, cy, r * 0.72, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r * 0.72, fill=s.lin([(0, mix(body, "#ffffff", 0.2)), (1, body)]))
    a = ang(v)
    # the head: a tapered pointer
    tip = pt(cx, cy, r + 1, a)
    l1 = pt(cx, cy, r * 0.42, a + math.pi / 2)
    l2 = pt(cx, cy, r * 0.42, a - math.pi / 2)
    tail = pt(cx, cy, r * 0.55, a + math.pi)
    s.poly([tip, l1, tail, l2], fill=s.lin([(0, mix(body, "#ffffff", 0.22)), (1, body)]), closed=True)
    x0, y0 = pt(cx, cy, r * 0.1, a)
    s.line(x0, y0, tip[0] - 2 * math.cos(a), tip[1] - 2 * math.sin(a), pointer, 1.8)


def knob_ring(s, cx, cy, r, v, accent, track="#2d333c", body="#20252c", default=0.0, sw=3.2):
    """FabFilter's value ring on a flat disc (kit KnobShape::Arc)."""
    s.path(arc(cx, cy, r, A0, A1), stroke=track, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r, ang(min(v, default)), ang(max(v, default))), stroke=accent, sw=sw,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy, r - sw - 2.5, fill=s.lin([(0, mix(body, "#ffffff", 0.08)), (1, mix(body, "#000000", 0.25))]),
             filt=s.shadow(1.5, 1.5, 0.5))
    a = ang(v)
    x, y = pt(cx, cy, r - sw - 6, a)
    s.circle(x, y, 1.9, fill="#ffffff")


# ---------- small parts ----------
def led(s, cx, cy, r, on, hue="#58e07a", off="#2a2f36"):
    if on:
        s.circle(cx, cy, r * 2.6, fill=s.rad([(0, hue, 0.45), (1, hue, 0)]))
        s.circle(cx, cy, r, fill=s.rad([(0, "#ffffff"), (0.35, hue), (1, mix(hue, "#000000", 0.3))], cx=0.4, cy=0.35))
    else:
        s.circle(cx, cy, r, fill=off, stroke="#000", sw=0.6, op=0.9)


def screw(s, cx, cy, r=4.2, metal="#8d949c"):
    s.circle(cx, cy, r, fill=s.rad([(0, mix(metal, "#ffffff", 0.5)), (1, mix(metal, "#000000", 0.45))], cx=0.35, cy=0.3))
    a = math.radians(30)
    s.line(cx - r * 0.7 * math.cos(a), cy - r * 0.7 * math.sin(a), cx + r * 0.7 * math.cos(a), cy + r * 0.7 * math.sin(a),
           mix(metal, "#000000", 0.6), 1.1)


def well(s, x, y, w, h, r=3, ground="#0c0e11", edge="#000000"):
    """A recessed value well (kit::well): dark ground, inner top shadow, lit lower lip."""
    s.rect(x, y, w, h, r, fill=ground)
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke=edge, sw=1, op=0.6)
    s.line(x + r, y + h - 0.4, x + w - r, y + h - 0.4, "#ffffff", 0.8, op=0.10)


def button(s, x, y, w, h, label, on=False, accent="#e8a33d", ground="#262b33", ink="#d8dde4", size=11,
           family=SANS, weight=600, r=3, lamp=True):
    top = mix(ground, "#ffffff", 0.10 if not on else 0.06)
    bot = mix(ground, "#000000", 0.25)
    s.rect(x, y, w, h, r, fill=s.lin([(0, top), (1, bot)]), stroke="#000", sw=0.8, op=None)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.12)
    tx = x + w / 2
    if lamp:
        led(s, x + 9, y + h / 2, 2.6, on, hue=accent)
        tx = x + 9 + (w - 9) / 2 + 2
    s.text(tx, y + h / 2 + size * 0.36, label, size, accent if on and not lamp else ink, family, weight, "middle")


def segmented(s, x, y, w, h, labels, chosen, accent, ground="#1a1e24", ink="#c9d0d9", size=11, family=SANS,
              on_ink="#14161a", sep="#ffffff", well_mix=("#000000", 0.3), edge="#000"):
    """A segmented choice. Light themes pass on_ink (text on the lit segment), sep (the
    hairlines between segments), well_mix (how the trough departs from the ground) and edge."""
    s.rect(x, y, w, h, 4, fill=mix(ground, well_mix[0], well_mix[1]), stroke=edge, sw=0.8)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, mix(accent, "#ffffff", 0.12)), (1, accent)]))
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, on_ink, family, 600, "middle")
        else:
            if i and i != chosen + 1:
                s.line(x + i * cw, y + 5, x + i * cw, y + h - 5, sep, 0.6, op=0.08 if sep == "#ffffff" else 0.35)
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, ink, family, 500, "middle")


def card(s, x, y, w, h, title=None, ground="#1d2229", edge="#0a0c0f", title_ink="#c4ccd6", accent=None, r=6,
         size=10.5, family=SANS, track=0.14, rule=True, shade=0.35):
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=shade)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(ground, "#ffffff", 0.04)), (1, mix(ground, "#000000", 0.08))]),
           stroke=edge, sw=1)
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.07)
    if title:
        tx = x + 12
        if accent:
            s.rect(x + 10, y + 11, 3, 10, 1.2, fill=accent)
            tx = x + 19
        s.text(tx, y + 20, title, size, title_ink, family, 600, track=track, upper=True)
        if rule:
            pass


def param(s, cx, top, label, value, unit, knob_fn, r=20, label_ink="#c9d0d9", value_ink="#eef1f4",
          unit_ink="#8f99a6", size=10.5, well_ground="#0d1014", family=SANS, track=0.10, well_w=None):
    """The param cell (ADR 0024 / research §7.7): label in tracked caps above, the knob,
    the value in a recessed well with its unit."""
    s.text(cx, top + 10, label, size, label_ink, family, 600, "middle", track=track, upper=True)
    ky = top + 22 + r
    knob_fn(cx, ky)
    wy = ky + r + 10
    ww = well_w or max(52, r * 2.6)
    well(s, cx - ww / 2, wy, ww, 18, 3, ground=well_ground)
    vs = f"{value}"
    s.text(cx + (0 if not unit else -3), wy + 13, vs, 11.5, value_ink, MONO, 500, "end" if unit else "middle")
    if unit:
        s.text(cx + 1, wy + 13, unit, 10, unit_ink, SANS, 500, "start")
    return wy + 18
