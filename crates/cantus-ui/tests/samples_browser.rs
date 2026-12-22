//! The sample browser (ADR 0030): it lists installed packs and the user's folders, opens
//! them, filters by search; a click auditions; a drag onto a pad — aimed through the
//! geometry the views publish — makes the pad play the file in one undo step; a drop on
//! the rack makes a channel; the starter offer installs in one click; the content window
//! shows a pack's licence. No network: packs are written on the spot.

mod support;
use cantus_content::manifest::{Category, Credit, FileEntry, Manifest, Pack, Source, Text};
use cantus_content::Receipt;
use cantus_core::*;
use cantus_ui::samples::drop::{self, Target};
use cantus_ui::views::{pulsus_editor, samples_browser};
use cantus_ui::CantusApp;
use egui::{pos2, vec2, Event, Pos2, Rect};
use std::path::{Path, PathBuf};
use support::*;

const SIZE: egui::Vec2 = egui::vec2(1500.0, 900.0);

fn wav(path: &Path, freq: f32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44_100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..4_410 {
        w.write_sample(
            ((i as f32 * freq / 44_100.0 * std::f32::consts::TAU).sin() * 12_000.0) as i16,
        )
        .unwrap();
    }
    w.finalize().unwrap();
}

struct Fixture {
    _dir: tempfile::TempDir,
    content: PathBuf,
    user: PathBuf,
}

/// A content folder with one installed pack, and a folder of the user's.
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let content = dir.path().join("Content");
    let pack = content.join("test-kit");
    wav(&pack.join("Kicks/Kick 1.wav"), 60.0);
    wav(&pack.join("Kicks/Kick 2.wav"), 70.0);
    wav(&pack.join("Snares/Snare.wav"), 200.0);
    std::fs::write(pack.join("LICENSE"), "CC0").unwrap();
    let receipt = Receipt {
        id: "test-kit".into(),
        version: 1,
        name: Text {
            en: "Test Kit".into(),
            es: "Kit de prueba".into(),
        },
        licence: "CC0-1.0".into(),
        licence_url: "https://creativecommons.org/publicdomain/zero/1.0/legalcode".into(),
        licence_file: "LICENSE".into(),
        credits: vec![],
        attribution: None,
        instruments: vec![],
        installed_at: 0,
        files: 4,
        bytes: 0,
    };
    std::fs::write(
        pack.join(cantus_content::install::RECEIPT),
        serde_json::to_string(&receipt).unwrap(),
    )
    .unwrap();
    let user = dir.path().join("My Sounds");
    wav(&user.join("My kick.wav"), 55.0);
    std::fs::write(user.join("notes.txt"), "not audio").unwrap();
    Fixture {
        content,
        user,
        _dir: dir,
    }
}

fn browser_app(f: &Fixture, manifest: Manifest) -> CantusApp {
    let mut a = app(cantus_ui::starter_project());
    a.settings_path = f.content.parent().unwrap().join("settings.json");
    a.samples.content_root = Some(f.content.clone());
    a.samples.manifest = Some(manifest);
    a.settings.sample_folders = vec![f.user.clone()];
    a
}

fn empty_manifest() -> Manifest {
    Manifest {
        format: 1,
        updated: "2026-10-05".into(),
        packs: vec![],
    }
}

/// One frame of the window as the app draws it: the browser at the left, the Pulsus
/// editor at the right, then the end-of-frame drag handling.
fn frame(ctx: &egui::Context, a: &mut CantusApp, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        a.poll_samples(&ctx);
        let left = Rect::from_min_size(Pos2::ZERO, vec2(300.0, SIZE.y));
        let right = Rect::from_min_max(pos2(320.0, 0.0), SIZE.to_pos2());
        let mut l = ui.new_child(egui::UiBuilder::new().max_rect(left));
        samples_browser::show(a, &mut l);
        let mut r = ui.new_child(egui::UiBuilder::new().max_rect(right));
        pulsus_editor::window_in(a, &mut r);
        samples_browser::frame(a, &ctx);
    });
    out.textures_delta.clear();
}

fn click(ctx: &egui::Context, a: &mut CantusApp, at: Pos2) {
    frame(ctx, a, vec![Event::PointerMoved(at)]);
    frame(ctx, a, vec![Event::PointerMoved(at), press(at, true)]);
    frame(ctx, a, vec![Event::PointerMoved(at), press(at, false)]);
    frame(ctx, a, vec![]);
}

fn press(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn row_names(a: &CantusApp) -> Vec<String> {
    a.samples
        .geometry
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .map(|r| r.path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

fn row(a: &CantusApp, path: &Path) -> Rect {
    a.samples
        .geometry
        .as_ref()
        .unwrap()
        .row_of(path)
        .unwrap_or_else(|| panic!("{path:?} is listed"))
        .rect
}

#[test]
fn the_browser_lists_packs_and_folders_opens_them_and_filters() {
    let f = fixture();
    let mut a = browser_app(&f, empty_manifest());
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    let pack = f.content.join("test-kit");
    assert_eq!(
        row_names(&a),
        ["test-kit", "My Sounds"],
        "roots first, closed"
    );

    let at = row(&a, &pack).center();
    click(&ctx, &mut a, at);
    assert_eq!(row_names(&a), ["test-kit", "Kicks", "Snares", "My Sounds"]);
    let at = row(&a, &pack.join("Kicks")).center();
    click(&ctx, &mut a, at);
    let at = row(&a, &f.user).center();
    click(&ctx, &mut a, at);
    assert_eq!(
        row_names(&a),
        [
            "test-kit",
            "Kicks",
            "Kick 1.wav",
            "Kick 2.wav",
            "Snares",
            "My Sounds",
            "My kick.wav"
        ],
        "natural order, folders first, and nothing that is not audio"
    );

    a.samples.query = "kick".into();
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if !a.samples.indexing() && !a.samples.geometry.as_ref().unwrap().rows.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let mut hits = row_names(&a);
    hits.sort();
    assert_eq!(
        hits,
        ["Kick 1.wav", "Kick 2.wav", "My kick.wav"],
        "the search spans packs and folders"
    );
    a.samples.query = "snare".into();
    frame(&ctx, &mut a, vec![]);
    assert_eq!(row_names(&a), ["Snare.wav"]);
}

#[test]
fn a_click_auditions_and_a_second_click_stops() {
    let f = fixture();
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    let kick = f.user.join("My kick.wav");
    let at = row(&a, &kick).center();
    click(&ctx, &mut a, at);
    assert_eq!(a.samples.selected.as_deref(), Some(kick.as_path()));
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if a.samples.preview.playing.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        a.samples.preview.is_playing(&kick),
        "decoded off the interface thread, then played"
    );
    let at = row(&a, &kick).center();
    click(&ctx, &mut a, at);
    assert!(
        a.samples.preview.playing.is_none(),
        "a second click stops it"
    );
}

fn kit_of(a: &CantusApp, track: TrackId) -> PulsusParams {
    a.project()
        .track(track)
        .unwrap()
        .instrument
        .pulsus()
        .unwrap()
        .clone()
}

#[test]
fn a_sample_dragged_onto_a_pad_becomes_its_sound_in_one_undo_step() {
    let f = fixture();
    let mut a = browser_app(&f, empty_manifest());
    let track = a.project().tracks[0].id;
    a.set_instrument(track, InstrumentSpec::Pulsus(PulsusParams::default()));
    pulsus_editor::open(&mut a, track);
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    frame(&ctx, &mut a, vec![]);
    let kick = f.user.join("My kick.wav");
    let from = row(&a, &kick).center();
    // Where the pad is comes from what the editor published, never from its layout.
    let pad_rect = drop::targets(&ctx)
        .into_iter()
        .find_map(|(r, t)| (t == Target::Pad { track, pad: 1 }).then_some(r))
        .expect("the editor publishes its pads");
    let to = pad_rect.center();
    let history = a.bus.history().len();

    frame(&ctx, &mut a, vec![Event::PointerMoved(from)]);
    frame(
        &ctx,
        &mut a,
        vec![Event::PointerMoved(from), press(from, true)],
    );
    for i in 1..=8 {
        let p = from + (to - from) * (i as f32 / 8.0);
        frame(&ctx, &mut a, vec![Event::PointerMoved(p)]);
    }
    assert!(a.samples.drag.is_some(), "the row became a drag");
    assert_eq!(
        drop::hovered(&a, &ctx).map(|(_, t)| t),
        Some(Target::Pad { track, pad: 1 }),
        "the pad lights under the chip"
    );
    frame(
        &ctx,
        &mut a,
        vec![Event::PointerMoved(to), press(to, false)],
    );
    frame(&ctx, &mut a, vec![]);

    let pad = &kit_of(&a, track).pads[1];
    assert_eq!(pad.sample.as_deref(), Some(kick.to_string_lossy().as_ref()));
    assert_eq!(pad.voice, PadVoice::Sample);
    assert_eq!(a.bus.history().len(), history + 1, "one undo step");
    a.undo();
    assert_ne!(
        kit_of(&a, track).pads[1].sample.as_deref(),
        Some(kick.to_string_lossy().as_ref())
    );
}

#[test]
fn a_sample_dropped_on_the_rack_becomes_a_channel_and_on_a_one_pad_channel_its_sound() {
    let f = fixture();
    let mut a = browser_app(&f, empty_manifest());
    let n = a.project().tracks.len();
    let kick = f.user.join("My kick.wav");
    drop::land(
        &mut a,
        &kick,
        Target::Rack,
        Rect::EVERYTHING,
        pos2(10.0, 10_000.0),
    );
    assert_eq!(a.project().tracks.len(), n + 1);
    let t = a.project().tracks.last().unwrap();
    assert_eq!(t.name, "My kick");
    let kit = t
        .instrument
        .pulsus()
        .expect("a sample channel is a one-pad kit");
    assert_eq!(kit.pads.len(), 1);
    assert_eq!(kit.pads[0].voice, PadVoice::Sample);
    assert!(t.strip.is_some(), "with a strip of its own");
    a.undo();
    assert_eq!(a.project().tracks.len(), n, "one undo step");
}

#[test]
fn the_starter_offer_installs_the_recommended_pack_in_one_click() {
    let f = fixture();
    // Nothing installed: a content folder of its own.
    let empty = f.content.parent().unwrap().join("Empty");
    let src = f.content.join("test-kit/Kicks/Kick 1.wav");
    let bytes = std::fs::read(&src).unwrap();
    let licence = f.content.join("test-kit/LICENSE");
    let entry = |p: &Path, to: &str| {
        let b = std::fs::read(p).unwrap();
        FileEntry {
            url: cantus_content::fetch::file_url(p),
            to: to.into(),
            size: b.len() as u64,
            sha256: cantus_content::fetch::sha256_file(p).unwrap(),
        }
    };
    let pack = Pack {
        id: "starter".into(),
        version: 1,
        name: Text {
            en: "Starter".into(),
            es: "Inicial".into(),
        },
        description: Text {
            en: "d".into(),
            es: "d".into(),
        },
        category: Category::Drums,
        recommended: true,
        licence: "CC0-1.0".into(),
        licence_url: "https://creativecommons.org/publicdomain/zero/1.0/legalcode".into(),
        licence_file: "LICENSE".into(),
        credits: vec![Credit {
            name: "t".into(),
            url: "https://example.org".into(),
            licence_url: "https://example.org".into(),
        }],
        checked: "2026-10-05".into(),
        installed_size: bytes.len() as u64,
        source: Source::Files(vec![
            entry(&src, "Kicks/Kick.wav"),
            entry(&licence, "LICENSE"),
        ]),
        attribution: None,
        instruments: vec![],
        build: None,
        mode: Default::default(), // r40:p3
        author_page: None,
        piano: None,
        strings: None, // r42:strings-rec
    };
    let mut a = browser_app(
        &f,
        Manifest {
            format: 1,
            updated: "2026-10-05".into(),
            packs: vec![pack],
        },
    );
    a.samples.content_root = Some(empty.clone());
    a.settings.sample_folders.clear();
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    let g = a.samples.geometry.clone().unwrap();
    let actions = g
        .starter_actions
        .expect("the offer shows while nothing is installed");
    click(
        &ctx,
        &mut a,
        pos2(actions.left() + 20.0, actions.center().y),
    );
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if a.samples.content().is_installed("starter") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(empty.join("starter/Kicks/Kick.wav").is_file());
    frame(&ctx, &mut a, vec![]);
    let g = a.samples.geometry.clone().unwrap();
    assert!(
        g.starter.is_none(),
        "the offer goes once a pack is installed"
    );
    assert_eq!(row_names(&a), ["starter"], "and the pack is listed");
}

#[test]
fn the_content_window_shows_every_pack_with_its_licence() {
    let f = fixture();
    let mut a = browser_app(&f, Manifest::bundled());
    a.samples.window.open = true;
    let ctx = ctx();
    let text = paint(&ctx, SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert!(text.contains("Cantus Starter Drums"), "{text}");
    assert!(text.contains("CC0-1.0"), "{text}");
    assert!(
        text.contains("Virtuosity Drums"),
        "the credits are shown: {text}"
    );
}

/// The content manifest with CC BY packs that `cantus-content`'s tests use (ADR 0042).
const CC_BY_FIXTURE: &str = include_str!("../../cantus-content/tests/fixtures/manifest-cc-by.json");

fn cc_by_manifest() -> Manifest {
    Manifest::parse(CC_BY_FIXTURE).expect("the fixture manifest")
}

/// The Sound packs window with `id` selected, painted for a few frames.
fn content_window_text(a: &mut CantusApp, id: &str) -> String {
    a.samples.window.open = true;
    a.samples.window.selected = Some(id.into());
    let ctx = ctx();
    paint(&ctx, SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(a, &ctx);
    })
}

/// Write `pack`'s receipt into the content folder, as an install leaves it.
fn install_receipt(content: &Path, pack: &Pack) {
    let dir = content.join(&pack.id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(&pack.licence_file), "CC BY").unwrap();
    let r = Receipt {
        id: pack.id.clone(),
        version: pack.version,
        name: pack.name.clone(),
        licence: pack.licence.clone(),
        licence_url: pack.licence_url.clone(),
        licence_file: pack.licence_file.clone(),
        credits: pack.credits.clone(),
        attribution: pack.attribution.clone(),
        instruments: vec![],
        installed_at: 0,
        files: 1,
        bytes: 1,
    };
    std::fs::write(
        dir.join(cantus_content::install::RECEIPT),
        serde_json::to_string(&r).unwrap(),
    )
    .unwrap();
}

/// ADR 0042 §3–4: a CC BY pack's page shows its credit line before and after the
/// download, and says plainly what the licence means — the pack is CC BY, music made with
/// it is the user's, crediting a published track is the user's to judge — quoting the
/// author's own words when the manifest has them.
#[test]
fn a_cc_by_pack_shows_its_credit_and_the_plain_words_before_and_after_download() {
    let m = cc_by_manifest();
    let piano = m.pack("fixture-grand-piano").unwrap().clone();
    // The composed credit in the reader's language (the receipt and the notices keep
    // the English one).
    let composed = |locale| {
        match locale {
        cantus_ui::i18n::Locale::Es => "«Fixture Grand Piano V3», de Alex Example (https://example.org/piano), con licencia CC BY 3.0 (https://creativecommons.org/licenses/by/3.0/legalcode)".to_string(),
        _ => piano.credit_line().unwrap(),
    }
    };
    // What the receipt kept differs from today's manifest, so the page shows which.
    let mut installed = piano.clone();
    installed.attribution.as_mut().unwrap().line =
        "Installed credit: Fixture Grand Piano V3, Alex Example".into();
    for (locale, words) in [
        (
            cantus_ui::i18n::Locale::En,
            [
                "free for any use, with credit to the author",
                "The music you make with it is yours",
                "yours to judge",
                "In the author's words",
            ],
        ),
        (
            cantus_ui::i18n::Locale::Es,
            [
                "libre para cualquier uso, con crédito al autor",
                "La música que hagas con él es tuya",
                "es cosa tuya juzgarlo",
                "En palabras del autor",
            ],
        ),
    ] {
        cantus_ui::i18n::set_thread_locale(locale);
        let f = fixture();
        let mut a = browser_app(&f, m.clone());
        let before = content_window_text(&mut a, &piano.id);
        let line = composed(locale);
        assert!(before.contains(&line), "{locale:?} before: {before}");
        if locale == cantus_ui::i18n::Locale::Es {
            assert!(
                !before.contains("licensed under"),
                "no English in Spanish: {before}"
            );
        }
        assert!(before.contains("CC BY 3.0"), "{before}");
        assert!(
            before.contains(&piano.attribution.as_ref().unwrap().note),
            "{before}"
        );
        for w in words {
            assert!(before.contains(w), "{locale:?}: {w:?} not in {before}");
        }
        // Installed: the credit the receipt keeps, said to be kept.
        install_receipt(&f.content, &installed);
        let mut a = browser_app(&f, m.clone());
        let after = content_window_text(&mut a, &piano.id);
        assert!(
            after.contains("Installed credit: Fixture Grand Piano V3, Alex Example"),
            "{locale:?}: the receipt's credit once installed: {after}"
        );
        assert!(!after.contains(&line), "not the manifest's: {after}");
        assert!(!before.contains("Installed credit"), "{before}");
        let kept = match locale {
            cantus_ui::i18n::Locale::Es => "se guarda en el recibo del paquete",
            _ => "kept in the pack's receipt",
        };
        assert!(after.contains(kept), "{locale:?}: {after}");
        assert!(!before.contains(kept), "said only once it is installed");
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

#[test]
fn a_cc_by_pack_without_the_authors_words_says_what_such_libraries_usually_say() {
    let m = cc_by_manifest();
    let choir = m.pack("fixture-choir").unwrap().clone();
    let f = fixture();
    let mut a = browser_app(&f, m.clone());
    let text = content_window_text(&mut a, &choir.id);
    assert!(
        text.contains("Fixture Choir by The Example Singers (example.org/choir), CC BY 4.0"),
        "the licensor's own line, word for word: {text}"
    );
    assert!(
        text.contains("https://creativecommons.org/licenses/by/4.0/legalcode"),
        "with the licence's link the licensor's line leaves out: {text}"
    );
    assert!(
        text.contains("Most libraries like this one say it need not"),
        "{text}"
    );
    assert!(!text.contains("In the author's words"), "{text}");
    // A CC0 pack keeps its plain line and grows no credit section.
    let kit = content_window_text(&mut a, "fixture-cc0-kit");
    assert!(kit.contains("public domain, free for any use"), "{kit}");
    assert!(!kit.contains("with credit to the author"), "{kit}");
    // Its author's courtesy credit is shown as a courtesy, never as a condition.
    assert!(kit.contains("“Fixture Drums” by Example Studios"), "{kit}");
    assert!(kit.contains("CC0 asks for no credit"), "{kit}");
    assert!(
        kit.contains("dedicated to the public domain under CC0 1.0"),
        "a dedication, not a licence: {kit}"
    );
    assert!(!kit.contains("licensed under CC0"), "{kit}");
    assert!(!kit.contains("Its one condition is credit"), "{kit}");
}

#[test]
fn the_starter_offer_of_a_cc_by_pack_names_its_licence_and_author() {
    let mut m = cc_by_manifest();
    for p in &mut m.packs {
        p.recommended = p.id == "fixture-choir";
    }
    let f = fixture();
    let mut a = browser_app(&f, m);
    a.samples.content_root = Some(f.content.parent().unwrap().join("Empty"));
    a.settings.sample_folders.clear();
    let ctx = ctx();
    let text = paint(&ctx, SIZE, 2, |ui| samples_browser::show(&mut a, ui));
    assert!(text.contains("CC BY 4.0"), "{text}");
    assert!(text.contains("The Example Singers"), "{text}");
    assert!(
        !text.contains("no credit needed"),
        "not the CC0 words: {text}"
    );
}

/// Every piece of text the content window paints with `id` selected: (text, its rect).
fn content_window_shapes(a: &mut CantusApp, id: &str) -> Vec<(String, Rect)> {
    a.samples.window.open = true;
    a.samples.window.selected = Some(id.into());
    let ctx = ctx();
    let mut last = Vec::new();
    for i in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(i as f64 * 0.25),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            cantus_ui::views::samples_content::window(a, &ctx);
        });
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        last.clear();
        for s in &out.shapes {
            walk(&s.shape, &mut last);
        }
    }
    last
}

/// Review of fix4 (the space-label test measured the column's helper against itself):
/// the details table as the window draws it — in Spanish every label is painted whole
/// (none cut to "…"), and each stands clear of its value, which starts where the others'
/// values start.
#[test]
fn the_details_labels_are_drawn_whole_and_clear_of_their_values() {
    let m = cc_by_manifest();
    let piano = m.pack("fixture-grand-piano").unwrap().clone();
    for locale in [cantus_ui::i18n::Locale::Es, cantus_ui::i18n::Locale::En] {
        cantus_ui::i18n::set_thread_locale(locale);
        let f = fixture();
        let mut a = browser_app(&f, m.clone());
        let shapes = content_window_shapes(&mut a, &piano.id);
        let mut value_x = Vec::new();
        // Round 51 (board 11, `samples_content::details`): the download, the size on disk and
        // the files are tiles above the table, these labels their captions (painted whole,
        // under their numbers); the rest stay label and value.
        const TILED: [usize; 3] = [0, 1, 3];
        for (i, key) in cantus_ui::views::samples_content::DETAIL_LABELS
            .into_iter()
            .enumerate()
        {
            let label = cantus_ui::i18n::t(key);
            let (_, at) = shapes
                .iter()
                .find(|(s, _)| *s == label)
                .unwrap_or_else(|| panic!("{locale:?}: {label:?} not painted whole: {shapes:?}"));
            if TILED.contains(&i) {
                continue;
            }
            // Its value: the first text to its right on its row.
            let (value, v) = shapes
                .iter()
                .filter(|(_, r)| r.left() > at.left() + 1.0 && (r.top() - at.top()).abs() < 6.0)
                .min_by(|a, b| a.1.left().total_cmp(&b.1.left()))
                .unwrap_or_else(|| panic!("{locale:?}: no value right of {label:?}"));
            assert!(
                at.right() + 8.0 <= v.left(),
                "{locale:?}: {label:?} ends at {} and its value {value:?} starts at {}",
                at.right(),
                v.left()
            );
            value_x.push(v.left());
        }
        assert!(
            value_x.iter().all(|x| (x - value_x[0]).abs() < 0.5),
            "{locale:?}: the values start in one column: {value_x:?}"
        );
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// Round 37 (finish, ADR 0103 §30): the category tabs keep one family of sounds, each
/// sound's row has its waveform and length, and the preview strip's level is the
/// audition's. Through the browser as the app draws it.
#[test]
fn the_category_tabs_keep_a_family_and_a_sound_shows_its_wave_length_and_level() {
    use cantus_ui::views::samples_thumbs;
    let dir = tempfile::tempdir().unwrap();
    let content = dir.path().join("Content");
    std::fs::create_dir_all(&content).unwrap();
    let user = dir.path().join("Sounds");
    wav(&user.join("Kick Deep.wav"), 60.0);
    wav(&user.join("Pad Am.wav"), 220.0);
    wav(&user.join("Drum Loop 124 BPM.wav"), 100.0);
    let f = Fixture {
        _dir: dir,
        content,
        user,
    };
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    let files = |a: &CantusApp| {
        row_names(a)
            .into_iter()
            .filter(|n| n.ends_with(".wav"))
            .collect::<Vec<_>>()
    };
    assert_eq!(files(&a).len(), 3, "every sound under All");
    let keys = a.samples.geometry.as_ref().unwrap().tab_keys.clone();
    assert_eq!(keys.len(), samples_thumbs::FAMILIES.len());
    let tab = |i: usize| keys[i].center();
    click(&ctx, &mut a, tab(1));
    assert_eq!(
        files(&a),
        ["Drum Loop 124 BPM.wav", "Kick Deep.wav"],
        "Drums"
    );
    click(&ctx, &mut a, tab(2));
    assert_eq!(files(&a), ["Drum Loop 124 BPM.wav"], "Loops");
    click(&ctx, &mut a, tab(3));
    assert_eq!(files(&a), ["Pad Am.wav"], "Melodic: its key");
    click(&ctx, &mut a, tab(0));
    assert_eq!(files(&a).len(), 3, "All again");

    // The rows' thumbnails are read off the interface thread: a tenth of a second each.
    let pad = f.user.join("Pad Am.wav");
    let mut th = None;
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        th = samples_thumbs::thumb(&pad);
        if th.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let th = th.expect("the row's thumbnail");
    assert!((th.seconds - 0.1).abs() < 1e-3, "{}", th.seconds);
    assert!(th.peaks.iter().all(|p| *p > 0.2), "{:?}", th.peaks);

    // A sound chosen shows the preview strip; its level is set by a click along it.
    let at = row(&a, &pad).center();
    click(&ctx, &mut a, at);
    let g = a.samples.geometry.as_ref().unwrap();
    assert!(g.preview_key.is_some(), "the preview strip's play key");
    let level = g.preview_level.expect("the preview's level");
    click(
        &ctx,
        &mut a,
        pos2(level.left() + level.width() * 0.25, level.center().y),
    );
    let v = samples_thumbs::preview_volume();
    samples_thumbs::set_preview_volume(1.0);
    assert!((v - 0.25).abs() < 0.03, "{v}");
}

/// The browser drawn `width` points wide: the texts it paints, and where.
fn texts_at(ctx: &egui::Context, a: &mut CantusApp, width: f32) -> Vec<(String, Rect)> {
    let mut last = Vec::new();
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            a.poll_samples(&ctx);
            let left = Rect::from_min_size(Pos2::ZERO, vec2(width, SIZE.y));
            let mut l = ui.new_child(egui::UiBuilder::new().max_rect(left));
            samples_browser::show(a, &mut l);
        });
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        last.clear();
        for s in &out.shapes {
            walk(&s.shape, &mut last);
        }
    }
    last
}

/// Round 37 (finish, judge 7): at every width down to the narrowest a browser is used at,
/// in both languages, every category tab's word is drawn whole inside its tab and inside
/// the panel, and every sound's length is drawn whole inside the panel — a name may be
/// cut, a tab or a length never.
#[test]
fn no_tab_and_no_length_is_cut_at_any_width() {
    use cantus_ui::i18n::{set_thread_locale, t, Locale};
    use cantus_ui::views::samples_thumbs;
    let dir = tempfile::tempdir().unwrap();
    let content = dir.path().join("Content");
    std::fs::create_dir_all(&content).unwrap();
    let user = dir.path().join("Sounds");
    let names = [
        "Kick Deep",
        "Pad Swell F#m",
        "Drum Loop 124 BPM",
        "A long name of a sound from a pack",
    ];
    for n in names {
        wav(&user.join(format!("{n}.wav")), 90.0);
    }
    let f = Fixture {
        _dir: dir,
        content,
        user,
    };
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    // The thumbnails read (their lengths are the row's details).
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if names
            .iter()
            .all(|n| samples_thumbs::thumb(&f.user.join(format!("{n}.wav"))).is_some())
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    for locale in [Locale::En, Locale::Es] {
        set_thread_locale(locale);
        for width in [180.0f32, 220.0, 260.0, 300.0, 365.0, 440.0] {
            let texts = texts_at(&ctx, &mut a, width);
            let g = a.samples.geometry.as_ref().unwrap();
            for (i, key) in samples_thumbs::FAMILIES.iter().enumerate() {
                let word = t(key);
                let tab = g.tab_keys[i];
                assert!(tab.right() <= width + 0.5, "{word} at {width}: {tab:?}");
                let drawn = texts
                    .iter()
                    .find(|(s, r)| *s == word && tab.expand(1.0).contains_rect(*r));
                assert!(
                    drawn.is_some(),
                    "{locale:?} {width}: the tab {word:?} whole in {tab:?}"
                );
            }
            for n in names {
                let th = samples_thumbs::thumb(&f.user.join(format!("{n}.wav"))).unwrap();
                let len = format!("{:.1} s", th.seconds);
                let row = g.row_of(&f.user.join(format!("{n}.wav"))).unwrap().rect;
                let drawn = texts.iter().find(|(s, r)| {
                    s.ends_with(&len) && r.center().y > row.top() && r.center().y < row.bottom()
                });
                let (s, r) = drawn.unwrap_or_else(|| panic!("{width}: {n}'s length {len}"));
                assert!(
                    r.right() <= width + 0.5,
                    "{width}: {s:?} inside the panel: {r:?}"
                );
                assert!(!s.contains('…'), "{width}: {s:?} whole");
                if s.contains("BPM") {
                    assert!(s.contains("124 BPM"), "{width}: the tempo whole: {s:?}");
                }
            }
        }
    }
    set_thread_locale(Locale::En);
}

/// Round 37 (finish, ADR 0103 §47): a sound chosen shows its card under the list — its
/// name, its format and length, its tags as chips — and a click on its waveform plays it.
#[test]
fn a_chosen_sound_shows_its_card_and_its_waveform_plays_it() {
    use cantus_ui::views::samples_thumbs;
    let dir = tempfile::tempdir().unwrap();
    let content = dir.path().join("Content");
    std::fs::create_dir_all(&content).unwrap();
    let user = dir.path().join("Sounds");
    wav(&user.join("Pad Swell F#m.wav"), 220.0);
    let f = Fixture {
        _dir: dir,
        content,
        user,
    };
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    let pad = f.user.join("Pad Swell F#m.wav");
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if samples_thumbs::thumb(&pad).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        a.samples.geometry.as_ref().unwrap().detail.is_none(),
        "no card unchosen"
    );
    let at = row(&a, &pad).center();
    click(&ctx, &mut a, at);
    a.stop_audition();
    let texts = texts_at(&ctx, &mut a, 300.0);
    let g = a.samples.geometry.as_ref().unwrap();
    let (card, wave) = g.detail.expect("the chosen sound's card");
    let inside = |s: &str| texts.iter().any(|(t, r)| t == s && card.contains_rect(*r));
    assert!(inside("Pad Swell F#m"), "its name: {texts:?}");
    // r51:w-editors — the board «Formas de onda»: under its name the sound's own line (its
    // key in words, its length, its rate; where it lives is on the hint), and on the keys'
    // line «Follows the tempo».
    assert!(
        inside("F\u{266f} minor \u{b7} 0.1 s \u{b7} 44.1 kHz"),
        "its line: {texts:?}"
    );
    assert!(inside("Follows the tempo"), "its keys: {texts:?}");
    assert!(
        inside("F\u{266f}m") && inside("Melodic"),
        "its tags as chips: {texts:?}"
    );
    let list_bottom = g
        .rows
        .iter()
        .map(|r| r.rect.bottom())
        .fold(0.0f32, f32::max);
    assert!(list_bottom <= card.top(), "the list stays above the card");
    click(&ctx, &mut a, wave.center());
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if a.samples.preview.playing.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        a.samples.preview.is_playing(&pad),
        "a click on the waveform plays it"
    );
}

/// Round 37 (finish, twelfth delivery; ADR 0103 §52): the sound rows are a table — every
/// row's length ends at one x, every tempo at one x, whatever the row's name, key or
/// tempo; a name shows without the tempo its column shows.
#[test]
fn the_sound_rows_are_a_table_and_a_name_drops_its_tempo() {
    use cantus_ui::views::samples_browser::shown_name;
    use cantus_ui::views::samples_thumbs;
    assert_eq!(
        shown_name("Gravis - Acid 303 - 120 BPM"),
        "Gravis - Acid 303"
    );
    assert_eq!(shown_name("loop_90bpm"), "loop");
    assert_eq!(shown_name("Kick Deep"), "Kick Deep");
    let dir = tempfile::tempdir().unwrap();
    let content = dir.path().join("Content");
    std::fs::create_dir_all(&content).unwrap();
    let user = dir.path().join("Sounds");
    let names = [
        "Gravis - Acid 303 - 120 BPM",
        "Kick Deep",
        "Pad Swell F#m",
        "Unda - Sub Drop - 96 BPM",
    ];
    for n in names {
        wav(&user.join(format!("{n}.wav")), 90.0);
    }
    let f = Fixture {
        _dir: dir,
        content,
        user,
    };
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if names
            .iter()
            .all(|n| samples_thumbs::thumb(&f.user.join(format!("{n}.wav"))).is_some())
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let texts = texts_at(&ctx, &mut a, 365.0);
    let right_of = |pred: &dyn Fn(&str) -> bool| -> Vec<f32> {
        texts
            .iter()
            .filter(|(t, r)| pred(t) && r.top() > 100.0)
            .map(|(_, r)| r.right())
            .collect()
    };
    let lens = right_of(&|t| t.ends_with(" s") && t.len() < 8);
    assert_eq!(lens.len(), names.len(), "{texts:?}");
    assert!(
        lens.iter().all(|x| (x - lens[0]).abs() < 1.0),
        "lengths at one x: {lens:?}"
    );
    let bpms = right_of(&|t| t.ends_with(" BPM"));
    assert_eq!(bpms.len(), 2, "{texts:?}");
    assert!((bpms[0] - bpms[1]).abs() < 1.0, "tempos at one x: {bpms:?}");
    assert!(
        texts.iter().any(|(t, _)| t.starts_with("Gravis - Acid"))
            && !texts.iter().any(|(t, _)| t.contains("303 - 120")),
        "the name without its tempo: {texts:?}"
    );
}

/// Round 39 (r39:lo-rest; amends round 37's ADR 0103 §58, a sound in a pack drew its pack's
/// cover): one mark a row type.
#[test]
fn every_row_type_has_one_mark() {
    // r39:lo-rest — a sound shows its waveform, or the audio glyph while it is read; never
    // its pack's cover (that is the pack's own row's). Folders show the folder glyph.
    use cantus_ui::views::samples_browser::{row_mark, RowKindMark as K, RowMark as M};
    assert_eq!(row_mark(K::Pack, false), M::Cover);
    assert_eq!(row_mark(K::Pack, true), M::Cover);
    assert_eq!(row_mark(K::Folder, false), M::Folder);
    assert_eq!(row_mark(K::Sound, true), M::Waveform);
    assert_eq!(row_mark(K::Sound, false), M::AudioGlyph);
}

/// Search until the hits are listed.
fn searched(ctx: &egui::Context, a: &mut CantusApp, query: &str) {
    a.samples.query = query.into();
    for _ in 0..400 {
        frame(ctx, a, vec![]);
        if !a.samples.indexing() && !a.samples.geometry.as_ref().unwrap().rows.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Round 39 (r39:lo-rest; des-views, *Search*): the hits are grouped by the pack or folder
/// they are in, each group titled with its count, five shown until "Show the other …";
/// a hit says where it lives under its name; a group's title keeps the search to it, which
/// a chip says, and the chip's click lets go.
#[test]
fn a_search_is_grouped_and_a_groups_chip_keeps_it_to_one_place() {
    let f = fixture();
    for i in 3..=8 {
        wav(&f.user.join(format!("Kick {i}.wav")), 50.0 + i as f32);
    }
    let mut a = browser_app(&f, empty_manifest());
    let ctx = ctx();
    frame(&ctx, &mut a, vec![]);
    searched(&ctx, &mut a, "kick");
    let texts = texts_at(&ctx, &mut a, 300.0);
    let has = |t: &[(String, Rect)], s: &str| t.iter().any(|(x, _)| x == s);
    assert!(
        has(&texts, "Test Kit") && has(&texts, "My Sounds"),
        "{texts:?}"
    );
    assert!(
        has(&texts, "2") && has(&texts, "7"),
        "each group's count: {texts:?}"
    );
    // My Sounds holds seven kicks: five, then the link.
    let mine = |a: &CantusApp| {
        a.samples
            .geometry
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .filter(|r| r.path.starts_with(&f.user))
            .count()
    };
    assert_eq!(mine(&a), 5, "five until asked");
    let (_, more) = texts
        .iter()
        .find(|(t, _)| t == "Show the other 2 sounds")
        .expect("the link")
        .clone();
    click(&ctx, &mut a, more.center());
    assert_eq!(mine(&a), 7, "the group whole");
    // A hit is 36 high and says where it lives under its name.
    let k1 = row(&a, &f.content.join("test-kit/Kicks/Kick 1.wav"));
    assert!((k1.height() - 36.0).abs() < 0.5, "{k1:?}");
    let texts = texts_at(&ctx, &mut a, 300.0);
    assert!(
        texts.iter().any(|(t, r)| t == "Kicks"
            && k1.contains_rect(r.shrink(0.5))
            && r.top() > k1.center().y - 2.0),
        "its place under its name: {texts:?}"
    );
    // The group's title keeps the search to it.
    let (_, title) = texts.iter().find(|(t, _)| t == "Test Kit").unwrap().clone();
    click(&ctx, &mut a, title.center());
    assert_eq!(
        a.samples.scope.as_deref(),
        Some(f.content.join("test-kit").as_path())
    );
    let mut hits = row_names(&a);
    hits.sort();
    assert_eq!(hits, ["Kick 1.wav", "Kick 2.wav"], "the pack's alone");
    let texts = texts_at(&ctx, &mut a, 300.0);
    let chip = texts
        .iter()
        .filter(|(t, _)| t == "Test Kit")
        .map(|(_, r)| *r)
        .min_by(|x, y| x.top().total_cmp(&y.top()))
        .expect("the chip");
    click(&ctx, &mut a, chip.center());
    assert!(a.samples.scope.is_none(), "the chip lets go");
    assert_eq!(mine(&a), 7, "every place again");
}

/// Round 39 (r39:lo-rest; des-views, *Preview*): the chosen sound's preview is a 38-high
/// well with its waveform, its name and where it lives; its star keeps it under
/// *Favourites*, first in the browser, kept in the settings.
#[test]
fn the_preview_s_star_lists_a_sound_under_favourites() {
    use cantus_ui::views::samples_thumbs;
    let f = fixture();
    let mut a = browser_app(&f, empty_manifest());
    a.samples.open.insert(f.user.clone());
    let ctx = ctx();
    let kick = f.user.join("My kick.wav");
    for _ in 0..400 {
        frame(&ctx, &mut a, vec![]);
        if samples_thumbs::thumb(&kick).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let at = row(&a, &kick).center();
    click(&ctx, &mut a, at);
    a.stop_audition();
    let texts = texts_at(&ctx, &mut a, 300.0);
    let (card, wave) = a
        .samples
        .geometry
        .as_ref()
        .unwrap()
        .detail
        .expect("the card");
    // r51:w-editors — the board's 32 (round 39: 38).
    assert!(
        (wave.height() - 32.0).abs() < 0.5,
        "the well is 32 high: {wave:?}"
    );
    let inside = |s: &str| texts.iter().any(|(t, r)| t == s && card.contains_rect(*r));
    // r51:w-editors — its name; where it lives is on the hint now (the board's line says
    // what the sound is).
    assert!(inside("My kick"), "{texts:?}");
    // Its keys are inside the card: play, loop beside it, the level.
    let g = a.samples.geometry.as_ref().unwrap();
    let key = g.preview_key.expect("the play key");
    let level = g.preview_level.expect("the level");
    assert!(
        card.contains_rect(key) && card.contains_rect(level),
        "{key:?} {level:?} in {card:?}"
    );
    assert!(key.top() > wave.bottom(), "under the well");
    let lp = key.translate(vec2(key.width() + 4.0, 0.0));
    click(&ctx, &mut a, lp.center());
    assert!(a.samples.preview.looping, "the loop key");
    click(&ctx, &mut a, lp.center());
    assert!(!a.samples.preview.looping);
    // The star at the card's top right.
    let star = pos2(card.right() - 18.0, card.top() + 15.0);
    click(&ctx, &mut a, star);
    assert!(a.is_sample_favourite(&kick), "starred");
    let saved = cantus_ui::settings::Settings::load(&a.settings_path);
    assert_eq!(
        saved.sample_favourites,
        std::slice::from_ref(&kick),
        "kept in the settings"
    );
    frame(&ctx, &mut a, vec![]);
    let first = a.samples.geometry.as_ref().unwrap().rows.first().cloned();
    assert_eq!(first.map(|r| r.path), Some(kick.clone()), "listed first");
    let texts = texts_at(&ctx, &mut a, 300.0);
    assert!(texts.iter().any(|(t, _)| t == "Favourites"), "{texts:?}");
    click(&ctx, &mut a, star);
    assert!(!a.is_sample_favourite(&kick), "and the star taken away");
}

/// Round 39 (r39:lo-rest; des-views, *Packs*): the Sound packs window shows each pack as a
/// 128-px cover with its state — installed, or "Get · size" — and a click on "Get" fetches
/// it, the cover then saying it is installed.
#[test]
fn the_packs_page_shows_covers_and_get_fetches_a_pack() {
    let f = fixture();
    let src = f.content.join("test-kit/Kicks/Kick 1.wav");
    let licence = f.content.join("test-kit/LICENSE");
    let entry = |p: &Path, to: &str| {
        let b = std::fs::read(p).unwrap();
        FileEntry {
            url: cantus_content::fetch::file_url(p),
            to: to.into(),
            size: b.len() as u64,
            sha256: cantus_content::fetch::sha256_file(p).unwrap(),
        }
    };
    let pack = Pack {
        id: "more-kicks".into(),
        version: 1,
        name: Text {
            en: "More Kicks".into(),
            es: "Más bombos".into(),
        },
        description: Text {
            en: "d".into(),
            es: "d".into(),
        },
        category: Category::Drums,
        recommended: false,
        licence: "CC0-1.0".into(),
        licence_url: "https://creativecommons.org/publicdomain/zero/1.0/legalcode".into(),
        licence_file: "LICENSE".into(),
        credits: vec![],
        checked: "2026-11-10".into(),
        installed_size: 10_000,
        source: Source::Files(vec![
            entry(&src, "Kicks/Kick.wav"),
            entry(&licence, "LICENSE"),
        ]),
        attribution: None,
        instruments: vec![],
        build: None,
        mode: Default::default(), // r40:p3
        author_page: None,
        piano: None,
        strings: None, // r42:strings-rec
    };
    let mut a = browser_app(
        &f,
        Manifest {
            format: 1,
            updated: "2026-11-10".into(),
            packs: vec![pack],
        },
    );
    a.samples.window.open = true;
    let ctx = ctx();
    let text = paint(&ctx, SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert!(text.contains("Get · 1 MB"), "{text}");
    // The page's head and foot (des-views): the counts, the filters, the order, where
    // CC BY packs credit their authors and where packs are kept.
    for w in [
        "1 free packs · 0 installed",
        "All",
        "Installed",
        "Drums",
        "Sort",
        "Category",
        "Where packs are kept ›",
        "CC BY packs show their authors",
    ] {
        assert!(text.contains(w), "{w:?} in {text}");
    }
    // While it is fetched (the window's test hook): the bar's words and Cancel.
    a.samples.window.shown_busy = Some((
        "more-kicks".into(),
        cantus_content::Phase::Downloading {
            done: 47,
            total: 100,
        },
    ));
    let busy = paint(&support::ctx(), SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert!(
        busy.contains("42 % of 1 MB") && busy.contains("Cancel"),
        "{busy}"
    );
    a.samples.window.shown_busy = None;
    let (_, cover, state) = a
        .samples
        .window
        .covers
        .iter()
        .find(|(id, _, _)| id == "more-kicks")
        .cloned()
        .expect("its cover");
    assert!((cover.width() - 128.0).abs() < 0.5 && (cover.height() - 128.0).abs() < 0.5);
    let window = |a: &mut CantusApp, events: Vec<Event>| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            a.poll_samples(&ctx);
            cantus_ui::views::samples_content::window(a, &ctx);
        })
        .textures_delta
        .clear();
    };
    let at = state.center();
    window(&mut a, vec![Event::PointerMoved(at)]);
    window(&mut a, vec![Event::PointerMoved(at), press(at, true)]);
    window(&mut a, vec![Event::PointerMoved(at), press(at, false)]);
    for _ in 0..400 {
        window(&mut a, vec![]);
        if a.samples.content().is_installed("more-kicks") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        a.samples.content().is_installed("more-kicks"),
        "Get fetched it"
    );
    // A context of its own: a painted pass starts its clock at 0.
    let text = paint(&support::ctx(), SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert!(
        text.contains("Installed") && text.contains("Open"),
        "{text}"
    );
    // Kept to what is installed, it is there; to nothing else, it is not.
    a.samples.window.filter = cantus_ui::views::samples_content::PackFilter::Installed;
    let _ = paint(&support::ctx(), SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert_eq!(a.samples.window.covers.len(), 1);
    a.samples.window.filter =
        cantus_ui::views::samples_content::PackFilter::Category(Category::Instruments);
    let _ = paint(&support::ctx(), SIZE, 3, |ui| {
        let ctx = ui.ctx().clone();
        cantus_ui::views::samples_content::window(&mut a, &ctx);
    });
    assert!(a.samples.window.covers.is_empty(), "no instruments");
}
