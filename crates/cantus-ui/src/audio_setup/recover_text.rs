//! What a recovery says (round 50, ADR 0192): the card's words, the steps that apply to this
//! device on this system, and the report to copy.
//!
//! Nothing is said that was not seen. "Windows gets no sound from it either" only when a
//! plain stream of Windows' own was opened and never called back; a step only when it can
//! help this device; ASIO only where the interface has a driver of it that was not tried.

use super::drivers;
use super::interfaces::{self, Kind};
use super::problems::{is_busy, khz, Fix, Problem};
use super::recover::{is_asio, Check, Outcome, Phase, Plugged, Recovery, Tried, Way, Why};
use super::{plug, Scan};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::settings::AudioSettings;
use cantus_engine::device_check::system_layer;
use std::fmt::Write as _;

/// A step to take: what, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub what: String,
    pub how: String,
}

/// A driver's name as its users know it.
fn driver_word(d: &str) -> String {
    if is_asio(Some(d)) {
        "ASIO".into()
    } else {
        d.to_string()
    }
}

/// The card's title.
pub fn title(r: &Recovery) -> String {
    let name = &r.facts.key;
    match &r.phase {
        Phase::Finding { .. } | Phase::Trying { .. } | Phase::Checking { .. } => {
            let key = match r.why {
                Why::Stopped => "audio_recover.stopped",
                Why::Reset => "audio_recover.reset",
                Why::Asked => "audio_recover.asked",
                Why::Answered => "audio_recover.answered",
                Why::Returned => "audio_recover.returned",
            };
            tf(key, &[("name", name)])
        }
        Phase::Back { i, .. } => back(r, *i),
        Phase::Failed { check, .. } => {
            let key = match check {
                Check::Refused(_) if settling(r) => "audio_recover.not_ready",
                Check::Silent => "audio_recover.silent",
                Check::Plays => "audio_recover.plays",
                Check::Refused(_) => "audio_recover.refused",
                Check::NotDone => "audio_recover.unknown",
            };
            tf(key, &[("name", name), ("layer", &system_layer())])
        }
    }
}

/// Just plugged in and still refusing: the system has not finished with it.
fn settling(r: &Recovery) -> bool {
    r.why == Why::Returned && r.is_listening()
}

/// "{name} is back, with a buffer of 512": by way `i`.
pub fn back(r: &Recovery, i: usize) -> String {
    let name = &r.facts.key;
    match r.ways.get(i).map(|w| &w.way) {
        Some(Way::Buffer(n)) => tf("audio_recover.back.buffer", &[("name", name), ("n", n)]),
        Some(Way::Rate(hz)) => tf(
            "audio_recover.back.rate",
            &[("name", name), ("rate", &khz(*hz))],
        ),
        Some(Way::Driver(d)) => tf(
            "audio_recover.back.driver",
            &[("name", name), ("driver", &driver_word(d))],
        ),
        Some(Way::Again) | None => tf("audio_recover.back", &[("name", name)]),
    }
}

/// The line under the title.
pub fn body(r: &Recovery) -> String {
    match &r.phase {
        Phase::Finding { .. } => t("audio_recover.finding"),
        Phase::Trying { i, .. } => {
            let how = match r.ways.get(*i).map(|w| &w.way) {
                Some(Way::Buffer(n)) => tf("audio_recover.how.buffer", &[("n", n)]),
                Some(Way::Rate(hz)) => tf("audio_recover.how.rate", &[("rate", &khz(*hz))]),
                Some(Way::Driver(d)) => {
                    tf("audio_recover.how.driver", &[("driver", &driver_word(d))])
                }
                Some(Way::Again) | None => String::new(),
            };
            let what = if how.is_empty() {
                t("audio_recover.again")
            } else {
                tf("audio_recover.another", &[("how", &how)])
            };
            // One way only: no count to give.
            if r.ways.len() == 1 {
                return what;
            }
            tf(
                "audio_recover.step",
                &[("what", &what), ("i", &(i + 1)), ("n", &r.ways.len())],
            )
        }
        Phase::Checking { .. } => tf("audio_recover.checking", &[("layer", &system_layer())]),
        Phase::Back { i, .. } => match r.ways.get(*i).map(|w| &w.way) {
            Some(Way::Again) | None => t("audio_recover.as_before"),
            _ => t("audio_recover.remember"),
        },
        Phase::Failed { check, .. } => match check {
            Check::Silent if interfaces::kind_of(&r.facts.key) == Kind::Interface => {
                t("audio_recover.silent.body")
            }
            Check::Silent => t("audio_recover.silent.body_inside"),
            Check::Plays => tf("audio_recover.plays.body", &[("layer", &system_layer())]),
            Check::Refused(_) if settling(r) => t("audio_recover.not_ready.body"),
            Check::Refused(_) => tf("audio_recover.refused.body", &[("layer", &system_layer())]),
            // Its driver was not even loaded: whether it is there was never known.
            Check::NotDone if r.tried.is_empty() => t("audio_recover.unfound.body"),
            Check::NotDone => t("audio_recover.unknown.body"),
        },
    }
}

/// The line about the song, while it tries.
pub fn song(r: &Recovery) -> String {
    if r.take_saved {
        t("audio_recover.take_saved")
    } else {
        t("audio_recover.song_open")
    }
}

/// The popover's problems with the recovery's words in the place of "it stopped": the same
/// as the card's, and no key to press while it tries.
pub fn in_place(app: &CantusApp, found: Vec<(Problem, Vec<Fix>)>) -> Vec<(Problem, Vec<Fix>)> {
    let Some(r) = app.audio_setup.recover.closed() else {
        return found;
    };
    let fixes = if r.is_failed() {
        let mut v = vec![Fix::RestartAudio];
        if super::recover_run::speakers(app).is_some() {
            v.push(Fix::UseDefault);
        }
        v
    } else {
        Vec::new()
    };
    let text = format!("{}. {}", title(r), body(r));
    let rest = found
        .into_iter()
        .filter(|(p, _)| !matches!(p, Problem::Stalled { .. } | Problem::Reset { .. }));
    std::iter::once((Problem::Recovering { text }, fixes))
        .chain(rest)
        .collect()
}

/// What the user can do, the likeliest cure first: only what applies to this device.
pub fn steps(r: &Recovery, scan: Option<&Scan>) -> Vec<Step> {
    let Phase::Failed { check, .. } = &r.phase else {
        return Vec::new();
    };
    let step = |key: &str, args: &[(&str, &dyn std::fmt::Display)]| Step {
        what: t(key),
        how: tf(&format!("{key}.how"), args),
    };
    let mut v = Vec::new();
    let busy = matches!(check, Check::Refused(e) if is_busy(e))
        || r.tried
            .iter()
            .any(|x| matches!(&x.outcome, Outcome::Refused(e) if is_busy(e)));
    if busy {
        v.push(step("audio_recover.do.busy", &[]));
    }
    // The system plays through it: its cable is fine.
    let plays = *check == Check::Plays;
    match interfaces::kind_of(&r.facts.key) {
        Kind::Interface => {
            if !plays {
                v.push(step("audio_recover.do.cable", &[]));
            }
            v.push(step("audio_recover.do.power", &[]));
        }
        Kind::Headphones => v.push(step("audio_recover.do.headphones", &[])),
        Kind::Display => v.push(step("audio_recover.do.screen", &[])),
        Kind::BuiltIn => v.push(step("audio_recover.do.computer", &[])),
        Kind::Virtual => v.push(step("audio_recover.do.program", &[])),
    }
    if !cfg!(windows) {
        return v;
    }
    // Its own ASIO driver, installed and not tried.
    let asio = scan
        .and_then(|s| s.interface(&r.facts.key))
        .and_then(|i| i.asio.clone())
        .filter(|_| scan.is_some_and(|s| s.has_driver("ASIO")));
    let tried = r
        .tried
        .iter()
        .any(|x| is_asio(x.open.driver.as_deref()) && !matches!(x.outcome, Outcome::Refused(_)));
    match asio.filter(|_| !tried) {
        Some(d) => v.push(step("audio_recover.do.asio", &[("driver", &d)])),
        None => {
            if let (_, Some(maker)) = drivers::makers_for(&[r.facts.key.as_str()]) {
                let maker = maker.split(" (").next().unwrap_or(maker);
                v.push(step("audio_recover.do.driver", &[("maker", &maker)]));
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------------------
// The report. In English whatever the interface speaks: it is for whoever helps.

fn opened_line(a: &AudioSettings) -> String {
    let or = |x: Option<u32>, unit: &str| {
        x.map_or_else(|| format!("its own {unit}"), |n| format!("{n} {unit}"))
    };
    format!(
        "{} · {} · {}",
        a.driver.as_deref().unwrap_or("the system's driver"),
        or(a.sample_rate, "Hz"),
        or(a.buffer_frames, "frames")
    )
}

/// One way tried, as the log and the report say it.
pub fn tried_line(x: &Tried) -> String {
    let way = match &x.way {
        Way::Again => "as it was",
        Way::Buffer(_) => "a longer buffer",
        Way::Rate(_) => "its own rate",
        Way::Driver(_) => "its other driver",
    };
    let outcome = match &x.outcome {
        Outcome::Worked => "it plays".to_string(),
        Outcome::Silent => "it opened and never called back".into(),
        Outcome::Unsteady => "it called back and stopped again".into(),
        Outcome::Gone => "it opened and its stream said the device is gone".into(),
        Outcome::Refused(e) => format!("it did not open: {e}"),
        Outcome::NeverOpened => "opening it never ended".into(),
        Outcome::Cancelled => "stopped by the user".into(),
    };
    format!(
        "{way} ({}): {outcome} ({:.1} s)",
        opened_line(&x.open),
        x.took.as_secs_f64()
    )
}

/// What of this computer must not be in a report: the user's name and folders, and names
/// the user gave to devices.
#[derive(Clone, Debug, Default)]
pub struct Private {
    /// Said and what is written instead, longest first.
    pub instead: Vec<(String, String)>,
}

impl Private {
    /// This machine's: the account's name and its folder, and the jacks' names of `r` (the
    /// part before the parentheses is the user's to change in Windows' settings).
    pub fn of(r: &Recovery) -> Private {
        let mut v: Vec<(String, String)> = Vec::new();
        let safe = safe_name(&r.facts.key);
        let jacks = r
            .ways
            .iter()
            .flat_map(|w| [w.open.device.clone(), w.open.input_device.clone()])
            .chain([Some(r.facts.device.clone()), r.facts.input.clone()]);
        for j in jacks.flatten().filter(|j| !j.is_empty()) {
            // An ASIO driver's name is its maker's.
            let by = interfaces::adapter_of(&j);
            let by = if by == r.facts.key {
                safe.clone()
            } else {
                safe_name(&by)
            };
            v.push((j, by));
        }
        v.push((r.facts.key.clone(), safe));
        for k in ["USERPROFILE", "HOME"] {
            if let Ok(h) = std::env::var(k) {
                v.push((h, "(a folder)".into()));
            }
        }
        for k in ["USERNAME", "USER", "LOGNAME"] {
            if let Ok(u) = std::env::var(k) {
                v.push((u, "(a user)".into()));
            }
        }
        v.retain(|(a, b)| a.chars().count() > 2 && a != b);
        v.sort_by_key(|(a, _)| std::cmp::Reverse(a.len()));
        v.dedup_by(|a, b| a.0 == b.0);
        Private { instead: v }
    }

    /// `line` without any of it, and without any path.
    pub fn clean(&self, line: &str) -> String {
        let mut s = line.to_string();
        for (a, b) in &self.instead {
            s = replace_any_case(&s, a, b);
        }
        without_paths(&s)
    }
}

/// An interface's name as its maker wrote it; headphones carry their owner's ("Ana's
/// AirPods"), so they are only said to be headphones.
fn safe_name(key: &str) -> String {
    if interfaces::kind_of(key) == Kind::Headphones || key.contains(['\'', '\u{2019}']) {
        "(a personal device)".into()
    } else {
        key.to_string()
    }
}

fn replace_any_case(s: &str, what: &str, by: &str) -> String {
    let (low, w) = (s.to_lowercase(), what.to_lowercase());
    // Lower-casing that changes a length would misplace the cuts: the exact name then.
    if low.len() != s.len() || w.len() != what.len() {
        return s.replace(what, by);
    }
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(i) = low[at..].find(&w) {
        out.push_str(&s[at..at + i]);
        out.push_str(by);
        at += i + w.len();
    }
    out.push_str(&s[at..]);
    out
}

/// Every path cut out, from where it begins to the quote that closes it or the line's end (a
/// path may hold spaces, and a file's name says as much as its folder's).
fn without_paths(s: &str) -> String {
    let starts = |i: usize, c: char| {
        let rest = &s[i..];
        let mut it = rest.chars();
        let (_, b, d) = (it.next(), it.next(), it.next());
        let fresh = s[..i]
            .chars()
            .next_back()
            .is_none_or(|p| !p.is_alphanumeric());
        (c.is_ascii_alphabetic() && fresh && b == Some(':') && matches!(d, Some('\\' | '/')))
            || rest.starts_with("\\\\")
            || (c == '/' && fresh && b.is_some_and(char::is_alphabetic) && rest[1..].contains('/'))
            || rest.starts_with("~/")
    };
    let mut out = String::new();
    let mut cut = false;
    for (i, c) in s.char_indices() {
        if cut {
            if matches!(c, '"' | '\u{201d}' | '\n') {
                cut = false;
                out.push(c);
            }
        } else if starts(i, c) {
            cut = true;
            out.push_str("(a folder)");
        } else {
            out.push(c);
        }
    }
    out
}

/// The report of `r`: the audio equipment, the ways tried and their errors. It never sees
/// the project, so nothing of the song can be in it; the rest is cleaned line by line.
pub fn report(r: &Recovery, scan: Option<&Scan>, private: &Private) -> String {
    let f = &r.facts;
    let mut s = String::new();
    let mut line = |x: String| {
        let _ = writeln!(s, "{}", private.clean(&x));
    };
    line("Cantus audio report".into());
    line(format!(
        "Cantus {} · {} {} · {}",
        crate::app::APP_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
        system_layer()
    ));
    line(String::new());
    line(format!(
        "Device: {} ({:?})",
        f.key,
        interfaces::kind_of(&f.key)
    ));
    line(format!(
        "What happened: {}",
        match r.why {
            Why::Stopped => "it stopped calling back",
            Why::Reset => "its driver asked to be restarted",
            Why::Asked => "tried again by hand",
            Why::Answered => "silent, then it answered again",
            Why::Returned => "it was plugged in again",
        }
    ));
    line(format!(
        "Opened with: {} · input: {}",
        opened_line(&f.opened),
        if f.input.is_some() { "yes" } else { "none" }
    ));
    line(format!(
        "It ran: {} · {} Hz · {} frames",
        f.driver, f.ran_rate, f.ran_buffer
    ));
    line(format!(
        "It says: its own rate {} · buffers {}",
        f.own_rate
            .map_or_else(|| "not said".into(), |r| format!("{r} Hz")),
        f.buffers
            .map_or_else(|| "not said".into(), |(a, b)| format!("{a} to {b} frames"))
    ));
    line(format!(
        "Plugged in, by the system's list: {}",
        match f.plugged {
            Plugged::Yes => "yes",
            Plugged::No => "no",
            Plugged::Bare => "a driver with no device of the system's behind it",
            Plugged::Unknown => "not known",
        }
    ));
    if let Some(sc) = scan {
        let asio = sc.interface(&f.key).and_then(|i| i.asio.clone());
        line(format!(
            "Its ASIO driver: {}",
            asio.unwrap_or_else(|| "none found".into())
        ));
        let others: Vec<String> = sc
            .interfaces
            .iter()
            .filter(|i| i.key != f.key)
            .map(|i| format!("{:?}", i.kind))
            .collect();
        line(format!(
            "Other devices: {}",
            if others.is_empty() {
                "none".into()
            } else {
                others.join(", ")
            }
        ));
    }
    line(String::new());
    line("Tried:".into());
    for (i, x) in r.tried.iter().enumerate() {
        line(format!("{}. {}", i + 1, tried_line(x)));
    }
    if let Phase::Failed { check, .. } = &r.phase {
        line(format!(
            "{} by itself (a plain shared stream): {}",
            system_layer(),
            match check {
                Check::NotDone => "not asked".into(),
                Check::Silent => "it opened and never called back".into(),
                Check::Plays => "it plays".into(),
                Check::Refused(e) => format!("it did not open: {e}"),
            }
        ));
    }
    s
}

/// The report of the recovery under way, for the clipboard.
pub fn report_now(app: &CantusApp) -> Option<String> {
    let r = app.audio_setup.recover.recovery.as_ref()?;
    let mut r = r.clone();
    // Whether it is plugged in now, not when it stopped.
    let listed = app.audio_setup.plug.last.as_ref().map(plug::keys);
    if let Some(k) = listed.filter(|_| r.facts.plugged != Plugged::Bare) {
        r.facts.plugged = if k.contains(&r.facts.key) {
            Plugged::Yes
        } else {
            Plugged::No
        };
    }
    Some(report(&r, app.audio_setup.scan.as_ref(), &Private::of(&r)))
}

#[cfg(test)]
#[path = "recover_text_tests.rs"]
mod tests;
