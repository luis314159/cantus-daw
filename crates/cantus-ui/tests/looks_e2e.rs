//! Round 45, `looks` (ADR 0177): the looks from the FL study, each a setting with the
//! original kept, reached the way a user reaches them, through `CantusApp::assemble` on the
//! demo song the program opens with:
//! - every round-45 look is chosen by a click on its preview's name in Settings ▸ Appearance
//!   and found again after a restart;
//! - the insert row's mix knob, dragged once in the inspector, sets the slot's mix and is one
//!   undo step;
//! - *Sidechain the selected strips to this one* and *This strip to the selected ones*, from
//!   the strip's menu, key what they say in one undo step each, undone exactly;
//! - a strip shows the icon of the track routed to it (its type's when none was chosen).
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::{CentralView, Files};
use cantus_ui::views::owner_look_more::{
    CulmenKnobs, InsertMix, NitorKnob, PickerCards, StripHead, StripIcons, TitleBar,
};
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};
use std::path::Path;

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    proc: Processor,
    t: f64,
    pointer: Option<Pos2>,
    size: egui::Vec2,
}

fn data() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    d
}

/// One test at a time: the data folder, the locale and the installed theme are the
/// process's.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn boot(dir: &Path) -> Rig {
    std::env::set_var("CANTUS_DATA_DIR", dir);
    let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(
        &ctx,
        files,
        Some(cantus_ui::demos::startup_project()),
        engine,
        None,
        None,
        None,
        false,
    );
    app.workflow.start.close();
    let mut r = Rig {
        app,
        ctx,
        proc,
        t: 0.0,
        pointer: None,
        size: vec2(1920.0, 1080.0),
    };
    r.frames(4);
    r
}

impl Rig {
    fn frame(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
        self.t += 1.0 / 60.0;
        let mut audio = vec![0f32; 800 * 2];
        self.proc.process(&mut audio, 2);
        let mut ev = Vec::new();
        if let Some(p) = self.pointer {
            ev.push(Event::PointerMoved(p));
        }
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events: ev,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        });
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()).intersect(clip),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut v = Vec::new();
        for c in &out.shapes {
            walk(&c.shape, c.clip_rect, &mut v);
        }
        v
    }

    fn frames(&mut self, n: usize) -> Vec<(String, Rect)> {
        let mut t = Vec::new();
        for _ in 0..n {
            t = self.frame(Vec::new());
        }
        t
    }

    fn press(&mut self, at: Pos2, button: egui::PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn click_with(&mut self, at: Pos2, button: egui::PointerButton) {
        self.pointer = Some(at);
        self.frame(Vec::new());
        self.press(at, button, true);
        self.press(at, button, false);
        self.frames(2);
    }

    /// Click the painted words `word` where they are seen (the topmost); a word scrolled out
    /// of the page is wheeled into view first (r47:inserts — up to 200 turns: with the look
    /// rows' tiles on as many lines as the page holds, the page is longer than 60 reached).
    fn click_word_with(&mut self, word: &str, button: egui::PointerButton) {
        let mut last: Option<Pos2> = None;
        for _ in 0..200 {
            let texts = self.frames(1);
            if let Some(at) = texts
                .iter()
                .rev()
                .find(|(t, r)| t == word && r.is_positive())
                .map(|(_, r)| r.center())
            {
                if last == Some(at) {
                    self.click_with(at, button);
                    return;
                }
                last = Some(at);
                continue;
            }
            assert!(
                texts.iter().any(|(t, _)| t == word),
                "{word:?} is not painted: {:?}",
                texts.iter().map(|t| &t.0).collect::<Vec<_>>()
            );
            self.pointer = Some(Pos2::new(self.size.x * 0.5, self.size.y * 0.5));
            self.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        panic!("{word:?} never came into view");
    }

    fn click_word(&mut self, word: &str) {
        self.click_word_with(word, egui::PointerButton::Primary);
    }

    /// Settings ▸ Appearance open, the preview named `word` clicked, Settings closed.
    fn choose(&mut self, word: &str) {
        open(&mut self.app, SettingsPage::Appearance);
        self.frames(30);
        let was = self.app.settings.look.clone();
        let mut changed = false;
        for _ in 0..8 {
            self.click_word(word);
            self.frames(3);
            if self.app.settings.look != was {
                changed = true;
                break;
            }
        }
        assert!(changed, "choose({word:?}): eight clicks changed nothing");
        self.app.show_settings = false;
        self.frames(3);
    }
}

#[test]
fn every_round_45_look_is_chosen_by_its_preview_and_kept_across_a_restart() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    let m = r.app.settings.look.more;
    assert_eq!(m, Default::default(), "the owner's answers by default");
    for word in [
        "Number band",
        "Only a chosen icon",
        "Hidden",
        "Full",
        "A drawing per kind",
        "Original row",
        "Original dial",
    ] {
        r.choose(word);
    }
    let m = r.app.settings.look.more;
    assert_eq!(m.strip_head, StripHead::Band);
    assert_eq!(m.strip_icons, StripIcons::Chosen);
    assert_eq!(m.insert_mix, InsertMix::Hidden);
    assert_eq!(m.title_bar, TitleBar::Full);
    assert_eq!(m.picker_cards, PickerCards::Drawings);
    assert_eq!(m.culmen_knobs, CulmenKnobs::Original);
    assert_eq!(m.nitor_knob, NitorKnob::Original);
    // The painters read what was chosen.
    assert_eq!(cantus_ui::views::owner_look_more::now(), m);
    assert!(!cantus_ui::kit::shell::CALM_TITLE.load(std::sync::atomic::Ordering::Relaxed));
    drop(r);
    let r = boot(dir.path());
    assert_eq!(r.app.settings.look.more, m, "kept across a restart");
    // And back to the owner's picks.
    let mut r = r;
    r.choose("Equal weight");
    assert_eq!(r.app.settings.look.more.strip_head, StripHead::Equal);
}

/// The first strip of the demo with an insert, and that insert.
fn strip_with_insert(app: &CantusApp) -> (cantus_core::StripId, cantus_core::EffectId) {
    let p = app.project();
    p.strips
        .iter()
        .find_map(|s| s.effects.first().map(|e| (s.id, e.id)))
        .expect("the demo has an insert")
}

#[test]
fn the_mix_knob_dragged_once_sets_the_mix_and_is_one_undo_step() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    let (strip, effect) = strip_with_insert(&r.app);
    r.app.show_central(CentralView::Mixer);
    r.app.show_pane(Pane::Inspector);
    r.app.select_strip(strip);
    r.frames(6);
    let id = egui::Id::new(("insp-tile-mix", effect));
    let knob = cantus_ui::views::mixer::mixknob::drawn(id)
        .expect("the inspector's insert row has its knob");
    let mix = |app: &CantusApp| {
        app.project()
            .effects_of(strip)
            .and_then(|c| c.iter().find(|e| e.id == effect).map(|e| e.mix))
            .unwrap()
    };
    assert_eq!(mix(&r.app), 1.0);
    let undo_before = r.app.bus.history().len();
    // Down 64 points in eight moves: 1.0 − 64/160 = 0.6.
    let at = knob.center();
    r.pointer = Some(at);
    r.frame(Vec::new());
    r.press(at, egui::PointerButton::Primary, true);
    for i in 1..=8 {
        r.pointer = Some(at + vec2(0.0, 8.0 * i as f32));
        r.frame(Vec::new());
    }
    r.press(at + vec2(0.0, 64.0), egui::PointerButton::Primary, false);
    r.pointer = None;
    r.frames(3);
    let after = mix(&r.app);
    assert!(
        (after - 0.6).abs() < 0.03,
        "the mix after the drag: {after}"
    );
    assert_eq!(r.app.bus.history().len(), undo_before + 1, "one undo step");
    r.app.undo();
    r.frames(2);
    assert_eq!(mix(&r.app), 1.0, "undone exactly");
}

#[test]
fn the_strip_menu_keys_the_selection_both_ways_in_one_step_each() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    r.app.show_central(CentralView::Mixer);
    r.frames(4);
    let p = r.app.project().clone();
    let named: Vec<_> = p
        .strips
        .iter()
        .filter(|s| !s.name.is_empty())
        .map(|s| (s.id, s.name.clone()))
        .collect();
    assert!(named.len() >= 3, "the demo has named strips: {named:?}");
    let host = named[0].0;
    let (a, b) = (named[1].0, named[2].0);
    let keyed = |app: &CantusApp, from: cantus_core::StripId, to: cantus_core::StripId| {
        app.project()
            .effects_of(to)
            .is_some_and(|c| c.iter().any(|e| e.sidechain == Some(from)))
    };
    // A and B selected, the host's menu: *Sidechain the selected strips to this one*.
    r.app.select_strip(a);
    r.app.toggle_strip_selected(b);
    r.app.toggle_strip_selected(host);
    r.frames(3);
    let before = r.app.project().clone();
    let undo_before = r.app.bus.history().len();
    let head = cantus_ui::views::mixer::control_rect(
        &r.ctx,
        Some(host),
        cantus_ui::views::mixer::Control::Head,
    )
    .expect("the host's head is on the desk")
    .center();
    r.click_with(head, egui::PointerButton::Secondary);
    r.click_word("Sidechain the selected strips to this one");
    r.frames(2);
    assert!(
        keyed(&r.app, a, host) && keyed(&r.app, b, host),
        "both key the host"
    );
    assert_eq!(r.app.bus.history().len(), undo_before + 1, "one undo step");
    r.app.undo();
    r.frames(2);
    assert_eq!(r.app.project().strips, before.strips, "undone exactly");
    // The other way: the host keys A and B.
    let head = cantus_ui::views::mixer::control_rect(
        &r.ctx,
        Some(host),
        cantus_ui::views::mixer::Control::Head,
    )
    .expect("the host's head is on the desk")
    .center();
    r.click_with(head, egui::PointerButton::Secondary);
    r.click_word("This strip to the selected ones");
    r.frames(2);
    assert!(
        keyed(&r.app, host, a) && keyed(&r.app, host, b),
        "the host keys both"
    );
    assert_eq!(r.app.bus.history().len(), undo_before + 1, "one undo step");
    r.app.undo();
    r.frames(2);
    assert_eq!(r.app.project().strips, before.strips, "undone exactly");
}

#[test]
fn a_strip_shows_the_icon_of_the_track_routed_to_it() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    r.app.show_central(CentralView::Mixer);
    r.frames(4);
    let p = r.app.project().clone();
    // A track with no icon of the user's, on a strip of its own.
    let (strip, kind) = p
        .tracks
        .iter()
        .filter(|t| t.glyph.is_none())
        .find_map(|t| {
            let s = t.strip?;
            (p.tracks_on_strip(s).next().map(|f| f.id) == Some(t.id)).then_some((s, t.icon()))
        })
        .expect("the demo has a track with no chosen icon on its own strip");
    let want = match kind {
        cantus_core::TrackIcon::Drums => "kind:drums",
        cantus_core::TrackIcon::Keys => "kind:keys",
        cantus_core::TrackIcon::Strings => "kind:strings",
        cantus_core::TrackIcon::Vocal => "kind:vocal",
        cantus_core::TrackIcon::Synth => "kind:synth",
        cantus_core::TrackIcon::Fx => "kind:fx",
        cantus_core::TrackIcon::Dance => "kind:dance",
    };
    // *Auto*, the default since round 51 (ADR 0199), gives this short song wide strips, and a
    // wide head says the name alone (the owner's board 4, ADR 0184): the type's icon stands
    // over the name on Compact's.
    assert_eq!(r.app.mixer.head_icon(strip), None, "a wide head: its name");
    let keys = cantus_ui::views::mixer::title_rect(&r.ctx, "width").expect("the width keys");
    // Auto, Compact, Wide, Large: the second.
    let compact = Pos2::new(keys.left() + keys.width() * 0.375, keys.center().y);
    r.click_with(compact, egui::PointerButton::Primary);
    r.frames(20);
    let shown = r.app.mixer.head_icon(strip).map(|(_, id)| id);
    assert_eq!(
        shown,
        Some(want),
        "its type's icon, as the arrangement draws it"
    );
    // Only a chosen icon: none on that strip.
    r.choose("Only a chosen icon");
    r.app.show_central(CentralView::Mixer);
    r.frames(4);
    assert_eq!(r.app.mixer.head_icon(strip), None);
}

/// The mixer's knobs (`polish`'s settings, ADR 0175 §4) in Settings ▸ Appearance as
/// previews — Calma (round 48), and a finish with a line — the theme kind's default marked: a click on one sets
/// the dark themes' choice (the demo opens in a dark theme), kept across a restart.
#[test]
fn the_knobs_six_previews_choose_the_combination_for_this_kind_of_theme() {
    use cantus_ui::kit::knob_slate::{KnobChoice, KnobFinish, LightLine};
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    // A dark theme: the row sets the dark themes' combination.
    r.app.appearance.mode = cantus_ui::kit::appearance::Mode::Dark;
    r.app.apply_appearance();
    r.frames(3);
    assert!(cantus_ui::kit::tokens::current().dark);
    assert_eq!(r.app.settings.look.knobs(true), KnobChoice::DARK_DEFAULT);
    open(&mut r.app, SettingsPage::Appearance);
    r.frames(10);
    let glow_fine = format!(
        "{} \u{b7} {}",
        cantus_ui::i18n::t("owner_look.knob.glow"),
        cantus_ui::i18n::t("owner_look.line.fine2")
    );
    r.click_word(&glow_fine);
    r.frames(3);
    let chosen = KnobChoice {
        finish: KnobFinish::Glow,
        line: LightLine::Fine2,
    };
    assert_eq!(r.app.settings.look.knobs(true), chosen);
    assert_eq!(
        r.app.settings.look.knobs(false),
        KnobChoice::LIGHT_DEFAULT,
        "the light themes keep their own"
    );
    let texts = r.frames(1);
    assert!(
        texts
            .iter()
            .any(|(t, _)| t.eq_ignore_ascii_case(&cantus_ui::i18n::t("looks.default"))),
        "the default is marked"
    );
    r.app.show_settings = false;
    r.frames(2);
    drop(r);
    let r = boot(dir.path());
    assert_eq!(
        r.app.settings.look.knobs(true),
        chosen,
        "kept across a restart"
    );
}
