"""Round 46, `drum-song`: the drum grid drawn for the grouped-rows mock-up — Tympanum's
studio kit (its pieces and strokes as `tympanum_studio.rs` defines them, their keys and
their names in the interface's locale files) and a two-bar groove with a fill, laid out
today (one row per key, «Pieza · Golpe») or grouped under a folding row per piece.

Not run on its own: `mock_grouped_rows.py` composes the sheet.
"""
from PIL import ImageDraw

from mock_common import px, font, text_w, ellipsize, vtext, gradient_box, chevron, word_button

# Tympanum's studio kit: (piece id, Spanish, English, [(stroke id, key)]), main stroke first.
KIT = [
    ("kick", "Bombo", "Kick", [("center", 36), ("open", 35)]),
    ("snare", "Caja", "Snare", [("center", 38), ("rimshot", 40), ("sidestick", 37),
                                ("flam", 91), ("drag", 92), ("buzz", 93), ("roll", 94)]),
    ("tom1", "Tom 1", "Tom 1", [("center", 48), ("center2", 50)]),
    ("tom2", "Tom 2", "Tom 2", [("center", 45), ("center2", 47)]),
    ("floor1", "Base 1", "Floor 1", [("center", 43)]),
    ("floor2", "Base 2", "Floor 2", [("center", 41)]),
    ("hihat", "Hi-hat", "Hi-hat", [("closed", 42), ("pedal", 44), ("open", 46), ("splash", 95)]),
    ("crash1", "Crash 1", "Crash 1", [("edge", 49)]),
    ("crash2", "Crash 2", "Crash 2", [("edge", 57)]),
    ("ride", "Ride", "Ride", [("bow", 51), ("bell", 53), ("edge", 59)]),
]
STROKE = {
    "es": dict(center="Centro", center2="Centro, más agudo", open="Abierto",
               rimshot="Golpe de aro", sidestick="Aro cruzado", flam="Flam", drag="Drag",
               buzz="Presionado", roll="Redoble (sostenido)", closed="Cerrado", pedal="Pedal",
               splash="Splash de pie", edge="Borde", bow="Cuerpo", bell="Campana"),
    "en": dict(center="Centre", center2="Centre, higher", open="Open", rimshot="Rim shot",
               sidestick="Side stick", flam="Flam", drag="Drag", buzz="Buzz",
               roll="Roll (held)", closed="Closed", pedal="Pedal", splash="Foot splash",
               edge="Edge", bow="Bow", bell="Bell"),
}
# Variant A: a short mark per stroke (the main stroke has none), in each language.
LETTER = {
    "es": dict(open="Ab", rimshot="Ar", sidestick="Ac", flam="F", drag="D", buzz="Pr",
               roll="R", center2="Ag", pedal="Pe", splash="Sp", bell="Ca", edge="Bo"),
    "en": dict(open="O", rimshot="RS", sidestick="SS", flam="F", drag="D", buzz="Bz",
               roll="R", center2="Hi", pedal="P", splash="FS", bell="B", edge="E"),
}
# The groove: (piece, stroke, sixteenth from 0 to 31) — two bars, a fill on the last beat.
GROOVE = (
    [("kick", "center", s) for s in (0, 8, 10, 16, 24)]
    + [("snare", "center", 4), ("snare", "center", 20), ("snare", "rimshot", 12),
       ("snare", "drag", 11), ("snare", "flam", 28)]
    + [("hihat", "closed", s) for s in (0, 2, 4, 6, 8, 10, 12, 16, 18, 20, 22, 24, 26)]
    + [("hihat", "open", 14), ("hihat", "pedal", 28), ("hihat", "pedal", 30)]
    + [("tom1", "center", 29), ("tom2", "center", 30), ("floor1", "center", 31)]
    + [("crash1", "edge", 0)]
)
STANDARD = {36, 38, 42, 46, 41, 43, 45, 47, 48, 50, 49, 51}
# The grouped grid's order, bottom up: what a groove plays most next to each other.
DRUMMER_ORDER = ["kick", "snare", "hihat", "floor2", "floor1", "tom2", "tom1", "ride",
                 "crash1", "crash2"]

KEYS_W, ROW_H, HEAD_H, STEP_W, INDENT = 138, 26, 17, 20, 14
TOOL_H, RULER_H = 30, 20


def piece(pid):
    return next(p for p in KIT if p[0] == pid)


def key_of(pid, sid):
    return dict(piece(pid)[3])[sid]


def used_keys():
    return {key_of(p, s) for p, s, _ in GROOVE}


def rows_today(lang):
    """Today's rows (ADR 0172 with fix-ui): standard pieces and used keys, by key, top down."""
    keys = sorted(STANDARD | used_keys(), reverse=True)
    out = []
    for k in keys:
        for pid, es, en, strokes in KIT:
            for sid, key in strokes:
                if key == k:
                    name = f"{es if lang == 'es' else en} · {STROKE[lang][sid]}"
                    out.append(dict(kind="row", keys=[k], name=name, pid=pid))
    return out


def shown_pieces():
    used = used_keys()
    return [pid for pid in DRUMMER_ORDER
            if any(k in STANDARD or k in used for _, k in piece(pid)[3])]


def rows_grouped(lang, unfolded):
    """The grouped rows, top down: a piece of one stroke is one row named by the piece; a
    folded piece one row holding every stroke; an unfolded piece a slim head and a row per
    stroke named by the stroke alone."""
    out = []
    for pid in reversed(shown_pieces()):
        _, es, en, strokes = piece(pid)
        name = es if lang == "es" else en
        if len(strokes) == 1:
            out.append(dict(kind="row", keys=[strokes[0][1]], name=name, pid=pid))
        elif pid in unfolded:
            out.append(dict(kind="head", keys=[], name=name, pid=pid))
            for sid, k in strokes:
                out.append(dict(kind="child", keys=[k], name=STROKE[lang][sid], pid=pid))
        else:
            out.append(dict(kind="folded", keys=[k for _, k in strokes], name=name, pid=pid))
    return out


def panel_size(rows):
    h = sum(px(HEAD_H) if r["kind"] == "head" else px(ROW_H) for r in rows)
    return px(KEYS_W + 32 * STEP_W + 8), px(TOOL_H + RULER_H) + h + px(6)


def draw_toolbar(d, x, y, w, th, lang, grouped, brush=None):
    d.rectangle((x, y, x + w, y + px(TOOL_H)), fill=th["chrome"])
    d.text((x + px(8), y + px(7)), "Piano roll", font=font(13, "SemiBold"), fill=th["text"])
    cx = x + px(80)
    cx = word_button(d, cx, y + px(4), "Rejilla 1/16" if lang == "es" else "Grid 1/16", th) + px(4)
    cx = word_button(d, cx, y + px(4), "Todas las filas" if lang == "es" else "All rows", th,
                     led=False) + px(4)
    cx = word_button(d, cx, y + px(4), "+ Fila" if lang == "es" else "+ Row", th) + px(12)
    if grouped:
        lab = ("Filas: por pieza" if lang == "es" else "Rows: by piece")
        cx = word_button(d, cx, y + px(4), lab + "  ▾", th, lit=True) + px(4)
        b = brush or ("Principal" if lang == "es" else "Main")
        lab = ("Golpe: " if lang == "es" else "Stroke: ") + b
        word_button(d, cx, y + px(4), lab + "  ▾", th, lit=brush is not None)
    else:
        lab = ("Filas: una por golpe" if lang == "es" else "Rows: one per stroke")
        word_button(d, cx, y + px(4), lab, th)


def draw_ruler(d, x, y, th):
    gx = x + px(KEYS_W)
    d.rectangle((x, y, gx + px(32 * STEP_W + 8), y + px(RULER_H)), fill=th["chrome"])
    for beat in range(9):
        bx = gx + px(beat * 4 * STEP_W)
        bar, b = divmod(beat, 4)
        lab = f"{bar + 1}" if b == 0 else f"{bar + 1}.{b + 1}"
        strong = b == 0
        d.line((bx, y + px(4 if strong else 10), bx, y + px(RULER_H)),
               fill=th["text"] if strong else th["faint"], width=1)
        d.text((bx + px(3), y + px(3)), lab, font=font(11, "SemiBold" if strong else "Regular"),
               fill=th["text"] if strong else th["dim"])


def draw_lanes(d, gx, y, h, th, shade, head=False):
    w = px(32 * STEP_W)
    d.rectangle((gx, y, gx + w, y + h - 1), fill=th["head_lane"] if head else shade)
    if head:
        return
    for s in range(1, 32):
        lx = gx + px(s * STEP_W)
        c = th["bar"] if s % 16 == 0 else th["beat"] if s % 4 == 0 else th["sixteenth"]
        d.line((lx, y, lx, y + h - 1), fill=c)


def note_box(gx, y, step, th):
    x0 = gx + px(step * STEP_W) + px(1)
    return (x0, y + px(3), x0 + px(STEP_W) - px(2), y + px(ROW_H) - px(3))


def draw_note(img, box, th, ghost=False):
    d = ImageDraw.Draw(img)
    fill = th["note"]
    if ghost:
        fill = tuple(int(a * 0.55 + b * 0.45) for a, b in zip(th["note"], th["lane_b"]))
    d.rounded_rectangle(box, radius=px(2), fill=fill, outline=th["note_lo"])
    d.line((box[0] + 1, box[1] + 1, box[0] + 1, box[3] - 1), fill=th["note_hi"], width=max(1, px(1.6)))


def draw_key(img, d, x, y, w, h, r, th):
    """One pad key: today's light key, or a piece's (bold, with its fold mark), or a
    stroke's (indented under its piece)."""
    kx = x + (px(INDENT) if r["kind"] == "child" else 0)
    box = (kx + px(1), y + px(1), x + w - px(3), y + h - px(1))
    gradient_box(img, box, th["key_top"], th["key_bot"], px(3))
    d.rounded_rectangle(box, radius=px(3), outline=th["key_edge"])
    tx = kx + px(7)
    if r["kind"] in ("folded", "head"):
        chevron(d, kx + px(6), y + (h - px(8)) / 2, px(8), r["kind"] == "head", th["key_dim"])
        tx = kx + px(19)
    f = font(12, "SemiBold") if r["kind"] in ("folded", "head") else font(12)
    return tx, f
