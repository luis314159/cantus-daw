//! Lapsus as **the tape** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/lapsus-A.png`, «La cinta»). The banks are a pad deck down the left: the
//! thirty-six patterns of the bank shown drawn in six named rows, the switch that chooses the
//! bank over them with what each bank plays, and the keyboard with its two ranges under them.
//! On the right one vacuum-fluorescent screen reads top to bottom as the sound travels: the
//! song as it comes (IN, the cycle's input the unit keeps), the slip — a line from every 32nd
//! you hear to the moment of the song it is read from, straight where it is read as it comes,
//! slanted where it is read late — and what you hear (OUT, the input read through the two
//! curves); then the two curves you edit, the time (how far behind, now at the top) and the
//! level, the playhead and the slip's speed through all of it. One deck under both: the
//! pattern, the joins, the notes, the output.
//!
//! The curves are edited as before (`lapsus_edit`: drag a point, Shift off the grid,
//! double-click to add or take one away, drag a line to bend it, the pencil paints steps), one
//! undo step a gesture. When the transport stops the face holds and asks for no frame (ADR
//! 0106). The cards of before stay as *Classic* in the ⋯ menu (`unit_views`:
//! `{"lapsus": "classic"}`).

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::{frame, modfx};
use super::tape_parts::{self as tp, Kn, Lamps};
use super::{edit, grid, Playing, State, GRIDS, LEN_KEYS};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{LapsusInk, LapsusPal, LAPSUS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::lapsus::{self as model, Lane};
use cantus_dsp::lapsus::{t, LapsusSettings, Pattern};
use cantus_engine::fx::fluctus::shape_at;
use egui::{Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1180.0, 720.0);
/// How long the playhead may wait for the next block before the face rests (a large buffer's
/// blocks come a few frames apart).
const STALE_S: f64 = 0.25;

/// The pads: their size, the room between them across and down, the first one's corner.
const PAD: f32 = 44.0;
const PAD_GAP: f32 = 4.0;
const PAD_PITCH: f32 = 51.0;
const PAD_X: f32 = 108.0;
const PAD_Y: f32 = 138.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The bank switch's two keys, and the two playing names under it.
    pub bank: [Rect; 2],
    pub plays: [Rect; 2],
    /// The 36 pads, and the box round them.
    pub pad: [Rect; model::SLOTS],
    pub pads: Rect,
    /// The keyboard.
    pub keys: Rect,
    /// The screen, its two strips and its two lanes.
    pub screen: Rect,
    pub strip_in: Rect,
    pub strip_out: Rect,
    pub time: Rect,
    pub level: Rect,
    /// The pattern's keys: its length, the tool, the grid, Copy and Paste.
    pub len: [Rect; 5],
    pub tool: [Rect; 2],
    pub grid: [Rect; 4],
    pub edit: [Rect; 2],
    /// What a note does, and Restart on note.
    pub notes: [Rect; 3],
    pub retrig: Rect,
    /// The knobs, by [`DECK`]'s order.
    pub knobs: [Rect; 7],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            bank: [n; 2],
            plays: [n; 2],
            pad: [n; model::SLOTS],
            pads: n,
            keys: n,
            screen: n,
            strip_in: n,
            strip_out: n,
            time: n,
            level: n,
            len: [n; 5],
            tool: [n; 2],
            grid: [n; 4],
            edit: [n; 2],
            notes: [n; 3],
            retrig: n,
            knobs: [n; 7],
        }
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The playhead's place across the span (0 … 1), while the transport plays.
    pub playhead: Option<f32>,
    /// The slip's joins: read as it comes (straight) and read late (slanted).
    pub straight: usize,
    pub late: usize,
    /// The two strips' envelopes summed across the span: the song, and what is heard.
    pub sum_in: f32,
    pub sum_out: f32,
    /// The slip's two words were set: «Read as it comes», «Read late».
    pub words: [bool; 2],
}

/// What the tape remembers between frames.
#[derive(Debug, Default)]
pub struct Tape {
    pub hits: Hits,
    pub now: Now,
    /// The telemetry that moves while the cycle plays (its two phases, the delay, the level)
    /// and when it last moved (seconds, the context's clock).
    sig: [f32; 4],
    moved_at: Option<f64>,
    /// Words made from numbers each frame, into a buffer kept here.
    pub(super) buf: String,
}

impl Tape {
    /// The playhead moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds).
    fn heard(&mut self, tel: &[f32; 64], now: f64) {
        let at = [tel[t::PHASE], tel[t::VPHASE], tel[t::DELAY], tel[t::LEVEL]];
        if grid::live(tel) && at != self.sig {
            self.sig = at;
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }
}

/// A stepped parameter's name as Classic's controls name it: its label.
fn label_of(host: &dyn FxHost, key: &str) -> &'static str {
    host.spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key))
}

/// A pattern's name: the one it was given, or its slot's factory name.
pub(super) fn name_of(spec: &cantus_core::EffectSpec, lane: Lane, slot: usize) -> String {
    let pm = model::pattern_of(spec.lapsus.as_deref(), lane, slot);
    pm.name
        .as_deref()
        .unwrap_or_else(|| super::slot_name(lane, slot))
        .to_owned()
}

/// A lane's two voices on the screen and on the plate: the time amber, the level ice.
pub(super) fn voices(p: &LapsusInk, lane: Lane) -> (Color32, Color32, Color32) {
    match lane {
        Lane::Time => (p.amb, p.amb_hi, p.amber),
        Lane::Vol => (p.icev, p.icev_hi, p.ice),
    }
}

// ---- the face --------------------------------------------------------------------------

/// Everything the tape draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ls: &LapsusSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (the style a unit's frame hands its body may carry
    // a display's ground).
    let p = LapsusPal::pick(&LAPSUS_ROOMS, &crate::kit::tokens::current());
    st.tape.heard(tel, ui.input(|i| i.time));
    let mut hits = std::mem::take(&mut st.tape.hits);
    with_brush(&ui.painter_at(body), |b| {
        tp::case(b, &p, body);
        printed(b, &s, &m, &p);
    });
    let playing = super::playing(tel, ls);
    banks(host, st, ui, &s, &m, &p, ls, playing, &mut hits);
    // A pad clicked above plays its pattern from this frame on, while the transport rests.
    let playing = super::playing(tel, &cantus_engine::fx::lapsus::settings(host.spec()));
    super::tape_screen::screen(host, st, ui, &s, &m, &p, tel, playing, &mut hits);
    deck(host, st, ui, &s, &m, &p, playing, &mut hits);
    st.lanes = Some((hits.time, hits.level));
    st.pads = Some(hits.pads);
    st.tape.hits = hits;
}

/// What is printed on the case and the plates and does not move: the plates and their names,
/// the captions over the keys.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &LapsusInk) {
    for ((x, y, w, h), key) in [
        ((12.0, 46.0, 392.0, 500.0), "lapsus.card.bank"),
        ((414.0, 46.0, 754.0, 500.0), "lapsus.card.timeline"),
        ((12.0, 556.0, 392.0, 134.0), "lapsus.card.pattern"),
        ((414.0, 556.0, 190.0, 134.0), "lapsus.card.joins"),
        ((614.0, 556.0, 310.0, 134.0), "lapsus.card.notes"),
        ((934.0, 556.0, 234.0, 134.0), "lapsus.card.output"),
    ] {
        tp::plate(b, m, p, (x, y, w, h));
        tp::title(b, s, m, p, (x + 12.0, y + 22.0), w - 24.0, Src::Key(key));
    }
    // The deck 10 higher than the board (its plates from 556, the banks' and the screen's 10
    // shorter: they had that room spare under their words), its contents 8 higher, so the
    // last keys and wells stand 8–10 clear of the plates' foot; the first captions 4 nearer
    // their titles than the board's, one gap along the row with the knobs' names.
    for ((x, y, w), key) in [
        ((26.0, 598.0, 182.0), "lapsus.length"),
        ((222.0, 598.0, 168.0), "lapsus.draw"),
        ((26.0, 650.0, 182.0), "lapsus.grid"),
        ((222.0, 650.0, 168.0), "lapsus.edit"),
        ((622.0, 598.0, 140.0), "lapsus.each_note"),
    ] {
        tp::caption(b, s, m, p, (x, y), w, Src::Key(key));
    }
}

// ---- the banks -------------------------------------------------------------------------

/// The banks: the switch that chooses the bank the pads show, what each bank plays under it
/// (each its parameter's control: a click shows that bank, right-click learns it), the 36 pads
/// in their six named rows, the keyboard with its two ranges.
#[allow(clippy::too_many_arguments)]
fn banks(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    ls: &LapsusSettings,
    playing: Playing,
    hits: &mut Hits,
) {
    let labels = [Src::Key("lapsus.bank.time"), Src::Key("lapsus.bank.vol")];
    let row = Lamps {
        at: (24.0, 80.0, 368.0, 26.0),
        labels: &labels,
        chosen: Some(if st.bank == Lane::Time { 0 } else { 1 }),
        dis: &[],
        size: 12.0,
    };
    let got = tp::lamp_row(
        ui,
        s,
        m,
        p,
        &row,
        frame::tr("lapsus.bank.which"),
        None,
        true,
        &mut hits.bank,
    );
    if let Some(i) = got.clicked {
        st.bank = if i == 0 { Lane::Time } else { Lane::Vol };
    }
    // What each bank plays.
    for (j, l) in Lane::ALL.into_iter().enumerate() {
        let r = m.r(24.0 + 184.0 * j as f32, 113.0, 184.0, 18.0);
        hits.plays[j] = r;
        let resp = ui.interact(r, ui.id().with(("tape-plays", j)), Sense::click());
        let key = l.keys().0;
        let name = label_of(host, key);
        let learnt = super::super::controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !learnt {
            st.bank = l;
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, "", Caps::PARAM);
        }
    }
    let lane = st.bank;
    let (slot_key, _) = lane.keys();
    let knob = |host: &dyn FxHost| {
        let ls = cantus_engine::fx::lapsus::settings(host.spec());
        match lane {
            Lane::Time => ls.tslot,
            Lane::Vol => ls.vslot,
        }
    };
    let set = knob(&*host);
    let mut hover = None;
    // Clicks first: what is drawn is what is now set.
    for i in 0..model::SLOTS {
        let r = m.r(
            PAD_X + (i % 6) as f32 * (PAD + PAD_GAP),
            PAD_Y + (i / 6) as f32 * PAD_PITCH,
            PAD,
            PAD,
        );
        hits.pad[i] = r;
        let resp = ui.interact(r, ui.id().with(("tape-pad", lane as u8, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                i == playing.of(lane),
                super::slot_name(lane, i),
            )
        });
        if resp.clicked() && i != set {
            host.set(slot_key, i as f32, None);
        }
        // The factory's pattern back in this slot.
        if resp.secondary_clicked() {
            host.set_lapsus_pattern(lane, i as u8, None, None);
        }
        if resp.hovered() {
            hover = Some(i);
            hint::set_text(
                ui.ctx(),
                super::slot_name(lane, i),
                frame::tr("lapsus.pad_how"),
                Caps::NONE,
            );
        }
    }
    hits.pads = m.r(
        PAD_X,
        PAD_Y,
        6.0 * PAD + 5.0 * PAD_GAP,
        5.0 * PAD_PITCH + PAD,
    );
    hits.keys = m.r(24.0, 450.0, 368.0, 58.0);
    let set = knob(&*host);
    let spec = host.spec();
    let buf = &mut st.tape.buf;
    with_brush(ui.painter(), |b| {
        // The two playing names, the bank shown in full ink.
        for (j, l) in Lane::ALL.into_iter().enumerate() {
            let x = 24.0 + 184.0 * j as f32;
            let (_, _, plate) = voices(p, l);
            b.dot(m.p(x + 6.0, 122.0), 3.5 * m.k, plate);
            let sl = playing.of(l);
            buf.clear();
            let _ = write!(buf, "{} {}", sl + 1, name_of(spec, l, sl));
            let ink = if l == lane { p.label } else { p.dim };
            tp::sans(11.5, ink).put(
                b,
                s,
                m,
                (x + 14.0, 126.0),
                168.0,
                Align2::LEFT_CENTER,
                Src::Str(buf.as_str()),
            );
        }
        let rows = match lane {
            Lane::Time => super::bank::TROW_KEYS,
            Lane::Vol => super::bank::VROW_KEYS,
        };
        for (r, key) in rows.iter().enumerate() {
            tp::caps(11.0, p.dim, 0.06).put(
                b,
                s,
                m,
                (PAD_X - 8.0, PAD_Y + r as f32 * PAD_PITCH + 26.0),
                PAD_X - 22.0,
                Align2::RIGHT_CENTER,
                Src::Key(key),
            );
        }
        for i in 0..model::SLOTS {
            let pat = super::pattern_of(spec, lane, i);
            let look = PadLook {
                lit: i == playing.of(lane),
                set: i == set,
                hover: hover == Some(i),
            };
            let at = (
                PAD_X + (i % 6) as f32 * (PAD + PAD_GAP),
                PAD_Y + (i / 6) as f32 * PAD_PITCH,
            );
            pad(b, s, m, p, at, i, &pat, lane, look, buf);
        }
        keyboard(b, s, m, p, ls, playing, buf);
    });
}

/// How a pad is drawn this frame.
#[derive(Copy, Clone, Debug)]
struct PadLook {
    /// Its pattern plays.
    lit: bool,
    /// The slot knob chooses it (ringed when a note plays another).
    set: bool,
    hover: bool,
}

/// One pad (its corner at board `(x, y)`): a small screen with its curve (the time read down
/// from now, the level up), its number in the corner; the playing one lit with its lane's
/// frame.
#[allow(clippy::too_many_arguments)]
fn pad(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    (x, y): (f32, f32),
    i: usize,
    pat: &Pattern,
    lane: Lane,
    look: PadLook,
    buf: &mut String,
) {
    let k = m.k;
    let (col, hi, _) = voices(p, lane);
    let r = b.snap_rect(m.r(x, y, PAD, PAD));
    let ground = if look.lit {
        mix(p.vfd, col, 0.12)
    } else {
        p.vfd
    };
    b.rrect(r, 3.0 * k, Fill::Solid(ground));
    if look.lit && p.glow > 0.0 {
        b.rrect_stroke(r.expand(2.0 * k), 4.0 * k, 3.0 * k, with_alpha(col, 0.25));
    }
    let (edge, w) = if look.lit {
        (col, 1.6)
    } else if look.set {
        (with_alpha(p.v_ink, 0.7), 1.0)
    } else if look.hover {
        (p.v_dim, 1.0)
    } else {
        (p.vgrid_hi, 1.0)
    };
    b.rrect_stroke(r, 3.0 * k, w * k, edge);
    buf.clear();
    let _ = write!(buf, "{}", i + 1);
    let words = tp::mono(11.0, if look.lit { hi } else { p.v_dim });
    words.put(
        b,
        s,
        m,
        (x + 4.0, y + 12.0),
        PAD - 8.0,
        Align2::LEFT_CENTER,
        Src::Str(buf.as_str()),
    );
    // The curve, 5 points in from the sides and the foot, under the number.
    const N: usize = 41;
    let (x0, x1) = (r.left() + 5.0 * k, r.right() - 5.0 * k);
    let (y0, y1) = (r.top() + 16.0 * k, r.bottom() - 5.0 * k);
    let mut pts = [Pos2::ZERO; N];
    for (j, q) in pts.iter_mut().enumerate() {
        let u = j as f64 / (N - 1) as f64;
        let v = pat.curve.at(u.min(0.999_999), shape_at).clamp(0.0, 1.0) as f32;
        let x = x0 + (x1 - x0) * u as f32;
        q.x = x;
        q.y = match lane {
            Lane::Time => y0 + (y1 - y0) * v,
            Lane::Vol => y1 - (y1 - y0) * v,
        };
    }
    let c = if look.lit { hi } else { with_alpha(col, 0.85) };
    b.polyline(&pts, 1.4 * k, c);
}

/// The keyboard that plays both banks (board `(24, 450, 368, 58)`): the two playing keys lit
/// (the volume's in the deeper ice, the time's amber), each bank's 36 notes a bar under the keys
/// in its colour, named under it.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    ls: &LapsusSettings,
    playing: Playing,
    buf: &mut String,
) {
    let (x, y, w, h) = (24.0, 450.0, 368.0, 58.0);
    let k = m.k;
    let n = model::SLOTS as u8;
    let black = |q: u8| matches!(q % 12, 1 | 3 | 6 | 8 | 10);
    let mut lo = ls.tkey.min(ls.vkey);
    if black(lo) {
        lo -= 1;
    }
    let mut hi = ls.tkey.max(ls.vkey).saturating_add(n - 1).min(127);
    if black(hi) {
        hi += 1;
    }
    let whites = (lo..=hi).filter(|q| !black(*q)).count().max(1);
    let kw = w / whites as f32;
    // Each key's left edge (board).
    let mut xs = [0.0f32; 128];
    let mut wx = x;
    for q in lo..=hi {
        if black(q) {
            xs[q as usize] = xs[q as usize - 1] + kw * 0.66;
        } else {
            xs[q as usize] = wx;
            wx += kw;
        }
    }
    let lit = |q: u8| {
        if q == ls.vkey.saturating_add(playing.vol as u8) {
            Some(p.key_lit)
        } else if q == ls.tkey.saturating_add(playing.time as u8) {
            Some(p.amb)
        } else {
            None
        }
    };
    let (white, ebony) = (s.t.key_white, s.t.key_black);
    for q in (lo..=hi).filter(|q| !black(*q)) {
        let r = b.snap_rect(m.r(xs[q as usize], y, kw - 0.8, h));
        b.rrect(r, 1.5 * k, Fill::Solid(lit(q).unwrap_or(white)));
        b.rrect_stroke(r, 1.5 * k, 0.6 * k, ebony);
    }
    for q in (lo..=hi).filter(|q| black(*q)) {
        let r = b.snap_rect(m.r(xs[q as usize], y, kw * 0.62, h * 0.62));
        b.rrect(r, k, Fill::Solid(lit(q).unwrap_or(ebony)));
    }
    // The two ranges under the keys, named left to right; a name that would meet the one
    // before it waits until it ends.
    let mut ranges = [
        (ls.vkey, "lapsus.bank.vol", p.ice),
        (ls.tkey, "lapsus.bank.time", p.amber),
    ];
    ranges.sort_by_key(|r| r.0);
    let ctx = b.ctx().clone();
    let mut free = x;
    for (i, (first, key, c)) in ranges.into_iter().enumerate() {
        let last = first.saturating_add(n - 1).min(127);
        let xa = xs[first as usize];
        let xb = xs[last as usize] + if black(last) { kw * 0.62 } else { kw };
        b.rrect(m.r(xa, y + h + 4.0, xb - xa - 1.0, 4.0), k, Fill::Solid(c));
        buf.clear();
        buf.push_str(frame::tr(key));
        buf.push(' ');
        super::note_pill(f32::from(first), buf);
        buf.push('\u{2013}');
        super::note_pill(f32::from(last), buf);
        let words = tp::sans(11.5, p.label);
        let tw = tp::text_w(&ctx, s, m, &words, Src::Str(buf.as_str()));
        let at = (xa + 13.0).max(free);
        let end = if i == 0 {
            // Room up to the other range's name, or the plate's edge.
            let next = (xs[ranges[1].0 as usize] + 13.0).max(at + tw + 16.0);
            next - 16.0
        } else {
            x + w
        };
        b.dot(m.p(at - 8.0, y + h + 21.0), 3.5 * k, c);
        words.put(
            b,
            s,
            m,
            (at, y + h + 25.0),
            (end - at).max(20.0),
            Align2::LEFT_CENTER,
            Src::Str(buf.as_str()),
        );
        free = at + tw.min(end - at) + 24.0;
    }
}

// ---- the deck --------------------------------------------------------------------------

/// The deck's knobs: the joins, the two banks' first notes, the output (their wells 4 clear
/// of their plates' foot).
pub(super) const DECK: [Kn; 7] = [
    Kn {
        key: "xfade",
        cx: 466.0,
        top: 588.0,
        ww: 60.0,
        half: 40.0,
        pill: tp::ms,
    },
    Kn {
        key: "smooth",
        cx: 554.0,
        top: 588.0,
        ww: 60.0,
        half: 40.0,
        pill: tp::ms,
    },
    Kn {
        key: "tkey",
        cx: 804.0,
        top: 588.0,
        ww: 48.0,
        half: 38.0,
        pill: tp::note,
    },
    Kn {
        key: "vkey",
        cx: 882.0,
        top: 588.0,
        ww: 48.0,
        half: 38.0,
        pill: tp::note,
    },
    Kn {
        key: "ahead",
        cx: 978.0,
        top: 588.0,
        ww: 56.0,
        half: 36.0,
        pill: tp::ms,
    },
    Kn {
        key: "mix",
        cx: 1051.0,
        top: 588.0,
        ww: 56.0,
        half: 36.0,
        pill: tp::pct,
    },
    Kn {
        key: "out",
        cx: 1124.0,
        top: 588.0,
        ww: 56.0,
        half: 36.0,
        pill: tp::db,
    },
];

/// The deck: the pattern shown (its length, the tool, the pencil's grid, Copy and Paste), the
/// joins, the notes (what a note does, Restart on note, the first notes), the output.
#[allow(clippy::too_many_arguments)]
fn deck(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    playing: Playing,
    hits: &mut Hits,
) {
    let lane = st.bank;
    let slot = playing.of(lane);
    let pm = model::pattern_of(host.spec().lapsus.as_deref(), lane, slot).clone();
    let lens = ["\u{bc}", "\u{bd}", "1", "2", "4"].map(Src::Str);
    let row = Lamps {
        at: (24.0, 608.0, 186.0, 24.0),
        labels: &lens,
        chosen: Some((pm.len as usize).min(LEN_KEYS.len() - 1)),
        dis: &[],
        size: 12.0,
    };
    let name = frame::tr("lapsus.length");
    if let Some(i) = tp::lamp_row(ui, s, m, p, &row, name, None, true, &mut hits.len).clicked {
        edit::set_len(host, lane, slot, i as u8);
    }
    let tools = [
        Src::Key("lapsus.tool.points"),
        Src::Key("lapsus.tool.pencil"),
    ];
    let row = Lamps {
        at: (220.0, 608.0, 172.0, 24.0),
        labels: &tools,
        chosen: Some(st.tool.min(1)),
        dis: &[],
        size: 11.5,
    };
    let name = frame::tr("lapsus.draw");
    if let Some(i) = tp::lamp_row(ui, s, m, p, &row, name, None, true, &mut hits.tool).clicked {
        st.tool = i;
    }
    let grids = GRIDS.map(|(g, _)| Src::Str(g));
    let row = Lamps {
        at: (24.0, 656.0, 186.0, 24.0),
        labels: &grids,
        chosen: Some(st.grid.min(GRIDS.len() - 1)),
        dis: &[],
        size: 11.5,
    };
    let name = frame::tr("lapsus.grid");
    if let Some(i) = tp::lamp_row(ui, s, m, p, &row, name, None, true, &mut hits.grid).clicked {
        st.grid = i;
    }
    // Actions, not a choice: Paste dimmed until a pattern is copied.
    let edits = [Src::Key("lapsus.edit.copy"), Src::Key("lapsus.edit.paste")];
    let dis = [false, st.clip.is_none()];
    let row = Lamps {
        at: (220.0, 656.0, 172.0, 24.0),
        labels: &edits,
        chosen: None,
        dis: &dis,
        size: 11.5,
    };
    let name = frame::tr("lapsus.edit");
    let got = tp::lamp_row(ui, s, m, p, &row, name, None, false, &mut hits.edit);
    match got.clicked {
        Some(0) => st.clip = Some(pm.clone()),
        Some(1) => {
            if let Some(c) = st.clip.clone() {
                host.set_lapsus_pattern(lane, slot as u8, Some(c), None);
            }
        }
        _ => {}
    }
    match got.hover {
        Some(1) if st.clip.is_none() => hint::set_text(
            ui.ctx(),
            frame::tr("lapsus.edit.paste"),
            frame::tr("lapsus.edit.paste.idle"),
            Caps::NONE,
        ),
        Some(i) => hint::set_text(
            ui.ctx(),
            frame::tr(["lapsus.edit.copy", "lapsus.edit.paste"][i.min(1)]),
            "",
            Caps::NONE,
        ),
        None => {}
    }
    notes(host, ui, s, m, p, hits);
    for (i, kn) in DECK.iter().enumerate() {
        hits.knobs[i] = tp::cell(host, ui, s, m, p, kn);
    }
}

/// What a note does (Off, Switch, Hold) and Restart on note: the parameters' keys, each
/// learnt by right-click as Classic's are.
fn notes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    hits: &mut Hits,
) {
    // «Hold» in the face's own word (Spanish «Retiene»: «Mantiene» leaves «Cambia» no room
    // at larger text sizes); the row 6 nearer the plate's edge than the board's 626.
    let modes = [
        Src::Key("lapsus.notes.0"),
        Src::Key("lapsus.notes.1"),
        Src::Key("face.lapsus.hold"),
    ];
    let now = host.spec().get("notes").round().clamp(0.0, 2.0) as usize;
    let row = Lamps {
        at: (620.0, 608.0, 142.0, 24.0),
        labels: &modes,
        chosen: Some(now),
        dis: &[],
        size: 11.5,
    };
    let name = label_of(host, "notes");
    // Cast so the reborrow's trait-object lifetime is its own, not the host's: it ends here.
    let learn = Some((&mut *host as &mut dyn FxHost, "notes"));
    let got = tp::lamp_row(ui, s, m, p, &row, name, learn, true, &mut hits.notes);
    if let Some(i) = got.clicked {
        if i != now {
            host.set("notes", i as f32, None);
        }
    }
    // Restart on note: a switch, lit while on.
    let on = host.spec().get("retrig") >= 0.5;
    let (x, y, w, h) = (620.0, 656.0, 142.0, 24.0);
    let r = m.r(x, y, w, h);
    hits.retrig = r;
    let name = label_of(host, "retrig");
    let resp = ui.interact(r, ui.id().with("tape-retrig"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = super::super::controls::stepped_offer(ui, s, host, "retrig", name, &resp);
    if resp.clicked() && !learnt {
        host.set("retrig", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, "", Caps::PARAM);
    }
    let on = host.spec().get("retrig") >= 0.5;
    let word = [Src::Key("fx.lapsus.retrig")];
    let row = Lamps {
        at: (x, y, w, h),
        labels: &word,
        chosen: on.then_some(0),
        dis: &[],
        size: 11.5,
    };
    let hover = resp.hovered().then_some(0);
    with_brush(ui.painter(), |b| tp::lamps(b, s, m, p, &row, hover));
}
