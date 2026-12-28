//! The strip's rows as des-mixer draws them (round 39; `docs/round39/design/des-mixer/`,
//! approved by the owner), in signal order: **the sound** (the inserts, the EQ curve,
//! polarity · swap · width), **the mix** (pan, M · S · arm, the fader with its meter on one
//! scale, the level), **the route** (the sends, the output). The head and the socket are
//! `mixer_strip`'s and `mixer_cables`'; every control here senses as before (the same part
//! ids, the same commands), only its drawing and its place are des-mixer's.

use super::desk::Insert;
use super::layout::{Row, WidthMode};
use super::look::{self, law, Bars, Pal, W};
use super::menu::Menu;
use super::names;
use super::strip::{knob_input, pid, sense, touch, DeskMod, Part, Pass, Snap};
use super::MixerView;
use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::glyph_mixer::{Ink, MGlyph};
use crate::kit::hint::{self, Caps};
use crate::kit::knob::{self, KnobLook, KnobSize};
use crate::kit::knob_calm; // r48:desk
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::{Brush, Fill, State};
use cantus_core::{Command, MergeKey, StripId};
use egui::{pos2, vec2, Align2, Color32, Rect, Sense, Ui};
use std::fmt::Write as _;

/// One column of the desk as its rows see it.
#[derive(Copy, Clone, Debug)]
pub(super) struct Col {
    /// The body's left edge and width.
    pub x: f32,
    pub w: f32,
    pub sn: Snap,
    pub master: bool,
    pub selected: bool,
    pub chosen: bool,
    /// The user's colour, as chosen (the stripe and the selected tint take it).
    pub hue: Option<Color32>,
    /// The head's colour tile, when it has one (round 43, `polish`).
    pub tile: Option<Color32>,
    /// Muted, or silenced by another strip's solo: name, stripe and meter quiet.
    pub dim: bool,
    pub frozen: bool,
    pub vca: bool,
    /// Nothing routed into it, nothing in it: its number.
    pub empty: bool,
    /// r48:desk — the pointer is over the column (over its head): what a strip keeps to
    /// itself at rest shows.
    pub hot: bool,
    pub head_hot: bool,
}

impl Col {
    pub fn id(&self) -> Option<StripId> {
        (!self.master).then_some(self.sn.id)
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }
    fn mode(&self, pass: &Pass) -> WidthMode {
        pass.mode()
    }
}

/// The inserts (Chain row): Wide and Large a list in a quiet panel — a dot (hollow when
/// bypassed) and the kind (Large: the unit's name), the first empty row a faint `+`, "+2"
/// when more than fit; folded, one summary line; Compact, pips. A click opens the strip's
/// chain in the inspector (on the `+`: the effect picker); right-click, the insert's menu.
pub(super) fn inserts(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::Chain) else {
        return;
    };
    let s = pass.s;
    let p = &pass.pal;
    let mode = c.mode(pass);
    let list: &[Insert] = if c.master {
        &v.desk.master_inserts
    } else {
        v.desk.inserts.get(c.sn.index).map_or(&[], Vec::as_slice)
    };
    let n = list.len();
    let x = c.x;
    let r = Rect::from_min_max(pos2(x + 3.0, a), pos2(x + c.w - 3.0, z));
    let resp = sense(ui, pass, r, pid(c.id(), Part::Chain), Sense::click());
    let hovered = resp.as_ref().is_some_and(|r| r.hovered());
    let quiet = c.frozen;
    // Where the pointer's row is, for the click and the menu.
    // r48:desk — Wide's rows 14 pt (the owner's board 3).
    let rows = pass.fit.chain_rows;
    let rh = if pass.beside() {
        super::layout::WING_INSERT
    } else if mode == WidthMode::Xl {
        18.0
    } else {
        14.0
    };
    let row_at = |py: f32| -> usize { ((py - (a + 2.0)) / rh).floor().max(0.0) as usize };
    if c.empty && n == 0 {
        // An empty strip: nothing at rest; a «+» under the hand (board 4).
        if c.hot {
            let k = Rect::from_min_size(pos2(c.x + 4.0, a), vec2(c.w - 9.0, 22.0));
            look::key_box(b, b.snap_rect(k), s.t.edge);
            look::plus(b, k.center(), p.ink1);
        }
    } else if mode == WidthMode::Compact {
        // r48:desk — a lamp an insert, in its family's colour (board 3); hollow, bypassed.
        // r51:auto — with room, in the strip's middle.
        let shown = n.min(4);
        let x0 = if pass.across() {
            c.cx() - 0.5 - (shown as f32 - 1.0) * 3.5
        } else {
            c.x + 7.0
        };
        for (k, ins) in list.iter().take(shown).enumerate() {
            lamp(b, s, p, pos2(x0 + k as f32 * 7.0, a + 6.0), ins, quiet);
        }
    } else if pass.fit.folded {
        // r51:theme — the first name whole, and what follows it whole or not at all.
        let ink = if quiet { p.ink4 } else { p.ink3 };
        let mut buf = std::mem::take(&mut v.buf);
        let room = names::folded(c.w);
        names::line(list, room, &mut buf, |w| {
            look::width_of(ui.ctx(), s, w, 10.0, W::Regular)
        });
        look::say(
            b,
            s,
            &buf,
            c.cx(),
            a + 11.0,
            Align2::CENTER_BOTTOM,
            room,
            10.0,
            W::Regular,
            ink,
        );
        v.buf = buf;
    } else {
        // Round 43, `polish` (the look plan): the list stands on the strip; its panel shows
        // under the pointer, where it says "this is one place to click".
        if hovered {
            look::panel(
                b,
                Rect::from_min_size(r.min, vec2(r.width(), rows as f32 * rh + 4.0)),
                p,
            );
        }
        let large = mode == WidthMode::Xl;
        // r51:auto — with room the units go by their names; in a docked Large's column where
        // the name fits it whole.
        let named = pass.roomy() || pass.beside();
        let size = 11.0;
        let mut key_hover: Option<usize> = None;
        for k in 0..rows {
            let cy = a + 2.0 + k as f32 * rh + rh * 0.5;
            if let Some(ins) = list.get(k) {
                lamp(b, s, p, pos2(r.left() + 5.0, cy), ins, quiet);
                // r48:desk — the slots read as one column: the second ink, the third when it
                // does not play. (r51:auto — in a docked Large, the first: the board's.)
                let ink = match (!ins.on || quiet, pass.beside()) {
                    (true, _) => p.ink3,
                    (_, true) => p.ink1,
                    _ => p.ink2,
                };
                // Large names the key's source beside the key (the owner's choice 4).
                let src_name = ins
                    .key_src
                    .filter(|_| large)
                    .map_or("", |i| v.desk.name(app, i));
                let src_w = if src_name.is_empty() {
                    0.0
                } else {
                    look::width_of(ui.ctx(), s, src_name, 10.0, W::Regular).min(40.0) + 4.0
                };
                // r51:theme — the name whole before the key, and the key before the strip it
                // listens to; the tip has them all.
                let (room, key_w) = names::listed(c.w, pass.beside());
                let long = |w: &str| look::width_of(ui.ctx(), s, w, size, W::Regular);
                let extras = [key_w, src_w];
                let after = &extras[..match (ins.keyed, src_w > 0.0) {
                    (false, _) => 0,
                    (true, false) => 1,
                    (true, true) => 2,
                }];
                let (label, kept) = names::row(&ins.forms(large || named), room, after, long);
                let room = room - after[..kept].iter().sum::<f32>();
                let (src_name, src_w) = if kept < 2 {
                    ("", 0.0)
                } else {
                    (src_name, src_w)
                };
                if pass.beside() && pass.roomy() && !ins.keyed && label != ins.kind {
                    // And its kind at the column's end, where both fit.
                    let kw = long(&ins.kind);
                    if long(label) + 8.0 + kw <= room {
                        look::say(
                            b,
                            s,
                            &ins.kind,
                            r.right(),
                            cy + size * 0.36,
                            Align2::RIGHT_BOTTOM,
                            kw + 1.0,
                            size,
                            W::Regular,
                            p.ink3,
                        );
                    }
                }
                look::say(
                    b,
                    s,
                    label,
                    r.left() + 11.0,
                    cy + size * 0.36,
                    Align2::LEFT_BOTTOM,
                    room,
                    size,
                    W::Regular,
                    ink,
                );
                if kept > 0 {
                    // The key: "← Kick" on hover, and the source strip lit.
                    let kc = pos2(r.right() - 9.0 - src_w, cy);
                    let kr = Rect::from_center_size(kc, vec2(14.0, 14.0));
                    let kresp = sense(
                        ui,
                        pass,
                        kr,
                        pid(c.id(), Part::Chain).with(("key", k)),
                        Sense::click(),
                    );
                    let khot = kresp.is_some_and(|r| r.hovered());
                    if khot {
                        key_hover = ins.key_src;
                    }
                    look::glyph(
                        b,
                        s,
                        kc,
                        12.0,
                        MGlyph::Key,
                        Ink::Solid(if khot { p.ink1 } else { p.ink3 }),
                        p.surface,
                    );
                    if !src_name.is_empty() {
                        look::say(
                            b,
                            s,
                            src_name,
                            r.right() - 4.0,
                            cy + 3.6,
                            Align2::RIGHT_BOTTOM,
                            src_w,
                            10.0,
                            W::Regular,
                            p.ink3,
                        );
                    }
                }
            } else if k == n && !quiet {
                look::plus(
                    b,
                    pos2(r.left() + 5.5, cy),
                    if hovered { p.ink2 } else { look::mark_ink(p) },
                );
            }
        }
        if let Some(src) = key_hover {
            let id = app.project().strips.get(src).map(|st| st.id);
            v.key_lit = id;
            let mut line = String::new();
            let name = v.desk.name(app, src);
            match v.words.key_from.split_once("{name}") {
                Some((x, y)) => {
                    line.push_str(x);
                    line.push_str(name);
                    line.push_str(y);
                }
                None => line.push_str(name),
            }
            hint::set_text(ui.ctx(), &line, "", Caps::NONE);
        }
        if n > rows {
            v.buf.clear();
            let _ = write!(v.buf, "+{}", n - rows);
            let buf = std::mem::take(&mut v.buf);
            look::say(
                b,
                s,
                &buf,
                r.right() - 4.0,
                a + rows as f32 * rh + 1.0,
                Align2::RIGHT_BOTTOM,
                24.0,
                9.0,
                W::SemiBold,
                p.ink3,
            );
            v.buf = buf;
        }
    }
    let Some(resp) = resp else {
        return;
    };
    // A device dragged from the browser (round 43, `polish`): on an insert's row (Wide,
    // Large) it takes that insert's place; anywhere else in the chain it goes at its end.
    if !quiet {
        let strip = if c.master { StripId::MASTER } else { c.sn.id };
        let listed = mode != WidthMode::Compact && !pass.fit.folded;
        let on = resp
            .hover_pos()
            .map(|p| row_at(p.y))
            .filter(|k| listed && *k < n.min(rows))
            .and_then(|k| {
                app.project()
                    .effects_of(strip)
                    .and_then(|e| e.get(k))
                    .map(|e| (k, e.id))
            });
        let (purpose, outline) = match on {
            Some((k, effect)) => (
                crate::picker::PickPurpose::ReplaceEffect { strip, effect },
                Rect::from_min_size(pos2(r.left(), a + 2.0 + k as f32 * rh), vec2(r.width(), rh)),
            ),
            None => (crate::picker::PickPurpose::AddEffect { strip }, r),
        };
        if let Some(choice) = super::super::device_chrome::dropped(ui, &resp, &purpose, outline) {
            app.apply_pick(purpose, choice);
        }
    }
    if hovered && v.key_lit.is_none() {
        let line = v.desk.chain(if c.master { None } else { Some(c.sn.index) });
        let tip = if n == 0 {
            &v.words.chain_empty
        } else {
            &v.words.chain
        };
        let stopped = super::parts::stopped_inserts(app, c.sn.id);
        let body = super::parts::chain_body(line, &stopped);
        hint::set_text(
            ui.ctx(),
            tip,
            &body,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let at_row = resp.interact_pointer_pos().map(|p| row_at(p.y));
    if resp.clicked() {
        super::parts::open_chain(app, c.id());
        let on_add =
            n == 0 || (mode != WidthMode::Compact && !pass.fit.folded && at_row == Some(n));
        if on_add && !c.master {
            app.open_picker(crate::picker::PickPurpose::AddEffect { strip: c.sn.id });
        }
    }
    if resp.secondary_clicked() && !c.master {
        let at = resp.interact_pointer_pos().unwrap_or(r.left_bottom());
        let fx = at_row
            .filter(|_| mode != WidthMode::Compact && !pass.fit.folded)
            .and_then(|k| {
                app.project()
                    .effects_of(c.sn.id)
                    .and_then(|e| e.get(k))
                    .map(|e| e.id)
            });
        let menu = match fx {
            Some(fx) => Menu::Slot(c.sn.id, fx),
            None => Menu::AddEffect(c.sn.id),
        };
        v.popups.open(menu, at);
    }
}

/// r48:desk — an insert's lamp (the owner's board 3): a 4-pt square in its family's colour;
/// hollow when it is bypassed, dim when the strip is frozen.
fn lamp(b: &mut Brush, s: &crate::kit::Style, p: &Pal, at: egui::Pos2, ins: &Insert, quiet: bool) {
    if !ins.on {
        let r = b.snap_rect(Rect::from_center_size(at, vec2(4.0, 4.0)));
        look::outline(b, r, p.ink4);
        return;
    }
    let hue = match ins.family {
        crate::kit::Function::Mod => crate::kit::desk_tokens::of(&s.t).led_modulation,
        f => s.t.hue(f),
    };
    let hue = if quiet { p.ink4 } else { hue };
    // 3:1 on the strip's own body.
    let hue = crate::kit::color::ensure_contrast(hue, p.surface, 3.0);
    let r = b.snap_rect(Rect::from_center_size(at, vec2(4.0, 4.0)));
    b.rrect(r, 1.0, Fill::Solid(hue));
}

/// The EQ (round 48, the owner's board 3): the strip's three bands as one line on the strip;
/// flat, a straight one. A click opens the strip in the inspector, where the EQ is edited.
pub(super) fn eq(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::Eq) else {
        return;
    };
    let r = Rect::from_min_max(pos2(c.x + 3.0, a), pos2(c.x + c.w - 3.0, z));
    let resp = sense(ui, pass, r, pid(c.id(), Part::Eq(0)), Sense::click());
    let hot = resp.as_ref().is_some_and(|r| r.hovered());
    let mut pts = std::mem::take(&mut v.pts);
    let thumb = if c.master {
        v.desk.master_eq
    } else {
        v.desk.eq.get(c.sn.index).copied().unwrap_or_default()
    };
    let p = pass.pal;
    let ink = if hot {
        p.ink1
    } else if c.frozen {
        p.ink4
    } else if c.chosen {
        p.ink2
    } else {
        p.ink3
    };
    if pass.beside() {
        // r51:auto — a docked Large's stands in a well.
        let ink = if c.frozen { p.ink4 } else { p.ink1 };
        let well = Rect::from_min_max(pos2(c.x + 6.0, a), pos2(c.x + c.w - 3.0, z));
        look::eq_well(b, well, &thumb.db, thumb.shaped, &p, ink, &mut pts);
    } else {
        let line = Rect::from_min_max(pos2(c.x + 6.0, a), pos2(c.x + c.w - 7.0, z));
        if pass.flank() {
            look::eq_line_scaled(b, line, &thumb.db, thumb.shaped, ink, &mut pts);
        } else {
            look::eq_line(b, line, &thumb.db, thumb.shaped, ink, &mut pts);
        }
    }
    v.pts = pts;
    let Some(resp) = resp else {
        return;
    };
    if resp.hovered() {
        let (lo, mi, hi) = (c.sn.eq[0], c.sn.eq[1], c.sn.eq[2]);
        hint::set(ui.ctx(), &v.words.eq[1], Caps::NONE, false, |w| {
            write!(w, "{lo:+.1} \u{b7} {mi:+.1} \u{b7} {hi:+.1} dB")
        });
    }
    if resp.clicked() {
        super::parts::open_chain(app, c.id());
    }
}

/// One key of a strip's row: its part, what it shows, and how it is lit when it is on.
#[derive(Copy, Clone)]
struct Seg {
    part: Part,
    face: Glyph,
    on: Option<Lit>,
}

/// What the first key of a row says without being on: its outline, and its letter's ink.
#[derive(Copy, Clone)]
struct Mark {
    edge: Color32,
    ink: Option<Color32>,
}

/// A lit key's fill and the ink of what it shows.
#[derive(Copy, Clone)]
struct Lit {
    fill: Color32,
    ink: Color32,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Glyph {
    Sign(MGlyph),
    Letter(&'static str),
    /// r50:desk — the strip's headphones, and the green of *Auto*.
    Heard(super::monitor::Heard, Color32),
}

/// A key on, whose state is a detail: the selection's tint, the glyph in ink 1.
fn tint_key(pass: &Pass) -> Lit {
    let (t, p) = (&pass.s.t, pass.pal);
    let fill = if t.selection_tint.a() == 0 {
        mix(p.surface, t.highlight, 0.18)
    } else {
        crate::kit::color::veiled(p.surface, t.selection_tint)
    };
    // (Over a body of its own hue the tint says little: a step more of it.)
    let fill = mix(fill, t.highlight, 0.12);
    Lit {
        fill,
        ink: crate::kit::color::ensure_contrast(p.ink1, fill, 4.5),
    }
}

/// r48:desk — a row of keys as the owner's board 3 draws them (ADR 0184): each a glyph on
/// the strip, **no box at rest**; under the hand its outline, on a key filled in its state's
/// colour, so a state that is on is the only box there is. Each key's target is its share of
/// the row, 20 pt tall at least. A high-contrast theme keeps the outline at rest.
fn keys<const N: usize>(
    ui: &mut Ui,
    b: &mut Brush,
    pass: &Pass,
    c: &Col,
    r: Rect,
    segs: [Seg; N],
    mark: Option<Mark>,
) -> [Option<egui::Response>; N] {
    let s = pass.s;
    let p = pass.pal;
    let boxed = !s.t.system.recessed();
    let (kw, kh, pitch) = match pass.mode() {
        // r50:desk — M, S and the headphones within the body: 30 and 60 points.
        WidthMode::Compact if N == 3 => (8.0, 16.0, 8.8),
        WidthMode::Wide if N == 3 => (18.0, 18.0, 19.0),
        // r51:auto — with room, two keys as wide as Wide's three.
        WidthMode::Compact if pass.across() => (18.0, 16.0, 19.0),
        WidthMode::Compact => (13.0, 16.0, 14.0),
        // r51:auto — at a side of the knob.
        WidthMode::Wide if N == 1 => (18.0, 18.0, 0.0),
        WidthMode::Wide => (20.0, 18.0, 22.0),
        WidthMode::Xl => (24.0, 20.0, 28.0),
    };
    let n = N as f32;
    let share = r.width() / n;
    // Where key `i` stands from the row's middle, how wide it is, and where its target ends.
    // Compact's headphones are wider than a letter: M and S give them the room.
    let place = |i: usize| match pass.mode() {
        WidthMode::Compact if N == 3 && !pass.across() => match i {
            0 => (-11.0, kw, -6.6),
            1 => (-2.2, kw, 2.2),
            _ => (8.8, 12.4, r.width() * 0.5),
        },
        _ => (
            (i as f32 - (n - 1.0) * 0.5) * pitch,
            kw,
            (i + 1) as f32 * share - r.width() * 0.5,
        ),
    };
    let mut left = r.left();
    let mut out: [Option<egui::Response>; N] = std::array::from_fn(|_| None);
    for (i, sg) in segs.iter().enumerate() {
        let (dx, kw, end) = place(i);
        let end = r.center().x + end;
        let cell = Rect::from_min_max(pos2(left, r.top()), pos2(end, r.bottom()));
        left = end;
        let grow = ((20.0 - cell.height()) * 0.5).max(0.0);
        let hit = cell.expand2(vec2(0.0, grow));
        let resp = sense(ui, pass, hit, pid(c.id(), sg.part), Sense::click());
        let hot = resp.as_ref().is_some_and(|r| r.hovered());
        let at = pos2(r.center().x - 0.5 + dx, r.center().y);
        let key = b.snap_rect(Rect::from_center_size(at, vec2(kw, kh)));
        let ink = match sg.on {
            Some(l) => {
                let fill = if hot {
                    mix(l.fill, p.ink1, 0.10)
                } else {
                    l.fill
                };
                b.rrect(key, 3.0, Fill::Solid(fill));
                l.ink
            }
            None if hot => {
                let edge = mark.filter(|m| i == 0 && m.ink.is_some());
                look::key_box(b, key, edge.map_or(s.t.edge, |m| m.edge));
                p.ink1
            }
            None => {
                if boxed {
                    look::key_box(b, key, p.ink4);
                }
                let mark = mark.filter(|_| i == 0);
                if let Some(m) = mark {
                    look::key_box(b, key, m.edge);
                }
                mark.and_then(|m| m.ink).unwrap_or(p.ink2)
            }
        };
        match sg.face {
            Glyph::Letter(l) => {
                look::say(
                    b,
                    s,
                    l,
                    at.x,
                    at.y + 4.0,
                    Align2::CENTER_BOTTOM,
                    kw.max(12.0),
                    11.0,
                    W::Regular,
                    ink,
                );
            }
            Glyph::Heard(h, lit) => {
                let ground = sg.on.map_or(p.surface, |l| l.fill);
                super::monitor::paint(b, s, pass.mode(), at, h, ink, lit, ground);
            }
            Glyph::Sign(g) => {
                let ground = sg.on.map_or(p.surface, |l| l.fill);
                look::glyph(b, s, at, 14.0, g, Ink::Solid(ink), ground);
            }
        }
        out[i] = resp;
    }
    out
}

/// r51:auto — from the knob's middle to where a key at its side may start: past its target.
const FLANK: f32 = 19.0;

/// Polarity and swap (Large adds mono, the master has polarity and
/// mono); the width knob moved to the pan row.
pub(super) fn polarity(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::PhaseSwap) else {
        return;
    };
    let large = pass.mode() == WidthMode::Xl;
    let sid = c.sn.id;
    let mono = c.sn.width <= 0.005;
    // On: the selection's tint under the glyph (board 3).
    let lit = tint_key(pass);
    let tint = |on: bool| on.then_some(lit);
    let phase = Seg {
        part: Part::Phase,
        face: Glyph::Sign(MGlyph::Phase),
        on: tint(c.sn.phase),
    };
    let swap = Seg {
        part: Part::Swap,
        face: Glyph::Sign(MGlyph::Swap),
        on: tint(c.sn.swap),
    };
    let monos = Seg {
        part: Part::Mono,
        face: Glyph::Sign(MGlyph::Mono),
        on: tint(mono),
    };
    let r = Rect::from_min_max(pos2(c.x + 1.0, a), pos2(c.x + c.w - 1.0, z));
    let mut resps: [(Part, bool, Option<egui::Response>); 3] = [
        (Part::Phase, false, None),
        (Part::Swap, false, None),
        (Part::Mono, false, None),
    ];
    if pass.flank() {
        // r51:auto — one at each side of the knob.
        let (cx, half) = (c.cx(), FLANK);
        let left = Rect::from_min_max(pos2(c.x + 5.0, a), pos2(cx - half, z));
        let right = Rect::from_min_max(pos2(cx + half, a), pos2(c.x + c.w - 5.0, z));
        let [x] = keys(ui, b, pass, c, left, [phase], None);
        let other = if c.master { monos } else { swap };
        let [y] = keys(ui, b, pass, c, right, [other], None);
        resps[0] = (Part::Phase, c.sn.phase, x);
        if c.master {
            resps[2] = (Part::Mono, mono, y);
        } else {
            resps[1] = (Part::Swap, c.sn.swap, y);
        }
    } else if c.master {
        let [x, y] = keys(ui, b, pass, c, r, [phase, monos], None);
        resps[0] = (Part::Phase, c.sn.phase, x);
        resps[2] = (Part::Mono, mono, y);
    } else if large {
        let [x, y, z] = keys(ui, b, pass, c, r, [phase, swap, monos], None);
        resps = [
            (Part::Phase, c.sn.phase, x),
            (Part::Swap, c.sn.swap, y),
            (Part::Mono, mono, z),
        ];
    } else {
        let [x, y] = keys(ui, b, pass, c, r, [phase, swap], None);
        resps[0] = (Part::Phase, c.sn.phase, x);
        resps[1] = (Part::Swap, c.sn.swap, y);
    }
    for (part, on, resp) in resps {
        let Some(resp) = resp else { continue };
        let name = match part {
            Part::Phase => &v.words.phase,
            Part::Swap => &v.words.swap,
            _ => &v.words.mono,
        };
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                true,
                on,
                super::strip::state_tip(name, on),
            )
        });
        let resp = if resp.hovered() {
            let tip = super::strip::state_tip(name, on);
            hint::set_text(ui.ctx(), &tip, "", Caps::NONE);
            resp.on_hover_text(tip)
        } else {
            resp
        };
        if resp.clicked() {
            let cmd = match (part, c.master) {
                (Part::Phase, false) => Command::SetStripPhaseInvert {
                    id: sid,
                    invert: !on,
                },
                (Part::Phase, true) => Command::SetMasterPhaseInvert { invert: !on },
                (Part::Swap, _) => Command::SetStripSwapChannels { id: sid, swap: !on },
                (_, false) => Command::SetStripWidth {
                    id: sid,
                    width: if on { 1.0 } else { 0.0 },
                },
                (_, true) => Command::SetMasterWidth {
                    width: if on { 1.0 } else { 0.0 },
                },
            };
            app.exec(cmd);
        }
    }
}

/// What a desk knob sets.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum KnobWhat {
    Pan,
    Width,
}

/// A knob of the strip or the master: its gestures (drag, Ctrl+wheel, arrows,
/// double-click), its modulation, its hint, drawn with the kit's knob at des-mixer's
/// radius.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_row(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
    kc: egui::Pos2,
    r: f32,
    what: KnobWhat,
) {
    let s = pass.s;
    let sid = c.sn.id;
    let (part, target, mut pos, origin) = match (what, c.master) {
        (KnobWhat::Pan, false) => (
            Part::Pan,
            cantus_core::AutoTarget::StripPan(sid),
            (c.sn.pan.clamp(-1.0, 1.0) + 1.0) * 0.5,
            0.5,
        ),
        (KnobWhat::Pan, true) => (
            Part::Pan,
            cantus_core::AutoTarget::MasterPan,
            (c.sn.pan.clamp(-1.0, 1.0) + 1.0) * 0.5,
            0.5,
        ),
        (KnobWhat::Width, false) => (
            Part::Width,
            cantus_core::AutoTarget::StripWidth(sid),
            (c.sn.width / 2.0).clamp(0.0, 1.0),
            0.0,
        ),
        (KnobWhat::Width, true) => (
            Part::Width,
            cantus_core::AutoTarget::MasterWidth,
            (c.sn.width / 2.0).clamp(0.0, 1.0),
            0.0,
        ),
    };
    let hit = Rect::from_center_size(kc, vec2(2.0 * r + 8.0, 2.0 * r + 8.0).max(vec2(24.0, 24.0)));
    let resp = sense(ui, pass, hit, pid(c.id(), part), Sense::click_and_drag());
    let st = resp.as_ref().map_or(State::REST, |r| State::of(r, false));
    let ks = desk_knob_style(s, &pass.pal, r);
    let dm = DeskMod::new(app, target, pos, &ks);
    if let Some(resp) = &resp {
        if !c.master {
            touch(app, sid, resp);
        }
        let depth = dm.input(app, ui, resp);
        // A value typed (round 43, `polish`): a Ctrl+click opens a field under the knob.
        let typed = {
            let now = |b: &mut String| match what {
                KnobWhat::Pan => super::strip::write_pan(b, pos * 2.0 - 1.0),
                KnobWhat::Width => {
                    let _ = write!(b, "{:.0} %", pos * 200.0);
                }
            };
            let at = Rect::from_center_size(
                kc + vec2(0.0, r + 10.0 * s.k),
                vec2(58.0 * s.k, 18.0 * s.k),
            );
            let ask = super::strip::ctrl_click(resp, pass);
            super::strip::desk_typed(ui, resp, ask, at, s, &now).and_then(|w| match what {
                KnobWhat::Pan => super::strip::parse_pan(&w).map(|p| (p + 1.0) * 0.5),
                KnobWhat::Width => cantus_core::fx::readout::parse_readout(&w, "%")
                    .map(|wd| (wd * 0.5).clamp(0.0, 1.0)),
            })
        };
        // Pan's centre; width's 100 % (the middle of 0…200 %).
        if let Some(np) = knob_input(v, ui, pass, resp, pos, 0.5, !depth).or(typed) {
            pos = np;
            let cmd = match (what, c.master) {
                (KnobWhat::Pan, false) => (
                    Command::SetStripPan {
                        id: sid,
                        pan: np * 2.0 - 1.0,
                    },
                    MergeKey::of(&("spans", sid.0)),
                ),
                (KnobWhat::Pan, true) => (
                    Command::SetMasterPan {
                        pan: np * 2.0 - 1.0,
                    },
                    MergeKey::of(&"master-pan"),
                ),
                (KnobWhat::Width, false) => (
                    Command::SetStripWidth {
                        id: sid,
                        width: np * 2.0,
                    },
                    MergeKey::of(&("swidth", sid.0)),
                ),
                (KnobWhat::Width, true) => (
                    Command::SetMasterWidth { width: np * 2.0 },
                    MergeKey::of(&"master-width"),
                ),
            };
            app.exec_merging(cmd.0, cmd.1);
        }
        if (resp.drag_stopped() && !depth) || typed.is_some() {
            app.end_gesture();
        }
        if st.hovered {
            let ctx = ui.ctx().clone();
            // (A calm knob says its value over its plate, not beside the pointer too.)
            let riding = resp.dragged() && !knob_calm::applies(&s.t);
            match what {
                KnobWhat::Pan => {
                    let words = if c.master {
                        &v.words.balance
                    } else {
                        &v.words.pan
                    };
                    hint::set(&ctx, words, Caps::PARAM, riding, |w| {
                        super::strip::write_pan(w, pos * 2.0 - 1.0);
                        Ok(())
                    })
                }
                KnobWhat::Width => hint::set(&ctx, &v.words.width, Caps::PARAM, riding, |w| {
                    write!(w, "{:.0} %", pos * 200.0)
                }),
            }
        }
    }
    let look = KnobLook {
        live: dm.live,
        rings: dm.rings(),
        ..KnobLook::new(KnobSize::Mini, pos, origin)
    };
    if knob_calm::applies(&s.t) {
        // r48:desk — the calm finish (ADR 0184).
        // Its light is what parts it from its default: the width's is 100 %, the middle.
        let look = KnobLook {
            default: 0.5,
            ..look
        };
        knob_calm::paint(b, kc, s, r, st, &look, dm.drivers());
        if resp.as_ref().is_some_and(|r| r.dragged()) {
            value_pill(
                v,
                b,
                s,
                c,
                pos2(kc.x, kc.y - knob_calm::plate_height(r) * 0.5),
                |b| match what {
                    KnobWhat::Pan => super::strip::write_pan(b, pos * 2.0 - 1.0),
                    KnobWhat::Width => {
                        let _ = write!(b, "{:.0} %", pos * 200.0);
                    }
                },
            );
        }
    } else {
        desk_knob(b, kc, &ks, st, &look, c.hue);
    }
    dm.paint_drop(b, ui, resp.as_ref(), hit, s);
}

/// r48:desk — a knob's value while it is dragged, in a pill over its plate whose top's
/// middle is `at` (board 1).
fn value_pill(
    v: &mut MixerView,
    b: &mut Brush,
    s: &crate::kit::Style,
    c: &Col,
    at: egui::Pos2,
    write: impl FnOnce(&mut String),
) {
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    write(&mut buf);
    let w = (c.w - 4.0).min(34.0);
    let r = Rect::from_min_size(pos2(at.x - w * 0.5, at.y - 17.0), vec2(w, 14.0));
    b.rrect(b.snap_rect(r), 3.0, Fill::Solid(s.t.value_pill));
    look::say(
        b,
        s,
        &buf,
        r.center().x,
        r.bottom() - 2.5,
        Align2::CENTER_BOTTOM,
        w - 2.0,
        10.0,
        W::Regular,
        s.t.value_pill_text,
    );
    v.buf = buf;
}

/// The desk's knobs' style (round 43, `polish`: the owner asked the mixer's knobs and
/// faders be taken much further): the kit's knob scaled to `r`, wearing the fader caps'
/// metal — a silver machined cap, a dark pointer, the value's arc and the bipolar notch in
/// the accent — so the desk reads as one set of hardware.
fn desk_knob_style(s: &crate::kit::Style, p: &look::Pal, r: f32) -> crate::kit::Style {
    desk_knob_style_as(s, p, r, crate::kit::knob_slate::desk())
}

/// [`desk_knob_style`] in design `design`, whatever the user chose (a preview's).
fn desk_knob_style_as(
    s: &crate::kit::Style,
    p: &look::Pal,
    r: f32,
    design: crate::kit::knob_slate::DeskKnob,
) -> crate::kit::Style {
    use crate::kit::knob_slate::DeskKnob;
    let mut ks = s.scaled(s.k * r / 10.0);
    let [hi, mid, lo] = p.metal;
    // The cap's three stops, the pointer and the value's arc of the design the user chose
    // (Settings ▸ Appearance ▸ Mixer knobs; round 43, Graphite by default).
    let (cap, pointer, arc) = match design {
        DeskKnob::Graphite => (
            [
                mix(p.edge, mid, 0.62),
                mix(p.edge, lo, 0.48),
                mix(p.edge, lo, 0.30),
            ],
            mix(p.accent, p.catch, 0.45),
            p.accent,
        ),
        DeskKnob::Silver => (
            [mix(hi, p.catch, 0.25), mid, mix(lo, p.edge, 0.25)],
            p.cap_index,
            p.accent,
        ),
        DeskKnob::Console => (
            [
                mix(p.edge, mid, 0.50),
                mix(p.edge, lo, 0.36),
                mix(p.edge, lo, 0.22),
            ],
            p.ink1,
            mix(p.ink1, hi, 0.3),
        ),
        DeskKnob::Lapis => ([hi, mid, lo], p.solo, p.solo),
        // The sphere: dark, lit from above, as FL's plain knob (round 43, the look plan).
        DeskKnob::Flat => (
            [
                mix(p.edge, mid, 0.50),
                mix(p.edge, lo, 0.36),
                mix(p.edge, lo, 0.18),
            ],
            p.ink1,
            p.accent,
        ),
    };
    ks.t.cap_hi = cap[0];
    ks.t.cap_mid = cap[1];
    ks.t.cap_lo = cap[2];
    ks.t.text = pointer;
    ks.t.text_dim = arc;
    ks.t.placeholder = arc;
    ks
}

/// r45:polish — one mixer knob for a preview tile (Settings ▸ Appearance; BACKLOG §6l.G item
/// 45): the sphere (the desk's default design) as a strip's pan knob draws it, in the theme
/// `s` was made from, with `choice`'s finish and line, at `pan` (−1 … 1; give it a panned
/// value — `PREVIEW_PAN` — so the light shows), `r` its radius in points (the strips: 9
/// compact, 13 wide, 14 extra-wide). The settings are not read and not changed.
pub fn preview_knob(
    b: &mut Brush,
    c: egui::Pos2,
    s: &crate::kit::Style,
    r: f32,
    pan: f32,
    choice: crate::kit::knob_slate::KnobChoice,
    st: State,
) {
    use crate::kit::knob_slate::{self, DeskKnob, KnobFinish};
    if choice.finish == KnobFinish::Calm && s.t.system.recessed() {
        // r48:desk — Calma on its plate, within the radius asked for.
        let body = r * 0.8;
        let h = knob_calm::plate_height(body);
        let plate = Rect::from_center_size(c, vec2(h + 5.0, h) * s.k);
        knob_calm::plate(b, plate, 10.0 * s.k, s);
        let pos = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
        let look = KnobLook::new(KnobSize::Mini, pos, 0.5);
        knob_calm::paint(b, c, s, body, st, &look, Default::default());
        return;
    }
    let pal = look::Pal::of(s);
    let ks = desk_knob_style_as(s, &pal, r, DeskKnob::Flat);
    knob_slate::choice_next(choice);
    knob_slate::desk_next(DeskKnob::Flat, None);
    let pos = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
    knob::paint(b, c, &ks, st, &KnobLook::new(KnobSize::Mini, pos, 0.5));
}

/// A pan for a preview knob: far enough off the centre that its light reads (as «35 L»).
pub const PREVIEW_PAN: f32 = -0.35;

/// Paint a desk knob in the design the user chose, `hue` its strip's colour.
fn desk_knob(
    b: &mut Brush,
    kc: egui::Pos2,
    ks: &crate::kit::Style,
    st: State,
    look: &KnobLook<'_>,
    hue: Option<Color32>,
) {
    crate::kit::knob_slate::desk_next(crate::kit::knob_slate::desk(), hue);
    knob::paint(b, kc, ks, st, look);
}

/// A send's knob at its `level`, `r` its radius (round 48: plain while the desk's knobs are
/// calm, board 2).
#[allow(clippy::too_many_arguments)]
fn send_knob(
    b: &mut Brush,
    kc: egui::Pos2,
    s: &crate::kit::Style,
    ks: &crate::kit::Style,
    r: f32,
    st: State,
    dm: &DeskMod,
    level: f32,
    hue: Option<Color32>,
) {
    let look = KnobLook {
        live: dm.live,
        rings: dm.rings(),
        ..KnobLook::new(KnobSize::Mini, level, 0.0)
    };
    if knob_calm::applies(&s.t) {
        let on = knob_calm::Ground::Strip;
        knob_calm::paint_mini(b, kc, s, r.min(8.5), on, st, &look, dm.drivers());
    } else {
        desk_knob(b, kc, ks, st, &look, hue);
    }
}

/// r51:auto — a send's level as a bar in the strip's own slot, on the fader's law: 0 dB where
/// a fader has it. What drives it: a tick where it is now.
fn send_bar(b: &mut Brush, r: Rect, p: &Pal, st: State, dm: &DeskMod, level: f32) {
    let at = |level: f32| {
        if level <= 0.0 {
            0.0
        } else {
            1.0 - law::frac(cantus_core::linear_to_db(level))
        }
    };
    let track = b.snap_rect(r);
    crate::kit::baked::rrect(b, track, 2.0, p.sunk.slot);
    let fill = Rect::from_min_size(track.min, vec2(track.width() * at(level), track.height()));
    if fill.width() >= 2.0 {
        let ink = if st.disabled {
            p.ink4
        } else if st.hovered || st.active {
            mix(p.accent, p.ink1, 0.25)
        } else {
            p.accent
        };
        let ink = crate::kit::color::ensure_contrast(ink, p.sunk.slot, 3.0);
        b.rrect(b.snap_rect(fill), 2.0, Fill::Solid(ink));
    }
    if let Some(live) = dm.live {
        let x = b.snap(track.left() + track.width() * at(live));
        let tick = Rect::from_min_max(
            pos2(x - 1.0, track.top() - 2.0),
            pos2(x + 1.0, track.bottom() + 2.0),
        );
        b.rect(b.snap_rect(tick), Fill::Solid(p.auto));
    }
}

/// Pan, and beside it the width knob (option C: width left the polarity row); Compact pan
/// alone; Large with the pan's value under it ("C", "16 R").
pub(super) fn pan(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::Pan) else {
        return;
    };
    if c.vca {
        return;
    }
    let mode = pass.mode();
    // Round 43, `polish`: the knobs as large as their row holds, so their build shows
    // (were 7; 9 and 7; 11 and 9). The look plan: Wide shows one knob, the pan, plain and
    // larger; the width is Large's and the inspector's.
    // r48:desk — the calm knob at the owner's sizes (Ø28, Ø20 compact) on its plate, the
    // Large strip's value under it (ADR 0184, board 3).
    let calm = knob_calm::applies(&pass.s.t);
    // A short desk's row has no room for the plate: the socket alone, within the row.
    let full = if pass.across() {
        super::layout::ACROSS_KNOB // r51:auto
    } else if mode == WidthMode::Compact {
        10.0
    } else {
        14.0
    };
    // (With the polarity keys on it the plate is five points lower, the knob the same.)
    let plate = knob_calm::plate_height(full) - if pass.flank() { 5.0 } else { 0.0 };
    let bare = z - a < plate - 0.5;
    let (r, wr) = match (mode, calm) {
        (WidthMode::Compact, true) if bare => (8.0, 0.0),
        (WidthMode::Wide, true) if bare => (11.0, 0.0),
        (WidthMode::Xl, true) if bare => (10.0, 8.0),
        (WidthMode::Compact, true) => (full, 0.0),
        (WidthMode::Wide, true) => (14.0, 0.0),
        (WidthMode::Xl, true) => (14.0, 11.0),
        (WidthMode::Compact, false) => (9.0, 0.0),
        (WidthMode::Wide, false) => (13.0, 0.0),
        (WidthMode::Xl, false) => (14.0, 11.0),
    };
    let plate_h = knob_calm::plate_height(r).min(z - a);
    let cy = if mode == WidthMode::Xl && bare {
        a + 15.0
    } else if mode == WidthMode::Xl {
        a + plate_h * 0.5
    } else {
        (a + z) * 0.5
    };
    if calm && !bare {
        let (inset, corner) = match mode {
            WidthMode::Compact => (1.0, 8.0),
            WidthMode::Wide => (5.0, 10.0),
            WidthMode::Xl => (5.0, 11.0),
        };
        // The master's plate is as wide as a strip's, in the middle (board 4: 16 in).
        let inset = if c.master && pass.beside() {
            14.0 // r51:auto
        } else if c.master && !pass.flank() {
            inset + 11.0
        } else {
            inset
        };
        let inset = if mode == WidthMode::Compact && c.master {
            9.0
        } else {
            inset
        };
        let plate = Rect::from_min_max(
            pos2(c.x + inset, cy - plate_h * 0.5),
            pos2(c.x + c.w - 1.0 - inset, cy + plate_h * 0.5),
        );
        // r51:desk — the plate in its strip's own colour, sunk (board «Calma que se lee»;
        // was the theme's navy plate on every body).
        knob_calm::plate_in(b, plate, corner, pass.s, pass.pal.sunk.plate);
    }
    let (px, wx) = if mode == WidthMode::Xl {
        (c.x + c.w * 0.32, c.x + c.w * 0.72)
    } else {
        (c.cx(), 0.0)
    };
    knob_row(v, app, ui, b, pass, c, pos2(px, cy), r, KnobWhat::Pan);
    if mode == WidthMode::Xl {
        knob_row(v, app, ui, b, pass, c, pos2(wx, cy), wr, KnobWhat::Width);
    }
    if mode == WidthMode::Xl {
        let pan = c.sn.pan;
        v.buf.clear();
        if pan.abs() < 0.005 {
            v.buf.push('C');
        } else {
            let _ = write!(
                v.buf,
                "{:.0} {}",
                pan.abs() * 100.0,
                if pan < 0.0 { 'L' } else { 'R' }
            );
        }
        let buf = std::mem::take(&mut v.buf);
        look::say(
            b,
            pass.s,
            &buf,
            px,
            z - 1.0,
            Align2::CENTER_BOTTOM,
            c.w * 0.5,
            10.0,
            W::Regular,
            pass.pal.ink3,
        );
        v.buf = buf;
    }
}

/// Mute and solo (round 48, the owner's board 3): two letters on the strip, no box at rest;
/// on, a key filled in the state's colour (mute amber, solo green); a strip silenced by
/// another's solo keeps its M ringed faintly in the solo colour. Right-click or
/// Ctrl+click on M solos, as in FL. The arm is a dot in the head (`mixer_strip`).
pub(super) fn msr(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::MuteSolo) else {
        return;
    };
    if c.master {
        return;
    }
    let p = pass.pal;
    let sid = c.sn.id;
    let silenced = v.desk.silenced.get(c.sn.index).copied().unwrap_or(false);
    let desk = crate::kit::desk_tokens::of(&pass.s.t);
    let lit = |fill: Color32, ink: Color32| Lit {
        fill,
        ink: crate::kit::color::ensure_contrast(ink, fill, 4.5),
    };
    let r = Rect::from_min_max(pos2(c.x + 1.0, a), pos2(c.x + c.w - 1.0, z));
    let m = Seg {
        part: Part::Mute,
        face: Glyph::Letter("M"),
        on: c.sn.muted.then(|| lit(p.mute_on, desk.badge_ink)),
    };
    let so = Seg {
        part: Part::Solo,
        face: Glyph::Letter("S"),
        on: c.sn.soloed.then(|| lit(desk.badge_solo, desk.badge_ink)),
    };
    // r50:desk — the headphones of Monitor, only where a track with an audio input plays.
    let heard = v.desk.heard.get(c.sn.index).copied().flatten();
    // r51:auto — its track's own mute (the arrangement's M): the key outlined in the mute's
    // colour, not filled — filled is the strip's.
    let by_track = !c.sn.muted && v.desk.track_muted.get(c.sn.index) == Some(&true);
    let ghost = if by_track {
        Some(Mark {
            edge: crate::kit::color::ensure_contrast(p.mute_on, p.surface, 3.0),
            ink: Some(crate::kit::color::ensure_contrast(
                p.mute_on, p.surface, 4.5,
            )),
        })
    } else {
        (silenced && !c.sn.muted).then(|| Mark {
            edge: with_alpha(p.solo, 0.45),
            ink: None,
        })
    };
    let [mr, sr] = match heard {
        Some(h) => {
            let always = h == super::monitor::Heard::All(cantus_core::MonitorMode::On);
            let ph = Seg {
                part: Part::Monitor,
                face: Glyph::Heard(h, desk.badge_solo),
                on: always.then(|| lit(desk.badge_solo, desk.badge_ink)),
            };
            if pass.mode() == WidthMode::Compact && z - a >= 16.0 + super::layout::MONITOR_LINE {
                // r51:desk — Compact: M and S on their line, the headphones on their own under
                // them (three keys in 30 points touched: «MS🎧»).
                let top = Rect::from_min_max(r.min, pos2(r.right(), a + 16.0));
                let low = Rect::from_min_max(pos2(r.left(), a + 16.0), r.max);
                let [mr, sr] = keys(ui, b, pass, c, top, [m, so], ghost);
                let [pr] = keys(ui, b, pass, c, low, [ph], None);
                if let Some(pr) = pr {
                    monitor_key(v, app, ui, pass, sid, h, pr);
                }
                [mr, sr]
            } else {
                let [mr, sr, pr] = keys(ui, b, pass, c, r, [m, so, ph], ghost);
                if let Some(pr) = pr {
                    monitor_key(v, app, ui, pass, sid, h, pr);
                }
                [mr, sr]
            }
        }
        None => {
            // r51:desk — where the row holds a headphones' line, M and S stay on its first
            // line, level with the heard strips' M and S.
            let r = if pass.mode() == WidthMode::Compact
                && z - a >= 16.0 + super::layout::MONITOR_LINE
            {
                Rect::from_min_max(r.min, pos2(r.right(), a + 16.0))
            } else {
                r
            };
            keys(ui, b, pass, c, r, [m, so], ghost)
        }
    };
    let ctx = ui.ctx().clone();
    for (k, resp) in [(0, mr), (1, sr)] {
        let Some(resp) = resp else { continue };
        let target = if k == 0 {
            cantus_core::controller::MappingTarget::StripMute(sid)
        } else {
            cantus_core::controller::MappingTarget::StripSolo(sid)
        };
        crate::controllers::learn_spot_in(app, ui, resp.rect, pass.clip, target);
        let words = match k {
            0 if by_track => &v.words.mute_track,
            0 => &v.words.mute,
            _ => &v.words.solo,
        };
        if resp.hovered() {
            hint::set_text(&ctx, words, "", Caps::NONE);
        }
        let resp = resp.on_hover_text(words);
        if k == 0 && (resp.secondary_clicked() || (resp.clicked() && pass.mods.command)) {
            app.exec(Command::SetStripSolo {
                id: sid,
                soloed: !c.sn.soloed,
            });
        } else if k == 0 && resp.clicked() {
            app.exec(Command::SetStripMute {
                id: sid,
                muted: !c.sn.muted,
            });
        } else if k == 1 && resp.clicked() {
            app.exec(Command::SetStripSolo {
                id: sid,
                soloed: !c.sn.soloed,
            });
        }
    }
}

/// r50:desk — the headphones' gestures: a click goes No → Auto → Yes, a right click opens the
/// menu that names them; learnt from a controller as M and S are.
fn monitor_key(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    pass: &Pass,
    sid: StripId,
    heard: super::monitor::Heard,
    resp: egui::Response,
) {
    let target = cantus_core::controller::MappingTarget::StripMonitor(sid);
    crate::controllers::learn_spot_in(app, ui, resp.rect, pass.clip, target);
    resp.widget_info(|| {
        let words = super::monitor::tip(app.project(), sid);
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, words)
    });
    let words = if resp.hovered() {
        super::monitor::tip(app.project(), sid)
    } else {
        String::new()
    };
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            &words,
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let resp = resp.on_hover_text(words);
    if resp.secondary_clicked() {
        let at = resp
            .interact_pointer_pos()
            .unwrap_or(resp.rect.left_bottom());
        v.popups.open(super::menu::Menu::Monitor(sid), at);
    } else if resp.clicked() {
        super::monitor::set(app, sid, heard.next());
    }
}

/// r48:desk — the room a tall Compact bright head keeps for its arm, under its number.
pub(super) const ARM_BELOW: f32 = 20.0;

/// The arm (option C): a 24 × 24 dot in the strip's head beside its number — grey at rest,
/// the record red while armed — on every strip a track plays into; a click arms its tracks
/// (or disarms them when all are armed), one undo step.
pub(super) fn arm(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    if c.master || c.vca || c.empty {
        return;
    }
    if !v.desk.armable.get(c.sn.index).copied().unwrap_or(false) {
        return;
    }
    // r46:input-well - with the input well shown, its dot is the strip's arm (one key).
    if pass.row(Row::Input).is_some() {
        return;
    }
    let Some((na, _)) = pass.row(Row::Number) else {
        return;
    };
    let p = pass.pal;
    let sid = c.sn.id;
    let bright = super::head::bright();
    let compact = pass.mode() == WidthMode::Compact;
    let armed = {
        let mut on = app.project().tracks_on_strip(sid).peekable();
        on.peek().is_some() && on.all(|t| t.armed)
    };
    // r48:desk — armed, at the band's end (boards 3 and 4); a Compact strip's, not armed,
    // under its number, so a click on the number never arms it.
    let tall = pass
        .row(Row::Number)
        .is_some_and(|(a, z)| z - a > super::layout::HEAD_BAND_COMPACT + 24.0);
    let below = bright && compact && !armed && tall;
    let at = match (bright, compact) {
        _ if below => pos2(
            c.cx() - 0.5,
            na + super::layout::HEAD_BAND_COMPACT + ARM_BELOW * 0.5,
        ),
        (true, true) => pos2(c.x + c.w - 6.5, na + super::layout::HEAD_BAND_COMPACT * 0.5),
        (true, false) => pos2(c.x + c.w - 9.0, na + super::layout::HEAD_BAND * 0.5),
        (false, true) => pos2(c.cx(), na + 27.0),
        (false, false) => pos2(c.x + 12.0, na + 11.0),
    };
    let hit = if bright && !below {
        Rect::from_min_max(
            pos2(c.x + c.w - if compact { 15.5 } else { 20.5 }, na),
            pos2(c.x + c.w - 0.5, na + if compact { 22.0 } else { 24.0 }),
        )
    } else {
        Rect::from_center_size(at, vec2(24.0, if below { 20.0 } else { 24.0 }))
    };
    let resp = sense(ui, pass, hit, pid(c.id(), Part::Rec), Sense::click());
    let hot = resp.as_ref().is_some_and(|r| r.hovered());
    crate::controllers::learn_spot_in(
        app,
        ui,
        hit,
        pass.clip,
        cantus_core::controller::MappingTarget::StripArm(sid),
    );
    if let (true, Some(h)) = (bright, c.hue) {
        // Armed, the record dot ringed in the band's ink; else a ring of that ink while the
        // pointer is on the head, and nothing at rest.
        let (band, ink) = super::head::bright_band(pass.s, h);
        let (dot, ring) = if compact { (2.5, 1.0) } else { (3.2, 1.5) };
        if armed {
            b.circle(at, dot + ring, Fill::Solid(ink));
            b.circle(at, dot, Fill::Solid(p.rec));
        } else if hot || c.head_hot {
            let (under, ink) = if below {
                (p.surface, p.ink2)
            } else {
                (band, ink)
            };
            b.circle(at, dot + ring + 1.5, Fill::Solid(under));
            b.circle_stroke(
                at,
                dot + if below { 1.0 } else { 0.0 },
                1.2,
                if hot { ink } else { with_alpha(ink, 0.7) },
            );
        }
    } else if armed {
        b.circle(at, 6.0, Fill::Solid(with_alpha(p.rec, 0.25)));
        b.circle(at, 4.0, Fill::Solid(p.rec));
    } else {
        if hot {
            b.circle(at, 7.0, Fill::Solid(p.well_hi));
        }
        b.circle(at, 4.0, Fill::Solid(if hot { p.ink2 } else { p.ink3 }));
    }
    let Some(resp) = resp else {
        return;
    };
    let tip = crate::views::clips_chrome::word("rec.arm_strip_tip");
    if hot {
        hint::set_text(ui.ctx(), tip, "", Caps::NONE);
    }
    if resp.on_hover_text(tip).clicked() {
        let commands: Vec<Command> = app
            .project()
            .tracks_on_strip(sid)
            .filter(|t| t.armed == armed)
            .map(|t| Command::SetTrackArmed {
                id: t.id,
                armed: !armed,
            })
            .collect();
        if !commands.is_empty() {
            app.exec(Command::Batch {
                label_key: "cmd.set_track_armed".into(),
                commands,
            });
        }
    }
}

/// r46:input-well - the input well under the head (ADR 0176 §5, mock-up m1): the arm dot
/// (the strip's recording tracks, one undo step), and the well that opens the grouped input
/// menu — on an empty strip it makes an audio track there. A setting, off by default.
pub(super) fn input_well(app: &mut CantusApp, ui: &mut Ui, b: &mut Brush, pass: &Pass, c: &Col) {
    use crate::views::input_well::{self as well, row};
    if c.master || c.vca {
        return;
    }
    let Some((a, z)) = pass.row(Row::Input) else {
        return;
    };
    let sid = c.sn.id;
    let Some(face) = row::well_face(app, sid) else {
        return;
    };
    let r = Rect::from_min_max(pos2(c.x, a), pos2(c.x + c.w, z));
    let (dot, wr) = row::well_parts(r, pass.s);
    let dr = sense(
        ui,
        pass,
        dot.expand(3.0),
        pid(Some(sid), Part::WellArm),
        Sense::click(),
    );
    let wr_resp = sense(ui, pass, wr, pid(Some(sid), Part::Well), Sense::click());
    let hot = (
        dr.as_ref().is_some_and(|r| r.hovered()),
        wr_resp.as_ref().is_some_and(|r| r.hovered()),
    );
    row::paint_well(b, pass.s, r, &face, hot);
    row::remember_well(sid, wr);
    if hot.0 && face.armable {
        hint::set_text(
            ui.ctx(),
            crate::views::clips_chrome::word("rec.arm_strip_tip"),
            "",
            Caps::NONE,
        );
    }
    if dr.is_some_and(|r| r.clicked()) && face.armable {
        super::menu::arm_strip(app, sid);
    }
    let Some(resp) = wr_resp else {
        return;
    };
    if hot.1 {
        hint::set_text(
            ui.ctx(),
            &crate::i18n::t("input_well.input.title"),
            &crate::i18n::t(match well::of(app.project(), sid).kind {
                well::Kind::Audio => "input_well.input.tip_audio",
                well::Kind::Instrument => "input_well.input.tip_instrument",
                _ => "input_well.input.tip_empty",
            }),
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let mut pick = None;
    egui::Popup::menu(&resp)
        .frame(crate::views::clips_chrome::menu_frame())
        .show_fit(|ui| {
            if let Some(ch) = well::menu(ui, app, sid) {
                pick = Some(ch);
                ui.close();
            }
        });
    if let Some(ch) = pick {
        well::apply(app, sid, &ch);
    }
}

/// The meter's levels for a column this frame (`None`: stopped, the grooves alone).
pub(super) fn bars_of(levels: crate::kit::meter::Levels) -> Option<Bars> {
    let silent = levels
        .level
        .iter()
        .chain(levels.hold.iter())
        .all(|d| *d <= crate::kit::meter::MIN_DB);
    (!silent).then_some(Bars {
        level: levels.level,
        hold: levels.hold,
    })
}

/// The fader and, beside it, its meter on the same law (README: one tick reads both):
/// the groove, the ticks (Wide) or the scale's numbers (the master, Large), the cap at the
/// level (its centre line in the strip's colour when selected), the two bars with their
/// held peaks and the clip cell. Drag, a click in the groove, Ctrl+wheel, the arrows and
/// a double-click (0 dB) move it, as every fader.
pub(super) fn fader(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((ta, tz)) = pass.fit.travel() else {
        return;
    };
    let (top, bot) = (pass.y0 + ta, pass.y0 + tz);
    let s = pass.s;
    let p = pass.pal;
    let mode = pass.mode();
    let g = if pass.thin {
        look::geom(mode, c.master)
    } else {
        look::geom_at(pass.step, c.master)
    };
    let gx = c.x + g.groove_x;
    let sid = c.sn.id;
    if !c.vca {
        let levels = if c.master {
            v.meters
                .master(app.engine.meters().master, pass.now, pass.wave)
        } else {
            // r51:desk — left and right apart (`Meters::strip_lr`).
            let peak = app
                .engine
                .meters()
                .strip_lr
                .get(c.sn.index)
                .copied()
                .unwrap_or([0.0; 2]);
            v.meters.strip(c.sn.index, peak, pass.now, pass.wave)
        };
        let held = if c.master {
            v.meters.master_held()
        } else {
            v.meters.held(c.sn.index)
        };
        let mx = c.x + g.meter_x;
        let mr = Rect::from_min_max(
            pos2(mx, top - 8.0),
            pos2(mx + 2.0 * g.bar_w + g.gap, bot + 3.0),
        );
        if c.empty {
            // An empty strip: no meter drawn (des-mixer), its column still senses.
        } else if pass.wave {
            let w = if c.master {
                Some(v.meters.master_wave())
            } else {
                v.meters.wave(c.sn.index)
            };
            super::strip::wave(b, s, mr.with_min_y(top), w, None);
        } else {
            look::desk_meter(
                b,
                s,
                (mx, g.bar_w, g.gap),
                (top, bot),
                bars_of(levels),
                held >= 0.0,
                c.dim,
                &p,
            );
        }
        if let Some(resp) = sense(
            ui,
            pass,
            mr.expand2(vec2(2.0, 0.0)),
            pid(c.id(), Part::Meter),
            Sense::click(),
        ) {
            super::strip::meter_hint(v, ui, &resp, mr);
            if resp.clicked() {
                v.meters
                    .reset_hold(if c.master { None } else { Some(c.sn.index) });
                if !c.master {
                    super::strip::click_select(app, sid, pass.mods);
                }
            }
        }
    }
    let fr = Rect::from_min_max(
        pos2(gx - g.cap.x * 0.5 - 3.0, top - pass.fit.over),
        pos2(gx + g.cap.x * 0.5 + 3.0, bot + pass.fit.over),
    );
    // r48:desk — the scale under the hand only (board 4 draws the groove and the meter alone):
    // over the fader or its meter.
    let reading = !c.empty
        && ui.rect_contains_pointer(
            fr.union(Rect::from_min_max(
                fr.min,
                pos2(c.x + g.meter_x + 2.0 * g.bar_w + g.gap, fr.bottom()),
            ))
            .intersect(pass.clip),
        );
    // r51:desk — board «Calma que se lee»: the slot cut into the strip's own colour and the
    // scale's six ticks beside it at rest (round 48: a light line, the ticks under the hand);
    // the numbers once, on the master, at rest — and Large's strips' under the hand.
    // An empty strip's shows under the hand (board 4: at rest its number alone).
    if !c.empty || c.hot {
        look::desk_slot(b, gx, top, bot, &p);
    }
    if !c.empty {
        let len = if mode == WidthMode::Compact { 3.0 } else { 4.0 };
        let from = look::desk_ticks(b, gx, top, bot, len, &p);
        if c.master && mode != WidthMode::Compact {
            look::desk_numbers(b, s, from - 2.0, top, bot, &p);
        }
    }
    if reading && mode == WidthMode::Xl && !c.master {
        // Large: the same six numbers at 11 pt between the cap and the meter.
        look::desk_numbers(b, s, c.x + g.meter_x - 3.0, top, bot, &p);
    }
    let mut gain = c.sn.gain;
    let resp = sense(
        ui,
        pass,
        fr,
        pid(c.id(), Part::Fader),
        Sense::click_and_drag(),
    );
    let st = resp
        .as_ref()
        .map_or(State::REST, |r| State::of(r, c.chosen))
        .lit(c.chosen);
    let target = if c.master {
        cantus_core::AutoTarget::MasterGain
    } else {
        cantus_core::AutoTarget::StripGain(sid)
    };
    let dm = DeskMod::new(app, target, 1.0 - law::frac(gain), s);
    if let Some(resp) = &resp {
        if !c.master {
            touch(app, sid, resp);
        }
        let depth = dm.input(app, ui, resp);
        // A level typed (round 43, `polish`): a Ctrl+click opens a field over the cap.
        let typed = {
            let now = |b: &mut String| super::strip::write_db(b, gain, true);
            let cy = top + (bot - top) * law::frac(gain);
            let at = Rect::from_center_size(pos2(gx, cy), vec2(64.0 * s.k, 18.0 * s.k));
            let ask = super::strip::ctrl_click(resp, pass);
            super::strip::desk_typed(ui, resp, ask, at, s, &now).and_then(|w| {
                cantus_core::fx::readout::parse_readout(&w, "db")
                    .map(|db| db.clamp(cantus_core::MIN_GAIN_DB, cantus_core::MAX_GAIN_DB))
            })
        };
        if let Some(g2) =
            fader_input(v, ui, pass, resp, (top, bot), g.cap.y, gain, !depth).or(typed)
        {
            gain = g2;
            if c.master {
                app.exec_merging(
                    Command::SetMasterGain { gain_db: g2 },
                    MergeKey::of(&"master"),
                );
            } else {
                app.set_strip_gain(sid, g2);
            }
        }
        if (resp.drag_stopped() && !depth) || typed.is_some() {
            app.end_gesture();
        }
        if st.hovered {
            let words = if c.master {
                &v.words.master
            } else {
                &v.words.volume
            };
            hint::set(ui.ctx(), words, Caps::PARAM, resp.dragged(), |w| {
                super::strip::write_db(w, gain, true);
                Ok(())
            });
        }
    }
    // A VCA follower: the dashed ghost cap with its V where the VCAs put the fader, on this
    // fader's law (des-controls' sheet; `kit::automate::paint_vca_ghost`, the kit fader's).
    if let Some(off) = (!c.master)
        .then(|| v.desk.vca_offset.get(c.sn.index).copied().flatten())
        .flatten()
    {
        let ty = b.snap(top + (bot - top) * law::frac(gain + off));
        let ghost = Rect::from_center_size(pos2(gx, ty), g.cap);
        crate::kit::automate::paint_vca_ghost(b, b.snap_rect(ghost), s, p.ink3);
    }
    let cy = top + (bot - top) * law::frac(gain);
    let centre = match (c.selected, c.hue) {
        (true, Some(h)) => h,
        _ => p.ink1,
    };
    if c.empty && !st.hovered && !st.active {
        // An empty strip at rest: its groove alone (round 43, `polish`: the ghost caps
        // made a dotted row across the desk).
    } else {
        let host = if c.vca {
            crate::kit::fader::Host::Vca
        } else {
            crate::kit::fader::Host::Desk
        };
        let hot = st.hovered || st.active;
        // *Studio — line*'s is its strip's band (r48:desk); the other caps the colour as
        // the user chose it.
        let line = crate::kit::fader::cap() == crate::kit::fader::FaderCap::StudioLine;
        let hue = match c.hue {
            Some(h) if line => Some(super::head::bright_band(s, h).0),
            h => h,
        };
        look::fader_cap(b, gx, cy, g.cap, &p, centre, hot, host, hue);
    }
    if let Some(live) = dm.live {
        let ly = top + (bot - top) * (1.0 - live.clamp(0.0, 1.0));
        b.rect(
            Rect::from_min_size(pos2(gx - g.cap.x * 0.5 - 4.0, ly - 0.5), vec2(2.0, 1.0)),
            Fill::Solid(p.auto),
        );
    }
    dm.paint_drop(b, ui, resp.as_ref(), fr, s);
}

/// A fader's gestures on the desk's law: drag, a click in the groove off the cap jumps
/// there, Ctrl+wheel (1 dB a notch), the arrows (1 dB), a double-click to 0 dB.
#[allow(clippy::too_many_arguments)]
fn fader_input(
    v: &MixerView,
    ui: &Ui,
    pass: &Pass,
    resp: &egui::Response,
    (top, bot): (f32, f32),
    cap_h: f32,
    db: f32,
    drags: bool,
) -> Option<f32> {
    let fine = if pass.mods.shift { 0.2 } else { 1.0 };
    let travel = (bot - top).max(1.0);
    let (lo, hi) = (cantus_core::MIN_GAIN_DB, cantus_core::MAX_GAIN_DB);
    let start = db.clamp(lo, hi);
    let mut f = law::frac(start);
    let mut moved = false;
    if resp.dragged() {
        if drags && resp.drag_delta().y != 0.0 {
            f += resp.drag_delta().y * fine / travel;
            moved = true;
        }
    } else if resp.clicked() && !pass.mods.command {
        // (A Ctrl+click types a level instead, round 43.)
        if let Some(pp) = resp.interact_pointer_pos() {
            let cy = top + travel * f;
            if (pp.y - cy).abs() > cap_h * 0.5 + 1.0 {
                f = (pp.y - top) / travel;
                moved = true;
            }
        }
    }
    let mut value = if moved { law::db_at(f) } else { start };
    if resp.hovered() && pass.mods.command && v.ctrl_notches != 0.0 {
        value = (value + v.ctrl_notches * fine).clamp(lo, hi);
    }
    let steps = super::strip::arrows(ui, resp);
    if steps != 0 {
        value = (value + steps as f32 * fine).clamp(lo, hi);
    }
    if resp.double_clicked() {
        value = 0.0;
    }
    (value != start).then_some(value)
}

/// The level in numbers (Readout row): Regular 11 ink 2 (ink 1 selected), centred; once
/// the strip went over 0 dBFS, its peak in the clip colour on a pill until clicked. Large:
/// the level at the left, the held peak at the right. Nothing in silence (no "−∞").
pub(super) fn level(v: &mut MixerView, ui: &mut Ui, b: &mut Brush, pass: &mut Pass, c: &Col) {
    let Some((a, z)) = pass.row(Row::Readout) else {
        return;
    };
    if c.master && pass.mode() == WidthMode::Compact {
        // r51:desk — Compact's master shows its loudness here (`loudness`).
        return;
    }
    let s = pass.s;
    let p = pass.pal;
    let held = if c.master {
        v.meters.master_held()
    } else {
        v.meters.held(c.sn.index)
    };
    let col = if c.selected { p.ink1 } else { p.ink2 };
    let r = Rect::from_min_max(pos2(c.x + 4.0, a), pos2(c.x + c.w - 4.0, z));
    let large = pass.mode() == WidthMode::Xl;
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    if large && !c.vca {
        look::write_db(&mut buf, c.sn.gain);
        look::say(
            b,
            s,
            &buf,
            c.x + 6.0,
            a + 13.0,
            Align2::LEFT_BOTTOM,
            c.w * 0.5,
            11.0,
            W::Regular,
            col,
        );
        if held > crate::kit::meter::MIN_DB {
            buf.clear();
            look::write_db(&mut buf, held);
            let ink = if held > 0.0 { p.clip } else { p.ink3 };
            look::say(
                b,
                s,
                &buf,
                c.x + c.w - 6.0,
                a + 13.0,
                Align2::RIGHT_BOTTOM,
                c.w * 0.45,
                11.0,
                W::Regular,
                ink,
            );
        }
    } else if held >= 0.0 && !c.vca {
        b.rrect(
            b.snap_rect(r),
            3.0,
            Fill::Solid(mix(p.surface, p.clip, 0.22)),
        );
        look::write_db(&mut buf, held);
        look::say(
            b,
            s,
            &buf,
            c.cx(),
            a + 12.0,
            Align2::CENTER_BOTTOM,
            c.w - 8.0,
            11.0,
            W::SemiBold,
            p.clip,
        );
    } else {
        // r51:desk — the level in a well cut into the strip's own colour (board «Calma que
        // se lee»: 40 × 18, Compact the strip's width less 3 × 16), Regular 12; the master's
        // a well at the left, its held peak beside it.
        let compact = pass.mode() == WidthMode::Compact;
        let beside = pass.beside();
        let (ww, wh) = if pass.across() {
            (36.0, 16.0)
        } else if compact {
            (c.w - 3.0, 16.0)
        } else if beside || pass.roomy() {
            (44.0, 18.0)
        } else {
            (40.0, 18.0)
        };
        let cy = (a + z) * 0.5;
        let cx = if c.master && !compact && !beside {
            c.x + 6.0 + ww * 0.5
        } else {
            c.x + (c.w - 1.0) * 0.5
        };
        let well = Rect::from_center_size(pos2(cx, cy), vec2(ww, wh));
        if !c.vca {
            crate::kit::baked::rrect(b, b.snap_rect(well), 3.0, p.sunk.plate);
        }
        look::write_db_short(&mut buf, c.sn.gain, compact);
        look::say(
            b,
            s,
            &buf,
            cx,
            cy + 4.3,
            Align2::CENTER_BOTTOM,
            ww - 4.0,
            if compact { 11.0 } else { 12.0 },
            W::Regular,
            if c.vca { col } else { p.sunk.plate_text },
        );
        // (r51:auto — a docked Large's master says its peak beside the fader.)
        if c.master && !compact && !beside && held > crate::kit::meter::MIN_DB {
            buf.clear();
            look::write_db(&mut buf, held);
            look::say(
                b,
                s,
                &buf,
                well.right() + 2.0 + (c.x + c.w - well.right() - 4.0) * 0.5,
                cy + 4.0,
                Align2::CENTER_BOTTOM,
                c.x + c.w - well.right() - 4.0,
                11.0,
                W::Regular,
                p.ink2,
            );
        }
    }
    v.buf = buf;
    if let Some(resp) = sense(ui, pass, r, pid(c.id(), Part::Peak), Sense::click()) {
        if resp.hovered() {
            v.hint_buf.clear();
            look::write_db(&mut v.hint_buf, held);
            hint::set_text(ui.ctx(), &v.words.peak, &v.hint_buf, Caps::NONE);
        }
        if resp.clicked() {
            v.meters
                .reset_hold(if c.master { None } else { Some(c.sn.index) });
        }
    }
}

/// The sends (SendList row). A strip with sends: one row each — the return's name and a
/// thin bar of its level (Large: the value in dB at the right, the bar across under the
/// name); off, both in ink 4; the first free row a faint `+`; more than fit, "+n". A
/// return that only receives says who feeds it ("5 sends in"; Large: "← Clap"); a VCA,
/// how many strips it holds. Drag on a row: its level (double-click 0 dB); a click
/// switches it; Ctrl+click selects the return; right-click is the route's menu.
pub(super) fn sends(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, _)) = pass.row(Row::SendList) else {
        return;
    };
    if c.master {
        return;
    }
    if pass.mode() == WidthMode::Compact {
        compact_sends(v, app, ui, b, pass, c, a);
        return;
    }
    let s = pass.s;
    let p = pass.pal;
    let large = pass.mode() == WidthMode::Xl;
    let rows = pass.fit.send_rows.max(1);
    let beside = pass.beside();
    let rh = if beside {
        super::layout::WING_SEND
    } else {
        super::layout::send_row(pass.mode())
    };
    let count = app.project().strip(c.sn.id).map_or(0, |st| st.sends.len());
    let mut buf = std::mem::take(&mut v.buf);
    if c.vca {
        let members = v.desk.vca_marks.get(c.sn.index).map_or(0, |m| m.members);
        buf.clear();
        fill_n(&mut buf, &v.words.strips_n, members as usize);
        look::say(
            b,
            s,
            &buf,
            c.cx(),
            a + 12.0,
            Align2::CENTER_BOTTOM,
            c.w - 6.0,
            11.0, // r51:desk
            W::Regular,
            p.ink3,
        );
        v.buf = buf;
        return;
    }
    let fed = v.desk.sends_in.get(c.sn.index).copied().unwrap_or(0);
    if count == 0 && fed > 0 {
        if large || beside {
            // (r51:auto — as many of a docked Large's rows as they get, 20 apart.)
            let most = if beside {
                ((rows as f32 * rh / 20.0) as usize).min(3)
            } else {
                3
            };
            let mut k = 0;
            let id = c.sn.id;
            for (i, from) in app.project().strips.iter().enumerate() {
                if !from.sends.iter().any(|x| x.to == id) {
                    continue;
                }
                if k + 1 == most && fed as usize > most {
                    buf.clear();
                    let _ = write!(buf, "+{}", fed as usize - k);
                    look::say(
                        b,
                        s,
                        &buf,
                        c.x + c.w - 6.0,
                        a + 12.0 + k as f32 * 20.0,
                        Align2::RIGHT_BOTTOM,
                        30.0,
                        11.0, // r51:desk
                        W::SemiBold,
                        p.ink3,
                    );
                }
                if k >= most || (k + 1 == most && fed as usize > most) {
                    break;
                }
                buf.clear();
                buf.push_str("\u{2190} ");
                buf.push_str(v.desk.name(app, i));
                look::say(
                    b,
                    s,
                    &buf,
                    c.x + 6.0,
                    a + 12.0 + k as f32 * 20.0,
                    Align2::LEFT_BOTTOM,
                    c.w - 12.0,
                    11.0,
                    W::Regular,
                    p.ink3,
                );
                k += 1;
            }
        } else {
            buf.clear();
            fill_n(&mut buf, &v.words.sends_in, fed as usize);
            look::say(
                b,
                s,
                &buf,
                c.cx(),
                a + 12.0,
                Align2::CENTER_BOTTOM,
                c.w - 4.0,
                11.0, // r51:desk — 11 pt and up under the fader
                W::Regular,
                p.ink3,
            );
        }
        v.buf = buf;
        return;
    }
    v.buf = buf;
    let shown = if count > rows { rows - 1 } else { count };
    let (x0, w) = if beside {
        (c.x + 6.0, c.w - 9.0)
    } else if large {
        (c.x + 6.0, c.w - 12.0)
    } else {
        (c.x + 5.0, c.w - 10.0)
    };
    for k in 0..rows {
        let ry = a + k as f32 * rh;
        let r = Rect::from_min_max(pos2(c.x + 2.0, ry), pos2(c.x + c.w - 2.0, ry + rh));
        if k < shown {
            let Some(send) = app
                .project()
                .strip(c.sn.id)
                .and_then(|st| st.sends.get(k))
                .copied()
            else {
                continue;
            };
            send_row(v, app, ui, b, pass, c, k, send, r, x0, w);
        } else if k == shown && count > rows {
            let mut buf = std::mem::take(&mut v.buf);
            buf.clear();
            let _ = write!(buf, "+{}", count - shown);
            let resp = sense(ui, pass, r, pid(c.id(), Part::SendAdd), Sense::click());
            let hot = resp.as_ref().is_some_and(|r| r.hovered());
            look::say(
                b,
                s,
                &buf,
                x0,
                ry + rh * 0.5 + 4.0,
                Align2::LEFT_BOTTOM,
                w,
                11.0, // r51:desk
                W::SemiBold,
                if hot { p.ink2 } else { p.ink3 },
            );
            if let Some(resp) = resp {
                if hot {
                    hint::set_text(ui.ctx(), &v.words.send_more, &buf, Caps::NONE);
                }
                if resp.clicked() {
                    super::parts::open_chain(app, c.id());
                }
            }
            v.buf = buf;
        } else if k == shown && count < cantus_core::MAX_SENDS {
            let rest = Rect::from_min_max(r.min, pos2(r.right(), a + rows as f32 * rh));
            send_add(v, app, ui, b, pass, c, rest, pos2(x0 + 3.0, ry + rh * 0.5));
        }
    }
}

/// One send row (Wide and Large; the owner's choice 3): the return's name and a small knob
/// of its level at the right — the knob a driven-aware control (its automation's sign, a
/// modulator's rings); the value in dB in the name's place while the pointer is on the
/// row or drags it. Drag: the level (double-click 0 dB); a click switches the send; Ctrl+
/// click selects the return; right-click is the route's menu.
#[allow(clippy::too_many_arguments)]
fn send_row(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
    k: usize,
    send: cantus_core::Send,
    r: Rect,
    x0: f32,
    w: f32,
) {
    let s = pass.s;
    let p = pass.pal;
    let large = pass.mode() == WidthMode::Xl;
    let ctx = ui.ctx().clone();
    let id = pid(c.id(), Part::SendRow(k as u8));
    let resp = sense(ui, pass, r, id, Sense::click_and_drag());
    let hot = resp.as_ref().is_some_and(|r| r.hovered() || r.dragged());
    let to = app.project().strip_index(send.to);
    let mut level = send.level.clamp(0.0, 1.0);
    // r48:desk — as large as the row holds where the knob is the plain one, which has no
    // groove round it.
    let kr = match (large, knob_calm::applies(&s.t)) {
        (true, _) => 7.0,
        (false, true) => 6.5,
        (false, false) => 5.5,
    };
    // r51:auto — in a docked Large a send is its name and its value over a bar of its level,
    // on the fader's own law; there is no knob to point at.
    let beside = pass.beside();
    let line = if beside { r.top() + 8.0 } else { r.center().y };
    let kc = pos2(x0 + w - kr - 1.0, line);
    let ks = desk_knob_style(s, &pass.pal, kr);
    let dm = DeskMod::new(
        app,
        cantus_core::AutoTarget::Send {
            strip: c.sn.id,
            to: send.to,
        },
        level,
        &ks,
    );
    // A Ctrl+click on the knob types its level (round 43, `polish`); on the name it still
    // goes to the strip the send feeds.
    let on_knob = resp.as_ref().is_some_and(|resp| {
        resp.interact_pointer_pos().is_some_and(|pp| {
            if beside {
                pp.x > x0 + w * 0.5 || pp.y > line + 8.0
            } else {
                pp.distance(kc) <= kr + 4.0
            }
        })
    });
    if let Some(resp) = &resp {
        let depth = dm.input(app, ui, resp);
        let typed = {
            let now = |b: &mut String| super::parts::write_level(b, level);
            let at =
                Rect::from_center_size(pos2(kc.x - 22.0 * s.k, line), vec2(64.0 * s.k, 18.0 * s.k));
            let ask = super::strip::ctrl_click(resp, pass) && on_knob;
            super::strip::desk_typed(ui, resp, ask, at, s, &now)
                .and_then(|w| super::strip::parse_send(&w))
        };
        if let Some(np) = knob_input(v, ui, pass, resp, level, 1.0, !depth).or(typed) {
            level = np;
            app.set_strip_send(c.sn.id, cantus_core::Send { level: np, ..send });
        }
        if (resp.drag_stopped() && !depth) || typed.is_some() {
            app.end_gesture();
        }
    }
    let on = send.enabled;
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    // r51:auto — with room the value stands beside the name, always.
    let mut value_w = 0.0;
    if beside || pass.roomy() {
        super::parts::write_level(&mut buf, level);
        if !(beside && pass.roomy()) {
            // (Its unit where the column has room for it.)
            let bare = buf.trim_end_matches(" dB").len();
            buf.truncate(bare);
        }
        value_w = look::width_of(&ctx, s, &buf, 11.0, W::Regular) + 2.0;
        let end = if beside { x0 + w } else { kc.x - kr - 5.0 };
        look::say(
            b,
            s,
            &buf,
            end,
            line + 11.0 * 0.36,
            Align2::RIGHT_BOTTOM,
            value_w,
            11.0,
            W::Regular,
            if on { p.ink1 } else { p.ink4 },
        );
        buf.clear();
    }
    if hot && value_w == 0.0 {
        // The value in the name's place while pointed at or dragged.
        super::parts::write_level(&mut buf, level);
    } else if let Some(i) = to {
        let name = v.desk.name(app, i);
        if name.is_empty() {
            let _ = write!(buf, "{}", i + 1);
        } else {
            buf.push_str(name);
        }
    }
    // r51:desk — 11 pt and up (board «Calma que se lee»; Wide's were 10).
    let size = 11.0;
    let ink = if hot {
        p.ink1
    } else if on {
        p.ink2
    } else {
        p.ink4
    };
    look::say(
        b,
        s,
        &buf,
        x0,
        line + size * 0.36,
        Align2::LEFT_BOTTOM,
        match (beside, value_w > 0.0) {
            (true, _) => w - value_w - 3.0,
            (_, true) => w - 2.0 * kr - value_w - 9.0,
            _ => w - 2.0 * kr - 4.0,
        },
        size,
        W::Regular,
        ink,
    );
    let st = resp.as_ref().map_or(State::REST, |r| State::of(r, false));
    let st = State {
        disabled: !on,
        ..st
    };
    if beside {
        let bar = Rect::from_min_size(pos2(x0, r.top() + 18.0), vec2(w, 4.0));
        send_bar(b, bar, &p, st, &dm, level);
        dm.paint_drop(b, ui, resp.as_ref(), bar.expand(3.0), s);
    } else {
        send_knob(b, kc, s, &ks, kr, st, &dm, level, c.hue);
        dm.paint_drop(
            b,
            ui,
            resp.as_ref(),
            Rect::from_center_size(kc, vec2(2.0 * kr + 6.0, 2.0 * kr + 6.0)),
            s,
        );
    }
    let Some(resp) = resp else {
        v.buf = buf;
        return;
    };
    if hot {
        let name = to.map_or("", |i| v.desk.name(app, i));
        let tap = if send.tap.is_post() {
            &v.words.tap[0]
        } else {
            &v.words.tap[1]
        };
        hint::set(&ctx, &v.words.send_row, Caps::PARAM, resp.dragged(), |wr| {
            write!(wr, "{name} \u{b7} ")?;
            super::parts::write_level(wr, level);
            write!(wr, " \u{b7} {tap}")
        });
    }
    v.buf = buf;
    if resp.clicked() && !resp.double_clicked() {
        if pass.mods.command {
            if to.is_some() && !on_knob {
                app.select_strip(send.to);
            }
        } else {
            app.set_strip_send(
                c.sn.id,
                cantus_core::Send {
                    enabled: !on,
                    ..send
                },
            );
            app.end_gesture();
        }
    }
    if resp.secondary_clicked() {
        let at = resp.interact_pointer_pos().unwrap_or(r.left_bottom());
        let route = cantus_core::routing::Route::send(c.sn.id, send.to);
        crate::views::route_menu::open(&ctx, super::route_owner(), route, at);
    }
}

/// Compact's sends (the owner's choice 3): one dot per send (the accent while it plays, a
/// ring while it is off); a click opens its knob above the dots, a click elsewhere closes it.
fn compact_sends(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
    a: f32,
) {
    let p = pass.pal;
    // The first three sends, copied out (a send is a few numbers: nothing allocated).
    let mut sends = [None; 3];
    if let Some(st) = app.project().strip(c.sn.id) {
        for (k, x) in st.sends.iter().take(3).enumerate() {
            sends[k] = Some(*x);
        }
    }
    let n = sends.iter().flatten().count();
    if n == 0 {
        return;
    }
    let x0 = c.cx() - (n as f32 - 1.0) * 4.0;
    for (k, send) in sends.iter().flatten().enumerate() {
        let dc = pos2(x0 + k as f32 * 8.0, a + 6.0);
        let hit = Rect::from_center_size(dc, vec2(8.0, 12.0));
        let resp = sense(
            ui,
            pass,
            hit,
            pid(c.id(), Part::SendRow(k as u8)).with("dot"),
            Sense::click(),
        );
        let hot = resp.as_ref().is_some_and(|r| r.hovered());
        if send.enabled {
            b.circle(dc, if hot { 3.0 } else { 2.5 }, Fill::Solid(p.accent));
        } else {
            b.circle_stroke(dc, 2.5, b.px(), p.ink4);
        }
        if let Some(resp) = resp {
            if hot {
                hint::set_text(ui.ctx(), &v.words.send_level, "", Caps::NONE);
            }
            if resp.clicked() {
                v.send_pop = Some((c.sn.id, k));
            }
        }
    }
    // The open knob: on a raised pill above the dots.
    let Some((sid, k)) = v.send_pop.filter(|(s, _)| *s == c.sn.id) else {
        return;
    };
    let Some(send) = sends.get(k).copied().flatten() else {
        v.send_pop = None;
        return;
    };
    let pr = Rect::from_center_size(pos2(c.cx(), a - 18.0), vec2(28.0, 30.0));
    b.rrect(b.snap_rect(pr), 4.0, Fill::Solid(p.raised));
    b.rrect_stroke(b.snap_rect(pr), 4.0, b.px(), p.edge);
    let row = Rect::from_center_size(pr.center(), vec2(28.0, 28.0));
    let id = pid(Some(sid), Part::SendRow(k as u8));
    let resp = sense(ui, pass, row, id, Sense::click_and_drag());
    let s = pass.s;
    let ks = desk_knob_style(s, &pass.pal, 9.0);
    let mut level = send.level.clamp(0.0, 1.0);
    let dm = DeskMod::new(
        app,
        cantus_core::AutoTarget::Send {
            strip: sid,
            to: send.to,
        },
        level,
        &ks,
    );
    if let Some(resp) = &resp {
        let depth = dm.input(app, ui, resp);
        // A level typed (round 43, `polish`): a Ctrl+click opens a field under the pill.
        let typed = {
            let now = |b: &mut String| super::parts::write_level(b, level);
            let at = Rect::from_center_size(
                pos2(pr.center().x, pr.bottom() + 11.0 * s.k),
                vec2(64.0 * s.k, 18.0 * s.k),
            );
            let ask = super::strip::ctrl_click(resp, pass);
            super::strip::desk_typed(ui, resp, ask, at, s, &now)
                .and_then(|w| super::strip::parse_send(&w))
        };
        if let Some(np) = knob_input(v, ui, pass, resp, level, 1.0, !depth).or(typed) {
            level = np;
            app.set_strip_send(sid, cantus_core::Send { level: np, ..send });
        }
        if (resp.drag_stopped() && !depth) || typed.is_some() {
            app.end_gesture();
        }
        if resp.hovered() || resp.dragged() {
            hint::set(
                ui.ctx(),
                &v.words.send_level,
                Caps::PARAM,
                resp.dragged(),
                |w| {
                    super::parts::write_level(w, level);
                    Ok(())
                },
            );
        }
    }
    let st = resp.as_ref().map_or(State::REST, |r| State::of(r, false));
    send_knob(b, pr.center(), s, &ks, 9.0, st, &dm, level, c.hue);
    dm.paint_drop(b, ui, resp.as_ref(), row, s);
    // A press anywhere else closes it.
    let (pressed, at) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
    if pressed
        && at.is_some_and(|q| {
            !pr.expand(2.0).contains(q)
                && !Rect::from_center_size(pos2(c.cx(), a + 6.0), vec2(c.w, 12.0)).contains(q)
        })
    {
        v.send_pop = None;
    }
}

/// The first free send row: a faint `+`; a click lists the destinations (with *New return
/// ▸*), a drag from it makes a cable (as from the socket).
#[allow(clippy::too_many_arguments)]
fn send_add(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
    r: Rect,
    at: egui::Pos2,
) {
    let p = pass.pal;
    let resp = sense(
        ui,
        pass,
        r,
        pid(c.id(), Part::SendAdd),
        Sense::click_and_drag(),
    );
    let hot = resp.as_ref().is_some_and(|r| r.hovered());
    // r48:desk — under the hand only: the inserts' «+» is the one a strip shows at rest.
    if hot || c.hot {
        look::plus(b, at, if hot { p.ink2 } else { look::mark_ink(&p) });
    }
    let Some(resp) = resp else {
        return;
    };
    super::drag::source(v, app, ui, &resp, super::drag::Source::Port(c.sn.id));
    if hot {
        hint::set_text(ui.ctx(), &v.words.send_add, "", Caps::NONE);
    }
    if resp.clicked() {
        crate::views::route_menu::open_add_send(
            ui.ctx(),
            super::route_owner(),
            c.sn.id,
            pos2(r.left(), r.bottom()),
        );
    }
}

/// r48:desk — the master's short-term loudness under its meter, in the clock's gold (the
/// owner's board 4), in the row the strips list their sends in.
pub(super) fn loudness(
    v: &mut MixerView,
    app: &CantusApp,
    ui: &Ui,
    b: &mut Brush,
    pass: &Pass,
    c: &Col,
) {
    // r51:desk — Compact's in the level's row, where the strips' levels are (board
    // «Calma que se lee», `master_compact51`).
    let compact = pass.mode() == WidthMode::Compact;
    let row = if compact {
        pass.row(Row::Readout)
    } else {
        pass.row(Row::SendList)
    };
    let Some((a, z)) = row else {
        return;
    };
    let (s, p) = (pass.s, pass.pal);
    let lufs = app.engine.meters().master_loudness.short_term;
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    let heard = lufs.is_finite() && lufs > -70.0;
    if heard {
        if lufs < 0.0 {
            buf.push('\u{2212}');
        }
        let _ = write!(buf, "{:.1}", lufs.abs());
    } else {
        buf.push('\u{2014}');
    }
    let gold = crate::kit::color::ensure_contrast(
        crate::kit::desk_tokens::of(&s.t).master_band,
        p.surface,
        4.5,
    );
    let ink = if heard { gold } else { p.ink3 };
    let unit = "LUFS";
    if pass.beside() {
        // r51:auto — beside a docked Large's fader: each its name over its value.
        let held = v.meters.master_held();
        let mut peak = std::mem::take(&mut v.hint_buf);
        peak.clear();
        if held > crate::kit::meter::MIN_DB {
            look::write_db(&mut peak, held);
        }
        if peak.is_empty() {
            peak.push('\u{2014}');
        }
        let pi = if held > 0.0 { p.clip } else { p.ink1 };
        let pairs = [
            (v.words.lufs_short.as_str(), buf.as_str(), ink),
            (v.words.peak_short.as_str(), peak.as_str(), pi),
        ];
        // The two as far apart as the row lets them, 40 at most.
        let step = ((z - a) * 0.5).min(40.0);
        for (k, (word, value, ink)) in pairs.into_iter().enumerate() {
            let y = a + k as f32 * step;
            for (word, dy, size, ink) in [(word, 11.0, 11.0, p.ink2), (value, 25.0, 13.0, ink)] {
                look::say(
                    b,
                    s,
                    word,
                    c.x + 6.0,
                    y + dy,
                    Align2::LEFT_BOTTOM,
                    c.w - 6.0,
                    size,
                    W::Regular,
                    ink,
                );
            }
            if step < 28.0 {
                break;
            }
        }
        v.hint_buf = peak;
    } else if !compact && z - a >= 26.0 {
        // The value over its unit, «LUFS short-term», both 11 pt and up (r51:desk).
        for (word, y, size, w, ink) in [
            (buf.as_str(), a + 13.0, 12.0, W::Regular, ink),
            (v.words.lufs.as_str(), a + 27.0, 11.0, W::Regular, p.ink2),
        ] {
            look::say(
                b,
                s,
                word,
                c.cx(),
                y,
                Align2::CENTER_BOTTOM,
                c.w - 8.0,
                size,
                w,
                ink,
            );
        }
    } else {
        // Compact: one line, 11 pt (r51:desk; was 10 and 8).
        let vw = look::width_of(ui.ctx(), s, &buf, 11.0, W::Regular);
        let uw = look::width_of(ui.ctx(), s, unit, 11.0, W::Regular);
        let x = c.cx() - (vw + 3.0 + uw) * 0.5;
        for (word, x, size, ink) in [
            (buf.as_str(), x, 11.0, ink),
            (unit, x + vw + 3.0, 11.0, ink),
        ] {
            look::say(
                b,
                s,
                word,
                x,
                (a + z) * 0.5 + 4.0,
                Align2::LEFT_BOTTOM,
                c.w,
                size,
                W::Regular,
                ink,
            );
        }
    }
    let r = Rect::from_min_max(pos2(c.x, a), pos2(c.x + c.w, z)).intersect(pass.clip);
    if ui.rect_contains_pointer(r) {
        hint::set_text(ui.ctx(), &v.words.lufs, &buf, Caps::NONE);
    }
    v.buf = buf;
}

/// Where the strip goes (Output row). To the master it says so quietly ("Master", ink 4);
/// to a bus, the output glyph and the bus's name in ink 2; Compact, the bus's colour as a
/// dot. The master's row: "→ Out 1–2" (Large: the short-term loudness). A click lists every
/// destination.
pub(super) fn output(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    c: &Col,
) {
    let Some((a, z)) = pass.row(Row::Output) else {
        return;
    };
    if c.vca {
        return;
    }
    let s = pass.s;
    let p = pass.pal;
    let mode = pass.mode();
    let r = Rect::from_min_max(pos2(c.x + 3.0, a), pos2(c.x + c.w - 3.0, z));
    let base = a + if mode == WidthMode::Xl { 13.0 } else { 12.0 };
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    if c.master {
        if mode != WidthMode::Compact {
            out_label(
                b,
                s,
                &p,
                c,
                &v.words.out_main,
                base,
                ui.ctx(),
                pass.beside(),
            );
        }
        v.buf = buf;
        return;
    }
    let dest = c.sn.output.and_then(|o| app.project().strip_index(o));
    let lit = reach(app, pass.lit, c);
    if let Some(how) = lit {
        v.buf = buf;
        dest_tag(v, b, pass, c, how);
        buf = std::mem::take(&mut v.buf);
        buf.clear();
    }
    // r51:desk — the route always says where the strip goes, «→ Master» too (board «Calma
    // que se lee»); its sends are listed above it (were «2 routes» for a strip with sends).
    match (dest, mode) {
        _ if lit.is_some() && mode != WidthMode::Compact => {}
        (Some(i), WidthMode::Compact) => {
            let hue = v
                .desk
                .info(i)
                .and_then(|i| i.color)
                .map(crate::theme::track_color);
            let dot = hue.map_or(p.ink3, |h| p.hue(h, 0.9));
            b.circle(pos2(c.cx(), a + 6.0), 2.5, Fill::Solid(dot));
        }
        (Some(i), _) => {
            buf.push_str(v.desk.name(app, i));
            if buf.is_empty() {
                let _ = write!(buf, "{}", i + 1);
            }
            out_label(b, s, &p, c, &buf, base, ui.ctx(), pass.beside());
        }
        (None, WidthMode::Compact) => {}
        (None, _) => {
            out_label(
                b,
                s,
                &p,
                c,
                &v.words.master_short,
                base,
                ui.ctx(),
                pass.beside(),
            );
        }
    }
    v.buf = buf;
    let Some(resp) = sense(ui, pass, r, pid(c.id(), Part::Output), Sense::click()) else {
        return;
    };
    if resp.hovered() {
        v.hint_buf.clear();
        match dest {
            Some(i) => {
                let _ = write!(v.hint_buf, "{} {}", i + 1, v.desk.name(app, i));
            }
            None => v.hint_buf.push_str(&v.words.master_short),
        }
        hint::set_text(
            ui.ctx(),
            &v.words.output,
            &v.hint_buf,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if resp.clicked() || resp.secondary_clicked() {
        v.popups
            .open(Menu::Route(c.sn.id), pos2(r.left(), r.bottom()));
    }
}

/// "→ name": the output glyph (12, ink 3) and the name (Regular 10, ink 2), centred. A
/// name too long steps down to 9, then lets the glyph go before it is cut (round 44's
/// review: "→ Bus de bat…" in Spanish) — the row says what it is in its legend.
#[allow(clippy::too_many_arguments)]
fn out_label(
    b: &mut Brush,
    s: &crate::kit::Style,
    p: &Pal,
    c: &Col,
    name: &str,
    base: f32,
    ctx: &egui::Context,
    beside: bool,
) {
    // r51:desk — 11 pt (board «Calma que se lee»; were 10, then 9): a name too long lets
    // the glyph go before it is cut.
    if beside {
        // r51:auto — on the level's line, at the start of a docked Large's column.
        let x = c.x + 6.0;
        look::glyph(
            b,
            s,
            pos2(x + 4.0, base - 3.6),
            12.0,
            MGlyph::Out,
            Ink::Solid(p.ink3),
            p.surface,
        );
        look::say(
            b,
            s,
            name,
            x + 12.0,
            base,
            Align2::LEFT_BOTTOM,
            c.w - 14.0,
            11.0,
            W::Regular,
            p.ink2,
        );
        return;
    }
    let with_glyph = c.w - 14.0;
    let bare = c.w - 6.0;
    let size = 11.0;
    let w = look::width_of(ctx, s, name, size, W::Regular);
    let (glyph, room) = if w <= with_glyph {
        (true, with_glyph)
    } else {
        (false, bare)
    };
    let lw = look::width_of(ctx, s, name, size, W::Regular).min(room);
    let gw = if glyph { 12.0 } else { 0.0 };
    let x0 = c.cx() - (lw + gw) * 0.5;
    if glyph {
        look::glyph(
            b,
            s,
            pos2(x0 + 4.0, base - 3.6),
            12.0,
            MGlyph::Out,
            Ink::Solid(p.ink3),
            p.surface,
        );
    }
    look::say(
        b,
        s,
        name,
        x0 + if glyph { 11.0 } else { 0.0 },
        base,
        Align2::LEFT_BOTTOM,
        room,
        size,
        W::Regular,
        p.ink2,
    );
}

/// `template` with its "{n}" as `n`, written into `out` without allocating.
pub(super) fn fill_n(out: &mut String, template: &str, n: usize) {
    match template.split_once("{n}") {
        Some((a, z)) => {
            out.push_str(a);
            let _ = write!(out, "{n}");
            out.push_str(z);
        }
        None => out.push_str(template),
    }
}

/// How the lit strip (the one under the pointer, else the selected one) reaches strip `c`:
/// its output, a send (its level in dB) or a key into one of `c`'s inserts or into an
/// instrument playing into `c` (ADR 0154).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Reach {
    Out,
    Send(f32),
    Key,
}

pub(super) fn reach(app: &CantusApp, lit: Option<StripId>, c: &Col) -> Option<Reach> {
    let from = lit.filter(|l| *l != c.sn.id && !c.master)?;
    let p = app.project();
    let f = p.strip(from)?;
    if f.output == Some(c.sn.id) {
        return Some(Reach::Out);
    }
    if let Some(sd) = f.sends.iter().find(|x| x.to == c.sn.id) {
        let db = if sd.level <= 0.0 {
            cantus_core::MIN_GAIN_DB
        } else {
            cantus_core::linear_to_db(sd.level)
        };
        return Some(Reach::Send(db));
    }
    let keyed = p
        .strip(c.sn.id)
        .is_some_and(|me| me.effects.iter().any(|e| e.sidechain == Some(from)))
        // r41:key-wiring — or an instrument playing into it (ADR 0154).
        || p
            .tracks
            .iter()
            .any(|t| t.strip == Some(c.sn.id) && t.key() == Some(from));
    keyed.then_some(Reach::Key)
}

/// A destination of the lit strip (option C): two points of the accent over its output row,
/// and in it the route's kind — "> out", "> send −12", "> key" (Compact: the line alone).
pub(super) fn dest_tag(v: &mut MixerView, b: &mut Brush, pass: &Pass, c: &Col, how: Reach) {
    let p = pass.pal;
    // r48:desk — two points of the accent over it, in place of the outline down the whole
    // strip (the owner's board 3).
    if let Some((a, _)) = pass.row(Row::Output) {
        let r = Rect::from_min_size(pos2(c.x + 4.0, a - 3.0), vec2(c.w - 9.0, 2.0));
        let ink = crate::kit::color::ensure_contrast(p.accent, p.surface, 3.0);
        b.rrect(b.snap_rect(r), 1.0, Fill::Solid(ink));
    }
    if pass.mode() == WidthMode::Compact {
        return;
    }
    let Some((a, z)) = pass.row(Row::Output).or(pass.row(Row::Readout)) else {
        return;
    };
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    // The arrow the strip's other routes print (round 44's review: an ASCII ">" beside
    // their arrows).
    buf.push_str("\u{2192} ");
    match how {
        Reach::Out => buf.push_str(&v.words.tag_out),
        Reach::Key => buf.push_str(&v.words.tag_key),
        Reach::Send(db) => {
            buf.push_str(&v.words.tag_send);
            if db <= cantus_core::MIN_GAIN_DB + 0.01 {
                buf.push('\u{2212}');
                buf.push('\u{221e}');
            } else if db < -0.5 {
                let _ = write!(buf, "\u{2212}{:.0}", -db);
            } else {
                let _ = write!(buf, "{:+.0}", db);
            }
            // A level with its unit (round 44's review), where the strip has room for it.
            buf.push_str(" dB");
        }
    }
    let ctx = b.ctx().clone();
    // r45:polish — short of room, the word goes before the unit: "→ −16 dB" (a level keeps
    // its unit, ADR 0175 rule 5; the arrow and the lamp already say it is a send).
    if v.desk.docked {
        // r51:auto — on the desk under the arrangement every destination says it the same
        // way, at the row's own size: with the word only where the longest level fits too.
        let side = pass.beside();
        let room = c.w - if side { 9.0 } else { 8.0 };
        if let Reach::Send(_) = how {
            let (word, longest) = (&v.words.tag_send, &v.words.tag_longest);
            if look::width_of(&ctx, pass.s, longest, 11.0, W::Regular) > room {
                if let Some(at) = buf.find(word.as_str()) {
                    buf.replace_range(at..at + word.len(), "");
                }
            }
        }
        let ink = crate::kit::color::ensure_contrast(p.accent, p.surface, 4.5);
        let (x, align) = if side {
            (c.x + 6.0, Align2::LEFT_BOTTOM)
        } else {
            (c.cx(), Align2::CENTER_BOTTOM)
        };
        look::say(
            b,
            pass.s,
            &buf,
            x,
            a + 12.0,
            align,
            room,
            11.0,
            W::Regular,
            ink,
        );
        v.buf = buf;
        return;
    }
    let room = c.w - 12.0;
    let size = if look::width_of(&ctx, pass.s, &buf, 10.0, W::Regular) <= room {
        10.0
    } else {
        if look::width_of(&ctx, pass.s, &buf, 9.0, W::Regular) > room {
            if let Reach::Send(_) = how {
                let word = &v.words.tag_send;
                if let Some(at) = buf.find(word.as_str()) {
                    buf.replace_range(at..at + word.len(), "");
                }
            }
        }
        if look::width_of(&ctx, pass.s, &buf, 9.0, W::Regular) > room {
            if let Some(cut) = buf.strip_suffix(" dB").map(str::len) {
                buf.truncate(cut);
            }
        }
        9.0
    };
    let r = Rect::from_min_max(pos2(c.x + 4.0, a - 1.0), pos2(c.x + c.w - 4.0, z + 1.0));
    // r48:desk — its words alone, in the accent (no box: the owner's board 3), at 4.5:1.
    let ink = crate::kit::color::ensure_contrast(p.accent, p.surface, 4.5);
    look::say(
        b,
        pass.s,
        &buf,
        r.center().x,
        r.center().y + 3.6,
        Align2::CENTER_BOTTOM,
        r.width() - 4.0,
        size,
        W::Regular,
        ink,
    );
    v.buf = buf;
}

#[cfg(test)]
mod tests {
    /// r45:polish (ADR 0175 §4) — the mixer's sphere drawn Crisp, in every theme as the desk
    /// styles it: its outline at 3:1 on the strip and the panel, its pointer at 4.5:1 on
    /// every tone of its cap, at rest and under the hand, the light at 3:1.
    #[test]
    fn the_crisp_spheres_outline_and_pointer_read_in_every_theme() {
        use crate::kit::color::{contrast, ensure_contrast_all};
        use crate::kit::knob_slate::{crisp_caps, crisp_edge, crisp_pointer, DeskKnob};
        for (id, make) in crate::kit::appearance::PRESETS {
            let s = crate::kit::Style::new(make().kit_tokens());
            let pal = super::look::Pal::of(&s);
            for r in [9.0, 13.0, 14.0] {
                let ks = super::desk_knob_style_as(&s, &pal, r, DeskKnob::Flat);
                let t = &ks.t;
                let edge = crisp_edge(t);
                for bg in [t.strip, t.panel] {
                    let c = contrast(edge, bg);
                    assert!(c >= 2.95, "{id}: the outline at {c:.2}:1");
                }
                for pc in [
                    t.text,
                    crate::kit::knob::under_hand(&ks, crate::kit::State::HOVER)
                        .t
                        .text,
                ] {
                    let p = crisp_pointer(t, pc);
                    for cap in crisp_caps(t) {
                        let c = contrast(p, cap);
                        assert!(c >= 4.45, "{id}: the pointer at {c:.2}:1");
                    }
                }
                let arc = ensure_contrast_all(
                    crate::kit::color::mix(t.text_dim, t.placeholder, 0.25),
                    &[t.strip, t.panel],
                    3.0,
                );
                for bg in [t.strip, t.panel] {
                    assert!(contrast(arc, bg) >= 2.95, "{id}: the light");
                }
            }
        }
    }
}
