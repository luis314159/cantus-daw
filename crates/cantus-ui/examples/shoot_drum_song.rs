//! r46:drum-song — the shots of the drum grid by piece and the song blocks (ADR 0179): a
//! Tympanum groove in the piano roll folded, with the snare unfolded and the stroke brush on,
//! and as one row per stroke; a song of sections laid as a drum part in the arrangement (the
//! verse busier with fills every four bars, a chorus clip edited by hand, a block's settings
//! open). Night and Paper, English and Spanish, 100 and 125 %:
//! `cargo run -p cantus-ui --example shoot_drum_song -- <dir> [filter…]`.

use cantus_core::arrange::{ArrangeCommand, Section, SectionId};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::Locale;
use cantus_ui::views::{drum_blocks, drum_grid_groups as gg};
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
    for part in [
        "grid-folded",
        "grid-unfolded",
        "grid-strokes",
        "blocks",
        "blocks-open",
    ] {
        for theme in ["night", "paper"] {
            for lang in [Locale::En, Locale::Es] {
                for scale in [1.0f32, 1.25] {
                    let name = format!("{part}-{theme}-{}-{}", lang.code(), (scale * 100.0) as u32);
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

/// The mock-up's groove: two bars, a fill on the last beat.
fn groove() -> Project {
    let mut p = Project::new("Drums");
    p.tempo_bpm = 100.0;
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
    let s16 = PPQ / 4;
    let hit = |p: &mut Project, c: &mut Clip, k: u8, step: i64, v: u8| {
        c.notes
            .push(p.make_note(Ticks(s16 * step), Ticks(s16), k, v));
    };
    for s in [0, 8, 10, 16, 24] {
        hit(&mut p, &mut c, 36, s, 110);
    }
    for (k, s) in [(38, 4), (38, 20), (40, 12), (92, 11), (91, 28)] {
        hit(&mut p, &mut c, k, s, 104);
    }
    for s in [0, 2, 4, 6, 8, 10, 12, 16, 18, 20, 22, 24, 26] {
        hit(&mut p, &mut c, 42, s, 80);
    }
    hit(&mut p, &mut c, 46, 14, 90);
    hit(&mut p, &mut c, 44, 28, 70);
    hit(&mut p, &mut c, 44, 30, 70);
    for (k, s) in [(48, 29), (45, 30), (43, 31), (49, 0)] {
        hit(&mut p, &mut c, k, s, 100);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// A song of named sections on a drum track, with a bass and a pad for context.
fn song() -> Project {
    let mut p = Project::new("Song");
    p.tempo_bpm = 110.0;
    let mut t = p.make_track("Drums");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    p.tracks.push(t);
    let bar = p.time_signature.ticks_per_bar();
    let mut at = Ticks::ZERO;
    let names = [
        ("Intro", 4i64),
        ("Verse", 8),
        ("Chorus", 8),
        ("Verse", 8),
        ("Chorus", 8),
        ("Outro", 4),
    ];
    for (i, (name, bars)) in names.iter().enumerate() {
        let s = Section {
            id: SectionId(p.alloc_id()),
            start: at,
            length: Ticks(bar.0 * bars),
            name: name.to_string(),
            color: None,
        };
        at += s.length;
        Command::Arrange(ArrangeCommand::InsertSection {
            index: i,
            section: s,
        })
        .apply(&mut p)
        .unwrap();
    }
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
    let blocks = part.starts_with("blocks");
    let song_p = if blocks { song() } else { groove() };
    let mut app = CantusApp::from_parts(Some(song_p), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-drum-song");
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
    app.settings.roll.drum_by_piece = part != "grid-strokes";
    app.settings.roll.drum_stroke.clear();
    let t = app.project().tracks[0].id;
    if blocks {
        drum_blocks::make_part(&mut app, t);
        drum_blocks::set_block(&mut app, t, "Verse", |b| {
            b.vary = 2;
            b.fill.every = 4;
            b.fill.crash = true;
        });
        drum_blocks::set_block(&mut app, t, "Chorus", |b| {
            b.vary = 1;
            b.fill.every = 8;
            b.fill.crash = true;
        });
        // One chorus clip made its own and edited by hand.
        let part_now = cantus_core::drumsong::part_of(app.project(), t)
            .unwrap()
            .clone();
        if let Some(l) = part_now.laid.iter().filter(|l| l.block == "chorus").nth(1) {
            let clip = l.clip;
            app.exec(Command::SetClipLink {
                track: t,
                clip,
                link: None,
            });
            let mut notes = app
                .project()
                .track(t)
                .unwrap()
                .clip(clip)
                .unwrap()
                .notes
                .clone();
            if let Some(n) = notes.first_mut() {
                n.velocity = 30;
            }
            app.exec(Command::SetNotes {
                track: t,
                clip,
                notes,
            });
        }
        app.arrangement.scroll_beats = 0.0;
        app.arrangement.px_per_beat = 7.4;
        app.focus_arrangement();
    } else {
        let c = app.project().tracks[0].clips[0].id;
        if part == "grid-unfolded" {
            let snare = gg::pieces(app.project().track(t).unwrap())
                .unwrap()
                .into_iter()
                .find(|p| p.strokes[0].key == 38)
                .unwrap();
            gg::set_open(&mut app, t, &snare.id, true);
            gg::set_stroke(&mut app, "open");
        }
        app.select_clip(t, c);
        app.focus_piano_roll();
    }
    let mut frame = 0;
    let size = if blocks {
        vec2(1400.0, 620.0)
    } else {
        vec2(1280.0, 860.0)
    };
    cantus_ui::raster::shoot(&ctx, size, scale, 8, Some(path), |root| {
        frame += 1;
        if !blocks && frame == 2 {
            let c = app.project().tracks[0].clips[0].id;
            cantus_ui::views::piano_roll::fit_clip(&mut app, t, c);
        }
        if part == "blocks-open" && frame == 3 {
            drum_blocks::set_open_block(root.ctx(), &app, Some((t, "Chorus".into())));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| {
                if blocks {
                    cantus_ui::views::arrangement::show(&mut app, ui)
                } else {
                    cantus_ui::views::piano_roll::show(&mut app, ui)
                }
            });
    });
}
