//! **Baking a piece, from the click to the sound** (round 43, BACKLOG §4c.3): the app that
//! `CantusApp::assemble` builds, its Tympanum editor open on the Kit view, the row of chips
//! under the lit kit — and a click on *Kick* that reaches the engine's own bake.
//!
//! Round 36's lesson is the reason this exists: an external instrument had dozens of green
//! tests and never sounded in the app. So this test clicks what a person clicks, reads what
//! the project then holds, and hands that project to the engine's **real** `prepare` — the
//! same call `inst::units_for` makes — and waits for the bake to appear.
//!
//! It also holds the row to the list's rules at both ends of the scale, in English and in
//! Spanish: every word painted whole, nothing cut, nothing over anything else.

mod inst_scale;
mod paths_rig;

use cantus_core::inst::tympanum::bake::{baked, When, BAKE_KEY, WHEN_KEY};
use cantus_core::inst::tympanum::KIT_KEY;
use cantus_core::{InstrumentKind, InstrumentSpec, NativeSpec, Project, Snapshot, TrackId};
use cantus_ui::i18n::{self, t};
use cantus_ui::views::inst::{self, View};
use egui::Vec2;
use inst_scale::{host, turn, Host, Word};
use paths_rig::*;

/// A song with one Tympanum on the studio kit under model 3 — the struck pieces, which are
/// the ones that can be baked at all.
fn song() -> (Project, TrackId) {
    let mut p = cantus_ui::welcome_project();
    let mut t = p.make_track("Drums");
    let strip = p.make_strip("Drums");
    t.strip = Some(strip.id);
    p.strips.push(strip);
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    s.set("model", 3.0);
    t.instrument = InstrumentSpec::Native(s);
    let id = t.id;
    p.tracks.push(t);
    (p, id)
}

/// The studio kit's kick piece.
fn kick_piece() -> u16 {
    let m = cantus_engine::inst::tympanum::cache::warm_modelled("studio").expect("the studio kit");
    m.pads
        .iter()
        .find(|(_, _, s)| s.model == 5 && s.measured & !cantus_dsp::pulsus::MEASURED_FOOT == 4)
        .map(|(_, piece, _)| *piece)
        .expect("the kick stands in table 4")
}

fn size() -> Vec2 {
    inst::size_for(inst::tympanum::KIT_MIN)
}

/// Host the open editor and give the words it painted, and every word it had to cut — said
/// in full, so a failure names what did not fit instead of counting it.
fn painted(r: &mut Rig, h: &mut Host, scale: f32, shot: &str) -> (Vec<Word>, Vec<String>) {
    let (words, cuts, _) = host(r, h, size() * scale, true, shot);
    let cut = cuts
        .iter()
        .map(|c| {
            format!(
                "{:?} shown as {:?} ({}) in {:.0}x{:.0}",
                c.full,
                c.shown,
                c.how,
                c.rect.width(),
                c.rect.height()
            )
        })
        .collect();
    (words, cut)
}

fn word_of<'a>(words: &'a [Word], s: &str) -> Option<&'a Word> {
    words.iter().find(|w| w.text.trim() == s)
}

/// **The one that matters.** A click on the kick's chip bakes the kick: the project says so,
/// one undo step holds it, and the engine's own `prepare` — the call the real snapshot path
/// makes — turns that into a bake of the physics, which then exists.
#[test]
fn clicking_a_piece_bakes_it_and_the_engine_makes_it() {
    let _turn = turn();
    let piece = kick_piece();
    let (p, track) = song();
    let mut r = Rig::new(p);
    r.idle(4);
    r.app.open_inst_editor(track);
    r.app.inst.view = View::Play;
    let mut h = Host::new();
    let (words, cuts) = painted(&mut r, &mut h, 1.0, "bake-row");
    assert!(cuts.is_empty(), "words cut in the kit view: {cuts:#?}");
    // The row is there: its title, the kick's chip, and the switch at its default.
    let kick = t("tympanum.piece.kick");
    assert!(
        word_of(&words, &t("tympanum.bake")).is_some(),
        "the baked-pieces row is not drawn at all"
    );
    let chip = word_of(&words, &kick)
        .map(|w| w.rect)
        .unwrap_or_else(|| panic!("no chip for {kick}; painted: {:?}", texts(&words)));
    assert!(
        word_of(&words, &t("tympanum.bake.when.live")).is_some(),
        "the switch does not say what happens on an edit"
    );
    // Nothing is baked before the click.
    assert!(baked(spec_of(&r, track)).is_empty());

    h.click(&mut r, size(), chip.center());
    let now = baked(spec_of(&r, track));
    assert_eq!(now, vec![piece], "the click did not bake the kick");

    // One undo step, and its exact inverse.
    r.key(egui::Key::Z, CTRL);
    r.idle(2);
    assert!(
        baked(spec_of(&r, track)).is_empty(),
        "undo did not take the bake back"
    );
    r.key(egui::Key::Z, ctrl_shift());
    r.idle(2);
    assert_eq!(baked(spec_of(&r, track)), vec![piece], "redo lost it");

    // ...and the engine really makes it: its own `prepare`, then the bake exists and holds
    // something. (`settle` is what the renders and the freezes call.)
    let before = cantus_engine::inst::tympanum_bake::held();
    let snap = Snapshot::compile(r.app.project(), 1);
    cantus_engine::inst::tympanum_bake::prepare(&snap, 48_000.0);
    cantus_engine::inst::tympanum_bake::settle(180_000);
    let (held, bytes) = cantus_engine::inst::tympanum_bake::held();
    assert!(
        held > before.0 && bytes > 1_000_000,
        "the engine baked nothing from the click: {held} bakes, {bytes} bytes"
    );
}

/// The row reads whole at both ends of the scale and in both languages: the list's own rule,
/// since the chips are the narrowest words it draws (the kits list is 222 points across).
#[test]
fn the_row_reads_whole_at_every_scale_in_both_languages() {
    let _turn = turn();
    let (p, track) = song();
    let mut r = Rig::new(p);
    r.idle(4);
    r.app.open_inst_editor(track);
    r.app.inst.view = View::Play;
    let mut h = Host::new();
    for lang in [i18n::Locale::En, i18n::Locale::Es] {
        i18n::set_thread_locale(lang);
        for k in [1.0f32, 1.5, 2.0] {
            let (words, cuts) = painted(&mut r, &mut h, k, &format!("bake-{}-{k}", lang.code()));
            assert!(cuts.is_empty(), "{lang:?} at {k}: {cuts:#?}");
            for key in [
                "tympanum.bake",
                "tympanum.piece.kick",
                "tympanum.bake.when.live",
            ] {
                let want = t(key);
                assert!(
                    word_of(&words, &want).is_some(),
                    "{lang:?} at {k}: {want:?} ({key}) is not painted; got {:?}",
                    texts(&words)
                );
            }
        }
    }
    i18n::set_thread_locale(i18n::Locale::En);
}

/// The switch is a command of its own, undoable, and the default holds no key at all — so a
/// song that never chose a policy says nothing about one.
#[test]
fn the_switch_is_one_command_and_the_default_stores_nothing() {
    let _turn = turn();
    let (p, track) = song();
    let mut r = Rig::new(p);
    r.idle(4);
    r.app.open_inst_editor(track);
    r.app.inst.view = View::Play;
    let mut h = Host::new();
    let (words, _) = painted(&mut r, &mut h, 1.0, "bake-switch");
    assert_eq!(When::of(spec_of(&r, track)), When::Live);
    assert!(
        spec_of(&r, track).text(WHEN_KEY).is_none(),
        "the default is stored"
    );
    let keep = word_of(&words, &t("tympanum.bake.when.keep"))
        .map(|w| w.rect)
        .expect("the switch's third choice");
    h.click(&mut r, size(), keep.center());
    assert_eq!(
        When::of(spec_of(&r, track)),
        When::Keep,
        "the switch did not take"
    );
    r.key(egui::Key::Z, CTRL);
    r.idle(2);
    assert_eq!(
        When::of(spec_of(&r, track)),
        When::Live,
        "undo did not hold"
    );
    assert!(spec_of(&r, track).text(WHEN_KEY).is_none());
    // And the pieces' key is untouched by it.
    assert!(spec_of(&r, track).text(BAKE_KEY).is_none());
}

fn texts(words: &[Word]) -> Vec<&str> {
    words.iter().map(|w| w.text.trim()).collect()
}

fn spec_of(r: &Rig, track: TrackId) -> &NativeSpec {
    r.app
        .project()
        .track(track)
        .and_then(|t| t.instrument.native())
        .expect("the Tympanum")
}
