"""Round 46, `drum-song`: the arrangement drawn for the song-blocks mock-up — the ruler, the
sections lane (ADR 0113), a drum track's part laid from blocks as linked clips (ADR 0037)
with fills at the phrases' ends and one clip edited by hand, and two more tracks for
context. Not run on its own: `mock_song_blocks.py` composes the sheet.
"""
from PIL import ImageDraw

from mock_common import px, font, text_w, ellipsize, vtext, chevron

HEAD_W, RULER_H, SECT_H, LANE_H, TRACK_H = 196, 22, 24, 40, 54
# (name, first bar from 0, bars)
SECTIONS = [("Intro", 0, 4), ("Verso", 4, 8), ("Estribillo", 12, 8), ("Verso", 20, 8),
            ("Estribillo", 28, 8), ("Final", 36, 4)]
# A block per section: groove, vary (−2 … +2), fill every (0 off, 4, 8), crash after a fill.
BLOCKS = [
    dict(groove="Rock 8 · charles", vary=-1, fill=0, crash=False),
    dict(groove="Rock 8 básico", vary=0, fill=4, crash=False),
    dict(groove="Rock 8 abierto", vary=1, fill=8, crash=True),
    dict(groove="Rock 8 básico", vary=0, fill=4, crash=False),
    dict(groove="Rock 8 abierto", vary=1, fill=8, crash=True, edited_bar=30),
    dict(groove="Rock 8 · final", vary=0, fill=0, crash=False),
]
BARS = 40


def vary_word(v):
    if v == 0:
        return "Variar 0"
    return f"Variar {'+' if v > 0 else '−'}{abs(v)}"


def block_words(b):
    w = [vary_word(b["vary"])]
    w.append(f"Relleno cada {b['fill']}" if b["fill"] else "Sin relleno")
    if b["crash"]:
        w.append("Crash")
    return " · ".join(w)


def lay(start, bars, fill_every, edited_bar=None):
    """The clips a block lays: the groove's two bars as linked copies, cut at each phrase's
    last bar, where a one-bar fill goes."""
    out = []
    b = start
    end = start + bars
    while b < end:
        rel = b - start
        if fill_every and (rel + 1) % fill_every == 0:
            out.append(dict(start=b, len=1, kind="fill"))
            b += 1
            continue
        n = 2
        if fill_every:
            to_fill = fill_every - 1 - rel % fill_every
            n = min(n, to_fill)
        n = max(1, min(n, end - b))
        out.append(dict(start=b, len=n, kind="groove", edited=edited_bar is not None and b <= edited_bar < b + n))
        b += n
    return out


def bar_x(gx, bw, bar):
    return gx + bar * bw


def draw_ruler(d, x, y, w, gx, bw, th):
    d.rectangle((x, y, x + w, y + px(RULER_H)), fill=th["chrome"])
    for bar in range(BARS + 1):
        bx = bar_x(gx, bw, bar)
        if bar % 4 == 0:
            d.line((bx, y + px(5), bx, y + px(RULER_H)), fill=th["text"], width=1)
            if bar < BARS:
                d.text((bx + px(3), y + px(4)), str(bar + 1), font=font(11, "SemiBold"), fill=th["text"])
        else:
            d.line((bx, y + px(14), bx, y + px(RULER_H)), fill=th["faint"], width=1)


def draw_sections(d, x, y, w, gx, bw, th):
    d.rectangle((x, y, x + w, y + px(SECT_H)), fill=th["sect"])
    d.text((x + px(10), y + px(5)), "Secciones", font=font(12), fill=th["dim"])
    for name, s, n in SECTIONS:
        sx = bar_x(gx, bw, s)
        d.line((sx, y, sx, y + px(SECT_H)), fill=th["bar"], width=max(1, px(1.2)))
        d.text((sx + px(6), y + px(5)), name, font=font(12, "SemiBold"), fill=th["text"])
        tw = text_w(d, name, font(12, "SemiBold"))
        d.text((sx + px(12) + tw, y + px(6)), f"{n} compases", font=font(11), fill=th["dim"])


def head(d, x, y, w, h, th, num, name, sub, colour):
    d.rectangle((x, y, x + w, y + h - 1), fill=th["chrome"])
    d.rectangle((x, y, x + px(4), y + h - 1), fill=colour)
    d.text((x + px(12), y + px(8)), str(num), font=font(12), fill=th["dim"])
    d.text((x + px(28), y + px(7)), name, font=font(14, "SemiBold"), fill=th["text"])
    d.text((x + px(28), y + px(27)), sub, font=font(11.5), fill=th["dim"])
    for i, c in enumerate("MS"):
        d.text((x + w - px(52) + i * px(16), y + px(8)), c, font=font(12, "SemiBold"), fill=th["dim"])
    d.line((x, y + h - 1, x + w, y + h - 1), fill=th["sep"])


def canvas_lane(d, gx, y, x1, h, th, bw, shade):
    d.rectangle((gx, y, x1, y + h - 1), fill=shade)
    for bar in range(1, BARS):
        bx = bar_x(gx, bw, bar)
        d.line((bx, y, bx, y + h - 1), fill=th["bar"] if bar % 4 == 0 else th["beat"])


def drum_ticks(d, x0, y0, x1, y1, bars, bw, kind, vary, th):
    """A drum clip's notes as the arrangement draws MIDI: short dashes on three bands
    (hats, snare, kick) or a fill's falling toms."""
    c = th["clip_note"]
    hgt = y1 - y0
    for b in range(bars):
        bx = x0 + b * bw
        if kind == "fill":
            for i in range(8):
                yy = y0 + hgt * (0.2 + 0.07 * i)
                xx = bx + bw * (i / 8)
                d.line((xx + 1, yy, xx + bw / 10, yy), fill=c, width=max(2, px(1.6)))
            continue
        hats = 4 if vary < 0 else 8 if vary == 0 else 16
        for i in range(hats):
            xx = bx + bw * i / hats
            d.line((xx + 1, y0 + hgt * 0.22, xx + max(2, bw / 22), y0 + hgt * 0.22), fill=c, width=max(2, px(1.4)))
        for i in (1, 3):
            xx = bx + bw * i / 4
            d.line((xx + 1, y0 + hgt * 0.5, xx + bw / 12, y0 + hgt * 0.5), fill=c, width=max(2, px(1.8)))
        if vary > 0:
            for i in (3, 9, 13):
                xx = bx + bw * i / 16
                d.line((xx + 1, y0 + hgt * 0.56, xx + bw / 24, y0 + hgt * 0.56), fill=th["clip_ghost"], width=max(1, px(1.2)))
        kicks = (0, 2) if vary < 0 else (0, 1.5, 2) if vary == 0 else (0, 1.5, 2, 3.5)
        for i in kicks:
            xx = bx + bw * i / 4
            d.line((xx + 1, y0 + hgt * 0.8, xx + bw / 12, y0 + hgt * 0.8), fill=c, width=max(2, px(1.8)))


def link_mark(d, x, y, th):
    """The linked clips' mark (ADR 0037): two links of a chain."""
    w, h = px(7), px(5)
    d.rounded_rectangle((x, y, x + w, y + h), radius=px(2), outline=th["clip_note"], width=max(1, px(1.1)))
    d.rounded_rectangle((x + px(4), y + px(2), x + px(4) + w, y + px(2) + h), radius=px(2),
                        outline=th["clip_note"], width=max(1, px(1.1)))


def draw_clip(d, x0, y0, x1, y1, bw, clip, block, th):
    edited = clip.get("edited")
    d.rounded_rectangle((x0 + 1, y0 + px(2), x1 - 1, y1 - px(2)), radius=px(3), fill=th["clip"],
                        outline=th["edited"] if edited else th["clip_edge"], width=max(1, px(1.6) if edited else 1))
    d.rectangle((x0 + 2, y0 + px(3), x1 - 2, y0 + px(15)), fill=th["clip_head"])
    name = "Relleno" if clip["kind"] == "fill" else block["groove"].split(" · ")[0]
    f = font(10.5, "SemiBold")
    if edited:
        name = "a mano"
    lab = ellipsize(d, name, f, x1 - x0 - px(8 if edited else 22))
    d.text((x0 + px(5), y0 + px(3)), lab, font=f, fill=th["edited"] if edited else th["clip_text"])
    if clip["kind"] == "groove" and not edited and x1 - x0 > px(40):
        link_mark(d, x1 - px(16), y0 + px(6), th)
    drum_ticks(d, x0 + px(2), y0 + px(17), x1 - px(2), y1 - px(4), clip["len"], bw,
               clip["kind"], block["vary"] + (1 if edited else 0), th)


def draw_block(d, x0, y, x1, block, th, selected=False):
    h = px(LANE_H)
    box = (x0 + px(2), y + px(4), x1 - px(2), y + h - px(4))
    d.rounded_rectangle(box, radius=px(4), fill=th["blk"], outline=th["accent"] if selected else th["blk_edge"],
                        width=max(2, px(1.6)) if selected else 1)
    f1, f2 = font(12, "SemiBold"), font(10.5)
    room = x1 - x0 - px(16)
    d.text((x0 + px(9), y + px(7)), ellipsize(d, block["groove"], f1, room), font=f1, fill=th["blk_text"])
    d.text((x0 + px(9), y + px(22)), ellipsize(d, block_words(block), f2, room), font=f2, fill=th["blk_dim"])
    if block.get("edited_bar") is not None:
        r = px(3.5)
        cx, cy = x1 - px(12), y + px(12)
        d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=th["edited"])
