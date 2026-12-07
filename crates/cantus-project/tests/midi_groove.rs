//! A drum groove in and out of a Standard MIDI File (round 46, ADR 0178 §8) — tested with
//! bytes from outside: a file written by the `mido` library (`tests/outside/mido-drums.mid`,
//! made by `tools/grooves/make_outside_mid.py`) and the example file printed in the SMF 1.0
//! specification (its appendix: type 0, running status, a two-byte delta time); then our own
//! writer, read back.

use cantus_core::drumgroove::Role;
use cantus_core::drumgroove_kit::KitMap;
use cantus_core::drumgroove_text as text;
use cantus_core::time::{Ticks, TimeSignature};
use cantus_project::midi::groove::{read_groove, write_groove, DRUM_CHANNEL};
use cantus_project::midi::{smf, Event};

#[test]
fn a_drum_file_written_by_another_program_becomes_a_groove() {
    let bytes = include_bytes!("outside/mido-drums.mid");
    let g = read_groove(bytes, &KitMap::gm(), "mine/mido".into(), "Mido".into()).unwrap();
    assert!((g.bpm - 100.0).abs() < 1e-6);
    assert_eq!(
        g.captured.unknown_keys,
        vec![81],
        "the triangle has no drum role: said"
    );
    let groove = &g.captured.groove;
    assert_eq!(groove.meta.meter, TimeSignature::new(4, 4));
    assert_eq!(groove.length, Ticks(3840));
    assert!(groove.meta.tempo.contains(100.0));
    let of = |r: Role| -> Vec<(i64, i16, u8)> {
        groove
            .hits
            .iter()
            .filter(|h| h.role == r)
            .map(|h| (h.at.0, h.shift, h.velocity))
            .collect()
    };
    // 96 ticks a quarter in the file are 960 here.
    assert_eq!(
        of(Role::HatClosed),
        [
            (0, 0, 100),
            (480, 0, 80),
            (960, 0, 100),
            (1440, 0, 80),
            (1920, 0, 100),
            (2400, 0, 80),
            (2880, 0, 100)
        ]
    );
    assert_eq!(of(Role::HatOpen), [(3360, 0, 90)]);
    assert_eq!(
        of(Role::Kick),
        [(0, 0, 110), (1920, 0, 110), (2400, 0, 110)]
    );
    // The last snare two of the file's ticks late: on the grid, its lateness kept.
    assert_eq!(of(Role::Snare), [(960, 0, 115), (2880, 20, 118)]);
}

/// The example file of the Standard MIDI Files 1.0 specification's appendix, byte for byte:
/// a type 0 file, 96 ticks a quarter, 4/4 at 120, three channels, running status, a
/// two-byte delta time (81 40).
const SPEC_EXAMPLE: [u8; 81] = [
    0x4D, 0x54, 0x68, 0x64, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x01, 0x00, 0x60, //
    0x4D, 0x54, 0x72, 0x6B, 0x00, 0x00, 0x00, 0x3B, //
    0x00, 0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, //
    0x00, 0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20, //
    0x00, 0xC0, 0x05, //
    0x00, 0xC1, 0x2E, //
    0x00, 0xC2, 0x46, //
    0x00, 0x92, 0x30, 0x60, //
    0x00, 0x3C, 0x60, //
    0x60, 0x91, 0x43, 0x40, //
    0x60, 0x90, 0x4C, 0x20, //
    0x81, 0x40, 0x82, 0x30, 0x40, //
    0x00, 0x3C, 0x40, //
    0x00, 0x81, 0x43, 0x40, //
    0x00, 0x80, 0x4C, 0x40, //
    0x00, 0xFF, 0x2F, 0x00,
];

#[test]
fn the_specification_s_example_file_reads_as_a_groove() {
    let g = read_groove(
        &SPEC_EXAMPLE,
        &KitMap::gm(),
        "mine/spec".into(),
        "Spec".into(),
    )
    .unwrap();
    assert!((g.bpm - 120.0).abs() < 1e-6);
    // No channel 10 in it: every channel is read. 76 (a woodblock) has no role.
    assert_eq!(g.captured.unknown_keys, vec![76]);
    let got: Vec<(Role, i64, u8)> = g
        .captured
        .groove
        .hits
        .iter()
        .map(|h| (h.role, h.at.0, h.velocity))
        .collect();
    assert_eq!(
        got,
        [
            (Role::Tom1, 0, 96),
            (Role::BongoHigh, 0, 96),
            (Role::AgogoHigh, 960, 64)
        ]
    );
}

#[test]
fn a_groove_exports_on_channel_ten_and_reads_back() {
    let t = "style s\nmeter 4/4\nfeel straight\ntempo 80-120\ngroove a Test\nkind verse\nintensity 2\nbars 1\ntags t\n\
hat   |x-s-x-s-x-s-x-s-|\nsnare |----X-------X---|\nkick  |x-------x-x-----|\nhit 1:4:240 snare g 12\n";
    let g = text::parse(t, "mine/").unwrap().grooves.remove(0);
    let bytes = write_groove(&g, &KitMap::gm(), 96.0);
    // The file as a file: type 0, 960 a quarter, the tempo, notes on channel 10 only.
    let f = smf::read(&bytes).unwrap();
    assert_eq!(f.format, 0);
    assert_eq!(f.division, smf::Division::Ppq(960));
    let ev = &f.tracks[0];
    assert!(ev.iter().any(|e| e.event == Event::Tempo(625_000)));
    assert!(ev
        .iter()
        .all(|e| e.event.channel().is_none_or(|c| c == DRUM_CHANNEL)));
    let ons = ev.iter().filter(|e| e.event.is_note_on()).count();
    assert_eq!(ons, g.hits.len());
    // And back: the same hits.
    let back = read_groove(&bytes, &KitMap::gm(), "mine/a".into(), "Test".into()).unwrap();
    assert!(back.captured.unknown_keys.is_empty());
    let key = |g: &cantus_core::drumgroove::DrumGroove| {
        let mut v: Vec<_> = g
            .hits
            .iter()
            .map(|h| (h.at, h.shift, h.velocity, h.role))
            .collect();
        v.sort();
        v
    };
    assert_eq!(key(&back.captured.groove), key(&g));
    assert_eq!(back.captured.groove.length, g.length);
}

/// A type 0 file written byte by byte from the SMF 1.0 specification: a time signature
/// meta event (`FF 58 04 nn dd cc bb`, `dd` a power of two), one kick on channel 10.
fn one_kick_in(numerator: u8, denominator_pow: u8) -> Vec<u8> {
    let mut b = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x00\x60".to_vec();
    let track = [
        0x00,
        0xFF,
        0x58,
        0x04,
        numerator,
        denominator_pow,
        0x18,
        0x08, // the metre
        0x00,
        0x99,
        0x24,
        0x64, // kick on (channel 10)
        0x30,
        0x89,
        0x24,
        0x00, // 48 ticks later, off
        0x00,
        0xFF,
        0x2F,
        0x00, // end of track
    ];
    b.extend_from_slice(b"MTrk");
    b.extend_from_slice(&(track.len() as u32).to_be_bytes());
    b.extend_from_slice(&track);
    b
}

/// Review r46 #7: a `.mid` in any metre a project holds becomes a groove that saves and
/// reads back; one no project can hold (a 64th-note beat) is refused, saying why.
#[test]
fn a_file_in_any_metre_a_project_holds_reads_saves_and_loads_back() {
    for (n, pow, d) in [
        (7u8, 5u8, 32u8),
        (3, 0, 1),
        (255, 4, 16),
        (5, 3, 8),
        (1, 1, 2),
    ] {
        let g = read_groove(
            &one_kick_in(n, pow),
            &KitMap::gm(),
            "mine/m".into(),
            "M".into(),
        )
        .unwrap_or_else(|e| panic!("{n}/{d}: {e}"));
        let groove = g.captured.groove;
        assert_eq!(groove.meta.meter, TimeSignature::new(n, d));
        let back = text::parse(&text::write_saved(&groove), "mine/")
            .unwrap_or_else(|e| panic!("{n}/{d}: {e}"));
        assert_eq!(back.grooves, vec![groove], "{n}/{d}");
    }
    let e = read_groove(
        &one_kick_in(13, 6),
        &KitMap::gm(),
        "mine/m".into(),
        "M".into(),
    )
    .unwrap_err();
    assert!(e.to_string().contains("13/64"), "{e}");
}
