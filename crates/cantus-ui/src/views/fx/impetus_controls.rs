//! Impetus's hands: the output plate — the meters, Output and the Δ key — the two heroes with
//! their times beside them, and the middle plate with what both share: the band, its
//! crossover and what the detector hears. The heads themselves are in `impetus_heads.rs`.
//! Places are the board's (`tools/design/r51polish/impetus.py`), in points of its 1000 × 640
//! window.

use super::super::BAND_KEYS;
use super::heads::{head, ATTACK, LENGTH, OUTPUT, SPEED, SUSTAIN, XOVER};
use super::{plate, Hits, Knobs, Now};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::ImpetusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{Map, Words};
use crate::views::fx::host::{FxHost, KeySource, KeyTarget};
use crate::views::fx::{board_parts as parts, controls, frame};
use cantus_dsp::impetus::{Band, ImpetusSettings};
use cantus_dsp::math::powf;
use egui::{Align2, Rect, Sense};
use std::fmt::Write as _;

/// The output plate, the heroes' and the middle one: x, y, width, height.
const OUT_PLATE: (f32, f32, f32, f32) = (806.0, 40.0, 178.0, 264.0);
const LEFT: (f32, f32, f32, f32) = (16.0, 314.0, 334.0, 290.0);
const RIGHT: (f32, f32, f32, f32) = (650.0, 314.0, 334.0, 290.0);
const MIDDLE: (f32, f32, f32, f32) = (360.0, 314.0, 280.0, 290.0);

/// The paint of the keys: lit in the unit's lime.
fn lamp_ink(p: &ImpetusInk) -> parts::LampInk {
    parts::LampInk {
        off: [p.btn0, p.btn1],
        edge: if p.light { p.edge } else { p.black },
        ink: p.label,
        lit: p.lime,
        fall: 0.14,
        lit_ink: p.lit_ink,
        lip: if p.light { 0.5 } else { 0.16 },
        glow: p.glow,
        white: p.white,
        black: p.black,
    }
}

// ---- the output --------------------------------------------------------------------------

/// The meters: the input's and the output's x, their top, width and height, their segments
/// and the level at their foot, dBFS.
const METERS: [(f32, &str); 2] = [(820.0, "face.impetus.m_in"), (864.0, "face.impetus.m_out")];
const BAR: (f32, f32, f32) = (60.0, 12.0, 156.0);
const SEGMENTS: usize = 31;
pub(super) const FLOOR_DB: f32 = -48.0;

/// How far up its meter a level stands, 0 … 1: more room near the top.
pub(super) fn up_the_bar(db: f32) -> f32 {
    1.0 - powf((db / FLOOR_DB).clamp(0.0, 1.0), 0.72)
}

/// The output plate with everything on it.
pub(super) fn output(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    knobs: &mut Knobs,
) {
    with_brush(ui.painter(), |b| {
        plate(b, m, p, OUT_PLATE);
        meters(b, s, m, p, &knobs.now, &mut knobs.buf);
    });
    knobs.hits.out = head(host, ui, s, m, p, &OUTPUT, None, false);
    let r = OUT_PLATE;
    knobs.hits.delta_box = m.r(r.0, r.1, r.2, r.3);
    let at = (820.0, 254.0, 150.0, 34.0);
    let tip = "impetus.delta_tip";
    knobs.hits.delta = parts::delta_lamp(ui, s, host, m, at, &lamp_ink(p), 11.5, tip);
}

/// In and out, a segment at a time: lime, yellow near the top, red at it; one scale between.
fn meters(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, now: &Now, buf: &mut String) {
    let k = m.k;
    let (top, wide, tall) = BAR;
    let step = (tall - 3.0) / SEGMENTS as f32;
    for ((x, key), db) in METERS.into_iter().zip([now.in_db, now.out_db]) {
        let tube = m.r(x, top, wide, tall);
        b.rrect(tube, 2.5 * k, Fill::Solid(p.meter_bg));
        b.rrect_stroke(tube, 2.5 * k, k, p.black);
        let level = up_the_bar(db);
        for i in 0..SEGMENTS {
            let on = (i as f32 + 0.5) / SEGMENTS as f32 <= level;
            let ink = match SEGMENTS - 1 - i {
                _ if !on => p.meter_off,
                0 => p.red,
                1..=4 => p.yellow,
                _ => p.lime,
            };
            let y = top + tall - 1.5 - (i + 1) as f32 * step + 0.8;
            let bar = m.r(x + 2.0, y, wide - 4.0, step - 1.5);
            b.rrect(bar, 0.6 * k, Fill::Solid(ink));
        }
        let name = parts::caps(11.0, p.label, 0.04);
        let at = (x + wide * 0.5, top + tall + 17.0);
        name.put(b, s, m, at, 40.0, Align2::CENTER_CENTER, Src::Key(key));
    }
    let figures = Words::new(11.0, p.dim).mono_strong();
    let mid = (METERS[0].0 + wide + METERS[1].0) * 0.5;
    for db in [0i32, -6, -12, -24, -48] {
        buf.clear();
        if db < 0 {
            buf.push('\u{2212}');
        }
        let _ = write!(buf, "{}", db.abs());
        let y = top + 2.0 + (tall - 4.0) * (1.0 - up_the_bar(db as f32));
        let at = (mid, y.clamp(top + 5.0, top + tall - 4.0) + 4.0);
        figures.put(b, s, m, at, 28.0, Align2::CENTER_CENTER, Src::Str(buf));
    }
}

// ---- the heroes --------------------------------------------------------------------------

/// Attack and Sustain on their plates, each with the time that is its own beside it, in the
/// colour of what its hero does now.
pub(super) fn heroes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    hits: &mut Hits,
) {
    with_brush(ui.painter(), |b| {
        for (r, cx, ways) in [
            (LEFT, 142.0, ["face.impetus.softer", "face.impetus.harder"]),
            (
                RIGHT,
                858.0,
                ["face.impetus.shorter", "face.impetus.longer"],
            ),
        ] {
            plate(b, m, p, r);
            // What each way of the knob does, beside its value.
            let words = parts::caps(11.0, p.dim, 0.08);
            let [less, more] = ways.map(Src::Key);
            let (left, right) = ((cx - 62.0, 579.0), (cx + 62.0, 579.0));
            words.put(b, s, m, left, 90.0, Align2::RIGHT_CENTER, less);
            words.put(b, s, m, right, 90.0, Align2::LEFT_CENTER, more);
        }
    });
    let hue = |amount: f32| Some(if amount >= 0.0 { p.acc } else { p.sus });
    hits.attack = head(host, ui, s, m, p, &ATTACK, None, false);
    hits.speed = head(host, ui, s, m, p, &SPEED, hue(is.attack), false);
    hits.sustain = head(host, ui, s, m, p, &SUSTAIN, None, false);
    hits.length = head(host, ui, s, m, p, &LENGTH, hue(is.sustain), false);
}

// ---- the middle --------------------------------------------------------------------------

/// The band's three keys, its crossover (greyed with the whole signal, and still turned) and
/// what the detector hears, whose lamp says a key arrives.
#[allow(clippy::too_many_arguments)]
pub(super) fn middle(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    (hits, key): (&mut Hits, &mut Option<(u64, Option<KeySource>)>),
    keyed: bool,
) {
    with_brush(ui.painter(), |b| {
        plate(b, m, p, MIDDLE);
        title(b, s, m, p, 342.0, "fx.impetus.band");
    });
    bands(host, ui, s, m, p, is, &mut hits.bands);
    let split = is.band != Band::Full;
    let from = if is.band == Band::Lows { 0.0 } else { 1.0 };
    let xover = XOVER.with_arc(split.then_some(from));
    hits.xover = head(host, ui, s, m, p, &xover, Some(p.acc), !split);
    if !split && ui.rect_contains_pointer(hits.xover) {
        let name = frame::tr("fx.impetus.xover");
        hint::set_text(ui.ctx(), name, frame::tr("impetus.xover.idle"), Caps::NONE);
    }
    hits.key = key_field(host, key, ui, s, m, p, keyed).unwrap_or(Rect::NOTHING);
}

/// A name centred on the middle plate.
fn title(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, y: f32, key: &'static str) {
    let words = parts::caps(11.5, p.label, 0.12);
    words.put(
        b,
        s,
        m,
        (500.0, y),
        240.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}

/// The keys' and the field's left end and width on the middle plate, and the gap of two keys.
const ROW: (f32, f32) = (376.0, 248.0);
const GAP: f32 = 6.0;

/// The band as three lamp keys: Full, Highs, Lows.
fn bands(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    hits: &mut [Rect; 3],
) {
    let name = frame::tr("fx.impetus.band");
    let wide = (ROW.1 - 2.0 * GAP) / 3.0;
    for (i, (key, hit)) in BAND_KEYS.into_iter().zip(hits.iter_mut()).enumerate() {
        let r = m.r(ROW.0 + i as f32 * (wide + GAP), 352.0, wide, 28.0);
        *hit = r;
        let on = i == is.band as usize;
        let resp = ui.interact(r, ui.id().with(("impetus-band", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            parts::lamp(b, s, m, r, &lamp_ink(p), (Src::Key(key), 11.5), None, st);
        });
        let learnt = controls::stepped_offer(ui, s, host, "band", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("band", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, word, Caps::NONE);
        }
    }
}

/// The key's field: its top and height, and where a name in it is cut.
const FIELD: (f32, f32) = (560.0, 30.0);
const CUT: f32 = 598.0;

/// What the detector hears, as every keyed editor of the house offers it
/// (`dynfx::key_source`), in the board's field: any strip of the desk in Cantus, or the
/// plug-in's sidechain input switched on in another DAW. `cache` keeps the host's answer
/// until its revision moves. Where it was drawn; `None` where the host has no key to give.
fn key_field(
    host: &mut dyn FxHost,
    cache: &mut Option<(u64, Option<KeySource>)>,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    keyed: bool,
) -> Option<Rect> {
    let rev = host.revision();
    if cache.as_ref().is_none_or(|(r, _)| *r != rev) {
        *cache = Some((rev, host.key_source()));
    }
    let source = cache.as_ref().and_then(|(_, k)| k.as_ref())?;
    let r = m.r(ROW.0, FIELD.0, ROW.1, FIELD.1);
    let (name, tip) = (frame::tr("impetus.key"), frame::tr("impetus.key_tip"));
    with_brush(ui.painter(), |b| {
        title(b, s, m, p, FIELD.0 - 9.0, "impetus.key");
    });
    match source {
        KeySource::Strips {
            current,
            label,
            options,
        } => {
            let current = *current;
            let id = ui.id().with("impetus-key");
            // The list's own word for it: `controls::list` closes the field under this id.
            let open_id = id.with("open");
            let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
            let resp = ui.interact(r, id, Sense::click());
            let shown = if current.is_none() {
                frame::tr("impetus.key_own")
            } else {
                label.as_str()
            };
            resp.widget_info(|| {
                let kind = egui::WidgetType::ComboBox;
                egui::WidgetInfo::labeled(kind, true, format!("{name}: {shown}"))
            });
            if resp.clicked() {
                open = !open;
                ui.data_mut(|d| d.insert_temp(open_id, open));
            }
            if resp.hovered() {
                let caps = Caps {
                    menu: true,
                    ..Caps::NONE
                };
                hint::set_text(ui.ctx(), name, tip, caps);
            }
            let st = State::of(&resp, open);
            let lamp = current.is_some().then_some(keyed);
            with_brush(ui.painter(), |b| {
                field(b, s, m, p, (r, shown), lamp, st);
            });
            if open {
                let anchor = controls::Anchor {
                    at: r.left_bottom(),
                    field: r,
                };
                let own = Src::Key("impetus.key_own");
                let mut items = vec![frame::radio(own, current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, anchor, ROW.1, &items) {
                    let target = if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    };
                    drop(items);
                    host.set_key_source(KeyTarget::Strip(target));
                }
            }
        }
        KeySource::Switch(on) => {
            let on = *on;
            let wide = (ROW.1 - GAP) / 2.0;
            for (i, key) in ["impetus.key.own", "impetus.key.sidechain"]
                .into_iter()
                .enumerate()
            {
                let x = ROW.0 + i as f32 * (wide + GAP);
                let half = m.r(x, FIELD.0, wide, FIELD.1);
                let id = ui.id().with(("impetus-key", i));
                let resp = ui.interact(half, id, Sense::click());
                let (lit, word) = ((i == 1) == on, frame::tr(key));
                resp.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, lit, word)
                });
                let st = State::of(&resp, false).lit(lit);
                with_brush(ui.painter(), |b| {
                    parts::lamp(b, s, m, half, &lamp_ink(p), (Src::Key(key), 11.5), None, st);
                });
                if resp.clicked() && !lit {
                    host.set_key_source(KeyTarget::Switch(i == 1));
                }
                if resp.hovered() {
                    hint::set_text(ui.ctx(), name, tip, Caps::NONE);
                }
            }
        }
    }
    Some(r)
}

/// The field itself: a well with the name in it, its lamp when a strip is chosen (lit while
/// its key arrives) and the chevron of a list.
fn field(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    (r, shown): (Rect, &str),
    lamp: Option<bool>,
    st: State,
) {
    let k = m.k;
    b.rrect(r, 4.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered || st.lit {
        p.acc
    } else {
        p.well_edge
    };
    b.rrect_stroke(r, 4.0 * k, k, edge);
    let lip = with_alpha(p.white, if p.light { 0.8 } else { 0.10 });
    let y = r.bottom() + 0.6 * k;
    b.hline(r.left() + 4.0 * k, r.right() - 4.0 * k, y, k, lip);
    let mut x = ROW.0 + 12.0;
    if let Some(lit) = lamp {
        let c = m.p(ROW.0 + 15.0, FIELD.0 + 15.0);
        if lit {
            b.dot(c, 3.6 * k, p.acc);
        } else {
            b.circle_stroke(c, 3.1 * k, k, p.scale_dim);
        }
        x = ROW.0 + 26.0;
    }
    let words = Words::new(12.5, p.ink).weight(Weight::Medium);
    let at = (x, FIELD.0 + 19.2);
    words.put(b, s, m, at, CUT - x, Align2::LEFT_CENTER, Src::Str(shown));
    let (vx, vy) = (ROW.0 + ROW.1 - 16.0, FIELD.0 + 13.0);
    let chevron = [m.p(vx - 5.0, vy), m.p(vx, vy + 5.0), m.p(vx + 5.0, vy)];
    b.polyline(&chevron, 1.6 * k, p.label);
    if st.focused {
        focus_ring(b, r, 4.0 * k, s);
    }
}
