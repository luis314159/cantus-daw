#!/usr/bin/env python3
"""Round 48's gate for the mixer (ADR 0184): the app over the approved board 4, 1 px = 1 pt.

    cargo run -p cantus-ui --example shoot_desk -- <shots> mixer-wide mixer-compact --size=1920x760
    python tools/shots/desk_gate.py <shots> <out>

writes <out>/gate-{wide,compact}-{calm,night,paper}.png. Needs Pillow; run from the root.
"""
import os
import sys

from PIL import Image

BOARD = "docs/round48/design/desk/4-mixer-whole-window-%s.png"
GREY = (128, 128, 128)


def main(src, out):
    os.makedirs(out, exist_ok=True)
    for look in ("calm", "night", "paper"):
        board = Image.open(BOARD % look).convert("RGB")
        app = Image.open(f"{src}/mixer-wide-{look}-es.png").convert("RGB")
        # The strips, the master to strip 16: the app's start at (8, 98), the board's at (28, 128).
        a = app.crop((8, 98, 1107, app.height - 24))
        b = board.crop((28, 128, 1127, 656))
        o = Image.new("RGB", (1099, a.height + b.height + 10), GREY)
        o.paste(a, (0, 0))
        o.paste(b, (0, a.height + 10))
        o.save(f"{out}/gate-wide-{look}.png")
        app = Image.open(f"{src}/mixer-compact-{look}-es.png").convert("RGB")
        a = app.crop((8, 98, 708, app.height - 24))
        b = board.crop((662, 732, 1362, 1032))
        o = Image.new("RGB", (1410, max(a.height, b.height)), GREY)
        o.paste(a, (0, 0))
        o.paste(b, (710, 0))
        o.save(f"{out}/gate-compact-{look}.png")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
