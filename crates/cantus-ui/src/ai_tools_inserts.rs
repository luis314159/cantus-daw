//! r47:inserts — a strip's input and its own offset for agents (ADR 0181 §5, ADR 0176): the
//! grouped list the input well's menu shows (pairs first, then each channel; another
//! strip's input marked), read with `get_strip_inputs` and picked with `set_strip_input` by
//! its index or its name, the offset (±100 ms) beside it. Each call is one undo step; an
//! input the device does not have is refused, and so is one another strip records unless
//! the agent says to share it (the menu lets two strips record one input; an agent is asked
//! to mean it).

use crate::app::CantusApp;
use crate::views::input_well::{self as well, Choice, Kind, Row};
use crate::views::strip_outs::{self, Target};
use cantus_ai::tools_project::args::{self, Res, A};
use cantus_ai::{EditPlan, Said, ToolClass, ToolCx, ToolDef, ToolError, ToolRun};
use cantus_core::{Command, StripId, STRIP_DELAY_MAX_MS};
use serde_json::{json, Value};

#[rustfmt::skip]
pub static TOOLS: &[ToolDef] = &[
    ToolDef { name: "get_strip_inputs", title: "Read a strip's input", description: "A mixer strip's input as its input well shows it: the open input device and its channel count, the strip's input now (its label — the interface's own channel name when known, else In 1 / In 1-2 — and its index), the pickup (before or after the strip's effects), the strip's own offset in ms, and every input it can take in the menu's order (stereo pairs first, then each channel), each with its index, label, channels and the strip that already records it (taken_by). strip_id, or track_id for the strip that track plays through. The master and a VCA have no input.", class: ToolClass::Read, input_schema: get_schema, output_schema: None, run: ToolRun::Read(get_strip_inputs) },
    ToolDef { name: "set_strip_input", title: "Set a strip's input", description: "Set a mixer strip's input and/or its own offset, one undo step. input: an index from get_strip_inputs, or a name (its label as listed — \"Mic/Line 1\", \"In 1-2\" —, or \"1\", \"1-2\"), or \"none\" to clear it. On a strip with no audio track an input makes one there (armed, monitoring Auto, named after the input), as the input well does. An input the device does not have is refused; one another strip already records is refused unless share=true (two strips may record one input). offset_ms: the strip's own time offset, -100 to +100 ms (a late microphone, a path the compensation does not see); 0 clears it. Answers the strip, its input, the track that records it and the offset.", class: ToolClass::Edit, input_schema: set_schema, output_schema: None, run: ToolRun::Edit(set_strip_input) },
    ToolDef { name: "get_strip_outputs", title: "Read where a strip's output goes", description: "Where a mixer strip's output goes as its output menu (the insert panel's foot, the inspector) lists it: the master, the strips it may go to, then the interface's outputs (stereo pairs first, then each channel), each with its index, label, kind (master, strip, device), channels and the strip that already plays into it (taken_by: two strips may share an output, they sum). device_channels is the interface's output count; a strip sent to outputs it does not have plays on the master (fallen true). strip_id, or track_id for the strip that track plays through.", class: ToolClass::Read, input_schema: get_schema, output_schema: None, run: ToolRun::Read(get_strip_outputs) },
    ToolDef { name: "set_strip_output", title: "Set where a strip's output goes", description: "Send a mixer strip's output to the master, another strip, or straight to one of the interface's outputs (FL's insert output selector), one undo step. output: an index from get_strip_outputs, \"master\", or a label as listed (\"Out 3-4\", a strip's name) or channels (\"3-4\", \"5\"). A strip into a device output leaves the interface there in time with the master; on an interface without that output (and in a mixdown) it plays on the master. Routing that would close a loop is refused.", class: ToolClass::Edit, input_schema: set_output_schema, output_schema: None, run: ToolRun::Edit(set_strip_output) },
];

fn host_schema() -> serde_json::Map<String, Value> {
    let v = json!({
        "strip_id": {"type": ["integer", "string"], "description": "The strip (get_mixer); \"master\" is refused: the master has no input."},
        "track_id": {"type": "integer", "minimum": 1, "description": "Or: the strip this track plays through."}
    });
    v.as_object().cloned().unwrap_or_default()
}

fn get_schema() -> Value {
    args::object(Value::Object(host_schema()), &[])
}

fn set_schema() -> Value {
    let mut p = host_schema();
    p.insert(
        "input".into(),
        json!({"type": ["integer", "string"], "description": "An index from get_strip_inputs (0 first), a name as listed, \"1\" / \"1-2\", or \"none\"."}),
    );
    p.insert(
        "share".into(),
        json!({"type": "boolean", "default": false, "description": "Take an input another strip already records too."}),
    );
    p.insert(
        "offset_ms".into(),
        json!({"type": "number", "minimum": -STRIP_DELAY_MAX_MS, "maximum": STRIP_DELAY_MAX_MS, "description": "The strip's own time offset in ms: negative earlier, positive later."}),
    );
    args::object(Value::Object(p), &[])
}

fn app_of<'a>(cx: &'a ToolCx<'_>) -> Res<&'a CantusApp> {
    cx.host
        .as_any()
        .downcast_ref::<CantusApp>()
        .ok_or_else(|| ToolError::Failed("this tool needs the Cantus window".into()))
}

/// The strip asked for: strip_id or track_id's; refused for the master and a VCA.
fn strip_of(app: &CantusApp, a: A<'_>) -> Res<StripId> {
    let p = app.project();
    let id = if let Some(v) = a.get("strip_id") {
        if v.as_str() == Some("master") {
            return Err(ToolError::Refused("the master has no input".into()));
        }
        args::strip_of(p, v, "strip_id")?
    } else if a.has("track_id") {
        let t = args::track(p, a, "track_id")?;
        p.track(t).and_then(|t| t.strip).ok_or_else(|| {
            ToolError::bad(
                "track_id",
                "the track goes straight to the master: no strip, no input",
            )
        })?
    } else {
        return Err(ToolError::bad("strip_id", "give strip_id or track_id"));
    };
    if well::of(p, id).kind == Kind::Never {
        return Err(ToolError::Refused(format!(
            "strip {} has no input (a VCA carries no audio)",
            id.0
        )));
    }
    Ok(id)
}

/// The menu's input rows (bands, separators, *(none)* and *Channels & routing…* left out).
struct Pick {
    input: cantus_core::TrackInput,
    label: String,
    taken: Option<String>,
    current: bool,
}

fn picks(app: &CantusApp, strip: StripId) -> Vec<Pick> {
    let channels = app.input_channels();
    let device = well::device_name(app);
    well::rows(app, strip, channels, &device)
        .into_iter()
        .filter_map(|r| match r {
            Row::Pick {
                choice: Choice::Input(input),
                label,
                taken,
                current,
            } => Some(Pick {
                input,
                label,
                taken,
                current,
            }),
            _ => None,
        })
        .collect()
}

fn channels_word(i: &cantus_core::TrackInput) -> String {
    let n = i.first + 1;
    if i.stereo {
        format!("{n}-{}", n + 1)
    } else {
        n.to_string()
    }
}

fn pick_json(i: usize, p: &Pick) -> Value {
    json!({
        "index": i,
        "label": p.label,
        "channels": channels_word(&p.input),
        "stereo": p.input.stereo,
        "taken_by": p.taken,
    })
}

fn get_strip_inputs(cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let a = A(a);
    let app = app_of(cx)?;
    let strip = strip_of(app, a)?;
    let here = well::of(app.project(), strip);
    let list = picks(app, strip);
    let now = list.iter().position(|p| p.current);
    let offset = app.project().strip(strip).map_or(0.0, |s| s.delay_ms);
    Ok(json!({
        "strip_id": strip.0,
        "device": (app.input_channels() > 0).then(|| well::device_name(app)),
        "channels": app.input_channels(),
        "input": now.map(|i| pick_json(i, &list[i])),
        "track_id": here.track.map(|t| t.0),
        "pickup": match here.tap {
            cantus_core::RecordTap::BeforeFx => "before_fx",
            cantus_core::RecordTap::AfterFx => "after_fx",
        },
        "offset_ms": offset,
        "choices": list.iter().enumerate().map(|(i, p)| pick_json(i, p)).collect::<Vec<_>>(),
    }))
}

/// `name` as an agent may write an input: its label, or its channels ("1", "1-2", "In 1-2").
fn names(p: &Pick, name: &str) -> bool {
    let want = name.trim().to_lowercase();
    let ch = channels_word(&p.input);
    want == p.label.trim().to_lowercase()
        || want == ch
        || want == format!("in {ch}")
        || want == format!("ent {ch}")
}

/// What `input` asks for: `Some(None)` to clear, `Some(Some(index))` a pick, `None` when
/// it is not given.
fn wanted(a: A<'_>, list: &[Pick], device: &str) -> Res<Option<Option<usize>>> {
    let Some(v) = a.0.get("input") else {
        return Ok(None);
    };
    let absent = |what: String| {
        let have = if list.is_empty() {
            "no input device is open (Settings › Audio opens one)".to_string()
        } else {
            let labels: Vec<&str> = list.iter().map(|p| p.label.as_str()).collect();
            format!("{device} has {}", labels.join(", "))
        };
        ToolError::bad("input", format!("there is no input {what}: {have}"))
    };
    match v {
        Value::Null => Ok(Some(None)),
        Value::String(s) if s.trim().eq_ignore_ascii_case("none") => Ok(Some(None)),
        Value::String(s) => match list.iter().position(|p| names(p, s)) {
            Some(i) => Ok(Some(Some(i))),
            None => Err(absent(format!("{s:?}"))),
        },
        Value::Number(n) => match n.as_u64().map(|i| i as usize) {
            Some(i) if i < list.len() => Ok(Some(Some(i))),
            _ => Err(absent(format!("at index {n}"))),
        },
        _ => Err(ToolError::bad("input", "an index, a name or \"none\"")),
    }
}

/// What a call asks of `strip`'s input and own offset (`input`, `share`, `offset_ms`),
/// planned as the input well plans it: the commands (none when the strip already is so),
/// the input's label, the offset and the audio track an input makes. Shared by
/// `set_strip_input` and `set_track` (through [`cantus_ai::ToolHost::strip_input`]).
pub(crate) fn plan_input(
    app: &mut CantusApp,
    strip: StripId,
    a: A<'_>,
) -> Res<cantus_ai::StripInput> {
    if app.project().strip(strip).is_none() {
        return Err(ToolError::NotFound(format!("strip {}", strip.0)));
    }
    if well::of(app.project(), strip).kind == Kind::Never {
        return Err(ToolError::Refused(format!(
            "strip {} has no input (a VCA carries no audio)",
            strip.0
        )));
    }
    let share = a.opt_bool("share")?.unwrap_or(false);
    let list = picks(app, strip);
    let device = well::device_name(app);
    let pick = wanted(a, &list, &device)?;
    let offset = a.opt_in(
        "offset_ms",
        -f64::from(STRIP_DELAY_MAX_MS),
        f64::from(STRIP_DELAY_MAX_MS),
    )?;
    if let Some(Some(i)) = pick {
        if let (Some(on), false, false) = (&list[i].taken, share, list[i].current) {
            return Err(ToolError::Refused(format!(
                "{} is already recorded on {on}: pass share=true to record it on both",
                list[i].label
            )));
        }
    }
    let mut commands = Vec::new();
    let mut made = None;
    if let Some(p) = pick {
        let choice = match p {
            Some(i) => Choice::Input(list[i].input.clone()),
            None => Choice::None,
        };
        if let Some(c) = well::command(app, strip, &choice) {
            if let Command::InsertTrack { track, .. } = &c {
                made = Some(track.id);
            }
            commands.push(c);
        }
    }
    if let Some(ms) = offset {
        let ms = ms as f32;
        if app.project().strip(strip).is_some_and(|s| s.delay_ms != ms) {
            commands.push(Command::SetStripDelay {
                id: strip,
                delay_ms: ms,
            });
        }
    }
    let label = pick.map(|p| p.map_or_else(|| "none".to_string(), |i| list[i].label.clone()));
    Ok(cantus_ai::StripInput {
        commands,
        label,
        offset_ms: offset,
        made,
    })
}

fn set_strip_input(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let a = A(a);
    let strip = strip_of(app_of(cx)?, a)?;
    if a.0.get("input").is_none() && a.0.get("offset_ms").is_none() {
        return Err(ToolError::bad("arguments", "give input, offset_ms or both"));
    }
    let app = cx
        .host
        .as_any_mut()
        .downcast_mut::<CantusApp>()
        .ok_or_else(|| ToolError::Failed("this tool needs the Cantus window".into()))?;
    let cantus_ai::StripInput {
        commands,
        label,
        offset_ms: offset,
        made,
    } = plan_input(app, strip, a)?;
    if commands.is_empty() {
        return Err(ToolError::Refused(
            "the strip already has that input and offset: nothing to change".into(),
        ));
    }
    let p = app.project();
    let name = p.strip(strip).map(|s| s.name.clone()).unwrap_or_default();
    let said = match (&label, offset) {
        (Some(l), Some(ms)) => Said::new("input_well.ai.both")
            .arg("input", l)
            .arg("ms", format!("{ms:+.1}")),
        (Some(l), None) => Said::new("input_well.ai.input").arg("input", l),
        (None, _) => {
            Said::new("input_well.ai.offset").arg("ms", format!("{:+.1}", offset.unwrap_or(0.0)))
        }
    }
    .name("strip", args::clean(&name));
    let here = well::of(p, strip);
    Ok(args::plan(
        args::one(commands, "cmd.input_well.set")?,
        said,
        json!({
            "strip_id": strip.0,
            "input": label,
            "track_id": made.or(here.track).map(|t| t.0),
            "track_created": made.is_some(),
            "offset_ms": offset.unwrap_or_else(|| p.strip(strip).map_or(0.0, |s| f64::from(s.delay_ms))),
        }),
    ))
}

// ---- r47:inserts — a strip's output, the device's outputs among the choices (ADR 0181 §7) --

fn set_output_schema() -> Value {
    let mut p = host_schema();
    p.insert(
        "output".into(),
        json!({"type": ["integer", "string"], "description": "An index from get_strip_outputs (0 is the master), \"master\", a label as listed, or a device output's channels (\"3-4\", \"5\")."}),
    );
    args::object(Value::Object(p), &["output"])
}

/// `strip_id` or `track_id`'s strip, any strip but the master (whose output is the main pair).
fn out_strip_of(app: &CantusApp, a: A<'_>) -> Res<StripId> {
    let p = app.project();
    if a.get("strip_id").and_then(Value::as_str) == Some("master") {
        return Err(ToolError::Refused(
            "the master plays on the interface's main pair (Settings › Audio › Channels & routing)"
                .into(),
        ));
    }
    let id = if let Some(v) = a.get("strip_id") {
        args::strip_of(p, v, "strip_id")?
    } else if a.has("track_id") {
        let t = args::track(p, a, "track_id")?;
        p.track(t).and_then(|t| t.strip).ok_or_else(|| {
            ToolError::bad(
                "track_id",
                "the track goes straight to the master: no strip",
            )
        })?
    } else {
        return Err(ToolError::bad("strip_id", "give strip_id or track_id"));
    };
    if p.is_vca(id) {
        return Err(ToolError::Refused(format!(
            "strip {} is a VCA: it carries no audio",
            id.0
        )));
    }
    Ok(id)
}

fn out_rows(app: &CantusApp, strip: StripId) -> Vec<(Target, String, Option<String>, bool)> {
    strip_outs::rows(app, strip, app.engine.output_channel_count())
        .into_iter()
        .filter_map(|r| match r {
            strip_outs::Row::Pick {
                target,
                label,
                taken,
                current,
            } => Some((target, label, taken, current)),
            strip_outs::Row::Band(_) => None,
        })
        .collect()
}

fn out_json(i: usize, (target, label, taken, _): &(Target, String, Option<String>, bool)) -> Value {
    let (kind, channels, strip) = match target {
        Target::Master => ("master", Value::Null, Value::Null),
        Target::Strip(s) => ("strip", Value::Null, json!(s.0)),
        Target::Device(d) => {
            let n = d.first + 1;
            let ch = if d.stereo {
                format!("{n}-{}", n + 1)
            } else {
                n.to_string()
            };
            ("device", json!(ch), Value::Null)
        }
    };
    json!({"index": i, "label": label, "kind": kind, "channels": channels, "strip_id": strip, "taken_by": taken})
}

fn get_strip_outputs(cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let a = A(a);
    let app = app_of(cx)?;
    let strip = out_strip_of(app, a)?;
    let list = out_rows(app, strip);
    let now = list.iter().position(|r| r.3);
    let fallen = strip_outs::value(app, strip).1.is_some();
    Ok(json!({
        "strip_id": strip.0,
        "device": strip_outs::device_name(app),
        "device_channels": app.engine.output_channel_count(),
        "output": now.map(|i| out_json(i, &list[i])),
        "fallen": fallen,
        "choices": list.iter().enumerate().map(|(i, r)| out_json(i, r)).collect::<Vec<_>>(),
    }))
}

/// What `output` names among `list`.
fn out_wanted(a: A<'_>, list: &[(Target, String, Option<String>, bool)]) -> Res<usize> {
    let v = a
        .get("output")
        .ok_or_else(|| ToolError::bad("output", "give output"))?;
    let absent = |what: String| {
        let labels: Vec<&str> = list.iter().map(|r| r.1.as_str()).collect();
        ToolError::bad(
            "output",
            format!(
                "there is no output {what}: the choices are {}",
                labels.join(", ")
            ),
        )
    };
    match v {
        Value::Number(n) => match n.as_u64().map(|i| i as usize) {
            Some(i) if i < list.len() => Ok(i),
            _ => Err(absent(format!("at index {n}"))),
        },
        Value::String(s) => {
            let want = s.trim().to_lowercase();
            list.iter()
                .position(|(target, label, _, _)| {
                    let ch = match target {
                        Target::Device(d) => {
                            let n = d.first + 1;
                            if d.stereo {
                                format!("{n}-{}", n + 1)
                            } else {
                                n.to_string()
                            }
                        }
                        Target::Master => "master".to_string(),
                        Target::Strip(_) => String::new(),
                    };
                    want == label.trim().to_lowercase() || (!ch.is_empty() && want == ch)
                })
                .ok_or_else(|| absent(format!("{s:?}")))
        }
        _ => Err(ToolError::bad("output", "an index or a name")),
    }
}

fn set_strip_output(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let a = A(a);
    let (strip, list) = {
        let app = app_of(cx)?;
        let strip = out_strip_of(app, a)?;
        (strip, out_rows(app, strip))
    };
    let i = out_wanted(a, &list)?;
    let (target, label, _, _) = list[i].clone();
    let p = cx.project();
    let command = strip_outs::command(p, strip, target).ok_or_else(|| {
        ToolError::Refused(format!(
            "the strip already goes to {label}: nothing to change"
        ))
    })?;
    let name = p.strip(strip).map(|s| s.name.clone()).unwrap_or_default();
    let said = Said::new("inserts.ai.output")
        .arg("output", &label)
        .name("strip", args::clean(&name));
    Ok(args::plan(
        command,
        said,
        json!({"strip_id": strip.0, "output": out_json(i, &list[i])}),
    ))
}
