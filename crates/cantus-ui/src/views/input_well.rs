//! r46:input-well — a strip's input, by mouse, at a glance (ADR 0176; BACKLOG §6l.F item 43).
//!
//! FL's insert panel has the input menu at its top on any insert, the pickup (record before
//! or after the effects) left of it, the delay compensation right of it, and the output at
//! its foot. Cantus has the same row at the top of the insert panel and in the inspector's
//! channel sheet, and — a setting, off by default — a well on every strip.
//!
//! **What a strip's input is.** A strip has no input of its own: its *recording track* has
//! one (ADR 0025). The recording track is the first track on the strip with an input, else
//! the first audio track on it. A strip with no track, or only instrument tracks, has none;
//! an input picked there makes an audio track on the strip (`pick`), in one undo step.
//!
//! **One menu.** `rows` builds the grouped list (a band *<device> · stereo* over the
//! pairs, *<device> · mono* over each channel, an input another strip records from in the
//! quiet ink with that strip's name, *(none)* and *Channels & routing…* at the foot), used by
//! the panel, the inspector, the strip's well and the strip's right-click menu.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::menu::{Check, Item};
use crate::kit::text::Src;
use crate::record_session::input_label;
use cantus_core::audio::{MonitorMode, TrackInput};
use cantus_core::rec_tap::RecordTap;
use cantus_core::{Command, Project, StripId, TrackIcon, TrackId};

#[path = "input_well_row.rs"]
pub mod row;

/// What plays into a strip, as far as its input goes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No track plays into it (a fresh channel, a bus, a return): an input makes one.
    Empty,
    /// An audio track records into it (its recording track).
    Audio,
    /// Only instrument tracks play into it: an input makes an audio track beside them.
    Instrument,
    /// The master, a VCA: no input.
    Never,
}

/// A strip's input as the row shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct StripInput {
    pub kind: Kind,
    /// The recording track (`Kind::Audio`).
    pub track: Option<TrackId>,
    pub input: Option<TrackInput>,
    pub tap: RecordTap,
    pub armed: bool,
}

/// The strip's recording track: the first on it with an input, else its first audio track.
pub fn rec_track(p: &Project, strip: StripId) -> Option<TrackId> {
    p.tracks_on_strip(strip)
        .find(|t| t.input.is_some())
        .or_else(|| {
            p.tracks_on_strip(strip)
                .find(|t| crate::record_session::is_audio_track(t))
        })
        .map(|t| t.id)
}

/// What `strip` records from.
pub fn of(p: &Project, strip: StripId) -> StripInput {
    let none = |kind| StripInput {
        kind,
        track: None,
        input: None,
        tap: RecordTap::BeforeFx,
        armed: false,
    };
    if strip.is_master() || p.is_vca(strip) || p.strip(strip).is_none() {
        return none(Kind::Never);
    }
    match rec_track(p, strip).and_then(|t| p.track(t)) {
        Some(t) => StripInput {
            kind: Kind::Audio,
            track: Some(t.id),
            input: t.input.clone(),
            tap: t.record_tap,
            armed: t.armed,
        },
        None if p.tracks_on_strip(strip).next().is_some() => none(Kind::Instrument),
        None => none(Kind::Empty),
    }
}

/// Whether other strips route or send into `strip` (a bus, a return).
pub fn fed_by_strips(p: &Project, strip: StripId) -> bool {
    p.strips
        .iter()
        .any(|x| x.id != strip && x.feeds().any(|to| to == strip))
}

/// Whether the inspector's card look keeps the input row in sight, right under the card: a free
/// strip and an audio track's. Where an instrument or other strips play, it is a tile (the owner
/// looked for the input on a free strip and found a grey «None», 2027-01-01).
pub fn up_front(p: &Project, strip: StripId) -> bool {
    match of(p, strip).kind {
        Kind::Audio => true,
        Kind::Empty => !fed_by_strips(p, strip),
        Kind::Instrument | Kind::Never => false,
    }
}

/// The open input device's name, for the menu's bands (a demo's, or a test's fake device).
pub fn device_name(app: &CantusApp) -> String {
    let named = match &app.audio_setup.demo {
        Some(d) => d.input.clone().or_else(|| Some(d.device.clone())),
        None => app.engine.input_device_name().map(str::to_string),
    };
    named
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| t("input_well.device"))
}

/// What a menu row picks.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Input(TrackInput),
    None,
    /// *Channels & routing…*: the device's channel names.
    Routing,
}

/// One row of the grouped menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Band(String),
    Pick {
        choice: Choice,
        label: String,
        /// The strip another track already records this input on (it stays choosable).
        taken: Option<String>,
        current: bool,
    },
    /// No device open: said, not choosable.
    NoDevice,
    Separator,
}

fn overlaps(a: &TrackInput, b: &TrackInput) -> bool {
    let span = |i: &TrackInput| (i.first, i.first + u16::from(i.stereo));
    let (a0, a1) = span(a);
    let (b0, b1) = span(b);
    a0 <= b1 && b0 <= a1
}

/// The grouped list for `strip` on a device with `channels` inputs named `device`: the
/// pairs under *<device> · stereo*, each channel under *<device> · mono*, then *(none)* and
/// *Channels & routing…*. FL lists the pairs first; so does Cantus.
pub fn rows(app: &CantusApp, strip: StripId, channels: usize, device: &str) -> Vec<Row> {
    let p = app.project();
    let here = of(p, strip);
    let mut v = Vec::with_capacity(channels * 3 / 2 + 6);
    let same = |c: &TrackInput| {
        here.input
            .as_ref()
            .is_some_and(|i| i.first == c.first && i.stereo == c.stereo)
    };
    let taken = |c: &TrackInput| {
        p.tracks
            .iter()
            .filter(|t| Some(t.id) != here.track)
            .find(|t| t.input.as_ref().is_some_and(|i| overlaps(i, c)))
            .map(|t| match t.strip {
                Some(s) => crate::views::route_menu::strip_label(app, s),
                None => t.name.clone(),
            })
    };
    let pick = |v: &mut Vec<Row>, c: TrackInput| {
        let mut label = String::new();
        input_label(&c, &mut label);
        v.push(Row::Pick {
            current: same(&c),
            taken: taken(&c),
            label,
            choice: Choice::Input(c),
        });
    };
    if channels == 0 {
        v.push(Row::NoDevice);
    } else {
        if channels >= 2 {
            v.push(Row::Band(tf(
                "input_well.band.stereo",
                &[("device", &device)],
            )));
            for i in 0..(channels / 2) as u16 {
                pick(&mut v, TrackInput::stereo(i * 2));
            }
        }
        v.push(Row::Band(tf(
            "input_well.band.mono",
            &[("device", &device)],
        )));
        for c in 0..channels as u16 {
            pick(&mut v, TrackInput::mono(c));
        }
    }
    v.push(Row::Separator);
    v.push(Row::Pick {
        choice: Choice::None,
        label: t("input_well.menu.none"),
        taken: None,
        current: here.input.is_none() && here.kind != Kind::Never,
    });
    v.push(Row::Pick {
        choice: Choice::Routing,
        label: t("input_well.menu.routing"),
        taken: None,
        current: false,
    });
    v
}

/// The list as the kit draws it, and which of its rows are taken.
pub fn items(rows: &[Row]) -> (Vec<Item<'_>>, Vec<usize>) {
    let mut taken = Vec::new();
    let items = rows
        .iter()
        .enumerate()
        .map(|(i, r)| match r {
            Row::Band(s) => Item::Band(Src::Str(s)),
            Row::Separator => Item::Separator,
            Row::NoDevice => Item::Action {
                label: Src::Key("rec.no_device"),
                check: Check::None,
                shortcut: None,
                submenu: false,
                enabled: false,
            },
            Row::Pick {
                choice,
                label,
                taken: tk,
                current,
            } => {
                if tk.is_some() {
                    taken.push(i);
                }
                Item::Action {
                    label: Src::Str(label),
                    // Only the input in use is marked (FL's list has no empty circles).
                    check: match choice {
                        Choice::Routing => Check::None,
                        _ if *current => Check::Radio(true),
                        _ => Check::Off,
                    },
                    shortcut: tk.as_deref(),
                    submenu: false,
                    enabled: true,
                }
            }
        })
        .collect();
    (items, taken)
}

/// Show the grouped list in `ui` (a popup's): the choice clicked, if any.
pub fn menu(ui: &mut egui::Ui, app: &CantusApp, strip: StripId) -> Option<Choice> {
    let channels = app.input_channels();
    let device = device_name(app);
    let rows = rows(app, strip, channels, &device);
    let (items, taken) = items(&rows);
    let clicked = crate::kit::menu::with_taken_rows(&taken, || {
        crate::kit::widgets::menu_list(ui, &items, 200.0).1.clicked
    })?;
    match rows.get(clicked)? {
        Row::Pick { choice, .. } => Some(choice.clone()),
        _ => None,
    }
}

/// The arrangement index a new track for `strip` goes to: before the first track on a later
/// strip, so the arrangement reads in the desk's order; else at the end.
fn index_for(p: &Project, strip: StripId) -> usize {
    let n = p.strip_index(strip).unwrap_or(usize::MAX);
    p.tracks
        .iter()
        .position(|t| {
            t.strip
                .and_then(|s| p.strip_index(s))
                .is_some_and(|i| i > n)
        })
        .unwrap_or(p.tracks.len())
}

/// A new audio track on `strip` taking `input`: named after the input, armed, monitoring on
/// *Auto*, a microphone's icon — ready to record (as *Add audio track* makes one).
pub fn audio_track(app: &mut CantusApp, strip: StripId, input: &TrackInput) -> cantus_core::Track {
    let mut name = String::new();
    input_label(input, &mut name);
    let mut track = app.bus.new_track(name);
    track.strip = Some(strip);
    let mut i = input.clone();
    i.monitor = MonitorMode::Auto;
    track.input = Some(i);
    track.armed = true;
    track.icon = Some(TrackIcon::Vocal);
    track
}

/// What a pick on `strip` does, as one command (one undo step); `None` when it changes
/// nothing. *Channels & routing…* is not a command (`apply` opens the window).
pub fn command(app: &mut CantusApp, strip: StripId, choice: &Choice) -> Option<Command> {
    let here = of(app.project(), strip);
    match (here.kind, choice) {
        (Kind::Never, _) | (_, Choice::Routing) => None,
        (Kind::Audio, Choice::None) => {
            let id = here.track?;
            here.input
                .is_some()
                .then_some(Command::SetTrackInput { id, input: None })
        }
        (Kind::Audio, Choice::Input(c)) => {
            let id = here.track?;
            let mut new = c.clone();
            match &here.input {
                Some(old) => {
                    new.monitor = old.monitor;
                    new.trim_db = old.trim_db;
                }
                None => new.monitor = MonitorMode::Auto,
            }
            (here.input.as_ref() != Some(&new)).then_some(Command::SetTrackInput {
                id,
                input: Some(new),
            })
        }
        (Kind::Empty | Kind::Instrument, Choice::None) => None,
        // ADR 0176 §3: an input on a strip with no audio track makes one there — a fresh
        // strip and an instrument's strip alike (the instrument keeps playing beside it).
        (Kind::Empty | Kind::Instrument, Choice::Input(c)) => {
            let track = audio_track(app, strip, c);
            let index = index_for(app.project(), strip);
            Some(Command::InsertTrack {
                index,
                track: Box::new(track),
            })
        }
    }
}

/// Act on a pick: one undo step, or the *Channels & routing…* window.
pub fn apply(app: &mut CantusApp, strip: StripId, choice: &Choice) {
    if *choice == Choice::Routing {
        app.audio_setup.routing = true;
        return;
    }
    if let Some(cmd) = command(app, strip, choice) {
        let made = match &cmd {
            Command::InsertTrack { track, .. } => Some(track.id),
            _ => None,
        };
        if app.exec(cmd) {
            if let Some(id) = made {
                // The new track is what the strip records now: select it, keep the strip.
                app.selected_track = Some(id);
            }
        }
    }
}

/// The pickup's flip on `strip`'s recording track (before ↔ after the effects); `None`
/// without one.
pub fn pickup_command(p: &Project, strip: StripId) -> Option<Command> {
    let here = of(p, strip);
    let id = here.track?;
    Some(Command::SetTrackRecordTap {
        id,
        tap: match here.tap {
            RecordTap::BeforeFx => RecordTap::AfterFx,
            RecordTap::AfterFx => RecordTap::BeforeFx,
        },
    })
}

/// *Add inputs…* (ADR 0176 §6): one strip and one armed audio track per input picked, named
/// after it — the free strips of the desk first, in its order, then new strips after the
/// last — as one undo step. `None` when nothing is picked.
pub fn add_inputs_command(app: &mut CantusApp, picks: &[TrackInput]) -> Option<Command> {
    if picks.is_empty() {
        return None;
    }
    let mut free: Vec<StripId> = {
        let p = app.project();
        p.strips
            .iter()
            .filter(|s| s.on_desk() && p.strip_is_free(s))
            .map(|s| s.id)
            .collect()
    };
    free.reverse();
    let mut commands = Vec::with_capacity(picks.len() * 2);
    let mut strips_len = app.project().strips.len();
    let first_track = app.project().tracks.len();
    for (tracks_len, input) in (first_track..).zip(picks) {
        let strip = match free.pop() {
            Some(s) => s,
            None => {
                let st = app.bus.new_strip("");
                let id = st.id;
                commands.push(Command::InsertStrip {
                    index: strips_len,
                    strip: Box::new(st),
                });
                strips_len += 1;
                id
            }
        };
        let mut track = audio_track(app, strip, input);
        // Each its own colour, as tracks added one by one get.
        track.color = app.bus.track_colour(tracks_len);
        commands.push(Command::InsertTrack {
            index: tracks_len,
            track: Box::new(track),
        });
    }
    Some(Command::Batch {
        label_key: "cmd.add_inputs".into(),
        commands,
    })
}

thread_local! {
    /// *Add inputs…*: the inputs ticked so far (UI thread; cleared once added).
    static TICKS: std::cell::RefCell<Vec<(u16, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether `input` is ticked in *Add inputs…*.
pub fn ticked(input: &TrackInput) -> bool {
    TICKS.with(|t| t.borrow().contains(&(input.first, input.stereo)))
}

/// Tick or untick `input` in *Add inputs…*.
pub fn toggle_tick(input: &TrackInput) {
    TICKS.with(|t| {
        let mut t = t.borrow_mut();
        let key = (input.first, input.stereo);
        match t.iter().position(|k| *k == key) {
            Some(i) => {
                t.remove(i);
            }
            None => t.push(key),
        }
    });
}

/// The ticked inputs in the menu's order (the pairs, then the channels), cleared.
pub fn take_ticks() -> Vec<TrackInput> {
    let mut v = TICKS.with(|t| std::mem::take(&mut *t.borrow_mut()));
    v.sort_by_key(|(first, stereo)| (!*stereo, *first));
    v.into_iter()
        .map(|(f, st)| {
            if st {
                TrackInput::stereo(f)
            } else {
                TrackInput::mono(f)
            }
        })
        .collect()
}

/// How many inputs are ticked.
pub fn ticks() -> usize {
    TICKS.with(|t| t.borrow().len())
}

/// What a row of *Add inputs…* does.
#[derive(Clone, Debug, PartialEq)]
pub enum AddRow {
    Band(String),
    Tick {
        input: TrackInput,
        label: String,
        taken: Option<String>,
    },
    NoDevice,
    Separator,
    /// *Add n audio tracks*.
    Add(usize),
}

/// *Add inputs…*'s list: the grouped inputs as ticks (an input in use named at the right),
/// and *Add n audio tracks* at the foot.
pub fn add_rows(app: &CantusApp, channels: usize, device: &str) -> Vec<AddRow> {
    // The same groups as the input menu; a strip that is no strip takes nothing.
    let mut v: Vec<AddRow> = rows(app, StripId::MASTER, channels, device)
        .into_iter()
        .filter_map(|r| match r {
            Row::Band(b) => Some(AddRow::Band(b)),
            Row::NoDevice => Some(AddRow::NoDevice),
            Row::Pick {
                choice: Choice::Input(input),
                label,
                taken,
                ..
            } => Some(AddRow::Tick {
                input,
                label,
                taken,
            }),
            _ => None,
        })
        .collect();
    v.push(AddRow::Separator);
    v.push(AddRow::Add(ticks()));
    v
}

/// *Add inputs…* in `ui` (a popup's): a click ticks an input and keeps the list open; *Add n
/// audio tracks* adds them (one undo step). Returns whether the list is done.
pub fn add_inputs_list(ui: &mut egui::Ui, app: &mut CantusApp) -> bool {
    let channels = app.input_channels();
    let device = device_name(app);
    let rows = add_rows(app, channels, &device);
    let add_word = tf("input_well.add_n", &[("n", &ticks())]);
    let mut taken = Vec::new();
    let items: Vec<Item<'_>> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| match r {
            AddRow::Band(b) => Item::Band(Src::Str(b)),
            AddRow::Separator => Item::Separator,
            AddRow::NoDevice => Item::Action {
                label: Src::Key("rec.no_device"),
                check: Check::None,
                shortcut: None,
                submenu: false,
                enabled: false,
            },
            AddRow::Tick {
                input,
                label,
                taken: tk,
            } => {
                if tk.is_some() {
                    taken.push(i);
                }
                Item::Action {
                    label: Src::Str(label),
                    check: if ticked(input) { Check::On } else { Check::Off },
                    shortcut: tk.as_deref(),
                    submenu: false,
                    enabled: true,
                }
            }
            AddRow::Add(n) => Item::Action {
                label: Src::Str(&add_word),
                check: Check::None,
                shortcut: None,
                submenu: false,
                enabled: *n > 0,
            },
        })
        .collect();
    let clicks = crate::kit::menu::with_taken_rows(&taken, || {
        crate::kit::widgets::menu_list(ui, &items, 220.0).1
    });
    let Some(i) = clicks.clicked.or(clicks.toggled) else {
        return false;
    };
    match rows.get(i) {
        Some(AddRow::Tick { input, .. }) => {
            toggle_tick(input);
            false
        }
        Some(AddRow::Add(_)) => {
            let picks = take_ticks();
            if let Some(cmd) = add_inputs_command(app, &picks) {
                app.exec(cmd);
            }
            true
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "input_well_tests.rs"]
mod tests;
