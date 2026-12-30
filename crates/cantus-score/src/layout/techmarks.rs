//! r45:roll-views — a note's techniques on the staff (ADR 0172), engraved as Gould's
//! *Behind Bars* (Faber, 2011) sets them:
//!
//! - **Articulations** (staccato, staccatissimo, tenuto, louré, accent) at the notehead, on
//!   the side away from the stem (on the stem's side when two voices share the staff), the
//!   staccato and the tenuto nearest the head in the next space, the accent beyond them;
//!   the marcato always above ("Articulation", pp. 112–117).
//! - **Natural harmonics**: a small circle over the note written at its sounding pitch; an
//!   artificial harmonic's diamond head ("Harmonics", pp. 409–413, strings; pp. 375–377,
//!   guitar).
//! - **Playing techniques** as words over the staff, set where they begin and cancelled where
//!   they end — *pizz.* then *arco*, *col legno*, *sul pont.*, *sul tasto*, *con sord.* then
//!   *ord.* ("Strings", pp. 401–408) — and the guitar's *P.M.* with its dashed line to the last
//!   palm-muted note, *H* and *P* over hammer-ons and pull-offs, a bend's amount.
//! - **Dead notes** with x noteheads (guitar, p. 377).
//! - **Strums**: a chord with a direction takes the arpeggio sign with its arrowhead — a down
//!   stroke sounds the low string first, so its arrow points up ("Arpeggiation", pp.
//!   133–135); a single note with a direction takes the bow's sign (down bow, up bow).
//! - **Tremolo**: three strokes across the stem (pp. 221–224).

use super::chord::y_of;
use super::notes::{EvKey, EventPlace};
use super::sky::Skyline;
use crate::display::Item;
use crate::glyphs::Glyph;
use crate::model::Stem;
use crate::text::{Face, TextMeasure};
use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, Group, NoteTech, TechId};
use std::collections::HashMap;

/// One chord's techniques, gathered while the staff is drawn.
#[derive(Clone, Debug)]
pub struct TechEvent {
    pub key: EvKey,
    /// Its lowest and highest heads' staff positions.
    pub lo: i32,
    pub hi: i32,
    pub voice: usize,
    /// More than one voice in its bar.
    pub two: bool,
    /// Each head's techniques (the heads without any left out).
    pub techs: Vec<NoteTech>,
    pub heads: usize,
}

impl TechEvent {
    fn has(&self, id: TechId) -> bool {
        self.techs.iter().any(|t| t.has(id))
    }
    fn dir(&self) -> Option<Bow> {
        self.techs.iter().find_map(|t| t.dir)
    }
    fn pitch_tech(&self) -> Option<cantus_core::play_profile::Tech> {
        self.techs.iter().find_map(|t| t.get(Group::Pitch))
    }
}

/// The notehead a technique asks for: an x for a dead note, a diamond for an artificial
/// harmonic; otherwise the value's own.
pub fn head_for(g: Glyph, t: Option<&NoteTech>) -> Glyph {
    let Some(t) = t else { return g };
    let (x, diamond) = (t.has(tech::DEAD_NOTE), t.has(tech::HARMONIC_ARTIFICIAL));
    match (g, x, diamond) {
        (Glyph::NoteheadBlack, true, _) => Glyph::NoteheadXBlack,
        (Glyph::NoteheadHalf, true, _) => Glyph::NoteheadXHalf,
        (Glyph::NoteheadWhole | Glyph::NoteheadDoubleWhole, true, _) => Glyph::NoteheadXWhole,
        (Glyph::NoteheadBlack, _, true) => Glyph::NoteheadDiamondBlack,
        (Glyph::NoteheadHalf, _, true) => Glyph::NoteheadDiamondHalf,
        (Glyph::NoteheadWhole | Glyph::NoteheadDoubleWhole, _, true) => Glyph::NoteheadDiamondWhole,
        _ => g,
    }
}

/// The words of a run technique: what starts it, and what ends it (`None`: nothing is
/// written, the next note simply goes on).
fn run_words(id: TechId) -> Option<(&'static str, Option<&'static str>)> {
    Some(match id {
        x if x == tech::PIZZICATO => ("pizz.", Some("arco")),
        x if x == tech::BARTOK => ("snap pizz.", Some("arco")),
        x if x == tech::COL_LEGNO => ("col legno batt.", Some("ord.")),
        x if x == tech::COL_LEGNO_TRATTO => ("col legno tratto", Some("ord.")),
        x if x == tech::SUL_PONTICELLO => ("sul pont.", Some("ord.")),
        x if x == tech::SUL_TASTO => ("sul tasto", Some("ord.")),
        x if x == tech::CON_SORDINO => ("con sord.", Some("senza sord.")),
        x if x == tech::FLAUTANDO => ("flaut.", Some("ord.")),
        x if x == tech::TREMOLO => return None,
        _ => return None,
    })
}

/// r51:conductor — the run technique in force where bar `bar` starts: the first voice's
/// last struck note before it.
pub(super) fn run_before(
    staff: &crate::model::Staff,
    techs: &crate::build::Techs,
    bar: usize,
) -> Option<TechId> {
    if techs.is_empty() {
        return None;
    }
    let last = staff.bars[..bar.min(staff.bars.len())]
        .iter()
        .rev()
        .filter_map(|b| b.voices.first())
        .flat_map(|v| v.events.iter().rev())
        .find(|e| e.heads().iter().any(|h| !h.tied_from))?;
    let held: Vec<NoteTech> = last
        .heads()
        .iter()
        .filter_map(|h| techs.get(&h.id).copied())
        .collect();
    run_in(&held)
}

/// The run technique an event holds.
fn run_of(e: &TechEvent) -> Option<TechId> {
    run_in(&e.techs)
}

/// The run technique of a chord's notes (stroke first, then colour).
fn run_in(techs: &[NoteTech]) -> Option<TechId> {
    let ids = techs
        .iter()
        .flat_map(|t| [t.get(Group::Stroke), t.get(Group::Colour)])
        .flatten()
        .map(|t| t.id);
    let mut found = None;
    for id in ids {
        if id != tech::PALM_MUTE && run_words(id).is_some() {
            found = Some(id);
            break;
        }
    }
    found
}

/// A bend's amount as tablature writes it: "full" a whole tone, "½" a semitone (cents; 0 is
/// the instrument's default, a whole tone).
pub fn bend_words(cents: i16) -> String {
    let c = if cents == 0 {
        200
    } else {
        cents.unsigned_abs() as i32
    };
    let quarters = (c as f32 / 50.0).round() as i32;
    let frac = ["", "¼", "½", "¾"][(quarters % 4) as usize];
    match (quarters / 4, frac) {
        (0, f) => f.to_string(),
        (1, "") => "full".to_string(),
        (w, f) => format!("{w}{f}"),
    }
}

fn glyph(g: Glyph, x: f32, y: f32, scale: f32) -> Item {
    Item::Glyph {
        glyph: g,
        x,
        y,
        scale,
        owner: None,
    }
}

/// The size of the technique words, in spaces. They say how to play, so they stand in
/// roman; italic is for expression (Gould, *Behind Bars*, "Playing instructions").
const WORDS: f32 = 1.6;

/// Draw every event's techniques, after the notes, ties and beams (their skyline known).
/// r45:tab-staff — `guitar_words` false leaves the guitar's words (P.M. and its line, H, P,
/// T, a bend's amount, vib.) to the tablature under the staff.
pub fn draw(
    evs: &[TechEvent],
    places: &HashMap<EvKey, EventPlace>,
    text: &TextMeasure,
    guitar_words: bool,     // r45:tab-staff
    before: Option<TechId>, // r51:conductor
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) {
    for e in evs {
        let Some(p) = places.get(&e.key) else {
            continue;
        };
        close_marks(e, p, out, sky);
    }
    words(evs, places, text, guitar_words, before, out, sky);
}

/// r51:conductor — how many marks an event stacks at its notehead: what a slur goes beyond.
pub(super) fn close_marks_of(e: &TechEvent) -> usize {
    let loure = e.has(tech::LOURE) || e.has(tech::PORTATO);
    [
        e.has(tech::STACCATO) || loure,
        e.has(tech::STACCATISSIMO) || e.has(tech::SPICCATO),
        e.has(tech::SUSTAIN) || e.has(tech::DETACHE) || loure,
        e.has(tech::ACCENT),
    ]
    .into_iter()
    .filter(|m| *m)
    .count()
}

/// The marks at the notehead, the arpeggio, the tremolo and the bow.
fn close_marks(e: &TechEvent, p: &EventPlace, out: &mut Vec<Item>, sky: &mut Skyline) {
    // Away from the stem; on its side in two voices (the upper voice's above).
    let above = if e.two {
        e.voice == 0
    } else {
        p.stem == Stem::Down
    };
    let cx = (p.x0 + p.x1.min(p.x0 + 1.18)) * 0.5;
    let on_stem_side = e.two;
    // The first free space beyond the outer head (or beyond the stem's tip).
    let mut y = if above {
        let pos = if e.hi % 2 == 0 { e.hi + 1 } else { e.hi + 2 };
        let y = y_of(pos);
        match (on_stem_side, p.tip) {
            (true, Some(t)) => y.min(t - 0.6),
            _ => y,
        }
    } else {
        let pos = if e.lo % 2 == 0 { e.lo - 1 } else { e.lo - 2 };
        let y = y_of(pos);
        match (on_stem_side, p.tip) {
            (true, Some(t)) => y.max(t + 0.6),
            _ => y,
        }
    };
    let step = if above { -0.9 } else { 0.9 };
    let mut put = |g_above: Glyph, g_below: Glyph, y: &mut f32, out: &mut Vec<Item>| {
        let g = if above { g_above } else { g_below };
        let b = g.bounds();
        let x = cx - (b[0] + b[2]) * 0.5;
        // Centred on the space: the glyph's own box straddles `y`.
        let gy = *y - (b[1] + b[3]) * 0.5;
        let it = glyph(g, x, gy, 1.0);
        sky.add(it.bounds());
        out.push(it);
        *y += step;
    };
    // Louré and portato: the staccato's dot nearest the head, the tenuto's line beyond.
    let loure = e.has(tech::LOURE) || e.has(tech::PORTATO);
    if e.has(tech::STACCATO) || loure {
        put(
            Glyph::ArticStaccatoAbove,
            Glyph::ArticStaccatoBelow,
            &mut y,
            out,
        );
    }
    if e.has(tech::STACCATISSIMO) || e.has(tech::SPICCATO) {
        put(
            Glyph::ArticStaccatissimoAbove,
            Glyph::ArticStaccatissimoBelow,
            &mut y,
            out,
        );
    }
    if e.has(tech::SUSTAIN) || e.has(tech::DETACHE) || loure {
        put(
            Glyph::ArticTenutoAbove,
            Glyph::ArticTenutoBelow,
            &mut y,
            out,
        );
    }
    if e.has(tech::ACCENT) {
        // Accents sit outside the staff when they would crowd it.
        if above {
            y = y.min(-0.7);
        } else {
            y = y.max(4.7);
        }
        put(
            Glyph::ArticAccentAbove,
            Glyph::ArticAccentBelow,
            &mut y,
            out,
        );
    }
    // Over the note, outside the staff: the harmonic's circle, the bow, the snap.
    let top = |sky: &Skyline, w: f32| sky.top_in(cx - w, cx + w).min(-0.4) - 0.5;
    let over = |g: Glyph, out: &mut Vec<Item>, sky: &mut Skyline| {
        let b = g.bounds();
        let y = top(sky, 0.7) - b[3];
        let it = glyph(g, cx - (b[0] + b[2]) * 0.5, y, 1.0);
        sky.add(it.bounds());
        out.push(it);
    };
    // The marcato is always over the staff (Gould, p. 117).
    if e.has(tech::MARCATO) {
        over(Glyph::ArticMarcatoAbove, out, sky);
    }
    if e.has(tech::HARMONIC) {
        over(Glyph::StringsHarmonic, out, sky);
    }
    if e.has(tech::BARTOK) {
        over(Glyph::PluckedSnapPizzicatoAbove, out, sky);
    }
    match (e.dir(), e.heads >= 3) {
        (Some(d), true) => {
            // The arpeggio left of the chord, its arrow the way the pitches go.
            let g = if d == Bow::Down {
                Glyph::ArpeggiatoUp
            } else {
                Glyph::ArpeggiatoDown
            };
            let (y0, y1) = (y_of(e.hi) - 0.5, y_of(e.lo) + 0.5);
            let b = g.bounds();
            let scale = ((y1 - y0) / (b[3] - b[1])).clamp(0.4, 2.0);
            let x = p.x0 - 0.35 - b[2] * scale;
            let it = glyph(g, x, y1 - b[3] * scale, scale);
            sky.add(it.bounds());
            out.push(it);
        }
        (Some(d), false) => over(
            if d == Bow::Down {
                Glyph::StringsDownBow
            } else {
                Glyph::StringsUpBow
            },
            out,
            sky,
        ),
        (None, _) => {}
    }
    if e.has(tech::TREMOLO) {
        if let (Some(sx), Some(tip)) = (p.stem_x, p.tip) {
            let head = if p.stem == Stem::Up {
                y_of(e.hi)
            } else {
                y_of(e.lo)
            };
            let it = glyph(Glyph::Tremolo3, sx, (head + tip) * 0.5, 1.0);
            out.push(it);
        }
    }
}

/// The words over the staff: run techniques where they start and where they end, P.M. with
/// its line, H and P, a bend's amount, T for a tap.
fn words(
    evs: &[TechEvent],
    places: &HashMap<EvKey, EventPlace>,
    text: &TextMeasure,
    guitar_words: bool,     // r45:tab-staff
    before: Option<TechId>, // r51:conductor
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) {
    let put = |s: &str, x: f32, out: &mut Vec<Item>, sky: &mut Skyline| -> f32 {
        let w = text.width(s, WORDS, Face::Regular);
        let base = sky.top_in(x - 0.2, x + w + 0.2).min(-0.6) - 0.5;
        let it = Item::Text {
            text: s.to_string(),
            x,
            y: base,
            size: WORDS,
            face: Face::Regular,
            anchor: crate::display::Anchor::Left,
        };
        sky.add([x, base - text.cap_height(WORDS), x + w, base]);
        out.push(it);
        base
    };
    // Run techniques: the words where the run starts, and its end's where the next note
    // without it comes.
    // r51:conductor — a run the system before left open goes on (its word is not said again)
    // or ends here.
    let mut current: Option<TechId> = before;
    for e in evs.iter().filter(|e| e.voice == 0) {
        let Some(p) = places.get(&e.key) else {
            continue;
        };
        let now = run_of(e);
        if now != current {
            match (now, current.and_then(run_words)) {
                (Some(id), _) => {
                    if let Some((start, _)) = run_words(id) {
                        put(start, p.x0, out, sky);
                    }
                }
                (None, Some((_, Some(end)))) => {
                    put(end, p.x0, out, sky);
                }
                _ => {}
            }
            current = now;
        }
    }
    if !guitar_words {
        return; // r45:tab-staff — the tablature writes them
    }
    // Palm mute: "P.M." at a run's first note, a dashed line to its last note's end.
    let mut i = 0;
    let pm: Vec<&TechEvent> = evs.iter().filter(|e| e.voice == 0).collect();
    while i < pm.len() {
        if !pm[i].has(tech::PALM_MUTE) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < pm.len() && pm[j + 1].has(tech::PALM_MUTE) {
            j += 1;
        }
        if let (Some(a), Some(z)) = (places.get(&pm[i].key), places.get(&pm[j].key)) {
            let label = "P.M.";
            let w = text.width(label, WORDS, Face::Regular);
            let x1 = z.x1.max(a.x0 + w);
            let base = sky.top_in(a.x0 - 0.2, x1 + 0.2).min(-0.6) - 0.5;
            out.push(Item::Text {
                text: label.to_string(),
                x: a.x0,
                y: base,
                size: WORDS,
                face: Face::Regular,
                anchor: crate::display::Anchor::Left,
            });
            let mid = base - text.cap_height(WORDS) * 0.5;
            if x1 > a.x0 + w + 0.6 {
                out.push(Item::Dashed {
                    x0: a.x0 + w + 0.3,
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
            sky.add([a.x0, base - text.cap_height(WORDS), x1, base]);
        }
        i = j + 1;
    }
    // Hammer-ons and pull-offs, bends, taps: a word over the note.
    for e in evs {
        let Some(p) = places.get(&e.key) else {
            continue;
        };
        let w = if e.has(tech::HAMMER_ON) {
            Some("H".to_string())
        } else if e.has(tech::PULL_OFF) {
            Some("P".to_string())
        } else if e.has(tech::TAP) {
            Some("T".to_string())
        } else {
            None
        };
        if let Some(w) = w {
            put(&w, p.x0, out, sky);
        }
        if let Some(t) = e.pitch_tech() {
            let s = if t.id == tech::BEND {
                format!("bend {}", bend_words(t.value))
            } else if t.id == tech::RELEASE_BEND {
                format!("rel. {}", bend_words(t.value))
            } else if t.id == tech::VIBRATO {
                "vib.".to_string()
            } else {
                continue;
            };
            put(&s, p.x0, out, sky);
        }
    }
}
