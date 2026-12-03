"""The transport's glyphs polished (the owner, 2026-12-03: "ya me gustan pero quizás puedes
mejorarlos"): the same filled family, an object's finish. Raw SVG bodies on the 24-unit
canvas; previewed by rasterising a small subset of SVG here, emitted as is to the app."""
import math, re
from PIL import Image, ImageDraw, ImageFont

import os, sys
# Writes its sheet and its SVG bodies into the folder given (default: the current one).
S = os.path.join(sys.argv[1] if len(sys.argv) > 1 else '.', '')
os.makedirs(S + 'mockB', exist_ok=True)

# Shapes: (kind, ink, data[, width]) as in icons2.py; 'rrect' filled rounded rect (x, y, w, h, r);
# 'polyr' a filled polygon with rounded corners (stroked in its own ink at width).
def to_start():
    return [('rrect', 'main', (5.8, 6.6, 2.4, 10.8, 1.0)),
            ('polyr', 'main', [(18.2, 7.0), (10.4, 12.0), (18.2, 17.0)], 1.4)]


def play():
    return [('polyr', 'main', [(8.6, 6.4), (18.4, 12.0), (8.6, 17.6)], 1.6)]


def stop():
    return [('rrect', 'main', (7.6, 7.6, 8.8, 8.8, 1.6))]


def record():
    return [('circ', 'rec', ((12.0, 12.0), 6.4), 1.3),
            ('disc', 'rec', ((12.0, 12.0), 4.3))]


def loop():
    w = 1.7
    out = [('path', 'main', 'M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6', w),
           ('path', 'main', 'M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4', w),
           ('poly', 'main', [(14.0, 5.6), (18.0, 8.4), (14.0, 11.2)]),
           ('poly', 'main', [(10.0, 12.8), (6.0, 15.6), (10.0, 18.4)])]
    return out


def metronome():
    return [
        # The body: a tall trapezoid with a rounded crown, filled.
        ('polyr', 'main', [(10.2, 4.6), (13.8, 4.6), (17.4, 18.4), (6.6, 18.4)], 1.2),
        # Its window, cut out, and the pendulum swinging in it.
        ('polyr', 'cut', [(11.0, 7.2), (13.0, 7.2), (14.9, 15.2), (9.1, 15.2)], 0.6),
        ('line', 'main', [(12.0, 16.2), (15.6, 4.2)], 1.3),
        ('rrect_rot', 'main', ((14.1, 9.4), 2.6, 1.6, 0.5, 16.7)),
        # The pivot, and the foot it stands on.
        ('disc', 'second', ((12.0, 16.4), 0.9)),
        ('rrect', 'main', (5.6, 18.6, 12.8, 1.6, 0.8)),
    ]


ICONS = [('toStart', to_start), ('play', play), ('stop', stop), ('record', record), ('loop', loop),
         ('metronome', metronome)]


def f(v):
    return ('%.2f' % v).rstrip('0').rstrip('.')


def svg(shapes):
    out = []
    for sh in shapes:
        kind, nm, data = sh[0], sh[1], sh[2]
        w = sh[3] if len(sh) > 3 else 1.6
        v = 'var(--%s)' % nm
        st = 'stroke="%s" stroke-width="%s" stroke-linecap="round" stroke-linejoin="round" fill="none"' % (v, f(w))
        if kind == 'rrect':
            x, y, ww, hh, r = data
            out.append('<rect fill="%s" x="%s" y="%s" width="%s" height="%s" rx="%s"/>' % (v, f(x), f(y), f(ww), f(hh), f(r)))
        elif kind == 'rrect_rot':
            (cx, cy), ww, hh, r, deg = data
            out.append('<rect fill="%s" x="%s" y="%s" width="%s" height="%s" rx="%s" transform="rotate(%s %s %s)"/>'
                       % (v, f(cx - ww / 2), f(cy - hh / 2), f(ww), f(hh), f(r), f(deg), f(cx), f(cy)))
        elif kind == 'polyr':
            out.append('<path fill="%s" stroke="%s" stroke-width="%s" stroke-linejoin="round" d="M%s Z"/>'
                       % (v, v, f(w), ' L'.join('%s %s' % (f(x), f(y)) for x, y in data)))
        elif kind == 'poly':
            out.append('<path fill="%s" stroke="%s" stroke-width="0.6" stroke-linejoin="round" d="M%s Z"/>'
                       % (v, v, ' L'.join('%s %s' % (f(x), f(y)) for x, y in data)))
        elif kind == 'circ':
            (cx, cy), r = data
            out.append('<circle %s cx="%s" cy="%s" r="%s"/>' % (st, f(cx), f(cy), f(r)))
        elif kind == 'disc':
            (cx, cy), r = data
            out.append('<circle fill="%s" cx="%s" cy="%s" r="%s"/>' % (v, f(cx), f(cy), f(r)))
        elif kind == 'line':
            (x0, y0), (x1, y1) = data
            out.append('<path %s d="M%s %s L%s %s"/>' % (st, f(x0), f(y0), f(x1), f(y1)))
        elif kind == 'path':
            out.append('<path %s d="%s"/>' % (st, data))
    return ''.join(out)


def arc_points(x0, y0, r, x1, y1, n=16):
    # A quarter arc from (x0,y0) to (x1,y1) of radius r, sweep 1: the centre is the corner
    # that makes it a quarter turn clockwise.
    cands = [(x0 + r, y0), (x0 - r, y0), (x0, y0 + r), (x0, y0 - r)]
    for cx, cy in cands:
        if abs(math.hypot(x1 - cx, y1 - cy) - r) < 0.05:
            a0 = math.atan2(y0 - cy, x0 - cx)
            a1 = math.atan2(y1 - cy, x1 - cx)
            da = (a1 - a0) % (2 * math.pi)
            return [(cx + r * math.cos(a0 + da * i / n), cy + r * math.sin(a0 + da * i / n)) for i in range(n + 1)]
    return [(x1, y1)]


def path_points(d):
    toks = re.findall(r'[MVHAL]|-?\d+\.?\d*', d)
    pts, i, cur = [], 0, (0, 0)
    while i < len(toks):
        c = toks[i]; i += 1
        if c == 'M':
            cur = (float(toks[i]), float(toks[i + 1])); i += 2; pts.append(cur)
        elif c == 'V':
            cur = (cur[0], float(toks[i])); i += 1; pts.append(cur)
        elif c == 'H':
            cur = (float(toks[i]), cur[1]); i += 1; pts.append(cur)
        elif c == 'L':
            cur = (float(toks[i]), float(toks[i + 1])); i += 2; pts.append(cur)
        elif c == 'A':
            r = float(toks[i]); x1, y1 = float(toks[i + 5]), float(toks[i + 6]); i += 7
            pts += arc_points(cur[0], cur[1], r, x1, y1)[1:]; cur = (x1, y1)
    return pts


def draw(d, shapes, inks, k):
    X = lambda p: (p[0] * k, p[1] * k)
    for sh in shapes:
        kind, nm, data = sh[0], sh[1], sh[2]
        w = (sh[3] if len(sh) > 3 else 1.6) * k
        col = inks[nm]
        if kind == 'rrect':
            x, y, ww, hh, r = data
            d.rounded_rectangle((x * k, y * k, (x + ww) * k, (y + hh) * k), r * k, fill=col)
        elif kind == 'rrect_rot':
            (cx, cy), ww, hh, r, deg = data
            a = math.radians(deg)
            pts = []
            for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                x, y = sx * ww / 2, sy * hh / 2
                pts.append(X((cx + x * math.cos(a) - y * math.sin(a), cy + x * math.sin(a) + y * math.cos(a))))
            d.polygon(pts, fill=col)
        elif kind in ('polyr', 'poly'):
            pts = [X(p) for p in data]
            d.polygon(pts, fill=col)
            ww = w if kind == 'polyr' else 0.6 * k
            d.line(pts + [pts[0]], fill=col, width=max(1, round(ww)), joint='curve')
            for p in pts:
                d.ellipse((p[0] - ww / 2, p[1] - ww / 2, p[0] + ww / 2, p[1] + ww / 2), fill=col)
        elif kind == 'circ':
            (cx, cy), r = data
            d.ellipse((cx * k - r * k, cy * k - r * k, cx * k + r * k, cy * k + r * k), outline=col, width=max(1, round(w)))
        elif kind == 'disc':
            (cx, cy), r = data
            d.ellipse((cx * k - r * k, cy * k - r * k, cx * k + r * k, cy * k + r * k), fill=col)
        elif kind in ('line', 'path'):
            pts = [X(p) for p in (data if kind == 'line' else path_points(data))]
            d.line(pts, fill=col, width=max(1, round(w)), joint='curve')
            for p in (pts[0], pts[-1]):
                d.ellipse((p[0] - w / 2, p[1] - w / 2, p[0] + w / 2, p[1] + w / 2), fill=col)


def sheet():
    themes = {
        'Night': dict(bg=(36, 44, 58), main=(187, 191, 200), second=(120, 130, 150), rec=(238, 92, 90),
                      on=(126, 162, 246), on_bg=(57, 74, 110)),
        'Paper': dict(bg=(226, 232, 245), main=(74, 84, 104), second=(140, 150, 170), rec=(204, 52, 52),
                      on=(47, 86, 201), on_bg=(200, 212, 240)),
    }
    font = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 22)
    big = 7
    o = Image.new('RGB', (1500, 700), (18, 20, 24))
    d = ImageDraw.Draw(o)
    y = 8
    for tn, t in themes.items():
        d.text((10, y), tn + ' · grande (7×), luego al tamaño de las teclas al 125 % (24 y 30 px)', fill=(230, 232, 236), font=font)
        y += 34
        x = 10
        for name, fn in ICONS:
            tile = Image.new('RGB', (24 * big, 24 * big), t['bg'])
            draw(ImageDraw.Draw(tile), fn(), dict(main=t['main'], second=t['second'], rec=t['rec'], cut=t['bg']), big)
            o.paste(tile, (x, y))
            x += 24 * big + 8
        y += 24 * big + 10
        x = 10
        for px in (24, 30):
            for name, fn in ICONS:
                lit = name == 'loop'
                bg = t['on_bg'] if lit else t['bg']
                ss = 8
                tile = Image.new('RGB', (px * ss, px * ss), bg)
                main = t['on'] if lit else t['main']
                draw(ImageDraw.Draw(tile), fn(), dict(main=main, second=t['second'], rec=t['rec'], cut=bg), px * ss / 24)
                sm = tile.resize((px, px), Image.LANCZOS).resize((px * 3, px * 3), Image.NEAREST)
                o.paste(sm, (x, y))
                x += px * 3 + 6
            x += 20
        y += 30 * 3 + 24
    o.crop((0, 0, 1500, y)).save(S + 'mockB/transport.png')
    with open(S + 'mockB/transport.svg.txt', 'w', encoding='utf-8') as fh:
        for name, fn in ICONS:
            fh.write(name + '\t' + svg(fn()) + '\n')
    print('ok', y)


sheet()
