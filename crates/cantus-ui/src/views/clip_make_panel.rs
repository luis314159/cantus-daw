//! r46:clip-make — the *Make…* panel (ADR 0180 §5, the mock-up in `docs/round46/clip-make/`),
//! a kit floating window over a dimmed room: movable, resizable, never smaller than its
//! groups. The title carries the source; the six kinds as tabs; the presets (the factory's
//! and the user's, *Save…*); the picture (`clip_make_picture`); *Listen to* the result or
//! the source; the kind's groups (`clip_make_rows`); the status and the keys. Every change
//! is one `SetClipMake` (a knob's or the curve handle's drag one undo step).

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::menu::Item;
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::widgets::MenuField;
use crate::kit::{with_brush, Fill, Style};
use crate::views::audio_parts as parts;
use cantus_core::make::{Aim, Kind, Make, MakeKind};
use cantus_core::{ClipId, Command, MergeKey, Ticks, TrackId};
use egui::{Align2, Id, Pos2, Rect, Sense, Ui, Vec2};
use std::cell::RefCell;

/// The window at 100 %: its default and its least (every group whole).
pub const SIZE: Vec2 = Vec2::new(1_150.0, 660.0);
pub const MIN: Vec2 = Vec2::new(1_130.0, 650.0);
/// The body's least width (every group whole: the riser's six, 1 090 pt), inside the
/// window's 20-pt margins.
pub const BODY_MIN: f32 = 1_090.0;

#[derive(Clone, Debug)]
pub(super) struct Open {
    pub(super) track: TrackId,
    pub(super) clip: ClipId,
    /// Made by this opening: *Cancel* takes it away again (one undo step).
    pub(super) fresh: bool,
    pub(super) aim: Aim,
    /// The preset shown (factory first, then the user's), per the kind open.
    pub(super) preset: usize,
    /// *Listen to*: the source rather than the result.
    pub(super) source: bool,
    /// The list open: its field's id and where it is drawn.
    pub(super) list: Option<(&'static str, Rect, u64)>,
    /// A word for the status line (a preset saved).
    pub(super) note: Option<String>,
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
            source: false,
            list: None,
            note: None,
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

/// Lay `kind` for the clip's selection (its anchor), `bars` long when it is measured in
/// bars, ending on `end` when given: the clip's place and length and the make, one step.
pub(super) fn relay(
    app: &mut CantusApp,
    o: &Open,
    make: &Make,
    kind: MakeKind,
    bars: u32,
    end: Option<Ticks>,
) {
    let _ = make;
    crate::clip_make::lay_kind(app, o.track, o.clip, o.aim, kind, bars, end);
}

/// *Aim again*: the made clip ends on the next target (by the panel's *Ends on*) after its
/// start, its length kept — one step.
pub(super) fn aim_again(app: &mut CantusApp, o: &Open, make: &Make, bars: u32) {
    let p = app.project();
    let Some(c) = p.track(o.track).and_then(|t| t.clip(o.clip)) else {
        return;
    };
    let after = c.start + Ticks(1);
    let head = app.engine.position();
    if let Some(end) = cantus_core::make::aim_end(p, after, head, o.aim) {
        relay(app, o, make, make.kind.clone(), bars, Some(end));
    }
}

/// The clip's length in bars (rounded, at least one).
pub(super) fn bars_of(app: &CantusApp, o: &Open) -> u32 {
    let p = app.project();
    let bar = p.time_signature.ticks_per_bar().0.max(1);
    p.track(o.track)
        .and_then(|t| t.clip(o.clip))
        .map_or(1, |c| ((c.length.0 + bar / 2) / bar).max(1) as u32)
}

/// "9.1": the bar and beat of `tick`.
pub(super) fn bar_beat(app: &CantusApp, tick: Ticks) -> String {
    let (bar, beat, _) = app.project().time_signature.bbt(tick);
    format!("{bar}.{beat}")
}

/// A number with the interface's decimal sign ("1,9" in Spanish).
pub(super) fn decimal(v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    if crate::i18n::locale() == crate::i18n::Locale::Es {
        s.replace('.', ",")
    } else {
        s
    }
}

/// A field that opens a list: `words` shown, `items` offered; the one chosen.
pub(super) fn list(
    ui: &mut Ui,
    o: &mut Open,
    id: &'static str,
    rect: Rect,
    words: &str,
    items: &[String],
) -> Option<usize> {
    let s = Style::current();
    let open = o.list.is_some_and(|(i, _, _)| i == id);
    let (_, clicks) = MenuField::new(words)
        .open(open)
        .id(Id::new(("clip-make-field", id)))
        .show_at(ui, rect);
    let ctx = ui.ctx().clone();
    if clicks.open {
        o.list = if open {
            None
        } else {
            Some((id, rect, ctx.cumulative_pass_nr()))
        };
        return None;
    }
    if !open {
        return None;
    }
    let rows: Vec<Item<'_>> = items.iter().map(|w| Item::action(Src::Str(w))).collect();
    let d = crate::kit::menu::dropdown(
        &ctx,
        Id::new(("clip-make-list", id)),
        egui::Order::Tooltip,
        rect,
        &rows,
        rect.width() / s.k,
        |_, _| {},
    );
    let since = o.list.map_or(0, |(_, _, at)| at);
    let away = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !d.sheet.contains(p) && !rect.contains(p))
    });
    if d.clicks.clicked.is_some()
        || ctx.input(|i| i.key_pressed(egui::Key::Escape))
        || (away && ctx.cumulative_pass_nr() > since)
    {
        o.list = None;
    }
    d.clicks.clicked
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
    crate::kit::dialog::scrim_layer(ctx);
    let (mut done, mut cancel) = (false, false);
    let screen = ctx.content_rect();
    crate::kit::dialog::window(t("make.title"))
        .id(Id::new("cantus-clip-make"))
        .resizable(true)
        .default_size(SIZE * s.k)
        .min_size(MIN * s.k)
        .max_size(screen.size() - Vec2::splat(16.0))
        .default_pos(screen.center() - SIZE * s.k * 0.5)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0 * s.k, 8.0 * s.k);
            if title(app, ui, &make) {
                done = true;
            }
            super::clip_make_rows::body(app, ui, &mut o, &make);
            let (c, d) = footer(app, ui, &mut o, &make);
            cancel |= c;
            done |= d;
        });
    let typing = ctx.egui_wants_keyboard_input() || crate::kit::field::active(ctx);
    let escape = !typing && o.list.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape));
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

/// «Crear…  de «Voz principal», 5.1 – 6.1 · 1,9 s · mono» and the close key; whether it was
/// clicked.
fn title(app: &CantusApp, ui: &mut Ui, make: &Make) -> bool {
    let s = Style::current();
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), s.s(38.0)), Sense::hover());
    let close = Rect::from_center_size(
        Pos2::new(rect.right() - s.s(12.0), rect.center().y),
        Vec2::splat(s.s(24.0)),
    );
    let resp = ui.interact(close, ui.id().with("clip-make-close"), Sense::click());
    let hot = resp.hovered();
    let sub = subtitle(app, make);
    with_brush(ui.painter(), |b| {
        let tt = Text::key("make.title", Role::Title, s.t.text).align(Align2::LEFT_CENTER);
        let head = Rect::from_min_max(rect.min, Pos2::new(close.left(), rect.bottom()));
        let right =
            text::paint(b, head, &tt, s.tk() * 15.0 / 13.0).map_or(head.left(), |p| p.rect.right());
        let rest = Rect::from_min_max(
            Pos2::new(right + s.s(12.0), rect.top()),
            Pos2::new(close.left() - s.s(8.0), rect.bottom()),
        );
        let st = Text::new(&sub, Role::Body, s.t.text_dim)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, rest, &st, s.tk());
        if hot {
            let wash = crate::kit::color::with_alpha(s.t.text, 0.10);
            b.rrect(close, s.s(4.0), Fill::Solid(wash));
        }
        let c = close.center();
        let (a, w) = (s.s(5.0), s.s(1.6));
        let ink = if hot { s.t.text } else { s.t.text_dim };
        b.segment(c - Vec2::splat(a), c + Vec2::splat(a), w, ink, true);
        b.segment(c + Vec2::new(-a, a), c + Vec2::new(a, -a), w, ink, true);
    });
    resp.clicked()
}

/// «de «Voz principal», 5.1 – 6.1 · 1,9 s · mono»: the source, where its window plays, how
/// long it is and its channels.
pub(super) fn subtitle(app: &CantusApp, make: &Make) -> String {
    let p = app.project();
    let found = p.tracks.iter().flat_map(|t| t.clips.iter()).find_map(|c| {
        let a = c.audio.as_ref()?;
        (a.make.as_deref() == Some(make))
            .then(|| p.audio_source(a.source))
            .flatten()
    });
    let (name, rate, ch) = found.map_or((String::new(), 48_000, 1), |s| {
        (s.name.clone(), s.sample_rate, s.channels)
    });
    let ch = if ch > 1 {
        t("make.stereo")
    } else {
        t("make.mono")
    };
    let at = window_at(app, make)
        .map(|(a, b)| format!("{} – {} · ", bar_beat(app, a), bar_beat(app, b)))
        .unwrap_or_default();
    tf(
        "make.subtitle",
        &[
            ("name", &name),
            ("at", &at),
            ("secs", &decimal(make.window_s(rate), 1)),
            ("ch", &ch),
        ],
    )
}

/// Where the window a make reads plays in the song (`clip_make::window_at`).
pub(super) fn window_at(app: &CantusApp, make: &Make) -> Option<(Ticks, Ticks)> {
    crate::clip_make::window_at(app.project(), make)
}

/// The status with its dot, *Listen*, and *Cancel* / *Create* (a fresh clip) or *Close*.
fn footer(app: &mut CantusApp, ui: &mut Ui, o: &mut Open, make: &Make) -> (bool, bool) {
    let s = Style::current();
    let k = s.k;
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0 * k), Sense::hover());
    let buttons = Rect::from_min_max(Pos2::new(rect.right() - 430.0 * k, rect.top()), rect.max);
    let busy = app.engine.samples.loading();
    let words = o.note.clone().unwrap_or_else(|| {
        t(if busy {
            "make.status.rendering"
        } else {
            "make.status.ready"
        })
    });
    with_brush(ui.painter(), |b| {
        let dot = Pos2::new(rect.left() + 6.0 * k, rect.center().y);
        let ink = if busy { s.t.readout } else { s.t.selection };
        b.circle(dot, 4.0 * k, Fill::Solid(ink));
        let r = Rect::from_min_max(
            Pos2::new(rect.left() + 18.0 * k, rect.top()),
            Pos2::new(buttons.left() - 12.0 * k, rect.bottom()),
        );
        let words = Text::new(&words, Role::Body, s.t.text_dim)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, r, &words, s.tk());
    });
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(buttons)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let mut cancel = false;
    let done = if o.fresh {
        let d = parts::button(&mut child, &t("make.create"), true, true, 126.0).clicked();
        child.add_space(8.0 * k);
        cancel = parts::button(&mut child, &t("make.cancel"), false, true, 100.0).clicked();
        d
    } else {
        parts::button(&mut child, &t("make.close"), true, true, 100.0).clicked()
    };
    child.add_space(8.0 * k);
    if parts::button(&mut child, &t("make.listen"), false, true, 130.0).clicked() {
        listen(app, o, make);
    }
    (cancel, done)
}

/// *Listen*: the result (the clip's render) or the source window, as *Listen to* says,
/// through the browser's preview voice.
pub fn listen_data(
    app: &CantusApp,
    track: TrackId,
    clip: ClipId,
    source: bool,
) -> Option<std::sync::Arc<cantus_core::SampleData>> {
    let make = crate::clip_make::made(app, track, clip)?;
    if source {
        source_window(app, track, clip, &make)
    } else {
        app.engine.samples.make_render(clip)
    }
}

pub(super) fn listen(app: &mut CantusApp, o: &Open, make: &Make) {
    let _ = make;
    if let Some(d) = listen_data(app, o.track, o.clip, o.source) {
        app.engine.preview(Some((d, 0.8)));
    }
}

/// The source window the make reads, as samples (the *Source* side of *Listen to*).
fn source_window(
    app: &CantusApp,
    track: TrackId,
    clip: ClipId,
    make: &Make,
) -> Option<std::sync::Arc<cantus_core::SampleData>> {
    let p = app.project();
    let a = p.track(track)?.clip(clip)?.audio.clone()?;
    let src = p.audio_source(a.source)?;
    let path = app.engine.samples.resolve(&src.path);
    let d = cantus_engine::SampleCache::decode_source(&path).ok()?;
    let ch = usize::from(d.channels.max(1));
    let (a0, b0) = (make.from.0.max(0) as usize, make.from.1.max(0) as usize);
    let frames: Vec<f32> = d
        .frames
        .get(a0 * ch..(b0 * ch).min(d.frames.len()))?
        .to_vec();
    Some(std::sync::Arc::new(cantus_core::SampleData {
        stream: None,
        rate: d.rate,
        channels: d.channels,
        frames: frames.into(),
    }))
}

/// The presets of `kind`: the factory's names, then the user's.
pub(super) fn preset_names(kind: Kind) -> (Vec<String>, Vec<cantus_core::make::UserPreset>) {
    let mine = crate::clip_make_presets::load(&crate::clip_make_presets::dir(), kind);
    let mut names: Vec<String> = kind.presets().iter().map(|p| t(p.key)).collect();
    names.extend(mine.iter().map(|p| p.name.clone()));
    (names, mine)
}

/// *Save…*: the settings as a user preset of the kind, under a fresh name, said.
pub(super) fn save_preset(app: &CantusApp, o: &mut Open, make: &Make) {
    let kind = make.kind.kind();
    let dir = crate::clip_make_presets::dir();
    let name = crate::clip_make_presets::fresh_name(&dir, kind, &t("make.preset.mine"));
    let preset = cantus_core::make::UserPreset {
        name: name.clone(),
        bars: bars_of(app, o),
        make: make.kind.clone(),
    };
    o.note = Some(match crate::clip_make_presets::save(&dir, preset) {
        Ok(()) => tf("make.preset.saved", &[("name", &name)]),
        Err(e) => tf("make.preset.failed", &[("why", &e)]),
    });
    let (names, _) = preset_names(kind);
    o.preset = names.iter().position(|n| *n == name).unwrap_or(0);
}
