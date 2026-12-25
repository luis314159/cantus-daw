//! The bass face's plates under the glass (the board's `pickups`, `faceplate`, `panel_808`,
//! `plate_808`, `panel_synth` and `plate_synth`): the panel at the left with its small glass
//! (what the pickups hear, the 808's harmonics, two cycles of the synth's wave) and the
//! amplifier's faceplate at the right, four groups on one grid, Output always in its corner.

use super::law::{self, Notches};
use super::{
    cell, glass_frame, head, line, mono, nb, pilots, plate, put, rules, sans, tri, Fmt, Hits,
    Played,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::GravisInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::gravis::GravisSettings;
use egui::{Align2, Pos2};

/// The faceplate's columns, its divider and its middle.
const COL1: f32 = 434.0;
const COL2: f32 = 684.0;
const DIV: f32 = 670.0;
const YM: f32 = 420.0;
/// The panel's and the faceplate's rects on the board.
const PANEL: (f32, f32, f32, f32) = (12.0, 284.0, 400.0, 272.0);
const FACE: (f32, f32, f32, f32) = (420.0, 284.0, 608.0, 272.0);

/// The words of the pilots' choices: the table's keys, so a learnt mapping keeps the name
/// Classic and the controllers pane give it (the lamp prints its short word, `pilot_word`).
const TYPES: [&str; 4] = [
    "bass.type.round",
    "bass.type.half",
    "bass.type.flat",
    "bass.type.tape",
];
const TECHS: [&str; 4] = [
    "bass.tech.finger",
    "bass.tech.pick",
    "bass.tech.slap",
    "bass.tech.mute",
];
const DRIVES: [&str; 4] = [
    "bass.drive.tube",
    "bass.drive.tape",
    "bass.drive.fold",
    "bass.drive.hard",
];
const WAVES: [&str; 4] = [
    "bass.wave.saw",
    "bass.wave.square",
    "bass.wave.pulse",
    "bass.wave.triangle",
];
const FILTERS: [&str; 4] = [
    "bass.filter.ladder",
    "bass.filter.diode",
    "bass.filter.svf_lp",
    "bass.filter.svf_bp",
];

/// A knob of 21 with its parameter's label, as a number reads.
const PLAIN: (Option<&str>, f32, Fmt) = (None, 11.5, Fmt::Param);
/// A hero knob's label (12.5).
const HERO: (Option<&str>, f32, Fmt) = (None, 12.5, Fmt::Param);

/// The words on a small glass: a dB scale's label at `x` (right-aligned), `0 dB`, `−24`.
fn db_label(b: &mut Brush, s: &Style, m: &Map, p: &GravisInk, x: f32, y: f32, d: f32) {
    let word = if d == 0.0 {
        "0\u{a0}dB".to_string()
    } else {
        super::minus(&format!("{d:.0}"))
    };
    put(
        b,
        s,
        m,
        sans(11.0, p.gl_dim, false),
        (x, y + 4.0),
        40.0,
        Align2::RIGHT_CENTER,
        &word,
    );
}

/// A small scope's ground (the board's flat glass on the plate).
fn scope(b: &mut Brush, m: &Map, p: &GravisInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let r = m.r(x, y, w, h);
    b.rrect(r, 5.0 * m.k, Fill::Solid(p.gl));
    b.rrect_stroke(r, 5.0 * m.k, m.k, p.gl_edge);
}

/// Output: the drive's character, Drive, Sub, Glide — the same for every engine, always in
/// the faceplate's lower right.
#[allow(clippy::too_many_arguments)]
fn output(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        head(
            b,
            &ctx,
            s,
            m,
            (COL2, YM + 20.0),
            11.5,
            p.label,
            Src::Key("bass.card.out"),
        );
    });
    let tip = t("face.gravis.drive_tip");
    pilots(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "drive.type",
        &DRIVES,
        (COL2, YM + 30.0, 98.0),
        &tip,
    );
    for (cx, key) in [(830.0, "drive"), (905.0, "sub.level"), (980.0, "glide")] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, YM + 24.0),
            21.0,
            PLAIN,
        );
    }
}

// ---- the String engine -------------------------------------------------------------------------

/// What the pickups hear and, under it, what weighs it: the two pickups' levels and the
/// passive Tone (the hero). The comb is the 24 partials of the last note (else the lowest
/// string open) from the model's own law, over −48 dB … 0, under the pluck's notches (red)
/// and each pickup's (blue; filled where it is the louder half).
#[allow(clippy::too_many_arguments)]
pub(super) fn pickups(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    last: Option<Played>,
    night: f32,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let st = &gs.string;
    let fret = last.map_or(0.0, |l| l.fret);
    let vib = law::vib_mm(st.scale_mm.max(300.0), fret);
    let heard = law::partials(st.pluck_mm, st.pu_mm, st.pu_level, vib);
    hits.partials = heard.to_vec();
    let (gx0, gy0, gx1, gy1) = (20.0, 292.0, 404.0, 436.0);
    let (px0, px1, pt, pb) = (gx0 + 34.0, gx1 - 16.0, gy0 + 54.0, gy1 - 24.0);
    let xn = |n: f32| px0 + (n - 0.4) / 24.2 * (px1 - px0);
    let yd = |d: f32| pt - d.max(law::FLOOR_DB) / 48.0 * (pb - pt);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, PANEL, 6.0);
        glass_frame(b, m, p, (gx0, gy0, gx1, gy1), (0.35, 0.6, 0.6), night);
        head(
            b,
            &ctx,
            s,
            m,
            (gx0 + 14.0, gy0 + 20.0),
            11.5,
            p.gl_ink,
            Src::Key("face.gravis.comb_title"),
        );
        for d in [0.0f32, -24.0, -48.0] {
            line(b, m, (px0, yd(d)), (px1, yd(d)), 1.0, p.gl_grid);
            db_label(b, s, m, p, px0 - 6.0, yd(d), d);
        }
        // The notches: where a point of the string has no motion, that partial is not
        // struck (the pluck) or not heard (a pickup).
        let ny = pt - 12.0;
        for n in Notches::of(st.pluck_mm, vib).iter() {
            tri(
                b,
                m,
                [
                    (xn(n) - 4.5, ny - 7.0),
                    (xn(n) + 4.5, ny - 7.0),
                    (xn(n), ny),
                ],
                Some(p.red),
                (0.0, p.red),
            );
            b.dashed(
                &[m.p(xn(n), ny + 1.0), m.p(xn(n), pb)],
                0.8 * k,
                with_alpha(p.red, 0.45),
                2.0 * k,
                3.0 * k,
            );
        }
        for (i, mm) in st.pu_mm.iter().enumerate() {
            let fill = (st.pu_level[i] > 0.5).then_some(p.blue);
            for n in Notches::of(*mm, vib).iter() {
                tri(
                    b,
                    m,
                    [
                        (xn(n) - 4.0, ny - 6.5),
                        (xn(n) + 4.0, ny - 6.5),
                        (xn(n), ny),
                    ],
                    fill,
                    (1.2, p.blue),
                );
            }
        }
        for (i, d) in heard.iter().enumerate() {
            let x = xn((i + 1) as f32);
            b.segment(m.p(x, yd(*d)), m.p(x, pb), 3.2 * k, p.blue, false);
            b.circle(m.p(x, yd(*d)), 3.4 * k, Fill::Solid(p.blue));
        }
        for n in [1usize, 4, 8, 12, 16, 20, 24] {
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (xn(n as f32), pb + 15.0),
                24.0,
                Align2::CENTER_CENTER,
                &n.to_string(),
            );
        }
        // The legend on the title's line: `notches: ▼ pluck ▼ bridge ▽ neck`, from the right;
        // a quarter point smaller at a time where it would meet the title, and without its
        // `notches:` when even that is not enough (the marks say it).
        let ly = gy0 + 20.0;
        let words = [
            (
                "face.gravis.neck",
                (st.pu_level[1] > 0.5).then_some(p.blue),
                p.blue,
            ),
            (
                "face.gravis.bridge",
                (st.pu_level[0] > 0.5).then_some(p.blue),
                p.blue,
            ),
            ("face.gravis.pluck", Some(p.red), p.red),
        ];
        let title_w = super::tw(
            &ctx,
            s,
            m,
            &super::head_words(11.5, p.gl_ink),
            Src::Key("face.gravis.comb_title"),
        );
        let room = (gx1 - 12.0) - (gx0 + 14.0 + title_w + 12.0);
        let lead = t("face.gravis.notches");
        let need = |size: f32, with_lead: bool| {
            let wd = sans(size, p.gl_dim, false);
            let marks: f32 = words
                .iter()
                .map(|(key, _, _)| super::tw(&ctx, s, m, &wd, Src::Str(&t(key))) + 22.0)
                .sum();
            marks
                + if with_lead {
                    super::tw(&ctx, s, m, &wd, Src::Str(&lead)) - 3.0
                } else {
                    0.0
                }
        };
        let mut size = 11.0;
        while size > 10.0 && need(size, true) > room {
            size -= 0.25;
        }
        let with_lead = need(size, true) <= room;
        let wd = sans(size, p.gl_dim, false);
        let mut x = gx1 - 12.0;
        for (key, fill, edge) in words {
            let word = t(key);
            let w = super::tw(&ctx, s, m, &wd, Src::Str(&word));
            x -= w;
            put(b, s, m, wd, (x, ly), w + 4.0, Align2::LEFT_CENTER, &word);
            tri(
                b,
                m,
                [
                    (x - 13.0, ly - 8.0),
                    (x - 4.0, ly - 8.0),
                    (x - 8.5, ly - 1.0),
                ],
                fill,
                (1.2, edge),
            );
            x -= 22.0;
        }
        if with_lead {
            put(
                b,
                s,
                m,
                wd,
                (x + 3.0, ly),
                90.0,
                Align2::RIGHT_CENTER,
                &lead,
            );
        }
    });
    let top = 444.0;
    for (i, (cx, key)) in [(92.0, "str.pu1_level"), (206.0, "str.pu2_level")]
        .into_iter()
        .enumerate()
    {
        let lw = cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, top),
            21.0,
            PLAIN,
        );
        let gx = cx - lw * 0.5 - 12.0;
        let fill = (st.pu_level[i] > 0.5).then_some(p.acc_t);
        with_brush(ui.painter(), |b| {
            tri(
                b,
                m,
                [(gx - 4.5, top), (gx + 4.5, top), (gx, top + 7.5)],
                fill,
                (1.2, p.acc_t),
            );
        });
    }
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "str.tone",
        (324.0, top),
        28.0,
        HERO,
    );
}

/// How long the note lasts (the string's T60): held, −60 dB in Sustain; let go at a third of
/// the span, −60 dB in Let go. A straight line in dB, on a span of round seconds.
fn decay_scope(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    gs: &GravisSettings,
    (x, y, w): (f32, f32, f32),
) {
    let k = m.k;
    let h = 82.0;
    scope(b, m, p, (x, y, w, h));
    let (x0, x1, y0, y1) = (x + 8.0, x + w - 8.0, y + 9.0, y + h - 20.0);
    let sustain = gs.string.sustain_s.max(0.05);
    let span = law::round_span_s(sustain * 1000.0);
    let xt = |sec: f32| x0 + (sec / span).min(1.0) * (x1 - x0);
    let yd = |d: f32| y0 + (-d).min(60.0) / 60.0 * (y1 - y0);
    line(b, m, (x0, y1), (x1, y1), 1.0, p.gl_grid);
    let t0 = span / 3.0;
    let d0 = (-60.0 * t0 / sustain).max(-60.0);
    let held = [m.p(xt(0.0), yd(0.0)), m.p(xt(sustain), yd(-60.0))];
    b.polygon(&[held[0], held[1], m.p(x0, y1)], with_alpha(p.blue, 0.16));
    b.polyline(&held, 2.2 * k, p.blue);
    if d0 > -60.0 {
        let rel = gs.string.release_ms.max(1.0) / 1000.0;
        let end = t0 + rel * (60.0 + d0) / 60.0;
        b.polyline(
            &[m.p(xt(t0), yd(d0)), m.p(xt(end), yd(-60.0))],
            1.4 * k,
            p.gl_ink,
        );
    }
    put(
        b,
        s,
        m,
        sans(11.0, p.blue, true),
        (x1, y0 + 6.0),
        w,
        Align2::RIGHT_CENTER,
        &t("face.gravis.held"),
    );
    put(
        b,
        s,
        m,
        sans(11.0, p.gl_ink, true),
        (x1, y0 + 19.0),
        w,
        Align2::RIGHT_CENTER,
        &t("face.gravis.let_go"),
    );
    put(
        b,
        s,
        m,
        mono(11.0, p.gl_dim),
        (x0, y + h - 6.0),
        20.0,
        Align2::LEFT_CENTER,
        "0",
    );
    let end = nb(&format!("{span:.0} s"));
    put(
        b,
        s,
        m,
        mono(11.0, p.gl_dim),
        (x1, y + h - 6.0),
        40.0,
        Align2::RIGHT_CENTER,
        &end,
    );
}

/// The String's faceplate: Strings (the winding, Brightness, Fret buzz), Playing (the
/// technique, Hardness, Mute, Noises), Length (how long it lasts, Sustain the hero, Let go)
/// and Output.
#[allow(clippy::too_many_arguments)]
pub(super) fn plate_string(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, w, h) = FACE;
    let (x1, y1) = (x0 + w, y0 + h);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, FACE, 6.0);
        rules(
            b,
            m,
            p,
            &[
                (x0 + 14.0, YM, DIV - 14.0, YM),
                (DIV + 14.0, YM, x1 - 14.0, YM),
                (DIV, y0 + 14.0, DIV, YM - 10.0),
                (DIV, YM + 10.0, DIV, y1 - 14.0),
            ],
        );
        for (x, y, key) in [
            (COL1, y0, "bass.str.type"),
            (COL2, y0, "bass.card.play"),
            (COL1, YM, "face.gravis.length"),
        ] {
            head(b, &ctx, s, m, (x, y + 20.0), 11.5, p.label, Src::Key(key));
        }
        decay_scope(b, s, m, p, gs, (COL1, YM + 30.0, 82.0));
    });
    let tip = t("face.gravis.type_tip");
    pilots(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "str.type",
        &TYPES,
        (COL1, y0 + 30.0, 98.0),
        &tip,
    );
    let tip = t("face.gravis.tech_tip");
    pilots(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "str.technique",
        &TECHS,
        (COL2, y0 + 30.0, 98.0),
        &tip,
    );
    for (cx, key) in [
        (566.0, "str.bright"),
        (637.0, "str.buzz"),
        (830.0, "str.hardness"),
        (905.0, "str.mute"),
        (980.0, "str.noise"),
    ] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, y0 + 24.0),
            21.0,
            PLAIN,
        );
    }
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "str.sustain",
        (566.0, YM + 24.0),
        28.0,
        HERO,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "str.release",
        (637.0, YM + 24.0),
        21.0,
        PLAIN,
    );
    output(app, ui, s, m, p, hits, track, spec);
}

// ---- the 808 -------------------------------------------------------------------------------------

/// Tone, where the pickups are on the String: the harmonics the 808 adds over its
/// fundamental (the voice's own levels), then Shape, Click and Harmonics (the hero).
#[allow(clippy::too_many_arguments)]
pub(super) fn tone_808(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    night: f32,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let levels = law::harmonics_db(&gs.e808);
    hits.partials = levels.to_vec();
    let (gx0, gy0, gx1, gy1) = (20.0, 292.0, 404.0, 436.0);
    let (px0, px1, pt, pb) = (gx0 + 40.0, gx1 - 16.0, gy0 + 38.0, gy1 - 24.0);
    let yd = |d: f32| pt - d.max(law::FLOOR_DB) / 48.0 * (pb - pt);
    let step = (px1 - px0) / levels.len() as f32;
    with_brush(ui.painter(), |b| {
        plate(b, m, p, PANEL, 6.0);
        glass_frame(b, m, p, (gx0, gy0, gx1, gy1), (0.35, 0.6, 0.6), night);
        head(
            b,
            &ctx,
            s,
            m,
            (gx0 + 14.0, gy0 + 20.0),
            11.5,
            p.gl_ink,
            Src::Key("bass.card.tone"),
        );
        let note = t("face.gravis.tone_legend");
        let room = gx1 - 12.0 - (gx0 + 14.0) - 70.0;
        let words = super::fitted(
            &ctx,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            Src::Str(&note),
            room,
        );
        put(
            b,
            s,
            m,
            words,
            (gx1 - 12.0, gy0 + 20.0),
            room + 4.0,
            Align2::RIGHT_CENTER,
            &note,
        );
        for d in [0.0f32, -24.0, -48.0] {
            line(b, m, (px0, yd(d)), (px1, yd(d)), 1.0, p.gl_grid);
            db_label(b, s, m, p, px0 - 6.0, yd(d), d);
        }
        for (i, d) in levels.iter().enumerate() {
            let x = px0 + (i as f32 + 0.5) * step;
            if d.is_finite() && *d > law::FLOOR_DB {
                let ink = if i == 0 { p.steel } else { p.blue };
                b.segment(m.p(x, yd(*d)), m.p(x, pb), 5.0 * k, ink, false);
                b.circle(m.p(x, yd(*d)), 4.2 * k, Fill::Solid(ink));
            }
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (x, pb + 15.0),
                24.0,
                Align2::CENTER_CENTER,
                &(i + 1).to_string(),
            );
        }
    });
    let top = 444.0;
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.shape",
        (92.0, top),
        21.0,
        PLAIN,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.click",
        (206.0, top),
        21.0,
        PLAIN,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.harmonics",
        (324.0, top),
        28.0,
        HERO,
    );
}

/// The 808's faceplate: Envelope down the left with its shape over its knobs (Decay the
/// hero), Pitch where Playing is (Drop, Time, Knock, Sigh), Output where it always is.
#[allow(clippy::too_many_arguments)]
pub(super) fn plate_808(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let (x0, y0, w, h) = FACE;
    let (x1, y1) = (x0 + w, y0 + h);
    let env = gs.e808.env;
    with_brush(ui.painter(), |b| {
        plate(b, m, p, FACE, 6.0);
        rules(
            b,
            m,
            p,
            &[
                (DIV + 14.0, YM, x1 - 14.0, YM),
                (DIV, y0 + 14.0, DIV, y1 - 14.0),
            ],
        );
        head(
            b,
            &ctx,
            s,
            m,
            (COL1, y0 + 20.0),
            11.5,
            p.label,
            Src::Key("bass.card.envelope"),
        );
        head(
            b,
            &ctx,
            s,
            m,
            (COL2, y0 + 20.0),
            11.5,
            p.label,
            Src::Key("bass.card.pitch"),
        );
        // The envelope as it is held and let go: a span of round seconds past the decay and
        // the release, the key let go at three quarters of it.
        let (gx0, gx1, gy0, gy1) = (COL1, DIV - 12.0, y0 + 30.0, y0 + 144.0);
        scope(b, m, p, (gx0, gy0, gx1 - gx0, gy1 - gy0));
        let (a0, a1, b0, b1) = (gx0 + 10.0, gx1 - 10.0, gy0 + 12.0, gy1 - 20.0);
        let span =
            law::round_span_s(env.attack_ms + env.hold_ms + env.decay_ms + env.release_ms) * 1000.0;
        let off = span * 0.75;
        let xt = |ms: f32| a0 + (ms / span).min(1.0) * (a1 - a0);
        let yl = |v: f32| b1 - v.clamp(0.0, 1.0) * (b1 - b0);
        let held: Vec<Pos2> = (0..=160)
            .map(|i| span * i as f32 / 160.0)
            .map(|ms| m.p(xt(ms), yl(law::env_held(&env, ms))))
            .collect();
        let v0 = law::env_held(&env, off);
        let gone: Vec<Pos2> = (0..=40)
            .map(|i| (span - off) * i as f32 / 40.0)
            .map(|ms| m.p(xt(off + ms), yl(law::env_released(&env, v0, ms))))
            .collect();
        line(b, m, (a0, b1), (a1, b1), 1.0, p.gl_grid);
        b.area(&held, m.p(0.0, b1).y, with_alpha(p.blue, 0.16));
        b.polyline(&held, 2.2 * k, p.blue);
        b.polyline(&gone, 1.4 * k, p.gl_ink);
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_dim),
            (a0, gy1 - 6.0),
            20.0,
            Align2::LEFT_CENTER,
            "0",
        );
        let end = nb(&format!("{:.0} s", span / 1000.0));
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_dim),
            (a1, gy1 - 6.0),
            40.0,
            Align2::RIGHT_CENTER,
            &end,
        );
        put(
            b,
            s,
            m,
            sans(11.0, p.blue, true),
            (a1, b0 + 4.0),
            120.0,
            Align2::RIGHT_CENTER,
            &t("face.gravis.held"),
        );
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_ink, true),
            (xt(off) + 10.0, b1 - 5.0),
            90.0,
            Align2::LEFT_CENTER,
            &t("face.gravis.let_go"),
        );
    });
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.decay",
        (472.0, YM + 24.0),
        28.0,
        HERO,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.sustain",
        (549.0, YM + 24.0),
        21.0,
        PLAIN,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "808.release",
        (626.0, YM + 24.0),
        21.0,
        PLAIN,
    );
    for (cx, key, label) in [
        (746.0, "808.pitch", Some("bass.808.pitch.short")),
        (824.0, "808.pitch_time", Some("bass.808.pitch_time.short")),
        (902.0, "808.knock", None),
        (980.0, "808.sigh", None),
    ] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, y0 + 24.0),
            21.0,
            (label, 11.5, Fmt::Param),
        );
    }
    output(app, ui, s, m, p, hits, track, spec);
}

// ---- the Synth -----------------------------------------------------------------------------------

/// The unison's voices for a count of `n` (the voice's own sets, centre 3).
fn voice_set(n: usize) -> &'static [usize] {
    match n {
        1 => &[3],
        2 => &[2, 4],
        3 => &[2, 3, 4],
        4 => &[1, 2, 4, 5],
        5 => &[1, 2, 3, 4, 5],
        6 => &[0, 1, 2, 4, 5, 6],
        _ => &[0, 1, 2, 3, 4, 5, 6],
    }
}

/// The oscillators: the wave's choice beside two cycles of it and its unison voices at their
/// detune (as tall as their level, the outer ones in cents); Unison, Detune, Osc 2.
#[allow(clippy::too_many_arguments)]
pub(super) fn oscillators(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    night: f32,
) {
    use cantus_dsp::gravis::synth::{detune_curve, mix_gains, outer_cents, UNISON_OFFSETS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let sy = &gs.synth;
    let n = sy.unison.clamp(1, 7);
    let detune = spec.get("syn.detune") as f64;
    let cents = outer_cents(n, detune) as f32;
    let (gx0, gy0, gx1, gy1) = (134.0, 292.0, 404.0, 436.0);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, PANEL, 6.0);
        head(
            b,
            &ctx,
            s,
            m,
            (26.0, 304.0),
            11.5,
            p.label,
            Src::Key("bass.card.osc"),
        );
        glass_frame(b, m, p, (gx0, gy0, gx1, gy1), (0.5, 0.5, 0.6), night);
        let (a0, a1) = (gx0 + 14.0, gx1 - 14.0);
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (a0, gy0 + 20.0),
            a1 - a0,
            Align2::LEFT_CENTER,
            &t("face.gravis.two_cycles"),
        );
        let (mid, amp) = (gy0 + 56.0, 24.0);
        line(b, m, (a0, mid), (a1, mid), 1.0, p.gl_grid);
        let wave: Vec<Pos2> = (0..=480)
            .map(|i| {
                let f = i as f32 / 480.0;
                m.p(
                    a0 + f * (a1 - a0),
                    mid - amp * law::cycle(sy.wave, sy.pw, f * 2.0 - 1e-4),
                )
            })
            .collect();
        b.polyline(&wave, 2.2 * k, p.blue);
        // The unison: each voice a bar at its detune, as tall as its level.
        let (cx, yb) = ((a0 + a1) * 0.5, gy1 - 24.0);
        let caption = tf(
            "face.gravis.unison_caption",
            &[("n", &n.to_string()), ("ct", &format!("{cents:.0}"))],
        );
        let caption = super::nb(&caption).replace("\u{a0}\u{b7}\u{a0}", " \u{b7} ");
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (a0, yb - 27.0),
            a1 - a0,
            Align2::LEFT_CENTER,
            &caption,
        );
        line(b, m, (a0, yb), (a1, yb), 1.0, p.gl_dim);
        let span = cents.max(10.0);
        let half = (a1 - a0) * 0.45;
        let tick = (span / 5.0).round().max(1.0) * 5.0;
        for c in [-tick, 0.0, tick] {
            let x = cx + c / span * half;
            line(b, m, (x, yb), (x, yb + 4.0), 1.0, p.gl_dim);
            let word = if c == 0.0 {
                "0".to_string()
            } else {
                nb(&format!("{} ct", super::minus(&format!("{c:+.0}"))))
            };
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (x, yb + 17.0),
                60.0,
                Align2::CENTER_CENTER,
                &word,
            );
        }
        let (cg, sg) = if n == 1 {
            (1.0, 0.0)
        } else {
            mix_gains(sy.spread as f64)
        };
        let curve = detune_curve(detune);
        for i in voice_set(n) {
            let c = (1200.0 * (1.0 + UNISON_OFFSETS[*i] * curve).log2()) as f32;
            let x = cx + c / span * half;
            let g = if *i == 3 { cg } else { sg } as f32;
            line(
                b,
                m,
                (x, yb),
                (x, yb - 21.0 * g.clamp(0.0, 1.0)),
                3.2,
                p.blue,
            );
        }
        hits.read("unison", caption);
    });
    let tip = t("face.gravis.wave_tip");
    pilots(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.wave",
        &WAVES,
        (26.0, 314.0, 98.0),
        &tip,
    );
    let top = 444.0;
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.unison",
        (92.0, top),
        21.0,
        (None, 11.5, Fmt::Voices),
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.detune",
        (212.0, top),
        21.0,
        (None, 11.5, Fmt::Detune(n)),
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.osc2",
        (332.0, top),
        21.0,
        PLAIN,
    );
}

/// The synth's faceplate: the filter over the whole width (its kind, Cutoff the hero,
/// Resonance, Env amount, Key track); under it Accent (F decay, Accent, Decay) and Output.
#[allow(clippy::too_many_arguments)]
pub(super) fn plate_synth(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, w, h) = FACE;
    let (x1, y1) = (x0 + w, y0 + h);
    with_brush(ui.painter(), |b| {
        plate(b, m, p, FACE, 6.0);
        rules(
            b,
            m,
            p,
            &[
                (x0 + 14.0, YM, DIV - 14.0, YM),
                (DIV + 14.0, YM, x1 - 14.0, YM),
                (DIV, YM + 10.0, DIV, y1 - 14.0),
            ],
        );
        head(
            b,
            &ctx,
            s,
            m,
            (COL1, y0 + 20.0),
            11.5,
            p.label,
            Src::Key("bass.card.filter"),
        );
        head(
            b,
            &ctx,
            s,
            m,
            (COL1, YM + 20.0),
            11.5,
            p.label,
            Src::Key("bass.syn.accent"),
        );
    });
    let tip = t("face.gravis.filter_kind_tip");
    pilots(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.filter",
        &FILTERS,
        (COL1, y0 + 30.0, 122.0),
        &tip,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "syn.cutoff",
        (640.0, y0 + 24.0),
        28.0,
        HERO,
    );
    for (cx, key) in [
        (755.0, "syn.reso"),
        (868.0, "syn.env"),
        (980.0, "syn.key_track"),
    ] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, y0 + 24.0),
            21.0,
            PLAIN,
        );
    }
    for (cx, key) in [
        (508.0, "syn.f_decay"),
        (571.0, "syn.accent"),
        (633.0, "syn.decay"),
    ] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, YM + 24.0),
            21.0,
            PLAIN,
        );
    }
    output(app, ui, s, m, p, hits, track, spec);
}
