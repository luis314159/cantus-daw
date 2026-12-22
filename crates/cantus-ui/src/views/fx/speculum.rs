//! Speculum's editor: the analyser (ADR 0056) — Wave Candy's views and SPAN's spectrum,
//! measured to the standards.
//!
//! Six views as tabs (**overview**, spectrum, spectrogram, oscilloscope, vectorscope,
//! loudness), each with only the settings it reads beneath it. Every frame of the
//! Speculum's own signal reaches the editor (`FxHost::take_stereo`: the engine's scope ring
//! in Cantus, the plug-in's tap elsewhere) and is measured here, on the editor's thread
//! (`cantus_dsp::speculum::Analysis`), so what it reads does not depend on the frame rate.
//!
//! **Docked or floating, several at once.** The editor floats like every effect's; its ⋯
//! menu docks it in the workspace as a tab of its own — resizable, split, torn out as a
//! window — and any number of Speculums can be docked and watched at once (eight engine
//! rings), each with its own measurements.
//!
//! **Its face** (round 51, ADR 0190's way): a meter bridge (`speculum_bridge.rs`,
//! `speculum_glass.rs`) — the spectrum over the spectrogram as the hero, the loudness and
//! stereo bridge beside it, the views as pill push-buttons, one settings row. The tabs and
//! cards it wore before stay as *Classic* in the ⋯ menu (`unit_views`:
//! `{"speculum": "classic"}`), floating or docked.

use super::board::Faces;
use super::canvas::Ink;
use super::controls::{self, Size};
use super::dynfx;
use super::frame;
use super::host::{DawHost, FxHost};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::text::Src;
use crate::kit::{Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::speculum::{Analysis, SpeculumSettings};
use egui::{pos2, vec2, Rect};
use std::collections::VecDeque;

/// The meter bridge, the face of round 51.
#[path = "speculum_bridge.rs"]
pub mod bridge;
#[path = "speculum_demo.rs"]
pub mod demo;
#[path = "speculum_draw.rs"]
mod draw;
/// What its glass shows.
#[path = "speculum_glass.rs"]
pub mod glass;
#[path = "speculum_smooth.rs"]
pub mod smooth;

/// Its two faces: the meter bridge (the default) and the tabs and cards before it.
pub const FACES: Faces = Faces {
    unit: "speculum",
    own: ("bridge", "face.speculum.new"),
};

const KIND: EffectKind = EffectKind::Analyzer;

/// Factory presets: a label key and the parameters it sets.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// The views' names, by the `view` parameter's index.
pub const VIEW_KEYS: [&str; 6] = [
    "speculum.view.0",
    "speculum.view.1",
    "speculum.view.2",
    "speculum.view.3",
    "speculum.view.4",
    "speculum.view.5",
];

/// Short-term loudness history points kept: 30 s at one a 100 ms.
const HISTORY: usize = 300;

/// One Speculum's measurements and what its displays keep between frames.
pub struct View {
    pub analysis: Box<Analysis>,
    pairs: Vec<(f32, f32)>,
    l: Vec<f32>,
    r: Vec<f32>,
    lo: Vec<f32>,
    hi: Vec<f32>,
    texture: Option<egui::TextureHandle>,
    tex_rows: u64,
    /// The short-term loudness every 100 ms of audio, oldest first.
    history: VecDeque<f32>,
    since: usize,
    /// Frames the stream lost (a full ring): the measurements have gaps that long.
    pub lost: u64,
    /// The host gives this Speculum's frames.
    pub stream: bool,
    /// Frames measured when the last one above silence (−120 dBFS) came: a stopped strip
    /// that still sends silence lets the meter bridge rest once its displays have fallen.
    pub heard: u64,
}

impl std::fmt::Debug for View {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("View")
            .field("frames", &self.analysis.frames())
            .field("stream", &self.stream)
            .finish()
    }
}

impl View {
    pub fn new(sample_rate: f32) -> View {
        View {
            analysis: Box::new(Analysis::new(sample_rate)),
            pairs: Vec::with_capacity(8_192),
            l: Vec::with_capacity(8_192),
            r: Vec::with_capacity(8_192),
            lo: vec![0.0; 1_024],
            hi: vec![0.0; 1_024],
            texture: None,
            tex_rows: 0,
            history: VecDeque::with_capacity(HISTORY),
            since: 0,
            stream: false,
            lost: 0,
            heard: 0,
        }
    }

    /// Take what the host has of this Speculum's frames and measure them.
    pub fn update(&mut self, host: &mut dyn FxHost, set: &SpeculumSettings) {
        let sr = host.sample_rate();
        if (sr - self.analysis.sample_rate()).abs() > 0.5 && sr > 1_000.0 {
            *self = View::new(sr);
        }
        self.analysis.set(set);
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        let take = host.take_stereo(&mut pairs);
        self.stream = take.stream;
        self.lost += take.lost;
        self.l.clear();
        self.r.clear();
        for (a, b) in &pairs {
            self.l.push(*a);
            self.r.push(*b);
        }
        self.pairs = pairs;
        let (l, r) = (std::mem::take(&mut self.l), std::mem::take(&mut self.r));
        self.feed(&l, &r, take.clock);
        self.l = l;
        self.r = r;
    }

    /// Measure frames (the host's, or a demo's).
    pub fn feed(&mut self, l: &[f32], r: &[f32], clock: Option<(f64, f64)>) {
        if l.is_empty() {
            return;
        }
        self.analysis.push(l, r, clock);
        if l.iter().chain(r).any(|x| x.abs() > 1e-6) {
            self.heard = self.analysis.frames();
        }
        self.since += l.len();
        let step = (0.1 * self.analysis.sample_rate()) as usize;
        if self.since >= step {
            self.since %= step.max(1);
            if self.history.len() == HISTORY {
                self.history.pop_front();
            }
            let s = self.analysis.loudness().short_term;
            self.history
                .push_back(if s.is_finite() { s as f32 } else { -200.0 });
        }
    }

    pub fn history(&self) -> impl Iterator<Item = f32> + '_ {
        self.history.iter().copied()
    }
}

/// A Speculum docked in the workspace.
#[derive(Debug)]
pub struct Docked {
    pub strip: StripId,
    pub effect: EffectId,
    view: Option<View>,
    /// What its meter bridge remembers.
    pub face: bridge::Face,
}

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    /// The floating editor's measurements.
    view: Option<View>,
    /// The Speculums docked in the workspace, each with its own.
    pub docked: Vec<Docked>,
    /// The project the docked tabs belong to (`CantusApp::epoch`): another project opened
    /// closes them (review 1).
    docked_epoch: Option<u64>,
    /// Where the views' tabs and the display were drawn last frame (tests point at them).
    pub tabs: Option<Rect>,
    pub display: Option<Rect>,
    /// What the meter bridge remembers (round 51).
    pub face: bridge::Face,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    pick: Option<&'static str>,
}

impl State {
    /// The floating editor's view, made at `sr` when it has none.
    fn view(&mut self, sr: f32) -> &mut View {
        self.view.get_or_insert_with(|| View::new(sr))
    }
}

/// Speculum's editor in Cantus's own window: the host is the project.
pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    // Docked already: opening it brings its tab forward — one Speculum, one view of it
    // (two would share one stream).
    if is_docked(app, effect) {
        let key = egui::Id::new(("speculum-dock", effect.0)).value();
        crate::views::workspace_device::present(ui.ctx(), key);
        return frame::Out {
            close: true,
            ..frame::Out::default()
        };
    }
    let mut st = std::mem::take(&mut app.fx.speculum);
    if st.effect != Some(effect) {
        let docked = std::mem::take(&mut st.docked);
        st = State {
            effect: Some(effect),
            docked,
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(
        &mut DawHost::new(app, strip, effect, "speculum"),
        &mut st,
        ui,
    );
    // The face chosen is the user's for every Speculum, kept in the settings.
    if let Some(id) = st.pick.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.speculum = st;
    // ⋯ › Dock in the workspace: a tab of its own, and the floating editor closes.
    if out.more == Some(0) {
        dock(app, strip, effect);
        app.close_fx_editor();
    }
    out
}

/// Speculum's editor on any host (ADR 0020).
pub fn editor(host: &mut dyn FxHost, st: &mut State, ui: &mut egui::Ui) -> frame::Out {
    let sr = host.sample_rate();
    let set = cantus_engine::fx::speculum::settings(host.spec());
    st.view(sr).update(host, &set);
    let mut chips = std::mem::take(&mut st.chips);
    let chip = [chips.latency(0.0, sr)];
    let lv = st.view(sr).analysis.levels();
    let meter = (st.view(sr).analysis.frames() > 0).then_some(frame::Levels {
        level: lv.peak_db,
        hold: lv.peak_db,
    });
    // Docking is Cantus's: a plug-in window has no workspace. The faces follow it in the
    // ⋯ menu (ADR 0190), when units wear their own.
    let docks = host.daw().is_some();
    let rows = FACES.rows();
    let faces = !Faces::more(&rows).is_empty();
    let all = [
        frame::action(Src::Key("speculum.dock")),
        rows[0],
        rows[1],
        rows[2],
    ];
    let more: &[crate::kit::menu::Item<'_>] = match (docks, faces) {
        (true, true) => &all,
        (true, false) => &all[..1],
        (false, true) => &all[1..],
        (false, false) => &[],
    };
    let look = frame::Look {
        kind: KIND,
        chips: &chip,
        meter,
        more,
    };
    let classic = FACES.classic();
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        let mut view = st.view.take();
        if let Some(v) = view.as_mut() {
            if classic {
                let (tabs, display) = body_ui(host, v, ui, s, body.shrink(s.d(8.0)), &set);
                st.tabs = Some(tabs);
                st.display = Some(display);
            } else {
                bridge::body_ui(host, &mut st.face, v, ui, s, body, &set);
                let h = &st.face.hits;
                st.tabs = Some(h.views[0].union(h.views[5]));
                st.display = Some(h.hero);
            }
        }
        st.view = view;
    });
    st.chrome = chrome;
    st.chips = chips;
    let face_row = if docks {
        out.more.and_then(|i| i.checked_sub(1))
    } else {
        out.more
    };
    if faces {
        if let Some(id) = FACES.picked(face_row) {
            st.pick = Some(id);
        }
    }
    // The meter bridge moves only with new frames: when they stop it rests and asks for
    // no frame (ADR 0106, 0192). Classic draws as it always has.
    frame::Out {
        at_rest: !classic && !st.face.live(),
        ..out
    }
}

/// The tabs, the view and its settings in `area`: what the floating editor and a docked
/// tab both draw. Returns where the tabs and the display went.
pub fn body_ui(
    host: &mut dyn FxHost,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    area: Rect,
    set: &SpeculumSettings,
) -> (Rect, Rect) {
    let k = s.k;
    let so = s.function(Function::Output);
    let gap = s.d(4.0);
    let tabs_w = (area.width() / k).min(560.0);
    let tabs = Rect::from_min_size(area.min, vec2(tabs_w * k, so.d(controls::ROW)));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(tabs)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let labels = VIEW_KEYS.map(Src::Key);
    controls::segmented_param(&mut child, &so, host, "view", &labels, tabs_w);
    let which = cantus_engine::fx::speculum::view_of(host.spec());
    // The settings in as many rows as the width needs (inside the card's padding).
    let layout = settings_layout(which, area.width() / k - 24.0);
    let settings_h = settings_height(layout.len(), k);
    let display = Rect::from_min_max(
        pos2(area.left(), tabs.bottom() + gap),
        pos2(
            area.right(),
            (area.bottom() - settings_h - if settings_h > 0.0 { gap } else { 0.0 })
                .max(tabs.bottom() + gap + 40.0 * k),
        ),
    );
    let ink = Ink::of(&so);
    draw::view(ui, &so, &ink, display, view, set, which);
    if settings_h > 0.0 {
        let settings = Rect::from_min_max(pos2(area.left(), area.bottom() - settings_h), area.max);
        settings_card(host, view, ui, &so, settings, which, &layout);
    }
    (tabs, display)
}

/// The scope's settings and their widths at 100 %.
const SCOPE_ITEMS: [(Item, f32); 3] = [(Item::Sync, 210.0), (Item::Beats, 330.0), (Item::Ms, 64.0)];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Item {
    Fft,
    Avg,
    Slope,
    Chan,
    Floor,
    Hold,
    Sync,
    Beats,
    Ms,
    Target,
    Reset,
}

/// One setting of a view (a narrow tab breaks their row instead of cutting it — review 1).
/// The settings' items of a view, in order.
fn items_of(which: usize) -> &'static [(Item, f32)] {
    const SPECTRUM: [(Item, f32); 6] = [
        (Item::Fft, 200.0),
        (Item::Avg, 64.0),
        (Item::Slope, 64.0),
        (Item::Chan, 200.0),
        (Item::Floor, 170.0),
        (Item::Hold, 96.0),
    ];
    const LOUDNESS: [(Item, f32); 2] = [(Item::Target, 64.0), (Item::Reset, 120.0)];
    match which {
        0..=2 => &SPECTRUM,
        3 => &SCOPE_ITEMS,
        5 => &LOUDNESS,
        _ => &[],
    }
}

/// The settings' items laid in rows no wider than `width` points (at 100 %): what a
/// docked tab of any width shows whole.
pub fn settings_layout(which: usize, width: f32) -> Vec<Vec<usize>> {
    let items = items_of(which);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0;
    for (i, (_, w)) in items.iter().enumerate() {
        let need = w + 4.0;
        match rows.last_mut() {
            Some(row) if used + need <= width => {
                row.push(i);
                used += need;
            }
            _ => {
                rows.push(vec![i]);
                used = need;
            }
        }
    }
    rows
}

/// The height of the settings card with `rows` rows, at the device's scale.
fn settings_height(rows: usize, k: f32) -> f32 {
    if rows == 0 {
        return 0.0;
    }
    let cell = crate::kit::cell::size(Size::M).y;
    (controls::card_height(Size::M) + (rows - 1) as f32 * (cell + 4.0)) * k
}

/// The settings the view reads, in the rows `layout` gave.
fn settings_card(
    host: &mut dyn FxHost,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    which: usize,
    layout: &[Vec<usize>],
) {
    let items = items_of(which);
    controls::card(
        ui,
        s,
        rect,
        Src::Key("speculum.card.settings"),
        None,
        |ui, cr| {
            let body = cr.body;
            let n = layout.len().max(1) as f32;
            let h = body.height() / n;
            for (r, row) in layout.iter().enumerate() {
                let rr = Rect::from_min_size(
                    pos2(body.left(), body.top() + r as f32 * h),
                    vec2(body.width(), h),
                );
                let mut row_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(rr)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                let gap = vec2(s.d(4.0), s.d(4.0));
                row_ui.spacing_mut().item_spacing = gap;
                for &i in row {
                    let (item, w) = items[i];
                    settings_item(host, view, &mut row_ui, s, item, w);
                }
            }
        },
    );
}

/// One of the settings.
fn settings_item(
    host: &mut dyn FxHost,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    item: Item,
    w: f32,
) {
    let pill_ms = Some(&super::modfx::ms_pill as controls::Pill<'_>);
    let seg = |ui: &mut egui::Ui,
               host: &mut dyn FxHost,
               key: &'static str,
               caption: &'static str,
               labels: &[Src<'_>]| {
        controls::column(ui, s, w, |ui| {
            controls::caption(ui, s, Src::Key(caption), w);
            controls::segmented_param(ui, s, host, key, labels, w);
        });
    };
    // The length counts on the beat; the window counts free or triggered.
    let beat = host.spec().get("sync") >= 1.5;
    match item {
        Item::Fft => seg(ui, host, "fft", "speculum.k.fft", &FFT_KEYS.map(Src::Key)),
        Item::Avg => {
            dynfx::param_labelled(ui, s, host, "avg", Size::M, pill_ms, "speculum.k.avg");
        }
        Item::Slope => {
            let slope = Some(&slope_pill as controls::Pill<'_>);
            dynfx::param_labelled(ui, s, host, "slope", Size::M, slope, "speculum.k.slope");
        }
        Item::Chan => seg(
            ui,
            host,
            "chan",
            "speculum.k.chan",
            &CHAN_KEYS.map(Src::Key),
        ),
        Item::Floor => seg(
            ui,
            host,
            "floor",
            "speculum.k.floor",
            &FLOOR_KEYS.map(Src::Key),
        ),
        Item::Hold => {
            controls::column(ui, s, w, |ui| {
                controls::caption(ui, s, Src::Key("fx.speculum.hold"), w);
                controls::led_param(ui, s, host, "hold", Src::Key("speculum.legend.held"), w);
            });
        }
        Item::Sync => seg(
            ui,
            host,
            "sync",
            "speculum.k.sync",
            &SYNC_KEYS.map(Src::Key),
        ),
        Item::Beats => {
            ui.add_enabled_ui(beat, |ui| {
                seg(
                    ui,
                    host,
                    "beats",
                    "speculum.k.length",
                    &BEATS_KEYS.map(Src::Key),
                );
            });
        }
        Item::Ms => {
            ui.add_enabled_ui(!beat, |ui| {
                dynfx::param_labelled(ui, s, host, "ms", Size::M, pill_ms, "speculum.k.window");
            });
        }
        Item::Target => {
            let lufs = Some(&lufs_pill as controls::Pill<'_>);
            dynfx::param_labelled(ui, s, host, "target", Size::M, lufs, "speculum.k.target");
        }
        Item::Reset => {
            controls::column(ui, s, w, |ui| {
                controls::caption(ui, s, Src::Key("speculum.m.integrated"), w);
                let r = controls::key(
                    ui,
                    s,
                    Src::Key("speculum.reset"),
                    frame::tr("speculum.reset_tip"),
                    w,
                    false,
                );
                if r.clicked() {
                    view.analysis.reset_loudness();
                    view.lost = 0;
                    view.history.clear();
                }
            });
        }
    }
}

const FFT_KEYS: [&str; 5] = [
    "speculum.fft.0",
    "speculum.fft.1",
    "speculum.fft.2",
    "speculum.fft.3",
    "speculum.fft.4",
];
const CHAN_KEYS: [&str; 5] = [
    "speculum.chan.0",
    "speculum.chan.1",
    "speculum.chan.2",
    "speculum.chan.3",
    "speculum.chan.4",
];
const FLOOR_KEYS: [&str; 3] = ["speculum.floor.0", "speculum.floor.1", "speculum.floor.2"];
const SYNC_KEYS: [&str; 3] = ["speculum.sync.0", "speculum.sync.1", "speculum.sync.2"];
const BEATS_KEYS: [&str; 6] = [
    "speculum.beats.0",
    "speculum.beats.1",
    "speculum.beats.2",
    "speculum.beats.3",
    "speculum.beats.4",
    "speculum.beats.5",
];

/// A channel's index among `CHAN_KEYS`.
fn chan_index(c: cantus_dsp::speculum::Channel) -> usize {
    use cantus_dsp::speculum::Channel;
    match c {
        Channel::Mid => 0,
        Channel::Side => 1,
        Channel::Left => 2,
        Channel::Right => 3,
        Channel::Both => 4,
    }
}

/// An FFT size's index among `FFT_KEYS`.
fn fft_index(n: usize) -> usize {
    cantus_dsp::speculum::FFT_SIZES
        .iter()
        .position(|x| *x == n)
        .unwrap_or(3)
}

/// A scope length's index among `BEATS_KEYS`.
fn beats_index(beats: f64) -> usize {
    cantus_core::fx::speculum::SCOPE_BEATS
        .iter()
        .position(|x| *x == beats)
        .unwrap_or(2)
}

fn slope_pill(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(b, "{v:.1} dB");
}

fn lufs_pill(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(b, "{v:.0} LUFS");
}

/// The Speculums docked in the workspace, each a tab of its own (ADR 0024 §5): drawn every
/// frame from `views::fx::window`, before the floating editor. First, the scope rings no
/// one asked for during the last frame are let go.
pub fn docked(app: &mut CantusApp, ctx: &egui::Context) {
    app.engine.release_unwatched_scopes();
    let epoch = app.epoch;
    let st = &mut app.fx.speculum;
    if st.docked_epoch != Some(epoch) {
        if st.docked_epoch.is_some() {
            st.docked.clear();
        }
        st.docked_epoch = Some(epoch);
    }
    let mut docked = std::mem::take(&mut app.fx.speculum.docked);
    // Only while the effect is there and is a Speculum: another project may hold other
    // effects under the same ids (review 1).
    docked.retain(|d| {
        app.project()
            .effect(d.strip, d.effect)
            .is_some_and(|e| e.spec.kind == KIND)
    });
    for d in &mut docked {
        let mut open = true;
        let name = crate::i18n::t(KIND.name_key());
        // Where it sits, as the floating editor says it: "(Insert 1 · Strip 1 · Keys)".
        let context = DawHost::new(app, d.strip, d.effect, "speculum").context();
        let title = if context.is_empty() {
            name
        } else {
            format!("{name} ({context})")
        };
        let (strip, effect) = (d.strip, d.effect);
        // Measured every frame, shown or not: a tab behind another (or minimised) still
        // hears every frame, so its loudness has no gap when it comes to the front.
        let set = {
            let mut host = DawHost::new(app, strip, effect, "speculum");
            let sr = host.sample_rate();
            let set = cantus_engine::fx::speculum::settings(host.spec());
            d.view
                .get_or_insert_with(|| View::new(sr))
                .update(&mut host, &set);
            set
        };
        let (view, face) = (&mut d.view, &mut d.face);
        let classic = FACES.classic();
        crate::views::workspace_device::DeviceWindow::new(title)
            .id(egui::Id::new(("speculum-dock", effect.0)))
            .open(&mut open)
            .default_size(if classic {
                [760.0, 460.0]
            } else {
                [1000.0, 600.0]
            })
            .min_size([560.0, 420.0])
            .hue(Function::Output)
            .show(ctx, |ui| {
                let s = Style::current().function(Function::Output);
                let mut host = DawHost::new(app, strip, effect, "speculum");
                let Some(v) = view.as_mut() else {
                    return;
                };
                if classic {
                    let area = ui.max_rect().shrink(s.d(6.0));
                    canvas_ground(ui, &s, ui.max_rect());
                    body_ui(&mut host, v, ui, &s, area, &set);
                } else {
                    bridge::body_ui(&mut host, face, v, ui, &s, ui.max_rect(), &set);
                }
            });
        if !open {
            d.view = None;
            d.effect = EffectId(u64::MAX);
        }
    }
    docked.retain(|d| d.effect != EffectId(u64::MAX));
    app.fx.speculum.docked = docked;
}

/// A docked tab's ground: the device's surface behind the views.
fn canvas_ground(ui: &egui::Ui, s: &Style, rect: Rect) {
    crate::kit::with_brush(ui.painter(), |b| {
        b.rect(rect, crate::kit::Fill::Solid(s.t.device_ground));
    });
}

/// Whether a Speculum is docked in the workspace now.
pub fn is_docked(app: &CantusApp, effect: EffectId) -> bool {
    app.fx.speculum.docked.iter().any(|d| d.effect == effect)
}

/// The inspector's picture: a still spectrum's shape, and the view in words.
pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let s = Style::current().function(frame::hue_of(spec.kind));
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, s.d(44.0)), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let ink = Ink::of(&s);
        let k = s.k;
        let which = cantus_engine::fx::speculum::view_of(spec);
        crate::kit::with_brush(&ui.painter_at(rect), |b| {
            super::canvas::ground_b(b, rect, &ink, s.hue_tok);
            // A pink-ish slope with a few peaks: the picture of a spectrum.
            let plot = rect.shrink2(vec2(6.0 * k, 6.0 * k));
            const N: usize = 48;
            let mut pts = [egui::Pos2::ZERO; N];
            for (j, p) in pts.iter_mut().enumerate() {
                let t = j as f32 / (N - 1) as f32;
                let bump =
                    cantus_dsp::math::sin(t * 19.0) * 0.08 + cantus_dsp::math::sin(t * 7.0) * 0.1;
                *p = pos2(
                    plot.left() + plot.width() * t,
                    plot.top() + plot.height() * (0.2 + 0.6 * t - bump).clamp(0.0, 1.0),
                );
            }
            b.area(&pts, plot.bottom(), ink.fill(0.5));
            b.polyline(&pts, 1.6 * k, ink.hue);
            super::canvas::putf(
                b,
                pos2(rect.right() - 6.0 * k, rect.top() + 4.0 * k),
                egui::Align2::RIGHT_TOP,
                crate::kit::text::Role::Value,
                ink.text,
                k,
                Some(ink.plate),
                format_args!("{}", frame::tr(VIEW_KEYS[which])),
            );
            super::canvas::edge_b(b, rect, &ink);
        });
    }
    resp
}

/// The settings `--editor speculum` and the screenshot tool open it with.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    // The overview at the −72 dB floor the board chose: the spectrum fills its pane.
    DawHost::new(app, strip, effect, "speculum")
        .set_many(&[("view", 0.0), ("floor", 0.0)], "cmd.fx_preset");
}

/// The floating editor's measurements as [`demo_feed`] left them, taken (tests and
/// screenshots of a docked tab).
pub fn take_view(app: &mut CantusApp) -> Option<View> {
    app.fx.speculum.view.take()
}

/// Measure `l` and `r` in the floating editor's view as if the engine had sent them (tests:
/// a known signal on the glass).
pub fn feed(app: &mut CantusApp, l: &[f32], r: &[f32]) {
    let Some(spec) = super::modfx::open_spec(app) else {
        return;
    };
    let set = cantus_engine::fx::speculum::settings(&spec);
    let mut st = std::mem::take(&mut app.fx.speculum);
    st.effect = app.fx.open.map(|o| o.1);
    let v = st.view(48_000.0);
    v.analysis.set(&set);
    v.feed(l, r, None);
    app.fx.speculum = st;
}

/// What a playing engine would feed the editor: the 32-second [`demo::Song`] with the
/// song's position, measured (the shots; the view only measures what it is fed).
pub fn demo_feed(app: &mut CantusApp) {
    let Some(spec) = super::modfx::open_spec(app) else {
        return;
    };
    let set = cantus_engine::fx::speculum::settings(&spec);
    let mut st = std::mem::take(&mut app.fx.speculum);
    st.effect = app.fx.open.map(|o| o.1);
    let v = st.view(demo::SR);
    v.analysis.set(&set);
    let block = 800;
    let (mut l, mut r) = (vec![0f32; block], vec![0f32; block]);
    let mut song = demo::Song::default();
    for blk in 0..demo::LEN / block {
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            (*a, *b) = song.frame();
        }
        let last = (blk * block + block - 1) as f64;
        v.feed(&l, &r, Some((last / demo::BEAT as f64, 128.0)));
    }
    app.fx.speculum = st;
}

/// The demo song the master shot measures, and how much of it ends on the glass.
pub const MASTER_SONG: &str = "heart";
/// Seconds of the song fed (the loudness history's thirty and a little).
const MASTER_SECONDS: f64 = 32.0;

/// The shots' other state (round 51): Speculum on the master of a whole demo song, as a
/// mastering engineer reads one. The song [`MASTER_SONG`] is rendered offline once per
/// process (the export's render, latency compensated); the app becomes that project with a
/// Speculum last on its master, editor open; the glass measures the 32 seconds that end two
/// thirds into the song, block by block with the song's position. `false` when the song is
/// missing or does not render.
pub fn demo_master(app: &mut CantusApp) -> bool {
    use std::sync::{Arc, OnceLock};
    static RENDER: OnceLock<Option<(u32, Vec<f32>)>> = OnceLock::new();
    let Some(demo) = crate::demos::find(MASTER_SONG) else {
        return false;
    };
    let project = (demo.build)();
    let bpm = project.tempo_bpm;
    let render = RENDER.get_or_init(|| {
        cantus_engine::render(
            Arc::new(cantus_core::Snapshot::compile(&project, 0)),
            &cantus_engine::RenderOptions {
                start: cantus_core::Ticks::ZERO,
                end: None,
                tail_seconds: 0.0,
                compensate_latency: true,
                ..Default::default()
            },
        )
        .ok()
        .filter(|r| r.channels == 2)
        .map(|r| (r.sample_rate, r.samples))
    });
    let Some((rate, samples)) = render.as_ref() else {
        return false;
    };
    *app = CantusApp::from_parts(Some(project), cantus_engine::EngineHandle::dummy(), false);
    app.add_effect(StripId::MASTER, EffectKind::Analyzer);
    let Some(effect) = app
        .project()
        .effects_of(StripId::MASTER)
        .and_then(|e| e.last())
        .map(|e| e.id)
    else {
        return false;
    };
    demo_setup(app, StripId::MASTER, effect);
    app.open_effect_editor(StripId::MASTER, effect);
    app.fx.pos = Some(egui::pos2(0.0, 0.0));
    // The master's own effects (`modfx::open_spec` reads a track's strip).
    let Some(spec) = app
        .project()
        .effects_of(StripId::MASTER)
        .and_then(|e| e.iter().find(|s| s.id == effect))
        .map(|s| s.spec.clone())
    else {
        return false;
    };
    let set = cantus_engine::fx::speculum::settings(&spec);
    let sr = *rate as f32;
    let frames = samples.len() / 2;
    let len = ((MASTER_SECONDS * f64::from(sr)) as usize).min(frames);
    let end = (frames * 2 / 3).max(len);
    let start = end - len;
    let mut st = std::mem::take(&mut app.fx.speculum);
    st.effect = Some(effect);
    let v = st.view(sr);
    v.analysis.set(&set);
    let block = 800;
    let (mut l, mut r) = (vec![0f32; block], vec![0f32; block]);
    let per_beat = 60.0 / bpm.max(1.0) * f64::from(sr);
    let mut at = start;
    while at + block <= end {
        for (i, (a, b)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            (*a, *b) = (samples[2 * (at + i)], samples[2 * (at + i) + 1]);
        }
        at += block;
        v.feed(&l, &r, Some(((at - 1) as f64 / per_beat, bpm)));
    }
    app.fx.speculum = st;
    true
}

/// Dock a Speculum in the workspace: a tab of its own from the next frame, with its own
/// measurements (the floating editor's, when it is that one).
pub fn dock(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    let st = &mut app.fx.speculum;
    if st.docked.iter().any(|d| d.effect == effect) {
        return;
    }
    let view = if st.effect == Some(effect) {
        st.view.take()
    } else {
        None
    };
    st.docked.push(Docked {
        strip,
        effect,
        view,
        face: bridge::Face::default(),
    });
}

/// Frames a Speculum's views have measured so far — the floating editor's or a docked
/// tab's — or `None` when none shows it.
pub fn measured(app: &CantusApp, effect: EffectId) -> Option<u64> {
    let st = &app.fx.speculum;
    st.docked
        .iter()
        .find(|d| d.effect == effect)
        .and_then(|d| d.view.as_ref())
        .or_else(|| st.view.as_ref().filter(|_| st.effect == Some(effect)))
        .map(|v| v.analysis.frames())
}
