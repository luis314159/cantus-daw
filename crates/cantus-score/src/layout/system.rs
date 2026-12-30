//! Systems and pages: where the systems break (the best spacing over the whole piece, not
//! a greedy fill), each justified to its width; staves stacked by their skylines; bar
//! lines, the brace, names and bar numbers; pages filled and spread.

use super::columns::{self, BarCols, StaffRef};
use super::draw::{self, StaffDrawn, SystemPlan};
use super::notes;
use super::{Engraved, Format, LayoutOptions, Page, SystemMap};
use crate::display::{Anchor, Item};
use crate::glyphs::defaults;
use crate::model::Score;
use crate::text::Face;

const NAME_SIZE: f32 = 2.2;
/// r51:conductor — a name's second line under its first; the widest a name may be (a longer
/// one goes on two lines, and past that it is cut); and the most of a system's width the
/// names may take before the first system shows the short ones.
const NAME_LINE: f32 = 2.4;
const NAME_MOST: f32 = 20.0;
const NAME_SHARE: f32 = 0.13;
const TITLE_SIZE: f32 = 4.2;
const COMPOSER_SIZE: f32 = 2.2;
const BAR_NUMBER_SIZE: f32 = 1.5;
const BRACE_GAP: f32 = 0.35;
/// r45:tab-staff — between a bracket and the system's opening line.
const BRACKET_GAP: f32 = 0.45;
/// r51:conductor — the thin outer bracket's distance from the section's and its hooks'
/// length; the white between two sections beyond that between two staves.
const SUB_GAP: f32 = 0.55;
const SUB_HOOK: f32 = 0.6;
const SECTION_GAP: f32 = 1.5;
/// r51:conductor — and between two systems of a conductor's score.
const SYSTEM_GAP: f32 = 4.0;
/// A last system emptier than this costs the break that leaves it (two thirds full).
const LAST_FULL: f32 = 0.65;
/// A last system at least this full is justified like the others (Dorico's default, half
/// the width; MuseScore's is a third); a shorter one keeps its natural spacing.
const JUSTIFY_LAST: f32 = 0.5;

/// r51:conductor — the staves of each part, first and one past the last, in the order
/// [`super::SystemMap::staff_tops`] has them.
pub fn part_staves(score: &Score) -> Vec<std::ops::Range<usize>> {
    let staves = staves_of(score);
    (0..score.parts.len())
        .map(|p| {
            let first = staves.partition_point(|s| s.part < p);
            first..staves.partition_point(|s| s.part <= p)
        })
        .collect()
}

fn staves_of(score: &Score) -> Vec<StaffRef> {
    let mut v = Vec::new();
    for (p, part) in score.parts.iter().enumerate() {
        // r45:tab-staff — a fretted part's staff, its tablature under it, or the tab alone.
        let shown = part.tab_staff;
        let tab = shown.has_tab() && part.tab.is_some();
        if shown.has_staff() || !tab {
            for s in 0..part.staves.len() {
                v.push(StaffRef {
                    part: p,
                    staff: s,
                    tab: false,
                });
            }
        }
        if tab {
            v.push(StaffRef {
                part: p,
                staff: 0,
                tab: true,
            });
        }
    }
    v
}

/// r45:tab-staff — a staff's height: a staff's four spaces, a tablature's its strings'.
fn staff_h(score: &Score, r: &StaffRef) -> f32 {
    if r.tab {
        super::tab::height(super::tab::lines(&score.parts[r.part]))
    } else {
        4.0
    }
}

/// r45:tab-staff — a staff's preamble (a tablature's its own: no key, its clef).
fn preamble_of(
    score: &Score,
    r: &StaffRef,
    sig: Option<cantus_core::time::TimeSignature>,
    x0: f32,
) -> f32 {
    let part = &score.parts[r.part];
    let st = &part.staves[r.staff];
    if r.tab {
        let align = part.tab_staff.has_staff().then_some((st.clef, part.key));
        super::tab::preamble(super::tab::lines(part), align, sig, x0, None)
    } else {
        draw::preamble(st.clef, part.key, sig, x0, None)
    }
}

/// The fixed widths of a system from bar `i` to `j - 1`: the preamble, each bar's lead
/// and mid-system time signatures, and a courtesy time signature at its end.
struct Widths {
    preamble: f32,
    ideal: Vec<f32>,
    min: Vec<f32>,
    extra: Vec<f32>,
}

fn widths(score: &Score, staves: &[StaffRef], cols: &[BarCols]) -> Widths {
    let preamble = |sig: bool| {
        staves
            .iter()
            .map(|r| preamble_of(score, r, sig.then_some(score.bars[0].sig), 0.0)) // r45:tab-staff
            .fold(0.0, f32::max)
    };
    let mut ideal = Vec::with_capacity(cols.len());
    let mut min = Vec::with_capacity(cols.len());
    let mut extra = Vec::with_capacity(cols.len());
    for (i, c) in cols.iter().enumerate() {
        let (a, b) = c.widths();
        ideal.push(a);
        min.push(b);
        let bar = &score.bars[i];
        extra.push(if bar.show_sig && i > 0 {
            0.75 + draw::time_width(bar.sig)
        } else {
            0.0
        });
    }
    Widths {
        preamble: preamble(true).max(preamble(false)),
        ideal,
        min,
        extra,
    }
}

/// Where the systems break: `[start, end)` per system, chosen to space every system as
/// near its ideal as the width allows.
fn breaks(score: &Score, w: &Widths, width: f32, indent: f32, later: f32) -> Vec<(usize, usize)> {
    let n = w.ideal.len();
    if n == 0 {
        return Vec::new();
    }
    let courtesy = |j: usize| {
        if j < n && score.bars[j].show_sig {
            0.75 + draw::time_width(score.bars[j].sig) + 0.3
        } else {
            0.0
        }
    };
    let mut best = vec![f32::MAX; n + 1];
    let mut from = vec![0usize; n + 1];
    best[0] = 0.0;
    for j in 1..=n {
        for i in (0..j).rev() {
            if j - i > 32 {
                break;
            }
            if best[i] == f32::MAX {
                continue;
            }
            let ind = if i == 0 { indent } else { later };
            let fixed =
                ind + w.preamble + courtesy(j) + (i + 1..j).map(|k| w.extra[k]).sum::<f32>();
            let natural: f32 = fixed + w.ideal[i..j].iter().sum::<f32>();
            let tight: f32 = fixed + w.min[i..j].iter().sum::<f32>();
            if tight > width && j - i > 1 {
                break;
            }
            let ratio = width / natural.max(1.0);
            let cost = if j == n {
                // The last system may stay short (Gould), but not a scrap: under
                // two thirds full it costs more the emptier it is.
                if ratio >= 1.0 {
                    let fill = 1.0 / ratio;
                    if fill < LAST_FULL {
                        (LAST_FULL - fill).powi(2) * 200.0
                    } else {
                        0.0
                    }
                } else {
                    (1.0 / ratio - 1.0).powi(2) * 300.0
                }
            } else if ratio >= 1.0 {
                (ratio - 1.0).powi(2) * 100.0
            } else {
                (1.0 / ratio - 1.0).powi(2) * 300.0
            };
            let total = best[i] + cost + 1.0;
            if total < best[j] {
                best[j] = total;
                from[j] = i;
            }
        }
        if best[j] == f32::MAX {
            from[j] = j - 1;
            best[j] = best[j - 1].min(f32::MAX / 2.0) + 1000.0;
        }
    }
    let mut out = Vec::new();
    let mut j = n;
    while j > 0 {
        let i = from[j];
        out.push((i, j));
        j = i;
    }
    out.reverse();
    out
}

/// Lay out the system `[a, b)` at `x0` with `width` (or its natural width when `None`).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::needless_range_loop)] // `k` names the bar in the columns and the widths.
fn plan(
    score: &Score,
    cols: &[BarCols],
    w: &Widths,
    a: usize,
    b: usize,
    x0: f32,
    width: Option<f32>,
    first: bool,
    staves: &[StaffRef],
) -> SystemPlan {
    let n = score.bars.len();
    let courtesy = (b < n && score.bars[b].show_sig).then(|| score.bars[b].sig);
    let courtesy_w = courtesy.map_or(0.0, |s| 0.75 + draw::time_width(s) + 0.3);
    let sig = (first || score.bars[a].show_sig).then_some(score.bars[a].sig);
    let pre_end = staves
        .iter()
        .map(|r| preamble_of(score, r, sig, x0)) // r45:tab-staff
        .fold(x0, f32::max);
    let fixed: f32 = (pre_end - x0)
        + courtesy_w
        + (a..b)
            .map(|k| cols[k].lead + if k > a { w.extra[k] } else { 0.0 })
            .sum::<f32>();
    let flexible = |s: f32| -> f32 {
        (a..b)
            .map(|k| {
                if cols[k].columns.is_empty() {
                    columns::WHOLE_REST_BAR * s.max(0.7) - cols[k].lead
                } else {
                    cols[k].spaces(s).iter().sum::<f32>()
                }
            })
            .sum()
    };
    let s = match width {
        None => 1.0,
        Some(target) => {
            let goal = target - fixed;
            let (mut lo, mut hi) = (0.05f32, 40.0f32);
            for _ in 0..50 {
                let mid = (lo + hi) / 2.0;
                if flexible(mid) < goal {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            (lo + hi) / 2.0
        }
    };
    let mut bar_x = Vec::with_capacity(b - a);
    let mut bar_end = Vec::with_capacity(b - a);
    let mut col_x = Vec::with_capacity(b - a);
    let mut x = pre_end;
    for k in a..b {
        // The bar line before bar k (or the preamble's end for the first).
        bar_x.push(x);
        if k > a {
            x += w.extra[k];
        }
        x += cols[k].lead;
        let mut xs = Vec::with_capacity(cols[k].columns.len());
        if cols[k].columns.is_empty() {
            x += columns::WHOLE_REST_BAR * s.max(0.7) - cols[k].lead;
        } else {
            for sp in cols[k].spaces(s) {
                xs.push(x);
                x += sp;
            }
        }
        col_x.push(xs);
        bar_end.push(x);
    }
    SystemPlan {
        first_bar: a,
        last_bar: b - 1,
        x0,
        x1: x + courtesy_w,
        first,
        bar_x,
        bar_end,
        col_x,
        preamble_end: pre_end,
        courtesy,
    }
}

/// A system drawn: its items in system y (the first staff's top line at 0), its reach
/// above and below, the staves' tops, and its map (with system y).
struct Drawn {
    items: Vec<Item>,
    /// r45:tab-staff — the last staff's top (system y) and height.
    last_top: f32,
    last_h: f32,
    above: f32,
    below: f32,
    first_sky: super::sky::Skyline,
    last_sky: super::sky::Skyline,
    map: SystemMap,
}

#[allow(clippy::too_many_arguments)]
fn draw_system(
    score: &Score,
    staves: &[StaffRef],
    cols: &[BarCols],
    p: &SystemPlan,
    opts: &LayoutOptions,
    names: &[Vec<String>], // r51:conductor — each part's, line by line
    number: bool,
    slurs: &[Vec<super::slurs::Slur>], // r51:conductor
) -> Drawn {
    let mut drawn: Vec<StaffDrawn> = (0..staves.len())
        .map(|si| notes::draw_staff(score, staves, si, cols, p, &opts.text, si == 0, &slurs[si]))
        .collect();
    // Stack the staves: within a part (a grand staff) closer, between parts wider.
    // r45:tab-staff — each staff its own height; a tablature closer to its staff.
    let heights: Vec<f32> = staves.iter().map(|r| staff_h(score, r)).collect();
    let mut tops = vec![0.0f32];
    for si in 1..staves.len() {
        let same = staves[si].part == staves[si - 1].part;
        let (pad, least) = if same && staves[si].tab {
            (1.2, heights[si - 1] + 3.5)
        } else if same {
            (1.0, heights[si - 1] + 5.5)
        } else {
            (1.5, heights[si - 1] + 7.0)
        };
        // r51:conductor — a section starts or ends here: more white between the two.
        let edge = !same
            && score
                .groups
                .iter()
                .any(|g| !g.sub && (g.first == staves[si].part || g.last == staves[si - 1].part));
        let least = least + if edge { SECTION_GAP } else { 0.0 };
        let d = drawn[si - 1]
            .sky
            .distance_to(&drawn[si].sky, pad)
            .max(least);
        tops.push(tops[si - 1] + d);
    }
    centre_dynamics(staves, &tops, &heights, &mut drawn);
    let mut items: Vec<Item> = Vec::new();
    for (si, d) in drawn.iter().enumerate() {
        let dy = tops[si];
        for it in &d.items {
            items.push(shift(it, dy));
        }
    }
    let bottom_of = |si: usize| tops[si] + heights[si]; // r45:tab-staff
                                                        // Bar lines through each part's staves; the last bar of the score ends thin–thick.
    let thin = defaults::THIN_BARLINE_THICKNESS;
    let thick = defaults::THICK_BARLINE_THICKNESS;
    let last_of_score = score.bars.len() - 1;
    let parts: Vec<(usize, usize)> = {
        let mut v: Vec<(usize, usize)> = Vec::new();
        for (si, r) in staves.iter().enumerate() {
            match v.last_mut() {
                Some(l) if staves[l.0].part == r.part => l.1 = si,
                _ => v.push((si, si)),
            }
        }
        v
    };
    // r51:conductor — a section's bar lines run through its staves.
    let runs = bar_line_runs(score, staves, &parts);
    for (local, &end) in p.bar_end.iter().enumerate() {
        let b = p.first_bar + local;
        for &(s0, s1) in &runs {
            let (y0, y1) = (tops[s0], bottom_of(s1));
            if b == last_of_score {
                items.push(Item::Line {
                    x0: end - thick / 2.0,
                    y0,
                    x1: end - thick / 2.0,
                    y1,
                    w: thick,
                    owner: None,
                });
                let tx = end - thick - defaults::THIN_THICK_BARLINE_SEPARATION - thin / 2.0;
                items.push(Item::Line {
                    x0: tx,
                    y0,
                    x1: tx,
                    y1,
                    w: thin,
                    owner: None,
                });
            } else {
                items.push(Item::Line {
                    x0: end - thin / 2.0,
                    y0,
                    x1: end - thin / 2.0,
                    y1,
                    w: thin,
                    owner: None,
                });
            }
        }
    }
    // The system's opening line when it holds more than one staff, and a brace per grand
    // staff.
    if staves.len() > 1 {
        items.push(Item::Line {
            x0: p.x0 + thin / 2.0,
            y0: 0.0,
            x1: p.x0 + thin / 2.0,
            y1: bottom_of(staves.len() - 1),
            w: thin,
            owner: None,
        });
    }
    let brace_w =
        |h: f32| crate::glyphs::Glyph::Brace.width() * crate::outline::brace_width_scale(h);
    let mut name_x = p.x0 - 1.0;
    for &(s0, s1) in &parts {
        // r45:tab-staff — a staff and its tablature are joined by a bracket (Gould, p. 375;
        // Guitar Pro and MuseScore), not a keyboard's brace.
        if s1 > s0 && staves[s0..=s1].iter().any(|r| r.tab) {
            let (y0, y1) = (tops[s0], bottom_of(s1));
            let th = defaults::BRACKET_THICKNESS;
            let x = p.x0 - BRACKET_GAP - th;
            items.push(Item::Line {
                x0: x + th / 2.0,
                y0,
                x1: x + th / 2.0,
                y1,
                w: th,
                owner: None,
            });
            for (g, y) in [
                (crate::glyphs::Glyph::BracketTop, y0),
                (crate::glyphs::Glyph::BracketBottom, y1),
            ] {
                items.push(Item::Glyph {
                    glyph: g,
                    x,
                    y,
                    scale: 1.0,
                    owner: None,
                });
            }
            name_x = name_x.min(x - 1.0);
            continue;
        }
        if s1 > s0 {
            let (y0, y1) = (tops[s0], bottom_of(s1));
            let w = brace_w(y1 - y0);
            items.push(Item::Brace {
                x: p.x0 - BRACE_GAP - w,
                y0,
                y1,
            });
            name_x = name_x.min(p.x0 - BRACE_GAP - w - 1.0);
        }
    }
    // r51:conductor — the sections' brackets, violins I and II's outside theirs.
    for g in score.groups.iter() {
        let span = |k: usize| parts.iter().find(|p| staves[p.0].part == k).copied();
        let (Some((s0, _)), Some((_, s1))) = (span(g.first), span(g.last)) else {
            continue;
        };
        // A keyboard's brace (or a tablature's bracket) inside the section stays next to its
        // staves: the section's bracket stands outside it (Gould, *Behind Bars*, "Brackets"),
        // and so does the one of two parts in it.
        let whole = score
            .groups
            .iter()
            .find(|w| !w.sub && w.first <= g.first && w.last >= g.last)
            .unwrap_or(g);
        let inner = parts
            .iter()
            .filter(|p| p.1 > p.0 && (whole.first..=whole.last).contains(&staves[p.0].part))
            .map(|&(a, b)| {
                if staves[a..=b].iter().any(|r| r.tab) {
                    BRACKET_GAP + defaults::BRACKET_THICKNESS
                } else {
                    BRACE_GAP + brace_w(bottom_of(b) - tops[a])
                }
            })
            .fold(0.0, f32::max);
        let x = p.x0 - inner;
        name_x = name_x.min(group_bracket(x, tops[s0], bottom_of(s1), g.sub, &mut items) - 1.0);
    }
    for &(s0, s1) in &parts {
        let lines = &names[staves[s0].part];
        let cy = (tops[s0] + bottom_of(s1)) / 2.0 + opts.text.cap_height(NAME_SIZE) / 2.0;
        for (i, line) in lines.iter().enumerate() {
            items.push(Item::Text {
                text: line.clone(),
                x: name_x,
                y: cy + (i as f32 - (lines.len() - 1) as f32 / 2.0) * NAME_LINE,
                size: NAME_SIZE,
                face: Face::Regular,
                anchor: Anchor::Right,
            });
        }
    }
    if number {
        let n = score.bars[p.first_bar].number;
        let y = drawn[0].sky.top_in(p.x0, p.x0 + 3.0).min(0.0) - 0.8;
        items.push(Item::Text {
            text: n.to_string(),
            x: p.x0,
            y,
            size: BAR_NUMBER_SIZE,
            face: Face::Regular,
            anchor: Anchor::Left,
        });
    }
    let (above, _) = drawn[0].sky.extents();
    let (_, below) = drawn[drawn.len() - 1].sky.extents();
    let mut ticks: Vec<(i64, f32)> = Vec::new();
    for (local, b) in (p.first_bar..=p.last_bar).enumerate() {
        let bar = &score.bars[b];
        let first_x = p.col_x[local]
            .first()
            .copied()
            .unwrap_or(p.bar_x[local] + 1.0);
        ticks.push((bar.start, first_x.min(p.bar_end[local])));
        for (ci, c) in cols[b].columns.iter().enumerate() {
            let t = bar.start + c.t;
            if ticks.last().is_none_or(|l| l.0 < t) {
                ticks.push((t, p.col_x[local][ci]));
            }
        }
        ticks.push((bar.start + bar.len, p.bar_end[local]));
    }
    ticks.dedup_by(|b, a| b.0 == a.0);
    let last = staves.len() - 1;
    Drawn {
        last_top: tops[last],
        last_h: heights[last],
        items,
        above: above + if number { 1.0 } else { 0.0 },
        below,
        first_sky: drawn[0].sky.clone(),
        last_sky: drawn[last].sky.clone(),
        map: SystemMap {
            top: 0.0,
            bottom: bottom_of(last),
            x0: p.x0,
            x1: p.x1,
            first_bar: p.first_bar,
            last_bar: p.last_bar,
            ticks,
            tab_lines: staves
                .iter()
                .map(|r| r.tab.then(|| super::tab::lines(&score.parts[r.part])))
                .collect(), // r45:tab-staff
            staff_tops: tops,
            names_x: name_x,
            items: (0, 0),   // set where the system is placed
            ink: (0.0, 0.0), // and so is this
        },
    }
}

/// r51:conductor — a name in one line or, when it is wider than `most`, two: broken at the
/// space that leaves them most even or, when no break fits, after the words the first line
/// holds; what the second cannot hold ends in an ellipsis.
fn name_lines(name: &str, most: f32, text: &crate::text::TextMeasure) -> Vec<String> {
    let fits = |s: &str| text.width(s, NAME_SIZE, Face::Regular) <= most;
    let name = name.trim();
    if name.is_empty() {
        return Vec::new();
    }
    if fits(name) {
        return vec![name.to_string()];
    }
    let cut = |l: &str| {
        if fits(l) {
            return l.to_string();
        }
        let ends = l.char_indices().map(|(i, _)| i).rev();
        ends.map(|i| format!("{}…", l[..i].trim_end()))
            .find(|s| fits(s))
            .unwrap_or_default()
    };
    let halves: Vec<(&str, &str)> = name
        .match_indices(' ')
        .map(|(i, _)| (name[..i].trim_end(), name[i..].trim_start()))
        .filter(|(a, _)| fits(a))
        .collect();
    let even = |(a, b): &&(&str, &str)| a.chars().count().abs_diff(b.chars().count());
    let both = halves.iter().filter(|(_, b)| fits(b)).min_by_key(even);
    match both.or(halves.last()) {
        Some((a, b)) => vec![a.to_string(), cut(b)],
        None => vec![cut(name)],
    }
}

/// r51:conductor — a keyboard's dynamics belong to both hands, so they stand halfway
/// between its staves (Gould, *Behind Bars*, "Keyboard"), on one level where the notes of
/// both leave room.
fn centre_dynamics(staves: &[StaffRef], tops: &[f32], heights: &[f32], drawn: &mut [StaffDrawn]) {
    for si in 0..staves.len().saturating_sub(1) {
        let (a, b) = (&staves[si], &staves[si + 1]);
        if a.part != b.part || a.tab || b.tab {
            continue;
        }
        let gap = tops[si + 1] - tops[si];
        let middle = (heights[si] + gap) / 2.0;
        let (upper, lower) = drawn.split_at_mut(si + 1);
        let (d, below) = (&mut upper[si], &lower[0].sky);
        let marks = &mut d.items[d.dynamics.clone()];
        // Each may go from where it stands down to the lower staff's ink.
        let room: Vec<(f32, f32)> = marks
            .iter()
            .filter_map(|it| match it {
                Item::Glyph { y, .. } => {
                    let r = it.bounds();
                    let floor = below.top_in(r[0] - 0.3, r[2] + 0.3) + gap - 0.4;
                    Some((*y, (floor - (r[3] - y)).max(*y)))
                }
                _ => None,
            })
            .collect();
        let lo = room.iter().map(|r| r.0).fold(f32::MIN, f32::max);
        let hi = room.iter().map(|r| r.1).fold(f32::MAX, f32::min);
        // The letters' own middle is half their x-height over the baseline.
        let level = middle + 0.55;
        let level = if lo <= hi { level.clamp(lo, hi) } else { level };
        for (it, (top, floor)) in marks.iter_mut().zip(room) {
            if let Item::Glyph { y, .. } = it {
                *y = level.clamp(top, floor);
            }
        }
    }
}

/// r51:conductor — the staves each run of bar lines crosses: a part's, or a whole section's.
fn bar_line_runs(
    score: &Score,
    staves: &[StaffRef],
    parts: &[(usize, usize)],
) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(parts.len());
    for &(s0, s1) in parts {
        let k = staves[s0].part;
        let joined = score
            .groups
            .iter()
            .any(|g| g.bar_lines && k > g.first && k <= g.last);
        match out.last_mut() {
            Some(l) if joined => l.1 = s1,
            _ => out.push((s0, s1)),
        }
    }
    out
}

/// r51:conductor — a section's bracket before the system's line, or the thin one outside
/// it; returns its left edge.
fn group_bracket(x0: f32, y0: f32, y1: f32, sub: bool, items: &mut Vec<Item>) -> f32 {
    let th = defaults::BRACKET_THICKNESS;
    let x = x0 - BRACKET_GAP - th;
    let line = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32| Item::Line {
        x0,
        y0,
        x1,
        y1,
        w,
        owner: None,
    };
    if sub {
        let w = defaults::SUB_BRACKET_THICKNESS;
        let l = x - SUB_GAP - w;
        items.push(line(
            l + w / 2.0,
            y0 - w / 2.0,
            l + w / 2.0,
            y1 + w / 2.0,
            w,
        ));
        for y in [y0, y1] {
            items.push(line(l, y, l + SUB_HOOK, y, w));
        }
        return l;
    }
    items.push(line(x + th / 2.0, y0, x + th / 2.0, y1, th));
    for (glyph, y) in [
        (crate::glyphs::Glyph::BracketTop, y0),
        (crate::glyphs::Glyph::BracketBottom, y1),
    ] {
        items.push(Item::Glyph {
            glyph,
            x,
            y,
            scale: 1.0,
            owner: None,
        });
    }
    x
}

fn shift(it: &Item, dy: f32) -> Item {
    let mut it = it.clone();
    match &mut it {
        Item::Glyph { y, .. } => *y += dy,
        Item::Line { y0, y1, .. } | Item::Beam { y0, y1, .. } => {
            *y0 += dy;
            *y1 += dy;
        }
        Item::Dashed { y0, .. } => *y0 += dy,
        Item::Curve { p, .. } => {
            for q in p.iter_mut() {
                q[1] += dy;
            }
        }
        Item::Text { y, .. } | Item::Fret { y, .. } => *y += dy, // r45:tab-staff
        Item::Brace { y0, y1, .. } => {
            *y0 += dy;
            *y1 += dy;
        }
    }
    it
}

fn place(d: &Drawn, dy: f32, out: &mut Page) {
    let from = out.list.items.len(); // r51:conductor
    for it in &d.items {
        out.list.items.push(shift(it, dy));
    }
    let mut m = d.map.clone();
    m.items = (from, out.list.items.len()); // r51:conductor
    m.ink = out.list.items[from..]
        .iter()
        .map(|i| i.bounds())
        .fold((f32::MAX, f32::MIN), |(a, b), r| (a.min(r[1]), b.max(r[3])));
    m.top += dy;
    m.bottom += dy;
    for t in m.staff_tops.iter_mut() {
        *t += dy;
    }
    out.systems.push(m);
}

pub fn engrave(score: &Score, opts: &LayoutOptions) -> Engraved {
    let staves = staves_of(score);
    if staves.is_empty() || score.bars.is_empty() {
        return Engraved::default();
    }
    let cols = columns::measure(score, &staves, &opts.text); // r45:tab-staff
    let w = widths(score, &staves, &cols);
    // r45:tab-staff — a part on two staves of any kind (a grand staff, a staff and its tab).
    let grand = (1..staves.len()).any(|i| staves[i].part == staves[i - 1].part);
    let brace = if grand { 1.6 } else { 0.0 };
    // r51:conductor — the room the sections' brackets take, and the short names'.
    let brace = score.groups.iter().fold(brace, |b: f32, g| {
        let two =
            |s: &[StaffRef]| s[0].part == s[1].part && (g.first..=g.last).contains(&s[0].part);
        let inner = if staves.windows(2).any(two) { 1.6 } else { 0.0 };
        b.max(
            inner
                + BRACKET_GAP
                + defaults::BRACKET_THICKNESS
                + if g.sub { SUB_GAP + 0.2 } else { 0.0 },
        )
    });
    let (page_w, page_h, margin) = match opts.format {
        Format::Pages(paper) => paper.spaces(),
        Format::Wrap { width } => (width, f32::MAX, 1.0),
        Format::Continuous => (f32::MAX, f32::MAX, 1.0),
    };
    let content_w = page_w - 2.0 * margin;
    let most = NAME_MOST.min(content_w * 0.25).max(6.0);
    let widest = |names: &[Vec<String>]| {
        let w = |l: &String| opts.text.width(l, NAME_SIZE, Face::Regular);
        names.iter().flatten().map(w).fold(0.0, f32::max)
    };
    let write = |of: fn(&crate::model::Part) -> &str| -> Vec<Vec<String>> {
        let lines = |p| name_lines(of(p), most, &opts.text);
        score.parts.iter().map(lines).collect()
    };
    let mut full = write(|p| &p.name);
    let short = write(|p| &p.short);
    let short_w = widest(&short);
    if short_w > 0.0 && widest(&full) > content_w * NAME_SHARE {
        full = short.clone();
    }
    let name_w = widest(&full);
    let later = if short_w > 0.0 {
        short_w + 1.5 + brace
    } else {
        0.0
    };
    let indent = if name_w > 0.0 {
        name_w + 1.5 + brace
    } else {
        brace + 0.5
    };
    let systems: Vec<(usize, usize)> = match opts.format {
        Format::Continuous => vec![(0, score.bars.len())],
        _ => breaks(score, &w, content_w, indent, later),
    };
    // r51:conductor — each staff's slurs, found once (they cross systems).
    let slurs: Vec<Vec<super::slurs::Slur>> = staves
        .iter()
        .map(|r| {
            let part = &score.parts[r.part];
            super::slurs::of(&part.staves[r.staff], &part.techs)
        })
        .collect();
    let last = systems.len() - 1;
    let mut drawn: Vec<Drawn> = Vec::with_capacity(systems.len());
    for (k, &(a, b)) in systems.iter().enumerate() {
        let first = k == 0;
        let x0 = margin + if first { indent } else { later.max(brace) };
        let width = match opts.format {
            Format::Continuous => None,
            _ => {
                let target = content_w - (x0 - margin);
                // The last system is justified only when it is nearly full.
                let natural = w.preamble + (a..b).map(|i| w.ideal[i] + w.extra[i]).sum::<f32>();
                if k == last && natural < JUSTIFY_LAST * target {
                    None
                } else {
                    Some(target)
                }
            }
        };
        let p = plan(score, &cols, &w, a, b, x0, width, first, &staves);
        drawn.push(draw_system(
            score,
            &staves,
            &cols,
            &p,
            opts,
            if first { &full } else { &short },
            !first,
            &slurs,
        ));
    }
    // Stack the systems, onto pages when there are pages.
    let mut pages: Vec<Page> = Vec::new();
    let mut page = Page::default();
    let header_h = if opts.header && matches!(opts.format, Format::Pages(_)) {
        TITLE_SIZE + COMPOSER_SIZE + 4.0
    } else {
        0.0
    };
    // r51:conductor — tall systems need more white between them than between their staves.
    let apart = if short_w > 0.0 { SYSTEM_GAP } else { 0.0 };
    let mut y = margin + header_h;
    let mut prev: Option<(f32, usize)> = None;
    for (k, d) in drawn.iter().enumerate() {
        // r45:tab-staff — from the last staff's top, whatever its height (a five-line
        // staff's: the system's bottom less four, as before).
        let top = match prev {
            None => y + d.above.max(2.5),
            Some((ptop, pk)) => {
                ptop + drawn[pk]
                    .last_sky
                    .distance_to(&d.first_sky, 2.5 + apart)
                    .max(drawn[pk].last_h + 8.0 + apart)
                    + drawn[pk].last_top
            }
        };
        if let Format::Pages(_) = opts.format {
            if prev.is_some() && top + d.map.bottom + d.below > page_h - margin {
                pages.push(std::mem::take(&mut page));
                y = margin;
                let top = y + d.above.max(2.5);
                place(d, top, &mut page);
                prev = Some((top, k));
                continue;
            }
        }
        place(d, top, &mut page);
        prev = Some((top, k));
    }
    pages.push(page);
    // Size, header, page numbers, vertical justification of full pages.
    let n_pages = pages.len();
    for (pi, pg) in pages.iter_mut().enumerate() {
        let bottom = pg.systems.last().map(|s| s.bottom).unwrap_or(0.0)
            + drawn.last().map_or(4.0, |d| d.below)
            + 2.0;
        match opts.format {
            Format::Pages(_) => {
                pg.list.width = page_w;
                pg.list.height = page_h;
                justify_page(pg, page_h - margin, pi + 1 < n_pages);
                if opts.header && pi == 0 {
                    pg.list.items.push(Item::Text {
                        text: score.title.clone(),
                        x: page_w / 2.0,
                        y: margin + TITLE_SIZE * 0.8,
                        size: TITLE_SIZE,
                        face: Face::Bold,
                        anchor: Anchor::Centre,
                    });
                    if !score.composer.is_empty() {
                        pg.list.items.push(Item::Text {
                            text: score.composer.clone(),
                            x: page_w - margin,
                            y: margin + TITLE_SIZE + COMPOSER_SIZE + 0.8,
                            size: COMPOSER_SIZE,
                            face: Face::Regular,
                            anchor: Anchor::Right,
                        });
                    }
                }
                if opts.header && pi > 0 {
                    pg.list.items.push(Item::Text {
                        text: (pi + 1).to_string(),
                        x: page_w / 2.0,
                        y: page_h - margin / 2.0,
                        size: 1.8,
                        face: Face::Regular,
                        anchor: Anchor::Centre,
                    });
                }
            }
            _ => {
                pg.list.width = pg.systems.iter().map(|s| s.x1).fold(0.0, f32::max) + margin;
                pg.list.height = bottom + margin;
            }
        }
    }
    Engraved { pages }
}

/// Spread a full page's systems so its last staff ends at the bottom margin (Gould: a
/// page of music fills its page), when it is more than three quarters full.
fn justify_page(pg: &mut Page, bottom: f32, full: bool) {
    let n = pg.systems.len();
    if n < 2 || !full {
        return;
    }
    let last = pg.systems[n - 1].bottom;
    let first = pg.systems[0].top;
    let spare = bottom - 4.0 - last;
    if spare <= 0.0 || (last - first) / (bottom - first) < 0.75 {
        return;
    }
    let step = spare / (n - 1) as f32;
    // Each system moves down by its index × step: items by the system they belong to.
    let bounds: Vec<(f32, f32)> = pg
        .systems
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let lo = if i == 0 {
                f32::MIN
            } else {
                (pg.systems[i - 1].bottom + s.top) / 2.0
            };
            let hi = if i + 1 == n {
                f32::MAX
            } else {
                (s.bottom + pg.systems[i + 1].top) / 2.0
            };
            (lo, hi)
        })
        .collect();
    for it in pg.list.items.iter_mut() {
        let b = it.bounds();
        let cy = (b[1] + b[3]) / 2.0;
        if let Some(i) = bounds.iter().position(|(lo, hi)| cy >= *lo && cy < *hi) {
            *it = shift(it, i as f32 * step);
        }
    }
    for (i, s) in pg.systems.iter_mut().enumerate() {
        let d = i as f32 * step;
        s.top += d;
        s.bottom += d;
        for t in s.staff_tops.iter_mut() {
            *t += d;
        }
    }
}
