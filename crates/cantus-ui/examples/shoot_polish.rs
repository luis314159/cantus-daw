//! Round 43, `polish`: the visual audit's pictures (`docs/round43/polish-audit.md`) — the
//! whole window on a 1920 × 1080 screen, in the default theme, on the song the program
//! opens on (the Chords track chosen, playing in a loop), in English and Spanish, with the
//! interface at 100 %, at 125 % (what a 1 920-px screen opens at, `screen_scale`: compare
//! with other programs at this one — round 43's judges saw 100 % and found the words
//! small) and at 200 % (960 × 540 points: where words collide first).
//!
//! `cargo run -p cantus-ui --example shoot_polish -- <dir> [--lang=en|es] [--zoom=1|1.25|2]
//! [--paper] [case…]` writes `<case>-<lang>-<zoom>.png`; without `--lang`, both; without
//! `--zoom`, all three.
//!
//! Cases (all of [`MAIN`] when none is named): `window` (as it opens), `arrangement`
//! (maximised), `pianoroll`, `rack`, `mixer` (Wide, the arrangement folded), `mixer-chosen` (a strip with routes chosen), `inspector`
//! (a strip chosen, its sections open), `browser`, `settings-general`, `settings-audio`,
//! `settings-appearance`, `menu` (the bar's Edit menu, a row hovered), `dialog` (the
//! unsaved-changes question), `export`, `picker` (instruments), `picker-fx`, `about`, and
//! `dev-<name>`: an instrument's or an effect's editor by the name `CantusApp::demo_editor`
//! takes (`dev-chorda`, `dev-eq`, `dev-delay`…).
//!
//! `--tok=field=rrggbb[aa],…` shoots the default theme with some of its tokens changed (a
//! theme of its own, `--tag=<word>` in the file's name): a ladder or an ink tried in
//! pictures before it is written into a theme file. `--theme=<preset id>` shoots another
//! shipped theme. `--clips=soft|medium|vivid` shoots with the user's clip colour (Settings ▸
//! Appearance), its word in the file's name. `--fader=graphite|console|studio|lapis|ivory|metal`
//! shoots with that fader cap (round 43); `--knob=…` with that mixer knob; `--faces=off` with
//! every unit in the house look. `--clock=gold|fine|segments` with that face for the top
//! bar's numbers (round 44). `--finish=glow|crisp` and `--line=0|1|2` (round 45, BACKLOG
//! §6l.G item 45): the mixer sphere's finish and the line round its light, in every theme
//! (unset: the owner's defaults); `--tags=beside` the units' words beside their graphs (ADR
//! 0175 §3).
//!
//! `--map` (round 45, ADR 0175) also writes, beside each shot, its map (`<name>.map.json`:
//! every word's glyphs, ink and clip, and the region judged — a unit's window, or the whole
//! screen) and the shot without its words (`<name>.ground.png`), for
//! `tools/shots/check_displays.py`.
//!
//! `--set=key=value,…` (round 51) sets an effect's parameters before its shot, so the display
//! checker reads its other states too; give it a `--tag=`.
//!
//! `--tall` (round 47, `inserts`): a Settings case with its window dragged by its bottom edge
//! to the screen's foot (`-tall` in the name) — with `CANTUS_SHOT_H` a tall screen of the same
//! width, the whole page shows at the width a user's window has, every word judged without a
//! scroll's edge cutting one.

use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::picker::PickPurpose;
use cantus_ui::raster;
use cantus_ui::views;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use egui::vec2;
use std::path::{Path, PathBuf};

#[path = "shots_common/map.rs"]
mod map;
#[path = "shots_common/studio.rs"]
mod studio;

const SIZE: (f32, f32) = (1920.0, 1080.0);

/// The main views, the settings and the dialogs: the audit's standard set.
const MAIN: &[&str] = &[
    "window",
    "arrangement",
    "pianoroll",
    "rack",
    "mixer",
    "inspector",
    "browser",
    "settings-general",
    "settings-audio",
    "settings-appearance",
    "menu",
    "dialog",
    "export",
    "picker",
    "picker-fx",
    "about",
];

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let rest: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let langs: Vec<bool> = match value("--lang=").as_deref() {
        Some("es") => vec![true],
        Some("en") => vec![false],
        _ => vec![false, true],
    };
    let zooms: Vec<f32> = match value("--zoom=").and_then(|z| z.parse().ok()) {
        Some(z) => vec![z],
        None => vec![1.0, cantus_ui::screen_scale::AT_1920, 2.0],
    };
    let paper = rest.iter().any(|a| a == "--paper");
    let mapped = rest.iter().any(|a| a == "--map");
    // r45:polish — a scene (Tympanum's stage, Chorda's room) built on the painting thread: a
    // shot cannot wait for the worker, and the first shot of a run showed the stage blank
    // (round 44's review, items 5 of "Moved to round 45").
    cantus_ui::scene::set_blocking(true);
    raster::keep_shapes(mapped);
    let look = Look {
        paper,
        toks: value("--tok=").unwrap_or_default(),
        tag: value("--tag=").unwrap_or_default(),
        theme: value("--theme=").unwrap_or_default(),
        clips: value("--clips=").unwrap_or_default(),
        fader: value("--fader=").unwrap_or_default(),
        knob: value("--knob=").unwrap_or_default(),
        clock: value("--clock=").unwrap_or_default(),
        faces_off: value("--faces=").as_deref() == Some("off"),
        finish: value("--finish=").unwrap_or_default(),
        line: value("--line=").and_then(|v| v.parse().ok()),
        tags_beside: value("--tags=").as_deref() == Some("beside"),
        views: value("--views=").unwrap_or_default(),
        tall: rest.iter().any(|a| a == "--tall"),
        set: value("--set=").unwrap_or_default(),
        recolour: rest.iter().any(|a| a == "--recolour"),
        bars: value("--bars=").and_then(|v| v.parse().ok()),
    };
    let named: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    let cases: Vec<&str> = if named.is_empty() {
        MAIN.to_vec()
    } else {
        named
    };
    for case in cases {
        for &es in &langs {
            for &zoom in &zooms {
                println!("{}", window(&dir, case, es, zoom, &look).display());
            }
        }
    }
}

/// What a shot wears: the light, another preset, tokens changed, and the name's tag.
struct Look {
    paper: bool,
    toks: String,
    tag: String,
    theme: String,
    clips: String,
    /// `--fader=graphite|console|studio|lapis|ivory|metal`: the fader cap (round 43).
    fader: String,
    /// `--knob=graphite|silver|console|lapis|flat`: the mixer's knobs (round 43).
    knob: String,
    /// `--clock=gold|fine|segments`: the top bar's numbers (round 44).
    clock: String,
    /// `--faces=off`: every unit in the house look, its own face off (Settings ▸ General).
    faces_off: bool,
    /// r45:polish — `--finish=glow|crisp`: the mixer sphere's finish in every theme (item 45).
    finish: String,
    /// `--line=0|1|2`: no line, Fine 1 or Fine 2 round the light, in every theme.
    line: Option<usize>,
    /// r45:polish — `--tags=beside`: the units' words beside their graphs (ADR 0175 §3).
    tags_beside: bool,
    /// r49:fragor — `--views=fragor.ends=on,fragor.panel=nickel`: units' views chosen (the
    /// ⋯ menus' faces), and `--views=…,way:fragor=cream` a unit's colourway.
    views: String,
    /// `--tall`: the Settings window as tall as the screen.
    tall: bool,
    /// r51:faces7 — `--set=trigger=0,freeze=1`: an effect's or an instrument's parameters set before
    /// its shot, so the display checker reads a unit's other states (give it a `--tag=`).
    set: String,
    /// `--recolour`: *Recolour the tracks with the theme* run before the shot.
    recolour: bool,
    /// `--bars=26`: how many 4/4 bars the arrangement shows from its start: past the song's
    /// end, a theme's light is seen.
    bars: Option<f32>,
}

/// `rrggbb` or `rrggbbaa` as a colour.
fn colour(hex: &str) -> egui::Color32 {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).expect("a hex colour");
    if hex.trim_start_matches('#').len() > 6 {
        egui::Color32::from_rgba_unmultiplied(
            (v >> 24) as u8,
            (v >> 16) as u8,
            (v >> 8) as u8,
            v as u8,
        )
    } else {
        egui::Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
}

/// The default theme of the light with `toks` changed, as a theme of the user's.
fn changed(look: &Look) -> cantus_ui::theme::Theme {
    use cantus_ui::kit::tokens::Tok;
    let mut t = if look.paper {
        cantus_ui::theme_slate_lapis::slate_lapis_paper_tokens()
    } else {
        cantus_ui::theme_slate_lapis::slate_lapis_night_tokens()
    };
    for pair in look.toks.split(',').filter(|p| !p.is_empty()) {
        let (field, hex) = pair.split_once('=').expect("field=rrggbb");
        let tok = Tok::ALL
            .iter()
            .find(|k| k.field() == field)
            .unwrap_or_else(|| panic!("no token named {field}"));
        t.set(*tok, colour(hex));
    }
    let pal = cantus_ui::theme_family::palette_of(&t, t.brand, t.brand_bright);
    let mut th = cantus_ui::theme::Theme::from_palette("Polish trial", &pal).with_kit(&t);
    th.system = t.system;
    th
}

/// A melodic clip with notes on the Chords track (else any track's): `(track, clip)`.
fn chords(app: &CantusApp) -> Option<(cantus_core::TrackId, cantus_core::ClipId)> {
    let clip_of = |t: &cantus_core::Track| {
        t.clips
            .iter()
            .find(|c| !c.notes.is_empty())
            .map(|c| (t.id, c.id))
    };
    let tracks = &app.project().tracks;
    tracks
        .iter()
        .filter(|t| {
            let name = t.name.to_lowercase();
            name.contains("chord") || name.contains("acorde")
        })
        .find_map(clip_of)
        .or_else(|| tracks.iter().find_map(clip_of))
}

/// The browser on its samples, a pack open and a sound chosen where the machine has one.
fn open_a_pack(a: &mut CantusApp) {
    let user = a.settings.sample_folders.clone();
    for root in a.samples.roots(&user) {
        let Ok(rd) = std::fs::read_dir(&root.path) else {
            continue;
        };
        let mut dirs: Vec<_> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        let wavs_of = |d: &Path| {
            let mut wavs: Vec<_> = std::fs::read_dir(d)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "wav"))
                .collect();
            wavs.sort();
            wavs
        };
        let Some(dir) = dirs.into_iter().find(|d| !wavs_of(d).is_empty()) else {
            continue;
        };
        a.samples.open.insert(root.path.clone());
        a.samples.open.insert(dir.clone());
        a.samples.selected = wavs_of(&dir).first().cloned();
        break;
    }
}

fn window(dir: &Path, case: &str, es: bool, zoom: f32, look: &Look) -> PathBuf {
    let paper = look.paper;
    cantus_ui::i18n::set_locale(if es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let project = cantus_ui::demos::startup_project();
    let mut app = CantusApp::from_parts(Some(project), engine, false);
    // Never touch the user's files.
    let tmp = std::env::temp_dir().join("cantus-shoot-polish");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    // The default theme of each light, as a new install wears it.
    app.appearance.mode = if paper { Mode::Light } else { Mode::Dark };
    let mode = app.appearance.mode;
    if !look.toks.is_empty() {
        app.appearance.assign(mode, "user:Polish trial".to_string());
        app.appearance.themes.push(changed(look));
    } else if !look.theme.is_empty() {
        app.appearance
            .assign(mode, format!("preset:{}", look.theme));
    }
    if !look.fader.is_empty() {
        use cantus_ui::kit::fader::FaderCap;
        app.appearance.fader = match look.fader.as_str() {
            "console" => FaderCap::Console,
            "studio" => FaderCap::Studio,
            "lapis" => FaderCap::Lapis,
            "ivory" => FaderCap::Classic,
            "metal" => FaderCap::Metal,
            "chrome" => FaderCap::Chrome,
            _ => FaderCap::Graphite,
        };
    }
    if !look.knob.is_empty() {
        use cantus_ui::kit::knob_slate::DeskKnob;
        app.appearance.knob = match look.knob.as_str() {
            "silver" => DeskKnob::Silver,
            "console" => DeskKnob::Console,
            "lapis" => DeskKnob::Lapis,
            "flat" => DeskKnob::Flat,
            _ => DeskKnob::Graphite,
        };
    }
    if look.faces_off {
        app.settings.unit_faces = false;
        app.apply_unit_faces();
    }
    for part in look.views.split(',').filter(|p| !p.is_empty()) {
        if let Some((unit, way)) = part.strip_prefix("way:").and_then(|p| p.split_once('=')) {
            app.settings.unit_colourways.insert(unit.into(), way.into());
        } else if let Some((unit, id)) = part.split_once('=') {
            app.settings.unit_views.insert(unit.into(), id.into());
        }
    }
    if !look.views.is_empty() {
        app.apply_unit_views();
        app.apply_unit_colourways();
    }
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    if look.recolour {
        app.recolour_tracks();
    }
    if !look.clips.is_empty() {
        use cantus_ui::views::owner_look::ClipColour;
        let mut next = app.settings.look.clone();
        next.clips = match look.clips.as_str() {
            "soft" => ClipColour::Soft,
            "medium" => ClipColour::Medium,
            "vivid" => ClipColour::Vivid,
            _ => ClipColour::Theme,
        };
        cantus_ui::views::owner_look::set(&mut app, next);
    }
    if !look.finish.is_empty() || look.line.is_some() || look.tags_beside {
        use cantus_ui::kit::knob_slate::{KnobFinish, LightLine};
        use cantus_ui::views::owner_look::TagPlace;
        let mut next = app.settings.look.clone();
        for dark in [false, true] {
            let mut kc = next.knobs(dark);
            match look.finish.as_str() {
                "glow" => kc.finish = KnobFinish::Glow,
                "crisp" => kc.finish = KnobFinish::Crisp,
                _ => {}
            }
            if let Some(l) = look.line {
                kc.line = LightLine::ALL[l.min(2)];
            }
            next.set_knobs(dark, kc);
        }
        if look.tags_beside {
            next.display_tags = TagPlace::Beside;
        }
        cantus_ui::views::owner_look::set(&mut app, next);
    }
    if !look.clock.is_empty() {
        use cantus_ui::views::owner_look::ClockFace;
        let mut next = app.settings.look.clone();
        next.clock_face = match look.clock.as_str() {
            "fine" => ClockFace::Fine,
            "segments" => ClockFace::Segments,
            _ => ClockFace::Gold,
        };
        cantus_ui::views::owner_look::set(&mut app, next);
    }
    let picked = chords(&app);
    if let Some((t, c)) = picked {
        app.select_clip(t, c);
    }
    let bar = cantus_core::PPQ * 4;
    app.loop_span(cantus_core::Ticks(bar * 4), cantus_core::Ticks(bar * 8));
    app.engine
        .seek(cantus_core::Ticks(bar * 5 + cantus_core::PPQ * 2));
    let (mut fold, mut maximise, mut menu, mut browser) = (false, false, false, false);
    match case {
        "arrangement" => maximise = true,
        "pianoroll" => {
            if let Some((t, c)) = picked {
                app.piano_roll.key_height = 12.0;
                views::piano_roll::fit_clip(&mut app, t, c);
            }
            app.show_central(CentralView::PianoRoll);
        }
        "rack" => app.show_central(CentralView::ChannelRack),
        "mixer" | "inspector" | "mixer-chosen" => {
            app.show_central(CentralView::Mixer);
            views::mixer::set_width_mode(&mut app, WidthMode::Wide);
            fold = true;
            let ids: Vec<_> = app
                .project()
                .strips
                .iter()
                .skip(2)
                .take(2)
                .map(|x| x.id)
                .collect();
            if let Some(&id) = ids.first() {
                app.exec(cantus_core::Command::SetStripMute { id, muted: true });
            }
            if let Some(&id) = ids.get(1) {
                app.exec(cantus_core::Command::SetStripSolo { id, soloed: true });
            }
        }
        "browser" => browser = true,
        "settings-general" => open(&mut app, SettingsPage::General),
        "settings-audio" => {
            views::settings_audio::demo_setup(&mut app);
            open(&mut app, SettingsPage::Audio);
        }
        "settings-appearance" => open(&mut app, SettingsPage::Appearance),
        "menu" => menu = true,
        "dialog" => app.unsaved_prompt = Some(views::unsaved::Then::New),
        "export" => views::export::open(&mut app, None),
        "picker" => {
            if let Some((track, _)) = picked {
                app.open_picker(PickPurpose::ReplaceInstrument { track });
            }
        }
        "picker-fx" => {
            let strip = picked
                .and_then(|(t, _)| app.project().track(t))
                .and_then(|t| t.strip);
            if let Some(strip) = strip {
                app.open_picker(PickPurpose::AddEffect { strip });
            }
        }
        "about" => app.show_about = true,
        k => {
            if let Some(kind) = k.strip_prefix("dev-") {
                app.demo_editor(kind);
                if let Some(i) = views::inst::kind_from_name(kind) {
                    views::inst::demo_feed(&mut app, i);
                    // r51:faces7 — `--set=` for an instrument's parameters too.
                    if let Some(t) = app.inst.open {
                        for pair in look.set.split(',').filter(|p| !p.is_empty()) {
                            let (key, v) = pair.split_once('=').expect("--set=key=value,…");
                            app.set_inst_value(t, key, v.parse().expect("--set: a number"), false);
                        }
                    }
                    // r49 — `CANTUS_SHOT_INST_VIEW=mixer`: the editor's Mixer view.
                    if std::env::var("CANTUS_SHOT_INST_VIEW").as_deref() == Ok("mixer") {
                        app.inst.view = views::inst::View::Mixer;
                    }
                    // r51:faces5 — `CANTUS_SHOT_INST_VIEW=grid`: Modulus's matrix in the graph's place.
                    if std::env::var("CANTUS_SHOT_INST_VIEW").as_deref() == Ok("grid") {
                        app.inst.fm.matrix_view = true;
                    }
                } else if let Some((strip, effect, fx)) = app.fx.open {
                    for pair in look.set.split(',').filter(|p| !p.is_empty()) {
                        let (key, v) = pair.split_once('=').expect("--set=key=value,…");
                        app.exec(cantus_core::Command::SetEffectParam {
                            strip,
                            effect,
                            key: key.to_string(),
                            value: v.parse().expect("--set: a number"),
                        });
                    }
                    views::fx::demo_feed(&mut app, fx);
                }
            }
        }
    }
    app.sync_engine();
    app.toggle_play();
    let mut audio = vec![0f32; 800 * 2];
    let h = std::env::var("CANTUS_SHOT_H")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(SIZE.1);
    // r45:polish — `CANTUS_SHOT_W` too: a close-up drawn at a high zoom on a canvas as
    // large, so the layout is the real one and the vectors are drawn large, not enlarged.
    let w = std::env::var("CANTUS_SHOT_W")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(SIZE.0);
    let points = vec2(w / zoom, h / zoom);
    let name = format!(
        "{case}{}{}{}{}-{}-{}",
        if look.tall { "-tall" } else { "" },
        if paper { "-paper" } else { "" },
        if look.theme.is_empty() {
            String::new()
        } else {
            format!("-{}", look.theme)
        },
        if look.tag.is_empty()
            && look.clips.is_empty()
            && look.fader.is_empty()
            && look.knob.is_empty()
            && !look.faces_off
        {
            String::new()
        } else {
            format!(
                "-{}{}{}{}{}",
                look.tag,
                look.clips,
                look.fader,
                look.knob,
                if look.faces_off { "house" } else { "" }
            )
        },
        if es { "es" } else { "en" },
        (zoom * 100.0).round() as u32
    );
    let path = dir.join(format!("{name}.png"));
    let mut frames = 0;
    raster::shoot_events(
        &ctx,
        points,
        zoom,
        30,
        Some(&path),
        |f, c| {
            let mut ev = Vec::new();
            if look.tall && (6..=9).contains(&f) {
                // The Settings window's bottom edge, dragged to the screen's foot.
                if let Some(r) = c.memory(|m| m.area_rect(egui::Id::new("cantus-settings"))) {
                    let edge = egui::pos2(r.center().x, r.bottom() - 1.0);
                    let foot = egui::pos2(r.center().x, points.y - 24.0);
                    match f {
                        6 => ev.push(egui::Event::PointerMoved(edge)),
                        7 => ev.push(egui::Event::PointerButton {
                            pos: edge,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        }),
                        8 => ev.push(egui::Event::PointerMoved(foot)),
                        _ => {
                            ev.push(egui::Event::PointerButton {
                                pos: foot,
                                button: egui::PointerButton::Primary,
                                pressed: false,
                                modifiers: egui::Modifiers::NONE,
                            });
                            // Off the page: no tile hovered in the shot.
                            ev.push(egui::Event::PointerMoved(egui::pos2(4.0, points.y - 4.0)));
                        }
                    }
                }
            }
            if menu && (12..=14).contains(&f) {
                // A click on the bar's *Edit* (the same place in points at every size).
                let at = egui::pos2(85.0, 14.0);
                ev.push(egui::Event::PointerMoved(at));
                if f > 12 {
                    ev.push(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: f == 13,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            if menu && f > 14 {
                // The pointer on a row, for its hover.
                ev.push(egui::Event::PointerMoved(egui::pos2(110.0, 92.0)));
            }
            ev
        },
        |root| {
            frames += 1;
            if frames == 2 && fold {
                app.workspace.toggle_fold(Pane::Arrangement);
            }
            if frames == 2 && maximise {
                app.workspace.reveal(Pane::Arrangement);
                app.workspace.toggle_maximise(Pane::Arrangement);
            }
            if frames == 2 && browser {
                app.toggle_pane(Pane::Browser);
                open_a_pack(&mut app);
            }
            if frames == 3 && case == "mixer-chosen" {
                // Round 43: the first strip with routes of every kind chosen, as a click on
                // it would (the band draws its way out).
                let chosen = app
                    .project()
                    .strips
                    .iter()
                    .find(|x| !x.sends.is_empty() && x.output.is_some())
                    .map(|x| x.id);
                if let Some(id) = chosen {
                    app.select_strip(id);
                }
            }
            if frames == 3 && case == "inspector" {
                views::inspector::unfold(root.ctx(), "inspector.level");
                views::inspector::unfold(root.ctx(), "inspector.sends");
                // r45:polish — the chosen track's strip (its name is «Acordes» in Spanish: the
                // Spanish shots showed the clip inspector, never the strip's).
                let chosen = picked
                    .and_then(|(t, _)| app.project().track(t))
                    .and_then(|t| t.strip)
                    .or_else(|| {
                        app.project()
                            .strips
                            .iter()
                            .find(|x| x.name.to_lowercase().contains("chord"))
                            .map(|x| x.id)
                    });
                if let Some(id) = chosen {
                    app.select_strip(id);
                }
            }
            for _ in 0..3 {
                processor.process(&mut audio, 2);
            }
            if let Some(bars) = look.bars {
                if let Some(width) = app.arrangement.geometry().map(|g| g.width) {
                    app.arrangement.px_per_beat = (width / (bars * 4.0)).max(2.0);
                    app.arrangement.scroll_beats = 0.0;
                }
            }
            app.frame(root);
        },
    );
    let shapes = raster::take_shapes();
    if !shapes.is_empty() {
        // A unit's editor is the topmost window, a Settings page its window; every other
        // case is judged whole.
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, points);
        let focus = if case.starts_with("dev-") {
            ctx.memory(|m| {
                m.areas()
                    .top_layer_id(egui::Order::Middle)
                    .and_then(|l| m.area_rect(l.id))
            })
            .unwrap_or(screen)
        } else if case.starts_with("settings-") {
            // r47:inserts — a Settings page is judged in its window (the desk behind the
            // scrim is the other cases').
            ctx.memory(|m| m.area_rect(egui::Id::new("cantus-settings")))
                .unwrap_or(screen)
        } else {
            screen
        };
        map::write(&path, &shapes, zoom, focus.intersect(screen));
    }
    path
}
