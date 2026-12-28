//! The wheel's dial: the turned silver bezel, the night-blue glass with its turned marks,
//! the voices' delays going round it (the centre ring 0 ms, the outer the display's
//! longest), their bucket-brigade beads and the playhead, and Mix as the hub — with the
//! correlation arc down the dial's right flank.

use super::super::super::controls::{self, Cell};
use super::super::super::host::FxHost;
use super::super::super::{frame, modfx};
use super::{Map, Pal, Words};
use crate::kit::cell::{CellLook, Control};
use crate::kit::color::{mix, with_alpha};
use crate::kit::knob::KnobLook;
use crate::kit::skin::Weight;
use crate::kit::text::{Src, UNIT_GAP};
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use cantus_dsp::concentus::{ConcentusSettings, Mode};
use cantus_dsp::modfx_clock::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use std::fmt::Write as _;

/// The dial on the board: its centre and radii.
pub(super) const CX: f32 = 500.0;
pub(super) const CY: f32 = 265.0;
const R_BEZEL: f32 = 226.0;
const R_GLASS: f32 = 209.0;
/// 0 ms and the display's longest delay.
const R_IN: f32 = 98.0;
const R_OUT: f32 = 196.0;
/// The correlation arc's radius.
const R_CORR: f32 = 241.0;
/// Points round a voice's line (two cycles), and the beads on it.
const N: usize = 240;
const BEADS: usize = 96;
/// The hub's cell on the board.
const HUB: f32 = 160.0;

/// How the free LFO runs: in Hz, or on a note of the song.
#[derive(Copy, Clone, Debug)]
enum Rate {
    Hz(f32),
    Note(usize),
}

/// The point at `deg` degrees (0 right, clockwise on screen) and radius `r`.
pub(super) fn polar(c: Pos2, r: f32, deg: f32) -> Pos2 {
    c + Vec2::angled(deg.to_radians()) * r
}

/// The colour at `t` of ascending stops.
fn stops_at(stops: &[(f32, Color32)], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t <= t1 {
            return mix(c0, c1, (t - t0) / (t1 - t0).max(1e-6));
        }
    }
    stops[stops.len() - 1].1
}

/// A ring from `r0` to `r1` (`r0` 0: a disc) coloured point by point by a gradient across
/// the circle of radius `r1`: from the fraction `a` of its box to the fraction `z`, its
/// edges feathered.
#[allow(clippy::too_many_arguments)]
fn ring(
    b: &mut Brush,
    c: Pos2,
    (r0, r1): (f32, f32),
    n: usize,
    stops: &[(f32, Color32)],
    a: Vec2,
    z: Vec2,
) {
    let min = c - Vec2::splat(r1);
    let d = z - a;
    let colour = |p: Pos2| {
        let u = (p - min) / (2.0 * r1) - a;
        stops_at(stops, (u.x * d.x + u.y * d.y) / d.length_sq().max(1e-6))
    };
    for i in 0..n {
        let (d0, d1) = (
            Vec2::angled(std::f32::consts::TAU * i as f32 / n as f32),
            Vec2::angled(std::f32::consts::TAU * (i + 1) as f32 / n as f32),
        );
        let (i0, i1) = (c + d0 * r0, c + d1 * r0);
        let (o0, o1) = (c + d0 * r1, c + d1 * r1);
        let (ci0, ci1, co0, co1) = (colour(i0), colour(i1), colour(o0), colour(o1));
        b.shaded_tri([i0, o0, o1], [ci0, co0, co1]);
        b.shaded_tri([i0, o1, i1], [ci0, co1, ci1]);
        b.edge(o0, o1, co0, co1, d0 + d1);
        if r0 > 0.0 {
            b.edge(i0, i1, ci0, ci1, -(d0 + d1));
        }
    }
}

/// A voice's radius for a delay of `d` ms under a scale that ends at `top` ms.
fn radius(d: f32, top: f32) -> f32 {
    R_IN + (R_OUT - R_IN) * (d / top.max(1e-3)).clamp(0.0, 1.0)
}

/// How many voices the dial draws.
pub(super) fn voices(cs: &ConcentusSettings) -> usize {
    super::super::curves(cs).min(4)
}

/// The dial, its voices, the hub and the correlation arc.
#[allow(clippy::too_many_arguments)]
pub(super) fn dial(
    host: &mut dyn FxHost,
    st: &mut super::super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) {
    let c = m.p(CX, CY);
    let k = m.k;
    let top = super::super::scale_top(st, cs);
    st.wheel.hits.glass = Rect::from_center_size(c, Vec2::splat(2.0 * m.s(R_GLASS)));
    st.display = Some(st.wheel.hits.glass);
    let spec = host.spec();
    // The free LFO's rate, or the note it follows.
    let rate = if modfx::synced(host) {
        Rate::Note((spec.get("div").round().max(0.0) as usize).min(modfx::DIV_KEYS.len() - 1))
    } else {
        Rate::Hz(spec.get("rate"))
    };
    let seen = tel[tel::BLOCKS] > 0.0;
    let phase = tel[tel::PHASE_L].clamp(0.0, 1.0);
    with_brush(ui.painter(), |b| {
        // The bezel, glass, marks and every voice's line depend on the settings, the scale
        // and the colours only: tessellated once, painted again from the kept geometry.
        // Mix moves no line.
        let mut cs0 = *cs;
        cs0.mix = 0.0;
        let key = super::BodyKey {
            pal: pal.clone(),
            at: [
                m.o.x.to_bits(),
                m.o.y.to_bits(),
                m.k.to_bits(),
                s.t.depth.to_bits(),
            ],
            cs: cs0,
            top,
        };
        let kept = matches!(&st.wheel.body, Some((k, baked)) if *k == key && b.replay(baked));
        if !kept {
            let baked = b.record(|b| {
                glass(b, s, m, pal, c);
                lines(b, m, pal, c, cs, top);
            });
            st.wheel.body = Some((key, baked));
        }
        if let Some(ph) = seen.then_some(phase) {
            head(b, m, pal, c, cs, top, ph);
        }
        scale_words(b, st, s, m, pal, top);
        words(b, st, s, m, pal, cs, rate, tel);
    });
    hub(host, ui, s, m, pal, st);
    if cs.mix == 0.0 {
        with_brush(ui.painter(), |b| {
            let at = m.p(CX, 373.0);
            let w = Words::new(12.0, pal.dim);
            let plate = Rect::from_center_size(at, vec2(262.0, 22.0) * k);
            b.rrect(
                b.snap_rect(plate),
                11.0 * k,
                Fill::Solid(with_alpha(pal.glass[0], 0.94)),
            );
            w.put(
                b,
                s,
                m,
                (CX, 377.0),
                256.0,
                Align2::CENTER_CENTER,
                Src::Key("concentus.idle"),
            );
        });
    }
}

/// The bezel's shadow and silver, the glass, the turned marks and the scale's rings.
fn glass(b: &mut Brush, s: &Style, m: &Map, pal: &Pal, c: Pos2) {
    let k = m.k;
    let depth = s.t.depth.clamp(0.35, 1.5);
    // Its shadow on the room.
    for (i, (dr, a)) in [(13.0, 0.08), (8.0, 0.13), (4.0, 0.21)].iter().enumerate() {
        b.circle(
            c + vec2(0.0, (5.0 + i as f32) * k),
            m.s(R_BEZEL + dr * 0.5),
            Fill::Solid(with_alpha(
                pal.shadow,
                a * depth * if pal.dark { 1.0 } else { 0.5 },
            )),
        );
    }
    let [hi, mid, lit, deep] = pal.bezel;
    // r51 faces8 fix: the steel's own colour under its gradient mesh, half a point inside its
    // feathered edge, so no pixel between two of its 160 segments can show the room (a dark
    // pixel at 45°, 1312,842 of the 200 % sheet, in all three themes).
    b.circle(c, m.s(R_BEZEL - 0.5), Fill::Solid(mid));
    ring(
        b,
        c,
        (m.s(R_GLASS + 4.0), m.s(R_BEZEL)),
        160,
        &[(0.0, hi), (0.45, mid), (0.72, lit), (1.0, deep)],
        vec2(0.15, 0.0),
        vec2(0.85, 1.0),
    );
    ring(
        b,
        c,
        (m.s(R_GLASS - 1.0), m.s(R_GLASS + 4.0)),
        160,
        &[(0.0, deep), (1.0, hi)],
        vec2(0.0, 0.0),
        vec2(0.0, 1.0),
    );
    // The glass's rim: a feathered disc in its edge colour, the gradient a point inside it,
    // so the dark glass blends into the steel instead of stepping (the gradient's mesh has
    // no feather of its own; the coordinator's 200 % look, r51 faces8).
    b.dot(c, m.s(R_GLASS), pal.glass[1]);
    b.radial(
        Rect::from_center_size(c, Vec2::splat(2.0 * m.s(R_GLASS))),
        c,
        Vec2::splat(m.s(R_GLASS - 1.0)),
        &[
            (0.0, pal.glass[0]),
            (0.7, pal.glass[0]),
            (1.0, pal.glass[1]),
        ],
        24,
    );
    // Turned marks: two cycles in a turn, a tick every eighth of a cycle.
    for i in 0..64 {
        let a = -90.0 + i as f32 * 360.0 / 64.0;
        let major = i % 16 == 0;
        let r0 = R_OUT + if major { 2.0 } else { 7.0 };
        b.segment(
            polar(c, m.s(r0), a),
            polar(c, m.s(R_GLASS - 3.0), a),
            m.s(if major { 1.4 } else { 1.0 }),
            with_alpha(pal.ring, if major { 0.34 } else { 0.16 }),
            false,
        );
    }
    for a in [-90.0, 0.0, 90.0, 180.0] {
        b.segment(
            polar(c, m.s(R_IN), a),
            polar(c, m.s(R_OUT), a),
            m.s(1.0),
            with_alpha(pal.ring, 0.10),
            false,
        );
    }
    for (r, a) in [(R_IN, 0.18), ((R_IN + R_OUT) * 0.5, 0.09), (R_OUT, 0.18)] {
        b.circle_stroke(c, m.s(r), m.s(1.0), with_alpha(pal.ring, a));
    }
}

/// Every voice round the dial: the delays it plays and its beads.
fn lines(b: &mut Brush, m: &Map, pal: &Pal, c: Pos2, cs: &ConcentusSettings, top: f32) {
    let n = voices(cs);
    // The delays once, at every point of the two cycles (every voice's are read at once).
    let mut all = [[0.0f32; 4]; N];
    for (j, d) in all.iter_mut().enumerate() {
        *d = super::super::delays_at(cs, 2.0 * j as f64 / N as f64);
    }
    let angle = |j: f32| -90.0 + 360.0 * j / N as f32;
    let mut inner = [Pos2::ZERO; N + 1];
    for (j, p) in inner.iter_mut().enumerate() {
        *p = polar(c, m.s(R_IN), angle(j as f32));
    }
    #[allow(clippy::needless_range_loop)] // `i` picks one voice out of every phase's row
    for i in 0..n {
        let mut pts = [Pos2::ZERO; N + 1];
        for (j, p) in pts.iter_mut().enumerate() {
            *p = polar(c, m.s(radius(all[j % N][i], top)), angle(j as f32));
        }
        let col = pal.voice[i];
        if i == 0 {
            b.between(&pts, &inner, with_alpha(col, 0.13));
        }
        let a = if i < 2 { 0.95 } else { 0.7 };
        let w = m.s(1.8);
        b.polyline(&pts, w, with_alpha(col, a));
        // The seam at the top.
        b.dot(pts[0], w * 0.5, with_alpha(col, a));
        for bead in 0..BEADS {
            let at = bead as f32 * N as f32 / BEADS as f32;
            let j = at as usize;
            let d = all[j % N][i] + (all[(j + 1) % N][i] - all[j % N][i]) * at.fract();
            let p = polar(c, m.s(radius(d, top)), angle(at));
            let r = if i < 2 { 2.3 } else { 1.7 };
            b.dot(p, m.s(r), with_alpha(col, if i < 2 { 1.0 } else { 0.8 }));
        }
    }
}

/// The hand and a head on each line, while the unit plays.
fn head(b: &mut Brush, m: &Map, pal: &Pal, c: Pos2, cs: &ConcentusSettings, top: f32, ph: f32) {
    let n = voices(cs);
    let a = -90.0 + 180.0 * ph;
    b.segment(
        polar(c, m.s(76.0), a),
        polar(c, m.s(R_GLASS - 2.0), a),
        m.s(1.6),
        with_alpha(pal.text, 0.9),
        false,
    );
    let now = super::super::delays_at(cs, f64::from(ph));
    for (i, d) in now.iter().enumerate().take(n) {
        let p = polar(c, m.s(radius(*d, top)), a);
        b.dot(p, m.s(8.0), with_alpha(pal.voice[i], 0.25));
        b.dot(p, m.s(5.1), pal.voice[i]);
        b.dot(p, m.s(3.3), pal.text);
    }
}

/// "0 ms" and the longest delay, on small plates so no line runs under them.
fn scale_words(
    b: &mut Brush,
    st: &mut super::super::State,
    s: &Style,
    m: &Map,
    pal: &Pal,
    top: f32,
) {
    let w = Words::new(10.0, pal.dim).mono();
    for (r, longest) in [(R_IN - 11.0, false), (R_OUT - 1.0, true)] {
        let y = CY - r;
        b.rrect(
            b.snap_rect(m.r(CX - 24.0, y - 8.0, 48.0, 15.0)),
            m.s(7.0),
            Fill::Solid(pal.glass[0]),
        );
        let buf = &mut st.wheel.buf;
        buf.clear();
        if longest {
            let _ = write!(buf, "{top:.1} ms");
        } else {
            buf.push_str("0 ms");
        }
        w.put(
            b,
            s,
            m,
            (CX, y + 3.5),
            48.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
}

/// The dial's words outside the glass: what it shows, the rate and the voices' names.
#[allow(clippy::too_many_arguments)]
fn words(
    b: &mut Brush,
    st: &mut super::super::State,
    s: &Style,
    m: &Map,
    pal: &Pal,
    cs: &ConcentusSettings,
    rate: Rate,
    tel: &[f32; 64],
) {
    let cap = Words::new(11.0, pal.dim);
    for (y, key) in [
        (47.0, "face.concentus.delays.1"),
        (61.0, "face.concentus.delays.2"),
    ] {
        cap.put(
            b,
            s,
            m,
            (236.0, y),
            128.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
    // The rate: a model's own, the song's note while synced, the free LFO's.
    let buf = &mut st.wheel.buf;
    buf.clear();
    let mut size = 18.0;
    if let Some(v) = cs.mode.voicing() {
        let _ = write!(buf, "{:.2} Hz", v.rate);
    } else if let Rate::Note(i) = rate {
        size = 14.0;
        let tempo = tel[tel::TEMPO];
        let _ = write!(
            buf,
            "{} \u{b7} {:.0} {}",
            modfx::div_word(i),
            if tempo > 0.0 { tempo } else { 120.0 },
            frame::tr("modfx.bpm")
        );
    } else if let Rate::Hz(hz) = rate {
        let _ = write!(buf, "{hz:.2} Hz");
    }
    Words::new(size, pal.text).mono().put(
        b,
        s,
        m,
        (628.0, 50.0),
        146.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    let n = voices(cs);
    let numbered = cs.mode == Mode::Free && cs.voices > 1;
    let mut x = 628.0;
    let w = Words::new(11.0, pal.text).strong();
    for i in 0..n {
        b.circle(m.p(x + 4.0, 62.0), m.s(4.0), Fill::Solid(pal.voice[i]));
        let buf = &mut st.wheel.buf;
        buf.clear();
        match (numbered, i) {
            (false, 0) => buf.push_str(frame::tr("face.concentus.left")),
            (false, _) => buf.push_str(frame::tr("face.concentus.right")),
            (true, 0) => {
                let _ = write!(buf, "{} 1", frame::tr("face.concentus.voice"));
            }
            (true, _) => {
                let _ = write!(buf, "{}", i + 1);
            }
        }
        let p = w.put(
            b,
            s,
            m,
            (x + 12.0, 66.0),
            70.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
        x += 12.0 + p.width().max(0.0) / m.k + 14.0;
    }
}

/// The hub's unit, a size down from its 30-pt figure.
const HUB_UNIT: f32 = 18.0;

/// The hub's value, «50 %»: its number and its unit apart (r51 faces8, as Fragor's Mix).
fn pct_unit(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// Mix, the hub: a silver cap on the dial's axis, its value round it.
fn hub(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    st: &mut super::super::State,
) {
    let spec = host.spec();
    let Some(info) = spec.param("mix") else {
        return;
    };
    let value = spec.get("mix");
    let rect = Rect::from_center_size(m.p(CX, CY), Vec2::splat(HUB * m.k));
    st.wheel.hits.mix = rect;
    let name = frame::tr(info.label_key);
    // Round 49's one hook for a cell a unit draws itself (`controls::Face`, Fragor's head
    // has the other): the hub paints a knob's look; it types into a pill at its middle.
    let paint = |b: &mut Brush, rect: Rect, s: &Style, state: State, l: &CellLook<'_>| {
        if let Control::Knob(look) = &l.control {
            hub_face(b, rect, s, state, l.value, look, m, pal, name);
        }
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let out = Cell::param(info, value)
        .format(&pct_unit)
        .face(controls::Face {
            size: Vec2::splat(HUB),
            value: |rect, _| {
                // Over the number: the board's 30 pt figure, centred a little below the hub's middle.
                let k = rect.width() / HUB;
                Rect::from_center_size(
                    rect.center() + Vec2::new(0.0, 5.0 * k),
                    Vec2::new(96.0, 34.0) * k,
                )
            },
            paint: &paint,
        })
        .show_in(&mut child, s, host, "mix");
    if let Some(v) = out.changed {
        host.set("mix", v, Some("mix"));
    }
    if out.done {
        host.end_gesture();
    }
}

#[allow(clippy::too_many_arguments)]
fn hub_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    text: &str,
    look: &KnobLook<'_>,
    m: &Map,
    pal: &Pal,
    name: &str,
) {
    let c = rect.center();
    let k = m.k;
    let (a0, a1) = (135.0f32, 405.0f32);
    let r = 62.0;
    let at = |p: f32| a0 + (a1 - a0) * p.clamp(0.0, 1.0);
    let arc = |b: &mut Brush, r: f32, from: f32, to: f32, w: f32, col: Color32| {
        b.arc(
            c,
            r * k,
            from.to_radians(),
            to.to_radians(),
            w * k,
            col,
            true,
        );
    };
    b.circle(c, 77.0 * k, Fill::Solid(pal.glass[0]));
    arc(b, r + 9.0, a0, a1, 5.0, with_alpha(pal.ring, 0.14));
    let v = look.value.clamp(0.0, 1.0);
    if v > 0.001 {
        arc(b, r + 9.0, a0, at(v), 5.0, pal.voice[0]);
    }
    // Where the default sits, when it is not an end.
    if look.default > 0.01 && look.default < 0.99 {
        let d = at(look.default);
        b.segment(
            polar(c, (r + 13.0) * k, d),
            polar(c, (r + 16.0) * k, d),
            1.5 * k,
            pal.dim,
            false,
        );
    }
    // What modulation arrives, stacked outwards; where it has Mix now.
    for (i, (depth, col)) in look.rings.iter().enumerate() {
        let (p0, p1) = (v, (v + depth).clamp(0.0, 1.0));
        arc(
            b,
            r + 14.0 + 3.0 * i as f32,
            at(p0.min(p1)),
            at(p0.max(p1)),
            2.0,
            with_alpha(*col, 0.9),
        );
    }
    if let Some(l) = look.live {
        let p = polar(c, (r + 9.0) * k, at(l));
        b.dot(p, 4.5 * k, pal.glass[0]);
        b.dot(p, 3.4 * k, s.t.hue_mod);
    }
    // The cap: its shadow, a silver rim, the face.
    b.circle(
        c + vec2(0.0, 4.0 * k),
        (r + 1.0) * k,
        Fill::Solid(with_alpha(pal.shadow, if pal.dark { 0.30 } else { 0.18 })),
    );
    let [hi, mid, _, deep] = pal.bezel;
    ring(
        b,
        c,
        ((r - 8.0) * k, r * k),
        72,
        &[(0.0, hi), (0.5, mid), (1.0, deep)],
        vec2(0.2, 0.0),
        vec2(0.8, 1.0),
    );
    ring(
        b,
        c,
        (0.0, (r - 7.0) * k),
        72,
        &[(0.0, pal.cap[0]), (1.0, pal.cap[1])],
        vec2(0.0, 0.0),
        vec2(0.0, 1.0),
    );
    if st.hovered || st.active {
        b.circle(c, (r - 7.0) * k, Fill::Solid(with_alpha(pal.text, 0.05)));
    }
    let p = polar(c, (r - 3.5) * k, at(v));
    b.dot(p, 5.2 * k, with_alpha(pal.shadow, 0.6));
    b.dot(p, 4.2 * k, pal.text);
    let on_cap =
        |col: Color32| crate::kit::color::ensure_contrast_all(col, &[pal.cap[0], pal.cap[1]], 4.5);
    let ink = on_cap(if st.active { s.t.focus } else { pal.text });
    let mut word = Words::new(11.0, on_cap(pal.text)).condensed(Weight::SemiBold);
    word.spacing = 2.5;
    word.caps = true;
    let centre = |y: f32| (CX, CY + y);
    word.put(
        b,
        s,
        m,
        centre(-17.0),
        100.0,
        Align2::CENTER_CENTER,
        Src::Str(name),
    );
    // The value, «50 %»: the number, then its unit a size down the kit's unit gap after it,
    // as every other value on the face (one string would read «50%»).
    let figure = Words::new(30.0, ink).condensed(Weight::Regular);
    match text.split_once(' ') {
        Some((num, unit)) => {
            let unit_words = Words::new(HUB_UNIT, ink).condensed(Weight::Regular);
            let ctx = b.ctx().clone();
            let a = figure.width(&ctx, s, m, Src::Str(num));
            let z = unit_words.width(&ctx, s, m, Src::Str(unit));
            let (x, y) = centre(16.0);
            let x0 = x - (a + UNIT_GAP + z) * 0.5;
            figure.put(
                b,
                s,
                m,
                (x0, y),
                a + 4.0,
                Align2::LEFT_CENTER,
                Src::Str(num),
            );
            unit_words.put(
                b,
                s,
                m,
                (x0 + a + UNIT_GAP, y),
                z + 4.0,
                Align2::LEFT_CENTER,
                Src::Str(unit),
            );
        }
        None => {
            figure.put(
                b,
                s,
                m,
                centre(16.0),
                104.0,
                Align2::CENTER_CENTER,
                Src::Str(text),
            );
        }
    }
    if st.focused {
        focus_ring(
            b,
            Rect::from_center_size(c, Vec2::splat(2.0 * (r + 13.0) * k)),
            (r + 13.0) * k,
            s,
        );
    }
}

/// The correlation down the dial's right flank: +1 at the top, 0 across, −1 at the foot,
/// filled from the middle.
pub(super) fn correlation(b: &mut Brush, s: &Style, m: &Map, pal: &Pal, corr: f32) {
    let c = m.p(CX, CY);
    let rad = f32::to_radians;
    let r = m.s(R_CORR);
    b.arc(c, r, rad(-44.0), rad(44.0), m.s(11.0), pal.well, true);
    let a = -44.0 * corr.clamp(-1.0, 1.0);
    let col = if corr >= 0.0 { pal.ok } else { pal.danger };
    if a.abs() > 0.5 {
        b.arc(c, r, rad(a.min(0.0)), rad(a.max(0.0)), m.s(7.0), col, false);
    }
    b.segment(
        polar(c, r - m.s(7.0), 0.0),
        polar(c, r + m.s(7.0), 0.0),
        m.s(1.5),
        pal.text,
        false,
    );
    let w = Words::new(11.0, pal.dim).mono();
    for (word, deg, out) in [
        ("+1", -48.0f32, 0.0f32),
        ("0", 0.0, 14.0),
        ("\u{2212}1", 48.0, 0.0),
    ] {
        let rr = R_CORR + out;
        let p = pos2(
            CX + rr * deg.to_radians().cos(),
            CY + rr * deg.to_radians().sin() + 4.0,
        );
        w.put(
            b,
            s,
            m,
            (p.x, p.y),
            26.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
}
