//! The song of board `5v2-arrangement` (round 48, ADR 0186): ten rows — a kit of three with
//! its hi-hat muted, a bass, the chosen chords, a lead with a muted clip, a looped pad, a
//! comped vocal, a linked harp and an automation lane — for the pictures and the timings.
//! Its audio is synthesised into a folder of the caller's.

#![allow(dead_code)]

use cantus_core::arrange::{Section, SectionId};
use cantus_core::clip_gain::{GainEnvelope, GainPoint};
use cantus_core::inst::{InstrumentKind, NativeSpec};
use cantus_core::warp::{Warp, WarpMarker};
use cantus_core::{
    AudioSource, AudioSourceId, AutoPoint, AutoTarget, Clip, Color, FadeCurve, InstrumentSpec,
    LinkId, Project, Ticks, TrackId,
};
use std::f32::consts::TAU;
use std::path::Path;

const RATE: u32 = 48_000;
/// The takes last thirteen seconds: six bars and a half at 120 BPM.
const FRAMES: usize = RATE as usize * 13;

pub fn bar(n: f64) -> Ticks {
    Ticks((Ticks::beats(4).0 as f64 * n).round() as i64)
}

fn beat(n: f64) -> Ticks {
    Ticks((Ticks::beats(1).0 as f64 * n).round() as i64)
}

fn rgb(v: u32) -> Color {
    Color {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// A sung take: a harmonic tone whose loudness breathes, `seed` moving the breaths.
fn take(path: &Path, seed: usize, loud: f32) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    for i in 0..FRAMES {
        let t = i as f32 / RATE as f32;
        let s = seed as f32 * 0.37;
        let slow = 0.62 + 0.22 * (TAU * (0.9 * t + s)).sin() + 0.16 * (TAU * (0.37 * t - s)).sin();
        let quick = 0.86 + 0.14 * (TAU * (5.3 * t + s)).sin();
        let ph = TAU * 196.0 * t;
        let v = (ph.sin() + 0.4 * (2.0 * ph).sin()) * slow * quick * loud;
        w.write_sample((v.clamp(-1.0, 1.0) * 32767.0) as i16)
            .expect("sample");
    }
    w.finalize().expect("finalize");
}

fn native(kind: InstrumentKind) -> InstrumentSpec {
    InstrumentSpec::Native(NativeSpec::new(kind))
}

/// A track of the board, pushed on the song.
fn track(p: &mut Project, name: &str, c: u32, spec: InstrumentSpec) -> usize {
    let mut t = p.make_track(name);
    t.color = rgb(c);
    t.instrument = spec;
    let strip = cantus_core::StripId(p.alloc_id());
    let mut s = cantus_core::MixerStrip::fresh(strip);
    s.name = name.into();
    s.color = Some(rgb(c));
    p.strips.push(s);
    t.strip = Some(strip);
    p.tracks.push(t);
    p.tracks.len() - 1
}

/// A clip of `bars` from bar `at` (counted from 0), its notes `(beat, beats, pitch, velocity)`.
fn clip(p: &mut Project, name: &str, at: f64, bars: f64, notes: &[(f64, f64, u8, u8)]) -> Clip {
    let mut c = p.make_clip(name, bar(at), bar(bars));
    let end = bar(bars);
    for (b, len, pitch, v) in notes {
        if beat(*b) < end {
            let n = p.make_note(beat(*b), beat(*len), *pitch, *v);
            c.notes.push(n);
        }
    }
    c.notes.sort_by_key(|n| n.start);
    c
}

/// `notes` again every `every` beats, `times` times.
fn again(notes: &[(f64, f64, u8, u8)], every: f64, times: usize) -> Vec<(f64, f64, u8, u8)> {
    (0..times)
        .flat_map(|k| {
            notes
                .iter()
                .map(move |(b, l, p, v)| (b + every * k as f64, *l, *p, *v))
        })
        .collect()
}

/// The song, its takes written into `dir`.
pub fn board(dir: &Path) -> Project {
    let mut p = Project::new("Arreglo");
    p.tempo_bpm = 120.0;
    p.tracks.clear();
    p.strips.clear();
    for (name, from, len) in [
        ("Intro", 0.0, 2.0),
        ("Estrofa", 2.0, 4.0),
        ("Estribillo", 6.0, 4.0),
    ] {
        let id = SectionId(p.alloc_id());
        p.sections.push(Section {
            id,
            start: bar(from),
            length: bar(len),
            name: name.into(),
            color: None,
        });
    }
    let kit = || native(InstrumentKind::AcousticDrums);
    let amber = 0xEBB64D;
    // 1 the kick, 2 the snare, 3 the hi-hat (muted).
    let i = track(&mut p, "Bombo", amber, kit());
    let kick = again(
        &[
            (0.0, 0.2, 36, 120),
            (2.0, 0.2, 36, 112),
            (3.5, 0.2, 36, 60),
            (4.0, 0.2, 36, 120),
            (5.5, 0.2, 36, 66),
            (6.0, 0.2, 36, 112),
        ],
        8.0,
        3,
    );
    for (at, bars) in [(0.0, 6.0), (6.0, 4.0)] {
        let c = clip(&mut p, "Bombo", at, bars, &kick);
        p.tracks[i].clips.push(c);
    }
    let i = track(&mut p, "Caja", amber, kit());
    let snare = again(
        &[
            (1.0, 0.2, 38, 116),
            (3.0, 0.2, 38, 116),
            (3.75, 0.2, 38, 44),
            (5.0, 0.2, 38, 116),
            (6.25, 0.2, 38, 38),
            (7.0, 0.2, 38, 116),
        ],
        8.0,
        2,
    );
    for (at, bars) in [(2.0, 4.0), (6.0, 4.0)] {
        let c = clip(&mut p, "Caja", at, bars, &snare);
        p.tracks[i].clips.push(c);
    }
    let i = track(&mut p, "Hi-hat", amber, kit());
    let hats = again(&[(0.0, 0.2, 42, 108), (0.5, 0.2, 42, 58)], 1.0, 40);
    let c = clip(&mut p, "Hi-hat", 0.0, 10.0, &hats);
    p.tracks[i].clips.push(c);
    p.tracks[i].muted = true;
    // 4 the bass.
    let i = track(&mut p, "Bajo", 0x86B6F2, native(InstrumentKind::Resonator));
    let bass = again(
        &[
            (0.0, 0.4, 36, 100),
            (0.5, 0.4, 41, 90),
            (1.0, 0.4, 39, 90),
            (1.5, 0.4, 36, 100),
            (2.0, 0.4, 43, 100),
            (2.5, 0.4, 36, 90),
            (3.0, 0.4, 36, 90),
            (3.5, 0.4, 39, 90),
        ],
        4.0,
        4,
    );
    for at in [2.0, 6.0] {
        let c = clip(&mut p, "Bajo", at, 4.0, &bass);
        p.tracks[i].clips.push(c);
    }
    // 5 the chords, the second clip chosen.
    let i = track(
        &mut p,
        "Acordes",
        0xA3D277,
        native(InstrumentKind::ElectricPiano),
    );
    let chords: Vec<(f64, f64, u8, u8)> =
        [[41u8, 45, 48], [43, 47, 50], [48, 52, 55], [45, 48, 52]]
            .iter()
            .enumerate()
            .flat_map(|(n, c)| c.map(|k| (n as f64 * 4.0, 3.7, k + 12, 96)))
            .collect();
    let chords = again(&chords, 16.0, 1);
    // Two a bar, as the board's.
    let chords: Vec<_> = again(
        &chords
            .iter()
            .map(|(b, l, k, v)| (b / 2.0, l / 2.0, *k, *v))
            .collect::<Vec<_>>(),
        8.0,
        2,
    );
    for at in [2.0, 6.0] {
        let c = clip(&mut p, "Acordes", at, 4.0, &chords);
        p.tracks[i].clips.push(c);
    }
    // 6 the lead: a muted clip, a playing one.
    let i = track(&mut p, "Lead", 0xB99AF5, native(InstrumentKind::Wavetable));
    let lead = again(
        &[
            (0.0, 0.85, 67, 96),
            (1.0, 0.4, 69, 90),
            (1.5, 0.4, 71, 90),
            (2.0, 1.35, 74, 100),
            (3.5, 0.4, 72, 90),
            (4.0, 0.85, 71, 96),
            (5.0, 0.85, 69, 96),
            (6.0, 0.4, 67, 90),
            (6.5, 0.4, 66, 90),
            (7.0, 0.85, 64, 96),
        ],
        8.0,
        2,
    );
    let mut c = clip(&mut p, "Lead", 0.0, 2.0, &lead);
    c.muted = true;
    p.tracks[i].clips.push(c);
    let c = clip(&mut p, "Lead", 6.0, 4.0, &lead);
    p.tracks[i].clips.push(c);
    // 7 the pad: two bars that repeat to the end, its filter automated (the lane closed).
    let i = track(&mut p, "Pad", 0x4FC6C0, native(InstrumentKind::Analog));
    let pad = [
        (0.0, 3.85, 60, 90),
        (0.0, 3.85, 67, 90),
        (0.0, 3.85, 72, 90),
        (4.0, 3.85, 57, 90),
        (4.0, 3.85, 64, 90),
        (4.0, 3.85, 69, 90),
    ];
    let mut c = clip(&mut p, "Pad", 0.0, 10.0, &pad);
    c.content_length = Some(bar(2.0));
    p.tracks[i].clips.push(c);
    let pad_track = p.tracks[i].id;
    p.tracks[i].automation_open = false;
    let own = automation(&mut p, pad_track);
    p.tracks[i].clips.push(own);
    vocal(&mut p, dir);
    // 9 the harp: three linked clips, and (last row) the pad's filter in a lane.
    let i = track(&mut p, "Arpa", 0x86B6F2, native(InstrumentKind::Fm));
    let harp: Vec<(f64, f64, u8, u8)> = (0..32)
        .map(|n| {
            let k = [0u8, 4, 7, 12, 16, 12, 7, 4][n % 8];
            (n as f64 * 0.5, 0.15, 60 + k, 92)
        })
        .collect();
    let link = LinkId(p.alloc_id());
    for (at, bars) in [(2.0, 2.0), (4.0, 2.0), (6.0, 4.0)] {
        let mut c = clip(&mut p, "Arpa", at, 4.0, &harp);
        c.length = bar(bars);
        c.link = Some(link);
        p.tracks[i].clips.push(c);
    }
    let lane = automation(&mut p, pad_track);
    p.tracks[i].clips.push(lane);
    p
}

/// The pad's filter, opening at the chorus.
fn automation(p: &mut Project, pad: TrackId) -> Clip {
    let pt = |b: f64, v: f32| AutoPoint::new(bar(b), v);
    p.make_automation_clip(
        "Corte",
        AutoTarget::Instrument {
            track: pad,
            key: "vcf.cutoff".into(),
        },
        Ticks::ZERO,
        bar(10.0),
        vec![
            pt(0.0, 0.14),
            pt(4.0, 0.24),
            pt(5.85, 0.36),
            pt(6.0, 0.60),
            pt(9.0, 0.26),
            pt(10.0, 0.2),
        ],
    )
}

/// 8 the vocal: five takes, three of them in the comp, faded, 2.5 dB down, a gap drawn in
/// its gain and two warp markers.
fn vocal(p: &mut Project, dir: &Path) {
    let i = track(p, "Voz", 0xEC9AC6, InstrumentSpec::default());
    p.tracks[i].input = Some(cantus_core::audio::TrackInput::mono(0));
    p.tracks[i].armed = true;
    let mut sources = Vec::new();
    for n in 0..5usize {
        // `BOARD5_SOFT`: the takes the "before" pictures were drawn from.
        let soft = std::env::var_os("BOARD5_SOFT").is_some();
        let (tag, loud) = if soft { ("", 0.62) } else { ("b", 0.95) };
        let path = dir.join(format!("voz-{tag}{n}.wav"));
        if !path.exists() {
            take(&path, n, loud);
        }
        let id = AudioSourceId(p.alloc_id());
        p.audio_pool.push(AudioSource {
            id,
            name: format!("Voz toma {}", n + 1),
            path: path.to_string_lossy().into_owned(),
            sample_rate: RATE,
            channels: 1,
            frames: FRAMES as u64,
            sha256: None,
            recorded: true,
        });
        let mut c = p.make_audio_clip(format!("Voz toma {}", n + 1), id, bar(2.0), bar(6.5));
        c.lane = n as u8 + 1;
        sources.push(id);
        p.tracks[i].clips.push(c);
    }
    let windows = [(2.0, 4.0, 0usize), (4.0, 6.0, 2), (6.0, 8.5, 3)];
    for (n, (from, to, source)) in windows.into_iter().enumerate() {
        let mut c = p.make_audio_clip("Voz", sources[source], bar(from), bar(to - from));
        c.offset = bar(from - 2.0);
        c.comp = true;
        let a = c.audio.as_mut().expect("audio");
        a.gain_db = -2.5;
        match n {
            0 => {
                a.fade_in = bar(0.5);
                a.fade_in_curve = FadeCurve::EqualPower;
                a.warp = Some(warp(bar(1.8)));
            }
            1 => {
                a.xfade = Ticks(240);
                let pt = |b: f64, db: f32| GainPoint {
                    tick: bar(b),
                    db,
                    tension: 0.0,
                    shape: Default::default(),
                };
                a.gain_env = Some(Box::new(GainEnvelope::new(vec![
                    pt(2.0, -30.0),
                    pt(2.3, -30.0),
                    pt(2.45, 0.0),
                    pt(4.0, 0.0),
                ])));
            }
            _ => {
                a.xfade = Ticks(240);
                a.fade_out = bar(0.5);
                a.fade_out_curve = FadeCurve::EqualPower;
                a.warp = Some(warp(bar(4.5)));
            }
        }
        p.tracks[i].clips.push(c);
    }
}

/// A warp that follows the song with one marker laid by hand at `tick`.
fn warp(tick: Ticks) -> Box<Warp> {
    let mut w = Warp::new(RATE, 120.0);
    let frame = tick.0 as f64 / Ticks::beats(1).0 as f64 * 0.5 * f64::from(RATE);
    w.markers.push(WarpMarker::at(frame, tick));
    Box::new(w)
}
