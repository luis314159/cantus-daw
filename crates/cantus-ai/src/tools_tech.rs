//! r45:roll-views — the techniques' tools (ADR 0172): what a track's instrument can be told
//! about how each note is played (`get_play_profile`), the techniques a clip's notes hold
//! (`get_note_techniques`, with each note's string and fret on a fretted instrument), and
//! setting them (`set_note_techniques`: one `SetNoteTech`, one undo step).
//!
//! A technique is a word, as the song file stores it: `"palm_mute"`, `"pizzicato"`,
//! `"bend=200"` (a bend's cents), `"harmonic=3"` (its partial), `"dir.down"` (a down stroke or
//! bow), `"string.2"` (MusicXML's numbering, 1 the highest). A note holds one technique of
//! each group. A technique the instrument does not offer is refused, naming those it does.

use super::args::{self, plan, Res, A};
use super::words;
use crate::tool::{EditPlan, Said, ToolCx, ToolError};
use cantus_core::play_profile::{NoteTech, Param, TechId, TECHS};
use cantus_core::play_profile_inst::{Family, PlayProfile};
use cantus_core::{Command, NoteId, Project, TrackId};
use serde_json::{json, Value};

/// The most notes one call sets.
pub const MAX_TECH_NOTES: usize = 4096;

fn family(f: Family) -> &'static str {
    match f {
        Family::Plain => "plain",
        Family::Bowed => "bowed",
        Family::RecordedStrings => "recorded_strings",
        Family::Plucked => "plucked",
        Family::Piano => "piano",
        Family::Drums => "drums",
        Family::Hosted => "hosted",
    }
}

fn profile(p: &Project, id: TrackId) -> PlayProfile {
    // r47:drummer — a track the user plays as a kit offers the rudiments (ADR 0183).
    cantus_core::play_profile_inst::track_profile(p.track(id).expect("checked"))
}

/// A technique as the tools describe it.
fn tech_json(id: TechId) -> Value {
    let d = TECHS.iter().find(|d| d.id == id);
    let (param, range) = match d.map(|d| d.param) {
        Some(Param::Cents) => ("cents", json!([-1200, 1200])),
        Some(Param::Semitones) => ("semitones", json!([-24, 24])),
        Some(Param::Partial) => ("partial", json!([0, 8])),
        _ => ("none", Value::Null),
    };
    let mut v = json!({
        "name": id.name(),
        "group": format!("{:?}", id.group()).to_lowercase(),
        "value": param,
    });
    if !range.is_null() {
        v["range"] = range;
    }
    v
}

pub fn get_play_profile_schema() -> Value {
    args::object(
        json!({"track_id": {"type": "integer", "minimum": 0, "description": "The track whose instrument is asked."}}),
        &["track_id"],
    )
}

/// The track's playing profile: what its instrument offers.
pub fn get_play_profile(cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let p = cx.project();
    let id = args::track(p, A(a), "track_id")?;
    let t = p.track(id).expect("checked");
    let pr = profile(p, id);
    let mut v = json!({
        "track_id": id.0,
        "family": family(pr.family),
        "techniques": pr.techs.iter().map(|t| tech_json(*t)).collect::<Vec<_>>(),
        "direction": pr.dir,
        "strings": pr.strings,
    });
    if let Some(tu) = tab_tuning(p, id) {
        v["tuning"] = json!({
            "open": tu.open.iter().map(|k| cantus_core::harmony::pitch_name(*k)).collect::<Vec<_>>(),
            "open_keys": tu.open,
            "capo": tu.capo,
        });
    }
    let mut names: Vec<Value> = t
        .score
        .drum_names
        .iter()
        .map(|d| json!({"key": d.key, "name": d.name}))
        .collect();
    for k in &pr.key_names {
        if !t.score.drum_names.iter().any(|d| d.key == k.key) {
            names.push(json!({"key": k.key, "name": k.name}));
        }
    }
    if !names.is_empty() {
        v["key_names"] = Value::Array(names);
    }
    // r47:drummer (ADR 0183) — a kit's feel: its rows, its hi-hat map, the limits.
    if pr.family == Family::Drums
        || pr.offers(cantus_core::play_profile::tech::FLAM)
        || cantus_core::drumfeel::feel_of(p, id).is_some()
    {
        v["drum_feel"] = super::drummer::feel_json(p, id);
    }
    if let Some((lo, hi)) = pr.hidden_keys {
        v["key_switch_keys"] = json!([lo, hi]);
    }
    if let Some(l) = &t.score.live {
        v["live"] = serde_json::to_value(l).unwrap_or(Value::Null);
    }
    Ok(v)
}

/// The tuning a track's tablature is written for: its own, or a plucked string's standard.
fn tab_tuning(p: &Project, id: TrackId) -> Option<cantus_core::tab::Tuning> {
    let t = p.track(id)?;
    if let Some(tu) = &t.score.tab {
        return Some(tu.clone());
    }
    let pr = profile(p, id);
    (pr.family == Family::Plucked).then(|| pr.default_tuning()) // r45 fix-engine (B-M2)
}

pub fn get_note_techniques_schema() -> Value {
    args::object(
        json!({"clip_id": {"type": "integer", "minimum": 1, "description": "The note clip."}}),
        &["clip_id"],
    )
}

/// Each note's techniques (words), and on a fretted instrument its string and fret.
pub fn get_note_techniques(cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let p = cx.project();
    let (tid, clip) = args::clip(p, A(a), "clip_id")?;
    let map = p.tempo_map();
    let tuning = tab_tuning(p, tid);
    let places = tuning.as_ref().map(|tu| {
        let tab: Vec<cantus_core::tab::TabNote> = clip
            .notes
            .iter()
            .map(|n| cantus_core::tab::TabNote::of(n.start, n.pitch, n.tech.as_ref()))
            .collect();
        cantus_core::tab::finger(tu, &tab)
    });
    let notes: Vec<Value> = clip
        .notes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let at = clip.start - clip.offset + n.start;
            let mut v = json!({
                "id": n.id.0,
                "start": args::pos_json(&map, at),
                "pitch": n.pitch,
                "name": cantus_core::harmony::pitch_name(n.pitch),
                "tech": n.tech.map(|t| t.words()).unwrap_or_default(),
            });
            if let Some(Some(pl)) = places.as_ref().map(|p| p[i]) {
                v["string"] = json!(pl.string);
                v["fret"] = json!(pl.fret);
            }
            v
        })
        .collect();
    Ok(json!({
        "clip_id": clip.id.0,
        "track_id": tid.0,
        "notes": notes,
    }))
}

pub fn set_note_techniques_schema() -> Value {
    args::object(
        json!({
            "clip_id": {"type": "integer", "minimum": 1, "description": "The note clip."},
            "notes": {
                "type": "array",
                "minItems": 1,
                "maxItems": MAX_TECH_NOTES,
                "description": "Each note's techniques, replacing what it held.",
                "items": {
                    "type": "object",
                    "properties": {
                        "note_id": {"type": "integer", "minimum": 1},
                        "tech": {
                            "type": ["array", "null"],
                            "items": {"type": "string"},
                            "description": "Words as get_note_techniques gives them: a technique's name (get_play_profile lists the instrument's), with =value for one that takes it (\"bend=200\" cents, \"harmonic=3\" partial, \"slide=-2\" semitones); \"dir.down\" or \"dir.up\"; \"string.1\"…\"string.7\". Empty or null: the instrument decides."
                        }
                    },
                    "required": ["note_id", "tech"],
                    "additionalProperties": false
                }
            }
        }),
        &["clip_id", "notes"],
    )
}

/// Set each named note's techniques: one `SetNoteTech`, one undo step. Refused whole for a
/// word Cantus does not know, a technique the instrument does not offer, a direction or a
/// string it does not take, a note not in the clip or named twice.
pub fn set_note_techniques(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let p = cx.project();
    let (tid, clip) = args::clip(p, A(a), "clip_id")?;
    let pr = profile(p, tid);
    let items = A(a).array("notes")?;
    if items.len() > MAX_TECH_NOTES {
        return Err(ToolError::bad("notes", "too many notes in one call"));
    }
    let mut techs: Vec<(NoteId, Option<NoteTech>)> = Vec::with_capacity(items.len());
    for (k, it) in items.iter().enumerate() {
        let name = format!("notes[{k}]");
        let id = NoteId(A(it).u64("note_id")?);
        if !clip.notes.iter().any(|n| n.id == id) {
            return Err(ToolError::NotFound(format!(
                "note {} in clip {}",
                id.0, clip.id.0
            )));
        }
        if techs.iter().any(|(n, _)| *n == id) {
            return Err(ToolError::bad(&name, "the note is named twice"));
        }
        let words: Vec<String> = match it.get("tech") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(w)) => w
                .iter()
                .map(|x| {
                    x.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| ToolError::bad(&name, "each technique is a word"))
                })
                .collect::<Res<_>>()?,
            Some(_) => return Err(ToolError::bad(&name, "tech is a list of words")),
        };
        let t = NoteTech::from_words(&words).map_err(|e| ToolError::bad(&name, e))?;
        let (_, dropped) = pr.keep(&t);
        if !dropped.is_empty() {
            let offered: Vec<String> = pr.techs.iter().map(|t| t.name()).collect();
            let mut what: Vec<String> = dropped.techs.iter().map(|t| t.name()).collect();
            if dropped.dir {
                what.push("a direction".into());
            }
            if dropped.string {
                what.push(format!("a string beyond {}", pr.strings));
            }
            return Err(ToolError::bad(
                &name,
                format!(
                    "this instrument ({}) does not play {}; it offers: {}",
                    family(pr.family),
                    what.join(", "),
                    if offered.is_empty() {
                        "no techniques".to_string()
                    } else {
                        offered.join(", ")
                    }
                ),
            ));
        }
        techs.push((id, t.non_empty()));
    }
    let n = techs.len();
    let said = Said::new("ai.tools.set_note_techniques")
        .nested("n", words::count(n, "notes"))
        .name("track", words::track_name(p, tid));
    Ok(plan(
        Command::SetNoteTech {
            track: tid,
            clip: clip.id,
            techs,
        },
        said,
        json!({"clip_id": clip.id.0, "notes": n}),
    ))
}
