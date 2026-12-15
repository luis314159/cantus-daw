//! What stands round the wheel: the eight models stepping down the dial's left flank (a
//! rotary selector unrolled, the chosen one's words under them), the mono check on its
//! right, and the foot's three panels — LFO, Voices, Output.

use super::super::super::controls::{self, Size};
use super::super::super::host::FxHost;
use super::super::super::{frame, modfx};
use super::dial::{correlation, CX, CY};
use super::{Hits, Map, Pal, Words};
use crate::kit::cell::{self, CellLook, Control};
use crate::kit::color::{ensure_contrast_all, shade, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::knob;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use cantus_dsp::concentus::{ConcentusSettings, Mode};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// A model key's size on the board, and the step from one to the next.
const KEY_W: f32 = 190.0;
const KEY_H: f32 = 38.0;
const KEY_STEP: f32 = 49.5;
const KEY_TOP: f32 = 90.0;
/// The radius of the arc the keys' right ends follow.
const KEY_ARC: f32 = 238.0;

/// The keys of the eight models, and what the chosen one does.
pub(super) fn models(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    hits: &mut Hits,
) {
    let now = (host.spec().get("mode").round().max(0.0) as usize).min(7);
    with_brush(ui.painter(), |b| {
        Words::section(pal.text).put(
            b,
            s,
            m,
            (16.0, 50.0),
            120.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.concentus.mode"),
        );
    });
    for i in 0..8 {
        let y = KEY_TOP + KEY_STEP * i as f32;
        let right = CX - (KEY_ARC * KEY_ARC - (y - CY) * (y - CY)).max(0.0).sqrt() - 12.0;
        let x = right - KEY_W;
        let r = m.r(x, y - KEY_H * 0.5, KEY_W, KEY_H);
        hits.models[i] = r;
        let resp = ui.interact(r, ui.id().with(("concentus-model", i)), Sense::click());
        let name = frame::tr(super::super::MODE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, name)
        });
        let st = State::of(&resp, false).lit(i == now);
        with_brush(ui.painter(), |b| {
            key(b, r, s, m, pal, st, i, (x, y), right);
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            let words = frame::tr(super::super::MODE_WORDS[i]);
            hint::set_text(ui.ctx(), name, words, Caps::NONE);
        }
    }
    with_brush(ui.painter(), |b| {
        Words::new(12.0, pal.text).put(
            b,
            s,
            m,
            (16.0, 490.0),
            268.0,
            Align2::LEFT_CENTER,
            Src::Key(super::super::MODE_WORDS[now]),
        );
    });
}

/// One key: a pill with the model's picture, its name, its lamp and the lead to the dial.
#[allow(clippy::too_many_arguments)]
fn key(
    b: &mut Brush,
    r: Rect,
    s: &Style,
    m: &Map,
    pal: &Pal,
    st: State,
    i: usize,
    (x, y): (f32, f32),
    right: f32,
) {
    let k = m.k;
    let on = st.lit;
    let radius = 19.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        radius,
        Fill::Solid(with_alpha(pal.shadow, if pal.dark { 0.20 } else { 0.14 })),
    );
    let mut fill = if on { pal.voice[0] } else { pal.key };
    if st.hovered && !on {
        fill = shade(fill, if pal.dark { 0.035 } else { -0.025 });
    }
    b.rrect(r, radius, Fill::Solid(fill));
    b.rrect_stroke(r, radius, m.s(1.0), with_alpha(pal.ring, 0.12));
    let ink = if on { pal.on_accent } else { pal.text };
    let glyph = Rect::from_min_size(m.p(x + 18.0, y - 10.0), vec2(30.0, 20.0) * k);
    super::super::mode_glyph(
        b,
        glyph,
        i,
        if on { pal.on_accent } else { pal.voice[0] },
        k,
    );
    let word = Words {
        color: ink,
        ..if on {
            Words::new(14.0, ink).strong()
        } else {
            Words::new(14.0, ink)
        }
    };
    word.put(
        b,
        s,
        m,
        (x + 60.0, y + 5.0),
        104.0,
        Align2::LEFT_CENTER,
        Src::Key(super::super::MODE_KEYS[i]),
    );
    // The lead to the dial, lit for the chosen one, and the lamp.
    b.segment(
        m.p(right, y),
        m.p(right + 9.0, y),
        2.0 * k,
        if on {
            pal.voice[0]
        } else {
            with_alpha(pal.ring, 0.2)
        },
        true,
    );
    let lamp = m.p(x + KEY_W - 17.0, y);
    if on {
        b.dot(lamp, 7.0 * k, with_alpha(pal.on_accent, 0.25));
        b.dot(lamp, 3.4 * k, pal.on_accent);
    } else {
        b.dot(lamp, 3.4 * k, with_alpha(pal.dim, 0.6));
    }
    if st.focused {
        focus_ring(b, r, radius, s);
    }
}

/// What the mono check reads: the correlation, the mono sum's loss and the verdict's key.
pub(crate) type Mono = (f32, f32, &'static str);

/// The mono check: the correlation as an arc and a figure, the mono sum's loss, a verdict,
/// and how the correlation moved over the last six seconds.
pub(super) fn mono(
    st: &mut super::super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    (corr, loss, verdict): Mono,
) {
    with_brush(ui.painter(), |b| {
        correlation(b, s, m, pal, corr);
        let x = 780.0;
        let w = 204.0;
        let put = |b: &mut Brush, words: Words, y: f32, src: Src<'_>| {
            words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src)
        };
        put(
            b,
            Words::section(pal.text),
            50.0,
            Src::Key("concentus.card.mono"),
        );
        let label = Words::new(11.0, pal.dim);
        let figure = Words::new(34.0, pal.text).condensed(Weight::Regular);
        put(b, label, 88.0, Src::Key("concentus.mono.corr"));
        let buf = &mut st.wheel.buf;
        buf.clear();
        signed(buf, corr, 2);
        put(b, figure, 124.0, Src::Str(buf));
        put(b, label, 162.0, Src::Key("concentus.mono.sum"));
        let buf = &mut st.wheel.buf;
        buf.clear();
        signed(buf, loss, 1);
        buf.push_str(" dB");
        put(b, figure, 198.0, Src::Str(buf));
        let col = if verdict == "concentus.mono.thin" {
            pal.danger
        } else {
            pal.ok
        };
        b.dot(m.p(x + 5.0, 227.0), m.s(4.5), col);
        Words::new(13.0, pal.text).strong().put(
            b,
            s,
            m,
            (x + 16.0, 231.0),
            w - 12.0,
            Align2::LEFT_CENTER,
            Src::Key(verdict),
        );
        put(b, label, 340.0, Src::Key("concentus.mono.history"));
        history(b, st, m, pal);
    });
}

/// A number with its sign as typography writes it.
fn signed(buf: &mut String, v: f32, digits: usize) {
    // Below half a last digit it is zero, with no sign of its own.
    let v = if v.abs() < 0.5 * 10f32.powi(-(digits as i32)) {
        0.0
    } else {
        v
    };
    buf.push(if v < 0.0 { '\u{2212}' } else { '+' });
    let _ = write!(buf, "{:.*}", digits, v.abs());
}

/// The last seconds of correlation, on a well: −1 … +1 about the middle line.
fn history(b: &mut Brush, st: &super::super::State, m: &Map, pal: &Pal) {
    let plot = m.r(780.0, 350.0, 204.0, 94.0);
    b.rrect(plot, m.s(8.0), Fill::Solid(pal.well));
    let mid = plot.center().y;
    b.hline(
        plot.left() + m.s(6.0),
        plot.right() - m.s(6.0),
        b.snap_mid(mid),
        b.px(),
        with_alpha(pal.ring, 0.22),
    );
    let h = &st.corr;
    let n = super::super::CorrHistory::N as f32 - 1.0;
    let len = h.len;
    let right = plot.right() - m.s(8.0);
    let span = plot.width() - m.s(16.0);
    let mut last: Option<Pos2> = None;
    let mut col: Color32 = pal.ok;
    for (i, v) in h.iter().enumerate() {
        let p = pos2(
            right - (len - 1 - i) as f32 / n * span,
            mid - v.clamp(-1.0, 1.0) * plot.height() * 0.45,
        );
        col = if v < 0.0 { pal.danger } else { pal.ok };
        if let Some(q) = last {
            b.segment(q, p, m.s(1.8), col, true);
        }
        last = Some(p);
    }
    if let Some(p) = last {
        b.dot(p, m.s(3.0), col);
    }
}

/// The width of a knob's cell on the board: room for its whole name in either language.
const CELL_W: f32 = 90.0;
/// The top of the foot's cells.
const CELL_TOP: f32 = 520.0;

/// A child area for a control at `r`, laid out from its top left.
fn at(ui: &mut egui::Ui, r: Rect) -> egui::Ui {
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    )
}

/// The foot: the LFO (sync, wave, rate), the voices and the output.
pub(super) fn deck(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    cs: &ConcentusSettings,
    hits: &mut Hits,
) {
    let free = cs.mode == Mode::Free;
    // The panels are the cells' ground: their inks are held on it.
    let mut ps = *s;
    ps.t.deck = pal.panel;
    // What a model fixes reads greyed: a neutral grey of the dim ink's lightness, held at
    // 4.5:1 on the panel (the theme's own greyed ink is tinted like the accent in some).
    let d = pal.dim;
    let grey =
        ((u32::from(d.r()) * 299 + u32::from(d.g()) * 587 + u32::from(d.b()) * 114) / 1000) as u8;
    ps.t.disabled = ensure_contrast_all(
        Color32::from(egui::ecolor::Hsva::new(
            0.0,
            0.0,
            f32::from(grey) / 255.0,
            1.0,
        )),
        &[pal.panel],
        4.5,
    );
    let panels = [
        (16.0f32, 316.0f32, "modfx.card.lfo", true),
        (348.0, 304.0, "concentus.card.voices", true),
        (668.0, 316.0, "concentus.card.output", false),
    ];
    with_brush(ui.painter(), |b| {
        for (x, w, title, fixed) in panels {
            let r = m.r(x, 501.0, w, 111.0);
            b.rrect(r, m.s(16.0), Fill::Solid(pal.panel));
            b.rrect_stroke(r, m.s(16.0), m.s(1.0), with_alpha(pal.ring, 0.09));
            let mut t = Words::section(pal.text);
            t.spacing = 2.4;
            t.put(
                b,
                s,
                m,
                (x + 14.0, 517.0),
                w * 0.5,
                Align2::LEFT_CENTER,
                Src::Key(title),
            );
            if fixed && !free {
                Words::new(10.0, pal.dim).put(
                    b,
                    s,
                    m,
                    (x + w - 14.0, 517.0),
                    w * 0.5,
                    Align2::RIGHT_CENTER,
                    Src::Key("concentus.fixed"),
                );
            }
        }
    });
    let cell = |cx: f32| m.r(cx - CELL_W * 0.5, CELL_TOP, CELL_W, 86.0);
    hits.sync = m.r(32.0, 537.0, 114.0, controls::ROW);
    hits.shapes = m.r(32.0, 571.0, 110.0, controls::ROW);
    hits.rate = cell(254.0);
    hits.voices = cell(406.0);
    hits.delay = cell(500.0);
    hits.depth = cell(594.0);
    hits.width = cell(726.0);
    hits.tone = cell(826.0);
    hits.out = cell(926.0);
    let (name, why) = ("concentus.fixed", "concentus.fixed_tip");
    let lfo = m.r(16.0, 501.0, 316.0, 111.0);
    modfx::region_why(ui, lfo, free, name, why, |ui| {
        let mut sw = at(ui, hits.sync);
        let labels = [Src::Key("modfx.sync.0"), Src::Key("modfx.sync.1")];
        controls::segmented_param(&mut sw, &ps, host, "sync", &labels, 114.0);
        let mut sh = at(ui, hits.shapes);
        modfx::shape_keys(host, &mut sh, &ps, 110.0, &super::super::SHAPES);
        let mut c = at(ui, hits.rate);
        if free {
            let synced = modfx::synced(host);
            let (key, pill): (_, controls::Pill<'_>) = if synced {
                ("div", &modfx::div_pill)
            } else {
                ("rate", &modfx::hz_pill)
            };
            foot(&mut c, &ps, host, key, pill);
        } else {
            foot(&mut c, &ps, host, "rate", &modfx::hz_pill);
        }
    });
    let voices = m.r(348.0, 501.0, 304.0, 111.0);
    modfx::region_why(ui, voices, free, name, why, |ui| {
        for (r, key, pill) in [
            (
                hits.voices,
                "voices",
                &super::super::count_pill as controls::Pill<'_>,
            ),
            (hits.delay, "delay", &modfx::ms_pill),
            (hits.depth, "depth", &modfx::ms_pill),
        ] {
            let mut c = at(ui, r);
            foot(&mut c, &ps, host, key, pill);
        }
    });
    for (r, key, pill) in [
        (hits.width, "spread", &modfx::pct_pill as controls::Pill<'_>),
        (hits.tone, "tone", &super::super::tone_pill),
        (hits.out, "out", &modfx::db_pill),
    ] {
        let mut c = at(ui, r);
        foot(&mut c, &ps, host, key, pill);
    }
}

/// Where a foot cell's value is typed: the kit's pill, at the top of the cell.
fn foot_value(rect: Rect, s: &Style) -> Rect {
    let ph = 16.0;
    let w = (rect.width() - s.s(4.0)).min(s.s(72.0));
    Rect::from_center_size(
        pos2(rect.center().x, rect.top() + s.s(6.0 + ph * 0.5)),
        vec2(w, s.s(ph)),
    )
}

/// A foot knob at the board's size: the kit's cell, and over its track the value arc the
/// board draws from the start of the travel, in the unit's accent. A model's fixed knob
/// shows the model's value and is greyed by its region (nothing is written back).
fn foot(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &'static str,
    pill: controls::Pill<'_>,
) {
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return;
    };
    let model = super::super::fixed(cantus_engine::fx::concentus::settings(spec).mode).is_some();
    let v = if model {
        super::super::shown(spec, key)
    } else {
        spec.get(key)
    };
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let r = cell::paint(b, rect, s, st, l);
        if let Control::Knob(k) = &l.control {
            if !st.disabled && k.value > 0.002 {
                let g = knob::Geometry::of(k.size, s);
                let c = r.control.center();
                let to = knob::angle(k.value);
                let hue = knob::value_hue(s, st);
                b.arc(c, g.track_r, knob::angle(0.0), to, g.track_w, hue, true);
            }
        }
    };
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .width(CELL_W)
        .face(controls::Face {
            size: vec2(CELL_W, cell::size(Size::M).y),
            value: foot_value,
            paint: &paint,
        })
        .show_in(ui, s, host, key);
    if !model {
        if let Some(v) = out.changed {
            host.set(key, v, Some(key));
        }
        if out.done {
            host.end_gesture();
        }
    }
}
