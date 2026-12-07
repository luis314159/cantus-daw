//! The groove text format (ADR 0178): what the built-in library is written in and what a
//! saved groove is stored as — a drummer's tab a person reads, writes and diffs.
//!
//! ```text
//! # SPDX-License-Identifier: CC0-1.0
//! style rock                 (file defaults: every groove below takes them …)
//! meter 4/4
//! feel straight              (straight | swing8 58 | swing16 56 | shuffle)
//! tempo 90-160
//! human 3 6                  (± ticks of timing, ± velocity: a seeded, repeatable hand)
//!
//! groove verse-a Verse A     (… until it says otherwise)
//! kind verse                 (intro verse pre-chorus chorus bridge fill ending)
//! intensity 2                (1 … 5)
//! bars 2                     (a fill: length beat | half | bar | 2bars)
//! tags eighths backbeat
//! hat        |x-s-x-s-X-s-x-s-|x-s-x-s-X-s-x-s-|
//! snare +6   |----X-------X---|----X--g----X-g-|
//! kick       |x-------x-x-----|x-------x-----x-|
//! hit 2:4:360 hat.open x -4  (bar:beat:tick, role, velocity, shift — exact, no feel added)
//! ```
//!
//! **A grid row** is a role, an optional shift in ticks (a laid-back snare, a pushed hat),
//! and one segment per bar between bars (`|`); a fill shorter than a bar has one segment
//! of its length. A segment's characters divide it evenly — 16 in a 4/4 bar are 16ths, 12
//! are eighth-note triplets, 24 sixteenth triplets, 32 thirty-seconds; spaces are ignored.
//! Each character is a rest (`-` or `.`) or a stroke's dynamic: `g` ghost, `s` soft,
//! `m` medium, `x` normal, `X` accent, `!` as hard as it goes, or `1`–`9`. The feel's
//! swing, the row's shift and the human hand go into each hit's [`Hit::shift`]; the grid
//! place stays in [`Hit::at`].
//!
//! **A hit line** is one stroke written exactly (what a saved groove from a played part
//! needs): its grid place, velocity (a glyph or 1–127) and shift, nothing added.
//!
//! **Words a person typed** — a groove's name, its style, its tags — are written with `%`,
//! `#`, control characters (and, at a name's ends or inside a tag, white space) as `%XX`,
//! each byte of their UTF-8, so « #» in «Funk #2» is never read as a comment and every
//! character reads back exactly (review r46 #6). `%` followed by anything but two hex
//! digits stays as it is.

use crate::drumgroove::{
    DrumGroove, Feel, FillLength, GrooveMeta, Hit, Role, SectionKind, SwingOn, TempoRange,
};
use crate::time::{Ticks, TimeSignature};
use std::fmt::Write as _;

/// The line a built-in library file must carry (the validator checks it).
pub const CC0_LINE: &str = "# SPDX-License-Identifier: CC0-1.0";

/// The most hits a groove may hold, and the most grooves a file (a bound for every loop
/// that reads someone else's file).
pub const MAX_HITS: usize = 4096;
pub const MAX_GROOVES: usize = 512;

/// A line the format does not accept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based.
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// A parsed file.
#[derive(Clone, Debug, PartialEq)]
pub struct GrooveFile {
    pub grooves: Vec<DrumGroove>,
    /// Whether its header carries [`CC0_LINE`] (in the comment lines before anything else).
    pub cc0: bool,
}

/// The velocity a glyph writes.
pub fn glyph_velocity(c: char) -> Option<u8> {
    Some(match c {
        'g' => 30,
        's' => 55,
        'm' => 75,
        'x' => 95,
        'X' => 115,
        '!' => 127,
        '1'..='9' => {
            let n = c as u32 - '0' as u32;
            ((127 * n + 4) / 9) as u8
        }
        _ => return None,
    })
}

/// The glyph that writes exactly this velocity, if one does.
pub fn velocity_glyph(v: u8) -> Option<char> {
    "gsmxX!".chars().find(|c| glyph_velocity(*c) == Some(v))
}

fn is_rest(c: char) -> bool {
    c == '-' || c == '.'
}

/// The file defaults and one groove's own settings, as they are read.
#[derive(Clone, Debug)]
struct Settings {
    style: String,
    meter: TimeSignature,
    feel: Feel,
    tempo: Option<TempoRange>,
    human: (i64, i64),
    tags: Vec<String>,
}

#[derive(Debug)]
struct Open {
    id: String,
    name: String,
    line: usize,
    set: Settings,
    kind: Option<SectionKind>,
    intensity: Option<u8>,
    length: Option<Length>,
    tags: Vec<String>,
    rows: Vec<(usize, Role, i64, String)>,
    hits: Vec<(usize, String)>,
}

#[derive(Copy, Clone, Debug)]
enum Length {
    Bars(i64),
    Fill(FillLength),
}

fn err(line: usize, message: impl Into<String>) -> ParseError {
    ParseError {
        line,
        message: message.into(),
    }
}

/// SplitMix64: the human hand's repeatable dice.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// FNV-1a of a groove's id: its seed.
fn seed(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A value in `-amp ..= amp` from a hash.
fn dice(h: u64, amp: i64) -> i64 {
    if amp <= 0 {
        0
    } else {
        (h % (2 * amp as u64 + 1)) as i64 - amp
    }
}

fn parse_meter(s: &str, line: usize) -> Result<TimeSignature, ParseError> {
    let (n, d) = s
        .split_once('/')
        .ok_or_else(|| err(line, format!("a metre is n/d, not {s:?}")))?;
    let n: u8 = n
        .trim()
        .parse()
        .map_err(|_| err(line, format!("no metre {s:?}")))?;
    let d: u8 = d
        .trim()
        .parse()
        .map_err(|_| err(line, format!("no metre {s:?}")))?;
    let meter = TimeSignature::new(n, d);
    if !metre_held(meter) {
        return Err(err(line, format!("no metre {n}/{d}")));
    }
    Ok(meter)
}

/// Whether a project can hold `meter` (what `SetTimeSignature` accepts: a numerator 1 …
/// 255, a denominator 1, 2, 4, 8, 16 or 32) — every one a groove file reads (review r46 #7).
pub fn metre_held(meter: TimeSignature) -> bool {
    meter.numerator >= 1 && matches!(meter.denominator, 1 | 2 | 4 | 8 | 16 | 32)
}

/// Words a person typed, written so they read back exactly (see the module's doc): white
/// space at their ends always, and every white space with `spaces` (a tag, one word of a
/// list).
pub fn escape(s: &str, spaces: bool) -> String {
    let n = s.chars().count();
    let mut out = String::with_capacity(s.len());
    for (i, c) in s.chars().enumerate() {
        let edge = i == 0 || i + 1 == n;
        if c == '%' || c == '#' || c.is_control() || (c.is_whitespace() && (spaces || edge)) {
            let mut b = [0u8; 4];
            for byte in c.encode_utf8(&mut b).bytes() {
                let _ = write!(out, "%{byte:02X}");
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// [`escape`] undone: each `%XX` back to its byte (anything else as it is).
pub fn unescape(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let hex = |c: u8| (c as char).to_digit(16);
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

fn parse_feel(words: &[&str], line: usize) -> Result<Feel, ParseError> {
    let pct = |w: Option<&&str>| -> Result<u8, ParseError> {
        let p: u8 = w
            .ok_or_else(|| err(line, "a swing needs its percent"))?
            .trim_end_matches('%')
            .parse()
            .map_err(|_| err(line, "a swing's percent"))?;
        if !(50..=75).contains(&p) {
            return Err(err(line, "a swing is 50 … 75 %"));
        }
        Ok(p)
    };
    match words.first().copied() {
        Some("straight") => Ok(Feel::Straight),
        Some("shuffle") => Ok(Feel::Shuffle),
        Some("swing8") => Ok(Feel::Swing {
            on: SwingOn::Eighths,
            percent: pct(words.get(1))?,
        }),
        Some("swing16") => Ok(Feel::Swing {
            on: SwingOn::Sixteenths,
            percent: pct(words.get(1))?,
        }),
        other => Err(err(line, format!("no feel {other:?}"))),
    }
}

fn parse_tempo(s: &str, line: usize) -> Result<TempoRange, ParseError> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    let min: u16 = a
        .trim()
        .parse()
        .map_err(|_| err(line, "a tempo is min-max BPM"))?;
    let max: u16 = b
        .trim()
        .parse()
        .map_err(|_| err(line, "a tempo is min-max BPM"))?;
    if min < 20 || max > 400 || min > max {
        return Err(err(line, format!("no tempo range {min}-{max}")));
    }
    Ok(TempoRange { min, max })
}

fn parse_velocity(s: &str, line: usize) -> Result<u8, ParseError> {
    let mut cs = s.chars();
    if let (Some(c), None) = (cs.next(), cs.next()) {
        if let Some(v) = glyph_velocity(c) {
            // A lone digit is a glyph (1–9), as in a grid.
            return Ok(v);
        }
    }
    match s.parse::<u8>() {
        Ok(v) if (1..=127).contains(&v) => Ok(v),
        _ => Err(err(line, format!("no velocity {s:?}"))),
    }
}

fn parse_shift(s: &str, line: usize) -> Result<i64, ParseError> {
    let v: i64 = s
        .trim_start_matches('+')
        .parse()
        .map_err(|_| err(line, format!("no shift {s:?}")))?;
    if !(-480..=480).contains(&v) {
        return Err(err(line, "a shift is at most a half beat (480 ticks)"));
    }
    Ok(v)
}

/// Read a file of grooves. `prefix` starts every id (`rock/` for the built-in style
/// files is made from the style; pass `""` to take the style's, or `mine/` for a saved
/// groove's file).
pub fn parse(text: &str, prefix: &str) -> Result<GrooveFile, ParseError> {
    let mut cc0 = false;
    let mut header = true;
    let mut defaults = Settings {
        style: String::new(),
        meter: TimeSignature::default(),
        feel: Feel::Straight,
        tempo: None,
        human: (0, 0),
        tags: Vec::new(),
    };
    let mut open: Option<Open> = None;
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.starts_with('#') {
            if header && trimmed == CC0_LINE {
                cc0 = true;
            }
            continue;
        }
        // A comment after content: `kick |x---| # four on the floor`.
        let content = match trimmed.find(" #") {
            Some(k) => trimmed[..k].trim_end(),
            None => trimmed,
        };
        if content.is_empty() {
            continue;
        }
        header = false;
        let words: Vec<&str> = content.split_whitespace().collect();
        let key = words[0];
        let rest = content[key.len()..].trim();
        if key == "style" && open.is_some() {
            return Err(err(line, "a groove takes its file's style"));
        }
        let set = match open.as_mut() {
            Some(o) => &mut o.set,
            None => &mut defaults,
        };
        match key {
            "style" => set.style = unescape(rest),
            "meter" => set.meter = parse_meter(rest, line)?,
            "feel" => set.feel = parse_feel(&words[1..], line)?,
            "tempo" => set.tempo = Some(parse_tempo(rest, line)?),
            "human" => {
                let t = words.get(1).and_then(|w| w.parse::<i64>().ok());
                let v = words.get(2).and_then(|w| w.parse::<i64>().ok());
                match (t, v) {
                    (Some(t), Some(v)) if (0..=60).contains(&t) && (0..=40).contains(&v) => {
                        set.human = (t, v)
                    }
                    _ => return Err(err(line, "human is <± ticks 0–60> <± velocity 0–40>")),
                }
            }
            "groove" => {
                if let Some(o) = open.take() {
                    out.push(finish(o, prefix)?);
                    if out.len() > MAX_GROOVES {
                        return Err(err(line, "too many grooves in one file"));
                    }
                }
                let id = words
                    .get(1)
                    .ok_or_else(|| err(line, "a groove needs an id"))?;
                if !id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                {
                    return Err(err(
                        line,
                        format!("an id is letters, digits, - and _: {id:?}"),
                    ));
                }
                let name = unescape(content[key.len()..].trim()[id.len()..].trim());
                open = Some(Open {
                    id: id.to_string(),
                    name,
                    line,
                    set: defaults.clone(),
                    kind: None,
                    intensity: None,
                    length: None,
                    tags: Vec::new(),
                    rows: Vec::new(),
                    hits: Vec::new(),
                });
            }
            _ => {
                let o = open
                    .as_mut()
                    .ok_or_else(|| err(line, format!("{key:?} before any groove")))?;
                match key {
                    "kind" => {
                        o.kind = Some(
                            SectionKind::from_id(rest)
                                .ok_or_else(|| err(line, format!("no section kind {rest:?}")))?,
                        )
                    }
                    "intensity" => match rest.parse::<u8>() {
                        Ok(v) if (1..=5).contains(&v) => o.intensity = Some(v),
                        _ => return Err(err(line, "intensity is 1 … 5")),
                    },
                    "bars" => match rest.parse::<i64>() {
                        Ok(v) if (1..=64).contains(&v) => o.length = Some(Length::Bars(v)),
                        _ => return Err(err(line, "bars is 1 … 64")),
                    },
                    "length" => {
                        o.length = Some(Length::Fill(
                            FillLength::from_id(rest)
                                .ok_or_else(|| err(line, "length is beat, half, bar or 2bars"))?,
                        ))
                    }
                    "tags" => o.tags.extend(words[1..].iter().map(|w| unescape(w))),
                    "name" => o.name = unescape(rest),
                    "hit" => o.hits.push((line, rest.to_string())),
                    _ => {
                        let role = Role::from_id(key)
                            .ok_or_else(|| err(line, format!("no drum role {key:?}")))?;
                        let bar = content
                            .find('|')
                            .ok_or_else(|| err(line, "a row's steps start with |"))?;
                        let mid = content[key.len()..bar].trim();
                        let shift = if mid.is_empty() {
                            0
                        } else {
                            parse_shift(mid, line)?
                        };
                        o.rows.push((line, role, shift, content[bar..].to_string()));
                    }
                }
            }
        }
    }
    if let Some(o) = open.take() {
        out.push(finish(o, prefix)?);
    }
    let mut seen = std::collections::HashSet::new();
    for g in &out {
        if !seen.insert(g.id.clone()) {
            return Err(err(0, format!("two grooves are {}", g.id)));
        }
    }
    Ok(GrooveFile { grooves: out, cc0 })
}

/// Close a groove: its length, its rows and hit lines expanded, its feel applied.
fn finish(o: Open, prefix: &str) -> Result<DrumGroove, ParseError> {
    let line = o.line;
    let meter = o.set.meter;
    let bar = meter.ticks_per_bar();
    let kind = o
        .kind
        .ok_or_else(|| err(line, format!("{}: no kind", o.id)))?;
    let length = match o.length {
        Some(Length::Bars(n)) => Ticks(bar.0 * n),
        Some(Length::Fill(l)) => l.ticks(meter),
        None => return Err(err(line, format!("{}: no bars or length", o.id))),
    };
    let tempo = o
        .set
        .tempo
        .ok_or_else(|| err(line, format!("{}: no tempo", o.id)))?;
    let id = if prefix.is_empty() {
        if o.set.style.is_empty() {
            return Err(err(line, format!("{}: no style for its id", o.id)));
        }
        format!("{}/{}", o.set.style, o.id)
    } else {
        format!("{prefix}{}", o.id)
    };
    let seg = bar.min(length);
    let segments = (length.0 + seg.0 - 1) / seg.0;
    let rate = match o.set.feel {
        Feel::Swing { on, .. } => on.rate().0,
        _ => 0,
    };
    let swing = o.set.feel.swing_delay();
    let s0 = seed(&id);
    let mut hits = Vec::new();
    for (line, role, row_shift, steps) in &o.rows {
        let parts: Vec<&str> = steps.split('|').collect();
        // `|a|b|` splits as ["", a, b, ""].
        if parts.len() < 3
            || !parts[0].trim().is_empty()
            || !parts[parts.len() - 1].trim().is_empty()
        {
            return Err(err(*line, "a row is |segment|segment|…|"));
        }
        let parts = &parts[1..parts.len() - 1];
        if parts.len() as i64 != segments {
            return Err(err(
                *line,
                format!("{} segments, the groove has {segments}", parts.len()),
            ));
        }
        for (b, part) in parts.iter().enumerate() {
            let cells: Vec<char> = part.chars().filter(|c| !c.is_whitespace()).collect();
            let n = cells.len() as i64;
            if n == 0 || seg.0 % n != 0 {
                return Err(err(
                    *line,
                    format!("{n} steps do not divide a segment of {} ticks", seg.0),
                ));
            }
            let step = seg.0 / n;
            for (k, c) in cells.iter().enumerate() {
                if is_rest(*c) {
                    continue;
                }
                let v = glyph_velocity(*c).ok_or_else(|| err(*line, format!("no step {c:?}")))?;
                let at = b as i64 * seg.0 + k as i64 * step;
                if at >= length.0 {
                    return Err(err(*line, "a step past the groove's end"));
                }
                if hits.len() >= MAX_HITS {
                    return Err(err(*line, format!("{}: more than {MAX_HITS} hits", o.id)));
                }
                let h = mix(s0 ^ ((*role as u64) << 40) ^ at as u64);
                let swung = if rate > 0 && at % (2 * rate) == rate {
                    swing
                } else {
                    0
                };
                let shift = row_shift + swung + dice(h, o.set.human.0);
                let vel = (v as i64 + dice(mix(h), o.set.human.1)).clamp(1, 127);
                hits.push(Hit {
                    at: Ticks(at),
                    shift: shift.clamp(-480, 480) as i16,
                    velocity: vel as u8,
                    role: *role,
                });
            }
        }
    }
    let beat = meter.ticks_per_beat().0;
    for (line, rest) in &o.hits {
        let w: Vec<&str> = rest.split_whitespace().collect();
        if !(3..=4).contains(&w.len()) {
            return Err(err(*line, "hit is bar:beat:tick role velocity [shift]"));
        }
        let parts: Vec<&str> = w[0].split(':').collect();
        let pos: Vec<i64> = parts.iter().filter_map(|p| p.parse().ok()).collect();
        if parts.len() != 3
            || pos.len() != 3
            || pos[0] < 1
            || pos[1] < 1
            || pos[2] < 0
            || pos[2] >= beat
        {
            return Err(err(*line, format!("no position {:?}", w[0])));
        }
        if pos[1] > meter.numerator as i64 {
            return Err(err(*line, "a hit past the groove's end"));
        }
        // Checked: `9000000000000000000:1:0` overflows a product (review r46 #11).
        let at = (pos[0] - 1)
            .checked_mul(bar.0)
            .and_then(|a| a.checked_add((pos[1] - 1).checked_mul(beat)?))
            .and_then(|a| a.checked_add(pos[2]))
            .filter(|a| (0..length.0).contains(a))
            .ok_or_else(|| err(*line, "a hit past the groove's end"))?;
        if hits.len() >= MAX_HITS {
            return Err(err(*line, format!("{}: more than {MAX_HITS} hits", o.id)));
        }
        let role =
            Role::from_id(w[1]).ok_or_else(|| err(*line, format!("no drum role {:?}", w[1])))?;
        let velocity = parse_velocity(w[2], *line)?;
        let shift = match w.get(3) {
            Some(s) => parse_shift(s, *line)?,
            None => 0,
        };
        hits.push(Hit {
            at: Ticks(at),
            shift: shift as i16,
            velocity,
            role,
        });
    }
    if hits.len() > MAX_HITS {
        return Err(err(line, format!("{}: more than {MAX_HITS} hits", o.id)));
    }
    let mut tags = o.set.tags.clone();
    tags.extend(o.tags);
    let mut g = DrumGroove {
        id,
        name: if o.name.is_empty() {
            o.id.clone()
        } else {
            o.name
        },
        meta: GrooveMeta {
            style: o.set.style,
            meter,
            feel: o.set.feel,
            tempo,
            kind,
            intensity: o.intensity.unwrap_or(0),
            tags,
        },
        length,
        hits,
    };
    g.sort();
    Ok(g)
}

fn feel_text(f: Feel) -> String {
    match f {
        Feel::Straight => "straight".into(),
        Feel::Shuffle => "shuffle".into(),
        Feel::Swing {
            on: SwingOn::Eighths,
            percent,
        } => format!("swing8 {percent}"),
        Feel::Swing {
            on: SwingOn::Sixteenths,
            percent,
        } => format!("swing16 {percent}"),
    }
}

/// The steps a grid segment may have, coarsest first.
const GRIDS: [i64; 13] = [1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96];

/// A role's hits as a grid row, when they can be written as one exactly: no shift, a
/// velocity a glyph writes, at most one a step, on a grid of each segment.
fn as_row(g: &DrumGroove, role: Role) -> Option<String> {
    let bar = g.bar();
    let seg = bar.min(g.length);
    let segments = (g.length.0 + seg.0 - 1) / seg.0;
    let mine: Vec<&Hit> = g.hits.iter().filter(|h| h.role == role).collect();
    if mine
        .iter()
        .any(|h| h.shift != 0 || velocity_glyph(h.velocity).is_none())
    {
        return None;
    }
    let mut row = String::from("|");
    for b in 0..segments {
        let start = b * seg.0;
        let inside: Vec<&&Hit> = mine
            .iter()
            .filter(|h| h.at.0 >= start && h.at.0 < start + seg.0)
            .collect();
        // The coarsest grid every hit of the segment sits on, per beat-group size.
        let n = GRIDS
            .iter()
            .copied()
            .filter(|n| seg.0 % n == 0)
            .find(|n| inside.iter().all(|h| (h.at.0 - start) % (seg.0 / n) == 0))?;
        let step = seg.0 / n;
        let mut cells = vec!['-'; n as usize];
        for h in &inside {
            let k = ((h.at.0 - start) / step) as usize;
            if cells[k] != '-' {
                return None;
            }
            cells[k] = velocity_glyph(h.velocity)?;
        }
        // At least 8 steps a 4/4 bar so a row reads as a rhythm, not a code.
        let mut n2 = n;
        let mut cells2 = cells;
        while n2 < 8 && seg.0 % (n2 * 2) == 0 {
            let mut c = vec!['-'; (n2 * 2) as usize];
            for (k, ch) in cells2.iter().enumerate() {
                c[k * 2] = *ch;
            }
            cells2 = c;
            n2 *= 2;
        }
        row.extend(cells2);
        row.push('|');
    }
    Some(row)
}

/// Write grooves in the format, every groove with its own settings (no file defaults),
/// so a groove cut from the file reads the same. `header` lines are written first as
/// comments (a built-in file's [`CC0_LINE`]; a saved groove's "Saved in Cantus").
/// `parse(&write(gs, …), …)` gives `gs` back exactly (the tests hold it).
pub fn write(grooves: &[DrumGroove], header: &[&str]) -> String {
    let mut s = String::new();
    for h in header {
        if h.starts_with('#') {
            let _ = writeln!(s, "{h}");
        } else {
            let _ = writeln!(s, "# {h}");
        }
    }
    // The style is the file's: written once when every groove shares it.
    if let Some(first) = grooves.first() {
        if !first.meta.style.is_empty() && grooves.iter().all(|g| g.meta.style == first.meta.style)
        {
            let _ = writeln!(s, "style {}", escape(&first.meta.style, false));
        }
    }
    for g in grooves {
        let _ = writeln!(s);
        let short = g.short_id();
        if g.name == short || g.name.is_empty() {
            let _ = writeln!(s, "groove {short}");
        } else {
            let _ = writeln!(s, "groove {short} {}", escape(&g.name, false));
        }
        let _ = writeln!(s, "kind {}", g.meta.kind.id());
        let _ = writeln!(s, "meter {}", g.meta.meter);
        let _ = writeln!(s, "feel {}", feel_text(g.meta.feel));
        let _ = writeln!(s, "tempo {}-{}", g.meta.tempo.min, g.meta.tempo.max);
        if g.meta.intensity > 0 {
            let _ = writeln!(s, "intensity {}", g.meta.intensity);
        }
        match (g.is_fill(), g.fill_length()) {
            (true, Some(l)) => {
                let _ = writeln!(s, "length {}", l.id());
            }
            _ => {
                let bars = (g.length.0 / g.bar().0.max(1)).max(1);
                let _ = writeln!(s, "bars {bars}");
            }
        }
        if !g.meta.tags.is_empty() {
            let tags: Vec<String> = g.meta.tags.iter().map(|t| escape(t, true)).collect();
            let _ = writeln!(s, "tags {}", tags.join(" "));
        }
        let beat = g.meta.meter.ticks_per_beat().0;
        let bar = g.bar().0;
        for role in g.roles() {
            match as_row(g, role) {
                Some(row) => {
                    let _ = writeln!(s, "{:<12} {row}", role.id());
                }
                None => {
                    for h in g.hits.iter().filter(|h| h.role == role) {
                        let (b, r) = (h.at.0 / bar, h.at.0 % bar);
                        let v = match velocity_glyph(h.velocity) {
                            Some(c) => c.to_string(),
                            None => h.velocity.to_string(),
                        };
                        let _ = write!(
                            s,
                            "hit {}:{}:{} {} {v}",
                            b + 1,
                            r / beat + 1,
                            r % beat,
                            role.id()
                        );
                        if h.shift != 0 {
                            let _ = write!(s, " {:+}", h.shift);
                        }
                        let _ = writeln!(s);
                    }
                }
            }
        }
    }
    s
}

/// A saved groove's file (its style, since a saved id does not carry it, in the file's
/// `style` line).
pub fn write_saved(g: &DrumGroove) -> String {
    write(std::slice::from_ref(g), &["# A groove saved in Cantus."])
}
