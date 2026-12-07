//! r46:clip-make — the *Make…* panel (ADR 0180 §5), drawn with the kit (ADR 0024): the
//! kinds, the presets, a picture of the result over its bars (the rise, the cut on its
//! target, the silence), and the settings in sections — Length, Pitch, Filter, Space, Width,
//! End. Every change is one `SetClipMake` (a knob's drag one undo step); the render follows
//! off the audio thread and the clip plays its last render meanwhile.
//!
//! The mock-up the owner sees is `docs/round46/clip-make/`; its look changes wait for his
//! word (the picture draws the rise and the render's outline, not yet a waveform).

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::glyph::Glyph;
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::widgets::{MenuField, Param};
use crate::kit::{band, with_brush, Fill, State, Style};
use crate::views::audio_parts as parts;
use cantus_core::make::{Aim, Make, MakeKind, MakeVoice, PRESETS};
use cantus_core::{ClipId, Command, MergeKey, Ticks, TrackId};
use egui::{Align2, Id, Pos2, Rect, Sense, Ui, Vec2};
use std::cell::RefCell;

/// The panel at 100 %.
pub const SIZE: Vec2 = Vec2::new(1_100.0, 668.0);

#[derive(Clone, Debug)]
pub(super) struct Open {
    pub(super) track: TrackId,
    pub(super) clip: ClipId,
    /// Made by this opening: *Cancel* takes it away again (one undo step).
    pub(super) fresh: bool,
    pub(super) aim: Aim,
    pub(super) preset: usize,
}

thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

/// Open the panel on a made clip (`fresh`: just made by *Make…*).
pub fn open(_app: &mut CantusApp, track: TrackId, clip: ClipId, fresh: bool) {
    OPEN.with(|o| {
        *o.borrow_mut() = Some(Open {
            track,
            clip,
            fresh,
            aim: cantus_core::make::DEFAULT_AIM,
            preset: 0,
        })
    });
}

/// The clip the panel edits, while it is open.
pub fn editing() -> Option<(TrackId, ClipId)> {
    OPEN.with(|o| o.borrow().as_ref().map(|o| (o.track, o.clip)))
}

pub fn close() {
    OPEN.with(|o| *o.borrow_mut() = None);
}

fn layer() -> egui::LayerId {
    egui::LayerId::new(egui::Order::Foreground, Id::new("cantus-clip-make"))
}

/// Send `make` for the clip, merged into the open gesture `field`.
pub(super) fn set(app: &mut CantusApp, o: &Open, field: &str, make: Make) {
    let cmd = Command::SetClipMake {
        track: o.track,
        clip: o.clip,
        make: Some(Box::new(make)),
        merge: 0,
    };
    app.exec_merging(
        cmd,
        MergeKey::of(&("clip-make", o.track.0, o.clip.0, field)),
    );
}

/// The length and the place: `bars` long, ending where it ends now (or at `end`).
fn relay(app: &mut CantusApp, o: &Open, make: &Make, bars: u32, end: Option<Ticks>) {
    let p = app.project();
    let Some(c) = p.track(o.track).and_then(|t| t.clip(o.clip)) else {
        return;
    };
    let bar = p.time_signature.ticks_per_bar();
    let len = Ticks(bar.0 * i64::from(bars.max(1)));
    let end = end.unwrap_or(c.end());
    let start = (end - len).max(Ticks::ZERO);
    let tm = p.tempo_map();
    let mut m = make.clone();
    m.seconds = tm.seconds_at((start + len).0 as f64) - tm.seconds_at(start.0 as f64);
    m.beat_s = 60.0 / tm.bpm_at(start.0 as f64).max(1.0);
    app.exec(Command::Batch {
        label_key: "cmd.make.length".into(),
        commands: vec![
            Command::SetClipBounds {
                track: o.track,
                clip: o.clip,
                start,
                length: len,
            },
            Command::SetClipMake {
                track: o.track,
                clip: o.clip,
                make: Some(Box::new(m)),
                merge: 0,
            },
        ],
    });
}

/// The panel, when open.
pub fn show(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(mut o) = OPEN.with(|o| o.borrow().clone()) else {
        return;
    };
    let Some(make) = crate::clip_make::made(app, o.track, o.clip) else {
        close();
        return;
    };
    let s = Style::current();
    let k = s.k;
    let screen = ctx.content_rect();
    let size = (SIZE * k).min(screen.size() - Vec2::splat(24.0));
    let rect = Rect::from_center_size(screen.center(), size);
    let mut done = false;
    let mut cancel = false;
    egui::Area::new(layer().id)
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            parts::panel(ui, rect, &s);
            let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 34.0 * k));
            if crate::kit::dialog::head(ui, head, &s, Glyph::Sliders, "make.title") {
                done = true;
            }
            let foot = Rect::from_min_max(
                Pos2::new(rect.left() + 18.0 * k, rect.bottom() - 48.0 * k),
                Pos2::new(rect.right() - 18.0 * k, rect.bottom() - 12.0 * k),
            );
            let body = Rect::from_min_max(
                Pos2::new(rect.left() + 18.0 * k, head.bottom() + 10.0 * k),
                Pos2::new(rect.right() - 18.0 * k, foot.top() - 8.0 * k),
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            egui::ScrollArea::both()
                .id_salt("cantus-clip-make-body")
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0 * k, 8.0 * k);
                    super::clip_make_rows::body(app, ui, &mut o, &make);
                });
            let (c, d) = footer(app, ui, foot, &o);
            cancel |= c;
            done |= d;
        });
    ctx.move_to_top(layer());
    let typing = ctx.egui_wants_keyboard_input() || crate::kit::field::active(ctx);
    let escape = !typing && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if cancel && o.fresh {
        // Made by this opening: taken away again, as it came (one undo step).
        app.undo();
        close();
    } else if done || cancel || escape {
        close();
    } else {
        OPEN.with(|cell| *cell.borrow_mut() = Some(o));
    }
}

/// The status, *Listen*, and *Cancel* / *Create* (a fresh clip) or *Close*.
fn footer(app: &mut CantusApp, ui: &mut Ui, rect: Rect, o: &Open) -> (bool, bool) {
    let s = Style::current();
    let k = s.k;
    let buttons = Rect::from_min_max(Pos2::new(rect.right() - 420.0 * k, rect.top()), rect.max);
    let status = Rect::from_min_max(
        rect.min,
        Pos2::new(buttons.left() - 16.0 * k, rect.bottom()),
    );
    let words = if app.engine.samples.loading() {
        t("make.status.rendering")
    } else {
        t("make.status.ready")
    };
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            status,
            &Text::new(&words, Role::Body, s.t.text_dim).align(Align2::LEFT_CENTER),
            s.tk(),
        );
    });
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(buttons)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let (mut cancel, mut done) = (false, false);
    if o.fresh {
        done = parts::button(&mut child, &t("make.create"), true, true, 120.0).clicked();
        child.add_space(8.0 * k);
        cancel = parts::button(&mut child, &t("make.cancel"), false, true, 96.0).clicked();
    } else {
        done = parts::button(&mut child, &t("make.close"), true, true, 96.0).clicked();
    }
    child.add_space(8.0 * k);
    if parts::button(&mut child, &t("make.listen"), false, true, 120.0).clicked() {
        if let Some(start) = app
            .project()
            .track(o.track)
            .and_then(|t| t.clip(o.clip))
            .map(|c| c.start)
        {
            app.seek(start);
            if !app.engine.is_playing() {
                app.toggle_play();
            }
        }
    }
    (cancel, done)
}

/// A band over a section's controls.
pub(super) fn section(ui: &mut Ui, key: &str, width: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(Vec2::new(width * s.k, s.d(band::BAND)), Sense::hover());
    with_brush(ui.painter(), |b| {
        band::section(b, r, &s, State::REST, Src::Key(key), None, false)
    });
}

/// One line of dim text `width` points wide.
pub(super) fn note(ui: &mut Ui, words: &str, width: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(Vec2::new(width * s.k, s.d(18.0)), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            r,
            &Text::new(words, Role::Body, s.t.text_dim).align(Align2::LEFT_CENTER),
            s.tk(),
        );
    });
}

/// A knob that sends its value through `apply` on a change (one undo step a drag).
#[allow(clippy::too_many_arguments)]
pub(super) fn knob(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &Open,
    make: &Make,
    key: &str,
    mut value: f32,
    range: std::ops::RangeInclusive<f32>,
    default: f32,
    log: bool,
    unit: &'static str,
    apply: impl Fn(&mut Make, f32),
) {
    let name = t(key);
    let before = value;
    let resp = Param::new(&mut value, range, default)
        .format(move |v, b| {
            use std::fmt::Write;
            if v >= 1_000.0 && unit == "Hz" {
                let _ = write!(b, "{:.1} kHz", v / 1_000.0);
            } else if unit == "st" {
                let _ = write!(b, "{v:+.0} st");
            } else {
                let _ = write!(b, "{v:.0} {unit}");
            }
        })
        .log(log)
        .size(crate::kit::knob::KnobSize::M)
        .cell(Src::Key(key))
        .name(&name)
        .show(ui);
    if value != before {
        let mut m = make.clone();
        apply(&mut m, value);
        if m.is_valid() {
            set(app, o, key, m);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
}

/// The kinds (built ones only) and the presets.
pub(super) fn kinds_and_presets(app: &mut CantusApp, ui: &mut Ui, o: &mut Open, make: &Make) {
    let s = Style::current();
    let k = s.k;
    ui.horizontal(|ui| {
        let mut i = match make.kind {
            MakeKind::Riser(_) => 0,
            MakeKind::Downlifter(_) => 1,
        };
        let was = i;
        crate::kit::widgets::segmented(
            ui,
            &mut i,
            &[
                Src::Key("make.kind.riser"),
                Src::Key("make.kind.downlifter"),
            ],
            &t("make.kind"),
            260.0,
        );
        if i != was {
            let mut m = make.clone();
            let r = m.kind.riser().clone();
            m.kind = if i == 0 {
                MakeKind::Riser(r)
            } else {
                MakeKind::Downlifter(r)
            };
            set(app, o, "kind", m);
            app.end_gesture();
        }
        ui.add_space(24.0 * k);
        note(ui, &t("make.preset"), 50.0);
        let words = t(PRESETS[o.preset.min(PRESETS.len() - 1)].key);
        let (_, clicks) = MenuField::new(&words)
            .steppers(true)
            .name(&t("make.preset"))
            .size(240.0, 24.0)
            .id(Id::new("clip-make-preset"))
            .show(ui);
        let step = if clicks.next || clicks.open {
            Some((o.preset + 1) % PRESETS.len())
        } else if clicks.prev {
            Some((o.preset + PRESETS.len() - 1) % PRESETS.len())
        } else {
            None
        };
        if let Some(p) = step {
            o.preset = p;
            let mut m = make.clone();
            *m.kind.riser_mut() = (PRESETS[p].settings)();
            set(app, o, "preset", m.clone());
            app.end_gesture();
            relay(app, o, &m, PRESETS[p].bars, None);
        }
    });
}

/// The source line under the picture.
pub(super) fn source_line(app: &CantusApp, ui: &mut Ui, make: &Make) {
    let rate = app
        .project()
        .audio_pool
        .iter()
        .find(|s| {
            app.project()
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter())
                .any(|c| {
                    c.audio
                        .as_ref()
                        .is_some_and(|a| a.source == s.id && a.make.is_some())
                })
        })
        .map_or(48_000, |s| s.sample_rate.max(1));
    let secs = (make.from.1 - make.from.0) as f64 / f64::from(rate);
    note(
        ui,
        &tf(
            "make.source",
            &[
                ("secs", &format!("{secs:.1}")),
                ("len", &format!("{:.1}", make.seconds)),
            ],
        ),
        900.0,
    );
}

/// The voice and the silence, as indexes of their segmented controls.
pub(super) fn voice_index(v: MakeVoice) -> usize {
    match v {
        MakeVoice::Tape => 0,
        MakeVoice::Voice => 1,
    }
}

pub(super) fn relay_bars(app: &mut CantusApp, o: &Open, make: &Make, bars: u32) {
    relay(app, o, make, bars, None);
}

/// *Aim again*: the riser ends on the next target after its start.
pub(super) fn aim_again(app: &mut CantusApp, o: &Open, make: &Make, bars: u32) {
    let p = app.project();
    let Some(c) = p.track(o.track).and_then(|t| t.clip(o.clip)) else {
        return;
    };
    let after = c.start + Ticks(1);
    let head = app.engine.position();
    if let Some(end) = cantus_core::make::aim_end(p, after, head, o.aim) {
        relay(app, o, make, bars, Some(end));
    }
}

/// The picture: the bars, the rise, the cut on the target, the silence.
pub(super) fn picture(
    b: &mut crate::kit::Brush,
    r: Rect,
    s: &Style,
    make: &Make,
    bars: u32,
    target: Option<&str>,
) {
    crate::kit::well::paint(b, r, s, State::REST, None);
    let k = s.k;
    let inner = r.shrink(8.0 * k);
    let x0 = inner.left() + 30.0 * k;
    let x1 = inner.right() - 130.0 * k;
    let beats = (bars.max(1) * 4) as usize;
    for i in 0..=beats {
        let x = x0 + (x1 - x0) * i as f32 / beats as f32;
        let bar = i % 4 == 0;
        b.vline(
            x,
            inner.top(),
            inner.bottom(),
            if bar { 1.0 } else { 0.5 } * k,
            if bar { s.t.grid_bar } else { s.t.grid },
        );
    }
    let r_s = make.kind.riser();
    let fall = matches!(make.kind, MakeKind::Downlifter(_));
    let total = make.seconds.max(1e-6);
    let quiet = (r_s.silence_beats * make.beat_s / total).clamp(0.0, 1.0) as f32;
    let xq = x1 - (x1 - x0) * quiet;
    let (top, bottom) = (inner.top() + 24.0 * k, inner.bottom() - 18.0 * k);
    // The outline: the level, from its start to 0 dB (a fall: the other way).
    let mut up = Vec::new();
    let mut down = Vec::new();
    let mid = (top + bottom) / 2.0;
    for i in 0..=120 {
        let x = i as f64 / 120.0;
        let c = cantus_dsp::riser::curve(x, r_s.tension);
        let f = if fall { 1.0 - c } else { c };
        let db = f64::from(r_s.level_from_db) * (1.0 - f);
        let g = cantus_dsp::math::powf(10.0, db / 20.0) as f32;
        let px = x0 + (xq - x0) * x as f32;
        up.push(Pos2::new(px, mid - (mid - top) * 0.8 * g));
        down.push(Pos2::new(px, mid + (mid - top) * 0.8 * g));
    }
    b.between(
        &up,
        &down,
        crate::kit::color::with_alpha(s.t.text_dim, 0.25),
    );
    // The rise of the pitch along the curve.
    let pts: Vec<Pos2> = (0..=120)
        .map(|i| {
            let x = i as f64 / 120.0;
            let c = cantus_dsp::riser::curve(x, r_s.tension) as f32;
            let y = if fall {
                top + (bottom - top) * c
            } else {
                bottom - (bottom - top) * c
            };
            Pos2::new(x0 + (xq - x0) * x as f32, y)
        })
        .collect();
    b.polyline(&pts, 2.4 * k, s.t.selection);
    if quiet > 0.0 {
        b.rect(
            Rect::from_min_max(Pos2::new(xq, inner.top()), Pos2::new(x1, inner.bottom())),
            Fill::Solid(crate::kit::color::with_alpha(s.t.grid_bar, 0.35)),
        );
    }
    b.vline(x1, inner.top(), inner.bottom(), 2.0 * k, s.t.playhead);
    let st = if fall { -r_s.semitones } else { r_s.semitones };
    let _ = text::paint(
        b,
        Rect::from_min_size(
            Pos2::new(xq - 80.0 * k, inner.top()),
            Vec2::new(76.0 * k, 20.0 * k),
        ),
        &Text::new(&format!("{st:+.0} st"), Role::Value, s.t.selection).align(Align2::RIGHT_CENTER),
        s.tk(),
    );
    if let Some(name) = target {
        let _ = text::paint(
            b,
            Rect::from_min_max(
                Pos2::new(x1 + 8.0 * k, inner.top()),
                Pos2::new(inner.right(), inner.top() + 22.0 * k),
            ),
            &Text::new(name, Role::Label, s.t.readout).align(Align2::LEFT_CENTER),
            s.tk(),
        );
    }
}
