//! r46:clip-make — *Clip from selection* and *Make… riser* through `CantusApp::assemble` and
//! the real engine wiring (ADR 0180): an audio range and a note selection each become a
//! clip that nulls against bouncing the same range, to the bit; a riser made of a sung
//! line ends on the next section's downbeat at its pitch within a cent, its filter opens,
//! silence after the cut to the bit; a change renders again without a gap of silence;
//! save, reload and undo exact.

use cantus_core::arrange::{Section, SectionId};
use cantus_core::make::{MakeKind, RiserSettings};
use cantus_core::*;
use cantus_engine::{render, EngineHandle, Processor, RenderOptions};
use cantus_ui::app::Files;
use cantus_ui::bounce::{Pick, Plan, Range, Then, Through};
use cantus_ui::CantusApp;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// A folder of this test's own (the data folder is shared by the binary's tests: L5).
fn dir(name: &str) -> PathBuf {
    let d = data().join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_wav(path: &Path, frames: usize, f: impl Fn(usize) -> f32) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..frames {
        w.write_sample(f(i)).unwrap();
    }
    w.finalize().unwrap();
}

fn sine(f: f64) -> impl Fn(usize) -> f32 {
    move |i| {
        (0.4 * cantus_dsp::math::sin(std::f64::consts::TAU * f * i as f64 / f64::from(RATE))) as f32
    }
}

fn noise(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(2_654_435_761) ^ 0x9e37_79b9;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    (x as f32 / u32::MAX as f32) * 0.6 - 0.3
}

fn bar(n: i64) -> Ticks {
    Ticks(Ticks::beats(4).0 * n)
}

/// A song at 120 BPM: an audio track over `file` (eight seconds, bars 1 to 4), a synth
/// with three notes, a *Chorus* section from bar 5 (tick of bar 4).
fn song(file: &Path) -> Project {
    let mut p = Project::new("clip-make");
    p.tempo_bpm = 120.0;
    let id = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id,
        name: "line".into(),
        path: file.to_string_lossy().into_owned(),
        sample_rate: RATE,
        channels: 1,
        frames: u64::from(RATE) * 8,
        sha256: None,
        recorded: false,
    });
    let mut t = p.make_track("Line");
    let c = p.make_audio_clip("line", id, Ticks::ZERO, bar(4));
    t.clips.push(c);
    p.tracks.push(t);
    let mut s = p.make_track("Synth");
    let mut c = p.make_clip("Synth", Ticks::ZERO, bar(2));
    for (i, k) in [60u8, 64, 67].iter().enumerate() {
        c.notes
            .push(p.make_note(Ticks::beats(2 * i as i64), Ticks::beats(2), *k, 100));
    }
    s.clips.push(c);
    p.tracks.push(s);
    let sid = SectionId(p.alloc_id());
    p.sections.push(Section {
        id: sid,
        start: bar(4),
        length: bar(4),
        name: "Chorus".into(),
        color: None,
    });
    p
}

fn assembled(project: Project, name: &str) -> (CantusApp, Processor, PathBuf) {
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(f64::from(RATE));
    let mut app = CantusApp::assemble(&ctx, files, None, engine, None, None, None, false);
    app.replace_project(project);
    let d = dir(name);
    app.path = Some(d.join("song.cantus"));
    // A frame first, as the app runs one after opening a song: the freeze state takes the
    // new project's epoch (a job asked before it would be dropped as the last project's).
    settle(&mut app);
    (app, proc_, d)
}

/// Frames until no render runs.
fn settle(app: &mut CantusApp) {
    let ctx = egui::Context::default();
    let t0 = Instant::now();
    loop {
        app.sync_engine();
        cantus_ui::freeze::tick(app, &ctx);
        if !app.freeze.busy() || t0.elapsed() > Duration::from_secs(120) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    cantus_ui::freeze::tick(app, &ctx);
}

/// The new track's clip's file, read whole (interleaved).
fn file_of(app: &CantusApp, track: usize) -> (Vec<f32>, Clip) {
    let p = app.project();
    let c = p.tracks[track].clips[0].clone();
    let src = p.audio_source(c.audio.as_ref().unwrap().source).unwrap();
    let path = app.engine.samples.resolve(&src.path);
    let mut r = hound::WavReader::open(path).unwrap();
    (r.samples::<f32>().map(Result::unwrap).collect(), c)
}

fn mix(app: &mut CantusApp, end: Ticks) -> Vec<f32> {
    app.sync_engine();
    let p = app.project().clone();
    let snap = app.engine.compile_for_render(&p, 1);
    let opts = RenderOptions {
        end: Some(end),
        tail_seconds: 0.0,
        ..Default::default()
    };
    render(snap, &opts).unwrap().samples
}

/// The project with its id counter set aside (ids handed out are not undone).
fn ids_aside(p: &Project) -> Project {
    let mut p = p.clone();
    p.next_id = 0;
    p
}

fn same_bits(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: lengths");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert_eq!(x.to_bits(), y.to_bits(), "{what}: sample {i}");
    }
}

#[test]
fn an_audio_range_becomes_a_clip_that_nulls_against_its_bounce_to_the_bit() {
    let d = dir("audio-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, sine(330.0));
    let (mut app, _p, _) = assembled(song(&file), "audio");
    let before = app.project().clone();
    let line = before.tracks[0].id;
    let (a, b) = (Ticks::beats(3), Ticks::beats(7));
    app.clip_from(line, Pick::Time(a, b, Then::Clip));
    settle(&mut app);
    let p = app.project().clone();
    assert_eq!(p.tracks.len(), 3, "a new track ({:?})", app.status);
    assert_eq!(
        p.tracks[0].clips, before.tracks[0].clips,
        "the original untouched"
    );
    let (copy, clip) = file_of(&app, 1);
    assert_eq!(clip.start, a, "where the selection plays");
    assert!(clip.muted, "muted: nothing plays twice (Q1)");
    // One undo step, exact.
    app.undo();
    assert_eq!(ids_aside(app.project()), ids_aside(&before));
    // The same range bounced (the source only).
    app.bounce(Plan {
        track: line,
        through: Through::Source,
        range: Range::Time(a, b),
    });
    settle(&mut app);
    let (bounced, _) = file_of(&app, 1);
    same_bits(&copy, &bounced, "audio range vs its bounce");
}

#[test]
fn a_note_selection_becomes_a_clip_that_nulls_against_its_bounce_to_the_bit() {
    let d = dir("notes-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, sine(330.0));
    let (mut app, _p, _) = assembled(song(&file), "notes");
    let synth = app.project().tracks[1].id;
    let clip = app.project().tracks[1].clips[0].clone();
    // The first two notes; the third left out.
    let picked: Vec<NoteId> = clip.notes[..2].iter().map(|n| n.id).collect();
    app.clip_from(synth, Pick::Notes(clip.id, picked, Then::Clip));
    settle(&mut app);
    let (copy, made) = file_of(&app, 2);
    assert_eq!(made.start, clip.start, "the first note's start");
    // The same: the clip with only those notes, bounced through the inserts.
    let mut alone = app.project().clone();
    alone.tracks.remove(2);
    alone.tracks[1].clips[0].notes.truncate(2);
    alone.tracks[1].clips[0].length = Ticks::beats(4);
    let (mut other, _q, _) = assembled(alone, "notes-bounce");
    other.bounce(Plan {
        track: synth,
        through: Through::Inserts,
        range: Range::Clips(vec![clip.id]),
    });
    settle(&mut other);
    let (bounced, _) = file_of(&other, 2);
    same_bits(&copy, &bounced, "note selection vs its bounce");
}

/// The instantaneous frequency at the end of `x`: its last 12 upward crossings' cycle
/// index fitted as a quadratic in time, the slope at the last sample — pinned in
/// `cantus_dsp::riser`'s tests to 0.1 cent on known glides.
fn end_freq(x: &[f32]) -> f64 {
    let mut ts = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            let (a, b) = (f64::from(x[i - 1]), f64::from(x[i]));
            ts.push((i - 1) as f64 + a / (a - b));
        }
    }
    let ts = &ts[ts.len() - 12..];
    let te = (x.len() - 1) as f64;
    let mut m = [[0.0f64; 3]; 3];
    let mut v = [0.0f64; 3];
    for (k, &t) in ts.iter().enumerate() {
        let u = (t - te) / f64::from(RATE);
        let p = [1.0, u, u * u];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += p[r] * p[c];
            }
            v[r] += p[r] * k as f64;
        }
    }
    let det = |a: [[f64; 3]; 3]| {
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    };
    let mut m1 = m;
    for r in 0..3 {
        m1[r][1] = v[r];
    }
    det(m1) / det(m)
}

fn left(x: &[f32]) -> Vec<f32> {
    x.iter().step_by(2).copied().collect()
}

fn rms_freq(x: &[f32]) -> f64 {
    let e: f64 = x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum();
    let d: f64 = x
        .windows(2)
        .map(|w| f64::from(w[1] - w[0]) * f64::from(w[1] - w[0]))
        .sum();
    cantus_dsp::math::asin(((d / e.max(1e-30)).sqrt() / 2.0).min(1.0)) * f64::from(RATE)
        / std::f64::consts::PI
}

/// The riser on the second track (made by `make_riser` over bars 1–2 of the line), the
/// line itself muted, its settings set to `r`.
fn riser_song(
    file: &Path,
    name: &str,
    r: RiserSettings,
    fall: bool,
) -> (CantusApp, Processor, PathBuf) {
    let (mut app, p, d) = assembled(song(file), name);
    let line = app.project().tracks[0].id;
    app.select_track(line);
    app.time_selection = Some((Ticks::ZERO, bar(1)));
    app.make_riser();
    let p2 = app.project().clone();
    let t = &p2.tracks[1];
    let c = &t.clips[0];
    let mut m = c.audio.as_ref().unwrap().make.clone().unwrap();
    m.kind = if fall {
        MakeKind::Downlifter(r)
    } else {
        MakeKind::Riser(r)
    };
    assert!(app.exec(Command::SetClipMake {
        track: t.id,
        clip: c.id,
        make: Some(m),
        merge: 0,
    }));
    assert!(app.exec(Command::SetTrackMute {
        id: line,
        muted: true
    }));
    let synth = app.project().tracks[2].id;
    assert!(app.exec(Command::SetTrackMute {
        id: synth,
        muted: true
    }));
    cantus_ui::views::clip_make_panel::close();
    (app, p, d)
}

#[test]
fn a_riser_ends_on_the_next_section_at_its_pitch_with_silence_after_the_cut() {
    let d = dir("riser-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, sine(440.0));
    let r = RiserSettings {
        semitones: 12.0,
        tension: 0.6,
        filter_from_hz: cantus_dsp::riser::OPEN_HZ,
        reverb: 0.0,
        delay: 0.0,
        width: 1.0,
        level_from_db: 0.0,
        silence_beats: 1.0,
        ..RiserSettings::default()
    };
    let (mut app, _p, _) = riser_song(&file, "riser", r, false);
    let c = app.project().tracks[1].clips[0].clone();
    assert_eq!(c.end(), bar(4), "it ends on the Chorus's downbeat");
    assert_eq!(c.length, bar(2), "two bars (Q2)");
    let out = mix(&mut app, bar(4));
    let l = left(&out);
    // Bars 3–4 at 120 BPM: frames 192 000 to 384 000; the beat before the end silent.
    let (start, end) = (192_000usize, 384_000usize);
    let quiet = end - 24_000;
    assert!(
        l[quiet..end].iter().all(|v| v.to_bits() == 0),
        "silence after the cut, to the bit"
    );
    let ramp = (cantus_dsp::riser::CUT_RAMP_S * f64::from(RATE)).round() as usize;
    let f = end_freq(&l[start..quiet - ramp - 1]);
    let cents = 1200.0 * cantus_dsp::math::log2(f / 880.0);
    assert!(
        cents.abs() < 1.0,
        "the pitch at the cut: {f} Hz, {cents} cents"
    );
}

#[test]
fn a_risers_filter_opens_and_a_change_renders_again_without_silence() {
    let d = dir("filter-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, noise);
    let r = RiserSettings {
        semitones: 0.0,
        filter_from_hz: 250.0,
        reverb: 0.0,
        delay: 0.0,
        width: 1.0,
        level_from_db: 0.0,
        ..RiserSettings::default()
    };
    let (mut app, _p, d) = riser_song(&file, "filter", r.clone(), false);
    let out = left(&mix(&mut app, bar(4)));
    let q = 48_000;
    let (a, b) = (
        rms_freq(&out[192_000..192_000 + q]),
        rms_freq(&out[384_000 - 2 * q..384_000 - q]),
    );
    assert!(b > 4.0 * a, "the filter opens: {a} → {b} Hz");
    // A change: renders on the worker; meanwhile the clip plays its last render.
    app.engine.samples.set_pitch_background(true);
    let p = app.project().clone();
    let t = &p.tracks[1];
    let c = &t.clips[0];
    let mut m = c.audio.as_ref().unwrap().make.clone().unwrap();
    m.kind.riser_mut().expect("a riser").semitones = 7.0;
    app.exec(Command::SetClipMake {
        track: t.id,
        clip: c.id,
        make: Some(m),
        merge: 0,
    });
    let p = app.project().clone();
    let snap = app.engine.compile(&p, 2);
    let piece = snap
        .tracks
        .iter()
        .flat_map(|t| t.audio.iter())
        .find(|a| a.clip == c.id)
        .expect("the riser in the snapshot");
    assert!(piece.data.is_some(), "never silence while it renders");
    assert!(
        app.engine.samples.make_pending() > 0 || !piece.data.as_ref().unwrap().frames.is_empty()
    );
    // Save, reload: the same settings; undo: as before, exact.
    let path = d.join("song.cantus");
    cantus_project::save(&p, &path, "test").unwrap();
    let back = cantus_project::load(&path, true).unwrap().project;
    assert_eq!(back.tracks[1].clips[0].audio, p.tracks[1].clips[0].audio);
    let before = app.project().clone();
    app.undo();
    app.redo();
    assert_eq!(ids_aside(app.project()), ids_aside(&before));
}

#[test]
fn a_downlifter_falls_to_its_depth_and_its_filter_closes() {
    let d = dir("down-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, sine(440.0));
    let r = RiserSettings {
        semitones: 12.0,
        tension: 0.3,
        filter_from_hz: cantus_dsp::riser::OPEN_HZ,
        reverb: 0.0,
        delay: 0.0,
        width: 1.0,
        level_from_db: 0.0,
        ..RiserSettings::default()
    };
    let (mut app, _p, _) = riser_song(&file, "down", r, true);
    let l = left(&mix(&mut app, bar(4)));
    let ramp = (cantus_dsp::riser::CUT_RAMP_S * f64::from(RATE)).round() as usize;
    let f = end_freq(&l[192_000..384_000 - ramp - 1]);
    let cents = 1200.0 * cantus_dsp::math::log2(f / 220.0);
    assert!(
        cents.abs() < 1.0,
        "the pitch at the cut: {f} Hz, {cents} cents"
    );
    // On noise its filter closes (from open to 250 Hz): its last half second against its first.
    let n = d.join("noise.wav");
    write_wav(&n, RATE as usize * 8, noise);
    let r = RiserSettings {
        semitones: 0.0,
        filter_from_hz: 250.0,
        reverb: 0.0,
        delay: 0.0,
        width: 1.0,
        level_from_db: 0.0,
        ..RiserSettings::default()
    };
    let (mut app, _p, _) = riser_song(&n, "down-noise", r, true);
    let out = left(&mix(&mut app, bar(4)));
    let q = 48_000;
    let (a, b) = (
        rms_freq(&out[192_000..192_000 + q]),
        rms_freq(&out[384_000 - q / 2..384_000 - 100]),
    );
    assert!(a > 4.0 * b, "the filter closes: {a} → {b} Hz");
}

// --- r46:clip-make — the other generators, each made the way a user makes it (ADR 0180 §6) --

/// The line's clip made into `kind` over `sel` (a plain window: the file read where it is),
/// laid as the panel's tab lays it; the panel closed. Returns the made track's index.
fn made_kind(app: &mut CantusApp, sel: (Ticks, Ticks), kind: MakeKind, bars: u32) -> usize {
    let line = app.project().tracks[0].id;
    app.select_track(line);
    app.time_selection = Some(sel);
    app.make_riser();
    cantus_ui::views::clip_make_panel::close();
    let t = app.project().tracks[1].id;
    let c = app.project().tracks[1].clips[0].id;
    assert!(cantus_ui::clip_make::lay_kind(
        app,
        t,
        c,
        cantus_core::make::Aim::Section,
        kind,
        bars,
        None
    ));
    // Heard as the user hears it: a kind laid where the selection plays starts muted (the
    // owner's C10), and a click on its M unmutes it.
    if app.project().tracks[1].clips[0].muted {
        app.exec(Command::SetClipMute {
            track: t,
            clip: c,
            muted: false,
        });
    }
    1
}

/// The owner's C10 (2026-12-07): a reverse, a tape stop or a reverse swell is laid where the
/// selection plays, so it starts muted and nothing plays twice; a riser, a downlifter or a
/// stutter goes before the next section and sounds at once. Back to a riser, it sounds again.
#[test]
fn a_kind_laid_where_the_selection_plays_starts_muted() {
    let d = dir("muted-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, noise);
    let (mut app, _p, _) = assembled(song(&file), "muted");
    let line = app.project().tracks[0].id;
    app.select_track(line);
    app.time_selection = Some((Ticks::ZERO, bar(1)));
    app.make_riser();
    cantus_ui::views::clip_make_panel::close();
    let t = app.project().tracks[1].id;
    let c = app.project().tracks[1].clips[0].id;
    let muted = |app: &CantusApp| app.project().tracks[1].clips[0].muted;
    assert!(!muted(&app), "a riser sounds at once");
    let lay = |app: &mut CantusApp, kind: MakeKind| {
        assert!(cantus_ui::clip_make::lay_kind(
            app,
            t,
            c,
            cantus_core::make::Aim::Section,
            kind,
            1,
            None
        ));
    };
    for (kind, word) in [
        (MakeKind::Reverse, "a reverse"),
        (MakeKind::TapeStop(Default::default()), "a tape stop"),
        (
            MakeKind::Swell(cantus_core::make::SwellSettings::default()),
            "a reverse swell",
        ),
    ] {
        lay(&mut app, cantus_ui::clip_make::default_riser());
        assert!(!muted(&app), "back to a riser, before {word}");
        lay(&mut app, kind);
        assert!(muted(&app), "{word} starts muted");
        // One undo step: the place, the make and the mute together.
        app.undo();
        assert!(
            !muted(&app),
            "{word}: one undo gives the riser back, sounding"
        );
        app.redo();
        assert!(muted(&app));
        // Unmuted by the user, another window-long kind keeps it as the user left it.
        app.exec(Command::SetClipMute {
            track: t,
            clip: c,
            muted: false,
        });
        lay(&mut app, MakeKind::Reverse);
        assert!(!muted(&app), "{word} → a reverse: the user's unmute kept");
    }
}

/// The mix with only track `alone` sounding (the others muted, then put back).
fn mix_alone(app: &mut CantusApp, alone: usize, end: Ticks) -> Vec<f32> {
    let ids: Vec<(TrackId, bool)> = app
        .project()
        .tracks
        .iter()
        .map(|t| (t.id, t.muted))
        .collect();
    for (i, (id, _)) in ids.iter().enumerate() {
        app.exec(Command::SetTrackMute {
            id: *id,
            muted: i != alone,
        });
    }
    let out = left(&mix(app, end));
    for (id, was) in ids {
        app.exec(Command::SetTrackMute { id, muted: was });
    }
    out
}

#[test]
fn a_reverse_swell_rises_into_the_onset_and_the_note_plays_dry() {
    let d = dir("swell-src");
    let file = d.join("line.wav");
    // A note on bar 2's downbeat (frame 96 000), decaying.
    write_wav(&file, RATE as usize * 8, |i| {
        if i < 96_000 {
            0.0
        } else {
            let t = (i - 96_000) as f64 / f64::from(RATE);
            (0.5 * cantus_dsp::math::sin(std::f64::consts::TAU * 330.0 * t)
                * cantus_dsp::math::exp(-t * 2.0)) as f32
        }
    });
    let (mut app, _p, _) = assembled(song(&file), "swell");
    let i = made_kind(
        &mut app,
        (bar(1), bar(2)),
        MakeKind::Swell(cantus_core::make::SwellSettings::default()),
        1,
    );
    let c = app.project().tracks[i].clips[0].clone();
    // Two beats of tail before the note's onset, then the note.
    assert_eq!(
        c.start,
        bar(1) - Ticks::beats(2),
        "the tail before the onset"
    );
    let made = mix_alone(&mut app, i, bar(3));
    let orig = mix_alone(&mut app, 0, bar(3));
    for f in 96_000..192_000 {
        assert_eq!(
            made[f].to_bits(),
            orig[f].to_bits(),
            "the note dry, frame {f}"
        );
    }
    let rms = |x: &[f32]| {
        (x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / x.len() as f64).sqrt()
    };
    let (early, late) = (rms(&made[48_000..52_800]), rms(&made[91_200..96_000]));
    assert!(
        late > 3.0 * early && late > 1e-3,
        "the tail rises into the onset: {early} → {late}"
    );
}

#[test]
fn a_reverse_is_the_window_backwards_to_the_bit() {
    let d = dir("reverse-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, noise);
    let (mut app, _p, _) = assembled(song(&file), "reverse");
    let i = made_kind(&mut app, (Ticks::ZERO, bar(1)), MakeKind::Reverse, 1);
    let c = app.project().tracks[i].clips[0].clone();
    assert_eq!(c.start, Ticks::ZERO, "where the selection plays");
    let made = mix_alone(&mut app, i, bar(1));
    let orig = mix_alone(&mut app, 0, bar(1));
    for f in 0..96_000 {
        assert_eq!(
            made[f].to_bits(),
            orig[96_000 - 1 - f].to_bits(),
            "frame {f}"
        );
    }
}

#[test]
fn a_tape_stop_plays_the_window_then_falls_to_its_depth_where_set() {
    let d = dir("stop-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, sine(440.0));
    let (mut app, _p, _) = assembled(song(&file), "stop");
    let stop = cantus_core::make::TapeStopSettings {
        beats: 2.0,
        depth: -12.0,
        tension: 0.0,
    };
    let i = made_kind(&mut app, (Ticks::ZERO, bar(2)), MakeKind::TapeStop(stop), 1);
    let c = app.project().tracks[i].clips[0].clone();
    assert_eq!(
        (c.start, c.end().0 / Ticks::beats(1).0),
        (Ticks::ZERO, 8),
        "two bars, where set"
    );
    let made = mix_alone(&mut app, i, bar(2));
    let orig = mix_alone(&mut app, 0, bar(2));
    // As it is until the stop's two beats, to the bit.
    for f in 0..144_000 {
        assert_eq!(made[f].to_bits(), orig[f].to_bits(), "frame {f}");
    }
    // At the stop: an octave down, within a cent.
    let f = end_freq(&made[..192_000]);
    let cents = 1200.0 * cantus_dsp::math::log2(f / 220.0);
    assert!(cents.abs() < 1.0, "at the stop: {f} Hz, {cents} cents");
}

#[test]
fn a_stutter_repeats_the_slice_on_its_grid_gated_ending_on_the_chorus() {
    let d = dir("stutter-src");
    let file = d.join("line.wav");
    write_wav(&file, RATE as usize * 8, noise);
    let (mut app, _p, _) = assembled(song(&file), "stutter");
    let st = cantus_core::make::StutterSettings {
        start_beats: 1.0,
        steps: 4,
        gate: 0.5,
        level_from_db: 0.0,
    };
    let i = made_kind(
        &mut app,
        (Ticks::ZERO, bar(1)),
        MakeKind::Stutter(st.clone()),
        1,
    );
    let c = app.project().tracks[i].clips[0].clone();
    assert_eq!(
        (c.start, c.end()),
        (bar(3), bar(4)),
        "one bar, ending on the Chorus"
    );
    let made = mix_alone(&mut app, i, bar(4));
    let orig = mix_alone(&mut app, 0, bar(1));
    let at0 = 288_000usize;
    let grid = cantus_dsp::makes::stutter_grid(&st.dsp(), 96_000, 24_000.0);
    assert_eq!(
        grid.iter().map(|g| g.2).collect::<Vec<_>>(),
        vec![24_000, 12_000, 6_000, 3_000]
    );
    for (from, to, step) in grid {
        let mut s = from;
        while s < to {
            for k in 0..step.min(to - s) {
                let want = if k < step / 2 { orig[k] } else { 0.0 };
                assert_eq!(
                    made[at0 + s + k].to_bits(),
                    want.to_bits(),
                    "frame {}",
                    s + k
                );
            }
            s += step;
        }
    }
}

#[test]
fn a_users_preset_survives_a_restart() {
    use cantus_core::make::{Kind, UserPreset};
    // The test's data folder first: never the user's own.
    let _ = data();
    let dir = cantus_ui::clip_make_presets::dir();
    assert!(dir.starts_with(data()), "{dir:?}");
    let name = format!("e2e {}", std::process::id());
    let made = MakeKind::TapeStop(cantus_core::make::TapeStopSettings {
        beats: 3.0,
        ..Default::default()
    });
    {
        let d = dir.clone();
        let (_app, _p, _) = assembled(Project::new("a"), "preset-a");
        cantus_ui::clip_make_presets::save(
            &d,
            UserPreset {
                name: name.clone(),
                bars: 1,
                make: made.clone(),
            },
        )
        .unwrap();
    }
    // A second session reads the same data folder.
    let (_app, _p, _) = assembled(Project::new("b"), "preset-b");
    let back =
        cantus_ui::clip_make_presets::load(&cantus_ui::clip_make_presets::dir(), Kind::TapeStop);
    assert!(back.iter().any(|p| p.name == name && p.make == made));
}
