//! The inspector (ADR 0024 §7): the selected channel's whole strip as a **signal-flow
//! sheet**, in the kit's look.
//!
//! - **It follows what was clicked last**: a strip on the desk shows that channel; a
//!   track header shows the track with its channel below; a clip or notes show them,
//!   above their track's channel. The title row says which — "Mixer – Keys", the context
//!   part dimmed (FL).
//! - **Top to bottom, the signal's own order**: input → inserts as tiles (▸ opens a mini
//!   view of the effect without its editor) → the strip EQ as a display that is a
//!   control → sends → routing and delay compensation → output; the channel's fader,
//!   pan and meter pinned at the bottom (Bitwig), so a channel can be mixed without the
//!   desk.
//! - **One row grammar** (`inspector_sheet`): label | value rows of 24 pt, labels
//!   right-aligned in a fixed column, every value in a well; what does not apply is
//!   dimmed, never hidden.
//! - **Resizable and collapsible**: 280 pt by default, 220–420 by dragging its edge, a
//!   snap at 280, right-click resets, double-click (or the chevron) collapses it to a
//!   24-pt rail. The host (a dock) reads [`desired_width`] to size itself.
//!
//! Performance: rows are painted through one brush; values are formatted when they
//! change (`Fmt`), lists are built when their menu opens, curves when their settings
//! move.

#[path = "inspector_audio.rs"]
pub mod audio;
#[path = "inspector_card51.rs"]
pub mod card; // r51:w-editors — the channel card (the board «Ficha del canal»)
#[path = "inspector_channel.rs"]
mod channel;
#[path = "inspector_eq.rs"]
mod eq;
#[path = "inspector_hosted.rs"]
mod hosted;
#[path = "inspector_look.rs"]
pub(crate) mod look; // r39:lo-mixer
#[path = "inspector_menus.rs"]
mod menus;
#[path = "inspector_mini.rs"]
mod mini;
/// A hosted instrument's parameters, automatable and modulatable (ADR 0057).
#[path = "modulator_hosted.rs"]
mod modulator_hosted;
/// The Modulators section (ADR 0057).
#[path = "modulator_section.rs"]
mod modulators;
/// Note effects and a clip's groove (round 31, ADR 0069).
#[path = "inspector_notefx.rs"]
mod notefx;
#[path = "inspector_pads.rs"]
mod pads;
#[path = "inspector_receives.rs"]
mod receives;
#[path = "inspector_record.rs"]
mod record;
#[path = "inspector_sections.rs"]
mod sections; // r39:el-mixer
#[path = "inspector_sends.rs"]
mod sends;
#[path = "inspector_sheet.rs"]
pub(crate) mod sheet; // r35:dancer — the dancer's rows (views/inst/dancer.rs)
#[path = "inspector_taps.rs"]
mod taps; // r40:pads — Hear the key, Record: Before FX · After FX (ADR 0118)
#[path = "inspector_track.rs"]
mod track;
#[path = "inspector_warp.rs"]
pub mod warp;

use crate::app::CantusApp;
use crate::kit::color::shade;
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{cache, Brush, Fill, State, Style};
use cantus_core::{ClipId, Command, EffectId, MergeKey, StripId, TrackId};
use egui::{pos2, Align2, Id, Rect, Sense, Vec2};
pub use menus::MenuId;
use sheet::{Fmt, Sheet};

/// The default width, and where a drag snaps.
pub const WIDTH: f32 = 280.0;
pub const MIN_WIDTH: f32 = 220.0;
pub const MAX_WIDTH: f32 = 420.0;
/// The collapsed panel.
pub const RAIL: f32 = 24.0;
/// How close a drag must come to [`WIDTH`] to land on it.
const SNAP: f32 = 10.0;
const TITLE: f32 = 28.0;

/// What the inspector is about.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    /// A strip chosen on the desk: its channel alone.
    Strip(StripId),
    /// A track header: the track, then its channel.
    Track(TrackId),
    /// A clip: the clip, then its track's channel.
    Clip(TrackId, ClipId),
    /// Notes in the piano roll: them, then their track's channel.
    Notes(TrackId, ClipId),
    /// Nothing selected: the master.
    Master,
}

/// A list the inspector has open, and the field it hangs from.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MenuOpen {
    pub id: MenuId,
    pub anchor: Rect,
}

/// What a row asks for; run after painting, when the project is no longer borrowed.
#[derive(Clone, Debug)]
pub enum Act {
    Exec(Command),
    Merge(Command, MergeKey),
    EndGesture,
    StripGain(StripId, f32),
    ToggleSolo(StripId),
    SelectTrack(TrackId),
    OpenEditor(StripId, EffectId),
    /// An instrument's window: opened, or brought back and to the front (ADR 0051).
    OpenInstrument(TrackId),
    /// A hosted plug-in's window that floats on its own: closed (ADR 0051 §3).
    CloseInstrument(TrackId),
    OpenPulsus(TrackId, cantus_core::PadId),
    /// Open the device picker (round 20): swap the instrument, add or swap an insert.
    Pick(crate::picker::PickPurpose),
    /// A device dragged from the browser and let go on a row (round 43, `polish`).
    Drop(crate::picker::PickPurpose, crate::picker::PickChoice),
    SelectPad(usize),
    LoadSample(TrackId, usize),
    RemovePad(TrackId, usize),
    Flat(StripId),
    /// The audio clip section's buttons (locate, show, normalise).
    Audio(audio::AudioAct),
    /// The clip section's link row (round 26): select the copies, make unique, link to….
    Link(TrackId, ClipId, track::LinkAct),
    /// The Modulators section's rows (ADR 0057).
    Mod(modulators::ModAct),
    /// The warp section's keys (round 29, ADR 0061).
    Warp(warp::WarpAct),
    /// Which editor a hosted plug-in shows, and its default (ADR 0073).
    HostedView(
        crate::views::plugin_notice::Target,
        crate::hosted_view::ViewAct,
    ),
    /// A hosted plug-in's *Reload* and where it runs (round 29, ADR 0063).
    Hosting(
        crate::views::plugin_notice::Target,
        crate::views::plugin_notice::MenuAct,
    ),
    /// Freeze, unfreeze, low-latency monitoring (round 29, ADR 0064).
    Freeze(crate::views::freeze_view::InspAct),
    /// Arm a MIDI learn of the target (round 29, review 4 of ADR 0062, #21); `Forget`
    /// its controllers.
    Learn(cantus_core::controller::MappingTarget),
    ForgetSlot(EffectId),
    /// Note effects and grooves (round 31, ADR 0069).
    NoteFx(notefx::NfAct),
    /// *Show in the arrangement*: the track's automation lanes, in view (round 39).
    ShowLanes(TrackId),
    /// r40:pads — *Hear the key* (ADR 0118): the keyed insert whose key is heard, or none.
    HearKey(Option<EffectId>),
    /// r46:input-well - a pick in a strip's input menu (ADR 0176).
    InputWell(StripId, crate::views::input_well::Choice),
    /// r50:notes — the lists of whose notes a track takes (ADR 0191).
    NotesFrom(crate::views::notes_from::Act),
}

/// The inspector's own state: what it follows, its size, and what it keeps between
/// frames so that nothing is rebuilt that has not changed.
pub struct Inspector {
    /// What was clicked last, as the selection calls report it ([`Inspector::follow`]).
    follow: Option<Subject>,
    /// The notes selection last seen (count, first id), to notice a new one.
    notes_seen: (usize, u64),
    /// The subject shown last frame (the text cache is cleared when it changes).
    shown: Option<Subject>,
    /// The width asked for (points); the host sizes its dock from [`desired_width`].
    pub width: f32,
    pub collapsed: bool,
    /// The host's width last frame: a change there is the dock's divider being dragged.
    host_seen: f32,
    brush: Brush,
    fmt: Fmt,
    acts: Vec<Act>,
    menu: Option<MenuOpen>,
    /// The list open last frame, and the frame it opened in (the click that opened it
    /// is not a click outside it).
    menu_seen: Option<MenuId>,
    menu_pass: u64,
    /// A native instrument's spec, copied when the project changes (its strip is drawn
    /// by the instrument's editor, which needs the application too).
    native: Option<(u64, TrackId, cantus_core::NativeSpec)>,
    /// Where the scrollbar asked the sheet to be.
    scroll_to: Option<f32>,
    chan: channel::Chan,
}

impl Default for Inspector {
    fn default() -> Self {
        Inspector {
            follow: None,
            notes_seen: (0, 0),
            shown: None,
            width: WIDTH,
            collapsed: false,
            host_seen: f32::NAN,
            brush: Brush::default(),
            fmt: Fmt::default(),
            acts: Vec::new(),
            menu: None,
            menu_seen: None,
            menu_pass: 0,
            native: None,
            scroll_to: None,
            chan: channel::Chan::default(),
        }
    }
}

impl std::fmt::Debug for Inspector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Inspector")
            .field("follow", &self.follow)
            .field("width", &self.width)
            .field("collapsed", &self.collapsed)
            .finish_non_exhaustive()
    }
}

impl Inspector {
    /// Open an insert's view under its tile, as its ▸ does (r37:library: the site's Delay
    /// picture, whose only face is this view).
    pub fn open_insert_view(&mut self, effect: cantus_core::EffectId) {
        if !self.chan.open.contains(&effect) {
            self.chan.open.push(effect);
        }
    }

    /// Say what was clicked last. The selection calls (`select_strip`, `select_track`,
    /// `select_clip`) report here, so the inspector knows a strip click from a track
    /// click even when both leave the same things selected.
    /// Whether the master was chosen last (the desk's master strip).
    pub fn follows_master(&self) -> bool {
        matches!(self.follow, Some(Subject::Master))
    }

    pub fn follow(&mut self, s: Subject) {
        self.follow = Some(s);
    }

    /// Open or close an insert's mini view (its tile's ▸).
    pub fn toggle_mini(&mut self, e: EffectId) {
        match self.chan.open.iter().position(|x| *x == e) {
            Some(i) => {
                self.chan.open.remove(i);
            }
            None => self.chan.open.push(e),
        }
    }

    /// Collapse to the rail, or open again (the I key's action).
    pub fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
    }

    /// Set the width as a drag would: kept in 220–420, snapped to 280 when near it.
    pub fn set_width(&mut self, w: f32) {
        let w = w.clamp(MIN_WIDTH, MAX_WIDTH);
        self.width = if (w - WIDTH).abs() < SNAP { WIDTH } else { w };
    }

    /// A sheet over `ui` that paints through this inspector's brush.
    fn sheet<'a>(&'a mut self, ui: &'a mut egui::Ui, s: &Style, col: f32) -> Sheet<'a> {
        Sheet {
            ui,
            b: &mut self.brush,
            fmt: &mut self.fmt,
            acts: &mut self.acts,
            menu: &mut self.menu,
            s: *s,
            col,
            last_led: Rect::NOTHING,
            flow: Default::default(), // r51:w-editors
        }
    }
}

/// The width the host should give the inspector: its own, or the rail's.
pub fn desired_width(app: &CantusApp) -> f32 {
    if app.inspector.collapsed {
        RAIL
    } else {
        app.inspector.width
    }
}

/// Screenshots and tests: unfold the section titled `key` (round 39, des-mixer: routing,
/// recording, automation, level, freeze start folded), as a click on its folded row does.
pub fn unfold(ctx: &egui::Context, key: &str) {
    sheet::unfold(ctx, key);
}

/// The subject: what was clicked last, when the selection still agrees with it; else
/// what the selection says.
pub fn subject(app: &CantusApp) -> Subject {
    let p = app.project();
    let track_ok = |t: TrackId| app.selected_track == Some(t) && p.track(t).is_some();
    let clip_ok = |t: TrackId, c: ClipId| {
        track_ok(t)
            && app.selected_clip == Some(c)
            && p.track(t).is_some_and(|x| x.clip(c).is_some())
    };
    let notes = !app.selected_notes.is_empty();
    match app.inspector.follow {
        Some(Subject::Strip(s)) if app.selected_strip == Some(s) && p.strip(s).is_some() => {
            return Subject::Strip(s)
        }
        Some(Subject::Track(t)) if track_ok(t) => return Subject::Track(t),
        // The master chosen on the desk (ADR 0026).
        Some(Subject::Master) => return Subject::Master,
        Some(Subject::Clip(t, c) | Subject::Notes(t, c)) if clip_ok(t, c) => {
            return if notes {
                Subject::Notes(t, c)
            } else {
                Subject::Clip(t, c)
            };
        }
        _ => {}
    }
    if let (Some(t), Some(c)) = (app.selected_track, app.selected_clip) {
        if notes && clip_ok(t, c) {
            return Subject::Notes(t, c);
        }
    }
    // A strip that the selected track does not feed was chosen on its own.
    if let Some(s) = app.selected_strip.filter(|s| p.strip(*s).is_some()) {
        let fed = app
            .selected_track
            .and_then(|t| p.track(t))
            .is_some_and(|t| t.strip == Some(s));
        if !fed {
            return Subject::Strip(s);
        }
    }
    if let Some(t) = app.selected_track.filter(|t| p.track(*t).is_some()) {
        return Subject::Track(t);
    }
    Subject::Master
}

/// The strip a subject's channel sheet is about, if it has one.
pub fn strip_of(app: &CantusApp, s: Subject) -> Option<StripId> {
    let p = app.project();
    match s {
        Subject::Strip(id) => Some(id),
        Subject::Track(t) | Subject::Clip(t, _) | Subject::Notes(t, _) => {
            p.track(t).and_then(|t| t.strip)
        }
        Subject::Master => None,
    }
}

pub fn show(app: &mut CantusApp, ui: &mut egui::Ui) {
    let mut st = std::mem::take(&mut app.inspector);
    // A new notes selection is a click on notes.
    let sig = (
        app.selected_notes.len(),
        app.selected_notes.first().map_or(0, |n| n.0),
    );
    if sig != st.notes_seen {
        st.notes_seen = sig;
        if sig.0 > 0 {
            if let (Some(t), Some(c)) = (app.selected_track, app.selected_clip) {
                st.follow = Some(Subject::Notes(t, c));
            }
        }
    }
    app.inspector.follow = st.follow;
    st.frame(app, ui);
    // A selection call made while the rows acted landed on the placeholder: keep it.
    let late = app.inspector.follow;
    app.inspector = st;
    if late.is_some() && late != app.inspector.follow {
        app.inspector.follow = late;
    }
}

impl Inspector {
    fn frame(&mut self, app: &mut CantusApp, ui: &mut egui::Ui) {
        let s = Style::current();
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        // The host's divider moved (or this is the first frame): take its width, within
        // the range and the snap. A host narrower than the rail is the rail's own.
        let host = full.width();
        if self.host_seen.is_nan() || (host - self.host_seen).abs() > 0.5 {
            if !self.collapsed && host > RAIL + 1.0 {
                self.set_width(host);
            }
            self.host_seen = host;
        }
        let w = if self.collapsed {
            RAIL * s.k
        } else {
            self.width.min(full.width())
        };
        let rect = Rect::from_min_max(pos2(full.right() - w, full.top()), full.max);
        let painter = ui.painter_at(full);
        self.brush.begin(ui.ctx());
        if rect.left() > full.left() + 0.5 {
            // Room the host gave beyond the panel's width: the workspace's ground.
            let gap = Rect::from_min_max(full.min, pos2(rect.left(), full.bottom()));
            self.brush.rect(gap, Fill::Solid(s.t.ink));
        }
        let subject = subject(app);
        if self.shown != Some(subject) {
            self.shown = Some(subject);
            self.fmt.clear();
            self.menu = None;
        }
        if self.collapsed {
            self.rail(app, ui, rect, &s, subject);
            self.brush.flush(&painter);
            return;
        }
        self.brush.rect(rect, Fill::Solid(s.t.panel));
        self.edge(ui, rect, &s);
        let title = Rect::from_min_size(rect.min, Vec2::new(rect.width(), s.s(TITLE)));
        self.title(app, ui, title, &s, subject);
        // r39:lo-mixer — every subject's level is its Level section (des-mixer): no
        // pinned strip at the panel's foot.
        let body = Rect::from_min_max(pos2(rect.left(), title.bottom()), rect.max);
        // r39:el-mixer — des-mixer: the sections on the panel's base.
        self.brush.rect(body, Fill::Solid(s.t.panel));
        self.brush.flush(&painter);

        self.acts.clear();
        // The sheet scrolls under a kit scrollbar that is always there (ADR 0024 §10).
        let lane = Rect::from_min_max(
            pos2(body.right() - s.s(7.0), body.top() + s.s(2.0)),
            pos2(body.right() - s.s(1.0), body.bottom() - s.s(2.0)),
        );
        let area = Rect::from_min_max(body.min, pos2(lane.left() - s.s(1.0), body.bottom()));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(area)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(area.intersect(ui.clip_rect()));
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("inspector-sheet")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(y) = self.scroll_to.take() {
            scroll = scroll.vertical_scroll_offset(y);
        }
        let out = scroll.show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.body(app, ui, &s, subject);
        });
        let content = out.content_size.y.max(1.0);
        let len = (out.inner_rect.height() / content).min(1.0);
        let mut start = out.state.offset.y / content;
        let bar =
            crate::kit::widgets::scrollbar(ui, lane, Id::new("inspector-scroll"), &mut start, len);
        if bar.dragged() {
            self.scroll_to = Some(start * content);
        }
        menus::show(self, app, ui, &s);
        let acts = std::mem::take(&mut self.acts);
        for a in acts.iter().cloned() {
            apply(app, a);
        }
        self.acts = acts;
        // Round 25: the route menus the Receives rows open, and what they hand over.
        super::route_menu::show(app, ui, super::route_menu::inspector_owner());
    }

    /// Everything between the title and the pinned strip, in the signal's order.
    fn body(&mut self, app: &mut CantusApp, ui: &mut egui::Ui, s: &Style, subject: Subject) {
        let painter = ui.painter().clone();
        self.brush.begin(ui.ctx());
        let w = ui.available_width();
        // r39:el-mixer — des-mixer's label column, left-aligned; wide enough for the Spanish
        // labels whole ("Automatización", "Comp. retardo").
        let col = (w * 0.34).clamp(80.0, 120.0);
        let strip = strip_of(app, subject);
        // What sits above the channel: the track, the clip or the notes.
        {
            let mut sh = self.sheet(ui, s, col);
            match subject {
                Subject::Track(t) => {
                    track::rows(&mut sh, app, t);
                    // Its note effects (round 31, ADR 0069): where the notes go before the
                    // instrument below plays them.
                    if !audio_track(app, t) {
                        notefx::chain(&mut sh, app, t);
                    }
                    // An audio track: its audio clip's section where an instrument's
                    // would be (its input and recording are in the channel below).
                    if audio_track(app, t) {
                        if let Some(c) = crate::record_session::inspected_audio_clip(app, t) {
                            audio::show(&mut sh, app, t, c);
                            warp::show(&mut sh, app, t, c);
                        }
                    }
                }
                Subject::Clip(t, c) => {
                    track::clip(&mut sh, app, t, c);
                    audio::show(&mut sh, app, t, c);
                    // A note clip's groove and bake (round 31, ADR 0069).
                    notefx::clip(&mut sh, app, t, c);
                    // The clip's warp (round 29, ADR 0061).
                    warp::show(&mut sh, app, t, c);
                }
                Subject::Notes(t, c) => track::notes(&mut sh, app, t, c),
                _ => {}
            }
        }
        self.brush.flush(&painter);
        if let Some(t) = match subject {
            Subject::Track(t) if !audio_track(app, t) => Some(t),
            _ => None,
        } {
            // The instrument's section may hold the instrument editor's own widgets:
            // it flushes the brush around them so they paint under nothing of ours.
            track::instrument(self, app, ui, s, col, t);
        }
        self.brush.begin(ui.ctx());
        let mut chan = std::mem::take(&mut self.chan);
        // r51:w-editors — the channel's card: a strip shown in the card look.
        let carded = card_strip(app, subject);
        {
            let mut sh = self.sheet(ui, s, col);
            sh.flow.card = card::on(app);
            if let Some((ms, hue)) =
                carded.and_then(|(id, hue)| app.project().strip(id).map(|m| (m, hue)))
            {
                card::card(&mut sh, app, ms, hue, &mut chan.level_meter);
                if sheet::is_open(sh.ui.ctx(), "inspector.level") {
                    sections::level(&mut sh, app, Some(ms), false, &mut chan.level_meter);
                }
            }
            channel::show(&mut sh, &mut chan, app, subject, strip);
            // The Modulators of the track, its channel, the master (ADR 0057): folded with
            // their count after the channel's sections (des-mixer), a click away.
            for (host, key) in modulators::hosts(app, subject) {
                let n = app.project().modulators(host).map_or(0, |l| l.len());
                let count = sheet::name(sh.fmt.get(
                    cache::key(("insp-mods-n", host)),
                    n as u64,
                    |b| {
                        if n > 0 {
                            use std::fmt::Write as _;
                            let _ = write!(b, "{n}");
                        }
                    },
                ));
                if sh.fold(key, n > 0, &count) {
                    modulators::show(&mut sh, app, host, key);
                }
            }
            // r51:w-editors — the card look's last tile: Pre FX and the delay compensation.
            if card::on(app) {
                record::input_tile(&mut sh, app, strip);
            }
            if sh.flow.on {
                sh.end_tiles();
            }
            sh.ui.add_space(s.d(10.0));
        }
        self.chan = chan;
        self.brush.flush(&painter);
    }

    /// The panel's left edge: drag to resize (220–420, snapping at 280), right-click to
    /// reset, double-click to collapse.
    fn edge(&mut self, ui: &mut egui::Ui, rect: Rect, s: &Style) {
        let grip = Rect::from_min_max(rect.min, pos2(rect.left() + s.s(5.0), rect.bottom()));
        let r = ui.interact(grip, Id::new("inspector-edge"), Sense::click_and_drag());
        if r.drag_started() {
            ui.data_mut(|d| d.insert_temp(Id::new("inspector-edge-raw"), self.width));
        }
        if r.dragged() {
            // The raw width follows the pointer; the snap applies to what is shown, so
            // a drag passes through 280 instead of sticking to it.
            let dx = r.drag_delta().x;
            let width = self.width;
            let raw = ui.data_mut(|d| {
                let v = d.get_temp_mut_or_insert_with(Id::new("inspector-edge-raw"), || width);
                *v -= dx;
                *v
            });
            self.set_width(raw);
        }
        if r.secondary_clicked() {
            self.width = WIDTH;
        }
        if r.double_clicked() {
            self.collapsed = true;
        }
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            let name = self.fmt.tr("inspector.edge_tip");
            hint::set_text(ui.ctx(), name, "", Caps::NONE);
        }
        let st = State::of(&r, false);
        let line = if st.hovered || st.active {
            s.t.focus
        } else {
            shade(s.t.panel, -0.16)
        };
        let px = self.brush.px();
        self.brush
            .vline(rect.left() + px * 0.5, rect.top(), rect.bottom(), px, line);
    }

    /// The head (des-mixer, 28 high): `surface`, a 3-pt stripe in the subject's colour at
    /// its left, the strip's number (Regular 10, ink 3) and its name (Medium 13, ink 1),
    /// what it is at the right (Regular 11, ink 3: "Mixer strip", "Track"…) and the more
    /// key (the panel's menu: its width, collapse).
    fn title(
        &mut self,
        app: &CantusApp,
        ui: &mut egui::Ui,
        rect: Rect,
        s: &Style,
        subject: Subject,
    ) {
        use crate::views::mixer::look::{self, W};
        let p = look::Pal::of(s);
        let b = &mut self.brush;
        b.register(
            rect,
            "title_row",
            &[
                crate::kit::Tok::Strip,
                crate::kit::Tok::Text,
                crate::kit::Tok::TextDim,
            ],
            &[],
        );
        // r51:w-editors — in the card look a strip's title is its card's band: the desk's
        // bright band in its colour, inset as the card, its words in the band's ink.
        let banded = card_strip(app, subject).map(|(_, hue)| card::band(hue, s));
        let (ink1, ink3) = match banded {
            Some((_, ink)) => (ink, ink),
            None => (p.ink1, p.ink3),
        };
        if let Some((fill, _)) = banded {
            b.rect(b.snap_rect(rect), Fill::Solid(p.base));
            let band = Rect::from_min_max(
                pos2(rect.left() + s.s(card::INSET), rect.top() + s.s(4.0)),
                pos2(rect.right() - s.s(card::INSET), rect.bottom()),
            );
            b.rrect(b.snap_rect(band), s.r(6.0), Fill::Solid(fill));
            let low = Rect::from_min_max(pos2(band.left(), band.center().y), band.max);
            b.rect(b.snap_rect(low), Fill::Solid(fill));
        } else {
            b.rect(b.snap_rect(rect), Fill::Solid(p.surface));
            let stripe = subject_hue(app, subject).unwrap_or(p.ink3);
            b.rect(
                b.snap_rect(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()))),
                Fill::Solid(stripe),
            );
        }
        let inset = if banded.is_some() {
            s.s(card::INSET)
        } else {
            0.0
        };
        let base = rect.top() + 18.0 + inset * 0.2;
        // The more key at the right: the panel's menu.
        let more = Rect::from_center_size(
            pos2(rect.right() - 16.0 - inset, rect.center().y + inset * 0.2),
            Vec2::new(20.0, 20.0),
        );
        let mr = ui.interact(more, Id::new("inspector-title-menu"), Sense::click());
        if mr.hovered() {
            look::well(b, more, &p, true);
        }
        look::glyph(
            b,
            s,
            more.center(),
            12.0,
            crate::kit::glyph_mixer::MGlyph::More,
            match (banded, mr.hovered()) {
                (Some((_, ink)), _) => crate::kit::glyph_mixer::Ink::Solid(ink),
                (None, true) => crate::kit::glyph_mixer::Ink::Hover,
                (None, false) => crate::kit::glyph_mixer::Ink::Rest,
            },
            banded.map_or(p.surface, |(f, _)| f),
        );
        if mr.hovered() {
            // r39:ux-a — the help line (ADR 0109).
            let name = self.fmt.tr("ux.hint.inspector_menu");
            hint::set_text(ui.ctx(), name, "", Caps::NONE);
        }
        if mr.clicked() {
            self.menu = match self.menu {
                Some(m) if m.id == MenuId::Panel => None,
                _ => Some(MenuOpen {
                    id: MenuId::Panel,
                    anchor: more,
                }),
            };
        }
        let ctx_key = context_key(subject);
        let what = self.fmt.tr(ctx_key);
        let b = &mut self.brush;
        let ww = look::width_of(b.ctx(), s, what, 11.0, W::Regular);
        let room = rect.width() - 12.0 - 28.0;
        let what_w = ww.min(room * 0.45);
        look::say(
            b,
            s,
            what,
            more.left() - 4.0,
            base,
            Align2::RIGHT_BOTTOM,
            what_w + 1.0,
            11.0,
            W::Regular,
            ink3,
        );
        let mut x = rect.left() + 12.0 + inset;
        if let Some(n) = match subject {
            Subject::Strip(id) => app.project().strip_number(id),
            _ => None,
        } {
            let num = self.fmt.get(cache::key(("insp-num", n)), n as u64, |w| {
                use std::fmt::Write as _;
                let _ = write!(w, "{n}");
            });
            let b = &mut self.brush;
            let nw = look::say(
                b,
                s,
                num,
                x,
                base,
                Align2::LEFT_BOTTOM,
                24.0,
                10.0,
                W::Regular,
                ink3,
            );
            x += nw + 6.0;
        }
        let name = subject_name(&mut self.fmt, app, subject);
        let right = more.left() - 8.0 - what_w;
        look::say(
            &mut self.brush,
            s,
            name,
            x,
            base,
            Align2::LEFT_BOTTOM,
            (right - x).max(10.0),
            13.0,
            W::Medium,
            ink1,
        );
    }

    /// The collapsed panel: a 24-pt rail with the chevron that opens it and the subject's
    /// name on its side. A click anywhere on it opens the panel again.
    fn rail(
        &mut self,
        app: &CantusApp,
        ui: &mut egui::Ui,
        rect: Rect,
        s: &Style,
        subject: Subject,
    ) {
        let r = ui.interact(rect, Id::new("inspector-rail"), Sense::click());
        let b = &mut self.brush;
        let t = &s.t;
        b.register(
            rect,
            "rail",
            &[crate::kit::Tok::Panel, crate::kit::Tok::Text],
            &[],
        );
        b.rect(
            rect,
            Fill::Solid(if r.hovered() {
                shade(t.panel, 0.03)
            } else {
                t.panel
            }),
        );
        b.vline(
            rect.left() + b.px() * 0.5,
            rect.top(),
            rect.bottom(),
            b.px(),
            shade(t.panel, -0.16),
        );
        let chev = Rect::from_center_size(
            pos2(rect.center().x, rect.top() + s.s(14.0)),
            Vec2::splat(s.s(12.0)),
        );
        glyph::paint(
            b,
            chev,
            Glyph::Prev,
            if r.hovered() { t.text } else { t.text_dim },
        );
        let name = subject_name(&mut self.fmt, app, subject);
        let label = Rect::from_min_max(
            pos2(rect.left(), chev.bottom() + s.s(8.0)),
            pos2(rect.right(), rect.bottom() - s.s(8.0)),
        );
        let nt = Text::new(name, Role::Label, t.text_dim)
            .align(Align2::CENTER_TOP)
            .policy(Policy::Rotate90(Elide::End));
        let _ = text::paint(b, label, &nt, s.tk());
        if r.hovered() {
            let name = self.fmt.tr("inspector.expand");
            hint::set_text(ui.ctx(), name, "", Caps::NONE);
        }
        if r.clicked() {
            self.collapsed = false;
        }
    }
}

/// r51:w-editors — the strip a card is drawn for, and its colour: a strip's own sheet in
/// the card look.
fn card_strip(app: &CantusApp, subject: Subject) -> Option<(StripId, egui::Color32)> {
    if !card::on(app) {
        return None;
    }
    match subject {
        Subject::Strip(id) if app.project().strip(id).is_some() => Some((
            id,
            subject_hue(app, subject).unwrap_or(Style::current().t.brand),
        )),
        _ => None,
    }
}

/// The dimmed first half of the title: which kind of thing is shown.
/// Whether a track is an audio track (an input, no note clips): no instrument section.
fn audio_track(app: &CantusApp, t: cantus_core::TrackId) -> bool {
    app.project()
        .track(t)
        .is_some_and(crate::record_session::is_audio_track)
}

fn context_key(s: Subject) -> &'static str {
    match s {
        Subject::Strip(_) | Subject::Master => "inspector.ctx.strip",
        Subject::Track(_) => "inspector.ctx.track",
        Subject::Clip(..) => "inspector.ctx.clip",
        Subject::Notes(..) => "inspector.ctx.notes",
    }
}

/// The subject's colour: a strip's own, else its first track's; a track's.
fn subject_hue(app: &CantusApp, s: Subject) -> Option<egui::Color32> {
    let p = app.project();
    let c = match s {
        Subject::Strip(id) => {
            let st = p.strip(id)?;
            st.color.or_else(|| {
                p.tracks
                    .iter()
                    .find(|t| t.strip == Some(id))
                    .map(|t| t.color)
            })?
        }
        Subject::Track(t) | Subject::Clip(t, _) | Subject::Notes(t, _) => p.track(t)?.color,
        Subject::Master => return None,
    };
    Some(crate::theme::track_color(c))
}

/// The subject's name: a strip's own, else the first track feeding it, else its number.
fn subject_name<'f>(fmt: &'f mut Fmt, app: &CantusApp, s: Subject) -> &'f str {
    let p = app.project();
    let stamp = app.bus.revision() ^ ((crate::i18n::locale() as u64) << 60);
    let key = cache::key(("insp-subject", s));
    match s {
        Subject::Strip(id) => fmt.get(key, stamp, |b| strip_label(app, id, b)),
        Subject::Track(t) => fmt.get(key, stamp, |b| {
            if let Some(t) = p.track(t) {
                b.push_str(&t.name)
            }
        }),
        Subject::Clip(t, c) | Subject::Notes(t, c) => fmt.get(key, stamp, |b| {
            if let Some(c) = p.track(t).and_then(|t| t.clip(c)) {
                b.push_str(&c.name)
            }
        }),
        Subject::Master => fmt.get(key, stamp, |b| b.push_str(&crate::i18n::t("mixer.master"))),
    }
}

/// How a strip is named: its own name (an instrument's output strip's with its instrument's
/// first, *Drums · Snare Top*), else the first track feeding it, else "Strip n".
pub(crate) fn strip_label(app: &CantusApp, id: StripId, b: &mut String) {
    let p = app.project();
    let Some(strip) = p.strip(id) else {
        return;
    };
    if !strip.name.is_empty() {
        // r40:integration — a member of an instrument's family says whose it is.
        b.push_str(&crate::views::mixer::group::full_name(p, id));
    } else if let Some(t) = p.tracks_on_strip(id).next() {
        b.push_str(&t.name);
    } else {
        let n = p.strip_number(id).unwrap_or(0);
        b.push_str(&crate::i18n::tf("inspector.strip_n", &[("n", &n)]));
    }
}

/// Run what the rows asked for.
fn apply(app: &mut CantusApp, a: Act) {
    match a {
        Act::Mod(m) => modulators::apply(app, m),
        Act::Exec(c) => {
            app.exec(c);
        }
        Act::Merge(c, k) => {
            app.exec_merging(c, k);
        }
        Act::EndGesture => app.end_gesture(),
        Act::StripGain(id, db) => app.set_strip_gain(id, db),
        Act::ToggleSolo(id) => app.toggle_strip_solo(id),
        Act::SelectTrack(t) => app.select_track(t),
        Act::OpenEditor(s, e) => app.open_effect_editor(s, e),
        Act::OpenInstrument(t) => app.open_inst_editor(t),
        Act::CloseInstrument(t) => app.close_instrument_window(t),
        Act::Hosting(target, a) => crate::views::plugin_notice::run_menu(app, target, a),
        Act::HostedView(target, a) => crate::hosted_view::run(app, target, a),
        Act::Freeze(a) => crate::views::freeze_view::apply_insp(app, a),
        Act::Learn(target) => app.learn_target(target),
        Act::ForgetSlot(fx) => app.forget_slot(fx),
        Act::Pick(purpose) => app.open_picker(purpose),
        Act::Drop(purpose, choice) => app.apply_pick(purpose, choice),
        Act::OpenPulsus(t, pad) => {
            app.pulsus.selected = Some(pad);
            crate::views::pulsus_editor::open(app, t);
        }
        Act::SelectPad(i) => app.rack.selected_pad = i,
        Act::LoadSample(t, pad) => app.load_pad_sample(t, pad),
        Act::RemovePad(t, pad) => app.remove_pad(t, pad),
        Act::Audio(a) => audio::apply(app, a),
        Act::Warp(w) => warp::apply(app, w),
        Act::Link(t, c, a) => track::apply_link(app, t, c, a),
        Act::NoteFx(a) => notefx::apply(app, a),
        Act::NotesFrom(a) => crate::views::notes_from::apply(app, a), // r50:notes
        Act::ShowLanes(t) => app.show_automation_in_arrangement(t),
        Act::HearKey(e) => app.engine.set_hear_key(e), // r40:pads
        Act::InputWell(strip, c) => crate::views::input_well::apply(app, strip, &c), // r46:input-well
        Act::Flat(id) => {
            let commands = (0..3u8)
                .map(|band| Command::SetStripEq {
                    id,
                    band,
                    field: cantus_core::EqField::Gain,
                    value: 0.0,
                })
                .collect();
            app.exec(Command::Batch {
                label_key: "cmd.set_strip_eq".into(),
                commands,
            });
        }
    }
}

/// Which strip a track feeds, as a menu field (the channel rack's row uses it too).
pub fn route_picker(app: &mut CantusApp, ui: &mut egui::Ui, id: TrackId, current: Option<StripId>) {
    menus::route_picker(app, ui, id, current);
}

/// The strip EQ's picture for another view: the same display the inspector draws.
pub fn eq_curve(ui: &mut egui::Ui, eq: &cantus_core::StripEq) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 112.0), Sense::hover());
    let s = Style::current().function(crate::kit::Function::Tone);
    let mut curve = eq::EqCurve::default();
    crate::kit::with_brush(ui.painter(), |b| {
        eq::eq_display(b, rect, &s, eq, &mut curve, None, None)
    });
}

impl Inspector {
    /// Show an insert's values under its tile in the channel's band, as a click on it does.
    pub fn show_insert_values(&mut self, effect: cantus_core::EffectId) {
        if !self.chan.open.contains(&effect) {
            self.chan.open.push(effect);
        }
    }
}
