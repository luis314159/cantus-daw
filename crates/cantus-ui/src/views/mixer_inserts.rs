//! The mixer's insert panel (round 37, finish; ADR 0103 §48): FL's panel at the desk's
//! right — the selected strip's insert slots, each its number, its on lamp and the
//! effect's whole name, the empty ones named as places. A click on an insert opens its
//! editor; on an empty slot it opens the device picker on the effects. On from the
//! desk's ▾ menu (*Insert panel*). // r37:finish
//!
//! r47:inserts — no fixed number of slots (ADR 0181): the used slots and always one empty
//! slot after them, so the chain grows one slot at a time as FL's does; past the panel's
//! height the list scrolls (the wheel, a scrollbar), and a slot just filled scrolls the
//! next empty one into sight. How many empty slots show is a look choice ([`Slots`]): the
//! used ones and one (*Grow*), or ten until they fill (the panel before round 47) — or none:
//! the chain only in the inspector, and in the panel one row that says so and shows it.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{shade, with_alpha};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{led, light, with_brush, Fill, Style, Tok};
use egui::{pos2, vec2, Align2, Rect, Sense, Ui};
use serde::{Deserialize, Serialize};

/// The panel's width at 100 %.
pub const WIDTH: f32 = 196.0;
/// A slot's row.
const ROW: f32 = 22.0;
/// The slots the panel showed before round 47, kept as a look ([`Slots::Ten`]).
pub const TEN: usize = 10;

/// r47:inserts — how many slots the panel shows (ADR 0181; Settings ▸ Appearance).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slots {
    /// The used slots and one empty slot after them, which moves on as it fills (FL's; the
    /// default, the recommended pick on the owner's page).
    #[default]
    Grow,
    /// Ten slots until they fill, then one more each time (the panel before round 47).
    Ten,
    /// No slots in the panel: the chain is listed only in the inspector, and the panel says
    /// so in one row that shows the inspector (the owner's third option, 2026-12-08).
    Inspector,
}

impl Slots {
    /// In the owner's order: A, B, and the third option.
    pub const ALL: [Slots; 3] = [Slots::Grow, Slots::Ten, Slots::Inspector];

    /// The slots shown for a chain of `n` inserts: always one empty slot to fill (none when
    /// the chain is the inspector's only).
    pub fn shown(self, n: usize) -> usize {
        match self {
            Slots::Grow => n + 1,
            Slots::Ten => (n + 1).max(TEN),
            Slots::Inspector => 0,
        }
    }
}

thread_local! {
    /// Where each slot was drawn last frame (index, rect, clipped to the list): the
    /// end-to-end tests and the pictures click them as a user does.
    static DRAWN: std::cell::RefCell<Vec<(usize, Rect)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Where slot `i` (0-based) was drawn last frame, as much of it as the list showed.
pub fn slot_rect(i: usize) -> Option<Rect> {
    DRAWN.with(|d| d.borrow().iter().find(|x| x.0 == i).map(|x| x.1))
}

thread_local! {
    /// Where the *Inspector* look's row was drawn last frame.
    static NOTE: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
}

/// Where the *Inspector* look's row («3 inserts, in the inspector») was drawn last frame.
pub fn note_rect() -> Option<Rect> {
    NOTE.with(|n| n.get())
}

/// The list's scroll, in points from its top, and the chain's length it was last drawn
/// for (a slot filled scrolls the next empty one into sight).
#[derive(Copy, Clone, Debug, Default)]
struct Scroll {
    off: f32,
    n: usize,
}

/// One row of the list as laid out this frame.
struct Row {
    i: usize,
    r: Rect,
    hovered: bool,
    knob: Option<(egui::Pos2, crate::kit::State)>,
}

/// The panel in `rect`: the selected strip's inserts (the master's when none is).
pub fn panel(app: &mut CantusApp, ui: &mut Ui, rect: Rect) {
    let s = Style::current();
    let k = s.k;
    let id = app.selected_strip;
    let p = app.project();
    let host = id.unwrap_or(cantus_core::StripId::MASTER); // r45:looks
    #[allow(clippy::type_complexity)]
    let (title, effects): (String, Vec<(cantus_core::EffectId, String, bool, f32)>) = {
        let strip = id.and_then(|i| p.strip(i));
        let (name, fx) = match strip {
            Some(st) => (
                if st.name.is_empty() {
                    let n = p
                        .strips
                        .iter()
                        .position(|x| x.id == st.id)
                        .map_or(0, |i| i + 1);
                    tf("mixer.inserts.strip", &[("n", &format!("{n}"))])
                } else {
                    st.name.clone()
                },
                &st.effects,
            ),
            None => (t("kit.mixer.master"), &p.master.effects),
        };
        (
            name,
            fx.iter()
                .map(|e| (e.id, crate::history_text::effect_name(e), !e.bypass, e.mix))
                .collect(),
        )
    };
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), 28.0 * k));
    // r46:input-well - FL's panel (ADR 0176): the strip's input row under the head, its
    // output at the foot, so in and out read as one unit; the slots between.
    let row_look = super::owner_look_more::input_row(); // r47:inserts
    let in_row = id.map(|_| {
        Rect::from_min_size(
            pos2(rect.left() + 6.0 * k, head.bottom() + 6.0 * k),
            vec2(
                rect.width() - 12.0 * k,
                super::input_well::row::height(row_look) * k,
            ),
        )
    });
    let out_row = id.map(|_| {
        Rect::from_min_max(
            pos2(
                rect.left() + 6.0 * k,
                rect.bottom() - (super::input_well::row::HEIGHT + 8.0) * k,
            ),
            pos2(rect.right() - 6.0 * k, rect.bottom() - 8.0 * k),
        )
    });
    let list_top = in_row.map_or(head.bottom(), |r| r.bottom() + 6.0 * k); // r46:input-well
    let list_bottom = out_row.map_or(rect.bottom(), |r| r.top() - 6.0 * k); // r46:input-well
    let list = Rect::from_min_max(
        pos2(rect.left(), list_top + 4.0 * k),
        pos2(rect.right(), list_bottom),
    );
    // r47:inserts - as many slots as the chain needs, and one empty one; the list scrolls.
    let n = effects.len();
    let look = super::owner_look_more::insert_slots();
    let count = look.shown(n);
    let pitch = (ROW + 2.0) * k;
    let content = count as f32 * pitch;
    let over = content > list.height() + 0.5;
    let max_off = (content - list.height()).max(0.0);
    let sid = egui::Id::new(("mixer-insert-scroll", host.0));
    // A strip first seen opens at its first slot.
    let mut sc: Scroll = ui
        .data(|d| d.get_temp(sid))
        .unwrap_or(Scroll { off: 0.0, n });
    if n > sc.n {
        // A slot was filled: the next empty one comes into sight.
        let last = (n + 1) as f32 * pitch - list.height();
        sc.off = sc.off.max(last);
    }
    sc.n = n;
    if over && ui.rect_contains_pointer(list) {
        let d = ui.input(|i| i.smooth_scroll_delta.y);
        sc.off -= d;
    }
    sc.off = sc.off.clamp(0.0, max_off);
    let bar = over.then(|| {
        Rect::from_min_max(
            pos2(list.right() - 9.0 * k, list.top()),
            pos2(list.right() - 3.0 * k, list.bottom()),
        )
    });
    let row_right = if over {
        list.right() - 11.0 * k
    } else {
        list.right() - 6.0 * k
    };
    let mut clicked = None;
    let mut rows: Vec<Row> = Vec::with_capacity(count.min(64));
    let mut mixes = Vec::new(); // r45:looks
    let mut ends = false; // r45:looks
    let mut learn = None; // r45:looks
    let mut drawn = Vec::with_capacity(count.min(64));
    for i in 0..count {
        let r = Rect::from_min_max(
            pos2(
                list.left() + 6.0 * k,
                list.top() + i as f32 * pitch - sc.off,
            ),
            pos2(row_right, list.top() + i as f32 * pitch - sc.off + ROW * k),
        );
        if r.bottom() <= list.top() || r.top() >= list.bottom() {
            continue;
        }
        let seen = r.intersect(list);
        drawn.push((i, seen));
        let resp = ui.interact(
            seen,
            egui::Id::new(("mixer-insert-slot", i)),
            Sense::click(),
        );
        // r45:looks - the mix knob before the lamp (ADR 0177 section 1): one drag, one step.
        let knob = effects
            .get(i)
            .filter(|_| super::mixer::mixknob::shown())
            .filter(|_| list.contains(pos2(r.right() - 28.0 * k, r.center().y)))
            .map(|fx| {
                let c = pos2(r.right() - 28.0 * k, r.center().y);
                let kr = super::mixer::mixknob::interact(
                    ui,
                    egui::Id::new(("mixer-insert-mix", fx.0)),
                    c,
                    k,
                );
                if let Some(mix) = super::mixer::mixknob::gesture(ui, &kr, fx.3) {
                    mixes.push((fx.0, mix, kr.dragged()));
                }
                if kr.drag_stopped() {
                    ends = true;
                }
                if kr.hovered() {
                    let mut v = String::new();
                    super::mixer::mixknob::write(&mut v, fx.3);
                    crate::kit::hint::set_text(
                        ui.ctx(),
                        &t("effect.mix"),
                        &v,
                        crate::kit::hint::Caps::NONE,
                    );
                }
                let target = crate::controllers::slot_learn_target(fx.0, 1);
                if crate::controllers::learn_spot_view(app, ui, kr.rect, ui.clip_rect(), &target) {
                    learn = Some(target);
                }
                (c, crate::kit::State::of(&kr, false))
            });
        if resp.clicked() {
            clicked = Some(i);
        }
        if resp.hovered() {
            let tip = match effects.get(i) {
                Some((_, name, _, _)) => name.clone(),
                None => t("inserts.empty_tip"),
            };
            crate::kit::hint::set_text(ui.ctx(), &tip, "", crate::kit::hint::Caps::NONE);
        }
        rows.push(Row {
            i,
            r,
            hovered: resp.hovered(),
            knob,
        });
    }
    DRAWN.with(|d| *d.borrow_mut() = drawn);
    let grow = look == Slots::Grow;
    // The *Inspector* look: one row where the slots begin, saying how many inserts there are
    // and where; a click shows the inspector.
    let note = (look == Slots::Inspector).then(|| {
        let r = Rect::from_min_max(
            pos2(list.left() + 6.0 * k, list.top()),
            pos2(list.right() - 6.0 * k, list.top() + ROW * k),
        );
        let resp = ui.interact(r, egui::Id::new("mixer-insert-inspector"), Sense::click());
        if resp.hovered() {
            crate::kit::hint::set_text(
                ui.ctx(),
                &t("inserts.in_inspector.tip"),
                "",
                crate::kit::hint::Caps::NONE,
            );
        }
        (r, resp.hovered(), resp.clicked())
    });
    NOTE.with(|c| c.set(note.map(|x| x.0)));
    let painter = ui.painter().clone();
    with_brush(&painter, |b| {
        b.register(
            rect,
            "mixer_inserts",
            &[Tok::Panel, Tok::Text, Tok::Led],
            &[],
        );
        let m = light::Material::of(&s.t);
        b.rect(b.snap_rect(rect), Fill::Solid(s.t.panel));
        light::recess(
            b,
            rect.shrink(2.0 * k),
            s.r(4.0),
            shade(s.t.panel, -0.03),
            &m,
            1.0,
            k,
        );
        let _ = text::paint(
            b,
            head.shrink2(vec2(10.0 * k, 0.0)),
            &Text::key("mixer.inserts.title", Role::Section, s.t.label).align(Align2::LEFT_CENTER),
            s.tk(),
        );
        let _ = text::paint(
            b,
            head.shrink2(vec2(10.0 * k, 0.0)),
            &Text::new(&title, Role::Label, s.t.text)
                .align(Align2::RIGHT_CENTER)
                .policy(Policy::Elide(Elide::Middle)),
            s.tk(),
        );
        b.hline(
            rect.left() + 6.0 * k,
            rect.right() - 6.0 * k,
            head.bottom(),
            b.px(),
            shade(s.t.panel, -0.15),
        );
    });
    // r47:inserts - the slots, clipped to the list so a scrolled one never covers the rows
    // above or below it.
    let clipped = painter.with_clip_rect(list.intersect(painter.clip_rect()));
    with_brush(&clipped, |b| {
        let m = light::Material::of(&s.t);
        for row in &rows {
            let (i, r) = (row.i, row.r);
            let filled = effects.get(i);
            let base = if filled.is_some() {
                shade(s.t.panel_raised, if s.t.dark { 0.0 } else { -0.02 })
            } else {
                shade(s.t.panel, -0.015)
            };
            if filled.is_some() || row.hovered {
                light::chip(b, r, s.r(3.0), base, &m, row.hovered);
            }
            let num = Rect::from_min_size(r.min, vec2(20.0 * k, r.height()));
            let _ = text::paint(
                b,
                num,
                &Text::new(&format!("{}", i + 1), Role::Label, s.t.text_dim)
                    .align(Align2::CENTER_CENTER),
                s.tk(),
            );
            let name_r = Rect::from_min_max(pos2(num.right() + 4.0 * k, r.top()), r.max);
            match filled {
                Some((_, name, on, mix)) => {
                    let c = pos2(r.right() - 10.0 * k, r.center().y);
                    led::paint(b, c, 8.0 * k, *on, &s, Tok::Led, Tok::Well, 1.0);
                    // r45:looks - the mix knob, and off 100 % its value before it.
                    let mut name_end = r.right() - 20.0 * k;
                    if let Some((kc, st)) = row.knob {
                        super::mixer::mixknob::paint(b, &s, kc, k, *mix, st, s.t.highlight, base);
                        name_end = kc.x - 12.0 * k;
                        if super::mixer::mixknob::off_full(*mix) {
                            let mut v = String::new();
                            super::mixer::mixknob::write(&mut v, *mix);
                            let at = Rect::from_min_max(
                                pos2(name_end - 34.0 * k, r.top()),
                                pos2(name_end, r.bottom()),
                            );
                            let _ = text::paint(
                                b,
                                at,
                                &Text::new(&v, Role::Label, s.t.text_dim)
                                    .align(Align2::RIGHT_CENTER),
                                s.tk(),
                            );
                            name_end -= 38.0 * k;
                        }
                    }
                    let _ = text::paint(
                        b,
                        name_r.with_max_x(name_end),
                        &Text::new(name, Role::Body, if *on { s.t.text } else { s.t.text_dim })
                            .align(Align2::LEFT_CENTER)
                            .policy(Policy::Elide(Elide::End)),
                        s.tk(),
                    );
                }
                // r47:inserts - the one slot to fill next: a plus and its words (Grow); in the
                // ten-slot look every empty slot is a place named by its number, as before.
                None if grow => {
                    let ink = if row.hovered {
                        s.t.text
                    } else {
                        with_alpha(s.t.text_dim, 0.85)
                    };
                    let g = pos2(name_r.left() + 5.0 * k, r.center().y);
                    let arm = 3.5 * k;
                    b.hline(g.x - arm, g.x + arm, g.y, 1.2 * k, ink);
                    b.vline(g.x, g.y - arm, g.y + arm, 1.2 * k, ink);
                    let _ = text::paint(
                        b,
                        name_r.with_min_x(name_r.left() + 14.0 * k),
                        &Text::key("inserts.add", Role::Placeholder, ink)
                            .align(Align2::LEFT_CENTER)
                            .policy(Policy::Elide(Elide::End)),
                        s.tk(),
                    );
                }
                None => {
                    let _ = text::paint(
                        b,
                        name_r,
                        &Text::new(
                            &tf("mixer.inserts.slot", &[("n", &format!("{}", i + 1))]),
                            Role::Placeholder,
                            with_alpha(s.t.text_dim, 0.7),
                        )
                        .align(Align2::LEFT_CENTER),
                        s.tk(),
                    );
                }
            }
        }
    });
    if let Some((r, hovered, _)) = note {
        let words = match n {
            0 => t("inserts.in_inspector.none"),
            1 => t("inserts.in_inspector.one"),
            _ => tf("inserts.in_inspector.many", &[("n", &format!("{n}"))]),
        };
        with_brush(&painter, |b| {
            let m = light::Material::of(&s.t);
            let base = shade(s.t.panel, -0.015);
            light::chip(b, r, s.r(3.0), base, &m, hovered);
            let ink = if hovered { s.t.text } else { s.t.text_dim };
            let _ = text::paint(
                b,
                r.shrink2(vec2(8.0 * k, 0.0)),
                &Text::new(&words, Role::Body, ink).align(Align2::LEFT_CENTER),
                s.tk(),
            );
            // The way there: a chevron at the row's end.
            let c = pos2(r.right() - 9.0 * k, r.center().y);
            let a = 3.0 * k;
            b.segment(
                pos2(c.x - a * 0.5, c.y - a),
                pos2(c.x + a * 0.5, c.y),
                1.2 * k,
                ink,
                false,
            );
            b.segment(
                pos2(c.x + a * 0.5, c.y),
                pos2(c.x - a * 0.5, c.y + a),
                1.2 * k,
                ink,
                false,
            );
        });
    }
    // r47:inserts - the scrollbar over the slots (a drag moves the list next frame).
    if let Some(br) = bar {
        let mut start = sc.off / content.max(1.0);
        let len = list.height() / content.max(1.0);
        let _ = crate::kit::widgets::scrollbar(
            ui,
            br,
            egui::Id::new(("mixer-insert-bar", host.0)),
            &mut start,
            len,
        );
        sc.off = (start * content).clamp(0.0, max_off);
    }
    ui.data_mut(|d| d.insert_temp(sid, sc));
    // r46:input-well - the input row and the output, over the panel's ground.
    if let (Some(strip), Some(ir), Some(or)) = (id, in_row, out_row) {
        let (got, out) = with_brush(&painter, |b| {
            b.hline(
                rect.left() + 6.0 * k,
                rect.right() - 6.0 * k,
                ir.bottom() + 5.0 * k,
                b.px(),
                shade(s.t.panel, -0.15),
            );
            b.hline(
                rect.left() + 6.0 * k,
                rect.right() - 6.0 * k,
                or.top() - 5.0 * k,
                b.px(),
                shade(s.t.panel, -0.15),
            );
            let got = super::input_well::row::show(ui, b, &s, app, strip, ir, "insert-panel");
            let out = super::input_well::row::output(ui, b, &s, app, strip, or, "insert-panel");
            (got, out)
        });
        super::input_well::row::act(app, strip, got);
        if let Some(cmd) = out {
            app.exec(cmd);
        }
    }
    // r45:looks - the knobs' gestures, merged on the mini view's key: a drag is one step.
    for (fx, mix, dragging) in mixes {
        app.exec_merging(
            cantus_core::Command::SetEffectMix {
                strip: host,
                effect: fx,
                mix,
            },
            cantus_core::MergeKey::of(&("fxmix", fx.0)),
        );
        if !dragging {
            app.end_gesture();
        }
    }
    if ends {
        app.end_gesture();
    }
    if let Some(target) = learn {
        app.learn_target(target);
    }
    // r47:inserts - an insert opens its editor; an empty slot opens the device picker on
    // the effects, and what is picked lands at the chain's end (the empty slot).
    if note.is_some_and(|x| x.2) {
        app.show_pane(super::workspace::Pane::Inspector);
    }
    if let Some(i) = clicked {
        match effects.get(i) {
            Some((fx, _, _, _)) => app.open_effect_editor(host, *fx),
            None => app.open_picker(crate::picker::PickPurpose::AddEffect { strip: host }),
        }
    }
}
