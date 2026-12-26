"""Shared plumbing for round 51's polish pass of six accepted faces (design only, no Rust):
Delay, Impetus, Tonsor, Vibrans, Tremor, Fluctus.

Boards are SVG made with the first batch's svgkit (every element is one the kit can paint) and
rendered straight at 200 % by headless Edge with all of the app's fonts. The window's header
and footer are drawn as vectors from measures of the newest code shots, so they are sharp at
200 % in both languages; the bodies are the boards.

    WORK   %R51P_WORK%  (SVGs and renders; default %TEMP%/r51polish-work)
    TODAY  %R51P_TODAY% (the newest code shots, read only)
"""
import math
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r51faces"))
sys.path.insert(0, str(HERE))

from PIL import Image, ImageDraw, ImageFont  # noqa: E402

from svgkit import Svg, SANS, MONO, BARLOW, mix, contrast  # noqa: E402

ROOT = HERE.parents[2]
OUT = ROOT / "docs" / "round51" / "polish"
_TMP = pathlib.Path(os.environ.get("TEMP", "C:/Windows/Temp"))
WORK = pathlib.Path(os.environ.get("R51P_WORK", _TMP / "r51polish-work"))
TODAY = pathlib.Path(os.environ.get("R51P_TODAY", _TMP / "r51polish-today"))
FONTS = ROOT / "crates" / "cantus-ui" / "assets" / "fonts"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
HEADER, FOOTER = 28, 24  # the window's own bars (points)

FAMILIES = {"IBMPlexSans": SANS, "IBMPlexMono": MONO, "IBMPlexSansCondensed": "IBM Plex Sans Condensed",
            "BarlowSemiCondensed": BARLOW, "SofiaSansSemiCondensed": "Sofia Sans Semi Condensed"}
WEIGHTS = {"ExtraLight": 200, "Light": 300, "Regular": 400, "Medium": 500, "SemiBold": 600}


# ------------------------------------------------------------------ rendering
def _css():
    out = []
    for f in sorted(FONTS.glob("*.ttf")):
        fam, _, style = f.stem.partition("-")
        if fam in FAMILIES and style in WEIGHTS:
            out.append(f"@font-face{{font-family:'{FAMILIES[fam]}';src:url('{f.as_uri()}');"
                       f"font-weight:{WEIGHTS[style]}}}")
    return "".join(out)


def render(svg_text, png, w, h, scale=2):
    """The SVG at `scale` with the app's fonts."""
    png = pathlib.Path(png)
    png.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        page = pathlib.Path(tmp) / "page.html"
        page.write_text(f"<!doctype html><meta charset=utf-8><style>{_css()}html,body{{margin:0;overflow:hidden}}"
                        f"svg{{display:block}}</style>{svg_text}", encoding="utf-8")
        subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files",
                        "--virtual-time-budget=4000", f"--user-data-dir={tmp}\\profile",
                        f"--force-device-scale-factor={scale}", f"--window-size={w},{h}", f"--screenshot={png}",
                        page.as_uri()], check=True, capture_output=True, timeout=120)
    return png


def save(s, name):
    """WORK/<name>.svg and OUT/<name>.png at 200 %."""
    WORK.mkdir(parents=True, exist_ok=True)
    (WORK / f"{name}.svg").write_text(s.svg(), encoding="utf-8")
    return render(s.svg(), OUT / f"{name}.png", s.w, s.h, 2)


# ------------------------------------------------------------------ measuring words
def _face(family, weight):
    w = int(float(weight or 400))
    if family == MONO:
        return "IBMPlexMono-" + ("SemiBold" if w >= 600 else "Medium" if w >= 500 else "Regular")
    if family == BARLOW:
        return "BarlowSemiCondensed-" + ("SemiBold" if w >= 600 else "Medium" if w >= 500 else "Regular")
    if "Condensed" in family and "IBM" in family:
        return "IBMPlexSansCondensed-" + ("SemiBold" if w >= 600 else "Medium" if w >= 500 else "Regular")
    if "Sofia" in family:
        return "SofiaSansSemiCondensed-" + ("SemiBold" if w >= 600 else "Medium")
    return "IBMPlexSans-" + ("SemiBold" if w >= 600 else "Regular")


_F = {}


def font(name, px):
    if (name, px) not in _F:
        _F[name, px] = ImageFont.truetype(str(FONTS / f"{name}.ttf"), px)
    return _F[name, px]


def tw(text, size, family=SANS, weight=400, track=0.0):
    """A text's width with the real font (`track` in em)."""
    return font(_face(family, weight), 100).getlength(text) * size / 100 + track * size * max(0, len(text) - 1)


def text_box(x, y, t, size, family, weight, anchor, ls):
    f = font(_face(family, weight), 100)
    w = f.getlength(t) * size / 100 + ls * max(0, len(t) - 1)
    _, a, _, b = f.getbbox(t, anchor="ls")
    x0 = x - (w / 2 if anchor == "middle" else w if anchor == "end" else 0)
    return x0, y + a * size / 100, x0 + w, y + b * size / 100


UNITS = ("%", "dB", "Hz", "kHz", "ms", "s", "ct", "st", "/s", "\u00b0")


def check(s, ground=None, gap=6.0, top=HEADER, margin=16.0):
    """What the rules ask, measured on the board: words nearer than `gap` side by side (or
    touching one above the other), words past the margins, words on a line, words under 11."""
    txt, lines = [], []
    for m in re.finditer(r"<text ([^>]*)>([^<]*)</text>", s.svg()):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', m.group(1)))
        t = m.group(2).replace("&amp;", "&")
        if "data-shell" in a:
            continue
        size = float(a["font-size"])
        box = text_box(float(a["x"]), float(a["y"]), t, size, a["font-family"], a["font-weight"],
                       a.get("text-anchor", "start"), float(a.get("letter-spacing", 0)))
        txt.append((t, size, box))
    for m in re.finditer(r"<line ([^>]*)/>", s.svg()):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', m.group(1)))
        x1, y1, x2, y2 = (float(a[k]) for k in ("x1", "y1", "x2", "y2"))
        if abs(x1 - x2) < 0.1 or abs(y1 - y2) < 0.1:
            if math.hypot(x2 - x1, y2 - y1) > 18:
                lines.append((min(x1, x2), min(y1, y2), max(x1, x2), max(y1, y2)))
    bad = []
    for i, (t, size, b) in enumerate(txt):
        if size < 11:
            bad.append(f"under 11: {t!r} {size}")
        if b[0] < margin or b[2] > s.w - margin:
            bad.append(f"margin: {t!r} {b[0]:.1f}..{b[2]:.1f}")
        for u, _, c in txt[i + 1:]:
            dx = max(b[0], c[0]) - min(b[2], c[2])
            dy = max(b[1], c[1]) - min(b[3], c[3])
            if dy < 0 and dx < gap:
                if not (2.9 <= dx and u in UNITS):  # a number and its unit stand 3 apart
                    bad.append(f"near ({dx:.1f}): {t!r} | {u!r}")
            elif dx < 0 and dy < 3:
                bad.append(f"stacked ({dy:.1f}): {t!r} | {u!r}")
        for l in lines:
            if l[0] - 1.5 < b[2] and l[2] + 1.5 > b[0] and l[1] - 1 < b[3] and l[3] + 1 > b[1]:
                bad.append(f"on a line: {t!r} {tuple(round(v) for v in l)}")
                break
    return bad


# ------------------------------------------------------------------ the shell
def bump(s, base, light, dark, size=200, freq=0.32, amp=0.8, seed=4):
    """An embossed covering (the kit's Tolex tiles): low noise lit from the upper left, laid
    over `base`; a fill url."""
    fid, pid = s.uid("bf"), s.uid("bp")
    s.defs.append(
        f'<filter id="{fid}" x="0" y="0" width="1" height="1" color-interpolation-filters="sRGB">'
        f'<feTurbulence type="fractalNoise" baseFrequency="{freq} {freq * 1.25:.3f}" numOctaves="3" seed="{seed}" '
        f'stitchTiles="stitch" result="n"/>'
        f'<feDiffuseLighting in="n" surfaceScale="{amp}" diffuseConstant="1" lighting-color="#ffffff">'
        f'<feDistantLight azimuth="235" elevation="52"/></feDiffuseLighting>'
        f'<feComponentTransfer>'
        + "".join(f'<feFunc{c} type="table" tableValues="' + " ".join(
            f"{int(v[i:i + 2], 16) / 255:.3f}" for v in (dark, dark, dark, base, light)) + '"/>'
                  for c, i in (("R", 1), ("G", 3), ("B", 5)))   # a flat spot returns 0.79: the base
        + '</feComponentTransfer></filter>')
    s.defs.append(f'<pattern id="{pid}" width="{size}" height="{size}" patternUnits="userSpaceOnUse">'
                  f'<rect width="{size}" height="{size}" fill="{base}" filter="url(#{fid})"/></pattern>')
    return f"url(#{pid})"


def shell(s, *, name, where, preset, status, latency, ink, dim, acc, bar, foot, well, edge, caps=True, lamp=None, badge=None, out=None):
    """The window's header (28) and status strip (24) as the code draws them today: fold,
    the unit's lamp, its name, where it sits, the preset well with its star and arrows, power,
    the menu, minimise, close; the status words, the latency and the grip. `bar`, `foot`:
    fills; `lamp`: the lamp's ground; `badge` (fill, ink, edge): the name on a plate of its own;
    `out` (word, lit, off): the footer's output meter."""
    w, h = s.w, s.h
    mark = len(s.body)
    s.rect(0, 0, w, HEADER, fill=bar)
    s.line(0, HEADER - 0.5, w, HEADER - 0.5, edge, 1, cap="butt")
    s.poly([(12.5, 10), (12.5, 18), (18, 14)], fill=ink, closed=True)
    s.circle(32.5, 14, 7.2, fill=lamp or mix(acc, "#000000", 0.55), stroke=acc, sw=1.6)
    s.path("M28.4,15.6 C29.6,10.6 31.2,10.6 32.5,14 C33.8,17.4 35.4,17.4 36.6,12.4", stroke=acc, sw=1.5,
           extra=' stroke-linecap="round"')
    x = 45
    if badge and not caps:
        bw = tw(name, 11.5, SANS, 600) + 16
        s.rect(x, 5, bw, 18, 3, fill=badge[0], stroke=badge[2], sw=1)
        s.text(x + 8, 18.1, name, 11.5, badge[1], SANS, 600)
        x += bw + 6
    elif badge:
        bw = tw(name.upper(), 12, BARLOW, 600, 0.13) + 16
        s.rect(x, 5, bw, 18, 3, fill=badge[0], stroke=badge[2], sw=1)
        s.text(x + 8, 18.2, name, 12, badge[1], BARLOW, 600, track=0.13, upper=True)
        x += bw + 6
    elif caps:
        s.text(x, 18, name, 12, ink, BARLOW, 600, track=0.13, upper=True)
        x += tw(name.upper(), 12, BARLOW, 600, 0.13) + 7
    else:
        s.text(x, 18, name, 12.5, ink, BARLOW, 600)
        x += tw(name, 12.5, BARLOW, 600) + 6
    s.text(x, 18.2, where, 12.5, dim, BARLOW, 500)
    # the preset well
    end = x + tw(where, 12.5, BARLOW, 500)
    px = max(w / 2 - 146, end + 26)  # a long name takes from the well's left, as in the code
    pw = w / 2 + 90 - px
    s.poly([(px - 10, 9), (px - 15, 14), (px - 10, 19)], stroke=ink, sw=1.4)
    s.rect(px, 3.5, pw, 21, 4, fill=well)
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        r = 5.6 if i % 2 == 0 else 2.6
        pts.append((px + 11 + r * math.cos(a), 14.4 + r * math.sin(a)))
    s.poly(pts, stroke=ink, sw=1.3, closed=True)
    s.text(px + pw / 2, 18.2, preset, 12.5, ink, BARLOW, 500, "middle")
    s.poly([(px + pw - 14, 12), (px + pw - 7, 12), (px + pw - 10.5, 16)], fill=ink, closed=True)
    s.poly([(px + pw + 10, 9), (px + pw + 15, 14), (px + pw + 10, 19)], stroke=ink, sw=1.4)
    # power, menu, minimise, close
    cx = w - 266
    s.path(f"M{cx - 3.6},{10.4} A5.6,5.6 0 1 0 {cx + 3.6},{10.4}", stroke=acc, sw=1.7, extra=' stroke-linecap="round"')
    s.line(cx, 7.6, cx, 13, acc, 1.7)
    for i in range(3):
        s.circle(cx + 19 + i * 5, 14, 1.6, fill=ink)
    s.line(w - 79, 16.5, w - 73, 16.5, ink, 1.9)
    for a, b in ((-4, 4), (4, -4)):
        s.line(w - 16 - 4, 14 + a, w - 16 + 4, 14 + b, ink, 1.4)
    # the status strip
    fy = h - FOOTER
    s.rect(0, fy, w, FOOTER, fill=foot)
    s.line(0, fy + 0.5, w, fy + 0.5, edge, 1, cap="butt")
    s.text(16, fy + 16, status, 11.5, ink, BARLOW, 500)
    if out:
        ow = 62
        s.rect(w - 26 - ow, fy + 8, ow, 7, 1.5, fill=well, stroke=out[2], sw=0.8)
        s.rect(w - 25 - ow, fy + 9, ow * 0.66, 2, 0, fill=out[1])
        s.rect(w - 25 - ow, fy + 12, ow * 0.62, 2, 0, fill=out[1])
        s.text(w - 32 - ow, fy + 15.6, out[0], 10.5, ink, BARLOW, 600, "end")
        w -= ow + 20 + tw(out[0], 10.5, BARLOW, 600)
    for word in reversed((latency,) if isinstance(latency, str) else latency):  # one chip or several
        lw = tw(word, 10.5, BARLOW, 600) + 20
        s.rect(w - 26 - lw, fy + 4, lw, 16, 3, fill=well)
        s.text(w - 26 - lw / 2, fy + 15.6, word, 10.5, ink, BARLOW, 600, "middle")
        w -= lw + 8
    w = s.w
    for d in (8, 4):
        s.line(w - 5 - d, fy + 19, w - 5, fy + 19 - d, dim, 1.2)
    s.body[mark:] = [b.replace("<text ", '<text data-shell="1" ', 1) for b in s.body[mark:]]


# ------------------------------------------------------------------ small geometry
def data_open(s):
    s.raw('<g data-role="data">')


def close(s):
    s.raw("</g>")


def bloom(s, dev):
    """A blur filter id: Night's phosphor bloom (the kit's glow rings)."""
    i = s.uid("bl")
    s.defs.append(f'<filter id="{i}" filterUnits="userSpaceOnUse" x="0" y="0" width="1000" height="640">'
                  f'<feGaussianBlur stdDeviation="{dev}"/></filter>')
    return f"url(#{i})"


# ------------------------------------------------------------------ sheets
def sheet(title, rows, out, quality=90):
    """Rows of (caption, PIL image) panels under a title, every picture at its own pixels."""
    pad, gap, cap, top = 28, 24, 34, 70
    W = max(sum(i.width for _, i in r) + gap * (len(r) - 1) for r in rows) + 2 * pad
    H = top + sum(max(i.height for _, i in r) + cap + gap for r in rows) + pad
    S = Image.new("RGB", (W, H), (28, 31, 37))
    d = ImageDraw.Draw(S)
    d.text((pad, 18), title, fill=(238, 240, 244), font=font("IBMPlexSans-SemiBold", 28))
    y = top
    for r in rows:
        x = pad
        for c, im in r:
            d.text((x, y + 2), c, fill=(196, 202, 212), font=font("IBMPlexSans-Regular", 20))
            S.paste(im, (x, y + cap))
            x += im.width + gap
        y += max(i.height for _, i in r) + cap + gap
    out = pathlib.Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    S.save(out, quality=quality)
    return out


__all__ = ["Svg", "contrast", "Image", "sheet", "save", "render", "shell", "bump", "check", "tw", "bloom", "data_open",
           "close", "OUT", "WORK", "TODAY", "HEADER", "FOOTER", "ROOT"]
