//! r46:drum-song (ADR 0179, BACKLOG §6n item 51) — song blocks end to end, as a user reaches
//! them: `CantusApp::assemble` with the real engine handle; a song of intro, verse and chorus
//! sections; *Drum part from sections* on a Tympanum track (the track menu's action); the
//! song rendered offline through the engine's compile (the path export takes), its onsets
//! where the grooves put them; *Vary* and *Fill every 4 bars* on the verse's block changing
//! only the verse; a clip edited by hand kept when its block is laid again; and every step
//! undone back to the bit.
//!
//! `CANTUS_DRUM_SONG_WAV=<path>` writes the laid song to a WAV for listening
//! (`tools/drums/listen.sh`).

use cantus_core::arrange::{ArrangeCommand, Section, SectionId};
use cantus_core::drumsong as ds;
use cantus_core::inst::NativeSpec;
use cantus_core::*;
use cantus_engine::{render, EngineHandle, RenderOptions};
use cantus_ui::app::Files;
use cantus_ui::views::drum_blocks;
use cantus_ui::CantusApp;
use std::path::Path;

const RATE: f32 = 48_000.0;

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// Intro 4 bars, verse 8, chorus 8, on a Tympanum track.
fn song() -> Project {
    let mut p = Project::new("Drum song");
    let mut t = p.make_track("Drums");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    p.tracks.push(t);
    let bar = p.time_signature.ticks_per_bar();
    let mut at = Ticks::ZERO;
    for (i, (name, bars)) in [("Intro", 4i64), ("Verse", 8), ("Chorus", 8)]
        .iter()
        .enumerate()
    {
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

fn assembled(p: Project) -> CantusApp {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false)
}

fn rendered(app: &mut CantusApp, bars: i64) -> Vec<f32> {
    let p = app.project().clone();
    let bar = p.time_signature.ticks_per_bar();
    let snap = app.engine.compile_for_render(&p, 1);
    render(
        snap,
        &RenderOptions {
            end: Some(Ticks(bar.0 * bars)),
            tail_seconds: 0.0,
            ..Default::default()
        },
    )
    .unwrap()
    .samples
}

/// The track's notes on the timeline in `[from, to)`: (tick, key, velocity), sorted.
fn notes_in(app: &CantusApp, from: Ticks, to: Ticks) -> Vec<(i64, u8, u8)> {
    let t = &app.project().tracks[0];
    let mut out = Vec::new();
    for c in &t.clips {
        for n in &c.notes {
            let at = c.start + n.start - c.offset;
            if n.start >= c.offset && n.start < c.offset + c.length && at >= from && at < to {
                out.push((at.0, n.pitch, n.velocity));
            }
        }
    }
    out.sort_unstable();
    out
}

/// The seconds a tick sounds at (the song's one tempo).
fn secs(app: &CantusApp, at: Ticks) -> f32 {
    let bpm = app.project().tempo_bpm as f32;
    at.0 as f32 / PPQ as f32 * 60.0 / bpm
}

/// RMS of the left channel over `[t0, t1)` seconds.
fn rms(x: &[f32], t0: f32, t1: f32) -> f32 {
    let a = ((t0.max(0.0) * RATE) as usize * 2).min(x.len());
    let b = ((t1.max(0.0) * RATE) as usize * 2).min(x.len());
    let (mut e, mut n) = (0.0f64, 0usize);
    for f in x[a..b].chunks_exact(2) {
        e += (f[0] as f64).powi(2);
        n += 1;
    }
    (e / n.max(1) as f64).sqrt() as f32
}

#[test]
fn a_drum_part_from_sections_varies_fills_keeps_a_hand_edit_and_undoes_to_the_bit() {
    let mut a = assembled(song());
    let start = a.project().clone();
    let t = a.project().tracks[0].id;
    let bar = a.project().time_signature.ticks_per_bar();
    let b = |n: i64| Ticks(bar.0 * n);
    // *Drum part from sections*: a block per section, laid in one undo step.
    let steps = a.bus.history().len();
    assert!(drum_blocks::make_part(&mut a, t));
    assert_eq!(a.bus.history().len(), steps + 1);
    let part = ds::part_of(a.project(), t).unwrap().clone();
    assert_eq!(
        part.blocks
            .iter()
            .map(|b| b.name.as_str())
            .collect::<Vec<_>>(),
        ["Intro", "Verse", "Chorus"]
    );
    let intro = notes_in(&a, b(0), b(4));
    let chorus = notes_in(&a, b(12), b(20));
    assert!(!intro.is_empty() && !chorus.is_empty());
    // Rendered: an onset at the grooves' kicks and snares in the first bars.
    let audio = rendered(&mut a, 6);
    let hits: Vec<(i64, u8, u8)> = notes_in(&a, b(0), b(6))
        .into_iter()
        .filter(|(_, k, v)| matches!(k, 36 | 38 | 40) && *v >= 60)
        .collect();
    assert!(hits.len() >= 8, "{hits:?}");
    let heard = hits
        .iter()
        .filter(|(at, _, _)| {
            let s = secs(&a, Ticks(*at));
            rms(&audio, s, s + 0.012) > 1.5 * rms(&audio, s - 0.012, s - 0.002) + 1e-5
        })
        .count();
    assert!(
        heard * 10 >= hits.len() * 9,
        "onsets heard at {heard} of {} kicks and snares",
        hits.len()
    );
    // Vary and Fill every 4 bars on the verse: the verse changes, nothing else does.
    let verse_before = notes_in(&a, b(4), b(12));
    assert!(drum_blocks::set_block(&mut a, t, "Verse", |bl| {
        bl.vary = 2;
        bl.fill.every = 4;
    }));
    assert_eq!(notes_in(&a, b(0), b(4)), intro, "the intro moved");
    assert_eq!(notes_in(&a, b(12), b(20)), chorus, "the chorus moved");
    let verse = notes_in(&a, b(4), b(12));
    assert_ne!(verse, verse_before);
    assert!(verse.len() > verse_before.len(), "busier is denser");
    let part = ds::part_of(a.project(), t).unwrap().clone();
    let fills: Vec<&ds::LaidClip> = part
        .laid
        .iter()
        .filter(|l| l.kind == ds::LaidKind::Fill)
        .collect();
    assert_eq!(fills.len(), 2);
    let ends: Vec<Ticks> = fills
        .iter()
        .map(|f| ds::record_start(a.project(), f).unwrap() + f.length)
        .collect();
    assert_eq!(
        ends,
        vec![b(8), b(12)],
        "the fills end each four-bar phrase on its bar"
    );
    // The intro renders the same to the bit.
    let again = rendered(&mut a, 4);
    let n = ((secs(&a, b(4)) - 0.05) * RATE) as usize * 2;
    assert_eq!(&again[..n], &audio[..n], "the intro's sound changed");
    // One chorus clip made its own and edited by hand; the chorus laid again keeps it.
    let target = part
        .laid
        .iter()
        .find(|l| l.block == "chorus" && l.kind == ds::LaidKind::Groove)
        .unwrap()
        .clip;
    assert!(a.exec(Command::SetClipLink {
        track: t,
        clip: target,
        link: None,
    }));
    let mut notes = a
        .project()
        .track(t)
        .unwrap()
        .clip(target)
        .unwrap()
        .notes
        .clone();
    notes[0].velocity = 20;
    assert!(a.exec(Command::SetNotes {
        track: t,
        clip: target,
        notes,
    }));
    assert!(drum_blocks::edited(a.project(), t, target));
    let edited = a.project().track(t).unwrap().clip(target).unwrap().clone();
    assert!(drum_blocks::set_block(&mut a, t, "Chorus", |bl| bl.vary = -1));
    assert_eq!(
        a.project().track(t).unwrap().clip(target),
        Some(&edited),
        "the hand edit was overwritten"
    );
    assert!(drum_blocks::edited(a.project(), t, target));
    // *Back to the block's groove* lays it again; undone, the edit is back.
    assert!(drum_blocks::back_to_block(&mut a, t, target));
    assert!(a.project().track(t).unwrap().clip(target).is_none());
    a.undo();
    assert_eq!(a.project().track(t).unwrap().clip(target), Some(&edited));
    if let Ok(path) = std::env::var("CANTUS_DRUM_SONG_WAV") {
        let song = rendered(&mut a, 20);
        write_wav(&path, &song);
    }
    // Everything undone: back to the bit.
    while a.bus.history().len() > steps {
        a.undo();
    }
    let mut back = a.project().clone();
    back.next_id = start.next_id;
    assert_eq!(back, start, "undo all");
}

fn write_wav(path: &str, x: &[f32]) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
    let g = (0.89 / peak).min(1.0);
    for v in x {
        w.write_sample((v * g * 32_767.0) as i16).unwrap();
    }
    w.finalize().unwrap();
}

#[test]
fn the_part_is_kept_with_the_song() {
    let mut a = assembled(song());
    let t = a.project().tracks[0].id;
    assert!(drum_blocks::make_part(&mut a, t));
    let text = cantus_project::format::ProjectFile::wrap(a.project().clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    let back = cantus_project::format::parse(&text, true)
        .unwrap()
        .file
        .project;
    assert_eq!(back.drum_parts, a.project().drum_parts);
}

/// r46:drum-song (review C4) — a block's settings close when their part goes and when another
/// song comes in (they never reattach to another project's track of the same id).
#[test]
fn the_block_settings_close_when_their_part_or_project_goes() {
    let mut a = assembled(song());
    let t = a.project().tracks[0].id;
    assert!(drum_blocks::make_part(&mut a, t));
    let ctx = egui::Context::default();
    drum_blocks::set_open_block(&ctx, &a, Some((t, "Verse".into())));
    assert!(drum_blocks::open_block(&ctx, &a).is_some());
    assert!(drum_blocks::remove_part(&mut a, t));
    assert!(
        drum_blocks::open_block(&ctx, &a).is_none(),
        "its part is gone"
    );
    a.undo();
    assert!(
        drum_blocks::open_block(&ctx, &a).is_some(),
        "and back with it"
    );
    let other = song();
    assert!(a.exec(Command::ReplaceProject {
        project: Box::new(other),
    }));
    assert!(
        drum_blocks::open_block(&ctx, &a).is_none(),
        "another song: closed, even if a track has the same id"
    );
}

/// r46:drum-song (review C5) — laid clips are named in the interface's language, as the
/// Grooves panel names its clips; a crash is «Crash» in both.
#[test]
fn laid_clips_are_named_in_the_interfaces_language() {
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        let mut a = assembled(song());
        cantus_ui::i18n::set_thread_locale(lang);
        let t = a.project().tracks[0].id;
        assert!(drum_blocks::make_part(&mut a, t));
        let part = ds::part_of(a.project(), t).unwrap().clone();
        let verse = part.block("Verse").unwrap();
        let want = cantus_ui::grooves::clip_name(&verse.groove);
        let names: Vec<String> = part
            .laid
            .iter()
            .filter(|l| l.block == "verse")
            .filter_map(|l| a.project().tracks[0].clip(l.clip))
            .map(|c| c.name.clone())
            .collect();
        assert!(
            !names.is_empty() && names.iter().all(|n| *n == want),
            "{lang:?}: {names:?}"
        );
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    }
}

/// r46:drum-song (review 8) — the Grooves panel and the song blocks lay a groove on the same
/// keys of the same track: a sampler that names only its shaker plays the kick on 36 in both.
#[test]
fn the_grooves_panel_and_the_blocks_use_one_kit_map() {
    use cantus_core::drumgroove::Role;
    let mut p = Project::new("GM");
    let mut t = p.make_track("Sampler");
    t.score.drum_names = vec![cantus_core::notation::DrumName {
        key: 82,
        name: "Shaker".into(),
    }];
    let panel = cantus_ui::grooves::kit_map(&t);
    let blocks = ds::kit_map(&t);
    for r in Role::ALL {
        assert_eq!(panel.key(r), blocks.key(r), "{r:?}");
    }
    assert_eq!(blocks.key(Role::Kick), Some(36));
    let g = &cantus_core::drumgroove_lib::GrooveLib::builtin().all()[0];
    let a = cantus_core::drumgroove_kit::place(g, &panel, Ticks::ZERO);
    let b = cantus_core::drumgroove_kit::place(g, &blocks, Ticks::ZERO);
    assert_eq!(a.notes, b.notes);
}

/// r46:drum-song (review C9) — a style with sixty grooves (saved ones added) is longer than
/// the room its list may take: the list scrolls inside the window.
#[test]
fn a_long_groove_list_scrolls_inside_the_window() {
    use cantus_ui::kit::menu::{Check, Item};
    use cantus_ui::kit::text::Src;
    let s = cantus_ui::kit::Style::current();
    let names: Vec<String> = (0..60).map(|i| format!("Groove {i}")).collect();
    let items: Vec<Item<'_>> = names
        .iter()
        .map(|n| Item::Action {
            label: Src::Str(n),
            check: Check::None,
            shortcut: None,
            submenu: false,
            enabled: true,
        })
        .collect();
    let screen = 900.0;
    let room = drum_blocks::list_room(screen, &s);
    assert!(room < screen, "the list stays inside the window");
    assert!(
        cantus_ui::kit::menu::height_in(&items, &s) > room,
        "sixty grooves need the scroll"
    );
}
