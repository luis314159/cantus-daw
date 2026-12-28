//! Impetus's glass: one bezel, two windows — a strike through the unit's law and the last
//! three seconds — on one level scale and one gain scale, whose lines run through both.
//! Places and strokes are the board's (`tools/design/r51polish/impetus.py`), in points of its
//! 1000 × 640 window.

use super::hit::{Hit, Reel, POINTS, SPAN_MS};
use super::{Knobs, Lines, Now};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::ImpetusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use crate::views::fx::board::{Map, Words};
use crate::views::fx::board_parts as parts;
use cantus_dsp::impetus::ImpetusSettings;
use cantus_dsp::math::db_to_gain;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;
use std::ops::Range;

/// The bezel, and the two windows in it: x and width, their top and height.
const BEZEL: (f32, f32, f32, f32) = (16.0, 40.0, 780.0, 264.0);
const HIT: (f32, f32) = (23.0, 458.0);
const LIVE: (f32, f32) = (487.0, 302.0);
const PANE: (f32, f32) = (47.0, 250.0);
/// The plots' ends; the strike starts a little in.
const HIT_X: (f32, f32) = (71.0, 469.0);
pub(super) const START: f32 = 85.0;
const LIVE_X: (f32, f32) = (499.0, 777.0);
/// The rows: the headings' baseline; the level from its top to its zero; the baseline of the
/// names between the two pictures; the gain's zero and what it takes each side; the time's
/// baseline.
const HEAD: f32 = 66.0;
pub(super) const TOP: f32 = 80.0;
pub(super) const BASE: f32 = 200.0;
const NAMES: f32 = 217.0;
const MID: f32 = 250.0;
const HALF: f32 = 24.0;
const TIME: f32 = 292.0;

/// The test hit's window, and the live one, on screen.
pub(super) fn hit_rect(m: &Map) -> Rect {
    m.r(HIT.0, PANE.0, HIT.1, PANE.1)
}

pub(super) fn live_rect(m: &Map) -> Rect {
    m.r(LIVE.0, PANE.0, LIVE.1, PANE.1)
}

/// The scales both windows share.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Scale {
    /// The level at the top, linear.
    pub full: f32,
    /// The gain at the rows' ends, dB.
    pub range: f32,
}

impl Scale {
    /// What holds every peak and every gain drawn in either window.
    pub fn of(hit: &Hit, reel: &Reel, columns: usize) -> Scale {
        let (peak, reach) = reel.most(columns);
        let reach = reach.max(hit.reach());
        Scale {
            full: 1.06 * peak.max(hit.peak()).max(1.0),
            range: [6.0, 12.0, 18.0]
                .into_iter()
                .find(|v| *v >= reach - 1e-3)
                .unwrap_or(24.0),
        }
    }

    /// A level's height on the board: a square root, so a tail is seen under a strike.
    pub fn level(&self, v: f32) -> f32 {
        BASE - (BASE - TOP) * (v / self.full).clamp(0.0, 1.0).sqrt()
    }

    /// A gain's height on the board.
    pub fn gain(&self, db: f32) -> f32 {
        MID - HALF * (db / self.range).clamp(-1.0, 1.0)
    }

    /// The level's lines in dB, the ones that matter most first, none closer to another than
    /// a word needs; how many there are.
    pub fn rows(&self) -> ([i32; 7], usize) {
        let mut rows = [0; 7];
        let mut n = 0;
        let y = |db: i32| self.level(db_to_gain(db as f32));
        for db in [0, 24, 12, 6, -12, -24, -6] {
            let at = y(db);
            let clear = rows[..n].iter().all(|e| (at - y(*e)).abs() > 11.0);
            let crowded = db == 6 && rows[..n].contains(&12);
            if at > TOP + 3.0 && BASE - at > 9.0 && clear && !crowded {
                rows[n] = db;
                n += 1;
            }
        }
        (rows, n)
    }
}

/// Where a time after the strike stands on its axis, ms: the axis opens at the start.
pub(super) fn x_of(ms: f32) -> f32 {
    START + (HIT_X.1 - START) * (ms / SPAN_MS).clamp(0.0, 1.0).sqrt()
}

/// Lime adds, violet takes away, whichever knob does it.
pub(super) fn more_less(p: &ImpetusInk, v: f32) -> Color32 {
    if v >= 0.0 {
        p.lime
    } else {
        p.violet
    }
}

/// The glass's axis figures, and its smaller words.
fn axis(p: &ImpetusInk) -> Words {
    Words::new(11.0, p.g_dim).mono()
}

/// The whole glass with this frame's readings.
pub(super) fn glass(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    knobs: &mut Knobs,
) {
    let Knobs {
        now,
        reel,
        hit,
        span,
        lines,
        buf,
        ..
    } = knobs;
    let scale = Scale::of(hit, reel, *span);
    frame(b, m, p);
    axes(b, s, m, p, &scale, buf);
    tints(b, m, p, is);
    strike(b, m, p, hit, &scale, lines);
    seconds(b, m, p, reel.last(*span), *span, &scale, lines);
    // The gain's zero over both.
    let y = m.p(0.0, MID).y;
    for (x0, x1) in [HIT_X, LIVE_X] {
        b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, y, m.k, p.zero);
    }
    marks(b, s, m, p, is);
    hit_words(b, s, m, p, is, hit, buf);
    live_words(b, s, m, p, is.delta, now, buf);
    let light = Fill::V(with_alpha(p.white, 0.06), with_alpha(p.white, 0.0));
    for (x, w) in [HIT, LIVE] {
        b.rrect(m.r(x, PANE.0, w, 30.0), 4.0 * m.k, light);
    }
}

/// The bezel and the two panes set in it.
fn frame(b: &mut Brush, m: &Map, p: &ImpetusInk) {
    let k = m.k;
    let r = m.r(BEZEL.0, BEZEL.1, BEZEL.2, BEZEL.3);
    let shadow = Fill::Solid(with_alpha(p.black, 0.5));
    b.rrect_soft(r.translate(vec2(0.0, 2.0 * k)), 8.0 * k, shadow, 5.0 * k);
    let metal = [(0.0, p.bezel0), (0.5, p.bezel1), (1.0, p.bezel2)];
    b.rrect(r, 8.0 * k, Fill::Stops(&metal));
    b.rrect_stroke(r, 8.0 * k, k, p.black);
    b.rrect_stroke(r.shrink(0.8 * k), 7.4 * k, k, with_alpha(p.white, 0.08));
    let y = r.top() + 1.3 * k;
    let lip = with_alpha(p.white, 0.24);
    b.hline(r.left() + 8.0 * k, r.right() - 8.0 * k, y, k, lip);
    for (x, w) in [HIT, LIVE] {
        let pane = m.r(x, PANE.0, w, PANE.1);
        b.rrect(pane, 4.0 * k, Fill::V(p.glass_t, p.glass_b));
        b.rrect_stroke(pane.shrink(0.5 * k), 3.5 * k, k, p.black);
    }
}

/// The lines both plots share and what they stand for, and the two times.
fn axes(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, scale: &Scale, buf: &mut String) {
    let k = m.k;
    let (rows, n) = scale.rows();
    let y = |v: f32| m.p(0.0, v).y;
    let level = |db: i32| scale.level(db_to_gain(db as f32));
    for (x0, x1) in [HIT_X, LIVE_X] {
        let (left, right) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
        for db in &rows[..n] {
            b.hline(left, right, y(level(*db)), k, p.grid);
        }
        b.hline(left, right, y(BASE), k, mix(p.grid, p.white, 0.16));
        for end in [MID - HALF, MID + HALF] {
            let line = [pos2(left, y(end)), pos2(right, y(end))];
            b.dashed(&line, k, p.grid, 2.0 * k, 3.0 * k);
        }
    }
    let x = HIT_X.0 - 8.0;
    let mut figure = |b: &mut Brush, db: i32, at: f32| {
        buf.clear();
        let _ = match db {
            0 => write!(buf, "0"),
            1.. => write!(buf, "+{db}"),
            _ => write!(buf, "\u{2212}{}", -db),
        };
        let word = Src::Str(buf);
        axis(p).put(b, s, m, (x, at + 4.0), 34.0, Align2::RIGHT_CENTER, word);
    };
    for db in &rows[..n] {
        figure(b, *db, level(*db));
    }
    let range = scale.range as i32;
    for (db, at) in [(range, MID - HALF), (0, MID), (-range, MID + HALF)] {
        figure(b, db, at);
    }
    let name = parts::caps(11.0, p.g_dim, 0.04);
    let word = Src::Key("face.impetus.gain_short");
    name.put(b, s, m, (x, NAMES), 38.0, Align2::RIGHT_CENTER, word);
    // The strike's time, and the seconds'.
    let tick = |b: &mut Brush, x: f32| {
        b.vline(m.p(x, 0.0).x, y(TIME - 14.0), y(TIME - 11.0), k, p.g_dim);
    };
    for (ms, word) in [
        (0.0, "0"),
        (10.0, "10"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (400.0, "400\u{a0}ms"),
    ] {
        let x = x_of(ms);
        tick(b, x);
        let align = if ms < SPAN_MS {
            Align2::CENTER_CENTER
        } else {
            Align2::RIGHT_CENTER
        };
        axis(p).put(b, s, m, (x, TIME), 60.0, align, Src::Str(word));
    }
    for (i, (word, align)) in [
        (Src::Str("\u{2212}3\u{a0}s"), Align2::LEFT_CENTER),
        (Src::Str("\u{2212}2\u{a0}s"), Align2::CENTER_CENTER),
        (Src::Str("\u{2212}1\u{a0}s"), Align2::CENTER_CENTER),
        (Src::Key("face.impetus.now"), Align2::RIGHT_CENTER),
    ]
    .into_iter()
    .enumerate()
    {
        let x = LIVE_X.0 + (LIVE_X.1 - LIVE_X.0) * i as f32 / 3.0;
        tick(b, x);
        axis(p).put(b, s, m, (x, TIME), 60.0, align, word);
    }
}

/// The two times on the strike: their parameters' names, the times (ms), and the amounts of
/// the knobs they belong to.
fn times(is: &ImpetusSettings) -> [(&'static str, f32, f32); 2] {
    [
        ("fx.impetus.speed", is.speed_ms, is.attack),
        ("fx.impetus.length", is.length_ms, is.sustain),
    ]
}

/// A faint tint from the strike to each time's mark, under the picture.
fn tints(b: &mut Brush, m: &Map, p: &ImpetusInk, is: &ImpetusSettings) {
    for (_, ms, amount) in times(is) {
        let ink = more_less(p, amount);
        let (from, to) = (m.p(START, TOP - 6.0), m.p(x_of(ms), BASE));
        b.grid(2, 2, |i, j| {
            let at = pos2([from.x, to.x][i], [from.y, to.y][j]);
            (at, with_alpha(ink, [0.0, 0.075][i]))
        });
    }
}

/// Speed's and Length's marks where their times stand, each in the colour of what its knob
/// does now, and their names between the two pictures.
pub(super) fn marks(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, is: &ImpetusSettings) {
    let k = m.k;
    let mut end = f32::MIN;
    for (key, ms, amount) in times(is) {
        let ink = more_less(p, amount);
        let x = x_of(ms);
        let line = [m.p(x, TOP - 2.0), m.p(x, BASE)];
        let faint = with_alpha(ink, 0.75);
        b.dashed(&line, 1.2 * k, faint, 3.0 * k, 3.0 * k);
        let arrow = [
            m.p(x - 4.5, BASE + 8.0),
            m.p(x + 4.5, BASE + 8.0),
            m.p(x, BASE + 1.0),
        ];
        b.polygon(&arrow, ink);
        let name = parts::caps(11.0, ink, 0.06);
        let wide = parts::width(b, s, m, &name, Src::Key(key));
        let mut at = if x + 9.0 + wide > HIT_X.1 {
            x - 9.0 - wide
        } else {
            x + 9.0
        };
        if at < end + 12.0 {
            at = (x + 9.0).max(end + 12.0);
        }
        let to = (at, NAMES);
        name.put(b, s, m, to, wide + 6.0, Align2::LEFT_CENTER, Src::Key(key));
        end = at + wide;
    }
}

/// The area between two lines, lit from its highest point to its lowest.
fn lit(
    b: &mut Brush,
    n: usize,
    pair: impl Fn(usize) -> (Pos2, Pos2),
    color: Color32,
    (top, foot): (f32, f32),
) {
    let (mut high, mut low) = (f32::MAX, f32::MIN);
    for i in 0..n {
        let (u, d) = pair(i);
        high = high.min(u.y.min(d.y));
        low = low.max(u.y.max(d.y));
    }
    let tall = low - high;
    if n < 2 || tall < 0.01 {
        return;
    }
    b.grid(n, 2, |i, j| {
        let (u, d) = pair(i);
        let at = if j == 0 { u } else { d };
        let t = (at.y - high) / tall;
        (at, with_alpha(color, top + (foot - top) * t))
    });
}

/// The `n` points in runs of what was `added` and what was taken, each to the point where
/// the next begins.
pub(super) fn changes(
    n: usize,
    added: impl Fn(usize) -> bool,
    mut draw: impl FnMut(Range<usize>, bool),
) {
    let mut from = 0;
    for i in 1..n {
        if added(i) != added(from) {
            draw(from..i + 1, added(from));
            from = i;
        }
    }
    if from < n {
        draw(from..n, added(from));
    }
}

/// A level in and out over its zero: the input's body, what is put over it in lime and what
/// is taken from it in violet, the input's edge and the output's line.
fn shaped(b: &mut Brush, m: &Map, p: &ImpetusInk, input: &[Pos2], output: &[Pos2]) {
    let k = m.k;
    let n = input.len().min(output.len());
    if n < 2 {
        return;
    }
    let base = m.p(0.0, BASE).y;
    // What is left of the input under both lines.
    let left = |i: usize| pos2(input[i].x, input[i].y.max(output[i].y));
    let body = |i: usize| (left(i), pos2(input[i].x, base));
    lit(b, n, body, p.body, (0.70, 0.24));
    let added = |i: usize| output[i].y <= input[i].y;
    changes(n, added, |r, more| {
        let (ink, light) = if more {
            (p.lime, (0.85, 0.38))
        } else {
            (p.violet, (0.62, 0.42))
        };
        let pair = |i: usize| (input[r.start + i], output[r.start + i]);
        lit(b, r.len(), pair, ink, light);
    });
    b.polyline(&input[..n], 1.1 * k, with_alpha(p.in_line, 0.8));
    parts::bloom_line(b, &output[..n], 3.0, p.lime, p.glow, k);
    b.polyline(&output[..n], 1.9 * k, p.lime);
}

/// The gain from its zero: lime up, violet down.
pub(super) fn gains(b: &mut Brush, m: &Map, p: &ImpetusInk, up: &[Pos2], down: &[Pos2]) {
    let zero = m.p(0.0, MID).y;
    let lift = |i: usize| (up[i], pos2(up[i].x, zero));
    lit(b, up.len(), lift, p.lime, (0.95, 0.55));
    let cut = |i: usize| (pos2(down[i].x, zero), down[i]);
    lit(b, down.len(), cut, p.violet, (0.55, 0.95));
}

/// The strike in and out, and the gain the unit gives it.
fn strike(b: &mut Brush, m: &Map, p: &ImpetusInk, hit: &Hit, scale: &Scale, l: &mut Lines) {
    clear(l);
    // Silence before it.
    for x in [HIT_X.0, START - 0.01] {
        l.input.push(m.p(x, BASE));
        l.output.push(m.p(x, BASE));
    }
    for i in 0..POINTS {
        let x = START + (HIT_X.1 - START) * i as f32 / (POINTS - 1) as f32;
        l.input.push(m.p(x, scale.level(hit.level[i])));
        l.output.push(m.p(x, scale.level(hit.shaped[i])));
        l.up.push(m.p(x, scale.gain(hit.gain[i].max(0.0))));
        l.down.push(m.p(x, scale.gain(hit.gain[i].min(0.0))));
    }
    shaped(b, m, p, &l.input, &l.output);
    gains(b, m, p, &l.up, &l.down);
}

/// The last three seconds, a point a column: the input's peak, the output's as it was
/// measured, and the gain's highest and lowest.
fn seconds(
    b: &mut Brush,
    m: &Map,
    p: &ImpetusInk,
    columns: impl Iterator<Item = super::hit::Column>,
    n: usize,
    scale: &Scale,
    l: &mut Lines,
) {
    clear(l);
    let step = (LIVE_X.1 - LIVE_X.0) / (n.max(2) - 1) as f32;
    for (i, [input, most, least, output]) in columns.enumerate() {
        let x = LIVE_X.0 + i as f32 * step;
        l.input.push(m.p(x, scale.level(input)));
        l.output.push(m.p(x, scale.level(output)));
        l.up.push(m.p(x, scale.gain(most.max(0.0))));
        l.down.push(m.p(x, scale.gain(least.min(0.0))));
    }
    shaped(b, m, p, &l.input, &l.output);
    gains(b, m, p, &l.up, &l.down);
}

fn clear(l: &mut Lines) {
    for v in [&mut l.input, &mut l.output, &mut l.up, &mut l.down] {
        v.clear();
    }
}

/// The hit's heading and legend, and what each knob does to it in decibels, where it does it.
fn hit_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    hit: &Hit,
    buf: &mut String,
) {
    let k = m.k;
    let title = parts::caps(11.5, p.g_dim, 0.10);
    let word = Src::Key("face.impetus.test_hit");
    let at = (HIT.0 + 12.0, HEAD);
    title.put(b, s, m, at, 180.0, Align2::LEFT_CENTER, word);
    let words = Words::new(11.5, p.legend).weight(Weight::Medium);
    let mut x = HIT_X.1;
    for (i, key) in ["face.impetus.change", "face.impetus.out", "face.impetus.in"]
        .into_iter()
        .enumerate()
    {
        let wide = parts::width(b, s, m, &words, Src::Key(key));
        x -= wide;
        let at = (x, HEAD);
        words.put(b, s, m, at, wide + 6.0, Align2::LEFT_CENTER, Src::Key(key));
        x -= 20.0;
        let r = m.r(x, HEAD - 9.0, 13.0, 9.5);
        match i {
            0 => {
                b.polygon(&[r.left_top(), r.right_top(), r.left_bottom()], p.lime);
                let rest = [r.right_top(), r.right_bottom(), r.left_bottom()];
                b.polygon(&rest, p.violet);
            }
            1 => {
                let (a, z) = (m.p(x, HEAD - 4.0), m.p(x + 14.0, HEAD - 4.0));
                b.segment(a, z, 2.2 * k, p.lime, true);
            }
            _ => {
                b.rrect(r, k, Fill::Solid(with_alpha(p.body, 0.6)));
                b.hline(r.left(), r.right(), r.top(), 1.2 * k, p.in_line);
            }
        }
        x -= 14.0;
    }
    if is.attack == 0.0 && is.sustain == 0.0 {
        let words = Words::new(11.0, p.g_dim).weight(Weight::Medium);
        let at = ((HIT_X.0 + HIT_X.1) * 0.5, MID - 9.0);
        let wide = HIT_X.1 - HIT_X.0;
        let word = Src::Key("impetus.idle");
        words.put(b, s, m, at, wide, Align2::CENTER_CENTER, word);
        return;
    }
    for (key, amount, db, right) in [
        ("fx.impetus.attack", is.attack, hit.rise, false),
        ("fx.impetus.sustain", is.sustain, hit.tail, true),
    ] {
        if amount.abs() <= 0.005 {
            continue;
        }
        // On the free side of the zero line.
        let y = if db >= 0.0 { MID + 17.0 } else { MID - 9.0 };
        let name = parts::caps(11.0, more_less(p, db), 0.06);
        let value = Words::new(11.5, p.g_ink).mono_strong();
        buf.clear();
        signed(db, buf);
        buf.push_str("\u{a0}dB");
        let wide = parts::width(b, s, m, &name, Src::Key(key)) + 7.0;
        let figures = parts::width(b, s, m, &value, Src::Str(buf));
        let x = if right {
            HIT_X.1 - wide - figures
        } else {
            START + 8.0
        };
        name.put(b, s, m, (x, y), wide, Align2::LEFT_CENTER, Src::Key(key));
        let at = (x + wide, y);
        value.put(
            b,
            s,
            m,
            at,
            figures + 6.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
    }
}

/// The live window's heading, the gain now, and — Δ on — what is heard (ADR 0195).
fn live_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    delta: bool,
    now: &Now,
    buf: &mut String,
) {
    let title = parts::caps(11.5, p.g_dim, 0.10);
    let at = (LIVE_X.0, HEAD);
    let word = Src::Key("face.impetus.live");
    title.put(b, s, m, at, 190.0, Align2::LEFT_CENTER, word);
    if delta {
        let at = (LIVE.0 + LIVE.1 - 8.0, HEAD);
        let key = "face.impetus.delta_badge";
        parts::delta_tag(b, s, m, at, p.badge, p.lime, p.badge_ink, key);
    }
    let words = Words::new(11.0, p.g_dim).weight(Weight::Medium);
    let at = (LIVE_X.0, NAMES);
    let word = Src::Key("face.impetus.most_least");
    words.put(b, s, m, at, 150.0, Align2::LEFT_CENTER, word);
    let value = Words::new(11.5, p.g_ink).mono_strong();
    buf.clear();
    say_now(now, buf);
    let at = (LIVE_X.1, NAMES);
    value.put(b, s, m, at, 140.0, Align2::RIGHT_CENTER, Src::Str(buf));
}

/// The gain now, the most and the least: "+14.4 / −5.0 dB". Its spaces do not break, as in
/// every figure of the glass: the kit sets what follows a number's space as its unit, in
/// another face, and the board sets the whole in the mono one.
pub(super) fn say_now(now: &Now, buf: &mut String) {
    signed(now.most, buf);
    buf.push_str("\u{a0}/\u{a0}");
    signed(-now.least, buf);
    buf.push_str("\u{a0}dB");
}

/// A gain with its sign, to a tenth; nothing has none.
fn signed(v: f32, buf: &mut String) {
    let _ = if v.abs() < 0.05 {
        write!(buf, "0.0")
    } else if v > 0.0 {
        write!(buf, "+{v:.1}")
    } else {
        write!(buf, "\u{2212}{:.1}", -v)
    };
}
