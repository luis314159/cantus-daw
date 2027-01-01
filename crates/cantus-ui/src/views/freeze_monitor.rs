//! Low-latency monitoring on screen (round 29, ADR 0064 §4): its switch and its limit where
//! a recording musician looks — the record button's popover and the audio chip's — with
//! the inserts it bypasses named ("Monitoring without: Aequalis, Culmen"), and the round
//! trip of what is monitored on the chip.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::Src;
use cantus_core::{EffectId, StripId};
use cantus_engine::InsertSet;
use egui::Ui;

/// The limits offered, ms: Tonus (2.7 ms) stays at every one of them.
pub const LIMITS: [f32; 4] = [3.0, 5.0, 10.0, 20.0];

/// Switch it on or off: the setting, the engine, the status line.
pub fn set(app: &mut CantusApp, on: bool) {
    app.settings.low_latency = on;
    app.store_settings();
    crate::freeze::apply_low_latency(app);
    app.set_status(t(if on {
        "freeze.ll.now_on"
    } else {
        "freeze.ll.now_off"
    }));
}

/// The limit chosen, ms.
fn set_limit(app: &mut CantusApp, ms: f32) {
    app.settings.low_latency_ms = ms;
    app.store_settings();
    crate::freeze::apply_low_latency(app);
}

/// The names a line gives before "and 3 more"; its tip gives them all.
const NAMES_SHOWN: usize = 8;

/// The inserts of `strip` (or the master) low-latency monitoring bypasses now, by their places
/// in its chain.
fn off_of(app: &CantusApp, strip: StripId) -> InsertSet {
    let m = app.engine.meters();
    if strip.is_master() {
        return m.master_ll_off;
    }
    app.project()
        .strip_index(strip)
        .and_then(|i| m.strip_ll_off.get(i).copied())
        .unwrap_or_default()
}

/// Whether low-latency monitoring bypasses the insert `effect` of `strip` now.
pub fn turned_off(app: &CantusApp, strip: StripId, effect: EffectId) -> bool {
    let off = off_of(app, strip);
    app.project()
        .effects_of(strip)
        .and_then(|chain| chain.iter().position(|e| e.id == effect))
        .is_some_and(|place| off.has(place))
}

/// The name of every insert low-latency monitoring bypasses now: its plug-in's or its kind's,
/// the strips' in their order and then the master's.
pub fn bypassed_names(app: &CantusApp) -> Vec<String> {
    if app.engine.stats().low_latency.off_count == 0 {
        return Vec::new();
    }
    let p = app.project();
    let hosts = p.strips.iter().map(|s| (s.id, &s.effects));
    hosts
        .chain([(StripId::MASTER, &p.master.effects)])
        .flat_map(|(strip, chain)| {
            let off = off_of(app, strip);
            chain
                .iter()
                .enumerate()
                .filter(move |(place, _)| off.has(*place))
        })
        .map(|(_, slot)| match slot.spec.external.as_deref() {
            Some(p) => p.name.clone(),
            None => t(slot.spec.kind.name_key()),
        })
        .collect()
}

/// "Aequalis, Culmen": the inserts low-latency monitoring bypasses now (empty: none), on one
/// line — "and 3 more" past the first eight.
pub fn bypassed(app: &CantusApp) -> String {
    let all = bypassed_names(app);
    let names = all[..all.len().min(NAMES_SHOWN)].join(", ");
    let more = all.len().saturating_sub(NAMES_SHOWN);
    if more > 0 {
        tf("freeze.ll.more", &[("names", &names), ("n", &more)])
    } else {
        names
    }
}

/// The round trip of what is monitored, ms — the driver's, the input's wait and the
/// monitored chain's — while the mode is on and something is monitored.
pub fn monitored_ms(app: &CantusApp) -> Option<f64> {
    let stats = app.engine.stats();
    monitored_figure(
        app.engine.device_latency(),
        stats.input_queue,
        &stats.low_latency,
        app.engine.sample_rate,
    )
}

/// The figure [`monitored_ms`] shows: the slowest of what is monitored — an audio input
/// waits on the driver's input, the input ring and its own way; notes played into an armed
/// instrument go out only, on theirs (review 2, 3: one way for both put the input's wait on
/// a note's path).
pub fn monitored_figure(
    device: cantus_engine::DeviceLatency,
    input_queue: f64,
    ll: &cantus_engine::LowLatency,
    rate: f64,
) -> Option<f64> {
    if !ll.on || !ll.monitoring || rate <= 0.0 {
        return None;
    }
    let audio = ll
        .audio
        .then(|| device.round_trip() as f64 + input_queue.max(0.0) + ll.monitored_samples as f64);
    let notes = ll
        .notes
        .then_some(device.output as f64 + ll.monitored_note_samples as f64);
    let way = match (audio, notes) {
        (Some(a), Some(n)) => a.max(n),
        (Some(a), None) => a,
        (None, Some(n)) => n,
        (None, None) => device.output as f64,
    };
    Some(way * 1000.0 / rate)
}

/// The rows of the record button's popover and of the audio chip's: the switch, the limit,
/// and what it bypasses.
pub fn popover_rows(app: &mut CantusApp, ui: &mut Ui, control_w: f32) {
    let s = crate::kit::Style::current();
    // The value column: what is left beside the labels (92 at 100 %), never past the edge.
    let control_w = control_w.min((ui.available_width() / s.k - 92.0 - 10.0).max(120.0));
    super::record_options::band_row_wide(ui, "freeze.ll.band", &s);
    ui.horizontal(|ui| {
        super::record_options::label(ui, "freeze.ll.row", &s);
        let mut on = app.settings.low_latency;
        let key = app
            .keymap
            .bindings_for(crate::keymap::Action::ToggleLowLatency)
            .first()
            .map(|b| b.display())
            .unwrap_or_default();
        let name = tf("freeze.ll.tip", &[("key", &key)]);
        if crate::kit::widgets::led_button(ui, &mut on, Src::Key("freeze.ll.on"), &name, 90.0)
            .changed()
        {
            set(app, on);
        }
    });
    ui.horizontal(|ui| {
        super::record_options::label(ui, "freeze.ll.limit", &s);
        let mut i = LIMITS
            .iter()
            .position(|l| (l - app.settings.low_latency_ms).abs() < 0.01)
            .unwrap_or(0);
        let words: Vec<String> = LIMITS
            .iter()
            .map(|l| tf("freeze.ll.ms", &[("ms", &l)]))
            .collect();
        let labels: Vec<Src<'_>> = words.iter().map(|w| Src::Str(w)).collect();
        if crate::kit::widgets::segmented(ui, &mut i, &labels, &t("freeze.ll.limit_tip"), control_w)
            .changed()
        {
            set_limit(app, LIMITS[i]);
        }
    });
    // On, or forced on by the recording mode (ADR 0092): said, and what it leaves out named.
    let forced = crate::record_mode::forced_limit(app).is_some(); // r36:record
    if forced {
        ui.horizontal(|ui| {
            super::record_options::label(ui, "freeze.ll.now", &s);
            let w = t("record.ll.forced");
            let _ = crate::kit::widgets::readout(ui, &w, false, &w, control_w);
        }); // r36:record
    }
    if app.settings.low_latency || forced {
        let off = bypassed(app);
        let text = if off.is_empty() {
            t("freeze.ll.none_off")
        } else {
            tf("freeze.ll.without", &[("names", &off)])
        };
        // The line gives the first names; its tip, every one.
        let tip = match bypassed_names(app).join(", ") {
            all if all.is_empty() => text.clone(),
            all => tf("freeze.ll.without", &[("names", &all)]),
        };
        ui.horizontal(|ui| {
            super::record_options::label(ui, "freeze.ll.now", &s);
            let _ = crate::kit::widgets::readout(ui, &text, false, &tip, control_w);
        });
        if let Some(ms) = monitored_ms(app) {
            let rt = tf("freeze.ll.round_trip", &[("ms", &format!("{ms:.1}"))]);
            ui.horizontal(|ui| {
                super::record_options::label(ui, "freeze.ll.heard", &s);
                let _ = crate::kit::widgets::readout(ui, &rt, true, &rt, control_w);
            });
        }
    }
    super::record_bar::popover_rows(app, ui, control_w); // r36:record — ADR 0092
}
