//! The booth's chart paper (round 51, `tonus_booth.rs`; the board
//! `docs/round51/faces3/tonus-A.png`): the last three seconds of what was sung (teal) and
//! what comes out (magenta) over note lanes — a target's lane tinted, a removed one greyed,
//! one left alone between two dashed rules, a line under each C — and at its left edge the
//! key column, one key per lane: its name, and a lamp that says the note's state (a dot, a
//! cross, a ring). The key is the note's control: a click makes it a target or removes it, a
//! right-click leaves it alone (one undo step each; in the learn mode it learns the note).
//! The paper spends its lanes on the sung range — twenty, C3 … G4 until a voice says
//! otherwise; the column scrolls (its two caps, the wheel) for the notes out of view and
//! follows the voice when it leaves them.

use super::super::board::Map;
use super::super::frame;
use super::super::host::FxHost;
use super::booth::{mono, mono_semi, sans, text_w, Face};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::TonusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::tonus::NOTE_KEYS;
use cantus_dsp::tonus::{Source, TonusSettings};
use egui::{pos2, Align2, Pos2, Rect, Sense};

/// The chart's lanes on the board (x, y, w, h); its right edge.
pub const CHART: (f32, f32, f32, f32) = (24.0, 94.0, 720.0, 320.0);
pub const RIGHT: f32 = CHART.0 + CHART.2;
/// The key column's width, the lanes in view, the caps over and under the column.
pub const KEYS_W: f32 = 74.0;
pub const LANES: i32 = 20;
const CAPS: f32 = 12.0;
/// The seconds across the paper.
const SPAN_S: f32 = 3.0;
/// The lowest lane before a voice is heard: C3.
const LOW: i32 = 48;
/// After a scroll, how long the column leaves the voice alone, seconds.
const FOLLOW_PAUSE_S: f64 = 2.0;

/// A lane's height.
fn lane_h() -> f32 {
    CHART.3 / LANES as f32
}

/// The plot's left edge (the column's right).
fn x0() -> f32 {
    CHART.0 + KEYS_W
}

/// The board x of `t` seconds (−3 … 0, now at the right).
pub fn time_x(t: f32) -> f32 {
    let (a, z) = (x0() + 8.0, RIGHT - 14.0);
    a + (z - a) * (t + SPAN_S) / SPAN_S
}

/// The top of note `note`'s lane with `lo` the lowest in view.
fn lane_top(lo: i32, note: i32) -> f32 {
    CHART.1 + CHART.3 - (note - lo + 1) as f32 * lane_h()
}

/// The board y of pitch `p` (MIDI).
fn pitch_y(lo: i32, p: f32) -> f32 {
    CHART.1 + CHART.3 - (p - lo as f32 + 0.5) * lane_h()
}

/// What a lane says of its note.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Lane {
    Target,
    Removed,
    Alone,
    /// Played by notes: one held now, one not.
    Held,
    Idle,
}

fn lane_of(pc: usize, classes: (u16, u16), editable: bool) -> Lane {
    let (on, by) = classes;
    let bit = 1u16 << pc;
    match (editable, on & bit != 0, by & bit != 0) {
        (false, true, _) => Lane::Held,
        (false, false, _) => Lane::Idle,
        (true, true, _) => Lane::Target,
        (true, false, true) => Lane::Alone,
        (true, false, false) => Lane::Removed,
    }
}

fn is_black(pc: usize) -> bool {
    matches!(pc, 1 | 3 | 6 | 8 | 10)
}

/// The lowest lane in view: the one chosen, else C3 — or, if the voices heard leave that
/// range, the voice's middle; then, unless a scroll was just made, the column follows a
/// voice that leaves the lanes in view.
fn follow(face: &mut Face, now: f64) -> i32 {
    let fit = |lo: i32, p: f32| p >= (lo + 1) as f32 && p <= (lo + LANES - 2) as f32;
    let clamp = |lo: i32| lo.clamp(12, 108 - LANES);
    let lo = *face.lo.get_or_insert_with(|| {
        let sung: Vec<f32> = face
            .cols
            .iter()
            .filter(|c| c.input > 0.0)
            .map(|c| c.input)
            .collect();
        if sung.iter().all(|p| fit(LOW, *p)) {
            LOW
        } else {
            let mean = sung.iter().sum::<f32>() / sung.len() as f32;
            clamp(mean.round() as i32 - LANES / 2)
        }
    });
    let paused = face
        .scrolled_at
        .is_some_and(|w| now - w < FOLLOW_PAUSE_S && now >= w);
    let newest = face.cols.back().filter(|c| c.input > 0.0).map(|c| c.input);
    match newest {
        Some(p) if !paused && !fit(lo, p) => {
            let lo = clamp(p.round() as i32 - LANES / 2);
            face.lo = Some(lo);
            lo
        }
        _ => lo,
    }
}

/// The keys of the column in view: each note and its key's rect on screen.
fn keys(m: &Map, lo: i32) -> impl Iterator<Item = (i32, Rect)> + '_ {
    (lo..lo + LANES).map(move |note| {
        let top = lane_top(lo, note);
        (note, m.r(CHART.0, top + 0.5, KEYS_W - 2.0, lane_h() - 1.0))
    })
}

/// The keys as their notes' parameters for MIDI learn: `true` while the learn mode is on.
fn learn_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    lanes: &[(i32, Rect)],
    ss: &TonusSettings,
) -> bool {
    use crate::kit::automate as a;
    let mut mode = false;
    for (note, r) in lanes {
        let pc = note.rem_euclid(12) as usize;
        let key = NOTE_KEYS[pc];
        let pos = host.spec().get(key) / 3.0;
        let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
        let Some((md, _)) = host.modulation(key, pos, s, &mut rings) else {
            continue;
        };
        let Some(l) = md.learn else {
            continue;
        };
        if l.mode {
            mode = true;
            let id = ui.id().with(("tonus-booth-learn", *note));
            if a::learn_spot_clipped(ui, *r, *r, id, l) {
                host.modulate(key, a::Choice::Learn, *r);
                // The key stands for its click (review 4 of ADR 0062, #46).
                let other = super::keys::after_click(ss, pc, false).index() as f32;
                let other = if other == 0.0 { 2.0 } else { other };
                host.set_learn_range(key, 0.0, other);
            }
        } else if l.mapped {
            a::learn_mark_over(ui, *r, ui.clip_rect());
        }
    }
    mode
}

/// The column's gestures: a key's click and right-click, the caps, the wheel; the hints.
#[allow(clippy::too_many_arguments)]
fn column_ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    ss: &TonusSettings,
    face: &mut Face,
    lo: i32,
    now: f64,
) -> i32 {
    let mut lo = lo;
    let editable = ss.source == Source::Scale;
    let lanes: Vec<(i32, Rect)> = keys(m, lo).collect();
    let column = m.r(CHART.0, CHART.1, KEYS_W - 2.0, CHART.3);
    face.hits.column = column;
    face.hits.keys.clone_from(&lanes);
    let resp = ui.interact(column, ui.id().with("tonus-booth-column"), Sense::click());
    let learning = learn_keys(host, ui, s, &lanes, ss);
    let at = resp
        .interact_pointer_pos()
        .or(resp.hover_pos())
        .and_then(|p| lanes.iter().find(|(_, r)| r.contains(p)).map(|(n, _)| *n));
    if editable && !learning {
        let right = resp.secondary_clicked();
        if resp.clicked() || right {
            if let Some(note) = at {
                let pc = note.rem_euclid(12) as usize;
                let next = super::keys::after_click(ss, pc, right);
                host.set(NOTE_KEYS[pc], next.index() as f32, None);
            }
        }
    }
    if resp.hovered() {
        match at {
            Some(note) if editable => {
                let pc = note.rem_euclid(12) as usize;
                let allowed = cantus_dsp::tonus::scale::resolve(ss.scale, ss.key, &ss.notes);
                let state = match allowed[pc] {
                    cantus_dsp::tonus::Allowed::Target => "fx.tonus.note.1",
                    cantus_dsp::tonus::Allowed::Removed => "fx.tonus.note.2",
                    cantus_dsp::tonus::Allowed::Bypass => "fx.tonus.note.3",
                };
                let name = host
                    .spec()
                    .param(NOTE_KEYS[pc])
                    .map_or("", |i| frame::tr(i.label_key));
                face.buf_tip.clear();
                face.buf_tip.push_str(frame::tr(state));
                face.buf_tip.push_str(" \u{b7} ");
                face.buf_tip.push_str(frame::tr("tonus.keys_tip"));
                hint::set_text(ui.ctx(), name, &face.buf_tip, Caps::NONE);
            }
            _ if editable => hint::set_text(ui.ctx(), frame::tr("tonus.keys_tip"), "", Caps::NONE),
            _ => hint::set_text(ui.ctx(), frame::tr("tonus.midi_held"), "", Caps::NONE),
        }
        // The wheel scrolls the lanes: up for higher notes.
        let d = ui.input(|i| i.smooth_scroll_delta.y);
        if d != 0.0 {
            face.wheel += d;
            let step = lane_h() * m.k;
            while face.wheel >= step {
                face.wheel -= step;
                lo += 1;
            }
            while face.wheel <= -step {
                face.wheel += step;
                lo -= 1;
            }
            face.scrolled_at = Some(now);
        }
    }
    // The caps: ▲ for the notes above, ▼ for those below.
    let up = m.r(CHART.0, CHART.1 - CAPS + 0.5, KEYS_W - 2.0, CAPS - 1.0);
    let down = m.r(CHART.0, CHART.1 + CHART.3 + 0.5, KEYS_W - 2.0, CAPS - 1.0);
    face.hits.up = up;
    face.hits.down = down;
    for (r, by, tag) in [(up, 1, "up"), (down, -1, "down")] {
        let resp = ui.interact(r, ui.id().with(("tonus-booth-cap", tag)), Sense::click());
        if resp.clicked() {
            lo += by;
            face.scrolled_at = Some(now);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr("face.tonus.scroll"),
                frame::tr("face.tonus.scroll_tip"),
                Caps::NONE,
            );
        }
    }
    let lo = lo.clamp(12, 108 - LANES);
    face.lo = Some(lo);
    lo
}

/// Draw a polyline and empty the buffer.
fn stroke(b: &mut Brush, pts: &mut Vec<Pos2>, w: f32, color: egui::Color32) {
    if pts.len() >= 2 {
        b.polyline(pts, w, color);
    }
    pts.clear();
}

/// The paper, its lanes and time grid, the key column with its lamps and caps.
fn paper(
    b: &mut Brush,
    m: &Map,
    p: &TonusInk,
    lo: i32,
    classes: (u16, u16),
    editable: bool,
    hover: Option<i32>,
) {
    let k = m.k;
    let (x, y, w, h) = CHART;
    let lane = lane_h();
    let sheet = m.r(x - 4.0, y - 4.0 - CAPS, w + 8.0, h + 8.0 + 2.0 * CAPS);
    b.rrect_soft(
        sheet.translate(egui::vec2(0.0, 3.0 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, 0.3)),
        5.0 * k,
    );
    b.rrect(sheet, 6.0 * k, Fill::Solid(mix(p.paper, p.black, 0.18)));
    b.rrect(
        m.r(x, y - CAPS, w, h + 2.0 * CAPS),
        3.0 * k,
        Fill::Solid(p.paper),
    );
    let (px0, px1) = (m.p(x0(), 0.0).x, m.p(RIGHT, 0.0).x);
    for note in lo..lo + LANES {
        let pc = note.rem_euclid(12) as usize;
        let top = lane_top(lo, note);
        let band = m.r(x0(), top, w - KEYS_W, lane);
        match lane_of(pc, classes, editable) {
            Lane::Target | Lane::Held => b.rect(band, Fill::Solid(p.lane_target)),
            Lane::Removed | Lane::Idle => {
                b.rect(band, Fill::Solid(mix(p.paper, p.lane_removed, 0.75)))
            }
            Lane::Alone => {
                for yy in [top + 0.5, top + lane - 0.5] {
                    let yy = m.p(0.0, yy).y;
                    b.dashed(
                        &[pos2(px0, yy), pos2(px1, yy)],
                        k,
                        with_alpha(p.paper_dim, 0.7),
                        4.0 * k,
                        4.0 * k,
                    );
                }
            }
        }
        if pc == 0 {
            b.hline(px0, px1, m.p(0.0, top + lane).y, k, p.octave);
        }
    }
    // The time grid: a quarter of a second, the seconds stronger.
    for i in 0..=12 {
        let t = -SPAN_S + i as f32 * 0.25;
        let major = i % 4 == 0;
        b.vline(
            m.p(time_x(t), 0.0).x,
            m.p(0.0, y).y,
            m.p(0.0, y + h).y,
            if major { 1.2 } else { 0.6 } * k,
            with_alpha(p.gridc, if major { 0.9 } else { 0.6 }),
        );
    }
    // The column: a key per lane, its lamp at its right end.
    for note in lo..lo + LANES {
        let pc = note.rem_euclid(12) as usize;
        let top = lane_top(lo, note);
        let black = is_black(pc);
        let r = m.r(x, top + 0.5, KEYS_W - 2.0, lane - 1.0);
        let mut face = if black { p.key_black } else { p.key_white };
        if hover == Some(note) {
            face = mix(face, p.acc, 0.16);
        }
        b.rrect(r, 1.5 * k, Fill::Solid(face));
        b.rrect_stroke(r, 1.5 * k, 0.6 * k, p.key_edge);
        let (lx, ly) = (x + KEYS_W - 15.0, top + lane * 0.5);
        let c = m.p(lx, ly);
        let rr = 4.4 * k;
        let dim = if black { p.mark_black } else { p.paper_dim };
        match lane_of(pc, classes, editable) {
            Lane::Target | Lane::Held => {
                b.dot(c, rr, if black { p.out_lit } else { p.out_ink });
            }
            Lane::Removed => {
                for (a, z) in [((-1.0, -1.0), (1.0, 1.0)), ((-1.0, 1.0), (1.0, -1.0))] {
                    b.segment(
                        c + egui::vec2(a.0, a.1) * rr,
                        c + egui::vec2(z.0, z.1) * rr,
                        1.6 * k,
                        dim,
                        false,
                    );
                }
            }
            Lane::Alone => {
                let ink = if black { p.mark_black } else { p.paper_ink };
                b.circle_stroke(c, rr, 1.5 * k, ink);
            }
            Lane::Idle => {}
        }
    }
    b.vline(
        m.p(x0(), 0.0).x,
        m.p(0.0, y).y,
        m.p(0.0, y + h).y,
        k,
        p.key_edge,
    );
    // The caps: ▲ more above, ▼ more below.
    for (cy0, up) in [(y - CAPS, true), (y + h, false)] {
        let r = m.r(x, cy0 + 0.5, KEYS_W - 2.0, CAPS - 1.0);
        b.rrect(r, 1.5 * k, Fill::Solid(p.cap));
        b.rrect_stroke(r, 1.5 * k, 0.6 * k, p.key_edge);
        let (kc, mid) = (x + KEYS_W * 0.5 - 1.0, cy0 + CAPS * 0.5);
        let d = if up { -1.0 } else { 1.0 };
        b.polygon(
            &[
                m.p(kc - 5.0, mid - 2.5 * d),
                m.p(kc, mid + 2.5 * d),
                m.p(kc + 5.0, mid - 2.5 * d),
            ],
            p.paper_ink,
        );
    }
}

/// The lanes' names, over the keys.
fn names(b: &mut Brush, s: &Style, m: &Map, p: &TonusInk, lo: i32, buf: &mut String) {
    use std::fmt::Write as _;
    for note in lo..lo + LANES {
        let pc = note.rem_euclid(12) as usize;
        let top = lane_top(lo, note);
        buf.clear();
        let _ = write!(
            buf,
            "{}{}",
            crate::note_names::class(note),
            note.div_euclid(12) - 1
        );
        let ink = if is_black(pc) {
            p.key_black_ink
        } else {
            p.paper_ink
        };
        // The Cs stronger: the octaves at a glance.
        let words = if pc == 0 {
            mono_semi(11.5, ink)
        } else {
            super::super::board::Words::new(11.5, ink).mono()
        };
        words.put(
            b,
            s,
            m,
            (CHART.0 + 8.0, top + lane_h() * 0.5 + 4.2),
            KEYS_W - 26.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
    }
}

/// Sung and out over the last three seconds; an arrow at the edge for a voice now out of
/// the lanes in view. Returns the columns drawn and the voiced ones.
fn traces(
    b: &mut Brush,
    m: &Map,
    p: &TonusInk,
    face: &mut Face,
    lo: i32,
    dt: f32,
) -> (usize, usize) {
    let k = m.k;
    let (top, bottom) = (CHART.1, CHART.1 + CHART.3);
    let n = face.cols.len();
    let mut pts = std::mem::take(&mut face.pts);
    let mut drawn = 0;
    let mut voiced = 0;
    for (output, color, w) in [(false, p.sung_ink, 1.6), (true, p.out_ink, 2.4)] {
        pts.clear();
        for (i, c) in face.cols.iter().enumerate() {
            let t = -((n - 1 - i) as f32) * dt;
            if t < -SPAN_S {
                continue;
            }
            if !output {
                drawn += 1;
                voiced += usize::from(c.input > 0.0);
            }
            let v = if output { c.output } else { c.input };
            let y = pitch_y(lo, v);
            if v <= 0.0 || y < top || y > bottom {
                stroke(b, &mut pts, w * k, color);
                continue;
            }
            pts.push(m.p(time_x(t), y));
        }
        stroke(b, &mut pts, w * k, color);
        // Out of the lanes now: an arrow at that edge, pointing where it went.
        if let Some(c) = face.cols.back() {
            let v = if output { c.output } else { c.input };
            let y = pitch_y(lo, v);
            if v > 0.0 && (y < top || y > bottom) {
                let (edge, dir) = if y < top { (top, 1.0) } else { (bottom, -1.0) };
                let tip = (
                    RIGHT - 22.0 - if output { 0.0 } else { 12.0 },
                    edge + dir * 2.0,
                );
                let base = edge + dir * 9.0;
                b.polygon(
                    &[
                        m.p(tip.0, tip.1),
                        m.p(tip.0 + 5.0, base),
                        m.p(tip.0 - 5.0, base),
                    ],
                    color,
                );
            }
        }
    }
    face.pts = pts;
    (drawn, voiced)
}

/// Under the chart: the lanes' legend under the key column, the time under the paper.
#[allow(clippy::too_many_arguments)]
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &TonusInk, editable: bool) {
    let k = m.k;
    let y = CHART.1 + CHART.3 + 34.0;
    let mut lx = CHART.0;
    let items: &[(usize, &str)] = if editable {
        &[
            (0, "face.tonus.target"),
            (1, "face.tonus.removed"),
            (2, "face.tonus.alone"),
        ]
    } else {
        &[(0, "face.tonus.held")]
    };
    let words = sans(11.5, p.label, Weight::Regular);
    for (kind, key) in items {
        let c = m.p(lx + 4.0, y - 4.0);
        match kind {
            0 => b.dot(c, 3.6 * k, p.acc_t),
            1 => {
                b.segment(
                    m.p(lx + 1.0, y - 7.0),
                    m.p(lx + 7.0, y - 1.0),
                    1.5 * k,
                    p.label,
                    false,
                );
                b.segment(
                    m.p(lx + 1.0, y - 1.0),
                    m.p(lx + 7.0, y - 7.0),
                    1.5 * k,
                    p.label,
                    false,
                );
            }
            _ => b.circle_stroke(c, 3.6 * k, 1.4 * k, p.label),
        }
        let tw = text_w(b, s, m, &words, Src::Key(key));
        words.put(
            b,
            s,
            m,
            (lx + 14.0, y),
            tw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 14.0 + tw + 20.0;
    }
    let time = mono(11.0, p.dim);
    for (t, word) in [(-2.0f32, "\u{2212}2 s"), (-1.0, "\u{2212}1 s")] {
        time.put(
            b,
            s,
            m,
            (time_x(t), y),
            60.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    time.put(
        b,
        s,
        m,
        (time_x(0.0), y),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.tonus.now"),
    );
}

/// The chart, whole: its column's gestures first, then the paper, the voice, the note now
/// marked at the paper's edge and pointed into the booth's window, the legend and the time.
#[allow(clippy::too_many_arguments)]
pub(super) fn chart_ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    ss: &TonusSettings,
    classes: (u16, u16),
    face: &mut Face,
    dt: f32,
    now: f64,
) {
    let editable = ss.source == Source::Scale;
    let lo = follow(face, now);
    let lo = column_ui(host, ui, s, m, ss, face, lo, now);
    let hover = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|_| editable)
        .and_then(|q| {
            face.hits
                .keys
                .iter()
                .find(|(_, r)| r.contains(q))
                .map(|(n, _)| *n)
        });
    let plot = m.r(x0(), CHART.1, CHART.2 - KEYS_W, CHART.3);
    face.hits.plot = plot;
    if ui.rect_contains_pointer(plot) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.tonus.chart"),
            frame::tr("face.tonus.chart_tip"),
            Caps::NONE,
        );
    }
    let mut buf = std::mem::take(&mut face.buf_tip);
    with_brush(ui.painter(), |b| {
        paper(b, m, p, lo, classes, editable, hover);
        names(b, s, m, p, lo, &mut buf);
        let (drawn, voiced) = traces(b, m, p, face, lo, dt);
        face.now.columns = drawn;
        face.now.voiced = voiced;
        // The note now (the target the voice is pulled to): its lane marked at the edge, an
        // arrow from it into the tuner.
        if let Some(r) = face.reading.filter(|r| !r.left_alone) {
            if (lo..lo + LANES).contains(&r.note) {
                let top = lane_top(lo, r.note);
                let yb = top + lane_h() * 0.5;
                b.rect(m.r(RIGHT - 6.0, top, 6.0, lane_h()), Fill::Solid(p.out_ink));
                b.polygon(
                    &[
                        m.p(RIGHT + 5.0, yb - 5.0),
                        m.p(RIGHT + 12.0, yb),
                        m.p(RIGHT + 5.0, yb + 5.0),
                    ],
                    p.acc_t,
                );
            }
        }
        legend(b, s, m, p, editable);
    });
    face.buf_tip = buf;
    face.now.lanes = (lo, LANES);
    face.now.held_back = face.dropped;
}
