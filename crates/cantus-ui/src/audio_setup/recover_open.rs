//! Opening a device for a recovery, off the interface's thread (round 50, ADR 0192): a dead
//! interface can block its driver for seconds, and the window must go on drawing what is
//! being tried.
//!
//! [`Opener`] is the seam: [`DeviceOpener`] opens the machine's devices; a test or a picture
//! hands in a made-up one ([`Script`]).
//!
//! The thread that opens WASAPI streams lives as long as the program: the streams it made
//! must outlive no COM apartment of theirs. One that never comes back from a dead driver is
//! left behind, and another takes its place. ASIO drivers are loaded and dropped on the
//! interface's own thread, as everywhere in Cantus (they belong to the thread that loaded
//! them) — after that thread has made sure their interface is plugged in.

use super::recover::{is_asio, Check, Seen};
use crate::settings::AudioSettings;
use cantus_engine::device_check::{self, Plain};
use cantus_engine::{AudioConfig, DeviceState, EngineHandle};
use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::Duration;

/// How long a plain stream is given to call back: longer than the slowest start seen
/// (ASIO4ALL over a second), short enough to be asked often.
pub const PLAIN_FOR: Duration = Duration::from_millis(1500);

/// A device that was opened and has to prove itself.
pub trait Trial {
    fn seen(&mut self) -> Seen;
    /// Its engine, to play through or to close; `None` for a made-up one.
    fn engine(self: Box<Self>) -> Option<EngineHandle>;
}

impl Trial for EngineHandle {
    fn seen(&mut self) -> Seen {
        self.poll();
        let (input, output) = self.device_callbacks();
        Seen {
            state: self.device_state(),
            output,
            input: (self.input_channel_count() > 0).then_some(input),
        }
    }

    fn engine(self: Box<Self>) -> Option<EngineHandle> {
        Some(*self)
    }
}

/// What came of what was asked.
pub enum Answer {
    Opened(Box<dyn Trial>),
    Refused(String),
    Checked(Check),
}

/// Opens devices one at a time; asking never blocks.
pub trait Opener {
    /// Close `old`, then open exactly `open`, whose interface is `key`.
    fn open(&mut self, old: Option<EngineHandle>, open: &AudioSettings, key: &str);
    /// Close `old`, then ask the system's own driver about `device`.
    fn check(&mut self, old: Option<EngineHandle>, device: &str);
    fn poll(&mut self) -> Option<Answer>;
    /// Close `old` and forget what was asked: an answer that still comes is closed.
    fn abandon(&mut self, old: Option<EngineHandle>);
}

enum Job {
    /// Boxed: a handle is large, and most jobs carry none.
    Close(Box<EngineHandle>),
    Open(AudioConfig),
    /// Make sure `key` is plugged in (empty: nothing to be plugged in, a wrapper's); its ASIO
    /// driver is then loaded on the other side.
    Asio(AudioConfig, String),
    Check(String),
}

enum Done {
    Opened(Box<EngineHandle>),
    Refused(String),
    Plugged(AudioConfig),
    Checked(Plain),
}

/// The machine's devices.
#[derive(Default)]
pub struct DeviceOpener {
    thread: Option<(mpsc::Sender<Job>, mpsc::Receiver<Done>)>,
    /// An answer is owed.
    asked: bool,
    /// The device to ask the system about once the answer owed has come: a driver that hangs
    /// is not asked on one more thread every two minutes.
    then: Option<String>,
}

/// What answers for `c`: the devices it names, or the system's default where it names none.
fn start(c: &AudioConfig) -> Result<EngineHandle, cantus_engine::EngineError> {
    if c.device_name.is_none() && !is_asio(c.driver.as_deref()) {
        EngineHandle::start(c)
    } else {
        EngineHandle::start_exactly(c)
    }
}

impl DeviceOpener {
    fn send(&mut self, old: Option<EngineHandle>, job: Option<Job>) {
        // The last one never answered: that thread is lost in its driver. What it may still
        // open is dropped where it is (nobody listens there any more).
        if self.asked {
            self.thread = None;
        }
        self.then = None;
        self.asked = job.is_some();
        let old = match old {
            Some(e) if is_asio(Some(e.driver_name())) => {
                drop(e);
                None
            }
            o => o,
        };
        if self.thread.is_none() {
            let (tx, jobs) = mpsc::channel::<Job>();
            let (answers, rx) = mpsc::channel::<Done>();
            let spawned = std::thread::Builder::new()
                .name("cantus-audio-open".into())
                .spawn(move || work(&jobs, &answers));
            if let Err(e) = spawned {
                log::error!("audio recovery: no thread to open devices on: {e}");
            }
            self.thread = Some((tx, rx));
        }
        if let Some((tx, _)) = &self.thread {
            if let Some(e) = old {
                let _ = tx.send(Job::Close(Box::new(e)));
            }
            if let Some(j) = job {
                let _ = tx.send(j);
            }
        }
    }
}

fn work(jobs: &mpsc::Receiver<Job>, answers: &mpsc::Sender<Done>) {
    for job in jobs {
        let done = match job {
            Job::Close(e) => {
                drop(e);
                continue;
            }
            Job::Open(c) => match start(&c) {
                Ok(e) => Done::Opened(Box::new(e)),
                Err(e) => Done::Refused(e.to_string()),
            },
            Job::Asio(c, key) => {
                let there = || {
                    let list = cantus_engine::hotplug::DeviceList::scan();
                    super::plug::keys(&list).contains(&key)
                };
                if key.is_empty() || there() {
                    Done::Plugged(c)
                } else {
                    Done::Refused(format!("{key} is not plugged in"))
                }
            }
            Job::Check(name) => Done::Checked(device_check::plain_stream(&name, PLAIN_FOR)),
        };
        if answers.send(done).is_err() {
            return;
        }
    }
}

fn checked(p: Plain) -> Check {
    match p {
        Plain::Silent => Check::Silent,
        Plain::Calls(_) => Check::Plays,
        Plain::Refused(e) => Check::Refused(e),
        Plain::Missing => Check::Refused("it is not there".into()),
    }
}

impl Opener for DeviceOpener {
    fn open(&mut self, old: Option<EngineHandle>, open: &AudioSettings, key: &str) {
        let c = open.to_config();
        // An ASIO driver is never loaded on that thread, with an interface to look for or not.
        let job = if is_asio(c.driver.as_deref()) {
            Job::Asio(c, key.to_string())
        } else {
            Job::Open(c)
        };
        self.send(old, Some(job));
    }

    fn check(&mut self, old: Option<EngineHandle>, device: &str) {
        if self.asked && old.is_none() {
            self.then = Some(device.to_string());
            return;
        }
        self.send(old, Some(Job::Check(device.to_string())));
    }

    fn poll(&mut self) -> Option<Answer> {
        let done = match self.thread.as_ref()?.1.try_recv() {
            Ok(d) => d,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.thread = None;
                self.then = None;
                if !std::mem::take(&mut self.asked) {
                    return None;
                }
                Done::Refused("the opening stopped".into())
            }
        };
        self.asked = false;
        if let Some(device) = self.then.take() {
            // What was asked before and comes only now is of a way given up long ago; the
            // thread is free for the question that waited (the same one, if it was asked).
            let old = match done {
                Done::Checked(p) => return Some(Answer::Checked(checked(p))),
                Done::Opened(e) => Some(*e),
                _ => None,
            };
            self.send(old, Some(Job::Check(device)));
            return None;
        }
        Some(match done {
            Done::Opened(e) => Answer::Opened(e),
            Done::Refused(e) => Answer::Refused(e),
            Done::Plugged(c) => match start(&c) {
                Ok(e) => Answer::Opened(Box::new(e)),
                Err(e) => Answer::Refused(e.to_string()),
            },
            Done::Checked(p) => Answer::Checked(checked(p)),
        })
    }

    fn abandon(&mut self, old: Option<EngineHandle>) {
        self.send(old, None);
    }
}

/// What a made-up device does when opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Calls back steadily.
    Plays,
    /// Opens, and never calls back.
    Mute,
    Refuses(String),
    /// Never answers.
    Hangs,
}

/// A made-up machine, for the tests and the pictures: what each opening and each question
/// gets, in order (the last one again and again), and what was asked of it.
#[derive(Default)]
pub struct Script {
    pub acts: VecDeque<Act>,
    pub checks: VecDeque<Check>,
    pub log: std::rc::Rc<std::cell::RefCell<Vec<Asked>>>,
    answer: Option<Answer>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Open(AudioSettings),
    Check(String),
    Abandon,
}

impl Script {
    pub fn new(acts: &[Act], checks: &[Check]) -> Script {
        Script {
            acts: acts.iter().cloned().collect(),
            checks: checks.iter().cloned().collect(),
            ..Script::default()
        }
    }
}

/// The next of a list, its last kept for ever.
fn next<T: Clone>(q: &mut VecDeque<T>, none: T) -> T {
    if q.len() > 1 {
        q.pop_front().unwrap_or(none)
    } else {
        q.front().cloned().unwrap_or(none)
    }
}

struct Played {
    mute: bool,
    calls: u64,
}

impl Trial for Played {
    fn seen(&mut self) -> Seen {
        self.calls += u64::from(!self.mute);
        Seen {
            state: if self.mute {
                DeviceState::Stalled
            } else {
                DeviceState::Running
            },
            output: self.calls,
            input: None,
        }
    }

    fn engine(self: Box<Self>) -> Option<EngineHandle> {
        None
    }
}

impl Opener for Script {
    fn open(&mut self, _old: Option<EngineHandle>, open: &AudioSettings, _key: &str) {
        self.log.borrow_mut().push(Asked::Open(open.clone()));
        self.answer = match next(&mut self.acts, Act::Plays) {
            Act::Plays => Some(Answer::Opened(Box::new(Played {
                mute: false,
                calls: 0,
            }))),
            Act::Mute => Some(Answer::Opened(Box::new(Played {
                mute: true,
                calls: 0,
            }))),
            Act::Refuses(e) => Some(Answer::Refused(e)),
            Act::Hangs => None,
        };
    }

    fn check(&mut self, _old: Option<EngineHandle>, device: &str) {
        self.log.borrow_mut().push(Asked::Check(device.to_string()));
        self.answer = Some(Answer::Checked(next(&mut self.checks, Check::Silent)));
    }

    fn poll(&mut self) -> Option<Answer> {
        self.answer.take()
    }

    fn abandon(&mut self, _old: Option<EngineHandle>) {
        self.log.borrow_mut().push(Asked::Abandon);
        self.answer = None;
    }
}

#[cfg(test)]
#[path = "recover_open_tests.rs"]
mod tests;
