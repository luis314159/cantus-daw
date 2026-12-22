//! Round 51, the main window's editors (`docs/round51/window/editors.md`), end to end through
//! `CantusApp::assemble`: the top bar's tempo FL's way — each part of the number its own
//! control under the wheel and a drag, a double-click that types, Alt+double-click for 120,
//! the metre's two parts — and the piano roll's keyboard naming every key when asked,
//! saved with the app's settings.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::{views, CantusApp};
use egui::{pos2, Pos2};

fn assembled(project: Project) -> (CantusApp, tempfile::TempDir) {
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    let files = Files::read(data.path(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let mut app = CantusApp::assemble(
        &ctx,
        files,
        None,
        EngineHandle::dummy(),
        None,
        None,
        None,
        false,
    );
    app.exec(Command::ReplaceProject {
        project: Box::new(project),
    });
    (app, data)
}

fn song() -> Project {
    let mut p = Project::new("song");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Keys");
    let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(16));
    for (i, pitch) in [60u8, 64, 67, 72].into_iter().enumerate() {
        let n = p.make_note(Ticks::beats(i as i64), Ticks::beats(1), pitch, 100);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    ctx
}

/// One frame of the top bar at `time` seconds with `events`.
fn top_bar_at(a: &mut CantusApp, ctx: &egui::Context, time: f64, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1400.0, 60.0),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    ctx.run_ui(input, |ui| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| views::transport::show(a, ui));
    })
    .textures_delta
    .clear();
}

struct Bar {
    ctx: egui::Context,
    time: f64,
    /// The keys held (Shift, Alt) while the frames run, and those last told to egui.
    mods: egui::Modifiers,
    told: egui::Modifiers,
}

impl Bar {
    fn new() -> Bar {
        Bar {
            ctx: context(),
            time: 1.0,
            mods: egui::Modifiers::NONE,
            told: egui::Modifiers::NONE,
        }
    }
    fn frame(&mut self, a: &mut CantusApp, events: Vec<egui::Event>) {
        self.time += 0.02;
        let mut events = events;
        if self.mods != self.told {
            // A key held or let go, as a window says it.
            events.insert(0, egui::Event::ModifiersChanged(self.mods));
            self.told = self.mods;
        }
        top_bar_at(a, &self.ctx, self.time, events);
    }
    /// Hover `at`, then turn the wheel one notch up.
    fn wheel(&mut self, a: &mut CantusApp, at: Pos2, notches: f32) {
        self.frame(a, vec![egui::Event::PointerMoved(at)]);
        self.frame(
            a,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, notches),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    /// Press at `from`, move up by `dy` points in four steps, let go.
    fn drag(&mut self, a: &mut CantusApp, from: Pos2, dy: f32, mods: egui::Modifiers) {
        self.mods = mods;
        self.frame(a, vec![egui::Event::PointerMoved(from)]);
        self.frame(
            a,
            vec![egui::Event::PointerMoved(from), button(from, true, mods)],
        );
        for i in 1..=4 {
            let p = from - egui::vec2(0.0, dy * i as f32 / 4.0);
            self.frame(a, vec![egui::Event::PointerMoved(p)]);
        }
        let to = from - egui::vec2(0.0, dy);
        self.frame(
            a,
            vec![egui::Event::PointerMoved(to), button(to, false, mods)],
        );
        self.frame(a, vec![]);
        self.mods = egui::Modifiers::NONE;
    }
    /// Two clicks at `at` 0.1 s apart (a double-click), with `mods`.
    fn double_click(&mut self, a: &mut CantusApp, at: Pos2, mods: egui::Modifiers) {
        // A second apart from any click before: a double-click, not a third and fourth.
        self.time += 1.0;
        self.mods = mods;
        self.frame(a, vec![egui::Event::PointerMoved(at)]);
        for _ in 0..2 {
            self.frame(
                a,
                vec![egui::Event::PointerMoved(at), button(at, true, mods)],
            );
            self.frame(
                a,
                vec![egui::Event::PointerMoved(at), button(at, false, mods)],
            );
        }
        self.frame(a, vec![]);
        self.mods = egui::Modifiers::NONE;
    }
}

fn button(pos: Pos2, pressed: bool, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// R1: the wheel over each part of the number steps that part — the whole BPM by 1, the
/// tenths, hundredths and thousandths by theirs — and leaves the others as they were.
#[test]
fn the_wheel_steps_the_part_of_the_tempo_under_the_hand() {
    let (mut a, _d) = assembled(song());
    let mut bar = Bar::new();
    bar.frame(&mut a, vec![]);
    let want = [121.0, 121.1, 121.11, 121.111];
    for (i, w) in want.into_iter().enumerate() {
        let at = a.topbar.tempo_parts[i].center();
        assert!(
            a.topbar.tempo_well.unwrap().contains(at),
            "part {i} is in the well"
        );
        bar.wheel(&mut a, at, 1.0);
        let bpm = a.project().tempo_bpm;
        assert!(close(bpm, w), "part {i}: {bpm}, wanted {w}");
    }
    // Down a notch on the tenths: the other parts keep theirs.
    let at = a.topbar.tempo_parts[1].center();
    bar.wheel(&mut a, at, -1.0);
    assert!(
        close(a.project().tempo_bpm, 121.011),
        "{}",
        a.project().tempo_bpm
    );
}

/// R1: a drag on a decimal steps that decimal, a step per four points, in its own unit;
/// Shift is ten times finer; each drag is one undo step.
#[test]
fn a_drag_steps_its_part_and_shift_is_ten_times_finer() {
    let (mut a, _d) = assembled(song());
    let mut bar = Bar::new();
    bar.frame(&mut a, vec![]);
    let undo = a.bus.history().len();
    let tenths = a.topbar.tempo_parts[1].center();
    bar.drag(&mut a, tenths, 40.0, egui::Modifiers::NONE);
    let moved = a.project().tempo_bpm - 120.0;
    // 40 points up less the drag's start threshold: 9 or 10 steps of a tenth.
    assert!((0.8..=1.0 + 1e-9).contains(&moved), "moved {moved}");
    assert!(
        close((moved * 10.0).round(), moved * 10.0),
        "in tenths: {moved}"
    );
    assert_eq!(a.bus.history().len(), undo + 1, "one undo step");
    // Shift on the whole BPM: tenths, not wholes.
    let before = a.project().tempo_bpm;
    let whole = a.topbar.tempo_parts[0].center();
    bar.drag(&mut a, whole, 40.0, egui::Modifiers::SHIFT);
    let moved = a.project().tempo_bpm - before;
    assert!((0.8..=1.0 + 1e-9).contains(&moved), "Shift moved {moved}");
    assert_eq!(a.bus.history().len(), undo + 2, "one more undo step");
}

/// R1: a double-click types a value («128,5» reads as 128.5); Alt+double-click is the old
/// return to 120.
#[test]
fn a_double_click_types_the_tempo_and_alt_returns_to_120() {
    let (mut a, _d) = assembled(song());
    let mut bar = Bar::new();
    bar.frame(&mut a, vec![]);
    let at = a.topbar.tempo_parts[0].center();
    bar.double_click(&mut a, at, egui::Modifiers::NONE);
    assert!(
        close(a.project().tempo_bpm, 120.0),
        "a double-click alone sets nothing"
    );
    // The field holds the keyboard with its words selected: what is typed replaces them.
    bar.frame(&mut a, vec![egui::Event::Text("128,5".into())]);
    bar.frame(
        &mut a,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    bar.frame(&mut a, vec![]);
    assert!(
        close(a.project().tempo_bpm, 128.5),
        "typed: {}",
        a.project().tempo_bpm
    );
    bar.double_click(&mut a, at, egui::Modifiers::ALT);
    assert!(
        close(a.project().tempo_bpm, 120.0),
        "{}",
        a.project().tempo_bpm
    );
}

/// R1: the metre FL's way too — the wheel on the numerator steps the beats, on the
/// denominator the note value (4 → 8), each its own; a click still opens the editor.
#[test]
fn the_metres_numerator_and_denominator_each_take_the_wheel() {
    let (mut a, _d) = assembled(song());
    let mut bar = Bar::new();
    bar.frame(&mut a, vec![]);
    let [num, den] = a.topbar.metre_parts.0;
    assert!(
        num.width() > 0.0 && den.width() > 0.0,
        "the metre is on the bar"
    );
    bar.wheel(&mut a, num.center(), 1.0);
    assert_eq!(a.project().time_signature, TimeSignature::new(5, 4));
    bar.wheel(&mut a, pos2(den.center().x, den.center().y), 1.0);
    assert_eq!(a.project().time_signature, TimeSignature::new(5, 8));
    bar.wheel(&mut a, num.center(), -2.0);
    assert_eq!(a.project().time_signature, TimeSignature::new(3, 8));
}

/// R1: the pure parts — a typed tempo's words, the metre's steps.
#[test]
fn typed_tempi_and_metre_steps_read_as_meant() {
    use views::transport::{parse_typed_tempo, step_metre};
    assert_eq!(parse_typed_tempo("128"), Some(128.0));
    assert_eq!(parse_typed_tempo(" 128,25 BPM "), Some(128.25));
    assert_eq!(parse_typed_tempo("99.0004"), Some(99.0));
    assert_eq!(parse_typed_tempo("5"), Some(20.0));
    assert_eq!(parse_typed_tempo("x"), None);
    let ts = TimeSignature::new(4, 4);
    assert_eq!(step_metre(ts, 1, 1), TimeSignature::new(4, 8));
    assert_eq!(step_metre(ts, 1, 9), TimeSignature::new(4, 16));
    assert_eq!(step_metre(ts, 0, -9), TimeSignature::new(1, 4));
    assert_eq!(step_metre(ts, 0, 40), TimeSignature::new(32, 4));
}

/// One frame of the piano roll on the selected clip.
fn roll(a: &mut CantusApp, ctx: &egui::Context) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1240.0, 640.0),
        )),
        ..Default::default()
    };
    ctx.run_ui(input, |ui| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| views::piano_roll::show(a, ui));
    })
    .textures_delta
    .clear();
}

/// R2: the keyboard names only each C by default; «Every key» in the roll's menu names
/// every key, black ones too, and is saved with the app's settings (never the song).
#[test]
fn every_key_is_named_when_asked_and_the_choice_is_kept_in_the_settings() {
    let (mut a, data) = assembled(song());
    let t = a.project().tracks[0].id;
    let c = a.project().tracks[0].clips[0].id;
    a.select_clip(t, c);
    let ctx = context();
    for _ in 0..3 {
        roll(&mut a, &ctx);
    }
    assert!(!a.settings.roll.key_names_all, "off by default");
    let only_c = a.piano_roll.keys_named;
    // Every row is 16 pt: a 640-pt roll shows about two octaves, two or three Cs.
    assert!((1..=4).contains(&only_c), "only the Cs: {only_c}");
    let items = views::piano_roll::more_items(&a, t);
    let all = items
        .iter()
        .find(|(m, ..)| *m == views::piano_roll::More::KeyNamesAll)
        .expect("the menu offers «Every key»");
    assert_eq!(all.2, Some(false));
    views::piano_roll::more(&mut a, t, views::piano_roll::More::KeyNamesAll);
    for _ in 0..2 {
        roll(&mut a, &ctx);
    }
    let every = a.piano_roll.keys_named;
    // Every row in view named: ten or more for each C there (a C and its octave's eleven).
    assert!(
        every >= 10 * only_c.max(1) && every >= 24,
        "every key named: {every} (Cs: {only_c})"
    );
    // Kept in the app's settings, not in the song.
    assert!(a.settings.roll.key_names_all);
    a.store_settings();
    let written = std::fs::read_to_string(&a.settings_path).unwrap_or_default();
    assert!(
        written.contains("\"key_names_all\": true") || written.contains("\"key_names_all\":true"),
        "saved with the settings ({})",
        data.path().display()
    );
    let song = serde_json::to_string(a.project()).unwrap();
    assert!(!song.contains("key_names_all"), "never in the song");
    // And back: only the Cs again.
    views::piano_roll::more(&mut a, t, views::piano_roll::More::KeyNamesC);
    roll(&mut a, &ctx);
    assert_eq!(a.piano_roll.keys_named, only_c);
}

/// Click a sound in the browser's model and let the audition's worker decode it: the
/// preview's length once it plays.
fn audition(a: &mut CantusApp, ctx: &egui::Context, path: &std::path::Path) -> std::time::Duration {
    a.stop_audition();
    a.audition_sample(path);
    for _ in 0..400 {
        a.poll_samples(ctx);
        if let Some((p, _, len)) = &a.samples.preview.playing {
            if p == path {
                return *len;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the preview never played {}", path.display());
}

/// Browser, «Follows the tempo» — the null test: off (the default), the preview is the
/// sound as decoded, every frame to the bit; on, a name with no tempo is not touched either.
#[test]
fn a_preview_that_does_not_follow_the_tempo_is_the_sound_to_the_bit() {
    let (mut a, _d) = assembled(song());
    let ctx = context();
    let dir = cantus_ui::shot_scene::demo_sounds();
    let looped = dir.join("Drum Loop 124 BPM.wav");
    let plain = dir.join("Kick Punch.wav");
    assert!(!a.samples.preview.follow_tempo, "off by default");
    let raw = cantus_engine::SampleCache::new().load(&looped).unwrap();
    let len = audition(&mut a, &ctx, &looped);
    let heard = a.samples.preview.cached(&looped, 1.0).expect("decoded");
    assert_eq!(heard.frames.len(), raw.frames.len());
    assert!(
        heard
            .frames
            .iter()
            .zip(raw.frames.iter())
            .all(|(x, y)| x.to_bits() == y.to_bits()),
        "every frame to the bit"
    );
    let secs = raw.frames.len() as f64 / f64::from(raw.channels) / f64::from(raw.rate);
    assert!((len.as_secs_f64() - secs).abs() < 1e-3, "{len:?} vs {secs}");
    // On, a sound whose name says no tempo plays as it is.
    a.samples.preview.follow_tempo = true;
    let raw = cantus_engine::SampleCache::new().load(&plain).unwrap();
    assert_eq!(a.preview_speed(&plain), 1.0);
    let _ = audition(&mut a, &ctx, &plain);
    let heard = a.samples.preview.cached(&plain, 1.0).expect("decoded");
    assert!(heard
        .frames
        .iter()
        .zip(raw.frames.iter())
        .all(|(x, y)| x.to_bits() == y.to_bits()));
}

/// Browser, «Follows the tempo» on: a loop whose name says 124 BPM, in a song at 155, plays
/// 124/155 as long (its pitch kept by the warp's stretcher, offline); at 124 it is untouched.
#[test]
fn a_preview_that_follows_the_tempo_scales_with_the_songs_bpm() {
    let (mut a, _d) = assembled(song());
    let ctx = context();
    let looped = cantus_ui::shot_scene::demo_sounds().join("Drum Loop 124 BPM.wav");
    let off = audition(&mut a, &ctx, &looped).as_secs_f64();
    a.samples.preview.follow_tempo = true;
    a.set_tempo_now(155.0, "test");
    let speed = a.preview_speed(&looped);
    assert!((speed - 155.0 / 124.0).abs() < 1e-9, "speed {speed}");
    let on = audition(&mut a, &ctx, &looped).as_secs_f64();
    let want = off * 124.0 / 155.0;
    assert!((on - want).abs() < 0.002, "{on} s, wanted {want} s");
    // At the loop's own tempo: the sound as it is.
    a.set_tempo_now(124.0, "test");
    assert_eq!(a.preview_speed(&looped), 1.0);
    let same = audition(&mut a, &ctx, &looped).as_secs_f64();
    assert!((same - off).abs() < 1e-6);
}

/// Inspector card, the meter's pair for real (`Meters::strip_lr`): the lead's strip panned
/// hard left with the card's own pan knob — a pointer dragging it down — plays on its left
/// only; its right reads nothing.
#[test]
fn a_strip_panned_hard_left_on_the_card_reads_on_its_left_only() {
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    let files = Files::read(data.path(), Some(cantus_ui::i18n::Locale::En));
    let ctx = context();
    let (engine, mut processor) = cantus_engine::EngineHandle::manual(48_000.0);
    let mut a = CantusApp::assemble(&ctx, files, None, engine, None, None, None, false);
    a.exec(Command::ReplaceProject {
        project: Box::new(cantus_ui::demos::startup_project()),
    });
    let strip = a.project().tracks[7].strip.expect("the lead has a strip");
    a.select_strip(strip);
    let frame = |a: &mut CantusApp, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(300.0, 900.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::inspector::show(a, ui));
        })
        .textures_delta
        .clear();
    };
    frame(&mut a, vec![]);
    frame(&mut a, vec![]);
    let knob: egui::Rect = ctx
        .data(|d| d.get_temp(egui::Id::new(views::inspector::card::PAN_KNOB)))
        .expect("the card's pan knob is drawn");
    let at = knob.center();
    let press = |down: bool, p: Pos2| egui::Event::PointerButton {
        pos: p,
        button: egui::PointerButton::Primary,
        pressed: down,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&mut a, vec![egui::Event::PointerMoved(at)]);
    frame(&mut a, vec![egui::Event::PointerMoved(at), press(true, at)]);
    for i in 1..=8 {
        frame(
            &mut a,
            vec![egui::Event::PointerMoved(
                at + egui::vec2(0.0, 30.0 * i as f32),
            )],
        );
    }
    let end = at + egui::vec2(0.0, 240.0);
    frame(
        &mut a,
        vec![egui::Event::PointerMoved(end), press(false, end)],
    );
    let pan = a.project().strip(strip).unwrap().pan;
    assert_eq!(pan, -1.0, "the knob took the strip hard left");
    // Play where the lead sounds and read its pair.
    let si = a.project().strip_index(strip).unwrap();
    a.sync_engine();
    a.seek(Ticks::beats(6 * 4 + 2));
    a.toggle_play();
    let mut audio = vec![0f32; 800 * 2];
    let (mut left, mut right) = (0f32, 0f32);
    for _ in 0..60 {
        processor.process(&mut audio, 2);
        a.engine.poll();
        let lr = a.engine.meters().strip_lr[si];
        left = left.max(lr[0]);
        right = right.max(lr[1]);
    }
    assert!(left > 0.001, "the left side carries the lead: {left}");
    assert_eq!(right, 0.0, "the right side reads nothing");
}

/// Edit menu, board W15: Undo first, its section titled «Select», the magnet and the follow
/// rows, and the destructive Delete last.
#[test]
fn the_edit_menu_starts_with_undo_and_ends_with_delete() {
    let (a, _d) = assembled(song());
    let keys = views::transport::edit_menu_keys(&a);
    assert_eq!(
        keys.first().map(String::as_str),
        Some("menu.undo"),
        "{keys:?}"
    );
    assert_eq!(
        keys.get(1).map(String::as_str),
        Some("menu.redo"),
        "{keys:?}"
    );
    assert_eq!(
        keys.last().map(String::as_str),
        Some("menu.delete"),
        "{keys:?}"
    );
    let select = keys
        .iter()
        .position(|k| k == "menu51.select")
        .expect("«Select»");
    assert_eq!(keys[select + 1], "menu51.select_all");
    assert!(keys.contains(&"menu51.snap".to_string()));
    assert!(keys.contains(&"menu51.follow".to_string()));
}
