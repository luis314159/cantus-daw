"""Round 51 design: sheet 09, the owner's three corrections of 2026-12-19 beside the photos
(internal: the photos are CC BY / CC BY-SA from Wikimedia Commons and never enter the
repository; the sheet is written to the work folder, not to docs/).

python correcciones.py <work dir> <photos dir>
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
# the hands at the medium shot's own size: (image under the work dir, crop, label, colour)
MEDIUM = [("before2/view-alto.png", (320, 250, 580, 570), "Ella · antes", (160, 156, 148)),
          ("renders/view-alto.png", (350, 330, 610, 650), "Ella · ahora", (226, 184, 90)),
          ("before2/hero-tenor.png", (540, 340, 800, 660), "Él · antes", (160, 156, 148)),
          ("renders/hero-tenor.png", (560, 400, 820, 720), "Él · ahora", (226, 184, 90))]
HAND_CROPS = {"21": (200, 600, 470, 1080), "26": (190, 640, 520, 960), "31": (150, 420, 560, 780),
              "36": (130, 640, 640, 1200)}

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

    # 2 — the hands
    s.head("2 · «Los dedos son un desastre»: las manos", y=y)
    y += 64
    y = s.text(80, y, "Cada mano rodea el tubo desde su lado, como en las fotos: la izquierda arriba, desde el lado de "
               "la campana, con el pulgar detrás en su apoyo; la derecha abajo, desde el lado del tudel, con el pulgar bajo "
               "el gancho. Segunda vuelta (la revisión de la hoja): los dedos se abrían como garras. Ahora las perlas están "
               "más juntas, como en un saxo real (unos 3 cm en el alto, 3,5 en el tenor; antes 4 y 5), así los dedos van "
               "casi paralelos, juntos, con la curva en el nudillo más que en las falanges, las yemas planas sobre las "
               "perlas; los nudillos en línea con el tubo, más afuera; el meñique descansa junto al anular, cerca de su "
               "llave, sin estirarse hasta ella. Re4 (todas las perlas tapadas).", size=23, width=2240, fill=INK) + 24
    hx = 80
    hh = 300
    for ph, box in HAND_CROPS.items():
        im = Image.open(os.path.join(photos, ph + ".jpg")).convert("RGB").crop(box)
        im = fit(im, hh)
        s.pic(im, hx, y, w=im.width, h=hh)
        s.d.rounded_rectangle([hx + 6, y + hh - 34, hx + 46, y + hh - 6], radius=6, fill=(20, 20, 24))
        s.d.text((hx + 13, y + hh - 29), ph, font=F(20, "sans-b"), fill=(250, 250, 250))
        used.append(ph)
        hx += im.width + 14
    s.d.text((80, y + hh + 10), "Manos en las fotos", font=F(22), fill=DIM)
    y += hh + 56
    for inst, who in (("alto", "Ella, alto"), ("tenor", "Él, tenor")):
        for d, lab, col in ((mb, "Antes", DIM), (mn, "Ahora", GOLD)):
            im = Image.open(os.path.join(d, f"hands-{inst}.png")).convert("RGB")
            yy = s.pic(im, 80, y, w=1520)
            s.d.text((1630, y + 20), f"{who} · {lab}", font=F(26, "sans-b"), fill=col)
            s.text(1630, y + 60, "izquierda de lado · izquierda de frente\nderecha de lado · derecha de frente",
                   size=20, width=680, fill=DIM)
            y = yy + 24
    y += 10
    s.d.text((80, y), "Las manos al tamaño del plano medio (lo que se ve en la vista), sin ampliar", font=F(26, "sans-b"), fill=INK)
    y += 46
    x = 80
    for path, box, lab, col in MEDIUM:
        im = Image.open(os.path.join(work, path)).convert("RGB").crop(box)
        s.pic(im, x, y, w=im.width, h=im.height)
        s.d.text((x, y + im.height + 10), lab, font=F(22, "sans-b"), fill=col)
        x += im.width + 30
    y += max(b[3] - b[1] for _, b, _, _ in MEDIUM) + 70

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
