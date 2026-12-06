//! r45:roll — the editor of a hosted instrument's technique map (ADR 0170): a table of the
//! techniques the library answers, each with what it sends before a note — a key-switch, a
//! controller or a program change — and its values; a technique added or removed; a row
//! *learnt* from the next key, controller or program the keyboard sends. Every change is one
//! undo step: the whole map through `Command::SetTechMap`. Reached from the piano roll's
//! toolbar on a hosted instrument's track, beside the Expression Map import.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use cantus_core::play_profile::{Group, TechId, TECHS};
use cantus_core::play_profile_map::{TechMap, TechMapEntry, TechOut, MAX_ENTRIES};
use cantus_core::{Command, InstrumentSpec, TrackId};
use std::time::{Duration, Instant};

/// A learn that hears nothing this long lets go (the controllers' own wait).
pub const LEARN_TIMEOUT: Duration = Duration::from_secs(15);

/// A row of the table: the note without a technique of the map (the ordinario), or an entry.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Default,
    Entry(usize),
}

/// What one message is: the three kinds the map sends.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Key,
    Cc,
    Program,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Key, Kind::Cc, Kind::Program];
    pub fn of(o: &TechOut) -> Kind {
        match o {
            TechOut::Key { .. } => Kind::Key,
            TechOut::Cc { .. } => Kind::Cc,
            TechOut::Program { .. } => Kind::Program,
        }
    }
    pub fn label_key(self) -> &'static str {
        match self {
            Kind::Key => "roll.map.kind.key",
            Kind::Cc => "roll.map.kind.cc",
            Kind::Program => "roll.map.kind.program",
        }
    }
}

/// The editor's state: the track whose map it edits, and the row learning, since when.
#[derive(Clone, Debug, PartialEq)]
pub struct MapEdit {
    pub track: TrackId,
    pub learn: Option<(Row, Instant)>,
}

/// Whether `track` holds a hosted instrument (the only kind that takes a map).
pub fn hosted(app: &CantusApp, track: TrackId) -> bool {
    app.project()
        .track(track)
        .is_some_and(|t| matches!(t.instrument, InstrumentSpec::External(_)))
}

/// The track's map as it stands (an empty one when it has none).
pub fn map_of(app: &CantusApp, track: TrackId) -> TechMap {
    app.project()
        .track(track)
        .and_then(|t| t.tech_map.as_deref().cloned())
        .unwrap_or_default()
}

/// Open the editor on `track`'s map.
pub fn open(app: &mut CantusApp, track: TrackId) {
    app.piano_roll.map_edit = Some(MapEdit { track, learn: None });
}

/// The message a row sends first (the one the table edits), if any.
pub fn first(map: &TechMap, row: Row) -> Option<TechOut> {
    match row {
        Row::Default => map.default.first().copied(),
        Row::Entry(i) => map.entries.get(i).and_then(|e| e.out.first().copied()),
    }
}

/// `map` with `row`'s first message replaced by `out` (`None` removes it); the row's other
/// messages (an import's second and third) are kept.
pub fn with_first(map: &TechMap, row: Row, out: Option<TechOut>) -> TechMap {
    let mut m = map.clone();
    let outs = match row {
        Row::Default => &mut m.default,
        Row::Entry(i) => match m.entries.get_mut(i) {
            Some(e) => &mut e.out,
            None => return m,
        },
    };
    match (out, outs.is_empty()) {
        (Some(o), true) => outs.push(o),
        (Some(o), false) => outs[0] = o,
        (None, false) => {
            outs.remove(0);
        }
        (None, true) => {}
    }
    m
}

/// The key a new key-switch takes: the lowest from key 24 (the libraries' usual zone) no row
/// sends yet.
pub fn free_key(map: &TechMap) -> u8 {
    let used = |k: u8| {
        map.entries
            .iter()
            .flat_map(|e| e.out.iter())
            .chain(map.default.iter())
            .any(|o| matches!(o, TechOut::Key { key, .. } if *key == k))
    };
    (24u8..128).find(|k| !used(*k)).unwrap_or(0)
}

/// A message of `kind` for a row, keeping what it can of `was` (a key's number becomes a
/// controller's value and back).
pub fn of_kind(kind: Kind, was: Option<TechOut>, map: &TechMap) -> TechOut {
    let n = match was {
        Some(TechOut::Key { key, .. }) => Some(key),
        Some(TechOut::Cc { value, .. }) => Some(value),
        Some(TechOut::Program { program }) => Some(program),
        None => None,
    };
    match kind {
        Kind::Key => TechOut::Key {
            key: n.unwrap_or_else(|| free_key(map)),
            velocity: 100,
        },
        Kind::Cc => TechOut::Cc {
            // CC 32 (bank select's low half) is the libraries' usual switch controller.
            cc: match was {
                Some(TechOut::Cc { cc, .. }) => cc,
                _ => 32,
            },
            value: n.unwrap_or(0),
        },
        Kind::Program => TechOut::Program {
            program: n.unwrap_or(0),
        },
    }
}

/// `out` with its first (`second` false) or second value moved by `delta`, kept in range.
pub fn stepped(out: TechOut, second: bool, delta: i32) -> TechOut {
    let mv = |v: u8, lo: i32, hi: i32| (v as i32 + delta).clamp(lo, hi) as u8;
    match out {
        TechOut::Key { key, velocity } if !second => TechOut::Key {
            key: mv(key, 0, 127),
            velocity,
        },
        TechOut::Key { key, velocity } => TechOut::Key {
            key,
            velocity: mv(velocity, 1, 127),
        },
        TechOut::Cc { cc, value } if !second => TechOut::Cc {
            cc: mv(cc, 0, 119),
            value,
        },
        TechOut::Cc { cc, value } => TechOut::Cc {
            cc,
            value: mv(value, 0, 127),
        },
        TechOut::Program { program } => TechOut::Program {
            program: mv(program, 0, 127),
        },
    }
}

/// What a message heard while a row learns becomes: a key pressed (its key and velocity), a
/// controller (its number and value; never a channel mode message, 120–127), a program.
pub fn learnt(ev: &cantus_engine::MidiEvent) -> Option<TechOut> {
    let (a, b) = (ev.data1 & 0x7F, ev.data2 & 0x7F);
    match ev.status & 0xF0 {
        0x90 if b > 0 => Some(TechOut::Key {
            key: a,
            velocity: b,
        }),
        0xB0 if a < 120 => Some(TechOut::Cc { cc: a, value: b }),
        0xC0 => Some(TechOut::Program { program: a }),
        _ => None,
    }
}

/// The techniques a map may add: every one Cantus names, by group, that it does not map yet.
pub fn addable(map: &TechMap) -> Vec<TechId> {
    let mut out = Vec::new();
    for g in Group::ALL {
        for d in TECHS.iter().filter(|d| d.group == g) {
            if !map.entries.iter().any(|e| e.tech == d.id) {
                out.push(d.id);
            }
        }
    }
    out
}

/// The hidden key-switch zone a map's keys give: from its lowest key-switch to its highest.
pub fn key_zone(map: &TechMap) -> Option<(u8, u8)> {
    let keys = map
        .entries
        .iter()
        .flat_map(|e| e.out.iter())
        .chain(map.default.iter())
        .filter_map(|o| match o {
            TechOut::Key { key, .. } => Some(*key),
            _ => None,
        });
    keys.fold(None, |z, k| match z {
        None => Some((k, k)),
        Some((lo, hi)) => Some((lo.min(k), hi.max(k))),
    })
}

/// Store `map` on `track`: one undo step (an empty map removes it). False when refused.
pub fn store(app: &mut CantusApp, track: TrackId, mut map: TechMap) -> bool {
    // A hidden zone follows the key-switches it hides.
    if map.hidden_keys.is_some() {
        map.hidden_keys = key_zone(&map);
    }
    let empty = map.entries.is_empty() && map.default.is_empty() && map.own.is_empty();
    let map = (!empty).then(|| Box::new(map));
    if app.project().track(track).map(|t| t.tech_map.clone()) == Some(map.clone()) {
        return true;
    }
    app.exec(Command::SetTechMap { track, map })
}

/// Add `tech` to the map, sending the next free key-switch. One undo step.
pub fn add(app: &mut CantusApp, track: TrackId, tech: TechId) -> bool {
    let mut m = map_of(app, track);
    if m.entries.len() >= MAX_ENTRIES || m.entries.iter().any(|e| e.tech == tech) {
        return false;
    }
    let out = of_kind(Kind::Key, None, &m);
    m.entries.push(TechMapEntry {
        tech,
        out: vec![out],
    });
    store(app, track, m)
}

/// Remove a row (the default row is emptied, not removed). One undo step.
pub fn remove(app: &mut CantusApp, track: TrackId, row: Row) -> bool {
    let mut m = map_of(app, track);
    match row {
        Row::Default => m.default.clear(),
        Row::Entry(i) if i < m.entries.len() => {
            let id = m.entries.remove(i).tech;
            // A track's own technique goes with its last row.
            if id.is_user() {
                m.own.retain(|o| TechId::user(o.n) != id);
            }
        }
        Row::Entry(_) => return false,
    }
    if let Some(l) = app.piano_roll.map_edit.as_mut() {
        l.learn = None;
    }
    store(app, track, m)
}

/// Set a row's first message. One undo step.
pub fn set_first(app: &mut CantusApp, track: TrackId, row: Row, out: Option<TechOut>) -> bool {
    let m = with_first(&map_of(app, track), row, out);
    store(app, track, m)
}

/// Arm `row` to learn from the next message (again: let go).
pub fn arm(app: &mut CantusApp, row: Row) {
    if let Some(e) = app.piano_roll.map_edit.as_mut() {
        e.learn = match e.learn {
            Some((r, _)) if r == row => None,
            _ => Some((row, Instant::now())),
        };
    }
}

/// A message from a keyboard while a row learns: taken (true) and stored as that row's first
/// message, one undo step; the status line says what was learnt. Called from the
/// controllers' frame before anything else reads the message.
pub fn heard(app: &mut CantusApp, h: &cantus_engine::midi::Heard) -> bool {
    let Some((track, row, since)) = app
        .piano_roll
        .map_edit
        .as_ref()
        .and_then(|e| e.learn.map(|(r, since)| (e.track, r, since)))
    else {
        return false;
    };
    // fix-ui (review N1): a learn lets go by itself — past its time, or once the roll (and
    // so the map's window) is no longer drawn (the B-L1 rule: drawn this pass or the last) —
    // and then the message is played as any other.
    let now = app.theme_ctx.as_ref().map(crate::windows::pass_nr);
    let hidden = now.is_some_and(|n| app.piano_roll.shown_pass + 1 < n);
    if hidden || since.elapsed() > LEARN_TIMEOUT {
        if let Some(e) = app.piano_roll.map_edit.as_mut() {
            e.learn = None;
        }
        return false;
    }
    let Some(out) = learnt(&h.event) else {
        // A key let go or a pressure while learning: nothing to learn, and not played on.
        return matches!(h.event.status & 0xF0, 0x80 | 0xA0 | 0xD0 | 0xE0);
    };
    if let Some(e) = app.piano_roll.map_edit.as_mut() {
        e.learn = None;
    }
    if set_first(app, track, row, Some(out)) {
        app.set_status(tf("roll.map.learnt", &[("what", &out_text(&out))]));
    }
    true
}

/// A message in words: "key C1, velocity 100", "CC 32 = 5", "Program 12".
pub fn out_text(o: &TechOut) -> String {
    match *o {
        TechOut::Key { key, velocity } => tf(
            "roll.map.key_text",
            &[("key", &super::pitch_label(key)), ("vel", &velocity)],
        ),
        TechOut::Cc { cc, value } => tf("roll.map.cc_text", &[("cc", &cc), ("value", &value)]),
        TechOut::Program { program } => tf("roll.map.program_text", &[("program", &program)]),
    }
}

/// The name a row shows.
pub fn row_name(map: &TechMap, row: Row) -> String {
    match row {
        Row::Default => t("roll.map.default"),
        Row::Entry(i) => map
            .entries
            .get(i)
            .map(|e| super::tech::tech_name(e.tech, Some(map)))
            .unwrap_or_default(),
    }
}

/// The table's columns at 100 %: technique, kind, number, value, learn, remove.
const COLS: [f32; 6] = [176.0, 192.0, 96.0, 84.0, 92.0, 28.0];
const GAP: f32 = 6.0;
const ROW_H: f32 = 26.0;

/// The toolbar's key that opens the editor, on a hosted instrument's track (beside the
/// Expression Map import).
pub fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::super::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    if !hosted(app, track) {
        return;
    }
    let r = bar.word(ui, id.with("tech-map"), &t("roll.map.open"), 112.0, || {
        t("roll.map.open_tip")
    });
    if r.is_some_and(|r| r.clicked()) {
        open(app, track);
    }
}

/// Words in a cell: left, elided, in `ink`.
fn words(ui: &egui::Ui, r: egui::Rect, s: &crate::kit::Style, text: &str, ink: egui::Color32) {
    use crate::kit::text::{self, Elide, Policy, Role, Text};
    let tx = Text::new(text, Role::Label, ink)
        .align(egui::Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    crate::kit::with_brush(ui.painter(), |b| {
        let _ = text::paint(b, r, &tx, s.tk());
    });
}

/// A column's head: the section role, in full ink.
fn column_head(ui: &egui::Ui, r: egui::Rect, s: &crate::kit::Style, text: &str) {
    use crate::kit::text::{self, Elide, Policy, Role, Text};
    let tx = Text::new(text, Role::Section, s.t.text)
        .align(egui::Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    crate::kit::with_brush(ui.painter(), |b| {
        let _ = text::paint(b, r, &tx, s.tk());
    });
}

/// A compact button filling `r`; its response.
fn key_at(
    ui: &egui::Ui,
    r: egui::Rect,
    id: egui::Id,
    label: &str,
    kind: crate::kit::dialog::Kind,
) -> egui::Response {
    let s = crate::kit::Style::current();
    let resp = ui.interact(r, id, egui::Sense::click());
    let resp = crate::views::hint::said_with(resp, || label.to_string());
    let st = crate::kit::State::of(&resp, false);
    crate::kit::with_brush(ui.painter(), |b| {
        crate::kit::dialog::button(b, r, &s, st, kind, crate::kit::text::Src::Str(label), None)
    });
    resp
}

/// The cells of one row at `y`, from `x`.
fn cells(x: f32, y: f32, s: &crate::kit::Style) -> [egui::Rect; 6] {
    let mut at = x;
    let h = s.s(ROW_H);
    COLS.map(|w| {
        let r = egui::Rect::from_min_size(egui::pos2(at, y), egui::vec2(s.s(w), h));
        at += s.s(w + GAP);
        r.shrink2(egui::vec2(0.0, s.s(1.0)))
    })
}

/// What a row asked this frame.
enum Ask {
    Kind(Row, Kind),
    Step(Row, bool, i32),
    Learn(Row),
    Remove(Row),
}

/// One row of the table.
fn row(ui: &mut egui::Ui, map: &TechMap, r: Row, learning: Option<Row>) -> Option<Ask> {
    let s = crate::kit::Style::current();
    let w: f32 = COLS.iter().sum::<f32>() + GAP * (COLS.len() - 1) as f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(s.s(w), s.s(ROW_H)), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let c = cells(rect.left(), rect.top(), &s);
    let id = ui
        .id()
        .with(("tech-map-row", r == Row::Default, row_index(r)));
    let first = first(map, r);
    let mut ask = None;
    words(ui, c[0], &s, &row_name(map, r), s.t.text);
    // The kind: Key, CC, Program.
    let labels: Vec<String> = Kind::ALL.iter().map(|k| t(k.label_key())).collect();
    let srcs: Vec<crate::kit::text::Src<'_>> = labels
        .iter()
        .map(|l| crate::kit::text::Src::Str(l.as_str()))
        .collect();
    let at = first.map_or(srcs.len(), |o| Kind::of(&o) as usize); // none lit: it sends nothing
    let (_, pick) = crate::kit::widgets::Segmented::new(at, &srcs)
        .name("roll.map.kind")
        .id(id.with("kind"))
        .size(COLS[1], ROW_H - 2.0)
        .show_at(ui, c[1]);
    if let Some(k) = pick {
        ask = Some(Ask::Kind(r, Kind::ALL[k]));
    }
    // The number and the value, each a field with ‹ › (Shift: an octave, or ten).
    let (a, b) = match first {
        Some(TechOut::Key { key, velocity }) => {
            (super::pitch_label(key).to_string(), velocity.to_string())
        }
        Some(TechOut::Cc { cc, value }) => (cc.to_string(), value.to_string()),
        Some(TechOut::Program { program }) => (program.to_string(), "—".to_string()),
        None => ("—".to_string(), "—".to_string()),
    };
    let big = ui.input(|i| i.modifiers.shift);
    let step = |second: bool| match first {
        Some(TechOut::Key { .. }) if big && !second => 12,
        _ if big => 10,
        _ => 1,
    };
    for (i, (v, second)) in [(&a, false), (&b, true)].into_iter().enumerate() {
        let on = first.is_some() && !(second && matches!(first, Some(TechOut::Program { .. })));
        if !on {
            // Nothing to set here (a program has no value; a row that sends nothing): a dash.
            let at = c[2 + i].shrink2(egui::vec2(s.s(26.0), 0.0));
            words(ui, at, &s, "—", s.t.text_dim);
            continue;
        }
        let name = if second {
            "roll.map.value"
        } else {
            "roll.map.number"
        };
        let (_, clicks) = crate::kit::widgets::MenuField::new(v)
            .list(false)
            .steppers(true)
            .name(name)
            .id(id.with(("v", i)))
            .show_at(ui, c[2 + i]);
        if clicks.prev {
            ask = Some(Ask::Step(r, second, -step(second)));
        } else if clicks.next {
            ask = Some(Ask::Step(r, second, step(second)));
        }
    }
    let listening = learning == Some(r);
    let (label, kind) = if listening {
        (t("roll.map.listening"), crate::kit::dialog::Kind::Primary)
    } else {
        (t("roll.map.learn"), crate::kit::dialog::Kind::Secondary)
    };
    if key_at(ui, c[4], id.with("learn"), &label, kind).clicked() {
        ask = Some(Ask::Learn(r));
    }
    let can_remove = r != Row::Default || first.is_some();
    if can_remove && remove_key(ui, c[5], id.with("remove")).clicked() {
        ask = Some(Ask::Remove(r));
    }
    ask
}

/// The row's remove key: a drawn × (as the dialog's close key), a well under the hand.
fn remove_key(ui: &egui::Ui, r: egui::Rect, id: egui::Id) -> egui::Response {
    let s = crate::kit::Style::current();
    let resp = ui.interact(r, id, egui::Sense::click());
    let resp = crate::views::hint::said_with(resp, || t("roll.map.remove"));
    let hot = resp.hovered();
    crate::kit::with_brush(ui.painter(), |b| {
        b.register(
            r,
            "remove",
            &[crate::kit::Tok::Text, crate::kit::Tok::TextDim],
            &[],
        );
        if hot {
            b.rrect(
                r,
                s.s(4.0),
                crate::kit::Fill::Solid(crate::kit::color::mix(s.t.menu, s.t.text, 0.10)),
            );
        }
        let c = r.center();
        let (a, w) = (s.s(4.0), s.s(1.5));
        let ink = if hot { s.t.text } else { s.t.text_dim };
        b.segment(
            c - egui::Vec2::splat(a),
            c + egui::Vec2::splat(a),
            w,
            ink,
            true,
        );
        b.segment(c + egui::vec2(-a, a), c + egui::vec2(a, -a), w, ink, true);
    });
    resp
}

fn row_index(r: Row) -> usize {
    match r {
        Row::Default => usize::MAX,
        Row::Entry(i) => i,
    }
}

/// The editor's window, while it is open: drawn every frame by the piano roll.
pub fn window(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(edit) = app.piano_roll.map_edit.clone() else {
        return;
    };
    let track = edit.track;
    if !hosted(app, track) {
        app.piano_roll.map_edit = None;
        return;
    }
    // A learn that heard nothing lets go.
    if edit
        .learn
        .is_some_and(|(_, since)| since.elapsed() > LEARN_TIMEOUT)
    {
        if let Some(e) = app.piano_roll.map_edit.as_mut() {
            e.learn = None;
        }
    }
    let learning = app
        .piano_roll
        .map_edit
        .as_ref()
        .and_then(|e| e.learn.map(|(r, _)| r));
    if learning.is_some() {
        // The status line, the listening key and the timeout all move without the mouse.
        ctx.request_repaint_after(Duration::from_millis(250));
    }
    let map = map_of(app, track);
    let name = app
        .project()
        .track(track)
        .map(|t| t.name.clone())
        .unwrap_or_default();
    let title = tf("roll.map.title", &[("track", &name)]);
    let mut asks: Vec<Ask> = Vec::new();
    let mut close = false;
    let mut add_pick: Option<TechId> = None;
    let mut hide: Option<bool> = None;
    crate::kit::dialog::window(title.clone())
        .id(egui::Id::new("cantus-tech-map"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            if crate::kit::dialog::title(ui, &title) {
                close = true;
            }
            let s = crate::kit::Style::current();
            let w: f32 = COLS.iter().sum::<f32>() + GAP * (COLS.len() - 1) as f32;
            {
                use crate::kit::{prose, text::Role};
                let lines = prose::wrap(ui.ctx(), &t("roll.map.lead"), Role::Body, s.tk(), s.s(w));
                let (lead, _) = ui.allocate_exact_size(
                    egui::vec2(s.s(w), lines.height() + s.s(8.0)),
                    egui::Sense::hover(),
                );
                crate::kit::with_brush(ui.painter(), |b| {
                    let _ = prose::paint(
                        b,
                        lead,
                        &lines,
                        Role::Body,
                        s.tk(),
                        s.t.text,
                        egui::Align2::LEFT_TOP,
                    );
                });
            }
            // The heads of the columns.
            let (head, _) =
                ui.allocate_exact_size(egui::vec2(s.s(w), s.s(22.0)), egui::Sense::hover());
            let c = cells(head.left(), head.top() - s.s(2.0), &s);
            for (i, key) in [
                "roll.map.col.tech",
                "roll.map.col.kind",
                "roll.map.col.number",
                "roll.map.col.value",
            ]
            .iter()
            .enumerate()
            {
                // Full ink (text_dim on the sheet read 4.1:1 in Night at 100 %); a section's
                // face tells the heads from the rows.
                column_head(ui, c[i], &s, &t(key));
            }
            egui::ScrollArea::vertical()
                .max_height(s.s(ROW_H * 10.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = s.s(4.0);
                    if let Some(a) = row(ui, &map, Row::Default, learning) {
                        asks.push(a);
                    }
                    for i in 0..map.entries.len() {
                        if let Some(a) = row(ui, &map, Row::Entry(i), learning) {
                            asks.push(a);
                        }
                    }
                    if map.entries.is_empty() {
                        let (r, _) = ui.allocate_exact_size(
                            egui::vec2(s.s(w), s.s(ROW_H)),
                            egui::Sense::hover(),
                        );
                        words(ui, r, &s, &t("roll.map.empty"), s.t.text);
                    }
                });
            ui.add_space(s.s(6.0));
            // Add a technique: the ones Cantus names that the map does not map yet.
            let choices = addable(&map);
            ui.horizontal(|ui| {
                let resp = crate::kit::dialog::compact_ui(
                    ui,
                    &t("roll.map.add"),
                    crate::kit::dialog::Kind::Secondary,
                );
                egui::Popup::menu(&resp)
                    .frame(egui::Frame::NONE)
                    .show(|ui| {
                        egui::ScrollArea::vertical()
                            .max_height(s.s(360.0))
                            .show(ui, |ui| {
                                add_pick = add_menu(ui, &choices, &map);
                            });
                        if add_pick.is_some() {
                            ui.close();
                        }
                    });
            });
            ui.add_space(s.s(4.0));
            let zone = key_zone(&map);
            let hidden = map.hidden_keys.is_some();
            let label = match zone {
                Some((lo, hi)) => tf(
                    "roll.map.hide",
                    &[
                        ("lo", &super::pitch_label(lo)),
                        ("hi", &super::pitch_label(hi)),
                    ],
                ),
                None => t("roll.map.hide_none"),
            };
            if super::super::interop::form::choice(ui, hidden, zone.is_some(), &label) {
                hide = Some(!hidden);
            }
            super::super::interop::form::buttons(ui, |ui| {
                if super::super::interop::form::button(ui, &t("roll.map.done"), true, true) {
                    close = true;
                }
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        if learning.is_some() {
            if let Some(e) = app.piano_roll.map_edit.as_mut() {
                e.learn = None;
            }
        } else {
            close = true;
        }
    }
    for a in asks {
        match a {
            Ask::Kind(r, k) => {
                let m = map_of(app, track);
                let out = of_kind(k, first(&m, r), &m);
                set_first(app, track, r, Some(out));
            }
            Ask::Step(r, second, d) => {
                if let Some(o) = first(&map_of(app, track), r) {
                    set_first(app, track, r, Some(stepped(o, second, d)));
                }
            }
            Ask::Learn(r) => arm(app, r),
            Ask::Remove(r) => {
                remove(app, track, r);
            }
        }
    }
    if let Some(id) = add_pick {
        add(app, track, id);
    }
    if let Some(on) = hide {
        let mut m = map_of(app, track);
        m.hidden_keys = if on { key_zone(&m) } else { None };
        store(app, track, m);
    }
    if close {
        app.piano_roll.map_edit = None;
    }
}

/// The add menu: every technique not mapped yet, under its group's band; the one clicked.
fn add_menu(ui: &mut egui::Ui, choices: &[TechId], map: &TechMap) -> Option<TechId> {
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let names: Vec<String> = choices
        .iter()
        .map(|id| super::tech::tech_name(*id, Some(map)))
        .collect();
    let mut items: Vec<Item<'_>> = Vec::new();
    let mut order: Vec<Option<TechId>> = Vec::new();
    let mut last: Option<Group> = None;
    for (i, id) in choices.iter().enumerate() {
        let g = id.group();
        if last != Some(g) {
            items.push(Item::Band(Src::Key(g.name_key())));
            order.push(None);
            last = Some(g);
        }
        items.push(Item::Action {
            label: Src::Str(&names[i]),
            check: Check::Off,
            shortcut: None,
            submenu: false,
            enabled: true,
        });
        order.push(Some(*id));
    }
    let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 220.0);
    clicks.clicked.and_then(|i| order.get(i).copied().flatten())
}
