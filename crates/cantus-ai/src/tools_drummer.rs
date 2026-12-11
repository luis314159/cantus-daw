//! r47:drummer (ADR 0183) — the drummer's tools: a kit track's feel per row (each key's
//! swing, its humanised timing and level with their seed) and its hi-hat map
//! (`get_play_profile`'s `drum_feel`, `set_drum_feel`: one `SetDrumFeel`, one undo step), and note repeat
//! (`repeat_notes`: real notes at a rate, written as `add_notes` writes them). The
//! rudiments (flam, drag, ruff, roll) are techniques: `set_note_techniques` sets them.

use super::args::{self, plan, Res, A, MAX_NOTES};
use super::notes::{place_notes, NewNote};
use super::notes2::GM_DRUMS;
use super::words;
use crate::tool::{EditPlan, Said, ToolCx, ToolError};
use cantus_core::drumfeel::{
    self, DrumFeel, HatCc, RepeatVelocity, RowFeel, SwingGrid, MAX_LEVEL_PCT, MAX_SWING,
    MAX_TIMING_MS, REPEAT_RATES, STRAIGHT,
};
use cantus_core::play_profile_inst::track_profile;
use cantus_core::{ClipId, Command, Project, TrackId};
use serde_json::{json, Value};

fn grid_word(g: SwingGrid) -> &'static str {
    match g {
        SwingGrid::Eighths => "1/8",
        SwingGrid::Sixteenths => "1/16",
    }
}

/// A key a call names: a MIDI note, a name the track's kit gives its key, or a General
/// MIDI drum's name.
fn key_of(p: &Project, track: TrackId, v: &Value, k: &str) -> Res<u8> {
    if let Some(n) = v.as_u64() {
        return u8::try_from(n)
            .ok()
            .filter(|n| *n <= 127)
            .ok_or_else(|| ToolError::bad(k, "0 to 127"));
    }
    let name = v
        .as_str()
        .ok_or_else(|| ToolError::bad(k, "a note or a drum's name"))?;
    let low = name.to_lowercase();
    let t = p.track(track).expect("checked");
    let prof = track_profile(t);
    if let Some(n) = prof.key_names.iter().find(|n| n.name.to_lowercase() == low) {
        return Ok(n.key);
    }
    GM_DRUMS
        .iter()
        .find(|(n, _)| *n == low)
        .map(|(_, p)| *p)
        .ok_or_else(|| {
            ToolError::bad(
                k,
                format!("{name:?} is not a key this kit names nor a General MIDI drum name"),
            )
        })
}

fn key_schema() -> Value {
    json!({"type": ["integer", "string"], "description": "The drum: a MIDI note (0–127), a name the kit gives its key (get_play_profile's key_names), or a General MIDI name (kick, snare, closed_hat, open_hat…)."})
}

/// A track's feel: its rows and its hi-hat map, with the limits.
/// What `get_play_profile` answers as `drum_feel` for a kit (one tool fewer for agents).
pub fn feel_json(p: &Project, id: TrackId) -> Value {
    let t = p.track(id).expect("checked");
    let prof = track_profile(t);
    let feel = drumfeel::feel_of(p, id);
    // r48:motor — a Pulsus pad muted on its own face is a row too: its M is the pad's.
    let pads = drumfeel::muted_pads(t);
    let mut keys: Vec<u8> = (0..128).filter(|k| pads >> k & 1 == 1).collect();
    keys.extend(feel.into_iter().flat_map(|f| &f.rows).map(|r| r.key));
    keys.sort_unstable();
    keys.dedup();
    let silent = drumfeel::silent_keys(t, feel);
    let rows: Vec<Value> = keys
        .into_iter()
        .map(|key| {
            let r = feel.and_then(|f| f.row(key)).copied();
            let r = r.unwrap_or_else(|| RowFeel::new(key));
            let state = drumfeel::row_state_of(t, feel, silent, &[key]);
            let mut v = json!({
                "key": key,
                "swing": r.swing,
                "grid": grid_word(r.grid),
                "timing_ms": r.timing_ms,
                "level_pct": r.level_pct,
                "seed": r.seed,
                "mute": state.muted, // r48:kits
                "solo": r.solo,
            });
            if let Some(n) = prof.key_name(key) {
                v["name"] = json!(n);
            }
            v
        })
        .collect();
    // Tympanum hears the lane on its own controller (its `hat.cc`, set_instrument_param);
    // a hosted kit through the feel's map; with neither, CC 4 as drawn.
    let tympanum = t
        .instrument
        .native()
        .filter(|n| n.kind == cantus_core::InstrumentKind::AcousticDrums);
    let hat = match (tympanum, feel.and_then(|f| f.hat)) {
        (Some(n), _) => json!({
            "cc": n.get("hat.cc").round() as u8,
            "closed": HatCc::PLAIN.closed,
            "open": HatCc::PLAIN.open,
            "own": true,
        }),
        (None, Some(m)) => json!({"cc": m.cc, "closed": m.closed, "open": m.open, "own": false}),
        (None, None) => Value::Null,
    };
    json!({
        "rows": rows,
        "hat": hat,
        "limits": {
            "swing": [STRAIGHT, MAX_SWING],
            "timing_ms": [0, MAX_TIMING_MS],
            "level_pct": [0, MAX_LEVEL_PCT],
            "repeat_rates": REPEAT_RATES,
        },
    })
}

pub fn set_drum_feel_schema() -> Value {
    args::object(
        json!({
            "track_id": {"type": "integer", "minimum": 0, "description": "The kit's track."},
            "rows": {
                "type": "array",
                "maxItems": 128,
                "description": "Rows to change, each by its key; a field not given keeps its value. A row back at its defaults (swing 50, no timing, no level) is taken away.",
                "items": {
                    "type": "object",
                    "properties": {
                        "key": key_schema(),
                        "swing": {"type": "integer", "minimum": STRAIGHT, "maximum": MAX_SWING, "description": "Where the off-beat of each pair lands, in % of the pair: 50 straight, 66 a triplet feel, up to 75."},
                        "grid": {"enum": ["1/8", "1/16"], "description": "The pairs swing swings: eighths or sixteenths (default)."},
                        "timing_ms": {"type": "integer", "minimum": 0, "maximum": MAX_TIMING_MS, "description": "Humanised timing: each hit moved up to this many ms either way."},
                        "level_pct": {"type": "integer", "minimum": 0, "maximum": MAX_LEVEL_PCT, "description": "Humanised level: each hit's velocity moved up to this % either way."},
                        "seed": {"type": "integer", "minimum": 0, "maximum": 4294967295u64, "description": "The humanising's seed: the same seed plays the same every time."},
                        "mute": {"type": "boolean", "description": "The row silent, whatever notes it has."},
                        "solo": {"type": "boolean", "description": "Only the soloed rows of the kit are heard."}
                    },
                    "required": ["key"],
                    "additionalProperties": false
                }
            },
            "hat": {
                "type": ["object", "null"],
                "description": "How a hosted kit hears the hi-hat openness lane: its controller and the values it calls closed and open (Superior Drummer 3: cc 4, closed 127, open 0; Addictive Drums 2: cc 4, closed 0, open 127; a Roland module: cc 4, closed 90, open 0). null takes the map away (CC 4 as drawn). Tympanum keeps its own (its hat.cc parameter).",
                "properties": {
                    "cc": {"type": "integer", "minimum": 0, "maximum": 119},
                    "closed": {"type": "integer", "minimum": 0, "maximum": 127},
                    "open": {"type": "integer", "minimum": 0, "maximum": 127}
                },
                "required": ["cc", "closed", "open"],
                "additionalProperties": false
            }
        }),
        &["track_id"],
    )
}

/// `1 row`, `3 rows` (`1 fila`, `3 filas`).
fn rows_said(n: usize) -> Said {
    Said::new(if n == 1 {
        "ai.phrase.count.rows.one"
    } else {
        "ai.phrase.count.rows.many"
    })
    .arg("n", n)
}

fn small(a: A<'_>, k: &str, lo: u8, hi: u8) -> Res<Option<u8>> {
    Ok(a.opt_in(k, f64::from(lo), f64::from(hi))?
        .map(|v| v.round() as u8))
}

/// Change a kit's feel: rows merged by key, the map set or taken away. One `SetDrumFeel`,
/// one undo step; refused whole for a value out of its range.
pub fn set_drum_feel(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let p = cx.project();
    let a = A(a);
    let id = args::track(p, a, "track_id")?;
    // `hat: null` is a value here (take the map away), so it is looked up raw.
    if !a.has("rows") && a.0.get("hat").is_none() {
        return Err(ToolError::bad("rows", "give rows, hat or both"));
    }
    let mut feel = drumfeel::feel_of(p, id)
        .cloned()
        .unwrap_or_else(|| DrumFeel::new(id));
    let mut changed = 0usize;
    let mut pads = Vec::new(); // r48:motor — the Pulsus pads' own mutes set with it
    for (i, row) in a.opt_array("rows")?.into_iter().flatten().enumerate() {
        let r = A(row);
        let k = format!("rows[{i}]");
        let key = key_of(p, id, r.req("key")?, &format!("{k}.key"))?;
        let mut f = feel.row(key).copied().unwrap_or_else(|| RowFeel::new(key));
        if let Some(v) = small(r, "swing", STRAIGHT, MAX_SWING)? {
            f.swing = v;
        }
        if let Some(g) = r.opt_choice("grid", &["1/8", "1/16"])? {
            f.grid = if g == "1/8" {
                SwingGrid::Eighths
            } else {
                SwingGrid::Sixteenths
            };
        }
        if let Some(v) = small(r, "timing_ms", 0, MAX_TIMING_MS)? {
            f.timing_ms = v;
        }
        if let Some(v) = small(r, "level_pct", 0, MAX_LEVEL_PCT)? {
            f.level_pct = v;
        }
        if let Some(v) = r.opt_u64("seed")? {
            f.seed = u32::try_from(v)
                .map_err(|_| ToolError::bad(format!("{k}.seed"), "0 to 4294967295"))?;
        }
        // r48:kits (ADR 0189)
        if let Some(v) = r.opt_bool("mute")? {
            // r48:motor — a Pulsus pad's is its own.
            let t = p.track(id).expect("checked");
            f.mute = v && !drumfeel::has_pad(t, key);
            if let Some(Command::Batch { commands, .. }) = drumfeel::mute_row(p, id, &[key], v) {
                pads.extend(
                    commands
                        .into_iter()
                        .filter(|c| !matches!(c, Command::SetDrumFeel { .. })),
                );
            }
        }
        if let Some(v) = r.opt_bool("solo")? {
            f.solo = v;
        }
        feel = feel.with_row(f);
        changed += 1;
    }
    match a.0.get("hat") {
        None => {}
        Some(Value::Null) => feel.hat = None,
        Some(h) => {
            let h = A(h);
            let m = HatCc {
                cc: small(h, "cc", 0, cantus_core::clip_lanes::MAX_CC)?
                    .ok_or_else(|| ToolError::bad("hat.cc", "required"))?,
                closed: small(h, "closed", 0, 127)?
                    .ok_or_else(|| ToolError::bad("hat.closed", "required"))?,
                open: small(h, "open", 0, 127)?
                    .ok_or_else(|| ToolError::bad("hat.open", "required"))?,
            };
            feel.hat = Some(m);
        }
    }
    if !feel.is_valid() {
        return Err(ToolError::bad("rows", "not a valid feel"));
    }
    let said = Said::new("ai.tools.set_drum_feel")
        .nested("n", rows_said(changed))
        .name("track", words::track_name(p, id));
    let rows = feel.rows.len();
    let feel = (!feel.is_empty()).then(|| Box::new(feel));
    let mut command = Command::SetDrumFeel { track: id, feel };
    if !pads.is_empty() {
        pads.push(command);
        command = Command::Batch {
            label_key: "cmd.drum_feel".into(),
            commands: pads,
        };
    }
    Ok(plan(command, said, json!({"track_id": id.0, "rows": rows})))
}

pub fn repeat_notes_schema() -> Value {
    args::object(
        json!({
            "track_id": {"type": "integer", "minimum": 0, "description": "The kit's track."},
            "pad": key_schema(),
            "from": args::s_pos("Where the first stroke falls"),
            "to": args::s_pos("Where the strokes stop (the last starts before it)"),
            "rate": {"enum": REPEAT_RATES, "description": "Strokes a beat: 2 eighths, 3 eighth triplets, 4 sixteenths, 6 sixteenth triplets, 8 32nds…"},
            "gate_pct": {"type": "integer", "minimum": 1, "maximum": 100, "description": "Each stroke's length in % of its step (default 50)."},
            "velocity": {"type": "integer", "minimum": 1, "maximum": 127, "description": "Every stroke's velocity (default 100)."},
            "ramp": {
                "type": "object",
                "description": "Velocities from one value to another across the strokes (a build or a fade), instead of velocity.",
                "properties": {
                    "from": {"type": "integer", "minimum": 1, "maximum": 127},
                    "to": {"type": "integer", "minimum": 1, "maximum": 127}
                },
                "required": ["from", "to"],
                "additionalProperties": false
            },
            "clip_id": {"type": "integer", "minimum": 1, "description": "The note clip to write into; else the note clip under the first stroke, else a new clip of whole bars."}
        }),
        &["track_id", "pad", "from", "to", "rate"],
    )
}

/// Note repeat: one pad struck at `rate` strokes a beat from `from` to `to`, as real
/// notes (each editable afterwards), one undo step.
pub fn repeat_notes(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let p = cx.project();
    let a = A(a);
    let map = p.tempo_map();
    let track = args::track(p, a, "track_id")?;
    let pad = key_of(p, track, a.req("pad")?, "pad")?;
    let from = args::pos(&map, a, "from")?;
    let to = args::pos(&map, a, "to")?;
    if to <= from {
        return Err(ToolError::bad("to", "after from"));
    }
    let rate = a.u64("rate")?;
    let rate = REPEAT_RATES
        .iter()
        .copied()
        .find(|r| u64::from(*r) == rate)
        .ok_or_else(|| ToolError::bad("rate", format!("one of {REPEAT_RATES:?}")))?;
    let gate = small(a, "gate_pct", 1, 100)?.unwrap_or(50);
    let velocity = match (a.opt_object("ramp")?, small(a, "velocity", 1, 127)?) {
        (Some(_), Some(_)) => {
            return Err(ToolError::bad("ramp", "give velocity or ramp, not both"))
        }
        (Some(_), None) => {
            let r = A(a.req("ramp")?);
            RepeatVelocity::Ramp {
                from: small(r, "from", 1, 127)?
                    .ok_or_else(|| ToolError::bad("ramp.from", "required"))?,
                to: small(r, "to", 1, 127)?.ok_or_else(|| ToolError::bad("ramp.to", "required"))?,
            }
        }
        (None, v) => RepeatVelocity::Flat(v.unwrap_or(100)),
    };
    let strokes = drumfeel::repeat(from, to, rate, gate, velocity);
    if strokes.len() > MAX_NOTES {
        return Err(ToolError::bad(
            "to",
            format!("more than {MAX_NOTES} strokes: repeat a shorter stretch per call"),
        ));
    }
    let notes: Vec<NewNote> = strokes
        .iter()
        .map(|&(at, len, velocity)| NewNote {
            at,
            len,
            pitch: pad,
            velocity,
            art: None,
            step: None,
        })
        .collect();
    let clip = a.opt_u64("clip_id")?.map(ClipId);
    let tname = words::track_name(p, track);
    let (cmds, id, created, ids) = place_notes(cx, track, clip, &notes, "Drums", false)?;
    let said = Said::new("ai.tools.repeat_notes")
        .nested("n", words::count(ids.len(), "notes"))
        .name("track", tname)
        .nested("at", words::pos(&map, from));
    Ok(plan(
        args::one(cmds, "cmd.ai.repeat_notes")?,
        said,
        json!({
            "clip_id": id.0,
            "clip_created": created,
            "note_ids": ids.iter().map(|n| n.0).collect::<Vec<_>>(),
        }),
    ))
}
