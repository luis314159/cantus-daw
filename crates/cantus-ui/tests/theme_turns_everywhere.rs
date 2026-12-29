//! r45:polish — every test binary that installs a theme takes turns (docs/RELEASING.md L5;
//! `tools/test/theme_turns.py`): `theme::apply` installs its palette and the kit's tokens for
//! the whole process, so in a binary of two tests or more, one applying a theme repaints
//! another's words mid-measure. A new test file that applies a theme and has no turn fails
//! here — run the script on it. A look put on through the application (`apply_appearance`, or
//! `popup_audit::wear`) installs the same palette: the three menu tests of round 51 did it in
//! parallel, unseen by this test, which only read for `theme::apply`. (The library's own tests install a theme per thread,
//! `theme::current`.)

use std::path::Path;

#[test]
fn every_binary_that_applies_a_theme_takes_turns() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut missing = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for p in files {
        let src = std::fs::read_to_string(&p).unwrap();
        let tests = src.matches("#[test]").count();
        let through_the_app = src.contains("apply_appearance(") || src.contains("wear(&mut");
        let installs =
            src.contains("theme::apply") || (through_the_app && !src.contains("fn serial()"));
        if installs && tests >= 2 && !src.contains("fn theme_turn()") {
            missing.push(p.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    assert!(
        missing.is_empty(),
        "these binaries apply a theme without taking turns (python tools/test/theme_turns.py \
         crates/cantus-ui/tests): {missing:?}"
    );
}
