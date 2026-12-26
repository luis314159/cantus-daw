//! Libra as **«Fiel»** (round 51, sixth batch, direction A; `docs/round51/faces6.md`
//! «### Libra», board `tools/design/r51faces6/libra.py`): a triptych of measuring
//! instruments in blue-grey anodised aluminium.
//!
//! - **The measure** in the middle: the balance wide on its phosphor glass — the beam
//!   tilting with the balance (today's law, 12° at full balance), the pointer reading the
//!   L·C·R scale, the arms as long as the width, each pan holding its channel's level and
//!   one line of words, the correlation along the foot, filling from 0 toward +1.00. Dragged
//!   across for the balance, up and down for the width; a double-click centres it.
//! - Each pan hangs over **its card**, Left and Right: its Delay, its polarity («Ø Invert»)
//!   and when its transient arrives beside the other side's (the two microphones lined up,
//!   drawn from the delays as set). Between them the shared corrections: the **channels**
//!   (the seven operations, 3 + 3 + 1), the **image** (Balance and Width, the heroes) and
//!   the delays' unit (ms | Samples).
//! - **The tuner** tall on the left: the note large, its cents and its frequency, a needle
//!   on ±50 cents with the in-tune band, and the reference A on the glass, a field dragged
//!   up and down (or typed).
//! - **The goniometer** and the **output** on the right: the cloud with the balance and
//!   the width as set in amber; Gain, DC and Mute.
//!
//! On purpose, differing from today: three glasses instead of one; the polarity keys in
//! each side's card; «Shown in: Samples» a two-way «Delays in: ms | Samples»; DC and Mute
//! with the output; the pans' two lines of words one. The cards of before stay as
//! *Classic* in the ⋯ menu (`unit_views`: `{"libra": "classic"}`).

use super::fiel_glass::{self as glass, Pan, Reading};
use super::fiel_parts::{self as parts, Kn};
use super::{display, pan_pill, State, CHAN_KEYS, CHAN_TIPS};
use crate::kit::cell::CellLook;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{LibraInk, LibraPal, LIBRA_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, State as KitState, Style};
use crate::views::fx::board::{self as bd, Map};
use crate::views::fx::controls::{self, Size};
use crate::views::fx::frame::tr;
use crate::views::fx::host::FxHost;
use cantus_dsp::modfx_clock::tel;
use egui::{Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window it is drawn for, at 100 % (the frame's header and footer included).
pub const WINDOW: (f32, f32) = (1180.0, 600.0);

/// The plates (board): the tuner's, the measure's, the three cards, the goniometer's.
const TUNER_PLATE: (f32, f32, f32, f32) = (12.0, 46.0, 200.0, 522.0);
const MEASURE_PLATE: (f32, f32, f32, f32) = (222.0, 46.0, 736.0, 244.0);
const LEFT_CARD: (f32, f32, f32, f32) = (222.0, 300.0, 210.0, 268.0);
const CENTRE_CARD: (f32, f32, f32, f32) = (442.0, 300.0, 296.0, 268.0);
const RIGHT_CARD: (f32, f32, f32, f32) = (748.0, 300.0, 210.0, 268.0);
const RIGHT_PLATE: (f32, f32, f32, f32) = (968.0, 46.0, 200.0, 522.0);
/// The channels' seven keys in two rows, 3 + 4 (the whole signal's, then each channel's:
/// «Side» alone on a third row left the delays' unit no room), and the delays' unit's two.
const CHAN_BOX: (f32, f32, f32, f32) = (454.0, 330.0, 272.0, 44.0);
/// What the two rows give back to the image under them (the board's third row and its gap).
const CHAN_SAVED: f32 = 18.0;
const UNIT_BOX: (f32, f32, f32, f32) = (562.0, 540.0, 164.0, 20.0);
/// DC and Mute under the Gain.
const OUT_BOX: (f32, f32, f32, f32) = (980.0, 498.0, 176.0, 28.0);
/// How long the face waits for the next block before it rests (a large buffer's blocks
/// come a few frames apart).
const STALE_S: f64 = 0.25;
/// Blocks after the last sound before the cloud has faded and the face rests.
const FADE_BLOCKS: u32 = 30;

/// Where the face put each control this frame, by name — for tests and tools to aim at
/// what is on screen rather than mirror the layout.
#[derive(Clone, Debug, Default)]
pub struct Hits {
    rects: Vec<(&'static str, Rect)>,
}

impl Hits {
    fn put(&mut self, name: &'static str, r: Rect) {
        self.rects.push((name, r));
    }

    /// The rect of `name`: «tuner», «reference», «measure», «gonio», «delay.l», «delay.r»,
    /// «pol.l», «pol.r», «chan.0» … «chan.6», «pan», «width», «unit.0», «unit.1», «out»,
    /// «dc», «mute», «arrival.l», «arrival.r».
    pub fn get(&self, name: &str) -> Option<Rect> {
        self.rects.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
    }

    fn clear(&mut self) {
        self.rects.clear();
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Fiel {
    pub hits: Hits,
    /// The balance or the goniometer dragged: the balance and the width at its start,
    /// where it started.
    drag: Option<(f32, f32, Pos2)>,
    /// Something moved this frame.
    live: bool,
    /// The telemetry's block count last frame, and when it last changed.
    seen: f32,
    last_block: f64,
    /// Blocks left before the cloud has faded after the last sound.
    hold: u32,
    /// The pans' lines of words.
    words: [String; 2],
}

impl Fiel {
    /// The face moves: it wants the next frame.
    pub fn live(&self) -> bool {
        self.live
    }
}

/// The names of the side cards' parts, left then right.
const SIDES: [Side; 2] = [
    Side {
        card: LEFT_CARD,
        title: "libra.l.left",
        delay: "delay.l",
        pol: "pol.l",
        hit_delay: "delay.l",
        hit_pol: "pol.l",
        hit_arrival: "arrival.l",
    },
    Side {
        card: RIGHT_CARD,
        title: "libra.l.right",
        delay: "delay.r",
        pol: "pol.r",
        hit_delay: "delay.r",
        hit_pol: "pol.r",
        hit_arrival: "arrival.r",
    },
];

struct Side {
    card: (f32, f32, f32, f32),
    title: &'static str,
    delay: &'static str,
    pol: &'static str,
    hit_delay: &'static str,
    hit_pol: &'static str,
    hit_arrival: &'static str,
}

impl Side {
    fn knob(&self) -> Kn {
        let (x, y, _, _) = self.card;
        Kn {
            cx: x + 62.0,
            top: y + 30.0,
            r: 22.0,
            well: 70.0,
        }
    }

    fn pol_key(&self) -> (f32, f32, f32, f32) {
        let (x, y, w, _) = self.card;
        (x + 122.0, y + 60.0, w - 134.0, 26.0)
    }

    fn arrival(&self) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = self.card;
        (x + 12.0, y + 156.0, w - 24.0, h - 168.0)
    }
}

/// The image's two heroes and the Gain.
const BALANCE: Kn = Kn {
    cx: CENTRE_CARD.0 + CENTRE_CARD.2 * 0.3,
    top: CENTRE_CARD.1 + 116.0 - CHAN_SAVED,
    r: 30.0,
    well: 72.0,
};
const WIDTH: Kn = Kn {
    cx: CENTRE_CARD.0 + CENTRE_CARD.2 * 0.7,
    top: CENTRE_CARD.1 + 116.0 - CHAN_SAVED,
    r: 30.0,
    well: 72.0,
};
const GAIN: Kn = Kn {
    cx: 1068.0,
    top: 354.0,
    r: 22.0,
    well: 78.0,
};

/// The face in the frame's body.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tl: &[f32; 64],
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let p = LibraPal::pick(&LIBRA_ROOMS, &crate::kit::tokens::current());
    let mut fiel = std::mem::take(&mut st.fiel);
    fiel.hits.clear();
    let ctx = ui.ctx().clone();
    let sr = host.sample_rate();
    st.view.update(host.pairs(), sr, tl);
    let spec = host.spec().clone();
    let (pan, width) = (spec.get("pan"), spec.get("width"));
    let samples = spec.get("delay.unit") >= 0.5;
    let live = tl[tel::BLOCKS] > 0.0;
    let (pl, pr) = super::balance::peaks(tl);
    // The tuner's reading, its needle eased as today's (`libra_display.rs`).
    let v = &mut st.view;
    let (note, cents) = if v.f0 > 0.0 {
        display::read(v.f0, spec.get("tuner.ref"))
    } else {
        (69, 0.0)
    };
    let voiced = v.voiced > 0.2;
    let target = if voiced { cents } else { 0.0 };
    v.needle += (target - v.needle) * 0.35;
    let moving = (target - v.needle).abs() > 0.05;
    let name = voiced.then(|| {
        format!(
            "{}{}",
            crate::note_names::class(note),
            note.div_euclid(12) - 1
        )
    });
    let reading = Reading {
        note: name.as_deref(),
        cents: v.needle,
        hz: v.f0,
        lit: v.voiced,
    };
    // The pans' words.
    let mut words = std::mem::take(&mut fiel.words);
    let sr_shown = samples.then_some(sr);
    glass::pan_words(&mut words[0], pl, live, spec.get("delay.l"), sr_shown);
    glass::pan_words(&mut words[1], pr, live, spec.get("delay.r"), sr_shown);
    let (nl, nr) = (tr("libra.l.left"), tr("libra.l.right"));
    let span = glass::span_for(spec.get("delay.l").max(spec.get("delay.r")));
    with_brush(ui.painter(), |b| {
        parts::case(b, &p, body);
        for plate in [
            TUNER_PLATE,
            MEASURE_PLATE,
            LEFT_CARD,
            CENTRE_CARD,
            RIGHT_CARD,
            RIGHT_PLATE,
        ] {
            parts::anodised(b, &m, &p, plate);
        }
        parts::title(
            b,
            s,
            &m,
            &p,
            (24.0, 68.0, 176.0),
            Src::Key("face.libra.tuner"),
        );
        parts::title(
            b,
            s,
            &m,
            &p,
            (234.0, 68.0, 712.0),
            Src::Key("libra.card.measure"),
        );
        parts::title(
            b,
            s,
            &m,
            &p,
            (980.0, 68.0, 176.0),
            Src::Key("face.libra.gonio"),
        );
        let (cx, cy, cw, ch) = CENTRE_CARD;
        parts::title(
            b,
            s,
            &m,
            &p,
            (cx + 12.0, cy + 22.0, cw - 24.0),
            Src::Key("libra.card.channels"),
        );
        parts::sub(
            b,
            s,
            &m,
            &p,
            // A point over the board's 112: half an em to Balance's and Width's names.
            (cx + 14.0, cy + 111.0 - CHAN_SAVED, cw - 26.0),
            Src::Key("libra.card.image"),
        );
        parts::caps(11.0, p.dim, 0.08).put(
            b,
            s,
            &m,
            (cx + 14.0, cy + ch - 12.0),
            UNIT_BOX.0 - (cx + 14.0) - 6.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.libra.delay.unit"),
        );
        parts::sub(
            b,
            s,
            &m,
            &p,
            (982.0, 348.0, 174.0),
            Src::Key("face.libra.output"),
        );
        for (i, side) in SIDES.iter().enumerate() {
            let (x, y, w, _) = side.card;
            parts::title(
                b,
                s,
                &m,
                &p,
                (x + 12.0, y + 22.0, w - 24.0),
                Src::Key(side.title),
            );
            let (kx, _, kw, _) = side.pol_key();
            parts::caps(11.0, p.dim, 0.08).put(
                b,
                s,
                &m,
                (kx, y + 52.0),
                kw + 6.0,
                Align2::LEFT_CENTER,
                Src::Key("face.libra.polarity"),
            );
            let (own, other) = if i == 0 {
                (spec.get("delay.l"), spec.get("delay.r"))
            } else {
                (spec.get("delay.r"), spec.get("delay.l"))
            };
            glass::arrival(b, s, &m, &p, side.arrival(), (own, other), span);
        }
        glass::tuner(b, s, &m, &p, &ctx, &reading);
        glass::balance(
            b,
            s,
            &m,
            &p,
            &ctx,
            (pan, width, st.view.corr),
            [
                Pan {
                    name: nl,
                    level_db: pl,
                    inverted: spec.get("pol.l") >= 0.5,
                    words: &words[0],
                },
                Pan {
                    name: nr,
                    level_db: pr,
                    inverted: spec.get("pol.r") >= 0.5,
                    words: &words[1],
                },
            ],
            live,
        );
        glass::gonio(b, s, &m, &p, &st.view.trail, (pan, width));
        parts::screws(b, &m, &p, TUNER_PLATE);
        parts::screws(b, &m, &p, RIGHT_PLATE);
    });
    fiel.words = words;
    for side in &SIDES {
        let (x, y, w, h) = side.arrival();
        fiel.hits.put(side.hit_arrival, m.r(x, y, w, h));
    }
    // The hands: the glasses first, the controls over them.
    glasses(host, &mut fiel, ui, &m, (pan, width));
    reference(host, ui, s, &m, &p, &mut fiel.hits);
    for side in &SIDES {
        let pill = move |v: f32, out: &mut String| delay_pill(v, samples, sr, out);
        knob(
            host,
            ui,
            s,
            &m,
            &p,
            (side.knob(), side.delay, side.hit_delay),
            Src::Key("libra.delay"),
            Some(&pill),
            &mut fiel.hits,
        );
        let on = host.spec().get(side.pol) >= 0.5;
        let word = format!("\u{d8} {}", tr("face.libra.invert"));
        let name = tr(if side.pol == "pol.l" {
            "fx.libra.pol.l"
        } else {
            "fx.libra.pol.r"
        });
        let resp = key(
            ui,
            s,
            &m,
            &p,
            (side.pol_key(), side.hit_pol),
            (Src::Str(&word), 12.0),
            on,
            name,
            &mut fiel.hits,
        );
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
        let learnt = controls::stepped_offer(ui, s, host, side.pol, name, &resp);
        if resp.clicked() && !learnt {
            host.set(side.pol, if on { 0.0 } else { 1.0 }, None);
        }
    }
    channels(host, ui, s, &m, &p, &mut fiel.hits);
    knob(
        host,
        ui,
        s,
        &m,
        &p,
        (BALANCE, "pan", "pan"),
        Src::Key("fx.libra.pan"),
        Some(&pan_pill),
        &mut fiel.hits,
    );
    knob(
        host,
        ui,
        s,
        &m,
        &p,
        (WIDTH, "width", "width"),
        Src::Key("fx.libra.width"),
        Some(&width_pill),
        &mut fiel.hits,
    );
    unit_keys(host, ui, s, &m, &p, samples, &mut fiel.hits);
    knob(
        host,
        ui,
        s,
        &m,
        &p,
        (GAIN, "out", "out"),
        Src::Key("fx.libra.out"),
        Some(&gain_pill),
        &mut fiel.hits,
    );
    out_keys(host, ui, s, &m, &p, &mut fiel.hits);
    // Rest when nothing moves: no drag, the needle settled, and no block for a moment or
    // the cloud faded after the last sound (ADR 0106, 0192).
    let blocks = tl[tel::BLOCKS];
    let now = ctx.input(|i| i.time);
    if blocks != fiel.seen {
        fiel.seen = blocks;
        fiel.last_block = now;
        if pl > -100.0 || pr > -100.0 {
            fiel.hold = FADE_BLOCKS;
        } else {
            fiel.hold = fiel.hold.saturating_sub(1);
        }
    }
    let flowing = now - fiel.last_block < STALE_S;
    fiel.live = fiel.drag.is_some() || moving || (flowing && fiel.hold > 0);
    if fiel.live {
        ctx.request_repaint();
    }
    st.fiel = fiel;
}

/// The glasses' hands: on the measure and on the goniometer, across for the balance and
/// up and down for the width, a double-click centring both (one undo step a gesture); on
/// the tuner, its help.
fn glasses(
    host: &mut dyn FxHost,
    fiel: &mut Fiel,
    ui: &mut egui::Ui,
    m: &Map,
    (pan, width): (f32, f32),
) {
    let area = |(x, y, w, h): (f32, f32, f32, f32)| m.r(x, y, w, h);
    let (measure, gonio, tuner) = (area(glass::MEASURE), area(glass::GONIO), area(glass::TUNER));
    fiel.hits.put("measure", measure);
    fiel.hits.put("gonio", gonio);
    fiel.hits.put("tuner", tuner);
    for (id, rect, span) in [
        ("fiel-measure", measure, m.s(300.0)),
        ("fiel-gonio", gonio, gonio.width() * 0.5),
    ] {
        let g = ui.interact(rect, ui.id().with(id), Sense::click_and_drag());
        if g.double_clicked() {
            host.set_many(&[("pan", 0.0), ("width", 1.0)], "libra.cmd.centre");
        } else if g.drag_started() {
            if let Some(at) = g.interact_pointer_pos() {
                fiel.drag = Some((pan, width, at));
            }
        }
        if let (Some((p0, w0, at)), Some(now)) = (fiel.drag, g.interact_pointer_pos()) {
            if g.dragged() {
                let d = now - at;
                // Both under one gesture's name: the drag is one undo step, the balance and
                // the width together (two names made two steps, the width's undone alone).
                host.set("pan", (p0 + d.x / span).clamp(-1.0, 1.0), Some(id));
                host.set(
                    "width",
                    (w0 - d.y / (rect.height() * 0.5)).clamp(0.0, 2.0),
                    Some(id),
                );
            }
        }
        if g.drag_stopped() && fiel.drag.take().is_some() {
            host.end_gesture();
        }
        if g.hovered() {
            let (tip, how) = if id == "fiel-measure" {
                ("libra.balance_tip", "libra.balance_how")
            } else {
                ("libra.gonio_tip", "libra.gonio_how")
            };
            hint::set_text(ui.ctx(), tr(tip), tr(how), Caps::NONE);
        }
    }
    let t = ui.interact(tuner, ui.id().with("fiel-tuner"), Sense::hover());
    if t.hovered() {
        hint::set_text(ui.ctx(), tr("libra.tuner_tip"), "", Caps::NONE);
    }
}

/// The reference A's field on the tuner's glass: the kit's cell on `tuner.ref` (dragged up
/// and down, typed on a double-click, learnt and automated from its menu), drawn as the
/// field with its ▲▼; whole hertz, 415 to 466.
fn reference(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    hits: &mut Hits,
) {
    let (x, y, w, h) = glass::REF_FIELD;
    let r = m.r(x, y, w, h);
    hits.put("reference", r);
    let spec = host.spec();
    let Some(info) = spec.param("tuner.ref") else {
        return;
    };
    let v = spec.get("tuner.ref");
    let pill = |v: f32, out: &mut String| {
        let _ = std::fmt::Write::write_fmt(out, format_args!("{:.0} Hz", v.round()));
    };
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        glass::ref_field(b, s, m, p, l.value, st.hovered || st.active || st.focused);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .label(Src::Key("fx.libra.tuner.ref"))
        .format(&pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: whole_field,
            paint: &paint,
        })
        .show_in(&mut c, s, host, "tuner.ref");
    if let Some(v) = out.changed {
        host.set(
            "tuner.ref",
            v.round().clamp(415.0, 466.0),
            Some("tuner.ref"),
        );
    }
    if out.done {
        host.end_gesture();
    }
}

/// Where the reference A is typed: its whole field.
fn whole_field(r: Rect, _s: &Style) -> Rect {
    r
}

/// A knob of the face: the kit's cell on `key` at `kn`, every gesture, its value written
/// back as one undo step a gesture; its rect kept as `hit`.
#[allow(clippy::too_many_arguments)]
fn knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (kn, key, hit): (Kn, &'static str, &'static str),
    label: Src<'static>,
    pill: Option<controls::Pill<'_>>,
    hits: &mut Hits,
) {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    hits.put(hit, r);
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return;
    };
    let v = spec.get(key);
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        parts::knob_face(b, s, m, p, &kn, st, l);
    };
    let mut c = bd::at(ui, r);
    let mut cell = controls::Cell::param(info, v)
        .size(Size::M)
        .label(label)
        .face(controls::Face {
            size: r.size() / s.k,
            value: parts::foot,
            paint: &paint,
        });
    if let Some(f) = pill {
        cell = cell.format(f);
    }
    let out = cell.show_in(&mut c, s, host, key);
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}

/// Width as the board writes it: «85 %», the unit apart (the kit's value text sets the gap).
fn width_pill(v: f32, out: &mut String) {
    // The parameter is 0 … 2 (100 % at 1).
    let _ = write!(out, "{:.0} %", v * 100.0);
}

/// The gain as the face writes every level: its sign always, a true minus («−3.0 dB»).
fn gain_pill(v: f32, out: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(out, "\u{2212}{:.1} dB", -r);
    } else {
        let _ = write!(out, "+{r:.1} dB");
    }
}

/// A delay's value in the unit chosen: «0.6 ms», or whole samples at the session's rate
/// (the unit is the keys beside: «Samples» does not fit a well).
fn delay_pill(v: f32, samples: bool, sr: f32, out: &mut String) {
    if samples {
        let n = (v * 0.001 * sr).round();
        let _ = std::fmt::Write::write_fmt(out, format_args!("{n:.0}"));
    } else {
        controls::write_readout(v, "ms", out);
    }
}

/// The channels' keys' names in [`Hits`].
const CHAN_HITS: [&str; 7] = [
    "chan.0", "chan.1", "chan.2", "chan.3", "chan.4", "chan.5", "chan.6",
];

/// A lamp key at `bx` (board) with its word: its hands (a click; the caller offers learn),
/// its help, its look in its state.
#[allow(clippy::too_many_arguments)]
fn key(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (bx, hit): ((f32, f32, f32, f32), &'static str),
    (word, size): (Src<'_>, f32),
    lit: bool,
    name: &str,
    hits: &mut Hits,
) -> egui::Response {
    let (x, y, w, h) = bx;
    let r = m.r(x, y, w, h);
    hits.put(hit, r);
    let resp = ui.interact(r, ui.id().with(("fiel-key", hit)), Sense::click());
    let st = KitState::of(&resp, lit);
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, "", Caps::PARAM);
    }
    if ui.is_rect_visible(r) {
        with_brush(ui.painter(), |b| {
            parts::lamp(b, s, m, p, bx, word, size, st)
        });
    }
    resp
}

/// The channels: the seven operations as lamp keys, 3 + 3 + 1, the one chosen lit.
fn channels(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    hits: &mut Hits,
) {
    let now = host.spec().get("chan").round().max(0.0) as usize;
    let name = tr("fx.libra.chan");
    for (i, &k) in CHAN_KEYS.iter().enumerate() {
        let bx = chan_box(i);
        let chosen = i == now;
        let resp = key(
            ui,
            s,
            m,
            p,
            (bx, CHAN_HITS[i]),
            (Src::Key(k), 11.5),
            chosen,
            name,
            hits,
        );
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, chosen, tr(k))
        });
        if resp.hovered() {
            hint::set_text(ui.ctx(), tr(k), tr(CHAN_TIPS[i]), Caps::NONE);
        }
        let learnt = controls::stepped_offer(ui, s, host, "chan", name, &resp);
        if resp.clicked() && !learnt && !chosen {
            host.set("chan", i as f32, None);
        }
    }
}

/// Channel key `i`'s box (board): Stereo, Swap, Mono over Left, Right, Mid, Side.
fn chan_box(i: usize) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = CHAN_BOX;
    let half = (h - 4.0) * 0.5;
    if i < 3 {
        parts::key_box((x, y, w, half), 3, 1, 4.0, i)
    } else {
        parts::key_box((x, y + half + 4.0, w, half), 4, 1, 4.0, i - 3)
    }
}

/// The delays' unit: «Delays in» ms | Samples, the one chosen lit.
fn unit_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    samples: bool,
    hits: &mut Hits,
) {
    let name = tr("fx.libra.delay.unit");
    for (i, (k, hit)) in [("libra.unit.0", "unit.0"), ("libra.unit.1", "unit.1")]
        .into_iter()
        .enumerate()
    {
        let chosen = (i == 1) == samples;
        let bx = parts::key_box(UNIT_BOX, 2, 1, 4.0, i);
        let resp = key(
            ui,
            s,
            m,
            p,
            (bx, hit),
            (Src::Key(k), 11.5),
            chosen,
            name,
            hits,
        );
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, chosen, tr(k))
        });
        let learnt = controls::stepped_offer(ui, s, host, "delay.unit", name, &resp);
        if resp.clicked() && !learnt && !chosen {
            host.set("delay.unit", i as f32, None);
        }
    }
}

/// DC and Mute under the Gain: two lamp keys, each lit while it is on.
fn out_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    hits: &mut Hits,
) {
    for (i, (param, word, help)) in [
        ("dc", "libra.l.dc", "fx.libra.dc"),
        ("mute", "libra.l.mute", "fx.libra.mute"),
    ]
    .into_iter()
    .enumerate()
    {
        let on = host.spec().get(param) >= 0.5;
        let name = tr(help);
        let bx = parts::key_box(OUT_BOX, 2, 1, 4.0, i);
        let resp = key(
            ui,
            s,
            m,
            p,
            (bx, param),
            (Src::Key(word), 12.0),
            on,
            name,
            hits,
        );
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
        let learnt = controls::stepped_offer(ui, s, host, param, name, &resp);
        if resp.clicked() && !learnt {
            host.set(param, if on { 0.0 } else { 1.0 }, None);
        }
    }
}
