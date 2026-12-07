//! r46:input-well — the input row (ADR 0176 §1): the **pickup** (record before or after the
//! effects), the **input** (the grouped menu, the input's level along the well's foot while
//! armed) and the **delay compensation** (a clock and the strip's plug-in delay), read as one
//! unit. Painted by the insert panel and by the inspector's channel sheet; the strip's own
//! well is `well`.

use super::{Choice, Kind, StripInput};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::hint::{self, Caps};
use crate::kit::{Brush, Fill, State, Style};
use crate::views::inspector::look::{self as ilook, Lead};
use crate::views::mixer::look::{self, Pal, W};
use cantus_core::rec_tap::RecordTap;
use cantus_core::StripId;
use egui::{pos2, vec2, Align2, Color32, Id, Pos2, Rect, Sense, Ui};

thread_local! {
    /// Where each row's parts were drawn last frame, by (salt, part, strip): the shots and
    /// the end-to-end tests click them as a user does.
    static DRAWN: std::cell::RefCell<Vec<(&'static str, &'static str, StripId, Rect)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn remember(salt: &'static str, part: &'static str, strip: StripId, r: Rect) {
    DRAWN.with(|d| {
        let mut d = d.borrow_mut();
        d.retain(|(a, b, s, _)| !(*a == salt && *b == part && *s == strip));
        if d.len() > 512 {
            d.clear();
        }
        d.push((salt, part, strip, r));
    });
}

/// Where a strip's well was drawn (the desk's, salted `desk`).
pub fn remember_well(strip: StripId, r: Rect) {
    remember("desk", "well", strip, r);
}

/// Where `part` (`pickup`, `input`, `delay`, `output`, `well`) of `strip`'s row salted
/// `salt` was drawn last frame.
pub fn drawn(salt: &str, part: &str, strip: StripId) -> Option<Rect> {
    DRAWN.with(|d| {
        d.borrow()
            .iter()
            .find(|(a, b, s, _)| *a == salt && *b == part && *s == strip)
            .map(|x| x.3)
    })
}

/// The row's height at 100 %.
pub const HEIGHT: f32 = 24.0;
/// The clock's part: the glyph and *00.0 ms*.
const CLOCK_W: f32 = 58.0;

/// Where the row's three parts are.
#[derive(Copy, Clone, Debug)]
pub struct Parts {
    pub pickup: Rect,
    pub field: Rect,
    pub clock: Rect,
}

/// Lay the row out in `r`: the pickup a square at its left, the clock at its right, the
/// input menu between.
pub fn parts(r: Rect, s: &Style) -> Parts {
    let gap = s.s(4.0);
    let pickup = Rect::from_min_size(r.min, vec2(r.height() + s.s(4.0), r.height()));
    let clock = Rect::from_min_max(pos2(r.right() - s.s(CLOCK_W), r.top()), r.max);
    let field = Rect::from_min_max(
        pos2(pickup.right() + gap, r.top()),
        pos2(clock.left() - gap, r.bottom()),
    );
    Parts {
        pickup,
        field,
        clock,
    }
}

/// The pickup's glyph: the signal as a line through the effects (a box), and the take's dot
/// where it is tapped — before the box, or after it. `rec` lights the dot while armed.
pub fn pickup_glyph(b: &mut Brush, s: &Style, r: Rect, after: bool, ink: Color32, dot: Color32) {
    let c = r.center();
    let w = r.width().min(r.height() * 1.4);
    let (l, rr) = (c.x - w * 0.40, c.x + w * 0.40);
    b.hline(l, rr, c.y, s.s(1.2), ink);
    let bx = Rect::from_center_size(c, vec2(w * 0.34, r.height() * 0.40));
    let bx = b.snap_rect(bx);
    b.rrect(bx, s.s(1.5), Fill::Solid(ink));
    let x = if after {
        c.x + w * 0.31
    } else {
        c.x - w * 0.31
    };
    b.circle(pos2(x, c.y), s.s(3.0), Fill::Solid(dot));
}

/// A clock: a ring and two hands.
pub fn clock_glyph(b: &mut Brush, s: &Style, c: Pos2, r: f32, ink: Color32) {
    b.circle_stroke(c, r, s.s(1.2), ink);
    b.polyline(
        &[
            pos2(c.x, c.y - r * 0.62),
            c,
            pos2(c.x + r * 0.5, c.y + r * 0.18),
        ],
        s.s(1.2),
        ink,
    );
}

/// The strip's delay compensation in frames: its inserts' own delay, and what it waits for
/// (`Meters::strip_own`, `strip_wait`).
pub fn delay_frames(app: &CantusApp, strip: StripId) -> (u32, u32) {
    let Some(i) = app.project().strip_index(strip) else {
        return (0, 0);
    };
    let m = app.engine.meters();
    if i >= m.strip_count {
        return (0, 0);
    }
    (
        m.strip_own.get(i).copied().unwrap_or(0),
        m.strip_wait.get(i).copied().unwrap_or(0),
    )
}

fn ms(app: &CantusApp, frames: i64) -> f64 {
    frames as f64 * 1000.0 / (app.engine.sample_rate as f64).max(1.0)
}

/// What the row asked for this frame.
#[derive(Clone, Debug, Default)]
pub struct Out {
    pub pick: Option<Choice>,
    /// The pickup was clicked: before ↔ after.
    pub flip: bool,
}

/// The row for `strip` in `rect`, sensed with ids salted by `salt` (the panel's and the
/// inspector's rows are separate widgets).
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    b: &mut Brush,
    s: &Style,
    app: &CantusApp,
    strip: StripId,
    rect: Rect,
    salt: &'static str,
) -> Out {
    let here = super::of(app.project(), strip);
    let pal = Pal::of(s);
    let p = parts(rect, s);
    let mut out = Out::default();
    let never = here.kind == Kind::Never;

    // The pickup.
    remember(salt, "pickup", strip, p.pickup);
    let pr = ui.interact(p.pickup, Id::new((salt, "pickup", strip)), Sense::click());
    let has = here.track.is_some();
    let st = State {
        disabled: !has,
        ..State::of(&pr, false)
    };
    ilook::field(b, s, p.pickup, st, Lead::None, "", "", false);
    let after = here.tap == RecordTap::AfterFx;
    let ink = if !has {
        pal.ink4
    } else if pr.hovered() {
        pal.ink1
    } else {
        pal.ink2
    };
    let dot = if here.armed {
        pal.rec
    } else if has {
        pal.ink1
    } else {
        pal.ink4
    };
    pickup_glyph(b, s, p.pickup.shrink(s.s(3.0)), after, ink, dot);
    if pr.hovered() && !never {
        let (a, bb) = if !has {
            (t("input_well.pickup.title"), t("input_well.pickup.none"))
        } else if after {
            (
                t("input_well.pickup.after"),
                t("input_well.pickup.to_before"),
            )
        } else {
            (
                t("input_well.pickup.before"),
                t("input_well.pickup.to_after"),
            )
        };
        hint::set_text(ui.ctx(), &a, &bb, Caps::NONE);
    }
    if pr.clicked() && has {
        out.flip = true;
    }

    // The input.
    remember(salt, "input", strip, p.field);
    let fr = ui.interact(p.field, Id::new((salt, "input", strip)), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&fr));
    let mut value = String::new();
    let detail = match (&here.input, here.kind) {
        (Some(i), _) => {
            crate::record_session::input_label(i, &mut value);
            String::new()
        }
        (None, Kind::Never) => String::new(),
        (None, _) => t("input_well.menu.none"),
    };
    let st = if never {
        State::DISABLED
    } else {
        State::of(&fr, open)
    };
    ilook::field(
        b,
        s,
        p.field,
        st,
        Lead::Mixer(crate::kit::glyph_mixer::MGlyph::Into),
        &value,
        &detail,
        !never,
    );
    if let (Some(i), true) = (&here.input, here.armed) {
        level(b, &pal, app, i, p.field);
    }
    if fr.hovered() && !never {
        hint::set_text(
            ui.ctx(),
            &t("input_well.input.title"),
            &input_tip(&here),
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if !never {
        egui::Popup::menu(&fr)
            .frame(crate::views::clips_chrome::menu_frame())
            .show(|ui| {
                if let Some(c) = super::menu(ui, app, strip) {
                    out.pick = Some(c);
                    ui.close();
                }
            });
    }

    // The delay compensation.
    remember(salt, "delay", strip, p.clock);
    let cr = ui.interact(p.clock, Id::new((salt, "delay", strip)), Sense::hover());
    let (own, wait) = if never {
        (0, 0)
    } else {
        delay_frames(app, strip)
    };
    let own_ms = ms(app, i64::from(own));
    let cink = if own > 0 { pal.auto } else { pal.ink3 };
    let cy = p.clock.center().y;
    clock_glyph(b, s, pos2(p.clock.left() + s.s(8.0), cy), s.s(5.5), cink);
    let text = format!("{own_ms:.1} ms");
    look::say(
        b,
        s,
        &text,
        p.clock.right(),
        cy + 4.0,
        Align2::RIGHT_BOTTOM,
        p.clock.width() - s.s(18.0),
        11.0,
        W::Regular,
        if own > 0 { pal.ink1 } else { pal.ink3 },
    );
    if cr.hovered() && !never {
        let lat = app.engine.record_latency();
        let take = lat.total()
            + if here.tap == RecordTap::AfterFx {
                i64::from(own) + i64::from(wait)
            } else {
                0
            };
        let body = tf(
            "input_well.delay.tip",
            &[
                ("own", &format!("{own_ms:.1}")),
                ("wait", &format!("{:.1}", ms(app, i64::from(wait)))),
                ("take", &format!("{:.1}", ms(app, take))),
            ],
        );
        hint::set_text(ui.ctx(), &t("input_well.delay.title"), &body, Caps::NONE);
    }
    out
}

/// The tip under the input: what a pick does here.
fn input_tip(here: &StripInput) -> String {
    t(match here.kind {
        Kind::Audio => "input_well.input.tip_audio",
        Kind::Instrument => "input_well.input.tip_instrument",
        _ => "input_well.input.tip_empty",
    })
}

/// The input's level along the field's foot (the inspector's recording row's).
pub(crate) fn level(
    b: &mut Brush,
    pal: &Pal,
    app: &CantusApp,
    i: &cantus_core::TrackInput,
    r: Rect,
) {
    let v = app.input_level(i);
    let pos = ((cantus_core::linear_to_db(v) + 60.0) / 60.0).clamp(0.0, 1.0);
    if pos <= 0.0 {
        return;
    }
    let lane = Rect::from_min_max(
        pos2(r.left() + 3.0, r.bottom() - 4.0),
        pos2(r.right() - 3.0, r.bottom() - 2.0),
    );
    let c = if pos > 0.97 {
        pal.clip
    } else if pos > 0.85 {
        pal.meter_hi
    } else {
        pal.meter_lo
    };
    b.rect(
        Rect::from_min_max(
            lane.min,
            pos2(lane.left() + lane.width() * pos, lane.bottom()),
        ),
        Fill::Solid(c),
    );
}

/// Act on what the row asked for: the pick (one undo step, or the routing window), the
/// pickup's flip (one undo step).
pub fn act(app: &mut CantusApp, strip: StripId, out: Out) {
    if let Some(c) = out.pick {
        super::apply(app, strip, &c);
    }
    if out.flip {
        if let Some(cmd) = super::pickup_command(app.project(), strip) {
            app.exec(cmd);
        }
    }
}

/// The strip's output at the insert panel's foot (FL's): where it goes, a list of the
/// master and every strip it may go to. The command picked, if any (one undo step).
pub fn output(
    ui: &mut Ui,
    b: &mut Brush,
    s: &Style,
    app: &CantusApp,
    strip: StripId,
    rect: Rect,
    salt: &'static str,
) -> Option<cantus_core::Command> {
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let p = app.project();
    let current = p.strip(strip)?.output;
    remember(salt, "output", strip, rect);
    let r = ui.interact(rect, Id::new((salt, "output", strip)), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
    let value = match current {
        Some(o) => crate::views::route_menu::strip_label(app, o),
        None => t("mixer.look.master"),
    };
    ilook::field(
        b,
        s,
        rect,
        State::of(&r, open),
        Lead::Mixer(crate::kit::glyph_mixer::MGlyph::Out),
        &value,
        "",
        true,
    );
    if r.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("input_well.output.title"),
            &t("input_well.output.tip"),
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let mut picked = None;
    egui::Popup::menu(&r)
        .frame(crate::views::clips_chrome::menu_frame())
        .show(|ui| {
            // Built while the list shows, never before (the desk's rule).
            let targets: Vec<(Option<StripId>, String)> =
                std::iter::once((None, t("mixer.look.master")))
                    .chain(
                        p.strips
                            .iter()
                            .filter(|x| {
                                x.id != strip
                                    && x.on_desk()
                                    && !p.is_vca(x.id)
                                    && !p.routing_would_cycle(strip, Some(x.id))
                            })
                            .map(|x| {
                                (Some(x.id), crate::views::route_menu::strip_label(app, x.id))
                            }),
                    )
                    .collect();
            let mut items = vec![Item::Band(Src::Key("mixer.menu.output"))];
            items.extend(targets.iter().map(|(id, name)| Item::Action {
                label: Src::Str(name),
                check: Check::Radio(*id == current),
                shortcut: None,
                submenu: false,
                enabled: true,
            }));
            if let Some(i) = crate::kit::widgets::menu_list(ui, &items, 180.0).1.clicked {
                if let Some((to, _)) = i.checked_sub(1).and_then(|i| targets.get(i)) {
                    if *to != current {
                        picked = Some(cantus_core::Command::SetStripOutput {
                            id: strip,
                            output: *to,
                        });
                    }
                }
                ui.close();
            }
        });
    picked
}

/// What a strip's well shows (ADR 0176 §5, mock-up m1).
#[derive(Clone, Debug, PartialEq)]
pub struct WellFace {
    /// *In 1*, *In 1-2*, the channel's name; *—* on an instrument's strip; *+ In* on an
    /// empty one.
    pub text: String,
    /// The text is a placeholder (*—*, *+ In*): the quiet ink.
    pub quiet: bool,
    /// Something on the strip can be armed (a recording track).
    pub armable: bool,
    pub armed: bool,
    /// The input's level, 0…1 on the meter's scale, while armed.
    pub level: f32,
}

/// How wide the well is beside its arm dot, at 100 %.
pub const WELL_W: f32 = 54.0;
/// The well's row under the strip's head, at 100 %.
pub const WELL_ROW: f32 = 24.0;

/// Where the arm dot and the well sit in a strip's well row `r`.
pub fn well_parts(r: Rect, s: &Style) -> (Rect, Rect) {
    let dot = Rect::from_center_size(
        pos2(r.left() + s.s(10.0), r.center().y),
        vec2(s.s(16.0), s.s(16.0)),
    );
    let right = (dot.right() + s.s(2.0) + s.s(WELL_W)).min(r.right() - s.s(4.0));
    let well = Rect::from_min_max(
        pos2(dot.right() + s.s(2.0), r.center().y - s.s(9.0)),
        pos2(right.max(dot.right() + s.s(20.0)), r.center().y + s.s(9.0)),
    );
    (dot, well)
}

/// Paint a strip's well row in `r`: the arm dot, the well with its words and chevron, the
/// 2-pt input meter under it while armed. `hot`: (dot, well) under the pointer.
pub fn paint_well(b: &mut Brush, s: &Style, r: Rect, face: &WellFace, hot: (bool, bool)) {
    let pal = Pal::of(s);
    let (dot, well) = well_parts(r, s);
    let c = dot.center();
    if face.armed {
        b.circle(
            c,
            s.s(6.0),
            Fill::Solid(crate::kit::color::with_alpha(pal.rec, 0.25)),
        );
        b.circle(c, s.s(4.0), Fill::Solid(pal.rec));
    } else {
        if hot.0 && face.armable {
            b.circle(c, s.s(7.0), Fill::Solid(pal.well_hi));
        }
        let ink = if !face.armable {
            pal.ink4
        } else if hot.0 {
            pal.ink1
        } else {
            pal.ink3
        };
        b.circle_stroke(c, s.s(4.0), s.s(1.2), ink);
    }
    let w = b.snap_rect(well);
    let edge = crate::kit::color::mix(pal.edge, pal.line, 0.5);
    b.rrect(w, s.s(3.0), Fill::Solid(edge));
    b.rrect(
        w.shrink(b.px()),
        s.s(2.5),
        Fill::Solid(if hot.1 { pal.well_hi } else { pal.well }),
    );
    let cy = w.center().y;
    let chev = pos2(w.right() - s.s(7.0), cy);
    crate::kit::well::chevron(
        b,
        chev,
        s.s(5.0),
        s.s(3.0),
        false,
        s.s(1.0),
        if hot.1 { pal.ink1 } else { pal.ink3 },
    );
    look::say(
        b,
        s,
        &face.text,
        w.left() + s.s(5.0),
        cy + s.s(4.0),
        Align2::LEFT_BOTTOM,
        (chev.x - s.s(5.0)) - (w.left() + s.s(5.0)),
        10.5,
        W::Regular,
        if face.quiet { pal.ink3 } else { pal.ink1 },
    );
    if face.armed && face.level > 0.0 {
        let lane = Rect::from_min_max(
            pos2(w.left() + s.s(1.0), w.bottom() + s.s(2.0)),
            pos2(w.right() - s.s(1.0), w.bottom() + s.s(4.0)),
        );
        b.rect(lane, Fill::Solid(pal.meter_groove));
        let ink = if face.level > 0.97 {
            pal.clip
        } else if face.level > 0.85 {
            pal.meter_hi
        } else {
            pal.meter_lo
        };
        b.rect(
            Rect::from_min_max(
                lane.min,
                pos2(
                    lane.left() + lane.width() * face.level.min(1.0),
                    lane.bottom(),
                ),
            ),
            Fill::Solid(ink),
        );
    }
}

/// The well's face for `strip` now.
pub fn well_face(app: &CantusApp, strip: StripId) -> Option<WellFace> {
    let here = super::of(app.project(), strip);
    let (text, quiet) = match (&here.input, here.kind) {
        (_, Kind::Never) => return None,
        (Some(i), _) => {
            let mut b = String::new();
            crate::record_session::input_label(i, &mut b);
            (b, false)
        }
        // A bus or a return (other strips route into it): a dash, as an instrument's — its
        // input is still a click away. A free channel invites one.
        (None, Kind::Empty) if crate::views::input_well::fed_by_strips(app.project(), strip) => {
            (t("input_well.instrument"), true)
        }
        (None, Kind::Empty) => (t("input_well.add"), true),
        (None, _) => (t("input_well.instrument"), true),
    };
    let level = match (&here.input, here.armed) {
        (Some(i), true) => {
            let v = app.input_level(i);
            ((cantus_core::linear_to_db(v) + 60.0) / 60.0).clamp(0.0, 1.0)
        }
        _ => 0.0,
    };
    Some(WellFace {
        text,
        quiet,
        armable: here.input.is_some(),
        armed: here.armed,
        level,
    })
}
