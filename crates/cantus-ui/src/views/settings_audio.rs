//! The Audio page of Settings (ADR 0025): the driver, the output and input devices, the
//! rate and the block size (applied together, with *Apply*), the latencies the drivers
//! report, the record offset with a loopback *Measure*, and the open input's channels with
//! a meter on each pair — what a musician checks before pressing record.
//!
//! Enumerating devices is slow (tens of milliseconds per driver on WASAPI), so the lists
//! are scanned when the page first shows, when the driver changes and on *Rescan*, never
//! every frame.

use super::workspace_settings::note;
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::knob::KnobSize;
use crate::kit::meter::{self, Levels, MIN_DB};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::widgets::{menu_field, readout, Param};
use crate::kit::{with_brush, Fill, Style};
use crate::settings::{AudioSettings, BUFFER_SIZES, SAMPLE_RATES};
use cantus_engine::{
    DeviceInfo, DeviceLatency, DriverInfo, InputDeviceInfo, LoopbackError, LoopbackResult,
};
use egui::{Align2, Pos2, Rect, Sense, Ui, Vec2};

/// The label column's width, in points (the settings window's).
const LABEL_W: f32 = super::workspace_settings::LABEL_W;
/// The record offset's range, in samples either way (100 ms at 48 kHz).
const OFFSET_RANGE: f32 = 4_800.0;

/// Which of the audio lists is open.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum List {
    Driver,
    Device,
    Input,
    Rate,
    Buffer,
    /// The cores helping the audio thread (ADR 0031 §2.1).
    Workers,
}

/// The devices as last scanned, for one driver.
#[derive(Clone, Debug, Default)]
pub struct Scan {
    /// The driver the lists belong to (`None`: the default).
    pub driver: Option<String>,
    pub drivers: Vec<DriverInfo>,
    pub outputs: Vec<DeviceInfo>,
    pub inputs: Vec<InputDeviceInfo>,
}

impl Scan {
    pub fn of(driver: Option<&str>) -> Scan {
        Scan {
            driver: driver.map(str::to_string),
            drivers: cantus_engine::devices::drivers(),
            outputs: cantus_engine::devices::output_devices_on(driver),
            inputs: cantus_engine::devices::input_devices(driver),
        }
    }
}

/// What the running engine says, read once a frame (or set by a demo).
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub driver: String,
    pub live: bool,
    pub device: String,
    pub rate: f64,
    pub input: Option<String>,
    pub channels: usize,
    /// Each input channel's peak since the last frame, linear.
    pub peaks: Vec<f32>,
    pub latency: DeviceLatency,
    pub dropped: u64,
    pub input_error: Option<String>,
    /// The output stopped calling back.
    pub stalled: bool,
    /// The pool's workers running now, and whether the last block used them.
    pub workers: u32,
    pub parallel: bool,
}

/// Where the loopback measurement is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Measure {
    #[default]
    Idle,
    Running,
    Done(LoopbackResult),
    Failed(LoopbackError),
}

/// The page's own state.
#[derive(Default)]
pub struct State {
    pub scan: Option<Scan>,
    pub measure: Measure,
    /// The meters' held peaks, in dB, per input channel.
    hold: Vec<f32>,
    /// Facts to show instead of the engine's (the screenshot example).
    pub demo: Option<Facts>,
}

fn facts(app: &mut CantusApp) -> Facts {
    if let Some(d) = &app.settings_page.audio.demo {
        return d.clone();
    }
    let e = &mut app.engine;
    Facts {
        driver: e.driver_name().to_string(),
        live: e.is_live(),
        device: e.device_name.clone(),
        rate: e.sample_rate,
        input: e.input_device_name().map(str::to_string),
        channels: e.input_channel_count(),
        peaks: e.input_peaks().to_vec(),
        latency: e.device_latency(),
        dropped: e.input_dropped(),
        input_error: e.input_error().map(str::to_string),
        stalled: e.output_stalled(),
        workers: e.stats().workers,
        parallel: e.stats().parallel,
    }
}

/// A frame count as milliseconds at `rate`.
fn ms(frames: f64, rate: f64) -> String {
    if rate > 0.0 {
        format!("{:.1}", frames / rate * 1000.0)
    } else {
        "–".into()
    }
}

fn pending(app: &CantusApp) -> AudioSettings {
    app.settings_page
        .pending
        .clone()
        .unwrap_or_else(|| app.settings.audio.clone())
}

/// The lists for the pending driver, scanned if they are not yet.
fn scan(app: &mut CantusApp) -> Scan {
    let driver = pending(app).driver;
    let st = &mut app.settings_page.audio;
    if st.scan.as_ref().is_none_or(|s| s.driver != driver) {
        st.scan = Some(Scan::of(driver.as_deref()));
    }
    st.scan.clone().unwrap_or_default()
}

/// The text a field shows for each list. A device left to the system says which one that
/// is while it runs (round 44: one name everywhere — the field, the line under the
/// buttons and the top bar).
fn value(list: List, p: &AudioSettings, scan: &Scan, rate: f64, f: &Facts) -> String {
    let default = t("settings.default");
    match list {
        List::Driver => p.driver.clone().unwrap_or_else(|| {
            scan.drivers
                .iter()
                .find(|d| d.is_default)
                .map_or(default.clone(), |d| format!("{} ({default})", d.name))
        }),
        List::Device => p.device.clone().unwrap_or_else(|| {
            if f.live && !f.device.is_empty() {
                format!("{default} ({})", f.device)
            } else {
                default.clone()
            }
        }),
        List::Input => match p.input_device.as_deref() {
            Some("") => t("devices.input.none"),
            // ASIO drivers are listed without being loaded: their channels are unknown (0).
            Some(name) => match scan
                .inputs
                .iter()
                .find(|i| i.name == name && i.channels > 0)
            {
                Some(i) => format!("{name} · {}", tf("devices.channels", &[("n", &i.channels)])),
                None => name.to_string(),
            },
            None => match (f.live, f.input.as_deref()) {
                (true, Some(name)) if !name.is_empty() => format!("{default} ({name})"),
                _ => default,
            },
        },
        List::Rate => p.sample_rate.map_or(default, |r| format!("{r} Hz")),
        // Round 44: each figure named — the samples, and the time of one buffer.
        List::Buffer => match (p.buffer_frames, p.block_latency_ms(rate)) {
            (Some(b), Some(ms)) => tf(
                "settings.buffer.value",
                &[("frames", &b), ("ms", &format!("{ms:.1}"))],
            ),
            (Some(b), None) => tf("settings.buffer.frames", &[("frames", &b)]),
            (None, _) => default,
        },
        List::Workers => workers_label(p.workers),
    }
}

/// How a cores setting reads: automatic (with what that is on this machine), the audio
/// thread alone, or a number.
/// A cores setting in words, counted in cores at work — the audio thread and its helpers
/// (a setting of `n` helpers is `n + 1` cores), the count its engine is chosen by.
pub fn workers_label(w: Option<u32>) -> String {
    use crate::engines::with_engine;
    let cores = workers_count(w);
    match w {
        None => with_engine(&tf("settings.workers.auto", &[("n", &cores)]), cores),
        Some(0) => with_engine(&t("settings.workers.off"), cores),
        Some(_) => with_engine(&cores.to_string(), cores),
    }
}

/// The cores a cores setting puts to work: the audio thread and its helpers (automatic's
/// number of helpers, or the one chosen).
pub fn workers_count(w: Option<u32>) -> u32 {
    w.unwrap_or(cantus_engine::processor::default_workers() as u32) + 1
}

/// The counts the cores list offers: up to the machine's logical processors less two,
/// at most the engine's limit.
fn worker_counts() -> std::ops::RangeInclusive<u32> {
    let cpus = std::thread::available_parallelism().map_or(4, |n| n.get());
    1..=(cpus
        .saturating_sub(2)
        .clamp(1, cantus_engine::processor::MAX_WORKERS) as u32)
}

/// Open the *Audio cores* list under its field on the next frame (the screenshots).
pub fn open_cores_list(app: &mut CantusApp) {
    app.settings_page.open_cores = true;
}

/// The page: three bands in the settings window's row grammar.
pub fn page(app: &mut CantusApp, ui: &mut Ui) {
    let f = facts(app);
    poll_measure(app, ui.ctx());
    device_band(app, ui, &f);
    latency_band(app, ui, &f);
    inputs_band(app, ui, &f);
}

/// A menu field in a label | value row; a click opens its list under it.
fn field_row(app: &mut CantusApp, ui: &mut Ui, list: List, key: &str, value: &str) {
    let k = Style::current().k;
    ui.horizontal(|ui| {
        w::row_label(ui, key, LABEL_W, 24.0);
        let width = (ui.available_width() / k - 8.0).max(120.0);
        let open = app.settings_page.list.is_some_and(|(l, _)| l == list);
        let (resp, clicks) = menu_field(ui, value, false, open, &t(key), width);
        if list == List::Workers && std::mem::take(&mut app.settings_page.open_cores) {
            app.settings_page.list = Some((list, resp.rect));
        }
        if clicks.open {
            app.settings_page.list = if open { None } else { Some((list, resp.rect)) };
        } else if open {
            // The list hangs from where its field is now (the page scrolls under it); a
            // field scrolled out of the page closes it.
            app.settings_page.list = ui
                .clip_rect()
                .intersects(resp.rect)
                .then_some((list, resp.rect));
        }
    });
}

/// What the pool is doing now, counted as the *Audio cores* field counts (the audio
/// thread and its `workers` helpers), with the engine that many cores make — the same
/// engine the field shows for the same count.
pub fn now_line(workers: u32, parallel: bool) -> String {
    let e = crate::engines::Engine::of(workers + 1);
    tf(
        "workflow.engine.now",
        &[
            ("now", &crate::perf_status::pool_words(workers, parallel)),
            ("engine", &e.name()),
            ("model", &e.model()),
        ],
    )
}

/// A dim (or warning) note under the value column, wrapped within the page: its lines
/// stack under each other (in the row's own horizontal layout they would run on to the
/// right, past the page's edge).
fn indented_note(ui: &mut Ui, s: &str, warn: bool) {
    ui.horizontal_top(|ui| {
        w::row_label(ui, "", LABEL_W, 18.0);
        ui.vertical(|ui| note(ui, s, warn));
    });
}

fn device_band(app: &mut CantusApp, ui: &mut Ui, f: &Facts) {
    w::band(ui, Src::Key("devices.band.device"));
    let p = pending(app);
    let scan = scan(app);
    for (list, key) in [
        (List::Driver, "devices.driver"),
        (List::Device, "devices.output"),
        (List::Input, "devices.input"),
        (List::Rate, "settings.sample_rate"),
        (List::Buffer, "settings.buffer"),
        (List::Workers, "settings.workers"),
    ] {
        let v = value(list, &p, &scan, f.rate, f);
        // r39:el-topbar — `dir-a`: a few drivers as a segment, the buffer's latency a scale.
        if !(list == List::Driver && driver_segment(app, ui, &p, &scan)) {
            field_row(app, ui, list, key, &v);
        }
        if list == List::Buffer {
            latency_scale(ui, &p, f);
        }
        // On Windows, say why ASIO is missing when this build cannot offer it.
        if list == List::Driver
            && cfg!(windows)
            && !cantus_engine::devices::asio_built()
            && !scan
                .drivers
                .iter()
                .any(|d| d.name.eq_ignore_ascii_case("ASIO"))
        {
            indented_note(ui, &t("devices.driver.no_asio"), false);
        }
        // The chosen engine's picture, right under its field; then what the pool is doing now.
        if list == List::Workers {
            engine_picture(ui, crate::engines::Engine::of(workers_count(p.workers)));
        }
        if list == List::Workers && f.live {
            indented_note(ui, &now_line(f.workers, f.parallel), false);
        }
    }
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 24.0);
        let changed = p != app.settings.audio;
        if w::button(ui, Src::Key("settings.apply"), 90.0, changed).clicked() {
            app.settings_page.pending = None;
            // Applied as the popover applies: remembered for its interface (round 20).
            crate::audio_setup::apply(app, p.clone());
            app.settings_page.audio.measure = Measure::Idle;
        }
        if w::button(ui, Src::Key("devices.rescan"), 0.0, true).clicked() {
            app.settings_page.audio.scan = Some(Scan::of(p.driver.as_deref()));
        }
    });
    // Round 20: the guided setup and the channels page, one click from here too.
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 24.0);
        if w::button(ui, Src::Key("devices.pop.assistant"), 0.0, true).clicked() {
            app.show_settings = false;
            crate::audio_setup::open_first_run(app);
        }
        if w::button(ui, Src::Key("devices.pop.routing"), 0.0, true).clicked() {
            app.audio_setup.routing = true;
        }
    });
    let running = if f.live {
        format!(
            "{} · {}",
            f.driver,
            tf(
                "settings.audio_now",
                &[("device", &f.device), ("rate", &(f.rate as u32))],
            )
        )
    } else {
        t("status.no_audio")
    };
    indented_note(ui, &running, false);
    if f.live {
        let (realtime, warn) = crate::audio_setup::realtime_note();
        indented_note(ui, &realtime, warn);
    }
    if let Some(e) = app.audio_error().map(str::to_string) {
        indented_note(ui, &e, true);
    }
    if f.stalled {
        indented_note(ui, &t("devices.stalled"), true);
    }
    if let Some(e) = &f.input_error {
        indented_note(ui, &tf("devices.input_error", &[("error", e)]), true);
    }
    if f.dropped > 0 {
        indented_note(ui, &tf("devices.dropped", &[("n", &f.dropped)]), true);
    }
}

fn latency_band(app: &mut CantusApp, ui: &mut Ui, f: &Facts) {
    let s = Style::current();
    let k = s.k;
    w::band(ui, Src::Key("devices.band.latency"));
    let lat = |frames: u32| {
        if f.live {
            tf(
                "devices.latency.value",
                &[("ms", &ms(frames as f64, f.rate)), ("frames", &frames)],
            )
        } else {
            t("devices.latency.none")
        }
    };
    let input = if f.channels > 0 {
        lat(f.latency.input)
    } else {
        t("devices.inputs.none")
    };
    for (key, v) in [
        ("devices.latency.input", input),
        ("devices.latency.output", lat(f.latency.output)),
        ("devices.latency.round_trip", lat(f.latency.round_trip())),
    ] {
        ui.horizontal(|ui| {
            w::row_label(ui, key, LABEL_W, 22.0);
            let width = (ui.available_width() / k - 8.0).clamp(120.0, 260.0);
            readout(ui, &v, false, &t(key), width);
        });
    }
    // The record offset: a knob, Measure beside it, and what the last measure found.
    let before = app.settings.audio.record_offset_frames;
    let mut v = before as f32;
    ui.horizontal(|ui| {
        w::row_label(ui, "devices.offset", LABEL_W, 70.0);
        let name = t("devices.offset");
        Param::new(&mut v, -OFFSET_RANGE..=OFFSET_RANGE, 0.0)
            .format(|v, b| {
                use std::fmt::Write as _;
                let _ = write!(b, "{:+}", v.round() as i64);
            })
            .size(KnobSize::S)
            .cell(Src::Key("devices.offset.cell"))
            .name(&name)
            .show(ui);
        ui.vertical(|ui| {
            ui.add_space(6.0 * k);
            let running = app.settings_page.audio.measure == Measure::Running;
            let label = if running {
                "devices.measuring"
            } else {
                "devices.measure"
            };
            if w::button(ui, Src::Key(label), 110.0, f.live && !running).clicked() {
                start_measure(app);
            }
            let frames = app.settings.audio.record_offset_frames;
            note(
                ui,
                &tf(
                    "devices.offset.value",
                    &[
                        ("frames", &format!("{frames:+}")),
                        ("ms", &ms(frames as f64, f.rate)),
                    ],
                ),
                false,
            );
        });
    });
    let now = v.round() as i64;
    if now != before {
        set_offset(app, now);
    }
    let (line, warn) = match &app.settings_page.audio.measure {
        Measure::Done(r) => (
            tf(
                "devices.measured",
                &[
                    ("ms", &ms(r.round_trip as f64, f.rate)),
                    ("channel", &(r.channel + 1)),
                    ("reported", &r.reported),
                    ("offset", &format!("{:+}", r.offset)),
                ],
            ),
            false,
        ),
        Measure::Failed(e) => (t(e.key()), true),
        _ => (t("devices.measure.hint"), false),
    };
    indented_note(ui, &line, warn);
    indented_note(ui, &t("devices.offset.hint"), false);
}

/// Store the offset and hand it to the engine at once (no restart needed).
fn set_offset(app: &mut CantusApp, frames: i64) {
    app.settings.audio.record_offset_frames = frames;
    if let Some(p) = app.settings_page.pending.as_mut() {
        p.record_offset_frames = frames;
    }
    app.engine.set_record_offset(frames);
    app.store_settings();
}

fn start_measure(app: &mut CantusApp) {
    if app.engine.is_playing() {
        app.stop();
    }
    app.settings_page.audio.measure = match app.engine.begin_loopback() {
        Ok(()) => Measure::Running,
        Err(e) => Measure::Failed(e),
    };
}

/// Fold a finished measurement in: its offset becomes the record offset.
fn poll_measure(app: &mut CantusApp, ctx: &egui::Context) {
    if app.settings_page.audio.measure != Measure::Running {
        return;
    }
    ctx.request_repaint();
    match app.engine.poll_loopback() {
        Some(Ok(r)) => {
            set_offset(app, r.offset);
            app.settings_page.audio.measure = Measure::Done(r);
        }
        Some(Err(e)) => app.settings_page.audio.measure = Measure::Failed(e),
        None if !app.engine.is_measuring() => app.settings_page.audio.measure = Measure::Idle,
        None => {}
    }
}

/// Meter width and height, in points, and the column each pair takes.
const METER: Vec2 = Vec2::new(12.0, 64.0);
const METER_COL: f32 = 40.0;

/// The open input's channels: a meter on each pair (FL's input list, 1–2, 3–4 …), the
/// numbers under them, the levels held a moment so a peak can be read.
fn inputs_band(app: &mut CantusApp, ui: &mut Ui, f: &Facts) {
    let s = Style::current();
    let k = s.k;
    w::band(ui, Src::Key("devices.band.inputs"));
    let Some(name) = f.input.as_deref().filter(|_| f.channels > 0) else {
        indented_note(ui, &t("devices.inputs.none"), false);
        return;
    };
    indented_note(
        ui,
        &tf(
            "devices.inputs.device",
            &[("name", &name), ("n", &f.channels)],
        ),
        false,
    );
    // Held peaks fall 20 dB a second (a frame is about 1/60 s).
    let hold = &mut app.settings_page.audio.hold;
    hold.resize(f.channels, MIN_DB);
    let db = |x: f32| {
        if x > 1e-6 {
            (20.0 * x.log10()).max(MIN_DB)
        } else {
            MIN_DB
        }
    };
    let levels: Vec<f32> = (0..f.channels)
        .map(|c| db(f.peaks.get(c).copied().unwrap_or(0.0)))
        .collect();
    for (h, l) in hold.iter_mut().zip(&levels) {
        *h = (*h - 20.0 / 60.0).max(*l).max(MIN_DB);
    }
    let hold = hold.clone();
    if f.live {
        ui.ctx().request_repaint();
    }
    if s.t.system.recessed() {
        // r39:el-topbar — `dir-a`: each input a row, "In 1" and a slim lane that moves (the
        // one that moves is the one to record from).
        input_lanes(ui, &levels, &hold, &s);
        return;
    }
    let pairs = f.channels.div_ceil(2);
    // As many pairs to a row as fit beside the label column.
    let per_row = ((ui.available_width() / k - LABEL_W - 8.0) / METER_COL).max(1.0) as usize;
    for row in 0..pairs.div_ceil(per_row) {
        ui.horizontal(|ui| {
            w::row_label(ui, "", LABEL_W, METER.y + 20.0);
            for p in row * per_row..((row + 1) * per_row).min(pairs) {
                let (a, b) = (2 * p, (2 * p + 1).min(f.channels - 1));
                let lv = Levels {
                    level: [levels[a], levels[b]],
                    hold: [hold[a], hold[b]],
                };
                let (cell, resp) = ui
                    .allocate_exact_size(Vec2::new(METER_COL, METER.y + 20.0) * k, Sense::hover());
                let m = Rect::from_center_size(
                    Pos2::new(cell.center().x, cell.top() + METER.y * 0.5 * k),
                    METER * k,
                );
                let label = if a == b {
                    format!("{}", a + 1)
                } else {
                    format!("{}–{}", a + 1, b + 1)
                };
                with_brush(ui.painter(), |br| {
                    meter::paint(br, m, &s, &lv);
                    let lr = Rect::from_min_max(
                        Pos2::new(cell.left(), m.bottom() + 2.0 * k),
                        cell.right_bottom(),
                    );
                    let _ = text::paint(
                        br,
                        lr,
                        &Text::new(&label, Role::Label, s.t.text_dim)
                            .align(Align2::CENTER_CENTER)
                            .policy(Policy::Elide(Elide::End)),
                        s.tk(),
                    );
                });
                if resp.hovered() {
                    let tip = tf("devices.inputs.meter", &[("ch", &label)]);
                    let peak = lv.hold[0].max(lv.hold[1]);
                    crate::kit::hint::set_text(
                        ui.ctx(),
                        &tip,
                        &format!("{peak:.1} dB"),
                        crate::kit::hint::Caps::NONE,
                    );
                }
            }
        });
    }
}

/// The audio lists: drivers, devices, inputs, rates, block sizes.
pub fn lists(app: &mut CantusApp, ctx: &egui::Context) {
    use crate::kit::menu::{Check, Item};
    let Some((list, field)) = app.settings_page.list else {
        return;
    };
    let s = Style::current();
    let mut p = pending(app);
    let scan = scan(app);
    let default = t("settings.default");
    // Each row's label, and what choosing it sets.
    let mut rows: Vec<(String, bool)> = Vec::new();
    match list {
        List::Driver => {
            rows.push((default.clone(), p.driver.is_none()));
            for d in &scan.drivers {
                rows.push((d.name.clone(), p.driver.as_deref() == Some(&d.name)));
            }
        }
        List::Device => {
            rows.push((default.clone(), p.device.is_none()));
            for d in &scan.outputs {
                let l = if d.is_default {
                    format!("{} ({default})", d.name)
                } else {
                    d.name.clone()
                };
                rows.push((l, p.device.as_deref() == Some(&d.name)));
            }
        }
        List::Input => {
            rows.push((default.clone(), p.input_device.is_none()));
            rows.push((
                t("devices.input.none"),
                p.input_device.as_deref() == Some(""),
            ));
            for d in &scan.inputs {
                let mut l = d.name.clone();
                if d.channels > 0 {
                    l += &format!(" · {}", tf("devices.channels", &[("n", &d.channels)]));
                }
                if d.is_default {
                    l += &format!(" ({default})");
                }
                rows.push((l, p.input_device.as_deref() == Some(&d.name)));
            }
        }
        List::Rate => {
            rows.push((default.clone(), p.sample_rate.is_none()));
            for r in SAMPLE_RATES {
                rows.push((format!("{r} Hz"), p.sample_rate == Some(r)));
            }
        }
        List::Buffer => {
            rows.push((default.clone(), p.buffer_frames.is_none()));
            for b in BUFFER_SIZES {
                rows.push((b.to_string(), p.buffer_frames == Some(b)));
            }
        }
        List::Workers => {
            rows.push((workers_label(None), p.workers.is_none()));
            rows.push((workers_label(Some(0)), p.workers == Some(0)));
            for n in worker_counts() {
                rows.push((workers_label(Some(n)), p.workers == Some(n)));
            }
        }
    }
    // The cores list: each row's engine and model in its words ("12 · V12 · …"), and the
    // model's silhouette at its right (the owner's, 2026-10-27).
    let engines: Vec<crate::engines::Engine> = match list {
        List::Workers => std::iter::once(None)
            .chain(std::iter::once(Some(0)))
            .chain(worker_counts().map(Some))
            .map(|w| crate::engines::Engine::of(workers_count(w)))
            .collect(),
        _ => Vec::new(),
    };
    let items: Vec<Item<'_>> = rows
        .iter()
        .map(|(l, on)| Item::Action {
            label: Src::Str(l),
            check: Check::Radio(*on),
            shortcut: None,
            submenu: false,
            enabled: true,
        })
        .collect();
    let width = if engines.is_empty() { 320.0 } else { 480.0 };
    // r41:look — on the kit's sheet under its field, never over it (beta.14: drawn on
    // nothing over the rows beneath; `kit::menu::dropdown`).
    let dropped = crate::kit::menu::dropdown(
        ctx,
        egui::Id::new("cantus-settings-list"),
        egui::Order::Foreground,
        field,
        &items,
        width * s.k,
        |ui, r| {
            if !engines.is_empty() {
                paint_engines(ui, r, &items, &rows, &engines, &s);
            }
        },
    );
    let chosen = dropped.clicks.clicked;
    if let Some(i) = chosen {
        match list {
            List::Driver => {
                let next = i
                    .checked_sub(1)
                    .and_then(|i| scan.drivers.get(i))
                    .map(|d| d.name.clone());
                if next != p.driver {
                    // Device names belong to a driver: start from its defaults.
                    p.driver = next;
                    p.device = None;
                    p.input_device = None;
                }
            }
            List::Device => {
                p.device = i
                    .checked_sub(1)
                    .and_then(|i| scan.outputs.get(i))
                    .map(|d| d.name.clone());
            }
            List::Input => {
                p.input_device = match i {
                    0 => None,
                    1 => Some(String::new()),
                    i => scan.inputs.get(i - 2).map(|d| d.name.clone()),
                };
            }
            List::Rate => p.sample_rate = i.checked_sub(1).map(|i| SAMPLE_RATES[i]),
            List::Buffer => p.buffer_frames = i.checked_sub(1).map(|i| BUFFER_SIZES[i]),
            List::Workers => {
                p.workers = match i {
                    0 => None,
                    1 => Some(0),
                    i => worker_counts().nth(i - 2),
                }
            }
        }
        app.settings_page.pending = Some(p);
    }
    // A press on the field is the field's (it closes the list itself).
    let outside = ctx.input(|i| i.pointer.any_pressed())
        && !ctx
            .pointer_interact_pos()
            .is_some_and(|p| dropped.sheet.contains(p) || field.contains(p));
    if chosen.is_some() || outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.settings_page.list = None;
    }
}

/// Each cores row's illustration at its right, as tall as the row allows; a row whose words
/// would reach it shows none (never over the words).
fn paint_engines(
    ui: &egui::Ui,
    rect: egui::Rect,
    items: &[crate::kit::menu::Item<'_>],
    rows: &[(String, bool)],
    engines: &[crate::engines::Engine],
    s: &Style,
) {
    use crate::engines::{Look, ASPECT};
    use crate::kit::text::{self, Role, Text};
    let look = Look::of(&s.t, s.t.menu);
    crate::kit::with_brush(ui.painter(), |b| {
        for (i, ((label, _), e)) in rows.iter().zip(engines).enumerate() {
            let rr = crate::kit::menu::row(rect, items, s.d(1.0), i);
            let w = text::measure(
                b.ctx(),
                &Text::new(label, Role::Body, s.t.menu_text),
                s.tk(),
            )
            .x;
            let h = (rr.height() - s.s(3.0)).max(s.s(10.0));
            let icon = egui::Rect::from_min_size(
                egui::pos2(rr.right() - s.s(8.0) - h * ASPECT, rr.center().y - h * 0.5),
                egui::vec2(h * ASPECT, h),
            );
            if rr.left() + s.s(22.0) + w + s.s(10.0) > icon.left() {
                continue;
            }
            crate::engines::paint(b, icon, *e, look);
        }
    });
}

/// The chosen engine large under the *Audio cores* field, on a well, with its engine and
/// model beside it: the choice has a picture.
fn engine_picture(ui: &mut Ui, e: crate::engines::Engine) {
    use crate::engines::{Look, ASPECT};
    use crate::kit::text::{self, Elide, Policy, Role, Text};
    let s = Style::current();
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 80.0);
        let width = (ui.available_width() - s.s(8.0)).max(s.s(120.0));
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, s.s(76.0)), egui::Sense::hover());
        let plate = egui::Rect::from_min_size(
            rect.min + egui::vec2(0.0, s.s(4.0)),
            egui::vec2(s.s(210.0), s.s(72.0)),
        );
        let look = Look::of(&s.t, s.t.well);
        crate::kit::with_brush(ui.painter(), |b| {
            b.rrect(plate, s.r(4.0), crate::kit::Fill::Solid(s.t.well));
            let h = plate.height() - s.s(12.0);
            let car = egui::Rect::from_center_size(plate.center(), egui::vec2(h * ASPECT, h));
            crate::engines::paint(b, car, e, look);
            let words = egui::Rect::from_min_max(
                egui::pos2(plate.right() + s.s(10.0), plate.top()),
                egui::pos2(rect.right(), plate.bottom()),
            );
            if words.width() > s.s(24.0) {
                let (top, bottom) = (
                    egui::Rect::from_min_max(
                        words.min,
                        egui::pos2(words.right(), words.center().y),
                    ),
                    egui::Rect::from_min_max(egui::pos2(words.left(), words.center().y), words.max),
                );
                let model = Text::new(e.model(), Role::Body, s.t.text)
                    .align(egui::Align2::LEFT_BOTTOM)
                    .policy(Policy::Elide(Elide::End));
                let _ = text::paint(b, top.shrink2(egui::vec2(0.0, s.s(2.0))), &model, s.tk());
                let name = e.name();
                let engine = Text::new(&name, Role::Label, s.t.text_dim)
                    .align(egui::Align2::LEFT_TOP)
                    .policy(Policy::Elide(Elide::End));
                let _ = text::paint(
                    b,
                    bottom.shrink2(egui::vec2(0.0, s.s(2.0))),
                    &engine,
                    s.tk(),
                );
            }
        });
    });
}

/// Fill the page with a plausible interface for the screenshot example: two drivers, an
/// eight-input interface with signal on its first pair, latencies, a measured offset.
pub fn demo_setup(app: &mut CantusApp) {
    // The interface every picture shows (the top bar's, `shots_common/studio.rs`): one
    // name everywhere (round 44).
    let iface = "ASIO4ALL v2";
    app.settings.audio.driver = Some("ASIO".into());
    app.settings.audio.device = Some(iface.into());
    app.settings.audio.input_device = None;
    app.settings.audio.sample_rate = Some(48_000);
    app.settings.audio.buffer_frames = Some(256);
    app.settings.audio.record_offset_frames = 38;
    let st = &mut app.settings_page.audio;
    st.scan = Some(Scan {
        driver: Some("ASIO".into()),
        drivers: vec![
            DriverInfo {
                name: "WASAPI".into(),
                is_default: true,
            },
            DriverInfo {
                name: "ASIO".into(),
                is_default: false,
            },
        ],
        outputs: vec![DeviceInfo {
            name: iface.into(),
            is_default: true,
        }],
        inputs: vec![InputDeviceInfo {
            name: iface.into(),
            channels: 8,
            is_default: true,
        }],
    });
    st.demo = Some(Facts {
        driver: "ASIO".into(),
        live: true,
        device: iface.into(),
        rate: 48_000.0,
        input: Some(iface.into()),
        channels: 8,
        peaks: vec![0.42, 0.37, 0.05, 0.0, 0.9, 0.0, 0.0, 0.0],
        latency: DeviceLatency {
            input: 297,
            output: 329,
        },
        dropped: 0,
        input_error: None,
        stalled: false,
        // The automatic count, running: the field and the line under it agree.
        workers: cantus_engine::processor::default_workers() as u32,
        parallel: true,
    });
    st.hold = vec![-6.0, -7.5, -24.0, MIN_DB, -0.6, MIN_DB, MIN_DB, MIN_DB];
    st.measure = Measure::Done(LoopbackResult {
        round_trip: 664,
        reported: 626,
        queue: 0,
        offset: 38,
        channel: 1,
        confidence: 92.0,
        bursts: 8,
    });
}

// ---- round 39, `dir-a`'s Settings ▸ Audio sheet ------------------------------ r39:el-topbar

/// The driver as a segmented control when a few are installed (`dir-a`: ASIO | WASAPI) —
/// the system's default first — with a word on what the chosen one is. Returns false when
/// the list is better (none scanned yet, or more than four), and the field row is drawn.
fn driver_segment(app: &mut CantusApp, ui: &mut Ui, p: &AudioSettings, scan: &Scan) -> bool {
    let s = Style::current();
    if !s.t.system.recessed() || scan.drivers.is_empty() || scan.drivers.len() > 4 {
        return false;
    }
    let names: Vec<String> = scan.drivers.iter().map(|d| d.name.clone()).collect();
    let now = p
        .driver
        .clone()
        .or_else(|| {
            scan.drivers
                .iter()
                .find(|d| d.is_default)
                .map(|d| d.name.clone())
        })
        .unwrap_or_default();
    let mut sel = names.iter().position(|n| *n == now).unwrap_or(0);
    let before = sel;
    let srcs: Vec<Src<'_>> = names.iter().map(|n| Src::Str(n)).collect();
    ui.horizontal(|ui| {
        w::row_label(ui, "devices.driver", LABEL_W, 24.0);
        let width = (names.len() as f32 * 76.0).min(ui.available_width() / s.k - 8.0);
        let _ = crate::kit::widgets::segmented(ui, &mut sel, &srcs, &t("devices.driver"), width);
        let what = if names
            .get(sel)
            .is_some_and(|n| n.eq_ignore_ascii_case("ASIO"))
        {
            "topbar.audio.driver_asio"
        } else {
            "topbar.audio.driver_system"
        };
        let (r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0 * s.k), Sense::hover());
        with_brush(ui.painter(), |b| {
            let _ = text::paint(
                b,
                r,
                &Text::key(what, Role::Label, s.t.text_dim)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        });
    });
    if sel != before {
        let mut next = p.clone();
        let name = names.get(sel).cloned();
        if next.driver != name {
            // Device names belong to a driver: start from its defaults.
            next.driver = name;
            next.device = None;
            next.input_device = None;
            app.settings_page.pending = Some(next);
        }
    }
    true
}

/// The buffer's latency as `dir-a` draws it: a scale in three zones — green to 6 ms (play
/// through it), amber to 12 (fine for most playing), grey past (mixing) — a marker at the
/// pending buffer's round trip, the figure, and a sentence on what it means.
fn latency_scale(ui: &mut Ui, p: &AudioSettings, f: &Facts) {
    let s = Style::current();
    let k = s.k;
    let rate = if f.rate > 0.0 {
        f.rate
    } else {
        f64::from(p.sample_rate.unwrap_or(48_000))
    };
    // The running device's measured round trip; a buffer not applied yet, estimated (in
    // and out, a buffer each).
    let applied = f.live && p.buffer_frames.is_none_or(|b| f.latency.output == b);
    let frames = if applied && f.latency.round_trip() > 0 {
        f.latency.round_trip() as f64
    } else {
        2.0 * f64::from(p.buffer_frames.unwrap_or(256))
    };
    let ms = (frames / rate * 1000.0) as f32;
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 22.0);
        // Round 44: the figure says what it is — the device's round trip, or an estimate
        // (≈) of a buffer not running yet.
        let key = if applied && f.latency.round_trip() > 0 {
            "devices.scale.reported"
        } else {
            "devices.scale.estimate"
        };
        let words = tf(key, &[("ms", &format!("{ms:.1}"))]);
        // The scale gives way (300 pt down to 110) before the words are cut: a narrow
        // window wrote "Con este búfer ≈ 10.7 ms de ida y v…" (the suite, round 44).
        let words_w = text::measure(ui.ctx(), &Text::new(&words, Role::Title, s.t.text), s.tk()).x;
        let w_scale = (ui.available_width() - words_w - 40.0 * k).clamp(90.0 * k, 300.0 * k);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w_scale, 22.0 * k), Sense::hover());
        let (tr, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0 * k), Sense::hover());
        if resp.hovered() {
            crate::kit::hint::set_text(
                ui.ctx(),
                &t("topbar.audio.scale"),
                &words,
                crate::kit::hint::Caps::NONE,
            );
        }
        with_brush(ui.painter(), |b| {
            let y = r.center().y;
            let third = r.width() / 3.0;
            for (i, c) in [s.t.led, s.t.meter_high, s.t.placeholder]
                .into_iter()
                .enumerate()
            {
                let x0 = r.left() + i as f32 * third + if i > 0 { 2.0 * k } else { 0.0 };
                let seg = Rect::from_min_max(
                    Pos2::new(x0, y - 1.5 * k),
                    Pos2::new(r.left() + (i + 1) as f32 * third, y + 1.5 * k),
                );
                b.rrect(b.snap_rect(seg), 1.5 * k, Fill::Solid(c));
            }
            // 0–6 ms the first third, 6–12 the second, 12–24 the last.
            let pos = if ms <= 12.0 {
                ms / 18.0
            } else {
                (2.0 / 3.0 + (ms - 12.0) / 36.0).min(1.0)
            };
            let c = Pos2::new(r.left() + r.width() * pos, y);
            let zone = if ms <= 6.0 {
                s.t.led
            } else if ms <= 12.0 {
                s.t.meter_high
            } else {
                s.t.placeholder
            };
            b.circle(c, 6.0 * k, Fill::Solid(s.t.well));
            b.circle_stroke(c, 5.0 * k, 2.0 * k, zone);
            let _ = text::paint(
                b,
                tr.shrink2(Vec2::new(12.0 * k, 0.0)),
                &Text::new(&words, Role::Title, s.t.text)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        });
    });
    let key = if ms <= 6.0 {
        "topbar.audio.tight"
    } else if ms <= 12.0 {
        "topbar.audio.fine"
    } else {
        "topbar.audio.loose"
    };
    indented_note(ui, &t(key), false);
}

/// The inputs as `dir-a` draws them: a row each — "In 1", a 3-px lane in its groove, green
/// to −12 dB, amber to −3, red past, the held peak a hairline. // r39:el-topbar
fn input_lanes(ui: &mut Ui, levels: &[f32], hold: &[f32], s: &Style) {
    let k = s.k;
    let pos = |db: f32| ((db - MIN_DB) / -MIN_DB).clamp(0.0, 1.0);
    for (c, (l, h)) in levels.iter().zip(hold).enumerate() {
        ui.horizontal(|ui| {
            w::row_label(ui, "", LABEL_W, 18.0);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(260.0 * k, 18.0 * k), Sense::hover());
            let name = tf("topbar.audio.input_n", &[("n", &(c + 1))]);
            if resp.hovered() {
                crate::kit::hint::set_text(
                    ui.ctx(),
                    &tf("devices.inputs.meter", &[("ch", &(c + 1))]),
                    &format!("{h:.1} dB"),
                    crate::kit::hint::Caps::NONE,
                );
            }
            with_brush(ui.painter(), |b| {
                let lr = Rect::from_min_size(r.min, Vec2::new(54.0 * k, r.height()));
                let _ = text::paint(
                    b,
                    lr,
                    &Text::new(&name, Role::Label, s.t.text_dim).align(Align2::LEFT_CENTER),
                    s.tk(),
                );
                let lane = Rect::from_min_max(
                    Pos2::new(lr.right() + 4.0 * k, r.center().y - 1.5 * k),
                    Pos2::new(r.right(), r.center().y + 1.5 * k),
                );
                let lane = b.snap_rect(lane);
                b.rrect(lane, 1.5 * k, Fill::Solid(s.t.well));
                let x = |db: f32| lane.left() + lane.width() * pos(db);
                for (from, to, c) in [
                    (MIN_DB, -12.0, s.t.meter_low),
                    (-12.0, -3.0, s.t.meter_high),
                    (-3.0, 0.0, s.t.meter_clip),
                ] {
                    let end = l.min(to);
                    if end > from {
                        let seg = Rect::from_min_max(
                            Pos2::new(x(from), lane.top()),
                            Pos2::new(x(end), lane.bottom()),
                        );
                        b.rect(b.snap_rect(seg), Fill::Solid(c));
                    }
                }
                if *h > MIN_DB {
                    b.vline(
                        b.snap_mid(x(*h)),
                        lane.top() - 2.0 * k,
                        lane.bottom() + 2.0 * k,
                        b.px(),
                        s.t.text,
                    );
                }
            });
        });
    }
}
