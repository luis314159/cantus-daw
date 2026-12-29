#!/usr/bin/env python3
"""The X side of check-window.sh: libX11 through ctypes, so nothing has to be installed.

    x11_window.py check --session <sid> --size W H [--timeout S] [--unmapped]
    x11_window.py pretend --as fixed|before        (check-window.sh --self-test)

`check` waits for Cantus's window (WM_CLASS "cantus", owned by a process of that session), says
what its splash asked for, waits until it becomes the main window, reads WM_NORMAL_HINTS as
`xprop WM_NORMAL_HINTS` does, and asks for W x H as a window manager may give it: never past the
largest size the window itself declares. (A bare XResizeWindow proves nothing: some window
managers grant it whatever the hints say, while a user's drag stops at them.)

Exit: 0 it can be larger than the splash; 1 it cannot; 2 it could not be checked.
"""

import argparse
import ctypes as C
import os
import sys
import time

P_MIN, P_MAX = 1 << 4, 1 << 5  # Xutil.h: PMinSize, PMaxSize
SPLASH_W = 520  # crates/cantus-ui/src/boot.rs, SIZE (a scale makes it larger, never smaller)
MAIN_MIN_W = 900  # MIN_SIZE is 960 x 600: a smallest size this wide is the main window's


class Hints(C.Structure):
    _fields_ = [("flags", C.c_long)] + [
        (n, C.c_int)
        for n in (
            "x y width height min_w min_h max_w max_h inc_w inc_h "
            "min_ax min_ay max_ax max_ay base_w base_h gravity"
        ).split()
    ]


class ClassHint(C.Structure):
    _fields_ = [("name", C.c_void_p), ("cls", C.c_void_p)]


class Attributes(C.Structure):
    """XWindowAttributes."""

    _fields_ = [
        ("x", C.c_int), ("y", C.c_int), ("width", C.c_int), ("height", C.c_int),
        ("border", C.c_int), ("depth", C.c_int), ("visual", C.c_void_p), ("root", C.c_ulong),
        ("cls", C.c_int), ("bit_gravity", C.c_int), ("win_gravity", C.c_int),
        ("backing_store", C.c_int), ("planes", C.c_ulong), ("pixel", C.c_ulong),
        ("save_under", C.c_int), ("colormap", C.c_ulong), ("map_installed", C.c_int),
        ("map_state", C.c_int), ("all_events", C.c_long), ("your_events", C.c_long),
        ("no_propagate", C.c_long), ("override", C.c_int), ("screen", C.c_void_p),
    ]


class X:
    def __init__(self):
        x = self.x = C.CDLL("libX11.so.6")
        V, W, I, L = C.c_void_p, C.c_ulong, C.c_int, C.c_long
        x.XOpenDisplay.restype, x.XOpenDisplay.argtypes = V, [C.c_char_p]
        x.XDefaultRootWindow.restype, x.XDefaultRootWindow.argtypes = W, [V]
        x.XInternAtom.restype, x.XInternAtom.argtypes = W, [V, C.c_char_p, I]
        x.XCreateSimpleWindow.restype = W
        x.XCreateSimpleWindow.argtypes = [V, W, I, I, C.c_uint, C.c_uint, C.c_uint, W, W]
        P = C.POINTER
        for name, args in {
            "XQueryTree": [V, W, P(W), P(W), P(P(W)), P(C.c_uint)],
            "XGetWindowAttributes": [V, W, P(Attributes)],
            "XGetWMNormalHints": [V, W, P(Hints), P(L)],
            "XSetWMNormalHints": [V, W, P(Hints)],
            "XGetClassHint": [V, W, P(ClassHint)],
            "XSetClassHint": [V, W, P(ClassHint)],
            "XGetWindowProperty": [V, W, W, L, L, I, W, P(W), P(I), P(W), P(W), P(V)],
            "XChangeProperty": [V, W, W, W, I, I, V, I],
            "XResizeWindow": [V, W, C.c_uint, C.c_uint],
            "XStoreName": [V, W, C.c_char_p],
            "XSync": [V, I],
            "XFree": [V],
        }.items():
            getattr(x, name).argtypes = args
        self.d = x.XOpenDisplay(None)
        if not self.d:
            print(f"no X server answers on DISPLAY={os.environ.get('DISPLAY', '')!r}")
            sys.exit(2)
        # A window that goes while it is being read is no error of ours.
        kind = C.CFUNCTYPE(C.c_int, C.c_void_p, C.c_void_p)
        self.quiet = kind(lambda _d, _e: 0)
        x.XSetErrorHandler(self.quiet)
        self.root = x.XDefaultRootWindow(self.d)

    def children(self, w):
        r, p, kids, n = C.c_ulong(), C.c_ulong(), C.POINTER(C.c_ulong)(), C.c_uint()
        if not self.x.XQueryTree(self.d, w, C.byref(r), C.byref(p), C.byref(kids), C.byref(n)):
            return []
        out = [kids[i] for i in range(n.value)]
        if n.value:
            self.x.XFree(kids)
        return out

    def tree(self, w, depth=4):
        """The windows under `w`: a window manager puts the program's inside its own frame."""
        for k in self.children(w):
            yield k
            if depth > 1:
                yield from self.tree(k, depth - 1)

    def classes(self, w):
        h = ClassHint()
        if not self.x.XGetClassHint(self.d, w, C.byref(h)):
            return []
        out = []
        for p in (h.name, h.cls):
            if p:
                out.append(C.string_at(p).decode("utf-8", "replace"))
                self.x.XFree(p)
        return out

    def pid(self, w):
        kind, form, n, left, data = C.c_ulong(), C.c_int(), C.c_ulong(), C.c_ulong(), C.c_void_p()
        atom = self.x.XInternAtom(self.d, b"_NET_WM_PID", 0)
        self.x.XGetWindowProperty(
            self.d, w, atom, 0, 1, 0, 6, C.byref(kind), C.byref(form),  # 6: XA_CARDINAL
            C.byref(n), C.byref(left), C.byref(data),
        )
        if not data.value:
            return None
        got = C.cast(data, C.POINTER(C.c_ulong))[0] if n.value else None
        self.x.XFree(data)
        return got

    def attributes(self, w):
        a = Attributes()
        return a if self.x.XGetWindowAttributes(self.d, w, C.byref(a)) else None

    def size(self, w):
        a = self.attributes(w)
        return (a.width, a.height) if a else None

    def limits(self, w):
        """(smallest, largest) as WM_NORMAL_HINTS says them, None for one it does not name."""
        h, given = Hints(), C.c_long()
        if not self.x.XGetWMNormalHints(self.d, w, C.byref(h), C.byref(given)):
            return None, None
        return (
            (h.min_w, h.min_h) if h.flags & P_MIN else None,
            (h.max_w, h.max_h) if h.flags & P_MAX else None,
        )

    def resize(self, w, size):
        self.x.XResizeWindow(self.d, w, *size)
        self.x.XSync(self.d, 0)


def session_of(pid):
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8", errors="replace") as f:
            return int(f.read().rsplit(")", 1)[1].split()[3])
    except (OSError, ValueError, IndexError):
        return None


def alive(sid):
    return any(p.isdigit() and session_of(int(p)) == sid for p in os.listdir("/proc"))


def say(size):
    return f"{size[0]} x {size[1]}" if size else "none"


def find(x, sid, unmapped):
    """Cantus's largest window that shows (or any, with `unmapped`)."""
    best = None
    for w in x.tree(x.root):
        if "cantus" not in [c.lower() for c in x.classes(w)] or session_of(x.pid(w)) != sid:
            continue
        a = x.attributes(w)
        if a and (unmapped or a.map_state == 2):  # IsViewable
            if best is None or a.width * a.height > best[1]:
                best = (w, a.width * a.height)
    return best and best[0]


def check(o):
    x = X()
    screen = x.size(x.root)
    until = time.monotonic() + o.timeout
    splash = main = None
    while time.monotonic() < until:
        w = find(x, o.session, o.unmapped)
        if w:
            low, high = x.limits(w)
            if low and low[0] >= MAIN_MIN_W:
                main = w
                break
            if splash is None and low and low == high:
                splash = high
                print(f"the splash: {say(x.size(w))}, held at {say(high)}")
        elif not alive(o.session):
            print("the program ended before its main window came (its log is above)")
            return 2
        time.sleep(0.02)
    if main is None:
        print(f"no main window in {o.timeout:.0f} s (its log is above)")
        return 2
    # Its size and limits come in several requests: read them once they have settled.
    seen, since = None, time.monotonic()
    while time.monotonic() - since < 1.0 and time.monotonic() < until:
        now = (x.limits(main), x.size(main))
        if now != seen:
            seen, since = now, time.monotonic()
        time.sleep(0.05)
    (low, high), first = seen
    print(f"the main window: {say(first)}")
    print(f"WM_NORMAL_HINTS: smallest {say(low)}, largest {say(high)}")
    # What a window manager may give of what is asked, by the window's own word (ICCCM 4.1.2.3).
    want = tuple(o.size)
    if screen:
        want = (min(want[0], screen[0]), min(want[1], screen[1]))
    if low:
        want = (max(want[0], low[0]), max(want[1], low[1]))
    may = (min(want[0], high[0]), min(want[1], high[1])) if high else want
    x.resize(main, may)
    got = None
    for _ in range(50):
        got = x.size(main)
        if got == may:
            break
        time.sleep(0.1)
    time.sleep(1.0)  # and it stays: the program does not take it back
    got = x.size(main)
    print(f"asked {say(want)}; its limits allow {say(may)}; it is {say(got)}")
    if got is None:
        print("the window went away while it was resized")
        return 2
    if high and (high[0] < want[0] or high[1] < want[1]):
        print(f"FAULT: the window says {say(high)} is the largest it may be")
        return 1
    base = splash or (SPLASH_W, 0)
    if got[0] <= base[0] or got[1] <= base[1]:
        print("FAULT: it is no larger than the splash")
        return 1
    if got != may:
        print("its limits are free, but this X server did not give it the size asked for")
        return 2
    print("OK: it can be larger than the splash")
    return 0


def pretend(o):
    """A window that asks for what winit asks for: the splash's fixed size, then the main
    window's. Never mapped, so nothing appears on the screen."""
    x = X()
    w = x.x.XCreateSimpleWindow(x.d, x.root, 0, 0, 520, 320, 0, 0, 0)
    name = C.create_string_buffer(b"cantus")
    at = C.cast(name, C.c_void_p).value
    x.x.XSetClassHint(x.d, w, C.byref(ClassHint(at, at)))
    pid = C.c_ulong(os.getpid())
    atom = x.x.XInternAtom(x.d, b"_NET_WM_PID", 0)
    x.x.XChangeProperty(x.d, w, atom, 6, 32, 0, C.byref(pid), 1)

    def hints(low, high):
        h = Hints(flags=(P_MIN if low else 0) | (P_MAX if high else 0))
        h.min_w, h.min_h = low or (0, 0)
        h.max_w, h.max_h = high or (0, 0)
        x.x.XSetWMNormalHints(x.d, w, C.byref(h))
        x.x.XSync(x.d, 0)

    hints((520, 320), (520, 320))
    time.sleep(1.0)
    hints((960, 600), None if o.kind == "fixed" else (520, 320))
    x.resize(w, (1280, 800))
    time.sleep(60)
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = p.add_subparsers(dest="what", required=True)
    c = sub.add_parser("check")
    c.add_argument("--session", type=int, required=True)
    c.add_argument("--size", type=int, nargs=2, default=[1440, 900])
    c.add_argument("--timeout", type=float, default=90)
    c.add_argument("--unmapped", action="store_true")
    f = sub.add_parser("pretend")
    f.add_argument("--as", dest="kind", choices=["fixed", "before"], required=True)
    o, _ = p.parse_known_args()
    return check(o) if o.what == "check" else pretend(o)


if __name__ == "__main__":
    sys.exit(main())
