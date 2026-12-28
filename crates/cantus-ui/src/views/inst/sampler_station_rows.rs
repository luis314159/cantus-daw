//! The station's inspector (round 51): the chosen zone's head (‹ its name ›, Remove), Tune,
//! Gain and Pan as rings, and every other number of the zone a named row on one 26-point
//! rhythm, in engraved groups — Range, Loop, Fades, Timing, Round robin, Trigger; each range
//! two wells with its word between, each choice a menu, each switch a lamp key, each fade a
//! small ramp of the level across its range beside its wells. Under the window's first
//! screen, the rest of the zone the same way: its sample's frames and reverse, the loop's
//! points and crossfade curve, how it is played.

use super::super::map::{self, TRIGGERS};
use super::{
    caps, choice, chosen, lamp, lamp_w, number, panel, press, sans, tw, Hits, Look, Map, Target,
};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::ExemplarInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Fill, State, Style};
use cantus_core::inst::sampler::{self as model, zf, Zone};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, Align2, Color32, Rect};

/// The inspector's plate (board x, y, w, h).
const PLATE: (f32, f32, f32, f32) = (640.0, 68.0, 388.0, 578.0);
/// The rows' rhythm and the gap between groups.
const ROW: f32 = 26.0;
const GROUP_GAP: f32 = 22.0;

/// The loop's modes as the station names them.
const MODES: [&str; 4] = [
    "face.exemplar.mode.none",
    "face.exemplar.mode.once",
    "face.exemplar.mode.continuous",
    "face.exemplar.mode.held",
];
const DIRS: [&str; 3] = ["smp.dir.forward", "smp.dir.pingpong", "smp.dir.backward"];
/// The fades' curve (`z.fc`: 0 equal power, 1 gain).
const FADE_CURVES: [&str; 2] = ["face.exemplar.curve.power", "face.exemplar.curve.linear"];
const LOOP_CURVES: [&str; 2] = ["smp.xf_linear", "smp.xf_power"];
const XF_CURVES: [&str; 2] = ["smp.xfcurve_power", "smp.xfcurve_gain"];
const BOWS: [&str; 3] = ["smp.zone_any", "art.bow.down", "art.bow.up"];

/// One row of the inspector.
#[derive(Copy, Clone)]
enum Row {
    /// One well, or two with the separator's word between them.
    Num(&'static str, &'static [usize], &'static str),
    /// A choice among names.
    Menu(&'static str, usize, &'static [&'static str]),
    /// An on/off as a lamp key with its word.
    Lamp(&'static str, usize, &'static str),
    /// A fade's ramp and its in and out wells, across the zone's velocity (`true`) or keys.
    Fade(&'static str, usize, usize, bool),
    /// A choice of names made at run time (the articulations).
    Arts(&'static str),
    /// A number shown, not set (the loop's length).
    Read(&'static str),
}

type Group = (&'static str, &'static [Row]);

const LEFT: [Group; 3] = [
    (
        "face.exemplar.g.range",
        &[
            Row::Num("face.exemplar.r.keys", &[zf::LO, zf::HI], "\u{2013}"),
            Row::Num("face.exemplar.r.velocity", &[zf::VLO, zf::VHI], "\u{2013}"),
            Row::Num("face.exemplar.r.root", &[zf::ROOT], ""),
            Row::Num("face.exemplar.r.keytrack", &[zf::KEYTRACK], ""),
            Row::Num("face.exemplar.r.group", &[zf::GROUP], ""),
        ],
    ),
    (
        "face.exemplar.g.loop",
        &[
            Row::Menu("face.exemplar.r.mode", zf::MODE, &MODES),
            Row::Menu("face.exemplar.r.direction", zf::DIR, &DIRS),
            Row::Num("face.exemplar.r.fade", &[zf::XF], ""),
        ],
    ),
    (
        "face.exemplar.g.fades",
        &[
            Row::Fade("face.exemplar.r.velocity", zf::VFIN, zf::VFOUT, true),
            Row::Fade("face.exemplar.r.keys", zf::KFIN, zf::KFOUT, false),
            Row::Menu("face.exemplar.r.curve", zf::FC, &FADE_CURVES),
        ],
    ),
];

/// A zone a controller starts: its controller and range where the keys and velocity were.
const LEFT_CC: Group = (
    "face.exemplar.g.range",
    &[
        Row::Num("face.exemplar.r.controller", &[zf::CC], ""),
        Row::Num(
            "face.exemplar.r.cc_range",
            &[zf::CCLO, zf::CCHI],
            "\u{2013}",
        ),
        Row::Num("face.exemplar.r.root", &[zf::ROOT], ""),
        Row::Num("face.exemplar.r.keytrack", &[zf::KEYTRACK], ""),
        Row::Num("face.exemplar.r.group", &[zf::GROUP], ""),
    ],
);

const RIGHT: [Group; 3] = [
    (
        "face.exemplar.g.timing",
        &[
            Row::Num("face.exemplar.r.delay", &[zf::DELAY], ""),
            Row::Num("face.exemplar.r.release", &[zf::RTDECAY], ""),
            Row::Lamp(
                "face.exemplar.r.follows",
                zf::RTFOLLOW,
                "face.exemplar.follow",
            ),
            Row::Num("face.exemplar.r.lowpass", &[zf::LPF], ""),
        ],
    ),
    (
        "face.exemplar.g.rr",
        &[
            Row::Num(
                "face.exemplar.r.step",
                &[zf::SEQ, zf::SEQLEN],
                "face.exemplar.of",
            ),
            Row::Num("face.exemplar.r.random", &[zf::RLO, zf::RHI], "\u{2013}"),
        ],
    ),
    (
        "face.exemplar.g.trigger",
        &[
            Row::Menu("face.exemplar.r.on", zf::TRIG, &TRIGGERS),
            Row::Num("face.exemplar.r.exclusive", &[zf::EXCL], ""),
            Row::Num("face.exemplar.r.silenced_by", &[zf::OFFBY], ""),
            Row::Lamp(
                "face.exemplar.r.when_silenced",
                zf::OFFMODE,
                "face.exemplar.soft",
            ),
            Row::Num("face.exemplar.r.keyswitch", &[zf::SW], ""),
        ],
    ),
];

/// Under the first screen: the rest of the zone.
const MORE: [Group; 3] = [
    (
        "face.exemplar.g.sample",
        &[
            Row::Num("face.exemplar.r.start", &[zf::START], ""),
            Row::Num("face.exemplar.r.end", &[zf::END], ""),
            Row::Lamp(
                "face.exemplar.r.direction_play",
                zf::REV,
                "face.exemplar.reverse",
            ),
        ],
    ),
    (
        "face.exemplar.g.points",
        &[
            Row::Num("face.exemplar.r.loop_start", &[zf::LS], ""),
            Row::Num("face.exemplar.r.loop_end", &[zf::LE], ""),
            Row::Read("face.exemplar.r.loop_len"),
            Row::Menu("face.exemplar.r.xf_curve", zf::LXC, &LOOP_CURVES),
        ],
    ),
    (
        "face.exemplar.g.played",
        &[
            Row::Arts("face.exemplar.r.articulation"),
            Row::Menu("face.exemplar.r.bow", zf::BOW, &BOWS),
            Row::Num("face.exemplar.r.xf_by", &[zf::XFCC], ""),
            Row::Num(
                "face.exemplar.r.xf_in",
                &[zf::XFINLO, zf::XFINHI],
                "\u{2013}",
            ),
            Row::Num(
                "face.exemplar.r.xf_out",
                &[zf::XFOUTLO, zf::XFOUTHI],
                "\u{2013}",
            ),
            Row::Menu("face.exemplar.r.curve", zf::XFCURVE, &XF_CURVES),
        ],
    ),
];

/// The height of the panel under the first screen, board points.
pub(super) fn more_height() -> f32 {
    let rows = MORE.iter().map(|(_, r)| r.len()).max().unwrap_or(0) as f32;
    40.0 + rows * ROW + 12.0
}

/// A group's name engraved in the accent, a printed rule to the column's end.
#[allow(clippy::too_many_arguments)]
fn engraved(
    b: &mut crate::kit::Brush,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    x: f32,
    y: f32,
    w: f32,
    key: &str,
) {
    let words = caps(11.5, p.acc_t, 0.12);
    let tw_ = tw(b.ctx(), s, m, &words, Src::Key(key));
    words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, Src::Key(key));
    if tw_ + 8.0 < w {
        b.hline(
            m.p(x + tw_ + 8.0, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            m.k,
            p.rule,
        );
    }
}

/// The well width a value's text asks for on the board.
fn well_w(ctx: &egui::Context, s: &Style, m: &Map, text: &str) -> f32 {
    let (num, unit) = crate::views::fx::board::split(text);
    let nw = tw(
        ctx,
        s,
        m,
        &super::mono(12.5, Color32::TRANSPARENT),
        Src::Str(num),
    );
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(
            ctx,
            s,
            m,
            &sans(11.0, Color32::TRANSPARENT, false),
            Src::Str(unit),
        ) + 5.0
    };
    // Rounded up to whole fours, so a value that grows a digit while dragged moves less.
    ((nw + uw + 14.0) / 2.0).ceil().max(20.0) * 2.0
}

/// A zone field's readout as a well shows it: Low-pass at 0 is *Off*.
fn zone_text(z: &Zone, f: usize) -> String {
    let mut s = String::new();
    let v = z.get(f);
    if f == zf::LPF && v <= 0.0 {
        return t("face.exemplar.lpf_off");
    }
    if f == zf::XFCC && v < 0.0 {
        return t("smp.xfcc_off");
    }
    map::write_zone(f, v, &mut s);
    s
}

/// One row on the rhythm, its top at board `y`, in the column from `x`, `w` wide.
#[allow(clippy::too_many_arguments)]
fn row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    (n, z): (usize, &Zone),
    (x, y, w): (f32, f32, f32),
    r: Row,
) {
    let ctx = ui.ctx().clone();
    let right = x + w;
    let label_key = match r {
        Row::Num(l, ..)
        | Row::Menu(l, ..)
        | Row::Lamp(l, ..)
        | Row::Fade(l, ..)
        | Row::Arts(l)
        | Row::Read(l) => l,
    };
    // The controls from the right; the label takes what is left.
    let left_edge = match r {
        Row::Num(_, fields, sep) => {
            let ws: Vec<f32> = fields
                .iter()
                .map(|f| well_w(&ctx, s, m, &zone_text(z, *f)).max(40.0))
                .collect();
            let sep_word = if sep.contains('.') {
                t(sep)
            } else {
                sep.to_string()
            };
            let sw = if sep.is_empty() {
                0.0
            } else {
                tw(
                    &ctx,
                    s,
                    m,
                    &sans(11.5, Color32::TRANSPARENT, false),
                    Src::Str(&sep_word),
                ) + 10.0
            };
            let mut xx = right - ws.iter().sum::<f32>() - sw * (ws.len().saturating_sub(1)) as f32;
            let start = xx;
            for (i, (f, ww)) in fields.iter().zip(&ws).enumerate() {
                let rr = m.r(xx, y, *ww, 22.0);
                let over = match *f {
                    zf::START | zf::END | zf::LS | zf::LE => frames(app, z).map(|fr| (0.0, fr)),
                    _ => None,
                };
                rows_number(app, ui, s, m, p, hits, track, spec, n, *f, rr, over);
                xx += ww;
                if i + 1 < fields.len() {
                    let cx = xx + sw * 0.5;
                    with_brush(ui.painter(), |b| {
                        sans(11.5, p.dim, false).put(
                            b,
                            s,
                            m,
                            (cx, y + 15.0),
                            sw,
                            Align2::CENTER_CENTER,
                            Src::Str(&sep_word),
                        );
                    });
                    xx += sw;
                }
            }
            start
        }
        Row::Menu(_, f, names) => {
            let cur = (z.get(f)
                - spec
                    .kind
                    .param(&format!("z{n}.{}", model::zone_field_name(f)))
                    .map_or(0.0, |i| i.min))
            .round()
            .max(0.0) as usize;
            let word = t(names[cur.min(names.len() - 1)]);
            let mw = (tw(
                &ctx,
                s,
                m,
                &sans(12.0, Color32::TRANSPARENT, false),
                Src::Str(&word),
            ) + 32.0)
                .max(84.0);
            let rr = m.r(right - mw, y, mw, 22.0);
            choice(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                spec,
                Target::Zone(n, f),
                rr,
                names,
            );
            right - mw
        }
        Row::Arts(_) => {
            let names = art_names();
            let cur = (z.get(zf::ART).round().max(0.0) as usize).min(names.len() - 1);
            let word = t(names[cur]);
            let mw = (tw(
                &ctx,
                s,
                m,
                &sans(12.0, Color32::TRANSPARENT, false),
                Src::Str(&word),
            ) + 32.0)
                .max(84.0);
            let rr = m.r(right - mw, y, mw, 22.0);
            choice(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                spec,
                Target::Zone(n, zf::ART),
                rr,
                &names,
            );
            right - mw
        }
        Row::Lamp(_, f, word) => {
            let kw = lamp_w(&ctx, s, m, Src::Key(word));
            let rr = m.r(right - kw, y, kw, 22.0);
            lamp(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                spec,
                Target::Zone(n, f),
                rr,
                Src::Key(word),
            );
            right - kw
        }
        Row::Fade(_, fin, fout, vel) => {
            let ww = 34.0;
            let r_out = m.r(right - ww, y, ww, 22.0);
            let r_in = m.r(right - 2.0 * ww - 4.0, y, ww, 22.0);
            rows_number(app, ui, s, m, p, hits, track, spec, n, fin, r_in, None);
            rows_number(app, ui, s, m, p, hits, track, spec, n, fout, r_out, None);
            let dx1 = right - 2.0 * ww - 4.0 - 6.0;
            let dx0 = dx1 - 30.0;
            ramp(ui, m, p, z, (dx0, y, dx1), fin, fout, vel);
            dx0
        }
        Row::Read(_) => {
            let text = frames(app, z)
                .zip(rate(app, z))
                .map(|(fr, rt)| {
                    let (_, _, _, ls, le) = super::super::wave::points(z, fr as f64);
                    format!("{:.3} s", (le - ls + 1.0) / rt as f64)
                })
                .unwrap_or_else(|| "\u{2014}".into());
            let ww = well_w(&ctx, s, m, &text).max(40.0);
            let rr = m.r(right - ww, y, ww, 22.0);
            let resp = press(
                ui,
                egui::Id::new(("smp-st-len", track.0)),
                rr,
                &t("smp.loop_len"),
                &text,
            );
            let st = State::of(&resp, false);
            with_brush(ui.painter(), |b| super::well(b, s, m, p, rr, &text, st));
            hits.values.push(("loop_len".into(), text));
            right - ww
        }
    };
    with_brush(ui.painter(), |b| {
        sans(11.5, p.label, false).put(
            b,
            s,
            m,
            (x, y + 15.0),
            (left_edge - x - 6.0).max(10.0),
            Align2::LEFT_CENTER,
            Src::Key(label_key),
        );
    });
}

/// The articulations' names, the menu's order (any first).
fn art_names() -> Vec<&'static str> {
    let mut v = vec!["smp.zone_any"];
    v.extend(
        cantus_core::note_art::Articulation::ALL
            .iter()
            .take(6)
            .map(|a| a.name_key()),
    );
    v
}

/// The chosen zone's audio length in frames and its rate, when it is read.
fn frames(app: &mut CantusApp, z: &Zone) -> Option<f32> {
    super::super::wave::audio_of(app, z).map(|a| a.frames() as f32)
}
fn rate(app: &mut CantusApp, z: &Zone) -> Option<f32> {
    super::super::wave::audio_of(app, z).map(|a| a.rate)
}

/// A zone field's well (`over`: the frames' own range, the file's length).
#[allow(clippy::too_many_arguments)]
fn rows_number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    n: usize,
    f: usize,
    r: Rect,
    over: Option<(f32, f32)>,
) {
    super::number_in(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        Target::Zone(n, f),
        r,
        Look::Well,
        over,
    );
}

/// A fade's ramp in a small screen (board `x0 … x1` at row top `y`): the level across the
/// zone's range, rising over its fade in and falling over its fade out — flat at no fade.
#[allow(clippy::too_many_arguments)]
fn ramp(
    ui: &egui::Ui,
    m: &Map,
    p: &ExemplarInk,
    z: &Zone,
    (x0, y, x1): (f32, f32, f32),
    fin: usize,
    fout: usize,
    vel: bool,
) {
    let k = m.k;
    let span = if vel {
        (z.vhi() as f32 - z.vlo() as f32 + 1.0).max(1.0)
    } else {
        (z.hi() as f32 - z.lo() as f32 + 1.0).max(1.0)
    };
    let a = (z.get(fin) / span).clamp(0.0, 1.0);
    let bq = (z.get(fout) / span).clamp(0.0, 1.0 - a);
    with_brush(ui.painter(), |b| {
        b.rrect(
            m.r(x0, y + 1.0, x1 - x0, 20.0),
            2.0 * k,
            Fill::Solid(p.screen),
        );
        let (l, r) = (x0 + 4.0, x1 - 4.0);
        let wdt = r - l;
        let pts = [
            m.p(l, y + 18.0),
            m.p(l + a * wdt, y + 5.0),
            m.p(r - bq * wdt, y + 5.0),
            m.p(r, y + 18.0),
        ];
        b.polygon(&pts, with_alpha(p.vio, 0.35));
        b.polyline(&pts, 1.4 * k, p.vio_hi);
        b.hline(
            m.p(x0 + 3.0, 0.0).x,
            m.p(x1 - 3.0, 0.0).x,
            m.p(0.0, y + 18.0).y,
            0.8 * k,
            with_alpha(p.ph_dim, 0.6),
        );
    });
}

/// The inspector: the zone's head, its three rings, its rows in two columns.
#[allow(clippy::too_many_arguments)]
pub(super) fn inspector(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let (x, y, w, h) = PLATE;
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| panel(b, m, p, PLATE));
    let zones = model::zones(spec);
    let sel = chosen(app, spec);
    // The head: ZONE, ‹ name · #n ›, Remove.
    let zl = caps(11.5, p.dim, 0.12);
    let zw = tw(&ctx, s, m, &zl, Src::Key("face.exemplar.zone"));
    let hx = x + 14.0 + zw + 10.0;
    let rb = tw(
        &ctx,
        s,
        m,
        &sans(11.5, Color32::TRANSPARENT, true),
        Src::Key("face.exemplar.remove"),
    ) + 26.0;
    let hw = w - (hx - x) - 14.0 - rb - 8.0;
    let well = m.r(hx, y + 11.0, hw, 24.0);
    let title = sel.as_ref().map_or_else(
        || t("smp.select_zone"),
        |(n, z)| {
            format!(
                "{} \u{b7} #{n}{}",
                map::zone_name(z),
                map::zone_art_words(z)
            )
        },
    );
    with_brush(ui.painter(), |b| {
        zl.put(
            b,
            s,
            m,
            (x + 14.0, y + 26.0),
            zw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("face.exemplar.zone"),
        );
        crate::kit::board::well(
            b,
            well,
            3.0 * m.k,
            p.well,
            with_alpha(p.well_edge, 0.6),
            p.white,
            m.k,
        );
        let ink = if sel.is_some() { p.ink } else { p.dim };
        sans(12.5, ink, true).put(
            b,
            s,
            m,
            (hx + hw * 0.5, y + 27.5),
            hw - 40.0,
            Align2::CENTER_CENTER,
            Src::Str(&title),
        );
    });
    // ‹ › step through the zones.
    for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
        let r = m.r(
            if j == 0 { hx } else { hx + hw - 22.0 },
            y + 11.0,
            22.0,
            24.0,
        );
        let resp = press(
            ui,
            egui::Id::new(("smp-st-zone-step", track.0, j)),
            r,
            &t("face.exemplar.zone_step"),
            &title,
        );
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            let c = if st.hovered { p.acc_t } else { p.dim };
            sans(14.0, c, true).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
        });
        if resp.clicked() && !zones.is_empty() {
            let at = sel
                .as_ref()
                .and_then(|(n, _)| zones.iter().position(|(i, _)| i == n));
            let len = zones.len() as i32;
            let next = match at {
                Some(i) => (i as i32 + if j == 0 { -1 } else { 1 }).rem_euclid(len),
                None => 0,
            };
            app.inst.sampler.selected = Some(zones[next as usize].0);
            app.inst.sampler.view = None;
        }
        hits.note(format!("zone_step.{j}"), r);
    }
    let Some((n, z)) = sel else {
        return;
    };
    // Remove.
    let rr = m.r(x + w - 14.0 - rb, y + 10.0, rb, 26.0);
    let resp = press(
        ui,
        egui::Id::new(("smp-st-remove", track.0)),
        rr,
        &t("smp.remove_zone"),
        &title,
    );
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        super::pill(
            b,
            s,
            m,
            p,
            rr,
            Src::Key("face.exemplar.remove"),
            false,
            st,
            11.5,
        )
    });
    if resp.clicked() {
        app.exec(super::super::remove_zone_command(track, spec, n));
        app.inst.sampler.selected = None;
        return;
    }
    hits.note("remove", rr);
    // Tune, Gain, Pan.
    for (i, (f, key)) in [
        (zf::TUNE, "face.exemplar.tune"),
        (zf::GAIN, "face.exemplar.gain"),
        (zf::PAN, "face.exemplar.pan"),
    ]
    .into_iter()
    .enumerate()
    {
        let cx = x + 66.0 + i as f32 * (w - 132.0) / 2.0;
        with_brush(ui.painter(), |b| {
            caps(11.5, p.label, 0.10).put(
                b,
                s,
                m,
                (cx, y + 64.0),
                110.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
        });
        let r = m.r(cx - 37.0, y + 75.0, 74.0, 79.0);
        number(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            Target::Zone(n, f),
            r,
            Look::Ring,
        );
    }
    with_brush(ui.painter(), |b| {
        b.hline(
            m.p(x + 14.0, 0.0).x,
            m.p(x + w - 14.0, 0.0).x,
            m.p(0.0, y + 168.0).y,
            m.k,
            p.rule,
        );
    });
    let cw = (w - 46.0) / 2.0;
    let left: [Group; 3] = if map::by_controller(&z) {
        [LEFT_CC, LEFT[1], LEFT[2]]
    } else {
        LEFT
    };
    for (gx, groups) in [(x + 14.0, &left), (x + 32.0 + cw, &RIGHT)] {
        let mut gy = y + 192.0;
        for (title, rows) in groups.iter() {
            with_brush(ui.painter(), |b| engraved(b, s, m, p, gx, gy, cw, title));
            for (j, r) in rows.iter().enumerate() {
                row(
                    app,
                    ui,
                    s,
                    m,
                    p,
                    hits,
                    track,
                    spec,
                    (n, &z),
                    (gx, gy + 10.0 + j as f32 * ROW, cw),
                    *r,
                );
            }
            gy += 10.0 + rows.len() as f32 * ROW + GROUP_GAP;
        }
    }
    let _ = h;
}

/// Under the first screen: one plate across the window with the rest of the zone in three
/// columns, the inspector's way.
#[allow(clippy::too_many_arguments)]
pub(super) fn more(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    top: f32,
) {
    let (x, w) = (14.0, super::WINDOW.0 - 28.0);
    let h = more_height();
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x, top, w, h));
    });
    let Some((n, z)) = chosen(app, spec) else {
        with_brush(ui.painter(), |b| {
            super::name(
                b,
                s,
                m,
                p,
                (x + 14.0, top + 22.0),
                400.0,
                Src::Key("face.exemplar.more"),
            );
        });
        return;
    };
    with_brush(ui.painter(), |b| {
        super::name(
            b,
            s,
            m,
            p,
            (x + 14.0, top + 22.0),
            400.0,
            Src::Key("face.exemplar.more"),
        );
    });
    let cw = (w - 28.0 - 2.0 * 32.0) / 3.0;
    for (i, (title, rows)) in MORE.iter().enumerate() {
        let gx = x + 14.0 + i as f32 * (cw + 32.0);
        let gy = top + 44.0;
        with_brush(ui.painter(), |b| engraved(b, s, m, p, gx, gy, cw, title));
        for (j, r) in rows.iter().enumerate() {
            row(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                spec,
                (n, &z),
                (gx, gy + 10.0 + j as f32 * ROW, cw),
                *r,
            );
        }
    }
    let _ = Rect::NOTHING;
    let _ = pos2;
}
