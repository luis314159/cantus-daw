//! r45:roll — the design sheet of the adaptive piano roll (ADR 0170): a guitar part on
//! Exemplar's nylon guitar (a strummed chord, palm mutes, dead notes, a harmonic, a bend, a
//! slide, a hammer-on) with the technique brush on *Palm mute*, the technique lane open, the
//! marks on the notes; and a violin part on Arcus (harmonics, col legno). Night and Paper,
//! English and Spanish, 100 and 125 %, near and far:
//! `cargo run -p cantus-ui --example shoot_roll -- <dir> [filter…]`.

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
    for part in ["guitar", "violin", "map"] {
        // fix-ui: "menu" — the near view with a note's Techniques menu open (review B-H3).
        for zoom in ["near", "far", "menu"] {
            // The technique map's window is shot once, over the near roll.
            if part == "map" && zoom != "near" {
                continue;
            }
            for theme in ["night", "paper"] {
                for lang in [Locale::En, Locale::Es] {
                    for scale in [1.0f32, 1.25] {
                        let name = format!(
                            "roll-{part}-{zoom}-{theme}-{}-{}",
                            lang.code(),
                            (scale * 100.0) as u32
                        );
                        if !filters.is_empty() && !filters.iter().any(|f| name.contains(f.as_str()))
                        {
                            continue;
                        }
                        cantus_ui::i18n::set_locale(lang);
                        let path = dir.join(format!("{name}.png"));
                        shoot(&path, part, zoom, theme, scale);
                        println!("wrote {}", path.display());
                    }
                }
            }
        }
    }
}

fn with(ids: &[TechId]) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for id in ids {
        n = n.with(Tech::of(*id));
    }
    n.non_empty()
}

/// The guitar part: a strummed E major, palm-muted eighths, a chuck, a harmonic, a bend, a
/// slide, a hammer-on.
fn guitar() -> Project {
    let mut p = Project::new("Guitar");
    p.tempo_bpm = 96.0;
    let mut t = p.make_track("Nylon");
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert("z0.gen".into(), 7.0); // the built-in pluck: a plucked string
    t.instrument = InstrumentSpec::Native(spec);
    let mut c = p.make_clip("Riff", Ticks::ZERO, Ticks::beats(8));
    let mut chord: Vec<Note> = [40u8, 47, 52, 56, 59, 64]
        .iter()
        .map(|k| p.make_note(Ticks::ZERO, Ticks::QUARTER, *k, 100))
        .collect();
    chord = cantus_ui::views::piano_roll::strum::strum(
        &chord,
        &cantus_ui::views::piano_roll::strum::Strum {
            dir: Bow::Down,
            ..Default::default()
        },
        PPQ as f64 * 96.0 / 60_000.0,
    );
    c.notes.extend(chord);
    let eighth = Ticks(PPQ / 2);
    let line: &[(i64, i64, u8, &[TechId])] = &[
        (2, 1, 40, &[tech::PALM_MUTE]),
        (3, 1, 40, &[tech::PALM_MUTE]),
        (4, 1, 40, &[tech::DEAD_NOTE]),
        (5, 1, 43, &[tech::PALM_MUTE]),
        (6, 2, 64, &[tech::HARMONIC]),
        (8, 2, 59, &[tech::BEND]),
        (10, 1, 57, &[]),
        (11, 1, 59, &[tech::HAMMER_ON]),
        (12, 2, 62, &[tech::SLIDE]),
        (14, 2, 52, &[tech::PALM_MUTE, tech::HARMONIC]),
    ];
    for &(at, len, key, ids) in line {
        let mut n = p.make_note(Ticks(eighth.0 * at), Ticks(eighth.0 * len), key, 96);
        n.tech = with(ids);
        c.notes.push(n);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// The violin part: arco, harmonics, col legno battuto and tratto, pizzicato.
fn violin() -> Project {
    let mut p = Project::new("Violin");
    p.tempo_bpm = 72.0;
    let mut t = p.make_track("Violin");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::BowedString));
    let mut c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(8));
    let line: &[(f64, f64, u8, &[TechId])] = &[
        (0.0, 1.0, 76, &[tech::SUSTAIN]),
        (1.0, 1.0, 81, &[tech::HARMONIC]),
        (2.0, 1.0, 88, &[tech::HARMONIC]),
        (3.0, 0.5, 69, &[tech::COL_LEGNO]),
        (3.5, 0.5, 69, &[tech::COL_LEGNO]),
        (4.0, 1.0, 72, &[tech::COL_LEGNO_TRATTO]),
        (5.0, 1.0, 74, &[tech::TREMOLO, tech::SUL_PONTICELLO]),
        (6.0, 1.0, 67, &[tech::PIZZICATO]),
    ];
    for &(at, len, key, ids) in line {
        let mut n = p.make_note(
            Ticks::from_beats_f64(at),
            Ticks::from_beats_f64(len),
            key,
            90,
        );
        n.tech = with(ids);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// A hosted library (a CLAP string library) whose technique map the user made: key-switches
/// from key 24, a controller, a program change, and the ordinario's own key-switch.
fn library() -> Project {
    use cantus_core::play_profile_map::{TechMap, TechMapEntry, TechOut};
    let mut p = Project::new("Strings");
    p.tempo_bpm = 90.0;
    let mut t = p.make_track("Strings library");
    t.instrument = InstrumentSpec::External(ExternalPlugin::new(
        PluginFormat::Clap,
        "org.example.strings",
        "Strings",
    ));
    let key = |key: u8| TechOut::Key { key, velocity: 100 };
    let e = |tech: TechId, out: TechOut| TechMapEntry {
        tech,
        out: vec![out],
    };
    t.tech_map = Some(Box::new(TechMap {
        entries: vec![
            e(tech::STACCATO, key(25)),
            e(tech::PIZZICATO, key(26)),
            e(tech::TREMOLO, key(27)),
            e(tech::SUL_PONTICELLO, TechOut::Cc { cc: 32, value: 5 }),
            e(tech::HARMONIC, TechOut::Program { program: 12 }),
        ],
        default: vec![key(24)],
        hidden_keys: Some((24, 27)),
        ..TechMap::default()
    }));
    let mut c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(8));
    let line: &[(f64, f64, u8, &[TechId])] = &[
        (0.0, 1.0, 67, &[]),
        (1.0, 0.5, 69, &[tech::STACCATO]),
        (1.5, 0.5, 71, &[tech::STACCATO]),
        (2.0, 2.0, 72, &[tech::TREMOLO]),
        (4.0, 1.0, 74, &[tech::PIZZICATO]),
        (5.0, 1.0, 76, &[tech::PIZZICATO]),
        (6.0, 2.0, 79, &[tech::HARMONIC]),
    ];
    for &(at, len, key, ids) in line {
        let mut n = p.make_note(
            Ticks::from_beats_f64(at),
            Ticks::from_beats_f64(len),
            key,
            90,
        );
        n.tech = with(ids);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn shoot(path: &std::path::Path, part: &str, zoom: &str, theme: &str, scale: f32) {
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
    let song = match part {
        "guitar" => guitar(),
        "violin" => violin(),
        _ => library(),
    };
    let mut app = CantusApp::from_parts(Some(song), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-roll");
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
    app.piano_roll.lanes.art = true;
    app.piano_roll.vel_h = 170.0;
    let brush = match part {
        "guitar" => tech::PALM_MUTE,
        "violin" => tech::HARMONIC,
        _ => tech::PIZZICATO,
    };
    cantus_ui::views::piano_roll::tech::set_brush(&mut app, t, Some(brush));
    if part == "map" {
        use cantus_ui::views::piano_roll::map;
        map::open(&mut app, t);
        map::arm(&mut app, map::Row::Entry(1));
    }
    let mut frame = 0;
    cantus_ui::raster::shoot(&ctx, vec2(1280.0, 760.0), scale, 8, Some(path), |root| {
        frame += 1;
        if frame == 2 {
            cantus_ui::views::piano_roll::fit_clip(&mut app, t, c);
            if zoom == "far" {
                app.piano_roll.px_per_beat *= 0.35;
                app.piano_roll.key_height = 9.0;
            }
        }
        if frame == 4 && zoom == "menu" {
            // The note's menu, as a double-click on the part's last note opens it.
            let n = app.project().tracks[0].clips[0].notes.last().cloned();
            if let Some(n) = n {
                let beat = n.start.as_beats_f64() as f32 + 0.05;
                if let Some(p) = app.piano_roll.point_of(n.pitch, beat) {
                    cantus_ui::views::piano_roll::art::open_menu_for(root.ctx(), n.id, p);
                }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| cantus_ui::views::piano_roll::show(&mut app, ui));
    });
}
