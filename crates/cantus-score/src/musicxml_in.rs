//! MusicXML in: a partwise file's notes, as a part's notes on the timeline — with its
//! tempo, metres and key — so a score written elsewhere comes in as a clip.
//!
//! Read: pitches (with each part's transposition back to sounding), durations through
//! `<divisions>`, chords, voices and staves through `<backup>`/`<forward>`, ties joined
//! into one note, velocity from the note's `dynamics` attribute or the last dynamic
//! marking, tempo from `<sound tempo>`, metres and the key. Grace and cue notes are left
//! out (they take no time of their own). A note's articulation and bow are read from its
//! `<notations>` (r42 fix2-model).

use cantus_core::time::{TimeSignature, PPQ};

/// A note read from MusicXML: start and length in Cantus ticks.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InNote {
    pub start: i64,
    pub len: i64,
    pub pitch: u8,
    pub velocity: u8,
    /// r45:roll-views (ADR 0172; before it the articulation and bow of ADR 0158): its
    /// techniques, from its first piece's `<notations>` and the passage's words
    /// ([`crate::musicxml_tech::read`]); `None` where it has none.
    pub tech: Option<cantus_core::play_profile::NoteTech>,
}

/// r42 fix2-model — a `<note>`'s bowed view (ADR 0158), from its techniques as
/// [`crate::musicxml_tech::read`] reads them with no passage words.
pub fn art_of(note: roxmltree::Node) -> Option<cantus_core::note_art::NoteArt> {
    crate::musicxml_tech::read(note, &Default::default()).and_then(|t| t.art())
}

/// A part read from MusicXML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InPart {
    pub name: String,
    pub notes: Vec<InNote>,
    /// r45:roll-views — the tuning its `<staff-details>` give (a fretted part's).
    pub tab: Option<cantus_core::tab::Tuning>,
    /// r45:tab-staff (ADR 0172's amendment) — how the file writes a fretted part: a staff
    /// and its linked tablature (a staff with a TAB clef beside one without), the tablature
    /// alone, or a staff with a tuning; `None` for a part that is not fretted.
    pub tab_staff: Option<cantus_core::notation::TabStaff>,
}

/// A whole file read.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub title: String,
    pub composer: String,
    pub parts: Vec<InPart>,
    /// `(tick, quarter notes per minute)`.
    pub tempo: Vec<(i64, f64)>,
    pub metres: Vec<(i64, TimeSignature)>,
    /// Fifths (the concert key's) and mode, from the first part's first key.
    pub key: Option<(i8, crate::model::KeyMode)>,
}

/// Why a file could not be read.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ImportError {
    #[error("not XML: {0}")]
    Xml(String),
    #[error("a timewise MusicXML file (only partwise files are read)")]
    Timewise,
    #[error("not a MusicXML score")]
    NotMusicXml,
    #[error("a compressed .mxl file: unpack it first")]
    Compressed,
}

/// The velocity a dynamic marking reads as (MuseScore's values).
fn dynamic_velocity(name: &str) -> Option<u8> {
    Some(match name {
        "pppp" => 10,
        "ppp" => 16,
        "pp" => 33,
        "p" => 49,
        "mp" => 64,
        "mf" => 80,
        "f" => 96,
        "ff" => 112,
        "fff" | "ffff" => 127,
        "sf" | "sfz" | "fz" => 112,
        _ => return None,
    })
}

fn child<'a>(n: roxmltree::Node<'a, 'a>, name: &str) -> Option<roxmltree::Node<'a, 'a>> {
    n.children().find(|c| c.has_tag_name(name))
}

fn text<'a>(n: roxmltree::Node<'a, 'a>, name: &str) -> Option<&'a str> {
    child(n, name).and_then(|c| c.text()).map(str::trim)
}

fn num<T: std::str::FromStr>(n: roxmltree::Node, name: &str) -> Option<T> {
    text(n, name).and_then(|t| t.parse().ok())
}

/// Read a MusicXML document (the text of a `.musicxml` / `.xml` file).
pub fn read(xml: &str) -> Result<Imported, ImportError> {
    if xml.starts_with("PK") {
        return Err(ImportError::Compressed);
    }
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(xml, opts)
        .map_err(|e| ImportError::Xml(e.to_string()))?;
    let root = doc.root_element();
    if root.has_tag_name("score-timewise") {
        return Err(ImportError::Timewise);
    }
    if !root.has_tag_name("score-partwise") {
        return Err(ImportError::NotMusicXml);
    }
    let title = child(root, "work")
        .and_then(|w| text(w, "work-title"))
        .or_else(|| text(root, "movement-title"))
        .unwrap_or("")
        .to_string();
    let composer = child(root, "identification")
        .and_then(|i| {
            i.children()
                .find(|c| c.has_tag_name("creator") && c.attribute("type") == Some("composer"))
        })
        .and_then(|c| c.text())
        .unwrap_or("")
        .trim()
        .to_string();
    let names: Vec<(String, String)> = child(root, "part-list")
        .map(|pl| {
            pl.children()
                .filter(|c| c.has_tag_name("score-part"))
                .map(|sp| {
                    (
                        sp.attribute("id").unwrap_or("").to_string(),
                        text(sp, "part-name").unwrap_or("").to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut out = Imported {
        title,
        composer,
        parts: Vec::new(),
        tempo: Vec::new(),
        metres: Vec::new(),
        key: None,
    };
    for (pi, part) in root
        .children()
        .filter(|c| c.has_tag_name("part"))
        .enumerate()
    {
        let id = part.attribute("id").unwrap_or("");
        let name = names
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| format!("Part {}", pi + 1));
        let mut tab = None; // r45:roll-views
        let mut tab_staff = None; // r45:tab-staff
        let notes = read_part(part, pi == 0, &mut out, &mut tab, &mut tab_staff);
        out.parts.push(InPart {
            name,
            notes,
            tab,
            tab_staff,
        });
    }
    out.tempo.sort_by_key(|t| t.0);
    out.tempo.dedup_by_key(|t| t.0);
    out.metres.sort_by_key(|m| m.0);
    out.metres.dedup_by_key(|m| m.0);
    Ok(out)
}

fn read_part(
    part: roxmltree::Node,
    first: bool,
    out: &mut Imported,
    tab: &mut Option<cantus_core::tab::Tuning>,
    tab_staff: &mut Option<cantus_core::notation::TabStaff>, // r45:tab-staff
) -> Vec<InNote> {
    let mut notes: Vec<InNote> = Vec::new();
    let mut divisions: i64 = 1;
    let mut chromatic: i32 = 0;
    let mut measure_start: i64 = 0;
    let mut velocity: u8 = 80;
    let mut runs = crate::musicxml_tech::Runs::default(); // r45:roll-views
    let mut graces = crate::musicxml_tech::Graces::default(); // r47:drummer
                                                              // r45:roll-views — the staves written as tablature (a `TAB` clef): MuseScore and Guitar
                                                              // Pro write a guitar's notes twice, on a staff and on its tab; the tab's are the same
                                                              // notes, so they lend their string to the staff's and are not read twice.
    let mut tab_staves: Vec<u32> = Vec::new();
    let mut staves_n: usize = 1;
    let mut tab_lines: Option<u8> = None; // r45:tab-staff — a tablature's `<staff-lines>`
                                          // Open ties by pitch: the note they continue.
    let mut open: Vec<(u8, usize)> = Vec::new();
    let mut slurs = crate::musicxml_slurs::Slurs::default(); // r51:conductor
    let mut last_metre: Option<TimeSignature> = None;
    for m in part.children().filter(|c| c.has_tag_name("measure")) {
        let mut cursor: i64 = 0;
        let mut longest: i64 = 0;
        let mut last_start: i64 = 0;
        let ticks = |div: i64, d: i64| d * PPQ / div.max(1);
        for el in m.children().filter(|c| c.is_element()) {
            match el.tag_name().name() {
                "attributes" => {
                    // r45:roll-views — a fretted part's tuning.
                    if let Some(sd) = child(el, "staff-details") {
                        if tab.is_none() {
                            *tab = crate::musicxml_tech::read_tuning(sd);
                        }
                    }
                    // r45:tab-staff — the lines a tablature staff says it has.
                    for sd in el.children().filter(|c| c.has_tag_name("staff-details")) {
                        if let Some(l) = num::<u8>(sd, "staff-lines") {
                            tab_lines = tab_lines.or(Some(l));
                        }
                    }
                    if let Some(d) = num::<i64>(el, "divisions") {
                        divisions = d.max(1);
                    }
                    if let Some(n) = num::<usize>(el, "staves") {
                        staves_n = n.max(1);
                    }
                    for c in el.children().filter(|c| c.has_tag_name("clef")) {
                        let n: u32 = c
                            .attribute("number")
                            .and_then(|n| n.parse().ok())
                            .unwrap_or(1);
                        if text(c, "sign") == Some("TAB") {
                            if !tab_staves.contains(&n) {
                                tab_staves.push(n);
                            }
                        } else {
                            tab_staves.retain(|s| *s != n);
                        }
                    }
                    if let Some(k) = child(el, "key") {
                        if first && out.key.is_none() {
                            let f = num::<i8>(k, "fifths").unwrap_or(0);
                            let mode = crate::model::KeyMode::from_musicxml(
                                text(k, "mode").unwrap_or("major"),
                            );
                            out.key = Some((f, mode));
                        }
                    }
                    if let Some(t) = child(el, "time") {
                        if let (Some(b), Some(bt)) =
                            (num::<u8>(t, "beats"), num::<u8>(t, "beat-type"))
                        {
                            let sig = TimeSignature::new(b, bt);
                            if first && last_metre != Some(sig) {
                                out.metres.push((measure_start + cursor, sig));
                            }
                            last_metre = Some(sig);
                        }
                    }
                    if let Some(t) = child(el, "transpose") {
                        chromatic = num::<i32>(t, "chromatic").unwrap_or(0)
                            + 12 * num::<i32>(t, "octave-change").unwrap_or(0);
                    }
                }
                "direction" => {
                    if let Some(s) = child(el, "sound") {
                        if let Some(t) = s.attribute("tempo").and_then(|t| t.parse::<f64>().ok()) {
                            if first && t > 0.0 {
                                out.tempo.push((measure_start + cursor, t));
                            }
                        }
                    }
                    for dt in el.children().filter(|c| c.has_tag_name("direction-type")) {
                        // r45:roll-views — a passage's technique words (pizz. … arco, P.M.
                        // and its dashes).
                        for w in dt.children().filter(|c| c.has_tag_name("words")) {
                            if let Some(t) = w.text() {
                                runs.words(t);
                            }
                        }
                        if child(dt, "dashes").and_then(|d| d.attribute("type")) == Some("stop") {
                            runs.dashes_stop();
                        }
                        if let Some(dy) = child(dt, "dynamics") {
                            if let Some(v) = dy
                                .children()
                                .filter(|c| c.is_element())
                                .find_map(|c| dynamic_velocity(c.tag_name().name()))
                            {
                                velocity = v;
                            }
                        }
                    }
                }
                "sound" => {
                    if let Some(t) = el.attribute("tempo").and_then(|t| t.parse::<f64>().ok()) {
                        if first && t > 0.0 {
                            out.tempo.push((measure_start + cursor, t));
                        }
                    }
                }
                "backup" => {
                    cursor -= ticks(divisions, num::<i64>(el, "duration").unwrap_or(0));
                    cursor = cursor.max(0);
                }
                "forward" => {
                    cursor += ticks(divisions, num::<i64>(el, "duration").unwrap_or(0));
                    longest = longest.max(cursor);
                }
                "note" => {
                    // r47:drummer (ADR 0183) — a grace of the next note's pitch is its rudiment.
                    if child(el, "grace").is_some() && child(el, "cue").is_none() {
                        slurs.marks(el, measure_start + cursor, true); // r51:conductor
                        if let Some(p) = child(el, "pitch") {
                            graces.grace(pitch_of(p, chromatic));
                        }
                        continue;
                    }
                    if child(el, "grace").is_some() || child(el, "cue").is_some() {
                        continue;
                    }
                    let dur = ticks(divisions, num::<i64>(el, "duration").unwrap_or(0));
                    let is_chord = child(el, "chord").is_some();
                    let start = if is_chord { last_start } else { cursor };
                    if !is_chord {
                        last_start = cursor;
                        cursor += dur;
                        longest = longest.max(cursor);
                    }
                    let Some(p) = child(el, "pitch") else {
                        continue;
                    };
                    let step = text(p, "step").unwrap_or("C");
                    let alter: f64 = text(p, "alter").and_then(|a| a.parse().ok()).unwrap_or(0.0);
                    let octave: i32 = num(p, "octave").unwrap_or(4);
                    let pc = match step {
                        "C" => 0,
                        "D" => 2,
                        "E" => 4,
                        "F" => 5,
                        "G" => 7,
                        "A" => 9,
                        "B" => 11,
                        _ => 0,
                    };
                    let midi = (octave + 1) * 12 + pc + alter.round() as i32 + chromatic;
                    let pitch = midi.clamp(0, 127) as u8;
                    let vel = el
                        .attribute("dynamics")
                        .and_then(|d| d.parse::<f64>().ok())
                        .map(|d| (d * 0.9).round().clamp(1.0, 127.0) as u8)
                        .unwrap_or(velocity);
                    let ties: Vec<&str> = el
                        .children()
                        .filter(|c| c.has_tag_name("tie"))
                        .filter_map(|c| c.attribute("type"))
                        .collect();
                    let abs = measure_start + start;
                    // r45:roll-views — a tab staff's note that a staff already holds.
                    let staff: u32 = num(el, "staff").unwrap_or(1);
                    if tab_staves.contains(&staff) && staves_n > tab_staves.len() {
                        // r45:tab-staff — a tied continuation's twin is the note it lengthened.
                        let stop = ties.contains(&"stop");
                        let twin = notes.iter_mut().rev().find(|n| {
                            n.pitch == pitch
                                && (n.start == abs
                                    || (stop && n.start < abs && n.start + n.len >= abs + dur))
                        });
                        if let Some(n) = twin {
                            // r47:drummer — its graces are the staff's note's, said already.
                            let _ = graces.note(is_chord, pitch, None);
                            let read = crate::musicxml_tech::read(el, &runs);
                            runs.note(el); // r45 fix-engine (C-6)
                            if let Some(t) = read {
                                let mut merged = n.tech.unwrap_or_default();
                                for x in t.iter() {
                                    if merged.get(x.id.group()).is_none() {
                                        merged = merged.with(x);
                                    }
                                }
                                merged.string = merged.string.or(t.string);
                                merged.dir = merged.dir.or(t.dir);
                                n.tech = merged.non_empty();
                            }
                            continue;
                        }
                    }
                    slurs.marks(el, abs, false); // r51:conductor
                    let tech = crate::musicxml_tech::read(el, &runs);
                    let tech = graces.note(is_chord, pitch, tech); // r47:drummer
                    runs.note(el); // r45 fix-engine (C-6): the wavy lines it starts or stops
                    let stop = ties.contains(&"stop");
                    let start_tie = ties.contains(&"start");
                    let joined = if stop {
                        open.iter()
                            .position(|(op, idx)| {
                                *op == pitch && notes[*idx].start + notes[*idx].len == abs
                            })
                            .map(|k| open.remove(k).1)
                    } else {
                        None
                    };
                    let idx = match joined {
                        Some(i) => {
                            notes[i].len += dur;
                            i
                        }
                        None => {
                            notes.push(InNote {
                                start: abs,
                                len: dur,
                                pitch,
                                velocity: vel,
                                tech,
                            });
                            slurs.voice(el); // r51:conductor
                            notes.len() - 1
                        }
                    };
                    if start_tie {
                        open.push((pitch, idx));
                    }
                }
                _ => {}
            }
        }
        // A measure is as long as what it holds (an implicit pickup bar is shorter).
        measure_start += longest;
    }
    // A transposing part's key is written transposed: the song's key is its concert key.
    if first && chromatic != 0 {
        if let Some((f, mode)) = out.key {
            let concert = (f as i32 + 7 * chromatic).rem_euclid(12);
            let concert = if concert > 6 { concert - 12 } else { concert };
            out.key = Some((concert as i8, mode));
        }
    }
    slurs.write_into(&mut notes); // r51:conductor — before the notes change places
    notes.retain(|n| n.len > 0);
    notes.sort_by_key(|n| (n.start, n.pitch));
    // r45:tab-staff — how the part is written: a TAB clef beside a staff's, alone, or none.
    use cantus_core::notation::TabStaff;
    *tab_staff = if !tab_staves.is_empty() {
        if tab.is_none() {
            let strings = tab_lines.unwrap_or(6);
            *tab = Some(cantus_core::tab::Tuning::standard(strings));
        }
        Some(if staves_n > tab_staves.len() {
            TabStaff::StaffAndTab
        } else {
            TabStaff::TabOnly
        })
    } else {
        tab.is_some().then_some(TabStaff::Staff)
    };
    notes
}

/// r47:drummer — a grace note's MIDI pitch (its `<pitch>`, as a note's is read).
fn pitch_of(p: roxmltree::Node, chromatic: i32) -> u8 {
    let step = text(p, "step").unwrap_or("C");
    let alter: f64 = text(p, "alter").and_then(|a| a.parse().ok()).unwrap_or(0.0);
    let octave: i32 = num(p, "octave").unwrap_or(4);
    let pc = match step {
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => 0,
    };
    ((octave + 1) * 12 + pc + alter.round() as i32 + chromatic).clamp(0, 127) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_what_it_cannot_read() {
        assert_eq!(read("PK\u{3}\u{4}"), Err(ImportError::Compressed));
        assert_eq!(
            read("<score-timewise version=\"4.0\"/>").unwrap_err(),
            ImportError::Timewise
        );
        assert!(matches!(read("<html/>"), Err(ImportError::NotMusicXml)));
        assert!(matches!(read("not xml <"), Err(ImportError::Xml(_))));
    }
}
