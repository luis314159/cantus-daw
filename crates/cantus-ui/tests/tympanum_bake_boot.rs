//! Tympanum's bakes on the boot path (round 43, ADR 0169 amended, BACKLOG §4c.3 item 1):
//! the folder they are kept in between sessions is set in `CantusApp::assemble` — the desktop
//! app goes `run` → `boot::Boot` → `assemble` and never `CantusApp::new`, so a cache wired
//! anywhere else would never exist for a user.
//!
//! Its own test binary, as `warp_boot` and `pitch_boot` are: it points `CANTUS_DATA_DIR` at a
//! temporary folder, and nothing else in the process reads it meanwhile.

use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::CantusApp;

#[test]
fn the_boot_path_keeps_the_baked_pieces_in_the_data_folder() {
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    let files = Files::read(data.path(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let _app = CantusApp::assemble(
        &ctx,
        files,
        None,
        EngineHandle::dummy(),
        None,
        None,
        None,
        false,
    );
    let want = data.path().join("cache").join("tympanum");
    assert_eq!(
        cantus_engine::inst::tympanum_bake::cache_dir(),
        Some(want.clone()),
        "the boot path did not give the bakes a folder"
    );
    // And it is there to be written into: a cache folder that does not exist is a cache that
    // silently never holds anything.
    assert!(want.is_dir(), "the folder was not made");
}
