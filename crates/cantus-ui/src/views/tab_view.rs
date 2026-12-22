//! r45:roll-views — the tab lane under the piano roll (ADR 0172): a guitar's or a bass's
//! part as tablature, **the same notes as the roll**, on the roll's own time axis (its zoom
//! and scroll), so a note and its fret number stand one above the other.
//!
//! Each string is a line; each note a fret number at its start with a faint bar for its
//! length, the string from the note's techniques or the lowest-position rule
//! (`cantus_core::tab`). Techniques are the tab's own marks (Guitar Pro's and the
//! tablature books'): P.M. with its dashes over the strings, an `x` for a dead note, `<12>`
//! for a harmonic, `/` and `\` for slides, an arc with H or P for a hammer-on or a pull-off,
//! a curved arrow and its amount for a bend, a wave for vibrato.
//!
//! Editing: a click on a number selects its note (the roll's selection); digits typed then
//! put it on that fret of its string (the note's pitch changes, one undo step), `Alt+↑/↓`
//! moves it to the next string keeping its pitch; a click on an empty string sets the
//! cursor, and digits there write a new note of the roll's last length.

use crate::app::CantusApp;
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::{Style, Tok};
use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::play_profile_inst::{profile_of, Family};
use cantus_core::tab::{finger, Place, TabNote, Tuning};
use cantus_core::{Clip, ClipId, Command, Note, NoteId, Ticks, TrackId};
use egui::{pos2, Pos2, Rect, Sense};

#[path = "tab_paint.rs"]
mod paint;

/// The lane's own state.
#[derive(Debug)]
pub struct RollViews {
    /// Its height in points at 100 %, the header included.
    pub tab_h: f32,
    /// The keys go to the tab (a click in it took them; a click elsewhere gives them back).
    pub focused: bool,
    /// Where a digit typed on no note writes one: the clip, the time and the string.
    pub cursor: Option<(ClipId, Ticks, u8)>,
    /// A first digit waiting for a second ("1", then "2" within a moment, is the 12th fret).
    typed: Option<(u8, f64)>,
    /// The pass the lane was last drawn in (its keys are taken only while it is shown).
    pub drawn_pass: u64,
    /// The techniques chosen live while recording (the key-switch zone, the pedal).
    pub live: crate::live_tech::LiveTech,
    /// The lane's body last drawn (tests and films aim by it).
    pub body: Rect,
    /// fix-ui (review N6) — each track's lane opened or closed by hand this session: view
    /// state, no undo step and no edit of the song; written into the saved file
    /// ([`as_saved`]), read back from it (`ScoreSettings::tab_open`). With the song's epoch
    /// it belongs to (a song opened since starts afresh).
    pub tab_lanes: (u64, std::collections::HashMap<TrackId, bool>),
}

impl Default for RollViews {
    fn default() -> Self {
        RollViews {
            tab_h: 150.0,
            focused: false,
            cursor: None,
            typed: None,
            drawn_pass: 0,
            live: Default::default(),
            body: Rect::NOTHING,
            tab_lanes: Default::default(),
        }
    }
}

/// How long a first digit waits for a second, seconds (Guitar Pro and MuseScore take two
/// digits typed together as one fret).
const TWO_DIGITS: f64 = 0.8;

/// The track's tuning when its part is written as tab: a plucked string's (the track's own
/// or the standard for its strings), or any track whose score settings name one.
pub fn tuning_of(app: &CantusApp, track: TrackId) -> Option<Tuning> {
    let t = app.project().track(track)?;
    if let Some(tu) = &t.score.tab {
        return Some(tu.clone());
    }
    let p = profile_of(&t.instrument, t.tech_map.as_deref());
    // fix-ui (review B-M2): the profile's own tuning — a guitar's, or Gravis's String
    // engine's bass of its 4–6 strings (fix-engine's `fretted_bass`).
    (p.family == Family::Plucked).then(|| p.default_tuning())
}

/// Whether the roll offers the tab lane for this track.
pub fn offered(app: &CantusApp, track: TrackId) -> bool {
    tuning_of(app, track).is_some()
}

/// Whether the lane is open for this track.
pub fn is_open(app: &CantusApp, track: TrackId) -> bool {
    // fix-ui (review B-L5): each track's own choice, kept with the song (schema 95).
    offered(app, track) && open_choice(app, track).unwrap_or(true)
}

/// This track's lane choice: this session's, else the song's (`None`: follow the instrument).
fn open_choice(app: &CantusApp, track: TrackId) -> Option<bool> {
    let (epoch, lanes) = &app.roll_views.tab_lanes;
    (*epoch == app.epoch)
        .then(|| lanes.get(&track).copied())
        .flatten()
        .or_else(|| app.project().track(track).and_then(|t| t.score.tab_open))
}

/// Open or close `track`'s lane (view state: no undo step, the song not marked changed).
pub fn set_open(app: &mut CantusApp, track: TrackId, open: bool) {
    let epoch = app.epoch;
    let lanes = &mut app.roll_views.tab_lanes;
    if lanes.0 != epoch {
        *lanes = (epoch, Default::default());
    }
    lanes.1.insert(track, open);
}

/// The song as saved: each lane choice of this session written into its track's score
/// settings (schema 95), as `record_mode::as_saved` writes the record mode's.
pub fn as_saved(app: &CantusApp, project: &mut cantus_core::Project) {
    let (epoch, lanes) = &app.roll_views.tab_lanes;
    if *epoch != app.epoch {
        return;
    }
    for (t, open) in lanes {
        if let Some(tr) = project.track_mut(*t) {
            tr.score.tab_open = Some(*open);
        }
    }
}

/// What a note shows on the tab.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Label {
    Fret(u8),
    /// A dead note: `x` on its string.
    Dead,
    /// A natural harmonic at its node: `<12>`.
    Harmonic(u8),
    /// No string reaches it: `?` on the nearest.
    Off,
}

/// One note on the tab.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cell {
    pub id: NoteId,
    pub start: Ticks,
    pub end: Ticks,
    pub pitch: u8,
    pub string: u8,
    pub label: Label,
    pub tech: Option<NoteTech>,
}

/// Every note of the clip on the tab, in time order.
pub fn cells(tuning: &Tuning, clip: &Clip) -> Vec<Cell> {
    let notes: Vec<&Note> = clip.notes.iter().filter(|n| !n.muted).collect();
    let tab: Vec<TabNote> = notes
        .iter()
        .map(|n| TabNote::of(n.start, n.pitch, n.tech.as_ref()))
        .collect();
    let places = finger(tuning, &tab);
    let mut out: Vec<Cell> = notes
        .iter()
        .zip(places)
        .map(|(n, p)| {
            let dead = n.tech.as_ref().is_some_and(|t| t.has(tech::DEAD_NOTE));
            let harm = tab_harmonic(n);
            let (string, label) = match p {
                Some(Place { string, .. }) if dead => (string, Label::Dead),
                Some(Place { string, fret }) if harm => (string, Label::Harmonic(fret)),
                Some(Place { string, fret }) => (string, Label::Fret(fret)),
                None => (
                    n.tech
                        .and_then(|t| t.string)
                        .filter(|s| (1..=tuning.strings()).contains(s))
                        .unwrap_or_else(|| nearest(tuning, n.pitch)),
                    Label::Off,
                ),
            };
            Cell {
                id: n.id,
                start: n.start,
                end: n.end(),
                pitch: n.pitch,
                string,
                label,
                tech: n.tech,
            }
        })
        .collect();
    out.sort_by_key(|c| (c.start, c.string));
    out
}

fn tab_harmonic(n: &Note) -> bool {
    n.tech.as_ref().is_some_and(|t| t.has(tech::HARMONIC))
}

/// The string whose range lies nearest a pitch no string reaches.
fn nearest(tuning: &Tuning, pitch: u8) -> u8 {
    (1..=tuning.strings())
        .min_by_key(|s| {
            let open = tuning.open_key(*s).unwrap_or(0) as i32;
            let p = pitch as i32;
            if p < open {
                open - p
            } else {
                (p - open - cantus_core::tab::FRETS as i32).max(0)
            }
        })
        .unwrap_or(1)
}

/// The note before `c` on the same string (what a hammer-on, a pull-off or a slide joins).
pub fn before<'a>(cells: &'a [Cell], c: &Cell) -> Option<&'a Cell> {
    cells
        .iter()
        .filter(|o| o.string == c.string && o.start < c.start)
        .max_by_key(|o| o.start)
}

/// The note moved to `fret` on `string`: its new pitch, and `string` in its techniques.
/// `None` when the fret is off the neck.
pub fn refret(tuning: &Tuning, note: &Note, string: u8, fret: u8) -> Option<Note> {
    let pitch = tuning.pitch_at(string, fret)?;
    let mut t = note.tech.unwrap_or(NoteTech::EMPTY);
    t.string = Some(string);
    Some(Note {
        pitch,
        tech: Some(t),
        ..note.clone()
    })
}

/// The note moved to the next string up (`-1`, towards string 1) or down (`+1`), keeping
/// its pitch; `None` when that string cannot play it.
pub fn restring(tuning: &Tuning, note: &Note, from: u8, step: i8) -> Option<Note> {
    let to = from as i16 + step as i16;
    if to < 1 || to > tuning.strings() as i16 {
        return None;
    }
    let to = to as u8;
    TabNote::of(note.start, note.pitch, note.tech.as_ref()).on(tuning, to)?;
    let mut t = note.tech.unwrap_or(NoteTech::EMPTY);
    t.string = Some(to);
    Some(Note {
        tech: Some(t),
        ..note.clone()
    })
}

/// The tab lane under the roll when it is open: carve it off the bottom of `full` (a handle
/// on its top edge resizes it) and return what is left.
pub fn carve(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    clip: ClipId,
    full: Rect,
) -> Rect {
    if !is_open(app, track) {
        return full;
    }
    let Some(tuning) = tuning_of(app, track) else {
        return full;
    };
    let s = Style::current();
    let want = s.s(super::clips_chrome::TOOLBAR_H)
        + s.s(LINE) * (tuning.strings() as f32 + MARKS_ROOM + 1.0);
    let max_h = (full.height() - s.s(160.0)).max(s.s(60.0));
    let h = s.s(app.roll_views.tab_h).max(want).clamp(s.s(60.0), max_h);
    let rect = Rect::from_min_max(pos2(full.left(), full.bottom() - h), full.max);
    let handle = Rect::from_min_max(
        pos2(full.left(), rect.top() - s.s(3.0)),
        pos2(full.right(), rect.top() + s.s(3.0)),
    );
    let hr = ui.interact(handle, ui.id().with("tab-lane-handle"), Sense::drag());
    if hr.dragged() {
        app.roll_views.tab_h = ((h - hr.drag_delta().y) / s.k).clamp(60.0, 2000.0);
    }
    if hr.hovered() || hr.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    let bar_h = s.s(super::clips_chrome::TOOLBAR_H);
    let bar = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + bar_h));
    let body = Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar));
    header(app, &mut child, track, &tuning);
    lane(app, ui, body, track, clip, &tuning);
    Rect::from_min_max(full.min, pos2(full.right(), rect.top() - s.s(4.0)))
}

/// The space between two strings, points at 100 %.
pub const LINE: f32 = 15.0;
/// The room over the first string for the marks (P.M., a bend's amount, vibrato), in lines.
pub const MARKS_ROOM: f32 = 2.8;

/// The header: the lane's name, the tuning and the capo.
fn header(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, tuning: &Tuning) {
    use crate::i18n::t;
    use crate::kit::text::Src;
    let id = ui.id().with("tab-bar");
    let mut bar = super::clips_chrome::Toolbar::new(ui);
    bar.title(ui, Src::Key("roll_views.tab"), None);
    bar.divider(ui);
    let name = cantus_core::tab::PRESETS
        .iter()
        .find(|(_, open)| *open == tuning.open.as_slice())
        .map_or_else(|| t("roll_views.tuning.custom"), |(k, _)| t(k));
    if let Some(r) = bar.field(
        ui,
        id.with("tuning"),
        Some(&t("roll_views.tuning")),
        &name,
        120.0,
        || t("roll_views.tuning_tip"),
    ) {
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| {
                use crate::kit::menu::{Check, Item};
                let items: Vec<Item<'_>> = cantus_core::tab::PRESETS
                    .iter()
                    .map(|(k, open)| Item::Action {
                        label: Src::Key(k),
                        check: Check::Radio(*open == tuning.open.as_slice()),
                        shortcut: None,
                        submenu: false,
                        enabled: true,
                    })
                    .collect();
                let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 200.0);
                if let Some(i) = clicks.clicked {
                    set_tuning(
                        app,
                        track,
                        Tuning {
                            open: cantus_core::tab::PRESETS[i].1.to_vec(),
                            capo: tuning.capo,
                        },
                    );
                    ui.close();
                }
            });
    }
    let capo = if tuning.capo == 0 {
        t("roll_views.capo.none")
    } else {
        tuning.capo.to_string()
    };
    if let Some(r) = bar.field(
        ui,
        id.with("capo"),
        Some(&t("roll_views.capo")),
        &capo,
        44.0,
        || t("roll_views.capo_tip"),
    ) {
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| {
                use crate::kit::menu::{Check, Item};
                let labels: Vec<String> = (0..=12u8)
                    .map(|c| {
                        if c == 0 {
                            t("roll_views.capo.none")
                        } else {
                            c.to_string()
                        }
                    })
                    .collect();
                let items: Vec<Item<'_>> = labels
                    .iter()
                    .enumerate()
                    .map(|(c, l)| Item::Action {
                        label: Src::Str(l),
                        check: Check::Radio(c as u8 == tuning.capo),
                        shortcut: None,
                        submenu: false,
                        enabled: true,
                    })
                    .collect();
                let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 90.0);
                if let Some(i) = clicks.clicked {
                    set_tuning(
                        app,
                        track,
                        Tuning {
                            open: tuning.open.clone(),
                            capo: i as u8,
                        },
                    );
                    ui.close();
                }
            });
    }
}

/// Store a tuning in the track's score settings (one undo step).
pub fn set_tuning(app: &mut CantusApp, track: TrackId, tuning: Tuning) {
    if let Some(mut st) = app.project().track(track).map(|t| t.score.clone()) {
        st.tab = Some(tuning);
        app.set_track_score(track, st);
    }
}

/// The lane's geometry: the roll's time axis and the strings' lines.
pub struct Geo {
    pub body: Rect,
    pub gutter: Rect,
    pub grid_left: f32,
    pub px_per_beat: f32,
    pub scroll_beats: f32,
    /// The first string's line and the space between lines.
    pub top: f32,
    pub line: f32,
    pub strings: u8,
}

impl Geo {
    pub fn x(&self, t: Ticks) -> f32 {
        self.grid_left + (super::ticks_to_beats(t) - self.scroll_beats) * self.px_per_beat
    }
    pub fn ticks(&self, x: f32) -> Ticks {
        super::beats_to_ticks((x - self.grid_left) / self.px_per_beat + self.scroll_beats)
    }
    pub fn y(&self, string: u8) -> f32 {
        self.top + (string as f32 - 1.0) * self.line
    }
    /// The string whose line is nearest `y`, when it is near one.
    pub fn string_at(&self, y: f32) -> Option<u8> {
        let i = ((y - self.top) / self.line).round();
        (i >= 0.0
            && i < self.strings as f32
            && (y - self.top - i * self.line).abs() < self.line * 0.5)
            .then_some(i as u8 + 1)
    }
}

/// The geometry of the lane in `body` for the roll as it was last laid out.
pub fn geo(app: &CantusApp, body: Rect, strings: u8) -> Geo {
    let s = Style::current();
    // The roll's grid as it was last laid out (the lane follows its x, a frame behind on a
    // resize).
    let gl = app.piano_roll.grid_rect.left();
    let left = if gl.is_finite() && gl > body.left() + s.s(24.0) && gl < body.right() - s.s(40.0) {
        gl
    } else {
        body.left() + s.s(64.0)
    };
    let line = s.s(LINE);
    // Room for the marks over the first string (P.M., bends, harmonics' names).
    let top = body.top() + s.s(LINE * MARKS_ROOM);
    Geo {
        body: Rect::from_min_max(pos2(left, body.top()), body.max),
        gutter: Rect::from_min_max(body.min, pos2(left, body.bottom())),
        grid_left: left,
        px_per_beat: app.piano_roll.px_per_beat,
        scroll_beats: app.piano_roll.scroll_beats,
        top,
        line,
        strings,
    }
}

fn clip_of(app: &CantusApp, track: TrackId, clip: ClipId) -> Option<&Clip> {
    app.project().track(track).and_then(|t| t.clip(clip))
}

/// The box a cell's number takes, for hits and for the knockout behind it.
pub fn cell_box(g: &Geo, c: &Cell, s: &Style) -> Rect {
    let chars = match c.label {
        Label::Fret(f) => f.to_string().len(),
        Label::Harmonic(f) => f.to_string().len() + 2,
        Label::Dead | Label::Off => 1,
    } as f32;
    let w = s.s(7.0) * chars + s.s(4.0);
    let x = g.x(c.start);
    Rect::from_min_max(
        pos2(x - s.s(1.0), g.y(c.string) - g.line * 0.46),
        pos2(x - s.s(1.0) + w, g.y(c.string) + g.line * 0.46),
    )
}

/// fix-ui (review B-L6) — which cells show their number: on each string, a number that would
/// run into the one before it (zoomed out, notes close together) shows as a dot instead; a
/// selected note always shows its number. `true` where the number is drawn.
pub fn numbered(
    g: &Geo,
    cells: &[Cell],
    selected: &dyn Fn(NoteId) -> bool,
    s: &Style,
) -> Vec<bool> {
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by_key(|i| (cells[*i].string, cells[*i].start, cells[*i].id));
    let mut out = vec![true; cells.len()];
    let mut last: Option<(u8, f32)> = None;
    let gap = s.s(1.0);
    for i in order {
        let c = &cells[i];
        let bx = cell_box(g, c, s);
        let free = match last {
            Some((st, right)) if st == c.string => bx.left() >= right + gap,
            _ => true,
        };
        if free || selected(c.id) {
            last = Some((c.string, bx.right()));
        } else {
            out[i] = false;
        }
    }
    out
}

/// The cell under `p`, the last drawn winning — by what is drawn: a number's box, or a
/// crowded note's dot (fix-ui, review N7: a dot took clicks over the whole box it gave up).
pub fn hit(
    g: &Geo,
    cells: &[Cell],
    p: Pos2,
    selected: &dyn Fn(NoteId) -> bool,
    s: &Style,
) -> Option<usize> {
    let shown = numbered(g, cells, selected, s);
    cells
        .iter()
        .enumerate()
        .rev()
        .find(|(i, c)| hit_box(g, c, shown[*i], s).contains(p))
        .map(|(i, _)| i)
}

/// What a cell answers clicks on: its number's box, or its dot's.
pub fn hit_box(g: &Geo, c: &Cell, numbered: bool, s: &Style) -> Rect {
    if numbered {
        cell_box(g, c, s).expand(s.s(2.0))
    } else {
        Rect::from_center_size(
            pos2(g.x(c.start) + s.s(2.0), g.y(c.string)),
            egui::vec2(s.s(7.0), s.s(7.0)),
        )
    }
}

fn lane(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    body: Rect,
    track: TrackId,
    clip_id: ClipId,
    tuning: &Tuning,
) {
    let s = Style::current();
    let g = geo(app, body, tuning.strings());
    let resp = ui.interact(body, ui.id().with("tab-lane"), Sense::click());
    app.roll_views.drawn_pass = ui.ctx().cumulative_pass_nr();
    app.roll_views.body = body;
    let Some(clip) = clip_of(app, track, clip_id) else {
        return;
    };
    let cells = cells(tuning, clip);
    let cursor = app
        .roll_views
        .cursor
        .filter(|(c, _, _)| *c == clip_id)
        .map(|(_, t, st)| (t, st));
    let ts = app.project().time_signature;
    let bars = (ts.ticks_per_bar(), ts.ticks_per_beat());
    let painter = ui.painter().with_clip_rect(body);
    crate::kit::with_brush(&painter, |b| {
        b.register(body, "tab-lane", &[Tok::Well, Tok::Text, Tok::TextDim], &[]);
        paint::lane(
            b,
            &g,
            tuning,
            &cells,
            &|id| app.selected_notes.contains(&id),
            cursor,
            app.roll_views.focused,
            bars,
            &s,
        );
    });
    if resp.clicked() {
        app.roll_views.focused = true;
        app.roll_views.typed = None;
        if let Some(p) = resp.interact_pointer_pos() {
            let shift = ui.input(|i| i.modifiers.shift);
            let under = {
                let sel = app.selected_notes.clone();
                hit(&g, &cells, p, &|id| sel.contains(&id), &s)
            };
            match under {
                Some(i) => {
                    let id = cells[i].id;
                    if shift {
                        if let Some(k) = app.selected_notes.iter().position(|n| *n == id) {
                            app.selected_notes.remove(k);
                        } else {
                            app.selected_notes.push(id);
                        }
                    } else {
                        app.selected_notes = vec![id];
                    }
                    app.roll_views.cursor = None;
                }
                None => {
                    if !shift {
                        app.selected_notes.clear();
                    }
                    app.roll_views.cursor = g.string_at(p.y).map(|st| {
                        let t = g.ticks(p.x).max(Ticks::ZERO);
                        let grid = app.piano_roll.grid.0.max(1);
                        (clip_id, Ticks(t.0.div_euclid(grid) * grid), st)
                    });
                }
            }
        }
    }
    // A press elsewhere gives the keys back.
    if ui.input(|i| i.pointer.primary_pressed()) && !ui.rect_contains_pointer(body) {
        app.roll_views.focused = false;
        app.roll_views.typed = None;
    }
}

/// Exactly these modifiers (egui's `consume_key` would also take Shift or Alt with them).
fn take(i: &mut egui::InputState, key: egui::Key, alt: bool) -> bool {
    let at = i.events.iter().position(|e| {
        matches!(e, egui::Event::Key { key: k, pressed: true, modifiers: m, .. }
            if *k == key && m.alt == alt && !m.shift && !m.command && !m.ctrl)
    });
    match at {
        Some(p) => {
            i.events.remove(p);
            true
        }
        None => false,
    }
}

const DIGITS: [egui::Key; 10] = [
    egui::Key::Num0,
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
];

/// The tab's keys while it has them: before the keymap's (called where the score's are).
pub fn keys(app: &mut CantusApp, ctx: &egui::Context) {
    let pass = crate::windows::pass_nr(ctx);
    if !app.roll_views.focused || app.roll_views.drawn_pass + 1 < pass {
        app.roll_views.typed = None;
        return;
    }
    let now = ctx.input(|i| i.time);
    // A first digit at the cursor waits for a second; past the moment it is written alone.
    if let Some((d, t0)) = app.roll_views.typed {
        if now - t0 > TWO_DIGITS {
            app.roll_views.typed = None;
            if app.selected_notes.is_empty() {
                write_at_cursor(app, d);
            }
        }
    }
    let digit = ctx.input_mut(|i| DIGITS.iter().position(|k| take(i, *k, false)));
    if let Some(d) = digit {
        type_digit(app, d as u8, now);
    }
    // fix-ui (review B-L2): a first digit waiting for a second asks for the frame its wait
    // ends in, so a lone 0, 1 or 2 is written then, not at the next mouse move.
    if let Some((_, t0)) = app.roll_views.typed {
        let left = (TWO_DIGITS - (now - t0)).max(0.0) + 0.01;
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    for (k, step) in [(egui::Key::ArrowUp, -1i8), (egui::Key::ArrowDown, 1)] {
        if ctx.input_mut(|i| take(i, k, true)) {
            move_string(app, step);
        }
    }
    if ctx.input_mut(|i| take(i, egui::Key::Escape, false)) {
        app.roll_views.typed = None;
        app.roll_views.cursor = None;
        app.roll_views.focused = false;
    }
}

/// The clip the tab edits: the selected one on the selected track.
fn target(app: &CantusApp) -> Option<(TrackId, ClipId, Tuning)> {
    let (t, c) = app.selected_track.zip(app.selected_clip)?;
    Some((t, c, tuning_of(app, t)?))
}

fn type_digit(app: &mut CantusApp, d: u8, now: f64) {
    let fret = match app.roll_views.typed {
        Some((d0, t0)) if now - t0 <= TWO_DIGITS && d0 * 10 + d <= cantus_core::tab::FRETS => {
            app.roll_views.typed = None;
            d0 * 10 + d
        }
        _ => {
            // A digit that cannot start a two-digit fret is the fret itself.
            if d * 10 > cantus_core::tab::FRETS {
                app.roll_views.typed = None;
                if app.selected_notes.is_empty() {
                    write_at_cursor(app, d);
                    return;
                }
                return refret_selected(app, d);
            }
            app.roll_views.typed = Some((d, now));
            if app.selected_notes.is_empty() {
                // Wait for the second digit before writing the note: one undo step.
                return;
            }
            d
        }
    };
    if app.selected_notes.is_empty() {
        write_at_cursor(app, fret);
    } else {
        refret_selected(app, fret);
    }
}

/// Every selected note of the clip to `fret` on its string: one undo step (the second digit
/// of a fret merges into the first's).
pub fn refret_selected(app: &mut CantusApp, fret: u8) {
    let Some((track, clip_id, tuning)) = target(app) else {
        return;
    };
    let Some(clip) = clip_of(app, track, clip_id) else {
        return;
    };
    let cells = cells(&tuning, clip);
    let notes: Vec<Note> = clip
        .notes
        .iter()
        .filter(|n| app.selected_notes.contains(&n.id))
        .filter_map(|n| {
            let string = cells.iter().find(|c| c.id == n.id)?.string;
            refret(&tuning, n, string, fret)
        })
        .collect();
    if notes.is_empty() {
        return;
    }
    let mut ids: Vec<u64> = notes.iter().map(|n| n.id.0).collect();
    ids.sort_unstable();
    app.exec_merging(
        Command::SetNotes {
            track,
            clip: clip_id,
            notes,
        },
        cantus_core::bus::MergeKey::of(&("tab-fret", clip_id.0, ids)),
    );
}

/// A new note at the cursor: `fret` on the cursor's string, the roll's last length.
fn write_at_cursor(app: &mut CantusApp, fret: u8) {
    let Some((track, clip_id, tuning)) = target(app) else {
        return;
    };
    let Some((c, at, string)) = app.roll_views.cursor else {
        return;
    };
    if c != clip_id {
        return;
    }
    let Some(pitch) = tuning.pitch_at(string, fret) else {
        return;
    };
    let len = app.piano_roll.last_note_length.max(Ticks(1));
    let mut note = app.bus.new_note(at, len, pitch, 100);
    let mut t = NoteTech::EMPTY;
    t.string = Some(string);
    note.tech = Some(t);
    let id = note.id;
    if app.exec(Command::InsertNotes {
        track,
        clip: clip_id,
        notes: vec![note],
    }) {
        // The cursor steps on by the note's length, as Guitar Pro's does.
        app.roll_views.cursor = Some((clip_id, at + len, string));
        let _ = id;
    }
}

/// The selected notes to the next string, keeping their pitch.
fn move_string(app: &mut CantusApp, step: i8) {
    if let Some((c, at, s)) = app.roll_views.cursor {
        if app.selected_notes.is_empty() {
            let n = s as i16 + step as i16;
            let max = target(app).map_or(6, |(_, _, t)| t.strings()) as i16;
            app.roll_views.cursor = Some((c, at, n.clamp(1, max) as u8));
            return;
        }
    }
    let Some((track, clip_id, tuning)) = target(app) else {
        return;
    };
    let Some(clip) = clip_of(app, track, clip_id) else {
        return;
    };
    let cells = cells(&tuning, clip);
    let notes: Vec<Note> = clip
        .notes
        .iter()
        .filter(|n| app.selected_notes.contains(&n.id))
        .filter_map(|n| {
            let from = cells.iter().find(|c| c.id == n.id)?.string;
            restring(&tuning, n, from, step)
        })
        .collect();
    if !notes.is_empty() {
        app.exec(Command::SetNotes {
            track,
            clip: clip_id,
            notes,
        });
    }
}

/// The roll's toolbar key for the lane (shown where the tab is offered): *Tab*, a lamp.
pub fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    if !offered(app, track) {
        return;
    }
    let open = is_open(app, track);
    let r = bar.led(
        ui,
        id.with("tab"),
        open,
        "roll_views.tab_show",
        76.0,
        || crate::i18n::t("roll_views.tab_show_tip"),
    );
    if r.is_some_and(|r| r.clicked()) {
        // One track's lane: view state, kept with the song when it is saved (review N6).
        set_open(app, track, !open);
    }
}
