"""WCAG check of the note options: notes_check.py <look> -> per option the lowest contrasts."""
import sys
import dg, notes as NS
from svgkit import tok

look = sys.argv[1] if len(sys.argv) > 1 else "calm"
L = NS.LOOKS[look]


def T(n):
    return tok(n, L)[0]


def over(fg, a, bg):
    return NS.mix(bg, fg, a)


sel_hex, sel_a = tok("accent.selection_tint", L)
grounds = {"grid": T("editor.row_white"), "beat band": T("editor.row_black")}
grounds["selected band"] = over(sel_hex, sel_a, grounds["grid"])
for opt in (1, 2, 3, 4):
    worst_edge, worst_text, worst_fill = (99, ""), (99, ""), (99, "")
    for r, ns in dg.NOTES.items():
        hue = dg.ROWS[r][1]
        for s_, ln, v, kind in ns:
            st = NS.note(opt, look, hue, v, r == dg.SEL)
            edge = st["outline"] or st["stroke"] or st["fill"]
            bgs = [grounds["selected band"]] if r == dg.SEL else [grounds["grid"], grounds["beat band"]]
            for g in bgs:
                c = NS.contrast(edge, g)
                if c < worst_edge[0]:
                    worst_edge = (c, f"{dg.ROWS[r][0]} v{v}")
                c = NS.contrast(st["fill"], g)
                if c < worst_fill[0]:
                    worst_fill = (c, f"{dg.ROWS[r][0]} v{v}")
            if kind in dg.CHIP or kind == "r":
                c = NS.contrast(st["ink"], st["fill"])
                if c < worst_text[0]:
                    worst_text = (c, f"{dg.ROWS[r][0]} {dg.CHIP.get(kind, 'roll')} v{v} ink {st['ink']} on {st['fill']}")
    print(f"{look} option {opt}: outline vs ground {worst_edge[0]:.2f} ({worst_edge[1]}); "
          f"fill vs ground {worst_fill[0]:.2f} ({worst_fill[1]}); text {worst_text[0]:.2f} ({worst_text[1]})")
