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
use serde::{Deserialize, Serialize};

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

/// The row's height at 100 % (one line: the compact look, and the output field).
pub const HEIGHT: f32 = 24.0;
/// The clock's part: the glyph and *00.0 ms*.
const CLOCK_W: f32 = 58.0;
/// r47:inserts - a second or third line's height, and the gap above it.
const LINE: f32 = 22.0;
const LINE_GAP: f32 = 4.0;
/// r47:inserts - the words' column of the labelled look (*Take*, *Latency*).
const LABEL_W: f32 = 58.0;

/// r47:inserts - how the input row is laid out (ADR 0181; Settings ▸ Appearance). The
/// room the insert panel's empty slots gave back goes to words.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RowLook {
    /// One line: the pickup's drawing, the input, the clock and its figure (round 46).
    #[default]
    Compact,
    /// Two lines: the input with its channel's name; under it the pickup with its word
    /// (*Pre FX* / *Post FX*, FL's) and the clock with *Latency* and its figure.
    Lines,
    /// Three lines in label/value units: the input with its channel's name; *Take*:
    /// *Dry* | *With FX*; *Latency*: the figure, and the offset when one is set.
    Labelled,
}

impl RowLook {
    pub const ALL: [RowLook; 3] = [RowLook::Compact, RowLook::Lines, RowLook::Labelled];
}

/// r47:inserts - the row's height at 100 % in `look`.
pub fn height(look: RowLook) -> f32 {
    match look {
        RowLook::Compact => HEIGHT,
        RowLook::Lines => HEIGHT + LINE_GAP + LINE,
        RowLook::Labelled => HEIGHT + 2.0 * (LINE_GAP + LINE),
    }
}

/// Where the row's three parts are.
#[derive(Copy, Clone, Debug)]
pub struct Parts {
    pub pickup: Rect,
    pub field: Rect,
    pub clock: Rect,
    /// r47:inserts - the labelled look's words before the pickup and the clock.
    pub take_label: Option<Rect>,
    pub clock_label: Option<Rect>,
}

/// Lay the row out in `r`: the pickup a square at its left, the clock at its right, the
/// input menu between.
pub fn parts(r: Rect, s: &Style) -> Parts {
    parts_in(r, s, RowLook::Compact)
}

/// r47:inserts - lay the row out in `r` for `look`.
pub fn parts_in(r: Rect, s: &Style, look: RowLook) -> Parts {
    let gap = s.s(4.0);
    let line = |n: f32| {
        let top = r.top() + s.s(HEIGHT) + n * s.s(LINE_GAP + LINE) - s.s(LINE);
        Rect::from_min_max(pos2(r.left(), top), pos2(r.right(), top + s.s(LINE)))
    };
    match look {
        RowLook::Compact => {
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
                take_label: None,
                clock_label: None,
            }
        }
        RowLook::Lines => {
            let field = Rect::from_min_size(r.min, vec2(r.width(), s.s(HEIGHT)));
            let l2 = line(1.0);
            // The pickup's word is short (*Post FX*); the clock takes the rest.
            let split = l2.left() + (l2.width() * 0.40).max(s.s(70.0));
            Parts {
                pickup: l2.with_max_x(split - gap * 0.5),
                field,
                clock: l2.with_min_x(split + gap * 0.5),
                take_label: None,
                clock_label: None,
            }
        }
        RowLook::Labelled => {
            let field = Rect::from_min_size(r.min, vec2(r.width(), s.s(HEIGHT)));
            let (l2, l3) = (line(1.0), line(2.0));
            let col = |l: Rect| l.with_max_x(l.left() + s.s(LABEL_W));
            let val = |l: Rect| l.with_min_x(l.left() + s.s(LABEL_W) + gap);
            Parts {
                pickup: val(l2),
                field,
                clock: val(l3),
                take_label: Some(col(l2)),
                clock_label: Some(col(l3)),
            }
        }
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
    frames as f64 * 1000.0 / app.engine.sample_rate.max(1.0)
}

/// What the row asked for this frame.
#[derive(Clone, Debug, Default)]
pub struct Out {
    pub pick: Option<Choice>,
    /// The pickup was clicked: before ↔ after.
    pub flip: bool,
    /// The strip's offset set in the clock's popover, ms (merged while dragged).
    pub delay: Option<f32>,
    /// The offset's gesture ended (a typed value, a double-click, a drag let go).
    pub delay_end: bool,
}

/// The clock's read-only figures, ms.
#[derive(Copy, Clone, Debug)]
pub struct Figures {
    /// What the strip's own effects delay it by (compensated: every other path waits).
    pub own: f64,
    /// What enters it waits, to line up with the latest path into it.
    pub wait: f64,
    /// How far a take recorded now is moved back (input + output + plug-ins + offset).
    pub take: f64,
    /// The strip's offset set by hand.
    pub offset: f32,
}

impl Figures {
    fn tip(&self) -> String {
        let mut s = tf(
            "input_well.delay.tip",
            &[
                ("own", &format!("{:.1}", self.own)),
                ("wait", &format!("{:.1}", self.wait)),
                ("take", &format!("{:.1}", self.take)),
            ],
        );
        s.push(' ');
        if self.offset != 0.0 {
            s.push_str(&tf(
                "input_well.delay.offset_tip",
                &[("ms", &format!("{:+.1}", self.offset))],
            ));
        } else {
            s.push_str(&t("input_well.delay.click"));
        }
        s
    }
}

/// Read a typed offset: `+12.5`, `-3`, `−3 ms`, `4,5`. `None` for words that are no number.
pub fn parse_offset(words: &str) -> Option<f32> {
    let w = words
        .trim()
        .trim_end_matches("ms")
        .trim()
        .replace('\u{2212}', "-")
        .replace(',', ".");
    let v: f32 = w.trim_start_matches('+').parse().ok()?;
    v.is_finite().then(|| {
        let max = cantus_core::STRIP_DELAY_MAX_MS;
        ((v * 10.0).round() / 10.0).clamp(-max, max)
    })
}

/// The clock's popover: the figures, the offset typed (ms) and as a bipolar bar (a drag sets
/// it, a double-click puts 0 back). What was set, and whether the gesture ended.
fn offset_popover(ui: &mut Ui, strip: StripId, f: &Figures) -> (Option<f32>, bool) {
    use crate::kit::text::{self, Policy, Role, Text};
    let s = Style::current();
    let w = s.s(260.0);
    let pal = Pal::of(&s);
    let max = cantus_core::STRIP_DELAY_MAX_MS;
    // Words broken into lines at the popover's width, never cut (ADR 0175).
    let fig1 = tf(
        "input_well.delay.figures",
        &[
            ("own", &format!("{:.1}", f.own)),
            ("wait", &format!("{:.1}", f.wait)),
        ],
    );
    let fig2 = tf(
        "input_well.delay.take",
        &[("take", &format!("{:.1}", f.take))],
    );
    let hint = t("input_well.delay.hint");
    let ctx = ui.ctx().clone();
    let wrap = |words: &str| crate::kit::prose::wrap(&ctx, words, Role::Label, s.tk(), w);
    let (w1, w2, wh) = (wrap(&fig1), wrap(&fig2), wrap(&hint));
    let line = |ui: &mut Ui, h: f32| ui.allocate_exact_size(vec2(w, h), Sense::hover()).0;
    let title = line(ui, s.s(20.0));
    let l1 = line(ui, w1.height());
    let l2 = line(ui, w2.height() + s.s(4.0));
    let row = line(ui, s.s(26.0));
    let bar = line(ui, s.s(24.0));
    let foot = line(ui, wh.height() + s.s(4.0));
    let field_r = Rect::from_min_max(
        pos2(row.left() + s.s(70.0), row.top() + s.s(2.0)),
        pos2(row.left() + s.s(150.0), row.bottom() - s.s(2.0)),
    );
    // The typed value: kept while the field holds the keyboard, the offset otherwise.
    let fid = Id::new(("strip-delay-field", strip));
    let mut words = ui
        .data(|d| d.get_temp::<String>(fid))
        .unwrap_or_else(|| format!("{:+.1}", f.offset));
    remember("popover", "offset", strip, field_r);
    let field = crate::kit::field::Field::new(fid).show(ui, field_r, &mut words);
    let mut set = None;
    let mut end = false;
    if field.event == Some(crate::kit::field::Event::Commit) && field.edited {
        if let Some(v) = parse_offset(&words) {
            set = Some(v);
            end = true;
        }
    }
    if field.focused {
        ui.data_mut(|d| d.insert_temp(fid, words));
    } else {
        ui.data_mut(|d| d.remove_temp::<String>(fid));
    }
    // The bar: −100 … +100 ms, from the middle.
    let br = Rect::from_min_max(
        pos2(bar.left(), bar.top() + s.s(2.0)),
        pos2(bar.right(), bar.bottom() - s.s(2.0)),
    );
    let resp = ui.interact(
        br,
        Id::new(("strip-delay-bar", strip)),
        Sense::click_and_drag(),
    );
    if resp.double_clicked() {
        set = Some(0.0);
        end = true;
    } else if resp.dragged() || resp.clicked() {
        if let Some(pt) = resp.interact_pointer_pos() {
            let pos = ((pt.x - br.left()) / br.width().max(1.0)).clamp(0.0, 1.0);
            let v = ((pos * 2.0 - 1.0) * max * 10.0).round() / 10.0;
            set = Some(v);
        }
    }
    if resp.drag_stopped() || (resp.clicked() && !resp.double_clicked()) {
        end = true;
    }
    let shown = set.unwrap_or(f.offset);
    let value = format!("{shown:+.1} ms");
    crate::kit::with_brush(ui.painter(), |b| {
        let say = |b: &mut Brush, r: Rect, words: &str, role: Role, ink: Color32| {
            let _ = text::paint(
                b,
                r,
                &Text::new(words, role, ink)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(crate::kit::text::Elide::End)),
                s.tk(),
            );
        };
        say(
            b,
            title,
            &t("input_well.delay.title"),
            Role::Section,
            pal.ink2,
        );
        let k = s.tk();
        let lt = Align2::LEFT_TOP;
        let _ = crate::kit::prose::paint(b, l1, &w1, Role::Label, k, pal.ink2, lt);
        let _ = crate::kit::prose::paint(b, l2, &w2, Role::Label, k, pal.ink2, lt);
        say(
            b,
            Rect::from_min_max(row.min, pos2(field_r.left() - s.s(6.0), row.bottom())),
            &t("input_well.delay.offset"),
            Role::Label,
            pal.ink3,
        );
        say(
            b,
            Rect::from_min_max(pos2(field_r.right() + s.s(6.0), row.top()), row.max),
            "ms",
            Role::Label,
            pal.ink3,
        );
        let look = crate::kit::slider::BarLook {
            name: crate::kit::text::Src::Str(""),
            value: &value,
            pos: ((shown + max) / (2.0 * max)).clamp(0.0, 1.0),
            bipolar: true,
            swing: None,
        };
        crate::kit::slider::value_bar(
            b,
            br,
            &s,
            State::of(&resp, false),
            &look,
            crate::kit::automate::Drivers::default(),
        );
        let foot = foot.translate(vec2(0.0, s.s(4.0)));
        let _ = crate::kit::prose::paint(b, foot, &wh, Role::Label, k, pal.ink3, lt);
    });
    (set, end)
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
    let look = crate::views::owner_look_more::input_row(); // r47:inserts
    let p = parts_in(rect, s, look);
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
    let after = here.tap == RecordTap::AfterFx;
    // r47:inserts - the labelled look's choice: which half the pointer is over.
    let half = pr
        .hover_pos()
        .and_then(|q| crate::kit::segmented::hit(p.pickup, 2, q.x));
    if look != RowLook::Labelled {
        ilook::field(b, s, p.pickup, st, Lead::None, "", "", false);
    }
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
    match look {
        RowLook::Compact => pickup_glyph(b, s, p.pickup.shrink(s.s(3.0)), after, ink, dot),
        // r47:inserts - the drawing and its word: *Pre FX* / *Post FX* (FL's own).
        RowLook::Lines => {
            let g = Rect::from_min_size(
                p.pickup.min,
                vec2(p.pickup.height() * 1.3, p.pickup.height()),
            );
            pickup_glyph(b, s, g.shrink(s.s(3.0)), after, ink, dot);
            let word = t(if after {
                "input_well.pickup.post"
            } else {
                "input_well.pickup.pre"
            });
            look::say(
                b,
                s,
                &word,
                g.right(),
                p.pickup.center().y + 4.0,
                Align2::LEFT_BOTTOM,
                (p.pickup.right() - g.right() - s.s(6.0)).max(4.0),
                11.0,
                W::Medium,
                if has { pal.ink1 } else { pal.ink3 },
            );
        }
        // r47:inserts - *Take*: *Dry* | *With FX*, the one in force lit.
        RowLook::Labelled => {
            if let Some(l) = p.take_label {
                label(b, s, l, &t("input_well.take"), &pal);
            }
            let words = [
                crate::kit::text::Src::Key("input_well.take.dry"),
                crate::kit::text::Src::Key("input_well.take.wet"),
            ];
            crate::kit::segmented::paint(
                b,
                p.pickup,
                s,
                st,
                &words,
                usize::from(after),
                half.filter(|_| has),
            );
        }
    }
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
        // r47:inserts - the labelled look flips only when the other half is clicked.
        out.flip = look != RowLook::Labelled || half.is_some_and(|h| h != usize::from(after));
    }

    // The input.
    remember(salt, "input", strip, p.field);
    let fr = ui.interact(p.field, Id::new((salt, "input", strip)), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&fr));
    let mut value = String::new();
    let detail = match (&here.input, here.kind) {
        // r47:inserts - with room: the input's number, then the interface's (or the
        // user's) name for the channel, as the inspector's source reads *Audio  Lead vocal*.
        (Some(i), _) if look != RowLook::Compact => {
            number(i, &mut value);
            let mut name = String::new();
            crate::audio_setup::names::write_input(i.first as usize, i.stereo, &mut name);
            name
        }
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
        // r47:inserts - the whole name in the tip, however narrow the field.
        let title = if look != RowLook::Compact && !detail.is_empty() && here.input.is_some() {
            tf(
                "input_well.input.named",
                &[("input", &value), ("name", &detail)],
            )
        } else {
            t("input_well.input.title")
        };
        hint::set_text(
            ui.ctx(),
            &title,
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

    // The delay compensation: the strip's own plug-in delay (grey at 0, the automation hue
    // when its effects delay it — FL's orange), or its offset set by hand (the accent — FL's
    // blue). A click opens the offset (ADR 0176 §4).
    remember(salt, "delay", strip, p.clock);
    let cr = ui.interact(p.clock, Id::new((salt, "delay", strip)), Sense::click());
    let (own, wait) = if never {
        (0, 0)
    } else {
        delay_frames(app, strip)
    };
    let offset = app.project().strip(strip).map_or(0.0, |x| x.delay_ms);
    let manual = offset != 0.0 && !never;
    let own_ms = ms(app, i64::from(own));
    let cink = if manual {
        pal.accent
    } else if own > 0 {
        pal.auto
    } else {
        pal.ink3
    };
    let cy = p.clock.center().y;
    // r47:inserts - with room the clock sits in a well with its word: *Latency* (what the
    // strip's effects delay it), or *Offset* while one is set by hand.
    let word = t(if manual {
        "input_well.offset_word"
    } else {
        "input_well.latency"
    });
    let inset = if look == RowLook::Compact {
        0.0
    } else {
        let st = if never {
            State::DISABLED
        } else {
            State::of(&cr, false)
        };
        ilook::field(b, s, p.clock, st, Lead::None, "", "", false);
        if let Some(l) = p.clock_label {
            label(b, s, l, &word, &pal);
        }
        s.s(4.0)
    };
    let gx = p.clock.left() + s.s(8.0) + inset;
    clock_glyph(b, s, pos2(gx, cy), s.s(5.5), cink);
    let text = if manual {
        format!("{offset:+.1} ms")
    } else {
        format!("{own_ms:.1} ms")
    };
    if look == RowLook::Lines {
        look::say(
            b,
            s,
            &word,
            gx + s.s(9.0),
            cy + 4.0,
            Align2::LEFT_BOTTOM,
            (p.clock.width() - s.s(60.0)).max(4.0),
            11.0,
            W::Regular,
            pal.ink2,
        );
    }
    look::say(
        b,
        s,
        &text,
        p.clock.right() - inset * 2.0,
        cy + 4.0,
        Align2::RIGHT_BOTTOM,
        p.clock.width() - s.s(18.0),
        11.0,
        W::Regular,
        if manual {
            pal.accent
        } else if own > 0 {
            pal.ink1
        } else {
            pal.ink3
        },
    );
    let figures = Figures {
        own: own_ms,
        wait: ms(app, i64::from(wait)),
        take: ms(app, app.engine.record_latency().total()),
        offset,
    };
    if cr.hovered() && !never {
        hint::set_text(
            ui.ctx(),
            &t("input_well.delay.title"),
            &figures.tip(),
            Caps::NONE,
        );
    }
    if !never {
        egui::Popup::from_response(&cr)
            .open_memory(cr.clicked().then_some(egui::SetOpenCommand::Toggle))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(crate::views::record_options::frame_for(s))
            .gap(4.0)
            .show(|ui| {
                let (v, end) = offset_popover(ui, strip, &figures);
                if v.is_some() {
                    out.delay = v;
                }
                out.delay_end |= end;
            });
    }
    out
}

/// r47:inserts - a line's word in the labelled look's column (ink 3, Regular 11).
fn label(b: &mut Brush, s: &Style, r: Rect, word: &str, pal: &Pal) {
    look::say(
        b,
        s,
        word,
        r.left() + s.s(4.0),
        r.center().y + 4.0,
        Align2::LEFT_BOTTOM,
        r.width() - s.s(4.0),
        11.0,
        W::Regular,
        pal.ink3,
    );
}

/// r47:inserts - the input's number alone (*In 1*, *In 1-2*), whatever its name.
pub fn number(input: &cantus_core::TrackInput, b: &mut String) {
    use std::fmt::Write as _;
    let n = input.first as u32 + 1;
    if input.stereo {
        let _ = write!(b, "{} {n}-{}", t("rec.in"), n + 1);
    } else {
        let _ = write!(b, "{} {n}", t("rec.in"));
    }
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
    if let Some(cmd) = delay_command(app.project(), strip, out.delay) {
        app.exec_merging(cmd, delay_key(strip));
    }
    if out.delay_end {
        app.end_gesture();
    }
}

/// The offset set, as a command (`None` when it changes nothing).
pub fn delay_command(
    p: &cantus_core::Project,
    strip: StripId,
    v: Option<f32>,
) -> Option<cantus_core::Command> {
    let v = v?;
    let now = p.strip(strip)?.delay_ms;
    (v != now).then_some(cantus_core::Command::SetStripDelay {
        id: strip,
        delay_ms: v,
    })
}

/// A drag of the offset merges into one undo step.
pub fn delay_key(strip: StripId) -> cantus_core::MergeKey {
    cantus_core::MergeKey::of(&("strip-delay", strip.0))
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
    /// What it shows where `text` does not fit whole (a channel's own name → *In 3*;
    /// *+ In* → *+*): a word is never cut (ADR 0175).
    pub short: String,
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

/// The well's words, in points at 100 %.
pub const WELL_TEXT: f32 = 10.5;

/// What the well says in its room: the words whole and whether its chevron shows (ADR 0175:
/// never a cut word, never a blank well). The text (*Vocal mic*, *In 3-4*); its short form
/// (*In 3-4*, *+*); the numbers alone (*3-4*); the first number (*3*) — each with the chevron
/// if it fits beside it, else without; for a well too narrow for any of them, the chevron alone. `width`
/// measures words as the well sets them.
pub fn fit_words(
    face: &WellFace,
    with_chev: f32,
    bare: f32,
    width: impl Fn(&str) -> f32,
) -> (String, bool) {
    let digits = |w: &str| -> Option<String> {
        let at = w.find(|c: char| c.is_ascii_digit())?;
        Some(w[at..].trim().to_string())
    };
    let first = |w: &str| -> Option<String> {
        let d = digits(w)?;
        Some(d.chars().take_while(|c| c.is_ascii_digit()).collect())
    };
    let mut tries: Vec<String> = vec![face.text.clone(), face.short.clone()];
    tries.extend(digits(&face.short));
    tries.extend(first(&face.short));
    tries.retain(|t| !t.trim().is_empty());
    tries.dedup();
    for t in &tries {
        let w = width(t);
        if w <= with_chev {
            return (t.clone(), true);
        }
        if w <= bare {
            return (t.clone(), false);
        }
    }
    (String::new(), true)
}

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
    // The words whole: the text, else its short form; the chevron gives way before a
    // word is cut (ADR 0175).
    let x0 = w.left() + s.s(5.0);
    let with_chev = (w.right() - s.s(12.0)) - x0;
    let bare = (w.right() - s.s(4.0)) - x0;
    let ctx = b.ctx().clone();
    let (words, chevron) = fit_words(face, with_chev, bare, |w| {
        look::width_of(&ctx, s, w, WELL_TEXT, W::Regular)
    });
    let words = words.as_str();
    if chevron {
        crate::kit::well::chevron(
            b,
            pos2(w.right() - s.s(7.0), cy),
            s.s(5.0),
            s.s(3.0),
            false,
            s.s(1.0),
            if hot.1 { pal.ink1 } else { pal.ink3 },
        );
    }
    look::say(
        b,
        s,
        words,
        x0,
        cy + s.s(4.0),
        Align2::LEFT_BOTTOM,
        if chevron { with_chev } else { bare } + 1.0,
        WELL_TEXT,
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

/// An input by its numbers alone (*In 3*, *In 3-4*), whatever the interface calls it.
pub fn numbered(i: &cantus_core::TrackInput) -> String {
    let n = u32::from(i.first) + 1;
    if i.stereo {
        format!("{} {n}-{}", t("rec.in"), n + 1)
    } else {
        format!("{} {n}", t("rec.in"))
    }
}

/// Every part of every row drawn last frame (the shots' map judges these regions).
pub fn drawn_all() -> Vec<Rect> {
    DRAWN.with(|d| d.borrow().iter().map(|x| x.3).collect())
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
    let short = match (&here.input, here.kind) {
        (Some(i), _) => numbered(i),
        (None, Kind::Empty) if !quiet || text == t("input_well.add") => "+".to_string(),
        _ => text.clone(),
    };
    Some(WellFace {
        text,
        short,
        quiet,
        armable: here.input.is_some(),
        armed: here.armed,
        level,
    })
}
