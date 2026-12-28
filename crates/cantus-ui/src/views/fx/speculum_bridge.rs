//! Speculum as **a meter bridge** (round 51, second batch; ADR 0190's way; the approved
//! board `docs/round51/faces2/speculum-A.png`, «Meter bridge»): a bench instrument in
//! grey-green enamel. The views are the bench's pill push-buttons, one lit. Under them two
//! backlit LCDs, each in its moulded bezel: the hero — the spectrum (the average filled, the
//! held peak red) over the spectrogram on the same frequency axis, its time in the gutter —
//! and at the right the bridge: integrated loudness as the big number, a LUFS column with the
//! target's red mark, momentary, short-term, true peak and range, the vectorscope beside
//! peak and RMS per channel and the correlation. The other views put the spectrum, the
//! spectrogram, the oscilloscope, the vectorscope or the last 30 s of loudness on the hero's
//! glass; the bridge stays. One settings row in one rhythm at the foot (44-point rings,
//! Target the 54-point hero, its arc from the minimum: a level, not a trim).
//!
//! The enamel, the bezels and the knobs are the unit's in every theme (`skin::boards`'s
//! three rooms); the glass stays dark, and in Night it glows inside its edge with the
//! kit's glow rings. Everything on the glass is measured (`speculum_glass.rs`): it stops
//! when the frames stop, and the face then asks for no frame (ADR 0106).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::glass::{self, caps, cond, mono, Gram, Readings, BRIDGE, HERO};
use super::smooth::Smooth;
use super::{View, CHAN_KEYS, FFT_KEYS, VIEW_KEYS};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{SpeculumInk, SpeculumPal, SPECULUM_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::speculum::{SpeculumSettings, Sync};
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense};

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The six view keys.
    pub views: [Rect; 6],
    /// FFT 2k … 16k.
    pub fft: [Rect; 4],
    pub avg: Rect,
    pub slope: Rect,
    pub chan: [Rect; 5],
    pub floor: [Rect; 3],
    pub hold: Rect,
    pub target: Rect,
    /// The scope's: Free, Trigger, Beat; its lengths; its window.
    pub sync: [Rect; 3],
    pub beats: [Rect; 6],
    pub window: Rect,
    /// The loudness view's key: the integrated loudness from the start again.
    pub reset: Rect,
    /// The two glasses.
    pub hero: Rect,
    pub bridge: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            views: [n; 6],
            fft: [n; 4],
            avg: n,
            slope: n,
            chan: [n; 5],
            floor: [n; 3],
            hold: n,
            target: n,
            sync: [n; 3],
            beats: [n; 6],
            window: n,
            reset: n,
            hero: n,
            bridge: n,
        }
    }
}

/// How long the glass may wait for the next frames before the face rests (a large buffer's
/// blocks come a few frames apart).
const STALE_S: f64 = 0.25;
/// How long the glass keeps moving on silence (a stopped strip may still send it): the
/// averages, the momentary loudness and most of the held peak's fall.
const TAIL_S: f32 = 3.0;

/// What the meter bridge remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The spectrogram's picture.
    pub gram: Gram,
    /// The spectrum smoothed by fractions of an octave (worked out on new analyses).
    pub smooth: Smooth,
    /// What the bridge read last frame (tests compare its words with these).
    pub shown: Readings,
    /// Frames measured last frame, and when that last changed: the glass moves while
    /// frames come; when they stop it holds and the face rests.
    frames: u64,
    moved_at: Option<f64>,
    /// Words with numbers are written here (no allocation once grown).
    buf: String,
}

impl Face {
    /// New frames were measured lately: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Note how many frames the measurements have at `now` (seconds), the last loud one at
    /// `loud` and `tail` frames of silence after it still worth drawing.
    pub fn heard(&mut self, frames: u64, loud: u64, tail: u64, now: f64) {
        if frames != self.frames {
            self.frames = frames;
            if frames.saturating_sub(loud) <= tail {
                self.moved_at = Some(now);
            }
        }
        if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }
}

/// Everything the meter bridge draws and reaches, in `body`: the floating editor's body or
/// a docked tab's area (the board placed whole, centred).
pub fn body_ui(
    host: &mut dyn FxHost,
    face: &mut Face,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    set: &SpeculumSettings,
) {
    let m = Map::window(body);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed: the style a unit's frame hands its body may be
    // a display's (its own ground and polarity), which would mix Night only part of the way.
    let p = SpeculumPal::pick(&SPECULUM_ROOMS, &crate::kit::tokens::current());
    let which = cantus_engine::fx::speculum::view_of(host.spec());
    let tail = (TAIL_S * view.analysis.sample_rate()) as u64;
    face.heard(
        view.analysis.frames(),
        view.heard,
        tail,
        ui.input(|i| i.time),
    );
    face.shown = glass::readings(view);
    let tex = if which == 0 || which == 2 {
        face.gram.update(ui.ctx(), view, set, &p)
    } else {
        None
    };
    if which <= 1 {
        face.smooth.update(view, set);
    }
    let hero = m.r(HERO.0, HERO.1, HERO.2, HERO.3);
    let bridge = m.r(BRIDGE.0, BRIDGE.1, BRIDGE.2, BRIDGE.3);
    face.hits.hero = hero;
    face.hits.bridge = bridge;
    let buf = &mut face.buf;
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck));
        enamel(b, &m, &p, (14.0, 78.0, 972.0, 438.0));
        for (x, y) in [(21.0, 86.0), (979.0, 86.0), (21.0, 508.0), (979.0, 508.0)] {
            part::screw(b, m.p(x, y), 3.4 * m.k, p.screw, p.white, p.black);
        }
        printed(b, &s, &m, &p, (34.0, 97.0, 662.0), TITLES[which]);
        printed(b, &s, &m, &p, (718.0, 97.0, 250.0), "face.speculum.bridge");
        glass::bezel(b, &m, &p, HERO);
        glass::bezel(b, &m, &p, BRIDGE);
        enamel(b, &m, &p, (14.0, 522.0, 972.0, 88.0));
    });
    let readings = face.shown;
    with_brush(&ui.painter_at(hero), |b| {
        hero_glass(
            b,
            &s,
            &m,
            &p,
            (view, &face.smooth),
            set,
            which,
            tex,
            &readings,
            buf,
        );
        glass::glow(b, &m, &p, HERO);
    });
    with_brush(&ui.painter_at(bridge), |b| {
        glass::bridge(b, &s, &m, &p, view, &readings, set.target_lufs, buf);
        glass::glow(b, &m, &p, BRIDGE);
    });
    for (r, tip) in [
        (hero, PANE_TIPS[which]),
        (bridge, "face.speculum.bridge_tip"),
    ] {
        if ui.rect_contains_pointer(r) {
            let name = if r == hero {
                frame::tr(TITLES[which])
            } else {
                frame::tr("face.speculum.bridge")
            };
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
    }
    let hits = &mut face.hits;
    views(host, ui, &s, &m, &p, which, hits);
    strip(host, view, ui, &s, &m, &p, which, set, hits, buf);
}

/// The hero glass's printed name, by view.
const TITLES: [&str; 6] = [
    "face.speculum.title",
    "speculum.card.spectrum",
    "speculum.card.spectrogram",
    "speculum.card.scope",
    "speculum.card.vector",
    "speculum.m.history",
];

/// What each view's glass shows, said on hover.
const PANE_TIPS: [&str; 6] = [
    "face.speculum.overview_tip",
    "face.speculum.spectrum_tip",
    "face.speculum.spectrogram_tip",
    "face.speculum.scope_tip",
    "face.speculum.vector_tip",
    "face.speculum.history_tip",
];

/// The matte enamel: a soft shadow under it, its fine speckle, the light down it, its edge
/// and a lit line along its top.
fn enamel(b: &mut Brush, m: &Map, p: &SpeculumInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect_soft(
        r.translate(vec2(0.0, 2.0 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
        2.0 * k,
    );
    b.rrect(r, 6.0 * k, Fill::Solid(p.enamel1));
    // The board's fine speckle (`grain`: 500 flecks in 80 × 80, r ≤ 0.7, opacity 0.15 to
    // 4 × the room's speck, six in ten white): the kit's speck, its relief measured
    // against the board's.
    let fleck = (0.15 + 4.0 * p.speck) / 1.3 * 0.6;
    textures::lay_rounded(b, r, 6.0 * k, Tile::Speck, p.white, fleck);
    b.rrect(
        r,
        6.0 * k,
        Fill::V(with_alpha(p.white, 0.05), with_alpha(p.black, 0.08)),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 0.8).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.6 } else { 0.12 }),
    );
}

/// A silk-screened section name on the enamel and a rule running on from where its words
/// end to `x + w`.
fn printed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    (x, y, w): (f32, f32, f32),
    key: &'static str,
) {
    let r = caps(11.5, p.label, Weight::SemiBold, 0.14).put(
        b,
        s,
        m,
        (x, y),
        w - 30.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    let from = r.right() + 8.0 * m.k;
    let to = m.p(x + w, 0.0).x;
    if to > from {
        b.hline(from, to, m.p(0.0, y - 3.5).y, m.k, with_alpha(p.rule, 0.7));
    }
}

/// The hero glass for view `which`: its summary line and legend, then the view's picture.
#[allow(clippy::too_many_arguments)]
fn hero_glass(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    (view, sm): (&mut View, &Smooth),
    set: &SpeculumSettings,
    which: usize,
    tex: Option<egui::TextureId>,
    r: &Readings,
    buf: &mut String,
) {
    let right = if which <= 1 {
        glass::legend(b, s, m, p, set)
    } else {
        HERO.0 + HERO.2 - 12.0
    };
    summary(buf, view, set, which);
    glass::summary(b, s, m, p, right, buf);
    match which {
        0 => {
            glass::spectrum_grid(b, s, m, p, set.floor_db, glass::SPEC_FOOT, glass::FOOT, buf);
            glass::spectrum(b, m, p, (view, sm), set, glass::SPEC_FOOT);
            glass::spectrogram(b, s, m, p, view, tex, (glass::SG_TOP, glass::FOOT), buf);
            glass::hz_axis(b, s, m, p);
        }
        1 => {
            glass::spectrum_grid(b, s, m, p, set.floor_db, glass::FOOT, glass::FOOT, buf);
            glass::spectrum(b, m, p, (view, sm), set, glass::FOOT);
            glass::hz_axis(b, s, m, p);
        }
        2 => {
            glass::spectrogram(b, s, m, p, view, tex, (glass::TOP, glass::FOOT), buf);
            glass::hz_axis(b, s, m, p);
        }
        3 => glass::scope(b, m, p, view),
        4 => glass::vector_view(b, s, m, p, view, r, buf),
        _ => glass::history(b, s, m, p, view, set.target_lufs, buf),
    }
    glass::nothing(b, s, m, p, view);
}

/// A lit key's ground, top and foot: the accent lifted a little toward white on the dark
/// rooms; on Paper the accent a step darker and flat, so its white words hold 4.5:1.
fn lit(p: &SpeculumInk) -> (Color32, Color32) {
    if p.light {
        let c = mix(p.acc, p.black, 0.08);
        (c, c)
    } else {
        (mix(p.acc, p.white, 0.14), p.acc)
    }
}

/// A word from the locale in capitals, onto `buf`.
fn upper(buf: &mut String, key: &'static str) {
    for c in frame::tr(key).chars() {
        buf.extend(c.to_uppercase());
    }
}

/// The hero's summary line for view `which`, from the settings: «MID · FFT 8k · AVERAGE
/// 250 ms · SLOPE 4.5 dB/OCT · FLOOR −72 dB».
fn summary(buf: &mut String, view: &View, set: &SpeculumSettings, which: usize) {
    use std::fmt::Write as _;
    buf.clear();
    let sep = " \u{b7} ";
    match which {
        0..=2 => {
            let chan = super::chan_index(set.channel);
            upper(buf, CHAN_KEYS[chan]);
            buf.push_str(sep);
            buf.push_str("FFT ");
            buf.push_str(frame::tr(FFT_KEYS[super::fft_index(set.fft_size)]));
            if which != 2 {
                buf.push_str(sep);
                buf.push_str(frame::tr("face.speculum.sum_avg"));
                buf.push(' ');
                modfx::ms_pill(set.avg_ms, buf);
            }
            buf.push_str(sep);
            buf.push_str(frame::tr("face.speculum.sum_slope"));
            buf.push(' ');
            let _ = write!(buf, "{:.1} dB", set.slope_db);
            buf.push_str(frame::tr("face.speculum.sum_oct"));
            buf.push_str(sep);
            buf.push_str(frame::tr("face.speculum.sum_floor"));
            buf.push(' ');
            glass::minus(buf, set.floor_db, 0);
            buf.push_str(" dB");
        }
        3 => match set.sync {
            Sync::Beat if !view.analysis.on_beat() => {
                buf.push_str(frame::tr("speculum.waiting"));
            }
            Sync::Beat => {
                upper(buf, "speculum.scope.beat");
                buf.push_str(sep);
                buf.push_str(frame::tr(
                    super::BEATS_KEYS[super::beats_index(set.scope_beats)],
                ));
            }
            Sync::Free | Sync::Trigger => {
                upper(
                    buf,
                    if set.sync == Sync::Free {
                        "speculum.scope.free"
                    } else {
                        "speculum.scope.trigger"
                    },
                );
                buf.push_str(sep);
                modfx::ms_pill(set.scope_ms, buf);
            }
        },
        4 => buf.push_str(frame::tr("face.speculum.vector_sum")),
        _ => {
            buf.push_str(frame::tr("face.speculum.history_sum"));
            buf.push(' ');
            glass::minus(buf, set.target_lufs, 0);
            buf.push_str(" LUFS");
        }
    }
}

/// The bench's pill push-button at `(x, y, w, h)` (board): lit lime when chosen, a plain
/// moulded key otherwise; `size` its word's.
#[allow(clippy::too_many_arguments)]
fn push(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    st: State,
    word: Src<'_>,
    size: f32,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let rad = h * 0.5 * k;
    b.rrect_soft(
        m.r(x, y + 1.5, w, h),
        rad,
        Fill::Solid(with_alpha(p.black, p.shade * 0.6)),
        1.5 * k,
    );
    let fade = if st.disabled { 0.45 } else { 1.0 };
    let words = if st.lit {
        let (top, foot) = lit(p);
        b.rrect(r, rad, Fill::V(top, foot));
        b.rrect_stroke(r, rad, 0.8 * k, mix(p.acc, p.black, 0.45));
        cond(size, with_alpha(p.on_ink, fade), Weight::SemiBold)
    } else {
        let g = mix(p.seg_ground, p.seg_mix, p.seg_mix_a);
        let lift = if st.hovered && !st.disabled {
            0.06
        } else {
            0.0
        };
        b.rrect(
            r,
            rad,
            Fill::V(mix(g, p.white, 0.05 + lift), mix(g, p.black, 0.05)),
        );
        b.rrect_stroke(r, rad, 0.8 * k, p.well_edge);
        b.hline(
            m.p(x + h * 0.5, 0.0).x,
            m.p(x + w - h * 0.5, 0.0).x,
            m.p(0.0, y + 1.0).y,
            0.8 * k,
            with_alpha(p.white, if p.light { 0.5 } else { 0.07 }),
        );
        cond(size, with_alpha(p.label, fade), Weight::Medium)
    };
    let mut words = words;
    words.spacing = size * 0.03;
    words.put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + size * 0.36),
        w - 8.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, rad, s);
    }
}

/// The six views as pill push-buttons along the top; the chosen one lit.
fn views(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    which: usize,
    hits: &mut Hits,
) {
    let gap = 10.0;
    let pw = (972.0 - gap * 5.0) / 6.0;
    let name = frame::tr("fx.speculum.view");
    let bx = |i: usize| (14.0 + i as f32 * (pw + gap), 46.0, pw, 25.0);
    // Every key's state first, then the six painted in one brush (one mesh, not six).
    let mut sts = [State::default(); 6];
    for (i, key) in VIEW_KEYS.into_iter().enumerate() {
        let (x, y, w, h) = bx(i);
        let r = m.r(x, y, w, h);
        hits.views[i] = r;
        let on = i == which;
        let resp = ui.interact(r, ui.id().with(("speculum-view", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        sts[i] = State::of(&resp, false).lit(on);
        let learnt = controls::stepped_offer(ui, s, host, "view", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("view", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                word,
                frame::tr("face.speculum.view_tip"),
                Caps::NONE,
            );
        }
    }
    with_brush(ui.painter(), |b| {
        for (i, key) in VIEW_KEYS.into_iter().enumerate() {
            push(b, s, m, p, bx(i), sts[i], Src::Key(key), 11.5);
        }
    });
}

/// A row of segments for the stepped parameter `key` at `(x, y, w, h)` (board), as the
/// board draws them: a sunk trough, the chosen segment lit in the accent; a click sets
/// `values[i]` (one undo step), the right button learns it. Their rects go to `out`.
#[allow(clippy::too_many_arguments)]
fn segs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    key: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    words: &[Src<'_>],
    values: &[f32],
    chosen: Option<usize>,
    tip: &'static str,
    out: &mut [Rect],
) {
    let k = m.k;
    let n = words.len().min(values.len()).min(out.len());
    if n == 0 {
        return;
    }
    let cw = w / n as f32;
    let dim = !ui.is_enabled();
    let fade = if dim { 0.45 } else { 1.0 };
    let name = host
        .spec()
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    // Every segment's state first, then the row painted in one brush.
    let mut sts = [State::default(); 8];
    let n = n.min(sts.len());
    for i in 0..n {
        let r = m.r(x + i as f32 * cw, y, cw, h);
        out[i] = r;
        let on = chosen == Some(i);
        let resp = ui.interact(r, ui.id().with(("speculum-seg", key, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name)
        });
        sts[i] = State::of(&resp, on);
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, values[i], None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
    }
    with_brush(ui.painter(), |b| {
        let all = m.r(x, y, w, h);
        b.rrect(
            all,
            4.0 * k,
            Fill::Solid(mix(p.seg_ground, p.seg_mix, p.seg_mix_a)),
        );
        b.rrect_stroke(all, 4.0 * k, 0.8 * k, p.well_edge);
        for i in 1..n {
            if chosen == Some(i) || chosen == Some(i - 1) {
                continue;
            }
            b.vline(
                m.p(x + i as f32 * cw, 0.0).x,
                m.p(0.0, y + 5.0).y,
                m.p(0.0, y + h - 5.0).y,
                0.6 * k,
                with_alpha(p.sep, if p.light { 0.35 } else { 0.08 }),
            );
        }
        for (i, st) in sts.iter().enumerate().take(n) {
            let sx = x + i as f32 * cw;
            let on = chosen == Some(i);
            let inner = m.r(sx + 2.0, y + 2.0, cw - 4.0, h - 4.0);
            if on {
                let (top, foot) = lit(p);
                b.rrect(
                    inner,
                    3.0 * k,
                    Fill::V(with_alpha(top, fade), with_alpha(foot, fade)),
                );
            } else if st.hovered && !dim {
                b.rrect(inner, 3.0 * k, Fill::Solid(with_alpha(p.label, 0.08)));
            }
            let (ink, weight) = if on {
                (p.on_ink, Weight::SemiBold)
            } else {
                (p.label, Weight::Medium)
            };
            cond(11.0, with_alpha(ink, fade), weight).put(
                b,
                s,
                m,
                (sx + cw * 0.5, y + h * 0.5 + 11.0 * 0.36),
                cw - 4.0,
                Align2::CENTER_CENTER,
                words[i],
            );
            if st.focused {
                crate::kit::focus_ring(b, out[i], 3.0 * k, s);
            }
        }
    });
}

/// Peak hold as the skin's pill switch: a lit slot with its dot, its word beside.
fn hold(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    hits: &mut Hits,
) {
    let (x, y, w, h) = (748.0, 564.0, 60.0, 24.0);
    let k = m.k;
    let r = m.r(x, y, w, h);
    hits.hold = r;
    let on = host.spec().get("hold") >= 0.5;
    let name = frame::tr("fx.speculum.hold");
    let resp = ui.interact(r, ui.id().with("speculum-hold"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = State::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        let ground = if p.light {
            p.paper_well
        } else {
            mix(p.seg_ground, p.black, 0.3)
        };
        let ground = if st.hovered {
            mix(ground, p.white, 0.06)
        } else {
            ground
        };
        b.rrect(r, h * 0.5 * k, Fill::Solid(ground));
        b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.well_edge);
        b.rrect(
            m.r(x + 3.0, y + 3.0, 26.0, h - 6.0),
            (h - 6.0) * 0.5 * k,
            Fill::Solid(if on { p.acc } else { p.track }),
        );
        b.circle(
            m.p(x + if on { 22.0 } else { 10.0 }, y + h * 0.5),
            (h - 10.0) * 0.5 * k,
            Fill::Solid(if on { p.white } else { p.pill_off }),
        );
        caps(11.0, p.label, Weight::SemiBold, 0.06).put(
            b,
            s,
            m,
            (x + 37.0, y + h * 0.5 + 4.0),
            w - 38.0,
            Align2::LEFT_CENTER,
            Src::Key(if on {
                "speculum.hold.1"
            } else {
                "speculum.hold.0"
            }),
        );
        if st.focused {
            crate::kit::focus_ring(b, r, h * 0.5 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "hold", name, &resp);
    if resp.clicked() && !learnt {
        host.set("hold", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.speculum.hold_tip"),
            Caps::NONE,
        );
    }
}

/// A knob's cell on the board: its rect, its ring's centre and radius, its well, its
/// unit's width at 11 points (the number ends before it).
#[derive(Copy, Clone, Debug)]
struct Knob {
    rect: (f32, f32, f32, f32),
    c: (f32, f32),
    r: f32,
    well: (f32, f32, f32, f32),
    unit_w: f32,
}

const AVG: usize = 0;
const SLOPE: usize = 1;
const TARGET: usize = 2;
const WINDOW: usize = 3;

/// The knobs where the board draws them (`option_a`'s `scell`s): rings of 44 points, the
/// value's well beside each on the control line (576); Target the 54-point hero.
const KNOBS: [Knob; 4] = [
    Knob {
        rect: (156.0, 550.0, 110.0, 52.0),
        c: (180.0, 576.0),
        r: 22.0,
        well: (210.0, 565.0, 54.0, 22.0),
        unit_w: 13.0,
    },
    Knob {
        rect: (276.0, 550.0, 106.0, 52.0),
        c: (300.0, 576.0),
        r: 22.0,
        well: (330.0, 565.0, 50.0, 22.0),
        unit_w: 13.0,
    },
    Knob {
        rect: (844.0, 545.0, 130.0, 62.0),
        c: (873.0, 576.0),
        r: 27.0,
        well: (908.0, 565.0, 64.0, 22.0),
        unit_w: 25.0,
    },
    Knob {
        rect: (578.0, 550.0, 110.0, 52.0),
        c: (602.0, 576.0),
        r: 22.0,
        well: (632.0, 565.0, 54.0, 22.0),
        unit_w: 13.0,
    },
];

/// A point of knob `g` in its cell's rect on screen.
fn rel(g: &Knob, rect: Rect, x: f32, y: f32) -> Pos2 {
    let kk = rect.width() / g.rect.2;
    rect.min + vec2(x - g.rect.0, y - g.rect.1) * kk
}

fn well_at_dyn(i: usize, rect: Rect) -> Rect {
    let g = &KNOBS[i];
    let kk = rect.width() / g.rect.2;
    Rect::from_min_size(
        rel(g, rect, g.well.0, g.well.1),
        vec2(g.well.2, g.well.3) * kk,
    )
}

/// Knob `I`'s well on screen: where its value is typed.
fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_at_dyn(I, rect)
}

/// The value ring (`KnobShape::Arc` as this skin wears it): the track round the whole
/// travel, the value's arc from `from`, a disc a step lighter than the enamel (on the dark
/// rooms) with its satin rim, a white dot toward the value.
#[allow(clippy::too_many_arguments)]
fn ring(b: &mut Brush, c: Pos2, r: f32, v: f32, from: f32, p: &SpeculumInk, kk: f32, dim: bool) {
    let sw = 3.4 * kk;
    b.arc(c, r, part::ang(0.0), part::ang(1.0), sw, p.track, true);
    if (v - from).abs() > 1e-3 {
        let col = if dim { mix(p.acc, p.track, 0.6) } else { p.acc };
        b.arc(
            c,
            r,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            sw,
            col,
            true,
        );
    }
    let body = if p.light {
        p.body
    } else {
        mix(p.body, p.white, 0.12)
    };
    let br = r - sw - 2.5 * kk;
    part::round_shadow(b, c, br, 1.5 * kk, p.black, 0.5);
    b.circle(
        c,
        br,
        Fill::V(mix(body, p.white, 0.08), mix(body, p.black, 0.25)),
    );
    if p.rim_a > 0.0 {
        b.circle_stroke(c, br - 0.7 * kk, 1.4 * kk, with_alpha(p.rim, p.rim_a));
    }
    let dot = part::at(c, r - sw - 6.0 * kk, part::ang(v));
    b.circle(
        dot,
        1.9 * kk,
        Fill::Solid(if dim { p.pill_off } else { p.white }),
    );
}

/// A knob's cell as the board draws it: the ring, the readout in its well beside it.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &SpeculumInk,
    m: &Map,
    i: usize,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let g = &KNOBS[i];
    let kk = rect.width() / g.rect.2;
    let c = rel(g, rect, g.c.0, g.c.1);
    let dim = st.disabled;
    ring(b, c, g.r * kk, kl.value, 0.0, p, kk, dim);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (g.r + 3.6) * kk, kk, with_alpha(p.acc, 0.6));
    }
    let well = well_at_dyn(i, rect);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.0,
        unit_size: 11.0,
    };
    let split = rel(g, rect, g.well.0 + g.well.2 - g.unit_w - 9.0, 0.0).x;
    bd::readout(b, s, m, well, split, l.value, &ink);
    bd::marks(b, c, (g.r + 2.0) * kk, s, st, l);
}

/// One knob: its cell over the board's rect, painted by [`knob_face`].
#[allow(clippy::too_many_arguments)]
fn one_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    i: usize,
    key: &'static str,
    pill: controls::Pill<'_>,
    value: fn(Rect, &Style) -> Rect,
) -> Rect {
    let (x, y, w, h) = KNOBS[i].rect;
    let r = m.r(x, y, w, h);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_face(b, rect, s, st, l, p, m, i);
    };
    bd::knob(ui, s, host, key, pill, r, value, &paint);
    r
}

/// The target as its well prints it: `−14 LUFS`, a true minus.
fn target_pill(v: f32, b: &mut String) {
    glass::minus(b, v, 0);
    b.push_str(" LUFS");
}

/// The slope: `4.5 dB`.
fn slope_pill(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(b, "{v:.1} dB");
}

/// A settings head on the strip's label line (y 541).
#[allow(clippy::too_many_arguments)]
fn head(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    x: f32,
    w: f32,
    src: Src<'_>,
    dim: bool,
) {
    let ink = if dim { p.dim } else { p.label };
    caps(11.0, ink, Weight::SemiBold, 0.08).put(b, s, m, (x, 541.0), w, Align2::LEFT_CENTER, src);
}

/// The floors as the segments print them (a true minus).
const FLOOR_WORDS: [&str; 3] = ["\u{2212}72 dB", "\u{2212}96 dB", "\u{2212}120 dB"];

/// The settings strip: one row, one rhythm — every head on the label line, every control
/// on the control line — the view's own settings at the left, Target the hero at the right
/// (the loudness the bridge marks in red, in every view).
#[allow(clippy::too_many_arguments)]
fn strip(
    host: &mut dyn FxHost,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    which: usize,
    set: &SpeculumSettings,
    hits: &mut Hits,
    buf: &mut String,
) {
    let idx = |key: &str| host_index(&*host, key);
    match which {
        0..=2 => {
            let fft = idx("fft");
            let chan = idx("chan");
            let floor = idx("floor");
            with_brush(ui.painter(), |b| {
                for (x, w, key) in [
                    (28.0, 116.0, "speculum.k.fft"),
                    (158.0, 110.0, "speculum.k.avg"),
                    (278.0, 106.0, "speculum.k.slope"),
                    (394.0, 176.0, "speculum.k.chan"),
                    (584.0, 150.0, "speculum.k.floor"),
                    (748.0, 90.0, "fx.speculum.hold"),
                ] {
                    head(b, s, m, p, x, w, Src::Key(key), false);
                }
            });
            segs(
                host,
                ui,
                s,
                m,
                p,
                "fft",
                (28.0, 564.0, 116.0, 24.0),
                &[
                    Src::Key(FFT_KEYS[1]),
                    Src::Key(FFT_KEYS[2]),
                    Src::Key(FFT_KEYS[3]),
                    Src::Key(FFT_KEYS[4]),
                ],
                &[1.0, 2.0, 3.0, 4.0],
                fft.checked_sub(1),
                "face.speculum.fft_tip",
                &mut hits.fft,
            );
            hits.avg = one_knob(
                host,
                ui,
                s,
                m,
                p,
                AVG,
                "avg",
                &modfx::ms_pill,
                well_at::<AVG>,
            );
            hits.slope = one_knob(
                host,
                ui,
                s,
                m,
                p,
                SLOPE,
                "slope",
                &slope_pill,
                well_at::<SLOPE>,
            );
            segs(
                host,
                ui,
                s,
                m,
                p,
                "chan",
                (394.0, 564.0, 176.0, 24.0),
                &CHAN_KEYS.map(Src::Key),
                &[0.0, 1.0, 2.0, 3.0, 4.0],
                Some(chan),
                "face.speculum.chan_tip",
                &mut hits.chan,
            );
            segs(
                host,
                ui,
                s,
                m,
                p,
                "floor",
                (584.0, 564.0, 150.0, 24.0),
                &FLOOR_WORDS.map(Src::Str),
                &[0.0, 1.0, 2.0],
                Some(floor),
                "face.speculum.floor_tip",
                &mut hits.floor,
            );
            hold(host, ui, s, m, p, hits);
        }
        3 => scope_strip(host, ui, s, m, p, set, hits),
        4 => {
            with_brush(ui.painter(), |b| {
                head(
                    b,
                    s,
                    m,
                    p,
                    28.0,
                    780.0,
                    Src::Key("face.speculum.vector_head"),
                    false,
                );
                Words::new(11.5, p.label).put(
                    b,
                    s,
                    m,
                    (28.0, 580.0),
                    790.0,
                    Align2::LEFT_CENTER,
                    Src::Key("face.speculum.vector_note"),
                );
            });
        }
        _ => loudness_strip(host, view, ui, s, m, p, hits, buf),
    }
    with_brush(ui.painter(), |b| {
        head(
            b,
            s,
            m,
            p,
            846.0,
            130.0,
            Src::Key("speculum.k.target"),
            false,
        );
    });
    hits.target = one_knob(
        host,
        ui,
        s,
        m,
        p,
        TARGET,
        "target",
        &target_pill,
        well_at::<TARGET>,
    );
}

/// A stepped parameter's index as set.
fn host_index(host: &dyn FxHost, key: &str) -> usize {
    host.spec().get(key).round().max(0.0) as usize
}

/// The scope's settings: how the window is cut (Free, Trigger, Beat), its length in beats
/// (on the beat) or its window in milliseconds (free or triggered) — the other greyed,
/// saying why.
fn scope_strip(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    set: &SpeculumSettings,
    hits: &mut Hits,
) {
    let beat = set.sync == Sync::Beat;
    with_brush(ui.painter(), |b| {
        head(b, s, m, p, 28.0, 180.0, Src::Key("speculum.k.sync"), false);
        head(
            b,
            s,
            m,
            p,
            222.0,
            340.0,
            Src::Key("speculum.k.length"),
            !beat,
        );
        head(
            b,
            s,
            m,
            p,
            578.0,
            110.0,
            Src::Key("speculum.k.window"),
            beat,
        );
    });
    let sync = host_index(&*host, "sync");
    segs(
        host,
        ui,
        s,
        m,
        p,
        "sync",
        (28.0, 564.0, 180.0, 24.0),
        &super::SYNC_KEYS.map(Src::Key),
        &[0.0, 1.0, 2.0],
        Some(sync),
        "face.speculum.sync_tip",
        &mut hits.sync,
    );
    let beats = host_index(&*host, "beats");
    modfx::region_why(
        ui,
        m.r(222.0, 560.0, 340.0, 32.0),
        beat,
        "fx.speculum.beats",
        "face.speculum.beats_why",
        |ui| {
            segs(
                host,
                ui,
                s,
                m,
                p,
                "beats",
                (222.0, 564.0, 340.0, 24.0),
                &super::BEATS_KEYS.map(Src::Key),
                &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
                Some(beats),
                "face.speculum.beats_tip",
                &mut hits.beats,
            );
        },
    );
    let (x, y, w, h) = KNOBS[WINDOW].rect;
    hits.window = modfx::region_why(
        ui,
        m.r(x, y, w, h),
        !beat,
        "fx.speculum.ms",
        "face.speculum.window_why",
        |ui| {
            one_knob(
                host,
                ui,
                s,
                m,
                p,
                WINDOW,
                "ms",
                &modfx::ms_pill,
                well_at::<WINDOW>,
            )
        },
    );
}

/// The loudness view's settings: the integrated loudness started over (a push-button), how
/// long it has measured, the gaps the stream lost, and the standard it follows.
#[allow(clippy::too_many_arguments)]
fn loudness_strip(
    host: &mut dyn FxHost,
    view: &mut View,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    hits: &mut Hits,
    buf: &mut String,
) {
    let _ = host;
    let k = m.k;
    let bx = (28.0, 564.0, 120.0, 24.0);
    let r = m.r(bx.0, bx.1, bx.2, bx.3);
    hits.reset = r;
    let resp = ui.interact(r, ui.id().with("speculum-reset"), Sense::click());
    let word = frame::tr("speculum.reset");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, word));
    let st = State::of(&resp, false);
    let secs = view.analysis.loudness().seconds;
    let lost_ms = view.lost as f64 * 1000.0 / f64::from(view.analysis.sample_rate().max(1.0));
    with_brush(ui.painter(), |b| {
        head(
            b,
            s,
            m,
            p,
            28.0,
            140.0,
            Src::Key("speculum.m.integrated"),
            false,
        );
        push(b, s, m, p, bx, st, Src::Key("speculum.reset"), 11.5);
        head(b, s, m, p, 176.0, 100.0, Src::Key("speculum.m.time"), false);
        let well = m.r(176.0, 565.0, 80.0, 22.0);
        part::well(b, well, 3.0 * k, p.well, p.well_edge, p.white, k);
        buf.clear();
        let t = secs.max(0.0) as u64;
        use std::fmt::Write as _;
        let _ = write!(buf, "{}:{:02}", t / 60, t % 60);
        mono(12.0, p.ink).put_in(b, s, m.tk, well, egui::Align::Center, Src::Str(buf));
        if view.lost > 0 {
            head(b, s, m, p, 272.0, 100.0, Src::Key("speculum.m.gaps"), false);
            let well = m.r(272.0, 565.0, 80.0, 22.0);
            part::well(b, well, 3.0 * k, p.well, p.well_edge, p.white, k);
            buf.clear();
            let _ = write!(buf, "{lost_ms:.0} ms");
            mono(12.0, p.acc2).put_in(b, s, m.tk, well, egui::Align::Center, Src::Str(buf));
        }
        head(
            b,
            s,
            m,
            p,
            380.0,
            440.0,
            Src::Key("face.speculum.standard_head"),
            false,
        );
        Words::new(11.5, p.label).put(
            b,
            s,
            m,
            (380.0, 580.0),
            452.0,
            Align2::LEFT_CENTER,
            Src::Key("face.speculum.standard"),
        );
    });
    if resp.clicked() {
        view.analysis.reset_loudness();
        view.lost = 0;
        view.history.clear();
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), word, frame::tr("speculum.reset_tip"), Caps::NONE);
    }
}
