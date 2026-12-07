//! The mixer's insert panel (round 37, finish; ADR 0103 §48): FL's panel at the desk's
//! right — the selected strip's ten insert slots, each its number, its on lamp and the
//! effect's whole name, the empty ones named as places. A click on an insert opens its
//! editor; on an empty slot it opens the inspector, where inserts are added. On from the
//! desk's ▾ menu (*Insert panel*). // r37:finish

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{shade, with_alpha};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{led, light, with_brush, Fill, Style, Tok};
use cantus_core::MAX_INSERTS;
use egui::{pos2, vec2, Align2, Rect, Sense, Ui};

/// The panel's width at 100 %.
pub const WIDTH: f32 = 196.0;
/// A slot's row.
const ROW: f32 = 22.0;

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
    let in_row = id.map(|_| {
        Rect::from_min_size(
            pos2(rect.left() + 6.0 * k, head.bottom() + 6.0 * k),
            vec2(rect.width() - 12.0 * k, super::input_well::row::HEIGHT * k),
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
    let mut clicked = None;
    let mut rows = Vec::with_capacity(MAX_INSERTS);
    let mut mixes = Vec::new(); // r45:looks
    let mut ends = false; // r45:looks
    let mut learn = None; // r45:looks
    for i in 0..MAX_INSERTS {
        let r = Rect::from_min_size(
            pos2(
                list.left() + 6.0 * k,
                list.top() + i as f32 * (ROW + 2.0) * k,
            ),
            vec2(list.width() - 12.0 * k, ROW * k),
        );
        if r.bottom() > list.bottom() {
            break;
        }
        let resp = ui.interact(r, egui::Id::new(("mixer-insert-slot", i)), Sense::click());
        // r45:looks - the mix knob before the lamp (ADR 0177 section 1): one drag, one step.
        let knob = effects
            .get(i)
            .filter(|_| super::mixer::mixknob::shown())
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
                None => t("mixer.inserts.empty_tip"),
            };
            crate::kit::hint::set_text(ui.ctx(), &tip, "", crate::kit::hint::Caps::NONE);
        }
        rows.push((r, resp.hovered(), knob));
    }
    with_brush(ui.painter(), |b| {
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
        for (i, (r, hovered, knob)) in rows.iter().enumerate() {
            let filled = effects.get(i);
            let base = if filled.is_some() {
                shade(s.t.panel_raised, if s.t.dark { 0.0 } else { -0.02 })
            } else {
                shade(s.t.panel, -0.015)
            };
            if filled.is_some() || *hovered {
                light::chip(b, *r, s.r(3.0), base, &m, *hovered);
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
                    if let Some((kc, st)) = knob {
                        super::mixer::mixknob::paint(b, &s, *kc, k, *mix, *st, s.t.highlight, base);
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
    // r46:input-well - the input row and the output, over the panel's ground.
    if let (Some(strip), Some(ir), Some(or)) = (id, in_row, out_row) {
        let painter = ui.painter().clone();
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
    if let Some(i) = clicked {
        match (id, effects.get(i)) {
            (Some(strip), Some((fx, _, _, _))) => app.open_effect_editor(strip, *fx),
            _ => app.show_pane(crate::views::workspace::Pane::Inspector),
        }
    }
}
