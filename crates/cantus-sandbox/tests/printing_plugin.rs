//! Issue #9: a plug-in that prints through the C library (Arturia's do, while they load) must
//! not write into the helper's conversation with Cantus. Through the host and the engine, as
//! a slot of a song is.

mod support;

use cantus_core::*;
use support::*;

/// The helper of a plug-in that prints at its making, its load and its activation: it plays
/// the same bits as within Cantus, and its neighbour in the same process is not lost.
#[test]
fn a_plugin_that_prints_plays_isolated_and_its_neighbour_too() {
    let _g = serial();
    let _infos = infos(); // the scan is not what is tested here
    std::env::set_var("CANTUS_TEST_GAIN_PRINTS", "1");
    let play = |iso: PluginIsolation| {
        let project = demo_project();
        let strip = strip_of(&project, 0);
        let mut rig = Rig::new(project, host());
        let first = rig.insert(strip, GAIN_ID, iso);
        let second = rig.insert(strip, VST3_GAIN_ID, iso);
        rig.until_loaded();
        rig.settle();
        let out = rig.play(24_000, 256);
        for id in [first, second] {
            assert!(rig.host.hosted(id).is_some(), "{iso:?}: {id:?} is loaded");
            let why = rig.host.crashed(id).map(|c| format!("{c:?}"));
            assert_eq!(why, None, "{iso:?}: {id:?} still works");
        }
        out
    };
    let within = play(PluginIsolation::Within);
    assert!(peak(&within) > 0.01);
    for iso in [PluginIsolation::Together, PluginIsolation::Individually] {
        assert_eq!(differing(&play(iso), &within), 0, "{iso:?}");
    }
    std::env::remove_var("CANTUS_TEST_GAIN_PRINTS");
}
