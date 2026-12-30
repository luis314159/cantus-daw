//! The menus of the score's bar (round 51, ADR 0202): what the pane shows and in which order
//! its parts stand, what goes out, and the "⋯" menu of a narrow pane.

use super::score_bar::MODES;
use crate::app::CantusApp;
use crate::i18n::{t, tf_count};
use crate::kit;
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{row_in, Check, Item};
use crate::kit::popup_fit::PopupFit as _;
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::widgets::menu_list;
use crate::kit::{Style, Tok};
use crate::score::Scope;
use crate::score_scope::{self, Source};
use cantus_core::arrange::FolderId;
use cantus_score::conductor::Order;
use cantus_score::layout::Paper;
use egui::{pos2, Align2, Popup, Rect, Response, Ui};

/// A menu under its field; its lists are one sheet, and it stays until a choice is made.
pub(super) fn under(resp: &Response, add: impl FnOnce(&mut Ui)) {
    Popup::menu(resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_fit(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui)
        });
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Pick {
    Mode(usize),
    Folder(FolderId),
    Order(Order),
    Nothing,
}

enum Row {
    Head(&'static str),
    Line,
    Choice {
        words: String,
        check: Check,
        side: Option<String>,
        pick: Pick,
    },
    /// How many kits are left out.
    Kits(String),
    Tell(&'static str),
}

impl Row {
    fn item(&self) -> Item<'_> {
        match self {
            Row::Head(k) => Item::Band(Src::Key(k)),
            Row::Line => Item::Separator,
            Row::Tell(k) => Item::Info(Src::Key(k)),
            Row::Kits(w) => Item::Info(Src::Str(w)),
            Row::Choice {
                words, check, side, ..
            } => Item::Action {
                label: Src::Str(words),
                check: *check,
                shortcut: side.as_deref(),
                submenu: false,
                enabled: true,
            },
        }
    }
}

/// What the source's menu holds; `modes` adds the four choices the bar has folded away.
fn rows(app: &CantusApp, modes: bool) -> Vec<Row> {
    let p = app.project();
    let mut v = Vec::new();
    let now = app.score.source;
    let mode = match now {
        Source::Track => 0,
        Source::Selection => 1,
        Source::Folder(_) => 2,
        Source::Song => 3,
    };
    if modes {
        v.push(Row::Head("score.source.show"));
        for (i, k) in MODES.iter().enumerate() {
            if i == 2 && p.folders.is_empty() {
                continue;
            }
            v.push(Row::Choice {
                words: t(k),
                check: Check::Radio(i == mode),
                side: None,
                pick: Pick::Mode(i),
            });
        }
        v.push(Row::Line);
    }
    v.push(Row::Head("score.source.folder"));
    if p.folders.is_empty() {
        v.push(Row::Tell("score.source.no_folders"));
    }
    for f in &p.folders {
        let n = p.tracks.iter().filter(|t| t.folder == Some(f.id)).count();
        let mark = kit::color::track_mark(crate::theme::track_color(f.color), &Style::current().t);
        v.push(Row::Choice {
            words: f.name.clone(),
            check: Check::Bar(mark, now == Source::Folder(f.id)),
            side: Some(tf_count("arrange.tracks_count", n, &[])),
            pick: Pick::Folder(f.id),
        });
    }
    let Some(scope) = score_scope::pane_scope(app) else {
        return v;
    };
    if matches!(scope, Scope::Track(_) | Scope::Clip(..)) {
        return v;
    }
    let kits =
        score_scope::tracks(app, scope, true).len() - score_scope::tracks(app, scope, false).len();
    if kits > 0 {
        v.push(Row::Kits(tf_count("score.source.kits", kits, &[])));
    }
    v.push(Row::Line);
    v.push(Row::Head("score.order"));
    for (o, k) in [
        (Order::Song, "score.order.song"),
        (Order::Orchestra, "score.order.orchestra"),
    ] {
        v.push(Row::Choice {
            words: t(k),
            check: Check::Radio(app.score.order == o),
            side: None,
            pick: Pick::Order(o),
        });
    }
    v
}

/// What the pane shows, and the order of its parts.
pub(super) fn source(app: &mut CantusApp, ui: &mut Ui, modes: bool) {
    let rows = rows(app, modes);
    let items: Vec<Item<'_>> = rows.iter().map(Row::item).collect();
    let (resp, clicks) = menu_list(ui, &items, 250.0);
    let s = Style::current();
    let kits = rows.iter().position(|r| matches!(r, Row::Kits(_)));
    if let Some(r) = kits.map(|i| row_in(resp.rect, &items, &s, i)) {
        sign(ui, &s, r);
        let why = ui.interact(r, resp.id.with("kits"), egui::Sense::hover());
        if why.hovered() {
            let words = t("score.source.kits.why");
            hint::set_text(ui.ctx(), &words, "", Caps::NONE);
            why.on_hover_text(words);
        }
    }
    let pick = clicks.clicked.map(|i| match &rows[i] {
        Row::Choice { pick, .. } => *pick,
        _ => Pick::Nothing,
    });
    match pick {
        Some(Pick::Mode(i)) => app.score_source(i),
        Some(Pick::Folder(f)) => app.score_folder(f),
        Some(Pick::Order(o)) => app.score.order = o,
        Some(Pick::Nothing) | None => return,
    }
    ui.close();
}

/// The sign before what is left out: a ringed i, in the colour of what needs a look.
fn sign(ui: &Ui, s: &Style, row: Rect) {
    kit::with_brush(ui.painter(), |b| {
        let r = Rect::from_min_max(row.min, pos2(row.left() + s.s(26.0), row.bottom()));
        b.register(r, "score_kits", &[Tok::Led, Tok::Menu], &[]);
        let ink = kit::color::ensure_contrast(s.t.led, s.t.menu, 4.5);
        let c = pos2(row.left() + s.s(13.0), b.snap_mid(row.center().y));
        b.circle_stroke(c, s.s(5.5), s.s(1.2), ink);
        let i = Rect::from_center_size(c, egui::vec2(s.s(11.0), s.s(12.0)));
        let x = Text::new("i", Role::Micro, ink).align(Align2::CENTER_CENTER);
        let _ = text::paint(b, i, &x, s.tk());
    });
}

/// What leaves as a file or on paper.
const OUT: [&str; 5] = [
    "score.export_musicxml",
    "score.export_song_musicxml",
    "score.export_pdf_a4",
    "score.export_pdf_letter",
    "score.print",
];

fn out_items(whole: bool) -> impl Iterator<Item = usize> {
    // The song's own file is the first one, when the song is what is shown.
    (0..OUT.len()).filter(move |i| !(whole && *i == 1))
}

fn send(app: &mut CantusApp, scope: Scope, i: usize) {
    match i {
        0 => app.export_musicxml(scope),
        1 => app.export_musicxml(Scope::Song),
        2 => app.export_pdf(scope, Paper::A4),
        3 => app.export_pdf(scope, Paper::LETTER),
        _ => app.print_score(scope),
    }
}

fn out_rows(scope: Option<Scope>) -> (Vec<usize>, Vec<Item<'static>>) {
    let of: Vec<usize> = out_items(scope == Some(Scope::Song)).collect();
    let items = of
        .iter()
        .map(|i| Item::Action {
            label: Src::Key(OUT[*i]),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: scope.is_some() || *i == 1,
        })
        .collect();
    (of, items)
}

pub(super) fn export(app: &mut CantusApp, ui: &mut Ui, scope: Option<Scope>) {
    let (of, items) = out_rows(scope);
    if let Some(i) = menu_list(ui, &items, 230.0).1.clicked {
        ui.close();
        send(app, scope.unwrap_or(Scope::Song), of[i]);
    }
}

/// A narrow pane's: *Follow*, then what goes out.
pub(super) fn more(app: &mut CantusApp, ui: &mut Ui, scope: Option<Scope>) {
    let on = app.score.follow;
    let (of, out) = out_rows(scope);
    let mut items = vec![
        Item::Action {
            label: Src::Key("score.follow"),
            check: if on { Check::On } else { Check::Off },
            shortcut: None,
            submenu: false,
            enabled: true,
        },
        Item::Separator,
        Item::Band(Src::Key("score.export")),
    ];
    items.extend(out);
    match menu_list(ui, &items, 230.0).1.clicked {
        Some(0) => app.score.follow = !on,
        Some(i) if i > 2 => {
            ui.close();
            send(app, scope.unwrap_or(Scope::Song), of[i - 3]);
        }
        _ => {}
    }
}
