//! The Grooves panel drawn with the kit (ADR 0178; the owner's mock-up
//! `docs/round46/grooves/panel-125.png`): the search with *Mine* and the import beside it,
//! the filters (metre, feel, the song's tempo; the section; the intensity), the
//! list ([`super::grooves_rows`]) and the foot (what the preview plays through, stop, the
//! loop, the tempo, how to place).

use super::grooves::METERS;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{with_brush, Fill, Style};
use cantus_core::drumgroove::SectionKind;
use cantus_core::TimeSignature;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Response, Sense, Ui};

pub(super) use super::grooves_rows::drag_feedback;

/// What a frame of the pane asked for.
#[derive(Default)]
pub(super) struct Picked {
    /// A row's button: hear it (or stop it).
    pub preview: Option<String>,
    /// A row double-clicked: place it at the playhead.
    pub place: Option<String>,
    /// A row's drag began.
    pub started: Option<String>,
}

pub(super) const PAD: f32 = 8.0;
const FIELD: f32 = 26.0;
const CHIP: f32 = 22.0;
const FOOT: f32 = 98.0;

/// A chip: its words (and a value after them, with a ▾ when it opens a choice), lit `on`.
/// Sized to its words; returns its response and rect.
pub(super) fn chip(
    ui: &mut Ui,
    s: &Style,
    at: egui::Pos2,
    id: Id,
    label: &str,
    value: Option<&str>,
    on: bool,
) -> (Response, Rect) {
    let k = s.k;
    let l = Text::new(
        label,
        Role::Control,
        if on { s.t.primary_ink } else { s.t.text_dim },
    );
    let v = value.map(|v| Text::new(v, Role::Control, s.t.text));
    let lw = text::measure(ui.ctx(), &l, s.tk()).x;
    let vw = v
        .as_ref()
        .map(|v| text::measure(ui.ctx(), v, s.tk()).x + 5.0 * k + 12.0 * k);
    let w = lw + vw.unwrap_or(0.0) + 16.0 * k;
    let rect = Rect::from_min_size(at, vec2(w, s.d(CHIP)));
    let resp = ui.interact(rect, id, Sense::click());
    let hot = resp.hovered();
    with_brush(ui.painter(), |b| {
        let r = rect.height() * 0.5;
        if on {
            b.rrect(rect, r, Fill::Solid(s.t.selection));
        } else {
            b.rrect(
                rect,
                r,
                Fill::Solid(if hot { s.t.menu_hover } else { s.t.well }),
            );
            b.rrect_stroke(b.snap_rect(rect), r, b.px(), s.t.edge.gamma_multiply(0.5));
        }
        let lr = Rect::from_min_size(
            pos2(rect.left() + 8.0 * k, rect.top()),
            vec2(lw + 1.0, rect.height()),
        );
        let _ = text::paint(b, lr, &l.align(Align2::LEFT_CENTER), s.tk());
        if let Some(v) = &v {
            let vr = Rect::from_min_max(
                pos2(lr.right() + 5.0 * k, rect.top()),
                pos2(rect.right() - 14.0 * k, rect.bottom()),
            );
            let _ = text::paint(b, vr, &(*v).align(Align2::LEFT_CENTER), s.tk());
            let g = Rect::from_center_size(
                pos2(rect.right() - 9.0 * k, rect.center().y),
                vec2(8.0 * k, 8.0 * k),
            );
            glyph::paint(b, g, Glyph::Down, s.t.text_dim);
        }
    });
    (resp, rect)
}

/// A chip's width for its words, as [`chip`] lays it out (to wrap a row before drawing it).
fn chip_width(ctx: &egui::Context, s: &Style, label: &str, value: Option<&str>) -> f32 {
    let k = s.k;
    let lw = text::measure(ctx, &Text::new(label, Role::Control, s.t.text_dim), s.tk()).x;
    let vw = value.map(|v| {
        text::measure(ctx, &Text::new(v, Role::Control, s.t.text), s.tk()).x + 5.0 * k + 12.0 * k
    });
    lw + vw.unwrap_or(0.0) + 16.0 * k
}

fn meter_text(m: Option<TimeSignature>) -> String {
    match m {
        Some(m) => m.to_string(),
        None => t("grooves.filter.all"),
    }
}

/// The next value of a filter that cycles through `all` and `None`.
fn cycle<T: Copy + PartialEq>(now: Option<T>, all: &[T]) -> Option<T> {
    match now.and_then(|v| all.iter().position(|x| *x == v)) {
        None => all.first().copied(),
        Some(i) if i + 1 < all.len() => Some(all[i + 1]),
        Some(_) => None,
    }
}

pub(super) fn pane(app: &mut CantusApp, ui: &mut Ui) -> Picked {
    let s = Style::current();
    let k = s.k;
    let full = ui.available_rect_before_wrap();
    ui.allocate_rect(full, Sense::hover());
    with_brush(ui.painter(), |b| b.rect(full, Fill::Solid(s.t.panel)));
    let mut out = Picked::default();
    // ---- the search, *Mine* and the import, one row (the dock's tab names the pane) -------
    let row_top = full.top() + PAD * k;
    let row_h = s.d(FIELD);
    let imp = Rect::from_min_size(
        pos2(
            full.right() - PAD * k - 26.0 * k,
            row_top + (row_h - 24.0 * k) * 0.5,
        ),
        vec2(26.0 * k, 24.0 * k),
    );
    let ir = ui.interact(imp, Id::new("grooves-import"), Sense::click());
    with_brush(ui.painter(), |b| {
        let fill = if ir.hovered() {
            s.t.menu_hover
        } else {
            s.t.well
        };
        b.rrect(imp, s.r(4.0), Fill::Solid(fill));
        let g = Rect::from_center_size(imp.center(), vec2(12.0 * k, 12.0 * k));
        glyph::paint(b, g, Glyph::Down, s.t.text);
    });
    if ir.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.import"),
            &t("grooves.import.tip"),
            Caps::NONE,
        );
    }
    if ir.clicked() {
        super::grooves_save::import_dialog(app);
    }
    let mine_w = {
        let l = Text::key("grooves.mine", Role::Control, s.t.text);
        text::measure(ui.ctx(), &l, s.tk()).x + 16.0 * k
    };
    let mine_at = pos2(
        imp.left() - 6.0 * k - mine_w,
        row_top + (row_h - s.d(CHIP)) * 0.5,
    );
    let (mr, _) = chip(
        ui,
        &s,
        mine_at,
        Id::new("grooves-mine"),
        &t("grooves.mine"),
        None,
        app.grooves.mine,
    );
    if mr.clicked() {
        app.grooves.mine = !app.grooves.mine;
    }
    if mr.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.mine"),
            &t("grooves.mine.tip"),
            Caps::NONE,
        );
    }
    let field = Rect::from_min_max(
        pos2(full.left() + PAD * k, row_top),
        pos2(mine_at.x - 6.0 * k, row_top + row_h),
    );
    let _ = super::link_picker::search_field(
        ui,
        &mut app.grooves.text,
        Id::new("cantus-grooves-search"),
        "grooves.search",
        &s,
        field,
        false,
    );
    // ---- the filters ---------------------------------------------------------------------
    let mut x = full.left() + PAD * k;
    let mut y = field.bottom() + 8.0 * k;
    let bpm = app.project().tempo_bpm;
    let feel_word = |f: Option<&'static str>| match f {
        None => t("grooves.filter.all"),
        Some(f) => t(&format!("grooves.feel.{f}")),
    };
    let meters: Vec<TimeSignature> = METERS
        .iter()
        .map(|(n, d)| TimeSignature::new(*n, *d))
        .collect();
    let (r, rect) = chip(
        ui,
        &s,
        pos2(x, y),
        Id::new("grooves-meter"),
        &t("grooves.filter.meter"),
        Some(&meter_text(app.grooves.meter)),
        false,
    );
    if r.clicked() {
        app.grooves.meter = cycle(app.grooves.meter, &meters);
    }
    if r.secondary_clicked() {
        app.grooves.meter = None;
    }
    if r.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.filter.meter"),
            &t("grooves.filter.cycle_tip"),
            Caps::NONE,
        );
    }
    x = rect.right() + 6.0 * k;
    let feels = ["straight", "swing", "shuffle"];
    // A narrow pane (a tab beside the browser) wraps the row: no chip runs off its edge.
    let right = full.right() - PAD * k;
    let fw = chip_width(
        ui.ctx(),
        &s,
        &t("grooves.filter.feel"),
        Some(&feel_word(app.grooves.feel)),
    );
    if x + fw > right {
        x = full.left() + PAD * k;
        y += s.d(CHIP) + 5.0 * k;
    }
    let (r, rect) = chip(
        ui,
        &s,
        pos2(x, y),
        Id::new("grooves-feel"),
        &t("grooves.filter.feel"),
        Some(&feel_word(app.grooves.feel)),
        false,
    );
    if r.clicked() {
        app.grooves.feel = cycle(app.grooves.feel, &feels);
    }
    if r.secondary_clicked() {
        app.grooves.feel = None;
    }
    if r.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.filter.feel"),
            &t("grooves.filter.cycle_tip"),
            Caps::NONE,
        );
    }
    x = rect.right() + 6.0 * k;
    let tempo_value = if app.grooves.near_tempo {
        format!("≈ {}", bpm.round())
    } else {
        t("grooves.filter.all")
    };
    let tw = chip_width(ui.ctx(), &s, &t("grooves.filter.tempo"), Some(&tempo_value));
    if x + tw > right {
        x = full.left() + PAD * k;
        y += s.d(CHIP) + 5.0 * k;
    }
    let (r, _) = chip(
        ui,
        &s,
        pos2(x, y),
        Id::new("grooves-tempo"),
        &t("grooves.filter.tempo"),
        Some(&tempo_value),
        false,
    );
    if r.clicked() {
        app.grooves.near_tempo = !app.grooves.near_tempo;
    }
    if r.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.filter.tempo"),
            &tf("grooves.filter.tempo_tip", &[("bpm", &bpm.round())]),
            Caps::NONE,
        );
    }
    // The section: all, or one kind.
    x = full.left() + PAD * k;
    y += s.d(CHIP) + 8.0 * k;
    let mut kinds: Vec<(Option<SectionKind>, String)> = vec![(None, t("grooves.filter.every"))];
    kinds.extend(
        SectionKind::ALL
            .iter()
            .map(|k| (Some(*k), t(&k.label_key()))),
    );
    for (i, (kind, word)) in kinds.iter().enumerate() {
        let w =
            text::measure(ui.ctx(), &Text::new(word, Role::Control, s.t.text), s.tk()).x + 16.0 * k;
        if x + w > full.right() - PAD * k {
            x = full.left() + PAD * k;
            y += s.d(CHIP) + 5.0 * k;
        }
        let (r, rect) = chip(
            ui,
            &s,
            pos2(x, y),
            Id::new(("grooves-kind", i)),
            word,
            None,
            app.grooves.kind == *kind,
        );
        if r.clicked() {
            app.grooves.kind = *kind;
        }
        if r.hovered() {
            hint::set_text(ui.ctx(), word, &t("grooves.filter.kind_tip"), Caps::NONE);
        }
        x = rect.right() + 5.0 * k;
    }
    y += s.d(CHIP) + 9.0 * k;
    intensity(app, ui, &s, pos2(full.left() + PAD * k, y));
    y += 18.0 * k;
    with_brush(ui.painter(), |b| {
        b.hline(full.left(), full.right(), y, b.px(), s.t.lip)
    });
    // ---- the list and the foot -----------------------------------------------------------
    let foot = Rect::from_min_max(pos2(full.left(), full.bottom() - FOOT * k), full.max);
    let note_h = if app.grooves.note.is_some() || !app.grooves.missing.is_empty() {
        20.0 * k
    } else {
        0.0
    };
    let area = Rect::from_min_max(
        pos2(full.left(), y + 4.0 * k),
        pos2(full.right(), foot.top() - note_h),
    );
    if area.height() > 40.0 * k {
        super::grooves_rows::list(app, ui, &s, area, &mut out);
    }
    if note_h > 0.0 {
        let words = match &app.grooves.note {
            Some(n) => n.clone(),
            None => {
                let names: Vec<String> = app
                    .grooves
                    .missing
                    .iter()
                    .map(|r| t(&r.label_key()))
                    .collect();
                tf("grooves.missing", &[("roles", &names.join(", "))])
            }
        };
        let nr = Rect::from_min_max(
            pos2(full.left() + PAD * k, foot.top() - note_h),
            pos2(full.right() - PAD * k, foot.top()),
        );
        with_brush(ui.painter(), |b| {
            let tx = Text::new(&words, Role::Label, s.t.text_dim)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, nr, &tx, s.tk());
        });
    }
    footer(app, ui, &s, foot);
    out
}

/// The intensity: five bars, a range lit; a click keeps one, Shift+click stretches the
/// range to it, a click on the only one lit lets every intensity through.
fn intensity(app: &mut CantusApp, ui: &mut Ui, s: &Style, at: egui::Pos2) {
    let k = s.k;
    let label =
        Text::key("grooves.filter.intensity", Role::Label, s.t.text_dim).align(Align2::LEFT_CENTER);
    let lw = text::measure(ui.ctx(), &label, s.tk()).x;
    let (lo, hi) = app.grooves.intensity.unwrap_or((1, 5));
    let bx = at.x + lw + 10.0 * k;
    let shift = ui.input(|i| i.modifiers.shift);
    for i in 1..=5u8 {
        let hh = (5.0 + (i - 1) as f32 * 2.6) * k;
        let r = Rect::from_min_max(
            pos2(bx + (i - 1) as f32 * 12.0 * k, at.y + 12.0 * k - hh),
            pos2(bx + (i - 1) as f32 * 12.0 * k + 8.0 * k, at.y + 12.0 * k),
        );
        let hit = Rect::from_min_max(
            pos2(r.left() - 2.0 * k, at.y),
            pos2(r.right() + 2.0 * k, at.y + 14.0 * k),
        );
        let resp = ui.interact(hit, Id::new(("grooves-intensity", i)), Sense::click());
        if resp.clicked() {
            app.grooves.intensity = match app.grooves.intensity {
                Some((a, b)) if shift => Some((a.min(i), b.max(i))),
                Some((a, b)) if a == i && b == i => None,
                _ => Some((i, i)),
            };
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                &t("grooves.filter.intensity"),
                &t("grooves.filter.intensity_tip"),
                Caps::NONE,
            );
        }
        let on = app.grooves.intensity.is_some() && i >= lo && i <= hi;
        with_brush(ui.painter(), |b| {
            b.rrect(
                r,
                s.r(1.0),
                Fill::Solid(if on { s.t.selection } else { s.t.grid_bar }),
            );
        });
    }
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            Rect::from_min_size(at, vec2(lw + 1.0, 14.0 * k)),
            &label,
            s.tk(),
        );
        let words = if app.grooves.intensity.is_some() {
            format!("{lo} – {hi}")
        } else {
            t("grooves.filter.all")
        };
        let v = Text::new(&words, Role::Value, s.t.text).align(Align2::LEFT_CENTER);
        let _ = text::paint(
            b,
            Rect::from_min_size(pos2(bx + 66.0 * k, at.y), vec2(60.0 * k, 14.0 * k)),
            &v,
            s.tk(),
        );
    });
}

/// The list of what the preview plays through, under (or over) its chip: a new Tympanum,
/// then every drum track of the song; the one in use ticked. Esc or a click elsewhere
/// closes it.
fn through_list(app: &mut CantusApp, ctx: &egui::Context, anchor: Rect) {
    use super::grooves::Through;
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let tracks: Vec<(cantus_core::TrackId, String)> = app
        .project()
        .tracks
        .iter()
        .filter(|t| crate::grooves::is_drum_track(t))
        .map(|t| {
            (
                t.id,
                format!(
                    "{} · {}",
                    t.name,
                    crate::swap::instrument_name(&t.instrument)
                ),
            )
        })
        .collect();
    let current = app.groove_preview_track();
    let fresh = t("grooves.through_fresh");
    fn row(label: Src<'_>, on: bool) -> Item<'_> {
        Item::Action {
            label,
            check: Check::Radio(on),
            shortcut: None,
            submenu: false,
            enabled: true,
        }
    }
    let mut items = vec![row(Src::Str(&fresh), current.is_none())];
    items.extend(
        tracks
            .iter()
            .map(|(id, w)| row(Src::Str(w), current == Some(*id))),
    );
    let d = crate::kit::menu::dropdown(
        ctx,
        Id::new("cantus-grooves-through"),
        egui::Order::Foreground,
        anchor,
        &items,
        220.0,
        |_, _| {},
    );
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if let Some(i) = d.clicks.clicked {
        close = true;
        let through = match i {
            0 => Through::Fresh,
            i => Through::Track(tracks[i - 1].0),
        };
        app.set_groove_preview_through(through);
    }
    let elsewhere = ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !d.sheet.contains(p) && !anchor.contains(p))
    });
    if elsewhere {
        close = true;
    }
    if close {
        app.grooves.through_open = false;
    }
}

/// The foot: what the preview plays through, stop, the loop, the song's tempo; how to place.
fn footer(app: &mut CantusApp, ui: &mut Ui, s: &Style, r: Rect) {
    let k = s.k;
    let on = app.grooves.preview.playing.is_some();
    let stop = Rect::from_center_size(
        pos2(r.left() + 22.0 * k, r.top() + 44.0 * k),
        vec2(22.0 * k, 22.0 * k),
    );
    let sr = ui.interact(stop, Id::new("grooves-stop"), Sense::click());
    if sr.clicked() && on {
        app.stop_groove_preview();
    }
    if sr.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("grooves.stop"),
            &t("grooves.stop.tip"),
            Caps::NONE,
        );
    }
    // The tempo the preview plays at: the song's at the playhead (review r46 A4).
    let bpm = app.groove_preview_bpm();
    with_brush(ui.painter(), |b| {
        b.rect(r, Fill::Solid(s.t.toolbar));
        b.hline(r.left(), r.right(), r.top(), b.px(), s.t.lip);
        let row = |y: f32, h: f32| {
            Rect::from_min_max(
                pos2(r.left() + PAD * k, r.top() + y * k),
                pos2(r.right() - PAD * k, r.top() + (y + h) * k),
            )
        };
        let fill: Color32 = if on { s.t.selection } else { s.t.well };
        b.circle(stop.center(), stop.width() * 0.5, Fill::Solid(fill));
        let g = Rect::from_center_size(stop.center(), vec2(10.0 * k, 10.0 * k));
        glyph::paint(
            b,
            g,
            Glyph::Stop,
            if on { s.t.primary_ink } else { s.t.text_dim },
        );
        let lp = Rect::from_min_size(
            pos2(stop.right() + 8.0 * k, stop.top()),
            vec2(26.0 * k, 22.0 * k),
        );
        b.rrect(lp, s.r(4.0), Fill::Solid(s.t.well));
        glyph::paint(
            b,
            Rect::from_center_size(lp.center(), vec2(12.0 * k, 12.0 * k)),
            Glyph::Loop,
            s.t.text,
        );
        let bt = format!("{} BPM", bpm.round());
        let tr = Rect::from_min_max(
            pos2(lp.right() + 10.0 * k, stop.top()),
            pos2(r.right() - PAD * k, stop.bottom()),
        );
        let tv = Text::new(&bt, Role::Value, s.t.text).align(Align2::LEFT_CENTER);
        let tw = text::measure(b.ctx(), &tv, s.tk()).x;
        let _ = text::paint(b, tr, &tv, s.tk());
        let song = Text::key("grooves.song_tempo", Role::Label, s.t.text_dim)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(
            b,
            Rect::from_min_max(pos2(tr.left() + tw + 6.0 * k, tr.top()), tr.max),
            &song,
            s.tk(),
        );
        // How to place, one gesture a line (a narrow pane keeps every word).
        for (i, key) in ["grooves.how", "grooves.how2"].into_iter().enumerate() {
            let how = Text::key(key, Role::Label, s.t.text_dim)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, row(60.0 + i as f32 * 16.0, 16.0), &how, s.tk());
        }
    });
    // *Heard on*: the track the preview plays through, as a list (the mock's «Batería
    // Tympanum · Studio ▾»): a new Tympanum, or any drum track of the song.
    let at = pos2(r.left() + PAD * k, r.top() + 5.0 * k);
    let label = t("grooves.through");
    let (full_words, short_words) = match app
        .groove_preview_track()
        .and_then(|t| app.project().track(t))
    {
        Some(tr) => (
            format!(
                "{} · {}",
                tr.name,
                crate::swap::instrument_name(&tr.instrument)
            ),
            tr.name.clone(),
        ),
        None => (t("grooves.through_fresh"), t("grooves.through_fresh")),
    };
    let room = r.width() - 2.0 * PAD * k;
    let value = if chip_width(ui.ctx(), s, &label, Some(&full_words)) <= room {
        full_words
    } else {
        short_words
    };
    let (cr, crect) = chip(
        ui,
        s,
        at,
        Id::new("grooves-through"),
        &label,
        Some(&value),
        false,
    );
    if cr.clicked() {
        app.grooves.through_open = !app.grooves.through_open;
    }
    if cr.hovered() {
        hint::set_text(ui.ctx(), &label, &t("grooves.through_tip"), Caps::NONE);
    }
    if app.grooves.through_open {
        through_list(app, ui.ctx(), crect);
    }
}
