//! The demo songs, proved without ears (round 19): each one renders offline through the
//! real engine — not silent, nothing that is not a number, mastered near −14 LUFS with
//! the true peak under −1 dBTP — every track is heard, nothing lies outside the
//! song, every native instrument appears, and every song survives save and open.

use cantus_core::{InstrumentKind, InstrumentSpec, Project, Snapshot, Ticks};
use cantus_engine::{render, RenderOptions, Rendered};
use cantus_ui::demos::{self, Demo};
use std::sync::Arc;

mod measure;
use measure::{db, lufs, lufs_of, rms, true_peak_db, true_peak_of_db};

fn render_range(p: &Project, start: Ticks, end: Option<Ticks>, tail: f64) -> Rendered {
    let snap = Snapshot::compile(p, 0);
    render(
        Arc::new(snap),
        &RenderOptions {
            start,
            end,
            tail_seconds: tail,
            ..Default::default()
        },
    )
    .expect("the demo renders")
}

fn solo(p: &Project, i: usize) -> Project {
    let mut q = p.clone();
    for (j, t) in q.tracks.iter_mut().enumerate() {
        t.soloed = j == i;
    }
    q
}

/// Where a track plays: from its first clip, at most `bars` bars.
fn window(p: &Project, i: usize, bars: i64) -> (Ticks, Ticks) {
    let t = &p.tracks[i];
    // From the first note, not the first clip: an intro's clip can open on rests.
    let start = t
        .clips
        .iter()
        .filter_map(|c| c.notes.iter().map(|n| n.start).min().map(|n| c.start + n))
        .min()
        .unwrap_or(Ticks::ZERO);
    let end = t.clips.iter().map(|c| c.end()).max().unwrap_or(Ticks::ZERO);
    let bar = p.time_signature.ticks_per_bar();
    (start, end.min(start + bar * bars))
}

/// Run `f` on every demo, the demos side by side on threads (a render is the slow part).
fn each_demo(f: impl Fn(&Demo, &Project) + Sync) {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let built: Vec<(&Demo, Project)> = demos::ALL.iter().map(|d| (d, (d.build)())).collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = built
            .iter()
            .map(|(d, p)| {
                let f = &f;
                scope.spawn(move || f(d, p))
            })
            .collect();
        for h in handles {
            if let Err(e) = h.join() {
                std::panic::resume_unwind(e);
            }
        }
    });
}

/// Where each demo's whole band plays, in bars: the window its parts are measured in.
fn reference(id: &str) -> (i64, i64) {
    match id {
        "ballad" => (12, 20),
        "house" => (16, 24),
        "funk" => (12, 20),
        "lofi" => (20, 28),
        "ambient" => (16, 24),
        "trap" => (4, 12),
        "heart" => (32, 40),
        // r43:arcus-ship — the fiddle's last A part (the banjo rolling, the drones), the
        // canon's climax (every string and the continuo).
        "fiddle" => (42, 50),
        "canon" => (16, 24),
        _ => (0, 8),
    }
}

/// The numbers to mix by: `cargo test -p cantus-ui --test demos -- --ignored --nocapture
/// levels`, with `DEMO=<id>` to pick one, `FULL=1` to render the whole song too,
/// `NOPARTS=1` to leave out the parts soloed and `DRY=1` to measure with the master chain
/// out (the balance before mastering).
#[test]
#[ignore]
fn levels() {
    let only = std::env::var("DEMO").ok();
    let full = std::env::var("FULL").is_ok();
    let parts = std::env::var("NOPARTS").is_err();
    let dry = std::env::var("DRY").is_ok();
    each_demo(|d, p| {
        if only.as_deref().is_some_and(|o| o != d.id) {
            return;
        }
        let mut q = p.clone();
        q.master.fx_enabled = !dry;
        let p = &q;
        use std::fmt::Write as _;
        let mut out = String::new();
        let bar = p.time_signature.ticks_per_bar();
        let (ra, rb) = reference(d.id);
        let t0 = std::time::Instant::now();
        let r = render_range(p, bar * ra, Some(bar * rb), 0.5);
        let _ = writeln!(
            out,
            "== {} ({:.0} s): bars {ra}..{rb}: peak {:.1} dBFS, {:.1} dBTP, {:.1} LUFS (rendered in {:.1} s)",
            d.id,
            demos::seconds(p),
            db(r.peak),
            true_peak_db(&r),
            lufs(&r),
            t0.elapsed().as_secs_f64()
        );
        if full {
            let t0 = std::time::Instant::now();
            let r = render_range(p, Ticks::ZERO, None, 2.0);
            let _ = writeln!(
                out,
                "   whole song: peak {:.1} dBFS, {:.1} dBTP, {:.1} LUFS (rendered in {:.1} s)",
                db(r.peak),
                true_peak_db(&r),
                lufs(&r),
                t0.elapsed().as_secs_f64()
            );
        }
        for i in (0..p.tracks.len()).filter(|_| parts) {
            let plays = p.tracks[i]
                .clips
                .iter()
                .any(|c| c.start < bar * rb && c.end() > bar * ra);
            let (a, b) = if plays {
                (bar * ra, bar * rb)
            } else {
                window(p, i, 8)
            };
            let t1 = std::time::Instant::now();
            let r = render_range(&solo(p, i), a, Some(b), 0.5);
            let _ = writeln!(
                out,
                "  {:<12} peak {:>6.1} dBFS  rms {:>6.1} dBFS  {:>6.1} LUFS  {} ({:.1} s)",
                p.tracks[i].name,
                db(r.peak),
                db(rms(&r)),
                lufs(&r),
                if plays { "ref " } else { "own " },
                t1.elapsed().as_secs_f64(),
            );
        }
        println!("{out}");
    });
}

/// Setting the master's drive by numbers: each song rendered up to the last insert of its
/// master chain (Culmen), then Culmen run offline at drives around the one set — the
/// integrated loudness and true peak of each. `cargo test --release -p cantus-ui --test
/// demos -- --ignored --nocapture master_drive` (`DEMO=<id>` for one).
#[test]
#[ignore]
fn master_drive() {
    let only = std::env::var("DEMO").ok();
    each_demo(|d, p| {
        if only.as_deref().is_some_and(|o| o != d.id) {
            return;
        }
        let mut q = p.clone();
        let Some(last) = q.master.effects.pop() else {
            return;
        };
        if last.spec.kind != cantus_core::EffectKind::Maximizer {
            println!("{}: the master chain does not end on Culmen", d.id);
            return;
        }
        let r = render_range(&q, Ticks::ZERO, None, 2.0);
        let (sr, n) = (r.sample_rate as f32, r.frames());
        let set = last.spec.get("gain");
        let mut out = format!(
            "== {}: into Culmen {:.1} LUFS, {:.1} dBTP; drive set {set:+.1} dB\n",
            d.id,
            lufs(&r),
            true_peak_db(&r)
        );
        for step in -6..=6 {
            let g = set + step as f32 * 0.5;
            let mut spec = last.spec.clone();
            spec.set("gain", g);
            let mut c = cantus_dsp::culmen::Culmen::new(sr);
            c.set(&cantus_engine::fx::maximizer::settings(&spec));
            c.reset();
            let mut l: Vec<f32> = (0..n).map(|i| r.samples[2 * i]).collect();
            let mut rr: Vec<f32> = (0..n).map(|i| r.samples[2 * i + 1]).collect();
            for (a, b) in l.chunks_mut(512).zip(rr.chunks_mut(512)) {
                c.process(a, b);
            }
            let y: Vec<f32> = l.iter().zip(&rr).flat_map(|(a, b)| [*a, *b]).collect();
            out += &format!(
                "   drive {g:+5.1} dB: {:6.2} LUFS  {:6.2} dBTP\n",
                lufs_of(&y, 2, sr),
                true_peak_of_db(&y, 2)
            );
        }
        println!("{out}");
    });
}

#[test]
fn every_demo_renders_clean_and_at_a_sane_loudness() {
    each_demo(|d, p| {
        let r = render_range(p, Ticks::ZERO, None, 2.0);
        assert!(
            r.samples.iter().all(|x| x.is_finite()),
            "{}: a sample that is not a number",
            d.id
        );
        assert!(r.peak < 1.0, "{} clips: peak {:.2} dBFS", d.id, db(r.peak));
        assert!(
            r.peak > 0.25,
            "{} is too quiet: peak {:.1} dBFS",
            d.id,
            db(r.peak)
        );
        // Mastered for streaming (round 19: the master chain plays): near −14 LUFS, the
        // true peak under −1 dBTP by the meters' detector (a tenth of a dB of slack).
        // Round 28's showcase is mastered as a current pop single is: −12…−10 LUFS, the
        // true peak at or under −1 dBTP, and it may run to three minutes.
        let (lo, hi, ceiling, longest) = if d.id == "heart" {
            (-12.0, -10.0, -1.0, 180.0)
        } else {
            (-16.0, -12.0, -0.9, 150.0)
        };
        let l = lufs(&r);
        assert!(
            (lo..=hi).contains(&l),
            "{}: integrated loudness {l:.1} LUFS is outside {lo}…{hi}",
            d.id
        );
        let tp = true_peak_db(&r);
        eprintln!("{}: {l:.1} LUFS, {tp:.2} dBTP", d.id);
        assert!(tp <= ceiling, "{}: true peak {tp:.2} dBTP", d.id);
        let secs = demos::seconds(p);
        assert!(
            (55.0..=longest).contains(&secs),
            "{} lasts {secs:.0} s",
            d.id
        );
    });
}

#[test]
fn every_track_of_every_demo_is_heard() {
    each_demo(|d, p| {
        let bar = p.time_signature.ticks_per_bar();
        let (ra, _) = reference(d.id);
        for i in 0..p.tracks.len() {
            // r35:dancer — a dancer makes no sound (ADR 0087): seen, not heard.
            if p.tracks[i]
                .instrument
                .native()
                .is_some_and(|n| !n.kind.sounds())
            {
                continue;
            }
            // Two bars from the first note at or after the reference section (or the
            // track's first note when it only plays before it).
            let mut starts: Vec<Ticks> = p.tracks[i]
                .clips
                .iter()
                .flat_map(|c| c.notes.iter().map(move |n| c.start + n.start))
                .collect();
            starts.sort();
            let from = starts
                .iter()
                .find(|t| **t >= bar * ra)
                .or(starts.first())
                .copied()
                .unwrap_or(Ticks::ZERO);
            let a = bar * (from.0 / bar.0);
            let b = a + bar * 2;
            let r = render_range(&solo(p, i), a, Some(b), 0.3);
            assert!(
                db(rms(&r)) > -50.0 && r.peak > 0.01,
                "{}: track {} is not heard (rms {:.1} dBFS)",
                d.id,
                p.tracks[i].name,
                db(rms(&r))
            );
        }
    });
}

#[test]
fn nothing_lies_outside_the_song() {
    each_demo(|d, p| {
        let end = p.content_end();
        let lp = p.loop_region.clone().expect("a demo has its loop region");
        assert!(
            lp.end <= end && lp.start >= Ticks::ZERO,
            "{}: the loop",
            d.id
        );
        for t in &p.tracks {
            assert!(!t.clips.is_empty(), "{}: {} has no clip", d.id, t.name);
            for c in &t.clips {
                assert!(
                    c.start >= Ticks::ZERO && c.end() <= end,
                    "{}: clip {}",
                    d.id,
                    c.name
                );
                // An automation clip (round 28's showcase has them) holds points, not notes.
                if let Some(a) = &c.automation {
                    assert!(
                        a.is_valid() && !a.points.is_empty(),
                        "{}: automation clip {} on {}",
                        d.id,
                        c.name,
                        t.name
                    );
                    assert!(
                        a.points.iter().all(|pt| pt.tick <= c.length),
                        "{}: a point of {} on {} lies past its clip",
                        d.id,
                        c.name,
                        t.name
                    );
                    continue;
                }
                assert!(
                    !c.notes.is_empty(),
                    "{}: clip {} on {} is empty",
                    d.id,
                    c.name,
                    t.name
                );
                for n in &c.notes {
                    assert!(
                        n.start >= Ticks::ZERO && n.end() <= c.length,
                        "{}: a note of {} on {} leaves its clip",
                        d.id,
                        c.name,
                        t.name
                    );
                }
            }
        }
    });
}

/// A part that enters a section plays it through: no tuned part stops for two bars or more
/// inside it, whether its clip rests there or has no clip at all (a long section is a clip a
/// phrase, and a phrase with no notes gets none). (The owner, 2026-12-10, on *Morning Light*:
/// the verse is eight bars and its chart was four, so the bass, the piano and the pad fell
/// silent from bar 9 to bar 12 — and every other test here passed.) A rest that is written on
/// purpose is named below.
#[test]
fn no_part_falls_silent_inside_its_section() {
    const ON_PURPOSE: &[(&str, &str, i64)] = &[
        // The endings: the band stops and lets the last chord ring (the demo, the track, the
        // bar).
        ("funk", "Keys", 38),
        ("heart", "Bass", 76),
        ("house", "Bass", 60),
        ("trap", "808", 54),
        // The verse's second half is the voice's: the bells leave it.
        ("trap", "Bells", 28),
    ];
    let found = std::sync::Mutex::new(Vec::new());
    each_demo(|d, p| {
        let bar = p.time_signature.ticks_per_bar();
        // The sections: what every track's clips of one name cover, end to end.
        let mut spans: Vec<(&str, Ticks, Ticks)> = p
            .tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(|c| (c.name.as_str(), c.start, c.start + c.length))
            .collect();
        spans.sort();
        spans.dedup_by(|b, a| {
            let joins = a.0 == b.0 && b.1 <= a.2;
            if joins {
                a.2 = a.2.max(b.2);
            }
            joins
        });
        for t in &p.tracks {
            // A kit's fills and crashes come when they come; a dancer makes no sound.
            if t.instrument.pulsus().is_some()
                || t.instrument
                    .native()
                    .is_some_and(|n| n.kind == InstrumentKind::AcousticDrums || !n.kind.sounds())
            {
                continue;
            }
            for (name, from, to) in &spans {
                let mut notes: Vec<(Ticks, Ticks)> = t
                    .clips
                    .iter()
                    .filter(|c| !c.muted && c.automation.is_none() && c.name == *name)
                    .filter(|c| c.start >= *from && c.start < *to)
                    .flat_map(|c| {
                        let audible = c.notes.iter().filter(|n| !n.muted);
                        audible.map(|n| (c.start + n.start, c.start + n.end()))
                    })
                    .collect();
                notes.sort();
                // From the part's first note in the section: where it enters is its own.
                let Some(mut heard) = notes.first().map(|n| n.0) else {
                    continue;
                };
                let mut rests = Vec::new();
                for (start, end) in notes {
                    if start - heard >= bar * 2 {
                        rests.push((heard, start));
                    }
                    heard = heard.max(end);
                }
                if *to - heard >= bar * 2 {
                    rests.push((heard, *to));
                }
                for (a, b) in rests {
                    let at = a.0 / bar.0 + 1;
                    if !ON_PURPOSE.contains(&(d.id, t.name.as_str(), at)) {
                        found.lock().unwrap().push(format!(
                            "{}: {} rests {:.1} bars from bar {at}",
                            d.id,
                            t.name,
                            (b - a).0 as f64 / bar.0 as f64
                        ));
                    }
                }
            }
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort();
    assert!(found.is_empty(), "{found:#?}");
}

/// No two notes of a clip start together on one pitch: a doubled hit is a mistake in the
/// writing, never a sound.
#[test]
fn no_note_is_written_twice() {
    each_demo(|d, p| {
        for t in &p.tracks {
            for c in &t.clips {
                let mut seen = std::collections::HashSet::new();
                for n in &c.notes {
                    assert!(
                        seen.insert((n.start, n.pitch)),
                        "{}: {} doubles pitch {} at {:?} in {}",
                        d.id,
                        t.name,
                        n.pitch,
                        n.start,
                        c.name
                    );
                }
            }
        }
    });
}

#[test]
fn every_native_instrument_plays_in_some_demo() {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut seen = Vec::new();
    let mut pulsus = false;
    for d in demos::ALL.iter() {
        let p = (d.build)();
        pulsus |= p.tracks.iter().any(|t| t.instrument.pulsus().is_some());
        for t in &p.tracks {
            if let InstrumentSpec::Native(n) = &t.instrument {
                seen.push(n.kind);
            }
        }
    }
    // A scaffold is not in the picker, nor in a demo (round 28's Chorda was, until it
    // played). Tympanum is in the picker since round 40's close, but no demo plays it until
    // the owner has judged its sound blind (BACKLOG); the list fails once a demo does.
    // Fides (in the picker since round 41) plays the banjo and the guitar of Cedar Creek,
    // and Arcus (in the picker since 2026-11-30) leads it and the canon (r43:arcus-ship): two
    // new songs, so no earlier demo's sound moved.
    // Halitus (round 51) is in the picker, but no demo plays it until the owner has heard
    // DSP 29 in the engine (docs/round51/sax.md, "What is left" 1): the r51 integration named it.
    const NOT_YET: &[(InstrumentKind, &str)] = &[
        (
            InstrumentKind::AcousticDrums,
            "Tympanum: its sound waits for the owner's blind listening (BACKLOG)",
        ),
        (
            InstrumentKind::Reed,
            "Halitus: its sound waits for the owner's ear on DSP 29 (docs/round51/sax.md)",
        ),
    ];
    for kind in InstrumentKind::ready_kinds() {
        match NOT_YET.iter().find(|(k, _)| *k == kind) {
            Some((_, why)) => assert!(
                !seen.contains(&kind),
                "a demo plays {kind:?} now: strike it from NOT_YET ({why})"
            ),
            None => assert!(seen.contains(&kind), "no demo plays {kind:?}"),
        }
    }
    assert!(pulsus, "no demo plays Pulsus II");
}

#[test]
fn every_demo_plays_at_one_concert_pitch() {
    // Every tuned instrument of a demo at A = 440 Hz: a kind with no pitch reference (Arcus,
    // the synths) plays there, so one preset at period pitch puts its track a semitone out
    // (the canon's continuo on Chorda's baroque preset, 415 Hz, heard by the owner at 0:22).
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut out = Vec::new();
    for d in demos::ALL.iter() {
        let p = (d.build)();
        for t in &p.tracks {
            if let InstrumentSpec::Native(n) = &t.instrument {
                if n.kind.param("a4").is_some() {
                    let a4 = n.get("a4");
                    if (a4 - 440.0).abs() > 1e-3 {
                        out.push(format!(
                            "{}: {} ({:?}) at A = {a4} Hz",
                            d.id, t.name, n.kind
                        ));
                    }
                }
            }
        }
    }
    assert!(out.is_empty(), "out of concert pitch:\n{}", out.join("\n"));
}

#[test]
fn every_demo_survives_save_and_open() {
    let dir = tempfile::tempdir().unwrap();
    each_demo(|d, p| {
        let path = dir.path().join(format!("{}.cantus", d.id));
        cantus_project::save(p, &path, "test").expect("saves");
        let back = cantus_project::load(&path, true).expect("opens").project;
        assert_eq!(&back, p, "{} changed through save and open", d.id);
    });
}

// ---- the picker and the startup project ---------------------------------------------

fn app(p: Project) -> cantus_ui::CantusApp {
    cantus_ui::CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false)
}

#[test]
fn the_picker_opens_a_demo_and_asks_before_losing_work() {
    use cantus_ui::views::demos as picker;
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut a = app(cantus_ui::welcome_project());
    a.run_action(cantus_ui::keymap::Action::DemoSongs);
    assert!(a.demos.open, "the action shows the picker");

    // Nothing unsaved: the demo replaces the project at once, as New does.
    picker::request(&mut a, 1);
    assert!(!a.demos.open);
    assert_eq!(a.project().name, cantus_ui::i18n::t(demos::ALL[1].name_key));
    assert!(a.path.is_none(), "a demo opens as a new, unsaved session");
    assert!(!a.bus.can_undo(), "opening a demo is not an edit to undo");

    // Unsaved work: the picker asks, and the project stays until it is answered.
    let id = a.project().tracks[0].id;
    a.exec(cantus_core::Command::SetTrackMute { id, muted: true });
    picker::show(&mut a);
    picker::request(&mut a, 0);
    assert!(a.demos.confirm, "unsaved work is asked about");
    assert_eq!(a.project().name, cantus_ui::i18n::t(demos::ALL[1].name_key));
    // "Don't save" asks again with the question answered.
    picker::request(&mut a, 0);
    assert_eq!(a.project().name, cantus_ui::i18n::t(demos::ALL[0].name_key));
    assert!(!a.demos.open && !a.demos.confirm);
}

#[test]
fn the_startup_project_is_a_full_session_that_loops() {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let p = demos::startup_project();
    assert!(p.loop_enabled, "it loops out of the box");
    let lp = p.loop_region.clone().unwrap();
    let bars = (lp.end - lp.start).0 / p.time_signature.ticks_per_bar().0;
    assert!((8..=16).contains(&bars), "{bars} bars");
    assert!(
        p.tracks.len() >= 8,
        "a full session: {} tracks",
        p.tracks.len()
    );
    let kinds: std::collections::BTreeSet<_> = p
        .tracks
        .iter()
        .filter_map(|t| t.instrument.native().map(|n| n.kind))
        .collect();
    assert!(kinds.len() >= 4, "several native instruments: {kinds:?}");
    assert!(p.tracks.iter().any(|t| t.instrument.pulsus().is_some()));
    assert!(!p.master.effects.is_empty(), "the master chain");
    assert!(
        p.strips.iter().any(|s| !s.sends.is_empty()),
        "sends to the returns"
    );
    assert!(
        p.strips.iter().filter(|s| !s.effects.is_empty()).count() >= 6,
        "effects on the strips"
    );
    for t in &p.tracks {
        let s = p.strip(t.strip.unwrap()).unwrap();
        assert_eq!(s.name, t.name, "the strip is named after its track");
        assert!(s.color.is_some());
    }
    let r = render_range(&p, lp.start, Some(lp.end), 1.0);
    assert!(r.samples.iter().all(|x| x.is_finite()));
    assert!(r.peak < 1.0 && r.peak > 0.25, "peak {:.1} dBFS", db(r.peak));
    let l = lufs(&r);
    let tp = true_peak_db(&r);
    eprintln!("startup: {l:.1} LUFS, {tp:.2} dBTP");
    assert!((-16.0..=-11.0).contains(&l), "{l:.1} LUFS");
    assert!(tp <= -0.9, "{tp:.2} dBTP");
}

// ---- round 28's showcase: *With All Your Heart* -----------------------------------------

fn heart() -> Project {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    (demos::find("heart")
        .expect("the showcase is in the list")
        .build)()
}

/// The showcase plays what round 28 made: Chorda pedalled from the arrangement, every new
/// effect on a strip or the master where it does something, the modulators of four kinds,
/// automation on the new units, and Speculum at the end of the master chain.
#[test]
fn the_showcase_plays_round_28() {
    use cantus_core::{AutoTarget, EffectKind as K, ModKind};
    let p = heart();
    assert!(
        p.tracks.iter().any(|t| t
            .instrument
            .native()
            .is_some_and(|n| n.kind == InstrumentKind::Chorda)),
        "Chorda plays"
    );
    let slots: Vec<&cantus_core::EffectSlot> = p
        .strips
        .iter()
        .flat_map(|s| s.effects.iter())
        .chain(p.master.effects.iter())
        .collect();
    // fx:contract — the side round's five (26..31) join the showcase when their builders
    // put them in it (`demos/heart/desk.rs`); each then widens this range past its own.
    // fx:cribrum — Cribrum (26) is in it (the arp); fx:fragor — Fragor (27), the guitar;
    // fx:lapsus — Lapsus (28), the fills; fx:vetus — Vetus (29), the percussion;
    // fx:libra — Libra (30), the bass.
    // fx3:contract — wave 3's four (31..35) join when their builders put them in it.
    for kind in K::ALL[12..31].iter() {
        assert!(
            slots.iter().any(|e| e.spec.kind == *kind),
            "no {kind:?} in the showcase"
        );
    }
    assert_eq!(
        p.master.effects.last().map(|e| e.spec.kind),
        Some(K::Analyzer),
        "Speculum ends the master chain"
    );
    let tonus = slots.iter().find(|e| e.spec.kind == K::AutoTune).unwrap();
    assert_eq!(
        (
            tonus.spec.get("key"),
            tonus.spec.get("scale"),
            tonus.spec.get("speed")
        ),
        (5.0, 2.0, 0.0),
        "Tonus hard-tunes the topline to F minor"
    );
    let kinds: std::collections::BTreeSet<_> = p
        .all_modulators()
        .filter(|(_, m)| !m.routes.is_empty() && !m.muted)
        .map(|(_, m)| format!("{:?}", m.source.kind()))
        .collect();
    for k in [
        ModKind::Lfo,
        ModKind::Follower,
        ModKind::Step,
        ModKind::Random,
    ] {
        assert!(
            kinds.contains(&format!("{k:?}")),
            "no {k:?} modulator: {kinds:?}"
        );
    }
    let lanes: Vec<&AutoTarget> = p
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .filter_map(|c| c.automation.as_ref().map(|a| &a.target))
        .collect();
    assert!(
        lanes
            .iter()
            .any(|t| matches!(t, AutoTarget::Instrument { key, .. } if key == "pedal")),
        "Chorda's pedal is played from a lane"
    );
    for kind in [K::Vibrato, K::FreqShift, K::VolumeShaper, K::RingMod] {
        assert!(
            lanes.iter().any(|t| match t {
                AutoTarget::Effect { effect, .. } =>
                    slots.iter().any(|e| e.id == *effect && e.spec.kind == kind),
                _ => false,
            }),
            "no lane on {kind:?}"
        );
    }
}

/// Drive a processor as the audio callback does — the units and the automation sent as the
/// backend sends them, delay compensation as the engine asks for it, irregular blocks, the
/// events drained
/// — from `start` for `frames` frames: what playing the project live sounds like.
fn live(p: &Project, start: Ticks, frames: usize) -> Vec<f32> {
    use cantus_engine::{
        pdc, AutomationRuntime, EffectUnit, EngineEvent, EngineMessage, Processor,
    };
    const SR: f32 = 48_000.0;
    // Chorda's keyboards: model 1's and a new Chorda's (model 2's own since `DSP_VERSION` 7).
    cantus_engine::inst::chorda::ensure(Default::default(), SR);
    cantus_engine::inst::chorda::ensure(cantus_engine::inst::chorda::reference(), SR);
    let mut snap = Snapshot::compile(p, 1);
    snap.loop_region = None;
    let snap = Arc::new(snap);
    let (mut tx, rx) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (etx, mut erx) = rtrb::RingBuffer::<EngineEvent>::new(8192);
    let mut proc_ = Processor::without_midi(SR as f64, rx, etx);
    proc_.hold_parts_for(&snap); // its kits and note-effect chains (ADR 0107)
    for unit in cantus_engine::inst::units_for(&snap, SR, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
        proc_.settle();
    }
    for slot in snap.effect_slots() {
        tx.push(EngineMessage::AddEffect(Box::new(EffectUnit::new(
            slot, SR,
        ))))
        .unwrap();
        proc_.settle();
    }
    tx.push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
        .unwrap();
    tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    proc_.settle();
    while let Ok(ev) = erx.pop() {
        if let EngineEvent::PdcNeed { count, delay } = ev {
            tx.push(EngineMessage::PdcLines(pdc::lines_for(count, delay)))
                .unwrap();
            proc_.settle();
        }
    }
    tx.push(EngineMessage::Seek(start)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let mut out = Vec::with_capacity(frames * 2);
    let mut i = 0;
    while out.len() / 2 < frames {
        let n = sizes[i % sizes.len()].min(frames - out.len() / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        while erx.pop().is_ok() {}
    }
    out
}

/// The first frame where two renders differ, and by how much at most.
fn first_difference(a: &[f32], b: &[f32]) -> Option<(usize, f32)> {
    let at = a
        .iter()
        .zip(b)
        .position(|(x, y)| x.to_bits() != y.to_bits())?;
    let most = a
        .iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0f32, f32::max);
    Some((at / 2, most))
}

/// Played live, the riser, the filter build and the first chorus (bars 28–36: automation,
/// modulators, the follower, every insert) are the same samples as the offline render, to
/// the bit.
#[test]
fn the_showcase_renders_the_same_offline_and_in_real_time() {
    let p = heart();
    let bar = p.time_signature.ticks_per_bar();
    let (start, end) = (bar * 28, bar * 36);
    let offline = render_range(&p, start, Some(end), 0.0);
    let played = live(&p, start, offline.frames());
    assert_eq!(
        first_difference(&offline.samples, &played),
        None,
        "live differs from offline (frame, largest difference)"
    );
}

/// Where live and offline part, track by track (each soloed, the master chain out) and
/// with the master chain: `cargo test -p cantus-ui --test demos -- --ignored --nocapture
/// live_against_offline`.
#[test]
#[ignore]
fn live_against_offline() {
    let p = heart();
    let bar = p.time_signature.ticks_per_bar();
    let (start, end) = (bar * 28, bar * 30);
    let mut dry = p.clone();
    dry.master.fx_enabled = false;
    let mut cases: Vec<(String, Project)> = vec![
        ("all".into(), p.clone()),
        ("all, master out".into(), dry.clone()),
    ];
    for i in 0..p.tracks.len() {
        cases.push((p.tracks[i].name.clone(), solo(&dry, i)));
    }
    for (name, q) in cases {
        let offline = render_range(&q, start, Some(end), 0.0);
        let played = live(&q, start, offline.frames());
        println!(
            "{name:<16} {:?}",
            first_difference(&offline.samples, &played)
        );
    }
}

/// Tonus is heard on the topline: against the same render with its amount at 0 (the voice
/// delayed by its latency and nothing else), the hard tune that snaps the voice's glides
/// onto F minor's notes changes it by far more than a whisper.
#[test]
fn the_topline_is_hard_tuned() {
    let p = heart();
    let vox = p
        .tracks
        .iter()
        .position(|t| t.name == cantus_ui::i18n::t("demos.track.vox"))
        .expect("the vox track");
    let bar = p.time_signature.ticks_per_bar();
    let window = |q: &Project| render_range(&solo(q, vox), bar * 32, Some(bar * 34), 0.0);
    let tuned = window(&p);
    let mut untuned = p.clone();
    for s in &mut untuned.strips {
        for e in &mut s.effects {
            if e.spec.kind == cantus_core::EffectKind::AutoTune {
                e.spec.set("amount", 0.0).unwrap();
            }
        }
    }
    let plain = window(&untuned);
    let energy = |x: &[f32]| x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>();
    let diff: Vec<f32> = tuned
        .samples
        .iter()
        .zip(&plain.samples)
        .map(|(a, b)| a - b)
        .collect();
    let rel = 10.0 * (energy(&diff) / energy(&plain.samples).max(1e-12)).log10();
    eprintln!("Tonus's change to the topline: {rel:.1} dB");
    assert!(rel > -20.0, "Tonus barely touches the topline: {rel:.1} dB");
}

/// Every level a demo sets is one a command could set: a channel's trim and a strip's fader
/// within −96…+12 dB, so a user's first nudge never jumps the level to the clamp.
#[test]
fn every_level_is_one_a_command_can_set() {
    use cantus_core::{MAX_GAIN_DB, MIN_GAIN_DB};
    each_demo(|d, p| {
        for t in &p.tracks {
            assert!(
                (MIN_GAIN_DB..=MAX_GAIN_DB).contains(&t.gain_db),
                "{}: {}'s trim {} dB",
                d.id,
                t.name,
                t.gain_db
            );
        }
        for s in &p.strips {
            assert!(
                (MIN_GAIN_DB..=MAX_GAIN_DB).contains(&s.gain_db),
                "{}: strip {}'s fader {} dB",
                d.id,
                s.name,
                s.gain_db
            );
        }
    });
}

/// The picker fits a small screen at 200 % in Spanish (1366 × 768: 683 × 384 points): the
/// window stays on the screen, so its last rows (scrolled) and its buttons can be reached.
#[test]
fn the_picker_fits_a_small_screen_at_200_percent() {
    use cantus_ui::views::demos as picker;
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::Es);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let mut a = app(cantus_ui::welcome_project());
    picker::show(&mut a);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(683.0, 384.0));
    let input = || egui::RawInput {
        screen_rect: Some(screen),
        ..Default::default()
    };
    for _ in 0..4 {
        let mut out = ctx.run_ui(input(), |root| picker::frame(&mut a, root.ctx()));
        out.textures_delta.clear();
    }
    let rect = ctx
        .memory(|m| m.area_rect(picker::window_id()))
        .expect("the picker was drawn");
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    assert!(
        screen.contains_rect(rect.shrink(0.5)),
        "the picker {rect:?} leaves the screen {screen:?}"
    );
}
