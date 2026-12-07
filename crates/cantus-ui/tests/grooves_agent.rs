//! The groove library for agents through the MCP dispatcher, the application as host (round
//! 46, ADR 0178): `find_grooves` answers by style, kind, metre and fill length as a client
//! sees it; `place_groove` lays a groove (repeated) on a drum track's own keys in one undo
//! step, or on a new Tympanum track; a groove that does not exist is refused. Its own test
//! binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_mcp::client::{TestClient, ToolCall};
use cantus_mcp::Answer;
use cantus_ui::CantusApp;
use serde_json::{json, Value};

/// A data folder of the test's own: the tools read the user's saved grooves from it.
fn data() {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    });
}

fn app_with(p: Project) -> (CantusApp, TestClient) {
    data();
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut app = CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false);
    let ctx = egui::Context::default();
    cantus_ui::ai_mcp::wire_with(&mut app, &ctx, cantus_ui::ai_mcp::catalog::app());
    let client = TestClient::legacy(app.ai.server().unwrap().clone(), "2025-11-25");
    (app, client)
}

fn call(app: &mut CantusApp, c: &mut TestClient, name: &str, args: Value) -> ToolCall {
    c.call_tool(name, args, &mut || {
        cantus_ui::ai_mcp::pump(app);
        if let Some(agents) = app.ai.agents_mut() {
            let ids: Vec<u64> = agents.asks().map(|x| x.id).collect();
            for id in ids {
                agents.answer(id, Answer::Allow);
            }
        }
    })
}

fn ok(app: &mut CantusApp, c: &mut TestClient, name: &str, args: Value) -> Value {
    let r = call(app, c, name, args.clone());
    assert!(!r.is_error, "{name}({args}): {}", r.text);
    r.structured.unwrap_or(Value::Null)
}

/// A Tympanum track at 110 BPM.
fn song() -> Project {
    let mut p = Project::new("Agent grooves");
    p.tempo_bpm = 110.0;
    let mut t = p.make_track("Drums");
    t.instrument = cantus_ui::grooves::tympanum_spec();
    p.tracks.push(t);
    p
}

#[test]
fn find_and_place_grooves_through_the_dispatcher() {
    let (mut app, mut c) = app_with(song());
    let t = app.project().tracks[0].id;
    // By style and kind.
    let r = ok(
        &mut app,
        &mut c,
        "find_grooves",
        json!({"style": "bossa", "kind": "verse"}),
    );
    let found = r["grooves"].as_array().unwrap();
    assert!(found.len() >= 2);
    assert!(found
        .iter()
        .all(|g| g["style"] == "bossa" && g["kind"] == "verse"));
    // With no style, the styles too.
    let r = ok(&mut app, &mut c, "find_grooves", json!({"meter": "6/8"}));
    assert!(r["styles"].as_array().unwrap().len() >= 25);
    assert!(r["grooves"]
        .as_array()
        .unwrap()
        .iter()
        .all(|g| g["meter"] == "6/8"));
    // Fills of a length.
    let r = ok(
        &mut app,
        &mut c,
        "find_grooves",
        json!({"style": "rock", "fill_length": "bar"}),
    );
    let fills = r["grooves"].as_array().unwrap();
    assert!(!fills.is_empty() && fills.iter().all(|g| g["fill_length"] == "bar"));
    // Placed twice over on the drum track: one undo step.
    let steps = app.bus.history().len();
    let r = ok(
        &mut app,
        &mut c,
        "place_groove",
        json!({"groove_id": "rock/verse-a", "track_id": t.0, "at": "3:1", "repeat": 2}),
    );
    assert_eq!(app.bus.history().len(), steps + 1);
    assert_eq!(r["track_created"], false);
    let g = cantus_core::drumgroove_lib::GrooveLib::builtin()
        .get("rock/verse-a")
        .unwrap();
    let clip = &app.project().track(t).unwrap().clips[0];
    assert_eq!(clip.length, Ticks(g.length.0 * 2));
    assert_eq!(clip.notes.len(), g.hits.len() * 2);
    assert_eq!(r["notes"], json!(g.hits.len() * 2));
    // Without a track: a new Tympanum track.
    let n = app.project().tracks.len();
    let r = ok(
        &mut app,
        &mut c,
        "place_groove",
        json!({"groove_id": "samba/verse-a", "at": "1:1"}),
    );
    assert_eq!(r["track_created"], true);
    assert_eq!(app.project().tracks.len(), n + 1);
    // A groove that does not exist.
    let r = call(
        &mut app,
        &mut c,
        "place_groove",
        json!({"groove_id": "rock/nope", "at": "1:1"}),
    );
    assert!(r.is_error);
}
