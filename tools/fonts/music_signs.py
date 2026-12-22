"""Round 51 (`w-editors`): the music signs every note name needs — ♭ ♮ ♯ — as a tiny font.

None of the interface's faces (IBM Plex, Barlow, Sofia Sans) has them, so a name drawn
«C♯4» showed a missing-glyph box. This subsets **Noto Music** (SIL Open Font License 1.1,
© 2022 The Noto Project Authors, no Reserved Font Name) to those three characters and
nothing else; the kit puts it in every font chain before the emoji fallback
(`design::font_definitions`).

    python tools/fonts/music_signs.py <NotoMusic-Regular.ttf> [<out.ttf>]

The source is Google Fonts' `ofl/notomusic/NotoMusic-Regular.ttf` (version 2.004). The
output defaults to `crates/cantus-ui/assets/fonts/NotoMusic-Signs.ttf`; its licence is
`crates/cantus-ui/assets/fonts/LICENSE-OFL-Noto-Music.txt` (the source's `OFL.txt`).
"""
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

SIGNS = [0x266D, 0x266E, 0x266F]  # ♭ ♮ ♯
ROOT = Path(__file__).resolve().parents[2]


def main():
    src = Path(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "crates/cantus-ui/assets/fonts/NotoMusic-Signs.ttf"
    font = TTFont(src)
    opts = subset.Options()
    opts.hinting = False
    opts.layout_features = []
    opts.name_IDs = ["*"]
    opts.name_languages = ["*"]
    opts.notdef_outline = True
    opts.glyph_names = False
    sub = subset.Subsetter(opts)
    sub.populate(unicodes=SIGNS)
    sub.subset(font)
    cmap = font.getBestCmap()
    missing = [hex(c) for c in SIGNS if c not in cmap]
    assert not missing, f"the source lacks {missing}"
    extra = sorted(set(cmap) - set(SIGNS))
    assert not extra, f"more than the signs: {extra}"
    font.save(out)
    print(f"wrote {out} ({out.stat().st_size} bytes): {[hex(c) for c in SIGNS]}")


if __name__ == "__main__":
    main()
