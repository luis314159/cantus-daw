//! r45 fix-engine — the piano roll's first integrated review, C-3: an Expression Map's slots
//! Cantus cannot fully send are said, never dropped in silence, and the roll hides only the
//! library's key-switch zone, never the playing range. Each case is a real map (Yves Stadler's
//! Symphony Series cello, MIT, `tests/outside/`) with one value changed as Cubase writes it.

use cantus_project::expressionmap::{self, Skip};

fn cello() -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/outside/symseries-cello.expressionmap");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The cello map with the sordino slot's output changed into another message `status`.
fn with_status(status: u8) -> String {
    let from = "<obj class=\"POutputEvent\" ID=\"45946411968\">\n                        <int name=\"status\" value=\"144\"/>";
    let x = cello().replace("\r\n", "\n");
    assert!(x.contains(from));
    x.replace(
        from,
        &format!("<obj class=\"POutputEvent\" ID=\"45946411968\">\n                        <int name=\"status\" value=\"{status}\"/>"),
    )
}

#[test]
fn a_slot_s_pressure_or_pitch_bend_is_said_not_dropped_in_silence() {
    for status in [0xA0u8, 0xD0, 0xE0] {
        let i = expressionmap::read(&with_status(status)).unwrap();
        let said: Vec<_> = i
            .left_out
            .iter()
            .filter(|l| l.slot == "Sordino Sus. Vibrato")
            .collect();
        assert_eq!(said.len(), 1, "{status:#x}: {:?}", i.left_out);
        assert_eq!(said[0].why, Skip::Unsendable { status });
    }
    // The real map sends every message it has: nothing said.
    assert!(expressionmap::read(&cello()).unwrap().left_out.is_empty());
}

#[test]
fn a_slot_that_switches_by_channel_is_said() {
    let x = cello().replace("\r\n", "\n");
    // The con sordino slot's action routes its notes to MIDI channel 3 (Cubase stores 0-based).
    let action = x
        .find("<obj class=\"PSlotMidiAction\" name=\"action\" ID=\"45693791088\">")
        .unwrap();
    let anchor = "</member>\n               <int name=\"channel\" value=\"-1\"/>";
    let at = action + x[action..].find(anchor).unwrap();
    let x = format!(
        "{}{}{}",
        &x[..at],
        "</member>\n               <int name=\"channel\" value=\"2\"/>",
        &x[at + anchor.len()..]
    );
    let i = expressionmap::read(&x).unwrap();
    assert_eq!(i.left_out.len(), 1, "{:?}", i.left_out);
    assert_eq!(i.left_out[0].slot, "Sordino Sus. Vibrato");
    assert_eq!(i.left_out[0].why, Skip::Channel { channel: 2 });
}

#[test]
fn a_key_switch_far_from_the_others_never_hides_the_playing_range() {
    // The legato slot's key-switch moved from C0 (24) to E6 (100), above the cello's range.
    let from = "<int name=\"data1\" value=\"24\"/>";
    let x = cello().replace("\r\n", "\n");
    assert_eq!(x.matches(from).count(), 1);
    let i = expressionmap::read(&x.replace(from, "<int name=\"data1\" value=\"100\"/>")).unwrap();
    assert_eq!(i.map.hidden_keys, Some((25, 31)), "the zone, not 25…100");
    // The real map's zone, as before.
    let i = expressionmap::read(&cello()).unwrap();
    assert_eq!(i.map.hidden_keys, Some((24, 31)));
}
