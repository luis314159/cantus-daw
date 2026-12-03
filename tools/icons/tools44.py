"""Scissors, eraser and magnifier with more detail (the owner: "les falta detalle"), as
geometry on the family's 24-unit canvas: drawn here with PIL for the preview and emitted as
the SVG bodies the app rasterises — one source for both."""
import math
from PIL import Image, ImageDraw, ImageFont

import os, sys
# Writes its sheet and its SVG bodies into the folder given (default: the current one).
S = os.path.join(sys.argv[1] if len(sys.argv) > 1 else '.', '')
os.makedirs(S + 'mockB', exist_ok=True)
SW = 1.7


def rot(p, c, deg):
    a = math.radians(deg)
    x, y = p[0] - c[0], p[1] - c[1]
    return (c[0] + x * math.cos(a) - y * math.sin(a), c[1] + x * math.sin(a) + y * math.cos(a))


# Shapes: (kind, ink, data). kind: 'poly' filled polygon; 'pline' stroked open polyline;
# 'pgon' stroked closed polygon; 'circ' stroked circle; 'disc' filled circle; 'arc'
# stroked arc (cx, cy, r, a0, a1 in degrees); width optional.
def scissors():
    out = []
    piv = (12.0, 11.6)
    # Two blades, each a long tapered leaf from below the pivot to its tip, filled.
    for side in (-1, 1):
        tip = (12 + side * 4.6, 2.6)
        base = (12 - side * 2.2, 15.4)
        # The leaf: wide at the pivot, sharp at the tip, its outer edge straight, inner bowed.
        d = (tip[0] - base[0], tip[1] - base[1])
        L = math.hypot(*d)
        ux, uy = d[0] / L, d[1] / L
        nx, ny = -uy * side, ux * side
        w = 1.35
        poly = [base,
                (piv[0] + nx * w, piv[1] + ny * w),
                (piv[0] + ux * 4.2 + nx * w * 0.8, piv[1] + uy * 4.2 + ny * w * 0.8),
                tip,
                (piv[0] + ux * 3.0 - nx * 0.35, piv[1] + uy * 3.0 - ny * 0.35),
                (piv[0] - nx * 0.45, piv[1] - ny * 0.45)]
        out.append(('poly', 'main', poly))
    # The finger rings: ovals at the shanks' ends, stroked, with the shank joining them.
    for side in (-1, 1):
        c = (12 - side * 4.3, 18.3)
        out.append(('oval', 'main', (c, 2.75, 2.35, -side * 18)))
        out.append(('pline', 'main', [(12 - side * 2.0, 15.0), (12 - side * 2.9, 16.2)]))
    # The pivot screw: a small disc cut out of the blades, with its dot.
    out.append(('disc', 'cut', (piv, 1.25)))
    out.append(('disc', 'second', (piv, 0.6)))
    return out


def eraser():
    out = []
    c = (11.6, 11.2)
    hl, hw = 7.6, 3.6
    ang = -40
    corners = [rot((c[0] + sx * hl, c[1] + sy * hw), c, ang) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    # The sleeve: the upper two thirds, a paper band in the second ink, its seam a line.
    split = 0.15
    def at(fx, fy):
        return rot((c[0] + fx * hl, c[1] + fy * hw), c, ang)
    sleeve = [at(split, -1), at(1, -1), at(1, 1), at(split, 1)]
    out.append(('poly', 'second', sleeve))
    # The rubber end, outlined: the part that wears, with a soft rounded tip.
    out.append(('pgon', 'main', corners))
    out.append(('pline', 'main', [at(split, -1), at(split, 1)]))
    # Two printed stripes on the sleeve.
    for f in (0.48, 0.66):
        out.append(('pline', 'cut', [at(f, -0.62), at(f, 0.62)], 1.0))
    # The line it has just rubbed out, and a crumb.
    out.append(('pline', 'main', [(3.6, 20.6), (13.4, 20.6)]))
    out.append(('disc', 'main', ((16.0, 20.6), 0.85)))
    return out


def magnifier():
    out = []
    c = (10.2, 10.2)
    r = 5.9
    out.append(('circ', 'main', (c, r)))
    # The glass's light: an arc inside, up and to the left.
    out.append(('arc', 'second', (c[0], c[1], r - 2.4, 200, 275), 1.4))
    # The ferrule and the handle, thicker than the rim.
    a = (c[0] + r * 0.72, c[1] + r * 0.72)
    out.append(('pline', 'main', [a, (a[0] + 1.3, a[1] + 1.3)], 2.1))
    out.append(('pline', 'main', [(a[0] + 2.0, a[1] + 2.0), (20.4, 20.4)], 3.4))
    return out


def pencil():
    out = []
    c = (12.0, 12.0)
    ang = -45
    hl, hw = 8.6, 2.5
    def at(fx, fy):
        return rot((c[0] + fx * hl, c[1] + fy * hw), c, ang)
    # The body, outlined; the ferrule and the eraser end in the second ink.
    body = [at(-0.55, -1), at(1, -1), at(1, 1), at(-0.55, 1)]
    out.append(('poly', 'second', [at(0.62, -1), at(0.78, -1), at(0.78, 1), at(0.62, 1)]))
    out.append(('pgon', 'main', body))
    out.append(('pline', 'main', [at(-0.55, -1), at(-1, 0), at(-0.55, 1)]))
    # The graphite tip, filled.
    out.append(('poly', 'main', [at(-0.82, -0.4), at(-1, 0), at(-0.82, 0.4)]))
    return out


def pointer():
    return [('pgon', 'main', [(7, 4.2), (7, 17.6), (10.5, 14.3), (13, 19.6), (15.3, 18.6), (12.8, 13.3), (17.5, 13.3)])]


def mute():
    return [('pgon', 'main', [(4.4, 9.4), (7.6, 9.4), (11.6, 5.4), (11.6, 18.6), (7.6, 14.6), (4.4, 14.6)]),
            ('pline', 'main', [(14.6, 9.4), (19.6, 14.4)]), ('pline', 'main', [(19.6, 9.4), (14.6, 14.4)])]


ICONS = {'slice': scissors, 'erase': eraser, 'zoom': magnifier, 'draw': pencil}
BAR = [('select', pointer), ('draw', pencil), ('slice', scissors), ('erase', eraser), ('muteTool', mute), ('zoom', magnifier)]


def ink(name, inks):
    return inks[name]


def draw(d, shapes, inks, k, off=(0, 0)):
    X = lambda p: (off[0] + p[0] * k, off[1] + p[1] * k)
    for sh in shapes:
        kind, nm, data = sh[0], sh[1], sh[2]
        w = (sh[3] if len(sh) > 3 else SW) * k
        col = ink(nm, inks)
        if kind == 'poly':
            d.polygon([X(p) for p in data], fill=col)
        elif kind == 'pgon':
            pts = [X(p) for p in data] + [X(data[0])]
            d.line(pts, fill=col, width=max(1, round(w)), joint='curve')
        elif kind == 'pline':
            pts = [X(p) for p in data]
            d.line(pts, fill=col, width=max(1, round(w)), joint='curve')
            for p in (pts[0], pts[-1]):
                d.ellipse((p[0] - w / 2, p[1] - w / 2, p[0] + w / 2, p[1] + w / 2), fill=col)
        elif kind == 'circ':
            (cx, cy), r = data
            p = X((cx, cy))
            d.ellipse((p[0] - r * k, p[1] - r * k, p[0] + r * k, p[1] + r * k), outline=col, width=max(1, round(w)))
        elif kind == 'disc':
            (cx, cy), r = data
            p = X((cx, cy))
            d.ellipse((p[0] - r * k, p[1] - r * k, p[0] + r * k, p[1] + r * k), fill=col)
        elif kind == 'arc':
            cx, cy, r, a0, a1 = data
            p = X((cx, cy))
            d.arc((p[0] - r * k, p[1] - r * k, p[0] + r * k, p[1] + r * k), a0, a1, fill=col, width=max(1, round(w)))
        elif kind == 'oval':
            (cx, cy), rx, ry, deg = data
            pts = [rot((cx + rx * math.cos(t / 40 * 2 * math.pi), cy + ry * math.sin(t / 40 * 2 * math.pi)), (cx, cy), deg) for t in range(41)]
            d.line([X(q) for q in pts], fill=col, width=max(1, round(w)), joint='curve')


def svg(shapes):
    out = []
    f = lambda v: ('%.2f' % v).rstrip('0').rstrip('.')
    for sh in shapes:
        kind, nm, data = sh[0], sh[1], sh[2]
        w = sh[3] if len(sh) > 3 else SW
        v = 'var(--%s)' % nm
        st = 'stroke="%s" stroke-width="%s" stroke-linecap="round" stroke-linejoin="round" fill="none"' % (v, f(w))
        if kind == 'poly':
            out.append('<path fill="%s" stroke="%s" stroke-width="0.4" stroke-linejoin="round" d="M%s Z"/>'
                       % (v, v, ' L'.join('%s %s' % (f(x), f(y)) for x, y in data)))
        elif kind in ('pgon', 'pline'):
            z = ' Z' if kind == 'pgon' else ''
            out.append('<path %s d="M%s%s"/>' % (st, ' L'.join('%s %s' % (f(x), f(y)) for x, y in data), z))
        elif kind == 'circ':
            (cx, cy), r = data
            out.append('<circle %s cx="%s" cy="%s" r="%s"/>' % (st, f(cx), f(cy), f(r)))
        elif kind == 'disc':
            (cx, cy), r = data
            out.append('<circle fill="%s" cx="%s" cy="%s" r="%s"/>' % (v, f(cx), f(cy), f(r)))
        elif kind == 'arc':
            cx, cy, r, a0, a1 = data
            p0 = (cx + r * math.cos(math.radians(a0)), cy + r * math.sin(math.radians(a0)))
            p1 = (cx + r * math.cos(math.radians(a1)), cy + r * math.sin(math.radians(a1)))
            out.append('<path %s d="M%s %s A%s %s 0 0 1 %s %s"/>' % (st, f(p0[0]), f(p0[1]), f(r), f(r), f(p1[0]), f(p1[1])))
        elif kind == 'oval':
            (cx, cy), rx, ry, deg = data
            out.append('<ellipse %s cx="%s" cy="%s" rx="%s" ry="%s" transform="rotate(%s %s %s)"/>'
                       % (st, f(cx), f(cy), f(rx), f(ry), f(deg), f(cx), f(cy)))
    return ''.join(out)


def sheet():
    themes = {
        'Night': dict(bg=(46, 56, 71), main=(187, 191, 200), second=(127, 137, 156), cut=(46, 56, 71),
                      on=(126, 162, 246), on_bg=(57, 74, 110)),
        'Paper': dict(bg=(226, 232, 245), main=(74, 84, 104), second=(140, 150, 170), cut=(226, 232, 245),
                      on=(47, 86, 201), on_bg=(200, 212, 240)),
    }
    font = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 22)
    big = 8
    W = 1500
    o = Image.new('RGB', (W, 760), (18, 20, 24))
    d = ImageDraw.Draw(o)
    y = 10
    for tn, t in themes.items():
        d.text((12, y), tn + ' · grande (8×) · al tamaño real 125 % (20 y 24 px) en reposo y elegida', fill=(230, 232, 236), font=font)
        y += 36
        x = 12
        for name, fn in ICONS.items():
            tile = Image.new('RGB', (24 * big, 24 * big), t['bg'])
            draw(ImageDraw.Draw(tile), fn(), dict(main=t['main'], second=t['second'], cut=t['bg']), big)
            o.paste(tile, (x, y))
            x += 24 * big + 20
        # Real sizes, supersampled 6x then reduced, at rest and lit (accent on its tint).
        for px in (20, 24):
            for lit in (False, True):
                xx = x
                for name, fn in ICONS.items():
                    ss = 8
                    bg = t['on_bg'] if lit else t['bg']
                    tile = Image.new('RGB', (px * ss, px * ss), bg)
                    inks = dict(main=t['on'] if lit else t['main'],
                                second=tuple(int(a * 0.55 + b * 0.45) for a, b in zip(t['on'], bg)) if lit else t['second'],
                                cut=bg)
                    draw(ImageDraw.Draw(tile), fn(), inks, px * ss / 24)
                    small = tile.resize((px, px), Image.LANCZOS).resize((px * 4, px * 4), Image.NEAREST)
                    o.paste(small, (xx, y + (0 if px == 20 else 100) + (0 if not lit else 0)))
                    xx += px * 4 + 8
                x = xx + 10 if px == 24 else x
            if px == 20:
                pass
        y += 24 * big + 40
    o = o.crop((0, 0, W, y))
    o.save(S + 'mockB/icons2.png')
    print(o.size)
    with open(S + 'mockB/icons2.svg.txt', 'w', encoding='utf-8') as f:
        for name, fn in ICONS.items():
            f.write(name + '\t' + svg(fn()) + '\n')


sheet()
