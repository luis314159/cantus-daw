//! The groove library end to end (round 46, ADR 0178), on the boot path: an app made by
//! `CantusApp::assemble` with the real engine handle.
//!
//! - A groove found by style is previewed (rendered through the drum track's chain, not
//!   silent), dropped on a Tympanum track the way the panel's drop lands it — one undo step
//!   — and the song rendered offline: every loud stroke of the groove starts where its tick
//!   is at the song's tempo.
//! - On a General MIDI track the same groove writes General MIDI's keys.
//! - A clip saved as a groove survives a restart and places in a second project.
//! - A `.mid` written by another program imports as one of the user's grooves.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder, which the
//! restart reads again.

use cantus_core::drumgroove::{DrumGroove, Role, SectionKind};
use cantus_core::drumgroove_lib::Filter;
use cantus_core::*;
use cantus_engine::{render, EngineHandle, Processor, RenderOptions};
use cantus_ui::app::Files;
use cantus_ui::views::grooves::{land, Landing};
use cantus_ui::CantusApp;
use std::path::Path;
use std::time::Duration;

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// One test at a time: they share the data folder and the user's library in it.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A song at 100 BPM with a Tympanum track and a General MIDI kit track.
fn song() -> (Project, TrackId, TrackId) {
    let mut p = Project::new("Grooves");
    p.tempo_bpm = 100.0;
    let mut t = p.make_track("Drums");
    t.instrument = cantus_ui::grooves::tympanum_spec();
    let tymp = t.id;
    p.tracks.push(t);
    let mut g = p.make_track("GM kit");
    g.instrument = InstrumentSpec::default();
    let gm = g.id;
    p.tracks.push(g);
    (p, tymp, gm)
}

fn boot(p: Project) -> (CantusApp, Processor) {
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    (app, proc_)
}

fn render_song(app: &mut CantusApp, end: Ticks) -> Vec<f32> {
    let p = app.project().clone();
    let snap = app.engine.compile_for_render(&p, 1);
    render(
        snap,
        &RenderOptions {
            end: Some(end),
            tail_seconds: 0.3,
            ..Default::default()
        },
    )
    .unwrap()
    .samples
}

/// The energy of the mono sum in 1 ms windows.
fn envelope(x: &[f32]) -> Vec<f32> {
    let w = 48;
    (0..x.len() / 2 / w)
        .map(|i| {
            let s: f32 = (i * w..(i + 1) * w)
                .map(|f| (x[f * 2] + x[f * 2 + 1]).powi(2))
                .sum();
            s / w as f32
        })
        .collect()
}

fn find_rock_verse(app: &mut CantusApp) -> DrumGroove {
    let lib = app.groove_lib();
    let f = Filter {
        style: Some("rock".into()),
        kind: Some(SectionKind::Verse),
        ..Filter::default()
    };
    let found = lib.search(&f);
    assert!(
        found.len() >= 2,
        "the rock verses are found by style and kind"
    );
    found
        .into_iter()
        .find(|g| g.id == "rock/verse-a")
        .expect("rock/verse-a")
        .clone()
}

#[test]
fn a_groove_found_previewed_and_dropped_on_a_tympanum_track_plays_on_its_ticks() {
    let _t = turn();
    let (p, tymp, gm) = song();
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    // The preview: through the drum track's own chain, at the song's tempo.
    app.select_track(tymp);
    app.preview_groove(&g, None);
    assert!(
        app.finish_groove_preview(Duration::from_secs(120)),
        "the preview renders"
    );
    assert_eq!(app.grooves.preview.renders, 1);
    let heard = app
        .grooves
        .preview
        .sample
        .clone()
        .expect("a render to hear");
    assert!(
        heard.frames.iter().any(|x| x.abs() > 1e-3),
        "the preview sounds"
    );
    assert!(app.grooves.preview.is_on(&g.id));
    app.preview_groove(&g, None);
    assert!(
        app.grooves.preview.playing.is_none(),
        "a click again stops it"
    );
    // The drop: one undo step.
    let steps = app.bus.history().len();
    let bar = Ticks(3840);
    let at = bar * 2;
    assert!(land(
        &mut app,
        &g,
        &Landing::Track(tymp, at, egui::Rect::NOTHING)
    ));
    assert_eq!(app.bus.history().len(), steps + 1, "one undo step");
    let t = app.project().track(tymp).unwrap();
    assert_eq!(t.clips.len(), 1);
    let clip = &t.clips[0];
    assert_eq!((clip.start, clip.length), (at, g.length));
    assert_eq!(
        clip.notes.len(),
        g.hits.len(),
        "every hit on the studio kit"
    );
    // Rendered: each loud stroke starts where its tick is at 100 BPM.
    let x = render_song(&mut app, at + g.length);
    let env = envelope(&x);
    let ms_per_tick = 60_000.0 / (100.0 * PPQ as f64);
    let mut checked = 0;
    let mut prev = -1000.0;
    for h in g
        .hits
        .iter()
        .filter(|h| matches!(h.role, Role::Kick | Role::Snare))
    {
        let ms = (at.0 + h.time().0.max(0)) as f64 * ms_per_tick;
        if h.velocity < 90 || ms - prev < 60.0 {
            prev = ms;
            continue;
        }
        prev = ms;
        let i = ms.round() as usize;
        let before = env[i.saturating_sub(8)..i.saturating_sub(2)]
            .iter()
            .cloned()
            .fold(0.0, f32::max);
        let after = env[i..(i + 6).min(env.len())]
            .iter()
            .cloned()
            .fold(0.0, f32::max);
        assert!(
            after > before * 2.0 && after > 1e-5,
            "{h:?} at {ms:.1} ms: {before} → {after}"
        );
        // And nothing rose a few milliseconds earlier.
        let early = env[i.saturating_sub(14)..i.saturating_sub(4)]
            .iter()
            .cloned()
            .fold(0.0, f32::max);
        assert!(
            after > early * 2.0,
            "{h:?} sounds late or early: {early} → {after}"
        );
        checked += 1;
    }
    assert!(checked >= 4, "{checked} strokes checked");
    // Undone, to the bit: the song is silent again.
    app.undo();
    assert!(app.project().track(tymp).unwrap().clips.is_empty());
    // On the General MIDI track: General MIDI's keys.
    assert!(land(
        &mut app,
        &g,
        &Landing::Track(gm, Ticks::ZERO, egui::Rect::NOTHING)
    ));
    let c = &app.project().track(gm).unwrap().clips[0];
    let mut keys: Vec<u8> = c.notes.iter().map(|n| n.pitch).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut want: Vec<u8> = g.hits.iter().map(|h| h.role.gm_key()).collect();
    want.sort_unstable();
    want.dedup();
    assert_eq!(keys, want);
    // Into the clip being edited (a drop on the piano roll or the drum grid), from bar 3 of
    // its own content: every hit again, one undo step.
    let gclip = app.project().track(gm).unwrap().clips[0].id;
    let before = app.project().track(gm).unwrap().clips[0].notes.len();
    let steps = app.bus.history().len();
    assert!(land(
        &mut app,
        &g,
        &Landing::Clip(gm, gclip, Ticks(3840 * 2))
    ));
    assert_eq!(app.bus.history().len(), steps + 1);
    let c = &app.project().track(gm).unwrap().clips[0];
    assert_eq!(c.notes.len(), before + g.hits.len());
    assert!(c.notes.iter().any(|n| n.start >= Ticks(3840 * 2)));
    assert_eq!(
        c.length,
        Ticks(3840 * 2) + g.length,
        "the clip grew to hold it"
    );
    // A new Tympanum track: one undo step too.
    let steps = app.bus.history().len();
    let n = app.project().tracks.len();
    assert!(land(
        &mut app,
        &g,
        &Landing::NewTrack(Ticks::ZERO, egui::Rect::NOTHING)
    ));
    assert_eq!(app.project().tracks.len(), n + 1);
    assert_eq!(app.bus.history().len(), steps + 1);
    app.undo();
    assert_eq!(app.project().tracks.len(), n);
}

#[test]
fn a_clip_saved_as_a_groove_survives_a_restart_and_places_in_a_second_project() {
    let _t = turn();
    let (mut p, tymp, _) = song();
    let mut c = p.make_clip("Beat", Ticks::ZERO, Ticks(3840));
    for (start, key, vel) in [
        (0, 36, 110),
        (960, 38, 100),
        (1925, 36, 90),
        (2880, 38, 104),
        (480, 42, 70),
    ] {
        let n = p.make_note(Ticks(start), Ticks(120), key, vel);
        c.notes.push(n);
    }
    let cid = c.id;
    p.tracks
        .iter_mut()
        .find(|t| t.id == tymp)
        .unwrap()
        .clips
        .push(c);
    let (mut app, _proc) = boot(p);
    cantus_ui::views::grooves_save::ask_from_clip(&mut app, tymp, cid, false);
    let mut st = app.grooves.save.take().expect("the panel asks");
    st.name = "My beat".into();
    st.tags = "test saved".into();
    let saved = cantus_ui::views::grooves_save::commit(&mut app, st).expect("saved");
    assert!(saved.id.starts_with("mine/"));
    drop(app);
    // A restart, a second project.
    let (p2, t2, _) = song();
    let (mut app2, _proc2) = boot(p2);
    let g = app2
        .groove(&saved.id)
        .expect("the saved groove is in the library after a restart");
    assert_eq!(g.name, "My beat");
    assert_eq!(g.hits.len(), 5);
    assert!(app2.place_groove(&g, t2, Ticks::ZERO).is_some());
    let notes = &app2.project().track(t2).unwrap().clips[0].notes;
    let got: Vec<(i64, u8, u8)> = notes
        .iter()
        .map(|n| (n.start.0, n.pitch, n.velocity))
        .collect();
    assert!(
        got.contains(&(1925, 36, 90)),
        "the played feel kept: {got:?}"
    );
    assert!(got.contains(&(960, 38, 100)));
    let _ = cantus_ui::grooves::delete_user(&cantus_ui::grooves::user_dir(), &saved.id);
}

#[test]
fn a_mid_written_by_another_program_imports_as_one_of_the_user_s_grooves() {
    let _t = turn();
    let (p, _, _) = song();
    let (mut app, _proc) = boot(p);
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cantus-project/tests/outside/mido-drums.mid");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Outside groove.mid");
    std::fs::copy(&src, &path).unwrap();
    cantus_ui::views::grooves_save::import_mid(&mut app, &path);
    let g = app
        .grooves
        .user
        .iter()
        .find(|g| g.name == "Outside groove")
        .cloned()
        .expect("imported");
    assert_eq!(g.hits.iter().filter(|h| h.role == Role::Kick).count(), 3);
    assert_eq!(app.grooves.selected.as_deref(), Some(g.id.as_str()));
    let _ = cantus_ui::grooves::delete_user(&cantus_ui::grooves::user_dir(), &g.id);
}

#[test]
fn the_preview_plays_through_the_drum_track_chosen_in_its_list() {
    use cantus_ui::views::grooves::Through;
    let _t = turn();
    let (mut p, tymp, _) = song();
    let mut kit = p.make_track("Pulsus kit");
    kit.instrument = InstrumentSpec::Pulsus(cantus_core::pads::PulsusParams::studio());
    let pulsus = kit.id;
    p.tracks.push(kit);
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    // By default: the selected drum track.
    app.select_track(tymp);
    assert_eq!(app.groove_preview_track(), Some(tymp));
    app.preview_groove(&g, None);
    assert!(app.finish_groove_preview(Duration::from_secs(120)));
    let on_tympanum = app.grooves.preview.sample.clone().unwrap();
    // Another drum track chosen in the list while the groove plays: heard again, through it.
    app.set_groove_preview_through(Through::Track(pulsus));
    assert_eq!(app.groove_preview_track(), Some(pulsus));
    assert!(app.grooves.preview.is_on(&g.id), "the groove plays on");
    assert!(app.finish_groove_preview(Duration::from_secs(120)));
    assert_eq!(app.grooves.preview.renders, 2);
    let on_pulsus = app.grooves.preview.sample.clone().unwrap();
    assert!(
        on_pulsus.frames.iter().any(|x| x.abs() > 1e-3),
        "Pulsus sounds"
    );
    assert_ne!(
        on_tympanum.frames, on_pulsus.frames,
        "another chain, another sound"
    );
    // What it rendered: the groove on the Pulsus track alone, whatever is selected.
    let (pp, _, target) =
        cantus_ui::grooves::preview_project(app.project(), app.groove_preview_track(), &g);
    assert_eq!(target, pulsus);
    assert_eq!(pp.track(pulsus).unwrap().clips.len(), 1);
    assert!(pp.track(tymp).unwrap().clips.is_empty());
    // A track that is not a drum track is never chosen; a new Tympanum on request.
    app.set_groove_preview_through(Through::Fresh);
    assert_eq!(app.groove_preview_track(), None);
    app.stop_groove_preview();
}

/// Review r46 C2: a groove dropped into a clip that does not repeat grows it — but never
/// into the next clip on the track: it stops at the neighbour, what did not fit is left out
/// and said, and the neighbour is untouched.
#[test]
fn a_clip_grows_to_hold_a_groove_but_never_into_the_next_clip() {
    let _t = turn();
    let (mut p, tymp, _) = song();
    let bar = Ticks(3840);
    let first = p.make_clip("Verse", Ticks::ZERO, bar);
    let next = p.make_clip("Fill", bar, bar);
    let (first_id, next_id) = (first.id, next.id);
    let t = p.tracks.iter_mut().find(|t| t.id == tymp).unwrap();
    t.clips.push(first);
    t.clips.push(next);
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    assert_eq!(g.length, Ticks(3840 * 2), "a two-bar groove");
    let steps = app.bus.history().len();
    assert!(land(
        &mut app,
        &g,
        &Landing::Clip(tymp, first_id, Ticks::ZERO)
    ));
    assert_eq!(app.bus.history().len(), steps + 1, "one undo step");
    let tr = app.project().track(tymp).unwrap();
    let c = tr.clip(first_id).unwrap();
    assert_eq!(c.length, bar, "stopped at the next clip");
    assert!(!c.notes.is_empty());
    assert!(
        c.notes.iter().all(|n| n.start < bar),
        "nothing past its end"
    );
    let n = tr.clip(next_id).unwrap();
    assert_eq!((n.start, n.length), (bar, bar));
    assert!(n.notes.is_empty(), "the neighbour untouched");
    let said = app.grooves.note.clone().unwrap_or_default();
    assert!(said.contains("4 beats"), "{said:?}");
    // With room after it (the neighbour gone), the clip grows to hold the whole groove.
    app.undo();
    let steps = app.bus.history().len();
    assert!(app.exec(Command::RemoveClip {
        track: tymp,
        clip: next_id
    }));
    assert_eq!(app.bus.history().len(), steps + 1);
    assert!(land(
        &mut app,
        &g,
        &Landing::Clip(tymp, first_id, Ticks::ZERO)
    ));
    let c = app
        .project()
        .track(tymp)
        .unwrap()
        .clip(first_id)
        .unwrap()
        .clone();
    assert_eq!(c.length, g.length, "grew to hold it");
    assert_eq!(c.notes.len(), g.hits.len());
}

/// Review r46 A4 and A5: the preview renders at one tempo — the song's at the playhead,
/// the tempo track taken out (the loop is the render's own length) — and is heard through
/// the drum track's chain whatever the mixer's solo and mute.
#[test]
fn the_preview_keeps_one_tempo_and_sounds_through_a_muted_or_unsoloed_strip() {
    let _t = turn();
    let (mut p, tymp, gm) = song();
    p.tempo_points = vec![
        cantus_core::tempo::TempoPoint {
            tick: Ticks::ZERO,
            bpm: 100.0,
            ramp: false,
        },
        cantus_core::tempo::TempoPoint {
            tick: Ticks(3840),
            bpm: 160.0,
            ramp: false,
        },
    ];
    let strip_of = |p: &Project, t: TrackId| p.track(t).unwrap().strip.expect("a strip");
    let (drum_strip, gm_strip) = (strip_of(&p, tymp), strip_of(&p, gm));
    for s in &mut p.strips {
        if s.id == drum_strip {
            s.muted = true;
        }
        if s.id == gm_strip {
            s.soloed = true;
        }
    }
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    assert!(
        (app.groove_preview_bpm() - 100.0).abs() < 1e-9,
        "at the playhead"
    );
    let (pp, end, target) = cantus_ui::grooves::preview_project_at(
        app.project(),
        Some(tymp),
        &g,
        app.groove_preview_bpm(),
    );
    assert_eq!(target, tymp);
    assert!(pp.tempo_points.is_empty() && pp.metre_changes.is_empty());
    assert_eq!(pp.tempo_bpm, 100.0);
    assert!(pp.strips.iter().all(|s| !s.muted && !s.soloed));
    assert!(pp.tracks.iter().all(|t| t.muted == (t.id != tymp)));
    // Heard: the render is not silent, and one pass is the render's whole length.
    app.select_track(tymp);
    app.preview_groove(&g, Some(tymp));
    assert!(app.finish_groove_preview(Duration::from_secs(120)));
    app.poll_groove_preview();
    let s = app.grooves.preview.sample.clone().expect("rendered");
    assert!(
        s.frames.iter().any(|x| x.abs() > 1e-3),
        "heard through a muted strip with another soloed"
    );
    let secs = s.len_frames() as f64 / s.rate as f64;
    let pass = app.grooves.preview.pass_seconds().expect("heard");
    assert!((pass - secs).abs() < 1e-9, "{pass} vs {secs}");
    let at_100 = end.0 as f64 / 960.0 * 60.0 / 100.0;
    assert!(
        secs >= at_100 - 1e-3,
        "{secs} s for {at_100} s of groove at 100 BPM"
    );
    assert!(secs < at_100 + 2.0, "{secs} s: not the tempo track's");
    app.stop_groove_preview();
}

/// Review r46 A3: one owner of the audition voice — whoever starts takes it, and the one
/// that held it is told: the groove's state stops when a sample is auditioned; a sample's
/// stop never silences the groove that took the voice since; the browser's level is only
/// the sample's.
#[test]
fn the_audition_voice_has_one_owner_at_a_time() {
    use cantus_ui::audition_voice::Voice;
    let _t = turn();
    let (p, tymp, _) = song();
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    app.preview_groove(&g, Some(tymp));
    assert!(app.holds_audition_voice(Voice::Groove));
    assert!(app.finish_groove_preview(Duration::from_secs(120)));
    app.poll_groove_preview();
    assert!(app.grooves.preview.is_on(&g.id));
    // A sample auditioned: the voice is the browser's, the groove's state stopped and it
    // is never looped again.
    let wav = data().join("grooves-voice.wav");
    std::fs::write(&wav, b"RIFF").unwrap();
    app.audition_sample(&wav);
    assert!(app.holds_audition_voice(Voice::Sample));
    assert!(app.grooves.preview.playing.is_none());
    assert!(
        !app.poll_groove_preview(),
        "no loop after another took the voice"
    );
    // The groove again: the sample's wait is dropped; the sample's stop leaves it playing.
    app.preview_groove(&g, Some(tymp));
    assert!(app.holds_audition_voice(Voice::Groove));
    assert!(app.samples.preview.pending.is_none());
    app.stop_audition();
    assert!(app.holds_audition_voice(Voice::Groove));
    assert!(
        app.grooves.preview.is_on(&g.id),
        "a sample's stop is the sample's"
    );
    app.set_audition_level();
    assert!(app.holds_audition_voice(Voice::Groove));
    // A preset auditioned on the preset browser would take it the same way; the groove's
    // own stop frees it.
    app.stop_groove_preview();
    assert!(app.holds_audition_voice(Voice::Free));
    let _ = std::fs::remove_file(wav);
}

/// Review r46 A2: the transport's Stop and another project stop the preview; a new project
/// forgets the track it was heard on (its ids start again).
#[test]
fn stop_and_another_project_stop_the_preview() {
    use cantus_ui::views::grooves::Through;
    let _t = turn();
    let (p, tymp, _) = song();
    let (mut app, _proc) = boot(p);
    let g = find_rock_verse(&mut app);
    app.preview_groove(&g, Some(tymp));
    assert!(app.grooves.preview.playing.is_some());
    app.stop();
    assert!(app.grooves.preview.playing.is_none(), "Stop");
    app.set_groove_preview_through(Through::Track(tymp));
    app.preview_groove(&g, None);
    assert!(app.grooves.preview.playing.is_some());
    app.replace_project(song().0);
    assert!(app.grooves.preview.playing.is_none(), "another project");
    assert_eq!(app.grooves.through, Through::Selected);
}
