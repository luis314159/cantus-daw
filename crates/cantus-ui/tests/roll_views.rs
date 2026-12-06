//! r45:roll-views — the other views of the same notes (ADR 0172), end to end through
//! `CantusApp::assemble` and the real wiring: a guitar part written in the roll reads as tab
//! and as a score with its techniques, and an edit in the tab is the same edit in the roll
//! (one undo step); a drum part shows its named rows; a MuseScore file's techniques come in
//! and go out again; a key-switched recording keeps its techniques.

mod support;

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::tab_view::{self, Label};
use cantus_ui::CantusApp;
use std::path::Path;
use std::sync::OnceLock;

fn data() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

fn assembled(project: Option<Project>) -> CantusApp {
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, project, engine, None, None, None, false)
}

/// A note's techniques and their values, as the parts below write them.
type Techs = &'static [(TechId, i16)];

fn with(ids: &[(TechId, i16)]) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for (id, v) in ids {
        n = n.with(Tech::with(*id, *v));
    }
    n.non_empty()
}

/// A guitar part on Exemplar's built-in pluck: an E major chord strummed down, two
/// palm-muted E2s, a dead note, a harmonic E5, a bend.
fn guitar() -> Project {
    let mut p = Project::new("Guitar");
    let mut t = p.make_track("Guitar");
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert("z0.gen".into(), 7.0);
    t.instrument = InstrumentSpec::Native(spec);
    let mut c = p.make_clip("Riff", Ticks::ZERO, Ticks::beats(8));
    for (i, k) in [40u8, 47, 52, 56, 59, 64].iter().enumerate() {
        let mut n = p.make_note(Ticks(i as i64 * 6), Ticks::QUARTER, *k, 100);
        let mut t = NoteTech::EMPTY;
        t.dir = Some(Bow::Down);
        n.tech = Some(t);
        c.notes.push(n);
    }
    let line: &[(i64, u8, Techs)] = &[
        (2, 40, &[(tech::PALM_MUTE, 0)]),
        (3, 40, &[(tech::PALM_MUTE, 0)]),
        (4, 40, &[(tech::DEAD_NOTE, 0)]),
        (5, 76, &[(tech::HARMONIC, 0)]),
        (6, 69, &[(tech::BEND, 200)]),
    ];
    for &(at, key, ids) in line {
        let mut n = p.make_note(Ticks(at * PPQ / 2), Ticks(PPQ / 2), key, 96);
        n.tech = with(ids);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn first(a: &CantusApp) -> (TrackId, ClipId) {
    let t = &a.project().tracks[0];
    (t.id, t.clips[0].id)
}

#[test]
fn a_guitar_part_reads_as_tab_and_as_a_score_with_its_techniques() {
    let mut a = assembled(Some(guitar()));
    let (t, c) = first(&a);
    a.select_clip(t, c);
    assert!(tab_view::offered(&a, t), "a plucked string offers the tab");
    assert!(tab_view::is_open(&a, t), "and opens it by itself");
    let tuning = tab_view::tuning_of(&a, t).unwrap();
    let cells = tab_view::cells(&tuning, a.project().track(t).unwrap().clip(c).unwrap());
    let at = |k: u8| {
        cells
            .iter()
            .filter(|x| x.pitch == k)
            .map(|x| (x.string, x.label))
            .collect::<Vec<_>>()
    };
    // The open E chord as guitarists finger it.
    assert_eq!(at(47), vec![(5, Label::Fret(2))]);
    assert_eq!(at(56), vec![(3, Label::Fret(1))]);
    assert!(at(40).contains(&(6, Label::Dead)), "the dead note's x");
    assert_eq!(
        at(76),
        vec![(1, Label::Harmonic(12))],
        "<12> on the first string"
    );
    assert_eq!(at(69), vec![(1, Label::Fret(5))]);
    // The score: MusicXML from the app carries the techniques, the strings and the frets.
    let xml = cantus_ui::score::musicxml(&a, cantus_ui::score::Scope::Track(t));
    for el in [
        "<other-technical>palm mute</other-technical>",
        "<notehead>x</notehead>",
        "<harmonic><natural/></harmonic>",
        "<bend><bend-alter>2</bend-alter></bend>",
        "<arpeggiate direction=\"up\"/>",
        "<string>5</string><fret>2</fret>",
        "<staff-tuning line=\"1\">",
    ] {
        assert!(xml.contains(el), "{el} in:\n{xml}");
    }
    // The engraving: x heads, the harmonic's circle, the arpeggio, P.M. and the bend's words.
    let score = cantus_ui::score::score_of(&a, cantus_ui::score::Scope::Track(t));
    let e = cantus_score::engrave(
        &score,
        &cantus_score::LayoutOptions {
            format: cantus_score::Format::Continuous,
            text: cantus_score::text::TextMeasure::new(None),
            header: false,
        },
    );
    let list = &e.pages[0].list;
    let glyph = |g: cantus_score::Glyph| {
        list.items
            .iter()
            .any(|i| matches!(i, cantus_score::Item::Glyph { glyph, .. } if *glyph == g))
    };
    let words = |w: &str| {
        list.items
            .iter()
            .any(|i| matches!(i, cantus_score::Item::Text { text, .. } if text == w))
    };
    assert!(
        glyph(cantus_score::Glyph::NoteheadXHalf) || glyph(cantus_score::Glyph::NoteheadXBlack)
    );
    assert!(glyph(cantus_score::Glyph::StringsHarmonic));
    assert!(glyph(cantus_score::Glyph::ArpeggiatoUp));
    assert!(words("P.M."));
    // r45:tab-staff — with its tablature under it (a guitar's default) the bend's amount is
    // the tab's arrow's, written once.
    assert!(words("full"));
}

#[test]
fn an_edit_in_the_tab_is_the_same_edit_in_the_roll_one_undo_step() {
    let mut a = assembled(Some(guitar()));
    let (t, c) = first(&a);
    a.select_clip(t, c);
    let bend = a.project().tracks[0].clips[0]
        .notes
        .iter()
        .find(|n| n.pitch == 69)
        .unwrap()
        .clone();
    a.selected_notes = vec![bend.id];
    let history = a.bus.history().len();
    // "1" then "2": the 12th fret of its string (the first), one undo step.
    tab_view::refret_selected(&mut a, 1);
    tab_view::refret_selected(&mut a, 12);
    let n = a.project().tracks[0].clips[0]
        .notes
        .iter()
        .find(|n| n.id == bend.id)
        .unwrap()
        .clone();
    assert_eq!(n.pitch, 76, "E4 + 12 frets");
    assert_eq!(n.tech.unwrap().string, Some(1), "the string is written");
    assert!(n.tech.unwrap().has(tech::BEND), "its techniques kept");
    assert_eq!(a.bus.history().len(), history + 1, "one undo step");
    // The roll sees the same note: the same id, the new pitch.
    assert_eq!(a.selected_notes, vec![bend.id]);
    a.undo();
    let back = a.project().tracks[0].clips[0]
        .notes
        .iter()
        .find(|n| n.id == bend.id)
        .unwrap()
        .clone();
    assert_eq!(back, bend);
}

#[test]
fn a_drum_part_shows_only_its_named_rows() {
    let mut p = Project::new("Drums");
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    // fix-ui (review B-H1): a part of four pieces or more shows its used rows; fewer, the
    // kit's standard pieces too (roll_fix_ui.rs).
    for k in [36u8, 38, 42, 42, 36, 49] {
        c.notes.push(p.make_note(Ticks::ZERO, Ticks(120), k, 100));
    }
    t.clips.push(c);
    p.tracks.push(t);
    let mut a = assembled(Some(p));
    let (t, c) = first(&a);
    let track = a.project().track(t).unwrap().clone();
    let clip = track.clip(c).unwrap();
    let rows = cantus_ui::views::drum_grid::axis_rows(&track, clip, &[]).unwrap();
    // fix-ui (review N3): the kit's twelve standard pieces, the used ones among them.
    assert_eq!(rows.len(), 12, "the standard pieces: {rows:?}");
    assert_eq!(rows[0].0, 36);
    // Tympanum's own names, from its kit and its editor's locale keys (ADR 0172).
    assert_eq!(rows[0].1, "Kick · Centre", "{rows:?}");
    // All rows: every General MIDI name, as a setting (one undo step).
    let mut st = track.score.clone();
    st.all_rows = true;
    a.set_track_score(t, st);
    let track = a.project().track(t).unwrap().clone();
    let rows = cantus_ui::views::drum_grid::axis_rows(&track, track.clip(c).unwrap(), &[]).unwrap();
    assert!(rows.len() >= 40, "every named key: {}", rows.len());
    // A keyboard stays a keyboard.
    let g = assembled(Some(Project::new("Empty")));
    let tr = &g.project().tracks;
    assert!(tr.is_empty() || !cantus_ui::views::drum_grid::is_kit(&tr[0]));
}

#[test]
fn a_musescore_file_with_techniques_imports_and_exports_without_losing_them() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cantus-score/tests/outside/testHammerPull.xml");
    let src = std::fs::read_to_string(&path).unwrap();
    let mut a = assembled(Some(Project::new("Import")));
    assert!(a.import_musicxml_from(&path), "the import ran");
    let track = a.project().tracks.last().unwrap().clone();
    let notes = &track.clips[0].notes;
    let count = |id| {
        notes
            .iter()
            .filter(|n| n.tech.is_some_and(|t| t.has(id)))
            .count()
    };
    // One of each, written on the staff and on its tab: read once.
    assert_eq!(count(tech::HAMMER_ON), 1);
    assert_eq!(count(tech::PULL_OFF), 1);
    let strings = notes
        .iter()
        .filter(|n| n.tech.and_then(|t| t.string).is_some())
        .count();
    assert_eq!(strings, src.matches("<string>").count());
    // Out again: every hammer-on and pull-off, start and stop, and every named string —
    // r45:tab-staff: twice, as the file had them, on the staff and on its linked tab (the
    // import keeps «Pentagrama + tablatura»).
    let xml = cantus_ui::score::musicxml(&a, cantus_ui::score::Scope::Track(track.id));
    assert!(xml.contains("<staves>2</staves>"));
    for (el, n) in [
        ("<hammer-on number=\"1\" type=\"start\"/>", 2),
        ("<hammer-on number=\"1\" type=\"stop\"/>", 2),
        ("<pull-off number=\"1\" type=\"start\"/>", 2),
        ("<pull-off number=\"1\" type=\"stop\"/>", 2),
    ] {
        assert_eq!(xml.matches(el).count(), n, "{el} in:\n{xml}");
    }
    assert!(xml.matches("<string>").count() >= strings);
}

#[test]
fn a_key_switched_recording_keeps_its_techniques() {
    use cantus_core::notation::{LiveKey, LiveTech};
    let mut a = assembled(Some(guitar()));
    let (t, c) = first(&a);
    a.select_clip(t, c);
    let mut st = a.project().track(t).unwrap().score.clone();
    st.live = Some(LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: None,
    });
    a.set_track_score(t, st);
    let before = a.project().track(t).unwrap().clip(c).unwrap().notes.len();
    a.start_recording();
    assert!(a.is_recording());
    let ev = |tick: i64, pitch: u8, vel: u8| cantus_engine::NoteInput {
        track: t,
        tick: Ticks(tick),
        pitch,
        velocity: vel,
        release: 0,
    };
    a.ingest_note_inputs(vec![
        ev(960, 25, 100),
        ev(970, 25, 0),
        ev(1920, 50, 100),
        ev(2400, 50, 0),
        ev(2880, 24, 100),
        ev(2890, 24, 0),
        ev(3840, 52, 100),
        ev(4320, 52, 0),
    ]);
    a.stop_recording();
    let notes = &a.project().track(t).unwrap().clip(c).unwrap().notes;
    assert_eq!(notes.len(), before + 2, "the zone's keys are not recorded");
    let rec = |k: u8, at: i64| {
        notes
            .iter()
            .find(|n| n.pitch == k && n.start == Ticks(at))
            .unwrap()
    };
    assert_eq!(rec(50, 1920).tech, Some(NoteTech::of(tech::PALM_MUTE)));
    assert_eq!(rec(52, 3840).tech, None, "the ordinario key cleared it");
}

#[test]
fn the_mcp_tools_read_and_set_techniques() {
    use cantus_mcp::client::TestClient;
    use cantus_mcp::Answer;
    use serde_json::{json, Value};
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut app = assembled(Some(guitar()));
    let ctx = egui::Context::default();
    cantus_ui::ai_mcp::wire_with(&mut app, &ctx, cantus_ui::ai_mcp::catalog::app());
    let mut client = TestClient::legacy(app.ai.server().unwrap().clone(), "2025-11-25");
    let mut call = |app: &mut CantusApp, name: &str, args: Value| {
        let r = client.call_tool(name, args.clone(), &mut || {
            cantus_ui::ai_mcp::pump(app);
            if let Some(agents) = app.ai.agents_mut() {
                let ids: Vec<u64> = agents.asks().map(|x| x.id).collect();
                for id in ids {
                    agents.answer(id, Answer::Allow);
                }
            }
        });
        (
            r.is_error,
            r.text.clone(),
            r.structured.unwrap_or(Value::Null),
        )
    };
    let (t, c) = first(&app);
    let (err, text, prof) = call(&mut app, "get_play_profile", json!({"track_id": t.0}));
    assert!(!err, "{text}");
    assert_eq!(prof["family"], "plucked");
    assert_eq!(prof["strings"], 6);
    assert!(prof["techniques"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["name"] == "palm_mute"));
    let (err, text, got) = call(&mut app, "get_note_techniques", json!({"clip_id": c.0}));
    assert!(!err, "{text}");
    let notes = got["notes"].as_array().unwrap();
    let bend = notes.iter().find(|n| n["pitch"] == 69).unwrap();
    assert_eq!(bend["tech"], json!(["bend=200"]));
    assert_eq!(
        (bend["string"].clone(), bend["fret"].clone()),
        (json!(1), json!(5))
    );
    let id = bend["id"].as_u64().unwrap();
    // Set: palm mute and a down stroke on the third string, then read it back.
    let (err, text, _) = call(
        &mut app,
        "set_note_techniques",
        json!({"clip_id": c.0, "notes": [{"note_id": id, "tech": ["palm_mute", "dir.down", "string.3"]}]}),
    );
    assert!(!err, "{text}");
    let (_, _, got) = call(&mut app, "get_note_techniques", json!({"clip_id": c.0}));
    let n = got["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .unwrap()
        .clone();
    assert_eq!(n["tech"], json!(["palm_mute", "dir.down", "string.3"]));
    // A technique the guitar does not play is refused, naming what it does.
    let (err, text, _) = call(
        &mut app,
        "set_note_techniques",
        json!({"clip_id": c.0, "notes": [{"note_id": id, "tech": ["pizzicato"]}]}),
    );
    assert!(err && text.contains("palm_mute"), "{text}");
}

#[test]
fn a_cubase_expression_map_becomes_the_tracks_techniques_and_live_zone() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cantus-project/tests/outside/symseries-cello.expressionmap");
    let mut a = assembled(Some(guitar()));
    let (t, _) = first(&a);
    let history = a.bus.history().len();
    assert!(a.import_expression_map_from(t, &path));
    assert_eq!(a.bus.history().len(), history + 1, "one undo step");
    let tr = a.project().track(t).unwrap();
    let map = tr.tech_map.as_ref().expect("the map");
    assert!(map.entries.iter().any(|e| e.tech == tech::PIZZICATO));
    assert_eq!(map.hidden_keys, Some((24, 31)));
    assert!(tr.score.live.as_ref().is_some_and(|l| l.keys.len() == 8));
    a.undo();
    assert!(a.project().track(t).unwrap().tech_map.is_none());
}

/// The app with its manual processor, to hear what the engine plays.
fn assembled_heard(project: Project) -> (CantusApp, cantus_engine::Processor) {
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
    (app, proc_)
}

/// `blocks` blocks of 256 frames through the processor; the loudest sample.
fn heard(proc_: &mut cantus_engine::Processor, blocks: usize) -> f32 {
    let mut peak = 0f32;
    for _ in 0..blocks {
        let mut buf = vec![0f32; 512];
        proc_.process(&mut buf, 2);
        peak = buf.iter().fold(peak, |m, v| m.max(v.abs()));
    }
    peak
}

/// The live zone's keys never sound, live or recorded; the note played after one carries
/// the technique it chose — in the take, and on its way to the instrument.
#[test]
fn a_key_of_the_live_zone_is_silent_and_the_next_note_carries_its_technique() {
    use cantus_core::notation::{LiveKey, LiveTech};
    let mut p = guitar();
    // Only the live notes: the riff's notes would sound under the recording.
    p.tracks[0].clips[0].notes.clear();
    let (mut app, mut proc_) = assembled_heard(p);
    let (t, c) = first(&app);
    app.select_clip(t, c);
    let mut st = app.project().track(t).unwrap().score.clone();
    st.live = Some(LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: None,
    });
    app.set_track_score(t, st);
    app.sync_engine();
    app.engine.set_live_track(Some(t));
    heard(&mut proc_, 8);
    // C#1, the zone's palm mute: silence.
    app.engine.note_on(t, 25, 110);
    let zone = heard(&mut proc_, 40);
    app.engine.note_off(t, 25);
    heard(&mut proc_, 8);
    assert!(zone < 1e-6, "the zone's key sounded: {zone}");
    // An E3 after it sounds (with the palm mute the zone chose).
    app.engine.note_on(t, 52, 110);
    let played = heard(&mut proc_, 40);
    app.engine.note_off(t, 52);
    heard(&mut proc_, 40);
    assert!(played > 1e-3, "the played note is heard: {played}");
    // Recorded: the zone's key leaves no note; the note after it carries palm mute.
    let before = app.project().track(t).unwrap().clip(c).unwrap().notes.len();
    app.start_recording();
    app.sync_engine();
    heard(&mut proc_, 16);
    app.engine.note_on(t, 25, 110);
    heard(&mut proc_, 8);
    app.engine.note_off(t, 25);
    heard(&mut proc_, 8);
    app.engine.note_on(t, 55, 100);
    heard(&mut proc_, 40);
    app.engine.note_off(t, 55);
    heard(&mut proc_, 16);
    app.engine.poll();
    app.poll_recording();
    app.stop_recording();
    let notes = app
        .project()
        .track(t)
        .unwrap()
        .clips
        .iter()
        .flat_map(|c| c.notes.clone())
        .collect::<Vec<_>>();
    assert!(
        notes.iter().all(|n| n.pitch != 25),
        "the zone's key was recorded"
    );
    let g = notes
        .iter()
        .find(|n| n.pitch == 55)
        .expect("the played note recorded");
    assert_eq!(g.tech, Some(NoteTech::of(tech::PALM_MUTE)));
    assert!(notes.len() > before);
}

/// fix-ui (review A-H2) — a zone key pressed before record, through the real engine: the
/// engine latched it (and said so, `EngineEvent::LiveChoice`), so the take's notes carry it
/// though no zone key is pressed while recording.
#[test]
fn a_latch_chosen_before_record_is_what_the_take_carries_through_the_engine() {
    use cantus_core::notation::{LiveKey, LiveTech};
    let mut p = guitar();
    p.tracks[0].clips[0].notes.clear();
    let (mut app, mut proc_) = assembled_heard(p);
    let (t, c) = first(&app);
    app.select_clip(t, c);
    let mut st = app.project().track(t).unwrap().score.clone();
    st.live = Some(LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: None,
    });
    app.set_track_score(t, st);
    app.sync_engine();
    app.engine.set_live_track(Some(t));
    heard(&mut proc_, 8);
    // C#1 before record: the engine latches the palm mute.
    app.engine.note_on(t, 25, 110);
    heard(&mut proc_, 8);
    app.engine.note_off(t, 25);
    heard(&mut proc_, 8);
    app.engine.poll();
    app.poll_recording();
    assert_eq!(
        app.roll_views.live.choice(t).0,
        Some(tech::PALM_MUTE),
        "the UI heard the engine's latch"
    );
    app.start_recording();
    app.sync_engine();
    heard(&mut proc_, 16);
    app.engine.note_on(t, 55, 100);
    heard(&mut proc_, 40);
    app.engine.note_off(t, 55);
    heard(&mut proc_, 16);
    app.engine.poll();
    app.poll_recording();
    app.stop_recording();
    let g = app
        .project()
        .track(t)
        .unwrap()
        .clips
        .iter()
        .flat_map(|c| c.notes.clone())
        .find(|n| n.pitch == 55)
        .expect("the played note recorded");
    assert_eq!(g.tech, Some(NoteTech::of(tech::PALM_MUTE)));
}
