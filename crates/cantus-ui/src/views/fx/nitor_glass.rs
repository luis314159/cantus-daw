//! Nitor's glass (round 51, second batch; the approved board
//! `docs/round51/faces2/nitor-A.png`, «Sol y espectro»): one dark pane, dark in every theme,
//! holding two pictures of what the unit does.
//!
//! - **The corona.** Round 41's sun kept as the face's hero: the one knob (*Amount*) as a
//!   dark glass sun with a fine guilloché and a rose index, the amount as one calm rose arc
//!   round it with eleven scale marks; beyond it the **rays** (the harmonics the exciter
//!   adds, by band: low mids ← Body, presence ← Presence, air ← Air) and the **ring** of the
//!   character's four bands — gold where it lifts, rose where it holds back, each band's
//!   gain beside it.
//! - **What it does**, a strip on the same glass on a log axis, 20 Hz … 20 kHz, ±6 dB: the
//!   **tone** the character draws (rose; the four bands through their crossovers, and the
//!   lift's two bells on the tonic), the **sub** (gold, on the tonic, or where the octave
//!   sub sounds now), and the **harmonics added** by each exciter band (gold rays).
//!
//! Everything is the unit's: the band gains are the telemetry's while it plays (the
//! character's dynamics now) and the static gains the amount sets when it has not; every
//! other line is computed from the parameters exactly as the DSP reads them
//! (`cantus_engine::fx::nitor::settings`, `NitorSettings::levels`). Nothing moves on its
//! own: when the sound stops, the picture holds (ADR 0106).

use super::super::board::{Map, Words};
use super::sun::{sans, text_w};
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::NitorInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::nitor::{NitorSettings, SubMode, EDGES};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The glass on the board: x, y, w, h.
pub const GLASS: (f32, f32, f32, f32) = (314.0, 48.0, 680.0, 500.0);
/// The sun's centre and radius, the ring's radius.
pub const SUN: (f32, f32) = (654.0, 222.0);
pub const SUN_R: f32 = 74.0;
pub const RING_R: f32 = 134.0;
/// «What it does»: its ground, and its plot (left, width, top, bottom).
pub const STRIP: (f32, f32, f32, f32) = (326.0, 370.0, 656.0, 170.0);
pub const PLOT: (f32, f32, f32, f32) = (366.0, 604.0, 398.0, 516.0);
/// The plot's reach, dB either side of 0.
pub const DB: f32 = 6.0;
/// The exciter's bands on the strip (Hz), and where each knob sits under its own.
pub const EXCITE_BANDS: [(f32, f32); 3] = [(250.0, 700.0), (1_500.0, 4_500.0), (7_000.0, 20_000.0)];
pub const EXCITE_AT: [f32; 3] = [400.0, 2_500.0, 11_000.0];

/// The ring's four sectors (radians, screen: y down), lowest band first.
const SECTORS: [(f32, f32); 4] = [
    (140.0, 215.0),
    (222.0, 268.0),
    (272.0, 318.0),
    (325.0, 400.0),
];
/// The bands' words.
pub const BAND_KEYS: [&str; 4] = [
    "nitor.d.lows",
    "nitor.d.mids",
    "nitor.d.presence",
    "nitor.d.air",
];

/// The strip's x for `f` Hz (board).
pub fn fx(f: f32) -> f32 {
    PLOT.0 + PLOT.1 * (f.max(1.0) / 20.0).log10() / 3.0
}

/// What the glass draws: the unit's settings as the DSP reads them, and its telemetry.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub amount: f32,
    /// The character's four band gains, dB: the telemetry's now while it plays, else the
    /// static gains the amount sets.
    pub bands_db: [f32; 4],
    pub bands_live: bool,
    /// The exciter's levels in force (the character's and the user's), and their colours.
    pub excite: [f32; 3],
    pub color: [f32; 3],
    /// The sub's and the lift's levels in force.
    pub sub: f32,
    pub lift: f32,
    pub tonic: u8,
    /// The tonic's fundamental in octave 1, Hz.
    pub tonic_hz: f32,
    pub tonic_mode: bool,
    /// The sub's frequency now (telemetry; 0: none sounds).
    pub sub_hz: f32,
}

impl Picture {
    /// The picture of `ns` (the settings as the DSP reads them), with the telemetry `tel`
    /// when the unit has run (`live`), the tonic sounding at `tonic_hz`.
    pub fn of(ns: &NitorSettings, tel: &[f32; 64], live: bool, tonic_hz: f32) -> Picture {
        use cantus_engine::fx::nitor as t;
        let l = ns.levels();
        let a = ns.amount.clamp(0.0, 1.0);
        let rec = ns.character.recipe();
        let mut bands = [0.0; 4];
        let bands_live = live && tel[t::T_ACTIVE] > 0.5;
        for (i, b) in bands.iter_mut().enumerate() {
            *b = if bands_live {
                tel[t::T_BANDS + i]
            } else {
                a * rec.bands[i].gain_db
            };
        }
        Picture {
            amount: a,
            bands_db: bands,
            bands_live,
            excite: l.excite,
            color: l.color,
            sub: l.sub,
            lift: l.lift,
            tonic: ns.tonic,
            tonic_hz,
            tonic_mode: ns.sub_mode == SubMode::Tonic,
            sub_hz: if live { tel[t::T_SUB_HZ].max(0.0) } else { 0.0 },
        }
    }

    /// Where the strip draws the sub: on the tonic, or where the octave sub sounds now.
    pub fn sub_at(&self) -> Option<f32> {
        if self.sub <= 0.0 {
            return None;
        }
        if self.tonic_mode {
            Some(self.tonic_hz)
        } else {
            (self.sub_hz > 0.0).then_some(self.sub_hz)
        }
    }

    /// The tone the character draws at `f` Hz, dB: its four bands through crossovers of
    /// 24 dB an octave at the shared edges, and the lift's two bells (the tonic's
    /// fundamental, and half as high its octave, Q 2.5).
    pub fn tone_db(&self, f: f32) -> f32 {
        let lp = |c: f32| 1.0 / (1.0 + (f / c).powi(4));
        let (l1, l2, l3) = (lp(EDGES[1]), lp(EDGES[2]), lp(EDGES[3]));
        let w = [
            l1,
            (1.0 - l1) * l2,
            (1.0 - l1) * (1.0 - l2) * l3,
            (1.0 - l1) * (1.0 - l2) * (1.0 - l3),
        ];
        let mut g: f32 = w.iter().zip(&self.bands_db).map(|(w, d)| w * d).sum();
        if self.lift > 0.0 {
            use cantus_dsp::nitor::low::{LIFT_DB, LIFT_Q};
            for (f0, db) in [
                (self.tonic_hz, LIFT_DB * self.lift),
                (2.0 * self.tonic_hz, 0.5 * LIFT_DB * self.lift),
            ] {
                let a = 10f32.powf(db / 20.0);
                let x = f / f0.max(1.0);
                let re = 1.0 - x * x;
                let im = x / LIFT_Q;
                let h2 = (re * re + (a * im) * (a * im)) / (re * re + im * im).max(1e-12);
                g += 10.0 * h2.max(1e-12).log10();
            }
        }
        g
    }
}

/// The colours of Night's bloom: none in Slate and Paper, whole in Night.
pub fn bloom(p: &NitorInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// The glass: its edge, its ground, and in Night its lit rim.
pub fn ground(b: &mut Brush, m: &Map, p: &NitorInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    b.rrect(
        m.r(x - 1.0, y - 1.0, w + 2.0, h + 2.0),
        10.0 * k,
        Fill::Solid(p.glass_edge),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 9.0 * k, Fill::Solid(p.glass));
    b.radial(
        r,
        m.p(x + 0.5 * w, y + 0.4 * h),
        vec2(0.7 * w, 0.7 * h) * k,
        // Clear by 0.9: the fill is square, and the glass's top corners (0.915 out) are round.
        &[
            (0.0, p.glass_hi),
            (0.9, with_alpha(p.glass, 0.0)),
            (1.0, with_alpha(p.glass, 0.0)),
        ],
        24,
    );
    let g = bloom(p);
    if g > 0.0 {
        b.rrect_stroke(r, 9.0 * k, k, with_alpha(p.rose, 0.35 * g));
    }
}

/// The corona round the sun: its bloom, the exciter's rays and the character's ring with
/// each band's name and gain. The sun itself is the Amount knob's (`sun`).
pub fn corona(b: &mut Brush, s: &Style, m: &Map, p: &NitorInk, pic: &Picture, buf: &mut String) {
    let k = m.k;
    let c = m.p(SUN.0, SUN.1);
    let g = bloom(p);
    let core = mix(p.bloom_s, p.bloom_n, g);
    b.radial(
        m.r(GLASS.0, GLASS.1, GLASS.2, GLASS.3),
        c,
        vec2(180.0, 180.0) * k,
        &[
            (0.0, with_alpha(core, 0.85 + 0.05 * g)),
            (0.6, with_alpha(p.bloom_mid, 0.5)),
            (1.0, with_alpha(p.glass, 0.0)),
        ],
        24,
    );
    // The rays: the harmonics the exciter adds, by the ring's sectors (the lows have none).
    let ex = [0.0, pic.excite[0], pic.excite[1], pic.excite[2]];
    for (&(a0, a1), &e) in SECTORS.iter().zip(&ex) {
        let (a0, a1) = (a0.to_radians(), a1.to_radians());
        for j in 0..9 {
            let a = a0 + (a1 - a0) * (j as f32 + 0.5) / 9.0;
            let len = 9.0 + 23.0 * e * (0.7 + 0.3 * (j as f32 * 1.7).sin());
            let (w, col) = if e > 0.0 {
                (2.0, with_alpha(p.gold, 0.95))
            } else {
                (1.2, with_alpha(p.ray_off, 0.7))
            };
            b.segment(
                part::at(c, 99.0 * k, a),
                part::at(c, (99.0 + len) * k, a),
                w * k,
                col,
                false,
            );
        }
    }
    // The ring: each band's arc lit by its gain, its name and gain beside it.
    for (i, &(a0, a1)) in SECTORS.iter().enumerate() {
        let (a0, a1) = (a0.to_radians(), a1.to_radians());
        b.arc(c, RING_R * k, a0, a1, 7.0 * k, p.ring_track, true);
        let db = pic.bands_db[i];
        let share = (db.abs() / DB).min(1.0);
        // Under a third of a dB the arc would be its round cap alone, a stray dot: the
        // gain's words say it.
        if share >= 0.05 {
            let col = if db > 0.0 { p.gold } else { p.rose };
            b.arc(
                c,
                RING_R * k,
                a0,
                a0 + (a1 - a0) * share,
                7.0 * k,
                col,
                true,
            );
        }
        let am = 0.5 * (a0 + a1);
        let at = (
            SUN.0 + (RING_R + 30.0) * am.cos(),
            SUN.1 + (RING_R + 30.0) * am.sin(),
        );
        let align = if am.cos() < -0.3 {
            Align2::RIGHT_CENTER
        } else if am.cos() > 0.3 {
            Align2::LEFT_CENTER
        } else {
            Align2::CENTER_CENTER
        };
        sans(11.5, p.g_dim, Weight::SemiBold).caps(11.5 * 0.12).put(
            b,
            s,
            m,
            (at.0, at.1 - 2.0),
            140.0,
            align,
            Src::Key(BAND_KEYS[i]),
        );
        buf.clear();
        super::super::modfx::db_pill(db, buf);
        let lit = db > 0.05;
        Words::new(12.0, if lit { p.gold } else { p.g_ink })
            .mono()
            .put(b, s, m, (at.0, at.1 + 13.0), 100.0, align, Src::Str(buf));
    }
}

/// The sun, the Amount knob's face: `c` its centre on screen, `v` the amount (0 … 1),
/// `hot` while the pointer is on it or it is turned; the amount's words under it.
#[allow(clippy::too_many_arguments)]
pub fn sun(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    c: Pos2,
    v: f32,
    value: &str,
    hot: bool,
) {
    let k = m.k;
    let r = SUN_R * k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        b.segment(
            part::at(c, r + 17.0 * k, a),
            part::at(c, r + 21.0 * k, a),
            1.2 * k,
            p.g_scale,
            false,
        );
    }
    b.arc(
        c,
        r + 11.0 * k,
        part::ang(0.0),
        part::ang(1.0),
        6.0 * k,
        p.amt_track,
        true,
    );
    if v > 0.001 {
        b.arc(
            c,
            r + 11.0 * k,
            part::ang(0.0),
            part::ang(v),
            6.0 * k,
            p.rose,
            true,
        );
    }
    part::round_shadow(
        b,
        c + vec2(0.0, 2.0 * k),
        r + 3.0 * k,
        4.0 * k,
        p.black,
        0.7,
    );
    b.circle(c, r, Fill::V(mix(p.sun0, p.sun1, 0.55), p.sun2));
    let spot = c + vec2(-0.16, -0.36) * r;
    b.radial(
        Rect::from_center_size(spot, egui::Vec2::splat(1.2 * r)),
        spot,
        egui::Vec2::splat(0.6 * r),
        &[(0.0, p.sun0), (1.0, with_alpha(p.sun0, 0.0))],
        16,
    );
    for i in 1..9 {
        b.circle_stroke(
            c,
            r * i as f32 / 9.0,
            0.5 * k,
            with_alpha(p.white, 0.035 + 0.006 * i as f32),
        );
    }
    b.circle_stroke(c, r - k, 1.2 * k, with_alpha(p.g_scale, 0.8));
    if hot {
        b.circle_stroke(c, r + 0.5 * k, k, with_alpha(p.rose, 0.55));
    }
    let a = part::ang(v);
    let tip = part::at(c, 0.86 * r, a);
    b.segment(part::at(c, 0.25 * r, a), tip, 4.0 * k, p.rose, true);
    b.circle(tip, 3.0 * k, Fill::Solid(p.white));
    sans(22.0, p.g_ink, Weight::Medium).put(
        b,
        s,
        m,
        (SUN.0, SUN.1 + 112.0),
        140.0,
        Align2::CENTER_CENTER,
        Src::Str(value),
    );
    sans(11.5, p.g_dim, Weight::SemiBold).caps(11.5 * 0.22).put(
        b,
        s,
        m,
        (SUN.0, SUN.1 + 130.0),
        160.0,
        Align2::CENTER_CENTER,
        Src::Key("fx.nitor.amount"),
    );
}

/// «What it does»: the tone, the sub and the harmonics added on a log axis. `sub_words`
/// is the legend's sub («Sub on G1 · 49 Hz»). Its rect on screen.
pub fn strip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    pic: &Picture,
    sub_words: &str,
) -> Rect {
    let k = m.k;
    let (x, y, w, h) = STRIP;
    let rect = m.r(x, y, w, h);
    b.rrect(rect, 4.0 * k, Fill::Solid(with_alpha(p.strip, 0.6)));
    let (gx, gw, top, bot) = PLOT;
    let zero = 0.5 * (top + bot);
    let kdb = (bot - top) * 0.5 / DB;
    let axis = Words::new(11.0, p.g_dim).mono();
    for (f, lab) in [
        (50.0, "50"),
        (100.0, "100"),
        (200.0, ""),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, ""),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
        (20_000.0, "20k"),
    ] {
        let xx = fx(f);
        let strong = matches!(lab, "100" | "1k" | "10k");
        b.vline(
            b.snap_mid(m.p(xx, 0.0).x),
            m.p(0.0, top).y,
            m.p(0.0, bot).y,
            k,
            if strong { p.g_grid_hi } else { p.g_grid },
        );
        if !lab.is_empty() {
            axis.put(
                b,
                s,
                m,
                (xx, bot + 15.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(lab),
            );
        }
    }
    for (db, lab) in [(DB, "+6"), (0.0, "0 dB"), (-DB, "\u{2212}6")] {
        let yy = zero - db * kdb;
        b.hline(
            m.p(gx, 0.0).x,
            m.p(gx + gw, 0.0).x,
            b.snap_mid(m.p(0.0, yy).y),
            k,
            if db == 0.0 { p.g_grid_hi } else { p.g_grid },
        );
        axis.put(
            b,
            s,
            m,
            (gx - 6.0, yy + 3.5),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(lab),
        );
    }
    // The harmonics added: gold rays on the zero line in each exciter band that adds.
    for (band, &e) in EXCITE_BANDS.iter().zip(&pic.excite) {
        if e <= 0.0 {
            continue;
        }
        let (f0, f1) = *band;
        for i in 0..18 {
            let f = f0 * (f1 / f0).powf((i as f32 + 0.5) / 18.0);
            let hh = (2.0 + 6.0 * e) * kdb * (0.55 + 0.45 * (i as f32 * 2.3).sin().abs());
            let xx = m.p(fx(f), 0.0).x;
            b.segment(
                pos2(xx, m.p(0.0, zero).y),
                pos2(xx, m.p(0.0, zero - 0.5 * hh).y),
                1.1 * k,
                with_alpha(p.gold, 0.75),
                false,
            );
        }
    }
    let glow = bloom(p);
    // The sub: a gold body on its frequency.
    if let Some(at) = pic.sub_at() {
        let peak = (5.2 * 0.8 * (pic.sub / 0.4).sqrt()).min(DB);
        let mut pts = [Pos2::ZERO; 61];
        for (i, q) in pts.iter_mut().enumerate() {
            let f = 20.0 * 10f32.powf(i as f32 / 60.0);
            let g = peak * (-((f / at).log2() / 0.22).powi(2)).exp();
            *q = m.p(fx(f), zero - g * kdb);
        }
        b.area(&pts, m.p(0.0, zero).y, with_alpha(p.gold, 0.35));
        if glow > 0.0 {
            b.glow_polyline(
                &pts,
                1.4 * k,
                p.gold,
                with_alpha(p.gold, 0.3 * glow),
                2.2 * glow * k,
            );
        } else {
            b.polyline(&pts, 1.4 * k, p.gold);
        }
    }
    // The tone: before (flat, dashed) and after (rose).
    b.dashed(
        &[m.p(gx, zero), m.p(gx + gw, zero)],
        k,
        with_alpha(p.g_ink, 0.5),
        4.0 * k,
        4.0 * k,
    );
    let mut pts = [Pos2::ZERO; 241];
    for (i, q) in pts.iter_mut().enumerate() {
        let f = 20.0 * 1000f32.powf(i as f32 / 240.0);
        let g = pic.tone_db(f).clamp(-DB - 0.6, DB + 0.6);
        *q = m.p(fx(f), zero - g * kdb);
    }
    if glow > 0.0 {
        b.glow_polyline(
            &pts,
            2.2 * k,
            p.rose,
            with_alpha(p.rose, 0.3 * glow),
            2.2 * glow * k,
        );
    } else {
        b.polyline(&pts, 2.2 * k, p.rose);
    }
    // The legend, each entry after the last by its words' width.
    let (lx, ly) = (gx + 4.0, y + 16.0);
    let words = sans(11.0, p.g_ink, Weight::Medium);
    b.segment(
        m.p(lx, ly - 4.0),
        m.p(lx + 16.0, ly - 4.0),
        2.2 * k,
        p.rose,
        false,
    );
    let mut x0 = lx + 22.0;
    words.put(
        b,
        s,
        m,
        (x0, ly),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key("face.nitor.tone"),
    );
    x0 += text_w(b, s, m, &words, Src::Key("face.nitor.tone")) + 16.0;
    b.rrect(
        m.r(x0, ly - 9.0, 14.0, 9.0),
        1.5 * k,
        Fill::Solid(with_alpha(p.gold, 0.6)),
    );
    x0 += 20.0;
    words.put(
        b,
        s,
        m,
        (x0, ly),
        200.0,
        Align2::LEFT_CENTER,
        Src::Str(sub_words),
    );
    x0 += text_w(b, s, m, &words, Src::Str(sub_words)) + 16.0;
    for i in 0..4 {
        let xx = x0 + i as f32 * 3.5;
        b.segment(m.p(xx, ly), m.p(xx, ly - 9.0), 1.1 * k, p.gold, false);
    }
    x0 += 18.0;
    words.put(
        b,
        s,
        m,
        (x0, ly),
        180.0,
        Align2::LEFT_CENTER,
        Src::Key("face.nitor.harmonics"),
    );
    sans(11.0, p.g_dim, Weight::SemiBold).caps(11.0 * 0.14).put(
        b,
        s,
        m,
        (x + w - 10.0, ly),
        160.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.nitor.what"),
    );
    rect
}

/// The colour the gold of a control's arc wears in a room: the sun gold on the dark
/// plates, the unit's accent on Paper's light one (the board's).
pub fn gold_arc(p: &NitorInk) -> Color32 {
    if p.light {
        p.acc
    } else {
        p.gold
    }
}
