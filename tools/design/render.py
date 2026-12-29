"""Render a face mock-up SVG to PNG with the app's own IBM Plex fonts, through headless Edge.

python render.py <in.svg> <out.png> [scale]
"""
import pathlib
import re
import subprocess
import sys
import tempfile

FONTS = pathlib.Path(__file__).resolve().parents[2] / "crates" / "cantus-ui" / "assets" / "fonts"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
WEIGHTS = {"ExtraLight": 200, "Light": 300, "Regular": 400, "Medium": 500, "SemiBold": 600}


def faces() -> str:
    css = []
    for f in sorted(FONTS.glob("IBMPlex*.ttf")):
        family, _, style = f.stem.partition("-")
        name = {
            "IBMPlexSans": "IBM Plex Sans",
            "IBMPlexMono": "IBM Plex Mono",
            "IBMPlexSansCondensed": "IBM Plex Sans Condensed",
        }.get(family)
        if not name:
            continue
        italic = "italic" if style.endswith("Italic") else "normal"
        style = style.removesuffix("Italic") or "Regular"
        css.append(
            f"@font-face{{font-family:'{name}';src:url('{f.as_uri()}');"
            f"font-weight:{WEIGHTS.get(style, 400)};font-style:{italic}}}"
        )
    # the music signs, as `design::MUSIC_SIGNS` puts them after every face of the app
    css.append(f"@font-face{{font-family:'Cantus Signs';src:url('{(FONTS / 'NotoMusic-Signs.ttf').as_uri()}')}}")
    return "".join(css)


def main() -> None:
    src = pathlib.Path(sys.argv[1]).resolve()
    out = pathlib.Path(sys.argv[2]).resolve()
    scale = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
    svg = src.read_text(encoding="utf-8")
    svg = re.sub(r"^\s*<\?xml[^>]*\?>", "", svg)
    head = re.search(r"<svg[^>]*>", svg).group(0)
    w = int(float(re.search(r'\swidth="([\d.]+)', head).group(1)))
    h = int(float(re.search(r'\sheight="([\d.]+)', head).group(1)))
    with tempfile.TemporaryDirectory() as tmp:
        page = pathlib.Path(tmp) / "page.html"
        page.write_text(
            f"<!doctype html><meta charset=utf-8><style>{faces()}"
            f"html,body{{margin:0;padding:0;overflow:hidden}}svg{{display:block}}</style>{svg}",
            encoding="utf-8",
        )
        subprocess.run(
            [
                EDGE, "--headless=new", "--disable-gpu", "--disable-lcd-text", "--hide-scrollbars",
                "--allow-file-access-from-files", "--virtual-time-budget=3000",
                f"--user-data-dir={tmp}\\profile", f"--force-device-scale-factor={scale}",
                f"--window-size={w},{h}", f"--screenshot={out}", page.as_uri(),
            ],
            check=True, capture_output=True, timeout=90,
        )
    print(f"{out} ({w}x{h} @{scale})")


main()
