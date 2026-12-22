"""Round 51, the main window, screen 10: the session view (round 33; today `docs/images/session-night.png`).

The audit (2026-12-21): an empty slot draws a small square (its stop key), so a sparse column is
a column of dots; the playing clip says so only by a green triangle; a queued clip, nothing; the
track heads box M, S and arm, unlike the desk approved in round 48; the stop row is a row of
equal grey keys.

  A «Escenas que se leen»: an empty slot is blank (its «+» and record ring only under the hand,
    or on an armed track); the playing clip carries a progress ring and a lit edge; a queued clip
    an outline that pulses (drawn dashed); heads as the desk's: unboxed M S and a record dot;
    the stop key per column in its track's colour, lit while the column plays; scenes with their
    tempo and metre, the playing one in the accent.
"""
from desk import BOARDS, notes_pic, title, fill_path, glyph_key, record_dot
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T

TRACKS = [("Batería", "dynamics"), ("Bajo", "source"), ("Teclas", "modulation"), ("Lead", "output"), ("Pad", "space"),
          ("Perc", "dynamics"), ("FX", "source"), ("Voz", "space")]
SCENES = [("Intro", ""), ("Estrofa", ""), ("Subida", ""), ("Estribillo", "128 · 4/4"), ("Puente", ""), ("Estrofa 2", ""), ("Drop", ""), ("Final", "")]
# clips per column: scene -> (name, state)  state: rest | playing | queued | recording
GRID = {
    0: {0: ("Groove 1", "playing"), 2: ("Groove 3", "rest"), 3: ("Groove 4", "rest"), 6: ("Groove 7", "rest"), 7: ("Groove 8", "rest")},
    1: {0: ("Walk 1", "rest"), 1: ("Walk 2", "queued"), 4: ("Walk 5", "rest"), 5: ("Walk 6", "rest"), 7: ("Walk 8", "rest")},
    2: {0: ("Acordes 1", "playing"), 2: ("Acordes 3", "rest"), 3: ("Acordes 4", "rest"), 5: ("Acordes 6", "rest"), 6: ("Acordes 7", "rest")},
    3: {0: ("Hook 1", "rest"), 1: ("Hook 2", "rest"), 2: ("Grabando", "recording"), 3: ("Hook 4", "rest"), 4: ("Hook 5", "rest"), 7: ("Hook 8", "rest")},
    4: {0: ("Swell 1", "playing"), 1: ("Swell 2", "rest"), 2: ("Swell 3", "rest"), 5: ("Swell 6", "rest"), 6: ("Swell 7", "rest")},
    5: {0: ("Shaker 1", "rest"), 3: ("Shaker 4", "rest"), 4: ("Shaker 5", "rest"), 6: ("Shaker 7", "rest"), 7: ("Shaker 8", "rest")},
    6: {0: ("Riser 1", "rest"), 1: ("Riser 2", "rest"), 2: ("Riser 3", "rest"), 4: ("Riser 5", "rest"), 5: ("Riser 6", "rest")},
    7: {0: ("Chop 1", "playing"), 3: ("Chop 4", "rest"), 6: ("Chop 7", "rest"), 7: ("Chop 8", "rest")},
}
ARMED = {3}
CW, RH = 140, 34


def mini_notes(p, pre, x, y, w, seed, ink):
    for k in range(7):
        xx = x + 4 + k * (w - 12) / 7
        yy = y + 6 + ((seed * 7 + k * 3) % 5) * 2.4
        p.rect(f"{pre} / Note {k}", xx, yy, (w - 12) / 9, 2, ink, 1)


def clip(p, pre, x, y, nm, fam, st, seed):
    w, h = CW - 4, RH - 4
    body = f"desk.strip.{fam}.t18"
    p.rect(f"{pre} / Body", x, y, w, h, body, 3)
    p.rect(f"{pre} / Band", x, y, w, 13, "hue." + fam, 3, opacity=0.55 if st != "recording" else 0.0)
    if st == "recording":
        p.rect(f"{pre} / Rec edge", x, y, w, h, None, 3, stroke="accent.record", sw=1.5)
        record_dot(p, f"{pre} / Rec dot", x + 9, y + 7, 3)
        p.text(f"{pre} / Name", nm, "label", "text.primary", x + 16, y, w - 20, 14, "left")
    else:
        glyph = "▶" if st == "playing" else "▷"
        p.text(f"{pre} / Launch", glyph, "label", "accent.primary_ink", x + 3, y, 12, 13, "center")
        p.text(f"{pre} / Name", nm, "label", "accent.primary_ink", x + 15, y - 1, w - 34, 14, "left")
    mini_notes(p, pre, x, y + 13, w, seed, "hue." + fam)
    if st == "playing":
        p.rect(f"{pre} / Lit", x, y, w, h, None, 3, stroke="meters.low", sw=1.5)
        cx, cy = x + w - 9, y + 7
        p.ring(f"{pre} / Ring track", cx, cy, 4.5, "#000000", 1.6, opacity=0.35)
        p.arc(f"{pre} / Ring", cx, cy, 4.5, -90, -90 + 360 * (0.35 + 0.1 * seed % 0.5), "meters.low", 1.6, cap="butt")
    if st == "queued":
        for k in range(0, int(w), 8):
            p.rect(f"{pre} / Q top {k}", x + k, y - 1, 4, 1.5, "accent.highlight")
            p.rect(f"{pre} / Q bot {k}", x + k, y + h - 0.5, 4, 1.5, "accent.highlight")


def session_pic():
    W = 8 * CW + 150 + 20
    H = 40 + 8 * RH + 46
    p = Pic("Session", W, H)
    p.rect("Ground", 0, 0, W, H, "surface.ink")
    for c, (nm, fam) in enumerate(TRACKS):
        x = 4 + c * CW
        p.rect(f"Head {c}", x, 2, CW - 4, 34, f"desk.strip.{fam}.t10", 3)
        p.rect(f"Head {c} / Band", x, 2, CW - 4, 3, "hue." + fam, 1)
        p.text(f"Head {c} / Name", nm, "control", "text.primary", x + 6, 6, 70, 18, "left")
        for k, word in enumerate(("M", "S")):
            glyph_key(p, f"Head {c} / {word}", x + 6 + k * 20, 20, 18, 14, word, "rest", "text.secondary")
        if c in ARMED:
            record_dot(p, f"Head {c} / Arm", x + CW - 16, 27, 3.5, ring=1.2)
        else:
            p.ring(f"Head {c} / Arm", x + CW - 16, 27, 3.5, "text.placeholder", 1)
    for c, (nm, fam) in enumerate(TRACKS):
        for r in range(8):
            x, y = 4 + c * CW, 40 + r * RH
            if r in GRID[c]:
                cn, st = GRID[c][r]
                clip(p, f"Clip {c}.{r}", x, y, cn, fam, st, (c + r) % 5)
            elif c in ARMED:
                p.ring(f"Slot {c}.{r} / Rec", x + 10, y + 15, 3.5, "accent.record", 1, opacity=0.7)
    # the hand over an empty slot: its «+»
    hx, hy = 4 + 5 * CW, 40 + 1 * RH
    p.rect("Hover slot", hx, hy, CW - 4, RH - 4, None, 3, stroke="lines.control_edge", sw=1)
    p.text("Hover slot / Plus", "+ clip", "label", "text.secondary", hx, hy, CW - 4, RH - 4, "center")
    # stop row
    sy = 40 + 8 * RH + 6
    for c, (nm, fam) in enumerate(TRACKS):
        x = 4 + c * CW
        playing = any(st == "playing" for _, st in GRID[c].values())
        p.rect(f"Stop {c}", x, sy, CW - 4, 22, f"desk.strip.{fam}.t10", 3)
        p.rect(f"Stop {c} / Square", x + CW / 2 - 7, sy + 6, 10, 10, "hue." + fam if playing else "text.placeholder", 2)
    # scenes
    sx = 4 + 8 * CW + 8
    p.text("Scenes / Head", "Escenas", "section", "text.secondary", sx, 2, 140, 34, "center")
    for r, (nm, extra) in enumerate(SCENES):
        y = 40 + r * RH
        on = r == 0
        p.rect(f"Scene {r}", sx, y, 140, RH - 4, "toolbar.key_on" if on else "surface.panel", 3)
        if on:
            p.rect(f"Scene {r} / Edge", sx, y, 3, RH - 4, "meters.low", 1)
        p.text(f"Scene {r} / Glyph", "▶", "label", "meters.low" if on else "text.secondary", sx + 6, y, 12, RH - 4, "center")
        p.text(f"Scene {r} / Name", nm, "control", "text.primary", sx + 22, y, 80, RH - 4, "left")
        if extra:
            p.text(f"Scene {r} / Extra", extra, "label", "text.secondary", sx + 70, y, 66, RH - 4, "right")
    p.rect("Stop all", sx, sy, 140, 22, "surface.panel", 3)
    p.rect("Stop all / Square", sx + 8, sy + 6, 10, 10, "accent.record", 2)
    p.text("Stop all / Word", "Parar todo", "control", "text.primary", sx + 24, sy, 110, 22, "left")
    return p


def boardW13():
    notes = [
        "Frente a hoy (ronda 33): la casilla vacía queda en blanco (hoy un cuadrito por casilla: la columna se ve punteada); bajo la mano, «+ clip»;",
        "en la pista armada, un aro rojo para grabar. El clip que suena lleva su anillo de avance y un borde verde; el que espera, un contorno",
        "intermitente (aquí punteado). Cabeceras como el escritorio aprobado: M S sin caja y el punto de grabar. La tecla de parar de cada",
        "columna en su color, encendida mientras suena. Escenas con su tempo y compás; la que suena, en verde.",
    ]
    return [("Title", lambda: title("Title", 1400, "Ventana principal · 10 · Vista de sesión — A «Escenas que se leen»",
                                    "Lo vacío calla; lo que suena, lo que espera y lo que graba se distinguen de un vistazo."), 20, 12),
            ("Session", session_pic, 20, 60),
            ("Notes", lambda: notes_pic("Notes", 1400, notes), 20, 470)]


BOARDS["W13"] = ("Window · session view", 0, 0, 1360, 550, boardW13)
