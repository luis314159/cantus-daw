//! Culmen's rows of cells: the selected band's, the brickwall's, and the output's
//! switches.

use super::{display, key, meters, BAND_KEYS};
use crate::kit::text::Src;
use crate::kit::Style;
use crate::views::fx::controls::{self, Size};
use crate::views::fx::host::FxHost;
use cantus_dsp::culmen::MaxSettings;
use egui::Rect;
use std::fmt::Write as _;

/// The width of a card's column of switches, at 100 %.
pub const COLUMN_W: f32 = 128.0;
/// The band card's column (where in the image it works), wide enough for "Estéreo".
const PLACE_W: f32 = 156.0;

/// A cell of a row: its parameter field, the word under its group's caption (if its own
/// name says more than the group already does), and how its pill reads.
type CellDef = (&'static str, Option<&'static str>, Pill);
type Pill = fn(f32, &mut String);

/// The band card's cells (round 44): the upper side, the lower side, then how it moves.
const BAND_CELLS: [CellDef; 10] = [
    ("thr", None, db_pill),
    ("ratio", None, ratio_pill),
    ("range", None, width_pill),
    ("thr_lo", Some("fx.max.thr"), db_pill),
    ("ratio_lo", Some("fx.max.ratio"), ratio_pill),
    ("range_lo", Some("fx.max.range"), width_pill),
    ("knee", None, width_pill),
    ("att", None, ms_pill),
    ("rel", None, ms_pill),
    ("gain", Some("fx.group.gain"), gain_pill),
];
/// Where the band card's groups start, and their captions.
const BAND_GROUPS: [(usize, &str); 3] = [
    (0, "fx.group.above"),
    (3, "fx.group.below"),
    (6, "fx.group.response"),
];

/// A cell's label key: its word under the caption, or its parameter's name.
fn label_of(host: &dyn FxHost, param: &str, word: Option<&'static str>) -> &'static str {
    word.or_else(|| host.spec().kind.param(param).map(|i| i.label_key))
        .unwrap_or("")
}

/// Each band cell's width at 100 %, for its whole label in the language shown.
fn band_widths(ui: &egui::Ui, s: &Style, host: &dyn FxHost, b: usize) -> [f32; 10] {
    std::array::from_fn(|i| {
        let (field, word, _) = BAND_CELLS[i];
        controls::fit_width(ui, s, label_of(host, key(b, field), word), Size::S)
    })
}

/// The band card's width at 100 %.
pub fn band_card_width(ui: &egui::Ui, s: &Style, host: &dyn FxHost, b: usize) -> f32 {
    let w: f32 = band_widths(ui, s, host, b).iter().sum();
    w + 4.0 * (BAND_CELLS.len() - 1) as f32 + 4.0 + PLACE_W + 16.0
}

/// The selected band's cells: its two sides, its knee and times, its gain, and what part
/// of the image it works on.
pub fn band_card(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    b: usize,
    ms: &MaxSettings,
) {
    let in_use = ms.band_in_use(b);
    controls::card(ui, s, rect, Src::Key(BAND_KEYS[b]), None, |ui, _| {
        if !in_use {
            ui.disable();
        }
        let widths = band_widths(ui, s, host, b);
        let mut rects = [Rect::NOTHING; 10];
        for (i, (field, word, pill)) in BAND_CELLS.iter().enumerate() {
            let r = controls::param_cell(
                ui,
                s,
                host,
                key(b, field),
                Size::S,
                Some(pill),
                Some(widths[i]),
                *word,
            );
            rects[i] = r.rect;
        }
        for (g, (start, label)) in BAND_GROUPS.iter().enumerate() {
            let end = BAND_GROUPS.get(g + 1).map_or(BAND_CELLS.len(), |n| n.0) - 1;
            controls::caption_over(ui, s, rects[*start], rects[end], Src::Key(label));
        }
        controls::column(ui, s, PLACE_W, |ui| {
            controls::caption(ui, s, Src::Key("fx.max.place"), PLACE_W);
            let labels = [
                Src::Key("mb.place.0"),
                Src::Key("mb.place.1"),
                Src::Key("mb.place.2"),
            ];
            controls::segmented_param(ui, s, host, key(b, "place"), &labels, PLACE_W);
            if b != cantus_dsp::culmen::FULL {
                controls::led_param(
                    ui,
                    s,
                    host,
                    key(b, "solo"),
                    Src::Key("fx.max.solo"),
                    PLACE_W,
                );
            }
        });
    });
}

/// The brickwall: the drive and the ceiling, then how far it looks ahead, how it lets go,
/// how it links the sides (its fast and its slow stage, under one caption), and the
/// clipper in front.
pub fn wall_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect) {
    controls::card(
        ui,
        s,
        rect,
        Src::Key("max.card.brickwall"),
        None,
        |ui, _| {
            controls::param(ui, s, host, "gain", Size::L);
            controls::param(ui, s, host, "ceiling", Size::M);
            let cells: [CellDef; 6] = [
                ("look", None, ms_pill),
                ("lim_att", None, ms_pill),
                ("lim_rel", None, ms_pill),
                ("link_t", Some("fx.group.fast"), pct_pill),
                ("link_r", Some("fx.group.slow"), pct_pill),
                ("clip", None, pct_pill),
            ];
            let mut rects = [Rect::NOTHING; 6];
            for (i, (field, word, pill)) in cells.iter().enumerate() {
                let w = controls::fit_width(ui, s, label_of(host, field, *word), Size::S);
                let r =
                    controls::param_cell(ui, s, host, field, Size::S, Some(pill), Some(w), *word);
                rects[i] = r.rect;
            }
            controls::caption_over(ui, s, rects[3], rects[4], Src::Key("fx.group.link"));
        },
    );
}

/// What you hear and what goes out: the monitor and the delta; the brickwall's character,
/// true peak and DC; dither and its shape.
pub fn output_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect) {
    controls::card(ui, s, rect, Src::Key("max.card.output"), None, |ui, _| {
        controls::column(ui, s, COLUMN_W, |ui| {
            controls::caption(ui, s, Src::Key("fx.max.monitor"), COLUMN_W);
            let labels = [
                Src::Key("max.monitor.0"),
                Src::Key("max.monitor.1"),
                Src::Key("max.monitor.2"),
            ];
            controls::segmented_param(ui, s, host, "monitor", &labels, COLUMN_W);
            controls::led_param(ui, s, host, "delta", Src::Key("fx.max.delta"), COLUMN_W);
            controls::led_param(ui, s, host, "tp", Src::Key("fx.max.tp"), COLUMN_W);
            controls::led_param(ui, s, host, "dc", Src::Key("fx.max.dc"), COLUMN_W);
        });
        controls::column(ui, s, COLUMN_W, |ui| {
            controls::caption(ui, s, Src::Key("fx.max.style"), COLUMN_W);
            meters::style_field(host, ui, s, COLUMN_W);
            controls::caption(ui, s, Src::Key("fx.max.dither"), COLUMN_W);
            meters::dither_field(host, ui, s, COLUMN_W);
            meters::shape_field(host, ui, s, COLUMN_W);
        });
    });
}

// ---- pills that fit a small cell, each with its unit (round 44) -------------------------

/// `-14.0 dB`: a level.
fn db_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{v:.1} dB");
}

/// `12.0 dB`: a range or a knee, a width with no sign.
fn width_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{:.1} dB", v.abs());
}

/// `+1.5 dB`: a gain, signed.
fn gain_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{v:+.1} dB");
}

/// `4.0:1`, `1:2`: a ratio, as the curve draws it.
fn ratio_pill(v: f32, out: &mut String) {
    display::write_ratio(v, out);
}

/// `75%`: a share.
fn pct_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{:.0}%", v * 100.0);
}

/// `2.0 ms`, `150 ms`, `1.2 s`.
fn ms_pill(v: f32, out: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(out, "{:.1} s", v / 1_000.0)
    } else if v >= 10.0 {
        write!(out, "{v:.0} ms")
    } else {
        write!(out, "{v:.1} ms")
    };
}
