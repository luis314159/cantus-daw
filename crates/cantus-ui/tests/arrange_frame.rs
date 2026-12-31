//! Round 48, `arrange` (ADR 0186): what a frame of the arrangement costs in the calm dress
//! against round 47's, timed in turns beside it at 10 tracks and at 200; and what playing
//! changes of it — the playhead and the headers' levels, nothing else.

mod support;

#[path = "../examples/shots_common/board5.rs"]
mod board5;

use cantus_core::{Project, Ticks};
use cantus_ui::views::arrangement::look::{self, ArrangeLook, CLASSIC};
use cantus_ui::{raster, views, CantusApp};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use support::{app, ctx};

/// The look is the thread's, the clock the machine's: one test at a time.
fn serial() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `n` tracks of eight clips of sixty-four notes, half of them kits.
fn song(n: usize) -> Project {
    let mut p = Project::new("");
    p.tracks.clear();
    for i in 0..n {
        let mut t = p.make_track(format!("Track {i}"));
        if i % 2 == 0 {
            t.instrument = cantus_core::InstrumentSpec::Pulsus(Default::default());
        }
        for c in 0..8i64 {
            let mut clip =
                p.make_clip(format!("Verse {i}"), Ticks::beats(16 * c), Ticks::beats(16));
            for k in 0..64i64 {
                let note = p.make_note(
                    Ticks(Ticks::beats(1).0 * k / 4),
                    Ticks(Ticks::beats(1).0 / 5),
                    36 + ((k * 7) % 24) as u8,
                    60 + (k % 60) as u8,
                );
                clip.notes.push(note);
            }
            t.clips.push(clip);
        }
        p.tracks.push(t);
    }
    p
}

fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1600.0, 1000.0),
        )),
        ..Default::default()
    }
}

fn frame(a: &mut CantusApp, ctx: &egui::Context, l: ArrangeLook) -> Duration {
    look::with(l, || {
        let t0 = Instant::now();
        let mut out = ctx.run_ui(input(), |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::arrangement::show(a, ui));
        });
        let shapes = std::mem::take(&mut out.shapes);
        let prims = ctx.tessellate(shapes, 1.0);
        std::hint::black_box(&prims);
        let dt = t0.elapsed();
        out.textures_delta.clear();
        dt
    })
}

/// The middle of sixty frames of each dress, taken in turns: (calm, classic).
fn both(n: usize) -> (Duration, Duration) {
    let mut a = app(song(n));
    let ctx = ctx();
    let calm = ArrangeLook::default();
    for _ in 0..6 {
        frame(&mut a, &ctx, calm);
        frame(&mut a, &ctx, CLASSIC);
    }
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for _ in 0..60 {
        x.push(frame(&mut a, &ctx, calm));
        y.push(frame(&mut a, &ctx, CLASSIC));
    }
    x.sort();
    y.sort();
    (x[30], y[30])
}

/// The calm dress costs no more than half again what round 47's does, at either size (the
/// two timed in turns, so a busy machine slows both).
#[test]
fn a_calm_frame_costs_about_what_a_classic_one_did() {
    let _one = serial();
    for n in [10, 200] {
        let (calm, classic) = both(n);
        let ratio = calm.as_secs_f64() / classic.as_secs_f64().max(1e-9);
        eprintln!(
            "{n} tracks: calm {:.2} ms, classic {:.2} ms, {ratio:.2}x",
            calm.as_secs_f64() * 1e3,
            classic.as_secs_f64() * 1e3
        );
        assert!(ratio < 1.5, "{n} tracks: {ratio:.2}x");
    }
}

/// r51:theme — the quiet light (ADR 0201) costs a frame of the arrangement next to nothing:
/// a kept mesh and a texture already there. Every theme's light against none, timed in turns
/// on a song that leaves half the lanes empty.
#[test]
fn the_quiet_light_costs_a_frame_next_to_nothing() {
    let _one = serial();
    let calm = ArrangeLook::default();
    for light in &cantus_ui::theme_light::LIGHTS {
        let mut a = app(song(10));
        a.arrangement.px_per_beat = 5.0;
        let ctx = ctx();
        a.arrangement.light.wear(Some(light));
        let until = Instant::now() + Duration::from_secs(60);
        while !a.arrangement.light.has_picture() && Instant::now() < until {
            frame(&mut a, &ctx, calm);
            std::thread::sleep(Duration::from_millis(2));
        }
        // It appears, and stands still.
        for _ in 0..30 {
            frame(&mut a, &ctx, calm);
        }
        assert!(a.arrangement.light.painted().is_some(), "{}", light.id);
        let (mut on, mut off) = (Vec::new(), Vec::new());
        let mut other = Default::default();
        for i in 0..120 {
            let dt = frame(&mut a, &ctx, calm);
            if i % 2 == 0 {
                on.push(dt)
            } else {
                off.push(dt)
            }
            // The one with the light and an empty one change places.
            std::mem::swap(&mut a.arrangement.light, &mut other);
        }
        on.sort();
        off.sort();
        let ratio = on[30].as_secs_f64() / off[30].as_secs_f64().max(1e-9);
        eprintln!(
            "{}: {ratio:.3}x of {:.2} ms",
            light.id,
            off[30].as_secs_f64() * 1e3
        );
        // 30 runs of the five on a busy machine: 0.90 to 1.09, and one at 1.20.
        assert!(ratio < 1.25, "{}: {ratio:.2}x", light.id);
    }
}

/// The board's song drawn `playing` at `at`.
fn drawn(at: Ticks, playing: bool) -> (raster::Canvas, f32, f32) {
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(board5::board(dir.path()));
    for s in a.project().audio_pool.clone() {
        let _ = a.peaks.lookup(&s, a.audio_base(), None);
    }
    a.peaks.wait_idle(Duration::from_secs(30));
    a.arrangement.follow = false;
    a.engine.set_heard_for_tests(at, playing);
    let c = ctx();
    let canvas = raster::shoot(&c, egui::vec2(900.0, 600.0), 1.0, 5, None, |root| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| views::arrangement::show(&mut a, ui));
    });
    let geo = a.arrangement.geometry().expect("drawn");
    let x = geo.x(at.as_beats_f64() as f32);
    (canvas, x, geo.body_top)
}

/// Playing moves the playhead and nothing else in the lanes: a clip under it is drawn as it
/// was, so what is drawn does not change from frame to frame.
#[test]
fn playing_changes_nothing_of_the_lanes_but_the_playhead() {
    let _one = serial();
    let (still, x0, top) = drawn(Ticks::ZERO, false);
    let (playing, x1, _) = drawn(Ticks::beats(18), true);
    let mut other = 0;
    for y in top as usize + 1..540 {
        for x in 205..890 {
            let near = |p: f32| (x as f32 - p).abs() < 3.0;
            if !near(x0) && !near(x1) && still.pixel(x, y) != playing.pixel(x, y) {
                other += 1;
            }
        }
    }
    assert_eq!(other, 0, "pixels of the lanes that playing changed");
}
