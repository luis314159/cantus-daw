//! *Save as groove* (ADR 0178 §8): a piano-roll selection or a clip kept in the user's
//! library — its name, style, section and tags asked in a small panel — under *Mine*,
//! across projects. Also a saved groove's menu (edit, export as `.mid`, show the file,
//! delete) and a `.mid` read in as one.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::glyph::Glyph;
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{with_brush, Style};
use cantus_core::drumgroove::{DrumGroove, Feel, GrooveMeta, SectionKind, TempoRange};
use cantus_core::drumgroove_capture::{capture, Played};
use cantus_core::drumgroove_lib::STYLES;
use cantus_core::{ClipId, Ticks, TrackId};
use egui::{pos2, vec2, Align2, Context, Id, Key, Rect, Sense};

/// The panel's state while it asks.
#[derive(Clone, Debug, PartialEq)]
pub struct Saving {
    /// The groove captured (or the saved one being edited).
    pub groove: DrumGroove,
    pub name: String,
    /// A built-in style's id, or none.
    pub style: Option<String>,
    pub kind: SectionKind,
    pub tags: String,
    /// The keys no role was found for (left out; said).
    pub unknown: Vec<u8>,
    /// Editing a saved groove (its id) rather than saving a new one.
    pub editing: Option<String>,
    fresh: bool,
}

fn ask(app: &mut CantusApp, groove: DrumGroove, unknown: Vec<u8>, editing: Option<String>) {
    let style = Some(groove.meta.style.clone()).filter(|s| STYLES.iter().any(|d| d.id == s));
    app.grooves.save = Some(Saving {
        name: groove.name.clone(),
        style,
        kind: groove.meta.kind,
        tags: groove.meta.tags.join(" "),
        unknown,
        editing,
        groove,
        fresh: true,
    });
}

/// *Save as groove* on a clip (`selection`: only its selected notes, as the piano roll
/// asks — every note when none is selected). Nothing to save is said.
pub fn ask_from_clip(app: &mut CantusApp, track: TrackId, clip: ClipId, selection: bool) {
    let Some(tr) = app.project().track(track) else {
        return;
    };
    let Some(c) = tr.clip(clip) else {
        return;
    };
    let chosen: Vec<&cantus_core::Note> = if selection && !app.selected_notes.is_empty() {
        c.notes
            .iter()
            .filter(|n| app.selected_notes.contains(&n.id))
            .collect()
    } else {
        c.notes.iter().collect()
    };
    let played: Vec<Played> = chosen
        .iter()
        .filter(|n| !n.muted)
        .map(|n| Played {
            start: n.start,
            key: n.pitch,
            velocity: n.velocity,
        })
        .collect();
    let meter = app.project().time_signature;
    let bar = meter.ticks_per_bar();
    let first = played.iter().map(|p| p.start).min().unwrap_or(Ticks::ZERO);
    let origin = if selection {
        first.snap_floor(bar)
    } else {
        Ticks::ZERO
    };
    let span = if selection {
        let last = played.iter().map(|p| p.start).max().unwrap_or(origin);
        Ticks((last - origin).0 + 1)
    } else {
        c.content_length.unwrap_or(c.length)
    };
    let bpm = app.project().tempo_bpm;
    let lo = (bpm * 0.85).round().clamp(30.0, 290.0) as u16;
    let meta = GrooveMeta {
        style: String::new(),
        meter,
        feel: Feel::Straight,
        tempo: TempoRange {
            min: lo,
            max: ((bpm * 1.15).round() as u16).clamp(lo + 10, 300),
        },
        kind: SectionKind::Verse,
        intensity: 3,
        tags: Vec::new(),
    };
    let name = if c.name.is_empty() {
        t("grooves.save.default_name")
    } else {
        c.name.clone()
    };
    let map = crate::grooves::kit_map(tr);
    match capture(&played, &map, origin, span, meta, String::new(), name) {
        Some(cap) => ask(app, cap.groove, cap.unknown_keys, None),
        None => app.set_status(t("grooves.save.nothing")),
    }
}

/// Edit a saved groove's name, style, section and tags.
pub fn ask_edit(app: &mut CantusApp, id: &str) {
    if let Some(g) = app.grooves.user.iter().find(|g| g.id == id).cloned() {
        ask(app, g, Vec::new(), Some(id.to_string()));
    }
}

/// A `.mid` read in as one of the user's grooves (its keys through the selected drum
/// track's kit, else General MIDI's); what happened is said under the list.
pub fn import_mid(app: &mut CantusApp, path: &std::path::Path) {
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("groove")
        .to_string();
    let map = app
        .groove_preview_track()
        .and_then(|t| app.project().track(t))
        .map(crate::grooves::kit_map)
        .unwrap_or_else(cantus_core::drumgroove_kit::KitMap::gm);
    let read = std::fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|b| {
            cantus_project::midi::groove::read_groove(&b, &map, String::new(), name.clone())
                .map_err(|e| e.to_string())
        });
    app.grooves.note = Some(match read {
        Ok(g) => match app.save_user_groove_why(&g.captured.groove) {
            Ok(saved) => {
                app.grooves.open.insert("mine".into());
                app.grooves.selected = Some(saved.id);
                tf("grooves.imported", &[("name", &name)])
            }
            Err(why) => tf("grooves.save.failed_why", &[("reason", &why)]),
        },
        Err(e) => tf("grooves.import_failed", &[("name", &name), ("why", &e)]),
    });
}

/// Ask for `.mid` files to read in (the panel's import key).
pub fn import_dialog(app: &mut CantusApp) {
    if let Some(paths) = rfd::FileDialog::new()
        .add_filter("MIDI", &cantus_project::midi::EXTENSIONS)
        .pick_files()
    {
        for p in paths.into_iter().take(64) {
            import_mid(app, &p);
        }
    }
}

/// Write a groove as a `.mid` (General MIDI's keys, the song's tempo).
pub fn export_mid(app: &mut CantusApp, g: &DrumGroove) {
    let name = format!(
        "{}.mid",
        crate::grooves::slug(&crate::grooves::display_name(g))
    );
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter("MIDI", &["mid"])
        .save_file()
    {
        let bytes = cantus_project::midi::groove::write_groove(
            g,
            &cantus_core::drumgroove_kit::KitMap::gm(),
            app.project().tempo_bpm,
        );
        app.grooves.note = Some(match std::fs::write(&path, bytes) {
            Ok(()) => tf("grooves.exported", &[("path", &path.display())]),
            Err(e) => e.to_string(),
        });
    }
}

/// A saved groove's menu, where it was opened: edit, export, show the file, delete.
pub fn row_menu(app: &mut CantusApp, ctx: &Context) {
    let Some((id, at)) = app.grooves.menu.clone() else {
        return;
    };
    use crate::kit::menu::Item;
    use crate::kit::text::Src;
    let items = [
        Item::action(Src::Key("grooves.menu.edit")),
        Item::action(Src::Key("grooves.menu.export")),
        Item::action(Src::Key("grooves.menu.reveal")),
        Item::Separator,
        Item::action(Src::Key("grooves.menu.delete")),
    ];
    let anchor = Rect::from_min_size(at, vec2(1.0, 1.0));
    let d = crate::kit::menu::dropdown(
        ctx,
        Id::new("cantus-grooves-menu"),
        egui::Order::Foreground,
        anchor,
        &items,
        200.0,
        |_, _| {},
    );
    let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
    if let Some(i) = d.clicks.clicked {
        close = true;
        let g = app.grooves.user.iter().find(|g| g.id == id).cloned();
        match (i, g) {
            (0, Some(_)) => ask_edit(app, &id),
            (1, Some(g)) => export_mid(app, &g),
            (2, Some(_)) => {
                if let Some(p) = crate::grooves::user_path(&crate::grooves::user_dir(), &id) {
                    let _ = crate::app::reveal(&p);
                }
            }
            (4, Some(_)) => {
                let _ = crate::grooves::delete_user(&crate::grooves::user_dir(), &id);
                app.reload_user_grooves();
                if app.grooves.selected.as_deref() == Some(id.as_str()) {
                    app.grooves.selected = None;
                }
            }
            _ => {}
        }
    }
    let elsewhere = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !d.sheet.contains(p))
    });
    if elsewhere && d.clicks.clicked.is_none() && ctx.input(|i| i.pointer.any_pressed()) {
        close = true;
    }
    if close {
        app.grooves.menu = None;
    }
}

const W: f32 = 440.0;
const TITLE: f32 = 32.0;
const PAD: f32 = 14.0;
const GAP: f32 = 8.0;
const FIELD: f32 = 26.0;
const LINE: f32 = 18.0;
const CHIP: f32 = 22.0;

/// The panel while it asks; saves when told. Once a frame (with the preview's poll).
pub fn frame(app: &mut CantusApp, ctx: &Context) {
    // The panel closing (docked or floating) stops the preview with it (review r46 A2).
    let shown = app.pane_shown(crate::views::workspace::Pane::Grooves);
    if std::mem::replace(&mut app.grooves.shown, shown) && !shown {
        app.stop_groove_preview();
        app.grooves.through_open = false;
    }
    if app.grooves.preview.playing.is_some() && app.poll_groove_preview() {
        crate::views::workspace_ticker::moving(
            ctx,
            crate::views::workspace_ticker::Reason::Audition,
        );
    }
    let Some(mut st) = app.grooves.save.take() else {
        return;
    };
    let s = Style::current();
    let k = s.k;
    let (enter, escape) = ctx.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    if escape {
        return;
    }
    let screen = ctx.content_rect();
    let h = (TITLE
        + GAP
        + LINE
        + GAP
        + FIELD
        + GAP
        + LINE
        + 2.0 * CHIP
        + 3.0 * GAP
        + LINE
        + 2.0 * CHIP
        + GAP
        + LINE
        + GAP
        + FIELD
        + GAP
        + LINE
        + GAP
        + 54.0
        + PAD)
        * k;
    // r51:panels — as tall as its rows were last frame (the styles' chips wrap to more rows
    // in some languages): the footer is never under the sheet's edge.
    let fit_id = Id::new("cantus-grooves-save-fit");
    let stored = ctx.data(|d| d.get_temp::<f32>(fit_id));
    let h = stored.unwrap_or(h).max(h);
    let size = vec2((W * k).min(screen.width() - 16.0), h);
    let at = pos2(
        screen.center().x - size.x * 0.5,
        screen.top() + screen.height() * 0.16,
    );
    let rect = Rect::from_min_size(at, size);
    let mut save = false;
    let mut close = false;
    egui::Area::new(Id::new("cantus-grooves-save"))
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            crate::kit::dialog::sheet(ui, rect, &s);
            let title = Rect::from_min_size(rect.min, vec2(rect.width(), TITLE * k));
            let title_key = if st.editing.is_some() {
                "grooves.save.edit_title"
            } else {
                "grooves.save.title"
            };
            if crate::kit::dialog::head(ui, title, &s, Glyph::Rack, title_key) {
                close = true;
            }
            let inner = Rect::from_min_max(
                pos2(rect.left() + PAD * k, title.bottom() + GAP * k),
                pos2(rect.right() - PAD * k, rect.bottom() - PAD * k),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.spacing_mut().item_spacing = vec2(0.0, GAP * k);
            let label = |ui: &mut egui::Ui, key: &str| {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), LINE * k), Sense::hover());
                with_brush(ui.painter(), |b| {
                    let tx = Text::key(key, Role::Label, s.t.text_dim)
                        .align(Align2::LEFT_CENTER)
                        .policy(Policy::Elide(Elide::End));
                    let _ = text::paint(b, r, &tx, s.tk());
                });
            };
            // r51:panels — board 11: what is saved, in one sentence, first.
            let (note, _) =
                child.allocate_exact_size(vec2(child.available_width(), LINE * k), Sense::hover());
            let words = if st.unknown.is_empty() {
                tf(
                    "grooves.save.hits",
                    &[
                        ("n", &st.groove.hits.len()),
                        (
                            "bars",
                            &crate::views::grooves_rows::length_words(&st.groove),
                        ),
                    ],
                )
            } else {
                let keys: Vec<String> = st.unknown.iter().map(|k| k.to_string()).collect();
                tf("grooves.save.unknown", &[("keys", &keys.join(", "))])
            };
            with_brush(child.painter(), |b| {
                let tx = Text::new(&words, Role::Label, s.t.text_dim)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = text::paint(b, note, &tx, s.tk());
            });
            label(&mut child, "grooves.save.name");
            let (field, _) = child
                .allocate_exact_size(vec2(child.available_width(), s.d(FIELD)), Sense::hover());
            let _ = crate::views::link_picker::search_field(
                &mut child,
                &mut st.name,
                Id::new("cantus-grooves-save-name"),
                "grooves.save.name_hint",
                &s,
                field,
                st.fresh,
            );
            // The style: none, or one of the library's.
            label(&mut child, "grooves.save.style");
            let mut choices: Vec<(Option<String>, String)> =
                vec![(None, t("grooves.save.no_style"))];
            choices.extend(
                STYLES
                    .iter()
                    .map(|d| (Some(d.id.to_string()), crate::grooves::style_name(d.id))),
            );
            chips(
                &mut child,
                &s,
                "grooves-save-style",
                &choices,
                &mut st.style,
                3,
            );
            label(&mut child, "grooves.save.kind");
            let kinds: Vec<(Option<SectionKind>, String)> = SectionKind::ALL
                .iter()
                .map(|x| (Some(*x), t(&x.label_key())))
                .collect();
            let mut kind = Some(st.kind);
            chips(&mut child, &s, "grooves-save-kind", &kinds, &mut kind, 2);
            st.kind = kind.unwrap_or(SectionKind::Verse);
            label(&mut child, "grooves.save.tags");
            let (tags, _) = child
                .allocate_exact_size(vec2(child.available_width(), s.d(FIELD)), Sense::hover());
            let _ = crate::views::link_picker::search_field(
                &mut child,
                &mut st.tags,
                Id::new("cantus-grooves-save-tags"),
                "grooves.save.tags_hint",
                &s,
                tags,
                false,
            );
            let empty = st.name.trim().is_empty();
            child.set_clip_rect(rect.shrink(1.0));
            let p = crate::kit::dialog_parts::footer(
                &mut child,
                None,
                &t("grooves.save.cancel"),
                &t("grooves.save.save"),
                !empty,
            );
            save |= p.primary;
            close |= p.cancel;
            // What the rows took, for the next frame's height.
            let need = child.min_rect().bottom() + PAD * k - rect.top();
            if stored.is_none_or(|was| (need - was).abs() > 1.0) {
                ctx.data_mut(|d| d.insert_temp(fit_id, need));
                ctx.request_repaint();
            }
            if enter && !empty {
                save = true;
            }
        });
    st.fresh = false;
    if close {
        return;
    }
    if !save {
        app.grooves.save = Some(st);
        return;
    }
    commit(app, st);
}

/// Save what the panel asked for (its *Save*): into the user's library, under *Mine*;
/// an edited groove replaces its file. Returns the groove as saved.
pub fn commit(app: &mut CantusApp, st: Saving) -> Option<DrumGroove> {
    let mut g = st.groove.clone();
    g.name = st.name.trim().to_string();
    g.meta.style = st.style.clone().unwrap_or_default();
    g.meta.kind = st.kind;
    g.meta.tags = st
        .tags
        .split_whitespace()
        .take(12)
        .map(|w| w.to_lowercase())
        .collect();
    if g.meta.tags.is_empty() {
        g.meta.tags.push("mine".into());
    }
    if let Some(old) = &st.editing {
        g.id = old.clone();
    }
    let renamed_from = st.editing.clone();
    match app.save_user_groove_why(&g) {
        Ok(saved) => {
            if let Some(old) = renamed_from.filter(|o| *o != saved.id) {
                let _ = crate::grooves::delete_user(&crate::grooves::user_dir(), &old);
                app.reload_user_grooves();
            }
            app.grooves.open.insert("mine".into());
            app.grooves.selected = Some(saved.id.clone());
            app.grooves.note = Some(tf("grooves.saved", &[("name", &saved.name)]));
            app.set_status(tf("grooves.saved", &[("name", &saved.name)]));
            Some(saved)
        }
        Err(why) => {
            let words = tf("grooves.save.failed_why", &[("reason", &why)]);
            app.grooves.note = Some(words.clone());
            app.set_status(words);
            None
        }
    }
}

/// A row of chips, one chosen (wrapping onto at most `lines` lines).
fn chips<T: Clone + PartialEq>(
    ui: &mut egui::Ui,
    s: &Style,
    id: &str,
    choices: &[(Option<T>, String)],
    chosen: &mut Option<T>,
    lines: usize,
) {
    let k = s.k;
    let w = ui.available_width();
    let (area, _) = ui.allocate_exact_size(
        vec2(w, (CHIP * lines as f32 + 5.0 * (lines as f32 - 1.0)) * k),
        Sense::hover(),
    );
    let (mut x, mut y) = (area.left(), area.top());
    for (i, (v, word)) in choices.iter().enumerate() {
        let tw =
            text::measure(ui.ctx(), &Text::new(word, Role::Control, s.t.text), s.tk()).x + 16.0 * k;
        if x + tw > area.right() {
            x = area.left();
            y += (CHIP + 5.0) * k;
            if y + CHIP * k > area.bottom() + 0.5 {
                break;
            }
        }
        let (r, rect) = crate::views::grooves_paint::chip(
            ui,
            s,
            pos2(x, y),
            Id::new((id, i)),
            word,
            None,
            chosen == v,
        );
        if r.clicked() {
            *chosen = v.clone();
        }
        x = rect.right() + 5.0 * k;
    }
}

/// The menu rows *Save as groove…* (a clip with notes) and *Open Grooves* (a drum track) —
/// the piano roll's menu and the clip's: true when one is chosen.
pub fn menu_row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    clip: ClipId,
    selection: bool,
) -> bool {
    use crate::kit::menu::Item;
    use crate::kit::text::Src;
    let notes = app
        .project()
        .track(track)
        .and_then(|t| t.clip(clip))
        .is_some_and(|c| c.audio.is_none() && c.automation.is_none() && !c.notes.is_empty());
    // On a drum track: *Open Grooves* too (the library, beside the browser or the arrangement).
    let drums = app
        .project()
        .track(track)
        .is_some_and(crate::grooves::is_drum_track);
    let mut items = Vec::new();
    if notes {
        items.push((Item::action(Src::Key("grooves.save_as")), 0));
    }
    if drums {
        items.push((Item::action(Src::Key("grooves.open")), 1));
    }
    if items.is_empty() {
        return false;
    }
    let list: Vec<Item<'_>> = items.iter().map(|(i, _)| *i).collect();
    let (_, clicks) = crate::kit::widgets::menu_list(ui, &list, 220.0);
    match clicks.clicked.map(|i| items[i].1) {
        Some(0) => {
            ask_from_clip(app, track, clip, selection);
            true
        }
        Some(_) => {
            app.select_track(track);
            app.show_pane(crate::views::workspace::Pane::Grooves);
            true
        }
        None => false,
    }
}
