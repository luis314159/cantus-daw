"""Round 51's three features beyond the faces, drawn before they are coded (2026-12-20):
docs/round51/faces/features.jpg — each new bit on its approved A board, in Slate, Paper and
Night, cropped to where it lives.

1. Δ listening (Tonsor, Impetus): a lamp key «Δ Listen to difference» beside Output. Lit, the
   unit plays wet minus dry (aligned to its latency) and its display says so.
2. Fluctus trigger modes and draw tools: Trigger Sync | Notes | Audio in the Cycle card, a
   Sensitivity ring (live only with Audio) and «Listen to» for the side-chain; the draw tools
   (select, pencil, line, random) and the Grid choice in the editor's header, over the glass.
3. Dotted and triplet values for Vibrans and Tremor: already there (17 divisions), nothing drawn.

Run with R51_SHOTS (today's full shots, for the real shell) and R51_WORK set.
"""
import fluctus as F
import impetus as I
import tonsor as T
from common import OUT, WORK, grid_sheet
from PIL import Image
from svgkit import SANS, MONO, mix, well, segmented

THEMES = ("slate", "paper", "night")


def delta_key(s, x, y, w, h, on, acc, on_ink, ground, ink, edge, lang="en"):
    """The Δ lamp key: a Δ glyph and the two-line words; lit = the accent, dark ink."""
    top, bot = (mix(acc, "#ffffff", 0.12), acc) if on else (mix(ground, "#ffffff", 0.10), mix(ground, "#000000", 0.25))
    s.rect(x, y, w, h, 4, fill=s.lin([(0, top), (1, bot)]), stroke=edge, sw=0.8)
    c = on_ink if on else ink
    s.text(x + 15, y + h / 2 + 6, "Δ", 17, c, SANS, 700, "middle")
    a, b = ("Listen to", "difference") if lang == "en" else ("Escuchar", "diferencia")
    s.text(x + 28, y + h / 2 - 2, a, 10, c, SANS, 600)
    s.text(x + 28, y + h / 2 + 10, b, 10, c, SANS, 600)


def tonsor(theme):
    s = T.option_a(theme)
    # the key, under Output in the Output legend box (the box ends at y 604)
    delta_key(s, 880, 556, 96, 38, True, T.ACC, T.ON_INK, T.CARD, T.LABEL, T.WELL_EDGE)
    # the scope says what you hear: a badge in its top-right corner
    s.rect(500, 64, 184, 20, 3, fill="#3a1410")
    s.text(510, 78, "Δ", 12, T.RED, SANS, 700)
    s.text(524, 78, "You hear what is taken off", 10, "#ffd9d3", SANS, 600)
    return s


def impetus(theme):
    s = I.option_a(theme)
    # Output's cell ends near y 228: the key under it, on the plate
    delta_key(s, 896, 246, 86, 38, True, I.ACC, "#ffffff" if theme == "paper" else "#1c2410", I.BTN[0], I.LABEL, I.WELL_EDGE)
    s.rect(380, 82, 196, 20, 3, fill="#1d2410")
    s.text(390, 96, "Δ", 12, I.ACC_D, SANS, 700)
    s.text(404, 96, "You hear only the change", 10, "#e9f6cf", SANS, 600)
    return s


def tool_icon(s, x, y, kind, on):
    """A draw tool on the glass (glass inks: dark in every theme)."""
    s.rect(x, y, 24, 20, 3, fill=F.ACC_D if on else "#2a2026", stroke="#000", sw=0.8)
    c = "#1a1016" if on else F.G_LABEL
    if kind == "select":
        s.poly([(x + 8, y + 4), (x + 8, y + 16), (x + 11, y + 13), (x + 14, y + 17), (x + 16, y + 16),
                (x + 13, y + 12), (x + 17, y + 12)], fill=c, closed=True)
    elif kind == "pencil":
        s.line(x + 7, y + 15, x + 16, y + 6, c, 2.4)
        s.line(x + 6, y + 16, x + 7, y + 15, c, 1.2)
        s.path(f"M{x + 6},{y + 13} q2,-3 4,0 t4,0 t4,-2", stroke=c, sw=0)
    elif kind == "line":
        s.line(x + 6, y + 15, x + 18, y + 5, c, 1.6)
        s.circle(x + 6, y + 15, 2.2, fill=c)
        s.circle(x + 18, y + 5, 2.2, fill=c)
    else:  # random: a die
        s.rect(x + 6, y + 4, 12, 12, 2.5, fill="none", stroke=c, sw=1.4)
        for dx, dy in ((9, 7), (15, 13), (12, 10)):
            s.circle(x + dx, y + dy, 1.2, fill=c)


def fluctus(theme):
    s = F.option_a(theme)
    ex, ey, ew = 206, 92, 770
    # the editor's header, on the glass: tools, then Grid
    tx = ex + 300
    s.text(tx, ey + 18, "DRAW", 9.5, F.G_DIM, SANS, 600, track=0.12)
    for j, k in enumerate(("select", "pencil", "line", "random")):
        tool_icon(s, tx + 40 + j * 28, ey + 5, k, j == 1)
    gx = tx + 172
    s.text(gx, ey + 18, "GRID", 9.5, F.G_DIM, SANS, 600, track=0.12)
    segmented(s, gx + 36, ey + 5, 250, 20, ["Off", "1/4", "1/8", "1/16", "1/32", "1/8T", "1/16T"], 3, F.ACC_D,
              ground="#1f171b", ink=F.G_LABEL, size=9.5, on_ink="#1a1016", sep="#ffffff",
              well_mix=("#000000", 0.35), edge="#000000")
    # the Cycle card, again: Length, Trigger, then what each trigger needs
    y0, h = 444, 164
    F.card(s, 352, y0, 440, h, "Cycle", ground=F.CARD, edge=F.EDGE, title_ink=F.LABEL, accent=F.ACC, shade=F.SHADE)
    kw = dict(ground=F.CARD, ink=F.LABEL, on_ink=F.ON_INK, sep=F.SEP, well_mix=F.SEG_MIX, edge=F.WELL_EDGE)
    s.text(368, y0 + 44, "LENGTH", 10, F.LABEL, SANS, 600, track=0.12)
    segmented(s, 440, y0 + 30, 240, 24, ["1/16", "1/8", "1/4", "1/2", "1 bar"], 2, F.ACC, size=10.5, **kw)
    s.text(368, y0 + 80, "TRIGGER", 10, F.LABEL, SANS, 600, track=0.12)
    segmented(s, 440, y0 + 66, 240, 24, ["Sync", "Notes", "Audio"], 2, F.ACC, size=10.5, **kw)
    s.text(368, y0 + 116, "LISTEN TO", 10, F.DIM, SANS, 600, track=0.1)
    s.rect(440, y0 + 102, 240, 24, 4, fill=mix(F.CARD, "#000000", 0.2 if theme != "paper" else 0.04),
           stroke=F.WELL_EDGE, sw=0.8)
    s.text(450, y0 + 118, "Side-chain: Kick", 11, F.LABEL, SANS, 500)
    s.path(f"M{664},{y0 + 111} l5,5 l5,-5", stroke=F.LABEL, sw=1.4)
    s.text(368, y0 + 148, "AT 120 BPM", 10, F.DIM, SANS, 600, track=0.1)
    well(s, 448, y0 + 134, 74, 20, 4, ground=F.WELL, edge=F.WELL_EDGE)
    s.text(500, y0 + 148.5, "500", 11.5, F.INK, MONO, 500, "end")
    s.text(503, y0 + 148.5, "ms", 9.5, F.DIM, SANS, 500)
    # Sensitivity: live only with Audio; Offset keeps its ring, smaller, under it
    F.rcell(s, 742, y0 + 14, "Sensitivity", "−24", "dB", 17, 0.55)
    s.text(700, y0 + 136, "OFFSET", 10, F.LABEL, SANS, 600, track=0.12, anchor="middle")
    well(s, 728, y0 + 124, 56, 20, 3, ground=F.WELL, edge=F.WELL_EDGE)
    s.text(770, y0 + 138.5, "0", 11.5, F.INK, MONO, 500, "end")
    s.text(773, y0 + 138.5, "%", 9.5, F.DIM, SANS, 500)
    return s


def crop(src, box, out):
    Image.open(src).convert("RGB").crop(box).save(out)
    return out


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    rows = []
    for name, fn, box, cap in (
            ("1 · Δ en Tonsor: tecla bajo Output; la pantalla avisa", tonsor, (480, 46, 1000, 612), "Tonsor"),
            ("1 · Δ en Impetus: tecla bajo Output; el vidrio avisa", impetus, (360, 46, 1000, 312), "Impetus"),
            ("2 · Fluctus: herramientas y rejilla en la cabecera del editor; Trigger en Cycle", fluctus,
             (206, 46, 986, 612), "Fluctus")):
        panels = []
        for th in THEMES:
            svg = WORK / f"feat-{cap.lower()}-{th}.svg"
            png = fn(th).save(svg, png_out=WORK / f"feat-{cap.lower()}-{th}.png")
            panels.append((f"{cap}, {th.capitalize()}", crop(png, box, WORK / f"feat-{cap.lower()}-{th}-c.png")))
        rows.append((name, panels))
    grid_sheet("Ronda 51 — tres funciones más allá de las caras, diseñadas antes del código (100 %)", rows,
               OUT / "features.jpg",
               note="3 · Vibrans y Tremor ya tienen tresillos y puntillos en Sync (17 divisiones: 1/2D … 1/16T); "
                    "no se dibuja nada nuevo.")


if __name__ == "__main__":
    main()
