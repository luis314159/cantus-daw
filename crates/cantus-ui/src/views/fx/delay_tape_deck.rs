//! The tape echo's deck (round 51): the engraved plate with its three sections, and its four
//! dials — the note value (or the free time) as the hero, Feedback, Tone and Mix — on one row
//! of names, one line of centres and one row of wells.

use super::super::super::board::{self as bd, Map, Words};
use super::super::super::controls::{self, Size};
use super::super::super::frame;
use super::super::super::host::FxHost;
use super::super::super::modfx;
use super::super::note_name;
use super::{width, word, Hits};
use crate::kit::board::{self as part, ang, at};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::DelayInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::delay::sync;
use cantus_dsp::math;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use std::f32::consts::TAU;

/// The plate on the board.
const PLATE: (f32, f32, f32, f32) = (16.0, 380.0, 968.0, 227.0);
/// The three sections: from, to, what each printed rule gives up at its ends, the name.
const SECTIONS: [(f32, f32, [f32; 2], &str); 3] = [
    (32.0, 424.0, [10.0, 0.0], "face.delay.sec.time"),
    (452.0, 742.0, [0.0, 0.0], "face.delay.sec.repeats"),
    (770.0, 968.0, [0.0, 10.0], "face.delay.sec.output"),
];
/// The sections' rule, the captions' baseline, the wells' top and height.
const RULE: f32 = 398.0;
const CAPTION: f32 = 421.0;
const WELL: f32 = 569.0;
const WELL_H: f32 = 22.0;

/// The deck: the plate and what is printed on it, then the dials.
pub(super) fn deck(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    body: Rect,
    hits: &mut Hits,
) {
    let synced = host.spec().get("sync") >= 0.5;
    with_brush(&ui.painter_at(body), |b| {
        plate(b, m, p);
        for (x0, x1, inset, key) in SECTIONS {
            engraved(b, s, m, p, (x0, x1), inset, key);
        }
        captions(b, s, m, p, synced);
    });
    dials(host, ui, s, m, p, synced, hits);
}

/// The plate: its shadow, its lit top edge, its screws, the rules between the sections.
fn plate(b: &mut Brush, m: &Map, p: &DelayInk) {
    let k = m.k;
    let (x, y, w, h) = PLATE;
    let r = m.r(x, y, w, h);
    b.rrect_soft(
        r.translate(vec2(0.0, 2.5 * k)),
        m.s(7.0),
        Fill::Solid(with_alpha(p.black, p.shade)),
        4.0 * k,
    );
    let metal = [
        (0.0, mix(p.plate, p.white, 0.07)),
        (0.2, mix(p.plate, p.white, 0.025)),
        (1.0, mix(p.plate, p.black, 0.10)),
    ];
    b.rrect(r, m.s(7.0), Fill::Stops(&metal));
    b.rrect_stroke(r, m.s(7.0), k, p.plate_edge);
    let lit = with_alpha(p.white, if p.light { 0.9 } else { 0.12 });
    let (x0, x1) = (r.left() + m.s(7.0), r.right() - m.s(7.0));
    b.hline(x0, x1, r.top() + 1.2 * k, k, lit);
    for (cx, cy, turn) in [
        (x + 11.0, y + 11.0, 25.0f32),
        (x + w - 11.0, y + 11.0, 70.0),
        (x + 11.0, y + h - 11.0, 110.0),
        (x + w - 11.0, y + h - 11.0, 40.0),
    ] {
        let c = m.p(cx, cy);
        b.dot(c + vec2(0.0, 0.7 * k), 4.2 * k, with_alpha(p.black, 0.5));
        let steel = Fill::V(mix(p.screw, p.white, 0.35), mix(p.screw, p.black, 0.45));
        b.circle(c, 3.8 * k, steel);
        let slot = 2.7 * k * Vec2::angled(turn.to_radians());
        b.segment(c - slot, c + slot, 1.1 * k, p.screw_slot, false);
    }
    let light = with_alpha(p.white, if p.light { 0.7 } else { 0.04 });
    let (y0, y1) = (m.p(0.0, y + 34.0).y, m.p(0.0, y + h - 16.0).y);
    for between in SECTIONS.windows(2) {
        let line = b.snap_mid(m.p(0.5 * (between[0].1 + between[1].0), 0.0).x);
        b.vline(line, y0, y1, k, p.rule);
        b.vline(line + k, y0, y1, k, light);
    }
}

/// A section's name in the middle of its width, printed rules either side of it.
fn engraved(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    (x0, x1): (f32, f32),
    inset: [f32; 2],
    key: &str,
) {
    let words = Words::label(12.0, p.engrave);
    let (cx, c) = (0.5 * (x0 + x1), Align2::CENTER_CENTER);
    words.put(b, s, m, (cx, RULE + 4.0), x1 - x0 - 40.0, c, Src::Key(key));
    let clear = width(b, s, m, &words, Src::Key(key)) * 0.5 + 12.0;
    let line = b.snap_mid(m.p(0.0, RULE).y);
    for (from, to) in [(x0 + inset[0], cx - clear), (cx + clear, x1 - inset[1])] {
        b.hline(m.p(from, 0.0).x, m.p(to, 0.0).x, line, m.k, p.rule);
    }
}

/// The controls' names, on one line; the feel's over its keys, dimmer while the clock is free.
fn captions(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, synced: bool) {
    let name = |ink| Words::new(11.5, ink).strong().caps(1.38);
    let hero = if synced {
        "fx.delay.note"
    } else {
        "fx.delay.time"
    };
    let c = Align2::CENTER_CENTER;
    for (x, wide, key) in [
        (HERO.c.0, 200.0, hero),
        (FEEDBACK.c.0, 170.0, "fx.delay.feedback"),
        (TONE.c.0, 120.0, "fx.delay.tone"),
        (MIX.c.0, 104.0, "fx.mix"),
        (926.0, 100.0, "face.delay.sides"),
    ] {
        name(p.label).put(b, s, m, (x, CAPTION), wide, c, Src::Key(key));
    }
    let l = Align2::LEFT_CENTER;
    let clock = Src::Key("face.delay.clock");
    name(p.label).put(b, s, m, (232.0, CAPTION), 100.0, l, clock);
    let ink = if synced { p.label } else { p.dim };
    let feel = Src::Key("face.delay.feel");
    name(ink).put(b, s, m, (232.0, 487.0), 192.0, l, feel);
}

/// A dial's place on the board.
#[derive(Copy, Clone)]
struct Seat {
    /// Its centre and its knob's radius.
    c: (f32, f32),
    r: f32,
    /// Its well's width.
    well: f32,
    /// Its cell, down to its well's foot: width, height, top.
    cell: (f32, f32, f32),
}

const HERO: Seat = Seat {
    c: (122.0, 503.0),
    r: 50.0,
    well: 84.0,
    cell: (168.0, 164.0, 427.0),
};
const FEEDBACK: Seat = Seat {
    c: (536.0, 501.0),
    r: 38.0,
    well: 84.0,
    cell: (130.0, 156.0, 435.0),
};
const TONE: Seat = Seat {
    c: (674.0, 501.0),
    r: 30.0,
    well: 84.0,
    cell: (120.0, 156.0, 435.0),
};
const MIX: Seat = Seat {
    c: (818.0, 501.0),
    r: 30.0,
    well: 72.0,
    cell: (104.0, 156.0, 435.0),
};

impl Seat {
    fn on(&self, m: &Map) -> Rect {
        let (w, h, top) = self.cell;
        m.r(self.c.0 - 0.5 * w, top, w, h)
    }

    /// The well in the dial's cell: where its value is typed.
    fn value(&self, rect: Rect) -> Rect {
        let (w, _, top) = self.cell;
        let k = rect.width() / w;
        let corner = pos2(
            rect.center().x - 0.5 * self.well * k,
            rect.top() + (WELL - top) * k,
        );
        Rect::from_min_size(corner, vec2(self.well, WELL_H) * k)
    }
}

fn hero_value(rect: Rect, _s: &Style) -> Rect {
    HERO.value(rect)
}

fn feedback_value(rect: Rect, _s: &Style) -> Rect {
    FEEDBACK.value(rect)
}

fn tone_value(rect: Rect, _s: &Style) -> Rect {
    TONE.value(rect)
}

fn mix_value(rect: Rect, _s: &Style) -> Rect {
    MIX.value(rect)
}

/// A dial's printed scale: its long marks with their words, its short ones, and where its
/// value's arc starts (none: the word of the value is lit instead).
struct Scale<'a> {
    marks: &'a [(f32, &'a str)],
    minor: &'a [f32],
    arc: Option<f32>,
}

/// A dial as the board draws it: its printed scale, its value's arc, the skirted knob, its
/// readout in its well, and the marks every board knob carries (4 points clear of the words).
#[allow(clippy::too_many_arguments)]
fn paint_dial(
    b: &mut Brush,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &DelayInk,
    m: &Map,
    seat: &Seat,
    scale: &Scale<'_>,
) {
    let Some(look) = bd::look(l) else {
        return;
    };
    let (k, r) = (m.k, seat.r);
    let v = look.value.clamp(0.0, 1.0);
    printed(b, s, m, p, seat, scale, v);
    let c = m.p(seat.c.0, seat.c.1);
    if let Some(from) = scale.arc.filter(|from| (v - from).abs() > 1e-3) {
        let (a, z) = (ang(v.min(from)), ang(v.max(from)));
        b.arc(c, (r + 3.2) * k, a, z, 3.0 * k, p.acc, true);
    }
    knob(b, c, r * k, v, r > 34.0, p, k);
    if st.hovered || st.active {
        b.circle_stroke(c, (r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    readout(b, s, m, p, seat, l.value);
    bd::marks(b, c, (r + 4.0) * k, s, st, l);
}

/// The scale round a dial: each long mark's word set out by its own half width, the one the
/// dial stands on lit when no arc says the value.
fn printed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    seat: &Seat,
    scale: &Scale<'_>,
    v: f32,
) {
    let (k, r) = (m.k, seat.r);
    let o = m.p(seat.c.0, seat.c.1);
    let tick = |b: &mut Brush, v: f32, long: f32, w: f32, ink: Color32| {
        let a = ang(v);
        let (near, far) = (at(o, (r + 6.0) * k, a), at(o, (r + long) * k, a));
        b.segment(near, far, w * k, ink, false);
    };
    for v in scale.minor {
        tick(b, *v, 9.5, 1.0, with_alpha(p.scale, 0.8));
    }
    for (mark, text) in scale.marks {
        let lit = scale.arc.is_none() && (mark - v).abs() < 1e-3;
        let (line, ink, words) = if lit {
            (2.2, p.acc, Words::new(11.5, p.acc_t).mono_semibold())
        } else {
            (1.3, p.scale, Words::new(11.0, p.scale).mono_strong())
        };
        tick(b, *mark, 11.5, line, ink);
        let (sn, cs) = math::sin_cos(ang(*mark));
        let fs = words.size;
        let hw = 0.3 * fs * text.chars().count() as f32;
        let rr = r + 15.0 + cs.abs() * hw + sn.abs() * fs * 0.42;
        let to = (seat.c.0 + rr * cs, seat.c.1 + rr * sn + fs * 0.36);
        let mid = Align2::CENTER_CENTER;
        words.put(b, s, m, to, 2.0 * hw + 10.0, mid, Src::Str(text));
    }
}

/// A value in its dial's well: the number and its unit set apart, the pair in the middle.
fn readout(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, seat: &Seat, text: &str) {
    let (k, radius, cx) = (m.k, m.s(3.5), seat.c.0);
    let r = m.r(cx - 0.5 * seat.well, WELL, seat.well, WELL_H);
    b.rrect(r, radius, Fill::Solid(p.well));
    b.rrect_stroke(r, radius, k, p.well_edge);
    let lit = with_alpha(p.white, if p.light { 0.8 } else { 0.10 });
    let (x0, x1) = (r.left() + m.s(4.0), r.right() - m.s(4.0));
    b.hline(x0, x1, r.bottom() + 0.6 * k, k, lit);
    let (number, unit) = bd::split(text);
    let big = Words::new(14.0, p.ink).mono_strong();
    let small = Words::new(11.0, p.dim).weight(Weight::Medium);
    let first = width(b, s, m, &big, Src::Str(number));
    let rest = if unit.is_empty() {
        0.0
    } else {
        3.0 + width(b, s, m, &small, Src::Str(unit))
    };
    let (x, y) = (cx - 0.5 * (first + rest), WELL + 0.5 * WELL_H + 4.9);
    word(b, s, m, &big, (x, y), Src::Str(number));
    if !unit.is_empty() {
        word(b, s, m, &small, (x + first + 3.0, y), Src::Str(unit));
    }
}

/// A ring lit from above as one piece of metal: `ink(t)` its colour from its top (0) to its
/// foot (1), feathered a pixel.
fn lit_ring(b: &mut Brush, c: Pos2, r: f32, w: f32, ink: impl Fn(f32) -> Color32) {
    const ROUND: usize = 56;
    let h = 0.5 * b.px();
    let core = (0.5 * w - h).max(0.0);
    b.grid(ROUND + 1, 4, |i, j| {
        let (sn, cs) = math::sin_cos(TAU * (i % ROUND) as f32 / ROUND as f32);
        let color = ink(0.5 + 0.5 * sn);
        let (r, color) = match j {
            0 => (r - 0.5 * w - h, Color32::TRANSPARENT),
            1 => (r - core, color),
            2 => (r + core, color),
            _ => (r + 0.5 * w + h, Color32::TRANSPARENT),
        };
        (c + r * vec2(cs, sn), color)
    });
}

/// The colour at `t` on three stops: `mid` the middle one's place.
fn three(t: f32, mid: f32, [a, m, z]: [Color32; 3]) -> Color32 {
    if t < mid {
        mix(a, m, t / mid)
    } else {
        mix(m, z, (t - mid) / (1.0 - mid))
    }
}

/// The skirted knob at `v`: a satin black skirt, a nickel band lit from above, a fluted cap
/// with a shallow dish, and one ivory line from the cap to the skirt's edge.
fn knob(b: &mut Brush, c: Pos2, r: f32, v: f32, large: bool, p: &DelayInk, k: f32) {
    let skirt = p.skirt;
    let up = |by: f32| mix(skirt, p.white, by);
    let down = |by: f32| mix(skirt, p.black, by);
    part::round_shadow(b, c, r, 3.0 * k, p.black, 0.6);
    let satin = [(0.0, up(0.26)), (0.5, up(0.05)), (1.0, down(0.45))];
    b.circle(c, r, Fill::Stops(&satin));
    lit_ring(b, c, r - 0.7 * k, k, |t| {
        let a = if t < 0.5 {
            0.42 - 0.64 * t
        } else {
            0.10 - 0.10 * (t - 0.5)
        };
        with_alpha(p.white, a)
    });
    // The nickel band, and the dark line where it meets the cap.
    let band = (2.6 * k).max(0.075 * r);
    let nickel = [p.band0, p.band1, p.band2];
    lit_ring(b, c, 0.80 * r, band, |t| three(t, 0.45, nickel));
    let inner = 0.80 * r - 0.5 * band - 0.5 * k;
    b.circle_stroke(c, inner, k, with_alpha(p.black, 0.6));
    // The fluted cap: one piece of the skirt's own black, lit from above.
    let cap = 0.72 * r;
    let flutes = if large { 24 } else { 18 };
    let around = flutes * 6;
    let feather = 0.5 * b.px();
    let metal = [up(0.30), up(0.08), down(0.35)];
    let shade = |y: f32| three((0.5 + 0.5 * y / cap).clamp(0.0, 1.0), 0.55, metal);
    b.grid(around + 1, 3, |i, j| {
        let a = TAU * (i % around) as f32 / around as f32;
        let edge = cap * (0.968 + 0.032 * math::cos(a * flutes as f32));
        let out = match j {
            0 => 0.76 * cap,
            1 => edge - feather,
            _ => edge + feather,
        };
        let q = out * Vec2::angled(a);
        let ink = if j == 2 {
            Color32::TRANSPARENT
        } else {
            shade(q.y)
        };
        (c + q, ink)
    });
    // The dish: its rim dark above and lit below, its floor lit from the upper left.
    let dish = 0.80 * cap;
    b.circle(c, dish, Fill::V(down(0.30), up(0.20)));
    const WAYS: usize = 32;
    let floor = dish - 1.2 * k;
    let spot = vec2(-0.1, -0.5) * floor;
    let steps = [
        0.0,
        0.35 * floor,
        0.7 * floor,
        floor - feather,
        floor + feather,
    ];
    b.grid(WAYS + 1, steps.len(), |i, j| {
        let q = steps[j] * Vec2::angled(TAU * (i % WAYS) as f32 / WAYS as f32);
        let t = ((q - spot).length() / (1.6 * floor)).min(1.0);
        let ink = if j + 1 == steps.len() {
            Color32::TRANSPARENT
        } else {
            mix(up(0.17), up(0.03), t)
        };
        (c + q, ink)
    });
    // The index: one ivory line on its shade.
    let a = ang(v);
    let from = at(c, 0.62 * dish, a);
    let (dark, light) = ((3.6 * k).max(0.10 * r), (2.4 * k).max(0.062 * r));
    let under = with_alpha(p.black, 0.5);
    b.segment(from, at(c, r - 2.2 * k, a), dark, under, false);
    b.segment(from, at(c, r - 2.4 * k, a), light, p.index, true);
}

/// Where `ms` stands on the free time's scale: 1 to 2 000 ms, by ratio.
fn time_at(ms: f32) -> f32 {
    math::ln(ms) / math::ln(2_000.0)
}

/// Where `hz` stands on the tone's: 200 Hz to 20 kHz, by ratio.
fn tone_at(hz: f32) -> f32 {
    math::ln(hz / 200.0) / math::ln(100.0)
}

/// The four dials: the note value (with the song's clock: its base, the feel kept) or the time
/// in milliseconds, Feedback, Tone — its arc from the open end, what is taken off — and Mix.
fn dials(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    synced: bool,
    hits: &mut Hits,
) {
    hits.note = HERO.on(m);
    if synced {
        let marks: [(f32, &str); 9] = std::array::from_fn(|i| (i as f32 / 8.0, note_name(3 * i)));
        let scale = Scale {
            marks: &marks,
            minor: &[],
            arc: None,
        };
        let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            paint_dial(b, s, st, l, p, m, &HERO, &scale);
        };
        note_dial(ui, s, host, hits.note, &paint);
    } else {
        let marks = [
            (0.0, "1"),
            (time_at(10.0), "10"),
            (time_at(50.0), "50"),
            (time_at(100.0), "100"),
            (time_at(200.0), "200"),
            (time_at(500.0), "500"),
            (1.0, "2000"),
        ];
        let scale = Scale {
            marks: &marks,
            minor: &[time_at(3.0), time_at(20.0), time_at(1_000.0)],
            arc: Some(0.0),
        };
        let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            paint_dial(b, s, st, l, p, m, &HERO, &scale);
        };
        let r = hits.note;
        bd::knob(
            ui,
            s,
            host,
            "time_ms",
            &modfx::ms_pill,
            r,
            hero_value,
            &paint,
        );
    }
    hits.feedback = FEEDBACK.on(m);
    let of = |v: f32| v / 95.0;
    let scale = Scale {
        marks: &[
            (0.0, "0"),
            (of(25.0), "25"),
            (of(50.0), "50"),
            (of(75.0), "75"),
            (1.0, "95"),
        ],
        minor: &[of(12.5), of(37.5), of(62.5), of(85.0)],
        arc: Some(0.0),
    };
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        paint_dial(b, s, st, l, p, m, &FEEDBACK, &scale);
    };
    let (r, value) = (hits.feedback, feedback_value);
    bd::knob(ui, s, host, "feedback", &modfx::pct_pill, r, value, &paint);
    hits.tone = TONE.on(m);
    let scale = Scale {
        marks: &[
            (0.0, "200"),
            (tone_at(1_000.0), "1k"),
            (tone_at(5_000.0), "5k"),
            (1.0, "20k"),
        ],
        minor: &[tone_at(500.0), tone_at(2_000.0), tone_at(10_000.0)],
        arc: Some(1.0),
    };
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        paint_dial(b, s, st, l, p, m, &TONE, &scale);
    };
    let r = hits.tone;
    bd::knob(
        ui,
        s,
        host,
        "tone_hz",
        &modfx::hz_pill,
        r,
        tone_value,
        &paint,
    );
    hits.mix = MIX.on(m);
    let scale = Scale {
        marks: &[(0.0, "0"), (0.5, "50"), (1.0, "100")],
        minor: &[0.25, 0.75],
        arc: Some(0.0),
    };
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        paint_dial(b, s, st, l, p, m, &MIX, &scale);
    };
    let r = hits.mix;
    bd::knob(ui, s, host, "mix", &modfx::pct_pill, r, mix_value, &paint);
}

/// The note dial with the song's clock: a cell on the note's base (1/64 … 4/1, nine steps)
/// with every gesture of the kit's cell, written back as `note` = base × 3 + feel, the feel
/// kept — one undo step per gesture.
fn note_dial(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, r: Rect, paint: bd::Paint<'_>) {
    let spec = host.spec();
    let Some(info) = spec.param("note") else {
        return;
    };
    let note = sync::note_index(spec.get("note"));
    let (base, feel) = (note / 3, note % 3);
    let pill = move |v: f32, b: &mut String| {
        let base = (v.round().max(0.0) as usize).min(8);
        b.push_str(note_name(3 * base + feel));
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::new(base as f32, 0.0..=8.0, (sync::DEFAULT_NOTE / 3) as f32)
        .stepped(true)
        .label(Src::Key(info.label_key))
        .name(frame::tr(info.label_key))
        .format(&pill)
        .size(Size::M)
        .face(controls::Face {
            size: r.size() / s.k,
            value: hero_value,
            paint,
        })
        .show_in(&mut c, s, host, "note");
    if let Some(v) = out.changed {
        let base = (v.round().max(0.0) as usize).min(8);
        host.set("note", (3 * base + feel) as f32, Some("note"));
    }
    if out.done {
        host.end_gesture();
    }
}
