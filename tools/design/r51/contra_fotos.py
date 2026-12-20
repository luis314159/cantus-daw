"""Round 51 design: sheet 08, real photographs beside our renders, before and after the
review against them (internal: the photos are CC BY / CC BY-SA from Wikimedia Commons and
must never enter the repository; this sheet is written to the work folder, not to docs/).

python contra_fotos.py <work dir> <photos dir> [<before dir>]
  <work dir>/renders/*.png   the new renders (renders.py)
  <photos dir>/NN.jpg + CREDITS.md
  <before dir>/*.jpg         the sheets as committed before the review (crops of them)
Writes <work dir>/08-contra-fotos.jpg.
"""
import os
import re
import sys

from PIL import Image

from sheets import DIM, GOLD, INK, F, Sheet

# crops of the sheets as they were before the review (commit 511ecbe0a)
BEFORE = {
    "alto": ("02-saxofon.jpg", (80, 277, 801, 1203)),
    "tenor": ("02-saxofon.jpg", (839, 277, 1560, 1203)),
    "hero-alto": ("03-musico.jpg", (80, 277, 1210, 913), 0.50),
    "hero-tenor": ("03-musico.jpg", (1250, 277, 2321, 879), 0.62),
    "stage": ("06-escenario-comun.jpg", (80, 277, 2321, 1340)),
}

ROWS = [
    ("El alto", ["09", "05"], "alto", "alto-front",
     "Mecanismo completo (unas 24 tapas, varillas largas, postes, guardas perforadas en los graves), perlas "
     "de nácar donde las fotos las ponen, el cono que se ensancha, la campana más corta y abierta, laca amarilla con reflejos de espejo. "
     "La campana queda a la derecha del tubo visto desde las perlas, como en las fotos."),
    ("El tenor", ["16", "17"], "tenor", "tenor-front",
     "El tudel con su joroba en S antes de la boquilla, y la guarda grande de las llaves graves sobre la campana."),
    ("El músico con el tenor", ["29", "25", "36"], "hero-tenor", ("hero-tenor", 0.60),
     "El tenor al costado derecho, inclinado, la campana junto al muslo; la correa al cuello; el peso en una pierna; "
     "la cabeza baja un poco a la boquilla; el micrófono escucha la campana."),
    ("La música con el alto", ["26", "22", "21"], "hero-alto", ("hero-alto", 0.47),
     "El alto cuelga de la correa delante, algo a la derecha; manos que rodean el cuerpo, codos abiertos; "
     "luz de escenario con contraluz y un telón con profundidad (lavados de color)."),
]


def credits(photos):
    out = {}
    path = os.path.join(photos, "CREDITS.md")
    for line in open(path, encoding="utf-8"):
        m = re.match(r"- (\d\d)\.jpg: (.*)$", line.strip())
        if not m:
            continue
        parts = [x.strip() for x in m.group(2).split(" - ")]
        lic = next((i for i, x in enumerate(parts) if x.startswith("CC")), None)
        if lic is None:
            continue
        name = " - ".join(parts[:lic])
        author = " - ".join(parts[lic + 1:-1]) or "—"
        out[m.group(1)] = f"{m.group(1)}: «{name}» · {author} · {parts[lic]} · {parts[-1]}"
    return out


def portrait(im, cx, aspect=0.78):
    """A portrait window of the image round the horizontal fraction cx."""
    w = int(im.height * aspect)
    x0 = int(min(max(cx * im.width - w / 2, 0), im.width - w))
    return im.crop((x0, 0, x0 + w, im.height))


def fit(im, h):
    return im.resize((max(1, int(im.width * h / im.height)), h), Image.LANCZOS)


def main():
    work, photos = sys.argv[1], sys.argv[2]
    before = sys.argv[3] if len(sys.argv) > 3 else os.path.join(work, "before")
    cred = credits(photos)
    s = Sheet("8 · Contra las fotos: antes y después",
              "Fotos reales (Wikimedia Commons, licencias libres; créditos al pie) junto a nuestros renders de antes y de ahora.\n"
              "Hoja interna para la revisión: las fotos no entran en el repositorio.")
    used = []
    y = s.y
    for title, ph, bkey, new, note in ROWS:
        s.head(title, y=y)
        y += 60
        h = 560
        x = 80
        for k in ph:
            im = Image.open(os.path.join(photos, k + ".jpg")).convert("RGB")
            im = fit(im, h)
            if x + im.width > 1100:
                break
            s.pic(im, x, y, w=im.width, h=h, label=None)
            s.d.rounded_rectangle([x + 6, y + h - 34, x + 46, y + h - 6], radius=6, fill=(20, 20, 24))
            s.d.text((x + 13, y + h - 29), k, font=F(20, "sans-b"), fill=(250, 250, 250))
            used.append(k)
            x += im.width + 14
        s.d.text((80, y + h + 10), "Fotos reales", font=F(22), fill=DIM)
        sheet, box, *bcx = BEFORE[bkey]
        bim = Image.open(os.path.join(before, sheet)).convert("RGB").crop(box)
        if bcx:
            bim = portrait(bim, bcx[0])
        if isinstance(new, tuple):
            nim = portrait(Image.open(os.path.join(work, "renders", new[0] + ".png")).convert("RGB"), new[1])
        else:
            nim = Image.open(os.path.join(work, "renders", new + ".png")).convert("RGB")
        xb = max(x + 20, 1120)
        room = (2320 - xb - 20) // 2
        for i, (im, lab, col) in enumerate(((bim, "Antes (hoja del 18-dic)", DIM), (nim, "Ahora", GOLD))):
            ww = min(room, int(im.width * h / im.height))
            hh = int(im.height * ww / im.width)
            xx = xb + i * (room + 20)
            s.pic(im, xx, y + (h - hh) // 2, w=ww, h=hh)
            s.d.text((xx, y + h + 10), lab, font=F(22, "sans-b"), fill=col)
        y += h + 50
        y = s.text(80, y, note, size=23, width=2240, fill=INK) + 40
    # the shared stage, before and after
    s.head("El escenario común", y=y)
    y += 60
    sheet, box = BEFORE["stage"][:2]
    bim = Image.open(os.path.join(before, sheet)).convert("RGB").crop(box)
    nim = Image.open(os.path.join(work, "renders", "stage-shared.png")).convert("RGB")
    a = s.pic(bim, 80, y, w=1100, label="Antes")
    b = s.pic(nim, 1220, y, w=1100, label="Ahora")
    y = max(a, b) + 50
    s.head("Créditos de las fotos", y=y, size=28)
    y += 50
    for k in sorted(set(used)):
        y = s.text(80, y, cred.get(k, k), size=19, width=2240, fill=DIM)
    s.y = y + 20
    s.save(os.path.join(work, "08-contra-fotos.jpg"))


if __name__ == "__main__":
    main()
