//! r45:tab-staff — the tablature staff (ADR 0172's amendment), engraved under a fretted
//! part's staff (or alone) as Gould's *Behind Bars* (Faber, 2011, "Guitar", the tablature
//! pages) and Guitar Pro and MuseScore set it:
//!
//! - **One line per string**, string 1 (the highest) on top, the lines further apart than a
//!   staff's (1.5 spaces: room for a number between neighbours), a *TAB* clef at the start,
//!   no key signature, the time signature on the staff's middle (aligned with the staff's
//!   above it).
//! - **The fret numbers** on their strings, centred on the line under the notehead they
//!   stand for, the line cut where a number stands; the fingering is the tab lane's
//!   (`cantus_core::tab::finger` over the part's own notes, `Part::places`). A dead note is
//!   `x`, a natural harmonic its node in angle brackets (`<12>`), a tied continuation its
//!   number in parentheses, a note no string reaches `?`.
//! - **The rhythm under the staff**: the staff's own values, stems down from below the last
//!   line (so no stem touches a number), flat beams grouped as the staff beams them, flags,
//!   dots beside the stem, a half note's stem half as long, a whole note none; rests in the
//!   staff's middle; tuplet numbers under the beams. With two voices the rhythm is the upper
//!   voice's (as MuseScore's tablature with stems below shows it); the lower voice's numbers
//!   stand on their strings.
//! - The techniques in tablature form are `tabmarks.rs`'s.

use super::chord::{self, Shape};
use super::columns::{BarCols, StaffRef};
use super::draw::{draw_time_on, time_width, StaffDrawn, SystemPlan};
use super::notes::{EvKey, EventPlace};
use super::sky::Skyline;
use crate::display::{Item, FIGURE_HEIGHT};
use crate::glyphs::{defaults, Glyph};
use crate::model::{BeamMark, Clef, Dur, Event, Head, KeySig, Kind, Part, Score, Stem};
use crate::text::{Face, TextMeasure};
use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, Group, NoteTech};
use cantus_core::time::TimeSignature;
use std::collections::HashMap;

/// Between two strings' lines, in spaces.
pub const GAP: f32 = 1.5;
/// The numbers' font size, in spaces (their figures about a space high).
pub const FRET_SIZE: f32 = 1.4;
/// The white left each side of a number where its line is cut.
pub const CUT: f32 = 0.16;
/// From the last line to where the stems start: below every number.
pub const STEM_GAP: f32 = 0.9;
/// A quarter's (and shorter value's) stem, and a half note's.
const STEM: f32 = 2.5;
const HALF_STEM: f32 = 1.25;

/// The strings of a part's tablature (a standard guitar's six without a tuning).
pub fn lines(part: &Part) -> u8 {
    part.tab.as_ref().map_or(6, |t| t.strings().max(1))
}

/// A tablature staff's height: its first line to its last.
pub fn height(lines: u8) -> f32 {
    f32::from(lines.max(1) - 1) * GAP
}

/// The y of string `s`'s line (1 the top).
pub fn string_y(s: u8) -> f32 {
    f32::from(s.max(1) - 1) * GAP
}

/// Where a number's centre stands right of its column: the middle of the notehead above.
pub fn centre_dx() -> f32 {
    Glyph::NoteheadBlack.width() / 2.0
}

/// A number's baseline on string `s`: its figures centred on the line.
pub fn baseline(s: u8) -> f32 {
    string_y(s) + FRET_SIZE * FIGURE_HEIGHT / 2.0
}

/// The string a note no string reaches is shown on: the one its techniques name, else the
/// one whose range lies nearest.
fn off_string(part: &Part, h: &Head) -> u8 {
    if let Some(s) = part.techs.get(&h.id).and_then(|t| t.string) {
        return s;
    }
    let Some(t) = &part.tab else { return 1 };
    (1..=t.strings())
        .min_by_key(|s| {
            let open = i32::from(t.open_key(*s).unwrap_or(0));
            let p = i32::from(h.pitch);
            if p < open {
                open - p
            } else {
                (p - open - i32::from(cantus_core::tab::FRETS)).max(0)
            }
        })
        .unwrap_or(1)
}

/// A head's number on the tablature and its string.
pub fn label(part: &Part, h: &Head) -> (String, u8) {
    let t = part.techs.get(&h.id);
    let (string, base) = match part.places.get(&h.id) {
        Some(p) => {
            let s = if t.is_some_and(|t| t.has(tech::DEAD_NOTE)) {
                "x".to_string()
            } else if t.is_some_and(|t| t.has(tech::HARMONIC)) {
                format!("<{}>", p.fret)
            } else {
                p.fret.to_string()
            };
            (p.string, s)
        }
        None => (off_string(part, h), "?".to_string()),
    };
    let text = if h.tied_from {
        format!("({base})")
    } else {
        base
    };
    (text, string.clamp(1, lines(part)))
}

/// The y of a rest on a tablature staff: the whole rest hanging from the line above the
/// middle, the half sitting on the line below it, the others on the middle.
fn rest_y(g: Glyph, n: u8) -> f32 {
    let mid = height(n) / 2.0;
    let on_line = ((mid / GAP).fract()).abs() < 1e-3;
    let (above, below) = if on_line {
        (mid - GAP, mid)
    } else {
        ((mid / GAP).floor() * GAP, (mid / GAP).ceil() * GAP)
    };
    match g {
        Glyph::RestWhole | Glyph::RestDoubleWhole => above,
        Glyph::RestHalf => below,
        _ => mid,
    }
}

/// The y of a rest's dots: in the space nearest the middle.
fn rest_dot_y(n: u8) -> f32 {
    let mid = height(n) / 2.0;
    if ((mid / GAP).fract()).abs() < 1e-3 {
        mid - GAP / 2.0
    } else {
        mid
    }
}

/// The techniques an event's heads carry (tied continuations' too: a palm mute goes on).
fn techs_of(part: &Part, hs: &[Head]) -> Vec<NoteTech> {
    hs.iter()
        .filter_map(|h| part.techs.get(&h.id).copied())
        .collect()
}

/// An event's shape on the tablature: how far its numbers (and the marks beside them — a
/// strum's arrow, a slide's line, a bend's arrow) reach either side of its column.
pub fn shape(part: &Part, e: &Event, voice: usize, text: &TextMeasure) -> Shape {
    let empty = Shape {
        heads: Vec::new(),
        accidentals: Vec::new(),
        dots: Vec::new(),
        stem_x: None,
        rest: None,
        left: 0.0,
        right: 0.0,
    };
    let n = lines(part);
    match &e.kind {
        Kind::Rest { .. } if voice > 0 => empty,
        Kind::Rest { .. } => {
            let g = chord::rest_glyph(e.dur);
            let w = g.advance();
            let dots: Vec<(f32, f32)> = (0..e.dur.dots)
                .map(|k| (w + 0.35 + f32::from(k) * 0.5, rest_dot_y(n)))
                .collect();
            let right = dots.last().map_or(w, |d| d.0 + 0.4);
            Shape {
                rest: Some((g, rest_y(g, n))),
                dots,
                right,
                ..empty
            }
        }
        Kind::Chord(hs) => {
            let c = centre_dx();
            let w = hs
                .iter()
                .map(|h| text.width(&label(part, h).0, FRET_SIZE, Face::Regular))
                .fold(0.0, f32::max);
            let mut left = c - w / 2.0 - CUT;
            let mut right = c + w / 2.0 + CUT;
            let ts = techs_of(part, hs);
            let has = |id| ts.iter().any(|t| t.has(id));
            if voice == 0 && hs.len() >= 2 && ts.iter().any(|t| t.dir.is_some()) {
                left -= 0.9;
            }
            if has(tech::SLIDE_IN) {
                left -= 1.1;
            } else if has(tech::SLIDE) {
                left -= 0.5;
            }
            if has(tech::SLIDE_OUT) {
                right += 1.1;
            }
            if has(tech::BEND) || has(tech::RELEASE_BEND) {
                right += 1.3;
            }
            if voice == 0 && e.dur.dots > 0 {
                right = right.max(c + 0.75);
            }
            Shape {
                stem_x: Some(c),
                left,
                right,
                ..empty
            }
        }
    }
}

/// The TAB clef for `n` strings and its scale: Bravura's six-string clef from five strings
/// up, its four-string one below, each no taller than the staff.
fn clef(n: u8) -> (Glyph, f32) {
    let h = height(n);
    if n >= 5 {
        (Glyph::SixStringTabClef, ((h - 0.4) / 6.05).min(1.0))
    } else {
        (Glyph::FourStringTabClef, ((h - 0.3) / 4.05).clamp(0.4, 1.0))
    }
}

/// The preamble: the TAB clef, and the time signature where one is shown — aligned with
/// the staff's above it when `align` names that staff's clef and key. Returns its end.
pub fn preamble(
    n: u8,
    align: Option<(Clef, KeySig)>,
    sig: Option<TimeSignature>,
    x0: f32,
    out: Option<&mut Vec<Item>>,
) -> f32 {
    let mut items = Vec::new();
    let (g, scale) = clef(n);
    let b = g.bounds();
    let x = x0 + 0.75;
    let mid = height(n) / 2.0;
    items.push(Item::Glyph {
        glyph: g,
        x: x - b[0] * scale,
        y: mid - (b[1] + b[3]) / 2.0 * scale,
        scale,
        owner: None,
    });
    let mut end = x + g.width() * scale;
    if let Some(sig) = sig {
        let at = match align {
            Some((c, k)) => super::draw::preamble(c, k, None, x0, None),
            None => end,
        }
        .max(end)
            + 0.9;
        draw_time_on(sig, at, mid, &mut items);
        end = at + time_width(sig);
    }
    if let Some(out) = out {
        out.extend(items);
    }
    end
}

/// One number on the tablature, gathered while the staff is drawn: what the marks need.
#[derive(Clone, Debug)]
pub struct Cell {
    pub key: EvKey,
    pub voice: usize,
    pub id: u64,
    /// Its centre, width and string.
    pub x: f32,
    pub w: f32,
    pub string: u8,
    pub text: String,
    pub tied_from: bool,
    pub pitch: u8,
    pub tech: Option<NoteTech>,
    /// Its event's heads, and where its event's time ends (the next onset, or its bar's
    /// end).
    pub heads: usize,
    pub end_x: f32,
}

impl Cell {
    pub fn left(&self) -> f32 {
        self.x - self.w / 2.0
    }
    pub fn right(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn has(&self, id: cantus_core::play_profile::TechId) -> bool {
        self.tech.is_some_and(|t| t.has(id))
    }
    pub fn connect(&self) -> Option<cantus_core::play_profile::Tech> {
        self.tech.and_then(|t| t.get(Group::Connect))
    }
    pub fn dir(&self) -> Option<Bow> {
        self.tech.and_then(|t| t.dir)
    }
}

/// One upper-voice chord's rhythm under the staff.
#[derive(Clone, Debug)]
struct Rhythm {
    key: EvKey,
    x: f32,
    dur: Dur,
    beams: Vec<BeamMark>,
    group: Option<usize>,
    owner: Option<u64>,
}

fn glyph(g: Glyph, x: f32, y: f32, owner: Option<u64>) -> Item {
    Item::Glyph {
        glyph: g,
        x,
        y,
        scale: 1.0,
        owner,
    }
}

/// Draw the tablature staff `si` (a part's tab) of the system `plan`.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::needless_range_loop)] // `b` names the bar in the score, the plan and the staff.
pub fn draw(
    score: &Score,
    staves: &[StaffRef],
    si: usize,
    cols: &[BarCols],
    plan: &SystemPlan,
    text: &TextMeasure,
    top: bool,
) -> StaffDrawn {
    let r = staves[si];
    let part = &score.parts[r.part];
    let staff = &part.staves[r.staff];
    let n = lines(part);
    let h = height(n);
    let mid = h / 2.0;
    let mut items: Vec<Item> = Vec::new();
    let align = part.tab_staff.has_staff().then_some((staff.clef, part.key));
    let first_sig = (plan.first || score.bars[plan.first_bar].show_sig)
        .then_some(score.bars[plan.first_bar].sig);
    preamble(n, align, first_sig, plan.x0, Some(&mut items));
    if let Some(sig) = plan.courtesy {
        let x = plan.bar_end[plan.bar_end.len() - 1] + 0.75;
        draw_time_on(sig, x, mid, &mut items);
    }
    let mut cells: Vec<Cell> = Vec::new();
    let mut rhythm: Vec<Rhythm> = Vec::new();
    let mut places: HashMap<EvKey, EventPlace> = HashMap::new();
    // The upper voice's events in order, rests too: where a palm mute's run breaks.
    let mut seq: Vec<EvKey> = Vec::new();
    for b in plan.first_bar..=plan.last_bar {
        let local = b - plan.first_bar;
        let bar = &score.bars[b];
        if b != plan.first_bar && bar.show_sig {
            draw_time_on(bar.sig, plan.bar_x[local] + 0.75, mid, &mut items);
        }
        for &(st, vi) in &cols[b].whole_rests {
            if st != si || vi != 0 {
                continue;
            }
            let g = Glyph::RestWhole;
            let start = if b == plan.first_bar {
                plan.preamble_end
            } else if bar.show_sig {
                plan.bar_x[local] + 0.75 + time_width(bar.sig)
            } else {
                plan.bar_x[local]
            };
            let x = (start + plan.bar_end[local]) / 2.0 - g.width() / 2.0;
            items.push(glyph(g, x, rest_y(g, n), None));
            seq.push((b, 0, 0));
        }
        for (ci, col) in cols[b].columns.iter().enumerate() {
            let x = plan.col_x[local][ci];
            for entry in col.entries.iter().filter(|e| e.staff == si) {
                let e = &staff.bars[b].voices[entry.voice].events[entry.event];
                let ex = x + entry.dx;
                let key = (b, entry.voice, entry.event);
                if entry.voice == 0 {
                    seq.push(key);
                }
                let sh = &entry.shape;
                if let Some((g, y)) = sh.rest {
                    items.push(glyph(g, ex, y, None));
                    for d in &sh.dots {
                        items.push(glyph(Glyph::AugmentationDot, ex + d.0, d.1, None));
                    }
                    continue;
                }
                let Kind::Chord(hs) = &e.kind else { continue };
                let cx = ex + centre_dx();
                // Where its time ends: the first onset at or after its end, or the bar's end.
                let end_t = e.end();
                let end_x = cols[b]
                    .columns
                    .iter()
                    .position(|c| c.t >= end_t)
                    .map_or(plan.bar_end[local], |k| plan.col_x[local][k]);
                let mut wmax: f32 = 0.0;
                for hd in hs {
                    let (t, string) = label(part, hd);
                    let w = text.width(&t, FRET_SIZE, Face::Regular);
                    wmax = wmax.max(w);
                    cells.push(Cell {
                        key,
                        voice: entry.voice,
                        id: hd.id,
                        x: cx,
                        w,
                        string,
                        text: t,
                        tied_from: hd.tied_from,
                        pitch: hd.pitch,
                        tech: part.techs.get(&hd.id).copied(),
                        heads: hs.len(),
                        end_x,
                    });
                }
                if entry.voice == 0 {
                    rhythm.push(Rhythm {
                        key,
                        x: cx,
                        dur: e.dur,
                        beams: e.beams.clone(),
                        group: e.group,
                        owner: hs.first().map(|hd| hd.id),
                    });
                    places.insert(
                        key,
                        EventPlace {
                            x0: cx - wmax / 2.0,
                            x1: cx + wmax / 2.0,
                            stem_x: Some(cx),
                            tip: None,
                            stem: Stem::Down,
                            rest: false,
                        },
                    );
                }
            }
        }
    }
    strings(&cells, n, plan.x0, plan.x1, &mut items);
    for c in &cells {
        items.push(Item::Fret {
            text: c.text.clone(),
            x: c.x,
            y: baseline(c.string),
            size: FRET_SIZE,
            owner: Some(c.id),
        });
    }
    draw_rhythm(&rhythm, h, &mut places, &mut items);
    let mut sky = Skyline::of_height(plan.x0, plan.x1 + 6.0, h);
    for it in &items {
        sky.add(it.bounds());
    }
    super::marks::tuplets(staff, plan, &places, &mut items, &mut sky);
    super::tabmarks::draw(&cells, &seq, text, &mut items, &mut sky);
    if top {
        let sig_x = |sig| preamble(n, align, sig, plan.x0, None);
        let at = super::marks::tempo_x(score, plan, sig_x);
        super::marks::tempo(score, cols, plan, text, at, &mut items, &mut sky);
    }
    StaffDrawn {
        items,
        sky,
        dynamics: 0..0,
    }
}

/// Each string's line, cut where a number stands on it.
fn strings(cells: &[Cell], n: u8, x0: f32, x1: f32, out: &mut Vec<Item>) {
    for s in 1..=n {
        let y = string_y(s);
        let mut cuts: Vec<(f32, f32)> = cells
            .iter()
            .filter(|c| c.string == s)
            .map(|c| (c.left() - CUT, c.right() + CUT))
            .collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut x = x0;
        let line = |a: f32, z: f32, out: &mut Vec<Item>| {
            if z > a + 1e-3 {
                out.push(Item::Line {
                    x0: a,
                    y0: y,
                    x1: z,
                    y1: y,
                    w: defaults::STAFF_LINE_THICKNESS,
                    owner: None,
                });
            }
        };
        for (a, z) in cuts {
            line(x, a.min(x1), out);
            x = x.max(z);
        }
        line(x, x1, out);
    }
}

/// The stems' length to the beam (or flag) for `levels` beams.
fn stem_len(levels: usize) -> f32 {
    let stack = defaults::BEAM_THICKNESS
        + (levels.max(1) - 1) as f32 * (defaults::BEAM_THICKNESS + defaults::BEAM_SPACING);
    STEM.max(stack + 1.0)
}

/// The rhythm under the staff: stems down from below the last line, flat beams in the
/// staff's groups, flags, dots. Each event's place gets its stem's tip (for the tuplets).
fn draw_rhythm(
    rh: &[Rhythm],
    h: f32,
    places: &mut HashMap<EvKey, EventPlace>,
    out: &mut Vec<Item>,
) {
    let th = defaults::STEM_THICKNESS;
    let y0 = h + STEM_GAP;
    let mut groups: HashMap<(usize, usize), Vec<&Rhythm>> = HashMap::new();
    let mut lone: Vec<&Rhythm> = Vec::new();
    for r in rh {
        match r.group {
            Some(g) if r.dur.log >= 3 => groups.entry((r.key.0, g)).or_default().push(r),
            _ => lone.push(r),
        }
    }
    let mut keys: Vec<(usize, usize)> = groups.keys().copied().collect();
    keys.sort_unstable();
    for k in keys {
        let g = &groups[&k];
        if g.len() < 2 {
            lone.extend(g.iter().copied());
        }
    }
    for r in &lone {
        if r.dur.log <= 0 {
            continue; // a whole note: its number alone
        }
        let tip = y0
            + if r.dur.log == 1 {
                HALF_STEM
            } else {
                stem_len(r.dur.beams() as usize)
            };
        out.push(Item::Line {
            x0: r.x,
            y0,
            x1: r.x,
            y1: tip,
            w: th,
            owner: r.owner,
        });
        if let Some(f) = chord::flag(r.dur, Stem::Down) {
            let a = f.stem_down_sw();
            out.push(Item::Glyph {
                glyph: f,
                x: r.x - th / 2.0 - a[0],
                y: tip - a[1],
                scale: 1.0,
                owner: r.owner,
            });
        }
        dots(r, y0, out);
        if let Some(p) = places.get_mut(&r.key) {
            p.tip = Some(tip);
        }
    }
    let mut keys: Vec<(usize, usize)> = groups.keys().copied().collect();
    keys.sort_unstable();
    for k in keys {
        let mut g = groups.remove(&k).unwrap_or_default();
        if g.len() < 2 {
            continue;
        }
        g.sort_by_key(|r| r.key.2);
        let levels = g.iter().map(|r| r.beams.len()).max().unwrap_or(1).max(1);
        let tip = y0 + stem_len(levels);
        for r in &g {
            out.push(Item::Line {
                x0: r.x,
                y0,
                x1: r.x,
                y1: tip,
                w: th,
                owner: r.owner,
            });
            dots(r, y0, out);
            if let Some(p) = places.get_mut(&r.key) {
                p.tip = Some(tip);
            }
        }
        beams(&g, tip, out);
    }
}

/// A dotted value's dots, beside its stem near the staff.
fn dots(r: &Rhythm, y0: f32, out: &mut Vec<Item>) {
    for k in 0..r.dur.dots {
        out.push(Item::Glyph {
            glyph: Glyph::AugmentationDot,
            x: r.x + 0.3 + f32::from(k) * 0.45,
            y: y0 + 0.55,
            scale: 1.0,
            owner: r.owner,
        });
    }
}

/// A group's beams, flat at the stems' tips: the primary lowest, each further level a step
/// up toward the staff (MusicXML's begin, continue, end and hooks, as the staff has them).
fn beams(g: &[&Rhythm], tip: f32, out: &mut Vec<Item>) {
    let th = defaults::STEM_THICKNESS;
    let bh = defaults::BEAM_THICKNESS;
    let step = defaults::BEAM_THICKNESS + defaults::BEAM_SPACING;
    let levels = g.iter().map(|r| r.beams.len()).max().unwrap_or(1).max(1);
    let hook = 1.1;
    for level in 0..levels {
        let top = tip - bh - level as f32 * step;
        let mut k = 0;
        while k < g.len() {
            let Some(mark) = g[k].beams.get(level).copied() else {
                k += 1;
                continue;
            };
            let (a, z) = match mark {
                BeamMark::Begin => {
                    let mut e = k + 1;
                    while e < g.len() && g[e].beams.get(level) != Some(&BeamMark::End) {
                        e += 1;
                    }
                    let e = e.min(g.len() - 1);
                    let span = (g[k].x - th / 2.0, g[e].x + th / 2.0);
                    k = e;
                    span
                }
                BeamMark::HookForward => (g[k].x - th / 2.0, g[k].x + hook),
                BeamMark::HookBackward => (g[k].x - hook, g[k].x + th / 2.0),
                _ => {
                    k += 1;
                    continue;
                }
            };
            out.push(Item::Beam {
                x0: a,
                y0: top,
                x1: z,
                y1: top,
                h: bh,
                notes: Vec::new(),
            });
            k += 1;
        }
    }
}
