//! What stands round the wheel: the eight models stepping down the dial's left flank (a
//! rotary selector unrolled, the chosen one's words under them) and the mono check on its
//! right (r51 faces8: in a glass edged in the wheel's steel, the mono sum on its ruler and
//! the history on the verdict's zones). The foot is `concentus_wheel_foot.rs`.

use super::super::super::controls;
use super::super::super::frame;
use super::super::super::host::FxHost;
use super::dial::{correlation, CX, CY};
use super::{Hits, Map, Pal, Words};
use crate::kit::color::{ensure_contrast_all, mix, shade, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::{Src, UNIT_GAP};
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// A model key's size on the board, and the step from one to the next.
const KEY_W: f32 = 190.0;
const KEY_H: f32 = 38.0;
const KEY_STEP: f32 = 49.5;
const KEY_TOP: f32 = 90.0;
/// The radius of the arc the keys' right ends follow.
const KEY_ARC: f32 = 238.0;

/// The keys of the eight models, and what the chosen one does.
pub(super) fn models(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    hits: &mut Hits,
) {
    let now = (host.spec().get("mode").round().max(0.0) as usize).min(7);
    with_brush(ui.painter(), |b| {
        Words::section(pal.text).put(
            b,
            s,
            m,
            (16.0, 50.0),
            120.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.concentus.mode"),
        );
    });
    for i in 0..8 {
        let y = KEY_TOP + KEY_STEP * i as f32;
        let right = CX - (KEY_ARC * KEY_ARC - (y - CY) * (y - CY)).max(0.0).sqrt() - 12.0;
        let x = right - KEY_W;
        let r = m.r(x, y - KEY_H * 0.5, KEY_W, KEY_H);
        hits.models[i] = r;
        let resp = ui.interact(r, ui.id().with(("concentus-model", i)), Sense::click());
        let name = frame::tr(super::super::MODE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, name)
        });
        let st = State::of(&resp, false).lit(i == now);
        with_brush(ui.painter(), |b| {
            key(b, r, s, m, pal, st, i, (x, y), right);
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            let words = frame::tr(super::super::MODE_WORDS[i]);
            hint::set_text(ui.ctx(), name, words, Caps::NONE);
        }
    }
    // The chosen model's words under the list they belong to, its name first (r51 faces8:
    // they floated over the LFO card): «Classic II · Faster, deeper: button II.» on 487.
    with_brush(ui.painter(), |b| {
        let at = |x: f32| (x, CAPTION_Y);
        let named = Words::new(13.0, pal.voice[0]).strong().put(
            b,
            s,
            m,
            at(16.0),
            CAPTION_END - 16.0,
            Align2::LEFT_CENTER,
            Src::Key(super::super::MODE_KEYS[now]),
        );
        let dot = 16.0 + named.width().max(0.0) / m.k + 8.0;
        Words::new(13.0, pal.dim).strong().put(
            b,
            s,
            m,
            at(dot),
            10.0,
            Align2::LEFT_CENTER,
            Src::Str("\u{b7}"),
        );
        let x = dot + 10.0;
        Words::new(13.0, pal.text).weight(Weight::Medium).put(
            b,
            s,
            m,
            at(x),
            (CAPTION_END - x).max(0.0),
            Align2::LEFT_CENTER,
            Src::Key(super::super::MODE_WORDS[now]),
        );
    });
}

/// The model's caption: its baseline, and where its room ends (before the dial's bezel).
const CAPTION_Y: f32 = 487.0;
const CAPTION_END: f32 = 440.0;

/// One key: a pill with the model's picture, its name, its lamp and the lead to the dial.
#[allow(clippy::too_many_arguments)]
fn key(
    b: &mut Brush,
    r: Rect,
    s: &Style,
    m: &Map,
    pal: &Pal,
    st: State,
    i: usize,
    (x, y): (f32, f32),
    right: f32,
) {
    let k = m.k;
    let on = st.lit;
    let radius = 19.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        radius,
        Fill::Solid(with_alpha(pal.shadow, if pal.dark { 0.20 } else { 0.14 })),
    );
    let mut fill = if on { pal.voice[0] } else { pal.key };
    if st.hovered && !on {
        fill = shade(fill, if pal.dark { 0.035 } else { -0.025 });
    }
    b.rrect(r, radius, Fill::Solid(fill));
    b.rrect_stroke(r, radius, m.s(1.0), with_alpha(pal.ring, 0.12));
    let ink = if on { pal.on_accent } else { pal.text };
    let glyph = Rect::from_min_size(m.p(x + 18.0, y - 10.0), vec2(30.0, 20.0) * k);
    super::super::mode_glyph(
        b,
        glyph,
        i,
        if on { pal.on_accent } else { pal.voice[0] },
        k,
    );
    let word = Words {
        color: ink,
        ..if on {
            Words::new(14.0, ink).strong()
        } else {
            Words::new(14.0, ink)
        }
    };
    word.put(
        b,
        s,
        m,
        (x + 60.0, y + 5.0),
        104.0,
        Align2::LEFT_CENTER,
        Src::Key(super::super::MODE_KEYS[i]),
    );
    // The lead to the dial, lit for the chosen one, and the lamp.
    b.segment(
        m.p(right, y),
        m.p(right + 9.0, y),
        2.0 * k,
        if on {
            pal.voice[0]
        } else {
            with_alpha(pal.ring, 0.2)
        },
        true,
    );
    let lamp = m.p(x + KEY_W - 17.0, y);
    if on {
        b.dot(lamp, 7.0 * k, with_alpha(pal.on_accent, 0.25));
        b.dot(lamp, 3.4 * k, pal.on_accent);
    } else {
        b.dot(lamp, 3.4 * k, with_alpha(pal.dim, 0.6));
    }
    if st.focused {
        focus_ring(b, r, radius, s);
    }
}

/// What the mono check reads: the correlation, the mono sum's loss and the verdict's key.
pub(crate) type Mono = (f32, f32, &'static str);

/// The mono check's glass (r51 faces8): its left, top, width and height on the board, and
/// the words' margin inside it. The board drew it from 774; it ends 16 points from the
/// window's edge, as the foot's Output card does (the reading pass: 16-point margins).
const GLASS: (f32, f32, f32, f32) = (770.0, 58.0, 214.0, 406.0);
const PAD: f32 = 16.0;
/// The mono sum's ruler: 0 … −9 dB.
const RULER_DB: f32 = 9.0;
/// The history's well: left, top, right, bottom (the scale stands at its right).
const PLOT: (f32, f32, f32, f32) = (786.0, 297.0, 942.0, 434.0);
/// A figure's stand-in while nothing is read (an em dash).
const NOTHING: &str = "\u{2014}";

/// The mono check: the correlation as an arc and a figure, the mono sum's loss on its ruler
/// (0 … −9 dB, the verdict's −3 and −6 marked), the verdict, and how the correlation moved
/// over the last six seconds on the verdict's own zones — all in a glass edged in the
/// wheel's steel. `None` (the unit sends nothing: bypassed, or not run yet) reads nothing:
/// the figures stand in, the arc and the ruler are empty, no verdict is said and the
/// history holds where it stopped.
pub(super) fn mono(
    st: &mut super::super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    pal: &Pal,
    read: Option<Mono>,
) {
    with_brush(ui.painter(), |b| {
        correlation(b, s, m, pal, read.map_or(0.0, |r| r.0));
        // The column's name on the baseline of «MODEL» opposite, as today; the glass under.
        let (gx, gy, gw, _) = GLASS;
        let x = gx + PAD;
        let w = gw - 2.0 * PAD;
        Words::section(pal.text).put(
            b,
            s,
            m,
            (gx + 6.0, 50.0),
            gw,
            Align2::LEFT_CENTER,
            Src::Key("concentus.card.mono"),
        );
        super::foot::steel_card(b, m, pal, GLASS, 12.0);
        let put = |b: &mut Brush, words: Words, y: f32, src: Src<'_>| {
            words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src)
        };
        // The labels in the sans's regular: the kit sets the board's 500 in its semi-bold,
        // where «Correlación, últimos seis segundos» needs 185 of the 182 points between
        // the glass's margins (179 in the regular).
        let label = Words::new(11.5, pal.dim);
        let figure = Words::new(32.0, pal.text);
        let blank = Words::new(32.0, pal.dim);
        put(b, label, gy + 28.0, Src::Key("concentus.mono.corr"));
        put(b, label, gy + 94.0, Src::Key("concentus.mono.sum"));
        let buf = &mut st.wheel.buf;
        match read {
            Some((corr, _, _)) => {
                buf.clear();
                signed(buf, corr, 2);
                put(b, figure, gy + 64.0, Src::Str(buf));
            }
            None => {
                put(b, blank, gy + 64.0, Src::Str(NOTHING));
            }
        }
        let buf = &mut st.wheel.buf;
        match read {
            Some((_, loss, _)) => {
                buf.clear();
                signed(buf, loss, 1);
                buf.push_str(" dB");
                put(b, figure, gy + 130.0, Src::Str(buf));
            }
            None => {
                put(b, blank, gy + 130.0, Src::Str(NOTHING));
            }
        }
        ruler(b, &mut st.wheel.buf, s, m, pal, read.map(|r| r.1));
        if let Some((_, _, verdict)) = read {
            let vy = gy + 196.0;
            let col = if verdict == "concentus.mono.thin" {
                pal.danger
            } else {
                pal.ok
            };
            b.dot(m.p(x + 5.0, vy - 4.5), m.s(4.5), col);
            Words::new(13.0, pal.text).strong().put(
                b,
                s,
                m,
                (x + 16.0, vy),
                w - 16.0,
                Align2::LEFT_CENTER,
                Src::Key(verdict),
            );
        }
        put(b, label, gy + 228.0, Src::Key("concentus.mono.history"));
        history(b, st, s, m, pal);
    });
}

/// A number with its sign as typography writes it.
fn signed(buf: &mut String, v: f32, digits: usize) {
    // Below half a last digit it is zero, with no sign of its own.
    let v = if v.abs() < 0.5 * 10f32.powi(-(digits as i32)) {
        0.0
    } else {
        v
    };
    buf.push(if v < 0.0 { '\u{2212}' } else { '+' });
    let _ = write!(buf, "{:.*}", digits, v.abs());
}

/// The mono sum's ruler under its figure: 0 … −9 dB, filled to the loss read, the verdict's
/// −3 (safe above it) and −6 (thins from it) marked from the law in `concentus.rs`, so the
/// marks move if the law does.
fn ruler(b: &mut Brush, buf: &mut String, s: &Style, m: &Map, pal: &Pal, loss: Option<f32>) {
    let (gx, gy, gw, _) = GLASS;
    let (x0, x1, y) = (gx + PAD, gx + gw - PAD, gy + 146.0);
    let at = |db: f32| x0 + (x1 - x0) * (-db / RULER_DB).clamp(0.0, 1.0);
    let well = m.r(x0, y, x1 - x0, 6.0);
    b.rrect(well, m.s(3.0), Fill::Solid(pal.well));
    b.rrect_stroke(well, m.s(3.0), m.s(0.6), pal.bezel[3]);
    if let Some(loss) = loss.filter(|l| *l < 0.0) {
        let col = if loss <= super::super::THIN_LOSS_DB {
            pal.danger
        } else {
            pal.ok
        };
        let fill = Rect::from_min_max(well.min, pos2(m.p(at(loss), y).x, well.max.y));
        b.rrect(fill, m.s(3.0), Fill::Solid(col));
    }
    let safe = super::super::SAFE_LOSS_DB;
    let thin = super::super::THIN_LOSS_DB;
    for (db, col) in [(safe, pal.dim), (thin, pal.danger)] {
        b.segment(
            m.p(at(db), y - 3.0),
            m.p(at(db), y + 9.0),
            m.s(1.4),
            col,
            false,
        );
    }
    let w = Words::new(11.0, pal.dim).mono_strong();
    let ly = y + 23.0;
    w.put(b, s, m, (x0, ly), 30.0, Align2::LEFT_CENTER, Src::Str("0"));
    for db in [safe, thin] {
        buf.clear();
        let _ = write!(buf, "\u{2212}{:.0}", -db);
        w.put(
            b,
            s,
            m,
            (at(db), ly),
            30.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
    // The end: its number, then «dB» the kit's unit gap after it, as the foot's values
    // (one string would be split by the kit and read «−9dB»).
    let ctx = b.ctx().clone();
    let unit_w = w.width(&ctx, s, m, Src::Str("dB"));
    w.put(
        b,
        s,
        m,
        (x1, ly),
        unit_w + 4.0,
        Align2::RIGHT_CENTER,
        Src::Str("dB"),
    );
    buf.clear();
    let _ = write!(buf, "\u{2212}{RULER_DB:.0}");
    w.put(
        b,
        s,
        m,
        (x1 - unit_w - UNIT_GAP, ly),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
}

/// The last six seconds of correlation on a well, −1 … +1 about the middle line, drawn on
/// the verdict's own zones: safe above +0.2 (green), thins below −0.2 (red), each named
/// inside itself, clear of the trace; the scale +1 / 0 / −1 at the right, a line a second.
fn history(b: &mut Brush, st: &mut super::super::State, s: &Style, m: &Map, pal: &Pal) {
    let super::super::State { corr, wheel, .. } = st;
    let buf = &mut wheel.buf;
    let (x0, y0, x1, y1) = PLOT;
    let plot = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(plot, m.s(6.0), Fill::Solid(pal.well));
    b.rrect_stroke(plot, m.s(6.0), m.s(0.6), pal.bezel[3]);
    let cy = |c: f32| y0 + 6.0 + (y1 - y0 - 12.0) * (1.0 - c) * 0.5;
    let (safe, thin) = (super::super::SAFE_CORR, super::super::THIN_CORR);
    let (ok_zone, bad_zone) = (
        mix(pal.well, pal.ok, 0.10),
        mix(pal.well, pal.danger, if pal.dark { 0.12 } else { 0.10 }),
    );
    b.rect(
        m.r(x0 + 1.0, cy(1.0), x1 - x0 - 2.0, cy(safe) - cy(1.0)),
        Fill::Solid(ok_zone),
    );
    b.rect(
        m.r(x0 + 1.0, cy(thin), x1 - x0 - 2.0, cy(-1.0) - cy(thin)),
        Fill::Solid(bad_zone),
    );
    // A line a second, between the zones' names: no word sits on a grid line.
    let (safe_y, thin_y) = (cy(1.0) + 15.0, cy(-1.0) - 7.0);
    let grid = with_alpha(pal.ring, 0.07);
    for sec in 1..6 {
        let gx = m.p(x0 + (x1 - x0) * sec as f32 / 6.0, y0).x;
        b.vline(
            b.snap_mid(gx),
            m.p(x0, safe_y + 6.0).y,
            m.p(x0, thin_y - 13.0).y,
            b.px(),
            grid,
        );
    }
    // The verdict's thresholds dashed, the middle line whole.
    let line = with_alpha(pal.dim, 0.55);
    for c in [safe, thin] {
        b.dashed(
            &[m.p(x0 + 4.0, cy(c)), m.p(x1 - 4.0, cy(c))],
            m.s(0.9),
            line,
            m.s(3.0),
            m.s(3.0),
        );
    }
    b.hline(
        m.p(x0 + 4.0, y0).x,
        m.p(x1 - 4.0, y0).x,
        b.snap_mid(m.p(x0, cy(0.0)).y),
        m.s(0.9).max(b.px()),
        line,
    );
    // The scale at the right.
    let scale = Words::new(11.0, pal.dim).mono_strong();
    for (c, word) in [(1.0, "+1"), (0.0, "0"), (-1.0, "\u{2212}1")] {
        scale.put(
            b,
            s,
            m,
            (x1 + 5.0, cy(c) + 4.0),
            24.0,
            Align2::LEFT_CENTER,
            Src::Str(word),
        );
    }
    // The zones named inside themselves, in the top and bottom of their room.
    let ok = ensure_contrast_all(pal.ok, &[pal.well, ok_zone], 4.5);
    let bad = ensure_contrast_all(pal.danger, &[pal.well, bad_zone], 4.5);
    for (key, c, y, ink) in [
        ("face.concentus.zone.safe", safe, safe_y, ok),
        ("face.concentus.zone.thin", thin, thin_y, bad),
    ] {
        buf.clear();
        buf.push_str(frame::tr(key));
        buf.push(' ');
        signed(buf, c, 1);
        Words::new(11.0, ink).strong().put(
            b,
            s,
            m,
            (x0 + 8.0, y),
            x1 - x0 - 16.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
    }
    // The trace, over the zones: green, red where it thins.
    let n = super::super::CorrHistory::N as f32 - 1.0;
    let len = corr.len;
    let right = x1 - 8.0;
    let span = x1 - x0 - 14.0;
    let ok_line = ensure_contrast_all(pal.ok, &[pal.well, ok_zone], 3.0);
    let bad_line = ensure_contrast_all(pal.danger, &[pal.well, bad_zone], 3.0);
    let mut last: Option<Pos2> = None;
    let mut col: Color32 = ok_line;
    for (i, v) in corr.iter().enumerate() {
        let p = m.p(
            right - (len - 1 - i) as f32 / n * span,
            cy(v.clamp(-1.0, 1.0)),
        );
        col = if v < thin { bad_line } else { ok_line };
        if let Some(q) = last {
            b.segment(q, p, m.s(1.8), col, true);
        }
        last = Some(p);
    }
    if let Some(p) = last {
        b.dot(p, m.s(3.6), col);
    }
    // Its ends: six seconds ago, and now.
    let end = Words::new(11.0, pal.dim).weight(Weight::Medium);
    let ey = y1 + 16.0;
    end.put(
        b,
        s,
        m,
        (x0, ey),
        (x1 - x0) * 0.5,
        Align2::LEFT_CENTER,
        Src::Key("face.concentus.ago"),
    );
    end.put(
        b,
        s,
        m,
        (x1, ey),
        (x1 - x0) * 0.5,
        Align2::RIGHT_CENTER,
        Src::Key("face.concentus.now"),
    );
}
