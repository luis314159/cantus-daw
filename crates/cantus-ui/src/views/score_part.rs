//! The *Part* panel (round 51, ADR 0202): how one part is written — its clef, its staves, the
//! hands' split, the written pitch, the rhythm it is read on, its name, its dynamics —, each
//! change a command of its own; and under it the score's other parts, to go to.

use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit;
use crate::kit::brush::Fill;
use crate::kit::color::{ensure_contrast, track_mark};
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{Check, Item};
use crate::kit::menu_slate::hover_fill;
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::widgets::menu_list;
use crate::kit::{Style, Tok};
use cantus_core::notation::{ClefChoice, ReadingGrid, ScoreSettings, StaffChoice, TabStaff};
use cantus_core::TrackId;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Ui};

/// Transpositions offered by name: `(semitones, key)`.
const TRANSPOSITIONS: [(i8, &str); 7] = [
    (0, "score.transpose.concert"),
    (2, "score.transpose.b_flat"),
    (9, "score.transpose.e_flat"),
    (7, "score.transpose.f"),
    (3, "score.transpose.a"),
    (12, "score.transpose.octave_up"),
    (-12, "score.transpose.octave_down"),
];

/// Splits offered: follow the hands, or a fixed line.
const SPLITS: [(Option<u8>, &str); 4] = [
    (None, "score.split.hands"),
    (Some(60), "score.split.c4"),
    (Some(55), "score.split.g3"),
    (Some(65), "score.split.f4"),
];

/// The panel's width at 100 %, wider when a row needs it.
const W: f32 = 268.0;
const NAME_W: f32 = 118.0;

/// One of the settings that open their choices in place.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum What {
    #[default]
    Clef,
    Staves,
    Tab,
    Split,
    Pitch,
    Rhythm,
}

impl What {
    fn words(self) -> (&'static str, &'static str) {
        match self {
            What::Clef => ("score.clef", "score.clef_tip"),
            What::Staves => ("score.staves", "score.staves_tip"),
            What::Tab => ("score.tab_staff", "score.tab_staff_tip"),
            What::Split => ("score.split", "score.split_tip"),
            What::Pitch => ("score.transpose", "score.transpose_tip"),
            What::Rhythm => ("score.grid", "score.grid_tip"),
        }
    }

    /// Its choices: their words, the settings each makes of `st`, and which is `st`'s.
    fn choices(self, st: &ScoreSettings) -> Vec<(&'static str, ScoreSettings, bool)> {
        fn all<T: Copy + PartialEq>(
            st: &ScoreSettings,
            of: impl IntoIterator<Item = (T, &'static str)>,
            now: T,
            set: impl Fn(&mut ScoreSettings, T),
        ) -> Vec<(&'static str, ScoreSettings, bool)> {
            of.into_iter()
                .map(|(v, k)| {
                    let mut s = st.clone();
                    set(&mut s, v);
                    (k, s, v == now)
                })
                .collect()
        }
        match self {
            What::Clef => all(
                st,
                ClefChoice::ALL.map(|c| (c, c.label_key())),
                st.clef,
                |s, v| s.clef = v,
            ),
            What::Staves => all(
                st,
                StaffChoice::ALL.map(|c| (c, c.label_key())),
                st.staves,
                |s, v| s.staves = v,
            ),
            What::Tab => all(
                st,
                TabStaff::ALL.map(|c| (c, c.label_key())),
                st.tab_staff_for(true),
                |s, v| s.tab_staff = Some(v),
            ),
            What::Split => all(st, SPLITS, st.split, |s, v| s.split = v),
            What::Pitch => all(st, TRANSPOSITIONS, st.transpose, |s, v| s.transpose = v),
            What::Rhythm => all(
                st,
                ReadingGrid::ALL.map(|c| (c, c.label_key())),
                st.grid,
                |s, v| s.grid = v,
            ),
        }
    }

    /// What it says when the setting is none of its choices.
    fn other(self) -> &'static str {
        match self {
            What::Split => "score.split.custom",
            _ => "score.transpose.custom",
        }
    }
}

fn open_id() -> Id {
    Id::new("score-part-open")
}

/// The panel is about to open: its rows closed.
pub(super) fn opened(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove_temp::<What>(open_id()));
}

/// Where a row of the panel was last drawn, by its name's key (the tests aim by it).
pub fn row_at(ctx: &egui::Context, key: &str) -> Option<Rect> {
    ctx.data(|d| d.get_temp(Id::new(("score-part-row", key))))
}

pub(super) fn panel(app: &mut CantusApp, ui: &mut Ui, track: TrackId, parts: &[TrackId]) {
    let Some((name, st, fretted, two)) = app.project().track(track).map(|t| {
        (
            t.name.clone(),
            t.score.clone(),
            cantus_score::source::score_settings(t).tab.is_some(),
            hands(app, track),
        )
    }) else {
        return;
    };
    let s = Style::current();
    let open = ui.ctx().data(|d| d.get_temp::<What>(open_id()));
    let shown = st.name.clone().unwrap_or_else(|| name.clone());
    let mut rows = vec![What::Clef];
    // A fretted part's hands never split; another's only while it has two staves.
    rows.push(if fretted { What::Tab } else { What::Staves });
    if !fretted && two {
        rows.push(What::Split);
    }
    rows.extend([What::Pitch, What::Rhythm]);
    let said: Vec<(What, String, String)> = rows
        .into_iter()
        .map(|w| {
            let of = w.choices(&st);
            let now = of.iter().find(|c| c.2).map_or(w.other(), |c| c.0);
            (w, t(w.words().0), t(now))
        })
        .collect();
    let width = width(ui, &s, &said, &shown);
    if app.score.name_edit.as_ref().is_some_and(|e| e.0 == track) {
        crate::menu_keys::typing(ui.ctx());
    }
    menu_list(ui, &[Item::Band(Src::Str(&shown))], width / s.k);
    let mut set = None;
    for (what, label, value) in &said {
        let on = open == Some(*what);
        if row(ui, &s, width, *what, label, value, on) {
            ui.ctx().data_mut(|d| {
                if on {
                    d.remove_temp::<What>(open_id());
                } else {
                    d.insert_temp(open_id(), *what);
                }
            });
        }
        if on {
            let of = what.choices(&st);
            let items: Vec<Item<'_>> = of
                .iter()
                .map(|(k, _, now)| Item::Action {
                    label: Src::Key(k),
                    check: Check::Radio(*now),
                    shortcut: None,
                    submenu: false,
                    enabled: true,
                })
                .collect();
            if let Some(i) = menu_list(ui, &items, width / s.k).1.clicked {
                set = Some(of[i].1.clone());
                opened(ui.ctx());
            }
        }
    }
    if let Some(n) = name_row(app, ui, &s, width, track, &st, &name) {
        set = Some(n);
    }
    let dynamics = Item::Action {
        label: Src::Key("score.dynamics"),
        check: if st.dynamics { Check::On } else { Check::Off },
        shortcut: None,
        submenu: false,
        enabled: true,
    };
    let (resp, clicks) = menu_list(ui, &[dynamics], width / s.k);
    if resp.hovered() {
        hint::set_text(ui.ctx(), &t("score.dynamics_tip"), "", Caps::NONE);
    }
    if clicks.clicked.is_some() {
        set = Some(ScoreSettings {
            dynamics: !st.dynamics,
            ..st.clone()
        });
    }
    if let Some(n) = set.filter(|n| *n != st) {
        app.set_track_score(track, n);
    }
    others(app, ui, width, track, parts);
}

/// Whether the part stands on two staves in the score shown.
fn hands(app: &CantusApp, track: TrackId) -> bool {
    [&app.score.pane_cache, &app.score.split_cache]
        .into_iter()
        .flatten()
        .filter_map(|c| c.part_of(track))
        .any(|p| p.staves.len() > 1)
}

/// The score's other parts, the one being set lit: a click goes to it.
fn others(app: &mut CantusApp, ui: &mut Ui, width: f32, track: TrackId, parts: &[TrackId]) {
    if parts.len() < 2 {
        return;
    }
    let s = Style::current();
    let of: Vec<(TrackId, String, egui::Color32)> = parts
        .iter()
        .filter_map(|id| app.project().track(*id))
        .map(|t| {
            let mark = track_mark(crate::theme::track_color(t.color), &s.t);
            let name = t.score.name.clone().unwrap_or_else(|| t.name.clone());
            (t.id, name, mark)
        })
        .collect();
    let mut items = vec![Item::Separator, Item::Band(Src::Key("score.part.others"))];
    items.extend(of.iter().map(|(id, name, mark)| Item::Action {
        label: Src::Str(name),
        check: Check::Bar(*mark, *id == track),
        shortcut: None,
        submenu: false,
        enabled: true,
    }));
    if let Some(i) = menu_list(ui, &items, width / s.k).1.clicked {
        app.score_part(of[i - 2].0);
        opened(ui.ctx());
    }
}

/// The room every row reads whole in.
fn width(ui: &Ui, s: &Style, said: &[(What, String, String)], name: &str) -> f32 {
    let m = |w: &str| {
        text::measure(
            ui.ctx(),
            &Text::new(w, Role::Body, s.t.menu_text).caps(false),
            s.tk(),
        )
        .x
    };
    let mut out = s.s(W);
    for (what, label, value) in said {
        // As wide as its longest choice: the panel does not move when one is chosen.
        let _ = value;
        let of = what.choices(&ScoreSettings::default());
        let most = of.iter().map(|c| m(&t(c.0))).fold(0.0, f32::max);
        out = out.max(m(label) + most + s.s(12.0 + 18.0 + 12.0 + 24.0));
    }
    out.max(m(&t("score.name")) + s.s(12.0 + 18.0 + NAME_W + 8.0))
        .max(m(name).min(s.s(300.0)) + s.s(24.0))
}

/// A setting: its name, its value and ▾ at the right. Returns whether it was clicked.
fn row(
    ui: &mut Ui,
    s: &Style,
    width: f32,
    what: What,
    label: &str,
    value: &str,
    open: bool,
) -> bool {
    let (key, tip) = what.words();
    let h = Item::action(Src::Str(label)).height_in(s) * s.d(1.0);
    let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let resp = ui.interact(r, Id::new(("score-part", key)), Sense::click());
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(("score-part-row", key)), r));
    if resp.hovered() {
        hint::set_text(ui.ctx(), &t(tip), "", Caps::NONE);
    }
    kit::with_brush(ui.painter(), |b| {
        b.register(
            r,
            "score_part_row",
            &[Tok::Menu, Tok::MenuText, Tok::Focus],
            &[],
        );
        let rr = b.snap_rect(r.shrink2(vec2(s.d(4.0), 0.0)));
        let hot = resp.hovered() || open;
        if hot {
            b.rrect(rr, s.s(4.0), Fill::Solid(hover_fill(s)));
        }
        let ground = if hot { hover_fill(s) } else { s.t.menu };
        let ink = ensure_contrast(s.t.menu_text, ground, 4.5);
        let x = Text::new(label, Role::Body, ink)
            .caps(false)
            .align(Align2::LEFT_CENTER);
        let words = Rect::from_min_max(
            pos2(rr.left() + s.s(8.0), rr.top()),
            pos2(rr.right() - s.s(24.0), rr.bottom()),
        );
        let _ = text::paint(b, words, &x, s.tk());
        let v = Text::new(value, Role::Body, ink)
            .caps(false)
            .align(Align2::RIGHT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, words, &v, s.tk());
        let c = Rect::from_center_size(
            pos2(rr.right() - s.s(13.0), rr.center().y),
            vec2(s.s(9.0), s.s(9.0)),
        );
        glyph::paint(b, c, Glyph::Down, ink);
    });
    resp.clicked()
}

/// The part's name on paper: typed, Enter or a click elsewhere keeps it; empty is the
/// track's own.
fn name_row(
    app: &mut CantusApp,
    ui: &mut Ui,
    s: &Style,
    width: f32,
    track: TrackId,
    st: &ScoreSettings,
    own: &str,
) -> Option<ScoreSettings> {
    let label = t("score.name");
    let h = Item::action(Src::Str(&label)).height_in(s) * s.d(1.0);
    let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(("score-part-row", "score.name")), r));
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "score_part_row", &[Tok::Menu, Tok::MenuText], &[]);
        let x = Text::new(&label, Role::Body, s.t.menu_text)
            .caps(false)
            .align(Align2::LEFT_CENTER);
        let words = Rect::from_min_max(pos2(r.left() + s.s(12.0), r.top()), r.max);
        let _ = text::paint(b, words, &x, s.tk());
    });
    let field = Rect::from_min_max(
        pos2(r.right() - s.s(NAME_W + 8.0), r.center().y - s.s(10.0)),
        pos2(r.right() - s.s(8.0), r.center().y + s.s(10.0)),
    );
    // What is typed is this part's.
    let edit = app.score.name_edit.take().filter(|e| e.0 == track);
    let mut words = edit.map_or_else(|| st.name.clone().unwrap_or_default(), |e| e.1);
    let out = crate::kit::field::Field::new(Id::new(("score-part-name", track.0)))
        .hint(own)
        .show(ui, field, &mut words);
    match out.event {
        Some(crate::kit::field::Event::Commit) => {
            let n = words.trim();
            let most = cantus_core::notation::MAX_NAME;
            let name = (!n.is_empty()).then(|| n.chars().take(most).collect());
            Some(ScoreSettings { name, ..st.clone() })
        }
        Some(crate::kit::field::Event::Cancel) => None,
        None => {
            if out.focused {
                app.score.name_edit = Some((track, words));
            }
            None
        }
    }
}
