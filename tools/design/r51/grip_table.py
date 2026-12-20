"""Round 51 design: the hands' contacts measured on the posed rig (`grip.report`), for
sheet 09's table: per hand, each finger's pad to its pearl (3-D), its last/middle joint
ratio and last joint, the neighbours' gaps at the middle joints, the thumb on its rest or
hook.

python grip_table.py <out.json> who:inst:note ...
(R51_PLACE_CACHE: the placements' cache, as player.py.)"""
import json
import sys

import engine
import player


def main():
    out = {}
    for a in sys.argv[2:]:
        who, inst, note = a.split(":")
        pts = player.build(engine.Scene(), who, inst, note)
        for s in (0, 1):
            c = pts["contact"][s]
            pl = pts["placed"][s]
            out[f"{who}|{inst}|{note}|{s}"] = dict(fingers=c["fingers"], gaps=c["gaps"],
                                                   thumb_miss=float(pl[-2]), cost=float(pl[-3]))
    json.dump(out, open(sys.argv[1], "w"), indent=1)


if __name__ == "__main__":
    main()
