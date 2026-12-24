//! The ceiling's delivery panel (Terminus's face, `limiter_ceiling.rs`; the board
//! `docs/round51/faces5/terminus-A.png`).
//!
//! A loudness ruler on a dark glass: the platforms' targets as marks (the chosen one lit),
//! the over in red from the target up to the integrated loudness, the integrated a pointer
//! above, short-term and momentary pointers under it; the target's mark drags. Under it the
//! verdict, the platform's rule, the platform's menu and the target's well, and one table:
//! now, the highest, the song as heard, the selection. Reset, Pause and On play beside it.
//! Every figure is the editor's own measurement (`State::loud`, `State::song`).

use super::super::board::{self as bd, Map};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::ceiling::{
    act_ui, knob_ui, menu_ui, mono, part_of, pill_target, put, sans, text_w, value, Grab, Maybe,
};
use super::glass::Whole;
use super::{SongCtx, State, VerdictKey, PROFILES, RULE_KEYS};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::TerminusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::terminus::LimSettings;
use egui::{Rect, Sense};

/// The ruler's glass, its scale's ends (board x) and its loudness range.
const RX: f32 = 28.0;
const RY: f32 = 308.0;
const RW: f32 = 944.0;
const RH: f32 = 54.0;
const R0: f32 = RX + 20.0;
const R1: f32 = RX + RW - 20.0;
const LO: f32 = -26.0;
const HI: f32 = -5.0;
/// The ruler's line (board y).
const LINE_Y: f32 = RY + 31.0;
/// The words' column left of the profile's menu: its width.
const ROOM: f32 = 274.0;

/// The board x of a loudness on the ruler.
fn tx(lufs: f32) -> f32 {
    R0 + (R1 - R0) * (lufs.clamp(LO, HI) - LO) / (HI - LO)
}

/// The platforms on the ruler: their profile, their short name.
const MARKS: [(usize, &str); 5] = [
    (0, "face.terminus.p.spotify"),
    (1, "face.terminus.p.apple"),
    (2, "face.terminus.p.youtube"),
    (3, "face.terminus.p.ebu"),
    (4, "face.terminus.p.atsc"),
];

/// Where `text` breaks to fit `room` board points in `words`: the byte its second line
/// starts at (its length when it fits whole).
fn break_at(b: &Brush, s: &Style, m: &Map, words: &bd::Words, text: &str, room: f32) -> usize {
    if text_w(b, s, m, words, Src::Str(text)) <= room {
        return text.len();
    }
    let mut best = None;
    for (i, _) in text.match_indices(' ') {
        if text_w(b, s, m, words, Src::Str(text[..i].trim_end())) <= room {
            best = Some(i + 1);
        } else {
            break;
        }
    }
    best.unwrap_or(text.len())
}

/// A cheap fingerprint of words (FNV-1a), for caching where they break.
fn print_of(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, c| {
        (h ^ c as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// The delivery panel: the ruler, the verdict and the rule, the platform and the target,
/// the table, Reset, Pause and On play.
#[allow(clippy::too_many_arguments)]
pub(super) fn delivery(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    song: &SongCtx,
) {
    let target = host.spec().get("target");
    let profile = PROFILES
        .iter()
        .position(|q| (q.target - target).abs() < 0.05 && (q.ceiling - ls.ceiling_db).abs() < 0.05);
    ruler(host, st, ui, s, m, p, target, profile);
    words(st, ui, s, m, p, ls, target, profile);
    platform(host, ui, s, m, p, st, profile);
    table(st, ui, s, m, p, ls, song);
    keys(st, ui, s, m, p);
}

/// The loudness ruler and its gesture: the target's mark drags along it.
#[allow(clippy::too_many_arguments)]
fn ruler(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    target: f32,
    profile: Option<usize>,
) {
    let k = m.k;
    let ry = LINE_Y;
    let rect = m.r(RX, RY, RW, RH);
    let resp = ui.interact(
        rect,
        ui.id().with("terminus-ruler"),
        Sense::click_and_drag(),
    );
    let mark = m.p(tx(target), ry).x;
    let near = |x: f32| (x - mark).abs() < 8.0 * k;
    let held = st.face.drag == Some(Grab::Ruler);
    let hot = held || (st.face.drag.is_none() && resp.hover_pos().is_some_and(|h| near(h.x)));
    let loud = &st.loud;
    let (int, short, mom) = (loud.integrated(), loud.short_term, loud.momentary);
    with_brush(ui.painter(), |b| {
        b.rect(m.r(R0, ry - 3.0, R1 - R0, 6.0), Fill::Solid(p.grid));
        for l in -26..-4 {
            let x = m.p(tx(l as f32), 0.0).x;
            let long = l % 2 == 0;
            let y1 = ry + if long { 9.0 } else { 6.0 };
            b.vline(
                b.snap_mid(x),
                m.p(0.0, ry + 3.0).y,
                m.p(0.0, y1).y,
                k,
                p.g_dim,
            );
        }
        // The marks this ruler shows (YouTube shares Spotify's −14: its label only when
        // it is the one chosen); a target no platform has, its own lit mark.
        let shown = |i: usize| match i {
            0 => profile != Some(2),
            2 => profile == Some(2),
            _ => true,
        };
        let custom = profile.is_none().then_some(target);
        let clear_of = |v: f32| {
            MARKS
                .iter()
                .filter(|(i, _)| shown(*i))
                .all(|(i, _)| (PROFILES[*i].target - v).abs() >= 1.5)
                && custom.is_none_or(|c| (c - v).abs() >= 1.5)
        };
        let num = mono(11.0, p.g_dim);
        for l in (-26..-4).step_by(2) {
            let v = l as f32;
            if v == LO || clear_of(v) {
                super::with_fmt(format_args!("{}", Whole(v)), |t| {
                    put(
                        b,
                        s,
                        m,
                        &num,
                        (tx(v), ry - 9.0),
                        egui::Align::Center,
                        Src::Str(t),
                    );
                });
            }
        }
        // The over: from the target up to the integrated loudness.
        if let Some(i) = int.filter(|i| *i as f32 > target) {
            let (a, z) = (tx(target), tx(i as f32));
            b.rect(m.r(a, ry - 3.0, z - a, 6.0), Fill::Solid(p.red));
        }
        for (i, key) in MARKS {
            if !shown(i) {
                continue;
            }
            let t = PROFILES[i].target;
            let lit = profile == Some(i) || (i == 0 && profile == Some(2));
            if custom.is_some_and(|c| (tx(c) - tx(t)).abs() < 40.0) {
                continue;
            }
            mark_at(b, s, m, p, t, key, lit, i);
        }
        if let Some(c) = custom {
            mark_at(b, s, m, p, c, "face.terminus.p.target", true, 1);
        }
        if hot {
            let c = m.p(tx(target), ry);
            b.circle_stroke(c, 7.0 * k, k, with_alpha(p.loud, 0.6));
        }
        // The pointers: integrated above, momentary and short-term under.
        if let Some(i) = int.filter(|v| v.is_finite()) {
            let ix = tx(i as f32);
            let tri = [
                m.p(ix - 5.5, ry - 13.0),
                m.p(ix + 5.5, ry - 13.0),
                m.p(ix, ry - 4.0),
            ];
            b.polygon(&tri, p.g_ink);
            let w = sans(11.0, p.g_ink, Weight::SemiBold);
            put(
                b,
                s,
                m,
                &w,
                (ix + 9.0, ry - 5.0),
                egui::Align::Min,
                Src::Str("I"),
            );
        }
        for (lab, v) in [("M", mom), ("S", short)] {
            if !v.is_finite() || v < -70.0 {
                continue;
            }
            let vx = tx(v as f32);
            let tri = [
                m.p(vx - 4.0, ry + 13.0),
                m.p(vx + 4.0, ry + 13.0),
                m.p(vx, ry + 6.0),
            ];
            b.polygon(&tri, p.g_ink);
            let w = sans(11.0, p.g_ink, Weight::SemiBold);
            let (x, al) = if lab == "M" {
                (vx - 6.0, egui::Align::Max)
            } else {
                (vx + 6.0, egui::Align::Min)
            };
            put(b, s, m, &w, (x, ry + 20.0), al, Src::Str(lab));
        }
    });
    // Drag the target's mark.
    if resp.drag_started() {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .or(resp.interact_pointer_pos());
        if origin.is_some_and(|h| near(h.x)) {
            st.face.drag = Some(Grab::Ruler);
        }
    }
    if st.face.drag == Some(Grab::Ruler) {
        if let Some(h) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
            let bx = (h.x - m.p(R0, 0.0).x) / k;
            let v = LO + bx / (R1 - R0) * (HI - LO);
            let v = ((v * 10.0).round() / 10.0).clamp(LO, HI);
            host.set("target", v, Some("target"));
        }
        if resp.drag_stopped() {
            host.end_gesture();
            st.face.drag = None;
        }
    }
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("lim.card.delivery"),
            frame::tr("face.terminus.ruler_tip"),
            Caps::NONE,
        );
    }
    let h = &mut st.face.hits;
    h.ruler = rect;
    h.ruler_x = mark;
}

/// A platform's mark on the ruler at `v`: lit (the one chosen) or dim, its name and target
/// above it — EBU's from its mark rightwards, ATSC's leftwards (they stand a LU apart).
#[allow(clippy::too_many_arguments)]
fn mark_at(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    v: f32,
    key: &'static str,
    lit: bool,
    i: usize,
) {
    let k = m.k;
    let ry = LINE_Y;
    let x = tx(v);
    let (top, w, c) = if lit {
        (ry - 8.0, 2.4, p.loud)
    } else {
        (ry - 6.0, 1.4, p.g_dim)
    };
    b.segment(m.p(x, top), m.p(x, ry + 6.0), w * k, c, false);
    let words = sans(
        11.0,
        c,
        if lit {
            Weight::SemiBold
        } else {
            Weight::Regular
        },
    );
    let (at, al) = match i {
        3 => (x + 4.0, egui::Align::Min),
        4 => (x - 4.0, egui::Align::Max),
        _ => (x, egui::Align::Center),
    };
    let name = frame::tr(key);
    super::with_fmt(format_args!("{name} {}", Whole(v)), |t| {
        put(b, s, m, &words, (at, RY + 13.0), al, Src::Str(t));
    });
}

/// The verdict on what was measured, and the platform's rule under it, in the column left
/// of the menu: each on as many lines as it needs (where they break kept per words and
/// scale).
#[allow(clippy::too_many_arguments)]
fn words(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    target: f32,
    profile: Option<usize>,
) {
    use crate::i18n::t;
    let lang = crate::i18n::locale();
    let integrated = st.loud.integrated();
    let key: VerdictKey = (
        integrated.map(|v| (v * 20.0).round() as i64),
        (st.max_tp.max(-1_000.0) * 200.0).round() as i32,
        target.to_bits(),
        ls.ceiling_db.to_bits(),
        profile,
        lang,
    );
    if st.words.verdict.map(|v| v.0) != Some(key) {
        let (pass, text) = super::verdict(
            integrated,
            st.max_tp,
            target,
            ls.ceiling_db,
            profile.map(|i| &PROFILES[i]),
        );
        st.words.verdict = Some((key, pass));
        st.words.verdict_text = text;
    }
    let rule_key = (profile, lang, m.tk.to_bits());
    let pass = st.words.verdict.is_some_and(|v| v.1);
    let verdict_w = sans(12.5, if pass { p.ink } else { p.acc_t }, Weight::SemiBold);
    let rule_w = sans(11.0, p.dim, Weight::Regular);
    with_brush(ui.painter(), |b| {
        let text = &st.words.verdict_text;
        let vkey = (print_of(text), m.tk.to_bits());
        if st.face.verdict_split.map(|v| v.0) != Some(vkey) {
            let at = break_at(b, s, m, &verdict_w, text, ROOM);
            st.face.verdict_split = Some((vkey, at));
        }
        if st.face.rule.as_ref().map(|r| r.0) != Some(rule_key) {
            let rule = t(profile.map_or("lim.profile.custom_rule", |i| RULE_KEYS[i]));
            let a = break_at(b, s, m, &rule_w, &rule, ROOM);
            let z = a + break_at(b, s, m, &rule_w, &rule[a..], ROOM);
            st.face.rule = Some((rule_key, rule, [a, z]));
        }
        let split = st
            .face
            .verdict_split
            .map_or(text.len(), |v| v.1)
            .min(text.len());
        let (l1, l2) = text.split_at(split);
        let mut y = 387.0;
        verdict_w.put(
            b,
            s,
            m,
            (RX, y),
            ROOM + 4.0,
            egui::Align2::LEFT_CENTER,
            Src::Str(l1.trim_end()),
        );
        if !l2.is_empty() {
            y += 15.0;
            verdict_w.put(
                b,
                s,
                m,
                (RX, y),
                ROOM + 4.0,
                egui::Align2::LEFT_CENTER,
                Src::Str(l2),
            );
        }
        if let Some((_, rule, [a, z])) = &st.face.rule {
            let (a, z) = ((*a).min(rule.len()), (*z).min(rule.len()));
            y += 21.0;
            for line in [&rule[..a], &rule[a..z.max(a)], &rule[z.max(a)..]] {
                if line.is_empty() || y > 447.0 {
                    continue;
                }
                rule_w.put(
                    b,
                    s,
                    m,
                    (RX, y),
                    ROOM + 4.0,
                    egui::Align2::LEFT_CENTER,
                    Src::Str(line.trim_end()),
                );
                y += 15.0;
            }
        }
    });
    if ui.rect_contains_pointer(m.r(RX, 372.0, ROOM, 76.0)) {
        let name = profile.map_or(frame::tr("lim.profile.custom"), |i| {
            frame::tr(PROFILES[i].key)
        });
        hint::set_text(ui.ctx(), name, &st.words.verdict_text, Caps::NONE);
    }
}

/// The platform's menu (it sets the target and the ceiling together, and true peak on)
/// and the target's well.
#[allow(clippy::too_many_arguments)]
fn platform(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    st: &mut State,
    profile: Option<usize>,
) {
    use crate::i18n::t;
    let r = (312.0, 373.0, 108.0, 24.0);
    let id = ui.id().with("terminus-profile");
    let name = profile.map_or(frame::tr("face.terminus.custom"), |i| {
        frame::tr(PROFILES[i].key)
    });
    let names = (frame::tr("cmd.lim_profile"), frame::tr("lim.profile_tip"));
    let (rect, _, at) = menu_ui(ui, s, m, p, r, id, name, names, true);
    st.face.hits.profile = rect;
    if let Some(at) = at {
        let lines: Vec<String> = PROFILES
            .iter()
            .map(|q| {
                format!(
                    "{}  {} LUFS \u{b7} {} dBTP",
                    t(q.key),
                    Whole(q.target),
                    super::Db(q.ceiling)
                )
            })
            .collect();
        let items: Vec<_> = lines
            .iter()
            .enumerate()
            .map(|(i, n)| frame::radio(Src::Str(n), profile == Some(i)))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, 280.0, &items) {
            let q = PROFILES[i];
            host.set_many(
                &[("target", q.target), ("ceiling", q.ceiling), ("tp", 1.0)],
                "cmd.lim_profile",
            );
        }
    }
    // The target: its name, its well (every gesture of a knob: drag, type, menu, learn).
    with_brush(ui.painter(), |b| {
        let w = sans(11.5, p.label, Weight::Regular);
        put(
            b,
            s,
            m,
            &w,
            (350.0, 423.0),
            egui::Align::Max,
            Src::Key("fx.lim.target"),
        );
    });
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        if bd::look(l).is_none() {
            return;
        }
        let wr = m.r(358.0, 407.0, 62.0, 24.0);
        part::well(b, wr, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
        if st.hovered || st.active {
            b.rrect(wr, 3.0 * m.k, Fill::Solid(with_alpha(p.ink, 0.05)));
        }
        value(
            b,
            s,
            m,
            (389.0, 407.0 + 16.5),
            egui::Align::Center,
            l.value,
            12.5,
            p.ink,
            p.dim,
        );
    };
    st.face.hits.target = knob_ui(
        ui,
        s,
        m,
        host,
        "target",
        (358.0, 407.0, 62.0, 24.0),
        part_of::<0, 0, 62, 24, 62>,
        &pill_target,
        &paint,
    );
}

/// The table's columns: their right edges (board x), names and what each measures.
const COLS: [(f32, &str, &str); 5] = [
    (632.0, "face.terminus.t.int", "lim.integrated_tip"),
    (702.0, "face.terminus.t.short", "lim.short_term_tip"),
    (774.0, "face.terminus.t.mom", "lim.momentary_tip"),
    (820.0, "face.terminus.t.range", "lim.range_tip"),
    (882.0, "face.terminus.t.tp", "lim.true_peak_tip"),
];

/// The readings as one table: now, the highest, the song as heard, the selection.
#[allow(clippy::too_many_arguments)]
fn table(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TerminusInk,
    ls: &LimSettings,
    song: &SongCtx,
) {
    let (x, y) = (440.0, 380.0);
    let ceiling = ls.ceiling_db;
    let heard = !st.song.is_empty();
    let whole = heard.then(|| st.song_summary(song));
    let sel = song
        .sel
        .filter(|_| heard)
        .map(|r| st.selection_summary(r, song));
    let loud = &st.loud;
    // Integrated, short-term, momentary, range, true peak, per row: a blank cell, or a
    // reading (a dash before there is one).
    type Cell = Option<Option<f64>>;
    let tp = |v: f32| Some(Some(v as f64));
    let stretch = |w: Option<super::Summary>| -> [Cell; 5] {
        match w {
            Some(w) => [Some(w.integrated), None, None, Some(w.range), tp(w.max_tp)],
            None => [Some(None), None, None, None, None],
        }
    };
    let rows: [[Cell; 5]; 4] = [
        [
            Some(loud.integrated()),
            Some(Some(loud.short_term)),
            Some(Some(loud.momentary)),
            Some(loud.range()),
            tp(st.max_tp),
        ],
        [
            None,
            Some(Some(loud.max_short_term)),
            Some(Some(loud.max_momentary)),
            None,
            None,
        ],
        stretch(whole),
        stretch(sel),
    ];
    with_brush(ui.painter(), |b| {
        let head = sans(11.0, p.dim, Weight::Regular);
        for (cx, key, _) in COLS {
            put(b, s, m, &head, (cx, y), egui::Align::Max, Src::Key(key));
        }
        for (i, row) in rows.iter().enumerate() {
            let yy = y + 16.0 + i as f32 * 15.0;
            let words = if i == 0 {
                sans(11.5, p.ink, Weight::SemiBold)
            } else {
                sans(11.5, p.label, Weight::Regular)
            };
            match (i, sel.as_ref()) {
                (3, Some(w)) if w.bars.1 > 0 => {
                    let name = frame::tr("face.terminus.sel_bars");
                    super::with_fmt(
                        format_args!("{name} {}\u{2013}{}", w.bars.0, w.bars.1),
                        |t| {
                            words.put(
                                b,
                                s,
                                m,
                                (x, yy),
                                150.0,
                                egui::Align2::LEFT_CENTER,
                                Src::Str(t),
                            );
                        },
                    );
                }
                _ => {
                    let key = [
                        "face.terminus.r.now",
                        "face.terminus.r.highest",
                        "face.terminus.r.song",
                        "lim.selection",
                    ][i];
                    words.put(
                        b,
                        s,
                        m,
                        (x, yy),
                        150.0,
                        egui::Align2::LEFT_CENTER,
                        Src::Key(key),
                    );
                }
            }
            for (j, v) in row.iter().enumerate() {
                let Some(v) = v else {
                    continue;
                };
                let over = j == 4 && v.is_some_and(|v| v as f32 > ceiling + 0.005);
                let ink = if over { p.acc_t } else { p.ink };
                super::with_fmt(format_args!("{}", Maybe(*v)), |t| {
                    put(
                        b,
                        s,
                        m,
                        &mono(12.0, ink),
                        (COLS[j].0, yy),
                        egui::Align::Max,
                        Src::Str(t),
                    );
                });
            }
        }
    });
    let area = m.r(x, y - 12.0, 882.0 - x, 66.0);
    if let Some(h) = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|h| area.contains(*h) && ui.rect_contains_pointer(area))
    {
        let bx = (h.x - m.p(0.0, 0.0).x) / m.k;
        if let Some((_, key, tip)) = COLS.iter().find(|(cx, _, _)| bx <= *cx && bx > cx - 66.0) {
            hint::set_text(ui.ctx(), frame::tr(key), frame::tr(tip), Caps::NONE);
        } else {
            hint::set_text(
                ui.ctx(),
                frame::tr("lim.song"),
                frame::tr("lim.song_tip"),
                Caps::NONE,
            );
        }
    }
}

/// Reset, Pause (Resume while paused) and On play: the measurement's own keys.
fn keys(st: &mut State, ui: &mut egui::Ui, s: &Style, m: &Map, p: &TerminusInk) {
    let r = act_ui(
        ui,
        s,
        m,
        p,
        "reset",
        (894.0, 372.0, 78.0, 21.0),
        Src::Key("lim.reset"),
        (false, false, 11.5),
        (frame::tr("lim.reset"), frame::tr("lim.reset_tip")),
    );
    if r.clicked() {
        st.reset_loudness();
    }
    st.face.hits.reset = r.rect;
    let pause = if st.paused { "lim.resume" } else { "lim.pause" };
    let r = act_ui(
        ui,
        s,
        m,
        p,
        "pause",
        (894.0, 397.0, 78.0, 21.0),
        Src::Key(pause),
        (st.paused, false, 11.5),
        (frame::tr(pause), frame::tr("lim.pause_tip")),
    );
    if r.clicked() {
        st.paused = !st.paused;
    }
    st.face.hits.pause = r.rect;
    let r = act_ui(
        ui,
        s,
        m,
        p,
        "on_play",
        (894.0, 422.0, 78.0, 21.0),
        Src::Key("face.terminus.on_play"),
        (st.auto_reset, false, 11.5),
        (frame::tr("lim.auto_reset"), frame::tr("lim.auto_reset_tip")),
    );
    if r.clicked() {
        st.auto_reset = !st.auto_reset;
    }
    st.face.hits.on_play = r.rect;
}
