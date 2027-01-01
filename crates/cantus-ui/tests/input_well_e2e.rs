//! r46:input-well — a strip's input end to end (ADR 0176), the way a user reaches it: the
//! app made by `CantusApp::assemble`, a fake interface of eight inputs that the engine
//! reports as a real one (`EngineHandle::attach_fake_input`), the mixer's insert panel, the
//! inspector and *Add inputs…* clicked, and the app's own record button.
//!
//! - Four inputs on four strips: two free strips from the insert panel's input menu, a pair
//!   by *Add inputs…* in the desk's menu, one from the inspector on an instrument's strip.
//!   Each gesture is one undo step, undone exactly and done again.
//! - The inspector's pickup puts the instrument strip's new track after the effects.
//! - One pass through the app's record button: each before-the-effects take is its own
//!   input, to the sample, the four placed alike and moved back by the recording latency
//!   (a 5-ms look-ahead on one strip makes it 240 frames); the after-the-effects take is the
//!   strip's insert output, to the bit.
//! - The strip well's setting survives a restart.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::{CentralView, Files};
use cantus_ui::views::input_well::{self as well, row};
use cantus_ui::views::workspace::Pane;
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};
use std::path::Path;

const CH: usize = 8;
const SR: f64 = 48_000.0;
const BLOCK: usize = 480;

/// Input channel `ch`'s frame `f`, exact in f32 and unique across channels.
fn val(ch: usize, f: u64) -> f32 {
    (((ch as u64) << 17) | (f + 1)) as f32 / 16_777_216.0
}

/// Which channel and frame a sample is (`None` for silence).
fn who(v: f32) -> Option<(usize, u64)> {
    let n = (f64::from(v) * 16_777_216.0).round() as u64;
    (n != 0).then(|| ((n >> 17) as usize, (n & 0x1_FFFF) - 1))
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
    /// Input frames pushed so far.
    fed: u64,
    /// What the engine played, interleaved stereo.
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
    // The fake interface: what the engine reports, the menus list.
    let (ring, consumer) = rtrb::RingBuffer::<f32>::new(SR as usize * CH);
    app.engine
        .attach_fake_input(&mut proc, consumer, CH, "Fake 8");
    let mut r = Rig {
        app,
        ctx,
        proc,
        ring,
        t: 0.0,
        fed: 0,
        heard: Vec::new(),
    };
    r.frames(4);
    r
}

impl Rig {
    /// One frame of the app, the engine running a block beside it (fed while `feed`).
    fn frame_with(&mut self, events: Vec<Event>, feed: bool) -> Vec<(String, Rect)> {
        self.t += 1.0 / 60.0;
        if feed {
            for _ in 0..BLOCK {
                for ch in 0..CH {
                    let _ = self.ring.push(val(ch, self.fed));
                }
                self.fed += 1;
            }
        }
        let mut audio = vec![0f32; BLOCK * 2];
        self.proc.process(&mut audio, 2);
        if feed {
            self.heard.extend_from_slice(&audio);
        }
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

    fn frames(&mut self, n: usize) -> Vec<(String, Rect)> {
        let mut t = Vec::new();
        for _ in 0..n {
            t = self.frame_with(Vec::new(), false);
        }
        t
    }

    fn click(&mut self, at: Pos2) {
        let b = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frame_with(vec![Event::PointerMoved(at)], false);
        self.frame_with(vec![b(true)], false);
        self.frame_with(vec![b(false)], false);
        self.frames(2);
    }

    /// Click the painted words `word` (the last painted: a popup's, over the rest).
    fn click_word(&mut self, word: &str) {
        let texts = self.frames(1);
        let at = texts
            .iter()
            .rev()
            .find(|(t, r)| t == word && r.is_positive())
            .map(|(_, r)| r.center())
            .unwrap_or_else(|| {
                panic!(
                    "{word:?} is not painted: {:?}",
                    texts.iter().map(|t| &t.0).collect::<Vec<_>>()
                )
            });
        self.click(at);
    }

    /// Click part `part` of `strip`'s input row salted `salt`.
    fn click_part(&mut self, salt: &str, part: &str, strip: StripId) {
        self.frames(2);
        let r = row::drawn(salt, part, strip)
            .unwrap_or_else(|| panic!("{salt}'s {part} of {strip:?} is drawn"));
        self.click(r.center());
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
        // Ids handed out are never taken back (the bus's rule): the counter aside, exact.
        let mut back = self.app.project().clone();
        back.next_id = before.next_id;
        assert_eq!(back, before, "{what}: undone exactly");
        self.app.redo();
        assert_eq!(*self.app.project(), after, "{what}: done again");
        after
    }
}

/// The audio track on `strip` that takes `first`, and its input.
fn track_on(p: &Project, strip: StripId, first: u16) -> &Track {
    p.tracks_on_strip(strip)
        .find(|t| t.input.as_ref().is_some_and(|i| i.first == first))
        .unwrap_or_else(|| panic!("a track on {strip:?} taking input {}", first + 1))
}

fn free_strips(p: &Project) -> Vec<StripId> {
    p.strips
        .iter()
        .filter(|s| s.on_desk() && p.strip_is_free(s))
        .map(|s| s.id)
        .collect()
}

/// The frames of a take's file: one `Vec` per channel.
fn read_take(p: &Project, clip: &Clip) -> Vec<Vec<f32>> {
    let src = clip.audio.as_ref().expect("an audio clip").source;
    let path = &p.audio_source(src).expect("in the pool").path;
    let mut r = hound::WavReader::open(path).expect("the take's file");
    let n = r.spec().channels as usize;
    let all: Vec<f32> = r.samples::<f32>().map(|s| s.unwrap()).collect();
    (0..n)
        .map(|c| all.iter().skip(c).step_by(n).copied().collect())
        .collect()
}

/// Where a clip's content frame 0 sits on the timeline, in frames (120 BPM, 48 kHz: 25
/// frames a tick).
fn origin(clip: &Clip) -> i64 {
    let slip = clip.audio.as_ref().map_or(0, |a| i64::from(a.slip_frames));
    (clip.start.0 - clip.offset.0) * 25 - slip
}

#[test]
fn four_inputs_on_four_strips_record_their_own_input_to_the_sample() {
    let _one = serial();
    let dir = data();
    let mut p = Project::new("Band");
    p.tempo_bpm = 120.0;
    p.recording.count_in_bars = 0;
    let synth = p.make_track("Synth");
    let synth_strip = synth.strip.unwrap();
    p.tracks.push(synth);
    let mut r = boot(dir.path(), Some(p));
    assert_eq!(
        r.app.input_channels(),
        CH,
        "the menus see the engine's eight inputs"
    );
    let free = free_strips(r.app.project());
    let (a, b) = (free[0], free[1]);

    // 1–2. Two free strips, from the insert panel's input menu.
    r.app.show_central(CentralView::Mixer);
    cantus_ui::views::mixer::set_inserts_panel(&mut r.app, true);
    for (strip, word, first) in [(a, "In 1", 0u16), (b, "In 2", 1)] {
        r.app.select_strip(strip);
        let after = r.one_step(word, |r| {
            r.click_part("insert-panel", "input", strip);
            r.click_word(word);
        });
        let t = track_on(&after, strip, first);
        assert!(
            t.armed && t.name == word,
            "{word}: armed, named after the input"
        );
        assert_eq!(t.input.as_ref().unwrap().monitor, audio::MonitorMode::Auto);
    }

    // 3. A pair by *Add inputs…* in the desk's menu: ticked, then added.
    let before = r.app.project().tracks.len();
    let after = r.one_step("Add inputs", |r| {
        // The desk's ▾ menu, as its key opens it.
        cantus_ui::views::mixer::open_menu(&mut r.app, None, Pos2::new(400.0, 120.0));
        r.frames(2);
        r.click_word("Add inputs…");
        r.click_word("In 3-4");
        r.click_word("Add 1 audio tracks");
    });
    assert_eq!(after.tracks.len(), before + 1);
    let pair = after.tracks.last().unwrap();
    let c = pair.strip.unwrap();
    assert_eq!(
        pair.input.as_ref().map(|i| (i.first, i.stereo)),
        Some((2, true))
    );
    assert!(pair.armed);

    // 4. From the inspector, on the instrument's strip: an audio track beside the synth.
    r.app.show_pane(Pane::Inspector);
    r.app.select_strip(synth_strip);
    // Round 51's inspector card (board 5): the input row is the «Input · Latency» tile's,
    // opened by a click on it.
    r.click_word(&cantus_ui::i18n::t("inspector51.prefx"));
    let after = r.one_step("inspector", |r| {
        r.click_part("inspector", "input", synth_strip);
        r.click_word("In 5");
    });
    assert_eq!(after.tracks_on_strip(synth_strip).count(), 2);
    // The sheet says it in both its places: the input row, and the Recording tile.
    r.app.select_strip(synth_strip);
    let texts = r.frames(3);
    let row = row::drawn("inspector", "input", synth_strip).expect("the input row");
    let tile = texts
        .iter()
        .any(|(t, rr)| t == "In 5" && rr.left() > row.left() && rr.top() > row.bottom());
    assert!(tile, "the Recording tile names the input too");
    let d = track_on(&after, synth_strip, 4).id;
    // Its pickup, after the effects (one step).
    r.one_step("pickup", |r| {
        r.click_part("inspector", "pickup", synth_strip)
    });
    assert_eq!(
        r.app.project().track(d).unwrap().record_tap,
        RecordTap::AfterFx
    );

    // The strips: a 5-ms look-ahead on A (the recording latency), an EQ boost on the
    // instrument's strip at the 0 dB law, the others muted so the master plays that strip.
    let mut comp = r.app.bus.new_effect(EffectKind::Compressor);
    comp.spec.set("look", 5.0).unwrap();
    r.app.exec(Command::InsertEffect {
        strip: a,
        index: 0,
        slot: Box::new(comp),
    });
    let mut eq = r.app.bus.new_effect(EffectKind::Eq);
    for (k, v) in [("b0.used", 1.0), ("b0.gain", 9.0), ("b0.freq", 2_000.0)] {
        eq.spec.set(k, v).unwrap();
    }
    r.app.exec(Command::InsertEffect {
        strip: synth_strip,
        index: 0,
        slot: Box::new(eq),
    });
    r.app.exec(Command::SetStripPanLaw {
        id: synth_strip,
        law: Some(PanLaw::ZeroDb),
    });
    for s in [a, b, c] {
        r.app.exec(Command::SetStripMute { id: s, muted: true });
    }
    r.app.sync_engine();
    r.frames(4);

    // One pass, by the app's record button.
    r.app.start_recording();
    assert!(r.app.is_recording());
    for _ in 0..120 {
        r.frame_with(Vec::new(), true);
    }
    r.app.stop_recording();
    r.frames(10);
    let lat = r.app.engine.pass_latency().total();
    assert_eq!(lat, 240, "the 5-ms look-ahead is the recording's latency");

    let p = r.app.project().clone();
    let clip_of = |t: TrackId| -> Clip {
        p.track(t)
            .unwrap()
            .clips
            .iter()
            .find(|c| c.audio.is_some() && c.lane == 0)
            .cloned()
            .expect("a take on the playing lane")
    };
    // Before the effects: each its own input, to the sample, all four placed alike.
    let mut origins = Vec::new();
    let mut firsts = Vec::new();
    for (strip, chans) in [(a, vec![0usize]), (b, vec![1]), (c, vec![2, 3])] {
        let t = track_on(&p, strip, chans[0] as u16);
        let clip = clip_of(t.id);
        let take = read_take(&p, &clip);
        assert_eq!(take.len(), chans.len(), "{}: its channels", t.name);
        let (_, f0) = who(take[0][0]).expect("the take begins with input");
        for (k, ch) in chans.iter().enumerate() {
            for (i, v) in take[k].iter().enumerate() {
                assert_eq!(
                    who(*v),
                    Some((*ch, f0 + i as u64)),
                    "{}: channel {k}, frame {i} is input {} frame {}",
                    t.name,
                    ch + 1,
                    f0 + i as u64
                );
            }
        }
        origins.push(origin(&clip));
        firsts.push(f0);
    }
    assert!(
        firsts.windows(2).all(|w| w[0] == w[1]),
        "one pass: {firsts:?}"
    );
    assert!(
        origins.windows(2).all(|w| w[0] == w[1]),
        "placed alike: {origins:?}"
    );

    // After the effects: the strip's insert output, to the bit — what the master played,
    // the strip being the only one heard (its path waits `lat` frames for strip A's).
    let clip = clip_of(d);
    let take = read_take(&p, &clip);
    assert_eq!(take.len(), 2, "the strip's pair");
    let heard_l: Vec<f32> = r.heard.iter().step_by(2).copied().collect();
    let heard_r: Vec<f32> = r.heard.iter().skip(1).step_by(2).copied().collect();
    let first = take[0]
        .iter()
        .position(|v| *v != 0.0)
        .expect("the take holds sound");
    let at = heard_l
        .iter()
        .position(|v| v.to_bits() == take[0][first].to_bits())
        .expect("the take's first sound was heard");
    let shift = at as i64 - first as i64;
    assert_eq!(
        shift, lat,
        "heard {lat} frames later than taken (delay compensation)"
    );
    let n = take[0].len().min(heard_l.len() - at.max(first) + first) - first;
    let pairs = take[0].iter().zip(&take[1]).enumerate().skip(first).take(n);
    for (i, (l, r)) in pairs {
        let j = (i as i64 + shift) as usize;
        assert_eq!(l.to_bits(), heard_l[j].to_bits(), "left, frame {i}");
        assert_eq!(r.to_bits(), heard_r[j].to_bits(), "right, frame {i}");
    }
    assert!(n > 40_000, "most of the pass compared ({n})");

    // The strip's offset by hand: the clock, the value typed, Enter — one undo step.
    r.one_step("offset", |r| {
        r.click_part("inspector", "delay", synth_strip);
        r.click_part("popover", "offset", synth_strip);
        let enter = Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        r.frame_with(vec![Event::Text("-2.5".into())], false);
        r.frame_with(vec![enter], false);
        r.frames(2);
    });
    assert_eq!(r.app.project().strip(synth_strip).unwrap().delay_ms, -2.5);
}

/// The owner, with a UMC404HD open (2027-01-01): a free strip's inspector showed a grey «None»
/// that no click opened, and its input was in a folded tile at the foot. The input row stands
/// under the card, and stays there once the strip records.
#[test]
fn a_free_strip_s_input_is_in_sight_in_the_inspector() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path(), Some(cantus_ui::demos::startup_project()));
    let strip = free_strips(r.app.project())[0];
    r.app.show_pane(Pane::Inspector);
    r.app.select_strip(strip);
    r.frames(3);
    let folded = cantus_ui::i18n::t("inspector51.prefx");
    let field = row::drawn("inspector", "input", strip).expect("the input, with nothing opened");
    let texts = r.frames(1);
    let y = |word: &str| {
        let w = cantus_ui::i18n::t(word);
        let hit = texts
            .iter()
            .find(|(t, rr)| *t == w && rr.center().x > field.left());
        hit.map(|(_, rr)| rr.center().y)
            .unwrap_or_else(|| panic!("{w:?} is painted"))
    };
    assert!(
        field.bottom() < y("kit.inspector.inserts"),
        "over the inserts"
    );
    let none = cantus_ui::i18n::t("inspector.none");
    let grey = texts.iter().filter(|(t, rr)| {
        *t == none && rr.center().x > field.left() && rr.center().y < field.bottom()
    });
    assert_eq!(grey.count(), 0, "no «None» that is not the input");
    assert!(
        texts.iter().all(|(t, _)| *t != folded),
        "nor a tile with it"
    );
    let after = r.one_step("the input", |r| {
        r.click_part("inspector", "input", strip);
        r.click_word("In 6");
        // Right after the pick, the strip still shown: no tile took the row's place.
        assert_eq!(r.app.selected_strip, Some(strip));
        assert!(r.frames(3).iter().all(|(t, _)| *t != folded), "no tile");
    });
    assert!(track_on(&after, strip, 5).armed);
    // (`one_step` undid and did it again: the undo let the strip's selection go.)
    r.app.select_strip(strip);
    r.frames(3);
    assert!(
        row::drawn("inspector", "pickup", strip).is_some_and(|p| p.is_positive()),
        "the row stays, with its pickup"
    );
    let texts = r.frames(1);
    assert!(texts.iter().all(|(t, _)| *t != folded), "and no tile");
}

#[test]
fn the_strip_well_is_a_setting_kept_across_a_restart() {
    use cantus_ui::views::owner_look_more::InputWell;
    use cantus_ui::views::workspace_settings::{open, SettingsPage};
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path(), Some(cantus_ui::demos::startup_project()));
    assert_eq!(
        r.app.settings.look.more.input_well,
        InputWell::Hidden,
        "off by default"
    );
    open(&mut r.app, SettingsPage::Appearance);
    r.frames(30);
    let mut chosen = false;
    // (The page is longer since round 48's rows.)
    for _ in 0..90 {
        let texts = r.frames(1);
        if let Some(at) = texts
            .iter()
            .rev()
            .find(|(t, rr)| t == "On every strip" && rr.is_positive())
            .map(|(_, rr)| rr.center())
        {
            r.click(at);
            chosen = r.app.settings.look.more.input_well == InputWell::Shown;
            if chosen {
                break;
            }
        } else {
            r.frame_with(
                vec![
                    Event::PointerMoved(Pos2::new(960.0, 540.0)),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Line,
                        delta: vec2(0.0, -3.0),
                        phase: egui::TouchPhase::Move,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                false,
            );
        }
    }
    assert!(chosen, "*On every strip* chosen in Settings ▸ Appearance");
    r.app.show_settings = false;
    // The desk shows a well on a strip.
    r.app.show_central(CentralView::Mixer);
    cantus_ui::views::mixer::set_width_mode(
        &mut r.app,
        cantus_ui::views::mixer::layout::WidthMode::Wide,
    );
    r.frames(6);
    let ids: Vec<StripId> = r.app.project().strips.iter().map(|s| s.id).collect();
    assert!(
        ids.iter().any(|s| row::drawn("desk", "well", *s).is_some()),
        "the well is on the desk"
    );
    drop(r);
    let r = boot(dir.path(), Some(cantus_ui::demos::startup_project()));
    assert_eq!(
        r.app.settings.look.more.input_well,
        InputWell::Shown,
        "kept across a restart"
    );
    let _ = well::Kind::Empty;
}

/// r46:integration — found on the real driver (WASAPI, `tools/input-well/check.sh record`):
/// *Add inputs…* and the record button in the same frame (a script, an MCP call, a fast
/// hand) recorded nothing — the engine's recorder still held the snapshot from before the
/// new tracks, so `begin_recording` found none armed ("No audio input is open"). The pass
/// now sends the project first: the new tracks record from their first frame.
#[test]
fn inputs_added_and_recorded_in_one_frame_record() {
    let _one = serial();
    let dir = data();
    let mut p = Project::new("Quick");
    p.recording.count_in_bars = 0;
    let mut r = boot(dir.path(), Some(p));
    let picks = [audio::TrackInput::mono(0), audio::TrackInput::stereo(2)];
    let cmd = well::add_inputs_command(&mut r.app, &picks).expect("Add inputs");
    r.app.exec(cmd);
    // No frame between the gesture and the pass.
    r.app.start_recording();
    assert!(
        r.app.is_recording(),
        "the pass starts at once (status: {:?})",
        r.app.status.text
    );
    for _ in 0..30 {
        r.frame_with(Vec::new(), true);
    }
    r.app.stop_recording();
    r.frames(10);
    let p = r.app.project().clone();
    let takes = p
        .tracks
        .iter()
        .filter(|t| t.input.is_some())
        .filter(|t| t.clips.iter().any(|c| c.audio.is_some() && c.lane == 0))
        .count();
    assert_eq!(takes, 2, "both new tracks hold a take");
}
