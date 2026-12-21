"""The Appearance row «Note colours» / «Color de las notas» (item 58, owner 2026-12-09), drawn to
the real row's geometry (views/appearance_preview.rs, workspace_settings.rs at round 47):
the label in a 150-pt column, right-aligned and 6 pt in from its edge, in text.secondary; the
tiles 164 x 60 with their name under them in 18 pt, 8 pt apart, on as many lines as the page
holds; the chosen tile ringed 2 pt in accent.highlight, the others 1 pt in lines.control_edge,
on surface.panel at radius 4, the picture 3 pt in; under the tiles, the line saying what the
setting changes, wrapped at the page. The page is menu.face (the Settings dialog).

parts(look) -> [(name, fn, x, y)], the board size in SIZE. Options 1 and 4 run their colour
with velocity, so their tiles are drawn per look (hex); everything else is tokens."""
import os
from PIL import ImageFont
from svgkit import Pic
import notes as NS

FONT = ImageFont.truetype("F:/projects/daw-r47/integration/crates/cantus-ui/assets/fonts/BarlowSemiCondensed-Regular.ttf", 11)
LABEL_W, GAP, PIC_W, PIC_H, NAME_H, PAD, LANE = 150, 8, 164, 60, 18, 24, 16
WORDS = {
    "en": {"label": "Note colours", "names": ["One accent", "Neutral", "Jewel", "Velocity"],
           "hint": "How the drum grid colours its notes: all in the accent; neutral, with the chosen row in the "
                   "accent; in its family's jewel colour (the default); or by velocity, from grey to the family colour."},
    "es": {"label": "Color de las notas", "names": ["Un acento", "Neutro", "Joya", "Velocidad"],
           "hint": "Cómo colorea sus notas la rejilla de batería: todas en el acento; neutras, con la fila elegida en "
                   "el acento; en el color joya de su familia (por defecto); o por velocidad, del gris al color de la familia."},
}
CHOSEN = 2  # Jewel, the default
# the sections: (title, language, page width, label above the tiles?)
SECTIONS = [
    ("Wide window · English", "en", 900, False, 20, 36),
    ("Wide window · Español", "es", 900, False, 20, 0),
    ("Default window, 888 pt · Español · the tiles wrap two to a line", "es", 688, False, 20, 0),
    ("Narrow page · Español · proposal: the label goes above, the tiles wrap one to a line", "es", 360, True, 724, 0),
]
# the crop: three rows (the hi-hat chosen), eight steps: (family, selected, [(step, velocity, ghost)])
CROP = [("hue.tone", True, [(0, 112, 0), (1, 70, 0), (2, 104, 0), (3, 72, 0), (4, 110, 0), (5, 66, 0), (6, 100, 0), (7, 96, 0)]),
        ("hue.space", False, [(2, 108, 0), (6, 46, 1)]),
        ("hue.source", False, [(0, 120, 0), (3, 96, 0), (5, 110, 0)])]


def wrap(text, width):
    out, line = [], ""
    for w in text.split():
        t = (line + " " + w).strip()
        if FONT.getlength(t) <= width or not line:
            line = t
        else:
            out.append(line)
            line = w
    return out + ([line] if line else [])


def lines_of(n, room):
    """Which tiles go on which line (appearance_preview::rows)."""
    out, cur, x = [], [], 0.0
    for i in range(n):
        if cur and x + GAP + PIC_W > room:
            out.append(cur)
            cur, x = [], 0.0
        x += (GAP + PIC_W) if cur else PIC_W
        cur.append(i)
    return out + ([cur] if cur else [])


def tile_art(name, opt, look, chosen):
    """One tile: ground, the grid crop in option `opt`'s colours, the frame."""
    p = Pic(name, PIC_W, PIC_H)
    p.rect(f"{name} / Ground", 0, 0, PIC_W, PIC_H, "surface.panel", 4)
    x0, y0, w, h = 3, 3, PIC_W - 6, PIC_H - 6
    sw, rh = w / 8, h / 3
    p.rect(f"{name} / Face", x0, y0, w, h, "editor.row_white", 2)
    p.rect(f"{name} / Beat band", x0 + 4 * sw, y0, 4 * sw, h, "editor.row_black")
    p.rect(f"{name} / Chosen row", x0, y0, w, rh, "accent.selection_tint")
    for i in range(1, 8):
        p.rect(f"{name} / Step line {i}", x0 + i * sw, y0, 1, h, "lines.beat" if i == 4 else "lines.grid")
    for r in (1, 2):
        p.rect(f"{name} / Row line {r}", x0, y0 + r * rh, w, 1, "lines.grid")
    tokens = opt in (2, 3)
    NS.USE_TOKENS = opt == 3
    for r, (hue, sel, ns) in enumerate(CROP):
        for s, v, ghost in ns:
            nx, ny, nw, nh = x0 + s * sw + 1, y0 + r * rh + 2, sw - 2, rh - 4
            pre = f"{name} / Note {r+1}.{s+1}"
            st = NS.note(opt, look, hue, v, sel)
            if opt == 2:
                c = "notes.neutral.selected" if sel else "notes.neutral.fill"
                st.update(fill=c, stroke=c, well="editor.row_black")
            if ghost:
                p.rect(pre + " / Ghost", nx, ny, nw, nh, None, 2, stroke=st["stroke"] or st["fill"], sw=1)
                continue
            if st["full"]:
                p.rect(pre + " / Body", nx, ny, nw, nh, st["fill"], 2, stroke=st["outline"], sw=1)
                p.rect(pre + " / Meter", nx + 2, ny + nh - 3, max(2, round((nw - 4) * v / 127)), 1.5, st["meter"], 0.75, opacity=0.85)
            else:
                p.rect(pre + " / Body", nx, ny, nw, nh, st["well"], 2, stroke=st["stroke"], sw=1)
                fh = max(3, round(nh * v / 127))
                p.rect(pre + " / Velocity", nx + 1, ny + nh - fh, nw - 2, fh - 1, st["fill"], 1.5)
                if st["edge"]:
                    p.rect(pre + " / Top edge", nx + 1, ny + 1, nw - 2, 1.5, st["edge"], 0.75)
    NS.USE_TOKENS = False
    if chosen:
        p.rect(f"{name} / Ring", 0, 0, PIC_W, PIC_H, None, 4, stroke="accent.highlight", sw=2)
    else:
        p.rect(f"{name} / Edge", 0, 0, PIC_W, PIC_H, None, 4, stroke="lines.control_edge", sw=1)
    return p, tokens


def section(i, look):
    """One page: its parts (page, tiles) at board positions."""
    title, lang, pw, above, px, _ = SECTIONS[i]
    W = WORDS[lang]
    x0 = PAD if above else PAD + LABEL_W + GAP
    room = pw - x0 - LANE
    lines = lines_of(4, room)
    top = 16 + (24 + 4 if above else 0)
    tiles_h = len(lines) * (PIC_H + NAME_H) + (len(lines) - 1) * GAP
    hint = wrap(W["hint"], room)
    ph = top + tiles_h + 4 + 16 * len(hint) + 16
    name = f"Section {i+1}"
    page = Pic(name, pw, ph)
    page.rect(f"{name} / Page", 0, 0, pw, ph, "menu.face", 6, stroke="card.edge", sw=1)
    page.text(f"{name} / Caption", title, "label", "text.placeholder", 0, -20, pw, 16, "left")
    if above:
        page.text(f"{name} / Label", W["label"], "label", "text.secondary", PAD, 16, room, 24, "left")
    else:
        page.text(f"{name} / Label", W["label"], "label", "text.secondary", PAD, 16, LABEL_W - 6, 24, "right")
    tiles = []
    for li, line in enumerate(lines):
        for j, k in enumerate(line):
            tx, ty = x0 + j * (PIC_W + GAP), top + li * (PIC_H + NAME_H + GAP)
            page.text(f"{name} / Name {k+1}", W["names"][k], "label", "text.primary" if k == CHOSEN else "text.secondary",
                      tx, ty + PIC_H, PIC_W, NAME_H, "center")
            tiles.append((k, tx, ty))
    for li, t in enumerate(hint):
        page.text(f"{name} / Hint {li+1}", t, "label", "text.secondary", x0, top + tiles_h + 4 + 16 * li, room, 16, "left")
    return title, pw, ph, page, tiles


def board(look):
    """[(part name, Pic factory, x, y)], [(caption text, x, y, w)], (W, H)."""
    parts, caps, y_col = [], [], {}
    y = 16
    row_h = 0
    for i, (title, lang, pw, above, px, _) in enumerate(SECTIONS):
        t, pw, ph, page, tiles = section(i, look)
        if px == 20 and i > 0:
            y += row_h + 20
            row_h = 0
        caps.append((title, px, y, pw))
        parts.append((f"Section {i+1}", (lambda page=page: page), px, y + 22))
        for k, tx, ty in tiles:
            parts.append((f"Section {i+1} tile {k+1}", (lambda k=k: tile_art(f"Tile {k+1}", k + 1, look, k == CHOSEN)[0]),
                          px + tx, y + 22 + ty))
        row_h = max(row_h, 22 + ph)
    H = y + row_h + 20
    return parts, caps, (1104, H)
