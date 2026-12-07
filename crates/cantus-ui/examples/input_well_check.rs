//! Round 46, `input-well` (ADR 0176): the strip input on a real interface, for the
//! integrator's and the owner's driver checks (`docs/beta-checklist.md`, *Ronda 46*). It opens
//! the audio device Cantus's settings name (the user's driver — WASAPI or ASIO — rate and
//! buffer), never writing the user's files: the settings are read from a copy in a scratch
//! data folder.
//!
//! ```text
//! cargo run -p cantus-ui --example input_well_check -- list
//! cargo run -p cantus-ui --example input_well_check -- record 1,2,3-4 [--seconds=4] [--out=<dir>]
//!     [--driver=<name>] [--device=<name>] [--input-device=<name>]
//! ```
//!
//! `list` prints the open input device's inputs as the input menu groups them (the pairs
//! under *<device> · stereo*, each channel under *<device> · mono*, the user's channel names).
//! `record` puts each input given (`1` a channel, `3-4` a pair) on a strip of its own through
//! *Add inputs…*'s command — one strip and one armed audio track each — records `--seconds`
//! through the app's own record button, and prints each take: its strip, input, file,
//! channels, length, peak and RMS in dBFS, and the recording latency it was placed by. Speak,
//! play or clap into each input in turn while it records; a silent input reads −inf.
//! Takes are written under `--out` (default: the scratch folder, printed).

use cantus_core::audio::TrackInput;
use cantus_ui::app::Files;
use cantus_ui::views::input_well as well;
use cantus_ui::CantusApp;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| {
        args.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let words: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    let Some(cmd) = words.first().copied() else {
        eprintln!("usage: input_well_check list | record 1,2,3-4 [--seconds=4] [--out=<dir>]");
        std::process::exit(2);
    };
    // The user's settings, read from a copy: nothing here writes the user's files.
    let real = cantus_ui::app::data_dir();
    let scratch =
        std::env::temp_dir().join(format!("cantus-input-well-check-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).expect("a scratch folder");
    let settings = cantus_ui::settings::settings_path(&real);
    if settings.exists() {
        std::fs::copy(&settings, cantus_ui::settings::settings_path(&scratch))
            .expect("copy the settings");
    }
    std::env::set_var("CANTUS_DATA_DIR", &scratch);
    let mut files = Files::read(&scratch, None);
    if let Some(d) = value("--driver=") {
        files.settings.audio.driver = Some(d);
    }
    if let Some(d) = value("--device=") {
        files.settings.audio.device = Some(d);
    }
    if let Some(d) = value("--input-device=") {
        files.settings.audio.input_device = Some(d);
    }
    let engine = cantus_ui::app::start_engine(&files.settings);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let mut project = cantus_core::Project::new("Input check");
    project.recording.count_in_bars = 0;
    let mut app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
    app.workflow.start.close();
    let mut t = 0.0;
    let mut frame = |app: &mut CantusApp| {
        t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1600.0, 900.0),
            )),
            time: Some(t),
            ..Default::default()
        };
        // Headless: no painter takes the textures, so they are cleared (as the test harness does).
        ctx.run_ui(input, |ui| {
            let mut f = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut f);
        })
        .textures_delta
        .clear();
    };
    // A few frames: the engine reports its device, the channel names are looked up.
    for _ in 0..30 {
        frame(&mut app);
        std::thread::sleep(Duration::from_millis(16));
    }
    let channels = app.input_channels();
    let device = well::device_name(&app);
    println!(
        "asked: driver {}  output {}  |  opened: driver {}  input {}  ({channels} inputs, {} Hz, buffer {:?})",
        app.settings.audio.driver.as_deref().unwrap_or("(default)"),
        app.settings.audio.device.as_deref().unwrap_or("(default)"),
        app.engine.driver_name(),
        device,
        app.engine.sample_rate,
        app.engine.device_buffer()
    );
    // A driver asked for and another opened is a failed check, never a quiet pass.
    if let Some(asked) = app.settings.audio.driver.as_deref() {
        if !asked.eq_ignore_ascii_case(app.engine.driver_name()) {
            eprintln!(
                "the {asked} driver did not open ({} instead){}",
                app.engine.driver_name(),
                if cantus_engine::devices::asio_built() {
                    ""
                } else {
                    " — this build has no ASIO (the `asio` feature and the SDK)"
                }
            );
            std::process::exit(3);
        }
    }
    match cmd {
        "list" => {
            for r in well::add_rows(&app, channels, &device) {
                match r {
                    well::AddRow::Band(b) => println!("  {b}"),
                    well::AddRow::Tick { input, label, .. } => println!(
                        "      {label:<24} ({})",
                        if input.stereo {
                            format!("channels {}-{}", input.first + 1, input.first + 2)
                        } else {
                            format!("channel {}", input.first + 1)
                        }
                    ),
                    well::AddRow::NoDevice => println!("  (no input device is open)"),
                    _ => {}
                }
            }
        }
        "record" => {
            let picks: Vec<TrackInput> = words
                .get(1)
                .copied()
                .unwrap_or("1")
                .split(',')
                .filter_map(|w| match w.split_once('-') {
                    Some((a, _)) => a
                        .trim()
                        .parse::<u16>()
                        .ok()
                        .map(|a| TrackInput::stereo(a - 1)),
                    None => w
                        .trim()
                        .parse::<u16>()
                        .ok()
                        .map(|a| TrackInput::mono(a - 1)),
                })
                .filter(|i| usize::from(i.first + u16::from(i.stereo)) < channels)
                .collect();
            if picks.is_empty() {
                eprintln!("no input of the device was named ({channels} inputs)");
                std::process::exit(1);
            }
            if let Some(cmd) = well::add_inputs_command(&mut app, &picks) {
                app.exec(cmd);
            }
            let seconds: f64 = value("--seconds=")
                .and_then(|s| s.parse().ok())
                .unwrap_or(4.0);
            println!("recording {seconds} s from {} input(s)…", picks.len());
            app.start_recording();
            println!(
                "pass started: {}; status: {:?}",
                app.is_recording(),
                app.status.text
            );
            let t0 = Instant::now();
            while t0.elapsed().as_secs_f64() < seconds {
                frame(&mut app);
                std::thread::sleep(Duration::from_millis(16));
            }
            app.stop_recording();
            // The takes are written off the audio thread: wait (bounded) until every armed
            // track holds one.
            let armed = |app: &CantusApp| {
                app.project()
                    .tracks
                    .iter()
                    .filter(|t| t.input.is_some())
                    .all(|t| t.clips.iter().any(|c| c.audio.is_some() && c.lane == 0))
            };
            let t1 = Instant::now();
            while !armed(&app) && t1.elapsed() < Duration::from_secs(10) {
                frame(&mut app);
                std::thread::sleep(Duration::from_millis(16));
            }
            if !armed(&app) {
                println!(
                    "after 10 s some takes are missing (recording: {}; status: {:?})",
                    app.is_recording(),
                    app.status.text
                );
            }
            let lat = app.engine.pass_latency();
            println!(
                "placed back by {} frames (input {} + output {} + plug-ins {} + queue {} + offset {})",
                lat.total(),
                lat.input,
                lat.output,
                lat.plugin,
                lat.queue,
                lat.offset
            );
            let out = value("--out=").map(PathBuf::from);
            let p = app.project().clone();
            for t in p.tracks.iter().filter(|t| t.input.is_some()) {
                let strip = t.strip.and_then(|s| p.strip_number(s)).unwrap_or(0);
                let Some(clip) = t.clips.iter().find(|c| c.audio.is_some() && c.lane == 0) else {
                    println!("strip {strip:>2}  {:<16} no take", t.name);
                    continue;
                };
                let src = clip.audio.as_ref().map(|a| a.source);
                let Some(path) = src
                    .and_then(|s| p.audio_source(s))
                    .map(|s| PathBuf::from(&s.path))
                else {
                    continue;
                };
                let (ch, frames, peak, rms) = measure(&path);
                let shown = match &out {
                    Some(dir) => {
                        let _ = std::fs::create_dir_all(dir);
                        let to = dir.join(format!(
                            "strip{strip:02}-{}.wav",
                            t.name.replace(['/', '\\', ' '], "_")
                        ));
                        let _ = std::fs::copy(&path, &to);
                        to
                    }
                    None => path,
                };
                println!(
                    "strip {strip:>2}  {:<16} {ch} ch  {:.2} s  peak {:>6.1} dBFS  rms {:>6.1} dBFS  {}",
                    t.name,
                    frames as f64 / app.engine.sample_rate,
                    peak,
                    rms,
                    shown.display()
                );
            }
        }
        _ => {
            eprintln!("unknown command {cmd:?}: list | record");
            std::process::exit(2);
        }
    }
    drop(app);
    // The takes stay in the scratch folder unless they were copied out.
    if value("--out=").is_some() {
        let _ = std::fs::remove_dir_all(&scratch);
    }
}

/// A take's channels, frames, peak and RMS (dBFS).
fn measure(path: &std::path::Path) -> (u16, usize, f64, f64) {
    let Ok(mut r) = hound::WavReader::open(path) else {
        return (0, 0, f64::NEG_INFINITY, f64::NEG_INFINITY);
    };
    let ch = r.spec().channels;
    let v: Vec<f32> = r.samples::<f32>().filter_map(Result::ok).collect();
    let peak = v.iter().fold(0f32, |m, x| m.max(x.abs()));
    let rms = (v.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt();
    let db = |x: f64| {
        if x > 0.0 {
            20.0 * x.log10()
        } else {
            f64::NEG_INFINITY
        }
    };
    (
        ch,
        v.len() / usize::from(ch.max(1)),
        db(f64::from(peak)),
        db(rms),
    )
}
