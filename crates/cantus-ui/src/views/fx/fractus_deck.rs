//! Fractus's deck under the lanes (round 51, the board's `deck_a`): one card, two rows. The
//! first is the whole — Grid (Step, Bars, Swing), Playing (what plays the lanes, when notes
//! start, the first lane's key) and Output (Mix the hero, Output). The second is **the
//! picked lane's module** (a lane's name opens it: no pages, the lanes are the tabs) beside
//! the picked block (its Amount and Chance, one undo step a turn) and the events (Joins,
//! Seed). Every control of the four pages of cards before is here or on the cloud's column.

use super::super::board::Map;
use super::super::controls::Pill;
use super::super::frame;
use super::super::host::FxHost;
use super::lanes::{Face, Hits};
use super::parts::{self, group, keys_ui, knob_ui, plain_knob_ui, sans, text_w, Knob};
use crate::kit::skin::boards::FractusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Style};
use cantus_core::fx::fractus::{Block, LANES};
use egui::Align2;

/// The deck's card (board).
pub(super) const DECK: (f32, f32, f32, f32) = (16.0, 458.0, 892.0, 236.0);

/// One control of a lane's module.
#[derive(Copy, Clone, Debug)]
pub(super) enum Item {
    /// A cap knob on `key`, named `label`.
    K(&'static str, &'static str),
    /// Lamp keys side by side, under their caption.
    S(&'static str, &'static str, &'static [&'static str]),
    /// Lamp keys in a column (the filter's three kinds), so the knobs keep their room.
    V(&'static str, &'static str, &'static [&'static str]),
}

use Item::{K, S, V};

/// Each lane's module, in lane order (the cloud's controls are its column's).
pub(super) const MODULES: [&[Item]; LANES] = [
    &[
        K("rsize", "fractus.l.size"),
        K("rramp", "fractus.l.build"),
        K("rpitch", "fractus.l.pitch"),
        K("rdecay", "fractus.l.decay"),
        K("rduty", "fractus.l.length"),
    ],
    &[K("vslice", "fractus.l.reverseslice")],
    &[
        S(
            "tkind",
            "fractus.l.tape",
            &["fractus.s.stop", "fractus.s.startup"],
        ),
        K("ttime", "fractus.l.time"),
        K("tcurve", "fractus.l.curve"),
    ],
    &[
        K("sslice", "fractus.l.slice"),
        K("srange", "fractus.l.range"),
        K("srev", "fractus.l.reversed"),
    ],
    &[
        K("psemi", "fractus.l.jump"),
        K("pwin", "fractus.l.window"),
        S(
            "pstyle",
            "fractus.l.style",
            &["fractus.s.warble", "fractus.s.clean"],
        ),
    ],
    &[K("kbits", "fractus.l.bits"), K("krate", "fractus.l.rate")],
    &[
        V(
            "fkind",
            "fractus.l.filter",
            &["fractus.s.low", "fractus.s.high", "fractus.s.band"],
        ),
        K("ffrom", "fractus.l.from"),
        K("fto", "fractus.l.to"),
        K("fres", "fractus.l.resonance"),
        K("fcurve", "fractus.l.curve"),
    ],
    &[
        K("grate", "fractus.l.rate"),
        K("gduty", "fractus.l.open"),
        K("gdepth", "fractus.l.depth"),
    ],
    &[
        K("wtime", "fractus.l.time"),
        K("wfb", "fractus.l.feedback"),
        K("wtone", "fractus.l.tone"),
        K("wlvl", "fractus.l.level"),
        K("wpp", "fractus.l.pingpong"),
    ],
    &[],
];

// ---- what each parameter reads ----------------------------------------------------------

macro_rules! named {
    ($name:ident, $prefix:literal, $n:literal) => {
        fn $name(v: f32, b: &mut String) {
            const K: [&str; $n] = {
                let mut k = [""; $n];
                let mut i = 0;
                while i < $n {
                    k[i] = KEYS[i];
                    i += 1;
                }
                k
            };
            const KEYS: [&str; 15] = [
                concat!($prefix, ".0"),
                concat!($prefix, ".1"),
                concat!($prefix, ".2"),
                concat!($prefix, ".3"),
                concat!($prefix, ".4"),
                concat!($prefix, ".5"),
                concat!($prefix, ".6"),
                concat!($prefix, ".7"),
                concat!($prefix, ".8"),
                concat!($prefix, ".9"),
                concat!($prefix, ".10"),
                concat!($prefix, ".11"),
                concat!($prefix, ".12"),
                concat!($prefix, ".13"),
                concat!($prefix, ".14"),
            ];
            let i = (v.round().max(0.0) as usize).min($n - 1);
            b.push_str(frame::tr(K[i]));
        }
    };
}

named!(pill_step, "fx.fractus.step", 7);
named!(pill_note_value, "fx.fractus.note", 14);
named!(pill_slice, "fx.fractus.slice", 15);
named!(pill_ttime, "fx.fractus.ttime", 15);
named!(pill_grate, "fx.fractus.grate", 15);
named!(pill_scale, "fx.fractus.cscale", 7);
named!(pill_window, "fx.fractus.cwin", 5);
named!(pill_onoff, "fx.fractus.wpp", 2);
named!(pill_tape, "fx.fractus.tkind", 2);
named!(pill_filter, "face.fractus.fkind", 3);

/// Bits, as a row's end reads them: «6 bit».
fn pill_bits(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(b, "{:.0} bit", v);
}

/// What `key`'s value reads as on the face (the board's words), as a knob or a row's end.
pub(super) fn pill_of(key: &str) -> Pill<'static> {
    match key {
        "step" => &pill_step,
        "rsize" | "sslice" | "wtime" => &pill_note_value,
        "vslice" => &pill_slice,
        "ttime" => &pill_ttime,
        "grate" => &pill_grate,
        "cscale" => &pill_scale,
        "cwin" => &pill_window,
        "wpp" => &pill_onoff,
        "tkind" => &pill_tape,
        "fkind" => &pill_filter,
        "kbits" => &pill_bits,
        "bars" | "seed" | "rramp" | "srange" => &parts::pill_whole,
        "key" => &parts::pill_note,
        "out" => &parts::pill_gain,
        "rdecay" => &parts::pill_db,
        "rpitch" | "psemi" | "cpitch" => &parts::pill_st,
        "crand" => &parts::pill_pm_st,
        "cpos" | "cspray" | "csize" | "pwin" => &parts::pill_ms,
        "xfade" => &parts::pill_ms1,
        "krate" | "ffrom" | "fto" | "wtone" => &parts::pill_hz,
        "cdens" => &parts::pill_per_s,
        "fcurve" => &parts::pill_bend,
        _ => &parts::pill_pct,
    }
}

/// A knob's help line: `face.fractus.tip.<key>`.
pub(super) fn tip_of(key: &str) -> &'static str {
    macro_rules! tips {
        ($($k:literal),* $(,)?) => {
            match key {
                $($k => concat!("face.fractus.tip.", $k),)*
                _ => "face.fractus.main_tip",
            }
        };
    }
    tips!(
        "step", "bars", "swing", "mix", "out", "trig", "quant", "key", "seed", "xfade", "rsize",
        "rramp", "rpitch", "rdecay", "rduty", "vslice", "tkind", "ttime", "tcurve", "sslice",
        "srange", "srev", "psemi", "pwin", "pstyle", "kbits", "krate", "fkind", "ffrom", "fto",
        "fres", "fcurve", "grate", "gduty", "gdepth", "wtime", "wfb", "wtone", "wpp", "wlvl",
        "clevel", "cpos", "cspray", "csize", "cdens", "cpitch", "crand", "cscale", "cspread",
        "crev", "cwin",
    )
}

/// A knob of `key` on the deck at board `(cx, top)`, radius `r`, in `col`.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    host: &mut dyn FxHost,
    hits: &mut Hits,
    (key, label): (&'static str, &'static str),
    (cx, top, r): (f32, f32, f32),
    col: egui::Color32,
) {
    let kn = Knob {
        key,
        label,
        cx,
        top,
        r,
        col,
        tip: tip_of(key),
    };
    let rect = knob_ui(ui, s, m, p, host, &kn, pill_of(key));
    hits.knobs.push((key, rect));
}

/// A caption centred on `cx` over a control, on the baseline `y`.
#[allow(clippy::too_many_arguments)]
fn caption(
    b: &mut crate::kit::Brush,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    cx: f32,
    y: f32,
    w: f32,
    key: &'static str,
) {
    sans(11.5, p.label, Weight::Regular).put(
        b,
        s,
        m,
        (cx, y),
        w,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}

/// The deck: its card, the whole's row, the picked lane's module, its block, the events.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    face: &mut Face,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    picked: Option<Block>,
) {
    let (x, y, w, _) = DECK;
    let acc = p.acc;
    let (t1, c1) = (y + 24.0, y + 40.0);
    let (t2, c2) = (y + 138.0, y + 154.0);
    let gx = x + 14.0;
    let px = gx + 252.0;
    let ox = px + 420.0;
    let mx = x + 14.0;
    let bx = mx + 456.0;
    let ex = bx + 204.0;
    let lane = face.lane.min(LANES - 1);
    let module = MODULES[lane];
    // The module's switches as wide as their words; its knobs share the rest, 88 at most.
    let mut widths = [0.0f32; 6];
    let mut step = 88.0;
    with_brush(ui.painter(), |b| {
        parts::card(b, m, p, DECK);
        group(
            b,
            s,
            m,
            p,
            (gx, t1, 236.0),
            Src::Key("fractus.card.grid"),
            p.stripe,
        );
        group(
            b,
            s,
            m,
            p,
            (px, t1, 404.0),
            Src::Key("fractus.card.play"),
            p.stripe,
        );
        group(
            b,
            s,
            m,
            p,
            (ox, t1, x + w - 14.0 - ox),
            Src::Key("fractus.card.output"),
            p.stripe,
        );
        caption(b, s, m, p, px + 78.0, c1, 156.0, "fractus.l.playedby");
        caption(b, s, m, p, px + 168.0 + 84.0, c1, 168.0, "fractus.l.start");
        group(
            b,
            s,
            m,
            p,
            (mx, t2, 438.0),
            Src::Key(super::display::NAMES[lane]),
            p.pink,
        );
        let words = sans(11.5, p.key_ink, Weight::SemiBold);
        let mut used = 0.0;
        let mut knobs = 0;
        for (j, it) in module.iter().enumerate() {
            match *it {
                K(..) => knobs += 1,
                S(_, _, ch) | V(_, _, ch) => {
                    let widest = ch
                        .iter()
                        .map(|c| text_w(b, s, m, &words, Src::Key(c)))
                        .fold(0.0, f32::max)
                        + 16.0;
                    let n = if matches!(it, S(..)) { ch.len() } else { 1 };
                    widths[j] = widest * n as f32;
                    used += widths[j] + 16.0;
                }
            }
        }
        if knobs > 0 {
            step = ((438.0 - used) / knobs as f32).min(88.0);
        }
        if lane == 9 {
            for (i, key) in ["face.fractus.cloud1", "face.fractus.cloud2"]
                .iter()
                .enumerate()
            {
                sans(11.5, p.dim, Weight::Regular).put(
                    b,
                    s,
                    m,
                    (mx + 219.0, c2 + 38.0 + i as f32 * 17.0),
                    430.0,
                    Align2::CENTER_CENTER,
                    Src::Key(key),
                );
            }
        }
        // The picked block, or how to paint one.
        match picked {
            Some(bl) => {
                let words = if bl.len <= 1 {
                    crate::i18n::tf("face.fractus.block_step", &[("n", &(bl.at + 1))])
                } else {
                    crate::i18n::tf(
                        "face.fractus.block_steps",
                        &[("a", &(bl.at + 1)), ("b", &(bl.at + bl.len))],
                    )
                };
                group(b, s, m, p, (bx, t2, 186.0), Src::Str(&words), p.stripe);
            }
            None => {
                group(
                    b,
                    s,
                    m,
                    p,
                    (bx, t2, 186.0),
                    Src::Key("face.fractus.block"),
                    p.stripe,
                );
                if lane != 9 {
                    for (i, key) in ["face.fractus.paint1", "face.fractus.paint2"]
                        .iter()
                        .enumerate()
                    {
                        sans(11.5, p.dim, Weight::Regular).put(
                            b,
                            s,
                            m,
                            (bx + 93.0, c2 + 38.0 + i as f32 * 17.0),
                            184.0,
                            Align2::CENTER_CENTER,
                            Src::Key(key),
                        );
                    }
                }
            }
        }
        group(
            b,
            s,
            m,
            p,
            (ex, t2, x + w - 14.0 - ex),
            Src::Key("fractus.card.events"),
            p.stripe,
        );
    });
    let hits = &mut face.hits;
    // Row 1: the whole.
    for (i, (key, label)) in [
        ("step", "fractus.l.step"),
        ("bars", "fractus.l.bars"),
        ("swing", "fractus.l.swing"),
    ]
    .into_iter()
    .enumerate()
    {
        knob(
            ui,
            s,
            m,
            p,
            host,
            hits,
            (key, label),
            (gx + 40.0 + i as f32 * 78.0, c1, 20.0),
            acc,
        );
    }
    keys_ui(
        ui,
        s,
        m,
        p,
        host,
        "trig",
        &["fractus.s.steps", "fractus.s.notes", "fractus.s.both"],
        (px, c1 + 22.0, 156.0, 28.0),
        None,
        tip_of("trig"),
        &mut hits.keys,
    );
    keys_ui(
        ui,
        s,
        m,
        p,
        host,
        "quant",
        &["fractus.s.atonce", "fractus.s.onstep"],
        (px + 168.0, c1 + 22.0, 168.0, 28.0),
        None,
        tip_of("quant"),
        &mut hits.keys,
    );
    knob(
        ui,
        s,
        m,
        p,
        host,
        hits,
        ("key", "fractus.l.key"),
        (px + 380.0, c1, 20.0),
        acc,
    );
    knob(
        ui,
        s,
        m,
        p,
        host,
        hits,
        ("mix", "fractus.l.mix"),
        (ox + 60.0, c1, 24.0),
        acc,
    );
    knob(
        ui,
        s,
        m,
        p,
        host,
        hits,
        ("out", "fractus.l.output"),
        (ox + 160.0, c1, 20.0),
        acc,
    );
    // Row 2: the picked lane's module.
    let mut cx = mx;
    for (j, it) in module.iter().enumerate() {
        match *it {
            K(key, label) => {
                knob(
                    ui,
                    s,
                    m,
                    p,
                    host,
                    hits,
                    (key, label),
                    (cx + step * 0.5, c2, 20.0),
                    acc,
                );
                cx += step;
            }
            S(key, label, words) => {
                let kw = widths[j];
                with_brush(ui.painter(), |b| {
                    caption(b, s, m, p, cx + kw * 0.5 + 6.0, c2, kw + 12.0, label)
                });
                keys_ui(
                    ui,
                    s,
                    m,
                    p,
                    host,
                    key,
                    words,
                    (cx + 6.0, c2 + 22.0, kw, 28.0),
                    None,
                    tip_of(key),
                    &mut hits.keys,
                );
                cx += kw + 16.0;
            }
            V(key, label, words) => {
                let kw = widths[j];
                with_brush(ui.painter(), |b| {
                    caption(b, s, m, p, cx + kw * 0.5 + 6.0, c2, kw + 12.0, label)
                });
                keys_ui(
                    ui,
                    s,
                    m,
                    p,
                    host,
                    key,
                    words,
                    (cx + 5.0, c2 + 9.0, kw + 2.0, 19.5),
                    Some(21.5),
                    tip_of(key),
                    &mut hits.keys,
                );
                cx += kw + 16.0;
            }
        }
    }
    // The picked block's amount and chance.
    hits.amount = egui::Rect::NOTHING;
    hits.chance = egui::Rect::NOTHING;
    if let Some(bl) = picked {
        let mut turned = None;
        let mut done = false;
        for (i, (label, tip, v)) in [
            ("face.fractus.amount", "face.fractus.amount_tip", bl.amount),
            ("face.fractus.chance", "face.fractus.chance_tip", bl.prob),
        ]
        .into_iter()
        .enumerate()
        {
            let kn = Knob {
                key: "",
                label,
                cx: bx + 46.0 + i as f32 * 94.0,
                top: c2,
                r: 20.0,
                col: acc,
                tip,
            };
            let (rect, changed, end) = plain_knob_ui(ui, s, m, p, &kn, v, &parts::pill_pct);
            if i == 0 {
                hits.amount = rect;
            } else {
                hits.chance = rect;
            }
            if let Some(v) = changed {
                turned = Some((i, v));
            }
            done |= end;
        }
        if let Some((i, v)) = turned {
            let mut blocks: Vec<Block> = host
                .spec()
                .fractus
                .as_deref()
                .map(|pt| pt.lane(lane).to_vec())
                .unwrap_or_default();
            if let Some(b) = blocks.iter_mut().find(|b| **b == bl) {
                let v = ((v * 100.0).round() / 100.0).clamp(0.05, 1.0);
                if i == 0 {
                    b.amount = v;
                } else {
                    b.prob = v;
                }
                let g = *face.gesture.get_or_insert_with(super::paint::next_gesture);
                host.set_fractus_lane(lane as u8, blocks, Some(g));
            }
        }
        if done {
            face.gesture = None;
            host.end_gesture();
        }
    }
    // The events.
    knob(
        ui,
        s,
        m,
        p,
        host,
        hits,
        ("xfade", "fractus.l.joins"),
        (ex + 46.0, c2, 20.0),
        acc,
    );
    knob(
        ui,
        s,
        m,
        p,
        host,
        hits,
        ("seed", "fractus.l.seed"),
        (ex + 140.0, c2, 20.0),
        acc,
    );
}
