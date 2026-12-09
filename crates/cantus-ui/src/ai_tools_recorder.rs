//! r47:recorder — the recorder on the strip for agents (round 47, ADR 0182): the recorders
//! on the strips and the master with their takes, and a take sent to the arrangement where
//! it was played (or dropped on a track at a position). One undo step each, as on the face.

use crate::app::CantusApp;
use cantus_ai::tools_project::args::{self, Res, A};
use cantus_ai::{EditPlan, Said, ToolClass, ToolCx, ToolDef, ToolError, ToolRun};
use cantus_core::fx::strip_rec::SendAs;
use cantus_core::{Command, EffectKind, Project, StripId};
use serde_json::{json, Value};

#[rustfmt::skip]
pub static TOOLS: &[ToolDef] = &[
    ToolDef { name: "list_strip_recorders", title: "List the recorders on the strips", description: "Every recorder insert (Memoria) on the mixer's strips and the master, or on one strip (strip_id): its effect id, the strip, where it sits in the chain (what it records: the strip's input and the effects before it), whether it is always listening and how many minutes it keeps, how a take is sent (auto, through, plain) and its kept takes (take_id, name, seconds after the trim, gain in dB, and the beat it was played at, when it was played on the song's clock).", class: ToolClass::Read, input_schema: list_schema, output_schema: None, run: ToolRun::Read(list_strip_recorders) },
    ToolDef { name: "send_take_to_arrangement", title: "Send a recorder's take to the arrangement", description: "Put a recorder's take (effect_id, take_id from list_strip_recorders) on the arrangement where it was played (a take with no time on the song's clock goes at the playhead), on a new track under the recorder's track. as: \"through\" (the new track plays into the recorder's own strip, heard through the same effects: right for a take of the dry input), \"plain\" (a track of its own: right for a take that already holds the effects), or \"auto\" (the recorder's own choice; the default). With track_id and at, the take is laid on that track at that position instead, as a drag from the face does. One undo step.", class: ToolClass::Edit, input_schema: send_schema, output_schema: None, run: ToolRun::Edit(send_take_to_arrangement) },
];

fn list_schema() -> Value {
    args::object(
        json!({"strip_id": args::s_strip("Only the recorders on this strip")}),
        &[],
    )
}

fn send_schema() -> Value {
    args::object(
        json!({
            "effect_id": args::s_id("The recorder (list_strip_recorders)."),
            "take_id": {"type": "integer", "minimum": 0, "description": "The take (list_strip_recorders)."},
            "as": {"type": "string", "enum": ["auto", "through", "plain"], "description": "How the take is sent (default auto: the recorder's own choice)."},
            "track_id": args::s_id("Lay the take on this track instead (with at)."),
            "at": args::s_pos("Where it starts on track_id"),
        }),
        &["effect_id", "take_id"],
    )
}

fn app<'a>(cx: &'a ToolCx<'_>) -> Res<&'a CantusApp> {
    cx.host
        .as_any()
        .downcast_ref::<CantusApp>()
        .ok_or_else(|| ToolError::Failed("this tool needs the Cantus window".into()))
}

fn send_word(how: SendAs) -> &'static str {
    match how {
        SendAs::Through => "through",
        SendAs::Plain => "plain",
    }
}

/// Every recorder of `strips`, as the listing gives it.
fn recorders(app: &CantusApp, p: &Project, strips: &[StripId]) -> Vec<Value> {
    let map = p.tempo_map();
    let mut out = Vec::new();
    for &strip in strips {
        let Some(chain) = p.effects_of(strip) else {
            continue;
        };
        for (before, e) in chain.iter().enumerate() {
            if e.spec.kind != EffectKind::Recorder {
                continue;
            }
            let send = e.spec.get("send");
            let chosen = match send.round() as i32 {
                1 => "through",
                2 => "plain",
                _ => "auto",
            };
            let takes = crate::strip_rec::takes(app, strip, e.id);
            let list: Vec<Value> = takes
                .list
                .iter()
                .map(|t| {
                    let rate = p
                        .audio_source(t.source)
                        .map_or(48_000, |s| s.sample_rate)
                        .max(1);
                    let at = t
                        .trimmed_at(&map, rate)
                        .map(|x| x / cantus_core::PPQ as f64);
                    json!({
                        "take_id": t.id,
                        "name": t.name,
                        "seconds": t.len() as f64 / f64::from(rate),
                        "gain_db": t.gain_db,
                        "played_at_beats": at,
                    })
                })
                .collect();
            out.push(json!({
                "effect_id": e.id.0,
                "strip_id": args::strip_json(strip),
                "inserts_before": before,
                "records": crate::strip_rec::slot_words(app, strip, e.id),
                "listening": e.spec.get("listen") >= 0.5,
                "minutes": e.spec.get("minutes"),
                "send": chosen,
                "send_now": send_word(SendAs::on(send, before, strip.is_master())),
                "takes": list,
            }));
        }
    }
    out
}

fn list_strip_recorders(cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let a = A(a);
    let p = cx.project();
    let strips: Vec<StripId> = match a.get("strip_id") {
        Some(_) => vec![args::strip(p, a, "strip_id")?],
        None => p
            .strips
            .iter()
            .map(|s| s.id)
            .chain(std::iter::once(StripId::MASTER))
            .collect(),
    };
    let app = app(cx)?;
    Ok(json!({"recorders": recorders(app, p, &strips)}))
}

fn send_take_to_arrangement(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let a = A(a);
    let (strip, effect) = args::effect(cx.project(), a, "effect_id")?;
    let kind = cx.project().effect(strip, effect).map(|e| e.spec.kind);
    if kind != Some(EffectKind::Recorder) {
        return Err(ToolError::bad(
            "effect_id",
            "a recorder (list_strip_recorders)",
        ));
    }
    let take =
        u32::try_from(a.u64("take_id")?).map_err(|_| ToolError::bad("take_id", "a take id"))?;
    let how = match a.opt_choice("as", &["auto", "through", "plain"])? {
        Some("through") => Some(SendAs::Through),
        Some("plain") => Some(SendAs::Plain),
        _ => None,
    };
    let drop = match args::opt_track(cx.project(), a, "track_id")? {
        Some(track) => {
            let at = args::pos(&cx.project().tempo_map(), a, "at")?;
            Some((track, at))
        }
        None if a.has("at") => return Err(ToolError::bad("at", "given with track_id")),
        None => None,
    };
    let head = app(cx)?.engine.position();
    let bus = cx.bus_mut();
    let r = match drop {
        Some((track, at)) => {
            crate::strip_rec::send::drop_commands(bus, strip, effect, take, None, track, at)
        }
        None => crate::strip_rec::send::send_commands(bus, strip, effect, take, None, how, head),
    };
    let (commands, placed) = r.map_err(|why| ToolError::Refused(why.text().into()))?;
    Ok(EditPlan {
        command: Command::Batch {
            label_key: "cmd.strip_rec_send".into(),
            commands,
        },
        said: Said::new("strip_recorder.tool.send"),
        result: json!({
            "track_id": placed.track.0,
            "clip_id": placed.clip.0,
            "new_track": placed.created,
            "through_strip": placed.through,
        }),
    })
}
