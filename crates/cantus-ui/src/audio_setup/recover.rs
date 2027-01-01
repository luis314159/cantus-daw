//! An interface that stops (round 50, ADR 0192): what Cantus tries, in what order, and when
//! a way **works**.
//!
//! Pure: no device, no clock and no window here. [`ways`] lists how the same device can be
//! opened — as it was, with a longer buffer, at its own rate, through its other driver —
//! and [`Recovery`] is the state machine that goes down the list. Whoever runs it
//! (`recover_run`) does what [`Recovery::step`] asks and tells it what was seen, with the
//! time; a test does the same with made-up devices and minutes that take no time.
//!
//! A way works only when the device calls back without a silence for [`STEADY`]: a dead
//! interface opens without an error (the owner's did, on every program at once).

use crate::settings::{AudioSettings, BUFFER_SIZES};
use cantus_engine::DeviceState;
use std::time::{Duration, Instant};

/// How long a device must call back without a silence to count as working.
pub const STEADY: Duration = Duration::from_secs(2);
/// The longest silence between callbacks while it proves itself (2 048 frames at 44.1 kHz
/// last 46 ms).
pub const SILENCE: Duration = Duration::from_millis(500);
/// The longest a way may take to prove itself once open: a device that starts and stops
/// does not work.
pub const TRIAL: Duration = Duration::from_secs(8);
/// The longest an opening may take: a dead device can block its driver for good.
pub const OPENING: Duration = Duration::from_secs(12);
/// The buffer a device that stopped is given when it ran a shorter one.
pub const SAFE_BUFFER: u32 = 512;
/// A device that stops again within this of coming back goes on down the list instead of
/// starting it over.
pub const SAME_EPISODE: Duration = Duration::from_secs(60);
/// How long the card that says it came back stays.
pub const BACK_FOR: Duration = Duration::from_secs(8);
/// How often a silent device is asked whether it answers again: soon, then ever less often
/// (asking opens it, and a device in trouble is better left alone).
pub const LISTEN_FIRST: Duration = Duration::from_secs(15);
pub const LISTEN_MOST: Duration = Duration::from_secs(120);
/// An interface just plugged in again is asked sooner: its system may hold it back while it
/// sets it up (the owner's took up to 49 s), and then it answers.
pub const LISTEN_RETURNED: Duration = Duration::from_secs(2);

/// Whether the system sees an interface plugged in.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Plugged {
    Yes,
    No,
    /// Nothing to be plugged in: an ASIO driver with no device of the system's behind it
    /// (ASIO4ALL, FlexASIO).
    Bare,
    /// Not known yet: the devices have not been listed.
    #[default]
    Unknown,
}

/// What is known of the device that stopped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// The interface's name, which is its profile's key too.
    pub key: String,
    /// What it was opened with.
    pub opened: AudioSettings,
    /// The output that ran, and the input when one did: the settings may say "the default",
    /// and a recovery never opens another device.
    pub device: String,
    pub input: Option<String>,
    /// The driver it ran on.
    pub driver: String,
    /// The buffer and the rate it ran at.
    pub ran_buffer: u32,
    pub ran_rate: u32,
    /// The rate it runs at by its own choice, and the buffers it takes.
    pub own_rate: Option<u32>,
    pub buffers: Option<(u32, u32)>,
    /// The same interface through its other driver, when it has one installed.
    pub other: Option<AudioSettings>,
    pub plugged: Plugged,
    /// Its driver asked for a restart ([`Why::Reset`]): the settings that leave the device to
    /// the system are opened as they are, for the system's default may be another one now —
    /// that is what asks Windows' driver for it.
    pub follow: bool,
}

/// One way to open the device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// As it was.
    Again,
    /// With this many frames a buffer.
    Buffer(u32),
    /// At its own rate.
    Rate(u32),
    /// Through this driver.
    Driver(String),
}

/// A way with its settings: what is kept if it works, and exactly what is opened.
#[derive(Clone, Debug, PartialEq)]
pub struct WayTo {
    pub way: Way,
    pub keep: AudioSettings,
    pub open: AudioSettings,
}

/// What makes two openings the same one: driver, device, rate and buffer in effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening(String, String, u32, u32);

pub fn is_asio(driver: Option<&str>) -> bool {
    driver.is_some_and(|d| d.eq_ignore_ascii_case("ASIO"))
}

impl Facts {
    /// Whether what ran was the system's default, and the default is what is to be opened.
    pub fn follows_default(&self) -> bool {
        self.follow && self.opened.device.is_none() && !is_asio(Some(&self.driver))
    }

    /// `keep` naming the device that ran, where it says "the default" — unless the default
    /// itself is followed.
    fn exactly(&self, keep: &AudioSettings) -> AudioSettings {
        let mut a = keep.clone();
        if self.follows_default() && a.driver == self.opened.driver {
            return a;
        }
        if is_asio(a.driver.as_deref()) {
            // Its driver is the device, and its inputs are the driver's own.
            if a.device.is_none() && is_asio(Some(&self.driver)) {
                a.device = Some(self.device.clone());
            }
            return a;
        }
        if a.device.is_none() || a.driver == self.opened.driver {
            a.device = Some(self.device.clone());
            // The system's default input may be another one now, like its output.
            let left = self.follow && a.input_device.is_none();
            if a.input_device.as_deref() != Some("") && self.input.is_some() && !left {
                a.input_device = self.input.clone();
            }
        }
        a
    }

    /// What `a` opens, whatever it leaves to the device.
    pub fn opening(&self, a: &AudioSettings) -> Opening {
        let driver = a
            .driver
            .clone()
            .unwrap_or_else(|| cantus_default(&self.driver));
        Opening(
            driver.to_lowercase(),
            a.device.clone().unwrap_or_else(|| self.device.clone()),
            a.sample_rate.or(self.own_rate).unwrap_or(self.ran_rate),
            a.buffer_frames.unwrap_or(self.ran_buffer),
        )
    }
}

/// The driver `None` stands for: the one that ran, unless that was ASIO (always named).
fn cantus_default(ran: &str) -> String {
    if is_asio(Some(ran)) {
        "system".into()
    } else {
        ran.to_string()
    }
}

/// The longer buffer to try: [`SAFE_BUFFER`] for a shorter one, else the next size up —
/// within what the device takes; `None` when it takes none longer.
pub fn longer_buffer(ran: u32, takes: Option<(u32, u32)>) -> Option<u32> {
    let (min, max) = takes.unwrap_or((0, u32::MAX));
    BUFFER_SIZES
        .iter()
        .copied()
        .filter(|b| *b > ran && *b >= SAFE_BUFFER)
        .find(|b| (min..=max).contains(b))
}

/// The ways to open the device again, best first, without those already tried.
///
/// Never another interface: every way names the device that ran, or the same interface
/// through its other driver. Never an ASIO driver whose interface is not plugged in
/// (loading one has crashed the process): the system must see it there, or it must be a
/// driver with nothing to plug in that was already running.
pub fn ways(f: &Facts, tried: &[Opening]) -> Vec<WayTo> {
    let now = &f.opened;
    let asked = now.buffer_frames.unwrap_or(f.ran_buffer);
    let mut list = vec![(Way::Again, now.clone())];
    if let Some(n) = longer_buffer(asked, f.buffers) {
        let a = AudioSettings {
            buffer_frames: Some(n),
            ..now.clone()
        };
        list.push((Way::Buffer(n), a));
    }
    if let Some(r) = f.own_rate {
        let a = AudioSettings {
            sample_rate: Some(r),
            ..now.clone()
        };
        list.push((Way::Rate(r), a));
    }
    // The other driver is the interface's that was the default: not the one that is now.
    if let Some(o) = f.other.as_ref().filter(|_| !f.follows_default()) {
        let name = o.driver.clone().unwrap_or_else(|| "WASAPI".into());
        list.push((Way::Driver(name), o.clone()));
    }
    let mut seen: Vec<Opening> = tried.to_vec();
    list.into_iter()
        .filter_map(|(way, keep)| {
            let open = f.exactly(&keep);
            if is_asio(open.driver.as_deref()) {
                let running = is_asio(Some(&f.driver)) && !matches!(way, Way::Driver(_));
                let safe = match f.plugged {
                    Plugged::Yes => true,
                    Plugged::Bare => running,
                    Plugged::No | Plugged::Unknown => false,
                };
                if !safe {
                    return None;
                }
            }
            let o = f.opening(&open);
            if seen.contains(&o) {
                return None;
            }
            seen.push(o);
            Some(WayTo { way, keep, open })
        })
        .collect()
}

/// The ways a recovery for `why` goes down.
fn ways_for(why: Why, f: &Facts, tried: &[Opening]) -> Vec<WayTo> {
    let mut w = ways(f, tried);
    if why == Why::Returned {
        w.retain(|w| w.way == Way::Again);
    }
    w
}

/// Why a recovery began.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The device stopped calling back.
    Stopped,
    /// Its driver asked to be restarted.
    Reset,
    /// The user asked: *Try again*.
    Asked,
    /// A device that had gone silent answered again.
    Answered,
    /// It was unplugged and the system lists it again. It is opened only as it was: what it
    /// needs is a moment, not a longer buffer that would be kept for good.
    Returned,
}

/// How a way ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Worked,
    /// It opened and did not call back.
    Silent,
    /// It called back and stopped again, or not without silences.
    Unsteady,
    /// The device went away.
    Gone,
    /// It did not open: the driver's words.
    Refused(String),
    /// The opening never came back.
    NeverOpened,
    /// The user stopped the recovery while it was being tried.
    Cancelled,
}

/// One way tried, for the report.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried {
    pub way: Way,
    pub open: AudioSettings,
    pub outcome: Outcome,
    pub took: Duration,
}

/// What the system's own driver made of the device, once every way had failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    /// Nothing could be asked (no device of the system's behind this driver), or the user
    /// stopped Cantus first.
    NotDone,
    /// A plain stream opened and was never called back: no program gets sound from it.
    Silent,
    /// A plain stream played: the device works, not for Cantus.
    Plays,
    /// The system could not open it either.
    Refused(String),
}

/// What a trial's device shows now.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub state: DeviceState,
    /// Callbacks so far on the output, and on the input when one is open.
    pub output: u64,
    pub input: Option<u64>,
}

/// What happened since the last step.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    Nothing,
    Opened,
    Refused(String),
    Seen(Seen),
    Checked(Check),
}

/// What the runner does next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    /// Close what is open and open way `i`.
    Open(usize),
    /// Way `i` works: its stream is the engine now.
    Keep(usize),
    /// Ask the system itself, with nothing of ours open.
    Check,
    /// The device answers again: start over.
    StartOver,
}

/// A trial's proof so far.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Proof {
    /// When it opened.
    at: Instant,
    /// Since when it has called back without a silence.
    steady: Option<Instant>,
    out: (u64, Instant),
    input: Option<(u64, Instant)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// It ran on ASIO and nobody knows yet whether it is plugged in: nothing is opened
    /// until the list of devices says so.
    Finding { since: Instant },
    /// Way `i` is being opened, or proving itself.
    Trying {
        i: usize,
        since: Instant,
        asked: bool,
        proof: Option<ProofBox>,
    },
    /// Every way failed: the system's own driver is being asked.
    Checking { since: Instant, asked: bool },
    /// It works again, with way `i`.
    Back { i: usize, at: Instant },
    /// Nothing worked. Cantus asks again at `next`, when it can ask.
    Failed {
        check: Check,
        next: Option<Instant>,
        every: Duration,
        asking: bool,
    },
}

/// A trial's proof, opaque to the views.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ProofBox(Proof);

/// One recovery.
#[derive(Clone, Debug)]
pub struct Recovery {
    pub facts: Facts,
    pub why: Why,
    /// What an earlier stop, just before this one, had already tried.
    before: Vec<Opening>,
    pub ways: Vec<WayTo>,
    pub tried: Vec<Tried>,
    pub phase: Phase,
    /// The take that was being recorded, finished and saved before the first try.
    pub take_saved: bool,
    /// The user put the card away (it goes on listening).
    pub hidden: bool,
}

/// Where a list of ways begins.
fn first(ways: &[WayTo], now: Instant) -> Phase {
    if ways.is_empty() {
        Phase::Checking {
            since: now,
            asked: false,
        }
    } else {
        Phase::Trying {
            i: 0,
            since: now,
            asked: false,
            proof: None,
        }
    }
}

impl Recovery {
    pub fn new(facts: Facts, why: Why, before: &[Opening], now: Instant) -> Recovery {
        let sure = matches!(facts.plugged, Plugged::Yes | Plugged::Bare);
        let (ways, phase) = if is_asio(Some(&facts.driver)) && !sure {
            (Vec::new(), Phase::Finding { since: now })
        } else {
            let w = ways_for(why, &facts, before);
            let phase = first(&w, now);
            (w, phase)
        };
        Recovery {
            facts,
            why,
            before: before.to_vec(),
            ways,
            tried: Vec::new(),
            phase,
            take_saved: false,
            hidden: false,
        }
    }

    /// Where it is, is known (or will not be: `plugged` then rules its ASIO driver out).
    pub fn found(&mut self, facts: Facts, now: Instant) {
        if matches!(self.phase, Phase::Finding { .. }) {
            self.ways = ways_for(self.why, &facts, &self.before);
            self.phase = first(&self.ways, now);
            self.facts = facts;
        }
    }

    /// The interface's other driver, found out while this was under way (the devices are
    /// listed off the interface's thread): one more way, if there is still time for it.
    pub fn add_other(&mut self, other: AudioSettings) {
        if self.facts.other.is_some() || !matches!(self.phase, Phase::Trying { .. }) {
            return;
        }
        self.facts.other = Some(other);
        let mut had = self.before.clone();
        had.extend(self.ways.iter().map(|w| self.facts.opening(&w.open)));
        let more = ways_for(self.why, &self.facts, &had);
        self.ways.extend(more);
    }

    /// Whether the device is closed while this goes on (everything but *it is back*).
    pub fn is_closed(&self) -> bool {
        !matches!(self.phase, Phase::Back { .. })
    }

    pub fn is_trying(&self) -> bool {
        matches!(
            self.phase,
            Phase::Finding { .. } | Phase::Trying { .. } | Phase::Checking { .. }
        )
    }

    pub fn is_failed(&self) -> bool {
        matches!(self.phase, Phase::Failed { .. })
    }

    /// Whether the system can be asked about this device: it lists an output of its own.
    pub fn can_listen(&self) -> bool {
        self.plain_device().is_some()
    }

    /// The system's own name for the device's output.
    pub fn plain_device(&self) -> Option<&str> {
        if !is_asio(Some(&self.facts.driver)) {
            return Some(&self.facts.device);
        }
        self.facts.other.as_ref().and_then(|o| o.device.as_deref())
    }

    /// The openings made, for a stop that follows soon.
    pub fn openings(&self) -> Vec<Opening> {
        let mut v = self.before.clone();
        v.extend(self.tried.iter().map(|t| self.facts.opening(&t.open)));
        v
    }

    /// The step the recovery is on, of how many (1 of 4).
    pub fn progress(&self) -> Option<(usize, usize)> {
        match &self.phase {
            Phase::Trying { i, .. } => Some((i + 1, self.ways.len())),
            Phase::Checking { .. } => Some((self.ways.len(), self.ways.len())),
            _ => None,
        }
    }

    /// The user said stop: nothing more is tried or asked.
    pub fn cancel(&mut self, now: Instant) {
        if let Phase::Trying { i, since, .. } = self.phase {
            self.note(i, Outcome::Cancelled, now.saturating_duration_since(since));
        }
        self.phase = Phase::Failed {
            check: Check::NotDone,
            next: None,
            every: LISTEN_FIRST,
            asking: false,
        };
        self.hidden = true;
    }

    fn note(&mut self, i: usize, outcome: Outcome, took: Duration) {
        if let Some(w) = self.ways.get(i) {
            self.tried.push(Tried {
                way: w.way.clone(),
                open: w.open.clone(),
                outcome,
                took,
            });
        }
    }

    /// Way `i` ended badly: on to the next, or to the system's own word.
    fn after(&mut self, i: usize, outcome: Outcome, since: Instant, now: Instant) {
        self.note(i, outcome, now.saturating_duration_since(since));
        self.phase = if i + 1 < self.ways.len() {
            Phase::Trying {
                i: i + 1,
                since: now,
                asked: false,
                proof: None,
            }
        } else {
            Phase::Checking {
                since: now,
                asked: false,
            }
        };
    }

    /// What happened, and when; what to do next.
    pub fn step(&mut self, now: Instant, heard: Heard) -> Option<Do> {
        match self.phase.clone() {
            Phase::Finding { since } => {
                // The list never came: its driver is not loaded on a guess.
                if now.saturating_duration_since(since) > OPENING {
                    self.found(self.facts.clone(), now);
                }
                None
            }
            Phase::Trying {
                i,
                since,
                asked,
                proof,
            } => self.trying(now, heard, i, since, asked, proof.map(|p| p.0)),
            Phase::Checking { since, asked } => {
                if !asked {
                    if !self.can_listen() {
                        self.fail(Check::NotDone, now);
                        return None;
                    }
                    self.phase = Phase::Checking { since, asked: true };
                    return Some(Do::Check);
                }
                match heard {
                    // Just plugged in, and ready by now.
                    Heard::Checked(Check::Plays) if self.why == Why::Returned => {
                        return Some(Do::StartOver)
                    }
                    Heard::Checked(c) => self.fail(c, now),
                    _ if now.saturating_duration_since(since) > OPENING => {
                        self.fail(Check::Refused("it did not answer".into()), now)
                    }
                    _ => {}
                }
                None
            }
            Phase::Back { .. } => None,
            Phase::Failed {
                check,
                next,
                every,
                asking,
            } => {
                if asking {
                    let answer = match heard {
                        Heard::Checked(c) => c,
                        _ if next.is_some_and(|n| now > n + OPENING) => Check::Silent,
                        _ => return None,
                    };
                    // It plays for the system where it did not: it is back.
                    if answer == Check::Plays {
                        return Some(Do::StartOver);
                    }
                    let every = (every * 2).min(LISTEN_MOST);
                    self.phase = Phase::Failed {
                        check,
                        next: Some(now + every),
                        every,
                        asking: false,
                    };
                } else if heard == Heard::Checked(Check::Plays) && check != Check::NotDone {
                    // The question that was not answered in time is answered now.
                    return Some(Do::StartOver);
                } else if next.is_some_and(|n| now >= n) {
                    self.phase = Phase::Failed {
                        check,
                        next,
                        every,
                        asking: true,
                    };
                    return Some(Do::Check);
                }
                None
            }
        }
    }

    fn fail(&mut self, check: Check, now: Instant) {
        // One that plays for the system already answers: asking again would say the same.
        // Its devices changing, or the user, starts over.
        let asks = self.can_listen() && check != Check::Plays;
        let every = match self.why {
            Why::Returned => LISTEN_RETURNED,
            _ => LISTEN_FIRST,
        };
        self.phase = Phase::Failed {
            check,
            next: asks.then(|| now + every),
            every,
            asking: false,
        };
    }

    /// Whether Cantus opens it by itself when it answers (what the card may promise).
    pub fn is_listening(&self) -> bool {
        matches!(self.phase, Phase::Failed { next: Some(_), .. })
    }

    /// Ask now: the devices changed (a cable, a switch). Not after the user said stop.
    pub fn listen_now(&mut self, now: Instant) {
        let can = self.can_listen();
        if let Phase::Failed {
            check,
            next,
            asking,
            ..
        } = &mut self.phase
        {
            if can && !*asking && *check != Check::NotDone {
                *next = Some(now);
            }
        }
    }

    /// When [`Self::step`] next has something to do by itself.
    pub fn wakes_at(&self) -> Option<Instant> {
        match self.phase {
            Phase::Failed { next, asking, .. } if !asking => next,
            _ => None,
        }
    }

    fn trying(
        &mut self,
        now: Instant,
        heard: Heard,
        i: usize,
        since: Instant,
        asked: bool,
        proof: Option<Proof>,
    ) -> Option<Do> {
        let set = |r: &mut Recovery, proof: Option<Proof>| {
            r.phase = Phase::Trying {
                i,
                since,
                asked: true,
                proof: proof.map(ProofBox),
            }
        };
        if !asked {
            set(self, None);
            return Some(Do::Open(i));
        }
        match heard {
            Heard::Refused(e) => self.after(i, Outcome::Refused(e), since, now),
            Heard::Opened => set(
                self,
                Some(Proof {
                    at: now,
                    steady: None,
                    out: (0, now),
                    input: None,
                }),
            ),
            Heard::Seen(s) => {
                let mut p = proof?;
                // Calling back, since when.
                let moved = |was: (u64, Instant), count: u64| {
                    if count != was.0 {
                        (count, now)
                    } else {
                        was
                    }
                };
                p.out = moved(p.out, s.output);
                p.input = s.input.map(|n| moved(p.input.unwrap_or((0, now)), n));
                let quiet =
                    |(n, at): (u64, Instant)| n == 0 || now.saturating_duration_since(at) > SILENCE;
                let calling =
                    s.state == DeviceState::Running && !quiet(p.out) && !p.input.is_some_and(quiet);
                let ever = p.out.0 > 0;
                p.steady = if calling {
                    p.steady.or(Some(now))
                } else {
                    None
                };
                if p.steady
                    .is_some_and(|t| now.saturating_duration_since(t) >= STEADY)
                {
                    self.note(i, Outcome::Worked, now.saturating_duration_since(since));
                    self.phase = Phase::Back { i, at: now };
                    return Some(Do::Keep(i));
                }
                let end = match s.state {
                    DeviceState::Lost => Some(Outcome::Gone),
                    DeviceState::Stalled | DeviceState::RestartRequested if ever => {
                        Some(Outcome::Unsteady)
                    }
                    DeviceState::Stalled | DeviceState::RestartRequested | DeviceState::Off => {
                        Some(Outcome::Silent)
                    }
                    _ if now.saturating_duration_since(p.at) > TRIAL => Some(if ever {
                        Outcome::Unsteady
                    } else {
                        Outcome::Silent
                    }),
                    _ => None,
                };
                match end {
                    Some(o) => self.after(i, o, since, now),
                    None => set(self, Some(p)),
                }
            }
            Heard::Nothing | Heard::Checked(_) => {
                if proof.is_none() && now.saturating_duration_since(since) > OPENING {
                    self.after(i, Outcome::NeverOpened, since, now);
                }
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "recover_tests.rs"]
mod tests;
