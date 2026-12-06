//! r45:roll — a track's technique map through the engine (ADRs 0170, 0171): before a clip's
//! note the track sends the map's messages for the note's techniques (else its default) — only
//! when they change — and a key-switched instrument plays the zone the key-switch chose. A
//! key-switched Exemplar stands in for a hosted library here (the same `InstrumentUnit` path a
//! hosted plug-in's adapter takes); a real library is the checklist's (Ronda 45).

use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::play_profile_map::{TechMap, TechMapEntry, TechOut};
use cantus_core::*;
use cantus_engine::*;
use std::sync::Arc;

/// Two zones on every key: a loud sine on key-switch 24, a quiet one (−20 dB) on 25; the
/// switches at 24…25, 24 the default.
fn switched() -> NativeSpec {
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    for (n, (sw, gain)) in [(24.0, 0.0), (25.0, -20.0)].into_iter().enumerate() {
        spec.set(&format!("z{n}.gen"), 1.0);
        spec.set(&format!("z{n}.mode"), 2.0);
        spec.set(&format!("z{n}.gain"), gain);
        spec.set(&format!("z{n}.sw"), sw);
        spec.set(&format!("z{n}.lo"), 36.0);
    }
    spec.set("sw.lo", 24.0);
    spec.set("sw.hi", 25.0);
    spec.set("sw.default", 24.0);
    spec.set("amp.release", 5.0);
    spec
}

fn map() -> TechMap {
    TechMap {
        entries: vec![TechMapEntry {
            tech: tech::PIZZICATO,
            out: vec![TechOut::Key {
                key: 25,
                velocity: 100,
            }],
        }],
        default: vec![TechOut::Key {
            key: 24,
            velocity: 100,
        }],
        ..TechMap::default()
    }
}

/// Four notes a beat apart; `pizz[i]` marks the i-th pizzicato; the map on the track or not.
fn song(pizz: [bool; 4], with_map: bool) -> Project {
    let mut p = Project::new("map");
    let mut t = p.make_track("Library");
    t.instrument = InstrumentSpec::Native(switched());
    if with_map {
        t.tech_map = Some(Box::new(map()));
    }
    p.tracks.push(t);
    let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(4));
    for (i, z) in pizz.into_iter().enumerate() {
        let mut n = p.make_note(Ticks::beats(i as i64), Ticks(800), 60, 100);
        if z {
            n.tech = Some(NoteTech::of(tech::PIZZICATO));
        }
        c.notes.push(n);
    }
    p.tracks[0].clips.push(c);
    p
}

fn offline(p: &Project, block: usize) -> Vec<f32> {
    let snap = Arc::new(Snapshot::compile(p, 1));
    let opts = RenderOptions {
        end: Some(Ticks::beats(4)),
        block_frames: block,
        tail_seconds: 0.0,
        ..Default::default()
    };
    render(snap, &opts).unwrap().samples
}

/// The peak of each beat's stretch (stereo interleaved, 120 BPM: half a second a beat).
fn peaks(x: &[f32]) -> Vec<f32> {
    let beat = 48_000; // two channels × 24 000 frames
    (0..4)
        .map(|b| {
            x[b * beat..((b + 1) * beat).min(x.len())]
                .iter()
                .fold(0f32, |m, v| m.max(v.abs()))
        })
        .collect()
}

#[test]
fn the_map_switches_the_library_for_the_marked_notes_and_back() {
    let out = offline(&song([false, true, true, false], true), 256);
    let p = peaks(&out);
    assert!(p[0] > 0.0 && p[3] > 0.0);
    // The pizzicato notes on the quiet zone (−20 dB), the others on the loud one.
    for (i, quiet) in [(1usize, true), (2, true), (0, false), (3, false)] {
        let ratio = p[i] / p[0];
        if quiet {
            assert!(ratio < 0.2, "note {i}: {ratio}");
        } else {
            assert!(ratio > 0.8, "note {i}: {ratio}");
        }
    }
    // Block sizes give the same bits.
    assert_eq!(out, offline(&song([false, true, true, false], true), 61));
}

#[test]
fn without_a_map_nothing_is_sent_and_the_marks_change_no_sample() {
    let plain = offline(&song([false; 4], false), 256);
    let marked = offline(&song([false, true, true, false], false), 256);
    assert_eq!(
        plain.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        marked.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
}
