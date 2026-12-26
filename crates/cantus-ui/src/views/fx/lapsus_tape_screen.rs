//! The tape's screen (round 51, «La cinta»): one vacuum-fluorescent screen read top to bottom
//! as the sound travels. The song as it comes (IN: the cycle's input the unit keeps, column by
//! column), the slip — from every 32nd you hear a line up to the moment of the song it is read
//! from, straight where it is read as it comes, slanted (and as bright as it is loud) where it
//! is read late — and what you hear (OUT: the input read through the time curve and faded by
//! the level, the unit's own law: read `delay` behind, silence before the cycle began). Under
//! them the two curves you edit — the time lane, how far behind it reads (now at the top, a
//! time cycle back at the foot), and the level lane — and the playhead with the slip's speed
//! through all of it.

use super::super::board::Map;
use super::super::frame;
use super::super::host::FxHost;
use super::grid::{self, Shown, COLS};
use super::tape::{name_of, Hits, Now};
use super::tape_parts::{self as tp, WHITE};
use super::{edit, Playing, State, GRIDS, LEN_KEYS};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LapsusInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::lapsus::Lane;
use cantus_dsp::lapsus::t;
use cantus_dsp::modfx_clock::tel;
use cantus_engine::fx::fluctus::shape_at;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The screen on the board, and its columns: the rows' names from `LX`, the span from `X0` to
/// `X1`.
/// (10 shorter than the board's 466: the deck's plates start 10 higher.)
const SCREEN: (f32, f32, f32, f32) = (426.0, 80.0, 730.0, 456.0);
/// The rows' names 6 in from the screen's edge (the board's 12): «1 compás» and its kin keep
/// clear of the span's start at larger text sizes; the span from 520 (the board's 502) so
/// «2 COMPASES», the longest, fits its column whole.
const LX: f32 = 432.0;
const X0: f32 = 520.0;
/// The time lane's foot named in the column: the cycle's length back from now, the halves
/// and quarters as their own figures (the column's room; the length keys say the same).
const BACK_KEYS: [&str; 5] = [
    "face.lapsus.back.0",
    "face.lapsus.back.1",
    "face.lapsus.back.2",
    "face.lapsus.back.3",
    "face.lapsus.back.4",
];
const X1: f32 = 1142.0;
/// The ruler's baseline; the strips, the time lane and the level lane, top and foot.
const RY: f32 = 122.0;
const IN: (f32, f32) = (128.0, 190.0);
const OUT: (f32, f32) = (230.0, 292.0);
const TIME: (f32, f32) = (312.0, 414.0);
const LEVEL: (f32, f32) = (430.0, 520.0);
/// The slip's middle, where its words sit.
const YM: f32 = (IN.1 + OUT.0) * 0.5;

/// Board x of `u` (0 … 1) across the span.
fn x_of(u: f32) -> f32 {
    X0 + (X1 - X0) * u.clamp(0.0, 1.0)
}

/// `u` across the span as a phase of one turn of a cycle repeated `reps` times in it.
fn turn(u: f64, reps: usize) -> f64 {
    let r = reps.max(1) as f64;
    ((u * r) - (u * r).floor().min(r - 1.0)).min(0.999_999)
}

/// The curves and the input across the span, read as the unit reads them.
struct Law<'a> {
    sh: &'a Shown,
    peak: &'a [f32; COLS],
}

impl Law<'_> {
    /// How far behind it reads at `u`, in one time cycle (0 … 1).
    fn delay(&self, u: f32) -> f32 {
        let ut = turn(f64::from(u), self.sh.reps.0);
        self.sh.time.curve.at(ut, shape_at).clamp(0.0, 1.0) as f32
    }

    /// The level at `u` (0 … 1).
    fn level(&self, u: f32) -> f32 {
        let uv = turn(f64::from(u), self.sh.reps.1);
        self.sh.vol.curve.at(uv, shape_at).clamp(0.0, 1.0) as f32
    }

    /// Where in the span the sound heard at `u` is read from: `None` before its cycle began.
    fn source(&self, u: f32) -> Option<f32> {
        let reps = self.sh.reps.0.max(1) as f32;
        let d = self.delay(u);
        let ut = turn(f64::from(u), self.sh.reps.0) as f32;
        if ut - d >= -1e-5 {
            Some((u - d / reps).max(0.0))
        } else {
            None
        }
    }

    /// The song's envelope at `u` (0 … 1).
    fn song(&self, u: f32) -> f32 {
        let c = ((u.clamp(0.0, 1.0) * COLS as f32) as usize).min(COLS - 1);
        self.peak[c].clamp(0.0, 1.0).sqrt()
    }

    /// What is heard at `u`: the song where it is read from, at the level.
    fn heard(&self, u: f32) -> f32 {
        self.source(u)
            .map_or(0.0, |src| self.song(src) * self.level(u))
    }
}

/// The screen with its hands: the two lanes edited as before (`lapsus_edit`), the strips'
/// help; then everything drawn as it now is.
#[allow(clippy::too_many_arguments)]
pub(super) fn screen(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    tl: &[f32; 64],
    playing: Playing,
    hits: &mut Hits,
) {
    let sh = Shown::of(host, playing);
    let tempo = if tl[tel::TEMPO] > 0.0 {
        tl[tel::TEMPO]
    } else {
        120.0
    };
    let (sx, sy, sw, shh) = SCREEN;
    hits.screen = m.r(sx, sy, sw, shh);
    hits.strip_in = m.r(X0, IN.0, X1 - X0, IN.1 - IN.0);
    hits.strip_out = m.r(X0, OUT.0, X1 - X0, OUT.1 - OUT.0);
    hits.time = Rect::from_min_max(m.p(X0, TIME.0), m.p(X1, TIME.1));
    hits.level = Rect::from_min_max(m.p(X0, LEVEL.0), m.p(X1, LEVEL.1));
    if grid::live(tl) {
        let span =
            (f64::from(sh.beats) * 60.0 / f64::from(tempo) * f64::from(host.sample_rate())) as f32;
        st.wave.feed(host.pairs(), grid::span_phase(tl, &sh), span);
    }
    let mut on_lanes = false;
    for (lane, rect, reps, beats) in [
        (Lane::Time, hits.time, sh.reps.0, sh.time.beats),
        (Lane::Vol, hits.level, sh.reps.1, sh.vol.beats),
    ] {
        // A handle on a lane's edge is taken from either side of it.
        let reach = rect.expand2(vec2(0.0, 6.0 * m.k));
        let resp = ui.interact(
            reach,
            ui.id().with(("tape-lane", lane as u8)),
            Sense::click_and_drag(),
        );
        on_lanes |= resp.hovered();
        let place = edit::Place {
            lane,
            rect,
            reps,
            beats,
        };
        edit::lane(host, st, ui, &resp, place, playing.of(lane), m.k);
    }
    let both = hits.strip_in.union(hits.strip_out);
    let resp = ui.interact(both, ui.id().with("tape-strips"), Sense::hover());
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.lapsus.strips"),
            frame::tr("face.lapsus.strips_how"),
            Caps::NONE,
        );
    }
    if on_lanes {
        hint::set_text(
            ui.ctx(),
            frame::tr("lapsus.timeline_tip"),
            frame::tr("lapsus.timeline_how"),
            Caps::NONE,
        );
    }
    // What is drawn is what is now set (an edit above may have moved it).
    let sh = Shown::of(host, playing);
    let spec = host.spec();
    let step = GRIDS[st.grid.min(GRIDS.len() - 1)].1 as f32;
    let law = Law {
        sh: &sh,
        peak: &st.wave.peak,
    };
    let mut now = Now::default();
    let buf = &mut st.tape.buf;
    let clip = hits.screen.expand(4.0 * m.k);
    with_brush(&ui.painter_at(clip), |b| {
        tp::vfd(b, m, p, SCREEN);
        head(b, s, m, p, spec, playing, tempo, buf);
        beat_lines(b, s, m, p, sh.beats, step, buf);
        rows(b, s, m, p, spec, playing);
        strips(b, m, p, &law, &mut now);
        slip(b, s, m, p, &law, sh.beats, &mut now);
        time_lane(b, s, m, p, &sh);
        level_lane(b, m, p, &sh);
        if grid::live(tl) {
            now.playhead = Some(playhead(b, s, m, p, tl, &sh, buf));
        } else if sh.time.is_through(cantus_dsp::lapsus::Lane::Time)
            && sh.vol.is_through(cantus_dsp::lapsus::Lane::Vol)
        {
            tp::sans(11.5, p.v_dim).put(
                b,
                s,
                m,
                ((X0 + X1) * 0.5, (TIME.0 + TIME.1) * 0.5 + 4.0),
                X1 - X0 - 40.0,
                Align2::CENTER_CENTER,
                Src::Key("lapsus.idle"),
            );
        }
    });
    st.tape.now = now;
}

/// The head: each bank's lane named in its colour with the pattern it plays and its length,
/// the tempo at the right.
#[allow(clippy::too_many_arguments)]
fn head(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    spec: &cantus_core::EffectSpec,
    playing: Playing,
    tempo: f32,
    buf: &mut String,
) {
    let (sx, sy, sw, _) = SCREEN;
    let base = sy + 23.0;
    let ctx = b.ctx().clone();
    buf.clear();
    let _ = write!(buf, "{tempo:.0} BPM");
    let bpm = tp::mono(12.0, p.v_dim);
    let bw = tp::text_w(&ctx, s, m, &bpm, Src::Str(buf.as_str()));
    bpm.put(
        b,
        s,
        m,
        (X1, base),
        bw + 4.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf.as_str()),
    );
    let level_x = sx + sw * 0.46;
    for (lane, key, x, end) in [
        (Lane::Time, "lapsus.lane.time", LX + 2.0, level_x - 14.0),
        (Lane::Vol, "lapsus.lane.level", level_x, X1 - bw - 14.0),
    ] {
        let (col, _, _) = super::tape::voices(p, lane);
        b.dot(m.p(x, sy + 19.0), 3.5 * m.k, col);
        let word = tp::caps(11.0, col, 0.08);
        let ww = tp::text_w(&ctx, s, m, &word, Src::Key(key));
        word.put(
            b,
            s,
            m,
            (x + 8.0, base),
            ww + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let slot = playing.of(lane);
        let len = cantus_core::fx::lapsus::pattern_of(spec.lapsus.as_deref(), lane, slot).len;
        buf.clear();
        let _ = write!(
            buf,
            "{} {} \u{b7} {}",
            slot + 1,
            name_of(spec, lane, slot),
            frame::tr(LEN_KEYS[(len as usize).min(LEN_KEYS.len() - 1)])
        );
        let at = x + 8.0 + ww + 10.0;
        tp::sans(12.0, p.v_ink).put(
            b,
            s,
            m,
            (at, base),
            (end - at).max(20.0),
            Align2::LEFT_CENTER,
            Src::Str(buf.as_str()),
        );
    }
}

/// The beat lines down the whole screen (a step of the pencil's grid each, the beats
/// brighter) and the beats' numbers on the ruler.
#[allow(clippy::too_many_arguments)]
fn beat_lines(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    beats: f32,
    step: f32,
    buf: &mut String,
) {
    let width = X1 - X0;
    let mut steps = (beats / step.max(0.125)).round().max(1.0) as usize;
    // Never closer than 6 points: the grid thins to the beats.
    let floor = beats.round().max(1.0) as usize;
    while steps > floor && width / (steps as f32) < 6.0 {
        steps /= 2;
    }
    let px = b.px();
    for j in 0..=steps {
        let u = j as f32 / steps as f32;
        let at = u * beats;
        let beat = (at - at.round()).abs() < 1e-3;
        let (c, w) = if beat {
            (p.vgrid_hi, (1.0 * m.k).max(px))
        } else {
            (p.vgrid, (0.6 * m.k).max(px))
        };
        let x = b.snap_mid(m.p(x_of(u), 0.0).x);
        b.vline(x, m.p(0.0, IN.0).y, m.p(0.0, LEVEL.1).y, w, c);
    }
    // A number on every beat while they are 22 points apart, else on every bar's first.
    let n = beats.round().max(1.0) as usize;
    let every = if width / n as f32 >= 22.0 { 1 } else { 4 };
    let words = tp::mono(11.5, p.v_dim);
    for j in (0..n).step_by(every) {
        buf.clear();
        let _ = write!(buf, "{}", j + 1);
        words.put(
            b,
            s,
            m,
            (x_of(j as f32 / beats) + 4.0, RY),
            20.0,
            Align2::LEFT_CENTER,
            Src::Str(buf.as_str()),
        );
    }
}

/// The rows' names in the left column: IN, SLIP, OUT; now and a time cycle back; full and
/// silent.
fn rows(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    spec: &cantus_core::EffectSpec,
    playing: Playing,
) {
    let len =
        cantus_core::fx::lapsus::pattern_of(spec.lapsus.as_deref(), Lane::Time, playing.time).len;
    let back = BACK_KEYS[(len as usize).min(BACK_KEYS.len() - 1)];
    let room = X0 - LX - 2.0;
    let words = tp::caps(11.0, p.v_dim, 0.06);
    for (y, src) in [
        (IN.0 + 30.0, Src::Key("face.lapsus.in")),
        (OUT.0 + 30.0, Src::Key("face.lapsus.out")),
        // Each on the line it names: a capital's middle stands 3 over the words' centre.
        (TIME.0 + 3.0, Src::Key("lapsus.now")),
        (TIME.1 + 3.0, Src::Key(back)),
        (LEVEL.0 + 3.0, Src::Str("100\u{a0}%")),
        (LEVEL.1 + 3.0, Src::Str("0\u{a0}%")),
    ] {
        words.put(b, s, m, (LX, y), room, Align2::LEFT_CENTER, src);
    }
    tp::caps(11.0, p.amb, 0.06).put(
        b,
        s,
        m,
        (LX, YM + 4.0),
        room,
        Align2::LEFT_CENTER,
        Src::Key("face.lapsus.slip"),
    );
}

/// The two strips, each its envelope mirrored about its middle: the song as it comes, and what
/// is heard.
fn strips(b: &mut Brush, m: &Map, p: &LapsusInk, law: &Law<'_>, now: &mut Now) {
    const N: usize = 2 * COLS;
    let mut sums = [0.0f32; 2];
    for (row, (y0, y1), col) in [(0, IN, p.song), (1, OUT, p.heard)] {
        let mid = (y0 + y1) * 0.5;
        let half = (y1 - y0) * 0.5 - 2.0;
        let mut top = [Pos2::ZERO; N + 1];
        let mut bot = [Pos2::ZERO; N + 1];
        for (j, (up, down)) in top.iter_mut().zip(bot.iter_mut()).enumerate() {
            let u = j as f32 / N as f32;
            let e = if row == 0 { law.song(u) } else { law.heard(u) };
            sums[row] += e;
            *up = m.p(x_of(u), mid - half * e);
            *down = m.p(x_of(u), mid + half * e);
        }
        b.between(&top, &bot, with_alpha(col, 0.35));
        b.polyline(&top, m.k, with_alpha(col, 0.9));
        b.polyline(&bot, m.k, with_alpha(col, 0.9));
    }
    now.sum_in = sums[0];
    now.sum_out = sums[1];
}

/// How each join of the slip is drawn.
#[derive(Copy, Clone, PartialEq)]
enum Join {
    /// Before its cycle began: nothing is read.
    Silent,
    /// Read as it comes: straight down.
    Straight,
    /// Read late, from `src` (span), at `level`.
    Late { src: f32, level: f32 },
}

/// The slip: from every 32nd you hear (fewer when they would crowd) a line up to the moment of
/// the song it is read from — straight and dimmer where it is read as it comes, slanted where
/// it is read late, as bright as it is loud — and its two words where there is room: «Read as
/// it comes» over the first straight run, «Read late: the tape slows» just before the fan.
#[allow(clippy::too_many_arguments)]
fn slip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    law: &Law<'_>,
    beats: f32,
    now: &mut Now,
) {
    let width = X1 - X0;
    let mut n = (beats * 8.0).round().max(1.0) as usize;
    while n > 4 && width / (n as f32) < 7.0 {
        n /= 2;
    }
    let reps = law.sh.reps.0.max(1) as f32;
    let joins: Vec<(f32, Join)> = (0..=n)
        .map(|j| {
            let u = j as f32 / n as f32;
            let at = u.min(0.999_99);
            let d = law.delay(at);
            let join = match law.source(at) {
                None => Join::Silent,
                Some(_) if d / reps <= 1e-4 => Join::Straight,
                Some(src) => Join::Late {
                    src,
                    level: law.level(at),
                },
            };
            (u, join)
        })
        .collect();
    // The words, measured, and where they go.
    let ctx = b.ctx().clone();
    let as_w = tp::sans(11.5, p.v_dim);
    let late_w = tp::sans(11.5, p.amb_hi);
    let as_src = Src::Key("face.lapsus.as_it_comes");
    let late_src = Src::Key("face.lapsus.read_late");
    let w_as = tp::text_w(&ctx, s, m, &as_w, as_src);
    let w_late = tp::text_w(&ctx, s, m, &late_w, late_src);
    // The first straight run wide enough for «Read as it comes».
    let mut gaps: Vec<(f32, f32)> = Vec::new();
    let mut as_at = None;
    let mut run: Option<usize> = None;
    for j in 0..=joins.len() {
        let straight = joins
            .get(j)
            .is_some_and(|(_, join)| *join == Join::Straight);
        match (straight, run) {
            (true, None) => run = Some(j),
            (false, Some(a)) => {
                let (x0, x1) = (x_of(joins[a].0), x_of(joins[j - 1].0));
                if as_at.is_none() && x1 - x0 >= w_as + 16.0 {
                    as_at = Some(x0 + 8.0);
                }
                run = None;
            }
            _ => {}
        }
    }
    if let Some(x) = as_at {
        gaps.push((x - 4.0, x + w_as + 4.0));
    }
    // «Read late» right before the fan, in the straight run that leads to it; when the whole
    // span is read late, at its start on the screen's ground.
    let first_late = joins
        .iter()
        .position(|(_, j)| matches!(j, Join::Late { .. }));
    let mut late_at: Option<(f32, bool)> = None;
    if let Some(f) = first_late {
        let fan = x_of(joins[f].0);
        let start = fan - 12.0 - w_late;
        let clear = gaps.last().map_or(X0 + 4.0, |g| g.1 + 8.0);
        let lead_straight = joins[..f]
            .iter()
            .rev()
            .take_while(|(_, j)| *j == Join::Straight)
            .last()
            .map(|(u, _)| x_of(*u));
        if lead_straight.is_some_and(|x| x <= start - 4.0) && start >= clear {
            late_at = Some((start, false));
            gaps.push((start - 4.0, fan - 12.0 + 4.0));
        } else if as_at.is_none() {
            late_at = Some((X0 + 8.0, true));
        }
    }
    let k = m.k;
    let (y_top, y_bot) = (IN.1 + 2.0, OUT.0 - 2.0);
    for (u, join) in &joins {
        let x = x_of(*u);
        match *join {
            Join::Silent => {}
            Join::Straight => {
                now.straight += 1;
                let c = with_alpha(p.amb, 0.5);
                let sx = b.snap_mid(m.p(x, 0.0).x);
                if gaps.iter().any(|(a, z)| (*a..=*z).contains(&x)) {
                    // Parted round the word it passes.
                    b.vline(sx, m.p(0.0, y_top).y, m.p(0.0, YM - 11.0).y, 1.1 * k, c);
                    b.vline(sx, m.p(0.0, YM + 7.0).y, m.p(0.0, y_bot).y, 1.1 * k, c);
                } else {
                    b.vline(sx, m.p(0.0, y_top).y, m.p(0.0, y_bot).y, 1.1 * k, c);
                }
            }
            Join::Late { src, level } => {
                now.late += 1;
                b.segment(
                    m.p(x_of(src), y_top),
                    m.p(x, y_bot),
                    1.3 * k,
                    with_alpha(p.amb, 0.35 + 0.65 * level),
                    false,
                );
            }
        }
    }
    if let Some(x) = as_at {
        as_w.put(
            b,
            s,
            m,
            (x, YM + 4.0),
            w_as + 4.0,
            Align2::LEFT_CENTER,
            as_src,
        );
        now.words[0] = true;
    }
    if let Some((x, on_fan)) = late_at {
        if on_fan {
            // Over the fan: on the screen's own ground, so the lines do not cross the words.
            b.rrect(
                m.r(x - 4.0, YM - 9.0, w_late + 8.0, 17.0),
                3.0 * k,
                Fill::Solid(with_alpha(p.vfd, 0.9)),
            );
        }
        let room = (X1 - x).min(w_late + 4.0);
        late_w.put(b, s, m, (x, YM + 4.0), room, Align2::LEFT_CENTER, late_src);
        now.words[1] = true;
    }
}

/// The time lane: what lies before each turn of the cycle (under the stopped tape's dashed
/// diagonal) faintly lit and named once; a dashed line a beat behind at a quarter, a half and
/// three quarters of the cycle (the room you draw in); the curve with its fill from now and its
/// hollow square handles.
fn time_lane(b: &mut Brush, s: &Style, m: &Map, p: &LapsusInk, sh: &Shown) {
    let k = m.k;
    let reps = sh.reps.0.max(1);
    let ty = |v: f32| TIME.0 + (TIME.1 - TIME.0) * v.clamp(0.0, 1.0);
    for rep in 0..reps {
        let (u0, u1) = (rep as f32 / reps as f32, (rep + 1) as f32 / reps as f32);
        let a = m.p(x_of(u0), TIME.0);
        let c = m.p(x_of(u1), TIME.1);
        let d = m.p(x_of(u0), TIME.1);
        b.polygon(&[a, c, d], with_alpha(WHITE, 0.035));
    }
    for q in [0.25f32, 0.5, 0.75] {
        let y = b.snap_mid(m.p(0.0, ty(q)).y);
        b.dashed(
            &[pos2(m.p(X0, 0.0).x, y), pos2(m.p(X1, 0.0).x, y)],
            0.8 * k,
            p.vgrid_hi,
            2.0 * k,
            5.0 * k,
        );
    }
    for rep in 0..reps {
        let (u0, u1) = (rep as f32 / reps as f32, (rep + 1) as f32 / reps as f32);
        b.dashed(
            &[m.p(x_of(u0), TIME.0), m.p(x_of(u1), TIME.1)],
            k,
            p.vgrid_hi,
            4.0 * k,
            4.0 * k,
        );
    }
    tp::sans(11.0, p.v_dim).put(
        b,
        s,
        m,
        (X0 + 8.0, TIME.1 - 10.0),
        (X1 - X0) * 0.5,
        Align2::LEFT_CENTER,
        Src::Key("lapsus.before"),
    );
    const N: usize = 721;
    let mut pts = [Pos2::ZERO; N];
    for (j, q) in pts.iter_mut().enumerate() {
        let u = j as f64 / (N - 1) as f64;
        let v = sh.time.curve.at(turn(u, reps), shape_at) as f32;
        *q = m.p(x_of(u as f32), ty(v));
    }
    b.area(&pts, m.p(0.0, TIME.0).y, with_alpha(p.amb, 0.12));
    tp::trace(b, m, p, &pts, 1.8, p.amb);
    for rep in 0..reps {
        for q in sh.time.curve.points() {
            let u = (rep as f32 + q.x) / reps as f32;
            let r = b.snap_rect(Rect::from_center_size(
                m.p(x_of(u), ty(q.y)),
                vec2(8.0, 8.0) * k,
            ));
            b.rrect(r, k, Fill::Solid(p.vfd));
            b.rrect_stroke(r, k, 1.4 * k, p.amb_hi);
        }
    }
}

/// The level lane: the curve with its fill down to silence and its hollow round handles.
fn level_lane(b: &mut Brush, m: &Map, p: &LapsusInk, sh: &Shown) {
    let k = m.k;
    let reps = sh.reps.1.max(1);
    let ly = |v: f32| LEVEL.1 - (LEVEL.1 - LEVEL.0) * v.clamp(0.0, 1.0);
    const N: usize = 721;
    let mut pts = [Pos2::ZERO; N];
    for (j, q) in pts.iter_mut().enumerate() {
        let u = j as f64 / (N - 1) as f64;
        let v = sh.vol.curve.at(turn(u, reps), shape_at) as f32;
        *q = m.p(x_of(u as f32), ly(v));
    }
    b.area(&pts, m.p(0.0, LEVEL.1).y, with_alpha(p.icev, 0.14));
    tp::trace(b, m, p, &pts, 1.8, p.icev);
    for rep in 0..reps {
        for q in sh.vol.curve.points() {
            let u = (rep as f32 + q.x) / reps as f32;
            let c = m.p(x_of(u), ly(q.y));
            b.dot(c, 4.2 * k, p.vfd);
            b.circle_stroke(c, 4.2 * k, 1.4 * k, p.icev_hi);
        }
    }
}

/// The playhead through everything while the transport plays: its marker on the ruler, the
/// slip on the ruler back to where the song is read from, its rings on both curves, the
/// speed and how far behind beside it, the level now. Where it is across the span.
#[allow(clippy::too_many_arguments)]
fn playhead(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    tl: &[f32; 64],
    sh: &Shown,
    buf: &mut String,
) -> f32 {
    let k = m.k;
    let u = grid::span_phase(tl, sh).clamp(0.0, 1.0);
    let d = tl[t::DELAY].clamp(0.0, 1.0);
    let v = tl[t::LEVEL].clamp(0.0, 1.0);
    let hx = x_of(u);
    let sx = b.snap_mid(m.p(hx, 0.0).x);
    b.vline(
        sx,
        m.p(0.0, IN.0 - 2.0).y,
        m.p(0.0, LEVEL.1).y,
        b.px().max(k),
        with_alpha(p.v_ink, 0.85),
    );
    b.polygon(
        &[
            m.p(hx - 5.0, RY - 9.0),
            m.p(hx + 5.0, RY - 9.0),
            m.p(hx, RY - 2.0),
        ],
        p.amb,
    );
    let read = (u - d / sh.reps.0.max(1) as f32).max(0.0);
    if hx - x_of(read) > 0.5 {
        b.rrect(
            m.r(x_of(read), RY + 2.0, hx - x_of(read), 3.0),
            k,
            Fill::Solid(p.amb),
        );
    }
    let ty = TIME.0 + (TIME.1 - TIME.0) * d;
    let ly = LEVEL.1 - (LEVEL.1 - LEVEL.0) * v;
    b.circle_stroke(m.p(hx, ty), 5.0 * k, 1.6 * k, p.amb_hi);
    b.circle_stroke(m.p(hx, ly), 5.0 * k, 1.6 * k, p.icev_hi);
    // The speed and how far behind, in the reading room above the diagonal: left of the
    // playhead, or right of it when the left has no room.
    let ctx = b.ctx().clone();
    buf.clear();
    let speed = tl[t::SPEED];
    if speed < -0.005 {
        let _ = write!(buf, "\u{2212}{:.2}\u{d7}", -speed);
    } else {
        let _ = write!(buf, "{:.2}\u{d7}", speed.abs());
    }
    let _ = write!(
        buf,
        "  \u{2212}{:.2} {}",
        d * tl[t::BEATS],
        frame::tr("lapsus.beats")
    );
    let val = tp::mono(12.0, p.amb_hi);
    let lab = tp::caps(11.0, p.v_dim, 0.06);
    let vw = tp::text_w(&ctx, s, m, &val, Src::Str(buf.as_str()));
    let lw = tp::text_w(&ctx, s, m, &lab, Src::Key("lapsus.speed"));
    let base = TIME.0 + 44.0;
    if hx - 18.0 - vw - lw >= X0 + 8.0 {
        val.put(
            b,
            s,
            m,
            (hx - 10.0, base),
            vw + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf.as_str()),
        );
        lab.put(
            b,
            s,
            m,
            (hx - 18.0 - vw, base),
            lw + 4.0,
            Align2::RIGHT_CENTER,
            Src::Key("lapsus.speed"),
        );
    } else {
        lab.put(
            b,
            s,
            m,
            (hx + 10.0, base),
            lw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("lapsus.speed"),
        );
        val.put(
            b,
            s,
            m,
            (hx + 18.0 + lw, base),
            vw + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(buf.as_str()),
        );
    }
    buf.clear();
    let _ = write!(buf, "{:.0}\u{a0}%", v * 100.0);
    let pct = tp::mono(12.0, p.icev_hi);
    let pw = tp::text_w(&ctx, s, m, &pct, Src::Str(buf.as_str()));
    if hx + 10.0 + pw <= X1 {
        pct.put(
            b,
            s,
            m,
            (hx + 10.0, ly + 4.0),
            pw + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(buf.as_str()),
        );
    } else {
        pct.put(
            b,
            s,
            m,
            (hx - 10.0, ly + 4.0),
            pw + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf.as_str()),
        );
    }
    u
}
