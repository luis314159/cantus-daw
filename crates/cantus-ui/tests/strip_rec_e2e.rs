//! r47:recorder — the recorder on the strip end to end (ADR 0182), the way a user reaches
//! it: the app made by `CantusApp::assemble`, a fake interface the engine reports as a real
//! one (`EngineHandle::attach_fake_input`), the recorder's own window and its keys clicked.
//!
//! - A take recorded on the face while the song plays (*Record*, then *Stop*) holds the
//!   strip's input to the sample; *To arrangement* places it as a plain clip in one undo
//!   step, and played back the clip is, frame for frame, what was heard live at the same
//!   song frame — the take lands where it was played.
//! - The agent's tools list the recorder and its take, and send it through the strip (the
//!   new track plays into the recorder's strip) or lay it on a track at a position: one
//!   undo step each.
//! - A take's tab dragged onto a track's lane lands there, at the tick under the pointer.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_mcp::client::TestClient;
use cantus_mcp::Answer;
use cantus_ui::app::Files;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_fold::PaneAt;
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};
use serde_json::{json, Value};
use std::path::Path;

const CH: usize = 2;
const SR: f64 = 48_000.0;
const BLOCK: usize = 480;

/// Input frame `f` of channel 0, exact in f32 and unique (channel 1 is silent).
fn val(f: u64) -> f32 {
    (f + 1) as f32 / 16_777_216.0
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    proc: Processor,
    ring: rtrb::Producer<f32>,
    t: f64,
    /// Whether the interface's input is fed this frame.
    feeding: bool,
    /// Input frames pushed so far.
    fed: u64,
    /// What the engine played, interleaved stereo, every frame.
    heard: Vec<f32>,
}

fn data() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    d
}

fn boot(dir: &Path, p: Option<Project>) -> Rig {
    std::env::set_var("CANTUS_DATA_DIR", dir);
    let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut proc) = EngineHandle::manual(SR);
    let mut app = CantusApp::assemble(&ctx, files, p, engine, None, None, None, false);
    app.workflow.start.close();
    let (ring, consumer) = rtrb::RingBuffer::<f32>::new(SR as usize * CH);
    app.engine
        .attach_fake_input(&mut proc, consumer, CH, "Fake 2");
    let mut r = Rig {
        app,
        ctx,
        proc,
        ring,
        t: 0.0,
        feeding: false,
        fed: 0,
        heard: Vec::new(),
    };
    r.frames(4);
    r
}

impl Rig {
    /// One frame of the app, the engine running a block beside it.
    fn frame_with(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
        self.t += 1.0 / 60.0;
        if self.feeding {
            for _ in 0..BLOCK {
                let _ = self.ring.push(val(self.fed));
                let _ = self.ring.push(0.0);
                self.fed += 1;
            }
        }
        let mut audio = vec![0f32; BLOCK * 2];
        self.proc.process(&mut audio, 2);
        self.heard.extend_from_slice(&audio);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        });
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()).intersect(clip),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut v = Vec::new();
        for c in &out.shapes {
            walk(&c.shape, c.clip_rect, &mut v);
        }
        v
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame_with(Vec::new());
        }
    }

    /// Frames until `done` (a writer thread may be finishing: a short sleep between).
    fn until(&mut self, what: &str, done: impl Fn(&Rig) -> bool) {
        for _ in 0..600 {
            if done(self) {
                return;
            }
            self.frames(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("{what}: never came");
    }

    fn button(at: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    fn click(&mut self, at: Pos2) {
        self.frame_with(vec![Event::PointerMoved(at)]);
        self.frame_with(vec![Rig::button(at, true)]);
        self.frame_with(vec![Rig::button(at, false)]);
        self.frames(2);
    }

    /// Click the face's key `word` (where it was drawn last frame).
    fn key(&mut self, word: &str) {
        self.frames(1);
        let st = &self.app.fx.strip_rec;
        let r = st
            .keys
            .iter()
            .find(|(w, _)| *w == word)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("{word} is drawn: {:?}", st.keys));
        self.click(r.center());
    }

    /// Where the face drew take `id`'s tab.
    fn tab(&mut self, id: u32) -> Rect {
        self.frames(1);
        self.app
            .fx
            .strip_rec
            .tabs
            .iter()
            .find(|(t, _)| *t == Some(id))
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("take {id}'s tab is drawn"))
    }

    /// `gesture`, then: one undo step that puts the project back exactly, and a redo.
    fn one_step(&mut self, what: &str, gesture: impl FnOnce(&mut Rig)) -> Project {
        let before = self.app.project().clone();
        let depth = self.app.bus.history().len();
        gesture(self);
        assert_eq!(
            self.app.bus.history().len(),
            depth + 1,
            "{what}: one undo step"
        );
        let after = self.app.project().clone();
        assert_ne!(after, before, "{what}: changed something");
        self.app.undo();
        let mut back = self.app.project().clone();
        back.next_id = before.next_id;
        assert_eq!(back, before, "{what}: undone exactly");
        self.app.redo();
        assert_eq!(*self.app.project(), after, "{what}: done again");
        after
    }
}

/// The new track a placement made (the one not in `before`).
fn new_track(before: &Project, after: &Project) -> Track {
    after
        .tracks
        .iter()
        .find(|t| before.track(t.id).is_none())
        .cloned()
        .expect("a new track")
}

/// A song at 120 BPM with an audio track "Vox" hearing input 1 (monitored always), `n`
/// recorders first on Vox's strip (on the master when `master`), the first one's window
/// open, and the song playing from its start with the input fed from the same block. Gives
/// the rig, the recorders' strip, the recorders, and the frame of `heard` where the song's
/// frame 0 was played.
fn rigged(dir: &Path, master: bool, n: usize) -> (Rig, StripId, Vec<EffectId>, usize) {
    let mut p = Project::new("Rec");
    p.tempo_bpm = 120.0;
    p.recording.count_in_bars = 0;
    let mut t = p.make_track("Vox");
    let mut input = audio::TrackInput::mono(0);
    input.monitor = audio::MonitorMode::On;
    t.input = Some(input);
    let strip = t.strip.expect("a strip");
    p.tracks.push(t);
    let mut r = boot(dir, Some(p));
    let host = if master { StripId::MASTER } else { strip };
    let effects: Vec<EffectId> = (0..n)
        .map(|k| {
            let rec = r.app.bus.new_effect(EffectKind::Recorder);
            let effect = rec.id;
            assert!(r.app.exec(Command::InsertEffect {
                strip: host,
                index: k,
                slot: Box::new(rec),
            }));
            effect
        })
        .collect();
    // The 0 dB law: a centred mono input reaches the master unscaled.
    r.app.exec(Command::SetStripPanLaw {
        id: strip,
        law: Some(PanLaw::ZeroDb),
    });
    r.app.sync_engine();
    r.app.open_effect_editor(host, effects[0]);
    r.until("the recorders' memory", |r| {
        effects
            .iter()
            .all(|e| cantus_ui::strip_rec::ring(&r.app, *e).is_some())
    });
    r.frames(4);
    r.app.seek(Ticks::ZERO);
    r.frames(2);
    r.app.toggle_play();
    r.feeding = true;
    let o0 = r.heard.len() / 2;
    r.frames(40);
    assert!(r.app.engine.is_playing(), "the song plays");
    (r, host, effects, o0)
}

/// The song stopped, then frames until every recorder of `effects` holds `n` takes.
fn kept(r: &mut Rig, host: StripId, effects: &[EffectId], n: usize) {
    r.app.toggle_play();
    r.frames(2);
    r.feeding = false;
    r.until("the takes kept", |r| {
        effects
            .iter()
            .all(|e| cantus_ui::strip_rec::takes(&r.app, host, *e).list.len() == n)
            && !r.app.strip_rec.busy()
    });
}

/// [`rigged`] with one recorder, then a take recorded on the face while the song plays.
/// Gives the rig, the strip, the recorder, the take, and the frame of `heard` where the
/// song's frame 0 was played.
fn recorded_on(dir: &Path, master: bool) -> (Rig, StripId, EffectId, u32, usize) {
    let (mut r, strip, effects, o0) = rigged(dir, master, 1);
    let effect = effects[0];
    r.key("strip_recorder.k.record");
    r.frames(80);
    r.key("strip_recorder.k.stop");
    r.frames(20);
    kept(&mut r, strip, &effects, 1);
    let takes = cantus_ui::strip_rec::takes(&r.app, strip, effect);
    assert_eq!(takes.list.len(), 1, "one take");
    let take = takes.list[0].clone();
    assert!(take.at.is_some(), "played on the song's clock");
    (r, strip, effect, take.id, o0)
}

fn recorded(dir: &Path) -> (Rig, StripId, EffectId, u32, usize) {
    recorded_on(dir, false)
}

#[test]
fn a_take_recorded_on_the_face_plays_back_where_it_was_played() {
    let _one = serial();
    let dir = data();
    let (mut r, strip, effect, id, o0) = recorded(dir.path());
    let live = r.heard.clone();
    // The take holds the strip's input to the sample.
    let p = r.app.project().clone();
    let take = cantus_ui::strip_rec::takes(&r.app, strip, effect)
        .take(id)
        .cloned()
        .unwrap();
    let src = p.audio_source(take.source).expect("in the pool").clone();
    let mut wav = hound::WavReader::open(&src.path).expect("the take's file");
    let n = wav.spec().channels as usize;
    let all: Vec<f32> = wav.samples::<f32>().map(|s| s.unwrap()).collect();
    let left: Vec<f32> = all.iter().step_by(n).copied().collect();
    assert!(
        left.len() > 30_000,
        "most of 80 frames kept ({})",
        left.len()
    );
    let f0 = (f64::from(left[0]) * 16_777_216.0).round() as u64 - 1;
    for (i, v) in left.iter().enumerate() {
        assert_eq!(v.to_bits(), val(f0 + i as u64).to_bits(), "frame {i}");
    }

    // *To arrangement*, as a plain clip: one undo step.
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "send".into(),
        value: 2.0,
    });
    let tab = r.tab(id);
    r.click(tab.center());
    assert_eq!(r.app.fx.strip_rec.shown, Some(id), "the take is shown");
    let before = r.app.project().clone();
    let after = r.one_step("To arrangement", |r| r.key("strip_recorder.k.send"));
    let t = new_track(&before, &after);
    let clip = t
        .clips
        .iter()
        .find(|c| c.audio.is_some())
        .expect("its clip");
    let own = t.strip.expect("a strip of its own");
    assert_ne!(own, strip, "plain: not the recorder's strip");
    assert_eq!(
        after.strip(own).unwrap().output,
        None,
        "plain: to the master"
    );
    assert_eq!(
        clip.audio.as_ref().unwrap().source,
        take.source,
        "the take's own file"
    );

    // Played back, the clip is what was heard live at the same song frame.
    r.app.exec(Command::SetStripMute {
        id: strip,
        muted: true,
    });
    r.app.exec(Command::SetStripPanLaw {
        id: own,
        law: Some(PanLaw::ZeroDb),
    });
    r.app.sync_engine();
    r.frames(4);
    r.app.seek(Ticks::ZERO);
    r.frames(2);
    r.app.toggle_play();
    let o1 = r.heard.len() / 2;
    r.frames(150);
    r.app.toggle_play();
    let played: Vec<f32> = r.heard[o1 * 2..].to_vec();
    let mut heard = 0usize;
    for j in 0..played.len() / 2 {
        let (l, rr) = (played[2 * j], played[2 * j + 1]);
        if l == 0.0 && rr == 0.0 {
            continue;
        }
        heard += 1;
        let k = 2 * (o0 + j);
        assert_eq!(
            (l.to_bits(), rr.to_bits()),
            (live[k].to_bits(), live[k + 1].to_bits()),
            "song frame {j}: the clip plays what was heard live there"
        );
    }
    assert_eq!(heard, take.len() as usize, "every frame of the take heard");
}

/// The MCP client of the app, edits allowed.
fn agent(r: &mut Rig) -> TestClient {
    cantus_ui::ai_mcp::wire_with(&mut r.app, &r.ctx, cantus_ui::ai_mcp::catalog::app());
    TestClient::legacy(r.app.ai.server().unwrap().clone(), "2025-11-25")
}

fn call(app: &mut CantusApp, c: &mut TestClient, name: &str, args: Value) -> Value {
    let out = c.call_tool(name, args.clone(), &mut || {
        cantus_ui::ai_mcp::pump(app);
        if let Some(agents) = app.ai.agents_mut() {
            let ids: Vec<u64> = agents.asks().map(|x| x.id).collect();
            for id in ids {
                agents.answer(id, Answer::Allow);
            }
        }
    });
    assert!(!out.is_error, "{name}({args}): {}", out.text);
    out.structured.unwrap_or(Value::Null)
}

#[test]
fn an_agent_lists_the_take_and_sends_it_through_the_strip_or_onto_a_track() {
    let _one = serial();
    let dir = data();
    let (mut r, strip, effect, id, _) = recorded(dir.path());
    let mut c = agent(&mut r);
    let listed = call(&mut r.app, &mut c, "list_strip_recorders", json!({}));
    let recs = listed["recorders"].as_array().expect("recorders");
    assert_eq!(recs.len(), 1, "{listed}");
    assert_eq!(recs[0]["effect_id"], json!(effect.0));
    assert_eq!(recs[0]["strip_id"], json!(strip.0));
    assert_eq!(recs[0]["send_now"], json!("through"), "first in the chain");
    assert_eq!(recs[0]["takes"][0]["take_id"], json!(id));
    assert!(recs[0]["takes"][0]["played_at_beats"].as_f64().unwrap() > 0.0);

    // Through the strip: the new track plays into the recorder's strip. One undo step.
    let before = r.app.project().clone();
    let depth = r.app.bus.history().len();
    let sent = call(
        &mut r.app,
        &mut c,
        "send_take_to_arrangement",
        json!({"effect_id": effect.0, "take_id": id, "as": "through"}),
    );
    assert_eq!(r.app.bus.history().len(), depth + 1, "one undo step");
    assert_eq!(sent["through_strip"], json!(true));
    let after = r.app.project().clone();
    let t = new_track(&before, &after);
    let own = t.strip.expect("a strip");
    assert_eq!(
        after.strip(own).unwrap().output,
        Some(strip),
        "into the recorder's strip"
    );
    r.app.undo();
    let mut back = r.app.project().clone();
    back.next_id = before.next_id;
    assert_eq!(back, before, "undone exactly");

    // Laid on Vox at beat 4.
    let vox = before.tracks[0].id;
    let laid = call(
        &mut r.app,
        &mut c,
        "send_take_to_arrangement",
        json!({"effect_id": effect.0, "take_id": id, "track_id": vox.0, "at": 4}),
    );
    assert_eq!(laid["track_id"], json!(vox.0));
    assert_eq!(laid["new_track"], json!(false));
    let p = r.app.project();
    let clip = p
        .track(vox)
        .unwrap()
        .clips
        .iter()
        .find(|c| c.audio.is_some())
        .expect("the take on Vox");
    assert_eq!(clip.start, Ticks::beats(4), "at beat 4");
}

#[test]
fn a_take_dragged_from_its_tab_lands_on_the_track_under_the_pointer() {
    let _one = serial();
    let dir = data();
    let (mut r, _, _, id, _) = recorded(dir.path());
    r.app.arrangement.snap = false;
    r.frames(4);
    let vox = r.app.project().tracks[0].id;
    let (to, want) = {
        let g = r
            .app
            .arrangement
            .geometry()
            .expect("the arrangement is drawn");
        let row = &g.rows[0];
        let y = row.top + row.height * 0.5;
        // A point of Vox's lane in sight: not under the recorder's window.
        let to = (1..20)
            .map(|i| Pos2::new(g.left + g.width * i as f32 / 20.0, y))
            .find(|p| r.app.workspace.pane_at(&r.ctx, *p) == PaneAt::Area(Pane::Arrangement))
            .expect("a part of the lane in sight");
        (to, cantus_ui::views::beats_to_ticks(g.beats(to.x)))
    };
    let from = r.tab(id).center();
    let depth = r.app.bus.history().len();
    r.frame_with(vec![Event::PointerMoved(from)]);
    r.frame_with(vec![Rig::button(from, true)]);
    let mut p = from;
    for i in 1..=12 {
        p = from + (to - from) * (i as f32 / 12.0);
        r.frame_with(vec![Event::PointerMoved(p)]);
    }
    r.frame_with(vec![Rig::button(p, false)]);
    r.frames(2);
    assert_eq!(r.app.bus.history().len(), depth + 1, "one undo step");
    let clip = r
        .app
        .project()
        .track(vox)
        .unwrap()
        .clips
        .iter()
        .find(|c| c.audio.is_some())
        .cloned()
        .expect("the take on Vox");
    assert_eq!(clip.start, want, "at the tick under the pointer");
}

// --- r47 fix pass -----------------------------------------------------------------------

#[test]
fn a_take_recorded_on_the_master_goes_to_the_arrangement_plain() {
    let _one = serial();
    let dir = data();
    let (mut r, master, effect, id, _) = recorded_on(dir.path(), true);
    assert!(master.is_master());
    // Auto with the recorder first sends through its strip anywhere else; nothing plays
    // into the master, so there the take goes plain — and the batch is not refused.
    let tab = r.tab(id);
    r.click(tab.center());
    let before = r.app.project().clone();
    let after = r.one_step("To arrangement from the master", |r| {
        r.key("strip_recorder.k.send")
    });
    assert!(!r.app.status.error, "no error: {}", r.app.status.text);
    let t = new_track(&before, &after);
    let own = t.strip.expect("a strip of its own");
    assert_eq!(
        after.strip(own).unwrap().output,
        None,
        "plain: to the master"
    );
    r.app.undo();

    // The agent, as auto and as through: plain too, and its answer says so.
    let mut c = agent(&mut r);
    let listed = call(&mut r.app, &mut c, "list_strip_recorders", json!({}));
    assert_eq!(
        listed["recorders"][0]["send_now"],
        json!("plain"),
        "{listed}"
    );
    for how in ["auto", "through"] {
        let depth = r.app.bus.history().len();
        let sent = call(
            &mut r.app,
            &mut c,
            "send_take_to_arrangement",
            json!({"effect_id": effect.0, "take_id": id, "as": how}),
        );
        assert_eq!(sent["through_strip"], json!(false), "{how}");
        assert_eq!(r.app.bus.history().len(), depth + 1, "{how}: one undo step");
        r.app.undo();
    }
}

/// Every take's file: its path, and its left channel.
fn files(r: &Rig, host: StripId, effects: &[EffectId]) -> Vec<(String, Vec<f32>)> {
    let p = r.app.project();
    effects
        .iter()
        .flat_map(|e| cantus_ui::strip_rec::takes(&r.app, host, *e).list)
        .map(|t| {
            let src = p.audio_source(t.source).expect("in the pool");
            let mut wav = hound::WavReader::open(&src.path).expect("the take's file");
            let n = wav.spec().channels as usize;
            let all: Vec<f32> = wav.samples::<f32>().map(|s| s.unwrap()).collect();
            (src.path.clone(), all.iter().step_by(n).copied().collect())
        })
        .collect()
}

/// The input's frames in order, from the first one held.
fn is_input(left: &[f32]) -> bool {
    let f0 = (f64::from(left[0]) * 16_777_216.0).round() as u64 - 1;
    left.iter()
        .enumerate()
        .all(|(i, v)| v.to_bits() == val(f0 + i as u64).to_bits())
}

#[test]
fn two_recorders_begun_in_one_frame_write_two_files() {
    let _one = serial();
    let dir = data();
    let (mut r, host, effects, _) = rigged(dir.path(), false, 2);
    // Both pressed in the same frame: the same strip, the same second, the same name asked.
    for e in &effects {
        cantus_ui::strip_rec::record(&r.app, *e);
    }
    r.frames(80);
    for e in &effects {
        cantus_ui::strip_rec::stop(&r.app, *e);
    }
    r.frames(20);
    kept(&mut r, host, &effects, 1);
    let got = files(&r, host, &effects);
    assert_eq!(got.len(), 2);
    assert_ne!(got[0].0, got[1].0, "two files");
    for (path, left) in &got {
        assert!(
            left.len() > 30_000,
            "{path}: most of 80 frames ({})",
            left.len()
        );
        assert!(is_input(left), "{path}: whole, the input to the sample");
    }
}

#[test]
fn two_windows_sharing_the_recordings_folder_never_share_a_take() {
    let _one = serial();
    // Two unsaved projects in two windows: both write to the data folder's recordings.
    // Two rigs on one data folder, each recording at the same moment (same strip label).
    let dir = data();
    let (mut a, host_a, ea, _) = rigged(dir.path(), false, 1);
    let (mut b, host_b, eb, _) = rigged(dir.path(), false, 1);
    cantus_ui::strip_rec::record(&a.app, ea[0]);
    cantus_ui::strip_rec::record(&b.app, eb[0]);
    for _ in 0..80 {
        a.frames(1);
        b.frames(1);
    }
    cantus_ui::strip_rec::stop(&a.app, ea[0]);
    cantus_ui::strip_rec::stop(&b.app, eb[0]);
    a.frames(20);
    b.frames(20);
    kept(&mut a, host_a, &ea, 1);
    kept(&mut b, host_b, &eb, 1);
    let fa = files(&a, host_a, &ea);
    let fb = files(&b, host_b, &eb);
    assert_eq!(
        std::path::Path::new(&fa[0].0).parent(),
        std::path::Path::new(&fb[0].0).parent(),
        "one folder"
    );
    assert_ne!(fa[0].0, fb[0].0, "two files");
    assert!(is_input(&fa[0].1) && is_input(&fb[0].1), "both whole");
}
