"""The cover's pictures (`web/assets/cover/`), in one language.

    python web/tools/cover_pictures.py <faces> <themes> [--es]     # needs Pillow

<faces>   a folder with one PNG per unit on the cover, `<unit>.png` (`shoot_skins` or
          `shoot_polish` at 200 %, the window alone);
<themes>  a folder with the whole program in each new theme, `<theme>.png`, 1920 px wide.

Writes `<unit>.webp` (at most 1560 px), `<unit>-thumb.webp` (300 px) and `theme-<theme>.webp`
(1440 x 789), with `-es` before the extension for the Spanish program. The units and themes are
`src/cover.rs`'s.
"""
import os
import sys

from PIL import Image

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "cover"))
FACES = "arca chorda cedo caelum tympanum vetus vinculum arcus".split()
THEMES = "aurora vitral obsidiana talavera neon".split()


def save(im, w, name, q):
    if im.width > w:
        im = im.resize((w, round(im.height * w / im.width)), Image.LANCZOS)
    im.save(os.path.join(OUT, name), "WEBP", quality=q, method=6)


def main(faces, themes, tag):
    os.makedirs(OUT, exist_ok=True)
    for n in FACES:
        im = Image.open(os.path.join(faces, n + ".png")).convert("RGB")
        save(im, 1560, f"{n}{tag}.webp", 82)
        save(im, 300, f"{n}-thumb{tag}.webp", 78)
    for n in THEMES:
        im = Image.open(os.path.join(themes, n + ".png")).convert("RGB")
        save(im.crop((0, 0, im.width, round(im.width * 789 / 1440))), 1440, f"theme-{n}{tag}.webp", 82)


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if a != "--es"]
    if len(args) != 2:
        sys.exit(__doc__)
    main(args[0], args[1], "-es" if "--es" in sys.argv else "")
