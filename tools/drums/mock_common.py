"""Round 46, `drum-song`: the shared parts of the drum mock-ups (`mock_grouped_rows.py`,
`mock_song_blocks.py`) — the two themes' colours (sampled from the real 125 % shots in
`docs/round45/fix-ui/views-drums-start-*-125.png`), the interface's font, and the roll's
pieces drawn as the app draws them (light pad keys, alternating lanes, brown notes).

Not run on its own. Everything is drawn natively at the scale `S` (1.25: the owner's 125 %),
never magnified from a smaller picture.
"""
import os

from PIL import ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "assets", "fonts")
S = 1.25

THEMES = {
    "night": dict(
        sheet=(19, 22, 28), chrome=(46, 56, 71), chrome_hi=(56, 67, 84), btn=(30, 36, 47),
        lane_a=(24, 32, 44), lane_b=(30, 39, 54), beat=(39, 49, 65), bar=(53, 64, 81),
        sixteenth=(33, 42, 57), key_top=(233, 236, 240), key_bot=(196, 204, 215),
        key_text=(28, 34, 45), key_dim=(92, 102, 118), key_edge=(120, 130, 146),
        note=(162, 109, 57), note_hi=(195, 160, 126), note_lo=(118, 78, 40),
        note_text=(255, 244, 230), note_hollow=(52, 44, 40),
        text=(214, 221, 231), dim=(140, 151, 168), faint=(98, 108, 124), accent=(126, 162, 246),
        accent_tint=(44, 58, 92), head_lane=(36, 45, 60), sep=(10, 12, 16),
        good=(120, 200, 140), warn=(236, 180, 90), shadow=(8, 10, 14),
        sect=(38, 47, 62), block=(64, 84, 128), block_edge=(110, 140, 210),
        block_text=(232, 238, 248), clip=(98, 66, 46), clip_note=(228, 172, 112),
        edited=(236, 180, 90), clip_head=(72, 50, 36), clip_edge=(140, 96, 60),
        clip_text=(240, 222, 204), clip_ghost=(170, 124, 84), blk=(62, 54, 50),
        blk_edge=(150, 104, 64), blk_text=(234, 226, 216), blk_dim=(172, 162, 150),
    ),
    "paper": dict(
        sheet=(246, 247, 251), chrome=(219, 226, 247), chrome_hi=(206, 215, 243),
        btn=(200, 209, 239), lane_a=(241, 244, 253), lane_b=(234, 239, 251),
        beat=(222, 229, 249), bar=(188, 200, 238), sixteenth=(230, 235, 250),
        key_top=(252, 252, 252), key_bot=(232, 232, 234), key_text=(30, 36, 50),
        key_dim=(110, 118, 140), key_edge=(170, 178, 200),
        note=(110, 79, 49), note_hi=(150, 112, 74), note_lo=(80, 56, 32),
        note_text=(255, 246, 234), note_hollow=(236, 226, 214),
        text=(32, 40, 66), dim=(96, 106, 136), faint=(150, 158, 182), accent=(36, 67, 168),
        accent_tint=(208, 218, 248), head_lane=(226, 232, 250), sep=(176, 188, 226),
        good=(30, 130, 70), warn=(176, 104, 10), shadow=(200, 206, 224),
        sect=(226, 232, 250), block=(206, 218, 250), block_edge=(70, 100, 190),
        block_text=(26, 40, 90), clip=(222, 198, 174), clip_note=(110, 79, 49),
        edited=(176, 104, 10), clip_head=(198, 166, 136), clip_edge=(150, 112, 74),
        clip_text=(70, 46, 24), clip_ghost=(160, 124, 90), blk=(244, 233, 220),
        blk_edge=(176, 136, 96), blk_text=(60, 40, 20), blk_dim=(120, 96, 72),
    ),
}


def px(v):
    """Logical points to pixels at 125 %."""
    return int(round(v * S))


_fonts = {}


def font(size, weight="Regular"):
    key = (size, weight)
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(
            os.path.join(FONTS, f"BarlowSemiCondensed-{weight}.ttf"), px(size)
        )
    return _fonts[key]


def text_w(d, s, f):
    return d.textlength(s, font=f)


def ellipsize(d, s, f, w):
    """`s` cut with an ellipsis in the middle to fit `w` px, as the roll does today."""
    if text_w(d, s, f) <= w:
        return s
    for n in range(len(s) - 1, 2, -1):
        head = s[: (n + 1) // 2]
        tail = s[len(s) - n // 2:]
        t = head.rstrip() + "…" + tail.lstrip()
        if text_w(d, t, f) <= w:
            return t
    return s[:2] + "…"


def vtext(d, x, y, h, s, f, fill):
    """Text with its middle on the middle of a row `y .. y+h`."""
    asc, desc = f.getmetrics()
    d.text((x, y + (h - (asc + desc)) / 2 + px(0.5)), s, font=f, fill=fill)


def gradient_box(img, box, top, bot, radius):
    """A pad key: a vertical gradient with rounded corners (the kit's light keys)."""
    x0, y0, x1, y1 = [int(v) for v in box]
    h = max(1, y1 - y0)
    d = ImageDraw.Draw(img)
    for i in range(h):
        t = i / max(1, h - 1)
        c = tuple(int(round(a + (b - a) * t)) for a, b in zip(top, bot))
        d.line((x0, y0 + i, x1, y0 + i), fill=c)
    # round the corners by painting the background's colour is left to the caller's
    # rounded outline; a 1 px outline keeps the key's edge.
    return d


def chevron(d, x, y, size, open_, fill):
    """The fold mark: ▸ folded, ▾ unfolded, drawn as a thin chevron."""
    s = size
    if open_:
        pts = [(x, y + s * 0.3), (x + s / 2, y + s * 0.8), (x + s, y + s * 0.3)]
    else:
        pts = [(x + s * 0.3, y), (x + s * 0.8, y + s / 2), (x + s * 0.3, y + s)]
    d.line(pts, fill=fill, width=max(2, px(1.4)), joint="curve")


def caption(d, x, y, title, sub, th, w=None):
    d.text((x, y), title, font=font(15, "SemiBold"), fill=th["text"])
    if sub:
        d.text((x, y + px(20)), sub, font=font(12), fill=th["dim"])


def word_button(d, x, y, label, th, lit=False, led=None, w=None, h=22):
    """A toolbar word (the kit's `bar.word` / `bar.led`), returning its right edge."""
    f = font(12)
    drop = label.endswith("▾")
    label = label.rstrip("▾ ")
    tw = text_w(d, label, f)
    pad = px(8)
    ledw = px(10) if led is not None else 0
    w = w or tw + 2 * pad + ledw + (px(14) if drop else 0)
    box = (x, y, x + w, y + px(h))
    d.rounded_rectangle(box, radius=px(3), fill=th["accent_tint"] if lit else th["btn"])
    if drop:
        cx = x + w - pad - px(7)
        chevron(d, cx, y + (px(h) - px(7)) / 2, px(7), True, th["dim"])
    if led is not None:
        cy = y + px(h) / 2
        r = px(2.2)
        d.ellipse((x + pad - r + px(1), cy - r, x + pad + r + px(1), cy + r),
                  fill=th["accent"] if led else th["faint"])
    vtext(d, x + pad + ledw, y, px(h), label, f, th["text"])
    return x + w
