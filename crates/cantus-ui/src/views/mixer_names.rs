//! r51:theme — the names a strip says of its inserts, whole or not at all.
//!
//! A strip on a docked desk is as wide as the song leaves it room for ([`super::width`]), so
//! every line of names is fitted over **measured widths**, by one law:
//!
//! - the first name is never cut: a kind too long for the line gives its place to the unit's
//!   own name («Compresor de bus», *Vinculum*), then to a short word («Ref»);
//! - what follows it goes whole, the last first, when it does not fit;
//! - the whole line is in the tip ([`full`]).
//!
//! A plug-in's name is its maker's: one too long even alone ends in the ellipsis.

use super::desk::Insert;
use cantus_core::Project;

/// Between two names on a strip.
pub const SEP: &str = " \u{b7} ";

/// The room a listed insert's name has in a column `w` wide, and what its key takes of it
/// (a docked Large's column runs to the strip's edge).
pub fn listed(w: f32, beside: bool) -> (f32, f32) {
    if beside {
        (w - 13.0, 12.0)
    } else {
        (w - 16.0, 14.0)
    }
}

/// The room the folded line has on a strip `w` wide.
pub fn folded(w: f32) -> f32 {
    w - 8.0
}

impl Insert {
    /// What it may be called on a strip, the first that fits: its kind, its unit, the kind's
    /// short word; the unit first where the strip has the room to go by units.
    pub fn forms(&self, by_unit: bool) -> [&str; 3] {
        if by_unit {
            [&self.unit, &self.kind, &self.short]
        } else {
            [&self.kind, &self.unit, &self.short]
        }
    }
}

/// The first of `forms` that is whole in `room`.
pub fn whole<'a>(forms: &[&'a str], room: f32, width: impl Fn(&str) -> f32) -> Option<&'a str> {
    forms
        .iter()
        .copied()
        .find(|f| !f.is_empty() && width(f) <= room)
}

/// A name with things after it, each `extras` wide: the name to say and how many of them stay.
/// They go whole, the last first, until the name is whole. A name too long even alone is the
/// first of `forms`, and keeps them all (it is cut in any case).
pub fn row<'a>(
    forms: &[&'a str],
    room: f32,
    extras: &[f32],
    width: impl Fn(&str) -> f32,
) -> (&'a str, usize) {
    (0..=extras.len())
        .rev()
        .find_map(|n| {
            let left = room - extras[..n].iter().sum::<f32>();
            whole(forms, left, &width).map(|w| (w, n))
        })
        .unwrap_or((forms[0], extras.len()))
}

/// The names of the inserts that play on one line `room` wide, into `out`.
pub fn line(inserts: &[Insert], room: f32, out: &mut String, width: impl Fn(&str) -> f32) {
    out.clear();
    let mut playing = inserts.iter().filter(|i| i.on);
    let Some(first) = playing.next() else {
        return;
    };
    out.push_str(row(&first.forms(false), room, &[], &width).0);
    for next in playing {
        let end = out.len();
        out.push_str(SEP);
        out.push_str(&next.kind);
        if width(out) > room {
            out.truncate(end);
            return;
        }
    }
}

/// Where a head's name starts, and whether the return's mark (`mark` wide) stays
/// at its end: a name `name` wide starts at `set`, or at `close` against its number where it
/// needs it, and the mark goes before the name is cut.
pub fn head_room(set: f32, close: f32, end: f32, mark: Option<f32>, name: f32) -> (f32, bool) {
    let mark_w = mark.unwrap_or(0.0);
    let marked = mark.is_some();
    [(set, mark_w), (close, mark_w), (set, 0.0)]
        .into_iter()
        .find(|(left, m)| left + name <= end - m)
        .map_or((close, false), |(left, m)| (left, marked && m > 0.0))
}

/// The whole chain in words, for the tip: every insert by its kind, a keyed one with the
/// strip it listens to.
pub fn full(p: &Project, inserts: &[Insert]) -> String {
    let words: Vec<String> = inserts
        .iter()
        .map(|i| {
            let from = i
                .key_src
                .and_then(|k| p.strips.get(k))
                .map(|s| crate::routing_actions::strip_name(p, s.id))
                .filter(|n| !n.is_empty());
            match from {
                Some(n) => format!(
                    "{} {}",
                    i.kind,
                    crate::i18n::tf("mixer.look.key_from", &[("name", &n)])
                ),
                None => i.kind.clone(),
            }
        })
        .collect();
    words.join(SEP)
}

#[cfg(test)]
#[path = "mixer_names_tests.rs"]
mod tests;
