//! The lanes of the arrangement's calm dress (round 48, ADR 0186; ideas A3 and A5): the
//! grid's inks, the phrase that lifts every other four bars — counted from each section's
//! start, through the song's metres — and the pill in the ruler that says where a drag lands
//! and how far it went.

use super::super::{ticks_to_beats, DragMode, TimelineGeometry};
use crate::app::CantusApp;
use crate::kit::color::{ensure_contrast, mix};
use crate::kit::desk_tokens;
use crate::kit::{Brush, Style};
use cantus_core::{Project, Ticks};
use egui::{pos2, Color32, Rect};

/// How near two beats may come and still have their lines, in points.
pub const BEAT_LEAST: f32 = 14.0;
/// A phrase, in bars.
const PHRASE: i64 = 4;
/// The sections a song's phrases are counted from, at most.
const MARKS: usize = 64;

/// What the lanes are painted with.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Inks {
    pub ground: Color32,
    /// The lifted phrase.
    pub lift: Color32,
    pub bar: Color32,
    /// A beat's line; a sixteenth's.
    pub beat: Color32,
    pub six: Color32,
    /// A section's start.
    pub strong: Color32,
    /// The line under a row.
    pub foot: Color32,
    /// Where a drag lands.
    pub snap: Color32,
    pub playhead: Color32,
}

pub fn inks(s: &Style) -> Inks {
    let t = &s.t;
    let d = desk_tokens::of(t);
    let ground = crate::kit::color::opaque(t.ink);
    Inks {
        ground,
        lift: d.arr_phrase,
        bar: t.grid_bar,
        beat: d.arr_beat,
        six: mix(ground, d.arr_beat, 0.55),
        strong: mix(t.grid_bar, t.text_dim, 0.30),
        foot: d.arr_beat,
        snap: ensure_contrast(d.arr_snap, ground, 3.0),
        // r51:desk — the playhead in the accent (board «Regla que guía»; was the words' ink).
        playhead: ensure_contrast(t.highlight, ground, 4.5),
    }
}

/// The bars (counted from 0) where the song's sections start and end, in order: where its
/// phrases are counted from.
pub struct Marks {
    at: [i64; MARKS],
    n: usize,
}

impl Marks {
    pub fn of(p: &Project) -> Marks {
        let mut m = Marks {
            at: [0; MARKS],
            n: 0,
        };
        for sec in &p.sections {
            for t in [sec.start, sec.end()] {
                if m.n < MARKS {
                    m.at[m.n] = crate::views::bars::bbt(p, t).0 - 1;
                    m.n += 1;
                }
            }
        }
        m.at[..m.n].sort_unstable();
        m
    }

    /// Whether bar `n` (counted from 0) is in a lifted phrase: every other one, from the
    /// song's start, a phrase cut short where a section starts or ends.
    pub fn lifted(&self, n: i64) -> bool {
        let (mut from, mut phrases) = (0i64, 0i64);
        for m in self.at[..self.n].iter().copied() {
            if m > n {
                break;
            }
            if m > from {
                phrases += (m - from + PHRASE - 1).div_euclid(PHRASE);
                from = m;
            }
        }
        (phrases + (n - from).div_euclid(PHRASE)).rem_euclid(2) == 1
    }
}

/// The pill of a drag in the ruler: where it lands and how far it went ("Compás 5 · +2").
pub fn drag_pill(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, numbers: Rect, s: &Style) {
    let Some(d) = app.arrangement.drag.as_ref() else {
        return;
    };
    let (from, to) = match d.mode {
        DragMode::Move | DragMode::TrimStart => (d.anchor_start, d.anchor_start + d.delta),
        DragMode::TrimEnd | DragMode::Loop => {
            let end = d.anchor_start + d.anchor_length;
            (end, end + d.delta)
        }
        DragMode::Slip => return,
    };
    if d.delta == Ticks::ZERO {
        return;
    }
    let x = geo.x(ticks_to_beats(to));
    if x < numbers.left() - 1.0 || x > numbers.right() + 1.0 {
        return;
    }
    let words = drag_words(app.project(), from, to);
    let k = s.k;
    let at = pos2(x + 17.0 * k, numbers.center().y - 8.5 * k);
    super::clip::pill(b, at, &words, numbers.expand2(egui::vec2(0.0, 4.0 * k)), s);
}

/// "Bar 5 · +2".
pub fn drag_words(p: &Project, from: Ticks, to: Ticks) -> String {
    let (bar, beat, tick) = crate::views::bars::bbt(p, to);
    let at = if beat == 1 && tick == 0 {
        format!("{bar}")
    } else {
        format!("{bar}.{beat}")
    };
    let d = crate::views::bars::bar_position(p, to) - crate::views::bars::bar_position(p, from);
    let sign = if d < 0.0 { "\u{2212}" } else { "+" };
    let by = crate::ripple_ui::decimal_words(d.abs());
    crate::i18n::tf(
        "arrange_look.drag",
        &[("at", &at), ("by", &format!("{sign}{by}"))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::arrange::{Section, SectionId};

    fn with(sections: &[(i64, i64)]) -> Project {
        let mut p = Project::new("");
        let bar = p.time_signature.ticks_per_bar();
        for (i, (from, len)) in sections.iter().enumerate() {
            p.sections.push(Section {
                id: SectionId(900 + i as u64),
                start: Ticks(bar.0 * from),
                length: Ticks(bar.0 * len),
                name: String::new(),
                color: None,
            });
        }
        p
    }

    fn lifted(p: &Project, bars: i64) -> String {
        let m = Marks::of(p);
        (0..bars)
            .map(|n| if m.lifted(n) { '#' } else { '.' })
            .collect()
    }

    /// Every other four bars; counted again from a section's start, and from its end; and
    /// through a metre that changes, in its bars.
    #[test]
    fn the_phrase_follows_the_bars_and_the_sections() {
        assert_eq!(lifted(&with(&[]), 16), "....####....####");
        // An intro of two bars, a verse of eight.
        assert_eq!(lifted(&with(&[(0, 2), (2, 8)]), 14), "..####....####");
        // A section of six bars: a phrase, and one cut short where it ends.
        assert_eq!(lifted(&with(&[(0, 6)]), 14), "....##....####");
        let mut p = with(&[]);
        p.time_signature.numerator = 3;
        assert_eq!(lifted(&p, 8), "....####");
    }

    #[test]
    fn a_drag_says_its_bar_and_how_far_it_went() {
        crate::i18n::set_thread_locale(crate::i18n::Locale::En);
        let p = with(&[]);
        let bar = p.time_signature.ticks_per_bar();
        let at = |n: f64| Ticks((bar.0 as f64 * n) as i64);
        assert_eq!(drag_words(&p, at(2.0), at(4.0)), "Bar 5 \u{b7} +2");
        assert_eq!(
            drag_words(&p, at(4.0), at(3.25)),
            "Bar 4.2 \u{b7} \u{2212}0.75"
        );
    }
}
