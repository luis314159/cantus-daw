"""Round 51's faces in code: each approved board's palettes as Rust data
(`crates/cantus-ui/src/kit/skin/boards_<unit>.rs`), so the painters name no colour.

    python tools/design/r51faces/gen_rust.py tonsor impetus vibrans fluctus

Every board script keeps its three rooms in `THEMES` (slate, night, paper) and the colours
every room shares as module constants (the displays stay dark in every theme). A theme's
value is a colour (`"#rrggbb"`), a number, a pair (colour, alpha) — the field and its
`_a` — or a tuple of colours (`name0`, `name1`, …) with at most one number (`name_a`), or
of numbers only (`name0`, `name1`, …).
`EXTRA` below adds the literal colours a board's drawing code uses inline.

A unit in `POLISHED` takes its colours from its second-pass board (`r51polish/`).
"""
import colorsys
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
os.environ.setdefault("R51_SHOTS", "x")
os.environ.setdefault("R51_WORK", "x")
OUT = os.path.join(HERE, "..", "..", "..", "crates", "cantus-ui", "src", "kit", "skin")

# The literal colours each board's drawing code names inline.
EXTRA = {
    # The polished board (r51polish): what its drawing code names inline.
    "tonsor": dict(in_line="#d9c9bf", out_line="#ffab5c", diag="#7d6552", handle0="#fff1de",
                   handle1="#f0cda3", handle2="#c99a66", handle_ink="#1d1309", handle_unit="#3d2914",
                   cut_line="#ff8778", cut_ink="#ff9a8c", cut_bar="#ff6f5e", badge="#37110c",
                   badge_ink="#ffd9d3", meter_in="#cfa27a", meter_off="#241e1a", meter_bg="#070605",
                   lit_ink="#1e1206", skirt0="#3d3836", skirt1="#1f1c1b", skirt2="#0d0b0b",
                   knurl0="#2a2624", knurl1="#b9aea6", rim="#1a1614", dish0="#12100f",
                   dish1="#383230", seat="#050404", cap0="#f2f3f4", cap1="#a7adb4", cap2="#5f666e",
                   cap_ptr="#15171b", skirt_line="#fff7ee", nut0="#eceef0", nut1="#9aa0a7",
                   nut2="#565c64", nut_edge="#1a1715", hole0="#0a0808", hole1="#3b3634",
                   lever0="#fbfcfd", lever1="#b4bac1", lever2="#6b727b", lever_edge="#26221f",
                   tip1="#c3c9cf", tip2="#737a83", black="#000000", white="#ffffff"),
    "impetus": dict(in_line="#c4cabb", legend="#dfe3d6", zero="#6b7565", bezel0="#262822",
                    bezel1="#14150f", bezel2="#0c0d0a", skirt0="#dfe2d8", skirt1="#a9ad9f",
                    skirt2="#6a6e62", skirt_edge="#0d0e0b", ring="#33362e", head0="#4d4f48",
                    head1="#22231f", head2="#0b0c0a", head_edge="#050505", hollow0="#0e0f0d",
                    hollow1="#3b3d37", dish0="#3a3c36", dish1="#1c1d1a", line="#f6f6ef",
                    meter_bg="#070806", meter_off="#1d211a", red="#ff5a48", yellow="#ffd24d",
                    lit_ink="#1a220c", badge="#24300f", badge_ink="#e3f9b8", black="#000000",
                    white="#ffffff"),
    # The polished board: the chrome's dark line (and Paper's), the sheet's turn at its ends, the
    # pilot jewel (lit, unlit) in its ring.
    "tremor": dict(rim="#0d1110", bezel_line="#0a0d0c", bezel_line_l="#4a4f4b", turn="#2a2415",
                   jewel0="#eafff6", jewel1="#3fcf9f", jewel2="#0f5a42", unlit0="#1c3b31",
                   unlit1="#14392d", unlit2="#0a1f18", jewel_rim0="#e4e8e4", jewel_rim1="#949b96",
                   jewel_rim2="#535a55", jewel_hole="#0b0f0d", screw_slot="#171a1c",
                   black="#000000", white="#ffffff"),
    # The polished board: the light behind the LCD.
    "vibrans": dict(lamp="#6f66e8", black="#000000", white="#ffffff"),
    # The polished board (r51polish): the contour of what comes in, the legend's edge of what is
    # taken away, the number on a chosen point's disc, the glass keys' rail, a tile's line and edge.
    "fluctus": dict(before_line="#a8979f", taken_edge="#c4b3bb", disc_ink="#1a1016", rail="#0b0709",
                    rail_edge="#3a2b33", tile_line="#efb7d1", tile_edge="#6d5f66", black="#000000",
                    white="#ffffff"),
}
ROOMS = ("slate", "night", "paper")
# Units whose approved board is the polished one (`tools/design/r51polish/<unit>.py`); the
# header and the footer are the frame's, so the board's own paint for them is left out.
POLISHED = ("tonsor", "impetus", "fluctus", "tremor", "vibrans")
FRAMES = ("SHELL_INK", "SHELL_DIM", "SHELL_WELL", "SHELL_EDGE", "FOOT", "BAR")


def hsl(x):
    x = x.lstrip("#")
    r, g, b = (int(x[i:i + 2], 16) / 255 for i in (0, 2, 4))
    hh, l, s = colorsys.rgb_to_hls(r, g, b)
    return f"hsl({hh * 360:.1f}, {s:.4f}, {l:.4f})"


def is_hex(v):
    return isinstance(v, str) and v.startswith("#") and len(v) == 7


def flat(name, v, cols, nums):
    n = name.lower()
    if v is None:
        cols[n] = "#000000"
        nums[n + "_a"] = 0.0
    elif is_hex(v):
        cols[n] = v
    elif isinstance(v, (int, float)) and not isinstance(v, bool):
        nums[n] = float(v)
    elif isinstance(v, tuple):
        hexes = [c for c in v if is_hex(c)]
        rest = [c for c in v if isinstance(c, (int, float))]
        if len(hexes) == 1:
            cols[n] = hexes[0]
        else:
            for i, c in enumerate(hexes):
                cols[f"{n}{i}"] = c
        if hexes and rest:
            nums[n + "_a"] = float(rest[0])
        elif len(rest) > 1:
            for i, x in enumerate(rest):
                nums[f"{n}{i}"] = float(x)


def board(unit):
    """The unit's board script, and where it lives."""
    where = "r51polish" if unit in POLISHED else "r51faces"
    here = os.path.join(HERE, "..", where)
    if here not in sys.path:
        sys.path.insert(0, here)
    spec = importlib.util.spec_from_file_location(f"board_{unit}", os.path.join(here, f"{unit}.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod, where


def gen(unit):
    mod, where = board(unit)
    title = unit.capitalize()
    shared = {k: v for k, v in vars(mod).items()
              if k.isupper() and is_hex(v) and k not in ("UNIT", "THEME")}
    rooms = []
    for room in ROOMS:
        cols, nums = {}, {}
        for k, v in shared.items():
            flat(k, v, cols, nums)
        for k, v in mod.THEMES[room].items():
            if not (unit in POLISHED and k in FRAMES):
                flat(k, v, cols, nums)
        for k, v in EXTRA.get(unit, {}).items():
            cols.setdefault(k, v)
        rooms.append((room, cols, nums))
    cols = list(rooms[0][1])
    nums = list(rooms[0][2])
    for room, c, n in rooms:
        assert list(c) == cols and list(n) == nums, f"{unit}: {room}'s fields differ"
    up = unit.upper()
    out = [f"//! {title}'s paint in its three rooms (round 51). Generated by",
           "//! `tools/design/r51faces/gen_rust.py` from the approved board's palettes",
           f"//! (`tools/design/{where}/{unit}.py`): change the board, then run it again.", "",
           "#![allow(clippy::approx_constant)] // colours, not π", "", "use super::*;", "", "board_pal!(", f"    /// {title}'s paint in one room.",
           f"    {title}Pal, {title}Ink {{", "        " + ", ".join(cols) + ",", "    } {",
           "        " + ", ".join(nums) + ",", "    }", ");", ""]
    for room, c, n in rooms:
        out.append(f"pub const {up}_{room.upper()}: {title}Pal = {title}Pal {{")
        out += [f"    {k}: {hsl(c[k])}," for k in cols]
        out += [f"    {k}: {n[k]!r}," for k in nums]
        out.append("};")
        out.append("")
    out.append(f"/// {title}'s rooms: Slate, Night, Paper.")
    out.append(f"pub const {up}_ROOMS: [{title}Pal; 3] = [{up}_SLATE, {up}_NIGHT, {up}_PAPER];")
    path = os.path.join(OUT, f"boards_{unit}.rs")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print(path, len(cols), "colours", len(nums), "numbers")


if __name__ == "__main__":
    for u in sys.argv[1:]:
        gen(u)
