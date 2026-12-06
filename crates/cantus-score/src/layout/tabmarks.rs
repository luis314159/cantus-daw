//! r45:tab-staff — a fretted part's techniques in tablature form (ADR 0172's amendment), as
//! Guitar Pro 8 and MuseScore 4 draw them and Gould's *Behind Bars* (Faber, 2011, "Guitar",
//! the tablature pages) sets them:
//!
//! - **P.M.** over the staff at a palm-muted run's first note, a dashed line to its last
//!   note's end and a short stroke down; the dead note's `x` is its number.
//! - **Natural harmonics** are their node in angle brackets (`<12>`, the number); an
//!   artificial one *A.H.* over the staff; a tap *T*.
//! - **Bends**: a curved arrow from the number up over the staff with its amount at the tip
//!   (`full`, `½`, `1½`); a release the arrow coming down.
//! - **Slides**: a straight line between two numbers of one string, rising with the pitch;
//!   into or out of a note alone, a short line before or after it.
//! - **Hammer-ons and pull-offs**: an arc over the two numbers of one string, its *H* or
//!   *P* over the staff.
//! - **Vibrato**: a wavy line over the staff for the note's length.
//! - **Strums**: an arrow beside the chord across the strings it strikes, pointing the way
//!   the strings sound — a down stroke from the low string at the bottom, so up.

use super::notes::EvKey;
use super::sky::Skyline;
use super::tab::{string_y, Cell, FRET_SIZE};
use crate::display::{Anchor, Item};
use crate::glyphs::{defaults, Glyph};
use crate::text::{Face, TextMeasure};
use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, Group};

/// The words' size over the staff, in spaces.
const WORDS: f32 = 1.3;
/// A mark's line (a slide, an arrow's shaft), in spaces.
const MARK_W: f32 = 0.14;

/// Draw every technique of the cells (in the order the staff drew them) and of the upper
/// voice's events `seq` (rests included: they end a palm mute's run).
pub fn draw(
    cells: &[Cell],
    seq: &[EvKey],
    text: &TextMeasure,
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) {
    for (i, c) in cells.iter().enumerate() {
        connect(cells, i, out, sky);
        if !c.tied_from {
            bend(c, text, out, sky);
        }
    }
    strums(cells, out, sky);
    palm_mute(cells, seq, text, out, sky);
    for c in cells.iter().filter(|c| !c.tied_from) {
        if c.tech.and_then(|t| t.get(Group::Pitch)).map(|t| t.id) == Some(tech::VIBRATO) {
            vibrato(c, out, sky);
        }
    }
    // Words over the staff: H and P over their arcs, T, A.H.
    for (i, c) in cells.iter().enumerate() {
        if c.tied_from {
            continue;
        }
        let w = match c.connect().map(|k| k.id) {
            Some(id) if id == tech::HAMMER_ON || id == tech::PULL_OFF => {
                let x = before(cells, i).map_or(c.x, |p| (p.x + c.x) / 2.0);
                let s = if id == tech::HAMMER_ON { "H" } else { "P" };
                Some((s, x))
            }
            _ => None,
        };
        if let Some((s, x)) = w {
            word(s, x, Anchor::Centre, text, out, sky);
        }
        if c.has(tech::TAP) {
            word("T", c.x, Anchor::Centre, text, out, sky);
        }
        if c.has(tech::HARMONIC_ARTIFICIAL) {
            word("A.H.", c.x, Anchor::Centre, text, out, sky);
        }
    }
}

/// A word over the staff, clear of what is there.
fn word(
    s: &str,
    x: f32,
    anchor: Anchor,
    text: &TextMeasure,
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) -> f32 {
    let w = text.width(s, WORDS, Face::Regular);
    let x0 = match anchor {
        Anchor::Left => x,
        Anchor::Centre => x - w / 2.0,
        Anchor::Right => x - w,
    };
    let base = sky.top_in(x0 - 0.2, x0 + w + 0.2).min(-0.5) - 0.4;
    out.push(Item::Text {
        text: s.to_string(),
        x,
        y: base,
        size: WORDS,
        face: Face::Regular,
        anchor,
    });
    sky.add([x0, base - text.cap_height(WORDS), x0 + w, base]);
    base
}

/// The cell before `i` on the same string, in the same voice: a connection's start.
fn before(cells: &[Cell], i: usize) -> Option<&Cell> {
    let c = &cells[i];
    cells[..i]
        .iter()
        .rev()
        .find(|p| p.string == c.string && p.voice == c.voice && p.key != c.key)
}

fn line(a: [f32; 2], z: [f32; 2], out: &mut Vec<Item>, sky: &mut Skyline) {
    let it = Item::Line {
        x0: a[0],
        y0: a[1],
        x1: z[0],
        y1: z[1],
        w: MARK_W,
        owner: None,
    };
    sky.add(it.bounds());
    out.push(it);
}

/// A hammer-on's or pull-off's arc from the number before on its string; a slide's line
/// from it (or into or out of the note alone).
fn connect(cells: &[Cell], i: usize, out: &mut Vec<Item>, sky: &mut Skyline) {
    let c = &cells[i];
    if c.tied_from {
        return;
    }
    let Some(k) = c.connect() else { return };
    let y = string_y(c.string);
    let d = 0.32;
    let prev = before(cells, i);
    if k.id == tech::HAMMER_ON || k.id == tech::PULL_OFF {
        let Some(p) = prev else { return };
        let ya = y - FRET_SIZE * 0.5;
        let (x0, x1) = (p.x, c.x);
        let rise = (0.25 + (x1 - x0) * 0.08).min(0.7);
        let it = Item::Curve {
            p: [
                [x0, ya],
                [x0 + (x1 - x0) / 3.0, ya - rise],
                [x1 - (x1 - x0) / 3.0, ya - rise],
                [x1, ya],
            ],
            end: defaults::TIE_ENDPOINT_THICKNESS,
            mid: defaults::TIE_MIDPOINT_THICKNESS,
            up: true,
            owner: None,
        };
        sky.add(it.bounds());
        out.push(it);
    } else if k.id == tech::SLIDE {
        let rise = match prev {
            Some(p) => c.pitch >= p.pitch,
            None => k.value <= 0,
        };
        let (x0, x1) = match prev {
            Some(p) => (p.right() + 0.2, c.left() - 0.2),
            None => (c.left() - 1.1, c.left() - 0.2),
        };
        if x1 > x0 {
            let (a, z) = if rise {
                ([x0, y + d], [x1, y - d])
            } else {
                ([x0, y - d], [x1, y + d])
            };
            line(a, z, out, sky);
        }
    } else if k.id == tech::SLIDE_IN || k.id == tech::SLIDE_OUT {
        let (x0, x1, up) = if k.id == tech::SLIDE_IN {
            (c.left() - 1.1, c.left() - 0.2, k.value <= 0)
        } else {
            (c.right() + 0.2, c.right() + 1.1, k.value > 0)
        };
        let (a, z) = if up {
            ([x0, y + d], [x1, y - d])
        } else {
            ([x0, y - d], [x1, y + d])
        };
        line(a, z, out, sky);
    }
}

/// An arrowhead pointing up (`up`) or down with its tip at `tip`, `scale` of the glyph.
fn arrowhead(tip: [f32; 2], up: bool, scale: f32) -> Item {
    let g = if up {
        Glyph::ArrowheadBlackUp
    } else {
        Glyph::ArrowheadBlackDown
    };
    let b = g.bounds();
    let x = tip[0] - (b[0] + b[2]) / 2.0 * scale;
    // Up: its tip is the box's top; down: its bottom.
    let y = if up {
        tip[1] - b[1] * scale
    } else {
        tip[1] - b[3] * scale
    };
    Item::Glyph {
        glyph: g,
        x,
        y,
        scale,
        owner: None,
    }
}

/// A bend's (or release's) curved arrow with its amount.
fn bend(c: &Cell, text: &TextMeasure, out: &mut Vec<Item>, sky: &mut Skyline) {
    let Some(t) = c.tech.and_then(|t| t.get(Group::Pitch)) else {
        return;
    };
    let up = t.id == tech::BEND;
    if !up && t.id != tech::RELEASE_BEND {
        return;
    }
    let y = string_y(c.string);
    let head = 0.5;
    let x_tip = c.right() + 1.15;
    // Over the staff, clear of what is there.
    let top = sky.top_in(c.right(), x_tip + 0.6).min(-0.6) - 0.5;
    let (from, to) = if up {
        ([c.right() + 0.15, y - 0.2], [x_tip, top + head])
    } else {
        ([c.x + 0.2, top + 0.1], [x_tip, y - FRET_SIZE * 0.55 - head])
    };
    let ctrl1 = if up {
        [to[0] - 0.1, from[1]]
    } else {
        [to[0], from[1]]
    };
    let ctrl2 = if up {
        [to[0], from[1] + (to[1] - from[1]) * 0.45]
    } else {
        [to[0], from[1] + (to[1] - from[1]) * 0.4]
    };
    let it = Item::Curve {
        p: [from, ctrl1, ctrl2, to],
        end: MARK_W,
        mid: MARK_W,
        up: true,
        owner: None,
    };
    sky.add(it.bounds());
    out.push(it);
    let tip = if up {
        [x_tip, top]
    } else {
        [x_tip, to[1] + head]
    };
    let ah = arrowhead(tip, up, 0.42);
    sky.add(ah.bounds());
    out.push(ah);
    let amount = super::techmarks::bend_words(t.value);
    let w = text.width(&amount, WORDS, Face::Regular);
    let at = if up { x_tip } else { from[0] };
    let base = sky.top_in(at - w / 2.0, at + w / 2.0).min(top) - 0.25;
    out.push(Item::Text {
        text: amount,
        x: at,
        y: base,
        size: WORDS,
        face: Face::Regular,
        anchor: Anchor::Centre,
    });
    sky.add([
        at - w / 2.0,
        base - text.cap_height(WORDS),
        at + w / 2.0,
        base,
    ]);
}

/// The strummed chords' arrows: left of the numbers, across the strings struck.
fn strums(cells: &[Cell], out: &mut Vec<Item>, sky: &mut Skyline) {
    let mut i = 0;
    while i < cells.len() {
        let key = cells[i].key;
        let mut j = i;
        while j < cells.len() && cells[j].key == key {
            j += 1;
        }
        let chord = &cells[i..j];
        i = j;
        let Some(dir) = chord.iter().find_map(|c| c.dir()) else {
            continue;
        };
        if chord[0].voice != 0 || chord.len() < 2 || chord.iter().all(|c| c.tied_from) {
            continue;
        }
        let x = chord.iter().map(|c| c.left()).fold(f32::MAX, f32::min) - 0.5;
        let hi = chord.iter().map(|c| c.string).min().unwrap_or(1);
        let lo = chord.iter().map(|c| c.string).max().unwrap_or(1);
        let (y0, y1) = (string_y(hi) - 0.35, string_y(lo) + 0.35);
        let scale = 0.42;
        let hb = Glyph::ArrowheadBlackUp.bounds();
        let head = (hb[3] - hb[1]) * scale;
        // A down stroke sounds from the low string (the bottom line) up: the arrow points up.
        let up = dir == Bow::Down;
        let (a, z) = if up {
            (y0 + head * 0.8, y1)
        } else {
            (y0, y1 - head * 0.8)
        };
        line([x, a], [x, z], out, sky);
        let ah = arrowhead([x, if up { y0 } else { y1 }], up, scale);
        sky.add(ah.bounds());
        out.push(ah);
    }
}

/// Palm mute: "P.M." over a run's first note, dashes to its last note's end, a stroke down.
fn palm_mute(
    cells: &[Cell],
    seq: &[EvKey],
    text: &TextMeasure,
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) {
    let pm = |k: &EvKey| {
        cells
            .iter()
            .any(|c| c.key == *k && c.voice == 0 && c.has(tech::PALM_MUTE))
    };
    let span = |k: &EvKey| {
        cells
            .iter()
            .filter(|c| c.key == *k)
            .fold((f32::MAX, f32::MIN), |(a, z), c| {
                (a.min(c.left()), z.max(c.right()))
            })
    };
    let mut i = 0;
    while i < seq.len() {
        if !pm(&seq[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < seq.len() && pm(&seq[j + 1]) {
            j += 1;
        }
        let (x0, _) = span(&seq[i]);
        let (_, x1) = span(&seq[j]);
        let label = "P.M.";
        let w = text.width(label, WORDS, Face::Regular);
        let x1 = x1.max(x0 + w);
        let base = sky.top_in(x0 - 0.2, x1 + 0.2).min(-0.5) - 0.4;
        out.push(Item::Text {
            text: label.to_string(),
            x: x0,
            y: base,
            size: WORDS,
            face: Face::Regular,
            anchor: Anchor::Left,
        });
        let mid = base - text.cap_height(WORDS) * 0.5;
        if x1 > x0 + w + 0.6 {
            out.push(Item::Dashed {
                x0: x0 + w + 0.3,
                y0: mid,
                x1,
                w: 0.12,
                dash: 0.5,
                gap: 0.35,
            });
            out.push(Item::Line {
                x0: x1,
                y0: mid,
                x1,
                y1: mid + 0.6,
                w: 0.12,
                owner: None,
            });
        }
        sky.add([x0, base - text.cap_height(WORDS), x1, mid + 0.6]);
        i = j + 1;
    }
}

/// Vibrato: a wavy line over the staff from the number to the note's end.
fn vibrato(c: &Cell, out: &mut Vec<Item>, sky: &mut Skyline) {
    let g = Glyph::GuitarVibratoStroke;
    let step = g.advance();
    let x0 = c.left();
    let x1 = (c.end_x - 0.3).max(x0 + 2.0 * step);
    let n = (((x1 - x0) / step).floor() as usize).max(2);
    let b = g.bounds();
    let y = sky.top_in(x0, x0 + n as f32 * step).min(-0.5) - 0.35 - b[3];
    for k in 0..n {
        let it = Item::Glyph {
            glyph: g,
            x: x0 + k as f32 * step,
            y,
            scale: 1.0,
            owner: None,
        };
        sky.add(it.bounds());
        out.push(it);
    }
}
