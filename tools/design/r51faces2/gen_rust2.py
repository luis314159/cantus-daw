"""Round 51's second batch of faces in code: each approved board's palettes as Rust data
(`crates/cantus-ui/src/kit/skin/boards_<unit>.rs`), so the painters name no colour.

    python tools/design/r51faces2/gen_rust2.py aula anulus translatio phasis speculum discrimen nitor
    python tools/design/r51faces2/gen_rust2.py --from r51polish delay
    python tools/design/r51faces2/gen_rust2.py --from r51faces3 flexus saltus exemplar porta tonus culmen

The rules are the first batch's (`tools/design/r51faces/gen_rust.py`): every board script
keeps its three rooms in `THEMES` (slate, night, paper) and the colours every room shares as
module constants (the displays stay dark in every theme). A theme's value is a colour
(`"#rrggbb"`), a number (or a bool, as 0/1), a pair (colour, alpha) — the field and its
`_a` — or a tuple of colours (`name0`, `name1`, …) with at most one number (`name_a`);
`None` is a colour with alpha 0. `EXTRA` below adds the literal colours a board's drawing
code uses inline; a face's builder adds its own line there and runs this again.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
# `--from r51facesN` (batches 3–8): the board scripts of another batch's folder.
FROM = HERE
if "--from" in sys.argv:
    i = sys.argv.index("--from")
    FROM = os.path.join(HERE, "..", sys.argv[i + 1])
    BATCH = sys.argv[i + 1]
    del sys.argv[i:i + 2]
else:
    BATCH = "r51faces2"
sys.path.insert(0, HERE)
sys.path.insert(0, FROM)
for n in range(3, 9):
    os.environ.setdefault(f"R51F{n}_SHOTS", "x")
    os.environ.setdefault(f"R51F{n}_WORK", "x")
sys.path.insert(0, os.path.join(HERE, "..", "r51faces"))
os.environ.setdefault("R51F2_SHOTS", "x")
os.environ.setdefault("R51F2_WORK", "x")
OUT = os.path.join(HERE, "..", "..", "..", "crates", "cantus-ui", "src", "kit", "skin")

from gen_rust import hsl, is_hex, flat as flat1  # noqa: E402

# The literal colours each board's drawing code names inline (one line per unit).
EXTRA = {
    "aula": dict(black="#000000", white="#ffffff", glass_title="#e4d8c0", cream="#e9d9b4", inset="#17140f",
                 key0="#3a3328", key1="#1d1913", key_ink="#e2d6bd", led_off="#4a4234", load0="#4a4132",
                 load1="#2a241b", load_ink="#efe3c8", led_on="#fff1c2", pointer="#f3e6c8",
                 room_dim_dark="#3a2c10", room_dim_light="#fff4d8"),
    "anulus": dict(black="#000000", white="#ffffff", meter_hot="#e8743a", meter_off="#1f2628",
                   chip_bg="#2a1d2a", chip_ink="#f3d6f3", ptr="#1b140c", ptr_hi="#fff8e8",
                   lamp_hot="#fffbe6", lamp_deep="#120e08", screw_hi="#f4f1ea", screw_lo="#7d776d",
                   screw_edge="#2a2622", screw_slot="#3b3631"),
    "translatio": dict(black="#000000", white="#ffffff", bake0="#3b3e40", bake1="#1a1c1d",
                       bake2="#0b0c0c", head_hi="#45484a", head_lo="#060707", inlay="#f4f2ea",
                       dial_top="#10140e"),
    "phasis": dict(black="#000000", white="#ffffff", case="#0a0705", tag_bg="#1d130c", tag_ink="#e5c9a6",
                   tag_val="#fff3e4", readout="#ffd2a0", pane="#120c08", pointer="#f4eee8",
                   pointer_dim="#a89c92", heat0="#080706", heat1="#1e1008", heat2="#4a260d",
                   heat3="#a8581e", heat4="#ffcc92", legend0="#100c08"),
    # The polished board (`--from r51polish delay`).
    "delay": dict(black="#000000", white="#ffffff", index="#f7f1ea", band0="#f3efed", band1="#9a9294",
                  band2="#4d4649", trim0="#e4dfdd", trim1="#928a8c", trim2="#474043", trim_line="#8a7477",
                  bezel0="#0b0506", bezel1="#2b1d20", paddle0="#4a353a", paddle1="#2b1b1f", paddle2="#1c1114",
                  screw_slot="#1a1214", cool="#e79a7c", cool_lit="#ffb59a", oxide_lit="#c88f78",
                  trace_cut="#1c0d0a", back="#e2606f", back_lit="#ff9aa7", heard="#d8c6c4", heard_lit="#fff6f3",
                  head0="#fff3f1", head1="#c9a9a8", head_off0="#c9c1c1", head_off1="#6d6466", head_gap="#2a1518",
                  meter="#090304"),
    "speculum": dict(black="#000000", white="#ffffff", bar_ground="#1a2412", meter_lo="#4f7a1c",
                     sheen="#cfe8a0", heat_mid="#2a4212", pill_off="#cfd6c6", paper_well="#f6f8f2"),
    "discrimen": dict(black="#000000", white="#ffffff", divide="#c9d3d4", bracket="#ffd6f0",
                      caption="#c4cfd0", seg_off="#1e2628", m_in="#b9c4c6", m_out="#e8edee",
                      hot="#ff6a5a", halo="#7fd9cc", index="#15171a", pointer="#e9ecef"),
    "nitor": dict(black="#000000", white="#ffffff", amt_track="#3e2230", g_scale="#7a4a60",
                 sun0="#3a2430", sun1="#1a0f15", sun2="#0d070a", bloom_s="#4a1d33", bloom_n="#5a2240",
                 bloom_mid="#2a0f1d", glass_hi="#1c0c14", key_white="#efe7ea", key_black="#1a1016",
                 key_ink="#3a2210", chip="#24101a", ray_off="#5a3a2a", strip="#0a0508",
                 ring_track="#4a2a3a", cap_hi="#f4f5f6", cap_mid="#9aa1aa", cap_lo="#5d646d",
                 cap_ptr="#111317"),
    "flexus": dict(black="#000000", white="#ffffff", index="#f1edf4", inlay_paper="#c9a0f0",
                   nut_hi="#f4f2f6", nut_lo="#5d5863", bezel0="#4a3a58", bezel1="#241a2e",
                   bezel2="#0c0810", glass_hi="#170c22", nickel0="#e9e6ec", nickel1="#a9a3af",
                   nickel2="#6f6976", nickel_n0="#c9c5cf", nickel_n1="#8f8996", nickel_n2="#5a5461",
                   badge_rule="#3a2450", badge_name="#3a1f52", badge_name_n="#1f0f30",
                   badge_line="#2a1838"),
    "exemplar": dict(black="#000000", white="#ffffff", key_white="#f4f1fa", key_lit="#d6c4ff",
                     key_edge="#3b3448", key_black="#1d1924", flag_ink="#120c1e", dot_paper="#f3eefc",
                     src_env="#e8a040", src_int="#5aa8f0", src_play="#6cc070"),
    "saltus": dict(black="#000000", white="#ffffff", heard_ink="#141a04", mesh="#9ab07a",
                   bezel0="#2a2e35", bezel1="#0a0b0d", glass_mid="#0b0f0b"),
    "porta": dict(black="#000000", white="#ffffff", pointer="#f1e4d4", hatch="#f4f7ee",
                  nut_hi="#e8e2dc", nut_lo="#6e6660", bush_hi="#f4f0ec", bush_lo="#7a726c",
                  lever="#cfc8c2", tip_lo="#8a827c", chrome_hi="#e9e4e0", chrome_lo="#5d5752",
                  lamp_hole="#0b0705", seg_ink="#0c1a10"),
    "tonus": dict(black="#000000", white="#ffffff", octave="#9db4c6", key_black="#2b2128",
                  key_white="#fbfaf7", key_edge="#8f8088", key_black_ink="#f4eef1", out_lit="#ff7cbd",
                  mark_black="#c9bfc6", cap="#e7e1e5", t_scale="#d6aec5", t_words="#e3c3d5",
                  t_value="#fff1f8", t_note="#ff9fd0", t_track="#5a3a50", t_tune="#3fbf8a",
                  pivot="#3a2433", pivot_edge="#7a5a6e", t_rule="#4a2c40", t_well="#07020a"),
    "culmen": dict(black="#000000", white="#ffffff", low="#5fd0dc", mid_band="#7fe08a", high="#c99bff",
                   bar0="#9fd0ff", bar1="#3d7fd6", bar_ground="#0b1426", ceil_line="#ffd0d0",
                   field="#0c1424", act0="#1c2a4a", act1="#121c33", band_key="#0f1a2e",
                   band_key_on="#13284a", hero="#eaf3ff", pointer="#eef3fb", red_p="#b3261e",
                   green_p="#17683a", slot="#04070d"),
    "comprimo": dict(black="#000000", white="#ffffff", vu_face0="#ffe9b0", vu_face1="#f5c766", jewel="#f5b83d",
                     jewel_hi="#fff3d0", jewel_lo="#a8700a", needle="#1a1206", lamp0="#7a1d16", lamp1="#3a0c08",
                     bezel0="#3b3f46", bezel1="#0b0c0e", burst_ink="#8e2620", index="#eef0f2", slot="#04060a",
                     fibre="#b8a77a", spectrum="#8c8270"),
    "multiplex": dict(black="#000000", white="#ffffff", spec_fill="#8f80ad", xover="#e6defa", diamond="#efe9fb",
                      meter_hot="#cdd067", meter_warm="#acd273", meter_cool="#5dce8a", meter_track="#333144",
                      band_glass4="#9ff4b6", band_glass5="#b29ff4", band_glass6="#9fccf4", band_glass7="#f49ff0"),
    "comparatio": dict(black="#000000", white="#ffffff", lit_ink="#fff6dc", ptr="#f4efe6", knob0="#3b3632",
                       knob1="#0d0b0a", flute="#4c4540", cap0="#3a3531", cap1="#141110", sel_ring="#0e0d0c",
                       bar0="#1a1816", bar1="#4a4542", diff_line="#f1ecf4", screw="#9a9086"),
    "fides": dict(black="#000000", white="#ffffff", dim_well="#fffdf8", bar_hi="#d9b48c", bar_grain="#a87a52",
                  tube0="#e9e2d4", tube1="#fbf8f1", tube2="#cfc6b6", stick="#8a6a4a", stick_hi="#c8a77f",
                  head="#c4563c", head_edge="#3a1a10", cap0="#f6f3ef", cap1="#b1aaa3", cap2="#6c645d",
                  pointer="#16100d", lamp="#fff3d6", key_label="#5b4a40", metal0="#eceae6", metal1="#b9b6b0"),
    "lamina": dict(black="#000000", white="#ffffff", alu0="#f3f3f4", alu1="#b9b9be", alu2="#7d7c83",
                   ptr_dark="#1a1013", clamp0="#9aa0a8", clamp1="#5d636b", clamp_edge="#2a2d31", screw="#3a3f45",
                   spring="#e7e9ee", stick="#7b6a60", coil0="#c07a4a", coil1="#6a3a22", coil_line="#3a1d10",
                   rod0="#8a9099", rod1="#f4f6f9", rod2="#7a8089", pole0="#d5d9df", pole1="#7d838b",
                   grip="#40454c", pedal0="#e2e3e7", pedal1="#7e7f86", pedal_edge="#2a2a2e", pedal_rib="#5b5c62",
                   hinge="#3a3a40", hinge_edge="#c9cbd0", key_label="#5b4a50", lit_dark="#3a2430",
                   slip_paper="#d6c3cb"),
    "fractus": dict(black="#000000", white="#ffffff", grat="#bfe6ee", screw0="#d4d6dc", screw1="#8a8c94",
                    screw2="#4c4e55", slot="#26272b", cap0="#f4f5f7", cap1="#a5a9b2", cap2="#5f636c",
                    pointer="#121216", lit_pink="#ffd0e4", green_hi="#d9ffc0", lit_green="#effee4",
                    led_off="#3a1626", row_well="#08070a", freeze_key="#1d1b22", freeze_off="#6a6578",
                    octave="#2a2f33", lens_edge="#e4ffd2", pink_dark="#22101a", green_dark="#13240b",
                    green_paper="#3f7a1c"),
    "pulsus": dict(black="#000000", white="#ffffff", lens_lit="#fffbe0", vfd_hi="#3a3612"),
    "rota": dict(black="#000000", white="#ffffff", chrome0="#f1f2f3", chrome1="#9aa0a6", chrome2="#4c5157",
                 paddle0="#fbf3e4", paddle1="#bfae94", lamp_deep="#4a6a82", lid="#6a4429", lid_edge="#8a6448",
                 pointer="#f4e9d8", horn_paper="#244b69", drum_paper="#9c3424"),
    "sibilus": dict(black="#000000", white="#ffffff", cap0="#f6f8f9", cap1="#aab3ba", cap2="#66707a",
                    pointer="#0d1114", grip0="#f3f6f7", grip1="#8d979e", grip_edge="#0a1211",
                    grip_line="#4c565c", deep="#020807", danger="#ff7b6b"),
    "terminus": dict(black="#000000", white="#ffffff", meter_ground="#070405", meter0="#7fe39a",
                     meter1="#2f8f55", grip0="#ffd9d5", grip1="#c98480", grip_edge="#0c0607",
                     grip_line="#5b2b29"),
    "spatium": dict(black="#000000", white="#ffffff", badge_ink="#0c0d24", eq_ink="#2a0d2c",
                    danger="#ff7b6b"),
    "latitudo": dict(black="#000000", white="#ffffff", lamp="#62e6a6", disc_ink="#0b1512",
                     rock_on0="#3a5a4d", rock_on1="#4b6e60", bezel0="#0a0f0d", bezel1="#2b3833",
                     bar_ground="#030706"),
    "calor": dict(black="#000000", white="#ffffff", cap0="#f6f6f4", cap1="#b4b2ae", cap2="#6d6a66",
                  pointer="#1a1715", handle_edge="#fff0dd", lamp_deep="#8a4a14", lamp_off="#3c565e",
                  card_edge="#31474e", card_line="#4a656d", bars_quiet="#a88a3a", clip="#ff5a48",
                  meter_ground="#05090b", meter0="#f5b13d", meter1="#8ccf5a", meter2="#4fc07a",
                  key_lit_label="#1a100a", key_label="#5a4a40", slip_paper="#cdbfb5",
                  src_env="#c9d44a", src_lfo="#b48cf0", src_vel="#6aa6f0", src_mpe="#f07aa6",
                  src_ctl="#8ccf5a"),
    "gravis": dict(black="#000000", white="#ffffff", bridge0="#8a929e", bridge1="#4b525d",
                   bridge_edge="#20252d", saddle="#b9c0ca", saddle_edge="#3a414b", nut="#e9edf4",
                   coil="#0a0e16", lamp_edge="#05070b", lamp_off="#7b8796", key_label="#4b525c",
                   board_tint="#6a7a95", src_env="#e0a03a", src_lfo="#b07be0", src_cue="#5fb6d8",
                   src_ctl="#8cc04a", src_env_p="#8f5a00", src_lfo_p="#6a3fc4", src_cue_p="#1f6f93",
                   src_ctl_p="#4a7512"),
    "unda": dict(black="#000000", white="#ffffff", src_env="#efb04f", src_lfo="#b79bff", src_note="#8f97ff",
                 src_mpe="#ff8fc0", src_ctl="#9fd35c", src_env_p="#8f5a00", src_lfo_p="#6a3fc4",
                 src_note_p="#4a50c8", src_mpe_p="#b0286a", src_ctl_p="#4d7a12", key_label="#474f6c",
                 key_lit_label="#07222a"),
    "modulus": dict(black="#000000", white="#ffffff", src_env="#f5b13d", src_lfo="#b48cf0",
                    src_vel="#6aa6f0", src_mpe="#f07aa6", src_ctl="#9ccf5a", key_lit_label="#0d2017",
                    key_label="#5a4a40", slip_paper="#cfbfb5"),
    # The seventh batch (docs/round51/faces7.md).
    "caelum": dict(black="#000000", white="#ffffff",
                   # the brass: the frame's and the rail's stops, their edge and light
                   brass0="#f6dc8e", brass1="#c9a04a", brass2="#7d5d1e", brass_edge="#3d2c0a", brass_line="#4a360d",
                   brass_lit="#fff3c4", brass_screw="#9c7a2e", limb_foot="#8a6824", disc0="#e6c26a", disc1="#a97f2c",
                   disc_edge="#5c4310", rete="#f0d184", cartouche="#ecc96f", rule="#e9c977",
                   # the voices' jewels
                   jewel="#2a2f6e", jewel_rim="#f6f4ff", jewel2="#3a2440",
                   # the rail's keys, gauge and lamps
                   cap0="#23264a", cap1="#0f1127", cap_edge="#2c1f06", cap_line="#3a3e6c", cap_glyph="#c9cbef",
                   cap_ink="#dedff7", cap_on="#f2f2ff", tube="#14163a", rider0="#f4f5f7", rider1="#8e95a2",
                   rider_edge="#2a2d36", lamp_in="#7d88ff", lamp_duck="#ff7a8a",
                   # the tubes' rim and the gas's foot; a band's middle line; the first voice named in Paper
                   tube_rim="#5c608f", gas_foot="#1a1550", band_mid="#f4f2ff", voice_paper="#3d379c"),
    "cedo": dict(black="#000000", white="#ffffff"),
    "organum": dict(white="#ffffff",
                    # the true black under the shades (the board's own `BLACK` is its black keys)
                    black0="#000000",
                    # the drawbars: the brown tips and their figures, the white and black ones, the turned shaft
                    brown0="#8b5a2b", brown1="#5c3815", cream="#f4e6cf", ivory0="#fbf8f1", ivory1="#d9d1c2",
                    ivory_ink="#2a1f14", ebony0="#2b2520", ebony1="#0f0c0a", tip_edge="#7d715e",
                    tip_edge_p="#4f4332", shaft0="#d8cfbd", shaft1="#f2ecdf", shaft2="#bdb29c",
                    shaft_line="#8f8370", shaft_ink="#4a3e2e", slot="#0b0806",
                    # the tabs' edge and lip, the dials' index, the selector's head, the pilots' glass
                    tab_edge="#3a2c1e", tab_lip="#7a5f3e", index="#f4ead6", bird0="#2a1f17", bird1="#0f0a07",
                    jewel="#fff1cf", lamp0="#6a5640", lamp1="#221811", key_b="#3a332d"),
    "vetus": dict(black="#000000", white="#ffffff", bezel="#050304", note="#ff8a98",
                  # the levers: the nut, its hole, the bat and its tip
                  nut0="#dfe3e8", nut1="#7d8590", nut_hole="#3a3f47", lever="#e9ecf0", tip="#f4f6f8",
                  tip_edge="#6a717b",
                  # the cassette: its shell, label, reels, level window and the tape's way
                  cass0="#2a2c31", cass1="#17181c", cass_screw="#8e949c", paper="#e6cfa2", paper_old="#b69a68",
                  paper_ink="#3a2a1c", band="#e9a3ad", tape_win="#0b0b0d", pack="#6b4529", hub="#f3f1ec",
                  hub_hole="#141416", level="#c45464", strand="#7a5a3a", post="#d9dde2", steel="#cfd3d8",
                  roller="#1b1c1f", roller_rim="#4a4d52"),
    "vinculum": dict(black="#000000", white="#ffffff", cap0="#f4f5f6", cap1="#aab0b7", cap2="#5d646d",
                     rim="#8a929c", index="#111317", value="#f4f6f8", vu_lit="#fbf8c6", needle="#15140f",
                     band="#1e1f22", bevel0="#0c0e10", bevel1="#5b626b", washer="#d9d6cf",
                     screw0="#c9ced4", screw1="#5b6168", socket="#1d2024", bezel0="#9aa1a8",
                     bezel1="#2a2e33", lamp_auto="#46e07a", lamp_key="#ffb030", lamp_limit="#ff5a4a",
                     lamp_valve="#ff8a3c"),
    "arca": dict(black="#000000", white="#ffffff",
                 # the window: its bezel, its rule, the keys, the facts' label, the curves' ground
                 bezel="#050403", win_rule="#3a2c22", key_off="#1b1410", key_edge="#4a3a2e", field="#120c09",
                 facts="#1d1611", screen="#0f0b08", grid="#2c2119",
                 # the floor and what stands on it
                 floor0="#4a4038", floor1="#2b241e", floor2="#18130f", floor_lip="#6a5d52", bar_track="#3a2a1e",
                 socket0="#3a332d", socket1="#14110e", glass_edge="#b9c2c7", getter="#9aa5ab",
                 anode0="#8a5a2a", anode1="#5a3a1c", anode_edge="#d9a066", grid_wire="#d9d1c6",
                 tr_core0="#2c2a28", tr_core1="#121110", wind0="#e27a42", wind1="#a24d22", wind_line="#7c3a18",
                 bolt="#c9c2b8", board0="#2c4a3a", board1="#1a2e24", board_edge="#0c1712",
                 pot0="#c9b38a", pot1="#7d6640", pot_edge="#3b2e1a", part="#c46a2c",
                 # the plate's pilot and jacks
                 lamp0="#fff0c8", lamp1="#f59a3a", lamp2="#a04d12", lamp_edge="#2a1708", lamp_halo="#ffb05a",
                 jack0="#d9dedb", jack1="#7a837e", jack_edge="#1a1f1c", hole="#0b0d0c",
                 # the cabinet and the microphone
                 tolex0="#2a2622", tolex1="#14110f", cloth="#3a2f26", thread="#5a4a3c", frame="#0d0b0a",
                 cone0="#5d5047", cone1="#2f2823", cone2="#1a1613", rib="#4a4038", dust0="#7a6d63", dust1="#3b332d",
                 mic0="#d9dedb", mic1="#5d6662", mesh="#22282a", arm="#a9b2ad"),
    "chorda": dict(black="#000000", white="#ffffff"),
    "arcus": dict(black="#000000", white="#ffffff", knob_top="#5a4632", line="#f6ead6"),
}
# The units whose boards keep colours in lists and dicts (BAND_GLASS, GROUPS): flattened as
# `band_glass0` …, `groups_above` … (one line per unit).
LISTS = ("multiplex",)
# The units whose boards keep shared colours in tuples (Delay's OXIDE): `oxide0` …
TUPLES = ("delay",)
# What a board draws of the window's own frame, not of the face: left out.
FRAME = {"delay": ("BAR", "FOOT", "SHELL_INK", "SHELL_DIM", "SHELL_WELL", "SHELL_EDGE")}
# The units whose boards set their room's colours with `use(theme)` beyond `THEMES` (Lamina's
# glass and modulation violet): read after `use(room)`, room by room.
ROOM_USE = ("lamina", "gravis", "unda", "chorda", "arcus")
ROOMS = ("slate", "night", "paper")
SKIP = ("UNIT", "THEME", "PICK", "NAME_ES")


# Rust's keywords cannot name a field: such a colour takes a trailing `_c` (`MOD` → `mod_c`).
KEYWORDS = {"as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
            "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
            "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe",
            "use", "where", "while", "async", "await", "dyn", "box", "yield", "try", "gen"}


def listed(v):
    """A list of colours, or a dict of them (a board's BAND_GLASS, GROUPS)."""
    if isinstance(v, list):
        return bool(v) and all(is_hex(c) for c in v)
    if isinstance(v, dict):
        return bool(v) and all(is_hex(c) for c in v.values())
    return False


def flat(name, v, cols, nums):
    if name.lower() in KEYWORDS:
        name = name + "_c"
    if listed(v):
        items = enumerate(v) if isinstance(v, list) else v.items()
        for i, c in items:
            cols[f"{name.lower()}{i}" if isinstance(v, list) else f"{name.lower()}_{i}"] = c
        return
    if isinstance(v, bool):
        nums[name.lower()] = 1.0 if v else 0.0
    else:
        flat1(name, v, cols, nums)


def gen(unit):
    mod = __import__(unit)
    title = unit.capitalize()
    shared = {k: v for k, v in vars(mod).items()
              if k.isupper() and is_hex(v) and k not in SKIP}
    if unit in LISTS:
        shared.update({k: v for k, v in vars(mod).items() if k.isupper() and k not in SKIP and listed(v)})
    if unit in TUPLES:
        shared.update({k: v for k, v in vars(mod).items()
                       if k.isupper() and isinstance(v, tuple) and v and all(is_hex(c) for c in v)})
    rooms = []
    for room in ROOMS:
        if unit in ROOM_USE:
            mod.use(room)
            shared = {k: v for k, v in vars(mod).items()
                      if k.isupper() and is_hex(v) and k not in SKIP}
        cols, nums = {}, {}
        for k, v in shared.items():
            flat(k, v, cols, nums)
        for k, v in mod.THEMES[room].items():
            if k not in FRAME.get(unit, ()):
                flat(k, v, cols, nums)
        for k, v in EXTRA.get(unit, {}).items():
            cols.setdefault(k, v)
        rooms.append((room, cols, nums))
    # A field one room names as a colour and another as None (alpha 0) or leaves out: the
    # union, a missing colour black at alpha 0.
    cols = []
    nums = []
    for _, c, n in rooms:
        cols += [k for k in c if k not in cols]
        nums += [k for k in n if k not in nums]
    for _, c, n in rooms:
        for k in cols:
            if k not in c:
                c[k] = "#000000"
                n.setdefault(k + "_a", 0.0)
        for k in nums:
            n.setdefault(k, 1.0 if k.endswith("_a") else 0.0)
    nums = []
    for _, _, n in rooms:
        nums += [k for k in n if k not in nums]
    for _, _, n in rooms:
        for k in nums:
            n.setdefault(k, 1.0 if k.endswith("_a") else 0.0)
    up = unit.upper()
    out = [f"//! {title}'s paint in its three rooms (round 51). Generated by",
           f"//! `tools/design/r51faces2/gen_rust2.py{'' if BATCH == 'r51faces2' else ' --from ' + BATCH}` from the approved board's palettes",
           f"//! (`tools/design/{BATCH}/{unit}.py`): change the board, then run it again.", "",
           "#![allow(clippy::approx_constant)] // colours, not π", "", "use super::*;", "",
           "board_pal!(", f"    /// {title}'s paint in one room.",
           f"    {title}Pal, {title}Ink {{", "        " + ", ".join(cols) + ",", "    } {",
           "        " + ", ".join(nums) + ",", "    }", ");", ""]
    for room, c, n in rooms:
        out.append(f"pub const {up}_{room.upper()}: {title}Pal = {title}Pal {{")
        out += [f"    {k}: {hsl(c[k])}," for k in cols]
        out += [f"    {k}: {float(n[k])!r}," for k in nums]
        out.append("};")
        out.append("")
    out.append(f"/// {title}'s rooms: Slate, Night, Paper.")
    out.append(f"pub const {up}_ROOMS: [{title}Pal; 3] = [{up}_SLATE, {up}_NIGHT, {up}_PAPER];")
    path = os.path.join(OUT, f"boards_{unit}.rs")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print(os.path.normpath(path), len(cols), "colours", len(nums), "numbers")


if __name__ == "__main__":
    for u in sys.argv[1:]:
        gen(u)
