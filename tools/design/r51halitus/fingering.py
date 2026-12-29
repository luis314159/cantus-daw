"""Round 51, Halitus: which keys a player holds for each note, and what they do to the holes.

The alto and the tenor share their fingerings by the WRITTEN note (alto: sounds a major sixth
lower; tenor: a major ninth). The table is the first (most common) fingering of a published
chart, checked note by note, both pages: "E-flat Alto Saxophone Fingering Chart" and "B-flat
Tenor Saxophone Fingering Chart", the appendix (conductor reference pages) of a band method,
W32F, as Lakeville High School's band publishes it:
https://lhsbandofgold.org/wp-content/uploads/2020/10/Fingering-Chart-Saxophones.pdf
"""
WRITTEN_UP = {"alto": 9, "tenor": 14}
RANGE = {"alto": (49, 80), "tenor": (44, 75)}

TOUCHES = ("t1", "t2", "t3", "tGs", "tCs", "tB", "tBb", "r1", "r2", "r3", "tEb", "tC",
           "palmD", "palmEb", "palmF", "sideE", "sideC", "sideBb", "tOct")

_L3 = ("t1", "t2", "t3")
_R3 = ("r1", "r2", "r3")
# written MIDI: touches held (without the octave key)
LOW = {
    58: _L3 + _R3 + ("tC", "tBb"), 59: _L3 + _R3 + ("tC", "tB"), 60: _L3 + _R3 + ("tC",),
    61: _L3 + _R3 + ("tC", "tCs"), 62: _L3 + _R3, 63: _L3 + _R3 + ("tEb",), 64: _L3 + ("r1", "r2"),
    65: _L3 + ("r1",), 66: _L3 + ("r2",), 67: _L3, 68: _L3 + ("tGs",), 69: ("t1", "t2"),
    70: ("t1", "t2", "sideBb"), 71: ("t1",), 72: ("t2",), 73: (),
}
HIGH = {86: ("palmD",), 87: ("palmD", "palmEb"), 88: ("palmD", "palmEb", "sideE"),
        89: ("palmD", "palmEb", "palmF", "sideE")}


def touches(written):
    """(touches held, the octave key held) for a written MIDI note, 58 ... 89."""
    if written in HIGH:
        return HIGH[written], True
    if written >= 74:
        return LOW[written - 12], True
    return LOW[written], False


def cups(held, octave, written):
    """The cups that leave their place of rest under those touches: the linkages."""
    h = set(held)
    out = set()
    if h & {"t1", "t2", "tbis"}:
        out.add("smC")
    if h & {"t1", "tbis"}:
        out.add("B")
    if h & {"t2", "tbis"}:
        out.add("bis")
    if "t2" in h:
        out.add("A")
    if "t3" in h:
        out.add("G")
    if h & {"r1", "r2", "r3"}:
        out.add("Fs")
    for t, c in (("r1", "F"), ("r2", "E"), ("r3", "D"), ("tEb", "Eb"), ("tC", "C"), ("tCs", "Cs"), ("tGs", "Gs"),
                 ("sideE", "pE"), ("sideC", "sC"), ("sideBb", "sBb"), ("palmD", "pD"), ("palmEb", "pEb"), ("palmF", "pF")):
        if t in h:
            out.add(c)
    if h & {"tB", "tBb"}:
        out.add("lB")
    if "tBb" in h:
        out.add("lBb")
    if octave:
        # the automatic octave: the body's vent to G sharp, the neck's from A up
        out.add("oct1" if written < 81 else "oct2")
    return out


# down the bore: each hole, the written note it gives when it is the first one open
LADDER = (("hFs", 90), ("pF", 89), ("pE", 88), ("pEb", 87), ("pD", 86), ("smC", 73), ("B", 72), ("bis", 71),
          ("A", 70), ("sBb", 70), ("G", 69), ("Gs", 68), ("Fs", 67), ("F", 66), ("E", 65), ("D", 64),
          ("Eb", 63), ("C", 62), ("Cs", 61), ("lB", 60), ("lBb", 59), ("bell", 58))
CLOSED_AT_REST = ("hFs", "pF", "pE", "pEb", "pD", "Gs", "Eb", "Cs", "sC", "sBb")


def first_open(moved):
    """The first open hole down the bore (by the ladder), and its written note."""
    for name, note in LADDER:
        if name == "bell":
            return name, note
        shut = (name in CLOSED_AT_REST) != (name in moved)
        if not shut:
            return name, note


def of(inst, sounding):
    w = sounding + WRITTEN_UP[inst]
    held, octv = touches(w)
    moved = cups(held, octv, w)
    return dict(written=w, held=held, octave=octv, moved=moved, first=first_open(moved)[0],
                down=set(held) | moved | ({"tOct"} if octv else set()))


def register(written):
    return 1 if written <= 73 else 2


def selftest():
    for inst, (a, b) in RANGE.items():
        for n in range(a, b + 1):
            f = of(inst, n)
            hole, note = first_open(f["moved"])
            want = f["written"] if f["written"] <= 73 or f["written"] >= 86 else f["written"] - 12
            assert note == want, (inst, n, f, hole, note, want)
    print("fingerings: 64 notes, the first open hole down the bore gives each note")


if __name__ == "__main__":
    selftest()
