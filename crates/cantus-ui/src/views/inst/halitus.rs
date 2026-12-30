//! Halitus, the saxophone: its editor (round 51, ADR 0193), on the kit's device shell
//! (ADR 0024 §8). Play and Edit show the instrument on its stage ([`front`]); this file has
//! the view of cards that *Classic* in the ⋯ menu keeps, the presets and the inspector's
//! small picture.
//!
//! - **Play**: the display down the left — the instrument, the note it sounds, its dynamic
//!   and whether the note was folded into the range by octaves — and down the right the
//!   instrument (alto or tenor), the breath («Aire») and the vibrato, the dynamic's source,
//!   the tuning and the output.
//! - **Edit**: the same parts, each with its card, the whole stack scrolling when taller
//!   than the window.
//! - **Matrix**: the frame's modulation matrix, as every instrument's.
//!
//! Every drag is one step of the project's undo; every switch a command.

#[path = "halitus_art.rs"]
pub mod art;
#[path = "halitus_fingers.rs"]
pub mod fingers;
#[path = "halitus_front.rs"]
pub mod front;
#[path = "halitus_places.rs"]
mod places;
#[path = "halitus_reed_cycles.rs"]
mod reed_cycles;

use super::face;
use super::organ::parts::{cells, paint_card, switch, tail_rect, Card, Rows};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::knob::KnobSize;
use crate::kit::text::Src;
use crate::kit::{well, with_brush, Function, State as KitState, Style};
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::halitus::tel;
use egui::{Pos2, Rect, Sense, Vec2};

/// The instruments, in `inst`'s order (`cantus_core::inst::halitus::INSTRUMENTS`).
const INSTRUMENTS: [Src<'static>; 2] = [
    Src::Key("halitus.inst_kind.alto"),
    Src::Key("halitus.inst_kind.tenor"),
];
/// How overlapping notes play, in `legato`'s order (round 25).
const LEGATO_KINDS: [Src<'static>; 2] = [
    Src::Key("halitus.legato_kind.tongued"),
    Src::Key("halitus.legato_kind.slurred"),
];
/// The dynamic's sources, in `dyn.src`'s order.
const DYN_SOURCES: [Src<'static>; 3] = [
    Src::Key("halitus.dyn_src_kind.vel"),
    Src::Key("halitus.dyn_src_kind.breath"),
    Src::Key("halitus.dyn_src_kind.expr"),
];

/// The factory presets: the alto and the tenor as the reference plays them, and each with
/// the jaw's vibrato and a breathier reed. Their sound is the owner's to judge. Each sits at
/// its role's level by `gain`, a gain stage that moves no timbre: -6.5 and -7 dB while the voice
/// stood 6.3 to 7.1 LU over the lead's target; `DSP_VERSION` 50 lowered the whole instrument by
/// 6.5 dB (and shortened its release), and with the old trims they measured 8.8 (alto) and 9.4
/// to 9.5 LU (tenor) under it.
pub const FACTORY_PRESETS: &[FactoryPreset] = &[
    FactoryPreset {
        label_key: "halitus.preset.alto",
        values: &[("inst", 0.0), ("gain", 2.5)],
        text: &[],
        tags: &["preset.role.lead", "preset.style.jazz"],
    },
    FactoryPreset {
        label_key: "halitus.preset.alto_ballad",
        values: &[
            ("inst", 0.0),
            ("vib.depth", 10.0),
            ("vib.rate", 4.85),
            ("aire", 6.0),
            ("gain", 2.5),
        ],
        text: &[],
        tags: &[
            "preset.role.lead",
            "preset.style.jazz",
            "preset.style.worship",
        ],
    },
    FactoryPreset {
        label_key: "halitus.preset.tenor",
        values: &[("inst", 1.0), ("gain", 2.5)],
        text: &[],
        tags: &["preset.role.lead", "preset.style.jazz"],
    },
    FactoryPreset {
        label_key: "halitus.preset.tenor_smoky",
        values: &[
            ("inst", 1.0),
            ("vib.depth", 12.0),
            ("vib.rate", 4.6),
            ("aire", 9.0),
            ("gain", 2.5),
        ],
        text: &[],
        tags: &["preset.role.lead", "preset.style.jazz", "preset.style.rnb"],
    },
];

/// The height of a card with a `body`, at 100 %.
fn card_h(body: f32) -> f32 {
    24.0 + 8.0 + body + 8.0
}

/// A card of cells: the title, and `keys` across its body.
#[allow(clippy::too_many_arguments)]
fn cells_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    rect: Rect,
    s: &Style,
    title: &str,
    f: Function,
    keys: &[&str],
) {
    let sf = s.function(f);
    let cr = paint_card(ui, rect, s, &Card::new(title, f));
    cells(app, ui, cr.body, track, spec, keys, &sf, KnobSize::M);
}

/// A card whose title holds a switch (`key` over `choices`) and whose body holds `keys`.
#[allow(clippy::too_many_arguments)]
fn switched_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    rect: Rect,
    s: &Style,
    title: &str,
    f: Function,
    key: &str,
    choices: &[Src<'static>],
    tail: f32,
    keys: &[&str],
) {
    let sf = s.function(f);
    let cr = paint_card(ui, rect, s, &Card::new(title, f).tail(tail));
    let tr = tail_rect(&cr, s, tail);
    switch(app, ui, tr, track, spec, key, choices, &sf);
    cells(app, ui, cr.body, track, spec, keys, &sf, KnobSize::M);
}

/// The note now, as a player reads it: (sounding key or `None`, instrument 0/1, the
/// dynamic 0 … 4, folded).
fn now(app: &CantusApp, spec: &NativeSpec) -> (Option<u8>, usize, f32, bool) {
    let t = app.inst_telemetry();
    let alive = t[tel::ALIVE] > 0.0;
    let key = (alive && t[tel::KEY] > 0.0).then(|| t[tel::KEY].round().clamp(0.0, 127.0) as u8);
    let inst = if alive {
        t[tel::INSTRUMENT].round() as usize
    } else {
        spec.get("inst").round().max(0.0) as usize
    };
    (key, inst.min(1), t[tel::DYNAMIC], t[tel::FOLDED] > 0.5)
}

/// The sounding range of each instrument (concert MIDI keys, `cantus_dsp::halitus`).
fn range(inst: usize) -> (u8, u8) {
    cantus_dsp::halitus::Instrument::from_index(inst as f32).range()
}

/// Instrument `inst`'s places in its picture.
fn places(inst: usize) -> &'static places::Places {
    art::places(inst)
}

/// *Classic*'s display: the note, the instrument and its dynamic, and the instrument's range
/// with the note on it.
fn scene(app: &CantusApp, ui: &egui::Ui, d: Rect, spec: &NativeSpec, s: &Style) {
    use crate::kit::text::{paint, Role, Text};
    let (key, inst, dynamic, folded) = now(app, spec);
    let note = key.map_or("—".to_string(), crate::note_names::name);
    let marks = ["pp", "p", "mf", "f", "ff"];
    let mark = marks[(dynamic.round().max(0.0) as usize).min(4)];
    let inst_key = ["halitus.inst_kind.alto", "halitus.inst_kind.tenor"][inst];
    let (lo, hi) = range(inst);
    let k = s.tk();
    let pad = s.s(12.0);
    let inner = d.shrink(pad);
    with_brush(&ui.painter_at(d), |b| {
        let title = Rect::from_min_size(inner.min, Vec2::new(inner.width(), s.s(18.0)));
        let t = Text::key(inst_key, Role::Title, s.t.text_dim).align(egui::Align2::LEFT_CENTER);
        let _ = paint(b, title, &t, k);
        let big = Rect::from_center_size(
            Pos2::new(inner.center().x, inner.top() + inner.height() * 0.42),
            Vec2::new(inner.width(), s.s(44.0)),
        );
        let t = Text::new(note.as_str(), Role::Hero, s.hue).align(egui::Align2::CENTER_CENTER);
        let _ = paint(b, big, &t, k);
        let below = Rect::from_min_size(
            Pos2::new(inner.left(), big.bottom() + s.s(4.0)),
            Vec2::new(inner.width(), s.s(18.0)),
        );
        let shown = if key.is_some() { mark } else { "" };
        let t = Text::new(shown, Role::Value, s.t.text).align(egui::Align2::CENTER_CENTER);
        let _ = paint(b, below, &t, k);
        // The range: a rule from the lowest key to the highest, the note a dot on it.
        let y = inner.bottom() - s.s(22.0);
        if y > below.bottom() + s.s(8.0) {
            let (x0, x1) = (inner.left() + s.s(8.0), inner.right() - s.s(8.0));
            b.polyline(
                &[Pos2::new(x0, y), Pos2::new(x1, y)],
                s.s(1.5),
                s.t.text_dim,
            );
            for (x, v) in [(x0, lo), (x1, hi)] {
                b.polyline(
                    &[Pos2::new(x, y - s.s(4.0)), Pos2::new(x, y + s.s(4.0))],
                    s.s(1.5),
                    s.t.text_dim,
                );
                let label = crate::note_names::name(v);
                let r = Rect::from_center_size(
                    Pos2::new(x, y + s.s(13.0)),
                    Vec2::new(s.s(48.0), s.s(14.0)),
                );
                let t = Text::new(label.as_str(), Role::Micro, s.t.text_dim)
                    .align(egui::Align2::CENTER_CENTER);
                let _ = paint(b, r, &t, k);
            }
            if let Some(kk) = key {
                let f = (kk.clamp(lo, hi) - lo) as f32 / (hi - lo).max(1) as f32;
                let x = x0 + (x1 - x0) * f;
                b.circle(Pos2::new(x, y), s.s(4.5), crate::kit::Fill::Solid(s.hue));
            }
            if folded && key.is_some() {
                let r = Rect::from_min_size(
                    Pos2::new(inner.left(), y - s.s(24.0)),
                    Vec2::new(inner.width(), s.s(14.0)),
                );
                let t = Text::key("halitus.read.folded", Role::Micro, s.t.text_dim)
                    .align(egui::Align2::CENTER_CENTER);
                let _ = paint(b, r, &t, k);
            }
        }
    });
}

/// The display's card: the scene, on the face's display.
fn scene_card(app: &CantusApp, ui: &mut egui::Ui, spec: &NativeSpec, rect: Rect, s: &Style) {
    let ss = s.function(Function::Source);
    let display = (rect.height() / s.k - 24.0 - 1.0 - 6.0).max(60.0);
    let cr = paint_card(
        ui,
        rect,
        s,
        &Card::new("instrument.halitus", Function::Source).display(display),
    );
    if let Some(d) = cr.display {
        let sd = face::on_display(&ss);
        scene(app, ui, d, spec, &sd);
        with_brush(&ui.painter_at(d), |b| face::cover(b, d, &sd));
    }
}

/// The instrument: alto or tenor, how overlapping notes play, its breath and its vibrato.
fn instrument_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    rect: Rect,
    s: &Style,
) {
    let sd = s.function(Function::Source);
    let cr = paint_card(ui, rect, s, &Card::new("halitus.inst", Function::Source));
    let sw = Rect::from_min_size(cr.body.min, Vec2::new(cr.body.width(), s.s(24.0)));
    switch(app, ui, sw, track, spec, "inst", &INSTRUMENTS, &sd);
    // round 25: a note over a held one is tongued or slurred
    let lg = Rect::from_min_size(
        Pos2::new(cr.body.left(), sw.bottom() + s.s(6.0)),
        Vec2::new(cr.body.width(), s.s(24.0)),
    );
    switch(app, ui, lg, track, spec, "legato", &LEGATO_KINDS, &sd);
    let knobs = Rect::from_min_max(
        Pos2::new(cr.body.left(), lg.bottom() + s.s(6.0)),
        cr.body.max,
    );
    cells(
        app,
        ui,
        knobs,
        track,
        spec,
        &["aire", "vib.depth", "vib.rate"],
        &sd,
        KnobSize::M,
    );
}

/// The Play view: the display down the left, the instrument, the dynamic with the tuning,
/// and the output down the right.
pub fn play(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, spec: &NativeSpec, s: &Style) {
    let area = ui.max_rect();
    let mut cols = Rows::new(area, s);
    let c = cols.row(area.height(), &[0.5, 0.5]);
    scene_card(app, ui, spec, c[0], s);
    let mut rows = Rows::new(c[1], s);
    let r1 = rows.row(s.s(card_h(24.0 + 6.0 + 24.0 + 6.0 + 86.0)), &[1.0]);
    instrument_card(app, ui, track, spec, r1[0], s);
    let r2 = rows.row(s.s(card_h(86.0)), &[1.0]);
    switched_card(
        app,
        ui,
        track,
        spec,
        r2[0],
        s,
        "halitus.dynamic",
        Function::Dynamics,
        "dyn.src",
        &DYN_SOURCES,
        220.0,
        &["bend", "transpose", "fine"],
    );
    let r3 = rows.row(s.s(card_h(86.0)), &[1.0]);
    cells_card(
        app,
        ui,
        track,
        spec,
        r3[0],
        s,
        "halitus.output",
        Function::Output,
        &["gain", "seed"],
    );
}

/// The Edit view: the same parts, the display beside the instrument; taller than the
/// window, it scrolls there.
pub fn body(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, spec: &NativeSpec, s: &Style) {
    let gutter = s.d(4.0);
    let heights = [
        s.s(card_h(24.0 + 6.0 + 24.0 + 6.0 + 86.0)),
        s.s(card_h(86.0)),
    ];
    let total = heights.iter().sum::<f32>() + gutter * (heights.len() - 1) as f32;
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), total), Sense::hover());
    let mut rows = Rows::new(area, s);
    let r1 = rows.row(heights[0], &[0.45, 0.55]);
    scene_card(app, ui, spec, r1[0], s);
    instrument_card(app, ui, track, spec, r1[1], s);
    let r2 = rows.row(heights[1], &[0.62, 0.38]);
    switched_card(
        app,
        ui,
        track,
        spec,
        r2[0],
        s,
        "halitus.dynamic",
        Function::Dynamics,
        "dyn.src",
        &DYN_SOURCES,
        220.0,
        &["bend", "transpose", "fine"],
    );
    cells_card(
        app,
        ui,
        track,
        spec,
        r2[1],
        s,
        "halitus.output",
        Function::Output,
        &["gain", "seed"],
    );
}

/// The inspector's small picture: the instrument itself at rest, and its name, on a well.
pub fn preview(ui: &mut egui::Ui, spec: &NativeSpec) -> egui::Response {
    use crate::kit::text::{paint, Role, Text};
    let s = Style::current().function(Function::Source);
    let w = ui.available_width().max(s.s(160.0));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, s.s(48.0)), Sense::hover());
    let inst = (spec.get("inst").round().max(0.0) as usize).min(1);
    let key = ["halitus.inst_kind.alto", "halitus.inst_kind.tenor"][inst];
    let painter = ui.painter_at(rect);
    with_brush(&painter, |b| {
        well::paint(b, rect, &s, KitState::REST, None);
    });
    let ppp = ui.ctx().pixels_per_point();
    let high = ((rect.height() - s.s(6.0)) * ppp).round() / ppp;
    let mut left = rect.left() + s.s(8.0);
    if let Some((tex, wide)) = art::tile(ui.ctx(), inst, high * ppp) {
        let whole = |v: f32| (v * ppp).round() / ppp;
        let min = Pos2::new(whole(left), whole(rect.center().y - 0.5 * high));
        let at = Rect::from_min_size(min, Vec2::new(whole(high * wide), high));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(
            tex,
            at,
            uv,
            crate::kit::skin::boards::HALITUS_NIGHT.white.rgb(),
        );
        left = at.right() + s.s(8.0);
    }
    with_brush(&painter, |b| {
        let t = Text::key(key, Role::Value, s.hue).align(egui::Align2::LEFT_CENTER);
        let at = Rect::from_min_max(Pos2::new(left, rect.top()), rect.max).shrink(s.s(4.0));
        let _ = paint(b, at, &t, s.tk());
    });
    resp
}

/// `--editor halitus`: the default alto, a note held.
pub fn demo_setup(app: &mut CantusApp, track: TrackId) {
    let _ = track;
    if !app.engine.is_live() {
        demo_feed(app);
    }
}

/// For screenshots and tests with no engine: the alto's C♯4 at mf.
pub fn demo_feed(app: &mut CantusApp) {
    let mut t = [0.0; cantus_engine::TELEMETRY_LEN];
    t[0] = 1.0;
    t[1] = 1.0;
    t[tel::ALIVE] = 1.0;
    t[tel::INSTRUMENT] = 0.0;
    t[tel::KEY] = 61.0;
    t[tel::DYNAMIC] = 2.0;
    app.inst.injected = Some(t);
}
