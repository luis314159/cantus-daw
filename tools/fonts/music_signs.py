"""Round 51 (`w-editors`): the music signs every note name needs — ♭ ♮ ♯ — as tiny fonts.

None of the interface's faces (IBM Plex, Barlow, Sofia Sans) has them, so a name drawn
«C♯4» showed a missing-glyph box. This subsets **Noto Music** (SIL Open Font License 1.1,
© 2022 The Noto Project Authors, no Reserved Font Name: a modified version may keep its
name) to those three characters, and places them as letters; the kit puts one of the files in
every font chain before the emoji fallback (`design::font_definitions`).

    python tools/fonts/music_signs.py <NotoMusic-Regular.ttf> [<out folder>]

The source is Google Fonts' `ofl/notomusic/NotoMusic-Regular.ttf` (version 2.004), or a file
this script wrote before: the signs are placed by their ink, so placing them again moves
nothing by more than a unit of 1000. The output defaults to `crates/cantus-ui/assets/fonts/`; the licence is
`LICENSE-OFL-Noto-Music.txt` there (the source's `OFL.txt`).

**One file for each family of faces, with that family's own ascent and descent.** egui does
not align a fallback face by its baseline: it centres the fallback's row (ascent − descent)
on the main face's row (epaint's `galley_from_rows`). Noto Music's row is 1.787 em with its
baseline 1.389 em down, the faces' 1.2 to 1.3 em, so a sharp hung under the line. With equal
metrics the two rows are one and the baselines meet, to the pixel at every size and scale: a
correction in `FontTweak` could only do it to the nearest pixel, since epaint rounds the row's
place before it adds the offset.

**The signs' places**, for a face whose capitals and figures stand `cap` em high (0.70):

- ♯ and ♮: 0.76 em tall (0.76 / 0.70 of `cap`), centred on the figures' middle, `cap` / 2;
- ♭: its bowl on the baseline, its stem to 0.75 em (0.75 / 0.70 of `cap`);
- drawn wider than Noto's at that height, ♯ and ♮ by 1.3 and ♭ by 1.18: made for a staff,
  a sharp's two stems stood 0.1 em apart and ran into one blur at 11 to 12 px;
- 0.05 em of air at each side, so they touch neither the letter nor the figure; 0.07 before
  ♮, whose left stem stands as tall as the letter, where an italic F leans over it.

The output is deterministic for the same source and fontTools version.
"""
import sys
from io import BytesIO
from pathlib import Path

from fontTools import subset
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

FLAT, NATURAL, SHARP = 0x266D, 0x266E, 0x266F
SIGNS = [FLAT, NATURAL, SHARP]
FONTS = Path(__file__).resolve().parents[2] / "crates/cantus-ui/assets/fonts"

# The file written, and the face whose metrics and capitals it takes (every file of a family
# has the same).
FAMILIES = [
    ("NotoMusic-Signs.ttf", "IBMPlexSans-Regular.ttf"),
    ("NotoMusic-Signs-Barlow.ttf", "BarlowSemiCondensed-Regular.ttf"),
    ("NotoMusic-Signs-Sofia.ttf", "SofiaSansSemiCondensed-Medium.ttf"),
]

CAP = 0.70  # the capitals the sizes below are given for
# Each sign's ink, in em: its width and its height.
INK = {FLAT: (0.262, 0.75), NATURAL: (0.246, 0.76), SHARP: (0.294, 0.76)}
AIR = 0.05
BEFORE = {FLAT: AIR, NATURAL: 0.07, SHARP: AIR}  # the air at its left

# Says in the file itself that it is a modified version.
VERSION = "Version 2.004; three signs, placed as letters by Cantus's tools/fonts/music_signs.py"


def ink(font, char):
    glyphs = font.getGlyphSet()
    pen = BoundsPen(glyphs)
    glyphs[font.getBestCmap()[char]].draw(pen)
    return pen.bounds


def metrics(face):
    """The face's ascent, descent (negative) and capitals, in em, as skrifa reads them."""
    font = TTFont(FONTS / face)
    em, os2, hhea = font["head"].unitsPerEm, font["OS/2"], font["hhea"]
    typo = os2.fsSelection & (1 << 7)  # USE_TYPO_METRICS
    up, down, gap = (
        (os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap)
        if typo
        else (hhea.ascent, hhea.descent, hhea.lineGap)
    )
    assert gap == 0, f"{face}: a line gap, which epaint adds to the row"
    return up / em, down / em, ink(font, ord("H"))[3] / em


def place(font, char, cap):
    """The sign's outline sized and moved to its place, `BEFORE` and `AIR` at its sides."""
    em = font["head"].unitsPerEm
    name = font.getBestCmap()[char]
    x0, y0, x1, y1 = ink(font, char)
    wide, tall = (v * cap / CAP * em for v in INK[char])
    kx, ky = wide / (x1 - x0), tall / (y1 - y0)
    foot = 0 if char == FLAT else cap * em / 2 - tall / 2
    pen = TTGlyphPen(None)
    move = (kx, 0, 0, ky, BEFORE[char] * em - kx * x0, foot - ky * y0)
    font.getGlyphSet()[name].draw(TransformPen(pen, move))
    glyph = pen.glyph()
    glyph.recalcBounds(font["glyf"])
    font["glyf"][name] = glyph
    font["hmtx"][name] = (round(wide + (BEFORE[char] + AIR) * em), glyph.xMin)


def build(src, out, face):
    font = TTFont(src, recalcTimestamp=False)
    opts = subset.Options()
    opts.hinting = False
    opts.layout_features = []
    opts.name_IDs = ["*"]
    opts.name_languages = ["*"]
    opts.notdef_outline = True
    opts.glyph_names = False
    opts.drop_tables += ["GPOS", "GSUB", "GDEF"]
    sub = subset.Subsetter(opts)
    sub.populate(unicodes=SIGNS)
    sub.subset(font)
    cmap = font.getBestCmap()
    missing = [hex(c) for c in SIGNS if c not in cmap]
    assert not missing, f"the source lacks {missing}"
    extra = sorted(set(cmap) - set(SIGNS))
    assert not extra, f"more than the signs: {extra}"
    up, down, cap = metrics(face)
    for char in SIGNS:
        place(font, char, cap)
    em, os2, hhea = font["head"].unitsPerEm, font["OS/2"], font["hhea"]
    up, down = round(up * em), round(down * em)
    hhea.ascent, hhea.descent, hhea.lineGap = up, down, 0
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = up, down, 0
    os2.usWinAscent, os2.usWinDescent = up, -down
    for rec in font["name"].names:
        if rec.nameID == 5:
            rec.string = VERSION
    font.save(out)
    print(f"wrote {out} ({out.stat().st_size} bytes), {face}'s {up} / {down}, capitals {cap}")


def main():
    src = Path(sys.argv[1]).read_bytes()  # whole first: it may be one of the outputs
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else FONTS
    for name, face in FAMILIES:
        build(BytesIO(src), out / name, face)


if __name__ == "__main__":
    main()
