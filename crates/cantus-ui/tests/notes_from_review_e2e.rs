//! Round 50, ADR 0191 — what the review of the layers found outside a recording, in the app:
//! what a layer's bounce holds, and the header's mark, which is a part of the header and not a
//! button laid over it.

mod paths_rig;

use cantus_core::notes_from::NotesFrom;
use cantus_core::*;
use cantus_ui::bounce::{Plan, Range, Through};
use egui::{pos2, Modifiers, Rect};
use paths_rig::*;
use std::time::{Duration, Instant};

fn phrase(p: &mut Project, track: TrackId, at: i64) {
    let mut c = p.make_clip("phrase", Ticks::beats(at), Ticks::beats(2));
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks::beats(1), 60, 100));
    p.track_mut(track).unwrap().clips.push(c);
}

/// *Chords* on its own strip, and as many layers of it as asked on one strip, *Layers*.
fn song(layers: usize) -> (Project, TrackId, Vec<TrackId>, StripId) {
    let mut p = Project::new("layers");
    p.tempo_bpm = 120.0;
    p.loop_enabled = false;
    let mut a = p.make_track("Chords");
    let own = p.make_strip("Chords");
    a.strip = Some(own.id);
    p.strips.push(own);
    let source = a.id;
    p.tracks.push(a);
    let bus = p.make_strip("Layers");
    let strip = bus.id;
    p.strips.push(bus);
    let mut ids = Vec::new();
    for i in 0..layers {
        let mut t = p.make_track(format!("Layer {i}"));
        t.strip = Some(strip);
        t.notes_from = Some(NotesFrom::of(source));
        ids.push(t.id);
        p.tracks.push(t);
    }
    (p, source, ids, strip)
}

fn rig(p: Project) -> Rig {
    let (mut r, proc_) = Rig::with_engine(p);
    // Nothing plays: what is heard here is rendered.
    drop(proc_);
    r.app.engine.frozen.set_app_dir(r.dir.join("renders"));
    r.app.path = Some(r.dir.join("song.cantus"));
    r.idle(3);
    r
}

fn settle(r: &mut Rig) {
    let t0 = Instant::now();
    loop {
        r.idle(1);
        if !r.app.freeze.busy() {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(120), "it never ended");
        std::thread::sleep(Duration::from_millis(5));
    }
    r.idle(1);
}

/// The loudest sample of `track`'s audio clips, read from the files they play.
fn loudest(r: &Rig, track: TrackId) -> f32 {
    let p = r.app.project();
    let mut peak = 0.0f32;
    for c in &p.track(track).unwrap().clips {
        let source = c.audio.as_ref().expect("a bounce is audio").source;
        let path = p.audio_pool.iter().find(|s| s.id == source).unwrap();
        let path = r.dir.join(&path.path);
        let mut f = hound::WavReader::open(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        for s in f.samples::<f32>().map_while(Result::ok) {
            peak = peak.max(s.abs());
        }
    }
    peak
}

/// A strip whose tracks play only what they take from a track elsewhere said there was nothing
/// to bounce; with clips of their own beside it, the render left the taken notes out.
#[test]
fn a_strip_of_layers_bounces_what_they_take() {
    let (mut p, a, layers, strip) = song(2);
    phrase(&mut p, a, 0);
    let mut r = rig(p);
    let steps = r.app.bus.history().len();
    let tracks = r.app.project().tracks.len();
    r.app.bounce_strip(strip);
    assert_eq!(
        r.app.bus.history().len(),
        steps + 1,
        "written in both, one step: {}",
        r.app.status.text
    );
    for id in &layers {
        let t = r.app.project().track(*id).unwrap();
        assert_eq!((t.clips.len(), t.notes_from), (1, None));
    }
    settle(&mut r);
    let p = r.app.project();
    assert_eq!(p.tracks.len(), tracks + 1, "{}", r.app.status.text);
    let made = p.tracks.iter().find(|t| t.is_audio()).unwrap().id;
    assert!(loudest(&r, made) > 0.01, "and it is heard");
    assert!(!r.app.project().track(a).unwrap().muted, "the source stays");
}

/// A layer with a part of its own whose source plays nothing in the arrangement — empty, or
/// with its clips in the session — is bounced like any other track.
#[test]
fn a_layer_with_its_own_part_is_bounced_whatever_its_source_holds() {
    for session in [false, true] {
        let (mut p, a, layers, _) = song(1);
        phrase(&mut p, layers[0], 0);
        if session {
            let scene = session::SceneId(p.alloc_id());
            p.session.scenes.push(session::Scene::new(scene, ""));
            let c = p.make_clip("loop", Ticks::ZERO, Ticks::beats(2));
            p.track_mut(a).unwrap().slots.push(session::Slot {
                scene,
                clip: Some(session::SessionClip::new(c)),
                stop: true,
            });
        }
        let mut r = rig(p);
        let tracks = r.app.project().tracks.len();
        r.app.bounce(Plan {
            track: layers[0],
            through: Through::Source,
            range: Range::Track,
        });
        settle(&mut r);
        let now = r.app.project().tracks.len();
        assert_eq!(now, tracks + 1, "{session}: {}", r.app.status.text);
    }
}

/// The render hears the notes written into the layer, not the track they came from: that one
/// may be armed.
#[test]
fn an_armed_source_does_not_keep_its_layer_from_a_bounce() {
    let (mut p, a, layers, strip) = song(1);
    phrase(&mut p, a, 0);
    p.track_mut(a).unwrap().armed = true;
    for whole in [false, true] {
        let mut r = rig(p.clone());
        let tracks = r.app.project().tracks.len();
        if whole {
            r.app.bounce_strip(strip);
        } else {
            r.app.bounce(Plan {
                track: layers[0],
                through: Through::Inserts,
                range: Range::Track,
            });
        }
        settle(&mut r);
        let now = r.app.project().tracks.len();
        assert_eq!(now, tracks + 1, "{whole}: {}", r.app.status.text);
    }
}

fn mark(r: &Rig, t: TrackId) -> Rect {
    let hits = r.app.arrangement.header_hits();
    let h = hits.iter().find(|h| h.track == t).expect("its header");
    h.from.expect("its mark")
}

/// The mark took every press on it: no menu on a right click, no drag, and Ctrl+click opened
/// the list.
#[test]
fn the_mark_is_part_of_its_header() {
    let (p, a, layers, _) = song(2);
    let (one, two) = (layers[0], layers[1]);
    let mut r = rig(p);
    r.app.select_track(a);
    r.idle(2);
    // Ctrl and Shift choose tracks there as anywhere on the header.
    r.mods = Modifiers::COMMAND | Modifiers::CTRL;
    r.click(mark(&r, two).center());
    r.mods = Modifiers::NONE;
    r.idle(1);
    let mut chosen = r.app.track_selection();
    chosen.sort_unstable();
    assert_eq!(chosen, [a, two]);
    assert!(r.app.notes_from.menu.is_none());
    r.app.select_track(a);
    r.idle(1);
    r.mods = Modifiers::SHIFT;
    r.click(mark(&r, two).center());
    r.mods = Modifiers::NONE;
    r.idle(1);
    assert_eq!(r.app.track_selection().len(), 3, "the run between");
    assert!(r.app.notes_from.menu.is_none());
    // A right click is the track's menu.
    r.right_click(mark(&r, one).center());
    r.idle(2);
    r.must("Add a layer…");
    assert!(r.app.notes_from.menu.is_none());
    r.key(egui::Key::Escape, Modifiers::NONE);
    r.idle(2);
    // Dragged by it, the track moves.
    let row = |r: &Rig, t: TrackId| {
        let hits = r.app.arrangement.header_hits();
        hits.iter().find(|h| h.track == t).unwrap().row
    };
    let (from, to) = (mark(&r, two).center(), row(&r, a).top() + 3.0);
    r.drag(from, pos2(from.x, to));
    r.idle(2);
    assert_eq!(r.app.project().tracks[0].id, two);
    assert!(r.app.notes_from.menu.is_none());
    // And a plain click opens the list, the selection as it was.
    r.app.select_track(a);
    r.idle(1);
    r.click(mark(&r, one).center());
    r.idle(1);
    assert_eq!(r.app.notes_from.menu.map(|m| m.0), Some(one));
    assert_eq!(r.app.selected_track, Some(a));
}

/// Open, the list keeps to its mark as the arrangement moves under it.
#[test]
fn the_list_follows_its_mark() {
    let (p, _, layers, _) = song(30);
    let mut r = rig(p);
    let one = layers[3];
    r.click(mark(&r, one).center());
    r.idle(2);
    let before = mark(&r, one);
    let anchor = |r: &Rig| r.app.notes_from.menu.expect("open").1;
    assert_eq!(anchor(&r), before);
    // The wheel over the tracks, away from the list.
    let at = pos2(r.size.x * 0.6, before.center().y);
    r.wheel(at, -1.0, Modifiers::NONE);
    r.idle(20);
    let after = mark(&r, one);
    assert!(
        (after.top() - before.top()).abs() > 4.0,
        "the arrangement moved: {before:?} {after:?}"
    );
    assert!((anchor(&r).min - after.min).length() < 1.0);
}
