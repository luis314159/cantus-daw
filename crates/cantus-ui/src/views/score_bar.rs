//! The score's bar (round 32, ADR 0075; round 51, ADR 0202): what the pane shows — a track,
//! the selection, a folder or the song —, the part whose settings are being set, following
//! the playhead, the size and what goes out. Under the piano roll the same bar without the
//! source, and with note input.
//!
//! In a narrow pane it gives way in a set order ([`Step`]): what goes first is what is said
//! elsewhere, and no word is ever cut to make room.

use super::clips_chrome::Toolbar;
use super::room::Room;
use super::score_menus as menus;
use super::score_view::Place;
use crate::app::CantusApp;
use crate::i18n::{t, tf_count};
use crate::kit;
use crate::kit::brush::{Brush, Fill};
use crate::kit::color::{ensure_contrast, mix, track_mark, with_alpha};
use crate::kit::glyph::{self, Glyph};
use crate::kit::glyph_browser;
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{Style, Tok};
use crate::score::{self, Entry, Scope};
use crate::score_scope::{self, Source};
use cantus_core::TrackId;
use cantus_score::model::Dur;
use egui::{pos2, vec2, Align2, Color32, Id, Popup, Pos2, Rect, Response, Sense, Ui};

/// How far the bar has given way; each step keeps the ones before it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Whole,
    /// The count at the right is gone.
    Count,
    /// The pane's name (its tab says it).
    Title,
    /// The word *Size* (the percentage says it).
    Size,
    /// The four choices: the source's field says the one in use, its menu holds them.
    Modes,
    /// *Follow* and *Export*, in the "⋯" menu.
    More,
    /// The word *Part*.
    Part,
}

impl Step {
    pub const ALL: [Step; 7] = [
        Step::Whole,
        Step::Count,
        Step::Title,
        Step::Size,
        Step::Modes,
        Step::More,
        Step::Part,
    ];
}

/// The bar's parts, left to right.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Bit {
    Title,
    Modes,
    Source,
    Line,
    Part,
    Entry,
    Follow,
    Size,
    Export,
    More,
}

/// The widest a name stands in a field, points at 100 %; past it, an ellipsis (the whole name
/// is in the hint).
const NAME_MOST: f32 = 190.0;
/// A field's height.
const H: f32 = 20.0;

/// What the bar says this frame.
struct Words {
    /// The source's field: its words, and whether they name a folder.
    source: Option<(String, bool)>,
    mode: Source,
    /// The part's track, its name and its colour.
    part: Option<(TrackId, String, Color32)>,
    parts: Vec<TrackId>,
    right: String,
    size: String,
}

/// Where a control of the bar was last drawn (the tests and the shots aim by it): `title`,
/// `mode0`…`mode3`, `source`, `part`, `entry`, `follow`, `smaller`, `size`, `larger`,
/// `export`, `more`.
pub fn drawn_at(ctx: &egui::Context, place: Place, what: &'static str) -> Option<Rect> {
    let (pass, r) = ctx.data(|d| d.get_temp::<(u64, Rect)>(key_of(place, what)))?;
    (pass + 1 >= ctx.cumulative_pass_nr()).then_some(r)
}

fn key_of(place: Place, what: &'static str) -> Id {
    Id::new(("score-bar-at", place == Place::Split, what))
}

fn note(ui: &Ui, place: Place, what: &'static str, r: Rect) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx()
        .data_mut(|d| d.insert_temp(key_of(place, what), (pass, r)));
}

/// The part whose settings the bar holds: the selected track's while it is shown, else the
/// first one shown.
pub fn chosen(app: &CantusApp, parts: &[TrackId]) -> Option<TrackId> {
    app.selected_track
        .filter(|t| parts.contains(t))
        .or_else(|| parts.first().copied())
}

fn say(app: &CantusApp, scope: Option<Scope>, place: Place) -> Words {
    let p = app.project();
    let parts = scope.map_or_else(Vec::new, |s| score_scope::shown(app, s));
    let track = chosen(app, &parts).and_then(|t| p.track(t));
    let part = track.map(|t| {
        let name = t.score.name.clone().filter(|n| !n.trim().is_empty());
        let mark = track_mark(crate::theme::track_color(t.color), &Style::current().t);
        (t.id, name.unwrap_or_else(|| t.name.clone()), mark)
    });
    let mode = app.score.source;
    let source = match mode {
        Source::Track => None,
        Source::Selection => match app.track_selection().len() {
            0 => Some((t("score.source.no_tracks"), false)),
            n => Some((tf_count("arrange.tracks_count", n, &[]), false)),
        },
        Source::Folder(f) => p.folder(f).map(|f| (f.name.clone(), true)),
        Source::Song => Some((p.name.clone(), false)),
    };
    let space = match place {
        Place::Split => app.score.split_space,
        Place::Pane => app.score.pane_space,
    };
    Words {
        source,
        mode,
        part,
        right: count(app, scope, place, parts.len()),
        parts,
        size: format!("{} %", (space / score::SPACE * 100.0).round()),
    }
}

/// What the bar's right end says: the notes chosen, else how much music is shown, else that
/// it is being drawn.
fn count(app: &CantusApp, scope: Option<Scope>, place: Place, parts: usize) -> String {
    let Some(scope) = scope else {
        return String::new();
    };
    let chosen = app.score_counted();
    if chosen.0 > 0 && app.score.place == place {
        let notes = tf_count("score.count.notes", chosen.0, &[]);
        return match chosen.1 {
            0 | 1 => notes,
            n => {
                let on = tf_count("arrange.tracks_count", n, &[]);
                crate::i18n::tf(
                    "score.count.notes_on",
                    &[("notes", &notes), ("tracks", &on)],
                )
            }
        };
    }
    if parts == 0 {
        return String::new();
    }
    let page = match place {
        Place::Split => app.score.split_cache.as_ref(),
        Place::Pane => app.score.pane_cache.as_ref(),
    };
    match page.filter(|c| c.shows(app, scope)) {
        // One part is drawn by the next frame: nothing to say in between.
        None if parts < 2 => String::new(),
        None => tf_count("score.count.drawing", parts, &[]),
        Some(c) => {
            let bars = tf_count("score.count.bars", c.score.bars.len(), &[]);
            if parts < 2 {
                return bars;
            }
            let parts = tf_count("score.count.parts", parts, &[]);
            crate::i18n::tf("score.count.both", &[("parts", &parts), ("bars", &bars)])
        }
    }
}

fn bits(step: Step, w: &Words, place: Place, entry: bool) -> Vec<Bit> {
    let mut v = Vec::with_capacity(10);
    if place == Place::Pane {
        if step < Step::Title {
            v.push(Bit::Title);
        }
        if step < Step::Modes {
            v.push(Bit::Modes);
        }
        if step >= Step::Modes || w.source.is_some() {
            v.push(Bit::Source);
        }
        v.push(Bit::Line);
    }
    if w.part.is_some() {
        v.extend([Bit::Part, Bit::Line]);
    }
    if entry {
        v.push(Bit::Entry);
    }
    if step < Step::More {
        v.extend([Bit::Follow, Bit::Size, Bit::Export]);
    } else {
        v.extend([Bit::Size, Bit::More]);
    }
    v
}

fn measure(ui: &Ui, s: &Style, words: &str, role: Role) -> f32 {
    let x = Text::new(words, role, s.t.text).caps(false);
    text::measure(ui.ctx(), &x, s.tk()).x
}

/// A field that opens something: an icon or a colour, what it is (dim), its value and ▾.
#[derive(Default)]
struct Pill<'a> {
    folder: bool,
    chip: Option<Color32>,
    pre: Option<&'a str>,
    value: &'a str,
    /// The room its value may take, in screen points.
    most: f32,
    open: bool,
}

impl Pill<'_> {
    fn width(&self, ui: &Ui, s: &Style) -> f32 {
        let value = measure(ui, s, self.value, Role::Control).min(self.most) + 1.0;
        let pre = self
            .pre
            .map_or(0.0, |p| measure(ui, s, p, Role::Control) + s.s(6.0));
        let marks =
            if self.folder { 18.0 } else { 0.0 } + if self.chip.is_some() { 9.0 } else { 0.0 };
        s.s(8.0 + marks + 22.0) + pre + value
    }

    fn show(
        &self,
        ui: &mut Ui,
        s: &Style,
        r: Rect,
        id: Id,
        tip: impl FnOnce() -> String,
    ) -> Response {
        let resp = ui.interact(r, id, Sense::click());
        kit::with_brush(ui.painter(), |b| {
            b.register(r, "score_field", &[Tok::Well, Tok::Text, Tok::TextDim], &[]);
            let room = Room::of(&s.t);
            let well = ground(b, r, s, &room, resp.hovered(), self.open);
            let mut x = r.left() + s.s(8.0);
            let cy = r.center().y;
            if self.folder {
                let g = Rect::from_center_size(pos2(x + s.s(6.5), cy), vec2(s.s(13.0), s.s(13.0)));
                glyph_browser::paint(b, g, glyph_browser::Glyph::Folder, room.ink2);
                x += s.s(18.0);
            }
            if let Some(c) = self.chip {
                let g = Rect::from_min_size(pos2(x, cy - s.s(4.5)), vec2(s.s(3.0), s.s(9.0)));
                b.rrect(b.snap_rect(g), s.s(1.0), Fill::Solid(c));
                x += s.s(9.0);
            }
            let right = r.right() - s.s(20.0);
            if let Some(p) = self.pre {
                let w = measure(ui, s, p, Role::Control);
                word(
                    b,
                    s,
                    Rect::from_min_max(pos2(x, r.top()), pos2(x + w + 1.0, r.bottom())),
                    p,
                    room.ink2,
                    well,
                );
                x += w + s.s(6.0);
            }
            word(
                b,
                s,
                Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom())),
                self.value,
                room.ink1,
                well,
            );
            let chev =
                Rect::from_center_size(pos2(r.right() - s.s(11.0), cy), vec2(s.s(9.0), s.s(9.0)));
            glyph::paint(b, chev, Glyph::Down, room.ink2);
        });
        tipped(ui, resp, tip)
    }
}

/// A well with its edge, a step lighter under the pointer, its edge lit while what it opens
/// is open; returns the well's colour.
fn ground(b: &mut Brush, r: Rect, s: &Style, room: &Room, hovered: bool, open: bool) -> Color32 {
    let r = b.snap_rect(r);
    let well = if hovered { room.well_hi } else { room.well };
    b.rrect(
        r,
        s.r(3.0),
        Fill::Solid(if open { room.accent } else { room.edge }),
    );
    b.rrect(r.shrink(b.px()), s.r(3.0) - b.px(), Fill::Solid(well));
    well
}

/// Words at the left of `r`, legible on `on`.
fn word(b: &mut Brush, s: &Style, r: Rect, words: &str, ink: Color32, on: Color32) {
    let x = Text::new(words, Role::Control, ensure_contrast(ink, on, 4.5))
        .caps(false)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint(b, r, &x, s.tk());
}

/// The hint line and the tooltip, their words made only while hovered.
pub(super) fn tipped(ui: &Ui, resp: Response, tip: impl FnOnce() -> String) -> Response {
    if !resp.hovered() {
        return resp;
    }
    let words = tip();
    hint::set_text(ui.ctx(), &words, "", Caps::NONE);
    if Popup::is_any_open(ui.ctx()) {
        return resp;
    }
    resp.on_hover_text(words)
}

fn is_open(ui: &Ui, id: Id) -> bool {
    let resp = ui.ctx().read_response(id);
    resp.is_some_and(|r| Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r)))
}

pub(super) const MODES: [&str; 4] = [
    "score.source.track",
    "score.source.selection",
    "score.source.folder",
    "score.source.song",
];

fn mode_index(m: Source) -> usize {
    match m {
        Source::Track => 0,
        Source::Selection => 1,
        Source::Folder(_) => 2,
        Source::Song => 3,
    }
}

/// The bar. `scope` is what the score shows, `None` with nothing to show.
pub fn toolbar(app: &mut CantusApp, ui: &mut Ui, scope: Option<Scope>, place: Place) {
    let id = Id::new(("score-bar", place == Place::Split));
    let bar = Toolbar::new(ui);
    let rect = bar.rect;
    app.score.bar_hovered = ui.rect_contains_pointer(rect);
    let s = Style::current();
    let w = say(app, scope, place);
    let entry = matches!(scope, Some(Scope::Clip(..)));
    let room = rect.width() - s.s(24.0);
    // The first step that fits, whole.
    let need = |ui: &Ui, step: Step, most: f32| -> f32 {
        let list = bits(step, &w, place, entry);
        let mut x: f32 = list
            .iter()
            .map(|b| width(ui, &s, *b, step, &w, most) + gap(&s, *b))
            .sum();
        if step < Step::Count && !w.right.is_empty() {
            x += measure(ui, &s, &w.right, Role::Control) + s.s(16.0);
        }
        x
    };
    let mut most = s.s(NAME_MOST);
    let step = Step::ALL.into_iter().find(|n| need(ui, *n, most) <= room);
    // Not even the last one: the names give way, the controls never.
    let step = step.unwrap_or_else(|| {
        let over = need(ui, Step::Part, most) - room;
        let names = 1.0 + f32::from(u8::from(w.part.is_some() && place == Place::Pane));
        most = (longest(ui, &s, &w) - over / names).max(s.s(34.0));
        Step::Part
    });
    if place == Place::Pane {
        app.score.bar_step = step;
    }
    if step < Step::Count && !w.right.is_empty() {
        let r = Rect::from_min_max(
            pos2(rect.left(), rect.top()),
            pos2(rect.right() - s.s(12.0), rect.bottom()),
        );
        kit::with_brush(ui.painter(), |b| {
            b.register(r, "score_count", &[Tok::Text], &[]);
            let ink = ensure_contrast(Room::of(&s.t).ink1, s.t.toolbar, 4.5);
            let x = Text::new(&w.right, Role::Control, ink)
                .caps(false)
                .align(Align2::RIGHT_CENTER);
            let _ = text::paint(b, r, &x, s.tk());
        });
    }
    let mut x = rect.left() + s.s(12.0);
    for bit in bits(step, &w, place, entry) {
        let bw = width(ui, &s, bit, step, &w, most);
        if x + bw > rect.right() - s.s(4.0) {
            break;
        }
        let r = Rect::from_min_size(pos2(x, rect.center().y - s.s(H * 0.5)), vec2(bw, s.s(H)));
        x += bw + gap(&s, bit);
        draw(app, ui, &s, id, (bit, r, step, most), &w, (scope, place));
    }
}

/// The wider of the two names a field may have to cut.
fn longest(ui: &Ui, s: &Style, w: &Words) -> f32 {
    let a = w.source.as_ref().map_or("", |x| x.0.as_str());
    let b = w.part.as_ref().map_or("", |x| x.1.as_str());
    let m = |x: &str| measure(ui, s, x, Role::Control);
    m(a).max(m(b)).min(s.s(NAME_MOST))
}

fn gap(s: &Style, bit: Bit) -> f32 {
    s.s(match bit {
        Bit::Title => 12.0,
        Bit::Line => 9.0,
        Bit::Source | Bit::Part => 9.0,
        _ => 6.0,
    })
}

fn source_pill<'a>(w: &'a Words, step: Step, most: f32, open: bool, mode: &'a str) -> Pill<'a> {
    let (value, folder) = match &w.source {
        Some((v, f)) => (v.as_str(), *f),
        None => (mode, false),
    };
    let named = step >= Step::Modes && w.source.is_some();
    Pill {
        folder: folder && !named,
        pre: named.then_some(mode),
        value,
        most,
        open,
        ..Default::default()
    }
}

fn part_pill<'a>(w: &'a Words, step: Step, most: f32, open: bool, word: &'a str) -> Pill<'a> {
    let (value, chip) = w
        .part
        .as_ref()
        .map_or(("", None), |p| (p.1.as_str(), Some(p.2)));
    Pill {
        chip,
        pre: (step < Step::Part).then_some(word),
        value,
        most,
        open,
        ..Default::default()
    }
}

fn check_width(ui: &Ui, s: &Style, key: &str) -> f32 {
    s.s(8.0 + 12.0 + 6.0 + 9.0) + measure(ui, s, &t(key), Role::Control) + 1.0
}

/// The size's three cells: −, the words, +.
fn size_cells(ui: &Ui, s: &Style, step: Step, w: &Words) -> [f32; 3] {
    let word = if step < Step::Size {
        measure(ui, s, &t("score.size"), Role::Control) + s.s(5.0)
    } else {
        0.0
    };
    // As wide as three digits: the bar does not move while the size does.
    let value = measure(ui, s, "888 %", Role::Control).max(measure(ui, s, &w.size, Role::Control));
    [s.s(20.0), word + value + s.s(14.0) + 1.0, s.s(20.0)]
}

fn width(ui: &Ui, s: &Style, bit: Bit, step: Step, w: &Words, most: f32) -> f32 {
    match bit {
        Bit::Title => {
            let x = Text::key("score.pane", Role::Title, s.t.text);
            text::measure(ui.ctx(), &x, s.tk()).x + 1.0
        }
        Bit::Modes => MODES.iter().map(|k| mode_width(ui, s, k)).sum(),
        Bit::Source => {
            let mode = t(MODES[mode_index(w.mode)]);
            source_pill(w, step, most, false, &mode).width(ui, s)
        }
        Bit::Line => 1.0,
        Bit::Part => part_pill(w, step, most, false, &t("score.part")).width(ui, s),
        Bit::Entry => check_width(ui, s, "score.entry"),
        Bit::Follow => check_width(ui, s, "score.follow"),
        Bit::Size => size_cells(ui, s, step, w).iter().sum(),
        Bit::Export => Pill {
            value: &t("score.export"),
            most: f32::MAX,
            ..Default::default()
        }
        .width(ui, s),
        Bit::More => s.s(24.0),
    }
}

fn mode_width(ui: &Ui, s: &Style, key: &str) -> f32 {
    measure(ui, s, &t(key), Role::Control) + s.s(20.0)
}

type At = (Bit, Rect, Step, f32);

fn draw(
    app: &mut CantusApp,
    ui: &mut Ui,
    s: &Style,
    id: Id,
    (bit, r, step, most): At,
    w: &Words,
    (scope, place): (Option<Scope>, Place),
) {
    match bit {
        Bit::Title => {
            note(ui, place, "title", r);
            kit::with_brush(ui.painter(), |b| {
                b.register(r, "view_title", &[Tok::Text], &[]);
                let x = Text::key("score.pane", Role::Title, s.t.text).align(Align2::LEFT_CENTER);
                let _ = text::paint(b, r, &x, s.tk());
            });
        }
        Bit::Modes => modes(app, ui, s, id.with("modes"), r, w),
        Bit::Line => kit::with_brush(ui.painter(), |b| {
            let x = b.snap_mid(r.center().x);
            let ink = with_alpha(Room::of(&s.t).ink3, 0.5);
            b.vline(x, r.top() + s.s(2.0), r.bottom() - s.s(2.0), b.px(), ink);
        }),
        Bit::Source => {
            let id = id.with("source");
            let open = is_open(ui, id);
            let mode = t(MODES[mode_index(w.mode)]);
            let pill = source_pill(w, step, most, open, &mode);
            let resp = pill.show(ui, s, r, id, || t("score.source.tip"));
            note(ui, place, "source", r);
            menus::under(&resp, |ui| menus::source(app, ui, step >= Step::Modes));
        }
        Bit::Part => {
            let Some((track, name, _)) = &w.part else {
                return;
            };
            let id = id.with("part");
            let open = is_open(ui, id);
            let word = t("score.part");
            let pill = part_pill(w, step, most, open, &word);
            let resp = pill.show(ui, s, r, id, || {
                crate::i18n::tf("score.part.tip", &[("name", name)])
            });
            note(ui, place, "part", r);
            if resp.clicked() {
                super::score_part::opened(ui.ctx());
            }
            menus::under(&resp, |ui| {
                super::score_part::panel(app, ui, *track, &w.parts)
            });
        }
        Bit::Entry => {
            note(ui, place, "entry", r);
            let on = app.score.entry.is_some();
            let resp = check(
                ui,
                s,
                r,
                id.with("entry"),
                on,
                "score.entry",
                "score.entry_tip",
            );
            if let (true, Some(Scope::Clip(t, c))) = (resp.clicked(), scope) {
                app.score.place = place;
                toggle_entry(app, t, c);
            }
        }
        Bit::Follow => {
            note(ui, place, "follow", r);
            let on = app.score.follow;
            let resp = check(
                ui,
                s,
                r,
                id.with("follow"),
                on,
                "score.follow",
                "score.follow_tip",
            );
            if resp.clicked() {
                app.score.follow = !on;
            }
        }
        Bit::Size => size(app, ui, s, id.with("size"), r, (step, place), w),
        Bit::Export => {
            let id = id.with("export");
            let open = is_open(ui, id);
            let word = t("score.export");
            let pill = Pill {
                value: &word,
                most: f32::MAX,
                open,
                ..Default::default()
            };
            let resp = pill.show(ui, s, r, id, || t("score.export.tip"));
            note(ui, place, "export", r);
            menus::under(&resp, |ui| menus::export(app, ui, scope));
        }
        Bit::More => {
            let id = id.with("more");
            let resp = ui.interact(r, id, Sense::click());
            let open = is_open(ui, id);
            kit::with_brush(ui.painter(), |b| {
                b.register(r, "score_field", &[Tok::Well, Tok::Text], &[]);
                let room = Room::of(&s.t);
                ground(b, r, s, &room, resp.hovered(), open);
                glyph::paint(
                    b,
                    Rect::from_center_size(r.center(), vec2(s.s(14.0), s.s(14.0))),
                    Glyph::More,
                    room.ink1,
                );
            });
            note(ui, place, "more", r);
            let resp = tipped(ui, resp, || t("score.more.tip"));
            menus::under(&resp, |ui| menus::more(app, ui, scope));
        }
    }
}

/// Track | Selection | Folder | Song, each as wide as its word.
fn modes(app: &mut CantusApp, ui: &mut Ui, s: &Style, id: Id, r: Rect, w: &Words) {
    let on = mode_index(w.mode);
    let folders = !app.project().folders.is_empty();
    let mut x = r.left();
    let mut cells = Vec::with_capacity(4);
    for (i, key) in MODES.iter().enumerate() {
        let c = Rect::from_min_max(
            pos2(x, r.top()),
            pos2(x + mode_width(ui, s, key), r.bottom()),
        );
        x = c.right();
        let off = i == 2 && !folders;
        let sense = if off { Sense::hover() } else { Sense::click() };
        let resp = ui.interact(c, id.with(i), sense);
        note(ui, Place::Pane, ["mode0", "mode1", "mode2", "mode3"][i], c);
        let resp = tipped(ui, resp, || {
            t(if off {
                "score.source.no_folders"
            } else {
                [
                    "score.source.track.tip",
                    "score.source.selection.tip",
                    "score.source.folder.tip",
                    "score.source.song.tip",
                ][i]
            })
        });
        if resp.clicked() {
            app.score_source(i);
        }
        cells.push((c, resp.hovered(), off));
    }
    kit::with_brush(ui.painter(), |b| {
        b.register(
            r,
            "score_modes",
            &[Tok::Well, Tok::Text, Tok::TextDim, Tok::Focus],
            &[],
        );
        let room = Room::of(&s.t);
        let well = ground(b, r, s, &room, false, false);
        for (i, (c, hot, off)) in cells.iter().enumerate() {
            let mut under = well;
            if i == on {
                let pill = b.snap_rect(c.shrink(b.px()));
                under = lit(s);
                b.rrect(pill, s.r(2.5), Fill::Solid(mix(under, room.accent, 0.55)));
                b.rrect(pill.shrink(b.px()), s.r(2.5) - b.px(), Fill::Solid(under));
            } else if i > 0 && i - 1 != on {
                let x = b.snap_mid(c.left());
                b.vline(
                    x,
                    c.top() + s.s(5.0),
                    c.bottom() - s.s(5.0),
                    b.px(),
                    with_alpha(room.ink3, 0.4),
                );
            }
            let ink = match (i == on || *hot, *off) {
                (_, true) => with_alpha(room.ink3, 0.75),
                (true, _) => ensure_contrast(room.ink1, under, 4.5),
                _ => ensure_contrast(room.ink2, under, 4.5),
            };
            let x = Text {
                src: Src::Key(MODES[i]),
                ..Text::new("", Role::Control, ink)
            }
            .caps(false)
            .align(Align2::CENTER_CENTER);
            let _ = text::paint(b, *c, &x, s.tk());
        }
    });
}

/// The chosen choice's ground: the accent on the well.
pub(super) fn lit(s: &Style) -> Color32 {
    let room = Room::of(&s.t);
    mix(room.well, room.accent, if s.t.dark { 0.38 } else { 0.16 })
}

/// A box that is ticked or not, and its word.
fn check(
    ui: &mut Ui,
    s: &Style,
    r: Rect,
    id: Id,
    on: bool,
    key: &'static str,
    tip: &'static str,
) -> Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, t(key)));
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "score_check", &[Tok::Well, Tok::Text, Tok::Focus], &[]);
        let room = Room::of(&s.t);
        let well = ground(b, r, s, &room, resp.hovered(), false);
        tick(
            b,
            s,
            pos2(r.left() + s.s(8.0), r.center().y - s.s(6.0)),
            on,
            well,
        );
        let words = Rect::from_min_max(pos2(r.left() + s.s(26.0), r.top()), r.max);
        word(
            b,
            s,
            words,
            &t(key),
            if on { room.ink1 } else { room.ink2 },
            well,
        );
    });
    tipped(ui, resp, || t(tip))
}

/// A 12-pt tick box with its top left at `p`, on `well`.
fn tick(b: &mut Brush, s: &Style, p: Pos2, on: bool, well: Color32) {
    let room = Room::of(&s.t);
    let r = b.snap_rect(Rect::from_min_size(p, vec2(s.s(12.0), s.s(12.0))));
    if !on {
        let ink = ensure_contrast(room.ink3, well, 3.0);
        b.rrect_stroke(r.shrink(b.px() * 0.5), s.s(2.5), b.px(), ink);
        return;
    }
    let fill = ensure_contrast(room.accent, well, 3.0);
    b.rrect(r, s.s(2.5), Fill::Solid(fill));
    let at = |x: f32, y: f32| pos2(r.left() + s.s(x), r.top() + s.s(y));
    let ink = ensure_contrast(well, fill, 3.0);
    b.polyline(&[at(2.9, 6.2), at(5.2, 8.5), at(9.3, 3.8)], s.s(1.7), ink);
}

fn size(
    app: &mut CantusApp,
    ui: &mut Ui,
    s: &Style,
    id: Id,
    r: Rect,
    (step, place): (Step, Place),
    w: &Words,
) {
    let [a, _, c] = size_cells(ui, s, step, w);
    let less = Rect::from_min_max(r.min, pos2(r.left() + a, r.bottom()));
    let more = Rect::from_min_max(pos2(r.right() - c, r.top()), r.max);
    let mid = Rect::from_min_max(less.right_top(), more.left_bottom());
    let ps = [("smaller", less), ("size", mid), ("larger", more)];
    let tips = ["score.zoom_out", "score.size.tip", "score.zoom_in"];
    let mut hot = [false; 3];
    for (i, (what, cell)) in ps.into_iter().enumerate() {
        note(ui, place, what, cell);
        let resp = ui.interact(cell, id.with(i), Sense::click());
        hot[i] = resp.hovered();
        let resp = tipped(ui, resp, || t(tips[i]));
        if resp.clicked() {
            let v = match place {
                Place::Split => &mut app.score.split_space,
                Place::Pane => &mut app.score.pane_space,
            };
            *v = match i {
                0 => score::next_size(*v, false),
                1 => score::SPACE,
                _ => score::next_size(*v, true),
            };
        }
    }
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "score_size", &[Tok::Well, Tok::Text, Tok::TextDim], &[]);
        let room = Room::of(&s.t);
        let well = ground(b, r, s, &room, false, false);
        for (cell, plus) in [(less, false), (more, true)] {
            let ink = if hot[if plus { 2 } else { 0 }] {
                room.accent
            } else {
                room.ink1
            };
            let (c, h) = (cell.center(), s.s(3.5));
            let c = pos2(b.snap_mid(c.x), b.snap_mid(c.y));
            b.hline(c.x - h, c.x + h, c.y, s.s(1.3), ink);
            if plus {
                b.vline(c.x, c.y - h, c.y + h, s.s(1.3), ink);
            }
        }
        for x in [mid.left(), mid.right()] {
            let x = b.snap_mid(x);
            b.vline(
                x,
                r.top() + s.s(4.0),
                r.bottom() - s.s(4.0),
                b.px(),
                with_alpha(room.ink3, 0.4),
            );
        }
        let mut x = mid.left() + s.s(7.0);
        if step < Step::Size {
            let label = t("score.size");
            let lw = measure(ui, s, &label, Role::Control);
            word(
                b,
                s,
                Rect::from_min_max(pos2(x, r.top()), pos2(x + lw + 1.0, r.bottom())),
                &label,
                room.ink2,
                well,
            );
            x += lw + s.s(5.0);
        }
        let value = Rect::from_min_max(pos2(x, r.top()), pos2(mid.right() - s.s(5.0), r.bottom()));
        word(b, s, value, &w.size, room.ink1, well);
    });
}
/// Note input on or off: on, the cursor starts after the selected note (or at the
/// clip's start), a quarter note at a time.
pub fn toggle_entry(app: &mut CantusApp, track: TrackId, clip: cantus_core::ClipId) {
    if app.score.entry.take().is_some() {
        return;
    }
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return;
    };
    let after = c
        .notes
        .iter()
        .filter(|n| app.selected_notes.contains(&n.id))
        .map(|n| (c.start + (n.end() - c.offset), n.pitch))
        .max_by_key(|x| x.0 .0);
    let (at, last) = after.map_or((c.start.0, 67), |(t, p)| (t.0, p));
    app.score.entry = Some(Entry {
        at,
        dur: Dur::new(2, 0),
        last,
    });
    let place = app.score.place;
    app.score.take_keys(place);
}
