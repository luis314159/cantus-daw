//! r51:theme — an insert's name on the docked desk, through `CantusApp::assemble`: whole on
//! the narrowest strip that says it (62 pt) and on the widest (168), folded to one line or
//! listed, in both languages, whatever the effect; and the whole chain in the tip.

mod paths_rig;

#[path = "../examples/shots_common/desk51.rs"]
mod desk51;

use cantus_core::{EffectKind, Project, StripId};
use cantus_ui::i18n::{set_thread_locale, t, Locale};
use cantus_ui::kit::text::probe;
use cantus_ui::views::mixer::width::Step;
use cantus_ui::views::mixer::{self, control_rect, Control};
use cantus_ui::views::workspace::Pane;
use egui::{pos2, vec2};
use paths_rig::*;

/// Every effect a strip takes (Fragor's five circuits stand on the board alone).
fn kinds() -> Vec<EffectKind> {
    use EffectKind::*;
    EffectKind::ALL
        .into_iter()
        .filter(|k| {
            !matches!(
                k,
                External | FragorOverdrive | FragorOpAmp | FragorSilicon | FragorFuzz | FragorMuff
            )
        })
        .collect()
}

/// The desk's song with `n` tracks, each with three inserts: the effects in turn from `from`,
/// those a key is usual on listening to the first strip.
fn song(n: usize, from: usize) -> Project {
    let kinds = kinds();
    let mut p = desk51::song(n);
    let first = p.strips[0].id;
    let ids: Vec<StripId> = p.tracks.iter().filter_map(|t| t.strip).collect();
    for (i, id) in ids.into_iter().enumerate() {
        let slots: Vec<_> = (0..3)
            .map(|k| {
                let kind = kinds[(from + i + k * 7) % kinds.len()];
                let mut slot = p.make_effect(kind);
                use EffectKind::{BusCompressor, Compressor, Ducker, Gate};
                if id != first && matches!(kind, Compressor | Gate | BusCompressor | Ducker) {
                    slot.sidechain = Some(first);
                }
                slot
            })
            .collect();
        p.strip_mut(id).expect("the strip").effects = slots;
    }
    p
}

#[test]
fn an_insert_s_name_is_whole_at_the_narrowest_and_the_widest() {
    let count = kinds().len();
    let mut cut = Vec::new();
    // What was read on the strips, by width and language.
    let mut read = std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    let mut lines = 0;
    for (n, step) in [(15, Step::Wide), (6, Step::BesideRoomy)] {
        for from in (0..count).step_by(n) {
            let mut r = Rig::new(song(n, from));
            r.pointer = pos2(900.0, 200.0);
            r.app.workspace.reveal(Pane::Mixer);
            for locale in [Locale::En, Locale::Es] {
                set_thread_locale(locale);
                // Low enough to fold the list, and tall enough to have it.
                for h in [860.0, 1080.0, 1500.0] {
                    r.size = vec2(1920.0, h);
                    r.idle(30);
                    assert_eq!(r.app.mixer.strip_step().0, step, "{n} tracks");
                    assert!(mixer::docked(&r.app), "docked under the arrangement");
                    probe::start();
                    r.idle(1);
                    let at = format!("{step:?} {locale:?} at {h}, from {from}");
                    for c in probe::take() {
                        cut.push(format!("{at}: {:?} as {:?}", c.full, c.shown));
                    }
                    lines += r
                        .texts
                        .iter()
                        .filter(|t| t.text.contains(" \u{b7} ") && t.rect.width() < 60.0)
                        .count();
                    let seen = read.entry(format!("{step:?} {locale:?}")).or_default();
                    seen.extend(r.texts.iter().map(|t| t.text.clone()));
                }
                if from == 0 {
                    r.shot(&format!("names-{step:?}-{locale:?}"));
                }
            }
            set_thread_locale(Locale::En);
        }
    }
    cut.sort();
    cut.dedup();
    assert!(cut.is_empty(), "{} cut:\n{}", cut.len(), cut.join("\n"));
    assert!(lines > 0, "the folded line was among them");
    for (at, seen) in &read {
        for name in ["EQ", "Vinculum"] {
            assert!(
                seen.iter().any(|s| s.contains(name)),
                "{at}: {name:?} read on a strip"
            );
        }
    }
}

#[test]
fn the_tip_says_the_whole_chain() {
    let n = 15;
    let mut p = song(n, 0);
    let id = p.tracks[1].strip.expect("a strip");
    let first = p.strips[0].id;
    let slots: Vec<_> = [
        EffectKind::BusCompressor,
        EffectKind::Reference,
        EffectKind::Stereo,
        EffectKind::Maximizer,
    ]
    .into_iter()
    .map(|k| p.make_effect(k))
    .collect();
    p.strip_mut(id).expect("the strip").effects = slots;
    p.strip_mut(id).expect("the strip").effects[0].sidechain = Some(first);
    let mut r = Rig::new(p);
    r.pointer = pos2(900.0, 200.0);
    r.app.workspace.reveal(Pane::Mixer);
    r.size = vec2(1920.0, 860.0);
    r.idle(30);
    assert_eq!(r.app.mixer.strip_step().0, Step::Wide);
    let row = control_rect(&r.ctx, Some(id), Control::Chain).expect("the inserts' row");
    r.hover(row.center());
    r.idle(2);
    let hint = cantus_ui::kit::hint::current(&r.ctx).expect("a tip");
    let key = r
        .app
        .project()
        .strip(first)
        .expect("the key's strip")
        .name
        .clone();
    let want = format!(
        "{} \u{2190} {key} \u{b7} {} \u{b7} {} \u{b7} {}",
        t("mixer.chain.vinculum"),
        t("mixer.chain.comparatio"),
        t("mixer.chain.stereo"),
        t("mixer.chain.maximizer"),
    );
    assert_eq!(hint.value, want);
}
