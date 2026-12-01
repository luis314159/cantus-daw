//! Round 43, `polish`: one source keying two inserts of a strip gave the inspector's two
//! *Receives* rows one id — egui painted "First use / Second use of widget ID" over them
//! (the audit's own Aequalis picture had it). A strip with Kick keying its compressor and
//! its EQ shows both rows, and nothing on the screen says an id was used twice.
//!
//! Through `CantusApp::assemble` (`paths_rig`).

mod paths_rig;

use cantus_core::{Command, EffectKind};
use egui::Vec2;
use paths_rig::*;

#[test]
fn two_keys_from_one_source_are_two_rows_and_no_id_is_used_twice() {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.idle(4);
    let p = r.app.project();
    let kick = p.tracks[1].strip.expect("Kick's strip");
    let host = p.tracks[0].strip.expect("the keyed strip");
    for (i, kind) in [EffectKind::Compressor, EffectKind::Eq]
        .into_iter()
        .enumerate()
    {
        let mut slot = r.app.new_insert(kind);
        slot.sidechain = Some(kick);
        assert!(
            r.app.exec(Command::InsertEffect {
                strip: host,
                index: i,
                slot: Box::new(slot),
            }),
            "{kind:?} keyed from Kick"
        );
    }
    r.app.end_gesture();
    r.app.select_strip(host);
    r.idle(6);
    let kick_name = r.app.project().tracks[1].name.clone();
    let words: Vec<&str> = r.texts.iter().map(|t| t.text.as_str()).collect();
    assert!(
        words.iter().filter(|w| **w == kick_name).count() >= 2,
        "both receives from {kick_name} are shown: {words:?}"
    );
    let clash: Vec<&&str> = words
        .iter()
        .filter(|w| w.contains("use of widget ID"))
        .collect();
    assert!(clash.is_empty(), "an id used twice: {clash:?}");
}
