"""Measures an A board on the three questions the review asked (2026-12-20), so the passes are
measured, not eyeballed:

1. **Covered data** — does any word, chip or readout lie over drawn data? A module wraps its data
   (curves, bars, bursts, envelopes, notches — not grids or axes) in `data_open(s)` …
   `data_close(s)`. Every text box (measured with the real IBM Plex fonts) and every filled box
   drawn after the first data element is tested against points sampled every 1 px along the data.
2. **Knob size** — every knob (three or more concentric circles, the largest ≥ 8 px) is listed
   with its body diameter and its *visible* diameter: the outermost concentric disc whose colour
   stands ≥ 1.4:1 off the plate round it (sampled in the 100 % render at 1.35–1.6 r). A dark
   skirt on a dark plate does not count; the silver cap then is the knob the eye sees.
3. **Density** — words + knobs + chips per 100 × 100 px cell; the densest 200 × 200 window.

    python -c "import measure2; measure2.report(<module>)"   (renders A in Slate first)
"""
import math
import re
import statistics
import xml.etree.ElementTree as ET

from PIL import Image, ImageFont

from common2 import FONT, HEADER, FOOTER

DATA_ATTR = "data-role"


# ------------------------------------------------------------------ geometry
def _mat_mul(a, b):
    return (a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3],
            a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5])


def _parse_tf(t):
    m = (1, 0, 0, 1, 0, 0)
    for name, args in re.findall(r"(\w+)\(([^)]*)\)", t or ""):
        v = [float(x) for x in re.split(r"[ ,]+", args.strip()) if x]
        if name == "translate":
            n = (1, 0, 0, 1, v[0], v[1] if len(v) > 1 else 0)
        elif name == "scale":
            n = (v[0], 0, 0, v[1] if len(v) > 1 else v[0], 0, 0)
        elif name == "matrix":
            n = tuple(v)
        elif name == "rotate":
            a = math.radians(v[0])
            c, s_ = math.cos(a), math.sin(a)
            n = (c, s_, -s_, c, 0, 0)
            if len(v) == 3:
                n = _mat_mul(_mat_mul((1, 0, 0, 1, v[1], v[2]), n), (1, 0, 0, 1, -v[1], -v[2]))
        else:
            continue
        m = _mat_mul(m, n)
    return m


def _ap(m, x, y):
    return m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]


def _seg(p, q, out):
    n = max(1, int(math.hypot(q[0] - p[0], q[1] - p[1])))
    for i in range(n + 1):
        out.append((p[0] + (q[0] - p[0]) * i / n, p[1] + (q[1] - p[1]) * i / n))


def _path_pts(d):
    """Points of an M/L/Z path (svgkit's poly) and the end points of any other command."""
    pts, cur, start, out = [], None, None, []
    for cmd, args in re.findall(r"([MLHVAZmlhvaz])([^MLHVAZmlhvaz]*)", d):
        v = [float(x) for x in re.findall(r"-?\d*\.?\d+(?:e-?\d+)?", args)]
        if cmd == "M":
            cur = start = (v[0], v[1])
            out.append(cur)
            for i in range(2, len(v) - 1, 2):
                _seg(cur, (v[i], v[i + 1]), out)
                cur = (v[i], v[i + 1])
        elif cmd == "L":
            for i in range(0, len(v) - 1, 2):
                _seg(cur, (v[i], v[i + 1]), out)
                cur = (v[i], v[i + 1])
        elif cmd == "A" and len(v) >= 7:
            _seg(cur, (v[5], v[6]), out)
            cur = (v[5], v[6])
        elif cmd in "Zz" and start and cur:
            _seg(cur, start, out)
            cur = start
    return out


# ------------------------------------------------------------------ text boxes
def _face(family, weight):
    w = int(float(weight or 400))
    if "Mono" in family:
        return "IBMPlexMono-Medium.ttf" if w >= 500 else "IBMPlexMono-Regular.ttf"
    if "Condensed" in family:
        return {True: "IBMPlexSansCondensed-SemiBold.ttf", False: "IBMPlexSansCondensed-Medium.ttf"}[w >= 600]
    return "IBMPlexSans-SemiBold.ttf" if w >= 600 else "IBMPlexSans-Regular.ttf"


_FONTS = {}


def _font(face, size):
    k = (face, size)
    if k not in _FONTS:
        _FONTS[k] = ImageFont.truetype(str(FONT / face), max(1, round(size * 4)))  # ×4 for sub-pixel widths
    return _FONTS[k]


def text_box(x, y, s, size, family, weight, anchor, ls):
    f = _font(_face(family, weight), size)
    w = f.getlength(s) / 4 + ls * max(0, len(s) - 1)
    x0b, y0b, x1b, y1b = f.getbbox(s, anchor="ls")
    x0 = x - (w / 2 if anchor == "middle" else w if anchor == "end" else 0)
    return (x0, y + y0b / 4, x0 + w, y + y1b / 4)


# ------------------------------------------------------------------ colours
def _hex(c):
    c = c.strip()
    if c.startswith("#") and len(c) == 7:
        return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))
    if c.startswith("#") and len(c) == 4:
        return tuple(int(ch * 2, 16) for ch in c[1:])
    return None


def _lum(rgb):
    def ch(v):
        v /= 255
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = rgb
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def ratio(a, b):
    la, lb = _lum(a), _lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


# ------------------------------------------------------------------ the walk
def _strip(tag):
    return tag.split("}", 1)[-1]


def collect(svg_text):
    root = ET.fromstring(svg_text)
    grads = {}
    for g in root.iter():
        if _strip(g.tag) in ("linearGradient", "radialGradient"):
            cols = [_hex(st.get("stop-color", "")) for st in g if _strip(st.tag) == "stop"]
            cols = [c for c in cols if c]
            if cols:
                grads[g.get("id")] = tuple(round(sum(c[i] for c in cols) / len(cols)) for i in range(3))
    texts, boxes, data, circles = [], [], [], []
    order = [0]
    first_data = [None]

    def fill_rgb(el):
        f = el.get("fill", "none")
        if f.startswith("url(#"):
            return grads.get(f[5:-1])
        return _hex(f) if f != "none" else None

    def walk(el, m, in_data, op):
        tag = _strip(el.tag)
        if tag == "defs" or tag == "clipPath":
            return
        m = _mat_mul(m, _parse_tf(el.get("transform")))
        op = op * float(el.get("opacity", 1))
        in_data = in_data or el.get(DATA_ATTR) == "data"
        order[0] += 1
        k = order[0]
        if tag == "text":
            s = "".join(el.itertext())
            if s.strip():
                x, y = _ap(m, float(el.get("x", 0)), float(el.get("y", 0)))
                size = float(el.get("font-size", 12)) * m[0]
                box = text_box(x, y, s, size, el.get("font-family", ""), el.get("font-weight", 400),
                               el.get("text-anchor", "start"), float(el.get("letter-spacing", 0)) * m[0])
                texts.append(dict(k=k, s=s, box=box, size=size))
        elif in_data:
            if first_data[0] is None:
                first_data[0] = k
            pts = []
            if tag == "path":
                pts = _path_pts(el.get("d", ""))
            elif tag == "line":
                _seg((float(el.get("x1")), float(el.get("y1"))), (float(el.get("x2")), float(el.get("y2"))), pts)
            elif tag == "circle":
                cx, cy, r = (float(el.get(a)) for a in ("cx", "cy", "r"))
                pts = [(cx + r * math.cos(t / 8 * math.pi), cy + r * math.sin(t / 8 * math.pi)) for t in range(16)]
            elif tag == "rect":
                x, y, w, h = (float(el.get(a)) for a in ("x", "y", "width", "height"))
                _seg((x, y), (x + w, y), pts), _seg((x, y + h), (x + w, y + h), pts)
                _seg((x, y), (x, y + h), pts), _seg((x + w, y), (x + w, y + h), pts)
            data.extend(_ap(m, *p) + (k,) for p in pts)
        else:
            if tag == "rect" and el.get("fill", "none") != "none":
                o = op * float(el.get("opacity", 1))
                x, y = _ap(m, float(el.get("x")), float(el.get("y")))
                w, h = float(el.get("width")) * m[0], float(el.get("height")) * m[3]
                if o >= 0.5:
                    boxes.append(dict(k=k, box=(x, y, x + w, y + h)))
            if tag == "circle":
                o = op * float(el.get("opacity", 1))
                cx, cy = _ap(m, float(el.get("cx")), float(el.get("cy")))
                st = el.get("stroke")
                srgb = (grads.get(st[5:-1]) if st and st.startswith("url(#") else _hex(st) if st else None)
                circles.append(dict(cx=cx, cy=cy, r=float(el.get("r")) * m[0], rgb=fill_rgb(el), op=o,
                                    filt=el.get("filter") is not None, srgb=srgb,
                                    sw=float(el.get("stroke-width", 1)) * m[0]))
        for ch in el:
            walk(ch, m, in_data, op)

    walk(root, (1, 0, 0, 1, 0, 0), False, 1.0)
    return texts, boxes, data, circles, first_data[0], int(float(root.get("width"))), int(float(root.get("height")))


# ------------------------------------------------------------------ the three questions
def covered(texts, boxes, data, first, margin=0.5):
    out = []
    if first is None:
        return out
    cands = [("text", t["s"], t["box"]) for t in texts] + \
            [("box", "", b["box"]) for b in boxes if b["k"] > first]
    for kind, s, (x0, y0, x1, y1) in cands:
        if x1 - x0 > 600 or y1 - y0 > 300:  # a panel, not a label
            continue
        kk = None if kind == "text" else next(b["k"] for b in boxes if b["box"] == (x0, y0, x1, y1))
        n = sum(1 for (x, y, k) in data if x0 + margin < x < x1 - margin and y0 + margin < y < y1 - margin
                and (kk is None or k < kk))
        if n:
            out.append((kind, s, tuple(round(v) for v in (x0, y0, x1, y1)), n))
    return out


def knobs(circles, png):
    im = Image.open(png).convert("RGB")
    W, H = im.size
    groups = {}
    for c in circles:
        groups.setdefault((round(c["cx"]), round(c["cy"])), []).append(c)
    out = []
    for (cx, cy), cs in groups.items():
        cs = [c for c in cs if not c["filt"]]
        if len(cs) < 3 or max(c["r"] for c in cs) < 8:
            continue
        body = max(c["r"] for c in cs)
        ring = []
        for i in range(72):
            a = i / 72 * 2 * math.pi
            for f in (1.35, 1.45, 1.6):
                x, y = int(cx + body * f * math.cos(a)), int(cy + body * f * math.sin(a))
                if 0 <= x < W and 0 <= y < H:
                    ring.append(im.getpixel((x, y)))
        bg = tuple(int(statistics.median(p[i] for p in ring)) for i in range(3))
        visible = None
        # the outermost disc, or ring at least 1.2 px wide, that stands off the plate
        for c in sorted(cs, key=lambda c: -(c["r"] + (c["sw"] / 2 if c["srgb"] else 0))):
            if c["op"] < 0.7:
                continue
            if c["srgb"] and c["sw"] >= 1.2 and ratio(c["srgb"], bg) >= 1.4:
                visible = c["r"] + c["sw"] / 2
                break
            if c["rgb"] is not None and ratio(c["rgb"], bg) >= 1.4:
                visible = c["r"]
                break
        out.append(dict(cx=cx, cy=cy, body=round(2 * body, 1), visible=round(2 * (visible or 0), 1)))
    return sorted(out, key=lambda k: (k["cy"], k["cx"]))


def density(texts, boxes, kn, W, H):
    items = [((t["box"][0] + t["box"][2]) / 2, (t["box"][1] + t["box"][3]) / 2) for t in texts]
    items += [(k["cx"], k["cy"]) for k in kn]
    items += [((b["box"][0] + b["box"][2]) / 2, (b["box"][1] + b["box"][3]) / 2) for b in boxes
              if (b["box"][2] - b["box"][0]) < 200 and (b["box"][3] - b["box"][1]) < 40]
    items = [p for p in items if HEADER <= p[1] <= H - FOOTER]
    best = (0, 0, 0)
    for x in range(0, W - 199, 20):
        for y in range(HEADER, H - FOOTER - 199, 20):
            n = sum(1 for (a, b) in items if x <= a < x + 200 and y <= b < y + 200)
            if n > best[0]:
                best = (n, x, y)
    cells = [sum(1 for (a, b) in items if x <= a < x + 200 and y <= b < y + 200)
             for x in range(0, W - 199, 200) for y in range(HEADER, H - FOOTER - 199, 200)]
    return best, statistics.median(cells) if cells else 0


def measure(s, png):
    texts, boxes, data, circles, first, W, H = collect(s.svg())
    cov = covered(texts, boxes, data, first)
    kn = knobs(circles, png)
    dens = density(texts, boxes, kn, W, H)
    return dict(covered=cov, knobs=kn, density=dens, data_points=len(data), smallest_text=min(
        (t["size"] for t in texts if HEADER < t["box"][1] < H - FOOTER), default=None))


def report(mod, theme="slate"):
    from common2 import save
    s = mod.option_a(theme)
    tag = "A" if theme == "slate" else f"A-{theme}"
    save(s, mod.UNIT, tag)
    from common2 import OUT
    r = measure(s, OUT / f"{mod.UNIT}-{tag}.png")
    print(f"== {mod.UNIT} ({theme}) data points {r['data_points']}, smallest text {r['smallest_text']}")
    print("1. covered:", "none" if not r["covered"] else "")
    for kind, txt, box, n in r["covered"]:
        print(f"   {kind:4} {txt[:40]!r:44} {box} hides {n} data points")
    print("2. knobs (body / visible px):")
    for k in r["knobs"]:
        flag = "" if k["visible"] >= 36 else "  < 36"
        print(f"   at ({k['cx']},{k['cy']}): {k['body']} / {k['visible']}{flag}")
    (n, x, y), med = r["density"]
    print(f"3. densest 200x200: {n} items at ({x},{y}); median cell {med}")
    return r
