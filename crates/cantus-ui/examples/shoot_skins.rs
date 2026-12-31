//! Every unit's face, without a screen (round 32, ADR 0074).
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_skins -- [out-dir] [unit…] [--plain] [--gallery] [--quick]
//! ```
//!
//! - **Shots**: each unit's editor in its device frame, in Slate and in Paper, at the
//!   window scales 100 % and 200 %, named `<unit>-<theme>-<scale>.png` (`aequalis-slate-100.png`;
//!   `slate` is the default theme and `paper` its light twin: Slate Lapis since 2026-11-18).
//!   Give unit names (`aequalis spatium unda pulsus`) to shoot only those.
//! - `--plain`: one more shot of each, Slate at 100 %, with *Units wear their own faces*
//!   off (`<unit>-slate-100-plain.png`) — the kit's plain look, to compare.
//! - `--gallery`: the kit's skin sheets (every material, display look, knob and switch
//!   shape, plate and the ornaments) in both themes at 2×, `gallery-<sheet>-<theme>.png`.
//! - `--quick`: Slate at 100 % only.
//! - `--night`: the dark shots in Slate Lapis Night instead, named `<unit>-night-<scale>.png`
//!   (with the Calm and Paper ones taken by a run without it, the three rooms a face is
//!   judged in).
//! - `--set <key>=<value>` (repeatable) and `--tag <word>`: an effect's parameters set
//!   before the shot (round 51: Tremor and Vibrans synced to 1/4D and 1/4T), the files named
//!   `<unit>-<theme>-<scale>-<word>.png`.
//! - `--drawn`: Chorda's and Tympanum's pictures *Drawn* (projected vectors, the app's
//!   default); without it they are *Photographic* (ADR 0126), as the site and README show them.
//! - The shots see a clean install: `CANTUS_DATA_DIR` is an empty folder of their own unless
//!   it is set, so no pack this machine downloaded shows as on disk.
//! - `--es`: the editors in Spanish (same file names: give another out-dir).
//! - `--master` (round 51): Speculum on the master of a whole demo song instead of a track
//!   fed the demo mix (`views::fx::speculum::demo_master`); give it a `--tag` (e.g. `master`).
//! - `--scales <list>` (round 51's polish): the window scales to shoot instead of 100 % and
//!   200 %, comma-separated (`0.75,1,2`: the smallest window too, named `-75`).
//! - `--try <sample>`: every unit shot wears one of the sample sheets below instead of its
//!   own (`studio`: FabFilter-like matte with value rings; `vintage`: wood, a VU-era
//!   phosphor, skirted knobs and bat toggles; `machine`: vinyl amp covering, an LCD, soft knobs and lamp
//!   buttons; `lab`: brushed metal, a scope, dial knobs, mono readouts) — named
//!   `<unit>-<theme>-<scale>-<sample>.png`. For trying a look on a real editor.
//!
//! PNGs go to `target/shots/skins` by default. The engine is the dummy one; each editor
//! is fed what a playing engine would by its own `demo_feed`.

use cantus_core::inst::InstrumentKind;
use cantus_core::EffectKind;
use cantus_engine::EngineHandle;
use cantus_ui::kit::color::Hsl;
use cantus_ui::kit::gallery::{self, Part, PARTS};
use cantus_ui::kit::shell::{self, Shell};
use cantus_ui::kit::skin::{
    self, Case, Display, KnobShape, Lettering, Material, Ornaments, Pair, Plate, Skin, SwitchShape,
    Tint, Weight,
};
use std::sync::atomic::{AtomicBool, Ordering};

const fn hsl(h: f32, s: f32, l: f32) -> Hsl {
    Hsl { h, s, l }
}

/// Sample sheets, to try on any unit (`--try`).
static SAMPLES: [(&str, Skin); 4] = [
    (
        "studio",
        Skin {
            surface: Tint {
                hue: 215.0,
                sat: 0.18,
                amount: 0.5,
            },
            accent: Some(Pair {
                dark: hsl(48.0, 0.92, 0.58),
                light: hsl(42.0, 0.9, 0.40),
            }),
            accent2: None,
            material: Material::Matte,
            display: Display::Glass,
            knob: KnobShape::Arc,
            switch: SwitchShape::Pill,
            lettering: Lettering {
                case: Case::AsIs,
                tracking: 0.02,
                weight: Weight::SemiBold,
                condensed: false,
                mono_values: false,
            },
            plate: Plate::Plain,
            ornaments: Ornaments {
                screws: false,
                vents: false,
                rules: false,
                rack_ears: false,
            },
            ..Skin::plain("sample.studio")
        },
    ),
    (
        "vintage",
        Skin {
            surface: Tint {
                hue: 30.0,
                sat: 0.30,
                amount: 0.55,
            },
            accent: Some(Pair {
                dark: hsl(34.0, 0.88, 0.58),
                light: hsl(28.0, 0.85, 0.40),
            }),
            accent2: Some(Pair::both(hsl(160.0, 0.6, 0.5))),
            material: Material::Wood,
            display: Display::Phosphor,
            knob: KnobShape::Skirted,
            switch: SwitchShape::Bat,
            lettering: Lettering {
                case: Case::Upper,
                tracking: 0.16,
                weight: Weight::Regular,
                condensed: false,
                mono_values: false,
            },
            plate: Plate::Engraved,
            ornaments: Ornaments {
                screws: true,
                vents: true,
                rules: true,
                rack_ears: false,
            },
            ..Skin::plain("sample.vintage")
        },
    ),
    (
        "machine",
        Skin {
            surface: Tint {
                hue: 0.0,
                sat: 0.04,
                amount: 0.8,
            },
            accent: Some(Pair {
                dark: hsl(8.0, 0.85, 0.58),
                light: hsl(6.0, 0.8, 0.45),
            }),
            accent2: None,
            material: Material::Tolex,
            display: Display::Lcd,
            knob: KnobShape::Soft,
            switch: SwitchShape::Lamp,
            lettering: Lettering {
                case: Case::Upper,
                tracking: 0.06,
                weight: Weight::SemiBold,
                condensed: true,
                mono_values: false,
            },
            plate: Plate::Badge,
            ornaments: Ornaments {
                screws: true,
                vents: false,
                rules: false,
                rack_ears: true,
            },
            ..Skin::plain("sample.machine")
        },
    ),
    (
        "lab",
        Skin {
            surface: Tint {
                hue: 200.0,
                sat: 0.10,
                amount: 0.6,
            },
            accent: Some(Pair {
                dark: hsl(186.0, 0.8, 0.55),
                light: hsl(190.0, 0.85, 0.35),
            }),
            accent2: None,
            material: Material::Brushed,
            display: Display::Scope,
            knob: KnobShape::Dial,
            switch: SwitchShape::Rocker,
            lettering: Lettering {
                case: Case::Upper,
                tracking: 0.12,
                weight: Weight::Medium,
                condensed: true,
                mono_values: true,
            },
            plate: Plate::Legend,
            ornaments: Ornaments {
                screws: true,
                vents: false,
                rules: true,
                rack_ears: false,
            },
            ..Skin::plain("sample.lab")
        },
    ),
];
use cantus_ui::kit::{Style, Tokens};
use cantus_ui::raster::shoot;
use cantus_ui::{views, welcome_project, CantusApp};
use std::path::{Path, PathBuf};

/// What a unit is in the app: an effect, an instrument, the drum machine.
#[derive(Copy, Clone)]
enum What {
    Fx(EffectKind),
    Inst(InstrumentKind),
    Pulsus,
}

/// Every unit with an editor of ours: its name (the shot's) and what `demo_editor` opens.
const UNITS: &[(&str, &str, What)] = &[
    ("aequalis", "eq", What::Fx(EffectKind::Eq)),
    ("comprimo", "comp", What::Fx(EffectKind::Compressor)),
    ("terminus", "limiter", What::Fx(EffectKind::Limiter)),
    ("multiplex", "multiband", What::Fx(EffectKind::Multiband)),
    ("sibilus", "deesser", What::Fx(EffectKind::DeEsser)),
    ("porta", "gate", What::Fx(EffectKind::Gate)),
    ("culmen", "culmen", What::Fx(EffectKind::Maximizer)),
    ("tonsor", "tonsor", What::Fx(EffectKind::Clipper)),
    ("impetus", "impetus", What::Fx(EffectKind::Transient)),
    (
        "discrimen",
        "discrimen",
        What::Fx(EffectKind::TransientSplit),
    ),
    ("fervor", "fervor", What::Fx(EffectKind::Saturator)),
    ("spatium", "space", What::Fx(EffectKind::Space)),
    ("latitudo", "latitudo", What::Fx(EffectKind::Stereo)),
    ("speculum", "speculum", What::Fx(EffectKind::Analyzer)),
    ("tonus", "tonus", What::Fx(EffectKind::AutoTune)),
    ("aula", "aula", What::Fx(EffectKind::Aula)), // r39:conv
    ("delay", "delay", What::Fx(EffectKind::Delay)), // r39:delay
    ("concentus", "concentus", What::Fx(EffectKind::Chorus)),
    ("flexus", "flexus", What::Fx(EffectKind::Flanger)),
    ("phasis", "phasis", What::Fx(EffectKind::Phaser)),
    ("tremor", "tremor", What::Fx(EffectKind::Tremolo)),
    ("vibrans", "vibrans", What::Fx(EffectKind::Vibrato)),
    ("anulus", "anulus", What::Fx(EffectKind::RingMod)),
    ("translatio", "translatio", What::Fx(EffectKind::FreqShift)),
    ("fluctus", "fluctus", What::Fx(EffectKind::VolumeShaper)),
    // fx: the side round's units.
    ("cribrum", "cribrum", What::Fx(EffectKind::AutoFilter)),
    ("fragor", "fragor", What::Fx(EffectKind::Pedal)),
    ("lapsus", "lapsus", What::Fx(EffectKind::TimeShaper)),
    ("vetus", "vetus", What::Fx(EffectKind::LoFi)),
    ("libra", "libra", What::Fx(EffectKind::Utility)),
    // fx3/fxa: the side round's waves 3 and A (Tabula's pictures are `TABULA_WEB=1
    // shoot_tabula`'s: the rig playing on the board).
    ("saltus", "saltus", What::Fx(EffectKind::PitchShift)),
    ("arca", "arca", What::Fx(EffectKind::Amp)),
    ("rota", "rota", What::Fx(EffectKind::Rotary)),
    ("loquax", "loquax", What::Fx(EffectKind::Vocoder)),
    ("fractus", "fractus", What::Fx(EffectKind::Glitch)),
    ("caelum", "caelum", What::Fx(EffectKind::Shimmer)),
    // fxb/fxc: the side round's waves B and C.
    ("vinculum", "vinculum", What::Fx(EffectKind::BusCompressor)),
    ("lenis", "lenis", What::Fx(EffectKind::ResonanceSuppressor)),
    ("cedo", "cedo", What::Fx(EffectKind::Ducker)),
    ("purus", "purus", What::Fx(EffectKind::Repair)),
    ("comparatio", "comparatio", What::Fx(EffectKind::Reference)),
    // r41: Nitor (ADR 0151); Fides is with the instruments below.
    ("nitor", "nitor", What::Fx(EffectKind::Enhancer)),
    ("unda", "unda", What::Inst(InstrumentKind::Wavetable)),
    ("calor", "calor", What::Inst(InstrumentKind::Analog)),
    ("modulus", "modulus", What::Inst(InstrumentKind::Fm)),
    ("exemplar", "exemplar", What::Inst(InstrumentKind::Sampler)),
    ("gravis", "gravis", What::Inst(InstrumentKind::Bass)),
    (
        "lamina",
        "lamina",
        What::Inst(InstrumentKind::ElectricPiano),
    ),
    ("organum", "organum", What::Inst(InstrumentKind::Organ)),
    ("chorda", "chorda", What::Inst(InstrumentKind::Chorda)),
    ("fides", "fides", What::Inst(InstrumentKind::Resonator)), // r41
    ("arcus", "arcus", What::Inst(InstrumentKind::BowedString)), // r42:arcus
    ("halitus", "halitus", What::Inst(InstrumentKind::Reed)),  // r51:sax
    (
        "tympanum",
        "tympanum",
        What::Inst(InstrumentKind::AcousticDrums),
    ),
    ("pulsus", "pulsus", What::Pulsus),
];

/// `--night`.
static NIGHT: AtomicBool = AtomicBool::new(false);
/// `--master` (round 51): Speculum on a demo song's master.
static MASTER: AtomicBool = AtomicBool::new(false);
/// `--set key=value` (each parameter and its value) and `--tag word` (round 51).
type Sets = (Vec<(String, f32)>, Option<String>);
static SETS: std::sync::OnceLock<Sets> = std::sync::OnceLock::new();

fn context(dark: bool) -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    // The default theme and its light twin (Slate Lapis since 2026-11-18, ADR 0111 §11).
    let theme = if dark && NIGHT.load(Ordering::Relaxed) {
        cantus_ui::theme::slate_lapis_night()
    } else if dark {
        cantus_ui::theme::default_theme()
    } else {
        cantus_ui::theme::default_light_theme()
    };
    cantus_ui::theme::apply(&theme, &ctx);
    ctx
}

/// The app with `demo`'s editor open and fed.
fn app_with(demo: &str, what: What) -> CantusApp {
    let mut app = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    if matches!(what, What::Inst(InstrumentKind::Chorda)) {
        app.samples.content_root = Some(chorda_content("empty"));
    }
    app.demo_editor(demo);
    match what {
        What::Fx(kind) => views::fx::demo_feed(&mut app, kind),
        What::Inst(kind) => views::inst::demo_feed(&mut app, kind),
        What::Pulsus => {}
    }
    // fix/final-d — Chorda on the preset its card's first excerpt plays, so the bar reads as
    // a real instrument's (not *Init*); r41:cards — Fides on its Marimba, the card's first.
    let first = match what {
        What::Inst(InstrumentKind::Chorda) => Some("chorda.preset.concert"),
        What::Inst(InstrumentKind::Resonator) => Some("fides.preset.marimba"),
        _ => None,
    };
    if let (What::Inst(kind), Some(id), Some(t)) = (what, first, app.inst.open) {
        use cantus_ui::preset_catalog::{entries, Payload, Unit};
        let concert = entries(Unit::Instrument(kind), false)
            .into_iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("{id}: no such preset"));
        if let Payload::Native(spec) = &concert.payload {
            app.apply_inst_spec(t, spec, cantus_ui::preset_browser::APPLY_LABEL);
            app.inst.preset.insert(t, concert.name.clone());
        }
    }
    // fix/final-d — the drummer on a drums track, as a user's would be.
    if let (What::Inst(InstrumentKind::AcousticDrums), Some(t)) = (what, app.inst.open) {
        app.exec(cantus_core::Command::SetTrackName {
            id: t,
            name: "Drums".into(),
        });
    }
    app.fx.pos = Some(egui::pos2(0.0, 0.0));
    app
}

/// r51:faces7 — Chorda's content folder for a shot: a new one of its own, so what the list
/// says is on disk is the shot's, never this machine's.
fn chorda_content(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cantus-shoot-skins-{name}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("a content folder");
    root
}

/// r51:faces7 — the Salamander as if it had been downloaded (its receipt; one short sample
/// in place of its hundreds), and chosen in the list.
fn chorda_recorded(app: &mut CantusApp, track: cantus_core::TrackId) {
    use cantus_core::inst::chorda_source::{RecordedPiano, SourceChoice};
    const PACK: &str = "salamander-grand-piano";
    let root = chorda_content("recorded");
    let manifest = app.samples.content().manifest().clone();
    let pack = manifest.pack(PACK).expect("in the manifest").clone();
    let dir = root.join(PACK);
    std::fs::create_dir_all(&dir).expect("the pack's folder");
    let wav = hound::WavSpec {
        channels: 2,
        sample_rate: 48_000,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(dir.join("c4.wav"), wav).expect("a sample");
    for i in 0..48_000 {
        let v = (i as f32 * 261.63 / 48_000.0 * std::f32::consts::TAU).sin() * 0.3;
        for _ in 0..2 {
            w.write_sample((v * 8_388_607.0) as i32).expect("a sample");
        }
    }
    w.finalize().expect("a sample");
    let sfz = "<region> sample=c4.wav lokey=0 hikey=127 pitch_keycenter=60\n";
    for i in &pack.instruments {
        std::fs::write(dir.join(&i.file), sfz).expect("its instrument");
    }
    let receipt = cantus_content::Receipt {
        id: pack.id.clone(),
        version: pack.version,
        name: pack.name.clone(),
        licence: pack.licence.clone(),
        licence_url: pack.licence_url.clone(),
        licence_file: pack.licence_file.clone(),
        credits: pack.credits.clone(),
        attribution: pack.attribution.clone(),
        instruments: pack.instruments.clone(),
        installed_at: 0,
        files: 2,
        bytes: pack.installed_size,
    };
    let text = serde_json::to_string(&receipt).expect("a receipt");
    std::fs::write(dir.join(cantus_content::install::RECEIPT), text).expect("a receipt");
    app.samples
        .set_content(cantus_content::Manager::new(root, manifest));
    let piano = SourceChoice::Recorded(RecordedPiano {
        pack: PACK.into(),
        instrument: "grand".into(),
    });
    assert!(app.chorda_switch(track, &piano), "the Salamander plays");
}

/// The editor's size at scale `k`, and set the scale where its shell keeps it.
fn scaled(app: &CantusApp, ctx: &egui::Context, what: What, k: f32) -> egui::Vec2 {
    match what {
        What::Fx(kind) => {
            views::fx::frame::shell_of(kind).set_scale(ctx, k);
            views::fx::frame::designed_size(kind) * k
        }
        What::Inst(kind) => {
            if let Some(t) = app.inst.open {
                Shell::new(("inst", t.0)).set_scale(ctx, k);
            }
            // At the size the editor opens at (Chorda's 1 100 × 680).
            views::inst::editor_size(kind) * k
        }
        What::Pulsus => {
            if let Some(t) = app.pulsus.open {
                Shell::new(("pulsus", t.0)).set_scale(ctx, k);
            }
            shell::INSTRUMENT * k
        }
    }
}

fn draw(app: &mut CantusApp, ui: &mut egui::Ui, what: What) {
    match what {
        What::Fx(_) => {
            let ctx = ui.ctx().clone();
            views::eq_editor::window(app, &ctx);
            views::comp_editor::window(app, &ctx);
            views::fx::window(app, &ctx);
        }
        What::Inst(_) => views::inst::window_in(app, ui),
        What::Pulsus => views::pulsus_editor::window_in(app, ui),
    }
}

/// Shoot one unit in one theme at one scale.
#[allow(clippy::too_many_arguments)]
fn shoot_unit(
    dir: &Path,
    name: &str,
    demo: &str,
    what: What,
    dark: bool,
    k: f32,
    faces: bool,
    sample: Option<&'static (&'static str, Skin)>,
) {
    skin::set_enabled(faces);
    skin::set_override(sample.map(|s| &s.1));
    let ctx = context(dark);
    let mut app = app_with(demo, what);
    if MASTER.load(Ordering::Relaxed) && matches!(what, What::Fx(EffectKind::Analyzer)) {
        assert!(
            views::fx::speculum::demo_master(&mut app),
            "the master demo song renders"
        );
    }
    let (sets, tag) = SETS
        .get()
        .map(|(s, t)| (s.as_slice(), t.as_deref()))
        .unwrap_or((&[], None));
    if let Some((strip, effect, _)) = app.fx.open {
        for (key, value) in sets {
            app.exec(cantus_core::Command::SetEffectParam {
                strip,
                effect,
                key: key.clone(),
                value: *value,
            });
        }
        // The demo fed again on the settings set: the telemetry the face draws is the one
        // they would send (Phasis's lamp vibe sends its cells', not the classic's stages).
        if let (false, What::Fx(kind)) = (sets.is_empty(), what) {
            views::fx::demo_feed(&mut app, kind);
        }
    }
    // r51:faces7 — the unit bypassed on its strip: `bypassed` anywhere in the tag.
    if let (Some((strip, effect, _)), true) =
        (app.fx.open, tag.is_some_and(|t| t.contains("bypassed")))
    {
        app.exec(cantus_core::Command::SetEffectBypass {
            strip,
            effect,
            bypass: true,
        });
    }
    // r51:faces4 — Fractus's lanes with another lane's module open: `--tag lane<N>`.
    if let (What::Fx(EffectKind::Glitch), Some(n)) = (
        what,
        tag.and_then(|t| t.strip_prefix("lane"))
            .and_then(|n| n.parse::<usize>().ok()),
    ) {
        views::fx::fractus::pick_lane(&mut app, n, None);
    }
    // r51:faces7 — Cedo in a body of the user's choosing: `--tag locomotive…`,
    // `--tag exhibition…` (what follows the name says the state shot).
    if let (What::Fx(EffectKind::Ducker), Some(t)) = (what, tag) {
        if let Some(id) = ["locomotive", "exhibition"]
            .iter()
            .find(|c| t.starts_with(**c))
        {
            skin::set_colourway("cedo", id);
        }
    }
    // r51:faces7 — Vinculum in another faceplate: `--tag broadcast…`, `--tag steel…`.
    if let (What::Fx(EffectKind::BusCompressor), Some(t)) = (what, tag) {
        if let Some(id) = ["broadcast", "steel"].iter().find(|c| t.starts_with(**c)) {
            skin::set_colourway("vinculum", id);
        }
    }
    // r51:faces7 — Vetus in its other finishes and with its other object: `--tag sleeve…`,
    // `--tag walnut…`, `--tag record…`; `record` anywhere in the tag turns the record on,
    // `classic` the face before it, `beside` the names on their curves.
    if let (What::Fx(EffectKind::LoFi), Some(t)) = (what, tag) {
        if let Some(id) = ["sleeve", "walnut"].iter().find(|c| t.starts_with(**c)) {
            skin::set_colourway("vetus", id);
        }
        if t.contains("record") {
            views::fx::unit_view::set_view("vetus", "record");
        }
        if t.contains("classic") {
            views::fx::unit_view::set_view("vetus.face", "classic");
        }
        if t.contains("beside") {
            let mut look = app.settings.look.clone();
            look.display_tags = views::owner_look::TagPlace::Beside;
            views::owner_look::set(&mut app, look);
        }
    }
    // r51:faces7 — Caelum in its other two instruments: `--tag dawn…`, `--tag aurora…`.
    if let (What::Fx(EffectKind::Shimmer), Some(t)) = (what, tag) {
        if let Some(id) = ["dawn", "aurora"].iter().find(|c| t.starts_with(**c)) {
            skin::set_colourway("caelum", id);
        }
    }
    // r51:faces7 — Arca in its other two enamels: `--tag graphite…`, `--tag oxblood…`.
    if let (What::Fx(EffectKind::Amp), Some(t)) = (what, tag) {
        if let Some(id) = ["graphite", "oxblood"].iter().find(|c| t.starts_with(**c)) {
            skin::set_colourway("arca", id);
        }
    }
    // r51:faces4 — an instrument's parameters too (Fides's other resonators and exciters).
    if let (What::Inst(_), Some(t)) = (what, app.inst.open) {
        for (key, value) in sets {
            app.set_inst_value(t, key, *value, false);
        }
    }
    // r51:faces4 — Pulsus with another pad selected (`--tag pad<note>`, `pad38` the snare),
    // and the classic Edit view (`--tag classic`).
    if let (What::Pulsus, Some(tag)) = (what, tag) {
        if let (Some(n), Some(t)) = (
            tag.strip_prefix("pad").and_then(|n| n.parse::<u8>().ok()),
            app.pulsus.open,
        ) {
            app.pulsus.selected = views::pulsus_editor::kit_of(&app, t)
                .and_then(|kit| kit.pads.iter().find(|p| p.pitch == n).map(|p| p.id));
        }
        if tag == "classic" {
            views::fx::unit_view::set_view("pulsus", views::fx::unit_view::face::CLASSIC);
        }
    }
    // r51:faces7 — Chorda's desk (`--tag upright`, `white`, `mics`, `recorded`, `classic`,
    // several in one word: `white-mics`): the piano's body and finish, its microphones in
    // the picture, the Salamander on disk and playing, and the face before it.
    if let (What::Inst(InstrumentKind::Chorda), Some(tag), Some(t)) = (what, tag, app.inst.open) {
        use cantus_core::inst::chorda_look::{BODY_KEY, FINISH_KEY};
        if tag.contains("upright") {
            app.set_inst_text(t, BODY_KEY, Some("upright".into()));
        }
        if tag.contains("white") {
            app.set_inst_text(t, FINISH_KEY, Some("white".into()));
        }
        if tag.contains("mics") {
            app.inst.chorda.show_mics(t, true);
        }
        if tag.contains("recorded") {
            chorda_recorded(&mut app, t);
        }
        if tag.contains("soft") {
            // The soft pedal's foot three quarters down (controller 67).
            if let Some(told) = &mut app.inst.injected {
                told[cantus_engine::inst::chorda::tel::SOFT] = 0.75;
            }
        }
        if tag.contains("classic") {
            views::fx::unit_view::set_view("chorda", views::fx::unit_view::face::CLASSIC);
        }
    }
    // r51:faces5 — Modulus with the matrix in the graph's place (`--tag grid`).
    if let (What::Inst(InstrumentKind::Fm), Some("grid")) = (what, tag) {
        app.inst.fm.matrix_view = true;
    }
    // r51:halitus — the saxophone on its stage (`--tag tenor`, `rest`, `edit`, `ff`, `classic`,
    // several in one word: `tenor-edit-rest`). With the boards' own notes.
    if let (What::Inst(InstrumentKind::Reed), t) = (what, app.inst.open) {
        use cantus_dsp::halitus::tel;
        let has = |w: &str| tag.is_some_and(|t| t.split('-').any(|x| x == w));
        app.inst.view = if has("edit") {
            views::inst::View::Edit
        } else {
            views::inst::View::Play
        };
        if let (true, Some(t)) = (has("tenor"), t) {
            app.set_inst_value(t, "inst", 1.0, false);
        }
        if let Some(told) = &mut app.inst.injected {
            // The notes of the approved boards: the alto's A4 at f, the tenor's C3 at mf.
            (told[tel::KEY], told[tel::DYNAMIC]) = (69.0, 3.0);
            if has("tenor") {
                told[tel::INSTRUMENT] = 1.0;
                (told[tel::KEY], told[tel::DYNAMIC]) = (48.0, 2.0);
            }
            if has("ff") {
                told[tel::DYNAMIC] = 4.0;
            }
        }
        if has("rest") {
            app.inst.injected = None;
        }
        if has("classic") {
            views::fx::unit_view::set_view("halitus", views::fx::unit_view::face::CLASSIC);
        }
    }
    // r51:faces7 — Arcus's bow (`--tag bass`, `violin`, `viola`, `pizz`, `trem`, `rest`,
    // `woman`, `classic`, several in one word: `violin-woman`). The demo's note is the
    // cello's bowed A3: another instrument or another way to play is shot at rest, and
    // `stroke` has a tremolo's light stroke in its place.
    if let (What::Inst(InstrumentKind::BowedString), Some(tag), Some(t)) =
        (what, tag, app.inst.open)
    {
        use cantus_dsp::arcus::tel;
        for (word, key, value) in [
            ("bass", "inst", 1.0),
            ("violin", "inst", 2.0),
            ("viola", "inst", 3.0),
            ("pizz", "tech", 1.0),
            ("trem", "tech", 2.0),
        ] {
            if tag.split('-').any(|w| w == word) {
                app.set_inst_value(t, key, value, false);
                app.inst.injected = None;
            }
        }
        if tag.contains("rest") {
            app.inst.injected = None;
        }
        if tag.contains("stroke") {
            app.set_inst_value(t, "tech", 2.0, false);
            views::inst::arcus::demo_feed(&mut app);
            if let Some(told) = &mut app.inst.injected {
                told[tel::FORCE] = 0.3 * told[tel::FMIN];
            }
        }
        if tag.contains("woman") {
            use cantus_ui::scene::bowed_hold::{Hold, Holder};
            app.settings.arcus_holder = Holder::of(Hold::Woman);
        }
        if tag.contains("classic") {
            views::fx::unit_view::set_view("arcus", views::fx::unit_view::face::CLASSIC);
        }
    }
    // r51:halitus — an instrument that sounds has a level on its footer's meter (the dummy
    // engine reports none): −12 dB on its track.
    if let (What::Inst(_), Some(t), true) = (what, app.inst.open, app.inst.injected.is_some()) {
        let i = app.project().tracks.iter().position(|x| x.id == t);
        let mut m = app.engine.meters().clone();
        if let Some(level) = i.and_then(|i| m.tracks.get_mut(i)) {
            *level = 0.25;
        }
        app.engine.set_meters(m);
    }
    let scale = (k * 100.0).round() as u32;
    let size = scaled(&app, &ctx, what, k);
    let theme = match (dark, NIGHT.load(Ordering::Relaxed)) {
        (true, true) => "night",
        (true, false) => "slate",
        (false, _) => "paper",
    };
    let file = if let Some((s, _)) = sample {
        format!("{name}-{theme}-{scale}-{s}.png")
    } else if let (true, Some(tag)) = (faces, tag) {
        format!("{name}-{theme}-{scale}-{tag}.png")
    } else if faces {
        format!("{name}-{theme}-{scale}.png")
    } else {
        format!("{name}-{theme}-{scale}-plain.png")
    };
    let path = dir.join(file);
    // The editor at the canvas's corner, where it was last placed: placed for the first
    // time it keeps 8 points off the workspace's edges (`free_spot`), which on a canvas the
    // window's own size cut its right edge and its footer's words (round 51, faces2).
    if let (What::Fx(_), Some((_, effect, _))) = (what, app.fx.open) {
        let key = egui::Id::new(("fx-editor", effect.0)).value();
        views::workspace_device::remember_place(
            &ctx,
            key,
            egui::Rect::from_min_size(egui::Pos2::ZERO, size),
        );
    }
    const FRAMES: usize = 8;
    let mut drawn = 0;
    shoot(&ctx, size, 1.0, FRAMES, Some(&path), |ui| {
        // Aula's rooms are drawn by a worker (round 51): a frame waits here for the last one's.
        while matches!(what, What::Fx(EffectKind::Aula)) && cantus_engine::fx::aula_store::pending()
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // r51:faces7 — Vinculum's history ends while the programme still plays. The reading
        // injected is one block's and never changes, and the raster's quarter-second frames
        // each added it three times (0.1 s at 30 points a second): the trace ended flat for
        // 0.7 s. The frame kept is fed afresh and lasts one point, that block's own.
        if let (What::Fx(kind @ EffectKind::BusCompressor), true) = (what, drawn + 1 >= FRAMES) {
            views::fx::demo_feed(&mut app, kind);
            ui.ctx()
                .input_mut(|i| i.stable_dt = 1.0 / views::fx::vinculum::RATE);
        }
        drawn += 1;
        draw(&mut app, ui, what)
    });
    skin::set_enabled(true);
    skin::set_override(None);
    println!("{}", path.display());
}

/// The kit's skin sheets.
fn shoot_gallery(dir: &Path) {
    for (theme, made) in [
        ("slate", cantus_ui::theme::default_theme()),
        ("paper", cantus_ui::theme::default_light_theme()),
    ] {
        let tokens = Tokens::for_theme(&made);
        let style = Style::new(tokens);
        for (name, part) in PARTS {
            if !matches!(part, Part::Skin(_)) {
                continue;
            }
            let canvas = gallery::render_sheet(&style, part, 2.0);
            let path = dir.join(format!("gallery-{name}-{theme}.png"));
            let png = gallery::encode_png(&canvas).expect("encode");
            std::fs::write(&path, png).expect("write the shot");
            println!("{}", path.display());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // fix/final-d — a clean install's state: no pack this machine downloaded shows as on disk.
    if std::env::var_os("CANTUS_DATA_DIR").is_none() {
        let clean = std::env::temp_dir().join("cantus-shoot-skins-data");
        let _ = std::fs::remove_dir_all(&clean);
        std::fs::create_dir_all(&clean).expect("a clean data folder");
        std::env::set_var("CANTUS_DATA_DIR", &clean);
    }
    let flag = |f: &str| args.iter().any(|a| a == f);
    // `--es`: the editors in Spanish (the site's Spanish pages show these).
    cantus_ui::i18n::set_locale(if flag("--es") {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let after = |f: &str| -> Vec<String> {
        args.windows(2)
            .filter(|w| w[0] == f)
            .map(|w| w[1].clone())
            .collect()
    };
    let sets = after("--set")
        .into_iter()
        .map(|kv| {
            let (k, v) = kv.split_once('=').expect("--set key=value");
            (k.to_string(), v.parse().expect("--set: a number"))
        })
        .collect();
    let _ = SETS.set((sets, after("--tag").into_iter().next()));
    let scales: Vec<f32> = after("--scales")
        .first()
        .map(|l| {
            l.split(',')
                .map(|v| v.trim().parse().expect("--scales: numbers"))
                .collect()
        })
        .unwrap_or_else(|| vec![1.0, 2.0]);
    let valued: Vec<&String> = args
        .windows(2)
        .filter(|w| w[0] == "--set" || w[0] == "--tag" || w[0] == "--scales")
        .map(|w| &w[1])
        .collect();
    let mut rest = args
        .iter()
        .filter(|a| !a.starts_with("--") && !valued.iter().any(|v| std::ptr::eq(*v, *a)));
    let dir = rest.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/shots/skins")
    });
    let only: Vec<&String> = rest.collect();
    std::fs::create_dir_all(&dir).expect("create the output directory");
    // Chorda's scene bakes on the painting thread here: a shot cannot wait for the worker,
    // and without it the piano's picture is an empty card (round 38: the site showed one).
    views::inst::chorda::scene::set_blocking(true);
    // fix/final-d — the instruments' pictures Photographic (the owner's choice for the site),
    // baked on the painting thread like the drawn ones, so a shot never waits on a worker.
    if !flag("--drawn") {
        views::inst::chorda::scene::hybrid::register();
        cantus_ui::scene::backend::set_default(cantus_ui::scene::SceneBackend::PerPixel);
    }
    if flag("--gallery") {
        shoot_gallery(&dir);
        if only.is_empty() {
            return;
        }
    }
    let quick = flag("--quick");
    NIGHT.store(flag("--night"), Ordering::Relaxed);
    MASTER.store(flag("--master"), Ordering::Relaxed);
    let tried =
        args.iter()
            .position(|a| a == "--try")
            .and_then(|i| args.get(i + 1))
            .map(|n| {
                SAMPLES.iter().find(|(s, _)| s == n).unwrap_or_else(|| {
                    panic!("no sample sheet {n}: studio, vintage, machine or lab")
                })
            });
    let only: Vec<&String> = only
        .into_iter()
        .filter(|o| tried.is_none_or(|(s, _)| o.as_str() != *s))
        .collect();
    for (name, demo, what) in UNITS {
        if !only.is_empty() && !only.iter().any(|o| o.as_str() == *name) {
            continue;
        }
        for dark in [true, false] {
            if quick && !dark {
                continue;
            }
            for &k in &scales {
                if quick && k != 1.0 {
                    continue;
                }
                shoot_unit(&dir, name, demo, *what, dark, k, true, tried);
            }
        }
        if flag("--plain") {
            shoot_unit(&dir, name, demo, *what, true, 1.0, false, None);
        }
    }
}
