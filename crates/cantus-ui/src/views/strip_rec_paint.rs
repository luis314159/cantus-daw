//! r47:recorder — the recorder's line, display and tabs (ADR 0182).

use super::wave::{counter, Pair2};
use super::{Act, Seen, State};
use crate::kit::text::{Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::canvas::{self, Ink};
use crate::views::fx::controls;
use cantus_core::EffectSpec;
use cantus_engine::fx::strip_rec_ring::RecState;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// What a drag on the display moves.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Grip {
    Select,
    First,
    End,
}

/// The display's colours: the waveform a silver ink, the takes the second voice (pale
/// cyan), recording the lead (the record lamp's red).
struct Colours {
    wave: Color32,
    take: Color32,
    rec: Color32,
}

fn colours(s: &Style, ink: &Ink) -> Colours {
    Colours {
        wave: ink.word(crate::kit::color::mix(ink.text, ink.dim, 0.25)),
        take: ink.voice(s.hue, true),
        rec: ink.voice(s.hue, false),
    }
}

/// The line over the display: what the slot hears, the state and its counter, the memory.
pub fn line(b: &mut Brush, s: &Style, rect: Rect, seen: &Seen, spec: &EffectSpec) {
    let k = s.k;
    let t = &s.t;
    let mut buf = String::new();
    // What the slot hears, engraved on the plate.
    let words = Text::new(&seen.slot, Role::Section, t.text).caps(true);
    canvas::put(
        b,
        pos2(rect.left() + 4.0 * k, rect.center().y),
        Align2::LEFT_CENTER,
        &words,
        k,
        None,
    );
    // The state: a lamp, its word, the counter.
    let ring = seen.ring.as_deref();
    let state = ring.map(|r| r.state());
    let listening = spec.get("listen") >= 0.5;
    let (word, lamp) = match state {
        Some(RecState::Recording) => ("strip_recorder.state.rec", Some(true)),
        Some(RecState::Armed) => ("strip_recorder.state.armed", Some(false)),
        _ if listening && ring.is_some() => ("strip_recorder.state.listen", None),
        _ => ("strip_recorder.state.off", None),
    };
    let rec = crate::kit::color::ensure_contrast(s.hue, t.deck, 3.0);
    let c = rect.center();
    let lamp_at = pos2(c.x - 70.0 * k, c.y);
    match lamp {
        Some(true) => b.circle(lamp_at, 5.0 * k, Fill::Solid(rec)),
        Some(false) => {
            b.circle_stroke(lamp_at, 4.5 * k, 1.5 * k, rec);
        }
        None => b.circle(lamp_at, 4.0 * k, Fill::Solid(t.text_dim)),
    }
    let w = Text::key(word, Role::Micro, t.text).caps(true);
    canvas::put(
        b,
        pos2(lamp_at.x + 10.0 * k, c.y),
        Align2::LEFT_CENTER,
        &w,
        k,
        None,
    );
    if let Some(r) = ring {
        let rate = r.rate();
        let frames = match state {
            Some(RecState::Recording) => seen
                .writing
                .unwrap_or_else(|| r.written().saturating_sub(r.take_span().0)),
            _ => r.written().saturating_sub(r.valid_from()),
        };
        counter(frames, rate, &mut buf);
        let v = Text::new(&buf, Role::Value, t.text).caps(false);
        canvas::put(
            b,
            pos2(c.x + 40.0 * k, c.y),
            Align2::LEFT_CENTER,
            &v,
            k,
            None,
        );
    }
    // The memory, label and value, from the right: every recorder's against the cap, then
    // what this one's minutes hold.
    let mb = |bytes: u64| bytes as f64 / (1u64 << 20) as f64;
    let own = ring.map(|r| r.bytes()).unwrap_or(0);
    let mins = spec.get("minutes");
    use std::fmt::Write as _;
    let mut x = rect.right() - 4.0 * k;
    let pair = |b: &mut Brush, x: &mut f32, label: &'static str, value: &str| {
        let v = Text::new(value, Role::Value, t.text).caps(false);
        let r = canvas::put(b, pos2(*x, c.y), Align2::RIGHT_CENTER, &v, k, None);
        let l = Text::key(label, Role::Micro, t.text_dim).caps(true);
        let r = canvas::put(
            b,
            pos2(r.left() - 6.0 * k, c.y),
            Align2::RIGHT_CENTER,
            &l,
            k,
            None,
        );
        *x = r.left() - 16.0 * k;
    };
    if let Some(cap) = seen.memory.1 {
        buf.clear();
        let _ = write!(buf, "{:.0} / {:.0} MB", mb(seen.memory.0), mb(cap));
        pair(b, &mut x, "strip_recorder.mem_all", &buf);
    }
    buf.clear();
    let _ = write!(buf, "{mins:.0} min \u{b7} {:.0} MB", mb(own));
    pair(b, &mut x, "strip_recorder.mem", &buf);
}

/// The time ruler under the lanes: `from`..`to` seconds, labelled as `label` says.
fn ruler(b: &mut Brush, rect: Rect, ink: &Ink, k: f32, secs: f64, ago: bool) {
    let step = [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0]
        .into_iter()
        .find(|st| secs / st <= (rect.width() / (64.0 * k)) as f64)
        .unwrap_or(600.0);
    let mut x = 0.0f64;
    let mut buf = String::new();
    while x <= secs + 1e-6 {
        let px = if ago {
            rect.right() - (x / secs) as f32 * rect.width()
        } else {
            rect.left() + (x / secs) as f32 * rect.width()
        };
        b.vline(
            px,
            rect.top(),
            rect.top() + 4.0 * k,
            1.0 * k,
            ink.grid_strong,
        );
        counter((x * 48_000.0) as u64, 48_000, &mut buf);
        let shown = buf.trim_end_matches(".0").to_string();
        let word = if ago && x > 0.0 {
            format!("\u{2212}{shown}")
        } else {
            shown
        };
        let align = if (px - rect.left()) < 20.0 * k {
            Align2::LEFT_TOP
        } else if (rect.right() - px) < 20.0 * k {
            Align2::RIGHT_TOP
        } else {
            Align2::CENTER_TOP
        };
        let t = Text::new(&word, Role::Micro, ink.dim).caps(false);
        canvas::put(b, pos2(px, rect.top() + 5.0 * k), align, &t, k, None);
        x += step;
    }
}

/// Two lanes of min/max columns, left over right.
fn lanes(b: &mut Brush, rect: Rect, cols: &[Pair2], color: Color32, ink: &Ink, k: f32) {
    let h = rect.height() / 2.0;
    let w = rect.width() / cols.len().max(1) as f32;
    for c in 0..2 {
        let mid = rect.top() + h * (c as f32 + 0.5);
        b.hline(rect.left(), rect.right(), mid, 1.0 * k, ink.grid);
        let half = h * 0.46;
        for (i, p) in cols.iter().enumerate() {
            let (lo, hi) = p[c];
            if hi <= lo && hi == 0.0 {
                continue;
            }
            let x = rect.left() + i as f32 * w;
            let y0 = mid - hi.clamp(-1.0, 1.0) * half;
            let y1 = mid - lo.clamp(-1.0, 1.0) * half;
            let r = Rect::from_min_max(pos2(x, y0), pos2(x + w.max(1.0 * k), y1.max(y0 + 1.0 * k)));
            b.rect(r, Fill::Solid(color));
        }
    }
    b.hline(
        rect.left(),
        rect.right(),
        rect.center().y,
        1.0 * k,
        ink.grid_strong,
    );
}

/// A band over the lanes from `x0` to `x1`: a tinted fill and a title strip on top.
#[allow(clippy::too_many_arguments)]
fn band(
    b: &mut Brush,
    lanes: Rect,
    x0: f32,
    x1: f32,
    color: Color32,
    title: &str,
    ink: &Ink,
    k: f32,
) -> Rect {
    let (x0, x1) = (x0.max(lanes.left()), x1.min(lanes.right()));
    if x1 <= x0 {
        return Rect::NOTHING;
    }
    let fill = Rect::from_min_max(pos2(x0, lanes.top()), pos2(x1, lanes.bottom()));
    b.rect(
        fill,
        Fill::Solid(Ink::a(color, if ink.dark { 0.12 } else { 0.16 })),
    );
    let strip = Rect::from_min_max(pos2(x0, lanes.top()), pos2(x1, lanes.top() + 15.0 * k));
    b.rect(strip, Fill::Solid(Ink::a(color, 0.85)));
    b.vline(x0, lanes.top(), lanes.bottom(), 1.0 * k, color);
    b.vline(x1, lanes.top(), lanes.bottom(), 1.0 * k, color);
    if strip.width() > 24.0 * k {
        let ground = crate::kit::color::opaque(Ink::a(color, 0.85));
        let word = crate::kit::color::ensure_contrast(ink.ground, ground, 4.6);
        let t = Text::new(title, Role::Micro, word)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(crate::kit::text::Policy::Elide(
                crate::kit::text::Elide::End,
            ));
        let _ = crate::kit::text::paint(b, strip.shrink2(vec2(4.0 * k, 0.0)), &t, k);
    }
    strip
}

/// The display: the buffer (the last minutes to the *now* edge) or the take shown.
pub fn display(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    st: &mut State,
    seen: &Seen,
    acts: &mut Vec<Act>,
) {
    let k = s.k;
    let ink = Ink::of(s);
    let col = colours(s, &ink);
    let ruler_h = 18.0 * k;
    let inner = rect.shrink2(vec2(8.0 * k, 6.0 * k));
    let lanes_r = Rect::from_min_max(inner.min, pos2(inner.right(), inner.bottom() - ruler_h));
    let ruler_r = Rect::from_min_max(pos2(inner.left(), lanes_r.bottom()), inner.max);
    let n = (lanes_r.width() / k).round().max(8.0) as usize;
    let resp = ui.interact(
        rect,
        ui.id().with("strip_rec.display"),
        Sense::click_and_drag(),
    );
    // The frames the display spans, and where each band falls.
    let shown = st.shown.and_then(|id| seen.takes.take(id).cloned());
    let (t0, t1) = match (&shown, seen.ring.as_deref()) {
        (Some(t), _) => (0u64, t.frames.max(1)),
        (None, Some(r)) => {
            let w = r.written();
            (w.saturating_sub(r.capacity()), w.max(1))
        }
        (None, None) => (0, 1),
    };
    let span = (t1 - t0).max(1) as f64;
    let x_of = |f: u64| lanes_r.left() + ((f as f64 - t0 as f64) / span) as f32 * lanes_r.width();
    let f_of = |x: f32| {
        let u = ((x - lanes_r.left()) / lanes_r.width()).clamp(0.0, 1.0) as f64;
        t0 + (u * span).round() as u64
    };
    let mut cols = Vec::with_capacity(n);
    let mut bands: Vec<(u32, Rect)> = Vec::new();
    // The drag: a trim handle, or a selection.
    let trim_now = st.trim.or(shown.as_ref().map(|t| (t.first, t.end)));
    if resp.drag_started() {
        if let Some(p) = resp.interact_pointer_pos() {
            let grip = match (&shown, trim_now) {
                (Some(_), Some((a, _))) if (p.x - x_of(a)).abs() <= 6.0 * k => Grip::First,
                (Some(_), Some((a, z))) if (p.x - x_of(z)).abs() <= 6.0 * k && z > a => Grip::End,
                _ => Grip::Select,
            };
            st.drag = Some((f_of(p.x), grip));
        }
    }
    if let (Some((from, grip)), Some(p)) = (st.drag, resp.interact_pointer_pos()) {
        let f = f_of(p.x);
        match (grip, trim_now) {
            (Grip::Select, _) => st.sel = Some((from.min(f), from.max(f))),
            (Grip::First, Some((_, z))) => st.trim = Some((f.min(z.saturating_sub(1)), z)),
            (Grip::End, Some((a, _))) => st.trim = Some((a, f.max(a + 1))),
            _ => {}
        }
    }
    if resp.drag_stopped() {
        if let (Some((_, Grip::First | Grip::End)), Some((a, z))) = (st.drag, st.trim) {
            acts.push(Act::Trim(a, z));
        }
        st.drag = None;
    }
    with_brush(&ui.painter_at(rect), |b| {
        canvas::ground_b(b, rect, &ink, None);
        match (&shown, seen.ring.as_deref()) {
            (Some(t), _) => {
                match &seen.take_peaks {
                    Some(p) => {
                        let mut one = Vec::new();
                        let mut two = Vec::new();
                        let per = span / n as f64;
                        use crate::waveform::Which;
                        p.columns(Which::Channel(0), 0.0, per, n, &mut one);
                        p.columns(Which::Channel(1), 0.0, per, n, &mut two);
                        let g = cantus_dsp::math::db_to_gain(t.gain_db);
                        cols.extend(
                            one.iter()
                                .zip(&two)
                                .map(|(a, z)| [(a.0 * g, a.1 * g), (z.0 * g, z.1 * g)]),
                        );
                        lanes(b, lanes_r, &cols, col.take, &ink, k);
                    }
                    None => {
                        let w = Text::key("strip_recorder.reading", Role::Micro, ink.dim);
                        canvas::put(b, lanes_r.center(), Align2::CENTER_CENTER, &w, k, None);
                    }
                }
                let (a, z) = trim_now.unwrap_or((0, t.frames));
                let dim = Ink::a(ink.ground, 0.62);
                b.rect(
                    Rect::from_min_max(lanes_r.min, pos2(x_of(a), lanes_r.bottom())),
                    Fill::Solid(dim),
                );
                b.rect(
                    Rect::from_min_max(pos2(x_of(z), lanes_r.top()), lanes_r.max),
                    Fill::Solid(dim),
                );
                for f in [a, z] {
                    let x = x_of(f);
                    b.vline(x, lanes_r.top(), lanes_r.bottom(), 2.0 * k, col.take);
                    let grip = Rect::from_center_size(
                        pos2(x, lanes_r.top() + 9.0 * k),
                        vec2(9.0 * k, 16.0 * k),
                    );
                    b.rrect(grip, 2.0 * k, Fill::Solid(col.take));
                }
                // What the face plays: its playhead.
                if let Some((_, f, _)) = seen.playing.filter(|p| p.0 == t.id) {
                    b.vline(x_of(f), lanes_r.top(), lanes_r.bottom(), 2.0 * k, s.t.text);
                }
                ruler(
                    b,
                    ruler_r,
                    &ink,
                    k,
                    t.frames as f64 / f64::from(t_rate(seen)),
                    false,
                );
            }
            (None, Some(r)) => {
                let per = span / n as f64;
                st.peaks.columns(t0 as f64, per, n, &mut cols);
                // What the ring does not hold yet, hatched.
                let held = x_of(r.valid_from().max(t0));
                if held > lanes_r.left() + 1.0 {
                    let empty = Rect::from_min_max(lanes_r.min, pos2(held, lanes_r.bottom()));
                    canvas::hatch(b, empty, 9.0 * k, 1.0 * k, Ink::a(ink.grid, 0.6));
                }
                lanes(b, lanes_r, &cols, col.wave, &ink, k);
                let rate = r.rate().max(1);
                for (id, from) in &seen.starts {
                    let Some(t) = seen.takes.take(*id) else {
                        continue;
                    };
                    let (x0, x1) = (x_of(from + t.first), x_of(from + t.end));
                    let strip = band(b, lanes_r, x0, x1, col.take, &t.name, &ink, k);
                    if strip.is_positive() {
                        bands.push((*id, strip));
                    }
                }
                if r.state() == RecState::Recording {
                    let from = r.take_span().0;
                    let word = crate::i18n::t("strip_recorder.state.rec");
                    band(b, lanes_r, x_of(from), x_of(t1), col.rec, &word, &ink, k);
                }
                // Now: the right edge, red while a take is kept.
                let edge = if r.state() == RecState::Recording {
                    col.rec
                } else {
                    ink.grid_strong
                };
                b.vline(
                    lanes_r.right(),
                    lanes_r.top(),
                    lanes_r.bottom(),
                    2.0 * k,
                    edge,
                );
                ruler(b, ruler_r, &ink, k, span / f64::from(rate), true);
            }
            (None, None) => {
                let w = Text::key("strip_recorder.no_ring", Role::Micro, ink.dim);
                canvas::put(b, lanes_r.center(), Align2::CENTER_CENTER, &w, k, None);
            }
        }
        if let Some((a, z)) = st.sel {
            let (x0, x1) = (x_of(a), x_of(z));
            let r = Rect::from_min_max(
                pos2(x0, lanes_r.top()),
                pos2(x1.max(x0 + 1.0), lanes_r.bottom()),
            );
            b.rect(
                r,
                Fill::Solid(Ink::a(col.take, if ink.dark { 0.22 } else { 0.26 })),
            );
            b.vline(x0, lanes_r.top(), lanes_r.bottom(), 1.0 * k, col.take);
            b.vline(x1, lanes_r.top(), lanes_r.bottom(), 1.0 * k, col.take);
        }
        canvas::edge_b(b, rect, &ink);
    });
    // A click on a take's band shows it; elsewhere it clears the selection.
    if resp.clicked() {
        let p = resp.interact_pointer_pos().unwrap_or(Pos2::ZERO);
        match bands.iter().find(|(_, r)| r.contains(p)) {
            Some((id, _)) => acts.push(Act::Show(Some(*id))),
            None => st.sel = None,
        }
    }
}

/// The shown take's rate (its file's), the ring's when it has none.
fn t_rate(seen: &Seen) -> u32 {
    seen.take_peaks
        .as_ref()
        .map(|p| p.rate)
        .or(seen.ring.as_ref().map(|r| r.rate()))
        .unwrap_or(48_000)
        .max(1)
}

/// The tabs under the display: the buffer, then every take (its name and length).
pub fn tabs(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    st: &mut State,
    seen: &Seen,
    acts: &mut Vec<Act>,
) {
    let k = s.k;
    let gap = 4.0 * k;
    let mut x = rect.left();
    st.tabs.clear();
    let rate = t_rate(seen);
    let mut buf = String::new();
    let mut items: Vec<(Option<u32>, String)> =
        vec![(None, crate::i18n::t("strip_recorder.buffer"))];
    for t in &seen.takes.list {
        counter(t.len(), rate, &mut buf);
        items.push((Some(t.id), format!("{} \u{b7} {buf}", t.name)));
    }
    for (i, (id, word)) in items.iter().enumerate() {
        let w = (crate::kit::text::measure(ui.ctx(), &Text::new(word, Role::Control, s.t.text), k)
            .x
            + 20.0 * k)
            .clamp(80.0 * k, 240.0 * k);
        if x + w > rect.right() {
            let left = items.len() - i;
            let more = format!("+{left}");
            let r = Rect::from_min_max(pos2(x, rect.top()), pos2(rect.right(), rect.bottom()));
            if r.width() > 24.0 * k {
                with_brush(ui.painter(), |b| {
                    let t = Text::new(&more, Role::Micro, s.t.text_dim).caps(false);
                    canvas::put(b, r.center(), Align2::CENTER_CENTER, &t, k, None);
                });
            }
            break;
        }
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        let resp = ui.interact(
            r,
            ui.id().with(("strip_rec.tab", i)),
            Sense::click_and_drag(),
        );
        // A take's tab dragged out: the take (its selection, when it is shown) to a track.
        if let (Some(take), true) = (id, resp.drag_started()) {
            let sel = st.sel.filter(|_| st.shown == Some(*take));
            egui::DragAndDrop::set_payload(
                ui.ctx(),
                crate::strip_rec::TakeDrag {
                    strip: seen.strip,
                    effect: seen.effect,
                    take: *take,
                    sel,
                },
            );
        }
        let lit = st.shown == *id;
        let state = crate::kit::State::of(&resp, lit);
        with_brush(ui.painter(), |b| {
            controls::paint_key(b, r, s, state, Src::Str(word))
        });
        if resp.clicked() && !lit {
            acts.push(Act::Show(*id));
        }
        st.tabs.push((*id, r));
        x += w + gap;
    }
}
