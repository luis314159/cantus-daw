//! The desk's tokens (round 48, ADR 0184): every colour the approved desk — the mixer, the
//! channel rack, the arrangement's headers and clips — paints with beyond the theme's own,
//! **derived from the theme by formula**, never written per theme. The owner approved the
//! values in three looks (Slate Lapis Calm, Intense and Paper: `tests/data/desk_approved.txt`, the
//! 215 of `docs/round48/design/desk-tokens.md`); the formulas are those of
//! `docs/round48/design/scripts/desk_tokens.py` and `amber_rule.py`, so every other theme,
//! shipped or a user's, gets its own by the same rules. `tests/desk_tokens.rs` holds both:
//! the approved values, and 4.5:1 for words and 3:1 for marks in every preset.
//!
//! - [`of`] gives a theme's [`Desk`], kept per theme: nothing is mixed per frame.
//! - [`Desk::track`] gives a track colour's [`Track`] (a family's, or any colour a user
//!   gave a track), kept per colour.
//! - [`Desk::face`] and [`Desk::key`] are what a strip, a header and a rack key wear at the
//!   user's *Track colour* ([`track_colour`]): the one place that choice is read.

use super::color::{contrast, mix, opaque, Hsl, EXTREMES};
use super::oklab::{fit, oklch};
use super::Tokens;
use egui::Color32;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const BLACK: Color32 = EXTREMES[0];
const WHITE: Color32 = EXTREMES[1];

/// A struct of colours whose fields have the design's token names.
macro_rules! colours {
    ($(#[$sd:meta])* $name:ident { $($(#[$d:meta])* $f:ident $key:literal,)* }) => {
        $(#[$sd])*
        #[derive(Copy, Clone, Debug, PartialEq)]
        pub struct $name { $($(#[$d])* pub $f: Color32,)* }

        impl $name {
            /// Every token's name and colour, in order.
            pub fn each(&self) -> impl Iterator<Item = (&'static str, Color32)> {
                [$(($key, self.$f),)*].into_iter()
            }

            /// The colour of the token named `key`.
            pub fn get(&self, key: &str) -> Option<Color32> {
                match key { $($key => Some(self.$f),)* _ => None }
            }
        }
    };
}

colours! {
    /// The tokens that belong to no track colour. Names as the design's, less `desk.`.
    Plain {
        // The calm knob.
        /// The rounded plate a strip's knob sits on.
        plate "plate",
        /// The socket line round the knob: its value's track.
        socket "socket",
        socket_disabled "socket_disabled",
        /// The socket's lower lip, in the light.
        socket_lip "socket_lip",
        /// The whole track, under the hand.
        track_hover "track_hover",
        knob_top "knob.top",
        knob_foot "knob.foot",
        knob_body "knob.body",
        knob_top_hover "knob.top_hover",
        knob_foot_hover "knob.foot_hover",
        knob_body_disabled "knob.body_disabled",
        knob_edge "knob.edge",
        knob_edge_disabled "knob.edge_disabled",
        knob_shadow "knob.shadow",
        pointer_rest "pointer.rest",
        pointer_disabled "pointer.disabled",
        pointer_auto "pointer.auto",
        /// The pointer under the hand (the theme's text, 3:1 on the body).
        pointer_hot "pointer.hot",
        /// The lit value, 3:1 on the plate.
        arc "arc",
        arc_auto "arc_auto",
        /// A modulator's swing and dot, 3:1 on the plate, a strip and the panel.
        modulated "modulated",
        // The plain mini knob, on the rack's panel and on a strip.
        mini_panel_top "mini.panel.top",
        mini_panel_foot "mini.panel.foot",
        mini_panel_body "mini.panel.body",
        mini_panel_arc_hover "mini.panel.arc_hover",
        mini_panel_disabled "mini.panel.disabled",
        mini_panel_pointer "mini.panel.pointer",
        mini_strip_top "mini.strip.top",
        mini_strip_foot "mini.strip.foot",
        mini_strip_body "mini.strip.body",
        mini_strip_arc_hover "mini.strip.arc_hover",
        mini_strip_disabled "mini.strip.disabled",
        mini_strip_pointer "mini.strip.pointer",
        mini_edge "mini.edge",
        /// The lit value of a mini knob: the accent at 3:1 on the panel and on a strip.
        mini_arc "mini.arc",
        mini_arc_auto "mini.arc_auto",
        // Strips and headers.
        /// A hovered header at «Track colour» 0 %.
        strip_hover "strip.hover",
        /// The secondary ink on the families' 18 % bodies, on selected ones, on 26 % ones
        /// (a track's own colour has its own: [`Track`]).
        ink_t18 "strip.ink_t18",
        ink_sel "strip.ink_sel",
        ink_t26 "strip.ink_t26",
        /// The 3-pt level bar in an arrangement header.
        meter_header "meter.header",
        badge_solo "badge.solo",
        badge_auto "badge.auto",
        /// The lit M.
        badge_mute "badge.mute",
        /// The letter on a lit badge.
        badge_ink "badge.ink",
        led_modulation "led.modulation",
        /// The fader's groove and the 1-px joint between two strips.
        groove "groove",
        joint "joint",
        /// The master's band: the clock's gold (a theme without one: its amber), its ink.
        master_band "master.band",
        master_ink "master.ink",
        // The rack.
        rack_number "rack.number",
        rack_number_ink "rack.number_ink",
        rack_tree "rack.tree",
        step_lit "rack.step.lit",
        step_edge "rack.step.edge",
        playing "rack.playing",
        lane "rack.lane",
        lane_base "rack.lane_base",
        lane_low "rack.lane_low",
        hit_base "rack.hit_base",
        // r48:rack — the chosen row's ground (the panel, lifted), a bar's line, a silent
        // note or hit on a row; a lane's full bar, its words and its values.
        rack_selected "rack.row.selected",
        rack_bar "rack.bar_line",
        rack_divider "rack.divider",
        note_muted "rack.note_muted",
        lane_full "rack.lane_full",
        lane_ink "rack.lane_ink",
        lane_text "rack.lane_text",
        key_plain_top "rack.key.plain.top",
        key_plain_foot "rack.key.plain.foot",
        key_plain_sub "rack.key.plain.sub",
        key_plain_ink "rack.key.plain.ink",
        // The arrangement's clips and grid.
        clip_muted_body "clip.muted.body",
        clip_muted_name "clip.muted.name",
        clip_muted_ink "clip.muted.ink",
        clip_muted_note "clip.muted.note",
        clip_auto_body "clip.auto.body",
        clip_auto_fill "clip.auto.fill",
        clip_auto_fill2 "clip.auto.fill2",
        clip_auto_line "clip.auto.line",
        clip_auto_ink "clip.auto.ink",
        arr_beat "arr.beat",
        arr_phrase "arr.phrase",
        arr_ghost "arr.ghost",
        arr_snap "arr.snap",
    }
}

colours! {
    /// The tokens of one track colour. Names as the design's, less `desk.` and the family
    /// (`desk.strip.tone.t10` is `strip.t10` of the tone family's colour).
    Track {
        /// A strip's or a header's body: at rest at «Track colour» 10 %.
        t10 "strip.t10",
        /// Hovered at 10 %; at rest at 18 %.
        t18 "strip.t18",
        /// Hovered at 18 %.
        t26 "strip.t26",
        t10_sel "strip.t10_sel",
        t18_sel "strip.t18_sel",
        /// The secondary ink on each of those (4.5:1).
        ink_t10 "strip.ink_t10",
        ink_t18 "strip.ink_t18",
        ink_t26 "strip.ink_t26",
        ink_t10_sel "strip.ink_t10_sel",
        ink_t18_sel "strip.ink_t18_sel",
        /// A rack row's raised key: its face, its foot, its words.
        key_top "rack.key.top",
        key_foot "rack.key.foot",
        key_ink "rack.key.ink",
        key_top18 "rack.key.top18",
        key_foot18 "rack.key.foot18",
        key_ink18 "rack.key.ink18",
        /// A selected row's key.
        key_lit "rack.key.lit",
        key_lit_ink "rack.key.lit_ink",
        key_lit18 "rack.key.lit18",
        key_lit18_ink "rack.key.lit18_ink",
        /// A kit's pad's key.
        key_sub "rack.key.sub",
        key_sub_ink "rack.key.sub_ink",
        key_sub18 "rack.key.sub18",
        key_sub18_ink "rack.key.sub18_ink",
        /// The off steps of the even beats.
        beat "rack.beat",
        band "rack.band",
        /// r48:rack — a note or a hit on a row (3:1 on every ground a row has), the line a
        /// kit's hits stand on.
        note_row "rack.note",
        rack_base "rack.base",
        /// r48:rack — a lit step in its channel's colour, its top edge; a silent one.
        step_lit "rack.step_channel.lit",
        step_edge "rack.step_channel.edge",
        step_muted "rack.step_channel.muted",
        clip_body "clip.body",
        clip_name "clip.name",
        clip_ink "clip.ink",
        clip_note "clip.note",
        clip_seam "clip.seam",
        /// A kit's lanes keep one hue and step its lightness.
        clip_body_up "clip.body_up",
        clip_body_down "clip.body_down",
        clip_muted_body "clip.muted_body",
        clip_muted_name "clip.muted_name",
        clip_muted_ink "clip.muted_ink",
        clip_muted_note "clip.muted_note",
    }
}

/// The families, as the design names them, in the order of [`In::hues`].
const FAMILIES: [&str; 6] = [
    "dynamics",
    "modulation",
    "tone",
    "space",
    "source",
    "output",
];
/// The cool ones: what an amber body is as light and as strong as.
const COOL: [usize; 4] = [1, 2, 3, 4];

/// The theme's colours the desk's tokens are made from: what [`of`] is kept by.
#[derive(Copy, Clone, PartialEq)]
struct In {
    dark: bool,
    strip: Color32,
    strip_selected: Color32,
    /// r51:theme — clear where the theme leaves the chosen strip to *Track colour*.
    strip_chosen: Color32,
    panel: Color32,
    well: Color32,
    inner: Color32,
    light: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    auto: Color32,
    modulated: Color32,
    disabled: Color32,
    placeholder: Color32,
    readout: Color32,
    amber: Color32,
    lane: Color32,
    odd: Color32,
    lit: Color32,
    even_lit: Color32,
    beat: Color32,
    edge: Color32,
    tint: Color32,
    primary_ink: Color32,
    meter: Color32,
    led: Color32,
    hues: [Color32; 6],
}

impl In {
    fn of(t: &Tokens) -> In {
        In {
            dark: t.dark,
            strip: opaque(t.strip),
            strip_selected: opaque(t.strip_selected),
            strip_chosen: t.strip_chosen,
            panel: opaque(t.panel),
            well: opaque(t.well),
            inner: opaque(t.inner_shadow),
            light: opaque(t.light),
            text: opaque(t.text),
            dim: opaque(t.text_dim),
            accent: opaque(t.highlight),
            auto: opaque(t.auto),
            modulated: opaque(t.modulated),
            disabled: opaque(t.disabled),
            placeholder: opaque(t.placeholder),
            readout: t.readout,
            amber: opaque(t.meter_high),
            lane: opaque(t.ink),
            odd: opaque(t.step_odd),
            lit: opaque(t.step_odd_lit),
            even_lit: opaque(t.step_even_lit),
            beat: opaque(t.grid_strong),
            edge: opaque(t.edge),
            tint: t.selection_tint,
            primary_ink: opaque(t.primary_ink),
            meter: opaque(t.meter_low),
            led: opaque(t.led),
            hues: [
                opaque(t.hue_dynamics),
                opaque(t.hue_mod),
                opaque(t.hue_tone),
                opaque(t.hue_space),
                opaque(t.hue_source),
                opaque(t.hue_output),
            ],
        }
    }

    /// Where an ink goes to read better: the light on a dark theme, the text on a light one.
    fn up(&self) -> Color32 {
        if self.dark {
            self.light
        } else {
            self.text
        }
    }

    /// The same, all the way: white or black.
    /// r48:rack — an unlit step as the chosen row shows it: as much lighter (darker, on a
    /// light theme) as leaves a step lit in `lit` 3:1 on it.
    fn on_chosen(&self, off: Color32, lit: Color32) -> Color32 {
        let by = self.pick(0.07, 0.05);
        (1..=7)
            .rev()
            .map(|n| mix(off, self.extreme(), by * n as f32 / 7.0))
            .find(|c| contrast(lit, *c) >= 3.02)
            .unwrap_or(off)
    }

    fn extreme(&self) -> Color32 {
        if self.dark {
            WHITE
        } else {
            BLACK
        }
    }

    /// Of two shares, the dark theme's or the light one's.
    fn pick(&self, dark: f32, light: f32) -> f32 {
        if self.dark {
            dark
        } else {
            light
        }
    }

    /// The selection's tint and its share; a theme whose tint is clear selects in the
    /// accent at Slate's 18 %.
    fn sel(&self) -> (Color32, f32) {
        if self.tint.a() == 0 {
            (self.accent, 0.18)
        } else {
            (opaque(self.tint), self.tint.a() as f32 / 255.0)
        }
    }

    /// A word's ink on a coloured face, 4.5:1 — the theme's, lifted; else the dark one.
    fn ink_on(&self, face: Color32) -> Color32 {
        let x = toward(
            self.text,
            &[face],
            4.5,
            if self.dark { self.light } else { BLACK },
        );
        if contrast(x, face) >= 4.5 {
            return x;
        }
        ensure(
            if self.dark {
                self.primary_ink
            } else {
                self.text
            },
            &[face],
            4.5,
            BLACK,
        )
    }
}

/// The least contrast of `c` on `grounds`.
fn least(c: Color32, grounds: &[Color32]) -> f32 {
    grounds
        .iter()
        .map(|g| contrast(c, *g))
        .fold(f32::MAX, f32::min)
}

/// `c` mixed toward `to`, a hundredth at a time, until it reads `need`:1 on every ground;
/// all the way when nothing before does.
fn toward(c: Color32, grounds: &[Color32], need: f32, to: Color32) -> Color32 {
    (0..=100)
        .map(|i| mix(c, to, i as f32 / 100.0))
        .find(|x| least(*x, grounds) >= need)
        .unwrap_or(to)
}

/// [`toward`], and where that cannot get there (a mid-tone theme of a user's), the other
/// way; failing both, the one of black and white that reads better.
fn ensure(c: Color32, grounds: &[Color32], need: f32, to: Color32) -> Color32 {
    let there = toward(c, grounds, need, to);
    if least(there, grounds) >= need {
        return there;
    }
    let other = if super::color::luminance(to) > 0.5 {
        BLACK
    } else {
        WHITE
    };
    let back = toward(c, grounds, need, other);
    if least(back, grounds) >= need || least(back, grounds) > least(there, grounds) {
        back
    } else {
        there
    }
}

/// A bright band in `mark` (a strip's head, the master's) and the ink its words are in: the
/// theme's ink on the accent. A dark theme's bands are pale and that ink dark, at 4.5:1; a
/// light theme's deep and it white, at 6.2:1 and a little less vivid, as its own hues are
/// (the owner's board in Paper): the band is moved in lightness until it reads so.
pub fn band_of(mark: Color32, ink: Color32) -> (Color32, Color32) {
    let band = if super::color::luminance(ink) > 0.5 {
        let mut h = Hsl::of(mark);
        h.s = h.s.min(0.80);
        super::color::ensure_contrast(h.rgb(), ink, 6.2)
    } else {
        super::color::ensure_contrast(mark, ink, 4.5)
    };
    if contrast(ink, band) >= 4.5 {
        return (band, ink);
    }
    let best = if contrast(BLACK, mark) >= contrast(WHITE, mark) {
        BLACK
    } else {
        WHITE
    };
    (mark, best)
}

/// A red, orange, amber or yellow: mixed into a slate it goes grey, so its tints are made
/// in its own hue instead ([`Warm`]; the kit's amber, the owner, 2026-12-10).
fn is_warm(hue: Color32) -> bool {
    let h = Hsl::of(hue);
    h.h <= 70.0 && h.s > 0.1
}

/// The parts a hue tints, in one order: the strip's three, the key's face, foot and pad,
/// and the same at 18 %.
const PARTS: usize = 9;
const T10: usize = 0;
const T18: usize = 1;
const T26: usize = 2;
const TOP: usize = 3;
const FOOT: usize = 4;
const SUB: usize = 5;
const TOP18: usize = 6;
const FOOT18: usize = 7;
const SUB18: usize = 8;

/// The parts of a cool hue: the strip and the panel mixed toward it.
fn cool_parts(i: &In, hue: Color32) -> [Color32; PARTS] {
    let strip = |w: f32| mix(i.strip, hue, w);
    let row = |w: f32| mix(i.panel, hue, w);
    let foot = |top: Color32, w: f32| {
        if i.dark {
            row(w)
        } else {
            mix(top, i.inner, 0.35)
        }
    };
    let (top, top18) = (row(0.34), row(0.42));
    [
        strip(i.pick(0.10, 0.08)),
        strip(0.18),
        strip(0.26),
        top,
        foot(top, 0.24),
        row(0.17),
        top18,
        foot(top18, 0.32),
        row(0.25),
    ]
}

/// The off step of an even beat in a hue, every lit step still 3:1 on it.
fn cool_beat(i: &In, lits: &[Color32], hue: Color32) -> Color32 {
    let plain = mix(i.odd, hue, i.pick(0.16, 0.12));
    let c = toward(plain, lits, 3.0, if i.dark { i.inner } else { WHITE });
    if least(c, lits) >= 3.0 {
        c
    } else {
        plain
    }
}

/// A body selected: its own colour lifted, no blue in it (the outline carries the accent).
/// On a dark theme to the lightness the selection's tint would give it; on a light one 0.05
/// lighter than at rest, so it parts from the hover, which is darker.
fn selected(i: &In, body: Color32) -> Color32 {
    let [l, c, h] = oklch(body);
    let (tint, a) = i.sel();
    let l = if i.dark {
        oklch(mix(body, tint, a))[0]
    } else {
        l + 0.05
    };
    fit(l, c, h)
}

/// The ambers' rule (`amber_rule.py`): for each part the mean OKLab lightness and chroma
/// of the cool families' colour, worn in the warm hue's own angle. On a dark theme the
/// chroma is capped at Slate Lapis Calm's, because a saturated strip inflates it.
#[derive(Copy, Clone)]
struct Warm {
    parts: [(f32, f32); PARTS],
    /// The lightness of a selected body, at 10 % and 18 % (dark themes).
    sel: [f32; 2],
    beat: f32,
}

/// Calm's chroma of each part, the cap on a dark theme.
const CAP: [f32; PARTS] = [
    0.035, 0.041, 0.048, 0.056, 0.047, 0.041, 0.063, 0.054, 0.048,
];

impl Warm {
    fn of(i: &In, lits: &[Color32]) -> Warm {
        let n = COOL.len() as f32;
        let mut parts = [(0.0f32, 0.0f32); PARTS];
        let (mut sel, mut beat) = ([0.0f32; 2], 0.0f32);
        for f in COOL {
            let hue = i.hues[f];
            let own = cool_parts(i, hue);
            for (sum, c) in parts.iter_mut().zip(own) {
                let [l, c, _] = oklch(c);
                sum.0 += l / n;
                sum.1 += c / n;
            }
            for (s, k) in sel.iter_mut().zip([T10, T18]) {
                *s += oklch(selected(i, own[k]))[0] / n;
            }
            beat += oklch(cool_beat(i, lits, hue))[0] / n;
        }
        if i.dark {
            for (p, cap) in parts.iter_mut().zip(CAP) {
                p.1 = p.1.min(cap);
            }
        }
        Warm { parts, sel, beat }
    }

    fn parts(&self, hue: Color32) -> [Color32; PARTS] {
        let h = oklch(hue)[2];
        self.parts.map(|(l, c)| fit(l, c, h))
    }

    /// The warm off step: the cool ones' lightness, three quarters of the pads' keys'
    /// chroma, moved until every lit step reads 3:1 on it.
    fn beat(&self, i: &In, lits: &[Color32], hue: Color32) -> Color32 {
        let (h, c) = (oklch(hue)[2], self.parts[SUB].1 * 0.75);
        let mut l = self.beat;
        for _ in 0..250 {
            let x = fit(l, c, h);
            if least(x, lits) >= 3.0 {
                return x;
            }
            l = (l + if i.dark { -0.002 } else { 0.002 }).clamp(0.0, 1.0);
        }
        fit(self.beat, c, h)
    }

    fn selected(&self, i: &In, body: Color32, which: usize) -> Color32 {
        if !i.dark {
            return selected(i, body);
        }
        let [_, c, h] = oklch(body);
        fit(self.sel[which], c, h)
    }
}

impl Plain {
    fn of(i: &In, warm: &Warm, lits: &[Color32; 2], slit: Color32) -> Plain {
        let dark = i.dark;
        let plate = mix(i.strip, i.well, i.pick(0.40, 0.55));
        let socket = mix(plate, i.inner, 0.65);
        let (top, foot) = if dark {
            (mix(i.strip, i.light, 0.13), mix(i.strip, i.inner, 0.30))
        } else {
            (WHITE, mix(i.strip, i.inner, 0.12))
        };
        let body = mix(top, foot, 0.5);
        let body_disabled = mix(i.strip, plate, 0.5);
        let edge = if dark {
            i.inner
        } else {
            mix(i.inner, i.text, 0.30)
        };
        let up = i.up();
        let arc = ensure(i.accent, &[plate], 3.0, up);
        let arc_auto = ensure(i.auto, &[plate], 3.0, up);
        let mini = |bg: Color32| {
            let (top, foot) = if dark {
                (mix(bg, i.light, 0.10), mix(bg, i.inner, 0.45))
            } else {
                (WHITE, mix(bg, i.inner, 0.15))
            };
            let body = mix(top, foot, 0.5);
            let hover = ensure(mix(i.dim, bg, 0.25), &[bg], 3.0, up);
            let pointer = ensure(i.text, &[body], 3.0, up);
            (top, foot, body, hover, mix(bg, i.inner, 0.15), pointer)
        };
        let (mp, ms) = (mini(i.panel), mini(i.strip));
        // Every body a strip or a header can wear, for what must read on all of them.
        let mut fam = [[BLACK; PARTS]; 6];
        let mut sel = [[BLACK; 2]; 6];
        for (f, hue) in i.hues.into_iter().enumerate() {
            let w = is_warm(hue);
            fam[f] = if w {
                warm.parts(hue)
            } else {
                cool_parts(i, hue)
            };
            for (n, k) in [T10, T18].into_iter().enumerate() {
                sel[f][n] = if w {
                    warm.selected(i, fam[f][k], n)
                } else {
                    selected(i, fam[f][k])
                };
            }
        }
        let lifted = |grounds: &mut dyn Iterator<Item = Color32>| {
            grounds.fold(i.dim, |ink, g| ensure(ink, &[g], 4.5, up))
        };
        let ink_t18 = lifted(&mut fam.iter().map(|p| p[T18]));
        let ink_sel = lifted(&mut sel.iter().flatten().copied());
        let ink_t26 = lifted(&mut fam.iter().map(|p| p[T26]));
        let mut grounds: Vec<Color32> = fam
            .iter()
            .flat_map(|p| [p[T10], p[T18], p[T26]])
            .chain(sel.iter().flatten().copied())
            .collect();
        grounds.extend([i.strip, i.strip_selected]);
        if i.strip_chosen.a() > 0 {
            grounds.push(opaque(i.strip_chosen));
        }
        // A mark's colour: the theme's own until it reads 3:1 on every body — and the
        // letter on it 4.5:1.
        let mark = |c: Color32, ink: Option<Color32>| {
            (0..=100)
                .map(|n| mix(c, i.extreme(), n as f32 / 100.0))
                .find(|x| least(*x, &grounds) >= 3.0 && ink.is_none_or(|k| contrast(k, *x) >= 4.5))
        };
        let (badge_ink, solo, auto, mute) = [i.primary_ink, BLACK, WHITE]
            .into_iter()
            .find_map(|k| {
                let of = |c| mark(c, Some(k));
                Some((k, of(i.led)?, of(i.auto)?, of(i.hues[0])?))
            })
            .unwrap_or((i.primary_ink, i.led, i.auto, i.hues[0]));
        let gold = if i.readout.a() == 0 {
            i.amber
        } else {
            opaque(i.readout)
        };
        let (master_band, master_ink) = band_of(gold, i.primary_ink);
        // The rack.
        let row = i.panel;
        let number = mix(row, i.well, 0.45);
        let lane = mix(row, i.accent, 0.07);
        let [_, rc, rh] = oklch(row);
        let plain_key = |k: usize| {
            let l = COOL
                .iter()
                .map(|&f| oklch(cool_parts(i, i.hues[f])[k])[0])
                .sum::<f32>()
                / COOL.len() as f32;
            fit(l, rc, rh)
        };
        let (kt, kf, ks) = (plain_key(TOP), plain_key(FOOT), plain_key(SUB));
        // r48:rack — the chosen row: the panel's own colour, lifted past a hovered row's on a
        // dark theme and sunk as far on a light one; no blue in it (the owner's rule for
        // what is selected).
        let rack_selected = {
            let [l, c, h] = oklch(row);
            let [hover, deep, _] = oklch(i.strip);
            if dark {
                let tinted = oklch(selected(i, row))[0];
                fit(tinted.max(hover + 0.03).max(l + 0.06), c, h)
            } else {
                // As strong in its colour as a hovered row: sunk alone it went grey.
                fit((hover - 0.025).min(l - 0.045), c.max(deep), h)
            }
        };
        let playing = mix(row, i.accent, 0.06);
        let rows = [row, i.strip, rack_selected, playing];
        // The arrangement.
        let muted = mix(i.lane, i.disabled, i.pick(0.16, 0.10));
        let muted_name = mix(i.lane, i.disabled, i.pick(0.30, 0.22));
        let auto_body = mix(i.lane, i.auto, i.pick(0.16, 0.10));
        let auto_line = ensure(i.auto, &[auto_body], 3.0, i.extreme());
        Plain {
            plate,
            socket,
            socket_disabled: mix(plate, i.inner, 0.30),
            socket_lip: mix(plate, i.light, i.pick(0.10, 0.50)),
            track_hover: mix(socket, i.dim, 0.45),
            knob_top: top,
            knob_foot: foot,
            knob_body: body,
            knob_top_hover: mix(top, i.light, 0.06),
            knob_foot_hover: mix(foot, i.light, 0.06),
            knob_body_disabled: body_disabled,
            knob_edge: edge,
            knob_edge_disabled: mix(edge, plate, 0.5),
            knob_shadow: i.inner,
            pointer_rest: ensure(mix(body, i.text, 0.45), &[body], 3.0, i.text),
            pointer_disabled: ensure(i.disabled, &[body_disabled], 3.0, i.text),
            pointer_auto: ensure(i.auto, &[body], 3.0, up),
            pointer_hot: ensure(i.text, &[body], 3.0, up),
            arc,
            arc_auto,
            modulated: ensure(i.modulated, &[plate, i.strip, i.panel], 3.0, i.extreme()),
            mini_panel_top: mp.0,
            mini_panel_foot: mp.1,
            mini_panel_body: mp.2,
            mini_panel_arc_hover: mp.3,
            mini_panel_disabled: mp.4,
            mini_panel_pointer: mp.5,
            mini_strip_top: ms.0,
            mini_strip_foot: ms.1,
            mini_strip_body: ms.2,
            mini_strip_arc_hover: ms.3,
            mini_strip_disabled: ms.4,
            mini_strip_pointer: ms.5,
            mini_edge: edge,
            mini_arc: ensure(arc, &[i.panel, i.strip], 3.0, up),
            mini_arc_auto: ensure(arc_auto, &[i.panel, i.strip], 3.0, up),
            strip_hover: mix(i.strip, i.strip_selected, 0.5),
            ink_t18,
            ink_sel,
            ink_t26,
            meter_header: mark(i.meter, None).unwrap_or(i.meter),
            badge_solo: solo,
            badge_auto: auto,
            badge_mute: mute,
            badge_ink,
            led_modulation: mark(i.hues[1], None).unwrap_or(i.hues[1]),
            groove: mix(i.well, i.edge, 0.62),
            joint: super::color::shade(i.panel, -0.15),
            master_band,
            master_ink,
            rack_number: number,
            rack_number_ink: ensure(i.dim, &[number], 4.5, i.text),
            rack_tree: mix(row, i.dim, 0.45),
            step_lit: slit,
            step_edge: if dark { i.even_lit } else { lits[0] },
            playing,
            rack_selected,
            rack_divider: if dark {
                mix(row, BLACK, 0.88)
            } else {
                mix(row, i.edge, 0.42)
            },
            rack_bar: mix(row, i.dim, 0.22),
            note_muted: ensure(
                ensure(i.disabled, &[muted], 3.0, i.extreme()),
                &rows,
                3.0,
                i.extreme(),
            ),
            lane_full: ensure(slit, &[lane], 3.0, i.extreme()),
            lane_ink: ensure(i.dim, &[lane], 4.5, i.extreme()),
            lane_text: ensure(i.text, &[lane], 4.5, i.extreme()),
            lane,
            lane_base: toward(mix(lane, i.dim, 0.35), &[lane], 1.5, i.dim),
            lane_low: ensure(mix(slit, lane, 0.35), &[lane], 3.0, i.extreme()),
            hit_base: mix(row, i.hues[0], 0.18),
            key_plain_top: kt,
            key_plain_foot: kf,
            key_plain_sub: ks,
            key_plain_ink: ensure(i.text, &[kt, kf, ks], 4.5, i.extreme()),
            clip_muted_body: muted,
            clip_muted_name: muted_name,
            clip_muted_ink: i.ink_on(muted_name),
            clip_muted_note: ensure(i.disabled, &[muted], 3.0, i.extreme()),
            clip_auto_body: auto_body,
            clip_auto_fill: mix(auto_body, i.auto, 0.30),
            clip_auto_fill2: mix(auto_body, auto_line, 0.20),
            clip_auto_line: auto_line,
            clip_auto_ink: i.ink_on(auto_body),
            arr_beat: mix(i.lane, i.beat, 0.40),
            arr_phrase: mix(i.lane, if dark { WHITE } else { i.text }, 0.025),
            arr_ghost: mix(i.lane, i.edge, 0.50),
            arr_snap: mix(i.lane, i.accent, 0.60),
        }
    }
}

impl Track {
    fn of(i: &In, p: &Plain, warm: &Warm, lits: &[Color32; 2], hue: Color32) -> Track {
        let w = is_warm(hue);
        let k = if w {
            warm.parts(hue)
        } else {
            cool_parts(i, hue)
        };
        let sel = |n: usize, part: usize| {
            if w {
                warm.selected(i, k[part], n)
            } else {
                selected(i, k[part])
            }
        };
        let (t10_sel, t18_sel) = (sel(0, T10), sel(1, T18));
        let up = i.up();
        let words = |ink: Color32, on: &[Color32]| ensure(ink, on, 4.5, up);
        let key = |on: &[Color32]| ensure(i.text, on, 4.5, i.extreme());
        let beat = if w {
            warm.beat(i, lits, hue)
        } else {
            cool_beat(i, lits, hue)
        };
        let (lit, lit18) = (mix(k[TOP], WHITE, 0.08), mix(k[TOP18], WHITE, 0.08));
        let body = mix(i.lane, hue, i.pick(0.30, 0.14));
        let name = mix(i.lane, hue, i.pick(0.50, 0.30));
        let note = ensure(
            if i.dark { mix(hue, WHITE, 0.35) } else { hue },
            &[body],
            3.0,
            i.extreme(),
        );
        // r48:rack — its notes on a row of the rack, and its lit steps.
        let band = mix(i.panel, beat, 0.45);
        let rows = [i.panel, i.strip, p.rack_selected, p.playing, band];
        let note_row = ensure(note, &rows, 3.0, i.extreme());
        let chosen = |c| i.on_chosen(c, p.step_lit);
        let off = [i.odd, beat, chosen(i.odd), chosen(beat)];
        // r51:desk — a lit step in its channel's own hue (board «Pasos en su color»,
        // `rack51.py`, `lit_of`): 10 % lighter on a dark theme, as it is on a light one,
        // 3:1 on its off steps (was its notes' paler colour).
        let step_lit = ensure(
            if i.dark { mix(hue, WHITE, 0.10) } else { hue },
            &off,
            3.0,
            i.extreme(),
        );
        let muted_body = mix(p.clip_muted_body, body, 0.30);
        let muted_name = mix(p.clip_muted_name, name, 0.30);
        Track {
            t10: k[T10],
            t18: k[T18],
            t26: k[T26],
            t10_sel,
            t18_sel,
            ink_t10: words(i.dim, &[k[T10]]),
            ink_t18: words(p.ink_t18, &[k[T18]]),
            ink_t26: words(p.ink_t26, &[k[T26]]),
            ink_t10_sel: words(p.ink_sel, &[t10_sel]),
            ink_t18_sel: words(p.ink_sel, &[t18_sel]),
            key_top: k[TOP],
            key_foot: k[FOOT],
            key_ink: key(&[k[TOP], k[FOOT]]),
            key_top18: k[TOP18],
            key_foot18: k[FOOT18],
            key_ink18: key(&[k[TOP18], k[FOOT18]]),
            key_lit: lit,
            key_lit_ink: i.ink_on(lit),
            key_lit18: lit18,
            key_lit18_ink: i.ink_on(lit18),
            key_sub: k[SUB],
            key_sub_ink: key(&[k[SUB]]),
            key_sub18: k[SUB18],
            key_sub18_ink: key(&[k[SUB18]]),
            beat,
            band,
            note_row,
            rack_base: mix(i.panel, hue, 0.18),
            step_lit,
            step_edge: if i.dark {
                mix(hue, WHITE, 0.55)
            } else {
                mix(hue, BLACK, 0.25)
            },
            step_muted: ensure(i.disabled, &off, 3.0, i.extreme()),
            clip_body: body,
            clip_name: name,
            clip_ink: i.ink_on(name),
            clip_note: note,
            clip_seam: mix(body, i.text, 0.20),
            clip_body_up: mix(body, WHITE, 0.08),
            clip_body_down: mix(body, BLACK, i.pick(0.10, 0.06)),
            clip_muted_body: muted_body,
            clip_muted_name: muted_name,
            clip_muted_ink: ensure(p.clip_muted_ink, &[muted_name], 4.5, i.extreme()),
            clip_muted_note: ensure(p.clip_muted_note, &[muted_body], 3.0, i.extreme()),
        }
    }
}

/// A theme's desk: its plain tokens (the [`Desk`] derefs to them) and its tracks'.
pub struct Desk {
    plain: Plain,
    from: In,
    warm: Warm,
    lits: [Color32; 2],
    tracks: RefCell<Vec<(Color32, Track)>>,
    faces: RefCell<Vec<(FaceKey, Face)>>,
    chosen: std::cell::OnceCell<Face>, // r51:theme
    bands: RefCell<Vec<(Color32, (Color32, Color32))>>,
    clips: RefCell<Vec<(ClipKey, Clip)>>,  // r48:arrange
    keys: RefCell<Vec<(KeyKey, KeyFace)>>, // r48:rack
}

/// What a [`KeyFace`] is kept by. // r48:rack
type KeyKey = (Color32, TrackColour, bool, Touch);

/// What a [`Face`] is kept by.
type FaceKey = (Option<Color32>, TrackColour, Touch);

impl std::ops::Deref for Desk {
    type Target = Plain;
    fn deref(&self) -> &Plain {
        &self.plain
    }
}

thread_local! {
    static DESKS: RefCell<Vec<Rc<Desk>>> = const { RefCell::new(Vec::new()) };
}

/// The desk of the theme `t`, made once per theme (a lookup by its colours after that).
pub fn of(t: &Tokens) -> Rc<Desk> {
    let from = In::of(t);
    DESKS.with(|d| {
        let mut d = d.borrow_mut();
        if let Some(desk) = d.iter().find(|x| x.from == from) {
            return desk.clone();
        }
        // The themes on show at once: the window's, its floats', a preview or two.
        if d.len() >= 8 {
            d.remove(0);
        }
        let desk = Rc::new(Desk::new(from));
        d.push(desk.clone());
        desk
    })
}

impl Desk {
    fn new(i: In) -> Desk {
        let lit = if i.dark {
            ensure(i.lit, &[i.odd], 3.0, i.light)
        } else {
            ensure(i.lit, &[i.odd], 3.0, BLACK)
        };
        // A light theme's lit step: toward the off step until about 3.8:1 (its top edge
        // keeps the theme's own).
        let slit = if i.dark {
            lit
        } else {
            (0..60)
                .map(|n| mix(lit, i.odd, n as f32 / 100.0))
                .take_while(|c| contrast(*c, i.odd) >= 3.8)
                .last()
                .unwrap_or(lit)
        };
        let lits = [lit, slit];
        let warm = Warm::of(&i, &lits);
        Desk {
            plain: Plain::of(&i, &warm, &lits, slit),
            from: i,
            warm,
            lits,
            tracks: RefCell::new(Vec::new()),
            faces: RefCell::new(Vec::new()),
            chosen: std::cell::OnceCell::new(),
            bands: RefCell::new(Vec::new()),
            clips: RefCell::new(Vec::new()), // r48:arrange
            keys: RefCell::new(Vec::new()),  // r48:rack
        }
    }

    /// The tokens that belong to no track colour.
    pub fn plain(&self) -> &Plain {
        &self.plain
    }

    /// An unlit step on the rack's chosen row: lifted (sunk, on a light theme) with it.
    pub fn on_chosen(&self, off: Color32) -> Color32 {
        // r48:rack
        self.from.on_chosen(off, self.plain.step_lit)
    }

    /// The tokens of a track colour, made once per colour. Give it the colour as the desk
    /// wears it ([`Desk::hue`]).
    pub fn track(&self, hue: Color32) -> Track {
        let hue = opaque(hue);
        let mut v = self.tracks.borrow_mut();
        if let Some((_, t)) = v.iter().find(|(h, _)| *h == hue) {
            return *t;
        }
        let t = Track::of(&self.from, &self.plain, &self.warm, &self.lits, hue);
        if v.len() >= 256 {
            v.clear();
        }
        v.push((hue, t));
        t
    }

    /// r48:arrange — a band's colour as deep and as strong as a light theme's own hues are
    /// where it lies among them: a clip is a large fill, and the approved ones (Paper's) are
    /// in those hues, less vivid than a head's band. A colour a few degrees off one of them
    /// is that one; a grey, and every colour of a dark theme, stays itself.
    fn deep(&self, hue: Color32) -> Color32 {
        let i = &self.from;
        let own = Hsl::of(hue);
        if i.dark || own.s < 0.15 {
            return hue;
        }
        let mut hues = i.hues.map(Hsl::of);
        hues.sort_by(|a, b| a.h.total_cmp(&b.h));
        for (n, a) in hues.iter().enumerate() {
            let z = hues[(n + 1) % hues.len()];
            let turn = |x: f32| x.rem_euclid(360.0);
            let (span, at) = (turn(z.h - a.h), turn(own.h - a.h));
            if at > span {
                continue;
            }
            let k = if span > 0.0 { at / span } else { 0.0 };
            let h = if at < 4.0 {
                a.h
            } else if span - at < 4.0 {
                z.h
            } else {
                own.h
            };
            let k = if h == a.h {
                0.0
            } else if h == z.h {
                1.0
            } else {
                k
            };
            let s = a.s + (z.s - a.s) * k;
            // A theme of grey hues says nothing of a colour's strength, nor does a muted
            // colour ask for more.
            let s = if s < 0.25 {
                own.s
            } else if own.s < 0.40 {
                own.s.min(s)
            } else {
                s
            };
            return Hsl {
                h,
                s,
                l: a.l + (z.l - a.l) * k,
            }
            .rgb();
        }
        hue
    }

    /// r48:arrange — a clip's colours on the arrangement's lanes: `step` a kit's lane's
    /// lightness (0 its own, 1 lighter, -1 darker), `share` how much of its track's colour
    /// its body holds where the user chose it (*Clip colour*; `None`: the design's). Made
    /// once per colour.
    pub fn clip(&self, hue: Color32, step: i8, share: Option<f32>) -> Clip {
        let hue = opaque(hue);
        let key = (hue, step, share.map(f32::to_bits));
        let mut v = self.clips.borrow_mut();
        if let Some((_, c)) = v.iter().find(|(k, _)| *k == key) {
            return *c;
        }
        let i = &self.from;
        let hue = self.deep(hue);
        let t = self.track(hue);
        let (body, name) = match share {
            Some(k) => (mix(i.lane, hue, k), mix(i.lane, hue, (k + 0.20).min(0.8))),
            None => (t.clip_body, t.clip_name),
        };
        let body = match step {
            1.. => mix(body, WHITE, 0.08),
            0 => body,
            _ => mix(body, BLACK, i.pick(0.10, 0.06)),
        };
        let muted_body = mix(self.clip_muted_body, body, 0.30);
        let muted_name = mix(self.clip_muted_name, name, 0.30);
        let c = Clip {
            body,
            name,
            ink: i.ink_on(name),
            note: ensure(t.clip_note, &[body], 3.0, i.extreme()),
            muted_body,
            muted_name,
            muted_ink: ensure(self.clip_muted_ink, &[muted_name], 4.5, i.extreme()),
            muted_note: ensure(self.clip_muted_note, &[muted_body], 3.0, i.extreme()),
            chosen: ensure(i.accent, &[body, i.lane], 3.0, i.extreme()),
        };
        if v.len() >= 256 {
            v.clear();
        }
        v.push((key, c));
        c
    }

    /// The colour of a design token by its name (`desk.plate`, `desk.strip.tone.t10`), the
    /// families' at the theme's function hues: what the tests hold to the approved values.
    pub fn named(&self, name: &str) -> Option<Color32> {
        let name = name.strip_prefix("desk.")?;
        if let Some(c) = self.plain.get(name) {
            return Some(c);
        }
        let f = FAMILIES
            .iter()
            .position(|f| name.split('.').any(|seg| seg == *f))?;
        let part: Vec<&str> = name.split('.').filter(|seg| *seg != FAMILIES[f]).collect();
        self.track(self.from.hues[f]).get(&part.join("."))
    }

    /// What a strip's body or a track's header wears, `hue` its track's colour (`None`: a
    /// strip without one), under the user's *Track colour* as `level` says
    /// ([`track_colour`]). A selected one also takes a 1-pt outline in the theme's
    /// highlight, and no tint of the accent.
    pub fn face(&self, hue: Option<Color32>, level: TrackColour, touch: Touch) -> Face {
        let key = (hue.filter(|_| level != TrackColour::Band), level, touch);
        let kept = {
            let v = self.faces.borrow();
            v.iter().find(|(k, _)| *k == key).map(|(_, f)| *f)
        };
        if let Some(f) = kept {
            return f;
        }
        let f = self.make_face(hue, level, touch);
        let mut v = self.faces.borrow_mut();
        if v.len() >= 256 {
            v.clear();
        }
        v.push((key, f));
        f
    }

    /// r51:theme — [`Desk::face`] for a mixer strip's body: a theme with a colour of its own
    /// for the chosen strip (`mixer.strip_chosen`) keeps it under every *Track colour*.
    pub fn strip_face(&self, hue: Option<Color32>, level: TrackColour, touch: Touch) -> Face {
        let i = &self.from;
        if touch != Touch::Selected || i.strip_chosen.a() == 0 {
            return self.face(hue, level, touch);
        }
        *self.chosen.get_or_init(|| {
            let fill = opaque(i.strip_chosen);
            self.worn(fill, ensure(i.dim, &[fill], 4.5, i.up()))
        })
    }

    /// A track's colour as the desk wears it (its band, its body's and its key's hue): the
    /// user's own, moved in lightness until a bright band's ink reads on it — a dark theme's
    /// pale, a light theme's deep. Give this to [`Desk::face`], [`Desk::key`] and
    /// [`Desk::track`].
    pub fn hue(&self, colour: Color32) -> Color32 {
        self.band(opaque(colour)).0
    }

    /// A bright head's band in a track's colour and its words' ink, kept.
    pub fn band(&self, mark: Color32) -> (Color32, Color32) {
        let kept = {
            let v = self.bands.borrow();
            v.iter().find(|(k, _)| *k == mark).map(|(_, b)| *b)
        };
        if let Some(b) = kept {
            return b;
        }
        let b = band_of(mark, self.from.primary_ink);
        let mut v = self.bands.borrow_mut();
        if v.len() >= 256 {
            v.clear();
        }
        v.push((mark, b));
        b
    }

    /// The body `fill` with its words in `ink`, and every other ink read on it.
    fn worn(&self, fill: Color32, ink: Color32) -> Face {
        let i = &self.from;
        let mark = ensure(i.disabled, &[fill], 3.0, i.up());
        let lit = [self.plain.arc, self.plain.arc_auto, self.plain.modulated];
        let sunk = Sunk::of(i, fill, ink, mark, &lit);
        Face {
            fill,
            ink,
            text: ensure(i.text, &[fill], 4.5, i.extreme()),
            quiet: ensure(i.placeholder, &[fill], 4.5, i.up()),
            mark,
            sunk,
        }
    }

    fn make_face(&self, hue: Option<Color32>, level: TrackColour, touch: Touch) -> Face {
        let i = &self.from;
        let face = |fill: Color32, ink: Color32| self.worn(fill, ink);
        let Some(t) = hue
            .filter(|_| level != TrackColour::Band)
            .map(|h| self.track(h))
        else {
            let fill = match touch {
                Touch::Rest => i.strip,
                Touch::Hover => self.strip_hover,
                Touch::Selected => i.strip_selected,
            };
            return face(fill, ensure(i.dim, &[fill], 4.5, i.up()));
        };
        let (fill, ink) = match (level, touch) {
            (TrackColour::Strong, Touch::Rest) => (t.t18, t.ink_t18),
            (TrackColour::Strong, Touch::Hover) => (t.t26, t.ink_t26),
            (TrackColour::Strong, Touch::Selected) => (t.t18_sel, t.ink_t18_sel),
            (_, Touch::Rest) => (t.t10, t.ink_t10),
            (_, Touch::Hover) => (t.t18, t.ink_t18),
            (_, Touch::Selected) => (t.t10_sel, t.ink_t10_sel),
        };
        face(fill, ink)
    }

    /// What a channel-rack row's raised key wears (`pad`: a kit's pad's), in its channel's
    /// colour `hue`, under the user's *Track colour* as `level` says. **The rack's only use
    /// of that choice** — the rows stay plain (ADR 0184 §5; the owner may change it).
    pub fn key(&self, hue: Color32, level: TrackColour, pad: bool, selected: bool) -> KeyFace {
        let touch = if selected {
            Touch::Selected
        } else {
            Touch::Rest
        };
        self.key_at(hue, level, pad, touch)
    }

    /// r48:rack — [`Desk::key`] as it is met (under the pointer, its face a little
    /// lighter; chosen, lighter still), kept.
    pub fn key_at(&self, hue: Color32, level: TrackColour, pad: bool, touch: Touch) -> KeyFace {
        let key = (hue, level, pad, touch);
        let kept = {
            let v = self.keys.borrow();
            v.iter().find(|(k, _)| *k == key).map(|(_, f)| *f)
        };
        if let Some(f) = kept {
            return f;
        }
        let f = self.make_key(hue, level, pad, touch);
        let mut v = self.keys.borrow_mut();
        if v.len() >= 256 {
            v.clear();
        }
        v.push((key, f));
        f
    }

    fn make_key(&self, hue: Color32, level: TrackColour, pad: bool, touch: Touch) -> KeyFace {
        let t = self.track(hue);
        let i = &self.from;
        let brighter = |c: Color32| mix(c, WHITE, 0.08);
        let ink_on = |c: Color32| i.ink_on(c);
        // The key at rest and chosen — its face, its words — and its foot.
        let (rest, lit, foot) = match (level, pad) {
            (TrackColour::Band, pad) => {
                let top = if pad {
                    self.key_plain_sub
                } else {
                    self.key_plain_top
                };
                let up = brighter(top);
                (
                    (top, self.key_plain_ink),
                    (up, ink_on(up)),
                    self.key_plain_foot,
                )
            }
            (TrackColour::Soft, true) => {
                let up = brighter(t.key_sub);
                ((t.key_sub, t.key_sub_ink), (up, ink_on(up)), t.key_foot)
            }
            (TrackColour::Soft, false) => (
                (t.key_top, t.key_ink),
                (t.key_lit, t.key_lit_ink),
                t.key_foot,
            ),
            (TrackColour::Strong, true) => {
                let up = brighter(t.key_sub18);
                (
                    (t.key_sub18, t.key_sub18_ink),
                    (up, ink_on(up)),
                    t.key_foot18,
                )
            }
            (TrackColour::Strong, false) => (
                (t.key_top18, t.key_ink18),
                (t.key_lit18, t.key_lit18_ink),
                t.key_foot18,
            ),
        };
        // Lit from above: its face falls from a little light to a little shade, and its
        // words read 4.5:1 on all of it.
        let high = |top: Color32| mix(top, WHITE, 0.045);
        let low = |top: Color32| mix(top, BLACK, i.pick(0.12, 0.08));
        // A chosen key's face no lighter than words can be read on (a full «Track colour»
        // on a yellow or a red); one under the pointer half way to it.
        let reads = |top: Color32, ink: Color32| {
            least(ink, &[high(top), low(top)]) >= 4.5
                || least(i.extreme(), &[high(top), low(top)]) >= 4.5
        };
        let chosen = (0..=40)
            .map(|n| mix(lit.0, rest.0, n as f32 / 40.0))
            .find(|c| reads(*c, lit.1))
            .unwrap_or(rest.0);
        let light = super::color::luminance;
        let (top, ink) = match touch {
            Touch::Rest => rest,
            Touch::Selected => (chosen, lit.1),
            Touch::Hover => {
                let (a, b) = (mix(rest.0, WHITE, 0.05), mix(rest.0, chosen, 0.5));
                (if light(a) < light(b) { a } else { b }, rest.1)
            }
        };
        let (high, low) = (high(top), low(top));
        let ink = ensure(ink, &[high, low], 4.5, i.extreme());
        let away = if light(ink) > light(top) {
            WHITE
        } else {
            BLACK
        };
        KeyFace {
            top,
            foot,
            ink,
            high,
            low,
            shine: mix(top, WHITE, i.pick(0.10, 0.22)),
            quiet: ensure(mix(ink, top, 0.25), &[high, low], 4.5, away),
        }
    }
}

/// r48:arrange — a clip as the arrangement draws it ([`Desk::clip`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Clip {
    pub body: Color32,
    /// Its name's strip, and the name on it.
    pub name: Color32,
    pub ink: Color32,
    /// Its notes and its wave.
    pub note: Color32,
    pub muted_body: Color32,
    pub muted_name: Color32,
    pub muted_ink: Color32,
    pub muted_note: Color32,
    /// A chosen clip's outline: the highlight, 3:1 on the body and on the lane.
    pub chosen: Color32,
}

/// What a [`Clip`] is kept by: its colour, its step, its share's bits.
type ClipKey = (Color32, i8, Option<u32>);

/// How a strip or a header is met.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Touch {
    Rest,
    Hover,
    Selected,
}

/// A strip's body or a header: its fill, its secondary ink, its text and its quietest words
/// (4.5:1 each), and its quietest marks (3:1).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Face {
    pub fill: Color32,
    pub ink: Color32,
    pub text: Color32,
    pub quiet: Color32,
    pub mark: Color32,
    /// r51:desk — what is cut into this body ([`Sunk`]).
    pub sunk: Sunk,
}

/// r51:desk — what a strip's body has cut into it, in its own colour (the owner's board
/// «Calma que se lee», 2026-12-21; `tools/design/r51window/mixer51.py`, `plate_of`,
/// `slot_of`): the knob's plate and the level's well, the fader's slot, and the scale's
/// ticks beside it. A dark theme's are the body taken toward the theme's deepest ground
/// (`plate` 40 %, `slot` 72 %), a light theme's toward black (7 %, 28 %), so the plate still
/// reads as a recess but never as navy on amber.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sunk {
    /// The knob's plate and the level's well.
    pub plate: Color32,
    /// The level's words on the plate, 4.5:1.
    pub plate_text: Color32,
    /// The fader's slot.
    pub slot: Color32,
    /// The slot's lip at its foot, in the light.
    pub lip: Color32,
    /// The scale's 0 dB tick, 3:1 on the body.
    pub zero: Color32,
    /// The other ticks: quieter, 2:1 on the body (a scale is read against the 0 dB mark;
    /// the four between it and the foot are a rhythm, not a word).
    pub tick: Color32,
}

impl Sunk {
    /// `lit`: what the knob lights on its plate (its value's arc, automated, modulated),
    /// held at 3:1 there: a light theme's plate on a strong colour gives back some of its
    /// 7 % until they read.
    fn of(i: &In, body: Color32, ink: Color32, mark: Color32, lit: &[Color32]) -> Sunk {
        let deep = mix(i.well, BLACK, 0.40);
        let (plate, slot) = if i.dark {
            (mix(body, deep, 0.40), mix(body, deep, 0.72))
        } else {
            (mix(body, BLACK, 0.07), mix(body, BLACK, 0.28))
        };
        let away = if i.dark { deep } else { WHITE };
        let reads = |c: Color32| lit.iter().all(|l| contrast(*l, c) >= 3.0);
        let plate = (0..=40)
            .map(|n| mix(plate, away, n as f32 / 40.0))
            .find(|c| reads(*c))
            .unwrap_or(plate);
        let lip = if i.dark {
            mix(body, WHITE, 0.10)
        } else {
            mix(body, WHITE, 0.55)
        };
        let zero = ensure(ink, &[body], 3.0, i.up());
        let tick = ensure(mix(body, mark, 0.55), &[body], 2.0, i.up());
        Sunk {
            plate,
            plate_text: ensure(i.text, &[plate], 4.5, i.extreme()),
            slot,
            lip,
            zero,
            tick,
        }
    }
}

/// A rack row's raised key: its face, its darker foot line, its words.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct KeyFace {
    pub top: Color32,
    pub foot: Color32,
    pub ink: Color32,
    /// r48:rack — the face's light at its top and its shade at its foot, the line its top
    /// edge catches, and its quieter words.
    pub high: Color32,
    pub low: Color32,
    pub shine: Color32,
    pub quiet: Color32,
}

/// The user's *Track colour* («Color de pista», Settings ▸ Appearance; the owner,
/// 2026-12-10): how strongly the mixer's bodies, the arrangement's headers and the rack's
/// keys wear their track's colour.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum TrackColour {
    /// 0 %: only the band (a strip's head, a header's edge).
    Band,
    /// 10 % (8 % on a light theme): **the default**.
    #[default]
    Soft,
    /// 18 %.
    Strong,
}

impl TrackColour {
    pub const ALL: [TrackColour; 3] = [TrackColour::Band, TrackColour::Soft, TrackColour::Strong];
}

thread_local! {
    static TRACK_COLOUR: Cell<TrackColour> = const { Cell::new(TrackColour::Soft) };
}

/// The user's *Track colour* now (the painting thread's copy, set when the settings apply).
pub fn track_colour() -> TrackColour {
    TRACK_COLOUR.with(|c| c.get())
}

/// Set the painting thread's *Track colour* (from the settings).
pub fn set_track_colour(c: TrackColour) {
    TRACK_COLOUR.with(|x| x.set(c));
}

/// Run `f` with the *Track colour* at `c` on this thread, then put back what was there (a
/// preview's tile, a test).
pub fn with_track_colour<R>(c: TrackColour, f: impl FnOnce() -> R) -> R {
    let was = TRACK_COLOUR.with(|x| x.replace(c));
    let out = f();
    TRACK_COLOUR.with(|x| x.set(was));
    out
}
