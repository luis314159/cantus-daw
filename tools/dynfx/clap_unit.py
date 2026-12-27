"""A small CLAP host: one of Cantus's own plug-ins, as released, over a stereo buffer. It is how a
study hears the unit itself without a build (docs/round51/tonsor-guard.md). ctypes only; no editor,
no threads.

    unit = Unit("…/Cantus Tonsor.clap", 48_000)
    unit.set(**{"Drive": 8, "True peak": 1})   # by the parameter's English name
    l, r = unit.run([l, r])                    # its latency taken back
"""
import ctypes as c

import numpy as np

P, F = c.c_void_p, c.CFUNCTYPE


class Version(c.Structure):
    _fields_ = [("v", c.c_uint32 * 3)]


class Entry(c.Structure):
    _fields_ = [("version", Version), ("init", F(c.c_bool, c.c_char_p)), ("deinit", F(None)),
                ("get_factory", F(P, c.c_char_p))]


class Factory(c.Structure):
    _fields_ = [("count", F(c.c_uint32, P)), ("descriptor", F(P, P, c.c_uint32)),
                ("create", F(P, P, P, c.c_char_p))]


class Host(c.Structure):
    _fields_ = [("version", Version), ("data", P)] + [(n, c.c_char_p) for n in ("name", "vendor", "url", "ver")] + [
        ("get_extension", F(P, P, c.c_char_p)), ("restart", F(None, P)), ("process", F(None, P)),
        ("callback", F(None, P))]


class Plugin(c.Structure):
    _fields_ = [("desc", P), ("data", P), ("init", F(c.c_bool, P)), ("destroy", F(None, P)),
                ("activate", F(c.c_bool, P, c.c_double, c.c_uint32, c.c_uint32)), ("deactivate", F(None, P)),
                ("start", F(c.c_bool, P)), ("stop", F(None, P)), ("reset", F(None, P)),
                ("process", F(c.c_int32, P, P)), ("extension", F(P, P, c.c_char_p)), ("main", F(None, P))]


class Buffer(c.Structure):
    _fields_ = [("data32", P), ("data64", P), ("channels", c.c_uint32), ("latency", c.c_uint32),
                ("constant", c.c_uint64)]


class InEvents(c.Structure):
    _fields_ = [("ctx", P), ("size", F(c.c_uint32, P)), ("get", F(P, P, c.c_uint32))]


class OutEvents(c.Structure):
    _fields_ = [("ctx", P), ("push", F(c.c_bool, P, P))]


class Process(c.Structure):
    _fields_ = [("time", c.c_int64), ("frames", c.c_uint32), ("transport", P), ("inputs", P), ("outputs", P),
                ("n_in", c.c_uint32), ("n_out", c.c_uint32), ("ev_in", P), ("ev_out", P)]


class ParamValue(c.Structure):
    _fields_ = [("size", c.c_uint32), ("at", c.c_uint32), ("space", c.c_uint16), ("kind", c.c_uint16),
                ("flags", c.c_uint32), ("id", c.c_uint32), ("cookie", P), ("note", c.c_int32), ("port", c.c_int16),
                ("channel", c.c_int16), ("key", c.c_int16), ("value", c.c_double)]


class ParamInfo(c.Structure):
    _fields_ = [("id", c.c_uint32), ("flags", c.c_uint32), ("cookie", P), ("name", c.c_char * 256),
                ("module", c.c_char * 1024), ("lo", c.c_double), ("hi", c.c_double), ("default", c.c_double)]


class Params(c.Structure):
    _fields_ = [("count", F(c.c_uint32, P)), ("info", F(c.c_bool, P, c.c_uint32, P))]


class Latency(c.Structure):
    _fields_ = [("get", F(c.c_uint32, P))]


class Unit:
    BLOCK = 512

    def __init__(self, path, rate):
        self.lib = c.CDLL(path)
        entry = Entry.in_dll(self.lib, "clap_entry")
        assert entry.init(path.encode())
        self.factory = c.cast(entry.get_factory(b"clap.plugin-factory"), c.POINTER(Factory)).contents
        at = c.addressof(self.factory)
        name = c.cast(self.factory.descriptor(at, 0) + c.sizeof(Version) + 4, c.POINTER(c.c_char_p))[0]
        nothing = [F(P, P, c.c_char_p)(lambda *_: None)] + [F(None, P)(lambda *_: None) for _ in range(3)]
        self.host = Host(Version((c.c_uint32 * 3)(1, 2, 0)), None, b"study", b"", b"", b"1", *nothing)
        self.p = self.factory.create(at, c.addressof(self.host), name)
        self.f = c.cast(self.p, c.POINTER(Plugin)).contents
        assert self.f.init(self.p)
        ext = c.cast(self.f.extension(self.p, b"clap.params"), c.POINTER(Params)).contents
        self.params, self.values, self.rate = {}, {}, rate
        for i in range(ext.count(self.p)):
            info = ParamInfo()
            ext.info(self.p, i, c.addressof(info))
            self.params[info.name.decode()] = (info.id, info.cookie, info.lo, info.hi, info.default)

    def set(self, **values):
        for name, v in values.items():
            assert name in self.params, (name, list(self.params))
            self.values[name] = float(v)

    def latency(self):
        return c.cast(self.f.extension(self.p, b"clap.latency"), c.POINTER(Latency)).contents.get(self.p)

    def run(self, xs, settle=0.5):
        """`xs` through the unit as set, after `settle` seconds of silence for its glides. The latency
        is measured by how far the output must move to stand on the input's length."""
        n, quiet = self.BLOCK, int(settle * self.rate)
        assert self.f.activate(self.p, float(self.rate), n, n) and self.f.start(self.p)
        events = [ParamValue(c.sizeof(ParamValue), 0, 0, 5, 0, i, k, -1, -1, -1, -1, self.values[name])
                  for name, (i, k, *_) in self.params.items() if name in self.values]
        first = [True]
        size = F(c.c_uint32, P)(lambda _: len(events) if first[0] else 0)
        get = F(P, P, c.c_uint32)(lambda _, i: c.addressof(events[i]))
        push = F(c.c_bool, P, P)(lambda *_: True)
        ein, eout = InEvents(None, size, get), OutEvents(None, push)
        long = quiet + len(xs[0]) + self.rate
        long += -long % n
        x = np.zeros((2, long), np.float32)
        for ch in range(2):
            x[ch, quiet:quiet + len(xs[0])] = xs[ch]
        y = np.zeros_like(x)
        late = None
        for at in range(0, long, n):
            pi = (P * 2)(*[x[ch, at:].ctypes.data for ch in range(2)])
            po = (P * 2)(*[y[ch, at:].ctypes.data for ch in range(2)])
            bi, bo = (Buffer(c.addressof(q), None, 2, 0, 0) for q in (pi, po))
            pr = Process(at, n, None, c.addressof(bi), c.addressof(bo), 1, 1, c.addressof(ein), c.addressof(eout))
            assert self.f.process(self.p, c.addressof(pr)) != 0
            first[0] = False
        late = self.latency()
        self.f.stop(self.p)
        self.f.deactivate(self.p)
        self.late = late
        at = quiet + late
        return [v[at:at + len(xs[0])].astype(float) for v in y]
