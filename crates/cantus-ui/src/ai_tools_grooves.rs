//! The groove library for agents (round 46, ADR 0178): find grooves by style, section,
//! metre, feel, tempo and words (Cantus's own and the user's saved ones), and place one on
//! a drum track — its roles on the track's own kit — or on a new Tympanum track, repeated as
//! asked. Each placement is one undo step, what the panel's drop runs.

use cantus_ai::tools_project::args::{self, plan, Res, A};
use cantus_ai::{EditPlan, Said, ToolClass, ToolCx, ToolDef, ToolError, ToolRun};
use cantus_core::drumgroove::{DrumGroove, FillLength, SectionKind};
use cantus_core::drumgroove_kit::place;
use cantus_core::drumgroove_lib::{Filter, GrooveLib};
use cantus_core::{Command, TimeSignature};
use serde_json::{json, Value};

#[rustfmt::skip]
pub static TOOLS: &[ToolDef] = &[
    ToolDef { name: "find_grooves", title: "Find drum grooves", description: "Search Cantus's drum groove library (25 styles written for Cantus, CC0: worship, worship-68, gospel, pop, rock, metal, punk, country, funk, soul, hiphop, trap, house, techno, dnb, reggae, ska, cumbia, bossa, samba, jazz, blues-shuffle, blues-128, march, waltz — each with intros, verses, choruses, bridges, endings and fills) and the user's saved grooves (ids mine/…). Filter by style, kind (intro, verse, pre-chorus, chorus, bridge, fill, ending), meter (\"6/8\"), feel (straight, swing, shuffle), a tempo it is written for, fill_length (beat, half, bar, 2bars) and words in its name or tags. Answers each groove's id, name, style, kind, meter, feel, tempo range, intensity (1–5), length in bars and tags; with no style, the styles too. Grooves are kit-independent: place_groove plays them on any drum track.", class: ToolClass::Read, input_schema: find_schema, output_schema: None, run: ToolRun::Read(find_grooves) },
    ToolDef { name: "place_groove", title: "Place a drum groove", description: "Place a groove from find_grooves as a clip: on track_id (a drum track — Tympanum, Pulsus, a General MIDI kit, a track with drum names: each role on that kit's own key) or, without it, on a new Tympanum track; at `at`, repeated `repeat` times one after the other in the one clip. Answers the clip, how many notes it holds and the roles the kit had no key for (left out). One undo step.", class: ToolClass::Edit, input_schema: place_schema, output_schema: None, run: ToolRun::Edit(place_groove) },
];

fn find_schema() -> Value {
    args::object(
        json!({
            "style": {"type": "string", "description": "A style id (rock, worship-68, bossa …)."},
            "kind": {"enum": ["intro", "verse", "pre-chorus", "chorus", "bridge", "fill", "ending"]},
            "meter": {"type": "string", "description": "A metre such as 4/4, 3/4, 6/8, 12/8."},
            "feel": {"enum": ["straight", "swing", "shuffle"]},
            "tempo": {"type": "number", "minimum": 20, "maximum": 400, "description": "Only grooves written for this tempo, BPM."},
            "fill_length": {"enum": ["beat", "half", "bar", "2bars"], "description": "Only fills of this length (implies kind fill)."},
            "text": {"type": "string", "description": "Words that must each be in the name, id, style, section or tags, in English or Spanish."},
            "limit": {"type": "integer", "minimum": 1, "maximum": 200, "default": 40}
        }),
        &[],
    )
}

fn place_schema() -> Value {
    args::object(
        json!({
            "groove_id": {"type": "string", "description": "A groove's id from find_grooves (rock/verse-a, mine/…)."},
            "track_id": args::s_id("A drum track; left out, a new Tympanum track"),
            "at": args::s_pos("Where the clip starts"),
            "repeat": {"type": "integer", "minimum": 1, "maximum": 64, "default": 1, "description": "How many times the groove is laid one after the other."}
        }),
        &["groove_id", "at"],
    )
}

/// Cantus's library and the user's saved grooves.
fn library() -> GrooveLib {
    GrooveLib::builtin().with(crate::grooves::load_user_from(&crate::grooves::user_dir()))
}

fn describe(g: &DrumGroove) -> Value {
    let bars = g.bars();
    json!({
        "id": g.id,
        "name": g.name,
        "style": g.meta.style,
        "kind": g.meta.kind.id(),
        "meter": g.meta.meter.to_string(),
        "feel": g.meta.feel.family(),
        "tempo": [g.meta.tempo.min, g.meta.tempo.max],
        "intensity": g.meta.intensity,
        "bars": bars,
        "fill_length": g.fill_length().filter(|_| g.is_fill()).map(|l| l.id()),
        "tags": g.meta.tags,
    })
}

fn parse_meter(s: &str) -> Res<TimeSignature> {
    let bad = || ToolError::BadArgument {
        name: "meter".into(),
        reason: "a metre such as 4/4".into(),
    };
    let (n, d) = s.split_once('/').ok_or_else(bad)?;
    let n: u8 = n.trim().parse().map_err(|_| bad())?;
    let d: u8 = d.trim().parse().map_err(|_| bad())?;
    Ok(TimeSignature::new(n, d))
}

fn find_grooves(_cx: &ToolCx<'_>, a: &Value) -> Res<Value> {
    let a = A(a);
    let lib = library();
    let mut f = Filter::default();
    let words = a.opt_str("text")?.unwrap_or("").to_string();
    f.style = a.opt_str("style")?.map(str::to_string);
    f.kind = match a.opt_str("kind")? {
        Some(k) => Some(
            SectionKind::from_id(k).ok_or_else(|| ToolError::BadArgument {
                name: "kind".into(),
                reason: "a section kind".into(),
            })?,
        ),
        None => None,
    };
    f.meter = a.opt_str("meter")?.map(parse_meter).transpose()?;
    f.feel = match a.opt_str("feel")? {
        Some("straight") => Some("straight"),
        Some("swing") => Some("swing"),
        Some("shuffle") => Some("shuffle"),
        Some(_) => {
            return Err(ToolError::BadArgument {
                name: "feel".into(),
                reason: "straight, swing or shuffle".into(),
            })
        }
        None => None,
    };
    f.tempo = a.opt_in("tempo", 20.0, 400.0)?;
    let fill = match a.opt_str("fill_length")? {
        Some(l) => Some(
            FillLength::from_id(l).ok_or_else(|| ToolError::BadArgument {
                name: "fill_length".into(),
                reason: "beat, half, bar or 2bars".into(),
            })?,
        ),
        None => None,
    };
    if fill.is_some() {
        f.kind = Some(SectionKind::Fill);
    }
    let limit = a.opt_u64("limit")?.unwrap_or(40).clamp(1, 200) as usize;
    let hits: Vec<&DrumGroove> = lib
        .search(&f)
        .into_iter()
        .filter(|g| fill.is_none_or(|l| g.length == l.ticks(g.meta.meter)))
        .filter(|g| crate::grooves::matches_words(g, &words))
        .collect();
    let total = hits.len();
    let mut out = json!({
        "grooves": hits.iter().take(limit).map(|g| describe(g)).collect::<Vec<_>>(),
        "total": total,
    });
    if f.style.is_none() {
        out["styles"] = json!(lib.styles());
    }
    Ok(out)
}

fn place_groove(cx: &mut ToolCx<'_>, a: &Value) -> Res<EditPlan> {
    let a = A(a);
    let id = a.str("groove_id")?;
    let lib = library();
    let g = lib
        .get(id)
        .cloned()
        .ok_or_else(|| ToolError::NotFound(format!("the groove {id}")))?;
    let map_t = cx.project().tempo_map();
    let at = args::pos(&map_t, a, "at")?;
    let repeat = a.opt_u64("repeat")?.unwrap_or(1).clamp(1, 64) as i64;
    let existing = match a.opt_u64("track_id")? {
        Some(_) => Some(args::track(cx.project(), a, "track_id")?),
        None => None,
    };
    let mut commands = Vec::new();
    let (track, map, track_name) = match existing {
        Some(t) => {
            let tr = cx.project().track(t).expect("checked");
            (t, crate::grooves::kit_map(tr), tr.name.clone())
        }
        None => {
            let mut tr = cx.bus_mut().new_track(crate::i18n::t("grooves.new_track"));
            tr.instrument = crate::grooves::tympanum_spec();
            let id = tr.id;
            let map = crate::grooves::kit_map(&tr);
            let name = tr.name.clone();
            let index = cx.project().tracks.len();
            commands.push(Command::InsertTrack {
                index,
                track: Box::new(tr),
            });
            (id, map, name)
        }
    };
    let length = cantus_core::Ticks(g.length.0 * repeat);
    let mut clip = cx
        .bus_mut()
        .new_clip(crate::grooves::clip_name(&g), at, length);
    let mut missing = Vec::new();
    for r in 0..repeat {
        let placed = place(&g, &map, cantus_core::Ticks(g.length.0 * r));
        for role in placed.missing {
            if !missing.contains(&role) {
                missing.push(role);
            }
        }
        for n in placed.notes {
            let note = cx
                .bus_mut()
                .new_note(n.start, n.length, n.pitch, n.velocity);
            clip.notes.push(note);
        }
    }
    let notes = clip.notes.len();
    let clip_id = clip.id;
    commands.push(Command::InsertClip {
        track,
        clip: Box::new(clip),
    });
    let said = Said::new("grooves.ai.placed")
        .name("groove", crate::grooves::display_name(&g))
        .name("track", args::clean(&track_name));
    Ok(plan(
        args::one(commands, "cmd.grooves.place")?,
        said,
        json!({
            "clip_id": clip_id.0,
            "track_id": track.0,
            "track_created": existing.is_none(),
            "notes": notes,
            "missing_roles": missing.iter().map(|r| r.id()).collect::<Vec<_>>(),
        }),
    ))
}
