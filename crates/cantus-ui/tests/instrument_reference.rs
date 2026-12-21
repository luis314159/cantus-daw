//! Instrument gain staging (round 37, ADR 0101 §6, BACKLOG §5): a new instance of every
//! instrument that sounds — its default patch, on the staging material of
//! `instrument_levels.rs` (a C-major triad at velocity 100 for two seconds; Gravis its root
//! an octave down, as a bass plays) — sits at **one reference level**, −18.7 LUFS (the
//! median of the default patches when round 37 began), within ±4.5 LU: the spread a held
//! saw and a struck electric piano have between them at the same velocity. Lamina sits at
//! the bottom of it on purpose (ADR 0039: more would pass full scale at velocity 127).
//!
//! Chorda's model 1 (−30.1 LUFS) is listed: its level is the piano builder's model 2 to set
//! (schema 54 gives every new Chorda model 2); the test fails once a new Chorda is level and
//! the list still names it.

use cantus_core::{InstrumentKind, InstrumentSpec, NativeSpec, Project, Snapshot};
use cantus_engine::{render, RenderOptions};
use cantus_ui::demos::song::{colors, Feel, Song};
use cantus_ui::demos::theory::Ev;
use std::sync::Arc;

mod measure;
use measure::lufs;

/// The reference level, LUFS, and how far a kind's default patch may sit from it.
const REFERENCE: f64 = -18.7;
const SPREAD: f64 = 4.5;

/// Kinds whose new instance is not yet level, with the builder that owns the fix.
///
/// Round 40 (`DSP_VERSION` 7): Chorda's model 2 ships candidate 16, voiced so the reference's
/// fortissimo stays under its output ceiling's knee (−1 dBFS) — its triad sits 10.4 LU under
/// the reference. Raising its output squeezes its fortissimo into the ceiling (a change of
/// the sound the owner's blind ABX is of); his ear decides (ADR 0098's third amendment,
/// `docs/BACKLOG-excellence.md`). Its 24 presets were re-trimmed to their windows by `gain`.
///
/// Round 41: Fides's new instance (a plucked nylon string in a guitar's body) sits 13.3 LU
/// under: a pluck's crest is high — its eight-note chord at velocity 127 already peaks at
/// −1.3 dBFS (`inst_fides`), so its default `gain` cannot make the level up (+9 dB would clip
/// it; the knob ends at +12). Its 25 presets sit at their roles' targets by `gain`. A
/// ceiling for its output (as Chorda's) or a default patch with less crest is a change of
/// the sound the owner approved (2026-11-21): his to decide.
///
/// Round 43: Arcus's new instance — a cello in legato, one bow, so the staging triad sounds
/// as one bowed note — sat 8.6 LU under at its `gain` 0 (r43:arcus-ship); r43:arcus-fix
/// lifted each instrument's output by its plain preset's `gain`
/// (`cantus_dsp::arcus::tables::LIFT_CELLO_DB`, a gain stage: no timbre moved) and it is
/// level, as every kind but the two below.
///
/// Round 51: Halitus's new instance (an alto saxophone; one reed, so the triad sounds as its
/// last note, at velocity 100: forte) sits 4.7 LU over. Its four presets sit at the lead's
/// target by `gain` (r51 integration); the default's own level is a change of the instance's
/// sound (its golden and `DSP_VERSION`, or its `gain`'s default), which waits for the owner's
/// ear on DSP 29 with the rest of its voice (docs/round51/sax.md, "What is left" 1).
const PENDING: &[(InstrumentKind, &str)] = &[
    (
        InstrumentKind::Reed,
        "the sax builder and the owner: Halitus's default level, with his ear on DSP 29 (round 51)",
    ),
    (
        InstrumentKind::Chorda,
        "the owner: candidate 16's level against its crest (round 41)",
    ),
    (
        InstrumentKind::Resonator,
        "the owner: Fides's default pluck's level against its crest (round 41)",
    ),
];

fn triad_project(kind: InstrumentKind) -> Project {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let evs: Vec<Ev> = if kind == InstrumentKind::Bass {
        vec![Ev::new(0.0, 4.0, 48, 100)]
    } else if kind == InstrumentKind::AcousticDrums {
        // A drummer plays a beat, not a triad: kick, snare and closed hat on General MIDI's
        // notes, eighths at velocity 100 for a bar.
        let mut v = Vec::new();
        for i in 0..8 {
            let at = i as f64 * 0.5;
            v.push(Ev::new(at, 0.25, 42, 100));
            match i % 4 {
                0 => v.push(Ev::new(at, 0.25, 36, 100)),
                2 => v.push(Ev::new(at, 0.25, 38, 100)),
                _ => {}
            }
        }
        v
    } else {
        [60u8, 64, 67]
            .iter()
            .map(|&n| Ev::new(0.0, 4.0, n, 100))
            .collect()
    };
    let mut s = Song::new("level", 120.0, 1);
    let part = s.part(
        "part",
        InstrumentSpec::Native(NativeSpec::new(kind)),
        colors::KEYS,
        cantus_core::TrackIcon::Keys,
    );
    s.feel(part, Feel::TIGHT);
    s.clip(part, "triad", 0.0, 1.0, &evs);
    s.finish()
}

#[test]
fn every_instrument_s_new_instance_sits_at_the_reference_level() {
    let kinds: Vec<InstrumentKind> = InstrumentKind::ALL
        .into_iter()
        .filter(|k| *k != InstrumentKind::Dancer)
        .collect();
    let rows: Vec<(InstrumentKind, f64)> = std::thread::scope(|scope| {
        let hs: Vec<_> = kinds
            .iter()
            .map(|&k| {
                scope.spawn(move || {
                    let p = triad_project(k);
                    let r = render(
                        Arc::new(Snapshot::compile(&p, 0)),
                        &RenderOptions {
                            tail_seconds: 0.0,
                            ..Default::default()
                        },
                    )
                    .expect("it renders");
                    (k, lufs(&r))
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut bad = Vec::new();
    for (kind, l) in &rows {
        let off = l - REFERENCE;
        println!("{kind:?}: {l:.1} LUFS ({off:+.1} LU)");
        let inside = off.abs() <= SPREAD;
        let pending = PENDING.iter().find(|(k, _)| k == kind);
        match (inside, pending) {
            (false, None) => bad.push(format!("{kind:?}: {off:+.1} LU from the reference")),
            (true, Some((_, who))) => bad.push(format!(
                "{kind:?} is level now ({off:+.1} LU): strike it from PENDING ({who})"
            )),
            _ => {}
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
