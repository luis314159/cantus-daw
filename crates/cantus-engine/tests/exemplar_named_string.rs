//! r45 fix-engine — the roll's second review, E1: a note that names only its string (a plain
//! tab note, a strummed chord's) tells Exemplar its string, so a hammer-on ends the note on
//! its own string, not the nearest one under it. Through the engine: a project's clip
//! rendered offline, the strings heard in the audio.

use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::*;
use cantus_dsp::math;
use cantus_engine::*;
use std::sync::Arc;

const SR: f64 = 48_000.0;

/// A plucked Exemplar (its built-in pluck); a chord of C3 on the A string (5) and D3 on the
/// D string (4) at beat 0, held, and at beat 1 a hammer-on to D#3 on the A string.
fn song(strings: bool) -> Project {
    let mut p = Project::new("hammer");
    let mut t = p.make_track("Guitar");
    let mut spec = cantus_core::inst::NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert("z0.gen".into(), 7.0);
    t.instrument = InstrumentSpec::Native(spec);
    let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(3));
    let named = |s: u8| {
        let mut n = NoteTech::EMPTY;
        n.string = Some(s);
        n
    };
    for (pitch, string) in [(48u8, 5u8), (50, 4)] {
        let mut n = p.make_note(Ticks::ZERO, Ticks::beats(3), pitch, 100);
        n.tech = strings.then(|| named(string));
        c.notes.push(n);
    }
    let mut h = p.make_note(Ticks::beats(1), Ticks::beats(2), 51, 100);
    let mut ht = NoteTech::of(tech::HAMMER_ON);
    ht.string = Some(5);
    h.tech = Some(ht);
    c.notes.push(h);
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn render_left(p: &Project) -> Vec<f32> {
    let opts = RenderOptions {
        end: Some(Ticks::beats(3)),
        block_frames: 256,
        tail_seconds: 0.0,
        ..Default::default()
    };
    let x = render(Arc::new(Snapshot::compile(p, 1)), &opts)
        .unwrap()
        .samples;
    x.chunks(2).map(|f| f[0]).collect()
}

/// The magnitude of `hz` in `x` (Goertzel, a Hann window).
fn tone(x: &[f32], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / SR;
    let k = 2.0 * math::cos(w);
    let n = x.len() as f64;
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let win = 0.5 - 0.5 * math::cos(2.0 * std::f64::consts::PI * i as f64 / n);
        let s = f64::from(*v) * win + k * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    (s1 * s1 + s2 * s2 - k * s1 * s2).max(0.0).sqrt()
}

#[test]
fn a_hammer_on_ends_the_note_on_its_own_string() {
    let midi_hz = |k: f64| 440.0 * math::exp2((k - 69.0) / 12.0);
    // 120 BPM: beat 1 is at 0.5 s; listen from 0.1 s after the hammer for 0.3 s.
    let after = |x: &[f32]| x[(0.6 * SR) as usize..(0.9 * SR) as usize].to_vec();
    let named = after(&render_left(&song(true)));
    let (c3, d3) = (tone(&named, midi_hz(48.0)), tone(&named, midi_hz(50.0)));
    // The A string's C3 was hammered on: it ends; the D string's D3 rings on.
    assert!(
        d3 > 10.0 * c3,
        "the D string rings, the A string's C3 ended: C3 {c3:.4}, D3 {d3:.4}"
    );
    // Without strings, the gesture's rule: the nearest note under it (D3) ends instead.
    let plain = after(&render_left(&song(false)));
    let (c3, d3) = (tone(&plain, midi_hz(48.0)), tone(&plain, midi_hz(50.0)));
    assert!(c3 > 10.0 * d3, "C3 {c3:.4}, D3 {d3:.4}");
}
