"""Round 46, `drum-song`: one drum-grid panel of the grouped-rows mock-up, and the three
ways a stroke can read on a folded piece's row:

- **A, a mark** — the main stroke plain; every other stroke its short mark in the note
  («Ar» golpe de aro, «F» flam, «Ab» abierto), the marks the row uses listed on its key.
- **B, a shade** — the main stroke solid; the others hollow, lighter, striped or half full,
  their swatches on the key.
- **C, the score's mark** — drum notation's signs on the note (an open hi-hat's «o», a rim
  shot's slash, a flam's grace note, a cross stick's circled ×, a bell's diamond).

Not run on its own: `mock_grouped_rows.py` composes the sheet.
"""
from PIL import Image, ImageDraw

import mock_grid as G
from mock_common import px, font, text_w, ellipsize, vtext


def stroke_of(pid, key):
    strokes = G.piece(pid)[3]
    for i, (sid, k) in enumerate(strokes):
        if k == key:
            return i, sid
    return 0, None


def notes_on(row):
    out = []
    for pid, sid, step in G.GROOVE:
        k = G.key_of(pid, sid)
        if k in row["keys"]:
            out.append((pid, sid, step))
    return out


def mark_a(d, box, sid, th, lang):
    m = G.LETTER[lang].get(sid)
    if not m:
        return
    f = font(10.5, "SemiBold")
    w = text_w(d, m, f)
    cx = (box[0] + box[2]) / 2
    vtext(d, cx - w / 2 + px(0.5), box[1], box[3] - box[1], m, f, th["note_text"])


def mark_b(img, d, box, idx, th):
    """Stroke `idx` (1 …) of its piece as a shade of the note."""
    x0, y0, x1, y1 = box
    if idx == 1:  # hollow
        d.rounded_rectangle(box, radius=px(2), fill=th["note_hollow"], outline=th["note"],
                            width=max(2, px(1.6)))
    elif idx == 2:  # lighter
        light = tuple(int(a * 0.5 + 255 * 0.5) for a in th["note"])
        d.rounded_rectangle(box, radius=px(2), fill=light, outline=th["note_lo"])
    elif idx == 3:  # striped, the stripes kept inside the note
        w, h = int(x1 - x0) + 1, int(y1 - y0) + 1
        tile = Image.new("RGB", (w, h), th["note_hollow"])
        td = ImageDraw.Draw(tile)
        for k in range(-h, w, px(5)):
            td.line((k, h, k + h, 0), fill=th["note"], width=max(1, px(1.4)))
        d._image.paste(tile, (int(x0), int(y0)))
        d.rounded_rectangle(box, radius=px(2), outline=th["note"], width=max(1, px(1.2)))
    else:  # half full
        d.rounded_rectangle(box, radius=px(2), fill=th["note_hollow"], outline=th["note"])
        d.rectangle((x0 + 1, (y0 + y1) / 2, x1 - 1, y1 - 1), fill=th["note"])


def mark_c(d, box, sid, th):
    x0, y0, x1, y1 = box
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    c = th["note_text"]
    w2 = max(2, px(1.4))
    r = px(4)
    if sid == "open":
        d.ellipse((cx - r, cy - r, cx + r, cy + r), outline=c, width=w2)
    elif sid == "pedal":
        d.line((cx - r, cy - r, cx + r, cy + r), fill=c, width=w2)
        d.line((cx - r, cy + r, cx + r, cy - r), fill=c, width=w2)
        d.line((cx - r - px(1), cy + r + px(3), cx + r + px(1), cy + r + px(3)), fill=c, width=w2)
    elif sid == "rimshot":
        d.ellipse((cx - r, cy - r, cx + r, cy + r), outline=c, width=w2)
        d.line((cx - r - px(1), cy + r + px(1), cx + r + px(1), cy - r - px(1)), fill=c, width=w2)
    elif sid == "sidestick":
        d.ellipse((cx - r - px(1), cy - r - px(1), cx + r + px(1), cy + r + px(1)), outline=c, width=w2)
        q = r * 0.6
        d.line((cx - q, cy - q, cx + q, cy + q), fill=c, width=w2)
        d.line((cx - q, cy + q, cx + q, cy - q), fill=c, width=w2)
    elif sid in ("flam", "drag"):
        n = 1 if sid == "flam" else 2
        for i in range(n):
            gx = x0 + px(3) + i * px(5)
            d.ellipse((gx, cy, gx + px(4), cy + px(3)), fill=c)
            d.line((gx + px(4), cy + px(1), gx + px(4), cy - px(6)), fill=c, width=1)
        d.line((x0 + px(2), cy + px(2), x0 + px(8) + (n - 1) * px(5), cy - px(5)), fill=c, width=1)
    elif sid in ("buzz", "roll"):
        for i in range(3 if sid == "roll" else 1):
            yy = cy - px(4) + i * px(4)
            d.line((cx - r, yy + px(2), cx + r, yy - px(1)), fill=c, width=w2)
    elif sid == "bell":
        d.polygon([(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)], outline=c, width=w2)
    elif sid == "center2":
        d.line([(cx - r, cy + px(2)), (cx, cy - px(3)), (cx + r, cy + px(2))], fill=c, width=w2)


def key_legend(d, row, x_right, y, h, th, lang, variant):
    """What a folded row's key says about the strokes on it (right-aligned, small)."""
    used = []
    for pid, sid, _ in notes_on(row):
        if sid not in used:
            used.append(sid)
    main = G.piece(row["pid"])[3][0][0]
    others = [s for s in G.piece(row["pid"])[3] if s[0] in used and s[0] != main]
    xr = x_right
    for sid, _ in reversed(others):
        if variant == "A":
            m = G.LETTER[lang][sid]
            f = font(10, "SemiBold")
            w = text_w(d, m, f) + px(6)
            d.rounded_rectangle((xr - w, y + px(6), xr, y + h - px(6)), radius=px(2), fill=th["note"])
            vtext(d, xr - w + px(3), y, h, m, f, th["note_text"])
        else:
            w = px(12)
            box = (xr - w, y + px(7), xr, y + h - px(7))
            if variant == "B":
                idx = [s for s, _ in G.piece(row["pid"])[3]].index(sid)
                mark_b(None, d, box, idx, th)
            else:
                d.rounded_rectangle(box, radius=px(2), fill=th["note"])
                mark_c(d, box, sid, th)
        xr -= w + px(3)
    return xr


def draw_panel(img, x, y, th, lang, rows, grouped, variant="A", brush=None, hint=None):
    d = ImageDraw.Draw(img)
    w, h = G.panel_size(rows)
    d.rectangle((x, y, x + w, y + h), fill=th["chrome"])
    G.draw_toolbar(d, x, y, w, th, lang, grouped, brush)
    G.draw_ruler(d, x, y + px(G.TOOL_H), th)
    gx = x + px(G.KEYS_W)
    ry = y + px(G.TOOL_H + G.RULER_H)
    lane = 0
    prev_pid = None
    for r in rows:
        rh = px(G.HEAD_H) if r["kind"] == "head" else px(G.ROW_H)
        if grouped and prev_pid is not None and r["pid"] != prev_pid:
            d.line((x, ry, gx + px(32 * G.STEP_W), ry), fill=th["sep"], width=max(1, px(1.2)))
        shade = th["lane_a"] if lane % 2 == 0 else th["lane_b"]
        G.draw_lanes(d, gx, ry, rh, th, shade, head=r["kind"] == "head")
        if r["kind"] != "head":
            lane += 1
        tx, f = G.draw_key(img, d, x, ry, px(G.KEYS_W), rh, r, th)
        right = x + px(G.KEYS_W) - px(9)
        if r["kind"] == "folded":
            right = key_legend(d, r, right, ry, rh, th, lang, variant) - px(4)
        if r["kind"] == "child":
            d.line((x + px(7), ry, x + px(7), ry + rh), fill=th["key_edge"], width=max(1, px(1.2)))
        name = ellipsize(d, r["name"], f, right - tx)
        vtext(d, tx, ry, rh, name, f, th["key_text"])
        for pid, sid, step in notes_on(r):
            box = G.note_box(gx, ry, step, th)
            idx, _ = stroke_of(pid, G.key_of(pid, sid))
            if r["kind"] == "folded" and idx > 0 and variant == "B":
                mark_b(img, d, box, idx, th)
                continue
            G.draw_note(img, box, th)
            if r["kind"] == "folded" and idx > 0:
                if variant == "A":
                    mark_a(d, box, sid, th, lang)
                else:
                    mark_c(d, box, sid, th)
        if hint and hint["pid"] == r["pid"] and r["kind"] == "folded":
            draw_hint(img, d, gx, ry, r, hint, th, lang, variant)
        prev_pid = r["pid"]
        ry += rh
    return w, h


def draw_hint(img, d, gx, ry, row, hint, th, lang, variant):
    """The pointer drawing on a folded row with the stroke brush: the note it writes, and
    the tip naming the piece and the stroke."""
    box = G.note_box(gx, ry, hint["step"], th)
    G.draw_note(img, box, th, ghost=True)
    if variant == "A":
        mark_a(d, box, hint["sid"], th, lang)
    d.rounded_rectangle(box, radius=px(2), outline=th["accent"], width=max(2, px(1.5)))
    # the pencil's point
    px0, py0 = box[2] - px(4), box[3] - px(4)
    d.polygon([(px0, py0), (px0 + px(11), py0 + px(5)), (px0 + px(5), py0 + px(11))],
              fill=th["text"], outline=th["sheet"])
    tip = hint["tip"]
    f = font(11.5)
    tw = text_w(d, tip, f)
    bx1 = box[2] - px(6)
    bx0 = bx1 - tw - px(14)
    by0 = ry - px(24)
    d.rounded_rectangle((bx0, by0, bx1, by0 + px(20)), radius=px(3), fill=th["chrome_hi"],
                        outline=th["accent"])
    vtext(d, bx0 + px(7), by0, px(20), tip, f, th["text"])
