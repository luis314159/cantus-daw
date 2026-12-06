//! r45:roll-views — the design sheet of the other views of the same notes (ADR 0172): a
//! guitar part in the piano roll with the tab lane under it (and the staff under both), a
//! bass line, and a drum part on its named rows. Night and Paper, English and Spanish, 100
//! and 125 %: `cargo run -p cantus-ui --example shoot_roll_views -- <dir> [filter…]`.

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::Locale;
use cantus_ui::CantusApp;
use egui::vec2;
use std::path::PathBuf;

#[path = "shots_common/studio.rs"]
mod studio;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let filters: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    // fix-ui: "drums-start" — a part begun (a kick and a snare): the kit's standard pieces.
    for part in [
        "guitar",
        "guitar-staff",
        "bass",
        "drums",
        "drums-all",
        "drums-start",
    ] {
        for theme in ["night", "paper"] {
            for lang in [Locale::En, Locale::Es] {
                for scale in [1.0f32, 1.25] {
                    let name = format!(
                        "views-{part}-{theme}-{}-{}",
                        lang.code(),
                        (scale * 100.0) as u32
                    );
                    if !filters.is_empty() && !filters.iter().any(|f| name.contains(f.as_str())) {
                        continue;
                    }
                    cantus_ui::i18n::set_locale(lang);
                    let path = dir.join(format!("{name}.png"));
                    shoot(&path, part, theme, scale);
                    println!("wrote {}", path.display());
                }
            }
        }
    }
}

/// A note's techniques and their values, as the parts below write them.
type Techs = &'static [(TechId, i16)];

fn with(ids: &[(TechId, i16)]) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for (id, v) in ids {
        n = n.with(Tech::with(*id, *v));
    }
    n.non_empty()
}

/// The guitar part: a strummed E major, palm-muted eighths and a chuck, a harmonic, a bend
/// and its release, a hammer-on, a pull-off, a slide, vibrato.
pub fn guitar() -> Project {
    let mut p = Project::new("Guitar");
    p.tempo_bpm = 96.0;
    let mut t = p.make_track("Steel guitar");
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert("z0.gen".into(), 7.0); // the built-in pluck: a plucked string
    t.instrument = InstrumentSpec::Native(spec);
    let mut c = p.make_clip("Riff", Ticks::ZERO, Ticks::beats(8));
    let chord: Vec<Note> = [40u8, 47, 52, 56, 59, 64]
        .iter()
        .map(|k| p.make_note(Ticks::ZERO, Ticks::QUARTER, *k, 100))
        .collect();
    c.notes.extend(cantus_ui::views::piano_roll::strum::strum(
        &chord,
        &cantus_ui::views::piano_roll::strum::Strum {
            dir: Bow::Down,
            ..Default::default()
        },
        PPQ as f64 * 96.0 / 60_000.0,
    ));
    let eighth = PPQ / 2;
    let line: &[(i64, i64, u8, Techs)] = &[
        (2, 1, 40, &[(tech::PALM_MUTE, 0)]),
        (3, 1, 40, &[(tech::PALM_MUTE, 0)]),
        (4, 1, 40, &[(tech::DEAD_NOTE, 0)]),
        (5, 1, 43, &[(tech::PALM_MUTE, 0)]),
        (6, 2, 76, &[(tech::HARMONIC, 0)]),
        (8, 2, 69, &[(tech::BEND, 200)]),
        (10, 1, 69, &[(tech::RELEASE_BEND, 200)]),
        (11, 1, 67, &[]),
        (12, 1, 69, &[(tech::HAMMER_ON, 0)]),
        (13, 1, 67, &[(tech::PULL_OFF, 0)]),
        (14, 2, 71, &[(tech::SLIDE, 0), (tech::VIBRATO, 0)]),
    ];
    for &(at, len, key, ids) in line {
        let mut n = p.make_note(Ticks(eighth * at), Ticks(eighth * len), key, 96);
        n.tech = with(ids);
        c.notes.push(n);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// A bass line in four strings: roots and a walk-up, a slide into the last note.
fn bass() -> Project {
    let mut p = guitar();
    let t = &mut p.tracks[0];
    t.name = "Bass".into();
    t.score.tab = Some(tab::Tuning::standard(4));
    let mut c = p.make_clip("Walk", Ticks::ZERO, Ticks::beats(8));
    let line: &[(i64, u8, Techs)] = &[
        (0, 28, &[]),
        (1, 28, &[(tech::PALM_MUTE, 0)]),
        (2, 31, &[]),
        (3, 33, &[]),
        (4, 35, &[(tech::HAMMER_ON, 0)]),
        (5, 36, &[]),
        (6, 38, &[(tech::SLIDE, 0)]),
        (7, 40, &[(tech::VIBRATO, 0)]),
    ];
    for &(beat, key, ids) in line {
        let mut n = p.make_note(Ticks::beats(beat), Ticks::QUARTER, key, 100);
        n.tech = with(ids);
        c.notes.push(n);
    }
    p.tracks[0].clips = vec![c];
    p
}

/// A drum part on Tympanum: kick, snare, hats and a crash — six rows of its 47.
fn drums() -> Project {
    let mut p = Project::new("Drums");
    p.tempo_bpm = 100.0;
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
    let six = PPQ / 2;
    for i in 0..16 {
        let at = Ticks(six * i);
        c.notes
            .push(p.make_note(at, Ticks(six / 2), if i % 4 == 3 { 46 } else { 42 }, 80));
        if i % 4 == 0 {
            c.notes.push(p.make_note(at, Ticks(six / 2), 36, 110));
        }
        if i % 4 == 2 {
            c.notes.push(p.make_note(at, Ticks(six / 2), 38, 105));
        }
    }
    c.notes.push(p.make_note(Ticks::ZERO, Ticks(six), 49, 115));
    c.notes
        .push(p.make_note(Ticks(six * 15), Ticks(six / 2), 45, 90));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn shoot(path: &std::path::Path, part: &str, theme: &str, scale: f32) {
    use cantus_ui::kit::appearance::Mode;
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let th = if theme == "paper" {
        cantus_ui::theme::default_light_theme()
    } else {
        cantus_ui::theme::default_theme()
    };
    cantus_ui::theme::apply(&th, &ctx);
    let mut song = match part {
        "bass" => bass(),
        "drums" | "drums-all" => drums(),
        "drums-start" => {
            let mut p = drums();
            let c = &mut p.tracks[0].clips[0];
            c.notes.retain(|n| n.pitch == 36 || n.pitch == 38);
            p
        }
        _ => guitar(),
    };
    if part == "drums-all" {
        song.tracks[0].score.all_rows = true;
    }
    let mut app = CantusApp::from_parts(Some(song), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-roll-views");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    let (preset, mode) = if theme == "paper" {
        (cantus_ui::kit::appearance::DEFAULT_LIGHT, Mode::Light)
    } else {
        (cantus_ui::kit::appearance::DEFAULT_DARK, Mode::Dark)
    };
    app.appearance.mode = mode;
    app.appearance.assign(mode, format!("preset:{preset}"));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    let t = app.project().tracks[0].id;
    let c = app.project().tracks[0].clips[0].id;
    app.select_clip(t, c);
    app.focus_piano_roll();
    app.score.split_open = part == "guitar-staff";
    if part.starts_with("guitar") {
        // The bend selected, as the tab shows a selection.
        let id = app.project().tracks[0].clips[0]
            .notes
            .iter()
            .find(|n| n.tech.is_some_and(|x| x.has(tech::BEND)))
            .map(|n| n.id);
        app.selected_notes = id.into_iter().collect();
    }
    let mut frame = 0;
    let size = if part == "guitar-staff" {
        vec2(1280.0, 900.0)
    } else {
        vec2(1280.0, 760.0)
    };
    cantus_ui::raster::shoot(&ctx, size, scale, 8, Some(path), |root| {
        frame += 1;
        if frame == 2 {
            cantus_ui::views::piano_roll::fit_clip(&mut app, t, c);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| cantus_ui::views::piano_roll::show(&mut app, ui));
    });
}
