//! r46:clip-make — the *Make…* panel's picture (ADR 0180 §5, the mock-up): the result's
//! waveform (the render's peaks; the source's while the first render is on its way) over a
//! bar ruler, the kind's curve with its middle point as a handle that shapes it (one undo
//! step a drag), its start and end values, the target section as a badge in its colour,
//! and the cut — or the silence, the onset, the stop — marked where it falls.

use super::clip_make_panel::{bar_beat, set, Open};
use crate::app::CantusApp;
use crate::i18n::tf;
use crate::kit::text::{self, Role, Text};
use crate::kit::{with_brush, Fill, State, Style};
use crate::waveform::{SourcePeaks, Which};
use cantus_core::make::{Make, MakeKind};
use cantus_core::Ticks;
use egui::{Align2, Pos2, Rect, Sense, Ui, Vec2};
use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    /// The last render's peaks, by the render's address.
    static PEAKS: RefCell<Option<(usize, Arc<SourcePeaks>)>> = const { RefCell::new(None) };
}

fn render_peaks(app: &CantusApp, o: &Open) -> Option<Arc<SourcePeaks>> {
    let d = app.engine.samples.make_render(o.clip)?;
    let at = Arc::as_ptr(&d) as usize;
    PEAKS.with(|p| {
        if let Some((k, v)) = p.borrow().as_ref() {
            if *k == at {
                return Some(v.clone());
            }
        }
        let v = Arc::new(SourcePeaks::compute(d.rate, d.channels, &d.frames));
        *p.borrow_mut() = Some((at, v.clone()));
        Some(v)
    })
}

/// The curve's value (0 … 1) at `x` and the span it shapes, by kind: `None` for a kind
/// with no curve.
fn tension_of(make: &Make) -> Option<f32> {
    match &make.kind {
        MakeKind::Riser(r) | MakeKind::Downlifter(r) => Some(r.tension),
        MakeKind::TapeStop(t) => Some(t.tension),
        _ => None,
    }
}

fn with_tension(make: &Make, k: f32) -> Make {
    let mut m = make.clone();
    match &mut m.kind {
        MakeKind::Riser(r) | MakeKind::Downlifter(r) => r.tension = k,
        MakeKind::TapeStop(t) => t.tension = k,
        _ => {}
    }
    m
}

/// The tension whose curve passes through `v` at its middle.
fn tension_for(v: f64) -> f32 {
    let v = v.clamp(0.02, 0.98);
    let half = cantus_dsp::math::ln(0.5f64);
    let k = if v <= 0.5 {
        (cantus_dsp::math::ln(v) / half - 1.0) / 2.0
    } else {
        (1.0 - cantus_dsp::math::ln(1.0 - v) / half) / 2.0
    };
    (k.clamp(-1.0, 1.0) * 100.0).round() as f32 / 100.0
}

pub(super) fn picture(app: &mut CantusApp, ui: &mut Ui, rect: Rect, o: &Open, make: &Make) {
    let s = Style::current();
    let k = s.k;
    let p = app.project().clone();
    let Some((track, clip)) = p
        .track(o.track)
        .and_then(|t| t.clip(o.clip).map(|c| (t.clone(), c.clone())))
    else {
        return;
    };
    let inner = rect.shrink(8.0 * k);
    let ruler = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 20.0 * k));
    let (x0, x1) = (inner.left() + 46.0 * k, inner.right() - 150.0 * k);
    let span = (clip.end() - clip.start).0.max(1) as f32;
    let x_of = |t: Ticks| x0 + (x1 - x0) * (t - clip.start).0 as f32 / span;
    let total = make.seconds.max(1e-6);
    let tm = p.tempo_map();
    let x_of_s = |secs: f64| {
        let t = tm.tick_after_seconds(clip.start.0 as f64, secs);
        x0 + (x1 - x0) * ((t - clip.start.0 as f64) / f64::from(span)) as f32
    };
    let (top, bottom) = (ruler.bottom() + 16.0 * k, inner.bottom() - 18.0 * k);
    let mid = (top + bottom) / 2.0;
    // Where the sound ends (a riser's silence), where a swell's note begins, where a stop starts.
    let quiet = match &make.kind {
        MakeKind::Riser(r) | MakeKind::Downlifter(r) => {
            x_of_s(total - r.silence_beats * make.beat_s)
        }
        _ => x1,
    };
    let (c0, c1) = match &make.kind {
        MakeKind::Swell(sw) => (x0, x_of_s(sw.beats * make.beat_s)),
        MakeKind::TapeStop(st) => (x_of_s((total - st.beats * make.beat_s).max(0.0)), x1),
        _ => (x0, quiet),
    };
    // The handle: the curve's middle, dragged up or down.
    let tension = tension_of(make);
    let fall = matches!(make.kind, MakeKind::Downlifter(_) | MakeKind::TapeStop(_));
    let y_of = |c: f64| {
        if fall {
            top + (bottom - top) * c as f32
        } else {
            bottom - (bottom - top) * c as f32
        }
    };
    let hx = (c0 + c1) / 2.0;
    let handle = tension.map(|t| Pos2::new(hx, y_of(cantus_dsp::riser::curve(0.5, t))));
    if let Some(h) = handle {
        let r = Rect::from_center_size(h, Vec2::splat(18.0 * k));
        let resp = ui.interact(r, ui.id().with("clip-make-handle"), Sense::drag());
        if resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let v = ((bottom - pos.y) / (bottom - top)).clamp(0.0, 1.0) as f64;
                let v = if fall { 1.0 - v } else { v };
                let m = with_tension(make, tension_for(v));
                if m != *make {
                    set(app, o, "curve-handle", m);
                }
            }
        }
        if resp.drag_stopped() {
            app.end_gesture();
        }
    }
    let peaks = render_peaks(app, o);
    // While the first render is on its way: the source window's own columns, dimmed.
    let n_cols = ((x1 - x0).max(1.0)) as usize;
    let mut source_cols = Vec::new();
    if peaks.is_none() {
        let src = clip
            .audio
            .as_ref()
            .and_then(|a| p.audio_source(a.source))
            .cloned();
        if let Some(src) = src {
            let base = app.audio_base().map(std::path::Path::to_path_buf);
            if let crate::waveform::Lookup::Ready(sp) =
                app.peaks.lookup(&src, base.as_deref(), None)
            {
                let per = (make.from.1 - make.from.0) as f64 / n_cols as f64;
                sp.columns(
                    Which::Mono,
                    make.from.0 as f64,
                    per,
                    n_cols,
                    &mut source_cols,
                );
            }
        }
    }
    let colour = crate::theme::track_color(track.color);
    let bar_t = p.time_signature.ticks_per_bar();
    let beat_t = p.time_signature.ticks_per_beat();
    let sections: Vec<_> = p
        .sections
        .iter()
        .filter(|x| x.start == clip.end())
        .cloned()
        .collect();
    let target = sections
        .first()
        .map(|x| (x.name.clone(), x.color))
        .or_else(|| {
            p.markers
                .iter()
                .find(|m| m.tick == clip.end())
                .map(|m| (m.name.clone(), m.color))
        });
    let cut_words = match &make.kind {
        MakeKind::Swell(_) => tf(
            "make.pic.onset",
            &[("at", &bar_beat(app, tm_tick(&p, clip.start, make, true)))],
        ),
        MakeKind::TapeStop(_) => tf("make.pic.stop", &[("at", &bar_beat(app, clip.end()))]),
        MakeKind::Reverse => tf("make.pic.reverse", &[("at", &bar_beat(app, clip.end()))]),
        _ => tf("make.pic.cut", &[("at", &bar_beat(app, clip.end()))]),
    };
    let ends = end_words(make);
    with_brush(ui.painter(), |b| {
        crate::kit::well::paint(b, rect, &s, State::REST, None);
        b.rect(
            ruler,
            Fill::Solid(crate::kit::color::with_alpha(s.t.grid, 0.9)),
        );
        // The ruler and the grid: bars numbered, beats faint.
        let first = Ticks(((clip.start - Ticks(bar_t.0)).0.max(0) / beat_t.0) * beat_t.0);
        let mut t = first;
        while t <= clip.end() + bar_t {
            let x = x_of(t);
            if x >= inner.left() && x <= inner.right() {
                let bar = (t.0 % bar_t.0) == 0;
                let ink = if bar { s.t.grid_bar } else { s.t.grid };
                b.vline(
                    x,
                    ruler.bottom(),
                    inner.bottom(),
                    if bar { 1.0 } else { 0.6 } * k,
                    ink,
                );
                if bar {
                    let n = format!("{}", t.0 / bar_t.0 + 1);
                    let r = Rect::from_min_size(
                        Pos2::new(x + 4.0 * k, ruler.top()),
                        Vec2::new(40.0 * k, ruler.height()),
                    );
                    let _ = text::paint(
                        b,
                        r,
                        &Text::new(&n, Role::Value, s.t.readout).align(Align2::LEFT_CENTER),
                        s.tk(),
                    );
                }
            }
            t = t + beat_t;
        }
        // The waveform: the render's columns, mirrored, in the track's colour.
        let amp = (bottom - top) / 2.0;
        let n = n_cols;
        let mut cols = Vec::new();
        match &peaks {
            Some(pk) => {
                let frames = pk.frames as f64;
                pk.columns(Which::Mono, 0.0, frames / n as f64, n, &mut cols);
                let body = crate::kit::color::with_alpha(colour, 0.16);
                b.rect(
                    Rect::from_min_max(
                        Pos2::new(x0, top - 4.0 * k),
                        Pos2::new(x1, bottom + 4.0 * k),
                    ),
                    Fill::Solid(body),
                );
            }
            None if !source_cols.is_empty() => {
                cols = source_cols.clone();
            }
            None => {
                let words = crate::i18n::t("make.status.rendering");
                let _ = text::paint(
                    b,
                    Rect::from_center_size(
                        Pos2::new((x0 + x1) / 2.0, mid),
                        Vec2::new(400.0 * k, 20.0 * k),
                    ),
                    &Text::new(&words, Role::Body, s.t.text_dim).align(Align2::CENTER_CENTER),
                    s.tk(),
                );
            }
        }
        let ink = if peaks.is_some() {
            colour
        } else {
            crate::kit::color::with_alpha(colour, 0.5)
        };
        for (i, (lo, hi)) in cols.iter().enumerate() {
            let x = x0 + i as f32;
            let (lo, hi) = (lo.clamp(-1.0, 1.0), hi.clamp(-1.0, 1.0));
            if hi > lo {
                b.vline(x, mid - hi * amp, mid - lo * amp + 0.5 * k, 1.0, ink);
            }
        }
        // The silence before a riser's cut.
        if quiet < x1 - 1.0 {
            b.rect(
                Rect::from_min_max(
                    Pos2::new(quiet, ruler.bottom()),
                    Pos2::new(x1, inner.bottom()),
                ),
                Fill::Solid(crate::kit::color::with_alpha(s.t.grid_bar, 0.35)),
            );
            let _ = text::paint(
                b,
                Rect::from_min_max(
                    Pos2::new(quiet, ruler.bottom() + 4.0 * k),
                    Pos2::new(x1, ruler.bottom() + 24.0 * k),
                ),
                &Text::key("make.pic.silence", Role::Label, s.t.text_dim)
                    .align(Align2::CENTER_CENTER),
                s.tk(),
            );
        }
        // The curve, its handle, its values at both ends.
        if let Some(tn) = tension {
            let pts: Vec<Pos2> = (0..=120)
                .map(|i| {
                    let x = i as f64 / 120.0;
                    Pos2::new(
                        c0 + (c1 - c0) * x as f32,
                        y_of(cantus_dsp::riser::curve(x, tn)),
                    )
                })
                .collect();
            if c0 > x0 {
                b.hline(x0, c0, y_of(0.0), 2.4 * k, s.t.selection);
            }
            b.polyline(&pts, 2.4 * k, s.t.selection);
            if let Some(h) = handle {
                b.circle(h, 5.5 * k, Fill::Solid(s.t.well));
                b.circle_stroke(h, 5.5 * k, 2.0 * k, s.t.selection);
            }
            let (a, z) = &ends;
            let _ = text::paint(
                b,
                Rect::from_min_size(
                    Pos2::new(x0 + 6.0 * k, y_of(0.0) - 22.0 * k),
                    Vec2::new(80.0 * k, 18.0 * k),
                ),
                &Text::new(a, Role::Value, s.t.selection).align(Align2::LEFT_CENTER),
                s.tk(),
            );
            let zy = y_of(1.0) + if fall { 4.0 * k } else { -22.0 * k };
            let _ = text::paint(
                b,
                Rect::from_min_size(Pos2::new(c1 - 86.0 * k, zy), Vec2::new(80.0 * k, 18.0 * k)),
                &Text::new(z, Role::Value, s.t.selection).align(Align2::RIGHT_CENTER),
                s.tk(),
            );
        }
        // The target, as a badge in its colour; the cut (or onset, or stop) and its words.
        let line_x = if matches!(make.kind, MakeKind::Swell(_)) {
            c1
        } else {
            x1
        };
        b.vline(
            line_x,
            ruler.bottom(),
            inner.bottom(),
            2.0 * k,
            s.t.playhead,
        );
        if let Some((name, c)) = &target {
            let fill = c.map(crate::theme::track_color).unwrap_or(s.t.selection);
            let r = Rect::from_min_max(
                Pos2::new(x1 + 1.0 * k, ruler.bottom() + 4.0 * k),
                Pos2::new(inner.right(), ruler.bottom() + 26.0 * k),
            );
            b.rrect(
                r,
                3.0 * k,
                Fill::Solid(crate::kit::color::with_alpha(fill, 0.85)),
            );
            let ink = crate::kit::color::on_fill(crate::kit::color::over(
                crate::kit::color::with_alpha(fill, 0.85),
                s.t.well,
            ));
            let _ = text::paint(
                b,
                r.shrink2(Vec2::new(8.0 * k, 0.0)),
                &Text::new(name, Role::Label, ink).align(Align2::LEFT_CENTER),
                s.tk(),
            );
        }
        let wr = Rect::from_min_max(
            Pos2::new(line_x + 8.0 * k, inner.bottom() - 40.0 * k),
            Pos2::new(inner.right(), inner.bottom() - 2.0 * k),
        );
        let _ = text::paint(
            b,
            wr,
            &Text::new(&cut_words, Role::Body, s.t.text_dim).align(Align2::LEFT_BOTTOM),
            s.tk(),
        );
    });
}

/// The tick a swell's note starts on (its onset).
fn tm_tick(p: &cantus_core::Project, start: Ticks, make: &Make, _onset: bool) -> Ticks {
    let secs = match &make.kind {
        MakeKind::Swell(s) => s.beats * make.beat_s,
        _ => 0.0,
    };
    Ticks(
        p.tempo_map()
            .tick_after_seconds(start.0 as f64, secs)
            .round() as i64,
    )
}

/// The curve's values at its start and end, as the picture writes them.
fn end_words(make: &Make) -> (String, String) {
    match &make.kind {
        MakeKind::Riser(r) => ("0 st".into(), format!("{:+.0} st", r.semitones)),
        MakeKind::Downlifter(r) => ("0 st".into(), format!("{:+.0} st", -r.semitones)),
        MakeKind::TapeStop(t) => ("0 st".into(), format!("{:+.0} st", t.depth)),
        _ => (String::new(), String::new()),
    }
}
