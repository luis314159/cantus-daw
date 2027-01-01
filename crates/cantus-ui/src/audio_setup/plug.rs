//! Plug-and-play (round 20): interfaces noticed as they are connected and removed.
//!
//! The device watcher (`cantus_engine::hotplug`) lists the endpoints on its own thread
//! and sends a list only when it changed. Here a change becomes what a musician cares
//! about, by interface rather than by endpoint:
//!
//! - **the interface in use disappeared** → it is *lost*: the session stays open and
//!   editable (the engine's handle keeps accepting messages), a card says so and offers
//!   the computer's own audio meanwhile;
//! - **the lost interface came back** → it is opened again with its remembered settings,
//!   without asking (that is what anyone wants), and a card says so;
//! - **another interface appeared** → a card offers to switch to it.

use super::{interfaces, Notice};
use crate::app::CantusApp;
use crate::settings::{AudioSettings, Settings};
use cantus_engine::hotplug::{DeviceList, DeviceWatch};
use std::collections::BTreeSet;
use std::time::Duration;

/// How often the watcher lists the devices.
pub const INTERVAL: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct Plug {
    pub watch: Option<DeviceWatch>,
    /// The last list seen.
    pub last: Option<DeviceList>,
    /// The interface that disappeared while in use, until it returns or another is chosen.
    pub lost: Option<String>,
    /// It is back while a take is recorded on another device: opened when the take ends.
    pub returned: Option<String>,
    /// The watcher's latest list, held while a deliberate reopen settles.
    pub pending: Option<DeviceList>,
    /// Every interface listed since the device was opened, those that left too.
    pub seen: BTreeSet<String>,
    /// The watcher was started (it is not started again after being dropped by a test).
    started: bool,
}

impl Plug {
    /// Start watching the machine's devices, once.
    pub fn start(&mut self) {
        if !self.started {
            self.started = true;
            self.watch = Some(DeviceWatch::spawn(INTERVAL));
        }
    }

    /// Watch a scripted source instead (tests).
    pub fn watch_with(&mut self, w: DeviceWatch) {
        self.started = true;
        self.watch = Some(w);
    }

    /// The newest list, acted on or not yet.
    pub fn newest(&self) -> Option<&DeviceList> {
        self.pending.as_ref().or(self.last.as_ref())
    }

    /// A device is being opened: what leaves from now on may be it.
    pub fn opened(&mut self) {
        self.seen = self
            .newest()
            .map(keys)
            .unwrap_or_default()
            .into_iter()
            .collect();
    }

    /// Whether an interface left since the device was opened.
    pub fn any_left(&self) -> bool {
        let now = self.newest().map(keys).unwrap_or_default();
        self.seen
            .iter()
            .any(|k| !now.contains(k) && interfaces::kind_of(k) == interfaces::Kind::Interface)
    }
}

/// The interface an ASIO driver is for, by the name the system lists it with — plugged in
/// now, seen since the device was opened, or remembered. `None`: none was ever known (a
/// driver such as ASIO4ALL).
pub fn home(app: &CantusApp, driver: &str) -> Option<String> {
    let fits = |k: &str| k != driver && interfaces::asio_matches(driver, k);
    let a = &app.audio_setup;
    let scanned = |by: &dyn Fn(&interfaces::Interface) -> bool| {
        let all = &a.scan.as_ref()?.interfaces;
        let i = all.iter().find(|i| i.has_endpoints() && by(i))?;
        Some(i.key.clone())
    };
    let memory = &app.settings.audio_setup;
    scanned(&|i| i.asio.as_deref() == Some(driver))
        .or_else(|| scanned(&|i| fits(&i.key)))
        .or_else(|| keys(a.plug.newest()?).into_iter().find(|k| fits(k)))
        .or_else(|| a.plug.seen.iter().find(|k| fits(k)).cloned())
        .or_else(|| memory.last.clone().filter(|k| fits(k)))
        .or_else(|| memory.profiles.keys().find(|k| fits(k)).cloned())
}

/// The interface the ASIO driver `audio` names needs, when the system says it is not there:
/// loading that driver can take the program down, so it waits. `None` when it may be loaded —
/// also when there is no telling, for this is somebody's choice (a recovery is stricter,
/// `recover_run::plugged`).
pub fn missing(app: &CantusApp, audio: &AudioSettings) -> Option<String> {
    let driver = audio.device.as_deref();
    let driver = driver.filter(|_| super::recover::is_asio(audio.driver.as_deref()))?;
    let a = &app.audio_setup;
    // It plays through it this moment: it is there, whatever the lists say.
    let on = |d: &str, name: &str| super::recover::is_asio(Some(d)) && name == driver;
    let plays = match &a.demo {
        Some(d) => d.live && !d.device_state().is_silent() && on(&d.driver, &d.device),
        None => {
            let e = &app.engine;
            e.is_live() && !e.device_state().is_silent() && on(e.driver_name(), &e.device_name)
        }
    };
    if plays {
        return None;
    }
    let Some(key) = home(app, driver) else {
        // Lost by its driver's name, and whatever left has not come back.
        let lost = a.plug.lost.as_deref() == Some(driver) && a.plug.any_left();
        return lost.then(|| driver.to_string());
    };
    let listed = a.plug.newest().map(|l| keys(l).contains(&key));
    let scanned = || {
        let s = a.scan.as_ref()?;
        Some(s.interface(&key).is_some_and(|i| i.has_endpoints()))
    };
    (listed.or_else(scanned) == Some(false)).then_some(key)
}

/// The interface remembered for the ASIO driver the settings name, when `list` — everything
/// the system sees at start — does not hold it.
pub fn missing_at_start(settings: &Settings, list: &DeviceList) -> Option<String> {
    let a = &settings.audio;
    let driver = (a.device.as_deref()).filter(|_| super::recover::is_asio(a.driver.as_deref()))?;
    let fits = |k: &&String| k.as_str() != driver && interfaces::asio_matches(driver, k);
    if keys(list).iter().any(|k| fits(&k)) {
        return None;
    }
    let memory = &settings.audio_setup;
    let last = memory.last.as_ref().filter(fits);
    last.or_else(|| memory.profiles.keys().find(fits)).cloned()
}

/// The interface in use is gone: the session goes on, and it is waited for.
pub fn lose(app: &mut CantusApp, key: &str) {
    super::recover_run::end(app); // r50:desk — unplugged: it is waited for, not tried
    app.audio_setup.plug.lost = Some(key.to_string());
    app.audio_setup.notice(Notice::Lost(key.to_string()));
    app.set_error(crate::i18n::tf("devices.notice.lost", &[("name", &key)]));
}

/// The interfaces (by key) a device list holds.
pub fn keys(list: &DeviceList) -> Vec<String> {
    let mut v: Vec<String> = list
        .outputs
        .iter()
        .chain(&list.inputs)
        .map(|e| interfaces::adapter_of(e))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Poll the watcher and act on a change — but not while a deliberate reopen settles
/// (`AudioSetup::reopening`): an interface's endpoints can flicker while its driver is
/// closed and opened again, and that is not the interface leaving. The latest list waits
/// and is acted on once the moment has passed (round 21).
pub fn poll(app: &mut CantusApp) {
    if let Some(list) = app.audio_setup.plug.watch.as_ref().and_then(|w| w.poll()) {
        app.audio_setup.plug.pending = Some(list);
    }
    if app.audio_setup.reopening(std::time::Instant::now()) {
        return;
    }
    if let Some(list) = app.audio_setup.plug.pending.take() {
        devices_changed(app, list);
    }
    if app.audio_setup.plug.returned.is_some() && !app.is_recording() {
        bring_back(app);
    }
}

/// The take is over: the interface that came back meanwhile is opened, if it is still there
/// (a device chosen by hand ends the wait: `recover_run::end`).
fn bring_back(app: &mut CantusApp) {
    let p = &mut app.audio_setup.plug;
    let Some(key) = p.returned.take() else {
        return;
    };
    if p.newest().is_some_and(|l| keys(l).contains(&key)) {
        super::recover_run::returned(app, &key);
    }
}

/// Whether the device that plays could not open its input.
fn input_refused(app: &CantusApp) -> bool {
    match &app.audio_setup.demo {
        Some(d) => d.live && d.input_error.is_some(),
        None => app.engine.is_live() && app.engine.input_error().is_some(),
    }
}

/// The devices changed to `list`: lose, recover, or offer, as the module says.
pub fn devices_changed(app: &mut CantusApp, list: DeviceList) {
    let before = app.audio_setup.plug.last.replace(list.clone());
    let now_keys = keys(&list);
    app.audio_setup.plug.seen.extend(now_keys.iter().cloned());
    // The first list only sets the baseline — unless the interface remembered last is
    // missing from it, which is the same as losing it.
    let before_keys = before
        .as_ref()
        .map(keys)
        .unwrap_or_else(|| now_keys.clone());
    let current = super::current_key(app);
    super::recover_run::devices_changed(app); // r50:desk — a silent one may answer now
                                              // Rescan so the popover and the setup show what is there now.
    app.audio_setup.request_scan();

    if let Some(lost) = app.audio_setup.plug.lost.clone() {
        // Lost by its ASIO driver's name, when its own was never known.
        let back = |k: &&String| **k == lost || interfaces::asio_matches(&lost, k);
        let by_driver = app.settings.audio.device.as_deref() == Some(lost.as_str());
        if now_keys.contains(&lost) {
            super::recover_run::returned(app, &lost);
            return;
        } else if let Some(k) = now_keys.iter().find(back).filter(|_| by_driver) {
            super::recover_run::returned(app, k);
            return;
        }
    }
    // It came back output first and plays without its input: both, now that it is listed.
    let input = app.settings.audio.input_device.clone();
    let listed = |l: &DeviceList| match (&input, current.as_deref()) {
        (Some(i), _) => l.inputs.contains(i),
        // The system's default: any of its own will do.
        (None, Some(k)) => l.inputs.iter().any(|i| interfaces::adapter_of(i) == k),
        (None, None) => false,
    };
    if listed(&list) && before.as_ref().is_some_and(|b| !listed(b)) && input_refused(app) {
        if let Some(cur) = current
            .as_deref()
            .filter(|c| now_keys.iter().any(|k| k == c))
        {
            super::recover_run::returned(app, cur);
            return;
        }
    }
    if let Some(cur) = current.as_deref() {
        let wasapi_key = app
            .audio_setup
            .scan
            .as_ref()
            .and_then(|s| s.interface(cur))
            .is_none_or(|i| i.has_endpoints());
        // An ASIO-only driver has no endpoint to watch; only interfaces with endpoints
        // can be seen leaving.
        if wasapi_key && before_keys.iter().any(|k| k == cur) && !now_keys.iter().any(|k| k == cur)
        {
            lose(app, cur);
            return;
        }
    }
    for k in now_keys.iter().filter(|k| !before_keys.contains(k)) {
        if Some(k.as_str()) != current.as_deref()
            && interfaces::kind_of(k) != interfaces::Kind::Virtual
        {
            app.audio_setup.notice(Notice::Connected(k.clone()));
        }
    }
    // A card about an interface that left again is no longer true.
    app.audio_setup.notices.retain(|(n, _)| match n {
        Notice::Connected(k) => now_keys.contains(k),
        _ => true,
    });
}
