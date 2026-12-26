//! The tape echo's screen (round 51): the covering, the phosphor tube's window, the rulers —
//! the song's beats over the lanes, the dB beside them, the seconds under the tape — and the
//! strip of what is heard.

use super::super::super::board::{Map, Words};
use super::super::super::frame;
use super::super::held;
use super::{
    height, whole, width, word, write_db, write_time, Fall, Geo, BOT, GLASS, MID, OXIDE1, RANGE_DB,
    STRIP, TOP, X0, X1,
};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::DelayInk;
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::delay::{sync, DelaySettings};
use egui::{pos2, vec2, Align2, Rect};
use std::fmt::Write as _;

/// The oxblood vinyl round the glass and the plate: its embossed grain, lit from above.
pub(super) fn covering(b: &mut Brush, body: Rect, p: &DelayInk) {
    b.rect(b.snap_rect(body), Fill::Solid(p.vinyl0));
    // The tile's shade is black: as deep as the board's own (a third on the dark covering, an
    // eighth on Paper's).
    let a = if p.light { 0.18 } else { 0.4 };
    textures::lay(b, body, Tile::TolexFine, p.vinyl1, a);
}

/// The phosphor tube's window: a nickel trim round a deep black bezel, the glass with rounded
/// corners, lit a little up and left of its middle.
pub(super) fn tube(b: &mut Brush, m: &Map, p: &DelayInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let ring = |by: f32| m.r(x - by, y - by, w + 2.0 * by, h + 2.0 * by);
    let trim = ring(8.0);
    b.rrect_soft(
        trim.translate(vec2(0.0, 2.5 * k)),
        m.s(12.0),
        Fill::Solid(with_alpha(p.black, 0.5)),
        6.0 * k,
    );
    b.rrect(
        trim,
        m.s(12.0),
        Fill::Stops(&[(0.0, p.trim0), (0.4, p.trim1), (1.0, p.trim2)]),
    );
    if p.light {
        // On Paper the rim's lit edge needs a line of its own.
        b.rrect_stroke(ring(8.5), m.s(12.5), k, p.trim_line);
    }
    b.rrect(ring(6.0), m.s(10.5), Fill::V(p.bezel0, p.bezel1));
    b.rrect(ring(1.0), m.s(8.0), Fill::Solid(p.black));
    let glass = ring(0.0);
    b.rrect(glass, m.s(7.5), Fill::Solid(p.screen));
    b.radial(
        glass.shrink(2.5 * k),
        m.p(x + 0.42 * w, y + 0.36 * h),
        vec2(0.72 * w, 0.72 * h) * k,
        &[(0.0, p.glass_hi), (1.0, p.screen)],
        16,
    );
}

/// The glass's one soft reflection, along its top.
pub(super) fn reflection(b: &mut Brush, m: &Map, p: &DelayInk) {
    let (x, y, w, _) = GLASS;
    b.rrect(
        m.r(x, y, w, 26.0),
        m.s(7.5),
        Fill::V(with_alpha(p.white, 0.075), with_alpha(p.white, 0.0)),
    );
}

/// The rulers: the song's beats over the lanes (bar.beat, the bars brighter), the dB beside
/// them with the lanes' names, the seconds under the tape.
#[allow(clippy::too_many_arguments)]
pub(super) fn rulers(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    (bpm, bar): (f64, f32),
    buf: &mut String,
) {
    let k = m.k;
    let mono = |c| Words::new(11.0, c).mono_strong();
    let name = Words::new(11.0, p.ph_dim).strong().caps(0.0);
    let beat = Src::Key("face.delay.beat");
    word(b, s, m, &name, (GLASS.0 + 8.0, 64.0), beat);
    // The beats at the song's tempo, every one while they stand 60 points apart.
    let beat_s = (60.0 / sync::tempo_or_default(bpm)) as f32;
    let per_bar = bar.round().max(1.0) as usize;
    let step = beat_step(per_bar, (X1 - X0) * beat_s / g.span);
    for i in (0..=(g.span / beat_s * (1.0 + 1e-5)) as usize).step_by(step) {
        let x = g.x(i as f32 * beat_s).round() + 0.5;
        let whole_bar = i.is_multiple_of(per_bar);
        let (line, tick, ink) = if whole_bar {
            (p.grid_hi, p.ph_dim, p.ph_ink)
        } else {
            (p.grid, p.grid_hi, p.ph_dim)
        };
        let at = b.snap_mid(m.p(x, 0.0).x);
        b.vline(at, m.p(0.0, TOP).y, m.p(0.0, BOT).y, k, line);
        b.vline(at, m.p(0.0, 70.0).y, m.p(0.0, 74.0).y, k, tick);
        buf.clear();
        let _ = write!(buf, "{}.{}", i / per_bar + 1, i % per_bar + 1);
        let c = Align2::CENTER_CENTER;
        mono(ink).put(b, s, m, (x, 64.0), 48.0, c, Src::Str(buf));
    }
    // The levels: 0, −20 and −40 dB either side of the middle line.
    let (l, r) = (m.p(X0, 0.0).x, m.p(X1, 0.0).x);
    let plain = Words::new(11.0, p.ph_dim).mono();
    let end = Align2::RIGHT_CENTER;
    for sign in [-1.0f32, 1.0] {
        for (db, text) in [(0.0f32, "0"), (-20.0, "\u{2212}20"), (-40.0, "\u{2212}40")] {
            let y = (MID + sign * height(db)).round() + 0.5;
            let line = b.snap_mid(m.p(0.0, y).y);
            if db == 0.0 {
                b.hline(l, r, line, k, p.grid);
            } else {
                b.dashed(&[pos2(l, line), pos2(r, line)], k, p.grid, 2.0 * k, 4.0 * k);
            }
            plain.put(b, s, m, (X0 - 9.0, y + 3.6), 30.0, end, Src::Str(text));
        }
    }
    let unit = Words::new(11.0, p.ph_dim).weight(Weight::Medium);
    unit.put(b, s, m, (X0 - 9.0, MID + 4.0), 30.0, end, Src::Str("dB"));
    let lane = Words::new(13.0, p.ph_ink).strong();
    for (key, up) in [("delay.lane.left", true), ("delay.lane.right", false)] {
        let y = MID + height(-0.5 * RANGE_DB) * if up { -1.0 } else { 1.0 } + 4.5;
        let c = Align2::CENTER_CENTER;
        lane.put(b, s, m, (GLASS.0 + 17.0, y), 24.0, c, Src::Key(key));
    }
    seconds(b, s, m, p, g, buf);
}

/// How many beats apart the ruler's marks stand: every one, two (in a bar they divide), a bar,
/// then twice as many bars each, until they are 60 points apart (`wide`: a beat's points).
fn beat_step(per_bar: usize, wide: f32) -> usize {
    let far = |n: usize| wide * n as f32 >= 60.0;
    if far(1) {
        return 1;
    }
    if per_bar.is_multiple_of(2) && far(2) {
        return 2;
    }
    let mut step = per_bar;
    while !far(step) && step < 1 << 20 {
        step *= 2;
    }
    step
}

/// The seconds under the tape.
fn seconds(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, g: &Geo, buf: &mut String) {
    let step = second_step(g.span);
    let plain = Words::new(11.0, p.ph_dim).mono();
    let c = Align2::CENTER_CENTER;
    for i in 0..=(g.span / step * (1.0 + 1e-5)) as usize {
        let at = i as f32 * step;
        let x = g.x(at);
        let line = b.snap_mid(m.p(x, 0.0).x);
        let (y0, y1) = (m.p(0.0, OXIDE1 + 2.0).y, m.p(0.0, OXIDE1 + 5.0).y);
        b.vline(line, y0, y1, m.k, p.ph_dim);
        buf.clear();
        let _ = if i == 0 {
            write!(buf, "0")
        } else if step < 0.1 {
            write!(buf, "{:.0}\u{a0}ms", at * 1000.0)
        } else {
            write!(buf, "{at:.1}\u{a0}s")
        };
        plain.put(b, s, m, (x, OXIDE1 + 17.0), 58.0, c, Src::Str(buf));
    }
}

/// The seconds between two marks: half a second up to a 3 s span, one past it, and past 16 s
/// the first round step whose words keep 60 points; under a second, where half of one would
/// leave the ruler bare, the first that makes six and a half marks at most.
fn second_step(span: f32) -> f32 {
    if span < 1.0 {
        let short = [0.01, 0.02, 0.05, 0.1, 0.2];
        short.into_iter().find(|v| span / v <= 6.5).unwrap_or(0.2)
    } else if span <= 3.0 {
        0.5
    } else if span <= 16.0 {
        1.0
    } else {
        let long = [2.0, 5.0, 10.0, 20.0, 50.0];
        let far = |v: &f32| (X1 - X0) * v / span >= 60.0;
        long.into_iter().find(far).unwrap_or(100.0)
    }
}

/// The strip's words: their baseline.
const SAID: f32 = STRIP + 18.0;
/// The room between two facts, and what it may give up before anything is left out.
const GAPS: [f32; 2] = [20.0, 12.0];

/// What is heard, along the glass's foot: the repeats down to −60 dB, the tail they make, what
/// each loses to the feedback and to the tone; at its right the bodies' three colours — or,
/// in their place, why nothing repeats (a mix of 0) or why the time is not the note's (longer
/// than the unit holds).
#[allow(clippy::too_many_arguments)]
pub(super) fn strip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    ds: &DelaySettings,
    fall: &Fall,
    bpm: f64,
    buf: &mut String,
) {
    let (l, r) = (GLASS.0 + 16.0, GLASS.0 + GLASS.2 - 16.0);
    let rule = b.snap_mid(m.p(0.0, STRIP + 0.5).y);
    b.hline(
        m.p(l - 2.0, 0.0).x,
        m.p(r + 2.0, 0.0).x,
        rule,
        m.k,
        p.grid_hi,
    );
    // The right end first: the facts keep off it.
    let note = Words::new(11.0, p.ph_ink).weight(Weight::Medium);
    buf.clear();
    if ds.mix <= 0.0 {
        buf.push_str(frame::tr("delay.idle"));
    } else if ds.sync && held(ds.note, bpm) {
        held_words(buf, ds, bpm);
    }
    let end = if buf.is_empty() {
        chips(b, s, m, p, r)
    } else {
        let wide = width(b, s, m, &note, Src::Str(buf));
        word(b, s, m, &note, (r - wide, SAID), Src::Str(buf));
        r - wide
    };
    let label = Words::new(11.0, p.ph_dim).strong().caps(0.55);
    let value = Words::new(11.5, p.ph_ink).mono_strong();
    let facts = [
        "face.delay.strip.repeats",
        "face.delay.strip.tail",
        "face.delay.strip.each",
        "face.delay.strip.tone",
    ];
    let mut wide = [0.0f32; 4];
    for (i, w) in wide.iter_mut().enumerate() {
        fact(buf, i, fall);
        *w = width(b, s, m, &label, Src::Key(facts[i])) + 7.0;
        *w += width(b, s, m, &value, Src::Str(buf));
    }
    // Every fact whole: tighter gaps first, then the last of them left out.
    let fits = |n: usize, gap: f32| {
        l + wide[..n].iter().sum::<f32>() + gap * (n as f32 - 1.0) + 14.0 <= end
    };
    let [easy, tight] = GAPS;
    let (n, gap) = [(4, easy), (4, tight), (3, easy), (3, tight), (2, tight)]
        .into_iter()
        .find(|(n, gap)| fits(*n, *gap))
        .unwrap_or((1, tight));
    let mut x = l;
    for (i, key) in facts.into_iter().take(n).enumerate() {
        fact(buf, i, fall);
        let at = word(b, s, m, &label, (x, SAID), Src::Key(key)) + 7.0;
        word(b, s, m, &value, (at, SAID), Src::Str(buf));
        x += wide[i] + gap;
    }
}

/// The strip's fact `i`, written into `buf`: the repeats heard, their tail, what the feedback
/// takes from each, what the tone does at 8 kHz.
fn fact(buf: &mut String, i: usize, fall: &Fall) {
    buf.clear();
    match i {
        0 => {
            let _ = write!(buf, "{}", fall.heard);
        }
        1 => write_time(buf, fall.heard as f32 * fall.time * 1000.0),
        2 => {
            write_db(buf, fall.each);
            whole(buf, " dB");
        }
        _ => {
            let words = frame::tr("face.delay.strip.tone_at");
            let (before, after) = words.split_once("{db}").unwrap_or(("", words));
            whole(buf, before);
            write_db(buf, fall.tone[2]);
            whole(buf, after);
        }
    }
}

/// «72.0 s at 20 BPM is more than the delay holds: held at 48.0 s».
fn held_words(buf: &mut String, ds: &DelaySettings, bpm: f64) {
    let (mut asked, mut max) = (String::new(), String::new());
    write_time(&mut asked, sync::time_ms(ds.note, bpm) as f32);
    write_time(&mut max, ds.time_ms);
    let tempo = tempo_word(bpm);
    let args: [(&str, &dyn std::fmt::Display); 3] =
        [("ms", &asked), ("bpm", &tempo), ("max", &max)];
    buf.push_str(&crate::i18n::tf("delay.tempo.held", &args));
}

/// A tempo as the transport counts it: whole when it is, else to two places at most.
pub(super) fn tempo_word(bpm: f64) -> String {
    let t = (bpm * 100.0).round() / 100.0;
    format!("{t}")
}

/// The three bodies' colours, right to left from `end`; where they start.
fn chips(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, end: f32) -> f32 {
    let note = Words::new(11.0, p.ph_ink).weight(Weight::Medium);
    let mut x = end;
    for (src, c) in [
        (Src::Str("8 kHz"), p.hot),
        (Src::Str("4 kHz"), p.coral),
        (Src::Key("face.delay.lows"), p.rust),
    ] {
        x -= width(b, s, m, &note, src);
        word(b, s, m, &note, (x, SAID), src);
        x -= 14.0;
        b.rrect(m.r(x, SAID - 8.5, 9.0, 9.0), m.s(1.5), Fill::Solid(c));
        x -= 12.0;
    }
    x + 12.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rulers' marks keep their words apart at every span the picture shows, in round
    /// steps, and never fewer than two of the seconds.
    #[test]
    fn the_rulers_marks_keep_sixty_points_or_the_boards_step() {
        for span in [
            0.05f32, 0.1, 0.2, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0,
            24.0, 32.0, 48.0, 64.0, 128.0, 320.0,
        ] {
            let step = second_step(span);
            let apart = (X1 - X0) * step / span;
            assert!(apart >= 52.0, "{span} s: {step} s apart, {apart} points");
            assert!(span / step >= 2.0, "{span} s: only the first mark");
            for bpm in [20.0f32, 120.0, 400.0] {
                for bar in 1..=7 {
                    let wide = (X1 - X0) * 60.0 / bpm / span;
                    assert!(
                        beat_step(bar, wide) as f32 * wide >= 60.0,
                        "{span} s, {bpm}"
                    );
                }
            }
        }
        assert_eq!(second_step(3.0), 0.5);
        assert_eq!(second_step(16.0), 1.0);
        assert_eq!(second_step(24.0), 2.0);
        assert_eq!(beat_step(4, 141.0), 1);
        assert_eq!(beat_step(3, 40.0), 3, "two beats divide no bar of three");
    }
}
