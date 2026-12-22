//! r42:strings-rec — the piano roll's **articulation lane** and the note's menu (ADR 0158).
//!
//! A note may carry how it is played (`Note::art`): an articulation and, for a bowed string,
//! its bow. The lane (added from the velocity row's **+**, *Articulation*) draws each note's
//! marks at its start as a score prints them — a tenuto line for a sustain, a slur for a
//! legato, a dot for a staccato, a wedge for a spiccato, *pizz.*'s plucked ring, tremolo's
//! three strokes, and the down-bow's bracket or the up-bow's V above — and a hollow ring for a
//! note that leaves it to the instrument. A click on a note's column opens its menu; so does a
//! double-click on the note itself in the grid. A choice applies to the clicked note, or to
//! every selected note when the clicked one is selected: one `SetNoteTech`, one undo step.

use super::{clip_of, Geo, SelSet};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Src;
use crate::kit::{self, Brush, Fill, Style};
use crate::views::ticks_to_beats;
use cantus_core::note_art::{Articulation, Bow};
use cantus_core::play_profile::{Group, NoteTech, Tech, TechId};
use cantus_core::play_profile_inst::{Family, PlayProfile};
use cantus_core::{Clip, ClipId, Command, NoteId, TrackId};
use egui::{pos2, vec2, Color32, Pos2, Rect};

/// fix-ui (review B-H3) — a choice from a note's *Techniques* menu, built from the track's
/// playing profile.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Add the technique, or take it away when the clicked note holds it (a checked row).
    Toggle(TechId),
    /// Take every technique away; the direction and the string keep their own rows.
    Clear,
    /// The bow's or the pick's direction (`None`: the instrument's).
    Dir(Option<Bow>),
    /// The string, 1 the highest (`None`: the player's choice).
    String(Option<u8>),
    /// A technique's value — a bend's cents, a slide's semitones, a harmonic's partial —
    /// clamped to its range.
    Value(TechId, i16),
}

/// A note's techniques after `pick`. A toggle `adds` when the clicked note did not hold it
/// (then every note takes it) and removes it otherwise — the menu's one rule for a selection.
pub fn picked(old: Option<NoteTech>, pick: Pick, adds: bool) -> Option<NoteTech> {
    let mut n = old.unwrap_or(NoteTech::EMPTY);
    match pick {
        Pick::Toggle(id) if adds => n = n.with(Tech::of(id)),
        Pick::Toggle(id) => n = n.without(id),
        Pick::Clear => {
            let (dir, string) = (n.dir, n.string);
            n = NoteTech::EMPTY;
            n.dir = dir;
            n.string = string;
        }
        Pick::Dir(d) => n.dir = d,
        Pick::String(v) => n.string = v,
        Pick::Value(id, v) => {
            if n.has(id) {
                let (lo, hi) = id.def().map_or((0, 0), |d| d.param.range());
                n = n.with(Tech::with(id, v.clamp(lo, hi)));
            }
        }
    }
    n.non_empty()
}

/// The command that applies `pick` to `ids` (the notes of `clip` they name), `hit` the
/// clicked one; `None` when it would change nothing. One `SetNoteTech`, one undo step.
pub fn command(
    clip: &Clip,
    track: TrackId,
    ids: &[NoteId],
    hit: NoteId,
    pick: Pick,
) -> Option<Command> {
    let adds = match pick {
        Pick::Toggle(id) => !clip
            .note(hit)
            .and_then(|n| n.tech)
            .is_some_and(|q| q.has(id)),
        _ => true,
    };
    let techs: Vec<(NoteId, Option<NoteTech>)> = ids
        .iter()
        .filter_map(|id| clip.note(*id))
        .filter_map(|n| {
            let new = picked(n.tech, pick, adds);
            (new != n.tech).then_some((n.id, new))
        })
        .collect();
    (!techs.is_empty()).then_some(Command::SetNoteTech {
        track,
        clip: clip.id,
        techs,
    })
}

/// Apply `pick` to the note `hit`, or to the selection when `hit` is in it.
pub fn apply(app: &mut CantusApp, track: TrackId, clip: ClipId, hit: NoteId, pick: Pick) {
    let ids = if app.selected_notes.contains(&hit) {
        app.selected_notes.clone()
    } else {
        vec![hit]
    };
    let cmd = clip_of(app, track, clip).and_then(|c| command(c, track, &ids, hit, pick));
    if let Some(cmd) = cmd {
        app.exec(cmd);
    }
}

/// Paint an articulation's mark centred on `c`, `h` tall.
pub fn paint_mark(b: &mut Brush, c: Pos2, h: f32, a: Articulation, ink: Color32) {
    let w = (h * 0.12).max(b.px());
    let r = h * 0.5;
    match a {
        Articulation::Sustain => b.segment(
            pos2(c.x - r * 0.8, c.y),
            pos2(c.x + r * 0.8, c.y),
            w * 1.4,
            ink,
            true,
        ),
        Articulation::Legato => b.arc(
            pos2(c.x, c.y + r * 0.55),
            r * 0.9,
            std::f32::consts::PI * 1.15,
            std::f32::consts::PI * 1.85,
            w * 1.2,
            ink,
            true,
        ),
        Articulation::Staccato => b.dot(c, r * 0.28, ink),
        Articulation::Spiccato => b.polygon(
            &[
                pos2(c.x - r * 0.32, c.y - r * 0.7),
                pos2(c.x + r * 0.32, c.y - r * 0.7),
                pos2(c.x, c.y + r * 0.7),
            ],
            ink,
        ),
        Articulation::Pizzicato => {
            // A plucked ring: a circle with its string drawn through.
            b.circle_stroke(c, r * 0.55, w * 1.1, ink);
            b.segment(
                pos2(c.x - r * 0.9, c.y),
                pos2(c.x + r * 0.9, c.y),
                w,
                ink,
                true,
            );
        }
        // r42 fiddle: the chop — a cross, the stroke's scratch.
        Articulation::Chop => {
            for s in [-1.0f32, 1.0] {
                b.segment(
                    pos2(c.x - r * 0.6, c.y - s * r * 0.6),
                    pos2(c.x + r * 0.6, c.y + s * r * 0.6),
                    w * 1.4,
                    ink,
                    true,
                );
            }
        }
        Articulation::Tremolo => {
            for k in [-1.0f32, 0.0, 1.0] {
                let y = c.y + k * r * 0.45;
                b.segment(
                    pos2(c.x - r * 0.7, y + r * 0.2),
                    pos2(c.x + r * 0.7, y - r * 0.2),
                    w * 1.3,
                    ink,
                    true,
                );
            }
        }
    }
}

/// Paint a bow's mark centred on `c`, `h` tall: the down-bow's bracket, the up-bow's V.
pub fn paint_bow(b: &mut Brush, c: Pos2, h: f32, bow: Bow, ink: Color32) {
    let w = (h * 0.11).max(b.px());
    let r = h * 0.5;
    match bow {
        Bow::Down => b.polyline(
            &[
                pos2(c.x - r * 0.6, c.y + r * 0.6),
                pos2(c.x - r * 0.6, c.y - r * 0.5),
                pos2(c.x + r * 0.6, c.y - r * 0.5),
                pos2(c.x + r * 0.6, c.y + r * 0.6),
            ],
            w,
            ink,
        ),
        Bow::Up => b.polyline(
            &[
                pos2(c.x - r * 0.5, c.y - r * 0.6),
                pos2(c.x, c.y + r * 0.6),
                pos2(c.x + r * 0.5, c.y - r * 0.6),
            ],
            w,
            ink,
        ),
    }
}

/// The lane: each note's marks at its start, a hollow ring where it has none.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    geo: &Geo<'_>,
    lane: Rect,
    clip: &Clip,
    sel: &SelSet,
    selected_ids: &[NoteId],
    track_color: Color32,
    s: &Style,
) {
    let t = &s.t;
    let lane = b.snap_rect(lane);
    b.register(lane, "art_lane", &[kit::Tok::Panel], &[]);
    b.rect(lane, Fill::Solid(t.panel));
    let room = crate::views::room::Room::of(t);
    // The marks under the lane's name, the bow above the articulation, as a score stacks them.
    let h = (lane.height() * 0.26).clamp(s.s(10.0), s.s(20.0));
    let mid = lane.center().y + s.s(6.0);
    let (art_y, bow_y) = (mid + h * 0.6, mid - h * 0.7);
    let from = geo.beats(lane.left()) - 0.5;
    let to = geo.beats(lane.right()) + 0.5;
    let mut last_col = i32::MIN;
    for n in &clip.notes {
        let beat = ticks_to_beats(n.start);
        if beat < from || beat > to {
            continue;
        }
        // A note at the lane's edge keeps its whole mark in view.
        let x = b.snap_mid(geo.x(beat).max(lane.left() + h * 0.6));
        // Notes starting in one column (a chord) share one mark: the first drawn.
        let col = (x / (h * 1.1)).round() as i32;
        let selected = sel.contains(selected_ids, n.id);
        if col == last_col && !selected {
            continue;
        }
        last_col = col;
        let ink = if selected {
            t.highlight
        } else if n.muted {
            room.ink3
        } else {
            kit::color::mix(track_color, t.text, 0.55)
        };
        match n.art() {
            // r45:roll — the note's other techniques (ADR 0170): their marks stacked upward.
            None if n.tech.is_some() => {
                // r45:roll — the pick's direction: a guitar's ㄇ and V are the bow's signs.
                if let Some(dir) = n.tech.and_then(|q| q.dir) {
                    if bow_y - h * 0.5 > lane.top() {
                        paint_bow(b, pos2(x, bow_y), h * 0.9, dir, ink);
                    }
                }
                let mut y = art_y;
                for tq in n.tech.iter().flat_map(|q| q.iter()) {
                    if y - h * 0.5 < lane.top() {
                        break;
                    }
                    let col = super::glyph::ink_on(tq.id, ink, t, t.panel);
                    super::glyph::mark(b, pos2(x, y), h * 0.9, super::glyph::glyph_of(tq.id), col);
                    y -= h * 1.15;
                }
            }
            None => b.circle_stroke(pos2(x, art_y), h * 0.18, b.px(), room.ink3),
            Some(a) => {
                paint_mark(b, pos2(x, art_y), h, a.articulation, ink);
                let mut top = art_y;
                if let Some(bow) = a.bow {
                    if bow_y - h * 0.5 > lane.top() {
                        paint_bow(b, pos2(x, bow_y), h * 0.9, bow, ink);
                        top = bow_y;
                    }
                }
                // r45:roll — the note's other techniques (a colour, a harmonic, an accent)
                // above its bowed marks (ADR 0170).
                use cantus_core::play_profile::Group;
                let others = n.tech.iter().flat_map(|q| q.iter()).filter(|tq| {
                    !matches!(
                        tq.id.group(),
                        Group::Stroke | Group::BowStart | Group::BowPart
                    )
                });
                for tq in others {
                    let y = top - h * 1.15;
                    if y - h * 0.5 < lane.top() {
                        break;
                    }
                    let col = super::glyph::ink_on(tq.id, ink, t, t.panel);
                    super::glyph::mark(b, pos2(x, y), h * 0.9, super::glyph::glyph_of(tq.id), col);
                    top = y;
                }
            }
        }
    }
}

/// The note whose column `x` is in: the last one starting within a few points of it.
fn note_at(geo: &Geo<'_>, clip: &Clip, x: f32) -> Option<NoteId> {
    clip.notes
        .iter()
        .rev()
        .find(|n| (geo.x(ticks_to_beats(n.start)) - x).abs() < 6.0)
        .map(|n| n.id)
}

fn popup_id() -> egui::Id {
    egui::Id::new("pr-note-art-menu")
}

/// r42 fix2-model (review 12): the note the last click in the grid drew (`None`: that click
/// drew none). A quick double-click on empty grid with the Draw tool draws a note with its
/// first click; its second click lands on that new note and must not open its menu.
pub(super) fn set_drawn(ctx: &egui::Context, note: Option<NoteId>) {
    ctx.data_mut(|d| d.insert_temp(popup_id().with("drawn"), note));
}

fn drawn(ctx: &egui::Context) -> Option<NoteId> {
    ctx.data(|d| d.get_temp::<Option<NoteId>>(popup_id().with("drawn")))
        .flatten()
}

/// Open the note's menu for `note` at `at` on the next frame, as a click would (the shots).
pub fn open_menu_for(ctx: &egui::Context, note: NoteId, at: Pos2) {
    let id = popup_id();
    ctx.data_mut(|d| {
        d.insert_temp(id, note);
        d.insert_temp(id.with("at"), at);
        d.insert_temp(id.with("open"), true);
    });
}

/// The lane as a control: a click on a note's column opens its menu (shown by
/// [`grid_menu`], once a frame).
pub(super) fn input(
    app: &mut CantusApp,
    ui: &egui::Ui,
    geo: &Geo<'_>,
    resp: &egui::Response,
    track: TrackId,
    clip: ClipId,
) {
    app.piano_roll.art_lane = resp.rect;
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("roll.lane.tech"),
            &t("art.lane_tip"),
            Caps::NONE,
        ); // r45:roll
    }
    // r45:roll — with a technique on the brush, the lane is painted like a CC lane: every
    // note the pointer crosses takes it, one undo step for the stroke (ADR 0170).
    // fix-ui (review B-H3): a stroke that starts on a note holding the brush's technique
    // takes it away from every note it crosses (a toggle, FL's paint tools' way).
    if let Some(brush) = super::tech::brush(app, track) {
        if resp.drag_started() || resp.clicked() {
            app.piano_roll.tech_stroke = app.piano_roll.tech_stroke.wrapping_add(1);
            let from = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos());
            app.piano_roll.tech_erase = match (from, clip_of(app, track, clip)) {
                (Some(p), Some(c)) => starts_on_holder(geo, c, p.x, brush),
                _ => false,
            };
            // The note under the press is the stroke's first (the drag begins past it).
            if let (true, Some(p)) = (resp.drag_started(), from) {
                paint_brush(app, geo, track, clip, p.x, brush);
            }
        }
        if resp.dragged() || resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                paint_brush(app, geo, track, clip, p.x, brush);
            }
        }
        return;
    }
    let hit = resp
        .clicked()
        .then(|| resp.interact_pointer_pos())
        .flatten()
        .and_then(|p| {
            clip_of(app, track, clip)
                .and_then(|c| note_at(geo, c, p.x))
                .map(|id| (id, p))
        });
    if let Some((note, at)) = hit {
        open_menu_for(ui.ctx(), note, at);
    }
}

/// The note's *Techniques* menu (fix-ui, review B-H3): opened by a double-click on a note in
/// the grid (or a click on its mark in the lane), shown here once a frame — built from the
/// track's playing profile: each group's techniques as checked rows (a click on a checked
/// one takes it away), the direction and the string where the profile has them, *Remove
/// techniques*, and a value field for each technique the note holds that takes one (a
/// bend's cents, a slide's semitones, a harmonic's partial). A choice applies to the note or
/// its selection, one undo step.
pub(super) fn grid_menu(
    app: &mut CantusApp,
    ui: &egui::Ui,
    geo: &Geo<'_>,
    resp: &egui::Response,
    track: TrackId,
    clip: ClipId,
) {
    let hit = resp
        .double_clicked()
        .then(|| resp.interact_pointer_pos())
        .flatten()
        .and_then(|p| {
            clip_of(app, track, clip)
                .and_then(|c| geo.hit(&c.notes, p))
                .map(|(id, _)| (id, p))
        })
        .filter(|(id, _)| drawn(ui.ctx()) != Some(*id));
    if let Some((note, at)) = hit {
        open_menu_for(ui.ctx(), note, at);
    }
    let id = popup_id();
    let mut open = ui
        .data(|d| d.get_temp::<bool>(id.with("open")))
        .unwrap_or(false);
    if !open {
        return;
    }
    let Some(note) = ui.data(|d| d.get_temp::<NoteId>(id)) else {
        return;
    };
    let at = ui
        .data(|d| d.get_temp::<Pos2>(id.with("at")))
        .unwrap_or(resp.rect.center());
    let current = clip_of(app, track, clip)
        .and_then(|c| c.note(note))
        .and_then(|n| n.tech);
    let prof = super::tech::profile(app, track);
    let map = app
        .project()
        .track(track)
        .and_then(|t| t.tech_map.as_deref().cloned());
    let (rows, picks) = menu_items(&prof, map.as_ref(), current);
    if rows.is_empty() {
        ui.data_mut(|d| d.insert_temp(id.with("open"), false));
        return;
    }
    let values = valued(&prof, current);
    let mut picked = None;
    // A tall menu (a guitar's: its groups, the pick, six strings, the values) is lifted so
    // its foot stays on screen, by the height it had last frame.
    let screen = ui.ctx().content_rect();
    let mut place = at + vec2(4.0, 4.0);
    if let Some(r) = ui.ctx().memory(|m| m.area_rect(id)) {
        let over = place.y + r.height() + 4.0 - screen.bottom();
        if over > 0.0 {
            place.y = (place.y - over).max(screen.top() + 4.0);
        }
    }
    egui::Popup::from_response(resp)
        .id(id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(crate::views::clips_chrome::menu_frame())
        .at_position(place)
        .open_bool(&mut open)
        .show_fit(|ui| {
            let refs: Vec<kit::menu::Item<'_>> = rows.iter().map(|i| i.item()).collect();
            if let Some(i) = kit::widgets::menu_list(ui, &refs, MENU_W).1.clicked {
                picked = picks.get(i).copied().flatten();
                if picked.is_some() {
                    ui.close();
                }
            }
            // The values the note's techniques take, each a field (Enter keeps it).
            for (tid, value) in &values {
                if let Some(v) = value_row(ui, note, *tid, *value, map.as_ref()) {
                    picked = Some(Pick::Value(*tid, v));
                }
            }
        });
    if matches!(picked, Some(p) if !matches!(p, Pick::Value(..))) {
        open = false;
    }
    ui.data_mut(|d| d.insert_temp(id.with("open"), open));
    if let Some(pick) = picked {
        apply(app, track, clip, note, pick);
    }
}

/// The menu's width, points at 100 %.
const MENU_W: f32 = 200.0;

/// The techniques of `current` the profile offers that take a value, with their values.
fn valued(prof: &PlayProfile, current: Option<NoteTech>) -> Vec<(TechId, i16)> {
    current
        .iter()
        .flat_map(|q| q.iter())
        .filter(|tq| prof.offers(tq.id))
        .filter(|tq| {
            tq.id
                .def()
                .is_some_and(|d| d.param != cantus_core::play_profile::Param::None)
        })
        .map(|tq| (tq.id, tq.value))
        .collect()
}

/// A technique's value as its unit writes it: `+200 ct`, `-5 st`, `3` (0: the instrument's).
pub fn value_words(id: TechId, v: i16) -> String {
    use cantus_core::play_profile::Param;
    match id.def().map(|d| d.param) {
        Some(Param::Cents) => crate::i18n::tf("roll.value.cents", &[("v", &format!("{v:+}"))]),
        Some(Param::Semitones) => {
            crate::i18n::tf("roll.value.semitones", &[("v", &format!("{v:+}"))])
        }
        _ => v.to_string(),
    }
}

/// One value row under the menu: the technique's name and a field; `Some` the value typed
/// when Enter keeps it (a number, its unit optional).
fn value_row(
    ui: &mut egui::Ui,
    note: NoteId,
    id: TechId,
    value: i16,
    map: Option<&cantus_core::play_profile_map::TechMap>,
) -> Option<i16> {
    use crate::kit::text::{Role, Text};
    let s = Style::current();
    let (rect, _) = ui.allocate_exact_size(vec2(s.s(MENU_W), s.d(24.0)), egui::Sense::hover());
    let split = rect.left() + rect.width() * 0.52;
    let label = rect
        .with_max_x(split - s.s(6.0))
        .shrink2(vec2(s.s(10.0), 0.0));
    let well = rect.with_min_x(split).shrink2(vec2(s.s(4.0), s.s(2.0)));
    let name = super::tech::tech_name(id, map);
    kit::with_brush(ui.painter(), |b| {
        let _ =
            crate::kit::text::paint(b, label, &Text::new(&name, Role::Label, s.t.text_dim), s.k);
    });
    let fid = egui::Id::new(("pr-tech-value", note.0, id.0));
    let mut words = ui
        .data(|d| d.get_temp::<String>(fid))
        .unwrap_or_else(|| value_words(id, value));
    let out = crate::kit::field::Field::new(fid)
        .role(Role::Value)
        .show(ui, well, &mut words);
    let done = matches!(out.event, Some(crate::kit::field::Event::Commit));
    if done || !out.focused {
        ui.data_mut(|d| d.remove::<String>(fid));
    } else {
        ui.data_mut(|d| d.insert_temp(fid, words.clone()));
    }
    if done && out.edited {
        return parse_value(&words);
    }
    None
}

/// A typed value: its number, any unit after it ignored (`200`, `+200 ct`, `-5 st`, `−3`).
pub fn parse_value(words: &str) -> Option<i16> {
    let w = words.trim().replace('\u{2212}', "-");
    let end = w
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && matches!(c, '+' | '-'))))
        .map_or(w.len(), |(i, _)| i);
    w[..end]
        .parse::<i32>()
        .ok()
        .map(|v| v.clamp(-32_000, 32_000) as i16)
}

/// A menu row owning its words.
struct Row {
    words: String,
    check: kit::menu::Check,
    band: bool,
    enabled: bool,
    sep: bool,
}

impl Row {
    fn item(&self) -> kit::menu::Item<'_> {
        if self.sep {
            return kit::menu::Item::Separator;
        }
        if self.band {
            return kit::menu::Item::Band(Src::Str(&self.words));
        }
        kit::menu::Item::Action {
            label: Src::Str(&self.words),
            check: self.check,
            shortcut: None,
            submenu: false,
            enabled: self.enabled,
        }
    }
}

/// The menu's rows and what each picks: each group of the profile's techniques (checked
/// when the note holds one), the direction (the bow's words for a bowed string, the pick's
/// for the rest) and the string where the profile takes them, then *Remove techniques*.
/// Empty when the profile offers nothing and the note holds nothing.
fn menu_items(
    prof: &PlayProfile,
    map: Option<&cantus_core::play_profile_map::TechMap>,
    current: Option<NoteTech>,
) -> (Vec<Row>, Vec<Option<Pick>>) {
    use kit::menu::Check;
    let mut rows = Vec::new();
    let mut picks = Vec::new();
    let mut push = |words: String, check: Check, band: bool, pick: Option<Pick>| {
        rows.push(Row {
            words,
            check,
            band,
            enabled: true,
            sep: false,
        });
        picks.push(pick);
    };
    let has = |id: TechId| current.is_some_and(|q| q.has(id));
    for g in Group::ALL {
        let ids: Vec<TechId> = prof.in_group(g).collect();
        if ids.is_empty() {
            continue;
        }
        push(t(g.name_key()), Check::None, true, None);
        for id in ids {
            let check = if has(id) { Check::On } else { Check::Off };
            push(
                super::tech::tech_name(id, map),
                check,
                false,
                Some(Pick::Toggle(id)),
            );
        }
    }
    if prof.dir {
        let bowed = matches!(prof.family, Family::Bowed | Family::RecordedStrings);
        let [band, auto, down, up] = if bowed {
            ["art.bow.band", "art.bow.auto", "art.bow.down", "art.bow.up"]
        } else {
            [
                "roll.dir.band",
                "roll.dir.auto",
                "roll.dir.down",
                "roll.dir.up",
            ]
        };
        push(t(band), Check::None, true, None);
        let dir = current.and_then(|q| q.dir);
        for (key, d) in [(auto, None), (down, Some(Bow::Down)), (up, Some(Bow::Up))] {
            push(t(key), Check::Radio(dir == d), false, Some(Pick::Dir(d)));
        }
    }
    // The string: a bowed string's four (and a bass's) here; a guitar's six are chosen in its
    // tab lane (Alt+↑/↓), which keeps this menu inside a laptop's screen at 125 %.
    if prof.strings > 0 && prof.strings <= 4 {
        push(t("art.string.band"), Check::None, true, None);
        let string = current.and_then(|q| q.string);
        push(
            t("art.string.auto"),
            Check::Radio(string.is_none()),
            false,
            Some(Pick::String(None)),
        );
        let roman = prof.strings == 4 && prof.family == Family::Bowed;
        for n in 1..=prof.strings {
            let words = if roman {
                t(&format!("art.string.{n}"))
            } else {
                crate::i18n::tf("roll.string.n", &[("n", &n)])
            };
            push(
                words,
                Check::Radio(string == Some(n)),
                false,
                Some(Pick::String(Some(n))),
            );
        }
    }
    let any = current.is_some_and(|q| q.iter().next().is_some());
    if rows.is_empty() && !any {
        return (Vec::new(), Vec::new());
    }
    rows.push(Row {
        words: String::new(),
        check: Check::None,
        band: false,
        enabled: false,
        sep: true,
    });
    picks.push(None);
    rows.push(Row {
        words: t("roll.tech.clear"),
        check: Check::None,
        band: false,
        enabled: any,
        sep: false,
    });
    picks.push(any.then_some(Pick::Clear));
    (rows, picks)
}

/// r45:roll — the brush's technique on the notes whose column `x` is in, merged into the
/// stroke's one undo step (ADR 0170). fix-ui (review B-H3): a stroke that **started** on a
/// note holding it takes it away instead (FL's paint tools toggle so): `erase` says which.
pub fn paint_brush_at(
    app: &mut CantusApp,
    clip_notes: &Clip,
    track: TrackId,
    column: NoteId,
    brush: TechId,
    erase: bool,
) {
    // A chord's notes share the column: every note starting there takes it.
    let Some(start) = clip_notes.note(column).map(|n| n.start) else {
        return;
    };
    let techs: Vec<_> = clip_notes
        .notes
        .iter()
        .filter(|n| n.start == start && n.tech.is_some_and(|q| q.has(brush)) == erase)
        .map(|n| {
            let q = n.tech.unwrap_or(NoteTech::EMPTY);
            let q = if erase {
                q.without(brush)
            } else {
                q.with(Tech::of(brush))
            };
            (n.id, q.non_empty())
        })
        .collect();
    if techs.is_empty() {
        return;
    }
    let clip = clip_notes.id;
    let key = cantus_core::MergeKey::of(&("tech-lane", clip.0, app.piano_roll.tech_stroke));
    app.exec_merging(Command::SetNoteTech { track, clip, techs }, key);
}

fn paint_brush(
    app: &mut CantusApp,
    geo: &Geo<'_>,
    track: TrackId,
    clip: ClipId,
    x: f32,
    brush: TechId,
) {
    let Some(c) = clip_of(app, track, clip).cloned() else {
        return;
    };
    let Some(id) = note_at(geo, &c, x) else {
        return;
    };
    let erase = app.piano_roll.tech_erase;
    paint_brush_at(app, &c, track, id, brush, erase);
}

/// Whether a lane stroke starting at `x` takes the brush away: it starts on a note that
/// holds it.
fn starts_on_holder(geo: &Geo<'_>, clip: &Clip, x: f32, brush: TechId) -> bool {
    note_at(geo, clip, x)
        .and_then(|id| clip.note(id))
        .is_some_and(|n| n.tech.is_some_and(|q| q.has(brush)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::play_profile::tech;

    #[test]
    fn a_pick_toggles_and_never_wipes_the_direction_or_the_string() {
        let mut strummed = NoteTech::of(tech::PALM_MUTE);
        strummed.dir = Some(Bow::Up);
        strummed.string = Some(5);
        let s = Some(strummed);
        // A dead note added: the palm mute (another group), the pick's direction and the
        // string stay.
        let n = picked(s, Pick::Toggle(tech::DEAD_NOTE), true).unwrap();
        assert!(n.has(tech::DEAD_NOTE) && n.has(tech::PALM_MUTE));
        assert_eq!((n.dir, n.string), (Some(Bow::Up), Some(5)));
        // Taken away again.
        let n = picked(Some(n), Pick::Toggle(tech::DEAD_NOTE), false).unwrap();
        assert_eq!(n, strummed);
        // Remove techniques: the direction and the string have rows of their own.
        let n = picked(s, Pick::Clear, true).unwrap();
        assert!(n.iter().next().is_none());
        assert_eq!((n.dir, n.string), (Some(Bow::Up), Some(5)));
        assert_eq!(picked(Some(n), Pick::Dir(None), true).unwrap().dir, None);
        // A value is clamped to its range, and only set on a note holding it.
        let bend = NoteTech::of(tech::BEND);
        let n = picked(Some(bend), Pick::Value(tech::BEND, 30_000), true).unwrap();
        assert_eq!(n.value_of(tech::BEND), Some(1200));
        assert_eq!(picked(s, Pick::Value(tech::BEND, 200), true), s);
        assert_eq!(parse_value("+200 ct"), Some(200));
        assert_eq!(parse_value("\u{2212}5 st"), Some(-5));
        assert_eq!(parse_value("x"), None);
    }

    #[test]
    fn the_menu_is_the_profiles_own() {
        let bowed = PlayProfile::bowed();
        let (rows, picks) = menu_items(&bowed, None, None);
        assert_eq!(rows.len(), picks.len());
        let words: Vec<&str> = rows.iter().map(|r| r.words.as_str()).collect();
        assert!(words.contains(&t("art.bow.down").as_str()), "{words:?}");
        assert!(words.contains(&t("art.string.4").as_str()), "{words:?}");
        assert!(picks.contains(&Some(Pick::Toggle(tech::PIZZICATO))));
        let plucked = PlayProfile::plucked();
        let (rows, picks) = menu_items(&plucked, None, Some(NoteTech::of(tech::PALM_MUTE)));
        assert!(picks.contains(&Some(Pick::Toggle(tech::PALM_MUTE))));
        assert!(
            !picks.contains(&Some(Pick::Toggle(tech::PIZZICATO))),
            "not the bowed menu"
        );
        // A guitar's strings are its tab's (Alt+↑/↓); a bowed string's four are here.
        assert!(!picks.contains(&Some(Pick::String(Some(6)))));
        let (_, bowed_picks) = menu_items(&PlayProfile::bowed(), None, None);
        assert!(bowed_picks.contains(&Some(Pick::String(Some(4)))));
        assert!(picks.contains(&Some(Pick::Clear)));
        let pm = picks
            .iter()
            .position(|p| *p == Some(Pick::Toggle(tech::PALM_MUTE)))
            .unwrap();
        assert_eq!(rows[pm].check, kit::menu::Check::On);
        // A piano offers nothing: no menu for a note with nothing on it.
        assert!(menu_items(&PlayProfile::piano(), None, None).0.is_empty());
    }
}
