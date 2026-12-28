//! The hit on the VFD (the board's `vfd`): the selected pad's hit rendered through the real
//! DSP in a neutral phosphor, its amplitude envelope in the second voice, its pitch in the
//! 808 yellow on a log-Hz axis of two decades (20 Hz … 2 kHz: the kick's fall from 106 Hz
//! to 43.7 Hz spans a third of the glass), the readout of what the tail is tuned to. The
//! handles sit on the display's rails round the plot, never on the curves — A, H and D on
//! the time rails, P and T on the pitch rails — each with a faint guide to where it acts;
//! a click on the glass plays the pad. Dark in every theme; on Night the curves bloom with
//! the kit's glow strip.

use super::{minus, mono, sans, Hits};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::PulsusInk;
use crate::kit::skin::textures::{self, Tile};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use crate::views::pulsus_editor::display::{env_at, pitch_at, tuned_readout};
use crate::views::pulsus_editor::{audition, set_field};
use cantus_core::{DrumPad, PadField, PadVoice, PulsusParams, TrackId};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// The glass (board points).
const GLASS: (f32, f32, f32, f32) = (262.0, 40.0, 506.0, 278.0);
/// The plot inside it.
const PX0: f32 = 302.0;
const PX1: f32 = 704.0;
const PY0: f32 = 98.0;
const PY1: f32 = 274.0;
/// The rails round the plot: top and bottom (time), left and right (pitch).
const RT: f32 = PY0 - 14.0;
const RB: f32 = PY1 + 14.0;
const RL: f32 = PX0 - 18.0;
const RR: f32 = PX1 + 14.0;
/// The pitch axis's decades over its height.
const DECADES: f32 = 2.0;

/// Where the face's leads meet the display (board points): the D handle's x, the P and T
/// handles' heights (a voice with no pitch has neither).
pub(super) struct Rails {
    pub xd: f32,
    pub y_p: Option<f32>,
    pub y_t: Option<f32>,
}

/// The board y of `hz` on the pitch axis.
fn ly(hz: f32) -> f32 {
    let f = ((hz.max(20.0) / 20.0).log10() / DECADES).clamp(0.0, 1.0);
    PY1 - f * (PY1 - PY0)
}

/// The display for `pad` (or the words that there is none yet), its handles live.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    kit: &PulsusParams,
    pad: Option<&DrumPad>,
) -> Rails {
    let k = m.k;
    let (gx, gy, gw, gh) = GLASS;
    let glass = m.r(gx, gy, gw, gh);
    hits.vfd = glass;
    let resp = ui.interact(glass, ui.id().with("pulsus-face-vfd"), Sense::click());
    with_brush(ui.painter(), |b| {
        b.rrect(glass.expand(2.0 * k), 7.0 * k, Fill::Solid(p.vfd_edge));
        b.rrect(glass, 6.0 * k, Fill::V(mix(p.vfd, p.vfd_hi, 0.25), p.vfd));
        textures::lay_rounded(b, glass, 6.0 * k, Tile::Mesh, p.white, 0.05);
    });
    let Some(pad) = pad else {
        with_brush(ui.painter(), |b| {
            sans(14.0, p.v_yel, true).put(
                b,
                s,
                m,
                (gx + 16.0, gy + 24.0),
                gw - 32.0,
                Align2::LEFT_CENTER,
                Src::Key("pad.none_yet"),
            );
        });
        return Rails {
            xd: 652.0,
            y_p: None,
            y_t: None,
        };
    };
    let preview = app
        .pulsus
        .preview(&mut app.engine.samples, pad, kit.version)
        .clone();
    let secs = preview.seconds;
    let xt = |tt: f32| PX0 + (tt / secs).clamp(0.0, 1.0) * (PX1 - PX0);
    let pitch: Option<Vec<(f32, f32)>> = (0..=160)
        .map(|i| {
            let tt = secs * i as f32 / 160.0;
            pitch_at(pad, kit.version, tt).map(|hz| (xt(tt), ly(hz)))
        })
        .collect();
    let readout = match pitch_at(pad, kit.version, secs) {
        Some(hz) => tuned_readout(hz),
        None if pad.voice == PadVoice::Sample => pad
            .sample
            .as_deref()
            .or(pad.layers.first().map(|l| l.sample.as_str()))
            .and_then(|q| std::path::Path::new(q).file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| t("pad.sample_none")),
        None => crate::widgets::knob::readout(pad.tone, "Hz"),
    };
    let line = format!("{}  \u{b7}  {}", pad.name, minus(&readout));
    hits.values.push(("readout".into(), line.clone()));
    let (a, h) = (pad.attack_ms / 1000.0, pad.hold_ms / 1000.0);
    let (ta, th, td) = (a, a + h, a + h + pad.decay);
    let (xa, xd) = (xt(ta), xt(td));
    // At rest the hold's handle sits beside the attack's (both at 0 ms).
    let xh = xt(th).max(xa + 19.0);
    let y_p = pitch.as_ref().map(|pts| pts[0].1);
    let y_t = pitch.as_ref().map(|pts| pts[pts.len() - 1].1);
    with_brush(ui.painter(), |b| {
        b.register(glass, "pulsus.face.vfd", &[], &[]);
        paint(b, s, m, p, &preview, pad, pitch.as_deref(), &line);
        // The guides from the rails to where each handle acts.
        let guide = |b: &mut Brush, a: (f32, f32), z: (f32, f32), c| {
            b.dashed(
                &[m.p(a.0, a.1), m.p(z.0, z.1)],
                k,
                with_alpha(c, 0.7),
                2.0 * k,
                3.0 * k,
            );
        };
        let env_y = PY1 - env_at(pad, td) * (PY1 - PY0);
        guide(b, (xd, RB - 8.0), (xd, env_y), p.v_env);
        if let (Some(yp), Some(yt)) = (y_p, y_t) {
            guide(b, (RL + 8.0, yp), (PX0, yp), p.v_yel);
            guide(b, (PX1, yt), (RR - 8.0, yt), p.v_yel);
        }
    });
    // The handles, on their rails.
    let mut spots: Vec<(Pos2, PadField, &str, egui::Color32, bool)> = vec![
        (pos2(xa, RT), PadField::Attack, "A", p.v_env, true),
        (pos2(xh, RT), PadField::Hold, "H", p.v_env, true),
        (pos2(xd, RB), PadField::Decay, "D", p.v_env, true),
    ];
    if let (Some(yp), Some(yt)) = (y_p, y_t) {
        let drop = if pad.voice == PadVoice::Kick {
            PadField::PitchDrop
        } else {
            PadField::PitchEnv
        };
        spots.push((pos2(RL, yp), drop, "P", p.v_yel, false));
        spots.push((pos2(RR, yt), PadField::Tune, "T", p.v_yel, false));
    }
    for (at, field, glyph, col, along) in spots {
        handle(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            (at, field, glyph, col, along),
            secs,
        );
    }
    if resp.clicked() {
        audition(app, track, pad.pitch, 110);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), &t("pulsus.audition"), "", Caps::NONE);
    }
    hits.note("vfd", glass);
    Rails { xd, y_p, y_t }
}

/// The glass's grid, scales, hit, envelope, pitch, readout and rails (board points).
#[allow(clippy::too_many_arguments)]
fn paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    preview: &crate::views::pulsus_editor::Preview,
    pad: &DrumPad,
    pitch: Option<&[(f32, f32)]>,
    line: &str,
) {
    let k = m.k;
    let (gx, gy, gw, gh) = GLASS;
    let secs = preview.seconds;
    sans(14.0, p.v_yel, true).put(
        b,
        s,
        m,
        (gx + 16.0, gy + 24.0),
        gw - 32.0,
        Align2::LEFT_CENTER,
        Src::Str(line),
    );
    for i in 1..10 {
        let x = PX0 + (PX1 - PX0) * i as f32 / 10.0;
        b.segment(m.p(x, PY0), m.p(x, PY1), 0.8 * k, p.v_grid, false);
    }
    let scale = mono(11.0, p.v_dim);
    if pitch.is_some() {
        for (hz, label) in [
            (30.0f32, "30"),
            (50.0, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (500.0, "500"),
            (1_000.0, "1k"),
            (2_000.0, "2k"),
        ] {
            let y = ly(hz);
            b.segment(m.p(PX0, y), m.p(PX1, y), 0.8 * k, p.v_grid, false);
            scale.put(
                b,
                s,
                m,
                (PX1 + 30.0, y + 4.0),
                30.0,
                Align2::LEFT_CENTER,
                Src::Str(label),
            );
        }
        sans(11.0, p.v_dim, false).put(
            b,
            s,
            m,
            (PX1 + 30.0, PY0 - 20.0),
            30.0,
            Align2::LEFT_CENTER,
            Src::Str("Hz"),
        );
    } else {
        // No pitch to scale: the grid's rows at quarters, unlabelled.
        for i in 1..4 {
            let y = PY0 + (PY1 - PY0) * i as f32 / 4.0;
            b.segment(m.p(PX0, y), m.p(PX1, y), 0.8 * k, p.v_grid, false);
        }
    }
    b.rrect_stroke(
        Rect::from_min_max(m.p(PX0, PY0), m.p(PX1, PY1)),
        0.0,
        k,
        p.v_grid,
    );
    // The hit: its min/max columns and the line through each column's start.
    let mid = (PY0 + PY1) * 0.5;
    let sc = (PY1 - PY0) * 0.46 / preview.peak.max(1e-4);
    let n = preview.columns.len().max(1);
    let w = (PX1 - PX0) / n as f32;
    let fill = with_alpha(p.v_wave, 0.13);
    for (i, (lo, hi)) in preview.columns.iter().enumerate() {
        let x = PX0 + i as f32 * w;
        b.rect(
            Rect::from_min_max(m.p(x, mid - hi * sc), m.p(x + w, mid - lo * sc + 0.5)),
            Fill::Solid(fill),
        );
    }
    let wave: Vec<Pos2> = preview
        .line
        .iter()
        .enumerate()
        .map(|(i, v)| m.p(PX0 + (i as f32 + 0.5) * w, mid - v * sc))
        .collect();
    b.polyline(&wave, k, with_alpha(p.v_wave, 0.5));
    let env: Vec<Pos2> = (0..=160)
        .map(|i| {
            let tt = secs * i as f32 / 160.0;
            m.p(
                PX0 + (tt / secs) * (PX1 - PX0),
                PY1 - env_at(pad, tt) * (PY1 - PY0),
            )
        })
        .collect();
    let bloom = p.glow * k;
    if bloom > 0.0 {
        b.glow_polyline(&env, 1.5 * k, p.v_env, with_alpha(p.v_env, 0.22), bloom);
    } else {
        b.polyline(&env, 1.5 * k, p.v_env);
    }
    if let Some(pts) = pitch {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| m.p(x, y)).collect();
        if bloom > 0.0 {
            b.glow_polyline(
                &pts,
                2.6 * k,
                p.v_yel,
                with_alpha(p.v_yel, 0.28),
                bloom * 1.4,
            );
        } else {
            b.polyline(&pts, 2.6 * k, p.v_yel);
        }
    }
    // The rails.
    for (a, z) in [
        ((PX0, RT), (PX1, RT)),
        ((PX0, RB), (PX1, RB)),
        ((RL, PY0), (RL, PY1)),
        ((RR, PY0), (RR, PY1)),
    ] {
        b.segment(m.p(a.0, a.1), m.p(z.0, z.1), 2.2 * k, p.v_grid, true);
    }
    // The time scale under the plot.
    for (f, align) in [
        (0.0f32, Align2::LEFT_CENTER),
        (0.5, Align2::CENTER_CENTER),
        (1.0, Align2::RIGHT_CENTER),
    ] {
        // A no-break space: the value role keeps the unit at the figure's size.
        let label = crate::widgets::knob::readout(secs * f * 1_000.0, "ms").replace(' ', "\u{a0}");
        scale.put(
            b,
            s,
            m,
            (PX0 + f * (PX1 - PX0), gy + gh - 10.0),
            80.0,
            align,
            Src::Str(&label),
        );
    }
}

/// One handle on its rail: a ring with its letter, dragged along the rail (`along`: the
/// time rails, left and right; else the pitch rails, up and down) by how far it moves —
/// one undo step per drag.
#[allow(clippy::too_many_arguments)]
fn handle(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    (at, field, glyph, col, along): (Pos2, PadField, &str, egui::Color32, bool),
    secs: f32,
) {
    let k = m.k;
    let c = m.p(at.x, at.y);
    let r = Rect::from_center_size(c, vec2(20.0, 20.0) * k);
    let id = ui.id().with(("pulsus-face-handle", glyph));
    let resp = ui.interact(r, id, Sense::drag());
    let hot = resp.hovered() || resp.dragged();
    with_brush(ui.painter(), |b| {
        let rr = if hot { 9.5 } else { 8.5 } * k;
        if hot && p.glow > 0.0 {
            crate::kit::light::glow(b, c, 16.0 * k, col, 0.35);
        }
        b.circle(
            c,
            rr,
            Fill::Solid(if hot { mix(p.vfd, col, 0.22) } else { p.vfd }),
        );
        b.circle_stroke(c, rr, 1.6 * k, col);
        sans(11.0, col, true).put_in(
            b,
            s,
            m.tk,
            Rect::from_center_size(c + vec2(0.0, 0.5 * k), vec2(16.0, 14.0) * k),
            egui::Align::Center,
            Src::Str(glyph),
        );
    });
    let name = t(field.info(pad.voice).label_key);
    if hot {
        let mut v = String::new();
        super::panel::write_field(field, &field.info(pad.voice), field.get(pad), &mut v);
        hint::set_text(ui.ctx(), &name, &minus(&v), Caps::PARAM);
    }
    if resp.dragged() {
        let d = resp.drag_delta() / k;
        let plot_w = PX1 - PX0;
        let st_per_pt = -12.0 * 10f32.log2() * DECADES / (PY1 - PY0);
        let now = field.get(pad);
        let value = if along {
            match field {
                PadField::Decay => now * 2f32.powf(d.x / 60.0),
                _ => (now + d.x / plot_w * secs * 1000.0).max(0.0),
            }
        } else {
            now + d.y * st_per_pt
        };
        let info = field.info(pad.voice);
        let value = value.clamp(info.min, info.max);
        if value != now {
            set_field(app, track, pad.id, field, value, true);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    hits.note(format!("handle.{glyph}"), r);
}
