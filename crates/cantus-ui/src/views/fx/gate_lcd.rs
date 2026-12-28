//! The door's glass (round 51, `gate_door.rs`): one liquid-crystal panel with three views on
//! its tabs — **Level**, the history on one clock (the gain the door gives hanging from the
//! top; the key's level with the open line, the close line and the hysteresis between them,
//! or, played by notes, the notes and their velocities; the door's phase at the foot),
//! **Transfer** (what comes out for what goes in: the shut and open curves, the jumps at the
//! two lines, the key now a dot) and **Key filter** (the band the detector hears over the
//! spectrum of what comes in). Its keys say what the history drives: Learn, Hits, To MIDI
//! clip. Every line, point and handle is dragged; each drag is one step of undo.

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::door::{self, caps, mono, mono_semi, sans, text_w, Signed, View};
use super::{Grab, Phase, HISTORY};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::PortaInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::porta::{self, telemetry, GateSettings, Mode};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// The glass on the board (x, y, w, h).
pub const GLASS: (f32, f32, f32, f32) = (24.0, 54.0, 880.0, 262.0);
/// The lanes' left and right edges (the gutter's words beyond the right).
pub const GX0: f32 = 82.0;
pub const GX1: f32 = 776.0;
/// How many silent columns the history keeps drawing after the sound stops (0.25 s);
/// past them it holds (ADR 0106).
const QUIET_COLS: usize = 50;
/// The level lane's floor, dB.
const FLOOR: f32 = -72.0;

/// What the glass remembers between frames, and where it drew what can be dragged.
#[derive(Debug)]
pub struct Glass {
    drag: Option<Grab>,
    /// The range when a relative drag of it began.
    range_from: f32,
    /// The open and close lines' heights on the Level view (screen), and the range's handle.
    pub open_y: f32,
    pub close_y: f32,
    pub range_handle: Rect,
    /// The transfer's open dot, close ring and range square (screen).
    pub dot: Pos2,
    pub ring: Pos2,
    pub square: Pos2,
    /// The key filter's HP and LP handles (screen).
    pub hp: Pos2,
    pub lp: Pos2,
    buf: String,
}

impl Default for Glass {
    fn default() -> Self {
        Glass {
            drag: None,
            range_from: 0.0,
            open_y: 0.0,
            close_y: 0.0,
            range_handle: Rect::NOTHING,
            dot: Pos2::ZERO,
            ring: Pos2::ZERO,
            square: Pos2::ZERO,
            hp: Pos2::ZERO,
            lp: Pos2::ZERO,
            buf: String::new(),
        }
    }
}

impl Glass {
    /// Something on the glass is held.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
}

fn y0() -> f32 {
    GLASS.1
}

fn bottom() -> f32 {
    GLASS.1 + GLASS.3
}

/// The glass's bezel and its liquid crystal: what does not move.
pub(super) fn bezel(b: &mut Brush, m: &Map, p: &PortaInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let outer = m.r(x - 7.0, y - 7.0, w + 14.0, h + 14.0);
    b.rrect(
        outer.translate(vec2(2.0 * k, 3.0 * k)),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, 0.5)),
    );
    b.rrect(outer, 8.0 * k, Fill::V(p.bezel0, p.bezel1));
    b.rrect(
        m.r(x - 1.5, y - 1.5, w + 3.0, h + 3.0),
        5.0 * k,
        Fill::Solid(p.lcd_edge),
    );
    b.rrect(m.r(x, y, w, h), 4.0 * k, Fill::V(p.lcd_hi, p.lcd));
}

/// A tab or a key on the glass at board `(x, y, w)`, 24 tall: outlined, or lit (filled with
/// the glass's ink, its word in the glass's colour), dim while it has nothing to do (it
/// still answers, a right-click above all); returns its response.
#[allow(clippy::too_many_arguments)]
fn glass_key(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (x, w): (f32, f32),
    id: egui::Id,
    word: &str,
    lit: bool,
    enabled: bool,
    tab: bool,
) -> (Rect, egui::Response) {
    let k = m.k;
    let r = m.r(x, y0() + 9.0, w, 24.0);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| {
        if tab {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, lit, word)
        } else {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, word)
        }
    });
    let st = State::of(&resp, false).lit(lit);
    with_brush(ui.painter(), |b| {
        if lit {
            b.rrect(r, 3.0 * k, Fill::Solid(p.link));
        } else {
            if st.hovered && enabled {
                b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.link, 0.08)));
            }
            let edge = if !enabled {
                with_alpha(p.ldim, 0.6)
            } else if tab {
                p.ldim
            } else {
                p.link
            };
            b.rrect_stroke(r, 3.0 * k, if tab { 1.0 } else { 1.2 } * k, edge);
        }
        let ink = if lit {
            p.lcd
        } else if enabled {
            p.link
        } else {
            p.ldim
        };
        sans(12.0, ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + w * 0.5, y0() + 25.5),
            w - 4.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, s);
        }
    });
    (r, resp)
}

/// The glass: its tabs and keys, the view chosen, and their gestures.
#[allow(clippy::too_many_arguments)]
pub(super) fn glass_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    t: &[f32; 64],
    sr: f32,
) {
    let (x, y, w, h) = GLASS;
    st.door.hits.glass = m.r(x, y, w, h);
    st.door.hits.plot = m.r(GX0, y + 96.0, GX1 - GX0, h - 148.0);
    let notes = gs.midi;
    // The tabs.
    let mut tx = x + 12.0;
    let tabs = [
        (View::Level, "gate.card.level"),
        (View::Transfer, "gate.card.transfer"),
        (View::KeyFilter, "gate.card.key_filter"),
    ];
    for (i, (view, key)) in tabs.iter().enumerate() {
        let word = frame::tr(key);
        let words = sans(12.0, p.link, Weight::SemiBold);
        let tw = with_brush(ui.painter(), |b| text_w(b, s, m, &words, Src::Str(word)));
        let pw = tw + 26.0;
        let on = st.door.view == *view;
        let (r, resp) = glass_key(
            ui,
            s,
            m,
            p,
            (tx, pw),
            ui.id().with(("porta-tab", i)),
            word,
            on,
            true,
            true,
        );
        st.door.hits.tabs[i] = r;
        if resp.clicked() {
            st.door.view = *view;
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                word,
                frame::tr(match view {
                    View::Level => "face.porta.level_tip",
                    View::Transfer => "face.porta.transfer_tip",
                    View::KeyFilter => "face.porta.filter_tip",
                }),
                Caps::NONE,
            );
        }
        tx += pw + 6.0;
    }
    // What the history drives, from the right; then the key's level now.
    let right = if notes {
        st.door.hits.learn = Rect::NOTHING;
        st.door.hits.hits_key = Rect::NOTHING;
        st.door.hits.to_clip = Rect::NOTHING;
        x + w - 12.0
    } else {
        keys(host, st, ui, s, m, p)
    };
    let buf = &mut st.door.glass.buf;
    buf.clear();
    if notes {
        let track = host
            .daw()
            .and_then(|(app, strip, effect)| {
                let id = app.project().effect(strip, effect)?.midi_from?;
                Some(app.project().track(id)?.name.clone())
            })
            .filter(|n| !n.is_empty());
        match track {
            Some(n) => door::fill(buf, "face.porta.notes_from", &[&n]),
            None => buf.push_str(frame::tr("face.porta.no_track")),
        }
    } else {
        let level = t[telemetry::LEVEL];
        let v = if level <= -119.0 || t[telemetry::SAMPLE_RATE] <= 0.0 {
            "\u{2212}\u{221e}".to_string()
        } else {
            format!("{}", Signed(level, 1))
        };
        door::fill(buf, "face.porta.key_now", &[&v]);
    }
    with_brush(ui.painter(), |b| {
        mono_semi(12.0, p.link).put(
            b,
            s,
            m,
            (right, y + 25.5),
            360.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        let yy = b.snap_mid(m.p(0.0, y + 41.0).y);
        b.hline(
            m.p(x + 10.0, 0.0).x,
            m.p(x + w - 10.0, 0.0).x,
            yy,
            m.k,
            p.lgrid,
        );
    });
    match st.door.view {
        View::Level => level(host, st, ui, s, m, p, gs, t, notes),
        View::Transfer => transfer(host, st, ui, s, m, p, gs, t),
        View::KeyFilter => key_filter(host, st, ui, s, m, p, gs, sr),
    }
    let _ = bottom();
}

/// Learn, Hits and To MIDI clip, right to left from the glass's right edge (Hits and the
/// clip only where the host makes clips); returns where the key's readout ends.
fn keys(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
) -> f32 {
    let (x, _, w, _) = GLASS;
    let mut kx = x + w - 12.0;
    let words = sans(12.0, p.link, Weight::SemiBold);
    let width = |ui: &egui::Ui, word: &str| {
        with_brush(ui.painter(), |b| text_w(b, s, m, &words, Src::Str(word))) + 24.0
    };
    if host.makes_clips() {
        let n = st.hits.len();
        let word = frame::tr("gate.to_clip");
        let pw = width(ui, word);
        kx -= pw;
        let (r, resp) = glass_key(
            ui,
            s,
            m,
            p,
            (kx, pw),
            ui.id().with("porta-to-clip"),
            word,
            false,
            n > 0,
            false,
        );
        st.door.hits.to_clip = r;
        if resp.clicked() && n > 0 {
            super::hits_to_clip(host, st);
        }
        // Its right-click: the pad the hits play.
        let pid = ui.id().with("porta-pad");
        let open_id = pid.with("open");
        let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        if resp.secondary_clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(open_id, open));
        }
        let (pitch, pads) = door::pad_items(st);
        if open {
            let at = controls::Anchor {
                at: r.left_bottom(),
                field: r,
            };
            let items = door::pad_rows(&pads, pitch);
            if let Some(i) = controls::list(ui, s, pid, at, 170.0, &items) {
                st.hit_pitch = pads.get(i).map(|q| q.0);
            }
        }
        if resp.hovered() {
            let pad = pads
                .iter()
                .find(|q| q.0 == pitch)
                .map_or("", |q| q.1.as_str());
            let buf = &mut st.door.glass.buf;
            door::fill(buf, "face.porta.to_clip_tip", &[&pad]);
            hint::set_text(ui.ctx(), word, buf, Caps::NONE);
        }
        kx -= 6.0;
        if st.hits_label.as_ref().is_none_or(|h| h.0 != n) {
            st.hits_label = Some((n, crate::i18n::tf("gate.hits", &[("n", &n)])));
        }
        let label = st
            .hits_label
            .as_ref()
            .map_or(String::new(), |h| h.1.clone());
        let pw = width(ui, &label) + 10.0;
        kx -= pw;
        let (r, resp) = glass_key(
            ui,
            s,
            m,
            p,
            (kx, pw),
            ui.id().with("porta-hits"),
            &label,
            false,
            true,
            false,
        );
        // Keeping the hits: a lamp in the key, before its word.
        with_brush(ui.painter(), |b| {
            let c = m.p(kx + 8.0, y0() + 21.0);
            if st.capturing {
                b.circle(c, 3.2 * m.k, Fill::Solid(p.l_gain));
            } else {
                b.circle_stroke(c, 3.0 * m.k, m.k, p.ldim);
            }
        });
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, st.capturing, &label)
        });
        st.door.hits.hits_key = r;
        if resp.clicked() {
            st.capturing = !st.capturing;
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), &label, frame::tr("gate.hits_tip"), Caps::NONE);
        }
        kx -= 6.0;
    } else {
        st.door.hits.hits_key = Rect::NOTHING;
        st.door.hits.to_clip = Rect::NOTHING;
    }
    // Learn: gather while lit; the thresholds set when it is clicked again.
    let label = match &st.learning {
        Some(v) => crate::i18n::tf(
            "gate.learning",
            &[(
                "s",
                &format!("{:.1}", v.len() as f32 * porta::COLUMN_MS * 0.001),
            )],
        ),
        None => frame::tr("gate.learn").to_string(),
    };
    let pw = width(ui, &label).max(width(ui, frame::tr("gate.learn")));
    kx -= pw;
    let learning = st.learning.is_some();
    let (r, resp) = glass_key(
        ui,
        s,
        m,
        p,
        (kx, pw),
        ui.id().with("porta-learn"),
        &label,
        learning,
        true,
        false,
    );
    st.door.hits.learn = r;
    if resp.clicked() {
        if learning {
            super::finish_learning(host, st);
        } else {
            st.learning = Some(Vec::new());
        }
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("gate.learn"),
            frame::tr("gate.learn_tip"),
            Caps::NONE,
        );
    }
    kx - 14.0
}

/// A swatch and its word in the gutter, the phase legend's way.
#[allow(clippy::too_many_arguments)]
fn swatch(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    (x, y): (f32, f32),
    color: Color32,
    hatch: bool,
    key: &str,
) {
    let r = m.r(x, y - 9.0, 16.0, 10.0);
    b.rrect(r, m.k, Fill::Solid(color));
    if hatch {
        hatch_in(b, m, p, r);
    }
    sans(11.0, p.link, Weight::Regular).put(
        b,
        s,
        m,
        (x + 22.0, y),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
}

/// The hold's hatching: pale strokes 4 points apart rising to the right, inside `r`.
fn hatch_in(b: &mut Brush, m: &Map, p: &PortaInk, r: Rect) {
    let k = m.k;
    let h = r.height();
    let mut x = r.left();
    while x < r.right() {
        let x1 = (x + h * 0.4).min(r.right());
        let top = r.bottom() - (x1 - x) / 0.4;
        b.segment(pos2(x, r.bottom()), pos2(x1, top), 1.2 * k, p.hatch, false);
        x += 4.0 * k;
    }
}

/// The phase lane's colour (open, hold, release; shut: none).
fn phase_fill(p: &PortaInk, ph: Phase) -> Option<Color32> {
    match ph {
        Phase::Open => Some(p.l_open),
        Phase::Hold => Some(with_alpha(p.l_open, 0.55)),
        Phase::Release => Some(p.l_rel),
        Phase::Closed => None,
    }
}

/// The phase lane at the foot, its legend in the gutter, the clock under it.
#[allow(clippy::too_many_arguments)]
fn phase_and_clock(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    cols: &[(f32, Phase)],
    dx: f32,
) {
    let k = m.k;
    let (pz0, pz1) = (bottom() - 44.0, bottom() - 30.0);
    let mut i = 0;
    while i < cols.len() {
        let ph = cols[i].1;
        let mut j = i;
        while j < cols.len() && cols[j].1 == ph {
            j += 1;
        }
        if let Some(c) = phase_fill(p, ph) {
            let x0 = (cols[i].0 - dx * 0.5).max(GX0);
            let x1 = (cols[j - 1].0 + dx * 0.5).min(GX1);
            let r = Rect::from_min_max(m.p(x0, pz0), m.p(x1, pz1));
            b.rect(r, Fill::Solid(c));
            if ph == Phase::Hold {
                hatch_in(b, m, p, r);
            }
        }
        i = j;
    }
    let yy = b.snap_mid(m.p(0.0, pz1).y);
    b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, yy, k, p.ldim);
    let mut ly = pz0 - 16.0;
    for (c, hatch, key) in [
        (p.l_open, false, "face.porta.ph.open"),
        (with_alpha(p.l_open, 0.55), true, "face.porta.ph.hold"),
        (p.l_rel, false, "face.porta.ph.release"),
    ] {
        swatch(b, s, m, p, (GX1 + 16.0, ly), c, hatch, key);
        ly += 15.0;
    }
    let words = mono(11.0, p.ldim);
    for q in 0..5 {
        let xx = GX0 + (GX1 - GX0) * q as f32 / 4.0;
        b.vline(
            b.snap_mid(m.p(xx, 0.0).x),
            m.p(0.0, pz1).y,
            m.p(0.0, pz1 + 4.0).y,
            k,
            p.ldim,
        );
        let label = [
            "\u{2212}4\u{a0}s",
            "\u{2212}3\u{a0}s",
            "\u{2212}2\u{a0}s",
            "\u{2212}1\u{a0}s",
        ];
        let src = if q == 4 {
            Src::Key("face.porta.now")
        } else {
            Src::Str(label[q])
        };
        words.put(
            b,
            s,
            m,
            (xx, bottom() - 10.0),
            60.0,
            Align2::CENTER_CENTER,
            src,
        );
    }
}

/// A word over its value in the gutter (OPENS −30.0 dB): the word at `y`, the value under.
#[allow(clippy::too_many_arguments)]
fn gutter(b: &mut Brush, s: &Style, m: &Map, p: &PortaInk, y: f32, key: &str, value: &str) {
    caps(11.0, p.ldim, 0.08).put(
        b,
        s,
        m,
        (GX1 + 16.0, y),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    mono_semi(12.0, p.link).put(
        b,
        s,
        m,
        (GX1 + 16.0, y + 14.0),
        110.0,
        Align2::LEFT_CENTER,
        Src::Str(value),
    );
}

/// The range as the glass writes it: «40 dB», «∞».
fn range_words(gs: &GateSettings) -> String {
    if gs.infinite_range() && gs.style.spec().mode != Mode::Up {
        "\u{221e}".to_string()
    } else {
        format!("{:.0}\u{a0}dB", gs.swing_db())
    }
}

/// The Level view: the gain lane, the key's level (or, played by notes, the notes) with the
/// two lines, the phase lane and the clock; the lines and the range's square are dragged.
#[allow(clippy::too_many_arguments)]
fn level(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    t: &[f32; 64],
    notes: bool,
) {
    let _ = t;
    let k = m.k;
    let (x, y, _, h) = GLASS;
    let (ga0, ga1) = (y + 52.0, y + 86.0);
    let (lv0, lv1) = (y + 96.0, y + h - 52.0);
    let yl = |db: f32| lv0 + (lv1 - lv0) * (-db).clamp(0.0, -FLOOR) / -FLOOR;
    let swing = gs.swing_db().max(1.0);
    let gy = |g: f32| ga0 + (ga1 - ga0) * (g.abs() / swing).clamp(0.0, 1.0);
    // The columns drawn: the newest at «now»; a long silence's newest ones held back.
    let hist = &st.history;
    let n = hist.len();
    let quiet = hist
        .iter()
        .rev()
        .take_while(|c| !door::sounds(&c.c))
        .count();
    let held_back = quiet.saturating_sub(QUIET_COLS);
    let last = n - held_back;
    let first = last.saturating_sub(HISTORY);
    let dx = (GX1 - GX0) / HISTORY as f32;
    let x_of = |i: usize| GX1 - (last - 1 - i) as f32 * dx;
    st.door.now.columns = last - first;
    st.door.now.held_back = held_back;
    let mut phases: Vec<(f32, Phase)> = Vec::with_capacity(last - first);
    phases.extend((first..last).map(|i| (x_of(i), hist[i].c.phase)));
    let (open_y, close_y) = (yl(gs.threshold_db), yl(gs.close_db()));
    let plot = Rect::from_min_max(m.p(GX0, lv0), m.p(GX1 + 12.0, lv1));
    let handle = m.r(GX1, ga1 - 8.0, 16.0, 16.0);
    st.door.glass.open_y = m.p(0.0, open_y).y;
    st.door.glass.close_y = m.p(0.0, close_y).y;
    st.door.glass.range_handle = handle;
    // Played by notes: the note-ons since then, as columns of the history.
    let base = st.cols.saturating_sub(n as u64);
    let since = st.door.notes_since.unwrap_or(u64::MAX);
    let mut stems: Vec<(usize, u8)> = Vec::new();
    if notes {
        for (c, peak) in &st.marks {
            if *c >= since && *c >= base + first as u64 && *c < base + last as u64 {
                stems.push(((*c - base) as usize, porta::db_velocity(*peak)));
            }
        }
    }
    let mut bars = 0;
    with_brush(&ui.painter_at(st.door.hits.glass), |b| {
        let w11 = |c: Color32| mono(11.0, c);
        caps(11.0, p.ldim, 0.08).put(
            b,
            s,
            m,
            (x + 12.0, (ga0 + ga1) * 0.5 + 4.0),
            50.0,
            Align2::LEFT_CENTER,
            Src::Key("face.porta.gain"),
        );
        let foot = if gs.style.spec().mode == Mode::Up {
            format!("+{:.0}", gs.swing_db())
        } else if gs.infinite_range() {
            "\u{2212}\u{221e}".to_string()
        } else {
            format!("\u{2212}{:.0}", gs.swing_db())
        };
        w11(p.ldim).put(
            b,
            s,
            m,
            (GX0 - 6.0, ga0 + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str("0"),
        );
        w11(p.ldim).put(
            b,
            s,
            m,
            (GX0 - 6.0, ga1 + 2.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(&foot),
        );
        let gyy = m.p(0.0, ga1).y;
        crate::views::fx::canvas::dashed(
            b,
            pos2(m.p(GX0, 0.0).x, gyy),
            pos2(m.p(GX1, 0.0).x, gyy),
            k,
            p.lgrid,
            2.0 * k,
            3.0 * k,
        );
        if notes {
            let (vy0, vy1) = (lv0 + 40.0, lv1 - 6.0);
            let vel_y = |v: f32| vy1 - (vy1 - vy0) * v / 127.0;
            for v in [32.0f32, 64.0, 96.0, 127.0] {
                let yy = b.snap_mid(m.p(0.0, vel_y(v)).y);
                b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, yy, k, p.lgrid);
                w11(p.ldim).put(
                    b,
                    s,
                    m,
                    (GX0 - 6.0, vel_y(v) + 4.0),
                    40.0,
                    Align2::RIGHT_CENTER,
                    Src::Str(&format!("{v:.0}")),
                );
            }
            caps(11.0, p.ldim, 0.08).put(
                b,
                s,
                m,
                (x + 12.0, lv0 + 18.0),
                50.0,
                Align2::LEFT_CENTER,
                Src::Key("face.porta.notes"),
            );
            caps(11.0, p.ldim, 0.08).put(
                b,
                s,
                m,
                (x + 12.0, vy1 - 20.0),
                40.0,
                Align2::LEFT_CENTER,
                Src::Key("face.porta.vel"),
            );
            // The notes held: each run of the door open, split where a note begins.
            let starts: Vec<usize> = stems.iter().map(|s| s.0).collect();
            let mut i = first;
            while i < last {
                if hist[i].c.phase != Phase::Open {
                    i += 1;
                    continue;
                }
                let mut j = i + 1;
                while j < last && hist[j].c.phase == Phase::Open && !starts.contains(&j) {
                    j += 1;
                }
                let x0 = (x_of(i) - dx * 0.5).max(GX0);
                let x1 = (x_of(j - 1) + dx * 0.5).min(GX1) - if j < last { 1.0 } else { 0.0 };
                b.rrect(
                    Rect::from_min_max(m.p(x0, lv0 + 8.0), m.p(x1.max(x0 + 1.0), lv0 + 22.0)),
                    2.0 * k,
                    Fill::Solid(p.link),
                );
                bars += 1;
                i = j;
            }
            for (i, v) in &stems {
                let sx = x_of(*i) + 1.0;
                b.segment(
                    m.p(sx, vy1),
                    m.p(sx, vel_y(*v as f32)),
                    2.0 * k,
                    p.link,
                    false,
                );
                b.circle(m.p(sx, vel_y(*v as f32)), 3.5 * k, Fill::Solid(p.link));
            }
            // How to read the lane, in the gutter.
            b.rrect(
                m.r(GX1 + 16.0, lv0 + 10.0, 18.0, 10.0),
                2.0 * k,
                Fill::Solid(p.link),
            );
            sans(11.0, p.link, Weight::Regular).put(
                b,
                s,
                m,
                (GX1 + 40.0, lv0 + 19.0),
                100.0,
                Align2::LEFT_CENTER,
                Src::Key("face.porta.held"),
            );
            b.segment(
                m.p(GX1 + 25.0, lv0 + 48.0),
                m.p(GX1 + 25.0, lv0 + 34.0),
                2.0 * k,
                p.link,
                false,
            );
            b.circle(m.p(GX1 + 25.0, lv0 + 34.0), 3.5 * k, Fill::Solid(p.link));
            sans(11.0, p.link, Weight::Regular).put(
                b,
                s,
                m,
                (GX1 + 40.0, lv0 + 46.0),
                100.0,
                Align2::LEFT_CENTER,
                Src::Key("face.porta.its_vel"),
            );
        } else {
            for db in [-12.0f32, -24.0, -36.0, -48.0, -60.0] {
                let yy = b.snap_mid(m.p(0.0, yl(db)).y);
                b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, yy, k, p.lgrid);
                w11(p.ldim).put(
                    b,
                    s,
                    m,
                    (GX0 - 6.0, yl(db) + 4.0),
                    40.0,
                    Align2::RIGHT_CENTER,
                    Src::Str(&format!("{}", Signed(db, 0))),
                );
            }
            caps(11.0, p.ldim, 0.08).put(
                b,
                s,
                m,
                (x + 12.0, yl(-3.0) + 4.0),
                50.0,
                Align2::LEFT_CENTER,
                Src::Key("gate.key"),
            );
            // The hysteresis: the band between the lines.
            b.rect(
                Rect::from_min_max(m.p(GX0, open_y), m.p(GX1, close_y)),
                Fill::Solid(with_alpha(p.l_open, 0.10)),
            );
            if last > first + 1 {
                let key: Vec<Pos2> = (first..last)
                    .map(|i| m.p(x_of(i), yl(hist[i].c.key_db.max(FLOOR))))
                    .collect();
                b.area(&key, m.p(0.0, lv1).y, with_alpha(p.link, 0.16));
                let out: Vec<Pos2> = (first..last)
                    .map(|i| m.p(x_of(i), yl(hist[i].c.output_db.max(FLOOR))))
                    .collect();
                b.polyline(&out, 1.3 * k, p.link);
            }
        }
        if last > first + 1 {
            let gain: Vec<Pos2> = (first..last)
                .map(|i| m.p(x_of(i), gy(hist[i].c.gain_db)))
                .collect();
            b.polyline(&gain, 2.0 * k, p.l_gain);
        }
        phase_and_clock(b, s, m, p, &phases, dx);
        if !notes {
            // The open line (solid) and the close line (dashed), named in the gutter.
            let hot = st.door.glass.drag;
            let ow = if matches!(hot, Some(Grab::Open { .. })) {
                2.6
            } else {
                1.8
            };
            let cw = if hot == Some(Grab::Close) { 2.3 } else { 1.5 };
            b.segment(
                m.p(GX0, open_y),
                m.p(GX1 + 6.0, open_y),
                ow * k,
                p.link,
                false,
            );
            crate::views::fx::canvas::dashed(
                b,
                m.p(GX0, close_y),
                m.p(GX1 + 6.0, close_y),
                cw * k,
                p.link,
                5.0 * k,
                4.0 * k,
            );
            b.circle(m.p(GX1 + 6.0, open_y), 4.5 * k, Fill::Solid(p.link));
            b.circle(m.p(GX1 + 6.0, close_y), 4.5 * k, Fill::Solid(p.lcd));
            b.circle_stroke(m.p(GX1 + 6.0, close_y), 4.5 * k, 1.5 * k, p.link);
            // OPENS over its line, CLOSES under its own, kept apart and off the legend.
            let ov = (open_y - 4.0).clamp(ga1 + 41.0, ga1 + 73.0);
            let cw_ = (close_y + 16.0).clamp(ov + 16.0, bottom() - 87.0);
            gutter(
                b,
                s,
                m,
                p,
                ov - 14.0,
                "face.porta.opens",
                &format!("{}\u{a0}dB", Signed(gs.threshold_db, 1)),
            );
            gutter(
                b,
                s,
                m,
                p,
                cw_,
                "face.porta.closes",
                &format!("{}\u{a0}dB", Signed(gs.close_db(), 1)),
            );
        }
        // Range: the gain lane's handle, named like the lines.
        b.segment(m.p(GX1, ga1), m.p(GX1 + 6.0, ga1), 1.5 * k, p.link, false);
        b.rrect(m.r(GX1 + 2.0, ga1 - 4.5, 9.0, 9.0), k, Fill::Solid(p.link));
        gutter(b, s, m, p, ga1 - 2.0, "fx.gate.range", &range_words(gs));
        if n == 0 {
            sans(12.0, p.ldim, Weight::Regular).put(
                b,
                s,
                m,
                ((GX0 + GX1) * 0.5, (lv0 + lv1) * 0.5),
                GX1 - GX0,
                Align2::CENTER_CENTER,
                Src::Key("gate.empty"),
            );
        }
    });
    st.door.now.bars = bars;
    st.door.now.stems = stems.len();
    st.door.now.last_velocity = stems.last().map(|s| s.1);
    level_gestures(host, st, ui, m, gs, plot, handle, notes, (lv0, lv1));
}

/// The range's square, dragged up and down (half a decibel a point, deeper downward): its
/// press, its drag, its release — one undo step; a double-click resets it.
fn range_drag(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    m: &Map,
    gs: &GateSettings,
    handle: Rect,
    id: &str,
) {
    let resp = ui.interact(handle, ui.id().with(id), Sense::click_and_drag());
    let name = frame::tr("fx.gate.range");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, name));
    if resp.drag_started() {
        st.door.glass.drag = Some(Grab::Range);
        st.door.glass.range_from = gs.range_db.clamp(0.0, 100.0);
    }
    if st.door.glass.drag == Some(Grab::Range) && resp.dragged() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let (Some(o), Some(pt)) = (origin, resp.interact_pointer_pos()) {
            let dy = (pt.y - o.y) / m.k;
            let r = (st.door.glass.range_from + dy * 0.5).clamp(0.0, 100.0);
            host.set("range", r.round(), Some("range"));
        }
    }
    if resp.drag_stopped() {
        st.door.glass.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        host.set("range", 40.0, None);
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.porta.range_tip"),
            Caps::NONE,
        );
    }
}

/// The Level view's gestures: the open and close lines dragged (Alt moves the open line
/// alone), double-clicked to reset; the range's square.
#[allow(clippy::too_many_arguments)]
fn level_gestures(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    m: &Map,
    gs: &GateSettings,
    plot: Rect,
    handle: Rect,
    notes: bool,
    (lv0, lv1): (f32, f32),
) {
    let k = m.k;
    range_drag(host, st, ui, m, gs, handle, "porta-range-lane");
    if notes {
        return;
    }
    let (top, bot) = (m.p(0.0, lv0).y, m.p(0.0, lv1).y);
    let d_of = |py: f32| (FLOOR * (py - top) / (bot - top)).clamp(-80.0, 0.0);
    let (oy, cy) = (st.door.glass.open_y, st.door.glass.close_y);
    let resp = ui.interact(plot, ui.id().with("porta-level"), Sense::click_and_drag());
    let hover = resp.hover_pos();
    let near = |pt: Option<Pos2>, line: f32| {
        pt.is_some_and(|pt| plot.contains(pt) && (pt.y - line).abs() < 6.0 * k)
    };
    let near_open = near(hover, oy);
    let near_close = !near_open && near(hover, cy);
    if resp.drag_started() {
        let alone = ui.input(|i| i.modifiers.alt);
        let at = ui.input(|i| i.pointer.press_origin()).or(hover);
        st.door.glass.drag = if near(at, oy) {
            Some(Grab::Open { alone })
        } else if near(at, cy) {
            Some(Grab::Close)
        } else {
            None
        };
    }
    if let (Some(g), Some(pt)) = (st.door.glass.drag, resp.interact_pointer_pos()) {
        if resp.dragged() && matches!(g, Grab::Open { .. } | Grab::Close) {
            super::drag_threshold(host, gs, g, d_of(pt.y));
        }
    }
    if resp.drag_stopped() {
        st.door.glass.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        if near_open {
            host.set("thr", -40.0, None);
        } else if near_close {
            host.set("hyst", 4.0, None);
        }
    }
    if near_open
        || near_close
        || matches!(st.door.glass.drag, Some(Grab::Open { .. } | Grab::Close))
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("gate.card.level"),
            frame::tr("gate.history_tip"),
            Caps::NONE,
        );
    }
}

/// An arrow's head at `tip` (board), pointing down (`down`) or up, 10 wide and 8 tall.
fn head(b: &mut Brush, m: &Map, color: Color32, (x, tip): (f32, f32), down: bool) {
    let d = if down { 1.0 } else { -1.0 };
    b.polygon(
        &[
            m.p(x - 5.0, tip - 8.0 * d),
            m.p(x + 5.0, tip - 8.0 * d),
            m.p(x, tip),
        ],
        color,
    );
}

/// The Transfer view: in across, out up, −80 … 0 dB. The shut curve and the open one, the
/// jump up at the open line and back down at the close line (the hysteresis's loop), the key
/// now a dot; the dot (open), the ring (close), the square (range) and the slope (ratio)
/// dragged.
#[allow(clippy::too_many_arguments)]
fn transfer(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    t: &[f32; 64],
) {
    let k = m.k;
    let (top, bot) = (y0() + 54.0, bottom() - 34.0);
    let px0 = GX0 + 40.0;
    let px1 = px0 + (bot - top) * 1.6;
    let xd = |db: f32| px0 + (px1 - px0) * (db.clamp(-80.0, 0.0) + 80.0) / 80.0;
    let yd = |db: f32| bot - (bot - top) * (db.clamp(-80.0, 0.0) + 80.0) / 80.0;
    let mode = gs.style.spec().mode;
    let thr = gs.threshold_db;
    let close = gs.close_db();
    let open_at = |d: f32| porta::transfer_db(d, gs, true);
    let shut_at = |d: f32| porta::transfer_db(d, gs, false);
    // The curves are read a hair either side of their lines: at a line itself the static
    // curve is already the other state's.
    const EPS: f32 = 0.01;
    let dot = (thr, open_at(thr));
    let ring = (close, open_at(close + EPS));
    let sq_in = (thr - 30.0).max(-80.0);
    let square = (sq_in, shut_at(sq_in));
    let g = &mut st.door.glass;
    g.dot = m.p(xd(dot.0), yd(dot.1));
    g.ring = m.p(xd(ring.0), yd(ring.1));
    g.square = m.p(xd(square.0), yd(square.1));
    let (dot_p, ring_p, square_p) = (g.dot, g.ring, g.square);
    let level = t[telemetry::LEVEL];
    let running = t[telemetry::SAMPLE_RATE] > 0.0 && level > -80.0;
    with_brush(&ui.painter_at(st.door.hits.glass), |b| {
        let words = mono(11.0, p.ldim);
        for i in 0..=8 {
            let db = -80.0 + 10.0 * i as f32;
            let xx = b.snap_mid(m.p(xd(db), 0.0).x);
            b.vline(xx, m.p(0.0, top).y, m.p(0.0, bot).y, k, p.lgrid);
            words.put(
                b,
                s,
                m,
                (xd(db), bot + 16.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(&format!("{}", Signed(db, 0))),
            );
        }
        for db in [-80.0f32, -60.0, -40.0, -20.0, 0.0] {
            let yy = b.snap_mid(m.p(0.0, yd(db)).y);
            b.hline(m.p(px0, 0.0).x, m.p(px1, 0.0).x, yy, k, p.lgrid);
            words.put(
                b,
                s,
                m,
                (px0 - 6.0, yd(db) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(&format!("{}", Signed(db, 0))),
            );
        }
        Words::new(11.0, p.ldim).strong().put(
            b,
            s,
            m,
            (px1 + 18.0, bot + 16.0),
            60.0,
            Align2::LEFT_CENTER,
            Src::Key("face.porta.in_db"),
        );
        Words::new(11.0, p.ldim).strong().put(
            b,
            s,
            m,
            (px0 - 6.0, top - 6.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.porta.out_db"),
        );
        crate::views::fx::canvas::dashed(
            b,
            m.p(xd(-80.0), yd(-80.0)),
            m.p(xd(0.0), yd(0.0)),
            k,
            p.ldim,
            2.0 * k,
            4.0 * k,
        );
        if mode != Mode::Up && gs.hysteresis_db > 0.0 {
            b.rect(
                Rect::from_min_max(m.p(xd(close), top), m.p(xd(thr), bot)),
                Fill::Solid(with_alpha(p.l_open, 0.10)),
            );
        }
        let line = |a: f32, z: f32, open: bool| -> Vec<Pos2> {
            let n = 120;
            (0..=n)
                .map(|i| {
                    let d = a + (z - a) * i as f32 / n as f32;
                    m.p(xd(d), yd(porta::transfer_db(d, gs, open)))
                })
                .collect()
        };
        if mode == Mode::Up {
            b.polyline(&line(-80.0, 0.0, true), 2.4 * k, p.link);
        } else {
            b.polyline(&line(-80.0, thr - EPS, false), 2.4 * k, p.l_gain);
            b.polyline(&line(close + EPS, 0.0, true), 2.4 * k, p.link);
            // The jumps: at the open line from shut to open, at the close line back.
            let (a, z) = (shut_at(thr - EPS), open_at(thr));
            if (z - a).abs() > 0.5 {
                b.segment(
                    m.p(xd(thr), yd(a)),
                    m.p(xd(thr), yd(z)),
                    1.8 * k,
                    p.link,
                    false,
                );
                head(b, m, p.link, (xd(thr), yd(z)), yd(z) > yd(a));
            }
            let (a, z) = (open_at(close + EPS), shut_at(close - EPS));
            if (z - a).abs() > 0.5 && gs.hysteresis_db > 0.0 {
                crate::views::fx::canvas::dashed(
                    b,
                    m.p(xd(close), yd(a)),
                    m.p(xd(close), yd(z)),
                    1.5 * k,
                    p.link,
                    5.0 * k,
                    4.0 * k,
                );
                head(b, m, p.link, (xd(close), yd(z)), yd(z) > yd(a));
            }
        }
        // The key now: a dot where it sits on the curve.
        if running {
            let out = level + t[telemetry::GAIN].max(-120.0);
            let at = m.p(xd(level), yd(out));
            b.circle(at, 5.5 * k, Fill::Solid(p.link));
            let mut w = String::new();
            door::fill(&mut w, "face.porta.key_at", &[&Signed(level, 1)]);
            mono_semi(12.0, p.link).put(
                b,
                s,
                m,
                (xd(level) - 10.0, yd(out) - 9.0),
                120.0,
                Align2::RIGHT_CENTER,
                Src::Str(&w),
            );
        }
        // The handles.
        b.circle(dot_p, 4.5 * k, Fill::Solid(p.link));
        if mode != Mode::Up {
            b.circle(ring_p, 4.5 * k, Fill::Solid(p.lcd));
            b.circle_stroke(ring_p, 4.5 * k, 1.5 * k, p.link);
        }
        if mode == Mode::Down {
            b.rrect(
                Rect::from_center_size(square_p, vec2(9.0, 9.0) * k),
                k,
                Fill::Solid(p.l_gain),
            );
        }
        transfer_words(b, s, m, p, gs, px1, top);
    });
    transfer_gestures(host, st, ui, m, gs, (px0, px1, top, bot));
}

/// The words beside the transfer: how to read the loop (by the mode), and what is dragged.
#[allow(clippy::too_many_arguments)]
fn transfer_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    px1: f32,
    top: f32,
) {
    let k = m.k;
    let rx = px1 + 40.0;
    let mode = gs.style.spec().mode;
    let range = range_words(gs);
    let mut buf = String::new();
    let body = sans(11.5, p.link, Weight::Regular);
    let (title, para): (&str, [&str; 3]) = match mode {
        Mode::Down => (
            "face.porta.tr.down",
            [
                "face.porta.tr.read_a",
                "face.porta.tr.read_b",
                "face.porta.tr.read_c",
            ],
        ),
        Mode::Up => (
            "face.porta.tr.up",
            [
                "face.porta.tr.up_a",
                "face.porta.tr.up_b",
                "face.porta.tr.up_c",
            ],
        ),
        Mode::Duck => (
            "face.porta.tr.duck",
            [
                "face.porta.tr.duck_a",
                "face.porta.tr.duck_b",
                "face.porta.tr.duck_c",
            ],
        ),
    };
    let width = GX1 - rx - 8.0;
    body.put(
        b,
        s,
        m,
        (rx, top + 12.0),
        width,
        Align2::LEFT_CENTER,
        Src::Key(title),
    );
    let legend = |b: &mut Brush, y: f32, c: Color32, text: &str| {
        b.segment(m.p(rx, y), m.p(rx + 22.0, y), 2.4 * k, c, false);
        body.put(
            b,
            s,
            m,
            (rx + 30.0, y + 4.0),
            width - 30.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
    };
    match mode {
        Mode::Down => {
            legend(b, top + 30.0, p.link, frame::tr("face.porta.tr.open"));
            if gs.infinite_range() {
                buf.push_str(frame::tr("face.porta.tr.silent"));
            } else {
                door::fill(&mut buf, "face.porta.tr.shut", &[&range]);
            }
            legend(b, top + 50.0, p.l_gain, &buf);
        }
        Mode::Up => {
            door::fill(
                &mut buf,
                "face.porta.tr.raised",
                &[&format_args!("{:.0}", gs.swing_db())],
            );
            legend(b, top + 30.0, p.link, &buf);
        }
        Mode::Duck => {
            door::fill(&mut buf, "face.porta.tr.ducking", &[&range]);
            legend(b, top + 30.0, p.link, &buf);
            legend(b, top + 50.0, p.l_gain, frame::tr("face.porta.tr.clear"));
        }
    }
    let dim = sans(11.5, p.ldim, Weight::Regular);
    for (i, key) in para.iter().enumerate() {
        dim.put(
            b,
            s,
            m,
            (rx, top + 86.0 + 16.0 * i as f32),
            width,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
    caps(11.0, p.ldim, 0.08).put(
        b,
        s,
        m,
        (GX1 + 16.0, top + 12.0),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key("face.porta.drag"),
    );
    let mut rows: Vec<(u8, &str)> = vec![(0, "face.porta.opens_w")];
    if mode != Mode::Up {
        rows.push((1, "face.porta.closes_w"));
    }
    if mode == Mode::Down {
        rows.push((2, "fx.gate.range"));
    }
    for (i, (glyph, key)) in rows.iter().enumerate() {
        let yy = top + 34.0 + 22.0 * i as f32;
        let c = m.p(GX1 + 22.0, yy - 4.0);
        match glyph {
            0 => b.circle(c, 4.5 * k, Fill::Solid(p.link)),
            1 => {
                b.circle(c, 4.5 * k, Fill::Solid(p.lcd));
                b.circle_stroke(c, 4.5 * k, 1.5 * k, p.link);
            }
            _ => b.rrect(
                Rect::from_center_size(c, vec2(9.0, 9.0) * k),
                k,
                Fill::Solid(p.l_gain),
            ),
        }
        sans(11.5, p.link, Weight::Regular).put(
            b,
            s,
            m,
            (GX1 + 34.0, yy),
            90.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
}

/// The transfer's gestures: the dot (open; Alt alone), the ring (close), the square (range,
/// relative) and the slope under the line (ratio) — one undo step each.
fn transfer_gestures(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    m: &Map,
    gs: &GateSettings,
    (px0, px1, top, bot): (f32, f32, f32, f32),
) {
    let k = m.k;
    let plot = Rect::from_min_max(m.p(px0, top), m.p(px1, bot)).expand(8.0 * k);
    let (x0, x1) = (m.p(px0, 0.0).x, m.p(px1, 0.0).x);
    let (y0_, y1) = (m.p(0.0, top).y, m.p(0.0, bot).y);
    let dx_of = |sx: f32| -80.0 + 80.0 * ((sx - x0) / (x1 - x0)).clamp(0.0, 1.0);
    let dy_of = |sy: f32| -80.0 + 80.0 * ((y1 - sy) / (y1 - y0_)).clamp(0.0, 1.0);
    let mode = gs.style.spec().mode;
    let resp = ui.interact(
        plot,
        ui.id().with("porta-transfer"),
        Sense::click_and_drag(),
    );
    let g = &st.door.glass;
    let (dot, ring, square) = (g.dot, g.ring, g.square);
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(pt) = origin.or(resp.interact_pointer_pos()) {
            let near = |q: Pos2| pt.distance(q) < 9.0 * k;
            let d = dx_of(pt.x);
            st.door.glass.drag = if near(dot) {
                Some(Grab::Open {
                    alone: ui.input(|i| i.modifiers.alt),
                })
            } else if mode != Mode::Up && near(ring) {
                Some(Grab::Close)
            } else if mode == Mode::Down && near(square) {
                st.door.glass.range_from = gs.range_db.clamp(0.0, 100.0);
                Some(Grab::Range)
            } else if (mode == Mode::Down && d < gs.threshold_db)
                || (mode == Mode::Up && d > gs.threshold_db)
            {
                Some(Grab::Ratio)
            } else {
                None
            };
        }
    }
    if let (Some(g), Some(pt)) = (st.door.glass.drag, resp.interact_pointer_pos()) {
        if resp.dragged() {
            match g {
                Grab::Open { .. } | Grab::Close => {
                    super::drag_threshold(host, gs, g, dx_of(pt.x));
                }
                Grab::Range => {
                    if let Some(o) = ui.input(|i| i.pointer.press_origin()) {
                        // The shut line moves with the pointer: its decibels.
                        let dy = (pt.y - o.y) / (y1 - y0_) * 80.0;
                        let r = (st.door.glass.range_from + dy).clamp(0.0, 100.0);
                        host.set("range", r.round(), Some("range"));
                    }
                }
                Grab::Ratio => {
                    let over_in = dx_of(pt.x) - gs.threshold_db;
                    let over_out = dy_of(pt.y) - gs.threshold_db;
                    let ratio = if over_in.abs() < 0.5 {
                        gs.ratio
                    } else {
                        (over_out / over_in).clamp(1.0, 100.0)
                    };
                    host.set("ratio", ratio, Some("ratio"));
                }
                _ => {}
            }
        }
    }
    if resp.drag_stopped() {
        st.door.glass.drag = None;
        host.end_gesture();
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("gate.card.transfer"),
            frame::tr("gate.transfer_tip"),
            Caps::NONE,
        );
    }
}

/// The key filter's frequency axis.
const F_LO: f32 = 20.0;
const F_HI: f32 = 20_000.0;

/// The Key filter view: the band the detector hears over the spectrum of what comes in,
/// the parts it does not hear shaded, HP and LP named on their handles (dragged; a
/// double-click switches both off).
#[allow(clippy::too_many_arguments)]
fn key_filter(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PortaInk,
    gs: &GateSettings,
    sr: f32,
) {
    let k = m.k;
    let (top, bot) = (y0() + 54.0, bottom() - 34.0);
    let span = cantus_dsp::math::ln(F_HI / F_LO);
    let xf = |f: f32| GX0 + (GX1 - GX0) * cantus_dsp::math::ln(f.max(F_LO) / F_LO) / span;
    let yd = |db: f32| top + (bot - top) * (-db).clamp(0.0, 48.0) / 48.0;
    let (lo, hi) = (
        if gs.hpf_on() { gs.hpf_hz } else { F_LO },
        if gs.lpf_on() { gs.lpf_hz } else { F_HI },
    );
    st.analyse(host);
    let any = !host.pairs().is_empty();
    let freqs: Vec<f32> = (0..=200)
        .map(|i| F_LO * cantus_dsp::math::exp(span * i as f32 / 200.0))
        .collect();
    let resp_db: Vec<f32> = freqs
        .iter()
        .map(|f| porta::key_filter_db(gs, sr, *f))
        .collect();
    // The spectrum on its own scale: 0 dBFS at the top, −96 at the foot.
    let spec_y = |db: f32| top + (bot - top) * (-db).clamp(0.0, 96.0) / 96.0;
    let spectrum: Option<Vec<f32>> = st.spectrum().filter(|a| a.has_data() || any).map(|an| {
        freqs
            .iter()
            .map(|f| an.level_db(0, sr, *f, 1.0 / 6.0))
            .collect()
    });
    st.door.glass.hp = m.p(xf(lo), yd(-3.0));
    st.door.glass.lp = m.p(xf(hi), yd(-3.0));
    let (hp_p, lp_p) = (st.door.glass.hp, st.door.glass.lp);
    let source = super::door::source_words(host, st);
    with_brush(&ui.painter_at(st.door.hits.glass), |b| {
        let words = mono(11.0, p.ldim);
        for (f, lab) in [
            (20.0f32, "20"),
            (50.0, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (500.0, "500"),
            (1_000.0, "1k"),
            (2_000.0, "2k"),
            (5_000.0, "5k"),
            (10_000.0, "10k"),
            (20_000.0, "20k"),
        ] {
            let xx = b.snap_mid(m.p(xf(f), 0.0).x);
            b.vline(xx, m.p(0.0, top).y, m.p(0.0, bot).y, k, p.lgrid);
            words.put(
                b,
                s,
                m,
                (xf(f), bot + 16.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(lab),
            );
        }
        for db in [0.0f32, -12.0, -24.0, -36.0, -48.0] {
            let yy = b.snap_mid(m.p(0.0, yd(db)).y);
            b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, yy, k, p.lgrid);
            words.put(
                b,
                s,
                m,
                (GX0 - 6.0, yd(db) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(&format!("{}", Signed(db, 0))),
            );
        }
        caps(11.0, p.ldim, 0.08).put(
            b,
            s,
            m,
            (GLASS.0 + 12.0, yd(-6.0) + 4.0),
            40.0,
            Align2::LEFT_CENTER,
            Src::Str("dB"),
        );
        // What the detector does not hear, shaded.
        let shade = with_alpha(p.ldim, 0.10);
        if gs.hpf_on() {
            b.rect(
                Rect::from_min_max(m.p(GX0, top), m.p(xf(lo), bot)),
                Fill::Solid(shade),
            );
        }
        if gs.lpf_on() {
            b.rect(
                Rect::from_min_max(m.p(xf(hi), top), m.p(GX1, bot)),
                Fill::Solid(shade),
            );
        }
        if let Some(sp) = &spectrum {
            let pts: Vec<Pos2> = freqs
                .iter()
                .zip(sp)
                .map(|(f, l)| m.p(xf(*f), spec_y(*l)))
                .collect();
            b.area(&pts, m.p(0.0, bot).y, with_alpha(p.link, 0.14));
            let heard: Vec<Pos2> = freqs
                .iter()
                .zip(sp)
                .zip(&resp_db)
                .map(|((f, l), r)| m.p(xf(*f), spec_y(l + r)))
                .collect();
            b.area(&heard, m.p(0.0, bot).y, with_alpha(p.l_open, 0.30));
        }
        let curve: Vec<Pos2> = freqs
            .iter()
            .zip(&resp_db)
            .map(|(f, r)| m.p(xf(*f), yd(*r)))
            .collect();
        b.polyline(&curve, 2.4 * k, p.link);
        let hot = st.door.glass.drag;
        for (c, on, key, hz, right, grab) in [
            (hp_p, gs.hpf_on(), "gate.hp", lo, false, Grab::Hpf),
            (lp_p, gs.lpf_on(), "gate.lp", hi, true, Grab::Lpf),
        ] {
            let w = if hot == Some(grab) { 2.8 } else { 2.0 };
            b.circle(c, 6.0 * k, Fill::Solid(p.lcd));
            b.circle_stroke(c, 6.0 * k, w * k, p.link);
            let mut t = String::new();
            if on {
                door::fill(
                    &mut t,
                    "face.porta.handle",
                    &[&frame::tr(key), &super::Hz(hz)],
                );
            } else {
                door::fill(
                    &mut t,
                    "face.porta.handle",
                    &[&frame::tr(key), &frame::tr("gate.off")],
                );
            }
            let bx = xf(hz) + if right { -12.0 } else { 12.0 };
            mono_semi(12.0, p.link).put(
                b,
                s,
                m,
                (bx, yd(-3.0) + 24.0),
                160.0,
                if right {
                    Align2::RIGHT_CENTER
                } else {
                    Align2::LEFT_CENTER
                },
                Src::Str(&t),
            );
        }
        gutter(b, s, m, p, top + 12.0, "face.porta.from", &source);
        let r = m.r(GX1 + 16.0, top + 88.0, 16.0, 10.0);
        b.rrect(r, k, Fill::Solid(with_alpha(p.l_open, 0.30)));
        sans(11.0, p.link, Weight::Regular).put(
            b,
            s,
            m,
            (GX1 + 38.0, top + 97.0),
            100.0,
            Align2::LEFT_CENTER,
            Src::Key("face.porta.what_opens"),
        );
        let r = m.r(GX1 + 16.0, top + 106.0, 16.0, 10.0);
        b.rrect(r, k, Fill::Solid(with_alpha(p.link, 0.14)));
        sans(11.0, p.link, Weight::Regular).put(
            b,
            s,
            m,
            (GX1 + 38.0, top + 115.0),
            100.0,
            Align2::LEFT_CENTER,
            Src::Key("face.porta.the_key"),
        );
    });
    // The handles: the nearer follows the pointer.
    let plot = Rect::from_min_max(m.p(GX0, top), m.p(GX1, bot)).expand(6.0 * k);
    let (x0, x1) = (m.p(GX0, 0.0).x, m.p(GX1, 0.0).x);
    let hz_of =
        |sx: f32| F_LO * cantus_dsp::math::exp(span * ((sx - x0) / (x1 - x0)).clamp(0.0, 1.0));
    let resp = ui.interact(
        plot,
        ui.id().with("porta-key-filter"),
        Sense::click_and_drag(),
    );
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(pt) = origin.or(resp.interact_pointer_pos()) {
            let (dl, dh) = ((pt.x - hp_p.x).abs(), (pt.x - lp_p.x).abs());
            st.door.glass.drag = Some(if dl <= dh { Grab::Hpf } else { Grab::Lpf });
        }
    }
    if let (Some(g), Some(pt)) = (st.door.glass.drag, resp.interact_pointer_pos()) {
        if resp.dragged() {
            let hz = hz_of(pt.x);
            match g {
                Grab::Hpf => {
                    let v = if hz <= 21.0 { 20.0 } else { hz.min(10_000.0) };
                    host.set("hpf", v, Some("hpf"));
                }
                Grab::Lpf => {
                    let v = if hz >= 19_000.0 {
                        20_000.0
                    } else {
                        hz.max(100.0)
                    };
                    host.set("lpf", v, Some("lpf"));
                }
                _ => {}
            }
        }
    }
    if resp.drag_stopped() {
        st.door.glass.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        host.set_many(&[("hpf", 20.0), ("lpf", 20_000.0)], "cmd.gate_key_reset");
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("gate.card.key_filter"),
            frame::tr("face.porta.filter_drag_tip"),
            Caps::NONE,
        );
    }
}
