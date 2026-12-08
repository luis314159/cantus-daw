//! r47:inserts — a strip's input and offset for agents (ADR 0181 §5), end to end: the app
//! made by `CantusApp::assemble` (the boot path), its MCP server, the calls served by the
//! window's own frame. `get_strip_inputs` lists the input well's grouped menu with the
//! interface's channel names; `set_strip_input` picks by index and by name (one undo step),
//! makes an audio track on an instrument's strip, refuses an input the device does not have
//! and one another strip records unless shared, and sets the ±100 ms offset; `set_track`
//! reaches the same input and offset of a track's strip in its own undo step. Its own test
//! binary, one test: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_mcp::client::{TestClient, ToolCall};
use cantus_mcp::Answer;
use cantus_ui::CantusApp;
use serde_json::{json, Value};

struct Rig {
    app: CantusApp,
    /// The engine's processor, driven by hand: its fake input names its channels.
    _proc: cantus_engine::Processor,
    ctx: egui::Context,
    client: TestClient,
}

impl Rig {
    fn call(&mut self, name: &str, args: Value) -> ToolCall {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let (app, ctx) = (&mut self.app, &self.ctx);
        self.client.call_tool(name, args, &mut || {
            if let Some(agents) = app.ai.agents_mut() {
                let ids: Vec<u64> = agents.asks().map(|x| x.id).collect();
                for id in ids {
                    agents.answer(id, Answer::Allow);
                }
            }
            ctx.run_ui(input.clone(), |ui| app.frame(ui))
                .textures_delta
                .clear();
        })
    }

    fn ok(&mut self, name: &str, args: Value) -> Value {
        let r = self.call(name, args.clone());
        assert!(!r.is_error, "{name}({args}): {}", r.text);
        r.structured.unwrap_or(Value::Null)
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let r = self.call(name, args.clone());
        assert!(r.is_error, "{name}({args}) should be refused: {}", r.text);
        r.text
    }
}

/// A vocal recording on In 1 (strip A) and keys on strip B, on a four-input interface whose
/// driver names its channels (a fake device, as an ASIO driver's channel info gives them).
fn rig() -> (Rig, StripId, StripId) {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().to_path_buf();
    std::env::set_var("CANTUS_DATA_DIR", &dir);
    std::mem::forget(data);
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut p = Project::new("inputs");
    let mut vox = p.make_track("Vox");
    vox.input = Some(TrackInput::mono(0));
    let a = vox.strip.unwrap();
    p.tracks.push(vox);
    let keys = p.make_track("Keys");
    let b = keys.strip.unwrap();
    p.tracks.push(keys);
    assert_ne!(a, b);
    let files = cantus_ui::app::Files::read(&dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (mut engine, mut proc_) = cantus_engine::EngineHandle::manual(48_000.0);
    let (_tx, rx) = rtrb::RingBuffer::<f32>::new(4096);
    engine.attach_fake_input(&mut proc_, rx, 4, "Fake Interface");
    engine.set_fake_input_names(&["Mic/Line 1", "Mic/Line 2", "Hi-Z 3", "Hi-Z 4"]);
    let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    // The device's routing and names, as a device opened hands them to the menus.
    cantus_ui::audio_setup::apply_routing(&mut app);
    let client = TestClient::legacy(app.ai.server().unwrap().clone(), "2025-11-25");
    (
        Rig {
            app,
            _proc: proc_,
            ctx,
            client,
        },
        a,
        b,
    )
}

#[test]
fn an_agent_reads_and_sets_a_strips_input_and_offset() {
    let (mut r, a, b) = rig();

    // The menu's list: the pairs first, then each channel, by the interface's names; In 1
    // is A's.
    let got = r.ok("get_strip_inputs", json!({"strip_id": b.0}));
    assert_eq!(got["channels"], 4);
    let choices = got["choices"].as_array().unwrap();
    let labels: Vec<&str> = choices
        .iter()
        .map(|c| c["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels.len(), 6, "{labels:?}");
    assert_eq!(
        &labels[2..],
        ["Mic/Line 1", "Mic/Line 2", "Hi-Z 3", "Hi-Z 4"]
    );
    assert!(choices[0]["stereo"].as_bool().unwrap());
    assert!(choices[0]["taken_by"].is_string(), "the pair overlaps In 1");
    assert!(choices[2]["taken_by"].is_string(), "In 1 is A's");
    assert!(choices[3]["taken_by"].is_null());
    assert!(got["input"].is_null(), "keys record notes, not audio");

    // Taken: refused, then shared.
    let why = r.refused(
        "set_strip_input",
        json!({"strip_id": b.0, "input": "Mic/Line 1"}),
    );
    assert!(why.contains("share=true"), "{why}");
    let tracks = r.app.project().tracks.len();
    let set = r.ok(
        "set_strip_input",
        json!({"strip_id": b.0, "input": "mic/line 1", "share": true}),
    );
    assert_eq!(set["track_created"], true, "an audio track beside the keys");
    assert_eq!(r.app.project().tracks.len(), tracks + 1);
    r.app.undo();
    assert_eq!(r.app.project().tracks.len(), tracks, "one undo step");

    // By index and by channels, on A (its own input is no refusal).
    let set = r.ok("set_strip_input", json!({"strip_id": a.0, "input": 5}));
    assert_eq!(set["input"], labels[5]);
    let vox = r.app.project().tracks[0].input.clone().unwrap();
    assert_eq!((vox.first, vox.stereo), (3, false));
    r.ok(
        "set_strip_input",
        json!({"track_id": r.app.project().tracks[0].id.0, "input": "1"}),
    );
    assert_eq!(r.app.project().tracks[0].input.as_ref().unwrap().first, 0);

    // Absent: a word that says what the device has.
    let why = r.refused("set_strip_input", json!({"strip_id": a.0, "input": 6}));
    assert!(why.contains("no input") && why.contains("Hi-Z 4"), "{why}");
    let why = r.refused("set_strip_input", json!({"strip_id": a.0, "input": "In 9"}));
    assert!(why.contains("no input"), "{why}");
    let why = r.refused("set_strip_input", json!({"strip_id": "master", "input": 0}));
    assert!(why.contains("master"), "{why}");

    // The offset: in range, one undo step; out of range refused.
    r.refused(
        "set_strip_input",
        json!({"strip_id": a.0, "offset_ms": 150}),
    );
    r.ok(
        "set_strip_input",
        json!({"strip_id": a.0, "offset_ms": -2.5}),
    );
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, -2.5);
    let read = r.ok("get_strip_inputs", json!({"strip_id": a.0}));
    assert_eq!(read["offset_ms"], -2.5);
    r.app.undo();
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, 0.0);

    // Both at once: one undo step takes both back.
    r.ok(
        "set_strip_input",
        json!({"strip_id": a.0, "input": "none", "offset_ms": 4}),
    );
    assert!(r.app.project().tracks[0].input.is_none());
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, 4.0);
    r.app.undo();
    assert!(r.app.project().tracks[0].input.is_some());
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, 0.0);

    // set_track reaches them too (the owner: «set_track no cambia la entrada de un canal ni
    // su desfase»): the track's strip, by the same plan, in the same undo step as its gain.
    let vox = r.app.project().tracks[0].id;
    let got = r.ok(
        "set_track",
        json!({"track_id": vox.0, "gain_db": -3, "input": "Hi-Z 3", "offset_ms": 1.5}),
    );
    assert_eq!(got["input"], "Hi-Z 3");
    assert_eq!(got["offset_ms"], 1.5);
    let t = r.app.project().track(vox).unwrap();
    assert_eq!(t.gain_db, -3.0);
    assert_eq!(
        t.input.as_ref().map(|i| (i.first, i.stereo)),
        Some((2, false))
    );
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, 1.5);
    r.app.undo();
    let t = r.app.project().track(vox).unwrap();
    assert_eq!(t.gain_db, 0.0, "one undo step takes all three back");
    assert_eq!(t.input.as_ref().map(|i| i.first), Some(0));
    assert_eq!(r.app.project().strip(a).unwrap().delay_ms, 0.0);
    // The same refusals as set_strip_input's, and none of set_track's own guesses.
    let why = r.refused("set_track", json!({"track_id": vox.0, "input": 9}));
    assert!(why.contains("no input") && why.contains("Hi-Z 4"), "{why}");
    let keys = r.app.project().tracks[1].id;
    let why = r.refused(
        "set_track",
        json!({"track_id": keys.0, "input": "Mic/Line 1"}),
    );
    assert!(why.contains("share=true"), "{why}");
    let why = r.refused(
        "set_track",
        json!({"track_id": vox.0, "strip_id": b.0, "offset_ms": 2}),
    );
    assert!(why.contains("route the track first"), "{why}");
    let why = r.refused("set_track", json!({"track_id": vox.0, "share": true}));
    assert!(why.contains("share goes with input"), "{why}");
    // On the keys' strip, shared: an audio track made there, its id answered.
    let got = r.ok(
        "set_track",
        json!({"track_id": keys.0, "input": "mic/line 1", "share": true}),
    );
    assert!(got["input_track_id"].is_u64(), "{got}");
}
