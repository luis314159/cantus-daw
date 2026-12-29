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
use cantus_score::layout::{engrave, Format, LayoutOptions};
use cantus_score::source::Names;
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
        let song = Song {
            title: std::mem::take(&mut self.title),
            composer: std::mem::take(&mut self.composer),
            tempo: &self.tempo,
            key: self.song_key,
        };
        let mut s = with.build(&song, std::mem::take(&mut self.parts), self.range);
        arrange(&mut s, &self.sections, self.key.order);
        if self.key.lane {
            use cantus_core::notation::TabStaff;
            for p in s.parts.iter_mut() {
                if p.tab_staff == TabStaff::StaffAndTab {
                    p.tab_staff = TabStaff::Staff;
                }
            }
        }
        s
    }

    pub(crate) fn run(mut self, with: &mut Builder) -> Cached {
        let score = self.score(with);
        let engraved = engrave(
            &score,
            &LayoutOptions {
                format: self.format,
                text: score::measure(),
                header: matches!(self.format, Format::Pages(_)),
            },
        );
        Cached {
            key: self.key,
            score,
            engraved,
            names: self.names,
        }
    }
}

/// The thread that engraves, and what it was last asked for.
pub struct Engraver {
    jobs: Sender<Job>,
    done: Receiver<Cached>,
    asked: Option<CacheKey>,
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
                while let Ok(mut job) = inbox.recv() {
                    // Only the newest: what was asked before it is of an older edit.
                    while let Ok(newer) = inbox.try_recv() {
                        job = newer;
                    }
                    if outbox.send(job.run(&mut with)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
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
    if let Some(w) = app.score.engraver.as_ref() {
        while let Ok(c) = w.done.try_recv() {
            if c.key.same_view(&key) {
                *cache = Some(c);
            }
        }
    }
    if cache.as_ref().is_some_and(|c| c.key == key) {
        return true;
    }
    let asked = app.score.engraver.as_ref().and_then(|w| w.asked.as_ref());
    if asked == Some(&key) {
        return false;
    }
    let mut job = Job::new(app, key.clone(), format);
    // A thread that died (an engraving that panicked) is replaced for the next edit; the one
    // that killed it is not asked again, since `asked` holds it.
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
