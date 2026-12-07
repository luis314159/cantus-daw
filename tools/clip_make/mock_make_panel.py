"""Round 46, `clip-make` (ADR 0180 §5): the mock-up of the *Make...* panel — *Make... riser* on
a sung phrase, the riser aimed to end on the chorus — for the owner's word before it is built.

Usage:
    python tools/clip_make/mock_make_panel.py <out_dir> [night_bg.png paper_bg.png]

Draws the panel natively at 125 % (never a magnified small shot), in Spanish, in the default
theme's two lights (Slate Lapis Calm and Slate Lapis Paper), over the whole window's shot when
one is given (`shoot_arrange`'s 1920 x 1080 at 125 %), and alone at 1:1. Writes
`make-panel-{night,paper}-es-125.png` (the window) and `make-panel-only-{night,paper}-es-125.png`.
Pure Pillow; `mock_kit.py` holds the kit's pieces.
"""
import math
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mock_kit import NIGHT, PAPER, SS, Pen  # noqa: E402

SCALE = 1.25
W, H = 1100, 668  # the panel, in points

# The proposal's values (the defaults recommended in ADR 0180 §4).
BARS = 2
SEMIS = 12
TENSION = 0.6  # 0 linear ... 1 very late
SILENCE = [0]  # beats of silence before the cut (the variant sets 1)


def curve(x, k=TENSION):
    """The rise: linear at 0, later as `k` grows (x^(1+2k))."""
    return x ** (1.0 + 2.0 * k)


def envelope(n):
    """The result's level per column: a two-syllable phrase looped, read faster as the pitch
    rises (tape), its level from -12 dB to 0, space filling the gaps as it grows."""
    out = []
    phrase = 1.9  # seconds of source
    total = BARS * 2.0  # seconds at 120 BPM
    pos = 0.0
    dt = total / n
    smear = 0.0
    for i in range(n):
        x = i / (n - 1)
        c = curve(x)
        ratio = 2 ** (c * SEMIS / 12)
        pos += ratio * dt
        s = pos % phrase
        syl = 0.0
        for a, b in ((0.05, 0.55), (0.7, 1.25), (1.35, 1.8)):
            if a <= s < b:
                u = (s - a) / (b - a)
                syl = max(syl, math.sin(math.pi * u) ** 0.6)
        wob = 0.82 + 0.18 * math.sin(i * 0.9) * math.sin(i * 0.23)
        space = 0.45 * c
        smear = max(syl, smear * (0.93 + 0.06 * space))
        body = syl * wob * (1 - space * 0.35) + smear * space * 0.55
        level = 10 ** ((-12 + 12 * c) / 20)
        out.append(min(1.0, body * level))
    return out


def picture(pen, th, x0, y0, x1, y1):
    """The result over its bars: the ruler, the waveform, the rise, the cut on the chorus."""
    pen.rect(x0, y0, x1, y1, fill=th["display"], outline=th["lip"], width=1, r=3)
    rx0, rx1 = x0 + 46, x1 - 150  # the riser's bars
    ruler = y0 + 20
    pen.rect(x0 + 1, y0 + 1, x1 - 1, ruler, fill=th["well"] if th["dark"] else th["grid_strong"],
             r=2.5)
    beats = BARS * 4
    bw = (rx1 - rx0) / beats
    for b in range(-1, beats + 5):
        x = rx0 + b * bw
        if x < x0 + 2 or x > x1 - 2:
            continue
        bar = b % 4 == 0
        pen.line([(x, ruler), (x, y1 - 2)], th["grid_bar"] if bar else th["grid"], 1)
        if bar:
            pen.text(x + 4, y0 + 10.5, str(7 + b // 4), 12, "SemiBold", th["gold"], anchor="lm")
    # The section it is aimed at: its start, its name.
    sx = rx1
    pen.rect(sx, ruler + 4, x1 - 4, ruler + 24, fill=th["section"], r=2.5)
    pen.text(sx + 8, ruler + 14, "Estribillo", 12.5, "SemiBold", (255, 255, 255), anchor="lm")
    # The waveform, mirrored.
    mid = (ruler + y1) / 2 + 6
    amp = (y1 - ruler) / 2 - 22
    cols = int((rx1 - rx0) * 1.5)
    env = envelope(cols)
    pen.rect(rx0, mid - amp - 6, rx1, mid + amp + 6, fill=th["wave_body"] + (55,), r=2)
    quiet = rx1 - bw * SILENCE[0]
    for i, e in enumerate(env):
        x = rx0 + i / 1.5
        if x >= quiet:
            break
        h = max(0.4, e * amp)
        pen.line([(x, mid - h), (x, mid + h)], th["wave"], 0.75)
    if SILENCE[0]:
        pen.rect(quiet, ruler + 1, rx1, y1 - 2, fill=th["display"], r=0)
        n = 0
        while n < 40:
            hx0 = quiet + n * 9 - (y1 - ruler)
            if hx0 > rx1:
                break
            pts = [(max(quiet, hx0), ruler + 1 + max(0, quiet - hx0)), (min(rx1, hx0 + (y1 - ruler)), ruler + 1 + min(y1 - ruler - 3, rx1 - hx0))]
            pen.line(pts, th["hatch"], 1)
            n += 1
        pen.text((quiet + rx1) / 2, ruler + 34, "silencio", 12, "SemiBold", th["dim"], anchor="mm")
    # The rise: the pitch from 0 to +12 st along the curve, its handle at the middle.
    py0, py1 = mid + amp, mid - amp
    pts = []
    for i in range(121):
        x = i / 120
        pts.append((rx0 + x * (quiet - rx0), py0 + (py1 - py0) * curve(x)))
    pen.line(pts, th["accent"], 2.4)
    hx = 0.5
    pen.circle(rx0 + hx * (quiet - rx0), py0 + (py1 - py0) * curve(hx), 5,
               fill=th["display"], outline=th["accent"], width=2)
    pen.text(rx0 + 6, py0 - 8, "0 st", 11.5, "Medium", th["accent"], anchor="lb")
    pen.text(quiet - 6, py1 - 4, "+12 st", 12.5, "SemiBold", th["accent"], anchor="rb")
    # The cut, on the chorus's downbeat.
    pen.line([(rx1, ruler), (rx1, y1 - 2)], th["gold"], 2)
    pen.text(rx1 + 8, mid + amp - 2, "corte seco", 12, "Medium", th["dim"], anchor="lb")
    pen.text(rx1 + 8, mid + amp + 14, "en el 9.1", 12, "Medium", th["dim"], anchor="lb")


def deck(pen, th, x0, y0, x1, y1, label):
    pen.rect(x0, y0, x1, y1, fill=th["panel"] if th["dark"] else th["raised"],
             outline=th["lip"], width=1, r=3)
    pen.band(x0 + 1, y0 + 1, x1 - 1, label)


def panel(th):
    k = SCALE * SS
    img = Image.new("RGBA", (round(W * k), round(H * k)), (0, 0, 0, 0))
    pen = Pen(img, k, th)
    pen.rect(0, 0, W, H, fill=th["raised"], outline=th["edge"], width=1, r=6)
    # The title bar.
    pen.rect(0, 0, W, 38, fill=th["title"], r=6)
    pen.rect(0, 30, W, 38, fill=th["title"], r=0)
    pen.text(18, 19, "Hacer…", 16, "SemiBold", th["text"], anchor="lm")
    tw = pen.width_of("Hacer…", 16, "SemiBold")
    pen.text(18 + tw + 10, 19.5, "de «Voz principal», 5.1 – 6.1 · 1,9 s · mono", 13, "Regular",
             th["dim"], anchor="lm")
    pen.line([(W - 26, 13), (W - 14, 25)], th["dim"], 1.6)
    pen.line([(W - 26, 25), (W - 14, 13)], th["dim"], 1.6)
    # The kinds, and the presets.
    kinds = ["Riser", "Crecida invertida", "Downlifter", "Invertir", "Parada de cinta",
             "Stutter"]
    pen.segmented(16, 50, 650, kinds, 0, h=30, size=13)
    pen.text(690, 65, "Preset", 12.5, "Medium", th["dim"], anchor="lm")
    pen.dropdown(738, 50, 960, "Clásico · 2 compases", h=30)
    pen.button(970, 50, W - 16, "Guardar…", h=30)
    # The picture.
    picture(pen, th, 16, 92, W - 16, 330)
    # The source, and A/B.
    pen.text(18, 352, "Oír", 12.5, "Medium", th["dim"], anchor="lm")
    pen.segmented(48, 340, 248, ["Resultado", "Fuente"], 0, h=24, size=12.5)
    pen.text(264, 352, "Lee la fuente en bucle: la frase dura 1,9 s; el riser, 4,0 s a 120 BPM.",
             12.5, "Regular", th["dim"], anchor="lm")
    # The settings.
    y0, y1 = 376, 604
    xs = [16, 206, 446, 636, 836, 936, W - 16]
    names = ["LONGITUD", "TONO", "FILTRO", "ESPACIO", "ANCHO", "FINAL"]
    for i, n in enumerate(names):
        deck(pen, th, xs[i] + (4 if i else 0), y0, xs[i + 1] - 4, y1, n)
    # Length.
    lx0, lx1 = xs[0] + 12, xs[1] - 16
    pen.rect(lx0, y0 + 36, lx1, y0 + 72, fill=th["well"], outline=th["lip"], width=1, r=3)
    pen.text(lx0 + 34, y0 + 54, "2", 22, "SemiBold", th["text"], anchor="mm")
    pen.text(lx0 + 50, y0 + 55, "compases", 13, "Regular", th["dim"], anchor="lm")
    for j, s in enumerate(("−", "+")):
        bx = lx1 - 52 + j * 26
        pen.rect(bx, y0 + 42, bx + 22, y0 + 66, fill=th["raised"] if th["dark"] else th["panel"],
                 outline=th["lip"], width=1, r=2.5)
        pen.text(bx + 11, y0 + 53.5, s, 15, "SemiBold", th["text"], anchor="mm")
    pen.text(lx0, y0 + 92, "Termina en", 12.5, "Medium", th["dim"], anchor="lm")
    pen.dropdown(lx0, y0 + 104, lx1, "La sección siguiente")
    pen.text(lx0, y0 + 148, "Estribillo · compás 9", 12.5, "Regular", th["text"], anchor="lm")
    pen.text(lx0, y0 + 168, "Empieza en el 7.1", 12.5, "Regular", th["dim"], anchor="lm")
    pen.button(lx0, y0 + 186, lx1, "Volver a apuntar", h=26)
    # Pitch.
    tx = xs[1] + 4
    pen.knob(tx + 62, y0 + 92, 30, 0.75, "Semitonos", "+12", "st", from_frac=0.5, big=True)
    pen.knob(tx + 172, y0 + 92, 24, TENSION, "Curva", "Tardía", "")
    pen.text(tx + 12, y0 + 166, "Formantes", 12.5, "Medium", th["dim"], anchor="lm")
    pen.segmented(tx + 12, y0 + 178, xs[2] - 16, ["Cinta", "Voz"], 0, h=26)
    # Filter.
    fx = xs[2] + 4
    pen.knob(fx + 34, y0 + 86, 21, 0.28, "Desde", "250", "Hz")
    pen.knob(fx + 94, y0 + 86, 21, 1.0, "Hasta", "Abierto", "", from_frac=1.0)
    pen.knob(fx + 154, y0 + 86, 21, 0.15, "Reson.", "15", "%")
    pen.text(fx + 12, y0 + 166, "Paso bajo, 12 dB/oct; se abre", 12, "Regular", th["dim"],
             anchor="lm")
    pen.text(fx + 12, y0 + 184, "con la curva", 12, "Regular", th["dim"], anchor="lm")
    # Space.
    ex = xs[3] + 4
    pen.knob(ex + 46, y0 + 86, 22, 0.40, "Reverb", "40", "%")
    pen.knob(ex + 142, y0 + 86, 22, 0.25, "Delay", "25", "%")
    pen.text(ex + 12, y0 + 166, "Nota", 12.5, "Medium", th["dim"], anchor="lm")
    pen.dropdown(ex + 50, y0 + 153, xs[4] - 16, "1/8")
    pen.text(ex + 12, y0 + 202, "Crecen desde 0 con la curva", 12, "Regular", th["dim"],
             anchor="lm")
    # Width.
    wx = (xs[4] + xs[5]) / 2 + 2
    pen.knob(wx, y0 + 86, 22, 0.75, "Final", "150", "%", from_frac=0.5)
    pen.text(wx, y0 + 166, "desde 100 %", 12, "Regular", th["dim"], anchor="mm")
    # End.
    nx0, nx1 = xs[5] + 12, xs[6] - 12
    pen.knob((nx0 + nx1) / 2, y0 + 82, 20, 0.35, "Nivel inicial", "−12", "dB", from_frac=1.0)
    pen.text(nx0, y0 + 148, "Silencio antes", 12.5, "Medium", th["dim"], anchor="lm")
    pen.segmented(nx0, y0 + 160, nx1, ["No", "½", "1"], 2 if SILENCE[0] else 0, h=24, size=12)
    pen.text(nx0, y0 + 204, "tiempo", 12, "Regular", th["dim"], anchor="lm")
    # The foot: what happens on a change, listen, cancel, create.
    fy = 620
    pen.circle(24, fy + 15, 4, fill=th["section"])
    pen.text(36, fy + 15, "Listo. Al cambiar algo se rehace en segundo plano; mientras, suena "
             "la versión anterior.", 12.5, "Regular", th["dim"], anchor="lm")
    pen.button(W - 392, fy, W - 262, "Escuchar", icon="play")
    pen.button(W - 252, fy, W - 152, "Cancelar")
    pen.button(W - 142, fy, W - 16, "Crear el clip", primary=True)
    return img.resize((round(W * SCALE), round(H * SCALE)), Image.LANCZOS)


def shadowed(img, th):
    pad = 18
    out = Image.new("RGBA", (img.width + 2 * pad, img.height + 2 * pad), (0, 0, 0, 0))
    sh = Image.new("RGBA", img.size, th["shadow"])
    sh.putalpha(img.getchannel("A").point(lambda a: th["shadow"][3] if a else 0))
    from PIL import ImageFilter
    out.alpha_composite(sh, (pad, pad + 6))
    out = out.filter(ImageFilter.GaussianBlur(9))
    out.alpha_composite(img, (pad, pad))
    return out


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    bgs = sys.argv[2:4] if len(sys.argv) >= 4 else [None, None]
    for name, th, bg in (("night", NIGHT, bgs[0]), ("paper", PAPER, bgs[1])):
        p = panel(th)
        only = Image.new("RGB", (p.width + 48, p.height + 48), th["room"])
        only.paste(p, (24, 24), p)
        only.save(os.path.join(out, f"make-panel-only-{name}-es-125.png"))
        if bg:
            base = Image.open(bg).convert("RGBA")
            s = shadowed(p, th)
            x = (base.width - s.width) // 2 + 120
            y = (base.height - s.height) // 2 + 30
            base.alpha_composite(s, (max(0, x), max(0, y)))
            base.convert("RGB").save(os.path.join(out, f"make-panel-{name}-es-125.png"))
        print("wrote", name)
    SILENCE[0] = 1
    p = panel(NIGHT)
    only = Image.new("RGB", (p.width + 48, p.height + 48), NIGHT["room"])
    only.paste(p, (24, 24), p)
    only.save(os.path.join(out, "make-panel-only-night-es-125-silencio.png"))


if __name__ == "__main__":
    main()
