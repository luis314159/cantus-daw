//! r51:conductor (ADR 0202) — engraving away from the interface's thread. An orchestra of 24
//! parts takes some 0.3 s to read and engrave: done where the window is drawn, every nudge
//! would freeze it. The last engraving stays on screen until the new one lands, and the
//! selection and the playhead are drawn over it live.
//!
//! One part is a few milliseconds and is still engraved in the frame that needs it, so a
//! note typed on a staff is there at once.

use crate::app::CantusApp;
use crate::score::{self, CacheKey, Cached, Scope};
use cantus_core::tempo::TempoMap;
use cantus_score::build::{Builder, PartSource, Song};
use cantus_score::conductor::{arrange, Section};
use cantus_score::layout::{engrave, part_staves, Format, LayoutOptions};
use cantus_score::source::Names;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Everything an engraving is made from, copied out of the project.
pub struct Job {
    pub(crate) key: CacheKey,
    title: String,
    composer: String,
    tempo: TempoMap,
    song_key: Option<cantus_core::Key>,
    parts: Vec<PartSource>,
    names: Names,
    sections: Vec<Option<Section>>,
    range: Option<(i64, i64)>,
    format: Format,
}

impl Job {
    pub(crate) fn new(app: &CantusApp, key: CacheKey, format: Format) -> Job {
        let p = app.project();
        let (parts, names) = score::parts_of(app, key.scope, &key.tracks);
        Job {
            title: p.name.clone(),
            composer: app.settings.export.tags.artist.clone(),
            tempo: p.tempo_map(),
            song_key: p.key,
            parts,
            names,
            sections: crate::score_scope::sections(app, &key.tracks),
            range: score::range(app, key.scope),
            format,
            key,
        }
    }

    /// The logical score; `with` keeps the parts between two jobs.
    pub(crate) fn score(&mut self, with: &mut Builder) -> cantus_score::Score {
        self.arranged(with).0
    }

    /// The logical score, and where each of its parts stood among the job's tracks.
    fn arranged(&mut self, with: &mut Builder) -> (cantus_score::Score, Vec<usize>) {
        let song = Song {
            title: std::mem::take(&mut self.title),
            composer: std::mem::take(&mut self.composer),
            tempo: &self.tempo,
            key: self.song_key,
        };
        let mut s = with.build(&song, std::mem::take(&mut self.parts), self.range);
        let from = arrange(&mut s, &self.sections, self.key.order);
        if self.key.lane {
            use cantus_core::notation::TabStaff;
            for p in s.parts.iter_mut() {
                if p.tab_staff == TabStaff::StaffAndTab {
                    p.tab_staff = TabStaff::Staff;
                }
            }
        }
        (s, from)
    }

    pub(crate) fn run(mut self, with: &mut Builder) -> Cached {
        let (score, from) = self.arranged(with);
        let engraved = engrave(
            &score,
            &LayoutOptions {
                format: self.format,
                text: score::measure(),
                header: matches!(self.format, Format::Pages(_)),
            },
        );
        let staves = part_staves(&score);
        let parts = from.iter().zip(staves);
        let parts = parts.filter_map(|(i, s)| Some((*self.key.tracks.get(*i)?, s)));
        Cached {
            parts: parts.collect(),
            key: self.key,
            score,
            engraved,
            names: self.names,
        }
    }
}

/// The thread that engraves, and what it was last asked for and has not answered.
pub struct Engraver {
    jobs: Sender<Job>,
    /// An engraving, or the key of the one that failed.
    done: Receiver<Result<Cached, CacheKey>>,
    asked: Option<CacheKey>,
}

/// Do the newest of the jobs in `inbox` until there are no more senders: what was asked
/// before it is of an older edit. `run` answers each; one that panics is answered by its
/// `name`, and those that came after it are still done (a build that aborts on a panic, as
/// the released one, never comes back here).
fn serve<J, T, N>(
    inbox: Receiver<J>,
    outbox: Sender<Result<T, N>>,
    name: impl Fn(&J) -> N,
    mut run: impl FnMut(J) -> T,
    woken: impl Fn(),
) {
    while let Ok(mut job) = inbox.recv() {
        while let Ok(newer) = inbox.try_recv() {
            job = newer;
        }
        let n = name(&job);
        let made = catch_unwind(AssertUnwindSafe(|| run(job)));
        if outbox.send(made.map_err(|_| n)).is_err() {
            return;
        }
        woken();
    }
}

impl Engraver {
    /// Start the thread; it ends when this is dropped. `None` when the system has none left.
    fn start(ctx: &egui::Context) -> Option<Engraver> {
        let (jobs, inbox) = channel::<Job>();
        let (outbox, done) = channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("cantus-score".into())
            .spawn(move || {
                let mut with = Builder::default();
                // Out of `with` while it runs: a job that fails leaves nothing half read.
                let run = |job: Job| {
                    let mut parts = std::mem::take(&mut with);
                    let made = job.run(&mut parts);
                    with = parts;
                    made
                };
                serve(
                    inbox,
                    outbox,
                    |j| j.key.clone(),
                    run,
                    || ctx.request_repaint(),
                );
            })
            .ok()?;
        Some(Engraver {
            jobs,
            done,
            asked: None,
        })
    }
}

/// Bring `cache` up to date with the project for `scope` in `format`. One part is engraved
/// now; several are asked of the thread, and `cache` keeps what it held until they land.
/// Returns whether `cache` is what the project says now.
///
/// A result lands only if it shows the tracks wanted, in the order wanted: one of another
/// scope is dropped. Jobs come back in the order they were asked, so a result is never older
/// than what it replaces; one the project has moved past since still lands, or holding a key
/// down would leave the picture still until it was let go.
pub fn bring(
    app: &mut CantusApp,
    ctx: &egui::Context,
    cache: &mut Option<Cached>,
    scope: Scope,
    format: Format,
) -> bool {
    let key = CacheKey::of(app, scope, format);
    if key.tracks.len() < 2 {
        score::engraved(app, cache, scope, format);
        return true;
    }
    let mut failed = false;
    if let Some(w) = app.score.engraver.as_mut() {
        while let Ok(made) = w.done.try_recv() {
            match made {
                Ok(c) => {
                    // Answered, kept or not: the same score may be asked for again after
                    // another took its place.
                    if w.asked.as_ref() == Some(&c.key) {
                        w.asked = None;
                    }
                    if c.key.same_view(&key) {
                        *cache = Some(c);
                    }
                }
                // Left as asked, so it is not tried again until something changes.
                Err(k) => failed |= k == key,
            }
        }
    }
    if failed {
        app.set_error(crate::i18n::t("score.engrave_failed"));
    }
    if cache.as_ref().is_some_and(|c| c.key == key) {
        return true;
    }
    let asked = app.score.engraver.as_ref().and_then(|w| w.asked.as_ref());
    if asked == Some(&key) {
        return false;
    }
    let mut job = Job::new(app, key.clone(), format);
    // A thread that is gone is replaced.
    for _ in 0..2 {
        if app.score.engraver.is_none() {
            app.score.engraver = Engraver::start(ctx);
        }
        let Some(w) = app.score.engraver.as_mut() else {
            // No thread to be had: late is better than never.
            *cache = Some(job.run(&mut Builder::default()));
            return true;
        };
        match w.jobs.send(job) {
            Ok(()) => {
                w.asked = Some(key);
                return false;
            }
            Err(back) => {
                job = back.0;
                app.score.engraver = None;
            }
        }
    }
    false
}

/// The parts of `scope` with no music: their names, brackets and staves in one system, there
/// at once however long the notes take to read. Kept in `cache` while nothing changes.
pub(crate) fn staves(app: &CantusApp, cache: &mut Option<Cached>, scope: Scope, format: Format) {
    use cantus_core::notation::StaffChoice;
    let key = CacheKey::of(app, scope, format);
    if cache.as_ref().is_some_and(|c| c.key == key) {
        return;
    }
    let mut job = Job::new(app, key, format);
    let bar = job.tempo.bar_end(cantus_core::Ticks::ZERO).0;
    job.range = Some((0, bar));
    for p in &mut job.parts {
        // Two staves as the notes will ask for them; what they are is not read yet.
        if p.settings.staves == StaffChoice::Auto {
            let pitches = p.notes.iter().map(|n| n.pitch).collect();
            if cantus_score::hands::wide(pitches) {
                p.settings.staves = StaffChoice::Grand;
            }
        }
        p.notes.clear();
        p.techs.clear();
    }
    let mut c = job.run(&mut Builder::default());
    c.engraved.pages.truncate(1);
    if let Some(page) = c.engraved.pages.first_mut() {
        page.systems.truncate(1);
        if let Some(sys) = page.systems.first_mut() {
            // Only what stands left of the staves: the view draws those, across the pane.
            let left = |i: &cantus_score::Item| {
                let b = i.bounds();
                b[0] < sys.x0 + 0.05 && b[2] < sys.x0 + 2.0
            };
            page.list.items.retain(left);
            sys.items = (0, page.list.items.len());
        }
    }
    *cache = Some(c);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A job that panics is answered, and the newer one already waiting is still done.
    #[test]
    fn a_failed_job_does_not_take_the_next_with_it() {
        let (jobs, inbox) = channel::<u32>();
        let (outbox, done) = channel();
        let more = jobs.clone();
        jobs.send(1).unwrap();
        drop(jobs);
        let mut more = Some(more);
        serve(
            inbox,
            outbox,
            |j| *j,
            move |j| {
                // While the first runs, a newer edit asks; then no one is left to.
                if let Some(m) = more.take() {
                    m.send(2).unwrap();
                    panic!("the first job fails");
                }
                j * 10
            },
            || {},
        );
        assert_eq!(done.iter().collect::<Vec<_>>(), [Err(1), Ok(20)]);
    }
}
