//! The console's percussion, vibrato and dial cards (`organ_console`): the instrument's own
//! ivory tabs under the percussion's decay, the vibrato's six-position selector under the
//! scanner's line, and the nine numbered dials.

use super::{parts, rotary, sans, Hits, Kit, PERCUSSION, VIBRATO};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State};
use cantus_core::inst::organ::VIB_MODES;
use cantus_dsp::organum::scanner::{SPAN, TAPS, TAP_MS};
use cantus_dsp::organum::OrganSettings;
use egui::{Align2, Sense};

/// The percussion's level under which it is over (−60 dB): the dot goes.
const OVER: f32 = 1e-3;

/// Percussion: its fall to −60 dB with where it is now, over its four choices as tabs.
pub(super) fn percussion(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
    env: f32,
) {
    let (x, y, w, _) = PERCUSSION;
    let now = Some(env.min(1.0)).filter(|e| o.perc_on && *e > OVER);
    hits.percussion = now;
    let paper = (x + 10.0, y + 30.0, w - 20.0, 44.0);
    with_brush(ui.painter(), |b| {
        parts::title(
            b,
            c,
            (x + 12.0, y + 20.0),
            Src::Key("organ.percussion"),
            w - 24.0,
            Some(o.perc_on),
        );
        parts::paper(b, c, paper, 11.0);
        decay(b, c, hits, o, now, paper);
    });
    let lamp = (x + 18.0, y + 16.0);
    rotary::pilot(app, ui, c, hits, "perc", o.perc_on, 1.0, lamp);
    // Two columns of 140, each a pair of tabs; the last choice one tab as wide as a pair.
    let (gx, gy) = (paper.0, paper.1 + paper.3 + 8.0);
    let pair = (w - 28.0) * 0.5;
    let tab = (pair - 4.0) * 0.5;
    let choices: [(&str, [&'static str; 2], &str); 3] = [
        (
            "perc.harm",
            ["organ.perc_2nd", "organ.perc_3rd"],
            "face.organum.harm_tip",
        ),
        (
            "perc.decay",
            ["organ.perc_fast_sw", "organ.perc_slow_sw"],
            "face.organum.decay_tip",
        ),
        (
            "perc.vol",
            ["organ.perc_normal", "organ.perc_soft_sw"],
            "face.organum.vol_tip",
        ),
    ];
    for (i, (key, words, tip)) in choices.into_iter().enumerate() {
        let bx = gx + (i % 2) as f32 * (pair + 8.0);
        let by = gy + (i / 2) as f32 * 30.0;
        let rects = [(bx, by, tab, 25.0), (bx + tab + 4.0, by, tab, 25.0)];
        parts::tabs(app, ui, c, hits, key, &words, &rects, 11.5, tip);
    }
    let steal = (gx + pair + 8.0, gy + 30.0, pair, 25.0);
    parts::toggle(
        app,
        ui,
        c,
        hits,
        "perc.steal",
        "organ.perc_steal",
        steal,
        "face.organum.steal_tip",
    );
}

/// The percussion's fall on its chart: 60 dB down the paper from its level (Soft starts
/// lower), the time to −60 dB written over it, a dot where it is now.
fn decay(
    b: &mut Brush,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
    now: Option<f32>,
    (px, py, pw, ph): (f32, f32, f32, f32),
) {
    let p = &c.p;
    let ink = parts::printed(p, o.perc_on);
    let ms = if o.perc_slow {
        o.perc_slow_ms
    } else {
        o.perc_fast_ms
    };
    let mut time = String::with_capacity(12);
    super::super::parts::readout("", "ms", ms, &mut time);
    let says = tf("face.organum.decay", &[("t", &time)]);
    let words = sans(11.0, if o.perc_on { p.pink } else { p.pdim }, false);
    let at = (px + 6.0, py + 13.0);
    c.put(b, words, at, Align2::LEFT_CENTER, Src::Str(&says));
    hits.read("percussion", says);
    let (x0, x1, y0, y1) = (px + 6.0, px + pw - 8.0, py + 18.0, py + ph - 4.0);
    // The chart is a tenth longer than the fall, as today's.
    let run = (x1 - x0) / 1.1;
    let level = if o.perc_soft { o.perc_soft_db } else { 0.0 }.clamp(-60.0, 0.0);
    let yd = |db: f32| y0 + (y1 - y0) * (-db / 60.0).clamp(0.0, 1.0);
    let land = x0 + run * (1.0 + level / 60.0);
    let (a, z) = (c.m.p(x0, yd(level)), c.m.p(land, y1));
    b.area(&[a, z], c.m.p(x0, y1).y, with_alpha(ink, 0.18));
    b.segment(a, z, 2.0 * c.m.k, ink, false);
    if let Some(env) = now {
        let fall = 20.0 * cantus_dsp::math::log10(env);
        let at = c.m.p(x0 - run * fall / 60.0, yd(level + fall));
        b.circle(at, 3.4 * c.m.k, Fill::Solid(ink));
    }
}

/// Vibrato and chorus: the scanner's line with the span the depth sweeps and the pickup
/// where it is, the selector, and which manuals go through it.
pub(super) fn vibrato(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
    pickup: f32,
) {
    let (x, y, w, h) = VIBRATO;
    let p = &c.p;
    let on = o.vib_upper || o.vib_lower;
    hits.pickup = on.then_some(pickup);
    with_brush(ui.painter(), |b| {
        parts::title(
            b,
            c,
            (x + 12.0, y + 20.0),
            Src::Key("organ.vibrato"),
            w - 24.0,
            None,
        );
        let paper = (x + 10.0, y + 30.0, w - 20.0, 36.0);
        parts::paper(b, c, paper, 11.0);
        line(b, c, hits, o, paper);
        c.put(
            b,
            sans(11.0, p.dim, false),
            (x + 132.0, y + h - 64.0),
            Align2::LEFT_CENTER,
            Src::Key("face.organum.through"),
        );
        if !on {
            c.put(
                b,
                sans(11.0, p.dim, false),
                (x + 132.0, y + h - 15.5),
                Align2::LEFT_CENTER,
                Src::Key("organ.vib_off"),
            );
        }
    });
    mode(app, ui, c, hits);
    let tx = x + 132.0;
    let tab = (x + w - 10.0 - tx - 6.0) * 0.5;
    for (i, (key, word)) in [
        ("vib.upper", "organ.vib_upper"),
        ("vib.lower", "organ.vib_lower"),
    ]
    .into_iter()
    .enumerate()
    {
        let r = (tx + i as f32 * (tab + 6.0), y + h - 57.0, tab, 26.0);
        parts::toggle(app, ui, c, hits, key, word, r, "face.organum.through_tip");
    }
}

/// The scanner's delay line: its taps, the span the mode sweeps, the pickup on it.
fn line(
    b: &mut Brush,
    c: &Kit<'_>,
    hits: &mut Hits,
    o: &OrganSettings,
    (px, py, pw, _): (f32, f32, f32, f32),
) {
    let p = &c.p;
    let span = SPAN[o.vib_mode.depth()];
    let says = tf(
        "organ.scanner_title",
        &[
            ("mode", &o.vib_mode.label()),
            ("ms", &format!("{:.2}", (span - 1) as f32 * TAP_MS)),
            ("hz", &format!("{:.2}", o.vib_rate_hz)),
        ],
    );
    let at = (px + 6.0, py + 13.0);
    let words = sans(11.0, p.pink, false);
    c.put(b, words, at, Align2::LEFT_CENTER, Src::Str(&says));
    hits.read("scanner", says);
    let ly = py + 26.0;
    let (x0, x1) = (px + 12.0, px + pw - 12.0);
    let dx = (x1 - x0) / (TAPS - 1) as f32;
    let swept = (x0 - 5.0, ly - 7.0, (span - 1) as f32 * dx + 10.0, 14.0);
    c.rect(b, swept, 4.0, Fill::Solid(with_alpha(p.amber_p, 0.16)));
    c.line(b, (x0, ly), (x1, ly), 1.0, p.pdim);
    for i in 0..TAPS {
        let tap = c.m.p(x0 + i as f32 * dx, ly);
        b.circle(tap, 2.6 * c.m.k, Fill::Solid(p.pdim));
    }
    if let Some(now) = hits.pickup {
        let sx = x0 + now * (x1 - x0);
        c.line(b, (sx, ly - 9.0), (sx, ly + 9.0), 2.5, p.amber_p);
    }
}

/// The vibrato's mode on its six-position selector: drag round it or click a position; the
/// wheel and the arrow keys step it, a double-click takes the default.
fn mode(app: &mut CantusApp, ui: &mut egui::Ui, c: &Kit<'_>, hits: &mut Hits) {
    const KEY: &str = "vib";
    let (x, y, _, h) = VIBRATO;
    let (cx, cy) = (x + 62.0, y + h - 35.5);
    app.controllers.inst_words.note(c.spec.kind, KEY, || {
        crate::controllers_words::srcs(&VIB_MODES.map(Src::Str))
    });
    let r = c.m.r(x + 10.0, cy - 46.0, 106.0, 78.0);
    let id = egui::Id::new(("organ-console-vib", c.track.0));
    let resp = ui.interact(r, id, Sense::click_and_drag());
    let learning = crate::controllers::stepped_inst(app, ui, c.track, c.spec, KEY, &resp);
    let was = c.spec.get(KEY).round().clamp(0.0, 5.0);
    let mut v = was;
    if let Some(q) = resp.interact_pointer_pos().filter(|_| !learning) {
        let d = q - c.m.p(cx, cy);
        // The very middle points nowhere.
        if (resp.dragged() || resp.clicked()) && d.length() > 4.0 * c.m.k {
            v = parts::stop_at(d) as f32;
        }
    }
    let steps = parts::steps(ui, &resp);
    if steps != 0 && !learning {
        v = (was + steps as f32).clamp(0.0, 5.0);
    }
    if resp.double_clicked() {
        v = c.spec.kind.param(KEY).map_or(v, |i| i.default);
    }
    if v != was {
        app.set_inst_value(c.track, KEY, v, true);
    }
    if resp.drag_stopped() || resp.clicked() || steps != 0 {
        app.end_gesture();
    }
    let name = parts::name_of(c, KEY);
    if resp.hovered() || resp.dragged() {
        let said = format!("{name} {}", VIB_MODES[v as usize]);
        hint::set_text(ui.ctx(), &said, &t("face.organum.vib_tip"), Caps::NONE);
    }
    resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(v), &name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        parts::selector(b, c, (cx, cy), 19.0, v as usize, &VIB_MODES, st)
    });
    hits.note(KEY, r);
}

/// A card of three dials: where it stands (344 down, 146 tall), its name and its dials.
///
/// The board shared the row out by the labels; its boxes were as wide as the values it
/// showed. A box here is as wide as the longest its knob can read with 5 points clear at each
/// side («−60.0 dB» in 64.6, «+6.0 dB» in 57.5), 3 points between boxes and the same
/// 7.5 to both edges of every card: there is no more in the row.
pub(super) struct Dials {
    pub x: f32,
    pub w: f32,
    pub title: &'static str,
    pub dials: [Dial; 3],
}

/// One of them: its parameter, its label, its slot's middle and width, its box's width.
pub(super) struct Dial {
    key: &'static str,
    label: &'static str,
    cx: f32,
    w: f32,
    well: f32,
}

const fn d(key: &'static str, label: &'static str, cx: f32, w: f32, well: f32) -> Dial {
    Dial {
        key,
        label,
        cx,
        w,
        well,
    }
}

pub(super) const DIALS: [Dials; 3] = [
    Dials {
        x: 404.0,
        w: 191.6,
        title: "face.organum.preamp",
        dials: [
            d("swell", "organ.swell", 438.0, 56.0, 50.0),
            d("drive", "organ.drive", 494.0, 56.0, 50.0),
            d("click", "organ.click", 555.8, 67.6, 64.6),
        ],
    },
    Dials {
        x: 601.6,
        w: 207.7,
        title: "organ.tone",
        dials: [
            d("bright", "organ.bright", 637.8, 60.5, 57.5),
            d("leak", "organ.leak", 701.9, 67.6, 64.6),
            d("click.rel", "organ.click_rel", 769.5, 67.6, 64.6),
        ],
    },
    Dials {
        x: 815.3,
        w: 214.7,
        title: "organ.output",
        dials: [
            d("lvl.upper", "organ.lvl_upper", 855.1, 67.6, 64.6),
            d("lvl.lower", "organ.lvl_lower", 922.7, 67.6, 64.6),
            d("gain", "inst.gain", 990.3, 67.6, 64.6),
        ],
    },
];

/// The top of the three dial cards.
const DIALS_Y: f32 = 344.0;

pub(super) fn dials(app: &mut CantusApp, ui: &mut egui::Ui, c: &Kit<'_>, hits: &mut Hits) {
    for card in &DIALS {
        with_brush(ui.painter(), |b| {
            let head = (card.x + 12.0, DIALS_Y + 20.0);
            parts::title(b, c, head, Src::Key(card.title), card.w - 24.0, None);
        });
        for dial in &card.dials {
            let look = parts::Look::Dial {
                cx: dial.cx,
                w: dial.w,
                well: dial.well,
                top: DIALS_Y,
                label: dial.label,
            };
            parts::number(app, ui, c, hits, dial.key, look);
        }
    }
}
