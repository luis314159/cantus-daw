//! r47:inserts — a strip straight to the interface's outputs (ADR 0181 §7), end to end: the
//! app made by `CantusApp::assemble` (the boot path) on a fake eight-output interface whose
//! driver names its channels. The output menu (the insert panel's foot and the inspector
//! share it) lists the master, the strips, then the pairs and the channels by the driver's
//! names, a taken one with its strip; picking an output is one undo step that clears the
//! strip's other route; the engine the app drives plays it there (none fallen back), and on a
//! two-output interface falls back to the master and the value says so. The MCP tools reach
//! the same list and the same command. Its own test binary, one test: it points
//! `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_mcp::client::{TestClient, ToolCall};
use cantus_mcp::Answer;
use cantus_ui::views::strip_outs::{self, Row, Target};
use cantus_ui::CantusApp;
use serde_json::{json, Value};

struct Rig {
    app: CantusApp,
    proc_: cantus_engine::Processor,
    ctx: egui::Context,
    client: TestClient,
}

impl Rig {
    fn frame(&mut self) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let (app, ctx) = (&mut self.app, &self.ctx);
        ctx.run_ui(input, |ui| app.frame(ui)).textures_delta.clear();
    }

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

    /// The engine the app drives, played `blocks` blocks at `channels` outputs.
    fn play(&mut self, channels: usize, blocks: usize) -> cantus_engine::EngineStats {
        let mut buf = vec![0f32; 256 * channels];
        for _ in 0..blocks {
            self.proc_.process(&mut buf, channels);
            self.frame();
        }
        *self.proc_.stats()
    }
}

const NAMES: [&str; 8] = [
    "Main L", "Main R", "Line 3", "Line 4", "Line 5", "Line 6", "Phones L", "Phones R",
];

fn rig() -> (Rig, StripId, StripId) {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().to_path_buf();
    std::env::set_var("CANTUS_DATA_DIR", &dir);
    std::mem::forget(data);
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut p = Project::new("outputs");
    let keys = p.make_track("Keys");
    let a = keys.strip.unwrap();
    p.tracks.push(keys);
    let drums = p.make_track("Drums");
    let b = drums.strip.unwrap();
    p.tracks.push(drums);
    let files = cantus_ui::app::Files::read(&dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (mut engine, mut proc_) = cantus_engine::EngineHandle::manual(48_000.0);
    engine.set_fake_outputs(8, &NAMES);
    // The device's processor, as the backend makes it before its callback starts: the only
    // one that plays device outputs (a render plays them on the master; ADR 0181 §7).
    proc_.prepare_device_outs();
    let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    cantus_ui::audio_setup::apply_routing(&mut app);
    let client = TestClient::legacy(app.ai.server().unwrap().clone(), "2025-11-25");
    (
        Rig {
            app,
            proc_,
            ctx,
            client,
        },
        a,
        b,
    )
}

fn picks(rows: &[Row]) -> Vec<(Target, String, Option<String>)> {
    rows.iter()
        .filter_map(|r| match r {
            Row::Pick {
                target,
                label,
                taken,
                ..
            } => Some((*target, label.clone(), taken.clone())),
            Row::Band(_) => None,
        })
        .collect()
}

#[test]
fn a_strip_goes_straight_to_the_interfaces_outputs() {
    let (mut r, a, b) = rig();
    r.frame();
    assert_eq!(r.play(8, 4).outputs_fallen, 0);

    // The menu: the master, the other strips, then the pairs and channels by their names.
    let rows = strip_outs::rows(&r.app, a, 8);
    let bands: Vec<&String> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Band(s) => Some(s),
            _ => None,
        })
        .collect();
    assert_eq!(bands.len(), 2, "stereo and mono bands: {bands:?}");
    assert!(bands[0].ends_with("· stereo") && bands[1].ends_with("· mono"));
    let list = picks(&rows);
    assert_eq!(list[0].0, Target::Master);
    let devices: Vec<&(Target, String, Option<String>)> = list
        .iter()
        .filter(|x| matches!(x.0, Target::Device(_)))
        .collect();
    assert_eq!(devices.len(), 4 + 8, "four pairs and eight channels");
    assert_eq!(devices[0].1, "Main");
    assert_eq!(devices[1].1, "Line 3 / Line 4");
    assert_eq!(devices[4].1, "Main L");

    // Picked: one undo step, the strip's route to another strip cleared with it.
    r.app.exec(Command::SetStripOutput {
        id: a,
        output: Some(b),
    });
    let to = strip_outs::command(r.app.project(), a, Target::Device(DeviceOut::stereo(2)))
        .expect("a change");
    r.app.exec(to);
    let s = r.app.project().strip(a).unwrap();
    assert_eq!((s.device_out, s.output), (Some(DeviceOut::stereo(2)), None));
    assert_eq!(
        strip_outs::value(&r.app, a),
        ("Line 3 / Line 4".into(), None)
    );
    r.app.undo();
    let s = r.app.project().strip(a).unwrap();
    assert_eq!((s.device_out, s.output), (None, Some(b)), "one undo step");
    r.app.redo();

    // The engine the app drives plays it there: nothing falls back on eight outputs.
    r.frame();
    assert_eq!(r.play(8, 6).outputs_fallen, 0);
    // Taken: the other strip's list names who plays there.
    let other = picks(&strip_outs::rows(&r.app, b, 8));
    let pair = other
        .iter()
        .find(|x| x.0 == Target::Device(DeviceOut::stereo(2)))
        .unwrap();
    assert!(pair.2.is_some(), "3-4 is taken by the keys");

    // A two-output interface: the strip plays on the master, and its value says so.
    assert_eq!(r.play(2, 4).outputs_fallen, 1, "fallen back, never silent");
    r.app.engine.set_fake_outputs(2, &[]);
    let (value, tip) = strip_outs::value(&r.app, a);
    assert!(value.contains("Master"), "{value}");
    assert!(tip.is_some_and(|t| t.contains("2 outputs")));
    assert_eq!(strip_outs::fallen(&r.app), 1);
    r.app.engine.set_fake_outputs(8, &NAMES);
    cantus_ui::audio_setup::apply_routing(&mut r.app);

    // The agent's way: the same list and the same command.
    let got = r.ok("get_strip_outputs", json!({"strip_id": b.0}));
    assert_eq!(got["device_channels"], 8);
    let choices = got["choices"].as_array().unwrap();
    assert!(choices
        .iter()
        .any(|c| c["kind"] == "device" && c["channels"] == "3-4" && c["taken_by"].is_string()));
    r.ok(
        "set_strip_output",
        json!({"strip_id": b.0, "output": "7-8"}),
    );
    assert_eq!(
        r.app.project().strip(b).unwrap().device_out,
        Some(DeviceOut::stereo(6))
    );
    r.ok(
        "set_strip_output",
        json!({"strip_id": b.0, "output": "master"}),
    );
    assert_eq!(r.app.project().strip(b).unwrap().device_out, None);
    let why = r.call(
        "set_strip_output",
        json!({"strip_id": b.0, "output": "Out 11"}),
    );
    assert!(
        why.is_error && why.text.contains("no output"),
        "{}",
        why.text
    );
}
