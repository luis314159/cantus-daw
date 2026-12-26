//! What the modulation family's editors share (ADR 0055): the LFO card (sync, rate or
//! note value, shape, soft edge, swing, stereo spread and start phase), the **movement
//! display** — what the LFO does over two cycles, drawn from the same settings the DSP
//! reads, with a playhead where the unit is now — and the pills every one of them prints.
//!
//! Each editor maps the LFO through its own picture (a gain, a pan, a delay, a sweep), so
//! the display takes a function from a position in cycles to the left and right values.

use super::canvas::{self, Ink};
use super::controls::{self, Size};
use super::frame;
use super::host::FxHost;
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self as ktext, Elide, Policy, Role, Src, Text};
use crate::kit::{with_brush, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::{self, Shape};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// A card's style in a modulation unit: the function's hue in the plain look; in a unit's
/// own face, its accent for the Mod function too — the theme's modulation hue stays for
/// modulation cues (a knob's rings, the live dot; ADR 0074), never a unit's identity.
pub fn own(s: &Style, f: crate::kit::Function) -> Style {
    if f == crate::kit::Function::Mod && s.skin.accent.is_some() {
        body(s)
    } else {
        s.function(f)
    }
}

/// A modulation unit's body style: the device frame asks for the family's function (Mod),
/// and a skinned style keeps the theme's modulation hue for it (ADR 0074); in the unit's
/// own face the body paints in its accent instead (as the tokens' tone hue holds it).
pub fn body(s: &Style) -> Style {
    let out = if s.skin.accent.is_some() && s.hue_tok == Some(crate::kit::Tok::HueMod) {
        Style {
            hue: s.t.hue_tone,
            hue_tok: Some(crate::kit::Tok::HueTone),
            ..*s
        }
    } else {
        *s
    };
    faced(&out)
}

// ---- r45:polish: inks derived from what they are painted on ----------------------------

/// r45:polish — a unit's face for its controls (round 45's checker): a greyed control's
/// words in the theme's own disabled ink — the face tinted it, so neither the checker nor a
/// reader could tell "not used now" from a faint word (Flexus's envelope, Phasis's edge,
/// Tremor's swing at 3:1) — and the units of measure at 4.5:1 on every colour the face's
/// material paints a card ("ct" on Vibrans's smoked glass at 4.1:1). The plain look is
/// left as it is.
pub fn faced(s: &Style) -> Style {
    let mut out = *s;
    if !s.skin.is_plain() {
        out.t.disabled = crate::kit::tokens::current().disabled;
        out.t.placeholder = on_card(s, s.t.placeholder);
    }
    out
}

/// r45:polish — the colours a card of `s` is painted in: its deck, and the darkest and the
/// lightest its material makes of it ([`crate::kit::skin::materials::extremes`]).
pub fn card_grounds(s: &Style) -> [egui::Color32; 3] {
    use crate::kit::skin::materials::{extremes, Surface};
    let [d, l] = extremes(s.skin.material, Surface::Card, &s.t, s.t.deck);
    [s.t.deck, d, l]
}

/// r45:polish — `c` as a word on a card of `s`: 4.5:1 on every colour of its material.
pub fn on_card(s: &Style, c: egui::Color32) -> egui::Color32 {
    crate::kit::color::ensure_contrast_all(c, &card_grounds(s), 4.5)
}

/// r45:polish — what a word on a translucent plate is held to: 4.5:1 and a margin for what
/// shows through the plate (a scope's dots, a curve's glow — round 45's checker found «−12»
/// and «−6» at 4.3–4.45:1 with the plate counted at 4.5).
pub const PLATE_WORD: f32 = 4.75;

/// r45:polish — `c` as a word on a display: [`PLATE_WORD`] on its ground, its lit top and
/// its plate laid over either.
pub fn on_plate(ink: &Ink, c: egui::Color32) -> egui::Color32 {
    use crate::kit::color::over;
    use crate::kit::color::shade;
    let (g, top) = (ink.ground, ink.look.ground_top);
    // The plate is laid over what was drawn there too (a scope's dots, a curve's fill): a
    // step either way of the ground under it, for the margin the checker found missing.
    let (up, down) = (shade(g, 0.08), shade(g, -0.08));
    crate::kit::color::ensure_contrast_all(
        c,
        &[
            g,
            top,
            over(ink.plate, g),
            over(ink.plate, top),
            over(ink.plate, up),
            over(ink.plate, down),
        ],
        PLATE_WORD,
    )
}

/// r45:polish — a word on an action key ([`controls::paint_key`]) in state `st`: 4.5:1 on
/// the key's ramp as it is painted (its lit top and its foot; at rest, hovered or held).
/// The mode keys' words read 3.1–4.4:1 on their lit keys («Classic II», «Tremolo»).
pub fn key_word(s: &Style, lit: bool, c: egui::Color32) -> egui::Color32 {
    use crate::kit::color::{opaque, shade};
    let (on, off) = controls::key_fills(s);
    let base = opaque(if lit { on } else { off });
    let mut g = [egui::Color32::TRANSPARENT; 6];
    for (i, b) in [base, shade(base, 0.04), shade(base, -0.03)]
        .into_iter()
        .enumerate()
    {
        let r = crate::kit::light::Raised::at(b, s.t.depth);
        g[2 * i] = opaque(r.top);
        g[2 * i + 1] = opaque(r.bottom);
    }
    crate::kit::color::ensure_contrast_all(c, &g, 4.5)
}

/// The family's characteristic displays (round 32, ADR 0074).
#[path = "modfx_face.rs"]
pub mod face;

/// Whether the engine speaks, for a face that rests when it does not (round 51).
#[path = "modfx_live.rs"]
mod live;
pub use live::Live;

/// The note values of the synced rates, as [`cantus_dsp::modfx_clock::DIVISIONS`] holds
/// them, by key: the one place that writes them. A dotted value ends in D, in Spanish in P
/// («puntillo», the glossary); a triplet in T in both. [`div_word`] reads them.
pub const DIV_KEYS: [&str; 17] = [
    "modfx.div.0",
    "modfx.div.1",
    "modfx.div.2",
    "modfx.div.3",
    "modfx.div.4",
    "modfx.div.5",
    "modfx.div.6",
    "modfx.div.7",
    "modfx.div.8",
    "modfx.div.9",
    "modfx.div.10",
    "modfx.div.11",
    "modfx.div.12",
    "modfx.div.13",
    "modfx.div.14",
    "modfx.div.15",
    "modfx.div.16",
];

/// The note value `i` (an index into [`cantus_dsp::modfx_clock::DIVISIONS`], held inside it)
/// in the interface's language: "1/8D", in Spanish "1/8P". It lives for the program.
pub fn div_word(i: usize) -> &'static str {
    frame::tr(DIV_KEYS[i.min(DIV_KEYS.len() - 1)])
}

/// [`div_word`] of a `div` parameter's value.
pub fn div_word_of(v: f32) -> &'static str {
    div_word(v.round().max(0.0) as usize)
}

/// The note value `beats` long, by its place in the table.
pub fn div_of(beats: f64) -> usize {
    cantus_dsp::modfx_clock::DIVISIONS
        .iter()
        .position(|d| (*d - beats).abs() < 1e-4)
        .unwrap_or(cantus_dsp::modfx_clock::DIV_EIGHTH)
}

/// The song's tempo as the unit has it, or the host's while the unit rests (`shown`: whether
/// [`Live`] takes its reading for now).
pub fn tempo_now(host: &dyn FxHost, t: &[f32; 64], shown: bool) -> f32 {
    if shown && t[tel::TEMPO] > 0.0 {
        t[tel::TEMPO]
    } else {
        (host.transport().ticks_per_second * 60.0 / cantus_core::PPQ as f64) as f32
    }
}

/// The same note values as English writes them, for what is not a reader's word (Fluctus's
/// title until its own face reads [`div_word`]).
pub const DIV_NAMES: [&str; 17] = [
    "8/1", "4/1", "2/1", "1/1", "1/2D", "1/2", "1/4D", "1/2T", "1/4", "1/8D", "1/4T", "1/8",
    "1/16D", "1/8T", "1/16", "1/16T", "1/32",
];

/// The shapes' names, by index (`modfx.shape.{i}`).
pub const SHAPE_KEYS: [&str; 6] = [
    "modfx.shape.0",
    "modfx.shape.1",
    "modfx.shape.2",
    "modfx.shape.3",
    "modfx.shape.4",
    "modfx.shape.5",
];

// ---- pills ----------------------------------------------------------------------------

pub fn div_pill(v: f32, b: &mut String) {
    b.push_str(div_word_of(v));
}

pub fn pct_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}%", v * 100.0);
}

pub fn deg_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0}\u{b0}");
}

/// A level with its sign, a true minus (U+2212) as typeset: `+0.0 dB`, `\u{2212}24.0 dB`.
pub fn db_pill(v: f32, b: &mut String) {
    signed_1(v, b);
    b.push_str(" dB");
}

/// `v` to one decimal with its sign, a true minus (U+2212): `+1.5`, `\u{2212}0.5`, `+0.0`
/// (a value that rounds to zero carries no minus).
pub fn signed_1(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.1}", -r);
    } else {
        let _ = write!(b, "+{:.1}", r.abs());
    }
}

/// A level as [`db_pill`] writes it, but its zero plain: `+3.3 dB`, `\u{2212}2.0 dB`, `0.0 dB`.
pub fn level_pill(v: f32, b: &mut String) {
    if (v * 10.0).round() == 0.0 {
        b.push_str("0.0 dB");
    } else {
        db_pill(v, b);
    }
}

pub fn ms_pill(v: f32, b: &mut String) {
    controls::write_readout(v, "ms", b);
}

pub fn hz_pill(v: f32, b: &mut String) {
    if v < 10.0 {
        let _ = write!(b, "{v:.2} Hz");
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

// ---- the LFO card ---------------------------------------------------------------------

/// What an editor's LFO card holds besides the rate and the shape.
#[derive(Copy, Clone, Debug, Default)]
pub struct LfoCard {
    /// The shapes it offers, in the table's order (empty: none; a vibrato offers two).
    pub shapes: &'static [Shape],
    pub edge: bool,
    pub swing: bool,
    pub spread: bool,
    pub offset: bool,
}

/// The width of an LFO card at 100 %.
pub fn lfo_card_width(c: &LfoCard) -> f32 {
    let mut sizes = vec![Size::M];
    for on in [c.edge, c.swing, c.spread, c.offset] {
        if on {
            sizes.push(Size::M);
        }
    }
    controls::cells_width(&sizes) + 4.0 + SWITCH_W + 16.0
}

/// The column of switches beside the cells: sync and the shapes.
pub const SWITCH_W: f32 = 168.0;

/// fx3:arca — the room an [`lfo_card_as`] card with whole words needs beyond its width.
pub const WHOLE_EXTRA: f32 = 56.0;

/// Whether the spec's LFO follows the song.
pub fn synced(host: &dyn FxHost) -> bool {
    host.spec().get("sync") >= 0.5
}

/// The LFO card: the sync switch and the shapes in a column, then rate (or note value),
/// edge, swing, spread and start phase as cells.
pub fn lfo_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect, c: &LfoCard) {
    lfo_card_as(host, ui, s, rect, c, false);
}

/// fx3:arca — [`lfo_card`], its cells as wide as their parameters' whole names when `whole`
/// (never a short form: "Fase estéreo", not "Estéreo"); the caller's card leaves the room
/// ([`WHOLE_EXTRA`]).
pub fn lfo_card_as(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    c: &LfoCard,
    whole: bool,
) {
    lfo_card_with(host, ui, s, rect, c, whole, &mut |host, ui| {
        rate_cell(host, ui, s, Size::M)
    });
}

/// r45:polish — [`lfo_card`] with its rate cell drawn by `rate` (Concentus's models show
/// the rate they fix, not the stored one).
pub fn lfo_card_with(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    c: &LfoCard,
    whole: bool,
    rate: &mut dyn FnMut(&mut dyn FxHost, &mut egui::Ui),
) {
    let cell =
        |host: &mut dyn FxHost, ui: &mut egui::Ui, key: &'static str, pill: controls::Pill<'_>| {
            if whole {
                super::phasis::whole(ui, s, host, key, Some(pill));
            } else {
                controls::param_with(ui, s, host, key, Size::M, Some(pill));
            }
        };
    controls::card(ui, s, rect, Src::Key("modfx.card.lfo"), None, |ui, _| {
        controls::column(ui, s, SWITCH_W, |ui| {
            let labels = [Src::Key("modfx.sync.0"), Src::Key("modfx.sync.1")];
            controls::segmented_param(ui, s, host, "sync", &labels, SWITCH_W);
            if !c.shapes.is_empty() {
                shape_keys(host, ui, s, SWITCH_W, c.shapes);
            }
        });
        rate(host, ui);
        if c.edge {
            let stepped = Shape::from_index(host.spec().get("shape")).has_edge();
            let on = stepped || c.shapes.is_empty();
            let r = ui.add_enabled_ui(on, |ui| {
                cell(host, ui, "edge", &pct_pill);
            });
            greyed_tip(ui, &r.response, on, "modfx.p.edge", "modfx.greyed.edge");
        }
        if c.swing {
            let on = synced(host);
            let r = ui.add_enabled_ui(on, |ui| {
                // 0 … 100 %, as the exported plug-ins and a typed value read it: 0 straight,
                // 100 % the second cycle of each pair half a cycle late (an MPC's 75 %).
                cell(host, ui, "swing", &pct_pill);
            });
            greyed_tip(ui, &r.response, on, "modfx.p.swing", "modfx.greyed.swing");
        }
        if c.spread {
            cell(host, ui, "spread", &deg_pill);
        }
        if c.offset {
            cell(host, ui, "offset", &deg_pill);
        }
    });
}

/// The rate: a note value while synced, Hz while free — one cell that changes with the
/// switch.
pub fn rate_cell(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, size: Size) {
    if synced(host) {
        controls::param_with(ui, s, host, "div", size, Some(&div_pill));
    } else {
        controls::param_with(ui, s, host, "rate", size, Some(&hz_pill));
    }
}

/// The shapes as keys with their waves drawn on them; the lit one is the LFO's. A
/// shape's value is its index in the list.
pub fn shape_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    width: f32,
    shapes: &[Shape],
) {
    let now = host.spec().get("shape").round().max(0.0) as usize;
    let (rect, _) = ui.allocate_exact_size(vec2(width * s.k, s.d(controls::ROW)), Sense::hover());
    let n = shapes.len().max(1);
    let gap = s.d(2.0);
    let w = (rect.width() - gap * (n - 1) as f32) / n as f32;
    for (i, &shape) in shapes.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(rect.left() + i as f32 * (w + gap), rect.top()),
            vec2(w, rect.height()),
        );
        let resp = ui.interact(r, ui.id().with(("modfx-shape", i)), Sense::click());
        let st = crate::kit::State::of(&resp, false).lit(i == now);
        if ui.is_rect_visible(r) {
            with_brush(ui.painter(), |b| {
                controls::paint_key(b, r, s, st, Src::Str(""));
                let ink = if i == now { s.t.text } else { s.hue };
                shape_glyph(b, r.shrink2(vec2(5.0 * s.k, 5.0 * s.k)), shape, ink, s.k);
            });
        }
        // The row is the parameter's control: each button its menu and the learn mode
        // (round 29, review 2 of ADR 0062, #44).
        let name = host
            .spec()
            .kind
            .param("shape")
            .map_or("", |p| frame::tr(p.label_key));
        let learnt = controls::stepped_offer(ui, s, host, "shape", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(SHAPE_KEYS[i]),
                frame::tr("modfx.shape_tip"),
                Caps::NONE,
            );
        }
    }
}

/// One cycle of a shape in a small box.
pub fn shape_glyph(b: &mut crate::kit::Brush, r: Rect, shape: Shape, ink: egui::Color32, k: f32) {
    const N: usize = 25;
    let mut pts = [Pos2::ZERO; N];
    for (j, p) in pts.iter_mut().enumerate() {
        let ph = j as f64 / (N - 1) as f64;
        let v = modfx_lfo::wave(shape, ph.min(0.9999), 0, 0.15, 7);
        *p = pos2(
            r.left() + r.width() * ph as f32,
            r.center().y - v * r.height() * 0.5,
        );
    }
    b.polyline(&pts, 1.4 * k, ink);
}

// ---- the movement display -------------------------------------------------------------

/// What the display draws: a value per channel for a position in cycles, both in −1 … 1
/// (the top of the display is 1).
pub type Curve<'a> = &'a dyn Fn(f64) -> (f32, f32);

/// The movement display: two cycles of `curve`, the right channel faint under the left
/// when they differ, the cycle lines, a playhead at the unit's phase (from the telemetry),
/// and the rate in words in the corner. `top`/`bottom` name the display's ends.
#[allow(clippy::too_many_arguments)]
pub fn movement(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    host: &dyn FxHost,
    tel: &[f32; 64],
    curve: Curve<'_>,
    top: &str,
    bottom: &str,
) {
    movement_with(
        ui,
        s,
        rect,
        host,
        tel,
        curve,
        top,
        bottom,
        &Extras::default(),
    );
}

/// What a display may draw beyond its left and right curves.
#[derive(Default)]
pub struct Extras<'a> {
    /// More curves, faint (a chorus's other voices).
    pub more: &'a [&'a dyn Fn(f64) -> f32],
    /// The rate in Hz when the unit's own table does not say it (a chorus model's fixed
    /// rate).
    pub hz: Option<f64>,
    /// The unit's own marks over its curves (round 32, ADR 0074).
    pub marks: face::Marks,
    /// Where on the two cycles the unit is now, when its curve carries a start phase or
    /// swing (Tremor); otherwise the telemetry's phase, in the first cycle.
    pub place: Option<f64>,
}

/// [`movement`] with [`Extras`].
#[allow(clippy::too_many_arguments)]
pub fn movement_with(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    host: &dyn FxHost,
    tel: &[f32; 64],
    curve: Curve<'_>,
    top: &str,
    bottom: &str,
    extras: &Extras<'_>,
) {
    let ink = Ink::of(s);
    let k = s.k;
    const N: usize = 241;
    let cycles = 2.0f64;
    let plot = rect.shrink2(vec2(10.0 * k, 14.0 * k));
    let y_of = |v: f32| plot.center().y - v.clamp(-1.0, 1.0) * plot.height() * 0.5;
    let mut left = [Pos2::ZERO; N];
    let mut right = [Pos2::ZERO; N];
    let mut differ = false;
    for j in 0..N {
        let c = cycles * j as f64 / (N - 1) as f64;
        let (a, b) = curve(c);
        let x = plot.left() + plot.width() * j as f32 / (N - 1) as f32;
        left[j] = pos2(x, y_of(a));
        right[j] = pos2(x, y_of(b));
        differ |= (a - b).abs() > 1e-4;
    }
    let spec = host.spec();
    // The unit's marks only in its own face: with the switch off, the picture as before.
    let marks = if face::own_face(s) {
        extras.marks
    } else {
        face::Marks::None
    };
    with_brush(&ui.painter_at(rect), |b| {
        canvas::ground_b(b, rect, &ink, s.hue_tok);
        // The middle line and the cycle lines.
        b.hline(
            plot.left(),
            plot.right(),
            plot.center().y,
            b.px(),
            ink.grid_strong,
        );
        for q in [0.25f32, 0.75] {
            let y = plot.top() + plot.height() * q;
            b.hline(plot.left(), plot.right(), y, b.px(), ink.grid);
        }
        for c in 0..=2 {
            let x = plot.left() + plot.width() * c as f32 / 2.0;
            b.vline(x, plot.top(), plot.bottom(), b.px(), ink.grid_strong);
        }
        b.area(&left, plot.bottom(), ink.fill(0.6));
        for more in extras.more {
            let mut pts = [Pos2::ZERO; N];
            for (j, p) in pts.iter_mut().enumerate() {
                let c = cycles * j as f64 / (N - 1) as f64;
                let x = plot.left() + plot.width() * j as f32 / (N - 1) as f32;
                *p = pos2(x, y_of(more(c)));
            }
            b.polyline(&pts, 1.2 * k, ink.faint);
        }
        // The right channel: the face's second voice, or the faint line.
        let (rc, rw) = face::right_line(s, &ink);
        if differ {
            canvas::trace(b, &right, rw * k, rc, &ink);
        }
        match marks {
            face::Marks::Buckets => {
                // A bucket brigade's stages: the lines thinner, beads along them.
                if differ {
                    face::beads(b, &right, 9.0 * k, 1.9 * k, rc);
                }
                canvas::trace(b, &left, 1.4 * k, ink.hue, &ink);
                face::beads(b, &left, 9.0 * k, 2.2 * k, ink.hue);
            }
            _ => canvas::trace(b, &left, 2.0 * k, ink.hue, &ink),
        }
        if let face::Marks::Crossings(v) = marks {
            face::crossings(
                b,
                &left,
                y_of(v),
                k,
                face::second_voice(s, &ink).unwrap_or(ink.text),
            );
        }
        // Where the unit is now: where it says, or in the first cycle by the telemetry's
        // phase.
        let now = (tel[tel::BLOCKS] > 0.0).then(|| {
            let phase = f64::from(tel[tel::PHASE_L].clamp(0.0, 1.0));
            let at = extras.place.unwrap_or(phase).clamp(0.0, cycles);
            let x = plot.left() + plot.width() * (at / cycles) as f32;
            let (a, _) = curve(at);
            (x, a)
        });
        if let Some((x, a)) = now {
            b.vline(x, plot.top(), plot.bottom(), 1.0 * k, ink.text);
            if marks != face::Marks::Chart {
                b.dot(pos2(x, y_of(a)), 3.5 * k, ink.text);
            }
        }
        // The ends' names, and the rate in words (their rects: the marks keep clear of them).
        let mut words = [Rect::NOTHING; 3];
        for (slot, (word, at, align)) in [
            (top, rect.top() + 3.0 * k, Align2::LEFT_TOP),
            (bottom, rect.bottom() - 3.0 * k, Align2::LEFT_BOTTOM),
        ]
        .into_iter()
        .enumerate()
        {
            // Words in capitals; a number keeps its unit as written ("6.4 ms").
            let numeric =
                word.starts_with(|c: char| c.is_ascii_digit() || "+-\u{2212}".contains(c));
            // r45:polish — on a plate, as the rate is: a chart's paper ruled under «FULL»
            // crossed it (round 45's checker, Tremor).
            let t = Text::new(word, Role::Micro, on_plate(&ink, ink.dim)).caps(!numeric);
            let at = pos2(rect.left() + 6.0 * k, at);
            words[slot] = canvas::put(b, at, align, &t, k, Some(ink.plate));
        }
        let tempo = tel[tel::TEMPO];
        words[2] = if let Some(hz) = extras.hz {
            canvas::putf(
                b,
                pos2(rect.right() - 6.0 * k, rect.top() + 3.0 * k),
                Align2::RIGHT_TOP,
                Role::Value,
                ink.text,
                k,
                Some(ink.plate),
                format_args!("{hz:.2} Hz"),
            )
        } else if spec.get("sync") >= 0.5 {
            canvas::putf(
                b,
                pos2(rect.right() - 6.0 * k, rect.top() + 3.0 * k),
                Align2::RIGHT_TOP,
                Role::Value,
                ink.text,
                k,
                Some(ink.plate),
                format_args!(
                    "{} \u{b7} {:.0} {}",
                    div_word_of(spec.get("div")),
                    if tempo > 0.0 { tempo } else { 120.0 },
                    frame::tr("modfx.bpm")
                ),
            )
        } else {
            canvas::putf(
                b,
                pos2(rect.right() - 6.0 * k, rect.top() + 3.0 * k),
                Align2::RIGHT_TOP,
                Role::Value,
                ink.text,
                k,
                Some(ink.plate),
                format_args!("{:.2} Hz", spec.get("rate")),
            )
        };
        // The rate's plate is wider than its words (`canvas::put`).
        words[2] = words[2].expand2(vec2(3.0 * k, 1.0 * k));
        match marks {
            face::Marks::Chart => {
                let pen = now.map(|(x, a)| pos2(x, y_of(a)));
                face::chart(b, plot, pen, k, &ink, ink.text, &words);
            }
            face::Marks::Tuner => {
                let below = words[2].bottom();
                face::tuner(b, plot, below, now.map(|n| n.1), k, &ink, ink.hue);
            }
            _ => {}
        }
        canvas::edge_b(b, rect, &ink);
    });
}

/// The LFO's value at `c` cycles in, left and right: the same function the DSP plays (the
/// settings, the shape, the swing, the spread) — what [`movement`] draws.
pub fn lfo_at(lfo: &cantus_dsp::modfx_lfo::LfoSettings, spread: f32, c: f64) -> (f32, f32) {
    let mut l = cantus_dsp::modfx_lfo::Lfo::new(48_000.0);
    l.set(lfo, &cantus_dsp::modfx_clock::Clock::new());
    let (p, n) = l.phase_at(c);
    let (q, m) = l.phase_at(c + f64::from(spread));
    (
        modfx_lfo::wave(lfo.shape, p, n, lfo.edge, lfo.seed),
        modfx_lfo::wave(lfo.shape, q, m, lfo.edge, lfo.seed),
    )
}

// ---- a mode card ----------------------------------------------------------------------

/// The height at 100 % of a [`mode_strip`]: its title and one row of keys.
pub const MODE_STRIP_H: f32 = crate::kit::band::TITLE + 8.0 + 26.0 + 8.0;

/// The modes as a strip across the top (round 44, the owner's choice for Tremor): the keys
/// side by side, each as wide as its words, then what the chosen one does — so the
/// display below takes the whole width and no column is left half empty. Returns where each
/// key was drawn (tests aim at them).
#[allow(clippy::too_many_arguments)]
pub fn mode_strip(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    key: &'static str,
    title: &'static str,
    names: &[&'static str],
    words: &[&'static str],
    glyph: &dyn Fn(&mut crate::kit::Brush, Rect, usize, egui::Color32),
) -> [Rect; 8] {
    let now = (host.spec().get(key).round().max(0.0) as usize).min(names.len() - 1);
    let mut keys = [Rect::NOTHING; 8];
    controls::card(ui, s, rect, Src::Key(title), None, |ui, cr| {
        let inner = cr.body;
        let k = s.k;
        let row = s.d(26.0);
        let gap = s.d(6.0);
        let mut x = inner.left();
        let y = inner.top();
        for (i, name) in names.iter().enumerate() {
            let label = Text::key(name, Role::Control, s.t.text).caps(false);
            let w = ktext::measure(ui.ctx(), &label, s.tk()).x + row + 24.0 * k;
            let w = w.max(150.0 * k);
            let r = Rect::from_min_size(pos2(x, y), vec2(w, row));
            x += w + gap;
            if r.right() > inner.right() + 1.0 {
                break;
            }
            if let Some(slot) = keys.get_mut(i) {
                *slot = r;
            }
            let resp = ui.interact(r, ui.id().with((key, i)), Sense::click());
            let st = crate::kit::State::of(&resp, false).lit(i == now);
            with_brush(ui.painter(), |b| {
                controls::paint_key(b, r, s, st, Src::Str(""));
                let g = Rect::from_min_size(
                    pos2(r.left() + 6.0 * k, r.top() + 4.0 * k),
                    vec2(r.height() - 8.0 * k, r.height() - 8.0 * k),
                );
                let ink = if i == now { s.t.text } else { s.hue };
                glyph(b, g, i, ink);
                let at = Rect::from_min_max(pos2(g.right() + 7.0 * k, r.top()), r.max);
                // r45:polish — the chosen mode's word at 4.5:1 on its key's whole ramp
                // (round 45's checker: «Classic II» 3.2:1, «LFO» 3.1:1, «Tremolo» 4.4:1).
                let word = key_word(s, i == now, if i == now { s.t.text } else { s.t.label });
                let t = Text::key(name, Role::Control, word)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, at, &t, s.tk());
            });
            let learnt = controls::stepped_offer(ui, s, host, key, frame::tr(name), &resp);
            if resp.clicked() && i != now && !learnt {
                host.set(key, i as f32, None);
            }
            if resp.hovered() {
                hint::set_text(ui.ctx(), frame::tr(name), frame::tr(words[i]), Caps::NONE);
            }
        }
        // What the chosen one does, after the keys.
        let text = Rect::from_min_max(pos2(x + 8.0 * k, y), pos2(inner.right(), y + row));
        if text.width() > 40.0 * k {
            with_brush(ui.painter(), |b| {
                let t = Text::key(words[now], Role::Body, s.t.text_dim)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, text, &t, s.tk());
            });
        }
    });
    keys
}

/// A column of modes as keys, each with a picture and its name, and what the chosen one
/// does in two lines under them. `glyph` draws mode `i` in a box.
#[allow(clippy::too_many_arguments)]
pub fn mode_card(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    key: &'static str,
    title: &'static str,
    names: &[&'static str],
    words: &[&'static str],
    glyph: &dyn Fn(&mut crate::kit::Brush, Rect, usize, egui::Color32),
) {
    let now = (host.spec().get(key).round().max(0.0) as usize).min(names.len() - 1);
    controls::card(ui, s, rect, Src::Key(title), None, |ui, cr| {
        let inner = cr.body;
        let k = s.k;
        // A card taller than its keys need (a column beside the displays): the keys grow a
        // size step, up to 44 pt (as Nitor's list), and share what is left as gaps of up to
        // 12 pt — never a pile on top over an empty band (round 45, `polish`, ADR 0175 rule 3).
        let n = names.len().max(1) as f32;
        let room = inner.height() - s.d(3.0 + 3.0 + 16.0);
        let row = (room / n - s.d(3.0)).clamp(s.d(26.0), s.d(44.0)).floor();
        let gap = ((room - n * row) / n).clamp(s.d(3.0), s.d(12.0)).floor();
        let mut y = inner.top();
        for (i, name) in names.iter().enumerate() {
            let r = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), row));
            y += row + gap;
            if r.bottom() > inner.bottom() + 1.0 {
                break;
            }
            let resp = ui.interact(r, ui.id().with((key, i)), Sense::click());
            let st = crate::kit::State::of(&resp, false).lit(i == now);
            with_brush(ui.painter(), |b| {
                controls::paint_key(b, r, s, st, Src::Str(""));
                // The glyph grows less than its key, centred on it.
                let gs = (r.height() - 8.0 * k).min(s.d(22.0));
                let g = Rect::from_min_size(
                    pos2(r.left() + 6.0 * k, r.center().y - gs * 0.5),
                    vec2(gs, gs),
                );
                let ink = if i == now { s.t.text } else { s.hue };
                glyph(b, g, i, ink);
                let at = Rect::from_min_max(pos2(g.right() + 7.0 * k, r.top()), r.max);
                // r45:polish — 4.5:1 on the key's ramp («Classic II» 3.2:1 on its lit key).
                let word = key_word(s, i == now, if i == now { s.t.text } else { s.t.label });
                let t = Text::key(name, Role::Control, word)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, at, &t, s.tk());
            });
            let learnt = controls::stepped_offer(ui, s, host, key, frame::tr(name), &resp);
            if resp.clicked() && i != now && !learnt {
                host.set(key, i as f32, None);
            }
            if resp.hovered() {
                hint::set_text(ui.ctx(), frame::tr(name), frame::tr(words[i]), Caps::NONE);
            }
        }
        // What the chosen one does, in words.
        y += gap;
        let text = Rect::from_min_size(
            pos2(inner.left() + 2.0 * k, y),
            vec2(inner.width() - 2.0 * k, 16.0 * k),
        );
        if text.bottom() <= inner.bottom() + 1.0 {
            with_brush(ui.painter(), |b| {
                let t = Text::key(words[now], Role::Body, s.t.text_dim)
                    .caps(false)
                    .align(Align2::LEFT_TOP)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, text, &t, s.tk());
            });
        }
    });
}

/// A small meter of a level in dBFS from the telemetry: the frame's output meter.
pub fn out_meter(tel: &[f32; 64]) -> Option<frame::Levels> {
    let db = tel[tel::OUT_PEAK];
    (tel[tel::BLOCKS] > 0.0).then_some(frame::Levels {
        level: [db; 2],
        hold: [db; 2],
    })
}

/// A word in the middle of a display, on a plate: what an idle unit says ("Depth is 0 %:
/// the sound passes untouched").
pub fn idle_note(ui: &mut egui::Ui, s: &Style, rect: Rect, key: &'static str) {
    let ink = Ink::of(s);
    with_brush(&ui.painter_at(rect), |b| {
        let t = Text::key(key, Role::Body, ink.dim).caps(false);
        canvas::put(
            b,
            rect.center(),
            Align2::CENTER_CENTER,
            &t,
            s.k,
            Some(ink.plate),
        );
    });
}

/// The rate of a spec in words, for a line that is formatted without allocating: `1/8`
/// while synced, `4.00 Hz` free.
pub struct RateWords<'a>(pub &'a cantus_core::EffectSpec);

impl std::fmt::Display for RateWords<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let spec = self.0;
        if spec.kind.param("sync").is_some() && spec.get("sync") >= 0.5 {
            f.write_str(div_word_of(spec.get("div")))
        } else if spec.kind.param("rate").is_some() {
            write!(f, "{:.2} Hz", spec.get("rate"))
        } else {
            Ok(())
        }
    }
}

/// The rate an inspector preview names: the spec's (its division when synced, else its
/// rate), one the unit really plays at (a Juno model's), or none (the LFO not in use).
#[derive(Copy, Clone)]
pub enum PreviewRate<'a> {
    Spec(&'a cantus_core::EffectSpec),
    Hz(f32),
    Off,
}

impl std::fmt::Display for PreviewRate<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PreviewRate::Spec(spec) => std::fmt::Display::fmt(&RateWords(spec), f),
            PreviewRate::Hz(hz) => write!(f, "{hz:.2} Hz"),
            PreviewRate::Off => Ok(()),
        }
    }
}

/// The inspector line under a preview's picture: "mode · rate · amount", or "mode ·
/// amount" with no rate in use.
pub struct PreviewWords<'a> {
    pub mode: &'a str,
    pub rate: PreviewRate<'a>,
    pub amount: &'a dyn std::fmt::Display,
}

impl std::fmt::Display for PreviewWords<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.rate {
            PreviewRate::Off => write!(f, "{} \u{b7} {}", self.mode, self.amount),
            rate => write!(f, "{} \u{b7} {rate} \u{b7} {}", self.mode, self.amount),
        }
    }
}

/// The inspector's picture of a modulation unit: a cycle and a half of what it does in a
/// strip, and its mode, rate and amount in one line.
pub fn preview_strip(
    ui: &mut egui::Ui,
    spec: &cantus_core::EffectSpec,
    words: &PreviewWords<'_>,
    curve: &dyn Fn(f64) -> f32,
) -> egui::Response {
    use crate::design::space;
    let st = Style::current().function(frame::hue_of(spec.kind));
    let ink = Ink::of(&st);
    let h = space::GRID * 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let pic = Rect::from_min_size(rect.min, vec2(h * 2.0, h)).shrink(space::S1);
    const N: usize = 49;
    let mut pts = [Pos2::ZERO; N];
    for (j, p) in pts.iter_mut().enumerate() {
        let c = 1.5 * j as f64 / (N - 1) as f64;
        let v = curve(c).clamp(-1.0, 1.0);
        *p = pos2(
            pic.left() + pic.width() * j as f32 / (N - 1) as f32,
            pic.center().y - v * pic.height() * 0.45,
        );
    }
    with_brush(&ui.painter_at(rect), |b| {
        canvas::ground_b(b, rect, &ink, st.hue_tok);
        b.hline(
            pic.left(),
            pic.right(),
            pic.center().y,
            b.px(),
            ink.grid_strong,
        );
        b.polyline(&pts, 1.5, ink.hue);
        let place = Rect::from_min_max(pos2(pic.right() + space::S2, rect.top()), rect.max);
        canvas::line_in(
            b,
            place,
            Role::Body,
            ink.text,
            st.tk(),
            format_args!("{words}"),
        );
        let edge = if resp.hovered() { ink.hue } else { ink.edge };
        canvas::edge_b(b, rect, &Ink { edge, ..ink });
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), frame::tr("modfx.preview_tip"), "", Caps::NONE);
    }
    resp
}

/// The spec of the effect whose editor is open.
pub fn open_spec(app: &crate::app::CantusApp) -> Option<cantus_core::EffectSpec> {
    let (strip, effect, _) = app.fx.open?;
    app.project()
        .strip(strip)
        .and_then(|s| s.effect(effect))
        .map(|e| e.spec.clone())
}

thread_local! {
    /// r45:polish — the song's tempo for the pictures' demo runs (`views::fx::demo_feed`
    /// sets it): a demo at 128 BPM printed "128 BPM" under a song at 124 (round 45's review:
    /// Cribrum, Fluctus).
    static DEMO_BPM: std::cell::Cell<f64> = const { std::cell::Cell::new(128.0) };
}

/// r45:polish — the tempo the next demo runs play at.
pub fn set_demo_tempo(bpm: f64) {
    DEMO_BPM.with(|t| t.set(bpm));
}

/// r45:polish — the song's tempo for a demo (128 BPM when none was set).
pub fn demo_tempo() -> f64 {
    DEMO_BPM.with(|t| t.get())
}

/// Something to modulate, for screenshots: a chord of saws at the song's tempo (128 BPM
/// when none was set), `seconds` long, run through `f` in blocks of 480 with the transport
/// playing from the top.
pub fn demo_run(f: &mut DemoRun<'_>, seconds: f32) {
    let sr = 48_000.0f32;
    let n = (seconds * sr) as usize;
    let mut at = 0usize;
    while at < n {
        let m = 480.min(n - at);
        let mut l = vec![0.0f32; m];
        for (i, x) in l.iter_mut().enumerate() {
            let t = (at + i) as f32 / sr;
            for (h, f) in [130.8f32, 164.8, 196.0].iter().enumerate() {
                let ph = (t * f).fract();
                *x += (2.0 * ph - 1.0) * 0.12 / (h as f32 + 1.0);
            }
        }
        let mut r = l.clone();
        f(
            &mut l,
            &mut r,
            cantus_dsp::modfx_clock::Transport {
                playing: true,
                tempo_bpm: DEMO_BPM.with(|t| t.get()),
                samples: at as i64,
            },
        );
        at += m;
    }
}

/// A share as a percentage, for a line formatted without allocating.
pub struct Pct(pub f32);

impl std::fmt::Display for Pct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.0}%", self.0 * 100.0)
    }
}

/// A value with its unit, for a line formatted without allocating: `35 ct`, `120 Hz`.
pub struct Unit(pub f32, pub &'static str);

impl std::fmt::Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.abs() < 10.0 && self.0.fract() != 0.0 {
            write!(f, "{:.1} {}", self.0, self.1)
        } else {
            write!(f, "{:.0} {}", self.0, self.1)
        }
    }
}

/// A child area at `rect`, disabled unless `enabled`: a card whose controls only matter in
/// one mode is drawn greyed rather than hidden, so the layout never jumps.
pub fn region<R>(
    ui: &mut egui::Ui,
    rect: Rect,
    enabled: bool,
    f: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    region_why(ui, rect, enabled, "modfx.greyed", "modfx.greyed.mode", f)
}

/// r45:polish — [`region`] whose help line, while it is greyed, says what (`name`) and why
/// (`why`), both keys: a disabled control answers no hover of its own, so the card says it.
pub fn region_why<R>(
    ui: &mut egui::Ui,
    rect: Rect,
    enabled: bool,
    name: &'static str,
    why: &'static str,
    f: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.expand(4.0)));
    if !enabled {
        child.disable();
    }
    let out = f(&mut child);
    if !enabled && ui.rect_contains_pointer(rect) {
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(why), Caps::NONE);
    }
    out
}

/// r45:polish — a greyed control's help line (`name`, then why it is greyed): egui gives a
/// disabled widget no hover, so it is said here when the pointer is over it.
pub fn greyed_tip(
    ui: &egui::Ui,
    resp: &egui::Response,
    enabled: bool,
    name: &'static str,
    why: &'static str,
) {
    if !enabled && resp.contains_pointer() {
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(why), Caps::NONE);
    }
}

/// What [`demo_run`] hands the signal to: a block, and the transport at its start.
pub type DemoRun<'a> = dyn FnMut(&mut [f32], &mut [f32], cantus_dsp::modfx_clock::Transport) + 'a;
