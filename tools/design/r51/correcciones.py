"""Round 51 design: sheet 09, the owner's three corrections of 2026-12-19 beside the photos
(internal: the photos are CC BY / CC BY-SA from Wikimedia Commons and never enter the
repository; the sheet is written to the work folder, not to docs/).

python correcciones.py <work dir> <photos dir> [hands dir]
  <work dir>/match/before/*.png, <work dir>/match/now/*.png   (match.py over the old code
                                                              and over this one)
  <work dir>/today-arcus-real.png                             (the app's Arcus, captured)
Writes <work dir>/09-correcciones.jpg.
"""
import json
import os
import sys

from PIL import Image

from contra_fotos import credits, fit
from sheets import DIM, GOLD, INK, LAPIS, F, Sheet

# (photo, its crop of the hands or None, the matched render)
PAIRS = [("26", "m26"), ("21", "m21"), ("36", "m36"), ("25", "m25")]
# the app's Arcus picture (round 42) and its violinists' hands: hers (fingers, bow), his
ARCUS_PIC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "docs", "round42",
                         "arcus-upper", "sheet-v13-polish2", "full-photo-night-100.png")
ARCUS_HANDS = [(950, 90, 1090, 230), (840, 250, 980, 390), (950, 550, 1090, 690), (840, 680, 980, 820)]
# the nails before (white): hand.py's measure of the previous code
LOOK_BEFORE = "22 y 25"

# measured on the photos by eye (the lines through the mouthpiece and the body tube) and on
# the 3-D model (match.py's scene; `player.py` prints the same)
MEASURES = [
    ("Subida de la boquilla a los labios", "≈ 19–25° (21: 19°, 26: 23°, 36 y 25: ≈ 25°)",
     "alto −28° (bajaba: entraba desde arriba) · tenor 13°", "alto 26° · tenor 24°"),
    ("De dónde llega la boquilla, visto desde arriba", "de frente o algo desde la izquierda del músico (36: desde la izquierda)",
     "desde la derecha: alto 18°, tenor 37°", "alto 5° y tenor 22° desde la izquierda"),
    ("Hacia dónde sale el tudel", "siempre al lado contrario de la campana (05, 09, 16, 17, 26, 36)",
     "de lado, a 90° de la campana; con el giro del agarre, del mismo lado", "al lado contrario: a 138° de la campana"),
    ("La campana (desde la cadera)", "delante y algo a la derecha; abre hacia delante y arriba",
     "alto 10 cm a la derecha, 40 delante, 20 arriba · tenor 21 / 31 / 2", "alto 9 / 39 / 6 · tenor 11 / 45 / −3"),
    ("La caída del cuerpo del saxo", "la parte de arriba hacia la izquierda: alto ≈ 20°, tenor ≈ 30–35°",
     "alto 14° · tenor 12° (y 26° hacia delante)", "alto 23° · tenor 34°"),
]


def main():
    work, photos = sys.argv[1], sys.argv[2]
    hands_dir = sys.argv[3] if len(sys.argv) > 3 else os.path.join(work, "hands")
    cred = credits(photos)
    mb, mn = os.path.join(work, "match", "before"), os.path.join(work, "match", "now")
    s = Sheet("9 · Correcciones: la boquilla, los dedos y los músicos",
              "Las tres observaciones del 19-dic, corregidas en 3-D y comparadas con fotos reales a la misma cámara\n"
              "(antes = el código de la hoja anterior, ahora = el de hoy, en la sala que usted eligió: Escenario, telón rojo y foco).\n"
              "Hoja interna: las fotos no entran en el repositorio.")
    used = []
    y = s.y

    # 1 — the mouthpiece
    s.head("1 · «La boca del sax va para el otro lado»: el tudel y la boquilla", y=y)
    y += 64
    y = s.text(80, y, "Tenía razón. El tudel salía de lado (a 90° de la campana) y, con el agarre, quedaba del mismo lado "
               "que ella; en el alto la boquilla bajaba a los labios desde arriba. En todas las fotos el tudel sale hacia el "
               "lado contrario de la campana y la boquilla sube a los labios desde abajo. Ahora el tudel gira hacia ese lado "
               "(42° fuera del plano del cuerpo, que la boquilla llegue de frente) y el agarre se calcula con dos medidas "
               "de las fotos: la subida de la boquilla y la caída del cuerpo.", size=23, width=2240, fill=INK) + 24
    h = 520
    for row in (PAIRS[:2], PAIRS[2:]):
        x = 80
        for ph, m in row:
            im = fit(Image.open(os.path.join(photos, ph + ".jpg")).convert("RGB"), h)
            if im.width > 360:
                im = im.crop(((im.width - 360) // 2, 0, (im.width - 360) // 2 + 360, h))
            s.pic(im, x, y, w=im.width, h=h)
            s.d.rounded_rectangle([x + 6, y + h - 34, x + 46, y + h - 6], radius=6, fill=(20, 20, 24))
            s.d.text((x + 13, y + h - 29), ph, font=F(20, "sans-b"), fill=(250, 250, 250))
            used.append(ph)
            s.d.text((x, y + h + 10), "Foto", font=F(22), fill=DIM)
            x += im.width + 14
            for d, lab, col in ((mb, "Antes", DIM), (mn, "Ahora", GOLD)):
                r = fit(Image.open(os.path.join(d, m + ".png")).convert("RGB"), h)
                s.pic(r, x, y, w=r.width, h=h)
                s.d.text((x, y + h + 10), lab, font=F(22, "sans-b"), fill=col)
                x += r.width + 14
            x += 40
        y += h + 60
    # the measures
    s.head("Lo medido", y=y, size=28)
    y += 54
    cols = (80, 700, 1260, 1800)
    for i, t in enumerate(("Medida", "En las fotos", "Antes", "Ahora")):
        s.d.text((cols[i], y), t, font=F(22, "sans-b"), fill=GOLD if i == 3 else INK)
    y += 38
    for row in MEASURES:
        yy = y
        for i, t in enumerate(row):
            w = (cols[i + 1] - cols[i] - 30) if i < 3 else 520
            yy = max(yy, s.text(cols[i], y, t, size=20, width=w, fill=INK if i in (0, 3) else DIM))
        y = yy + 14
        s.d.line([(80, y - 6), (2320, y - 6)], fill=(46, 46, 52), width=1)
    y += 30

    # 2 — the hands, measured
    s.head("2 · «Las manos siguen viéndose muy raras»: medidas contra las fotos", y=y)
    y += 64
    y = s.text(80, y, "Esta vez sin ojo: un detector de manos (MediaPipe, 21 puntos por mano) mide las 12 manos de las fotos "
               "donde se ven (izquierda arriba: 21, 26, 31, 22, 25, 20; derecha abajo: 36, 29, 07, 32, 34, 35) y, con el mismo "
               "detector, las nuestras. Tercera vuelta: (1) los dedos eran finos y largos (de araña): el ancho del dedo sobre "
               "la distancia entre los nudillos del índice y el meñique es 0,31 y 0,27 en las fotos 26 y 36 y era 0,24 en ella "
               "y 0,26 en él; ahora 0,29 y 0,30 (el dedo medio: ella 1,43 → 1,72 cm, él 1,68 → 1,96 cm), con la última falange "
               "un 10 % más corta. (2) La pose ya no se ajusta a medianas: se copia de manos reales, las fotos cuyas articulaciones "
               "quedan más al centro de todas: la izquierda, la media de 21, 22 y 26; la derecha, de 35 y 36 (cada articulación de "
               "cada dedo gira como en la foto, desde su metacarpiano); la mano se coloca donde esa pose deja las yemas más cerca "
               "de sus perlas, cada perla a la distancia de su nudillo que tiene la yema en la foto, y el pulgar en su apoyo; una "
               "corrección pequeña (las mismas curvas por un solo factor y un giro en el nudillo) asienta cada yema. (3) La yema se aplana sobre la perla; la muñeca, más ancha, con la "
               "cabeza del cúbito; uñas casi del color de la piel (él también); la mano con el color de la cara.",
               size=23, width=2240, fill=INK) + 24
    # the close-ups: the photo's hand and ours from the photo's camera, framed alike (the
    # detector's 21 points of the photo, ours projected; the box round them and 35 % more)
    det = json.load(open(os.path.join(hands_dir, "photos.json"), encoding="utf-8"))

    def box_of(pts, W, H, k=0.35):
        import numpy as np
        p = np.asarray(pts)
        x0, y0 = p.min(0)
        x1, y1 = p.max(0)
        m = k * max(x1 - x0, y1 - y0)
        cx, cy, h = (x0 + x1) / 2, (y0 + y1) / 2, max(x1 - x0, y1 - y0) / 2 + m
        return (int(max(0, cx - h)), int(max(0, cy - h)), int(min(W, cx + h)), int(min(H, cy + h)))
    th = 330
    s.d.text((80, y), "De cerca, a la misma escala y desde el mismo ángulo que la foto", font=F(26, "sans-b"), fill=INK)
    y += 46
    pairs = [("26", "h26", "izquierda"), ("21", "h21", "izquierda"), ("25", "h25", "izquierda"), ("36", "h36", "derecha")]
    for row in (pairs[:2], pairs[2:]):
        x = 80
        for ph, hs, side in row:
            hd = [h for h in det[ph]["hands"]][0]
            im = Image.open(os.path.join(photos, ph + ".jpg")).convert("RGB")
            tiles = [(im.crop(box_of(hd["px"], *im.size)), f"Foto {ph} · {side}", DIM)]
            for d, lab, col in ((os.path.join(hands_dir, "prev"), "Antes", DIM), (mn, "Ahora", GOLD)):
                r = Image.open(os.path.join(d, hs + ".png")).convert("RGB")
                lm = json.load(open(os.path.join(d, hs + ".json")))["landmarks"]
                tiles.append((r.crop(box_of(lm, *r.size)), lab, col))
            for t, lab, col in tiles:
                t = t.resize((th, th), Image.LANCZOS)
                s.pic(t, x, y, w=th, h=th)
                s.d.text((x, y + th + 8), lab, font=F(21, "sans-b"), fill=col)
                if lab.startswith("Foto"):
                    used.append(ph)
                x += th + 10
            x += 50
        y += th + 52
    # at the medium shot's own size: the photos' hands brought to it, ours, Arcus's
    s.d.text((80, y), "Al tamaño del plano medio (lo que se ve en la vista), ampliado ×2 sin suavizar", font=F(26, "sans-b"), fill=INK)
    y += 46
    x = 80
    ours = []
    for d, lab, col in ((os.path.join(hands_dir, "prev-renders", "renders"), "antes", DIM),
                        (os.path.join(work, "renders"), "ahora", GOLD)):
        for nm, who in (("view-alto", "Ella"), ("hero-tenor", "Él")):
            r = Image.open(os.path.join(d, nm + ".png")).convert("RGB")
            lms = json.load(open(os.path.join(d, nm + ".hands.json")))
            for h in ("0", "1"):
                b = box_of(lms[h], *r.size)
                ours.append((r.crop(b), f"{who} {lab} · {'izq.' if h == '0' else 'der.'}", col))
    # the photos' hands brought to the size ours have there (their boxes' median)
    mh = int(sorted(c.width for c, _, _ in ours)[len(ours) // 2])
    cells = []
    for ph in ("26", "21", "36", "29"):
        hd = det[ph]["hands"][0]
        im = Image.open(os.path.join(photos, ph + ".jpg")).convert("RGB")
        cells.append((im.crop(box_of(hd["px"], *im.size)).resize((mh, mh), Image.LANCZOS), f"Foto {ph}", DIM))
    cells += ours
    arc = Image.open(ARCUS_PIC).convert("RGB")
    for b in ARCUS_HANDS:
        cells.append((arc.crop(b), "Arcus (app)", LAPIS))
    for c, lab, col in cells:
        z = c.resize((c.width * 2, c.height * 2), Image.NEAREST)
        if x + z.width > 2320:
            x = 80
            y += 2 * 150 + 50
        s.pic(z, x, y, w=z.width, h=z.height)
        s.d.text((x, y + z.height + 6), lab, font=F(19, "sans-b"), fill=col)
        x += z.width + 16
    y += 2 * 150 + 60
    # the measured angles
    g = json.load(open(os.path.join(hands_dir, "gate.json"), encoding="utf-8"))
    look = json.load(open(os.path.join(hands_dir, "look", "handlook.json"), encoding="utf-8"))
    s.head("Los ángulos medidos (grados; mediana de nuestras vistas, el mismo detector)", y=y, size=28)
    y += 50
    names = {"mcp": "nudillo", "pip": "falange media", "dip": "última falange", "abd": "separación",
             "index": "índice", "middle": "medio", "ring": "anular", "pinky": "meñique",
             "th": "pulgar", "open": "apertura", "reach": "alcance*"}

    def nice(k):
        p = k.split("_")
        if p[0] == "abd":
            return f"separación {names[p[1]]}–{names[p[2]]}"
        if p[0] == "th":
            return "pulgar " + {"mcp": "nudillo", "ip": "falange", "open": "apertura", "reach": "alcance*"}[p[1]]
        return f"{names[p[1]]} · {names[p[0]]}"
    x0 = 80
    for side, title in (("upper", "Mano izquierda (arriba)"), ("lower", "Mano derecha (abajo)")):
        rows = g[side]["rows"]
        yy = y
        s.d.text((x0, yy), title, font=F(23, "sans-b"), fill=INK)
        yy += 36
        cols = (x0, x0 + 330, x0 + 560, x0 + 700, x0 + 840)
        for i, t in enumerate(("", "fotos (rango)", "antes", "ahora")):
            s.d.text((cols[i], yy), t, font=F(19, "sans-b"), fill=GOLD if i == 3 else DIM)
        yy += 30
        for k, r in rows.items():
            med, lo, hi = r["photos"]
            fmt = "{:.2f}" if k == "th_reach" else "{:.0f}"
            s.d.text((cols[0], yy), nice(k), font=F(19), fill=INK)
            s.d.text((cols[1], yy), (fmt + " ({}–{})").format(med, fmt.format(lo), fmt.format(hi)), font=F(19), fill=DIM)
            for j, lab in ((2, "before"), (3, "after")):
                v = r[lab]
                ok = lo <= v <= hi
                s.d.text((cols[j], yy), fmt.format(v), font=F(19, "sans-b" if j == 3 else "sans"),
                         fill=(GOLD if ok else (224, 96, 84)) if j == 3 else (DIM if ok else (176, 92, 84)))
            yy += 27
        nb, na = len(g[side]["outside"]["before"]), len(g[side]["outside"]["after"])
        s.d.text((x0, yy + 6), f"Fuera del rango de las fotos: antes {nb} de 19, ahora {na} de 19",
                 font=F(20, "sans-b"), fill=INK)
        x0 += 1140
    y = yy + 50
    # the rig's own pose (no detector: the posed joints), against the same ranges
    import hands as HM
    P = HM.collect(os.path.join(hands_dir, "photos.json"))
    rigc = {}
    for lab in ("before", "after"):
        R = json.load(open(os.path.join(hands_dir, f"rig-{lab}.json"), encoding="utf-8"))
        for name, r in R.items():
            for h in r["hands"]:
                sp = HM.summary(P[h["side"]])
                n = sum(1 for k in HM.KEYS if not sp[k][1] <= h["angles"][k] <= sp[k][2])
                rigc[(lab, name, h["side"])] = n
    y = s.text(80, y, "La pose del modelo sin el detector (sus propias articulaciones contra los mismos rangos), "
               "articulaciones fuera de 19 — Ella: izquierda {} → {}, derecha {} → {}; Él: izquierda {} → {}, "
               "derecha {} → {} (antes, la derecha de Él tenía los dedos rectos: 0°). De lo que queda fuera, el alcance del pulgar "
               "de la mano derecha es de la medida, no de la mano: sin el detector sale 0,9–1,0 y el detector, que comprime la "
               "profundidad, lee 0,3–0,6 en las fotos y 0,37 en nuestras vistas.".format(
                   rigc[("before", "rig-w-alto", "upper")], rigc[("after", "rig-w-alto", "upper")],
                   rigc[("before", "rig-w-alto", "lower")], rigc[("after", "rig-w-alto", "lower")],
                   rigc[("before", "rig-m-tenor", "upper")], rigc[("after", "rig-m-tenor", "upper")],
                   rigc[("before", "rig-m-tenor", "lower")], rigc[("after", "rig-m-tenor", "lower")]),
               size=20, width=2240, fill=INK) + 16
    w_, m_ = look["woman"], look["man"]
    y = s.text(80, y, "Color de la mano contra la cara, en el plano medio (CIEDE2000; ≤ 3 = no se distingue a esa "
               f"distancia): Ella {w_['de_hand_face']:.1f}, Él {m_['de_hand_face']:.1f}. Uña contra la mano: Ella "
               f"{w_['de_nail_hand']:.1f}, Él {m_['de_nail_hand']:.1f} (antes, las uñas blancas: {LOOK_BEFORE}). "
               f"El halo: el brillo del borde de la mano sobre su interior, {w_['rim_hand']:.2f} y {m_['rim_hand']:.2f} "
               "(sin halo: ≤ 1,1). * alcance: la punta del pulgar al nudillo del índice, en largos de palma. "
               "Las medidas de una sola foto son ruidosas (el detector estima la profundidad), por eso el rango es amplio "
               "y comparamos medianas.", size=20, width=2240, fill=DIM) + 30

    # 3 — the players beside Arcus's
    s.head("3 · «Los músicos de sax no se ven tan bien como los de Arcus»", y=y)
    y += 64
    y = s.text(80, y, "Primero calibrado contra la app: las mismas figuras (ADR 0159) con la cámara de la imagen de Arcus "
               "(sin violín: esta herramienta no lo tiene), y la luz, la piel y el pelo ajustados hasta que el color medio "
               "de la cara y del pelo coincide con el de la app (CIEDE2000; 1 apenas se nota, 2–3 se nota de cerca). Lo que "
               "cambió: el pelo como lo dibuja la app (las tarjetas de mechones sobre el cuero cabelludo, la línea del pelo "
               "rota, sin el casco), las tarjetas ya no proyectan sombras duras sobre la cara (eran los bultos de Él), "
               "las sombras se leen medio centímetro fuera de la piel (sin manchas), la luz cálida de Arcus (llave 0,30, "
               "relleno 0,15, contraluces cálidos) y el telón rojo que usted eligió. Después, los saxofonistas con esos "
               "mismos ajustes, sobre el escenario rojo.", size=23, width=2240, fill=INK) + 24
    cal = []
    for who, name in (("woman", "Ella"), ("man", "Él")):
        cp = os.path.join(work, "calib", who + "-pair.png")
        js = json.load(open(os.path.join(work, "calib", who + ".json")))
        im = Image.open(cp).convert("RGB")
        yy = s.pic(im, 80, y, w=1400, label=f"{name}: la app (izquierda) · esta herramienta calibrada (derecha)")
        rows = [("", "app", "aquí", "ΔE00")]
        for k, lab in (("face", "Cara"), ("hair", "Pelo"), ("neck", "Cuello*")):
            a, b = js["app"][k]["lab"], js["ours"][k]["lab"]
            rows.append((lab, f"L {a[0]:.0f} a {a[1]:.0f} b {a[2]:.0f}", f"L {b[0]:.0f} a {b[1]:.0f} b {b[2]:.0f}",
                         f"{js['dE'][k]:.1f}"))
        ty = y + 10
        for i, r in enumerate(rows):
            for j, t in enumerate(r):
                s.d.text((1520 + (0, 150, 420, 690)[j], ty), t, font=F(22, "sans-b" if i == 0 or j == 3 else "sans"),
                         fill=GOLD if (j == 3 and i > 0) else (INK if j == 0 or i == 0 else DIM))
            ty += 36
        cal.append((name, js))
        y = yy + 30
    y = s.text(80, y, "* El cuello no es comparable: en la app lo sombrean el violín y la barbilla apoyada. "
               "La medida: el color medio de los píxeles de piel de la cara y de pelo, en CIELAB (D65).",
               size=20, width=2240) + 30
    arcus = Image.open(os.path.join(work, "today-arcus-real.png")).convert("RGB")
    ph_h = 425
    x = 80
    for im, lab, col in ((arcus, "Arcus hoy (la app)", LAPIS),
                         (Image.open(os.path.join(mb, "portrait-woman.png")).convert("RGB"), "Ella · antes", DIM),
                         (Image.open(os.path.join(mn, "portrait-woman.png")).convert("RGB"), "Ella · ahora", GOLD)):
        im = fit(im, ph_h)
        s.pic(im, x, y, w=im.width, h=ph_h)
        s.d.text((x, y + ph_h + 10), lab, font=F(22, "sans-b"), fill=col)
        x += im.width + 24
    y += ph_h + 60
    x = 80
    for im, lab, col in ((Image.open(os.path.join(mb, "portrait-man.png")).convert("RGB"), "Él · antes", DIM),
                         (Image.open(os.path.join(mn, "portrait-man.png")).convert("RGB"), "Él · ahora", GOLD)):
        im = fit(im, ph_h)
        s.pic(im, x, y, w=im.width, h=ph_h)
        s.d.text((x, y + ph_h + 10), lab, font=F(22, "sans-b"), fill=col)
        x += im.width + 24
    y += ph_h + 70

    s.head("Créditos de las fotos", y=y, size=28)
    y += 50
    for k in sorted(set(used)):
        y = s.text(80, y, cred.get(k, k), size=19, width=2240, fill=DIM)
    s.y = y + 20
    s.save(os.path.join(work, "09-correcciones.jpg"))


if __name__ == "__main__":
    main()
