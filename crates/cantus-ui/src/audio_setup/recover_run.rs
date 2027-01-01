//! A recovery on the application (round 50, ADR 0192): once a frame it looks whether the
//! device stopped, saves the take being recorded **first**, closes the device, and does what
//! [`Recovery::step`] asks — until the device plays again or nothing is left to try.
//!
//! The song is never touched: the engine is replaced under it, as when a device is chosen,
//! and only by one that has already proved itself.

use super::interfaces::{self, Kind};
use super::recover::{is_asio, Check, Do, Facts, Heard, Opening, Phase, Plugged, Recovery, Why};
use super::recover_open::{Answer, DeviceOpener, Opener, Script, Trial};
use super::{current_key, live, plug, recover, recover_text, Notice};
use crate::app::CantusApp;
use crate::settings::AudioSettings;
use cantus_engine::{DeviceState, EngineHandle};
use std::time::{Duration, Instant};

/// A stream that says its device is gone while the system still lists it: after this long it
/// is one that stopped, not one that was unplugged.
const GONE_BUT_LISTED: Duration = Duration::from_secs(4);
/// How often the devices are listed again while an interface is looked for.
const LIST_AGAIN: Duration = Duration::from_secs(1);

/// What the application keeps about recoveries (`AudioSetup::recover`).
#[derive(Default)]
pub struct Runner {
    pub recovery: Option<Recovery>,
    /// Who opens devices (a test or a picture hands in its own; the machine's otherwise).
    pub opener: Option<Box<dyn Opener>>,
    /// The time, when a test tells it (shared, so that what opens devices can take its time).
    pub clock: Option<std::rc::Rc<std::cell::Cell<Instant>>>,
    trial: Option<Box<dyn Trial>>,
    /// When it last came back, and what had been opened until then.
    worked: Option<(Instant, Vec<Opening>)>,
    /// Since when the device says it is gone.
    lost_at: Option<Instant>,
    /// When the devices were last asked to be listed, while one is looked for.
    listed_at: Option<Instant>,
}

impl Runner {
    pub fn now(&self) -> Instant {
        self.clock.as_ref().map_or_else(Instant::now, |c| c.get())
    }

    /// The recovery under way while the device is closed (not once it is back).
    pub fn closed(&self) -> Option<&Recovery> {
        self.recovery.as_ref().filter(|r| r.is_closed())
    }

    /// When a frame is wanted, to go on with it: `None` when nothing is under way.
    pub fn wake(&self) -> Option<Duration> {
        let r = self.recovery.as_ref()?;
        let now = self.now();
        Some(match &r.phase {
            Phase::Finding { .. } | Phase::Trying { .. } | Phase::Checking { .. } => {
                Duration::from_millis(100)
            }
            Phase::Failed { asking: true, .. } => Duration::from_millis(250),
            Phase::Failed { .. } => r.wakes_at()?.saturating_duration_since(now),
            Phase::Back { at, .. } => (*at + recover::BACK_FOR).saturating_duration_since(now),
        })
    }
}

/// Whether the system sees interface `key` plugged in: the watcher's newest list and the
/// scan. `asio`: the ASIO driver it runs on, when it does — then both must say it is there,
/// for a driver is never loaded on a guess.
pub fn plugged(app: &CantusApp, key: &str, asio: Option<&str>) -> Plugged {
    let p = &app.audio_setup.plug;
    let listed = p.newest().map(|l| plug::keys(l).iter().any(|k| k == key));
    let scan = app.audio_setup.scan.as_ref();
    let scanned = scan.map(|s| s.interface(key).is_some_and(|i| i.has_endpoints()));
    let Some(driver) = asio else {
        return match (listed, scanned) {
            (Some(true), _) | (None, Some(true)) => Plugged::Yes,
            (Some(false), _) => Plugged::No,
            (None, _) => Plugged::Unknown,
        };
    };
    match (listed, scanned) {
        (Some(false), _) if p.seen.contains(key) => Plugged::No,
        (_, None) => Plugged::Unknown,
        (None | Some(true), Some(true)) => Plugged::Yes,
        // One list is behind the other.
        (Some(true), Some(false)) | (Some(false), Some(true)) => Plugged::Unknown,
        // No device of the system's matches the driver. A wrapper has none; neither has a
        // driver whose device goes by another name, and that one counts as running only
        // while nothing has left since it was opened.
        (_, Some(false)) => {
            let wrapper = interfaces::kind_of(driver) == Kind::Virtual;
            let nameless = listed.is_some() && !p.any_left();
            if plug::home(app, driver).is_none() && (wrapper || nameless) {
                Plugged::Bare
            } else {
                Plugged::No
            }
        }
    }
}

/// The interface through the driver it is not on, when it has one installed.
fn other_driver(app: &CantusApp, key: &str, on_asio: bool) -> Option<AudioSettings> {
    let scan = app.audio_setup.scan.as_ref()?;
    let i = scan.interface(key)?;
    let now = app.settings.audio.clone();
    if on_asio {
        let out = i.outputs.first()?;
        Some(AudioSettings {
            driver: None,
            device: Some(out.clone()),
            input_device: Some(i.inputs.first().cloned().unwrap_or_default()),
            ..now
        })
    } else {
        // Not the computer's own: its ASIO drivers rarely run both directions (round 19 saw
        // Realtek's stop).
        let name = i
            .asio
            .clone()
            .filter(|_| scan.has_driver("ASIO") && i.kind == Kind::Interface)?;
        Some(AudioSettings {
            driver: Some("ASIO".into()),
            device: Some(name),
            input_device: None,
            ..now
        })
    }
}

/// `f` with what the lists say now: which interface it is, whether it is plugged in, and its
/// other driver.
fn locate(app: &CantusApp, mut f: Facts) -> Facts {
    let on_asio = is_asio(Some(&f.driver));
    if let Some(k) = on_asio.then(|| plug::home(app, &f.device)).flatten() {
        f.key = k;
    }
    f.plugged = plugged(app, &f.key, on_asio.then_some(f.device.as_str()));
    if f.other.is_none() {
        f.other = other_driver(app, &f.key, on_asio);
    }
    f
}

/// What is known of the device that is open now.
fn facts(app: &mut CantusApp) -> Facts {
    let l = live(app, false);
    let key = current_key(app).unwrap_or_else(|| interfaces::adapter_of(&l.device));
    let f = Facts {
        opened: app.settings.audio.clone(),
        device: l.device.clone(),
        input: l.input.clone().filter(|_| l.input_error.is_none()),
        driver: l.driver.clone(),
        ran_buffer: l.block,
        ran_rate: l.rate.round() as u32,
        own_rate: l.own_rate,
        buffers: l.buffer_range,
        other: None,
        plugged: Plugged::Unknown,
        follow: false,
        key,
    };
    locate(app, f)
}

/// One that ran on ASIO is looked for before its driver is loaded again: there, it goes on;
/// gone, it is waited for like any interface that is unplugged. The take is already saved.
fn place(app: &mut CantusApp, now: Instant) {
    let Some(r) = app.audio_setup.recover.recovery.as_ref() else {
        return;
    };
    let never_known = r.is_failed() && !r.hidden && r.tried.is_empty();
    let late = never_known && r.facts.plugged == Plugged::Unknown;
    if !late && !matches!(r.phase, Phase::Finding { .. }) {
        return;
    }
    let why = r.why;
    let f = locate(app, r.facts.clone());
    match f.plugged {
        Plugged::Unknown if late => {}
        Plugged::Unknown => {
            // No list yet, or two that disagree (it left or came back this very second).
            let run = &mut app.audio_setup.recover;
            let due = |t: Instant| now.saturating_duration_since(t) >= LIST_AGAIN;
            if run.listed_at.is_none_or(due) {
                run.listed_at = Some(now);
                app.audio_setup.request_scan();
            }
        }
        Plugged::No => {
            log::warn!("audio recovery: {} is not plugged in", f.key);
            plug::lose(app, &f.key);
        }
        Plugged::Yes | Plugged::Bare if late => begin(app, f, why, &[], now),
        Plugged::Yes | Plugged::Bare => {
            if let Some(r) = app.audio_setup.recover.recovery.as_mut() {
                r.found(f, now);
            }
        }
    }
}

/// Once a frame.
pub fn tick(app: &mut CantusApp) {
    let now = app.audio_setup.recover.now();
    look(app, now);
    if let Some(Phase::Back { at, .. }) =
        app.audio_setup.recover.recovery.as_ref().map(|r| &r.phase)
    {
        if now.saturating_duration_since(*at) >= recover::BACK_FOR {
            app.audio_setup.recover.recovery = None;
        }
        return;
    }
    place(app, now);
    late_driver(app);
    // Closing one way and opening the next are two steps of one frame.
    for _ in 0..3 {
        let heard = hear(app);
        // An ASIO driver is opened on this thread and may take seconds: what it shows next is
        // measured from when it opened, not from before.
        let now = app.audio_setup.recover.now();
        let Some(r) = app.audio_setup.recover.recovery.as_mut() else {
            return;
        };
        let was = r.tried.len();
        let next = r.step(now, heard);
        if let Some(t) = r.tried.get(was) {
            log::warn!("audio recovery: {}", recover_text::tried_line(t));
        }
        match next {
            Some(d) => act(app, d, now),
            None => return,
        }
    }
}

/// Whether the device has stopped: being brought back, or about to be.
pub fn stopped(app: &CantusApp) -> bool {
    app.audio_setup.recover.closed().is_some()
        || matches!(
            match &app.audio_setup.demo {
                Some(d) => d.device_state(),
                None => app.engine.device_state(),
            },
            DeviceState::Stalled | DeviceState::RestartRequested
        )
}

/// Whether a recovery has to begin.
fn look(app: &mut CantusApp, now: Instant) {
    if app.audio_setup.recover.closed().is_some() {
        return;
    }
    let state = match &app.audio_setup.demo {
        Some(d) => d.device_state(),
        None => app.engine.device_state(),
    };
    let asio = is_asio(app.settings.audio.driver.as_deref());
    let there = app.audio_setup.plug.lost.as_ref().map(|k| {
        let device = app.settings.audio.device.as_deref().filter(|_| asio);
        plugged(app, k, device) == Plugged::Yes
    });
    // Silent because it was unplugged: it is waited for.
    if there == Some(false) && state != DeviceState::Lost {
        return;
    }
    let why = match state {
        DeviceState::Stalled => Why::Stopped,
        DeviceState::RestartRequested => Why::Reset,
        DeviceState::Lost => {
            // Its stream says it is gone. Unplugged, the watcher's list says so too and the
            // interface is waited for (`plug`); still listed, it stopped like any other.
            let since = *app.audio_setup.recover.lost_at.get_or_insert(now);
            if there != Some(true) || now.saturating_duration_since(since) < GONE_BUT_LISTED {
                return;
            }
            Why::Stopped
        }
        _ => {
            app.audio_setup.recover.lost_at = None;
            return;
        }
    };
    app.audio_setup.recover.lost_at = None;
    // It stopped again soon after coming back: on down the list. A driver that asks to be
    // restarted has not stopped: it is opened as it was, as often as it asks.
    let before = match app.audio_setup.recover.worked.take() {
        Some((at, v))
            if why != Why::Reset && now.saturating_duration_since(at) < recover::SAME_EPISODE =>
        {
            v
        }
        _ => Vec::new(),
    };
    let f = facts(app);
    begin(app, f, why, &before, now);
}

/// Begin: the take first, then the tries.
fn begin(app: &mut CantusApp, mut f: Facts, why: Why, before: &[Opening], now: Instant) {
    log::warn!(
        "audio recovery: {} {why:?} ({} · {} Hz · {} frames · plugged in: {:?})",
        f.key,
        f.driver,
        f.ran_rate,
        f.ran_buffer,
        f.plugged
    );
    f.follow = why == Why::Reset;
    let mut saved = false;
    // What was played since the last frame is part of the take.
    app.poll_recording();
    if app.is_recording() {
        let was = app.bus.revision();
        app.stop_recording();
        saved = app.bus.revision() != was;
    }
    if app.audio_setup.scan.is_none() {
        app.audio_setup.request_scan();
    }
    let waited = app.audio_setup.recover.recovery.take();
    let mut r = Recovery::new(f, why, before, now);
    r.take_saved = saved || waited.as_ref().is_some_and(|w| w.take_saved);
    // One the user put away answers without coming back to the front.
    r.hidden = why == Why::Answered && waited.is_some_and(|w| w.hidden);
    app.audio_setup.plug.lost = None;
    app.audio_setup
        .notices
        .retain(|(n, _)| !matches!(n, Notice::Lost(_)));
    app.audio_setup.tone = None;
    app.audio_setup.recover.recovery = Some(r);
}

/// The scan came while it was trying: the other driver is one more way.
fn late_driver(app: &mut CantusApp) {
    let Some(r) = app.audio_setup.recover.recovery.as_ref() else {
        return;
    };
    if r.facts.other.is_some() || !matches!(r.phase, Phase::Trying { .. }) {
        return;
    }
    let f = locate(app, r.facts.clone());
    if let Some(r) = app.audio_setup.recover.recovery.as_mut() {
        r.facts.plugged = f.plugged;
        if let Some(o) = f.other {
            r.add_other(o);
        }
    }
}

fn hear(app: &mut CantusApp) -> Heard {
    let run = &mut app.audio_setup.recover;
    if let Some(a) = run.opener.as_mut().and_then(|o| o.poll()) {
        return match a {
            Answer::Opened(t) => {
                run.trial = Some(t);
                Heard::Opened
            }
            Answer::Refused(e) => match run.recovery.as_ref().map(|r| &r.phase) {
                Some(Phase::Trying { .. }) | None => Heard::Refused(e),
                _ => Heard::Checked(Check::Refused(e)),
            },
            Answer::Checked(c) => Heard::Checked(c),
        };
    }
    match run.trial.as_mut() {
        Some(t) => Heard::Seen(t.seen()),
        None => Heard::Nothing,
    }
}

/// What is open — the way being tried, or the engine that stopped — taken out to be closed.
fn take_open(app: &mut CantusApp) -> Option<EngineHandle> {
    if let Some(t) = app.audio_setup.recover.trial.take() {
        return t.engine();
    }
    if app.audio_setup.demo.is_some() || app.engine.device_state() == DeviceState::Off {
        return None;
    }
    Some(app.close_engine())
}

fn opener(app: &mut CantusApp) -> &mut Box<dyn Opener> {
    let offline = app.audio_setup.offline;
    app.audio_setup.recover.opener.get_or_insert_with(|| {
        if offline {
            Box::new(Script::default())
        } else {
            Box::new(DeviceOpener::default())
        }
    })
}

fn act(app: &mut CantusApp, d: Do, now: Instant) {
    match d {
        Do::Open(i) => {
            let Some(r) = app.audio_setup.recover.recovery.as_ref() else {
                return;
            };
            let Some(way) = r.ways.get(i).cloned() else {
                return;
            };
            // Its driver is loaded only if the system still lists it at that moment.
            let key = match r.facts.plugged {
                Plugged::Bare => String::new(),
                _ => r.facts.key.clone(),
            };
            // Its endpoints may come and go while its driver opens: no news of an unplug.
            app.audio_setup.reopened = Some(Instant::now());
            if app.audio_setup.offline {
                app.audio_setup.applied.push(way.open.clone());
            }
            let old = take_open(app);
            opener(app).open(old, &way.open, &key);
        }
        Do::Check => {
            let device = app
                .audio_setup
                .recover
                .recovery
                .as_ref()
                .and_then(|r| r.plain_device())
                .map(str::to_string);
            let old = take_open(app);
            if let Some(d) = device {
                opener(app).check(old, &d);
            }
        }
        Do::Keep(i) => keep(app, i, now),
        Do::StartOver => {
            if let Some(r) = app.audio_setup.recover.recovery.as_ref() {
                let f = locate(app, r.facts.clone());
                begin(app, f, Why::Answered, &[], now);
            }
        }
    }
}

/// Way `i` works: its engine is the program's, and the interface's profile keeps how.
fn keep(app: &mut CantusApp, i: usize, now: Instant) {
    let run = &mut app.audio_setup.recover;
    let Some(r) = run.recovery.as_ref() else {
        return;
    };
    let Some(way) = r.ways.get(i).cloned() else {
        return;
    };
    run.worked = Some((now, r.openings()));
    let engine = run.trial.take().and_then(|t| t.engine());
    // The system's default was opened: the interface that plays may be another one now.
    if way.open.device.is_none() {
        let name = match (&engine, &app.audio_setup.demo) {
            (Some(e), _) => e.device_name.clone(),
            (None, Some(d)) => d.device.clone(),
            (None, None) => String::new(),
        };
        now_on(app, &way.keep, name);
    }
    let Some(r) = app.audio_setup.recover.recovery.as_ref() else {
        return;
    };
    let key = r.facts.key.clone();
    let words = recover_text::back(r, i);
    app.settings.audio = way.keep.clone();
    if !key.is_empty() {
        app.settings.audio_setup.remember(&key, &way.keep);
    }
    app.audio_setup.dropouts.reset();
    match engine {
        Some(e) => {
            // Nothing can have begun to record on the engine that stands in; if it did, it
            // ends with it.
            app.stop_recording();
            // The playhead stays where it was.
            let at = app.engine.position();
            app.adopt_engine(e);
            app.engine.seek(at);
        }
        None => super::demo::came_back(app, &way.open),
    }
    app.store_settings();
    app.set_status(words);
}

/// The recovery is of the device called `name`, which the system chose.
fn now_on(app: &mut CantusApp, keep: &AudioSettings, name: String) {
    let listed = (app.audio_setup.scan.as_ref())
        .and_then(|s| interfaces::current(&s.interfaces, keep, &name))
        .filter(|i| i.has_endpoints())
        .map(|i| i.key.clone());
    if let Some(r) = app.audio_setup.recover.recovery.as_mut() {
        if !name.is_empty() && name != r.facts.device {
            r.facts.key = listed.unwrap_or_else(|| interfaces::adapter_of(&name));
            r.facts.device = name;
        }
    }
}

/// The device is changed by hand, or it was unplugged: nothing more is tried.
pub fn end(app: &mut CantusApp) {
    app.audio_setup.plug.returned = None;
    let run = &mut app.audio_setup.recover;
    run.worked = None;
    run.lost_at = None;
    let was = run.closed().is_some();
    run.recovery = None;
    let old = run.trial.take().and_then(|t| t.engine());
    if let Some(o) = run.opener.as_mut().filter(|_| was) {
        o.abandon(old);
    }
}

/// The user said stop.
pub fn cancel(app: &mut CantusApp) {
    let run = &mut app.audio_setup.recover;
    let now = run.now();
    let old = run.trial.take().and_then(|t| t.engine());
    if let Some(o) = run.opener.as_mut() {
        o.abandon(old);
    }
    if let Some(r) = run.recovery.as_mut() {
        r.cancel(now);
        log::info!("audio recovery: stopped by the user");
    }
}

/// The card's ✕: while it tries, stop; once it failed, put the card away (it listens on).
pub fn dismiss(app: &mut CantusApp) {
    match app.audio_setup.recover.recovery.as_mut() {
        Some(r) if r.is_trying() => cancel(app),
        Some(r) if r.is_failed() => r.hidden = true,
        Some(_) => app.audio_setup.recover.recovery = None,
        None => {}
    }
}

/// What is known of `key`, which is not open: how it was last set up. `None` while the system
/// lists no output of it (its inputs may come first).
fn remembered(app: &CantusApp, key: &str) -> Option<Facts> {
    let memory = &app.settings.audio_setup;
    let opened = memory
        .recall(key)
        .cloned()
        .unwrap_or_else(|| app.settings.audio.clone());
    let of_key = |list: &[String]| {
        let mut l = list.iter();
        l.find(|o| interfaces::adapter_of(o) == key).cloned()
    };
    let asio = is_asio(opened.driver.as_deref());
    let device = match &opened.device {
        Some(d) => d.clone(),
        None if asio => key.to_string(),
        None => of_key(&app.audio_setup.plug.newest()?.outputs)?,
    };
    let ran = app.engine.driver_name();
    let driver = match &opened.driver {
        Some(d) => d.clone(),
        None if ran != "none" && !is_asio(Some(ran)) => ran.to_string(),
        None => (cantus_engine::devices::drivers().into_iter())
            .find(|d| d.is_default)
            .map_or_else(String::new, |d| d.name),
    };
    let f = Facts {
        key: key.to_string(),
        input: opened.input_device.clone().filter(|i| !i.is_empty()),
        ran_buffer: opened.buffer_frames.unwrap_or(0),
        ran_rate: (opened.sample_rate).unwrap_or(app.engine.sample_rate.round() as u32),
        device,
        driver,
        opened,
        ..Default::default()
    };
    Some(locate(app, f))
}

/// The interface that was waited for is listed again: opened as it was, off this thread, and
/// asked again until it answers — right after being plugged in it may refuse for a while.
/// A take being recorded on another device meanwhile is never cut: it waits for its end.
pub fn returned(app: &mut CantusApp, key: &str) {
    let state = match &app.audio_setup.demo {
        Some(d) => d.device_state(),
        None => app.engine.device_state(),
    };
    let plays = matches!(state, DeviceState::Running | DeviceState::Starting);
    if app.is_recording() && plays {
        app.audio_setup.plug.returned = Some(key.to_string());
        return;
    }
    let Some(f) = remembered(app, key) else {
        return; // still waited for: its output is not listed yet
    };
    end(app);
    let now = app.audio_setup.recover.now();
    begin(app, f, Why::Returned, &[], now);
    // The status line said it was disconnected.
    app.set_status(crate::i18n::tf("audio_recover.returned", &[("name", &key)]));
}

/// *Restart audio* with nothing open: the device the settings name, every way, and listened
/// to after that. `false` when none is known.
pub fn reopen(app: &mut CantusApp) -> bool {
    let open = match &app.audio_setup.demo {
        Some(d) => d.live,
        None => app.engine.is_live(),
    };
    let known = || {
        let key = current_key(app)?;
        let list = app.audio_setup.plug.newest()?;
        plug::keys(list).contains(&key).then_some(key)
    };
    let Some(f) = (!open)
        .then(known)
        .flatten()
        .and_then(|k| remembered(app, &k))
    else {
        return false;
    };
    let now = app.audio_setup.recover.now();
    begin(app, f, Why::Asked, &[], now);
    true
}

/// *Try again*: every way, from the first.
pub fn try_again(app: &mut CantusApp) {
    let now = app.audio_setup.recover.now();
    let f = match app.audio_setup.recover.closed() {
        Some(r) => {
            let f = r.facts.clone();
            locate(app, f)
        }
        None => facts(app),
    };
    let old = app
        .audio_setup
        .recover
        .trial
        .take()
        .and_then(|t| t.engine());
    if let Some(o) = app.audio_setup.recover.opener.as_mut() {
        o.abandon(old);
    }
    app.audio_setup.recover.worked = None;
    begin(app, f, Why::Asked, &[], now);
}

/// The devices changed: a silent one may answer now.
pub fn devices_changed(app: &mut CantusApp) {
    let run = &mut app.audio_setup.recover;
    let now = run.now();
    if let Some(r) = run.recovery.as_mut() {
        r.listen_now(now);
    }
}

/// Where the sound can go meanwhile: the computer's own audio, else any other device with an
/// output — never the interface that stopped, which the system may call its default.
pub fn speakers(app: &CantusApp) -> Option<interfaces::Interface> {
    let stopped = app
        .audio_setup
        .recover
        .closed()
        .map(|r| r.facts.key.clone())?;
    let scan = app.audio_setup.scan.as_ref()?;
    let rank = |k: Kind| match k {
        Kind::BuiltIn => 0,
        Kind::Headphones => 1,
        Kind::Display => 2,
        Kind::Interface => 3,
        Kind::Virtual => 4,
    };
    scan.interfaces
        .iter()
        .filter(|i| i.key != stopped && !i.outputs.is_empty())
        .min_by_key(|i| rank(i.kind))
        .cloned()
}

/// *Use the speakers*: by hand, so the recovery ends.
pub fn use_speakers(app: &mut CantusApp) {
    let Some(i) = speakers(app) else {
        return;
    };
    // Through the system's driver, as it was last set up there: the point is to be heard now.
    let audio = app
        .settings
        .audio_setup
        .recall(&i.key)
        .filter(|a| !is_asio(a.driver.as_deref()) && a.device.is_some())
        .cloned()
        .unwrap_or_else(|| interfaces::suggest(&i, false));
    super::apply(app, audio);
    app.set_status(crate::i18n::tf("devices.switched", &[("name", &i.key)]));
}
