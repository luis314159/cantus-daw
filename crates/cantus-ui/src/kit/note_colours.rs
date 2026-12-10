//! How the drum grid colours its notes (round 48, ADR 0185): the owner's four colourings,
//! **Jewel** the default, as forty-two colours **derived from the theme** — no theme names
//! one. The formulas are the design's (`docs/round48/design/drum-grid/note.md`); in Slate
//! Lapis Calm, Night and Paper they land on its approved values (±2 a channel, the test
//! below), and in every other theme a note's edge keeps 3:1 on the grid and a letter on a
//! note 4.5:1.
//!
//! A family (cymbals, toms, hi-hat, snare, kick, the rest) is one of the theme's six
//! function hues, drawn up to [`PULL`] degrees toward its jewel (topaz, amethyst, teal,
//! ruby, sapphire, emerald): a theme of other hues keeps them, and a grey theme stays grey.
//!
//! Everything is worked out once per theme and kept ([`NoteSet::current`]): a velocity's
//! colour is a table lookup, nothing is mixed per frame.

use super::color::{contrast, ensure_contrast, ensure_contrast_all, luminance, mix, opaque, over};
use super::color::{with_alpha, Hsl, EXTREMES};
use super::tokens::{Function, Tokens};
use egui::Color32;
use std::rc::Rc;

/// The four colourings (Settings ▸ Appearance ▸ *Note colours*), in the tiles' order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum NoteColours {
    /// Every note the accent: its height and its brightness both say its velocity.
    Accent,
    /// Every note a cool slate, the chosen row's in the accent.
    Neutral,
    /// Each family its jewel colour under a bright edge.
    #[default]
    Jewel,
    /// Solid notes, grey when soft, their family's colour when loud.
    Velocity,
}

impl NoteColours {
    pub const ALL: [NoteColours; 4] = [
        NoteColours::Accent,
        NoteColours::Neutral,
        NoteColours::Jewel,
        NoteColours::Velocity,
    ];
    /// The default's place in [`ALL`](Self::ALL): what the settings hold until chosen.
    pub const DEFAULT: u8 = 2;

    /// The colouring the settings' number names; one no release wrote is the default.
    pub fn of(v: u8) -> NoteColours {
        Self::ALL.get(usize::from(v)).copied().unwrap_or_default()
    }

    pub fn index(self) -> u8 {
        Self::ALL.iter().position(|c| *c == self).unwrap_or(0) as u8
    }

    /// Its name's key in the interface's words.
    pub fn name_key(self) -> &'static str {
        match self {
            NoteColours::Accent => "drum_look.notes.accent",
            NoteColours::Neutral => "drum_look.notes.neutral",
            NoteColours::Jewel => "drum_look.notes.jewel",
            NoteColours::Velocity => "drum_look.notes.velocity",
        }
    }
}

/// A family's jewel: its body (the part of a note over its velocity), the velocity's fill,
/// the edge along its top (and the row's mark, the lanes' caps) and the chosen row's ring.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct Jewel {
    pub body: Color32,
    pub fill: Color32,
    pub edge: Color32,
    pub ring: Color32,
}

/// The forty-two colours, by the design's names (`color.notes.*`). The six families are in
/// [`Function::ALL`]'s order.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct NoteTokens {
    pub accent_soft: Color32,
    pub accent_loud: Color32,
    pub accent_edge: Color32,
    pub accent_ink: Color32,
    pub neutral_fill: Color32,
    pub neutral_selected: Color32,
    pub neutral_ink: Color32,
    pub neutral_ink_selected: Color32,
    pub jewel: [Jewel; 6],
    pub jewel_ink: Color32,
    pub velocity_soft: Color32,
    pub velocity_loud: [Color32; 6],
    pub velocity_ink_dark: Color32,
    pub velocity_ink_light: Color32,
}

/// How far (degrees) a theme's family hue is drawn toward its jewel's.
pub const PULL: f32 = 12.0;
/// The least contrast of a note's edge on the grid, and of a letter on a note.
pub const MARK: f32 = 3.0;
pub const LETTER: f32 = 4.5;
/// Below this velocity a note is a ghost: drawn as an outline.
pub const GHOST: u8 = 50;
/// How much of the selection lies over the chosen row when the theme's tint is clear.
const BAND: f32 = 0.16;

/// A family's place in [`Function::ALL`].
pub fn family_index(f: Function) -> usize {
    Function::ALL.iter().position(|x| *x == f).unwrap_or(0)
}

/// A family's jewel hue (degrees): `deep`, the jewels' own topaz, which leans to orange (at
/// a jewel's depth a true amber reads as bronze).
fn jewel_hue(f: Function, deep: bool) -> f32 {
    match f {
        Function::Dynamics if deep => 34.0,
        Function::Dynamics => 40.0,
        Function::Mod => 262.0,
        Function::Tone => 176.0,
        Function::Space => 332.0,
        Function::Source => 214.0,
        Function::Output => 100.0,
    }
}

/// `h` (degrees) drawn toward `to` by at most [`PULL`], the short way round.
fn toward(h: f32, to: f32) -> f32 {
    let d = (to - h + 540.0).rem_euclid(360.0) - 180.0;
    h + d.clamp(-PULL, PULL)
}

/// The colour of this hue and saturation whose WCAG luminance is `y`.
fn at_lum(h: f32, s: f32, y: f32) -> Color32 {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let l = 0.5 * (lo + hi);
        if luminance(Hsl { h, s, l }.rgb()) < y {
            lo = l;
        } else {
            hi = l;
        }
    }
    let l = 0.5 * (lo + hi);
    Hsl { h, s, l }.rgb()
}

/// What lies over the chosen row: the theme's selection tint, or a share of its selection
/// where the theme keeps the tint clear.
pub fn band(t: &Tokens) -> Color32 {
    if t.selection_tint.a() == 0 {
        with_alpha(t.selection, BAND)
    } else {
        t.selection_tint
    }
}

/// Every ground a note may stand on: the grid's two shades, bare and under the chosen row's
/// band.
pub fn grounds(t: &Tokens) -> [Color32; 4] {
    let tint = band(t);
    [
        t.row_white,
        t.row_black,
        over(tint, t.row_white),
        over(tint, t.row_black),
    ]
}

impl NoteTokens {
    pub fn of(t: &Tokens) -> NoteTokens {
        let dark = t.dark;
        let pick = |d: f32, l: f32| if dark { d } else { l };
        let ground = grounds(t);
        let plain = [t.row_white, t.row_black];
        let mark = |c: Color32| ensure_contrast_all(c, &ground, MARK);
        let solid = |c: Color32| ensure_contrast_all(c, &plain, MARK);
        let accent = opaque(t.highlight);
        let a = Hsl::of(accent);
        // A quieter accent (or none: a grey theme) takes the colour out in proportion.
        let vivid = (a.s / pick(0.870, 0.647)).min(1.0);
        // The neutral's hue: the text's, drawn half way to the accent's.
        let tx = Hsl::of(opaque(t.text));
        let base = if tx.s < 0.02 { a.h } else { tx.h };
        let cool = base + ((a.h - base + 540.0).rem_euclid(360.0) - 180.0) * 0.55;
        let ink_dark = Hsl {
            h: a.h,
            s: 0.321 * vivid,
            l: 0.104,
        }
        .rgb();
        let white = EXTREMES[1];
        let best = |fill: Color32| {
            if contrast(ink_dark, fill) >= contrast(white, fill) {
                ink_dark
            } else {
                white
            }
        };
        let neutral_fill = mark(at_lum(
            cool,
            pick(0.186, 0.149) * vivid,
            pick(0.4466, 0.1179),
        ));
        let selected = mark(accent);
        let mut out = NoteTokens {
            accent_soft: at_lum(a.h, pick(0.526, 0.579) * vivid, pick(0.0750, 0.5384)),
            accent_loud: at_lum(a.h, pick(0.90, 0.705) * vivid, pick(0.6713, 0.0382)),
            accent_edge: selected,
            accent_ink: if dark { ink_dark } else { white },
            neutral_fill,
            neutral_selected: selected,
            neutral_ink: best(neutral_fill),
            neutral_ink_selected: best(selected),
            jewel_ink: white,
            velocity_soft: at_lum(cool, pick(0.127, 0.141) * vivid, pick(0.1919, 0.3632)),
            velocity_ink_dark: ink_dark,
            velocity_ink_light: white,
            ..Default::default()
        };
        for (i, f) in Function::ALL.into_iter().enumerate() {
            let own = opaque(t.hue(f));
            let c = Hsl::of(own);
            // A grey hue stays grey.
            let sat = (c.s / 0.30).min(1.0);
            let h = toward(c.h, jewel_hue(f, true));
            let amber = f == Function::Dynamics;
            let fill = at_lum(
                h,
                if amber { 0.95 } else { pick(0.78, 0.80) } * sat,
                pick(0.165, 0.105),
            );
            let body = at_lum(h, pick(0.55, 0.60) * sat, pick(0.028, 0.70));
            out.jewel[i] = if dark {
                let edge = mark(own);
                Jewel {
                    body,
                    fill,
                    edge,
                    ring: edge,
                }
            } else {
                let fill = mark(fill);
                Jewel {
                    body,
                    fill,
                    edge: mark(at_lum(h, 0.75 * sat, 0.035)),
                    ring: fill,
                }
            };
            out.velocity_loud[i] = solid(at_lum(
                toward(c.h, jewel_hue(f, false)),
                pick(0.72, 0.70) * sat,
                pick(0.30, 0.13),
            ));
        }
        out
    }
}

/// How one note is drawn ([`NoteSet::note`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NoteStyle {
    /// Behind the velocity's fill (all the note, when `solid`).
    pub well: Color32,
    /// The velocity's fill, from the note's foot up.
    pub fill: Color32,
    /// The 1-pt outline, and a grace note's stroke.
    pub stroke: Color32,
    /// The 2-pt edge along the top (Jewel).
    pub edge: Option<Color32>,
    /// The fill takes the whole note and its velocity is a meter at the foot (Velocity).
    pub solid: bool,
    /// Letters and ticks on the fill, and on the well over it.
    pub ink: Color32,
    pub well_ink: Color32,
}

/// Four tables of inks and fills by velocity are kept: the accent's and the families'.
type Ramp = [Color32; 128];

/// A theme's note colours, with every velocity's worked out.
pub struct NoteSet {
    pub t: NoteTokens,
    well: Color32,
    text: Color32,
    accent: Ramp,
    accent_ink: Ramp,
    velocity: [Ramp; 6],
    velocity_ink: [Ramp; 6],
    /// The outline of a jewel note off the chosen row: its fill where that reads on the
    /// grid, else its edge.
    jewel_stroke: [Color32; 6],
    /// Letters over a jewel's body, and over the plain well.
    jewel_well_ink: [Color32; 6],
    /// Letters on a jewel's fill, and on the neutral's two.
    jewel_ink: [Color32; 6],
    neutral_ink: [Color32; 2],
    well_ink: [Color32; 3],
}

/// `ink` on `fill`, or — where a mid tone keeps it under [`LETTER`] — the extreme that reads.
fn letters(ink: [Color32; 2], fill: Color32) -> Color32 {
    let better = |a: Color32, b: Color32| {
        if contrast(a, fill) >= contrast(b, fill) {
            a
        } else {
            b
        }
    };
    let c = better(ink[0], ink[1]);
    if contrast(c, fill) >= LETTER {
        c
    } else {
        better(EXTREMES[0], EXTREMES[1])
    }
}

impl NoteSet {
    pub fn of(t: &Tokens) -> NoteSet {
        let n = NoteTokens::of(t);
        let plain = [t.row_white, t.row_black];
        let inks = [n.velocity_ink_dark, n.velocity_ink_light];
        let ramp = |a: Color32, b: Color32| -> Ramp {
            std::array::from_fn(|v| mix(a, b, v as f32 / 127.0))
        };
        let accent = ramp(n.accent_soft, n.accent_loud);
        // A soft grey reads on the grid from the softest note drawn solid up (under it a
        // note is a ghost, an outline): on a paper the approved grey itself is at 2.3:1.
        let velocity: [Ramp; 6] = std::array::from_fn(|f| {
            let mut r = ramp(n.velocity_soft, n.velocity_loud[f]);
            for c in &mut r[usize::from(GHOST)..] {
                *c = ensure_contrast_all(*c, &plain, MARK);
            }
            r
        });
        let accent_inks = [n.accent_ink, inks[usize::from(t.dark)]];
        NoteSet {
            t: n,
            well: t.row_black,
            text: t.text,
            accent_ink: accent.map(|c| letters(accent_inks, c)),
            accent,
            velocity_ink: velocity.map(|r| r.map(|c| letters(inks, c))),
            velocity,
            jewel_stroke: n.jewel.map(|j| {
                if plain.iter().all(|g| contrast(j.fill, *g) >= MARK) {
                    j.fill
                } else {
                    j.edge
                }
            }),
            jewel_ink: n.jewel.map(|j| letters([n.jewel_ink, EXTREMES[0]], j.fill)),
            neutral_ink: [
                letters([n.neutral_ink, EXTREMES[0]], n.neutral_fill),
                letters([n.neutral_ink_selected, EXTREMES[0]], n.neutral_selected),
            ],
            jewel_well_ink: n.jewel.map(|j| ensure_contrast(j.edge, j.body, LETTER)),
            well_ink: [n.accent_edge, n.neutral_fill, n.neutral_selected]
                .map(|c| ensure_contrast(c, t.row_black, LETTER)),
        }
    }

    /// The theme's set, worked out the first time the theme is seen on this thread.
    pub fn current(t: &Tokens) -> Rc<NoteSet> {
        /// What the set is worked out from.
        type Key = (bool, [Color32; 12]);
        thread_local! {
            static SEEN: std::cell::RefCell<Vec<(Key, Rc<NoteSet>)>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        let h = Function::ALL.map(|f| t.hue(f));
        let key: Key = (
            t.dark,
            [
                h[0],
                h[1],
                h[2],
                h[3],
                h[4],
                h[5],
                t.highlight,
                t.selection,
                t.selection_tint,
                t.text,
                t.row_white,
                t.row_black,
            ],
        );
        SEEN.with(|v| {
            let mut v = v.borrow_mut();
            if let Some((_, set)) = v.iter().find(|(k, _)| *k == key) {
                return set.clone();
            }
            let set = Rc::new(NoteSet::of(t));
            if v.len() >= 8 {
                v.clear();
            }
            v.push((key, set.clone()));
            set
        })
    }

    /// How a note of family `f` at velocity `v` is drawn; `chosen`: on the chosen row.
    pub fn note(&self, c: NoteColours, f: Function, v: u8, chosen: bool) -> NoteStyle {
        let v = usize::from(v.min(127));
        let i = family_index(f);
        match c {
            NoteColours::Accent => NoteStyle {
                well: self.well,
                fill: self.accent[v],
                stroke: self.t.accent_edge,
                edge: None,
                solid: false,
                ink: self.accent_ink[v],
                well_ink: self.well_ink[0],
            },
            NoteColours::Neutral => {
                let (fill, ink, well_ink) = if chosen {
                    (
                        self.t.neutral_selected,
                        self.neutral_ink[1],
                        self.well_ink[2],
                    )
                } else {
                    (self.t.neutral_fill, self.neutral_ink[0], self.well_ink[1])
                };
                NoteStyle {
                    well: self.well,
                    fill,
                    stroke: fill,
                    edge: None,
                    solid: false,
                    ink,
                    well_ink,
                }
            }
            NoteColours::Jewel => {
                let j = &self.t.jewel[i];
                NoteStyle {
                    well: j.body,
                    fill: j.fill,
                    stroke: if chosen { j.ring } else { self.jewel_stroke[i] },
                    edge: Some(j.edge),
                    solid: false,
                    ink: self.jewel_ink[i],
                    well_ink: self.jewel_well_ink[i],
                }
            }
            NoteColours::Velocity => {
                let fill = self.velocity[i][v];
                let ink = self.velocity_ink[i][v];
                NoteStyle {
                    well: fill,
                    fill,
                    stroke: if chosen { self.text } else { fill },
                    edge: None,
                    solid: true,
                    ink,
                    well_ink: ink,
                }
            }
        }
    }

    /// The outline of a ghost note (its velocity's is the same at every velocity).
    pub fn ghost(&self, c: NoteColours, f: Function, chosen: bool) -> Color32 {
        match c {
            NoteColours::Velocity => self.velocity[family_index(f)][127],
            c => self.note(c, f, 127, chosen).stroke,
        }
    }

    /// A row's mark in its header: its family's bright edge, whatever the colouring.
    pub fn row_mark(&self, f: Function) -> Color32 {
        self.t.jewel[family_index(f)].edge
    }

    /// A lane's stems and its caps, curve and points, for a row of family `f`.
    pub fn lane(&self, c: NoteColours, f: Function) -> (Color32, Color32) {
        let i = family_index(f);
        match c {
            NoteColours::Accent | NoteColours::Neutral => (self.t.accent_edge, self.t.accent_edge),
            NoteColours::Jewel => (self.t.jewel[i].fill, self.t.jewel[i].edge),
            NoteColours::Velocity => (self.t.velocity_loud[i], self.t.velocity_loud[i]),
        }
    }
}

#[cfg(test)]
#[path = "note_colours_tests.rs"]
mod tests;
