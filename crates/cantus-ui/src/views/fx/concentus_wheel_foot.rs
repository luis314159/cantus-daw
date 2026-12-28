//! The wheel's foot (r51 faces8, the polish of round 49's «La rueda»; the board
//! `docs/round51/faces8/concentus-A.png`, `tools/design/r51faces8/concentus.py`): LFO,
//! Voices and Output on three cards edged in the wheel's own steel, laid on one rhythm —
//! titles on 513, the knobs' names on 531, their discs (38 points, 48.4 with the track)
//! centred on 568 (the board's 567, a point lower so a default's notch clears «Output»'s
//! descender by the display checker's 0.19 em), their values on 605.
//!
//! Each knob is the kit's Arc knob as `kit/knob.rs` draws it: a flat disc inside a thin
//! track, the value's arc from the parameter's default (Width at its 100 % and Tone at its
//! 9 kHz show none), the default's notch where it is no end. A knob the model fixes keeps
//! its grey: its track faded (still 1.6:1 on its card, so it reads as a 48-point control),
//! no arc, its pointer, name and value in the greyed ink.

use super::super::super::board::{marks, split};
use super::super::super::controls::{self, Size};
use super::super::super::host::FxHost;
use super::super::super::modfx;
use super::{Hits, Map, Pal, Words};
use crate::kit::cell::{CellLook, Control};
use crate::kit::color::{ensure_contrast, ensure_contrast_all, mix, shade, with_alpha};
use crate::kit::knob::{angle, KnobLook};
use crate::kit::skin::Weight;
use crate::kit::text::{Src, UNIT_GAP};
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::concentus::{ConcentusSettings, Mode};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The width of a knob's cell on the board: the closest two stand 86 apart (Output's).
const CELL_W: f32 = 86.0;
/// The top and height of the foot's cells: from under the cards' titles to their foot.
const CELL_TOP: f32 = 518.0;
const CELL_H: f32 = 94.0;
/// The rhythm: the cards' titles, the knobs' names, the discs' centres, the values.
pub(super) const TITLE_Y: f32 = 513.0;
pub(super) const NAME_Y: f32 = 531.0;
pub(super) const KNOB_Y: f32 = 568.0;
pub(super) const VALUE_Y: f32 = 605.0;
/// The knob: the disc's radius, the track's radius and width (48.4 points across).
const DISC_R: f32 = 19.0;
const TRACK_R: f32 = 22.5;
const TRACK_W: f32 = 3.4;
/// The cards: their top, height and corners.
const CARD_Y: f32 = 497.0;
const CARD_H: f32 = 116.0;
const CARD_R: f32 = 10.0;
/// The room a name has before it gives way to its short form («Barrido» for Spanish
/// «Profundidad»; «Velocidad» stands whole).
const NAME_W: f32 = 62.0;
/// The size of a value's number and of its unit (the kit's UNIT_GAP between them).
const VALUE_SIZE: f32 = 12.5;
const UNIT_SIZE: f32 = 11.5;

/// The board x of each foot knob's centre.
pub(super) const RATE_X: f32 = 262.0;
pub(super) const VOICES_X: [f32; 3] = [412.0, 500.0, 588.0];
pub(super) const OUTPUT_X: [f32; 3] = [740.0, 826.0, 912.0];

/// The foot's inks, held on its cards.
#[derive(Copy, Clone, Debug)]
struct Ink {
    dark: bool,
    name: Color32,
    value: Color32,
    unit: Color32,
    /// What a model fixes: a neutral grey at 4.5:1 on the card.
    fixed: Color32,
    accent: Color32,
    track: Color32,
    track_fixed: Color32,
    notch: Color32,
    disc: [Color32; 2],
    rim: Color32,
    pointer: Color32,
    shadow: Color32,
}

impl Ink {
    fn of(s: &Style, pal: &Pal, fixed: Color32) -> Ink {
        let card = pal.panel;
        let dark = pal.dark;
        let disc = if dark {
            [shade(card, 0.06), shade(card, -0.025)]
        } else {
            [shade(card, 0.045), shade(card, -0.07)]
        };
        // The live track at 2:1 on the card, the fixed one faded to no less than 1.6:1.
        let track = ensure_contrast(s.t.knob_track, card, 2.0);
        Ink {
            dark,
            name: ensure_contrast(s.t.label, card, 4.5),
            value: pal.text,
            unit: pal.dim,
            fixed,
            accent: pal.voice[0],
            track,
            track_fixed: ensure_contrast(mix(track, card, 0.35), card, 1.6),
            notch: pal.dim,
            disc,
            rim: mix(card, pal.dim, 0.5),
            pointer: ensure_contrast_all(pal.text, &disc, 4.5),
            shadow: with_alpha(pal.shadow, if dark { 0.3 } else { 0.08 }),
        }
    }
}

/// A card edged in the wheel's steel: the bezel's gradient, light above and deep below, as
/// a 1.2-point hairline round the card's own ground, over its soft shadow. Where it is on
/// screen.
pub(super) fn steel_card(
    b: &mut Brush,
    m: &Map,
    pal: &Pal,
    (x, y, w, h): (f32, f32, f32, f32),
    r: f32,
) -> Rect {
    let k = m.k;
    let rect = b.snap_rect(m.r(x, y, w, h));
    let shadow = if pal.dark { 0.18 } else { 0.05 };
    b.rrect(
        rect.translate(vec2(0.0, 1.5 * k)),
        r * k,
        Fill::Solid(with_alpha(pal.shadow, shadow)),
    );
    b.rrect(rect, r * k, Fill::Solid(pal.panel));
    let [hi, _, _, deep] = pal.bezel;
    let a = if pal.dark { 0.55 } else { 0.9 };
    b.rrect(rect, r * k, Fill::V(with_alpha(hi, a), with_alpha(deep, a)));
    let inner = rect.shrink(1.2 * k);
    b.rrect(inner, (r - 1.2).max(0.0) * k, Fill::Solid(pal.panel));
    rect
}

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
    // The cards are the cells' ground: their inks are held on it.
    let mut ps = *s;
    ps.t.deck = pal.panel;
    // What a model fixes reads greyed: a neutral grey of the dim ink's lightness, held at
    // 4.5:1 on the card (the theme's own greyed ink is tinted like the accent in some).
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
    let ink = Ink::of(s, pal, ps.t.disabled);
    let cards = [
        (16.0f32, 316.0f32, "modfx.card.lfo", true),
        (348.0, 304.0, "concentus.card.voices", true),
        (668.0, 316.0, "concentus.card.output", false),
    ];
    with_brush(ui.painter(), |b| {
        for (x, w, title, fixed) in cards {
            steel_card(b, m, pal, (x, CARD_Y, w, CARD_H), CARD_R);
            let mut t = Words::section(pal.text);
            t.spacing = 2.4;
            t.put(
                b,
                s,
                m,
                (x + 16.0, TITLE_Y),
                w * 0.5,
                Align2::LEFT_CENTER,
                Src::Key(title),
            );
            if fixed && !free {
                Words::new(11.5, pal.dim).weight(Weight::Medium).put(
                    b,
                    s,
                    m,
                    (x + w - 16.0, TITLE_Y),
                    w * 0.5,
                    Align2::RIGHT_CENTER,
                    Src::Key("concentus.fixed"),
                );
            }
        }
    });
    let cell = |cx: f32| m.r(cx - CELL_W * 0.5, CELL_TOP, CELL_W, CELL_H);
    // The LFO's keys, the kit's (Paper's chosen one raised white with dark ink, as today),
    // 118 wide so «Al tempo» has its room, centred on the board's 541 and 579.
    let key_h = controls::ROW;
    hits.sync = m.r(32.0, 541.0 - key_h * 0.5, 118.0, key_h);
    hits.shapes = m.r(32.0, 579.0 - key_h * 0.5, 118.0, key_h);
    hits.rate = cell(RATE_X);
    hits.voices = cell(VOICES_X[0]);
    hits.delay = cell(VOICES_X[1]);
    hits.depth = cell(VOICES_X[2]);
    hits.width = cell(OUTPUT_X[0]);
    hits.tone = cell(OUTPUT_X[1]);
    hits.out = cell(OUTPUT_X[2]);
    let (name, why) = ("concentus.fixed", "concentus.fixed_tip");
    let lfo = m.r(16.0, CARD_Y, 316.0, CARD_H);
    modfx::region_why(ui, lfo, free, name, why, |ui| {
        let mut sw = at(ui, hits.sync);
        let labels = [Src::Key("modfx.sync.0"), Src::Key("modfx.sync.1")];
        controls::segmented_param(&mut sw, &ps, host, "sync", &labels, 118.0);
        let mut sh = at(ui, hits.shapes);
        modfx::shape_keys(host, &mut sh, &ps, 118.0, &super::super::SHAPES);
        let mut c = at(ui, hits.rate);
        if free && modfx::synced(host) {
            foot(&mut c, &ps, m, &ink, host, "div", &modfx::div_pill);
        } else {
            foot(&mut c, &ps, m, &ink, host, "rate", &modfx::hz_pill);
        }
    });
    let voices = m.r(348.0, CARD_Y, 304.0, CARD_H);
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
            foot(&mut c, &ps, m, &ink, host, key, pill);
        }
    });
    for (r, key, pill) in [
        (hits.width, "spread", &modfx::pct_pill as controls::Pill<'_>),
        (hits.tone, "tone", &super::super::tone_pill),
        (hits.out, "out", &modfx::db_pill),
    ] {
        let mut c = at(ui, r);
        foot(&mut c, &ps, m, &ink, host, key, pill);
    }
}

/// Where a foot cell's value is read and typed: on the value's baseline, 605 (its middle
/// 0.36 of its size above it), 87 points under the cell's top at 518.
fn foot_value(rect: Rect, s: &Style) -> Rect {
    let mid = VALUE_Y - VALUE_SIZE * 0.36 - CELL_TOP;
    let w = (rect.width() - s.s(4.0)).min(s.s(72.0));
    Rect::from_center_size(
        pos2(rect.center().x, rect.top() + s.s(mid)),
        vec2(w, s.s(VALUE_SIZE * 1.5)),
    )
}

/// A foot knob: the kit's cell with every gesture (drag, wheel, keys, typing, reset, its
/// menu, learn, modulation), drawn as the board draws it. A model's fixed knob shows the
/// model's value and is greyed by its region (nothing is written back).
#[allow(clippy::too_many_arguments)]
fn foot(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    ink: &Ink,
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
        cell_face(b, rect, s, m, ink, st, l);
    };
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: vec2(CELL_W, CELL_H),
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

/// A foot cell as the board draws it: its name on 531, the knob centred on 568, the value
/// on 605 with its unit 3.5 points after the number; the modulation's marks and the focus
/// ring over the knob. Greyed (a model fixes it), every part in the fixed ink.
fn cell_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    m: &Map,
    ink: &Ink,
    st: State,
    l: &CellLook<'_>,
) {
    let Control::Knob(look) = &l.control else {
        return;
    };
    let off = st.disabled;
    // The cell's centre on the board (its rect is the board's, placed by `m`).
    let cx = (rect.center().x - m.p(0.0, 0.0).x) / m.k;
    let name = if off { ink.fixed } else { ink.name };
    Words::new(12.0, name).weight(Weight::Medium).put_short(
        b,
        s,
        m,
        (cx, NAME_Y),
        NAME_W,
        Align2::CENTER_CENTER,
        l.label,
    );
    let c = m.p(cx, KNOB_Y);
    knob(b, m, ink, c, look, st);
    value(b, s, m, ink, (cx, VALUE_Y), l.value, off);
    marks(b, c, (TRACK_R + TRACK_W * 0.5) * m.k, s, st, l);
}

/// The kit's Arc knob at the board's size (`kit/knob.rs paint_track`): the track over the
/// travel, the default's notch where it is no end, the value's arc from the default in the
/// unit's accent; a flat disc on its shadow with a fine rim, and the pointer. Under the hand
/// the disc lightens a step, as the hub does.
fn knob(b: &mut Brush, m: &Map, ink: &Ink, c: Pos2, look: &KnobLook<'_>, st: State) {
    let k = m.k;
    let off = st.disabled;
    let (v, d) = (look.value.clamp(0.0, 1.0), look.default.clamp(0.0, 1.0));
    let (tr, tw) = (TRACK_R * k, TRACK_W * k);
    let track = if off { ink.track_fixed } else { ink.track };
    b.arc(c, tr, angle(0.0), angle(1.0), tw, track, true);
    if d > 0.001 && d < 0.999 {
        let dir = egui::Vec2::angled(angle(d));
        let notch = if off {
            with_alpha(ink.notch, 0.6)
        } else {
            ink.notch
        };
        b.segment(
            c + dir * ((TRACK_R + 2.5) * k),
            c + dir * ((TRACK_R + 7.5) * k),
            1.6 * k,
            notch,
            false,
        );
    }
    if !off && (v - d).abs() > 0.002 {
        let hue = if st.active {
            shade(ink.accent, if ink.dark { 0.08 } else { -0.08 })
        } else {
            ink.accent
        };
        b.arc(c, tr, angle(d.min(v)), angle(d.max(v)), tw, hue, true);
    }
    let r = DISC_R * k;
    b.circle(c + vec2(0.0, 1.2 * k), r, Fill::Solid(ink.shadow));
    b.circle(c, r, Fill::V(ink.disc[0], ink.disc[1]));
    b.circle_stroke(c, r - 0.6 * k, 1.1 * k, with_alpha(ink.rim, 0.8));
    if (st.hovered || st.active) && !off {
        b.circle(c, r, Fill::Solid(with_alpha(ink.pointer, 0.05)));
    }
    let dir = egui::Vec2::angled(angle(v));
    b.segment(
        c + dir * (r * 0.30),
        c + dir * (r * 0.80),
        2.4 * k,
        if off { ink.fixed } else { ink.pointer },
        true,
    );
}

/// A value under its knob: the number in the board's 500 mono, its unit 3.5 points after it
/// in the sans, dimmer, the pair centred on `cx`; a value with no unit centred alone.
fn value(b: &mut Brush, s: &Style, m: &Map, ink: &Ink, (cx, y): (f32, f32), text: &str, off: bool) {
    let (num, unit) = split(text);
    let (vi, unit_ink) = if off {
        (ink.fixed, ink.fixed)
    } else {
        (ink.value, ink.unit)
    };
    let nw = Words::new(VALUE_SIZE, vi).mono_strong();
    if unit.is_empty() {
        nw.put(
            b,
            s,
            m,
            (cx, y),
            CELL_W,
            Align2::CENTER_CENTER,
            Src::Str(num),
        );
        return;
    }
    let uw = Words::new(UNIT_SIZE, unit_ink).weight(Weight::Medium);
    let ctx = b.ctx().clone();
    let a = nw.width(&ctx, s, m, Src::Str(num));
    let z = uw.width(&ctx, s, m, Src::Str(unit));
    let x0 = cx - (a + UNIT_GAP + z) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, y),
        a + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    uw.put(
        b,
        s,
        m,
        (x0 + a + UNIT_GAP, y),
        z + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(unit),
    );
}
