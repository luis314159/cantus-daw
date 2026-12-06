//! r45:roll-views — Cubase's Expression Maps in (ADR 0172), tested with real maps Cantus did
//! not write: Yves Stadler's maps for Native Instruments' Symphony Series
//! (<https://github.com/mvy/symseries-exprmap>, MIT, © 2017 Yves Stadler; the licence beside
//! them in `tests/outside/`), kept byte for byte as downloaded on 2026-12-05.

use cantus_core::play_profile::{tech, TechId};
use cantus_core::play_profile_map::TechOut;
use cantus_project::expressionmap;

fn outside(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/outside")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn key_of(m: &cantus_core::play_profile_map::TechMap, id: TechId) -> Option<u8> {
    m.entries
        .iter()
        .find(|e| e.tech == id)
        .and_then(|e| e.out.first())
        .and_then(|o| match o {
            TechOut::Key { key, .. } => Some(*key),
            _ => None,
        })
}

#[test]
fn the_cello_map_becomes_cantus_techniques_on_their_key_switches() {
    let i = expressionmap::read(&outside("symseries-cello.expressionmap")).unwrap();
    assert_eq!(i.name, "NI SymSeries Cello");
    let m = &i.map;
    // Slot by slot, as Cubase shows them: each key-switch from C0 (24) up.
    assert_eq!(key_of(m, tech::LEGATO), Some(24));
    assert_eq!(key_of(m, tech::CON_SORDINO), Some(25));
    assert_eq!(key_of(m, tech::TREMOLO), Some(26));
    assert_eq!(key_of(m, tech::HARMONIC), Some(28), "named by its slot");
    assert_eq!(key_of(m, tech::STACCATO), Some(29));
    assert_eq!(key_of(m, tech::SPICCATO), Some(30));
    assert_eq!(key_of(m, tech::PIZZICATO), Some(31));
    // A slot Cantus has no name for is the track's own, named after it.
    assert_eq!(m.own.len(), 1);
    assert_eq!(m.own[0].name, "Octave Runs Up");
    assert_eq!(key_of(m, TechId::user(0)), Some(27));
    assert!(m.default.is_empty(), "the first slot sends nothing");
    assert_eq!(
        m.hidden_keys,
        Some((24, 31)),
        "the key-switch zone is hidden"
    );
    assert!(m.check().is_ok());
    // The remote keys become the live zone: C-1 (0) legato … G-1 (7) pizzicato.
    let live = i.live.unwrap();
    assert!(live.is_valid());
    assert_eq!(live.keys[0].key, 0);
    assert_eq!(live.keys[0].tech.as_deref(), Some("legato"));
    assert!(i.skipped.is_empty());
}

#[test]
fn the_horns_map_keeps_its_ordinario_and_names_what_cantus_lacks() {
    let i = expressionmap::read(&outside("symseries-horns.expressionmap")).unwrap();
    let m = &i.map;
    assert_eq!(
        m.default,
        vec![TechOut::Key {
            key: 24,
            velocity: 120
        }],
        "Sustain All, the first slot, is the ordinario"
    );
    assert_eq!(key_of(m, tech::STACCATO), Some(27));
    let own: Vec<&str> = m.own.iter().map(|o| o.name.as_str()).collect();
    // A second staccato (stopped) is its own technique, not a staccato mapped twice.
    for name in [
        "Sustain Single Tongue",
        "Trill Semi-Tone",
        "Stacatto Stop Mute",
        "Sforzando",
        "Swell",
        "Blast FFF",
    ] {
        assert!(own.contains(&name), "{name} in {own:?}");
    }
    assert!(m.check().is_ok());
    // Stored on a track: the map round-trips through the song file's words.
    let json = serde_json::to_string(m).unwrap();
    let back: cantus_core::play_profile_map::TechMap = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, m);
}

#[test]
fn what_is_not_an_expression_map_is_refused() {
    assert!(expressionmap::read("<score-partwise/>").is_err());
    assert!(expressionmap::read("not xml").is_err());
}
