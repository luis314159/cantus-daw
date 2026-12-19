"""Round 51 design: sheet 09, the owner's three corrections of 2026-12-19 beside the photos
(internal: the photos are CC BY / CC BY-SA from Wikimedia Commons and never enter the
repository; the sheet is written to the work folder, not to docs/).

python correcciones.py <work dir> <photos dir> [hands dir]
  <work dir>/match/before/*.png, <work dir>/match/now/*.png   (match.py over the old code
                                                              and over this one)
  <work dir>/today-arcus-real.png                             (the app's Arcus, captured)
  <hands dir>/photos.json                  (hands.py detect over the photos: the crops)
  <hands dir>/pass5/{match,renders}/       (the previous pass's close-ups and medium shots)
  <hands dir>/grip-table.json              (grip_table.py: the contacts)
  <hands dir>/look/handlook.json           (handlook.py: the hands' colour)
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

    # 2 — the hands: contact first (pass 6)
    s.head("2 · «Las manos siguen viéndose muy raras»: cada dedo en su sitio", y=y)
    y += 64
    y = s.text(80, y, "Esta vez se manda por contacto, no por ángulos: cada yema que tapa una llave apoya el centro de su yema "
               "en su perla (medido en 3-D sobre la malla, la carne de la última falange, no el hueso); el dedo sin llave descansa "
               "2 mm sobre su perla, y el meñique, que no tiene llave en estas digitaciones, se curva como el anular y descansa "
               "sobre el cuerpo donde cae (antes flotaban 8 mm en el aire). Los dedos se doblan como uno real sobre una llave: la "
               "última articulación 0,6 de la del medio y nunca más de 25°, así se tienden casi planos sobre el tubo (fotos 26 "
               "y 21). Los vecinos van juntos: los nudillos en línea con las perlas y las articulaciones del medio a pocos "
               "milímetros. Si no se alcanza, se mueve la mano (más cerca, rodeando el tubo), no los dedos. Para que unos dedos "
               "juntos lleguen a las tres perlas, las perlas se acercaron: 2,1–2,4 cm en el alto y 2,5–2,7 en el tenor (antes "
               "2,9–3,7: solo se alcanzaban con los dedos abiertos como un rastrillo). El pulgar izquierdo, doblado en su apoyo "
               "detrás, queda tras la mano (antes subía estirado por encima de ella); el derecho, bajo el gancho.", size=23, width=2240, fill=INK) + 24
    det = json.load(open(os.path.join(hands_dir, "photos.json"), encoding="utf-8"))

    def box_of(pts, W, H, k=0.35):
        import numpy as np
        p = np.asarray(pts)
        x0, y0 = p.min(0)
        x1, y1 = p.max(0)
        m = k * max(x1 - x0, y1 - y0)
        cx, cy, h = (x0 + x1) / 2, (y0 + y1) / 2, max(x1 - x0, y1 - y0) / 2 + m
        return (int(max(0, cx - h)), int(max(0, cy - h)), int(min(W, cx + h)), int(min(H, cy + h)))
    th = 340
    s.d.text((80, y), "De cerca, a la misma escala y desde el mismo ángulo que la foto: las cuatro manos",
             font=F(26, "sans-b"), fill=INK)
    y += 46
    prev = os.path.join(hands_dir, "pass5", "match")
    pairs = [("26", "h26", "Ella · izquierda"), ("21", "h21", "Ella · izquierda"),
             ("32", "h32", "Ella · derecha"), ("25", "h25", "Él · izquierda"), ("36", "h36", "Él · derecha")]
    for row in (pairs[:2], pairs[2:4], pairs[4:]):
        x = 80
        for ph, hs, side in row:
            hd = [h for h in det[ph]["hands"] if h["side"] == ("lower" if "derecha" in side else "upper")][0]
            im = Image.open(os.path.join(photos, ph + ".jpg")).convert("RGB")
            tiles = [(im.crop(box_of(hd["px"], *im.size)), f"Foto {ph}", DIM)]
            for d, lab, col in ((prev, "Pasada anterior", DIM), (mn, "Ahora · " + side, GOLD)):
                if not os.path.exists(os.path.join(d, hs + ".png")):
                    tiles.append((None, "(no había)", DIM))
                    continue
                r = Image.open(os.path.join(d, hs + ".png")).convert("RGB")
                lm = json.load(open(os.path.join(d, hs + ".json")))["landmarks"]
                tiles.append((r.crop(box_of(lm, *r.size)), lab, col))
            for t, lab, col in tiles:
                if t is not None:
                    s.pic(t.resize((th, th), Image.LANCZOS), x, y, w=th, h=th)
                else:
                    s.d.rectangle([x, y, x + th, y + th], outline=(46, 46, 52), width=2)
                s.d.text((x, y + th + 8), lab, font=F(21, "sans-b"), fill=col)
                x += th + 10
            used.append(ph)
            x += 50
        y += th + 52
    # at the medium shot's own size: the photos' hands brought to it, ours, Arcus's
    s.d.text((80, y), "Al tamaño del plano medio (lo que se ve en la vista), ampliado ×2 sin suavizar", font=F(26, "sans-b"), fill=INK)
    y += 46
    x = 80
    ours = []
    for d, lab, col in ((os.path.join(hands_dir, "pass5", "renders"), "anterior", DIM),
                        (os.path.join(work, "renders"), "ahora", GOLD)):
        for nm, who in (("view-alto", "Ella"), ("hero-tenor", "Él")):
            r = Image.open(os.path.join(d, nm + ".png")).convert("RGB")
            lms = json.load(open(os.path.join(d, nm + ".hands.json")))
            for h in ("0", "1"):
                b = box_of(lms[h], *r.size)
                ours.append((r.crop(b), f"{who} {lab} · {'izq.' if h == '0' else 'der.'}", col))
    mh = int(sorted(c.width for c, _, _ in ours)[len(ours) // 2])
    cells = []
    for ph in ("26", "21", "36", "32"):
        hd = [h for h in det[ph]["hands"] if h["side"] == ("lower" if ph in ("36", "32") else "upper")][0]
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
    # the contacts, measured on the posed mesh (`grip_table.py`)
    gt = json.load(open(os.path.join(hands_dir, "grip-table.json"), encoding="utf-8"))
    s.head("Los contactos, medidos en 3-D sobre la mano posada (D4: todos los dedos en sus llaves)", y=y, size=28)
    y += 50
    cols = (80, 400, 760, 1120, 1480, 1840)
    for i, t in enumerate(("Mano", "Índice", "Medio", "Anular", "Meñique (libre)", "Vecinos · pulgar")):
        s.d.text((cols[i], y), t, font=F(20, "sans-b"), fill=INK)
    y += 30
    s.d.text((cols[1], y), "yema a perla · última/media · última", font=F(17), fill=DIM)
    s.d.text((cols[5], y), "huecos entre dedos · pulgar a su apoyo", font=F(17), fill=DIM)
    y += 30
    worst = dict(pad=0.0, ratio=(9.0, 0.0), dip=0.0, gap=-9.0, thumb=0.0)
    for key, lab in (("woman|alto|D4|0", "Ella · izquierda"), ("woman|alto|D4|1", "Ella · derecha"),
                     ("man|tenor|D4|0", "Él · izquierda"), ("man|tenor|D4|1", "Él · derecha"),
                     ("woman|alto|G4|1", "Ella · derecha, sin llaves (G4)")):
        r = gt[key]
        s.d.text((cols[0], y), lab, font=F(19, "sans-b"), fill=INK)
        for i, fr in enumerate(r["fingers"]):
            txt = (f"{fr['pad_to_pearl'] * 10:.1f} mm · {fr['ratio']:.2f} · {fr['dip']:.0f}°"
                   + ("" if fr["down"] or i == 3 else " (sobre)"))
            s.d.text((cols[1 + i], y), txt, font=F(19), fill=GOLD if fr["down"] else DIM)
            worst["pad"] = max(worst["pad"], fr["pad_to_pearl"] if fr["down"] else 0.0)
            worst["dip"] = max(worst["dip"], fr["dip"] if fr["down"] else 0.0)
        g = r["gaps"]
        s.d.text((cols[5], y), f"{g[0] * 10:.1f} / {g[1] * 10:.1f} / {g[2] * 10:.1f} mm · {r['thumb_miss'] * 10:.0f} mm",
                 font=F(19), fill=INK)
        worst["gap"] = max(worst["gap"], g[0], g[1])
        worst["thumb"] = max(worst["thumb"], r["thumb_miss"])
        y += 30
    y = s.text(80, y + 10, f"Lo peor de las cuatro manos: una yema a {worst['pad'] * 10:.1f} mm del centro de su perla; "
               f"la última articulación sobre una perla, {worst['dip']:.0f}°; el mayor hueco entre dos dedos que tocan "
               f"llave, {worst['gap'] * 10:.1f} mm (entre anular y meñique, que busca su propio sitio, más); el pulgar, a "
               f"{worst['thumb'] * 10:.0f} mm de su apoyo o del gancho. Sin llave, la yema queda a 2 mm de su perla.",
               size=20, width=2240, fill=DIM) + 16
    look = json.load(open(os.path.join(hands_dir, "look", "handlook.json"), encoding="utf-8"))
    w_, m_ = look["woman"], look["man"]
    y = s.text(80, y, "Color de la mano contra la cara, en el plano medio (CIEDE2000; ≤ 3 = no se distingue a esa "
               f"distancia): Ella {w_['de_hand_face']:.1f}, Él {m_['de_hand_face']:.1f}. Uña contra la mano: Ella "
               f"{w_['de_nail_hand']:.1f}, Él {m_['de_nail_hand']:.1f}. "
               f"El borde de la mano sobre su interior (un halo pasaría de 1,1): {w_['rim_hand']:.2f} y {m_['rim_hand']:.2f}.",
               size=20, width=2240, fill=DIM) + 30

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
