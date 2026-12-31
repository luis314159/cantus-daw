"""The units' pictures for the site and the README, from `shoot_skins`' PNGs.

    cargo run --release -p cantus-ui --example shoot_skins -- <shots>
    python web/tools/units_pictures.py <shots>          # needs Pillow; oxipng if installed
    cargo run --release -p cantus-ui --example shoot_skins -- <shots-es> --es
    python web/tools/units_pictures.py <shots-es> --es  # the Spanish page's: <name>-*-es.webp
    python web/tools/units_pictures.py <shots> delay     # only the units named

Writes, for every instrument and effect:
- web/assets/units/<name>-thumb.webp  (Slate at 100 %, 640 px wide: the card)
- web/assets/units/<name>-{dark,light}.webp  (Slate / Paper at 200 %, at most 1800 px: the page)
- docs/images/units/<name>-{dark,light}.png  (100 %, lossless: the README's large picture)
- docs/images/units/thumbs/<name>.jpg  (480 px: the README's grid)

The pictures' sizes are written into web/src/units_data.rs (`big`, `thumb`): change them there
if a unit's window changes size.
"""
import os
import shutil
import subprocess
import sys

from PIL import Image

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), "..", ".."))
WEB = os.path.join(ROOT, "web", "assets", "units")
DOC = os.path.join(ROOT, "docs", "images", "units")

NAMES = """aequalis comprimo terminus culmen multiplex sibilus porta tonsor impetus discrimen spatium
fervor latitudo speculum tonus aula concentus flexus phasis tremor vibrans anulus translatio fluctus
cribrum fragor lapsus vetus libra saltus arca rota loquax fractus caelum vinculum lenis cedo purus comparatio nitor tactus calculus unda calor modulus exemplar gravis organum lamina chorda tympanum fides arcus halitus pulsus delay""".split()
# Delay has its own window since round 39 (ADR 0115): `shoot_skins` shoots it like the rest.
# Tabula's pictures are made by `TABULA_WEB=1 shoot_tabula` (the rig playing), not here. A unit
# whose shots are missing is skipped with a line, so the side round's later units (vinculum …
# comparatio) wait for their kinds without stopping the rest (docs/round-fx/site.md).


def fit(im, w):
    return im if im.width <= w else im.resize((w, round(im.height * w / im.width)), Image.LANCZOS)


def sharp(src, n, theme):
    """The 100 % shot, or the 200 % one when the 100 % is narrower than a card: a small
    picture is never scaled up."""
    one = Image.open(os.path.join(src, f"{n}-{theme}-100.png")).convert("RGB")
    if one.width < 640:
        one = Image.open(os.path.join(src, f"{n}-{theme}-200.png")).convert("RGB")
    return one


def main(src, es=False, names=None):
    names = [n for n in (names or NAMES) if os.path.exists(os.path.join(src, f"{n}-slate-200.png")) or print(n, "skipped: no shots")]
    os.makedirs(WEB, exist_ok=True)
    if es:
        # The Spanish page's pictures only: the README is in English.
        for n in names:
            for theme, tag in (("slate", "dark"), ("paper", "light")):
                big = Image.open(os.path.join(src, f"{n}-{theme}-200.png")).convert("RGB")
                fit(big, 1800).save(os.path.join(WEB, f"{n}-{tag}-es.webp"), "WEBP", quality=82, method=6)
            one = sharp(src, n, "slate")
            fit(one, 640).save(os.path.join(WEB, f"{n}-thumb-es.webp"), "WEBP", quality=80, method=6)
            print(n, flush=True)
        return
    os.makedirs(os.path.join(DOC, "thumbs"), exist_ok=True)
    for n in names:
        for theme, tag in (("slate", "dark"), ("paper", "light")):
            big = Image.open(os.path.join(src, f"{n}-{theme}-200.png")).convert("RGB")
            fit(big, 1800).save(os.path.join(WEB, f"{n}-{tag}.webp"), "WEBP", quality=82, method=6)
            one = sharp(src, n, theme)
            if tag == "dark":
                fit(one, 640).save(os.path.join(WEB, f"{n}-thumb.webp"), "WEBP", quality=80, method=6)
                fit(one, 480).save(os.path.join(DOC, "thumbs", f"{n}.jpg"), "JPEG", quality=86,
                                   optimize=True, progressive=True)
            one.save(os.path.join(DOC, f"{n}-{tag}.png"), optimize=True)
        print(n, flush=True)
    if shutil.which("oxipng"):
        pngs = [os.path.join(DOC, f) for f in os.listdir(DOC) if f.endswith(".png")]
        subprocess.run(["oxipng", "-o", "4", "--strip", "safe", "-q", *pngs], check=False)


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if a != "--es"]
    # Names after the folder make only those units' pictures (`<shots> delay`).
    main(args[0] if args else os.path.join(ROOT, "target", "shots", "skins"), "--es" in sys.argv,
         args[1:] or None)
