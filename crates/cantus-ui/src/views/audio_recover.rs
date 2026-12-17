//! The card of an interface that stops (round 50, ADR 0192; the approved board
//! `docs/round50/design/audio-stops`): what Cantus is trying and how far it is, that it is
//! back and how, or that nothing worked — with the steps that apply to this device and three
//! keys: *Try again*, *Use the speakers*, *Copy report*.
//!
//! It stands at the bottom of the corner's stack of cards (`audio_notice`), which begins
//! above it. Nothing is modal: the song goes on being edited meanwhile.

use super::audio_parts as parts;
use super::workspace_ticker as ticker;
use crate::app::CantusApp;
use crate::audio_setup::interfaces::Kind;
use crate::audio_setup::recover::Phase;
use crate::audio_setup::{recover_run as run, recover_text as words, Hit};
use crate::i18n::t;
use crate::kit::dialog;
use crate::kit::glyph::{self, Glyph};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{led, with_brush, Fill, Style, Tok};
use egui::{Align2, Galley, Id, Pos2, Rect, Sense, Vec2};
use std::sync::Arc;

/// The card's widths at 100 %: trying or back, and with the steps.
const NARROW: f32 = 400.0;
const WIDE: f32 = 440.0;
/// Where the words begin, and where a step's do.
const LEFT: f32 = 40.0;
const STEP_LEFT: f32 = 70.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Key {
    Again,
    Speakers,
    Report,
}

/// One step, laid out: its number's centre and its two lines.
struct StepAt {
    n: usize,
    y: f32,
    what: (f32, Arc<Galley>),
    how: (f32, Arc<Galley>),
}

/// The card laid out: every height from the words it holds, so none is cut in any language.
struct Laid {
    size: Vec2,
    lamp: Tok,
    title: Arc<Galley>,
    body: (f32, Arc<Galley>),
    /// How far the tries are, with the bar's height.
    bar: Option<(f32, f32)>,
    song: Option<(f32, Arc<Galley>)>,
    steps: Vec<StepAt>,
    keys: Vec<(Key, String, Rect)>,
    foot: Vec<(f32, Arc<Galley>)>,
    /// All of it in words, for a screen reader.
    spoken: String,
}

fn lay(app: &CantusApp, ctx: &egui::Context, s: &Style) -> Option<Laid> {
    let r = app.audio_setup.recover.recovery.as_ref()?;
    if r.hidden {
        return None;
    }
    let k = s.k;
    let failed = r.is_failed();
    let room = ctx.content_rect().width() - 24.0 * k;
    let w = (if failed { WIDE } else { NARROW } * k).min(room);
    let wrap = |t: &str, role: Role, left: f32, rows: usize| {
        parts::wrapped(ctx, t, role, s.tk(), w - left - 20.0 * k, rows)
    };
    let (title, body) = (words::title(r), words::body(r));
    let mut spoken = format!("{title}. {body}");
    // The ✕ stands beside the title only.
    let title = wrap(&title, Role::Title, (LEFT + 22.0) * k, 2);
    let mut y = 16.0 * k + title.size().y + 5.0 * k;
    let body = (y, wrap(&body, Role::Body, LEFT * k, 3));
    y += body.1.size().y;
    let (mut bar, mut song, mut steps, mut keys, mut foot) =
        (None, None, Vec::new(), Vec::new(), Vec::new());
    let lamp = match &r.phase {
        Phase::Finding { .. } | Phase::Trying { .. } | Phase::Checking { .. } => {
            let (i, n) = r.progress().unwrap_or((0, 1));
            y += 10.0 * k;
            bar = Some((y, i as f32 / n.max(1) as f32));
            y += 4.0 * k + 10.0 * k;
            let line = words::song(r);
            spoken = format!("{spoken}. {line}");
            let g = wrap(&line, Role::Body, LEFT * k, 2);
            let at = y;
            y += g.size().y;
            song = Some((at, g));
            Tok::MeterHigh
        }
        Phase::Back { .. } => Tok::Led,
        Phase::Failed { .. } => {
            y += 16.0 * k;
            for (i, st) in words::steps(r, app.audio_setup.scan.as_ref())
                .into_iter()
                .enumerate()
            {
                spoken = format!("{spoken} {}: {}. {}", i + 1, st.what, st.how);
                let what = wrap(&st.what, Role::Control, STEP_LEFT * k, 2);
                let how = wrap(&st.how, Role::Body, STEP_LEFT * k, 2);
                let first = y;
                let second = first + what.size().y + 1.0 * k;
                y = second + how.size().y + 12.0 * k;
                steps.push(StepAt {
                    n: i + 1,
                    y: (first + second + how.size().y) * 0.5,
                    what: (first, what),
                    how: (second, how),
                });
            }
            y += 4.0 * k;
            // The keys, in rows that fit.
            let mut want = vec![(Key::Again, t("audio_recover.try_again"))];
            if let Some(i) = run::speakers(app) {
                let key = if i.kind == Kind::BuiltIn {
                    "audio_recover.speakers"
                } else {
                    "audio_recover.other_output"
                };
                want.push((Key::Speakers, t(key)));
            }
            want.push((Key::Report, t("audio_recover.copy")));
            let mut x = LEFT * k;
            for (key, label) in want {
                let kw = dialog::width(ctx, s, Src::Str(&label), false, false)
                    .min(w - (LEFT + 16.0) * k);
                if x > LEFT * k && x + kw > w - 16.0 * k {
                    x = LEFT * k;
                    y += (dialog::HEIGHT + 8.0) * k;
                }
                let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, dialog::HEIGHT * k));
                x += kw + 8.0 * k;
                keys.push((key, label, rect));
            }
            y += (dialog::HEIGHT + 12.0) * k;
            let mut lines = Vec::new();
            if r.is_listening() {
                lines.push(t("audio_recover.listening"));
            }
            lines.push(t("audio_recover.report_holds"));
            for l in lines {
                spoken = format!("{spoken} {l}");
                let g = wrap(&l, Role::Body, LEFT * k, 2);
                let at = y;
                y += g.size().y + 2.0 * k;
                foot.push((at, g));
            }
            Tok::Danger
        }
    };
    Some(Laid {
        size: Vec2::new(w, y + 14.0 * k),
        lamp,
        title,
        body,
        bar,
        song,
        steps,
        keys,
        foot,
        spoken,
    })
}

/// Where the card stands: the corner, above the status bar.
fn place(ctx: &egui::Context, size: Vec2, s: &Style) -> Rect {
    let screen = ctx.content_rect();
    let status = (super::workspace_status::HEIGHT * s.t.density).round();
    let bottom = screen.bottom() - status - 10.0 * s.k;
    let top = (bottom - size.y).max(screen.top() + 4.0);
    Rect::from_min_size(Pos2::new(screen.right() - 12.0 * s.k - size.x, top), size)
}

/// The card's rectangle this frame, when there is one.
pub fn card_rect(app: &CantusApp, ctx: &egui::Context) -> Option<Rect> {
    let s = Style::current();
    lay(app, ctx, &s).map(|l| place(ctx, l.size, &s))
}

/// Draws the card and does what was pressed; asks for the frames the recovery needs.
pub fn show(app: &mut CantusApp, ctx: &egui::Context) {
    if let Some(after) = app.audio_setup.recover.wake() {
        ticker::wake_after(ctx, after);
    }
    let s = Style::current();
    let Some(l) = lay(app, ctx, &s) else {
        return;
    };
    let rect = place(ctx, l.size, &s);
    let trying = app
        .audio_setup
        .recover
        .recovery
        .as_ref()
        .is_some_and(|r| r.is_trying());
    let k = s.k;
    let (mut pressed, mut close) = (None, false);
    egui::Area::new(Id::new("cantus-audio-recover"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(rect.size(), Sense::click());
            parts::panel(ui, r, &s);
            let at = |x: f32, y: f32| r.min + Vec2::new(x, y);
            with_brush(ui.painter(), |b| {
                b.register(
                    r,
                    "audio-recover",
                    &[
                        Tok::Menu,
                        Tok::Text,
                        Tok::TextDim,
                        Tok::Well,
                        Tok::Highlight,
                    ],
                    &[Some(l.lamp)],
                );
                let first = l.title.rows.first().map_or(16.0 * k, |row| row.height());
                led::paint(
                    b,
                    at(24.0 * k, 16.0 * k + first * 0.5),
                    10.0 * k,
                    true,
                    &s,
                    l.lamp,
                    Tok::Menu,
                    1.0,
                );
                let mut put = |x: f32, y: f32, g: &Arc<Galley>, ink| {
                    let p = at(x, y);
                    let p = Pos2::new(b.snap(p.x), b.snap(p.y));
                    b.text(p, g.clone(), ink, 0.0);
                };
                put(LEFT * k, 16.0 * k, &l.title, s.t.text);
                put(LEFT * k, l.body.0, &l.body.1, s.t.text_dim);
                if let Some((y, g)) = &l.song {
                    put(LEFT * k, *y, g, s.t.text_dim);
                }
                for st in &l.steps {
                    put(STEP_LEFT * k, st.what.0, &st.what.1, s.t.text);
                    put(STEP_LEFT * k, st.how.0, &st.how.1, s.t.text_dim);
                }
                for (y, g) in &l.foot {
                    put(LEFT * k, *y, g, s.t.text_dim);
                }
                if let Some((y, share)) = l.bar {
                    let track = Rect::from_min_size(
                        at(LEFT * k, y),
                        Vec2::new(r.width() - (LEFT + 20.0) * k, 4.0 * k),
                    );
                    b.rrect(track, 2.0 * k, Fill::Solid(s.t.well));
                    let lit = Vec2::new(track.width() * share.clamp(0.0, 1.0), track.height());
                    let lit = Rect::from_min_size(track.min, lit);
                    b.rrect(lit, 2.0 * k, Fill::Solid(s.t.highlight));
                }
                for st in &l.steps {
                    let c = at((LEFT + 10.0) * k, st.y);
                    b.circle(c, 10.0 * k, Fill::Solid(s.t.well));
                    let _ = text::paint(
                        b,
                        Rect::from_center_size(c, Vec2::splat(20.0 * k)),
                        &Text::new(&st.n.to_string(), Role::Control, s.t.text)
                            .align(Align2::CENTER_CENTER)
                            .policy(Policy::Elide(Elide::End)),
                        s.tk(),
                    );
                }
            });
            // ✕: stop trying, or put the card away.
            let x = Rect::from_center_size(
                Pos2::new(r.right() - 18.0 * k, r.top() + 24.0 * k),
                Vec2::splat(20.0 * k),
            );
            let name = t(if trying {
                "audio_recover.stop"
            } else {
                "audio_recover.close"
            });
            let xr = ui.interact(x, Id::new("audio-recover-x"), Sense::click());
            let xr = super::hint::said_with(xr, || name.clone());
            with_brush(ui.painter(), |b| {
                let ink = if xr.hovered() || xr.has_focus() {
                    s.t.text
                } else {
                    s.t.text_dim
                };
                glyph::paint(b, x.shrink(5.0 * k), Glyph::Close, ink);
            });
            xr.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            app.audio_setup.hit(ui.ctx(), Hit::RecoverClose, x);
            close = xr.clicked();
            for (key, label, kr) in &l.keys {
                let kr = kr.translate(r.min.to_vec2());
                let id = Id::new(("audio-recover", *key as u8));
                let resp = ui.interact(kr, id, Sense::click());
                let resp = super::hint::said_with(resp, || label.clone());
                parts::paint_button(ui, kr, &resp, label, *key == Key::Again, true);
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                });
                let hit = match key {
                    Key::Again => Hit::RecoverAgain,
                    Key::Speakers => Hit::RecoverSpeakers,
                    Key::Report => Hit::RecoverReport,
                };
                app.audio_setup.hit(ui.ctx(), hit, kr);
                if resp.clicked() {
                    pressed = Some(*key);
                }
            }
            // Announced when it comes and when it changes, and read whole.
            ui.ctx()
                .accesskit_node_builder(Id::new("audio-recover-card"), |n| {
                    n.set_role(egui::accesskit::Role::Alert);
                    n.set_live(egui::accesskit::Live::Polite);
                    n.set_label(l.spoken.clone());
                });
        });
    match pressed {
        Some(Key::Again) => run::try_again(app),
        Some(Key::Speakers) => run::use_speakers(app),
        Some(Key::Report) => {
            if let Some(r) = words::report_now(app) {
                ctx.copy_text(r);
                app.set_status(t("audio_recover.copied"));
            }
        }
        None if close => run::dismiss(app),
        None => {}
    }
}
