//! The chain's printed panel and its three scopes (a child of `analog::chain`): the brushed
//! front plate with its screws, the orange path the sound takes and the section legends on
//! it; the sixteen voice cards; the filter's response by the DSP's law with its handle, the
//! newest voice's cutoff and the level going in; the amplifier's envelope by the RC law with
//! the newest voice's place on it. The scopes stay dark in every theme (the skin's display).

use super::{caps, decimal, minus, mono, mono_semi, nb, sans, tw, CalorInk, Hits};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::text::Src;
use crate::kit::{light, with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_core::inst::analog::CARDS;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::va::response;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// A small deterministic noise (the plate's grain is the same every frame).
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

// ---- the plate -----------------------------------------------------------------------------

/// A screen-printed section name (Plate::Legend): orange capitals at 12, letters apart;
/// its right end in board points.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &CalorInk, (x, y): (f32, f32), key: &str) -> f32 {
    let ctx = b.ctx().clone();
    let word = t(key);
    let wd = caps(12.0, p.legend, 0.12);
    let w = tw(&ctx, s, m, &wd, Src::Str(&word));
    wd.put(
        b,
        s,
        m,
        (x, y),
        w + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(&word),
    );
    x + w
}

/// The printed line the sound follows from `x0` to `x1` at `y`, ending in an arrowhead.
fn flow(b: &mut Brush, m: &Map, p: &CalorInk, x0: f32, x1: f32, y: f32) {
    let k = m.k;
    b.segment(m.p(x0, y), m.p(x1 - 7.0, y), 2.0 * k, p.path, false);
    b.polygon(
        &[m.p(x1 - 9.0, y - 5.0), m.p(x1, y), m.p(x1 - 9.0, y + 5.0)],
        p.path,
    );
}

/// A rule after a legend (the sections the path does not run through).
fn rule(b: &mut Brush, m: &Map, p: &CalorInk, x0: f32, x1: f32, y: f32) {
    b.segment(m.p(x0, y), m.p(x1, y), m.k, p.rule, false);
}

/// A quarter turn of the path round the corner `(cx, cy)`, from `a` to `b` (board points):
/// the board's `Q` curves, as a few points. Its first point is the line's last, so it is left
/// out: a point given twice doubles the polyline's width there (its mitre meets nothing).
fn corner(out: &mut Vec<Pos2>, m: &Map, a: (f32, f32), c: (f32, f32), z: (f32, f32)) {
    for i in 1..=6 {
        let u = i as f32 / 6.0;
        let v = 1.0 - u;
        let x = v * v * a.0 + 2.0 * v * u * c.0 + u * u * z.0;
        let y = v * v * a.1 + 2.0 * v * u * c.1 + u * u * z.1;
        out.push(m.p(x, y));
    }
}

/// The front plate: brushed charcoal (Material::Brushed), its edge and four screws; the path
/// the sound takes printed on it with the section legends; the cards' caption.
pub(super) fn panel(ui: &mut egui::Ui, s: &Style, m: &Map, p: &CalorInk) {
    let k = m.k;
    with_brush(ui.painter(), |b| {
        let (x, y, w, h) = (8.0, 34.0, 1024.0, 494.0);
        let r = m.r(x, y, w, h);
        let stops = [
            (0.0, mix(p.panel, p.white, 0.06)),
            (0.5, p.panel),
            (1.0, mix(p.panel, p.black, 0.08)),
        ];
        b.rrect(r, 6.0 * k, Fill::Stops(&stops));
        // The grain: fine level strokes, faint, the same every frame.
        let mut n = Noise(0x5eed_ca10);
        let lw = 0.5 * k;
        // The board's tile: 150 strokes in 240 × 60 points, each faint (its opacity times the
        // pattern's 0.9) — fine and dense, never corrugated.
        for _ in 0..(h * 10.0) as usize {
            let yy = y + 2.0 + n.next() * (h - 4.0);
            let x0 = x + n.range(-0.1, 1.0) * w;
            let len = n.range(60.0, 240.0);
            let (xa, xb) = (x0.max(x + 6.0), (x0 + len).min(x + w - 6.0));
            if xb > xa {
                let a = n.range(0.2, 1.0) * p.brush_op * 0.9;
                b.hline(
                    m.p(xa, 0.0).x,
                    m.p(xb, 0.0).x,
                    m.p(0.0, yy).y,
                    lw,
                    with_alpha(p.brush, a),
                );
            }
        }
        b.rrect_stroke(r, 6.0 * k, k, p.edge);
        // The top pair only: a bottom right screw would sit on Gain's value box (its column has
        // no room to move in, the CPU line is beside it), and one screw alone at the bottom
        // reads as one fallen off.
        for (sx, sy) in [(17.0, 43.0), (1023.0, 43.0)] {
            crate::kit::board::screw(b, m.p(sx, sy), 3.4 * k, p.rim, p.white, p.black);
        }
        // VOICE CARDS ▸ FILTER [model] ▸ AMP, then down the right edge and back under the
        // envelope into CHORUS ▸ OUTPUT.
        let x = legend(b, s, m, p, (34.0, 57.0), "face.calor.sec.cards");
        flow(b, m, p, x + 8.0, 276.0, 53.0);
        let x = legend(b, s, m, p, (284.0, 57.0), "face.calor.sec.filter");
        b.segment(m.p(x + 8.0, 53.0), m.p(358.0, 53.0), 2.0 * k, p.path, false);
        flow(b, m, p, 683.0, 703.0, 53.0);
        let x = legend(b, s, m, p, (709.0, 57.0), "face.calor.sec.amp");
        let mut path = vec![m.p(x + 8.0, 53.0), m.p(1022.0, 53.0)];
        corner(&mut path, m, (1022.0, 53.0), (1027.0, 53.0), (1027.0, 58.0));
        path.push(m.p(1027.0, 387.0));
        corner(
            &mut path,
            m,
            (1027.0, 387.0),
            (1027.0, 392.0),
            (1022.0, 392.0),
        );
        path.push(m.p(703.0, 392.0));
        corner(&mut path, m, (703.0, 392.0), (698.0, 392.0), (698.0, 397.0));
        path.push(m.p(698.0, 403.0));
        corner(&mut path, m, (698.0, 403.0), (698.0, 408.0), (703.0, 408.0));
        b.polyline(&path, 2.0 * k, p.path);
        b.polygon(
            &[m.p(703.0, 403.0), m.p(712.0, 408.0), m.p(703.0, 413.0)],
            p.path,
        );
        let x = legend(b, s, m, p, (716.0, 412.0), "face.calor.sec.chorus");
        flow(b, m, p, x + 6.0, 868.0, 408.0);
        let x = legend(b, s, m, p, (874.0, 412.0), "face.calor.sec.output");
        rule(b, m, p, x + 8.0, 1020.0, 408.0);
        let x = legend(b, s, m, p, (20.0, 412.0), "face.calor.sec.voice");
        rule(b, m, p, x + 8.0, 268.0, 408.0);
        // The cards' caption nearer the cards it explains than Condition's name under it.
        let bars = t("face.calor.bars");
        sans(11.0, p.dim, false).put(
            b,
            s,
            m,
            (20.0, 277.0),
            250.0,
            Align2::LEFT_CENTER,
            Src::Str(&bars),
        );
    });
}

/// The scope (Display::Scope) at board rect `(x, y, w, h)`: a bezel, the dark teal glass and
/// its sheen; the glass on screen.
fn scope(b: &mut Brush, m: &Map, p: &CalorInk, (x, y, w, h): (f32, f32, f32, f32)) -> Rect {
    let k = m.k;
    b.rrect(
        m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
        7.0 * k,
        Fill::Solid(mix(p.edge, p.black, 0.3)),
    );
    b.rrect_stroke(
        m.r(x - 1.5, y - 1.5, w + 3.0, h + 3.0),
        6.0 * k,
        0.8 * k,
        with_alpha(mix(p.panel, p.white, 0.18), 0.6),
    );
    let glass = m.r(x, y, w, h);
    b.rrect(glass, 5.0 * k, Fill::V(p.scope_hi, p.scope_lo));
    b.rrect(
        m.r(x, y, w, h * 0.45),
        5.0 * k,
        Fill::V(with_alpha(p.white, 0.035), with_alpha(p.white, 0.0)),
    );
    glass
}

// ---- the voice cards -----------------------------------------------------------------------

/// The cards' scope (board points).
const VOX: (f32, f32, f32, f32) = (20.0, 70.0, 248.0, 192.0);

/// Card `c`'s rect (board points): four across, four down.
fn card_at(c: usize) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = VOX;
    let gap = 5.0;
    let (cw, ch) = ((w - 16.0 - 3.0 * gap) / 4.0, (h - 16.0 - 3.0 * gap) / 4.0);
    (
        x + 8.0 + (c % 4) as f32 * (cw + gap),
        y + 8.0 + (c / 4) as f32 * (ch + gap),
        cw,
        ch,
    )
}

/// The sixteen voice cards on their scope: each lit by its amplifier while it sounds, the key
/// it plays, its number, its three oscillators' tuning as bars round a centre line (the
/// engine's trims, against the widest the cards can stray at this Condition). Click a card
/// to read its trims (and give the deck its keys); double-click to re-roll it.
#[allow(clippy::too_many_arguments)]
pub(super) fn cards(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    tele: &cantus_engine::Telemetry,
) {
    use super::super::{cards as cl, tel};
    let k = m.k;
    let all = cl::all_trims(spec);
    let detune = (spec.get("analog.detune") * 2.0 * spec.get("analog.condition")).max(0.5);
    let selected = app.inst.analog.selected_card;
    let (mut clicked, mut rerolled, mut hovered) = (None, None, None);
    for c in 0..CARDS {
        let (x, y, w, h) = card_at(c);
        let r = m.r(x, y, w, h);
        let resp = ui.interact(
            r,
            egui::Id::new(("calor-chain-card", track.0, c)),
            Sense::click(),
        );
        if resp.hovered() {
            hovered = Some(c);
        }
        if resp.double_clicked() {
            rerolled = Some(c);
        } else if resp.clicked() {
            clicked = Some(c);
        }
        hits.note(format!("card.{}", c + 1), r);
    }
    let glow = p.glow;
    with_brush(ui.painter(), |b| {
        hits.cards = scope(b, m, p, VOX);
        for (c, tr) in all.iter().enumerate() {
            let (x, y, w, h) = card_at(c);
            let r = m.r(x, y, w, h);
            let level = tele[tel::CARD_LEVEL + c];
            let key = tele[tel::CARD_KEY + c];
            let on = level > 0.0 && key > 0.0;
            let (hi, lo) = if hovered == Some(c) {
                (mix(p.card_hi, p.white, 0.06), mix(p.card_lo, p.white, 0.04))
            } else {
                (p.card_hi, p.card_lo)
            };
            b.rrect(r, 3.0 * k, Fill::V(hi, lo));
            let (edge, ew) = if selected == Some(c) {
                (p.acc, 2.0)
            } else if on {
                (p.acc, 1.2)
            } else {
                (p.card_edge, 0.8)
            };
            b.rrect_stroke(r.shrink(ew * 0.5 * k), 3.0 * k, ew * k, edge);
            let lamp = m.p(x + 9.0, y + 11.0);
            if on {
                let lit = 0.45 + 0.55 * level.min(1.0);
                if glow > 0.0 {
                    light::glow(b, lamp, 11.0 * k, p.acc, 0.8 * glow * lit);
                }
                b.radial(
                    Rect::from_center_size(lamp, vec2(8.0, 8.0) * k),
                    lamp,
                    vec2(3.4, 3.4) * k,
                    &[
                        (0.0, mix(p.acc, p.handle_edge, lit)),
                        (0.45, p.acc),
                        (1.0, p.lamp_deep),
                    ],
                    8,
                );
                let name = crate::note_names::name((key - 1.0).clamp(0.0, 127.0) as u8);
                mono_semi(12.0, p.s_ink).put(
                    b,
                    s,
                    m,
                    (x + 17.0, y + 15.0),
                    w - 30.0,
                    Align2::LEFT_CENTER,
                    Src::Str(&name),
                );
                hits.lamps.push((c, (key - 1.0).clamp(0.0, 127.0) as u8));
            } else {
                b.circle(lamp, 3.2 * k, Fill::Solid(p.lamp_off));
            }
            let n = (c + 1).to_string();
            mono(11.0, if on { p.s_ink } else { p.s_dim }).put(
                b,
                s,
                m,
                (x + w - 5.0, y + 15.0),
                20.0,
                Align2::RIGHT_CENTER,
                Src::Str(&n),
            );
            let by = y + h - 11.0;
            b.segment(
                m.p(x + 8.0, by),
                m.p(x + w - 8.0, by),
                0.8 * k,
                p.card_line,
                false,
            );
            for (i, cents) in tr.osc_cents.iter().enumerate() {
                let bx = x + 14.0 + i as f32 * (w - 28.0) / 2.0;
                let hh = ((cents / detune).abs() * 8.0).clamp(1.2, 8.0);
                let top = if *cents > 0.0 { by - hh } else { by };
                b.rrect(
                    m.r(bx - 2.5, top, 5.0, hh),
                    0.8 * k,
                    Fill::Solid(if on { p.acc2 } else { p.bars_quiet }),
                );
            }
            hits.bars.push(tr.osc_cents);
        }
    });
    if let Some(c) = hovered {
        crate::kit::hint::set_text(
            ui.ctx(),
            &format!("{} {}", t("calor.card"), c + 1),
            &format!(
                "{} \u{b7} {}",
                cl::card_tip(&all[c]),
                t("face.calor.card_tip")
            ),
            crate::kit::hint::Caps::NONE,
        );
    }
    if let Some(c) = rerolled {
        cl::reroll(app, track, spec, c);
    } else if let Some(c) = clicked {
        app.inst.analog.selected_card = if selected == Some(c) { None } else { Some(c) };
    }
}

// ---- the filter ----------------------------------------------------------------------------

/// The filter's scope and its plot (board points): 20 Hz … 20 kHz across, +24 … −48 dB down.
const FIL: (f32, f32, f32, f32) = (280.0, 70.0, 412.0, 192.0);
const PX: (f32, f32) = (328.0, 682.0);
const PY: (f32, f32) = (82.0, 238.0);
const F_LO: f32 = 20.0;
const F_HI: f32 = 20_000.0;
const DB_HI: f32 = 24.0;
const DB_LO: f32 = -48.0;

/// A frequency's x on the plot (board points).
fn fx(f: f32) -> f32 {
    PX.0 + (PX.1 - PX.0) * (f.max(F_LO) / F_LO).ln() / (F_HI / F_LO).ln()
}

/// A level's y on the plot (board points), unclamped.
fn fy(db: f32) -> f32 {
    PY.0 + (PY.1 - PY.0) * (DB_HI - db) / (DB_HI - DB_LO)
}

/// The fill's colour at board height `y`: the curve's orange, 0.26 at the plot's top to
/// 0.05 at its floor.
fn fill_at(p: &CalorInk, y: f32) -> Color32 {
    let u = ((y - PY.0) / (PY.1 - PY.0)).clamp(0.0, 1.0);
    with_alpha(p.curve, 0.26 + (0.05 - 0.26) * u)
}

/// The response's runs on the plot (board points): where it is above the floor, each run
/// ending exactly where it crosses it (`fill`: clamped to the top; else the stroke's, broken
/// where the peak leaves the top — a peak is never drawn flat along the edge).
fn runs(samples: &[(f32, f32)], fill: bool) -> Vec<Vec<(f32, f32)>> {
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut cur: Vec<(f32, f32)> = Vec::new();
    let inside = |db: f32| db >= DB_LO && (fill || db <= DB_HI);
    let y = |db: f32| fy(db.min(DB_HI));
    for w in samples.windows(2) {
        let ((x0, d0), (x1, d1)) = (w[0], w[1]);
        if cur.is_empty() && inside(d0) {
            cur.push((x0, y(d0)));
        }
        // Where the segment crosses a bound, the crossing ends or starts a run.
        let mut cuts: [(f32, bool); 2] = [(0.0, false); 2];
        let mut n = 0;
        for bound in [DB_LO, DB_HI] {
            if bound == DB_HI && fill {
                continue;
            }
            if (d0 - bound) * (d1 - bound) < 0.0 {
                let u = (bound - d0) / (d1 - d0);
                cuts[n] = (u, true);
                n += 1;
            }
        }
        cuts[..n].sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(u, _) in &cuts[..n] {
            let (xc, dc) = (x0 + (x1 - x0) * u, d0 + (d1 - d0) * u);
            if cur.is_empty() {
                cur.push((xc, fy(dc)));
            } else {
                cur.push((xc, fy(dc)));
                out.push(std::mem::take(&mut cur));
            }
        }
        if inside(d1) {
            cur.push((x1, y(d1)));
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out.retain(|r| r.len() > 1);
    out
}

/// The filter's scope: the grid and its words, the level going in, the response by the DSP's
/// law (`va::response`, at the quality's oversampled rate) filled and stroked, the cutoff's
/// dashed line and its handle, the newest voice's cutoff a ring on the curve, the bass a
/// four-pole loses, the readout. Drag across for the cutoff and up for the resonance (one
/// undo step; Shift is finer); click to put the cutoff there; double-click to reset both.
#[allow(clippy::too_many_arguments)]
pub(super) fn filter(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    tele: &cantus_engine::Telemetry,
) {
    use super::super::{filter as fl, tel};
    let k = m.k;
    let ctx = ui.ctx().clone();
    let resp = ui.interact(
        m.r(FIL.0, FIL.1, FIL.2, FIL.3),
        egui::Id::new(("calor-chain-filter", track.0)),
        Sense::click_and_drag(),
    );
    let fs = fl::settings(spec);
    let fc = spec.get("vcf.cutoff");
    let reso = spec.get("vcf.reso");
    let rate = 48_000.0 * (1u32 << (spec.get("quality").round().clamp(0.0, 2.0) as u32)) as f32;
    let db_at = |f: f32| response::magnitude_db(&fs, fc, f, rate);
    let n = 220;
    let samples: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let f = F_LO * (F_HI / F_LO).powf(i as f32 / n as f32);
            (fx(f), db_at(f))
        })
        .collect();
    let fill_runs = runs(&samples, true);
    let line_runs = runs(&samples, false);
    let hot = resp.hovered() || resp.dragged();
    let glow = p.glow;
    let cut_x = fx(fc);
    let cut_y = fy(db_at(fc)).clamp(PY.0 + 8.0, PY.1 - 8.0);
    with_brush(ui.painter(), |b| {
        hits.filter = scope(b, m, p, FIL);
        // The grid: every 12 dB (0 dB brighter, a ticked axis along it), the decades and
        // their halves.
        let mut db = DB_HI;
        while db >= DB_LO - 0.1 {
            let yy = fy(db);
            let (c, w) = if db.abs() < 0.1 {
                (p.grat_hi, 1.0)
            } else {
                (p.grat, 0.8)
            };
            b.hline(m.p(PX.0, 0.0).x, m.p(PX.1, 0.0).x, m.p(0.0, yy).y, w * k, c);
            db -= 12.0;
        }
        for f in [
            20.0f32, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 20_000.0,
        ] {
            b.vline(
                m.p(fx(f), 0.0).x,
                m.p(0.0, PY.0).y,
                m.p(0.0, PY.1).y,
                0.8 * k,
                p.grat,
            );
        }
        for i in 0..=40 {
            let xx = PX.0 + (PX.1 - PX.0) * i as f32 / 40.0;
            b.vline(
                m.p(xx, 0.0).x,
                m.p(0.0, fy(0.0) - 2.0).y,
                m.p(0.0, fy(0.0) + 2.0).y,
                0.8 * k,
                p.grat_hi,
            );
        }
        // The level going into the filter: its two channels and the clip lamp.
        let (mx, my0, my1) = (FIL.0 + 9.0, PY.0, PY.1);
        let peak = tele[tel::IN_PEAK];
        let lv = ((20.0 * peak.max(1e-6).log10() + 48.0) / 54.0).clamp(0.0, 1.0);
        let stops = [(0.0, p.meter0), (0.3, p.meter1), (1.0, p.meter2)];
        for dx in [0.0, 5.5] {
            b.rrect(
                m.r(mx - 2.0 + dx, my0 + 5.0, 4.5, my1 - my0 - 5.0),
                k,
                Fill::Solid(p.meter_ground),
            );
            let hh = (my1 - my0 - 5.0) * lv;
            if hh > 0.5 {
                b.rrect(
                    m.r(mx - 2.0 + dx, my1 - hh, 4.5, hh),
                    k,
                    Fill::Stops(&stops),
                );
            }
        }
        let clip = if peak >= 1.0 {
            p.clip
        } else {
            mix(p.clip, p.scope_lo, 0.72)
        };
        b.rrect(m.r(mx - 2.0, my0, 10.0, 3.4), 0.8 * k, Fill::Solid(clip));
        // The response: filled to the floor, stroked (a phosphor's bloom at night).
        for run in &fill_runs {
            for w in run.windows(2) {
                let (a, z) = (w[0], w[1]);
                let base = m.p(0.0, PY.1).y;
                let (pa, pz) = (m.p(a.0, a.1), m.p(z.0, z.1));
                let (ca, cz, cb) = (fill_at(p, a.1), fill_at(p, z.1), fill_at(p, PY.1));
                b.shaded_tri([pa, pz, pos2(pz.x, base)], [ca, cz, cb]);
                b.shaded_tri([pa, pos2(pz.x, base), pos2(pa.x, base)], [ca, cb, cb]);
            }
        }
        let mut end = Pos2::ZERO;
        for run in &line_runs {
            let pts: Vec<Pos2> = run.iter().map(|&(x, y)| m.p(x, y)).collect();
            if glow > 0.0 {
                b.polyline(&pts, 7.0 * k, with_alpha(p.curve, 0.18 * glow));
            }
            b.polyline(&pts, 2.2 * k, p.curve);
            if let Some(l) = pts.last() {
                end = *l;
            }
        }
        hits.curve_end = end;
        b.dashed(
            &[m.p(cut_x, PY.0), m.p(cut_x, PY.1)],
            k,
            with_alpha(p.curve, 0.55),
            3.0 * k,
            4.0 * k,
        );
        // The newest voice's cutoff now: a ring on the curve, while one sounds.
        let live = tele[tel::CUTOFF];
        if live > 0.0 {
            let lx = fx(live.clamp(F_LO, F_HI));
            let ly = fy(db_at(live)).clamp(PY.0 + 5.0, PY.1 - 5.0);
            let c = m.p(lx, ly);
            b.circle(c, 5.0 * k, Fill::Solid(p.scope_lo));
            b.circle_stroke(c, 5.0 * k, 1.8 * k, p.s_ink);
            hits.live = Some(c);
        }
        // The bass a four-pole loses at this resonance: from 0 dB down to the passband.
        let loss = response::bass_loss_db(&fs);
        if fs.model.four_pole() && loss < -0.5 && fc > 80.0 {
            let bx = fx(26.0);
            let (b0, b1) = (fy(0.0), fy(db_at(26.0)).min(PY.1));
            b.segment(m.p(bx, b0), m.p(bx, b1), 1.4 * k, p.s_ink, false);
            for yy in [b0, b1] {
                b.segment(
                    m.p(bx - 4.0, yy),
                    m.p(bx + 4.0, yy),
                    1.2 * k,
                    p.s_ink,
                    false,
                );
            }
            let text = crate::i18n::tf("face.calor.bass_line", &[("db", &decimal(loss, 1))]);
            sans(11.5, p.s_ink, false).put(
                b,
                s,
                m,
                (bx + 9.0, fy(0.0) + 24.0),
                140.0,
                Align2::LEFT_CENTER,
                Src::Str(&text),
            );
            hits.read("bass", text);
        }
        // The handle: the cutoff on the curve.
        let h = m.p(cut_x, cut_y);
        if hot {
            light::glow(b, h, 16.0 * k, p.curve, 0.6);
        }
        b.circle(h, 8.0 * k, Fill::Solid(p.curve));
        b.circle_stroke(h, 8.0 * k, 1.6 * k, p.handle_edge);
        hits.handle = h;
    });
    // The words: the axes, what the two marks are, the readout.
    with_brush(ui.painter(), |b| {
        let axis = mono(11.0, p.s_dim);
        let mut db = DB_HI;
        while db >= DB_LO - 0.1 {
            let text = if db.abs() < 0.1 {
                "0".to_string()
            } else {
                minus(&format!("{db:+.0}")).into_owned()
            };
            axis.put(
                b,
                s,
                m,
                (PX.0 - 6.0, fy(db) + 4.0),
                30.0,
                Align2::RIGHT_CENTER,
                Src::Str(&text),
            );
            db -= 12.0;
        }
        for (f, l) in [
            (50.0f32, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (500.0, "500"),
            (1000.0, "1k"),
            (2000.0, "2k"),
            (5000.0, "5k"),
            (10_000.0, "10k"),
        ] {
            axis.put(
                b,
                s,
                m,
                (fx(f), FIL.1 + FIL.3 - 6.0),
                34.0,
                Align2::CENTER_CENTER,
                Src::Str(l),
            );
        }
        let small = sans(11.0, p.s_dim, false);
        small.put(
            b,
            s,
            m,
            (PX.0 - 6.0, FIL.1 + FIL.3 - 6.0),
            30.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.calor.hz"),
        );
        small.put(
            b,
            s,
            m,
            (FIL.0 + 12.0, FIL.1 + FIL.3 - 6.0),
            24.0,
            Align2::CENTER_CENTER,
            Src::Key("face.calor.in"),
        );
        // What the two marks are: the cutoff (the handle) and the newest voice now (the ring).
        let ky = PY.0 + 14.0;
        b.circle(m.p(PX.0 + 14.0, ky - 4.0), 5.0 * k, Fill::Solid(p.curve));
        b.circle_stroke(m.p(PX.0 + 14.0, ky - 4.0), 5.0 * k, 1.4 * k, p.handle_edge);
        let w1 = t("face.calor.legend_cutoff");
        let words = sans(11.5, p.s_dim, false);
        words.put(
            b,
            s,
            m,
            (PX.0 + 25.0, ky),
            80.0,
            Align2::LEFT_CENTER,
            Src::Str(&w1),
        );
        let kx = PX.0 + 25.0 + tw(&ctx, s, m, &words, Src::Str(&w1)) + 18.0;
        b.circle(m.p(kx, ky - 4.0), 4.4 * k, Fill::Solid(p.scope_lo));
        b.circle_stroke(m.p(kx, ky - 4.0), 4.4 * k, 1.6 * k, p.s_ink);
        let w2 = t("face.calor.legend_live");
        words.put(
            b,
            s,
            m,
            (kx + 11.0, ky),
            170.0,
            Align2::LEFT_CENTER,
            Src::Str(&w2),
        );
        let legend_end = kx + 11.0 + tw(&ctx, s, m, &words, Src::Str(&w2));
        // The readout, in the corner the curve leaves free (beside the handle when the peak
        // stands there, on a glass pill when nothing is free).
        let hz = nb(&fl::hz_text(fc));
        let note = nb(&fl::note_of(fc));
        let osc = reso >= 1.0;
        let third = if osc {
            t("calor.self_osc")
        } else {
            crate::i18n::tf(
                "face.calor.resonance_line",
                &[("pct", &format!("{:.0}", reso * 100.0))],
            )
        };
        let big = mono_semi(14.0, p.s_ink);
        let w = tw(&ctx, s, m, &big, Src::Str(&hz))
            .max(tw(&ctx, s, m, &mono(11.5, p.s_dim), Src::Str(&note)))
            .max(tw(&ctx, s, m, &words, Src::Str(&third)));
        let clear = |right: f32| {
            let (l, r, top, bot) = (right - w - 4.0, right + 4.0, PY.0, PY.0 + 50.0);
            let hit = |x: f32, y: f32| x >= l && x <= r && y >= top && y <= bot;
            !line_runs.iter().flatten().any(|&(x, y)| hit(x, y))
                && !(cut_x + 9.0 >= l && cut_x - 9.0 <= r && cut_y - 9.0 <= bot)
        };
        let mut right = PX.1 - 6.0;
        let mut pill = false;
        if !clear(right) {
            let beside = cut_x - 22.0;
            if beside - w >= legend_end + 14.0 && clear(beside) {
                right = beside;
            } else {
                pill = true;
            }
        }
        if pill {
            b.rrect(
                m.r(right - w - 6.0, PY.0 + 1.0, w + 10.0, 50.0),
                4.0 * k,
                Fill::Solid(with_alpha(p.scope_lo, 0.88)),
            );
        }
        big.put(
            b,
            s,
            m,
            (right, PY.0 + 14.0),
            w + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(&hz),
        );
        mono(11.5, p.s_dim).put(
            b,
            s,
            m,
            (right, PY.0 + 30.0),
            w + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(&note),
        );
        let ink = if osc { p.curve } else { p.s_dim };
        sans(11.5, ink, false).put(
            b,
            s,
            m,
            (right, PY.0 + 45.0),
            w + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(&third),
        );
        hits.read(
            "readout",
            format!("{hz} {note} {third}").replace('\u{a0}', " "),
        );
    });
    if resp.hovered() {
        crate::kit::hint::set_text(
            ui.ctx(),
            &t("calor.vcf.cutoff"),
            &t("calor.filter_tip"),
            crate::kit::hint::Caps::PARAM,
        );
    }
    let plot_w = (PX.1 - PX.0) * k;
    let plot_h = (PY.1 - PY.0) * k;
    let fine = if ui.input(|i| i.modifiers.shift) {
        0.2
    } else {
        1.0
    };
    if resp.drag_started() {
        app.inst.analog.drag = Some((fc, reso));
    }
    if resp.dragged() {
        let d = resp.drag_delta() * fine;
        let cut = fc * (F_HI / F_LO).powf(d.x / plot_w);
        let r = reso - 1.2 * d.y / plot_h;
        super::super::set_filter(app, track, cut.clamp(F_LO, F_HI), r.clamp(0.0, 1.2));
    }
    if resp.drag_stopped() {
        app.inst.analog.drag = None;
        app.end_gesture();
    }
    if resp.double_clicked() {
        app.end_gesture();
        let defaults: Vec<(&str, f32)> = ["vcf.cutoff", "vcf.reso"]
            .iter()
            .filter_map(|key| spec.kind.param(key).map(|i| (*key, i.default)))
            .collect();
        super::super::set_values(app, track, "filter-reset", &defaults);
        app.end_gesture();
    } else if resp.clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            let x = PX.0 + (q.x - m.p(PX.0, 0.0).x) / k;
            let f = F_LO * (F_HI / F_LO).powf(((x - PX.0) / (PX.1 - PX.0)).clamp(0.0, 1.0));
            app.set_inst_value(track, "vcf.cutoff", f, false);
        }
    }
}

// ---- the amplifier -------------------------------------------------------------------------

/// The amplifier's scope (board points).
const AMP: (f32, f32, f32, f32) = (704.0, 70.0, 316.0, 192.0);
/// The RC law's constants (`va::env`): how far past the peak the attack aims, how far past
/// its end a discharge aims, and how many time constants each lasts.
const ATTACK_OVERSHOOT: f32 = 0.3;
const DISCHARGE_OVERSHOOT: f32 = 0.001;
const LN_ATTACK: f32 = 1.466_337_1;
const LN_DISCHARGE: f32 = 6.908_755;

/// The envelope's shape: its model, sustain, and the four stages' widths on the scope
/// (board points: the attack, decay and release on a square-root clock, the hold fixed).
struct Shape {
    model: cantus_dsp::va::EnvModel,
    sustain: f32,
    marks: [f32; 5],
}

impl Shape {
    fn of(spec: &NativeSpec, x0: f32, x1: f32) -> Shape {
        use cantus_dsp::va::EnvModel;
        let model = EnvModel::from_index(spec.get("env2.model"));
        // The times are stored in milliseconds.
        let ms = |key: &str| spec.get(key).max(0.5);
        let sustain = match model {
            EnvModel::OneShot => 0.0,
            _ => spec.get("env2.s").clamp(0.0, 1.0),
        };
        let release = match model {
            EnvModel::Ads | EnvModel::OneShot => ms("env2.d"),
            _ => ms("env2.r"),
        };
        let kk = 5.4;
        let w = [
            ms("env2.a").sqrt() * kk,
            ms("env2.d").sqrt() * kk,
            60.0,
            release.sqrt() * kk,
        ];
        let sx = (x1 - x0) / w.iter().sum::<f32>();
        let mut marks = [x0; 5];
        for i in 0..4 {
            marks[i + 1] = marks[i] + w[i] * sx;
        }
        marks[4] = x1;
        Shape {
            model,
            sustain,
            marks,
        }
    }

    fn digital(&self) -> bool {
        self.model == cantus_dsp::va::EnvModel::Digital
    }

    /// The level `u` (0 … 1) through stage `i` (0 attack, 1 decay, 3 release).
    fn level(&self, i: usize, u: f32) -> f32 {
        let s = self.sustain;
        let d = DISCHARGE_OVERSHOOT;
        match (i, self.digital()) {
            (0, true) => u,
            (0, false) => (1.0 + ATTACK_OVERSHOOT) * (1.0 - (-LN_ATTACK * u).exp()),
            (1, true) => 1.0 - (1.0 - s) * u,
            (1, false) => {
                let tgt = s - d * (1.0 - s);
                tgt + (1.0 - tgt) * (-LN_DISCHARGE * u).exp()
            }
            (_, true) => s * (1.0 - u),
            (_, false) => -d + (s + d) * (-LN_DISCHARGE * u).exp(),
        }
        .clamp(0.0, 1.0)
    }

    /// Where stage `i` is at `level` (0 … 1 through it): the law turned round.
    fn place(&self, i: usize, level: f32) -> f32 {
        let s = self.sustain;
        let d = DISCHARGE_OVERSHOOT;
        let lnr = |v: f32| -v.max(1e-6).ln();
        let u = match (i, self.digital()) {
            (0, true) => level,
            (0, false) => lnr(1.0 - level / (1.0 + ATTACK_OVERSHOOT)) / LN_ATTACK,
            (1, true) => (1.0 - level) / (1.0 - s).max(1e-6),
            (1, false) => {
                let tgt = s - d * (1.0 - s);
                lnr((level - tgt) / (1.0 - tgt).max(1e-6)) / LN_DISCHARGE
            }
            (_, true) => 1.0 - level / s.max(1e-6),
            (_, false) => lnr((level + d) / (s + d)) / LN_DISCHARGE,
        };
        u.clamp(0.0, 1.0)
    }
}

/// The amplifier's scope: its envelope from its four times by the RC law (the attack aimed
/// past the peak, the decay and release discharging), the hold at the sustain level, time on
/// a square-root clock; the breakpoints marked, the stages named; the newest voice's place on
/// it lit while one sounds.
pub(super) fn amp(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    spec: &NativeSpec,
    tele: &cantus_engine::Telemetry,
) {
    use super::super::tel;
    let k = m.k;
    let (x, y, w, h) = AMP;
    let (x0, x1, y0, y1) = (x + 14.0, x + w - 14.0, y + 16.0, y + h - 26.0);
    let sh = Shape::of(spec, x0, x1);
    let mk = sh.marks;
    let ly = |level: f32| y1 - (y1 - y0) * level;
    let ys = ly(sh.sustain);
    let steps = 32;
    let mut pts: Vec<(f32, f32)> = vec![(x0, y1)];
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        pts.push((mk[0] + (mk[1] - mk[0]) * u, ly(sh.level(0, u))));
    }
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        pts.push((mk[1] + (mk[2] - mk[1]) * u, ly(sh.level(1, u))));
    }
    pts.push((mk[3], ys));
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        pts.push((mk[3] + (mk[4] - mk[3]) * u, ly(sh.level(3, u))));
    }
    let glow = p.glow;
    with_brush(ui.painter(), |b| {
        hits.amp = scope(b, m, p, AMP);
        for i in 0..5 {
            let yy = y0 + (y1 - y0) * i as f32 / 4.0;
            let c = if i == 4 { p.grat_hi } else { p.grat };
            b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, yy).y, 0.8 * k, c);
        }
        for xx in mk {
            b.vline(
                m.p(xx, 0.0).x,
                m.p(0.0, y0).y,
                m.p(0.0, y1).y,
                0.8 * k,
                p.grat,
            );
        }
        let base = m.p(0.0, y1).y;
        let fill = |yy: f32| {
            let u = ((yy - y0) / (y1 - y0)).clamp(0.0, 1.0);
            with_alpha(p.curve, 0.24 + (0.05 - 0.24) * u)
        };
        for wv in pts.windows(2) {
            let (a, z) = (wv[0], wv[1]);
            let (pa, pz) = (m.p(a.0, a.1), m.p(z.0, z.1));
            let (ca, cz, cb) = (fill(a.1), fill(z.1), fill(y1));
            b.shaded_tri([pa, pz, pos2(pz.x, base)], [ca, cz, cb]);
            b.shaded_tri([pa, pos2(pz.x, base), pos2(pa.x, base)], [ca, cb, cb]);
        }
        let screen: Vec<Pos2> = pts.iter().map(|&(px, py)| m.p(px, py)).collect();
        if glow > 0.0 {
            b.polyline(&screen, 7.0 * k, with_alpha(p.curve, 0.18 * glow));
        }
        b.polyline(&screen, 2.2 * k, p.curve);
        for (px, py) in [(mk[1], y0), (mk[2], ys), (mk[3], ys)] {
            let c = m.p(px, py);
            b.circle(c, 4.2 * k, Fill::Solid(p.scope_lo));
            b.circle_stroke(c, 4.2 * k, 1.6 * k, p.handle_edge);
        }
        // The newest voice now: its stage and level, placed on the law.
        let stage = tele[tel::ENV2_STAGE].round() as i32;
        let level = tele[tel::ENV2].clamp(0.0, 1.0);
        let at = match stage {
            1 => Some(mk[0] + (mk[1] - mk[0]) * sh.place(0, level)),
            2 => Some(mk[1] + (mk[2] - mk[1]) * sh.place(1, level)),
            3 => Some(mk[2]),
            4 => Some(mk[3] + (mk[4] - mk[3]) * sh.place(3, level)),
            _ => None,
        };
        if let Some(px) = at {
            let c = m.p(px, ly(level));
            if glow > 0.0 {
                light::glow(b, c, 10.0 * k, p.curve, 0.6 * glow);
            }
            b.circle(c, 4.6 * k, Fill::Solid(p.curve));
            b.circle_stroke(c, 4.6 * k, 1.4 * k, p.handle_edge);
            hits.env_now = Some(c);
        }
        let words = mono(11.5, p.s_dim);
        for (i, letter) in ["A", "D", "S", "R"].iter().enumerate() {
            let cx = (mk[i] + mk[i + 1]) * 0.5;
            words.put(
                b,
                s,
                m,
                (cx, y + h - 8.0),
                16.0,
                Align2::CENTER_CENTER,
                Src::Str(letter),
            );
        }
    });
    let glass = m.r(x, y, w, h);
    if ui.rect_contains_pointer(glass) {
        crate::kit::hint::set_text(
            ui.ctx(),
            &t("face.calor.sec.amp"),
            &t("face.calor.amp_tip"),
            crate::kit::hint::Caps::NONE,
        );
    }
}
