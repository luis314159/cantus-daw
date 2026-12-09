//! r47:recorder — a recorder's takes survive a crash as a recording pass's do (ADR 0025 §8,
//! ADR 0182).
//!
//! A take being written is a WAV whose header its writer updates every half second
//! (`cantus_engine::fx::strip_rec_take`), so a crash leaves it readable to its last whole
//! frame (`recovery::repair_wav`). The session journal (`crate::recovery::Journal`) names it
//! from its first frame until an autosave or a save holds it: its file, its recorder and
//! where on the song it was played. At the next start the offer brings it back — onto its
//! recorder when the recovered project still has it, else as a recorded clip on a new
//! track where it was played — beside the passes' takes and the autosave.
//!
//! A take kept is in the project: an autosave is asked for at once (the interval waits for
//! nothing), and the journal lets it go once an autosave or a save of this revision landed.

use crate::app::CantusApp;
use cantus_core::fx::strip_rec::RecTake;
use cantus_core::{AudioSource, AudioSourceId, Command, EffectId, StripId, Ticks};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One take the journal holds until a file of the project does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JournalTake {
    pub path: PathBuf,
    pub strip: StripId,
    pub effect: EffectId,
    /// Where on the song its first frame was played (fractional ticks), if it was.
    #[serde(default)]
    pub at: Option<f64>,
    pub sample_rate: u32,
    /// Kept in the project (at `revision`): let go once an autosave or a save of it landed.
    #[serde(default)]
    pub kept: Option<u64>,
}

fn with(app: &mut CantusApp, f: impl FnOnce(&mut Vec<JournalTake>)) {
    let Some(s) = app.session.as_mut() else {
        return;
    };
    f(&mut s.journal.strip_takes);
    if let Err(e) = s.sync() {
        log::warn!("session journal: {e}");
    }
}

/// A take began to be written to `path`.
pub fn started(
    app: &mut CantusApp,
    path: &Path,
    strip: StripId,
    effect: EffectId,
    at: Option<f64>,
    rate: u32,
) {
    let t = JournalTake {
        path: path.to_path_buf(),
        strip,
        effect,
        at,
        sample_rate: rate,
        kept: None,
    };
    with(app, |l| l.push(t));
}

/// The take in `path` is in the project now: an autosave is asked for at once.
pub fn kept(app: &mut CantusApp, path: &Path) {
    let rev = app.bus.revision();
    with(app, |l| {
        for t in l.iter_mut().filter(|t| t.path == path) {
            t.kept = Some(rev);
        }
    });
    app.last_autosave = std::time::Instant::now()
        .checked_sub(app.autosave_interval())
        .unwrap_or(app.last_autosave);
}

/// A take that never entered the project (its file failed, or held nothing).
pub fn dropped(app: &mut CantusApp, path: &Path) {
    with(app, |l| l.retain(|t| t.path != path));
}

/// Once a frame: takes an autosave or a save now holds leave the journal.
pub fn tick(app: &mut CantusApp) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let held = |rev: u64| app.autosaved_revision >= rev || !app.bus.is_dirty();
    if !s
        .journal
        .strip_takes
        .iter()
        .any(|t| t.kept.is_some_and(held))
    {
        return;
    }
    let (saved, clean) = (app.autosaved_revision, !app.bus.is_dirty());
    with(app, |l| {
        l.retain(|t| !t.kept.is_some_and(|rev| saved >= rev || clean));
    });
}

/// A path as compared: separators and case folded (as `recovery_restore` compares).
fn key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// Whether a gone session's journal holds a take no file of the project holds (`held`
/// says which paths one does) and whose file is still on disk.
pub fn recoverable(list: &[JournalTake], held: &dyn Fn(&str) -> bool) -> bool {
    list.iter()
        .any(|t| !held(&key(&t.path)) && t.path.is_file())
}

/// Bring back the takes of a gone session that the restored project does not hold: onto
/// their recorder (one undo step each, as a take kept), else as recorded clips on new
/// tracks where they were played. Returns how many came back.
pub fn restore(app: &mut CantusApp, list: &[JournalTake]) -> usize {
    let mut n = 0;
    for t in list {
        let have = app
            .project()
            .audio_pool
            .iter()
            .any(|s| key(&app.audio_file(s)) == key(&t.path));
        if have || !t.path.is_file() {
            continue;
        }
        let Ok(frames) = crate::recovery::repair_wav(&t.path) else {
            continue;
        };
        if frames == 0 {
            continue;
        }
        if onto_recorder(app, t, frames) {
            n += 1;
            continue;
        }
        let at = Ticks(t.at.unwrap_or(0.0).round().max(0.0) as i64);
        n += app.import_audio_as(std::slice::from_ref(&t.path), at, None, true);
    }
    n
}

fn onto_recorder(app: &mut CantusApp, t: &JournalTake, frames: u64) -> bool {
    if app.project().effect(t.strip, t.effect).is_none() {
        return false;
    }
    let mut list = super::takes(app, t.strip, t.effect);
    let id = list.next;
    let source_id = AudioSourceId(app.bus.alloc_id());
    let name = super::take_name(app, t.strip, id);
    let source = AudioSource {
        id: source_id,
        name: name.clone(),
        path: t.path.to_string_lossy().into_owned(),
        sample_rate: t.sample_rate.max(1),
        channels: 2,
        frames,
        sha256: None,
        recorded: true,
    };
    list.list
        .push(RecTake::new(id, source_id, name, t.at, frames));
    list.next = id + 1;
    app.exec(Command::Batch {
        label_key: "cmd.strip_rec_keep".into(),
        commands: vec![
            Command::InsertAudioSource { source },
            super::set_takes(t.strip, t.effect, list),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::{AudioSourceId, EffectKind, EffectSlot, Project};

    fn wav(path: &Path, frames: usize) {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut w = hound::WavWriter::create(path, spec).unwrap();
        for i in 0..frames {
            let x = (i % 97) as f32 / 97.0 - 0.5;
            w.write_sample(x).unwrap();
            w.write_sample(-x).unwrap();
        }
        w.finalize().unwrap();
    }

    fn app_with_recorder() -> (CantusApp, StripId, EffectId) {
        let mut p = Project::new("journal");
        let t = p.make_track("Vox");
        let strip = t.strip.unwrap();
        p.tracks.push(t);
        let mut app = CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false);
        let rec = app.bus.new_effect(EffectKind::Recorder);
        let effect = rec.id;
        app.exec(Command::InsertEffect {
            strip,
            index: 0,
            slot: Box::new(rec),
        });
        (app, strip, effect)
    }

    #[test]
    fn a_gone_sessions_take_comes_back_onto_its_recorder_in_one_step() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("take.wav");
        wav(&path, 4_800);
        let (mut app, strip, effect) = app_with_recorder();
        let t = JournalTake {
            path: path.clone(),
            strip,
            effect,
            at: Some(1_920.5),
            sample_rate: 48_000,
            kept: None,
        };
        let list = vec![t.clone()];
        assert!(recoverable(&list, &|_| false), "its file is there");
        assert!(!recoverable(&list, &|k| k == key(&path)), "a file holds it");
        let depth = app.bus.history().len();
        assert_eq!(restore(&mut app, &list), 1);
        assert_eq!(app.bus.history().len(), depth + 1, "one undo step");
        let takes = super::super::takes(&app, strip, effect);
        assert_eq!(takes.list.len(), 1);
        assert_eq!(
            (takes.list[0].frames, takes.list[0].at),
            (4_800, Some(1_920.5))
        );
        // Brought back once: a second offer finds it in the pool.
        assert_eq!(restore(&mut app, &list), 0);
    }

    #[test]
    fn a_take_whose_recorder_is_gone_comes_back_on_a_track_of_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("orphan.wav");
        wav(&path, 2_400);
        let (mut app, strip, _) = app_with_recorder();
        let tracks = app.project().tracks.len();
        let t = JournalTake {
            path,
            strip,
            effect: EffectId(9_999_999),
            at: Some(960.0),
            sample_rate: 48_000,
            kept: None,
        };
        assert_eq!(restore(&mut app, &[t]), 1);
        assert_eq!(app.project().tracks.len(), tracks + 1, "a new track");
        let clip = &app.project().tracks.last().unwrap().clips[0];
        assert_eq!(clip.start, Ticks(960), "where it was played");
    }

    // --- r47 fix pass: the takes a recorder keeps stay in their own project ------------

    /// A recorder holding one take (brought back from a file), and the take's source.
    fn app_with_take(dir: &Path) -> (CantusApp, StripId, EffectId, AudioSourceId) {
        let path = dir.join("take.wav");
        wav(&path, 4_800);
        let (mut app, strip, effect) = app_with_recorder();
        let t = JournalTake {
            path,
            strip,
            effect,
            at: Some(0.0),
            sample_rate: 48_000,
            kept: None,
        };
        assert_eq!(restore(&mut app, &[t]), 1);
        let source = super::super::takes(&app, strip, effect).list[0].source;
        (app, strip, effect, source)
    }

    /// Another project opened in the same window (the clipboard outlives it).
    fn open_other(app: &mut CantusApp) -> StripId {
        let mut other = Project::new("other");
        let t = other.make_track("Gtr");
        let to = t.strip.unwrap();
        other.tracks.push(t);
        app.replace_project(other);
        to
    }

    #[test]
    fn a_recorder_pasted_into_another_project_starts_empty() {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, strip, effect, _) = app_with_take(dir.path());
        app.copy_insert(strip, effect);
        app.duplicate_insert(strip, effect);
        let copy = app.project().effects_of(strip).unwrap().last().unwrap();
        assert!(copy.spec.takes.is_none(), "a duplicate starts empty too");
        let to = open_other(&mut app);
        assert_eq!(app.paste_inserts(to), 1);
        let pasted = app.project().effects_of(to).unwrap().last().unwrap();
        assert_eq!(pasted.spec.kind, EffectKind::Recorder);
        assert!(
            pasted.spec.takes.is_none(),
            "the takes stay in their project"
        );
    }

    #[test]
    fn an_insert_whose_takes_name_another_projects_files_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, strip, effect, _) = app_with_take(dir.path());
        let mut slot = app.project().effect(strip, effect).unwrap().clone();
        let to = open_other(&mut app);
        slot.id = app.bus.new_effect(EffectKind::Recorder).id;
        let depth = app.bus.history().len();
        let insert = |slot: &EffectSlot| Command::InsertEffect {
            strip: to,
            index: 0,
            slot: Box::new(slot.clone()),
        };
        assert!(!app.exec(insert(&slot)), "its file is not in this pool");
        assert_eq!(app.bus.history().len(), depth);
        // Swapped in for another insert: the same.
        let plain = app.bus.new_effect(EffectKind::Recorder);
        let plain_id = plain.id;
        assert!(app.exec(insert(&plain)));
        assert!(!app.exec(Command::ReplaceEffect {
            strip: to,
            effect: plain_id,
            slot: Box::new(slot.clone()),
        }));
        // Takes on a unit that is not a recorder: refused whatever they name.
        let mut eq = app.bus.new_effect(EffectKind::Eq);
        eq.spec.takes = Some(Box::default());
        assert!(!app.exec(insert(&eq)));
        // Its settings without the takes go in.
        slot.spec.takes = None;
        assert!(app.exec(insert(&slot)));
    }

    #[test]
    fn a_takes_file_is_never_counted_unused() {
        let dir = tempfile::tempdir().unwrap();
        let (mut app, _, _, source) = app_with_take(dir.path());
        // A file nothing plays, after the take's in the pool.
        let mut p = app.project().clone();
        let mut spare = p.audio_source(source).unwrap().clone();
        spare.id = AudioSourceId(p.alloc_id());
        spare.name = "spare".into();
        let spare_id = spare.id;
        p.audio_pool.push(spare);
        assert_eq!(crate::comping::unused_sources(&p, &p), vec![spare_id]);
        app.replace_project(p);
        assert!(app.exec(Command::RemoveAudioSource { id: spare_id }));
        assert!(
            !app.exec(Command::RemoveAudioSource { id: source }),
            "what it would have stopped at"
        );
        assert!(
            app.project().audio_source(source).is_some(),
            "the take's file stays"
        );
        assert!(app.project().audio_source(spare_id).is_none());
    }

    #[test]
    fn a_recorder_on_a_frozen_strip_says_it_records_nothing() {
        let (mut app, strip, effect) = app_with_recorder();
        assert!(!super::super::frozen(&app, strip));
        let mut p = app.project().clone();
        p.strip_mut(strip).unwrap().frozen = Some(cantus_core::freeze::Frozen {
            content: "a".repeat(64),
        });
        app.replace_project(p);
        assert!(super::super::frozen(&app, strip));
        assert_eq!(
            super::super::slot_words(&app, strip, effect),
            crate::i18n::t("strip_recorder.slot.frozen")
        );
        assert!(
            super::super::live_ring(&app, effect).is_none(),
            "record and arm do nothing"
        );
    }
}
