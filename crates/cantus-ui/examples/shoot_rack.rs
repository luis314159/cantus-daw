//! Round 48, `rack` (ADR 0187): the channel rack's pictures beside its board
//! (`docs/round48/design/desk/6v2-rack-*.png`), headless, 1 px = 1 pt, in the boards' three
//! looks (Slate Lapis Calm, Intense and Paper).
//!
//! `cargo run -p cantus-ui --example shoot_rack -- <dir> [--look=calm|night|paper]
//! [--lang=es|en] [--zoom=1] [--size=WxH] [--rest] [--tag=word] [case…]` writes
//! `<case>[-<tag>]-<look>-<lang>.png`. Cases: `board` (the rack alone, the board's song: a
//! kit of two pads, a bass, chords, a muted lead, a harp, on the seventh step), `long`
//! (the same over four bars, 64 steps), `kits` (r48:kits: a Tympanum, a sampled kit and
//! Pulsus, each a kit of pads, over the bass), `window` (the whole app on the song it opens
//! with), `settings` (Settings ▸ Appearance's two rows of the rack). `--rest`: stopped;
//! `--classic`: the rows of rounds 39 to 47; `--tint=0|10|18`: *Track colour*; `--channel`:
//! steps in their channels' colours; `--lane`: the bass's lane open; `--hover=x,y`: the
//! pointer there; `--stepped`: the chords shown as steps; `--steps=chance|repeat|pan|fine`
//! (r48:motor, ADR 0188): some of the bass's and the harp's steps with each of the four,
//! their two lanes on that one. Cases `roll` and `grid`: the harp's notes, the kit's, in
//! their own editor with a row of each of the four.

use cantus_core::note_step::{NoteStep, StepProp};
use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::views::workspace::Pane;
use cantus_ui::{raster, views};
use std::path::{Path, PathBuf};

#[path = "shots_common/studio.rs"]
mod studio;

const LOOKS: [(&str, &str, bool); 3] = [
    ("calm", "slate_lapis_calm", true),
    ("night", "slate_lapis_night", true),
    ("paper", "slate_lapis_paper", false),
];

fn rgb(c: u32) -> Color {
    Color {
        r: (c >> 16) as u8,
        g: (c >> 8) as u8,
        b: c as u8,
    }
}

fn with(t: TechId) -> Option<NoteTech> {
    Some(NoteTech::EMPTY.with(Tech::with(t, 0)))
}

/// A note of `len` sixteenths at sixteenth `step` (1 the first).
fn hit(p: &mut Project, c: &mut Clip, step: i64, len: i64, pitch: u8, v: f32, t: Option<TechId>) {
    let mut n = p.make_note(
        Ticks::SIXTEENTH * (step - 1),
        Ticks::SIXTEENTH * len,
        pitch,
        (127.0 * v).round() as u8,
    );
    n.tech = t.and_then(with);
    c.notes.push(n);
}

/// The board's song, `bars` bars of it.
fn board(bars: i64) -> Project {
    let mut p = Project::new("Rack");
    while p.strips.len() < 7 {
        let id = StripId(p.alloc_id());
        p.strips.push(MixerStrip::fresh(id));
    }
    let ids: Vec<StripId> = p.strips.iter().map(|s| s.id).collect();
    // The name, the colour, the strip (1 the first), the pan, the level.
    let rows = [
        ("Tympanum", 0xEBB64Du32, 1usize, -0.2f32, 0.0f32),
        ("Bajo", 0x86B6F2, 4, -0.2, 2.0),
        ("Acordes", 0xA3D277, 5, -0.35, 0.0),
        ("Lead", 0xB99AF5, 6, 0.0, 2.0),
        ("Arpa", 0x4FC6C0, 7, -0.2, 0.0),
    ];
    for (i, (name, colour, strip, pan, gain)) in rows.into_iter().enumerate() {
        let mut t = p.make_track(name);
        t.color = rgb(colour);
        t.strip = Some(ids[strip - 1]);
        t.pan = pan;
        t.gain_db = gain;
        let mut c = p.make_clip("Estribillo", Ticks::ZERO, Ticks::beats(4 * bars));
        for bar in 0..bars {
            let at = |s: i64| s + 16 * bar;
            match i {
                0 => {
                    for (s, v) in [(1, 1.0), (5, 1.0), (9, 1.0), (11, 0.4), (13, 1.0)] {
                        hit(&mut p, &mut c, at(s), 1, 38, v, None);
                    }
                    hit(&mut p, &mut c, at(16), 1, 38, 0.8, Some(tech::ROLL));
                    for (s, v) in [(5, 1.0), (8, 0.7), (13, 1.0), (16, 0.4)] {
                        hit(&mut p, &mut c, at(s), 1, 36, v, None);
                    }
                    hit(&mut p, &mut c, at(12), 1, 36, 0.9, Some(tech::FLAM));
                }
                1 => {
                    for (s, v) in [(1, 1.0), (4, 0.7), (7, 1.0), (9, 1.0), (12, 0.7), (15, 0.4)] {
                        hit(&mut p, &mut c, at(s), 1, 36, v, None);
                    }
                }
                2 => {
                    for (k, root) in [60u8, 57, 65, 67].into_iter().enumerate() {
                        for third in [0, 4, 7] {
                            let s = at(1 + 4 * k as i64);
                            hit(&mut p, &mut c, s, 4, root + third, 0.8, None);
                        }
                    }
                }
                3 => {
                    for (s, len, pitch) in [
                        (1, 2, 64u8),
                        (3, 1, 66),
                        (4, 1, 68),
                        (5, 3, 72),
                        (8, 1, 69),
                        (9, 2, 68),
                        (11, 2, 66),
                        (13, 1, 64),
                        (14, 1, 63),
                        (15, 2, 61),
                    ] {
                        hit(&mut p, &mut c, at(s), len, pitch, 0.8, None);
                    }
                }
                _ => {
                    for (s, v) in [
                        (1, 1.0),
                        (3, 0.4),
                        (5, 0.7),
                        (7, 0.4),
                        (9, 1.0),
                        (11, 0.4),
                        (13, 0.7),
                        (15, 0.4),
                    ] {
                        hit(&mut p, &mut c, at(s), 1, 72, v, None);
                    }
                }
            }
        }
        // The board's swing: 12 of a hundred.
        c.groove = Some(ClipGroove::new(GrooveSource::Swing {
            grid: SwingGrid::Sixteenths,
            percent: 53,
        }));
        c.notes.sort_by_key(|n| (n.start, n.pitch));
        if i == 0 {
            let mut pads = PulsusParams::default().pads;
            pads.retain(|d| d.pitch == 36 || d.pitch == 38);
            for d in &mut pads {
                d.name = if d.pitch == 38 { "Bombo" } else { "Caja" }.into();
                d.level_db = if d.pitch == 38 { 2.0 } else { 0.0 };
                d.pan = 0.0;
            }
            t.instrument = InstrumentSpec::Pulsus(PulsusParams::of(pads));
        }
        t.muted = name == "Lead";
        t.clips.push(c);
        p.tracks.push(t);
    }
    p
}

/// Three kinds of kit and a bass: a Tympanum with a muted row, Exemplar playing samples as a
/// kit, its rows named by the user, and Pulsus.
fn kits() -> Project {
    use cantus_core::inst::{InstrumentKind, NativeSpec};
    let mut p = board(1);
    let groove = p.tracks[0].clips[0].groove;
    let tympanum = NativeSpec::new(InstrumentKind::AcousticDrums);
    let mut sampled = NativeSpec::new(InstrumentKind::Sampler);
    sampled.params.insert("kit".into(), 1.0);
    let pads = [(1, 36u8, "Bombo 808"), (2, 39, "Palmas"), (3, 70, "Shaker")];
    for (zone, key, _) in pads {
        for (k, v) in [("gen", 1.0), ("lo", f32::from(key)), ("hi", f32::from(key))] {
            sampled.params.insert(format!("z{zone}.{k}"), v);
        }
        sampled
            .params
            .insert(format!("z{zone}.root"), f32::from(key));
    }
    let mut kit = p.make_track("Batería");
    (kit.color, kit.strip, kit.pan) = (rgb(0xEBB64D), p.tracks[0].strip, 0.0);
    kit.instrument = InstrumentSpec::Native(tympanum);
    let mut c = p.make_clip("Estribillo", Ticks::ZERO, Ticks::beats(4));
    for s in [1, 7, 9] {
        hit(&mut p, &mut c, s, 1, 36, 0.95, None);
    }
    for (s, v, t) in [(5, 1.0, None), (8, 0.4, None), (13, 1.0, Some(tech::FLAM))] {
        hit(&mut p, &mut c, s, 1, 38, v, t);
    }
    for s in 0..8 {
        let v = if s % 2 == 0 { 0.8 } else { 0.45 };
        hit(&mut p, &mut c, 1 + 2 * s, 1, 42, v, None);
    }
    hit(&mut p, &mut c, 15, 1, 46, 0.8, None);
    hit(&mut p, &mut c, 1, 1, 49, 0.9, None);
    c.groove = groove;
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    kit.clips.push(c);
    let mut box_ = p.make_track("Muestras");
    (box_.color, box_.strip, box_.pan) = (rgb(0xB99AF5), p.tracks[3].strip, 0.0);
    box_.instrument = InstrumentSpec::Native(sampled);
    box_.score.drum_names = pads
        .map(|(_, key, name)| cantus_core::notation::DrumName {
            key,
            name: name.into(),
        })
        .to_vec();
    let mut c = p.make_clip("Estribillo", Ticks::ZERO, Ticks::beats(4));
    for s in [1, 4, 11] {
        hit(&mut p, &mut c, s, 1, 36, 0.9, None);
    }
    for s in [5, 13] {
        hit(&mut p, &mut c, s, 1, 39, 0.8, None);
    }
    c.groove = groove;
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    box_.clips.push(c);
    let (pulsus, bass) = (p.tracks[0].clone(), p.tracks[1].clone());
    let muted = kit.id;
    p.tracks = vec![kit, box_, pulsus, bass];
    p.tracks[2].name = "Pulsus".into();
    let mut feel = cantus_core::drumfeel::DrumFeel::new(muted);
    let mut row = cantus_core::drumfeel::RowFeel::new(46);
    row.mute = true;
    feel = feel.with_row(row);
    p.drum_feel.push(feel);
    p
}

/// The bass and the harp with every one of the four (the harp on a Calor, which plays them
/// all).
fn with_steps(p: &mut Project) {
    use StepProp::{Chance, Fine, Pan, Repeat};
    let put = |t: &mut Track, step: i64, p: StepProp, v: i32| {
        for n in t.clips.iter_mut().flat_map(|c| &mut c.notes) {
            if n.start == Ticks::SIXTEENTH * (step - 1) {
                n.step = n.step.unwrap_or(NoteStep::PLAIN).with(p, v).stored();
            }
        }
    };
    p.tracks[4].instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Analog));
    for (s, prop, v) in [
        (4, Chance, 60),
        (12, Chance, 35),
        (15, Chance, 80),
        (9, Repeat, 3),
        (15, Repeat, 2),
        (7, Fine, -12),
        (12, Fine, 30),
    ] {
        put(&mut p.tracks[1], s, prop, v);
    }
    for (i, s) in [1, 3, 5, 7, 9, 11, 13, 15].into_iter().enumerate() {
        put(&mut p.tracks[4], s, Pan, [-60, 40, -30, 80][i % 4]);
        put(&mut p.tracks[4], s, Fine, [0, 8, -15, 25][i % 4]);
    }
    for (s, prop, v) in [
        (11, Chance, 40),
        (13, Repeat, 2),
        (5, Pan, -50),
        (9, Fine, 40),
    ] {
        put(&mut p.tracks[0], s, prop, v);
    }
    put(&mut p.tracks[4], 7, Chance, 50);
    put(&mut p.tracks[4], 13, Repeat, 4);
}

struct Look {
    size: Option<(f32, f32)>,
    rest: bool,
    tag: String,
    name: &'static str,
    preset: &'static str,
    dark: bool,
    zoom: f32,
    es: bool,
    classic: bool,
    channel: bool,
    tint: Option<cantus_ui::kit::desk_tokens::TrackColour>,
    lane: bool,
    stepped: bool,
    steps: Option<StepProp>,
    hover: Option<egui::Pos2>,
}

fn shot(dir: &Path, case: &str, look: &Look) -> PathBuf {
    cantus_ui::i18n::set_locale(if look.es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let whole = case == "window";
    let project = match case {
        "window" => cantus_ui::demos::startup_project(),
        "long" => board(4),
        "kits" => kits(),
        _ => board(1),
    };
    let mut project = project;
    if look.steps.is_some() && !whole {
        with_steps(&mut project);
    }
    if look.classic && !whole {
        // As round 47's pictures of this song, to lay one on the other.
        let clips = project.tracks.iter_mut().flat_map(|t| &mut t.clips);
        clips.for_each(|c| c.groove = None);
    }
    let mut app = CantusApp::from_parts(Some(project), engine, false);
    // Never touch the user's files.
    let tmp = std::env::temp_dir().join("cantus-shoot-rack");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if look.dark { Mode::Dark } else { Mode::Light };
    let mode = app.appearance.mode;
    app.appearance
        .assign(mode, format!("preset:{}", look.preset));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    app.show_central(CentralView::ChannelRack);
    // r48:motor — the harp's notes, or the kit's, in their own editor with the four rows.
    let roll = matches!(case, "roll" | "grid");
    if roll {
        app.piano_roll.lanes.step = [true; 4];
        app.piano_roll.vel_h = 300.0;
        app.show_central(CentralView::PianoRoll);
    }
    if !whole {
        let (t, c) = {
            let t = &app.project().tracks[match case {
                "roll" => 4,
                "grid" => 0,
                "kits" => 3,
                _ => 1,
            }];
            (t.id, t.clips[0].id)
        };
        app.select_clip(t, c);
    }
    let mut next = app.settings.look.clone();
    if look.classic {
        next.rack.rows = views::channel_rack::look::Rows::Classic;
    }
    if look.channel {
        next.rack.steps = views::channel_rack::look::StepColour::Channel;
    }
    if let Some(t) = look.tint {
        next.desk.track_colour = t;
    }
    views::owner_look::set(&mut app, next);
    if !whole {
        let id = |i: usize| app.project().tracks[i].id;
        let (bass, chords) = (id(1), id(2));
        if look.lane {
            let velocity = views::channel_rack::lane::Kind::Velocity;
            app.rack.lanes.push(((bass, None), velocity));
        }
        if let Some(p) = look.steps {
            let kind = views::channel_rack::lane::Kind::Step(p);
            let harp = app.project().tracks[4].id;
            for t in [bass, harp] {
                if kind.plays_on(app.project(), t) {
                    app.rack.lanes.push(((t, None), kind));
                }
            }
        }
        if look.stepped {
            app.rack.as_steps.insert(chords);
        }
    }
    app.sync_engine();
    let mut audio = vec![0f32; 800 * 2];
    if !look.rest {
        app.toggle_play();
        if !whole {
            // On the seventh step (120 bpm: a sixteenth is 6 000 frames).
            for _ in 0..49 {
                processor.process(&mut audio, 2);
                app.engine.poll();
            }
        }
    }
    let (w, h) = look.size.unwrap_or(match case {
        "window" => (1920.0, 1080.0),
        "long" => (900.0, 460.0),
        "kits" => (701.0, 820.0),
        "settings" => (900.0, 5200.0),
        "roll" | "grid" => (900.0, 640.0),
        _ => (701.0, 420.0),
    });
    let points = egui::vec2(w / look.zoom, h / look.zoom);
    let lang = if look.es { "es" } else { "en" };
    let tag = if look.tag.is_empty() {
        String::new()
    } else {
        format!("-{}", look.tag)
    };
    let path = dir.join(format!("{case}{tag}-{}-{lang}.png", look.name));
    let mut frames = 0;
    let hover = look.hover;
    let pointer = |_: usize| hover;
    raster::shoot_at(&ctx, points, look.zoom, 12, Some(&path), pointer, |root| {
        frames += 1;
        if whole {
            if frames == 2 {
                app.workspace.toggle_fold(Pane::Arrangement);
            }
            for _ in 0..if frames < 4 { 100 } else { 3 } {
                processor.process(&mut audio, 2);
            }
            app.frame(root);
        } else {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(root, |ui| {
                    if case == "settings" {
                        views::workspace_settings::appearance_page(&mut app, ui);
                    } else if roll {
                        views::piano_roll::show(&mut app, ui);
                    } else {
                        views::channel_rack::show(&mut app, ui);
                    }
                });
        }
    });
    path
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let rest: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let only = value("--look=");
    let zoom = value("--zoom=").and_then(|z| z.parse().ok()).unwrap_or(1.0);
    let es = value("--lang=").as_deref() != Some("en");
    let size = value("--size=").and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    });
    let hover = value("--hover=").and_then(|v| {
        let (x, y) = v.split_once(',')?;
        Some(egui::pos2(x.parse().ok()?, y.parse().ok()?))
    });
    let tint = value("--tint=").map(|v| {
        use cantus_ui::kit::desk_tokens::TrackColour;
        match v.as_str() {
            "0" => TrackColour::Band,
            "18" => TrackColour::Strong,
            _ => TrackColour::Soft,
        }
    });
    let has = |flag: &str| rest.iter().any(|a| a == flag);
    let mut cases: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    if cases.is_empty() {
        cases = vec!["board", "long", "window"];
    }
    for case in cases {
        for (name, preset, dark) in LOOKS {
            if only.as_deref().is_some_and(|o| o != name) {
                continue;
            }
            let look = Look {
                name,
                preset,
                dark,
                zoom,
                es,
                size,
                rest: has("--rest"),
                tag: value("--tag=").unwrap_or_default(),
                classic: has("--classic"),
                channel: has("--channel"),
                tint,
                lane: has("--lane"),
                stepped: has("--stepped"),
                steps: value("--steps=").map(|v| match v.as_str() {
                    "repeat" => StepProp::Repeat,
                    "pan" => StepProp::Pan,
                    "fine" => StepProp::Fine,
                    _ => StepProp::Chance,
                }),
                hover,
            };
            println!("{}", shot(&dir, case, &look).display());
        }
    }
}
