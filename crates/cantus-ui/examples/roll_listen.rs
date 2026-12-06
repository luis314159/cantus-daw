//! r45:roll — the adaptive piano roll's techniques for the owner's ear (ADRs 0170, 0171):
//! `cargo run --release -p cantus-ui --example roll_listen -- <out>` (or
//! `tools/roll/listen.sh`). Into `<out>`, as 48 kHz 24-bit WAV peak-normalised to −1 dBFS:
//!
//! - `guitar-<technique>.wav`: Exemplar's nylon guitar (its factory preset) playing A2 open,
//!   then the technique — palm mute, dead note, harmonic (E4 at the 12th fret), slide,
//!   bend, hammer-on, pull-off;
//! - `guitar-strum.wav`: an E major strummed down and up by the strum tool, then the rhythm
//!   strip `D-DU-UDU` with a chuck;
//! - `guitar-part.wav`: the part the steps on the listening page write;
//! - `violin-<technique>.wav`: Arcus's violin (its factory preset), arco then the harmonic,
//!   col legno battuto, col legno tratto.

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::*;
use cantus_engine::{render, RenderOptions, SampleCache};
use cantus_ui::preset_audition::Target;
use cantus_ui::views::piano_roll::strum;
use cantus_ui::CantusApp;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const RATE: u32 = 48_000;

/// A technique and its value.
type Techs<'a> = &'a [(TechId, i16)];
/// A guitar case: its name, its key, its techniques, the key of the note it connects from.
type Case<'a> = (&'a str, u8, Techs<'a>, Option<u8>);
/// A violin case: its name, its key, its techniques.
type VCase<'a> = (&'a str, u8, Techs<'a>);

fn with(ids: &[(TechId, i16)]) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for (id, v) in ids {
        n = n.with(Tech::with(*id, *v));
    }
    n.non_empty()
}

/// A song with one track of `kind` at its factory `preset`, at `bpm`.
fn song(kind: InstrumentKind, preset: &str, bpm: f64) -> Project {
    let mut p = Project::new("listen");
    p.tempo_bpm = bpm as _;
    let mut t = p.make_track("Part");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
    p.tracks.push(t);
    let mut app = CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false);
    let track = app.project().tracks[0].id;
    app.open_preset_browser(Target::Track(track));
    assert!(app.apply_preset_id(preset), "{preset}");
    app.close_preset_browser();
    app.project().clone()
}

/// The song with `notes` in one clip, rendered offline.
fn rendered(mut p: Project, notes: Vec<Note>, beats: i64) -> Vec<f32> {
    let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(beats));
    c.notes = notes;
    c.notes.sort_by_key(|n| (n.start, n.pitch, n.id));
    p.tracks[0].clips.push(c);
    let mut snap = Snapshot::compile(&p, 1);
    let errors = SampleCache::new().attach(&mut snap);
    assert!(errors.is_empty(), "{errors:?}");
    render(
        Arc::new(snap),
        &RenderOptions {
            sample_rate: RATE,
            end: Some(Ticks::beats(beats)),
            tail_seconds: 1.0,
            ..Default::default()
        },
    )
    .unwrap()
    .samples
}

fn write(out: &Path, name: &str, x: &[f32]) {
    let peak = x.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-9);
    let g = cantus_dsp::math::powf(10f32, -1.0 / 20.0) / peak;
    let y: Vec<f32> = x.iter().map(|v| v * g).collect();
    cantus_content::wav::write_stereo_24(&out.join(format!("{name}.wav")), RATE, &y).unwrap();
    println!("wrote {name}.wav");
}

fn note(p: &mut Project, beat: f64, len: f64, key: u8, techs: &[(TechId, i16)]) -> Note {
    let mut n = p.make_note(
        Ticks::from_beats_f64(beat),
        Ticks::from_beats_f64(len),
        key,
        100,
    );
    n.tech = with(techs);
    n
}

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "roll-listen".into()),
    );
    std::fs::create_dir_all(&out).expect("out");
    // The guitar: each technique after the plain note it changes (60 BPM: a beat a second).
    let g = song(InstrumentKind::Sampler, "smp.preset.nylon", 60.0);
    let cases: &[Case] = &[
        ("palm-mute", 45, &[(tech::PALM_MUTE, 0)], None),
        ("dead-note", 45, &[(tech::DEAD_NOTE, 0)], None),
        ("harmonic", 64, &[(tech::HARMONIC, 2)], None),
        ("slide", 57, &[(tech::SLIDE, 0)], Some(52)),
        ("bend", 57, &[(tech::BEND, 200)], None),
        ("hammer-on", 57, &[(tech::HAMMER_ON, 0)], Some(55)),
        ("pull-off", 55, &[(tech::PULL_OFF, 0)], Some(57)),
    ];
    for (name, key, techs, before) in cases {
        let mut p = g.clone();
        let mut notes = vec![note(&mut p, 0.0, 1.5, *key, &[])];
        match before {
            // A connected note: the note it comes from, then it, on the same string.
            Some(from) => {
                notes.push(note(&mut p, 2.0, 0.5, *from, &[]));
                notes.push(note(&mut p, 2.5, 1.0, *key, techs));
            }
            None => notes.push(note(&mut p, 2.0, 1.5, *key, techs)),
        }
        write(&out, &format!("guitar-{name}"), &rendered(p, notes, 4));
    }
    // The strum tool: E major down, up, then the rhythm strip with a chuck.
    let mut p = g.clone();
    let tpm = PPQ as f64 * 60.0 / 60_000.0;
    let chord = |p: &mut Project, beat: f64| -> Vec<Note> {
        [40u8, 47, 52, 56, 59, 64]
            .iter()
            .map(|k| note(p, beat, 1.0, *k, &[]))
            .collect()
    };
    let s = strum::Strum::default();
    let mut notes = strum::strum(&chord(&mut p, 0.0), &s, tpm);
    let up = strum::Strum { dir: Bow::Up, ..s };
    notes.extend(strum::strum(&chord(&mut p, 1.5), &up, tpm));
    let base = chord(&mut p, 3.0);
    let mut next = 1_000_000u64;
    notes.extend(strum::pattern(
        &base,
        &strum::Stroke::parse("D-DUXUDU"),
        Ticks(PPQ / 2),
        Ticks::beats(3),
        Ticks::beats(7),
        &s,
        tpm,
        || {
            next += 1;
            NoteId(next)
        },
    ));
    write(&out, "guitar-strum", &rendered(p, notes, 8));
    // The part the listening page's steps write, at 90 BPM: a bar of palm-muted eighths on
    // A2, a bar with a dead note on each off-beat, E major strummed down and up, then the
    // rhythm strip `D-DUXUDU` over two bars.
    let mut p = song(InstrumentKind::Sampler, "smp.preset.nylon", 90.0);
    let tpm = PPQ as f64 * 90.0 / 60_000.0;
    let mut notes = Vec::new();
    for i in 0..16 {
        let dead = i >= 8 && i % 2 == 1;
        let t: &[(TechId, i16)] = if dead {
            &[(tech::DEAD_NOTE, 0)]
        } else {
            &[(tech::PALM_MUTE, 0)]
        };
        notes.push(note(&mut p, i as f64 * 0.5, 0.45, 45, t));
    }
    notes.extend(strum::strum(&chord(&mut p, 8.0), &s, tpm));
    notes.extend(strum::strum(&chord(&mut p, 10.0), &up, tpm));
    let base = chord(&mut p, 12.0);
    notes.extend(strum::pattern(
        &base,
        &strum::Stroke::parse("D-DUXUDU"),
        Ticks(PPQ / 2),
        Ticks::beats(12),
        Ticks::beats(20),
        &s,
        tpm,
        || {
            next += 1;
            NoteId(next)
        },
    ));
    write(&out, "guitar-part", &rendered(p, notes, 20));
    // The violin: arco, then each technique.
    let v = song(InstrumentKind::BowedString, "arcus.preset.violin", 60.0);
    let vcases: &[VCase] = &[
        ("harmonic", 81, &[(tech::HARMONIC, 2)]),
        ("col-legno-battuto", 69, &[(tech::COL_LEGNO, 0)]),
        ("col-legno-tratto", 69, &[(tech::COL_LEGNO_TRATTO, 0)]),
    ];
    for (name, key, techs) in vcases {
        let mut p = v.clone();
        let notes = vec![
            note(&mut p, 0.0, 1.5, *key, &[]),
            note(&mut p, 2.0, 1.5, *key, techs),
        ];
        write(&out, &format!("violin-{name}"), &rendered(p, notes, 4));
    }
}
