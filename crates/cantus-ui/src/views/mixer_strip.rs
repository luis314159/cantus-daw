//! One strip on the desk — and the master, a group's separator, the `+` — painted with
//! the kit and sensed control by control, only while it is on screen.
//!
//! Every control follows the house rules (`widgets::knob`, `widgets::fader`): 200 px of
//! drag for the whole travel, Shift for fine control, a double-click resets, the arrows
//! move it while it has keyboard focus (and are claimed, so they do not also nudge the
//! notes), and the wheel moves it **only with Ctrl held** (ADR 0024 §6). Each writes the
//! hint bar's line while hovered.

use super::desk::Item;
use super::layout::{Fit, Row, WidthMode};
use super::look::{self, W};
use super::menu::Menu;
use super::rows::{self, Col};
use super::width::Step;
use super::{in_selection, DeskPrefs, Geo, MixerView, Renaming};
use crate::app::CantusApp;
use crate::kit::color::{ensure_contrast, mix, with_alpha};
use crate::kit::glyph_mixer::{Ink, MGlyph};
use crate::kit::hint::{self, Caps};
use crate::kit::meter;
use crate::kit::text::{self, Elide, Policy};
use crate::kit::{light, Brush, Fill, Style, Tok};
use cantus_core::{StripId, MIN_GAIN_DB};
use egui::{
    pos2, vec2, Align2, Color32, EventFilter, Id, Key, Modifiers, Rect, Response, Sense, Ui,
};
use std::fmt::Write as _;

/// A drag this long covers a control's whole travel.
const TRAVEL_PX: f32 = 200.0;
/// Shift: a fifth of the distance.
const FINE: f32 = 0.2;

/// What every strip of a frame shares.
pub(super) struct Pass<'a> {
    pub s: &'a Style,
    pub fit: &'a Fit,
    /// The screen y of the top of the first row.
    pub y0: f32,
    /// Where strips are visible: nothing is sensed outside it.
    pub clip: Rect,
    /// egui's frame time: the meters' clock.
    pub now: f64,
    pub prefs: DeskPrefs,
    pub wave: bool,
    pub mods: Modifiers,
    /// The mixer's colours (round 39, des-mixer).
    pub pal: super::look::Pal,
    /// The strip whose destinations light (option C): under the pointer, else selected.
    pub lit: Option<StripId>,
    /// r51:auto — the width the strips are drawn at (ADR 0199).
    pub step: Step,
    /// An empty place is being drawn: its number and what acts on it, 32 points wide.
    pub thin: bool,
    /// Its rows, on a desk of docked Large strips ([`Fit::of_place`]).
    place: Option<Fit>,
    /// The strips are on their way to that width: the slot the one being drawn has.
    pub slot: Option<Rect>,
    moving: bool,
}

impl<'a> Pass<'a> {
    pub fn new(
        s: &'a Style,
        fit: &'a Fit,
        geo: &Geo,
        ui: &Ui,
        prefs: DeskPrefs,
        wave: bool,
    ) -> Pass<'a> {
        let (now, mods) = ui.input(|i| (i.time, i.modifiers));
        Pass {
            s,
            fit,
            y0: geo.y0,
            clip: geo.rows,
            now,
            prefs,
            wave,
            mods,
            pal: super::look::Pal::of(s),
            lit: None,
            step: geo.step,
            thin: false,
            place: geo.step.beside().then(|| fit.of_place()),
            slot: None,
            moving: geo.moving,
        }
    }

    /// A row's screen span.
    pub(super) fn row(&self, r: Row) -> Option<(f32, f32)> {
        let fit = self.place.as_ref().filter(|_| self.thin);
        fit.unwrap_or(self.fit)
            .row(r)
            .map(|(a, z)| (self.y0 + a, self.y0 + z))
    }

    pub(super) fn mid(&self, r: Row) -> Option<f32> {
        self.row(r).map(|(a, z)| (a + z) * 0.5)
    }

    /// The strip's whole height on screen.
    pub(super) fn body(&self, x: f32, w: f32) -> Rect {
        Rect::from_min_max(pos2(x, self.y0), pos2(x + w, self.y0 + self.fit.height))
    }

    /// The parts the strip is drawn with.
    pub(super) fn mode(&self) -> WidthMode {
        if self.thin {
            WidthMode::Compact
        } else {
            self.step.parts()
        }
    }

    /// r51:auto — the sound and the sends stand beside this strip's fader.
    pub(super) fn beside(&self) -> bool {
        self.step.beside() && !self.thin
    }

    /// r51:auto — its layout's roomier width.
    pub(super) fn roomy(&self) -> bool {
        self.step.roomy() && !self.thin
    }

    /// r51:auto — a Compact strip with the room to set its name across.
    pub(super) fn across(&self) -> bool {
        self.step == Step::CompactRoomy && !self.thin
    }

    /// r51:auto — a Wide strip with the room for its polarity keys at the knob's sides.
    pub(super) fn flank(&self) -> bool {
        self.step == Step::WideRoomy && !self.thin
    }

    /// How wide the column at `x` shows: `w`, and while the strips narrow, the slot it still
    /// has.
    pub(super) fn slot_w(&self, x: f32, w: f32) -> f32 {
        self.slot.map_or(w, |r| (r.right() - x).max(w))
    }
}

/// r51:auto — a docked Large's fader column: as wide as the Wide strip whose parts it has;
/// the master's.
pub(super) const MIX: f32 = 62.0;
pub(super) const MIX_MASTER: f32 = 80.0;

/// r51:auto — where the mix's rows go in a column and where the sound's and the sends' do:
/// the same place, but beside each other in a docked Large.
pub(super) fn columns(pass: &Pass, c: &Col) -> (Col, Col) {
    if !pass.beside() {
        return (*c, *c);
    }
    let (mix_x, mix_w, side_x, side_w) = if c.master {
        (0.0, MIX_MASTER, 72.0, c.w - 77.0)
    } else {
        let core = pass.step.core();
        let mix_x = core * 0.5 + 1.0 - MIX * 0.5;
        (mix_x, MIX, core - 1.0, c.w - core - 5.0)
    };
    let part = |x: f32, w: f32| Col {
        x: c.x + x,
        w,
        ..*c
    };
    (part(mix_x, mix_w), part(side_x, side_w))
}

/// r51:auto — one column of the desk in its slot, `w` wide at `x`. While the strips are on
/// their way to a new width each is drawn at it, cut to the slot it has so far; at rest this
/// is `draw` alone.
pub(super) fn slot(
    v: &mut MixerView,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    x: f32,
    w: f32,
    draw: impl FnOnce(&mut MixerView, &mut Ui, &mut Brush, &mut Pass),
) {
    if !pass.moving {
        draw(v, ui, b, pass);
        return;
    }
    let clip = pass.clip;
    let own = Rect::from_min_max(pos2(x, clip.top()), pos2(x + w, clip.bottom()));
    b.flush(&ui.painter().with_clip_rect(clip));
    pass.clip = clip.intersect(own);
    pass.slot = Some(own);
    draw(v, ui, b, pass);
    let painter = ui.painter().with_clip_rect(pass.clip);
    b.flush(&painter);
    super::head::paint_kinds(&mut v.kind_icons, &painter);
    pass.clip = clip;
    pass.slot = None;
}

/// r51:auto — whether a value is being typed on the desk (its field open this pass or the
/// last).
pub(super) fn typing(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(typing_id()))
        .is_some_and(|p| p + 1 >= now)
}

fn typing_id() -> Id {
    Id::new("mixer-typing")
}

/// The parts of a strip that are sensed, for their ids.
#[derive(Copy, Clone, Debug, Hash)]
pub(super) enum Part {
    Head,
    Meter,
    Peak,
    Mute,
    Solo,
    Monitor, // r50:desk
    Pan,
    Fader,
    Phase,
    Swap,
    Mono,
    Width,
    Eq(u8),
    Fx,
    Rec,
    Send,
    // Round 25.
    Chain,
    Output,
    SendRow(u8),
    SendAdd,
    Port,
    /// r46:input-well - the input well's arm dot and its well (ADR 0176 §5).
    WellArm,
    Well,
}

/// The desk's controls, as tests and tools name them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Control {
    /// The number cell and the name.
    Head,
    Meter,
    Mute,
    Solo,
    /// r50:desk — the headphones, where a track with an audio input feeds the strip.
    Monitor,
    Pan,
    Fader,
    Phase,
    Swap,
    Mono,
    Width,
    /// The low (0), mid (1) or high (2) EQ bar.
    Eq(u8),
    Fx,
    Record,
    /// The sends row: an arrow, a send knob, or the selected strip's route.
    Send,
    /// The chain in one line (Extra large, round 25).
    Chain,
    /// The output chip (Wide and up, round 25).
    Output,
    /// The strip's own send row `n` (0-based; Extra large, round 25).
    SendRow(u8),
    /// The "+ Send" row after the last send (Extra large, round 25).
    SendAdd,
    /// The strip's port in the cable band (round 25).
    Port,
}

impl Control {
    pub(super) fn part(self) -> Part {
        match self {
            Control::Head => Part::Head,
            Control::Meter => Part::Meter,
            Control::Mute => Part::Mute,
            Control::Solo => Part::Solo,
            Control::Monitor => Part::Monitor,
            Control::Pan => Part::Pan,
            Control::Fader => Part::Fader,
            Control::Phase => Part::Phase,
            Control::Swap => Part::Swap,
            Control::Mono => Part::Mono,
            Control::Width => Part::Width,
            Control::Eq(i) => Part::Eq(i),
            Control::Fx => Part::Fx,
            Control::Record => Part::Rec,
            Control::Send => Part::Send,
            Control::Chain => Part::Chain,
            Control::Output => Part::Output,
            Control::SendRow(n) => Part::SendRow(n),
            Control::SendAdd => Part::SendAdd,
            Control::Port => Part::Port,
        }
    }
}

pub(super) fn pid(strip: Option<StripId>, part: Part) -> Id {
    Id::new(("mixer-strip", strip.map(|s| s.0), part))
}

/// Sense `rect` (clipped to where strips show); `None` when none of it shows.
pub(super) fn sense(ui: &Ui, pass: &Pass, rect: Rect, id: Id, sense: Sense) -> Option<Response> {
    let r = rect.intersect(pass.clip);
    (r.width() > 0.5 && r.height() > 0.5).then(|| ui.interact(r, id, sense))
}

/// A control's keyboard: claim the arrows while focused, and return the steps pressed
/// (up/right positive).
pub(super) fn arrows(ui: &Ui, resp: &Response) -> i32 {
    if !resp.has_focus() {
        return 0;
    }
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            resp.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            },
        )
    });
    crate::widgets::claim_arrow_keys(ui.ctx(), resp.id);
    ui.input(|i| {
        (i.num_presses(Key::ArrowUp) + i.num_presses(Key::ArrowRight)) as i32
            - (i.num_presses(Key::ArrowDown) + i.num_presses(Key::ArrowLeft)) as i32
    })
}

/// A knob's gestures on a position (0…1): drag, Ctrl+wheel, arrows, double-click to
/// `default`. Returns the new position when it moved. `drags` false while a drag is a
/// modulation's depth (Alt, or a modulator mapping): only the drag is left out, as in the
/// kit's `Param` (review 2).
pub(super) fn knob_input(
    v: &MixerView,
    ui: &Ui,
    pass: &Pass,
    resp: &Response,
    pos: f32,
    default: f32,
    drags: bool,
) -> Option<f32> {
    let fine = if pass.mods.shift { FINE } else { 1.0 };
    let mut p = pos;
    if resp.dragged() && drags {
        let d = resp.drag_delta();
        p += (d.x - d.y) * fine / TRAVEL_PX;
    }
    if resp.hovered() && pass.mods.command && v.ctrl_notches != 0.0 {
        p += v.ctrl_notches * 0.02 * fine;
    }
    let steps = arrows(ui, resp);
    if steps != 0 {
        p += steps as f32 * if fine < 1.0 { 0.001 } else { 0.01 };
    }
    if resp.double_clicked() {
        p = default;
    }
    let p = p.clamp(0.0, 1.0);
    ((p - pos).abs() > f32::EPSILON).then_some(p)
}

/// "−6.0 dB", "−∞ dB", "+1.5 dB" into `b`.
pub(super) fn write_db(b: &mut String, db: f32, unit: bool) {
    if db <= MIN_GAIN_DB {
        b.push_str("\u{2212}\u{221e}");
    } else if db < -0.05 {
        let _ = write!(b, "\u{2212}{:.1}", -db);
    } else {
        let _ = write!(b, "{:+.1}", db.max(0.0));
    }
    if unit {
        b.push_str(" dB");
    }
}

/// "C", "L30", "R25".
/// A desk control's typed value (round 43, `polish`; the second sweep): `ask` (a Ctrl+click,
/// ⌘ on a Mac — [`ctrl_click`]) opens a field over `at`, on the pass after the click (in its
/// own pass the click would take the keyboard back), prefilled with `current`. The words
/// set, if any.
pub(super) fn desk_typed(
    ui: &mut Ui,
    resp: &Response,
    ask: bool,
    at: Rect,
    s: &crate::kit::Style,
    current: &dyn Fn(&mut String),
) -> Option<String> {
    let out = crate::views::fx::controls::typed_after_ask(ui, resp, ask, at, s, current);
    if ask || crate::views::fx::controls::typing_open(ui, resp) {
        // r51:auto — the strips keep their width under an open field.
        let now = ui.ctx().cumulative_pass_nr();
        ui.ctx().data_mut(|d| d.insert_temp(typing_id(), now));
    }
    out
}

/// A Ctrl+click (⌘+click on a Mac): on the desk's knobs and faders, a typed value.
pub(super) fn ctrl_click(resp: &Response, pass: &Pass) -> bool {
    resp.clicked() && pass.mods.command
}

/// A send's level as typed, in dB (`-6`, `−6 dB`, `0`; `-inf`, `−∞` or `off` is silence): a
/// share of the signal, at most unity (0 dB).
pub(super) fn parse_send(words: &str) -> Option<f32> {
    crate::kit::typed_value::send_level(words)
}

/// A pan as typed: `L30`, `30 L`, `-30` (left), `R15`, `15` (right), `C` or `0` (centre),
/// in per cent of the way to the side.
pub(super) fn parse_pan(words: &str) -> Option<f32> {
    crate::kit::typed_value::pan(words)
}

pub(super) fn write_pan(b: &mut String, pan: f32) {
    if pan.abs() < 0.005 {
        b.push('C');
    } else if pan < 0.0 {
        let _ = write!(b, "{}{:.0}", crate::i18n::side_left(), -pan * 100.0);
    } else {
        let _ = write!(b, "{}{:.0}", crate::i18n::side_right(), pan * 100.0);
    }
}

/// Draw one desk item.
#[allow(clippy::too_many_arguments)]
pub(super) fn item(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    item: Item,
    x: f32,
    w: f32,
) {
    match item {
        // r40:tymp-ui — a group's mark is its band now: before it, as after every band, a gap.
        Item::Separator(_) | Item::Gap => super::group::gap(b, pass, x, w),
        Item::Place(id, index) => {
            v.laid_out += 1;
            pass.thin = true;
            strip(v, app, ui, b, pass, id, index, x, w);
            pass.thin = false;
        }
        Item::Strip(id, index) => {
            v.laid_out += 1;
            // r51:auto — on its way to a new width, drawn at it.
            let w = if pass.moving { pass.step.pitch() } else { w };
            // r40:tymp-ui — a folded family's strip stands for its outputs.
            if super::group::folded(v, app, ui, b, pass, index, x, w) {
                return;
            }
            strip(v, app, ui, b, pass, id, index, x, w);
        }
        // r48:desk — the empty strips at the desk's end, as one column.
        Item::Fold { first, count } => fold_column(v, ui, b, pass, first, count, x, w),
    }
}

/// r48:desk — the column the desk's unused strips fold into (the owner's board 4, *Empty
/// strips: fold*): their numbers, and a key with how many; a click unfolds them.
#[allow(clippy::too_many_arguments)]
fn fold_column(
    v: &mut MixerView,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &Pass,
    first: usize,
    count: usize,
    x: f32,
    w: f32,
) {
    let s = pass.s;
    let p = pass.pal.strip(s, None, false);
    let body = pass.body(x, w);
    look::body(b, body, &p, Some(p.surface));
    look::joint(b, s, body);
    let Some((na, _)) = pass.row(Row::Number) else {
        return;
    };
    let resp = ui.interact(
        body.intersect(pass.clip),
        egui::Id::new("mixer-fold-empty"),
        Sense::click(),
    );
    let cx = x + (w - 1.0) * 0.5;
    let mut buf = std::mem::take(&mut v.buf);
    buf.clear();
    let _ = write!(buf, "{}\u{2013}{}", first + 1, first + count);
    look::say(
        b,
        s,
        &buf,
        cx,
        na + 13.0,
        Align2::CENTER_BOTTOM,
        w,
        10.0,
        W::Regular,
        p.ink3,
    );
    let key = Rect::from_min_size(pos2(x + 3.0, na + 24.0), vec2(w - 7.0, 40.0));
    let (edge, ink) = if resp.hovered() {
        (p.ink1, p.ink1)
    } else {
        (s.t.edge, p.ink2)
    };
    look::key_box(b, b.snap_rect(key), edge);
    buf.clear();
    let _ = write!(buf, "+ {count}");
    look::say(
        b,
        s,
        &buf,
        cx,
        key.top() + 17.0,
        Align2::CENTER_BOTTOM,
        w,
        11.0,
        W::Regular,
        ink,
    );
    look::say(
        b,
        s,
        &v.words.fold_more,
        cx,
        key.top() + 33.0,
        Align2::CENTER_BOTTOM,
        w,
        9.0,
        W::Regular,
        ink,
    );
    v.buf = buf;
    if resp.hovered() {
        hint::set_text(ui.ctx(), &v.words.fold_tip, "", Caps::NONE);
    }
    if resp.clicked() {
        v.desk.unfolded = true;
    }
}

/// The values a strip shows, copied out of the project so its controls can issue commands
/// while the strip is painted.
#[derive(Copy, Clone, Debug)]
pub(super) struct Snap {
    pub(super) id: StripId,
    pub(super) index: usize,
    pub(super) gain: f32,
    pub(super) pan: f32,
    pub(super) width: f32,
    pub(super) phase: bool,
    pub(super) swap: bool,
    pub(super) muted: bool,
    pub(super) soloed: bool,
    pub(super) eq: [f32; 3],
    pub(super) output: Option<StripId>,
}

impl Snap {
    /// The master's values in a strip's shape, for the parts they share.
    pub(super) fn master(m: &cantus_core::Master) -> Snap {
        Snap {
            id: StripId::MASTER,
            index: usize::MAX,
            gain: m.gain_db,
            pan: m.pan,
            width: m.width,
            phase: m.phase_invert,
            swap: false,
            muted: false,
            soloed: false,
            eq: [0.0; 3],
            output: None,
        }
    }
}

pub(super) fn snap(app: &CantusApp, index: usize) -> Option<Snap> {
    let s = app.project().strips.get(index)?;
    let mut eq = [0.0; 3];
    for (i, band) in s.eq.bands.iter().take(3).enumerate() {
        eq[i] = band.gain_db;
    }
    // An automated fader, pan or width shows what its clip gives it (ADR 0027).
    let auto = |t: cantus_core::AutoTarget, own: f32| {
        app.automated_value_where(|x| *x == t)
            .flatten()
            .unwrap_or(own)
    };
    Some(Snap {
        id: s.id,
        index,
        gain: auto(cantus_core::AutoTarget::StripGain(s.id), s.gain_db),
        pan: auto(cantus_core::AutoTarget::StripPan(s.id), s.pan),
        width: auto(cantus_core::AutoTarget::StripWidth(s.id), s.width),
        phase: s.phase_invert,
        swap: s.swap_channels,
        muted: s.muted,
        soloed: s.soloed,
        eq,
        output: s.output,
    })
}

/// The colour a strip wears, clamped to the safe band.
pub(super) fn strip_color(v: &MixerView, s: &Style, index: usize) -> Option<Color32> {
    v.desk
        .info(index)
        .and_then(|i| i.color)
        .map(|c| crate::kit::color::track_mark(crate::theme::track_color(c), &s.t))
}

/// Select on a click, FL's way: Ctrl adds or takes out, Shift selects the run from the
/// selected strip, a plain click selects this one.
pub(super) fn click_select(app: &mut CantusApp, id: StripId, mods: Modifiers) {
    if mods.command {
        app.toggle_strip_selected(id);
    } else if mods.shift {
        let p = app.project();
        let (Some(from), Some(to)) = (
            app.selected_strip.and_then(|s| p.strip_index(s)),
            p.strip_index(id),
        ) else {
            app.select_strip(id);
            return;
        };
        let run: Vec<StripId> = p.strips[from.min(to)..=from.max(to)]
            .iter()
            .map(|s| s.id)
            .collect();
        app.select_strip(id);
        app.selected_strips = run;
    } else {
        app.select_strip(id);
    }
}

/// Grabbing a control of a strip outside the selection selects it; inside a
/// multi-selection it keeps the selection, so the faders move together.
pub(super) fn touch(app: &mut CantusApp, id: StripId, resp: &Response) {
    if (resp.drag_started() || resp.clicked()) && !in_selection(app, id) {
        app.select_strip(id);
    }
}

#[allow(clippy::too_many_arguments)]
fn strip(
    v: &mut MixerView,
    app: &mut CantusApp,
    ui: &mut Ui,
    b: &mut Brush,
    pass: &mut Pass,
    id: StripId,
    index: usize,
    x: f32,
    w: f32,
) {
    let Some(sn) = snap(app, index).filter(|s| s.id == id) else {
        return;
    };
    // Round 43, `polish` (the look plan, step 2): the strips are one slab, butted, a 1-px
    // joint between them (were cards 2 pt apart, r 3) — FL's desk reads as one console.
    let bw = w;
    let selected = app.selected_strip == Some(id);
    let chosen = in_selection(app, id);
    let hue = v
        .desk
        .info(index)
        .and_then(|i| i.color)
        .map(crate::theme::track_color);
    let vca = v.desk.vca_marks.get(index).is_some_and(|m| m.is_vca);
    let silenced = v.desk.silenced.get(index).copied().unwrap_or(false);
    let frozen = crate::views::freeze_view::held(app).strips.contains(&id);
    let empty = pass.thin || (!vca && v.desk.unused(index));
    // r48:desk — the strip's own palette (ADR 0184 §4): its body in its colour, as strongly
    // as *Track colour* says, lifted when chosen, every ink read on it. Put back below.
    let desk_pal = pass.pal;
    let p = desk_pal.strip(pass.s, hue.filter(|_| !empty && !vca), chosen);
    pass.pal = p;
    let shown = pass.slot_w(x, bw);
    let body = pass.body(x, shown);
    b.register(body, "mixer_strip", STRIP_TOKENS, &[]);
    look::body(b, body, &p, Some(p.surface));
    look::joint(b, pass.s, body);
    // Round 43, `polish` (the look plan): the head is the strip's colour tile — where the
    // user's colour lives.
    let tile = head_tile(
        &p,
        pass,
        hue,
        selected,
        sn.muted || silenced,
        empty,
        vca,
        x,
        shown,
    );
    if let Some((r, c)) = tile {
        b.rect(b.snap_rect(r), Fill::Solid(c));
    }
    if !empty && tile.is_none() && !super::head::bright() {
        let stripe = if vca {
            None
        } else {
            let k = if selected {
                1.0
            } else if sn.muted || silenced {
                0.32
            } else if p.dark {
                0.72
            } else {
                0.70
            };
            Some(hue.map_or(p.ink4, |h| p.stripe(h, k))) // r39:fix2 — 3:1 on paper
        };
        match stripe {
            Some(c) => look::stripe(b, body, c),
            None => {
                // A VCA has no colour of its own: two hairlines.
                for dy in [0.0, 2.0] {
                    b.rect(
                        b.snap_rect(Rect::from_min_size(body.min + vec2(0.0, dy), vec2(bw, 1.0))),
                        Fill::Solid(p.ink3),
                    );
                }
            }
        }
    }
    // The column as a drop target while a drag is on (round 25).
    let target = super::drag::target(v, app, ui, Some(id), body);
    super::cables::column_hatch(b, pass.s, body, target);
    let c = Col {
        x,
        w: bw,
        tile: tile.map(|t| t.1),
        sn,
        master: false,
        selected,
        chosen,
        hue,
        dim: sn.muted || silenced,
        frozen,
        vca,
        empty,
        hot: ui.rect_contains_pointer(body.intersect(pass.clip)),
        head_hot: pass.row(Row::Number).is_some_and(|(a, z)| {
            let head = Rect::from_min_max(pos2(x, a), pos2(x + bw, z));
            ui.rect_contains_pointer(head.intersect(pass.clip))
        }),
    };
    head(v, app, ui, b, pass, &c);
    routed_tick(app, b, pass, &c);
    rows::arm(v, app, ui, b, pass, &c);
    rows::input_well(app, ui, b, pass, &c); // r46:input-well
                                            // The chosen strip's outline: a point of the highlight round its body (the owner's board
                                            // 4; the accent is here alone, its body its own colour lifted).
    if chosen && !empty {
        let px = b.px();
        let r = b.snap_rect(body);
        let r = Rect::from_min_max(r.min, pos2(r.right() - px, r.bottom()));
        look::outline(b, r, p.accent);
    }
    // A keyed insert's key under the pointer lights the strip it listens to.
    if v.key_shown == Some(id) {
        b.rrect_stroke(b.snap_rect(body).shrink(b.px() * 0.5), 3.0, b.px(), p.ink2);
    }
    // r51:auto — the mix, and beside it in a docked Large the sound and the sends.
    let (mix, side) = columns(pass, &c);
    if empty {
        // Its number, a groove, its socket (des-mixer) — and the places that act on it
        // quietly there: the inserts' `+`, the sends' `+`, the Route-here plate.
        if let (Some((a, _)), Some((_, z))) = (pass.row(Row::Pan), pass.row(Row::MuteSolo)) {
            let plate = Rect::from_min_max(pos2(x + 3.0, a), pos2(x + bw - 3.0, z));
            super::routehere::plate(v, app, ui, b, pass, id, plate);
        }
        rows::inserts(v, app, ui, b, pass, &side);
        rows::fader(v, app, ui, b, pass, &mix);
        rows::sends(v, app, ui, b, pass, &side);
        super::parts::sends_row(v, app, ui, b, pass, &sn, mix.x, mix.w);
        pass.pal = desk_pal;
        return;
    }
    if !vca {
        rows::inserts(v, app, ui, b, pass, &side);
        rows::eq(v, app, ui, b, pass, &side);
        if !pass.flank() {
            rows::polarity(v, app, ui, b, pass, &mix);
        }
    }
    rows::pan(v, app, ui, b, pass, &mix);
    if !vca && pass.flank() {
        // On the knob's plate, so after it.
        rows::polarity(v, app, ui, b, pass, &mix);
    }
    rows::msr(v, app, ui, b, pass, &mix);
    rows::fader(v, app, ui, b, pass, &mix);
    rows::level(v, ui, b, pass, &mix);
    rows::sends(v, app, ui, b, pass, &side);
    rows::output(v, app, ui, b, pass, &side);
    super::parts::sends_row(v, app, ui, b, pass, &sn, mix.x, mix.w);
    if frozen {
        // The sound block is a render: hatched, cold, still readable.
        let top = pass.row(Row::Chain).map(|r| r.0);
        let end = pass
            .row(Row::PhaseSwap)
            .filter(|_| !pass.beside() && !pass.flank())
            .or(pass.row(Row::Eq))
            .or(pass.row(Row::Chain))
            .map(|r| r.1);
        if let (Some(a), Some(z)) = (top, end) {
            let (x, bw) = (side.x, side.w);
            let r = Rect::from_min_max(pos2(x + 1.0, a - 2.0), pos2(x + bw - 1.0, z + 2.0));
            look::hatch(b, r.intersect(pass.clip), &p);
        }
    }
    pass.pal = desk_pal;
}

/// r48:desk — a strip that plays into the chosen one, by its output or a send: two points of
/// the highlight under its head (the owner's boards 3 and 4).
fn routed_tick(app: &CantusApp, b: &mut Brush, pass: &Pass, c: &Col) {
    let Some(sel) = app.selected_strip.filter(|s| *s != c.sn.id) else {
        return;
    };
    let goes = c.sn.output == Some(sel)
        || app
            .project()
            .strip(c.sn.id)
            .is_some_and(|st| st.sends.iter().any(|x| x.to == sel && x.enabled));
    if !goes {
        return;
    }
    let Some((na, nz)) = pass.row(Row::Number) else {
        return;
    };
    let (y, dx) = match (pass.mode(), super::head::bright()) {
        (WidthMode::Compact, true) => (na + super::layout::HEAD_BAND_COMPACT + 1.0, 3.0),
        (_, true) => (na + super::layout::HEAD_BAND + 1.0, 4.0),
        (_, false) => (nz + 1.0, 4.0),
    };
    let r = Rect::from_min_size(pos2(c.x + dx, y), vec2(c.w - 2.0 * dx - 1.0, 2.0));
    let ink = crate::kit::color::ensure_contrast(pass.pal.accent, pass.pal.surface, 3.0);
    b.rrect(b.snap_rect(r), 1.0, Fill::Solid(ink));
}

/// The head's colour tile (round 43, `polish`, the look plan): the user's colour over the
/// head — the number and the name (Compact: the number) — at 55 % over the desk's base,
/// 78 % on the selected strip, 30 % while muted or silenced; none on an empty strip, a VCA
/// or a strip without a colour. Its rect and colour.
#[allow(clippy::too_many_arguments)]
pub(super) fn head_tile(
    p: &look::Pal,
    pass: &Pass,
    hue: Option<Color32>,
    selected: bool,
    dim: bool,
    empty: bool,
    vca: bool,
    x: f32,
    bw: f32,
) -> Option<(Rect, Color32)> {
    let h = hue.filter(|_| !empty && !vca)?;
    let (na, nz) = pass.row(Row::Number)?;
    if super::head::bright() {
        // r48:desk — the bright band (ADR 0184, boards 3 and 4).
        let band = bright_h(pass);
        let r = Rect::from_min_max(pos2(x, na), pos2(x + bw - 1.0, na + band));
        return Some((r, super::head::bright_band(pass.s, h).0));
    }
    let bottom = if pass.mode() == WidthMode::Compact {
        (na + 19.0).min(nz)
    } else if super::head::name_off_tile() {
        // r45:looks — Number band (ADR 0177 §2): the colour behind the number only.
        (na + super::head::BAND).min(nz)
    } else {
        nz
    };
    let r = Rect::from_min_max(pos2(x, na), pos2(x + bw - 1.0, bottom));
    // r45:looks — Equal weight (the default), Number band or Classic (ADR 0177 §2).
    Some((r, super::head::tile_colour(p, h, selected, dim)))
}

/// r48:desk — a bright head's height in this width mode (an empty place's is its
/// neighbours', so the numbers read as one row).
fn bright_h(pass: &Pass) -> f32 {
    if pass.step.parts() == WidthMode::Compact {
        super::layout::HEAD_BAND_COMPACT
    } else {
        super::layout::HEAD_BAND
    }
}

/// The tokens a strip's body paints with (its parts register their own).
const STRIP_TOKENS: &[Tok] = &[Tok::Strip, Tok::StripSelected, Tok::Text, Tok::Label];

/// The head (number and name; Large its kind): one zone that selects, renames
/// (double-click), drags the strip along the desk and opens its menu (right-click).
/// Wide and Large: the number Regular 10 ink 3 over the name Regular 12 (13), Medium when
/// selected; a name too wide at 11 takes both lines after the number; then the ellipsis.
/// Compact: the number, and the name up the strip. A return wears its hook, a frozen strip
/// its snowflake, a VCA its tag; a strip a VCA holds, "VCA 1" after its number.
fn head(v: &mut MixerView, app: &mut CantusApp, ui: &mut Ui, b: &mut Brush, pass: &Pass, c: &Col) {
    let s = pass.s;
    let p = pass.pal;
    let Some((na, nz)) = pass.row(Row::Number) else {
        return;
    };
    let sn = c.sn;
    let (x, bw) = (c.x, c.w);
    let cx = c.cx();
    let zone = Rect::from_min_max(pos2(x, na), pos2(x + bw, nz));
    let resp = sense(ui, pass, zone, pid(Some(sn.id), Part::Head), Sense::click());
    if let Some(r) = &resp {
        super::drag::source(v, app, ui, r, super::drag::Source::Strip(sn.id));
    }
    let hot = resp.as_ref().is_some_and(|r| r.hovered());
    if hot && !c.selected {
        b.rrect(
            b.snap_rect(zone),
            3.0,
            Fill::Solid(with_alpha(p.ink1, 0.04)),
        );
    }
    let renaming = matches!(v.rename, Some((Renaming::Strip(r), _)) if r == sn.id);
    if renaming {
        v.rename_at = Some(zone);
    }
    let mode = pass.mode();
    let name = v.desk.name(app, sn.index);
    let glyph = v.desk.info(sn.index).and_then(|i| i.head_icon()); // r45:looks
    let name_ink = if c.empty {
        p.ink4
    } else if c.dim {
        p.ink3
    } else {
        p.ink1
    };
    // On the colour tile the head's words keep 4.5:1 (Compact's name runs up the body).
    let on_tile = |ink: Color32| c.tile.map_or(ink, |t| ensure_contrast(ink, t, 4.5));
    // r45:looks — under Number band the name sits on the strip's ground, off the colour.
    let name_ink = if mode == WidthMode::Compact || super::head::name_off_tile() {
        name_ink
    } else {
        on_tile(name_ink)
    };
    let weight = if c.selected { W::Medium } else { W::Regular };
    let mark = v.desk.vca_marks.get(sn.index).copied().unwrap_or_default();
    let returns = v.desk.sends_in.get(sn.index).copied().unwrap_or(0) > 0
        && app
            .project()
            .strip(sn.id)
            .is_some_and(|st| st.sends.is_empty());
    v.buf.clear();
    let _ = write!(v.buf, "{}", sn.index + 1);
    let num = std::mem::take(&mut v.buf);
    // An empty strip's number is the quietest on the desk and still read: it is where a
    // route lands (round 44's review: 2.34:1, and 1.66:1 past the "+").
    let num_ink = if c.empty {
        crate::kit::color::ensure_contrast_all(p.ink4, &[p.empty, p.surface, p.base], 4.5)
    } else {
        on_tile(p.ink2)
    };
    if super::head::bright() {
        let words = Words {
            num: &num,
            name,
            glyph,
            mark,
            returns,
            renaming,
            armed: {
                let mut on = app.project().tracks_on_strip(sn.id).peekable();
                on.peek().is_some() && on.all(|t| t.armed)
            },
        };
        bright_head(v, b, ui, pass, c, zone, words);
    } else if mode == WidthMode::Compact {
        look::say(
            b,
            s,
            &num,
            cx,
            na + 14.0,
            Align2::CENTER_BOTTOM,
            bw,
            10.0,
            W::Regular,
            num_ink,
        );
        if c.vca {
            look::say(
                b,
                s,
                "VCA",
                cx,
                na + 26.0,
                Align2::CENTER_BOTTOM,
                bw,
                8.0,
                W::SemiBold,
                p.ink2,
            );
        }
        if c.frozen {
            look::glyph(
                b,
                s,
                pos2(cx, na + 28.0),
                12.0,
                MGlyph::Freeze,
                Ink::Solid(p.accent),
                p.surface,
            );
        }
        // The track's own icon (12 under the number and the arm dot, above the name).
        let iconed = !c.empty && !c.vca && glyph.is_some() && !pass.across();
        if let Some(g) = glyph.filter(|_| iconed) {
            let at = Rect::from_center_size(pos2(cx, na + 41.0), vec2(12.0, 12.0));
            head_icon(v, b, pass, c, g, at, None);
        }
        if pass.across() {
            // r51:auto — with room, the name across under the number.
            if let Some(g) = glyph.filter(|g| chosen_icon(g) && !c.empty && !c.vca && !c.frozen) {
                let at = Rect::from_center_size(pos2(cx - 15.0, na + 10.0), vec2(12.0, 12.0));
                head_icon(v, b, pass, c, g, at, None);
            }
            if !renaming && !name.is_empty() && !c.empty {
                let size = fitting(ui, s, name, weight, bw - 4.0);
                look::say(
                    b,
                    s,
                    name,
                    cx,
                    na + if c.vca || c.frozen { 36.0 } else { 32.0 },
                    Align2::CENTER_BOTTOM,
                    bw - 4.0,
                    size,
                    weight,
                    name_ink,
                );
            }
        } else if !renaming && !name.is_empty() && !c.empty {
            let room = (nz - na) - if iconed { 53.0 } else { 26.0 };
            let (t, k) = look::words(name, 12.0, weight, name_ink, s.tk());
            let t = t
                .align(Align2::CENTER_BOTTOM)
                .policy(Policy::Rotate90(Elide::End));
            let nr = Rect::from_min_max(pos2(cx - 8.0, nz - 4.0 - room), pos2(cx + 8.0, nz - 4.0));
            let _ = text::paint(b, nr, &t, k);
        }
    } else {
        let ny = na + 15.0;
        let room = bw - 6.0;
        let size = if mode == WidthMode::Xl { 13.0 } else { 12.0 };
        let ctx = ui.ctx().clone();
        let fits = |sz: f32| look::width_of(&ctx, s, name, sz, weight) <= room;
        // Round 43 (two reviews: "10 Bus de / batería" broke the row's number-over-name
        // pattern): a name that fits its own line at 10 pt keeps the pattern, set a step
        // smaller; only a longer one splits over two lines behind its number.
        let size = if !fits(size) && !fits(11.0) && fits(10.0) {
            10.0
        } else {
            size
        };
        let wraps = !c.vca && !name.is_empty() && !fits(11.0) && !fits(10.0) && name.contains(' ');
        // The track's own icon (ADR 0113 §4; the icons sheet: 14 before the name, the two
        // centred as one group). A name that would not fit beside it keeps its room and
        // the icon goes beside the number; a name on two lines takes it before its second.
        let glyph = glyph.filter(|_| !c.vca && !c.empty && !renaming && !name.is_empty());
        let beside = |sz: f32| look::width_of(&ctx, s, name, sz, weight) <= room - ICON - 3.0;
        let icon_at = match glyph {
            None => IconAt::None,
            Some(_) if wraps => IconAt::LineTwo,
            Some(_) if beside(size) => IconAt::Name(size),
            Some(_) if beside(size - 1.0) => IconAt::Name(size - 1.0),
            Some(_) if mark.governed == 0 => IconAt::Number,
            Some(_) => IconAt::None,
        };
        if mark.governed > 0 && !c.vca {
            // "2 VCA 1": the number and the VCA's tag, one centred group.
            let tag = &v.words.vca;
            let nw = look::width_of(&ctx, s, &num, 10.0, W::Regular);
            let tw = look::width_of(&ctx, s, tag, 9.0, W::SemiBold);
            let gx = cx - (nw + 4.0 + tw) * 0.5;
            look::say(
                b,
                s,
                &num,
                gx,
                ny,
                Align2::LEFT_BOTTOM,
                nw + 2.0,
                10.0,
                W::Regular,
                num_ink,
            );
            look::say(
                b,
                s,
                tag,
                gx + nw + 4.0,
                ny,
                Align2::LEFT_BOTTOM,
                tw + 2.0,
                9.0,
                W::SemiBold,
                p.ink2,
            );
        } else if let (IconAt::Number, Some(g)) = (icon_at, glyph) {
            // The number and the icon, one centred group.
            let nw = look::width_of(&ctx, s, &num, 10.0, W::Regular);
            let gx = cx - (nw + 3.0 + ICON) * 0.5;
            look::say(
                b,
                s,
                &num,
                gx,
                ny,
                Align2::LEFT_BOTTOM,
                nw + 2.0,
                10.0,
                W::Regular,
                num_ink,
            );
            let at = Rect::from_center_size(
                pos2(gx + nw + 3.0 + ICON * 0.5, ny - 3.6),
                vec2(ICON, ICON),
            );
            head_icon(v, b, pass, c, g, at, None);
        } else if !wraps {
            look::say(
                b,
                s,
                &num,
                cx,
                ny,
                Align2::CENTER_BOTTOM,
                room,
                10.0,
                W::Regular,
                num_ink,
            );
        }
        if returns {
            look::glyph(
                b,
                s,
                pos2(x + 9.0, ny - 3.5),
                12.0,
                MGlyph::Ret,
                Ink::Solid(p.ink3),
                p.surface,
            );
        }
        if c.frozen {
            look::glyph(
                b,
                s,
                pos2(x + bw - 9.0, ny - 3.5),
                12.0,
                MGlyph::Freeze,
                Ink::Solid(p.accent),
                p.surface,
            );
        }
        if c.vca {
            look::say(
                b,
                s,
                &v.words.vca,
                x + 5.0,
                ny,
                Align2::LEFT_BOTTOM,
                24.0,
                9.0,
                W::SemiBold,
                p.ink2,
            );
        }
        if !renaming && !c.empty {
            if wraps {
                // Two lines: the number leads the first.
                let nw = look::width_of(&ctx, s, &num, 10.0, W::Regular);
                let mut split = 0;
                for (i, ch) in name.char_indices() {
                    if ch == ' ' {
                        let w = look::width_of(&ctx, s, &name[..i], 11.0, weight);
                        if nw + 3.0 + w <= room || split == 0 {
                            split = i;
                        }
                    }
                }
                let (l1, l2) = (&name[..split], name[split..].trim_start());
                let w1 = look::width_of(&ctx, s, l1, 11.0, weight).min(room - nw - 3.0);
                let gx = cx - (nw + 3.0 + w1) * 0.5;
                look::say(
                    b,
                    s,
                    &num,
                    gx,
                    ny,
                    Align2::LEFT_BOTTOM,
                    nw + 2.0,
                    10.0,
                    W::Regular,
                    num_ink,
                );
                look::say(
                    b,
                    s,
                    l1,
                    gx + nw + 3.0,
                    ny,
                    Align2::LEFT_BOTTOM,
                    room - nw - 3.0,
                    11.0,
                    weight,
                    name_ink,
                );
                let w2 = look::width_of(&ctx, s, l2, 11.0, weight);
                match glyph {
                    Some(g) if w2 <= room - ICON - 3.0 => {
                        let gx = cx - (ICON + 3.0 + w2) * 0.5;
                        let at = Rect::from_center_size(
                            pos2(gx + ICON * 0.5, ny + 14.0 - 4.0),
                            vec2(ICON, ICON),
                        );
                        head_icon(v, b, pass, c, g, at, None);
                        look::say(
                            b,
                            s,
                            l2,
                            gx + ICON + 3.0,
                            ny + 14.0,
                            Align2::LEFT_BOTTOM,
                            w2 + 2.0,
                            11.0,
                            weight,
                            name_ink,
                        );
                    }
                    _ => {
                        look::say(
                            b,
                            s,
                            l2,
                            cx,
                            ny + 14.0,
                            Align2::CENTER_BOTTOM,
                            room,
                            11.0,
                            weight,
                            name_ink,
                        );
                    }
                }
            } else {
                let base = na + if mode == WidthMode::Xl { 31.0 } else { 30.0 };
                match (icon_at, glyph) {
                    (IconAt::Name(sz), Some(g)) => {
                        let nw = look::width_of(&ctx, s, name, sz, weight);
                        let gx = cx - (ICON + 3.0 + nw) * 0.5;
                        let at = Rect::from_center_size(
                            pos2(gx + ICON * 0.5, base - sz * 0.36),
                            vec2(ICON, ICON),
                        );
                        head_icon(v, b, pass, c, g, at, None);
                        look::say(
                            b,
                            s,
                            name,
                            gx + ICON + 3.0,
                            base,
                            Align2::LEFT_BOTTOM,
                            nw + 2.0,
                            sz,
                            weight,
                            name_ink,
                        );
                    }
                    _ => {
                        let sz = if fits(size) { size } else { size - 1.0 };
                        look::say(
                            b,
                            s,
                            name,
                            cx,
                            base,
                            Align2::CENTER_BOTTOM,
                            room,
                            sz,
                            weight,
                            name_ink,
                        );
                    }
                }
            }
            if mode == WidthMode::Xl {
                let mut kind = std::mem::take(&mut v.hint_buf);
                kind.clear();
                kind_of(v, c, mark, returns, &mut kind);
                look::say(
                    b,
                    s,
                    &kind,
                    cx,
                    na + 42.0,
                    Align2::CENTER_BOTTOM,
                    room,
                    10.0,
                    W::Regular,
                    p.ink3,
                );
                v.hint_buf = kind;
            }
        }
    }
    v.buf = num;
    let Some(resp) = resp else {
        return;
    };
    if resp.hovered() {
        v.hint_buf.clear();
        let _ = write!(v.hint_buf, "{} {}", v.words.name, sn.index + 1);
        hint::set_text(
            ui.ctx(),
            &v.hint_buf,
            name,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let resp = resp.on_hover_ui(|ui| {
        ui.label(crate::routing_actions::feeders_text(app.project(), sn.id));
        let vcas = super::vca_ui::names(app.project(), sn.id); // r36:mix
        if !vcas.is_empty() {
            ui.label(crate::i18n::tf("mix.vca.follows", &[("names", &vcas)])); // r36:mix
        }
    });
    if resp.double_clicked() {
        let own = app
            .project()
            .strip(sn.id)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        v.rename = Some((Renaming::Strip(sn.id), own));
    } else if resp.clicked() {
        click_select(app, sn.id, pass.mods);
    }
    if resp.secondary_clicked() {
        let at = resp.interact_pointer_pos().unwrap_or(zone.left_bottom());
        crate::quick_devices::warm(app); // r39:ux-b — the recent effects it lists
        v.popups.open(Menu::Strip(sn.id), at);
    }
}

/// r51:auto — the largest of a name's sizes at which it fits `room`.
fn fitting(ui: &Ui, s: &Style, name: &str, weight: W, room: f32) -> f32 {
    [12.0, 11.0, 10.0]
        .into_iter()
        .find(|z| look::width_of(ui.ctx(), s, name, *z, weight) <= room)
        .unwrap_or(10.0)
}

/// r51:auto — an icon the user chose, not the one its instrument implies.
fn chosen_icon(g: &super::desk::HeadIcon) -> bool {
    matches!(g, super::desk::HeadIcon::Glyph(_))
}

/// What a bright head says.
struct Words<'a> {
    num: &'a str,
    name: &'a str,
    glyph: Option<super::desk::HeadIcon>,
    mark: super::vca_ui::VcaMark,
    returns: bool,
    renaming: bool,
    armed: bool,
}

/// r48:desk — a head as the owner's boards 3 and 4 draw it (ADR 0184): a bright band in the
/// strip's colour, its number and its name on it in dark ink; at its end what the strip is
/// (frozen, a return, under a VCA) or the record dot (`rows::arm`). Compact: the number on
/// the band and, where the desk is tall enough, the icon and the name up the strip. An empty
/// strip: its number alone.
#[allow(clippy::too_many_arguments)]
fn bright_head(
    v: &mut MixerView,
    b: &mut Brush,
    ui: &Ui,
    pass: &Pass,
    c: &Col,
    zone: Rect,
    w: Words<'_>,
) {
    let (s, p, mode) = (pass.s, pass.pal, pass.mode());
    let compact = mode == WidthMode::Compact;
    let (x, bw) = (c.x, c.w);
    let band = Rect::from_min_size(zone.min, vec2(bw - 1.0, bright_h(pass)));
    let base = band.center().y + 4.0;
    if c.empty {
        look::say(
            b,
            s,
            w.num,
            band.center().x,
            base,
            Align2::CENTER_BOTTOM,
            bw,
            10.0,
            W::Regular,
            p.ink3,
        );
        return;
    }
    let (fill, ink) = match c.hue.filter(|_| !c.vca) {
        Some(h) => super::head::bright_band(s, h),
        None => {
            let f = s.t.header_cell;
            (f, ensure_contrast(p.ink1, f, 4.5))
        }
    };
    if c.tile.is_none() {
        b.rect(b.snap_rect(band), Fill::Solid(fill));
    }
    let frozen = |b: &mut Brush, at: egui::Pos2, ink: Color32, on: Color32| {
        look::glyph(b, s, at, 12.0, MGlyph::Freeze, Ink::Solid(ink), on);
    };
    if pass.across() {
        // r51:auto — Compact with room (46 pt): the number and what the strip is on the band,
        // the name across under it.
        let cx = band.center().x;
        look::say(
            b,
            s,
            w.num,
            cx,
            base,
            Align2::CENTER_BOTTOM,
            bw,
            9.0,
            W::SemiBold,
            ink,
        );
        if c.vca {
            look::say(
                b,
                s,
                "VCA",
                band.right() - 2.0,
                base,
                Align2::RIGHT_BOTTOM,
                20.0,
                7.0,
                W::SemiBold,
                ink,
            );
        } else if c.frozen {
            frozen(b, pos2(x + 8.0, band.center().y), ink, fill);
        } else if let Some(g) = w.glyph.filter(chosen_icon) {
            let at = Rect::from_center_size(pos2(x + 8.0, band.center().y), vec2(12.0, 12.0));
            head_icon(v, b, pass, c, g, at, Some((ink, fill)));
        }
        if !w.renaming && !w.name.is_empty() {
            let weight = if c.selected { W::Medium } else { W::Regular };
            let room = bw - 4.0;
            let size = fitting(ui, s, w.name, weight, room);
            look::say(
                b,
                s,
                w.name,
                cx,
                zone.bottom() - 4.0,
                Align2::CENTER_BOTTOM,
                room,
                size,
                weight,
                p.ink1,
            );
        }
        return;
    }
    if compact {
        look::say(
            b,
            s,
            w.num,
            band.center().x,
            base,
            Align2::CENTER_BOTTOM,
            bw,
            9.0,
            W::SemiBold,
            ink,
        );
        let mut y = band.bottom() + 6.0;
        if v.desk.armable.get(c.sn.index).copied().unwrap_or(false) {
            y = band.bottom() + rows::ARM_BELOW;
        }
        // The rest of the head, where the desk is tall enough to have it.
        let room = zone.bottom() - y;
        if room < 30.0 {
            return;
        }
        let cx = band.center().x;
        if c.vca {
            look::say(
                b,
                s,
                "VCA",
                cx,
                y + 8.0,
                Align2::CENTER_BOTTOM,
                bw,
                8.0,
                W::SemiBold,
                p.ink2,
            );
            y += 12.0;
        } else if c.frozen {
            frozen(b, pos2(cx, y + 6.0), p.accent, p.surface);
            y += 14.0;
        }
        let mut glyph = w.glyph.filter(|_| !c.vca && !c.frozen);
        let weight = if c.selected { W::Medium } else { W::Regular };
        let mut size = Some(12.0);
        if zone.height() < super::layout::HEAD_BAND_COMPACT + super::layout::NAME_FULL - 0.5 {
            // r49 — a short head: the name whole or not at all (*Percussion* read "Per…"),
            // a step smaller and then in the icon's place before it goes.
            let ctx = ui.ctx().clone();
            let room = zone.bottom() - y;
            let beside = room - if glyph.is_some() { 14.0 } else { 0.0 };
            let at = |room: f32| {
                [12.0, 11.0, 10.0]
                    .into_iter()
                    .find(|z| look::width_of(&ctx, s, w.name, *z, weight) <= room - 0.5)
            };
            size = at(beside);
            if size.is_none() {
                size = at(room);
                if size.is_some() {
                    glyph = None;
                }
            }
        }
        if let Some(g) = glyph {
            let at = Rect::from_center_size(pos2(cx, y + 6.0), vec2(12.0, 12.0));
            head_icon(v, b, pass, c, g, at, None);
            y += 14.0;
        }
        if let Some(size) = size.filter(|_| !w.renaming && !w.name.is_empty()) {
            let (t, k) = look::words(w.name, size, weight, p.ink1, s.tk());
            let t = t
                .align(Align2::CENTER_BOTTOM)
                .policy(Policy::Rotate90(Elide::End));
            let nr = Rect::from_min_max(pos2(cx - 8.0, y), pos2(cx + 8.0, zone.bottom()));
            let _ = text::paint(b, nr, &t, k);
        }
        return;
    }
    // The number, and what stands at the band's end.
    look::say(
        b,
        s,
        w.num,
        x + 3.0,
        base,
        Align2::LEFT_BOTTOM,
        24.0,
        9.0,
        W::SemiBold,
        ink,
    );
    let ctx = ui.ctx().clone();
    let mut right = band.right() - 3.0;
    let armed = w.armed;
    if armed {
        right -= 12.0;
    }
    let returns = w.returns && !armed && !c.frozen;
    // r51:theme — the name whole before the return's mark («Reverb» on a 62-pt strip): the
    // number takes no more than its own width, then the mark goes.
    let set = x + match w.num.len() {
        1 => 14.0,
        2 => 19.0,
        _ => 25.0,
    };
    let close = (x + 6.0 + look::width_of(&ctx, s, w.num, 9.0, W::SemiBold)).min(set);
    let name_w = look::width_of(&ctx, s, w.name, 10.0, W::Medium);
    let end = right
        - if c.frozen { 14.0 } else { 0.0 }
        - if c.vca || w.mark.governed > 0 {
            look::width_of(&ctx, s, &v.words.vca, 8.0, W::SemiBold) + 3.0
        } else {
            0.0
        };
    let (mut left, returns) =
        super::names::head_room(set, close, end, returns.then_some(14.0), name_w);
    if c.frozen {
        frozen(b, pos2(right - 6.0, band.center().y), ink, fill);
        right -= 14.0;
    } else if returns {
        look::glyph(
            b,
            s,
            pos2(right - 6.0, band.center().y),
            12.0,
            MGlyph::Ret,
            Ink::Solid(ink),
            fill,
        );
        right -= 14.0;
    }
    let tag = if c.vca || w.mark.governed > 0 {
        v.words.vca.as_str()
    } else {
        ""
    };
    if !tag.is_empty() {
        let tw = look::width_of(&ctx, s, tag, 8.0, W::SemiBold);
        look::say(
            b,
            s,
            tag,
            right,
            base,
            Align2::RIGHT_BOTTOM,
            tw + 2.0,
            8.0,
            W::SemiBold,
            ink,
        );
        right -= tw + 3.0;
    }
    if !w.renaming && !w.name.is_empty() {
        let weight = W::Medium;
        let width = |sz: f32| look::width_of(&ctx, s, w.name, sz, weight);
        // The track's icon: one the user chose, before the name or, where the name needs the
        // room, under the band's end; the one its instrument implies on a Large head alone
        // (and Compact's, over its name) — Wide says the name (the owner's board 4).
        if let Some(g) = w.glyph.filter(|_| !c.vca) {
            let chosen = matches!(g, super::desk::HeadIcon::Glyph(_));
            if (chosen || mode == WidthMode::Xl) && width(11.0) <= right - left - ICON - 3.0 {
                let at = Rect::from_center_size(
                    pos2(left + ICON * 0.5, band.center().y),
                    vec2(ICON, ICON),
                );
                head_icon(v, b, pass, c, g, at, Some((ink, fill)));
                left += ICON + 3.0;
            } else if chosen {
                let at = Rect::from_center_size(
                    pos2(
                        band.right() - ICON * 0.5 - 3.0,
                        band.bottom() + 5.0 + ICON * 0.5,
                    ),
                    vec2(ICON, ICON),
                );
                head_icon(v, b, pass, c, g, at, None);
            }
        }
        // r51:auto — a docked Large says what plays into it, at the band's end, where the name
        // leaves it the room whole.
        if pass.beside() {
            if let Some(who) = v.desk.player.get(c.sn.index).filter(|w| !w.is_empty()) {
                let pw = look::width_of(&ctx, s, who, 10.0, W::Regular);
                let end = right - 3.0;
                if left + width(12.0) + 10.0 + pw <= end && *who != w.name {
                    look::say(
                        b,
                        s,
                        who,
                        end,
                        base,
                        Align2::RIGHT_BOTTOM,
                        pw + 1.0,
                        10.0,
                        W::Regular,
                        ink,
                    );
                    right = end - pw - 6.0;
                }
            }
        }
        let room = right - left;
        let size = [12.0, 11.0, 10.0]
            .into_iter()
            .find(|z| width(*z) <= room)
            .unwrap_or(10.0);
        look::say(
            b,
            s,
            w.name,
            left,
            base,
            Align2::LEFT_BOTTOM,
            room,
            size,
            weight,
            ink,
        );
    }
    if mode == WidthMode::Xl {
        let mut kind = std::mem::take(&mut v.hint_buf);
        kind.clear();
        kind_of(v, c, w.mark, w.returns, &mut kind);
        look::say(
            b,
            s,
            &kind,
            x + 6.0,
            band.bottom() + 12.0,
            Align2::LEFT_BOTTOM,
            bw - 12.0,
            10.0,
            W::Regular,
            p.ink3,
        );
        v.hint_buf = kind;
    }
}

/// What a Large head says its strip is: how many strips a VCA holds, what a return or a bus
/// is fed by, or a track's.
fn kind_of(v: &MixerView, c: &Col, mark: super::vca_ui::VcaMark, returns: bool, out: &mut String) {
    let ins = v.desk.outputs_in.get(c.sn.index).copied().unwrap_or(0) as usize;
    let fed = v.desk.sends_in.get(c.sn.index).copied().unwrap_or(0) as usize;
    if c.vca {
        rows::fill_n(out, &v.words.strips_n, mark.members as usize);
    } else if returns {
        rows::fill_n(out, &v.words.kind_return, fed);
    } else if ins > 0 {
        rows::fill_n(out, &v.words.kind_bus, ins);
    } else {
        out.push_str(&v.words.kind_track);
    }
}

/// A track icon's side on a Wide or Large head (the icons sheet: 14 before the name).
const ICON: f32 = 14.0;

/// Where a Wide or Large head puts its track's icon.
#[derive(Copy, Clone, PartialEq)]
enum IconAt {
    None,
    /// Before the name, the name at this size.
    Name(f32),
    /// Beside the number (the name needs the head's whole width).
    Number,
    /// Before a two-line name's second line.
    LineTwo,
}

/// Paint the track's own icon `g` in `at`, in the strip's colour as the icons sheet inks
/// it (ADR 0113 §4): the colour itself when selected, toward ink 2 at rest, ink 4 when
/// muted; its second ink half-way to the head's ground.
fn head_icon(
    v: &mut MixerView,
    b: &mut Brush,
    pass: &Pass,
    c: &Col,
    g: super::desk::HeadIcon, // r45:looks — a chosen icon or the track's type's
    at: Rect,
    // r48:desk — the ink and the ground it is on, on a bright band.
    on: Option<(Color32, Color32)>,
) {
    let p = pass.pal;
    let hue = c.hue.unwrap_or(p.ink2);
    // (r48:desk — the palette is the strip's own.)
    let ground = on.map_or(p.surface, |o| o.1);
    let main = if let Some((ink, _)) = on {
        ink
    } else if c.dim {
        p.ink4
    } else if c.selected {
        hue
    } else {
        mix(hue, p.ink2, 0.35)
    };
    let g = match g {
        super::desk::HeadIcon::Glyph(g) => g,
        // r45:looks — the type's icon, drawn as the arrangement draws it, over the mesh
        // once the region is flushed (`MixerView::kind_icons`).
        super::desk::HeadIcon::Kind(k) => {
            // On the head's colour where the icon sits on it, else on the strip: 3:1.
            let on_tile = pass.row(Row::Number).is_some_and(|(na, _)| {
                let band = if super::head::bright() {
                    bright_h(pass)
                } else if pass.mode() == WidthMode::Compact {
                    19.0
                } else if super::head::name_off_tile() {
                    super::head::BAND
                } else {
                    f32::INFINITY
                };
                at.center().y < na + band
            });
            let under = c.tile.filter(|_| on_tile).unwrap_or(ground);
            let main = crate::kit::color::ensure_contrast(main, under, 3.0);
            v.kind_icons.push((at, k, main));
            v.icons_drawn.push((c.sn.id, at, super::head::kind_id(k)));
            return;
        }
    };
    let mut inks = crate::views::track_glyphs::inks(pass.s, main, ground);
    inks.second = mix(main, ground, 0.5);
    if crate::views::track_glyphs::paint_with(b, at, g, &inks) {
        v.icons_drawn.push((c.sn.id, at, g.id));
    }
}

/// The level under the pointer, in the hint bar.
pub(super) fn meter_hint(v: &mut MixerView, ui: &Ui, resp: &Response, mr: Rect) {
    if let Some(p) = resp.hover_pos() {
        let f = ((p.y - mr.top() - 8.0) / (mr.height() - 11.0).max(1.0)).clamp(0.0, 1.0);
        hint::set(ui.ctx(), &v.words.level, Caps::NONE, false, |b| {
            write!(b, "{:.1} dB", super::look::law::db_at(f).max(-96.0))
        });
    }
}

/// FL's meter-wave view: the recent level as bars across a sunken well, newest at the
/// bottom, as wide as it was loud.
pub(super) fn wave(
    b: &mut Brush,
    s: &Style,
    rect: Rect,
    w: Option<&super::meters::Wave>,
    _color: Option<Color32>,
) {
    let t = &s.t;
    b.register(rect, "meter_wave", meter::TOKENS, &[]);
    light::sunken(b, rect, 0.0, t.meter_well, 1.0, t.depth);
    let Some(w) = w else {
        return;
    };
    if w.is_empty() {
        return;
    }
    let n = w.len();
    let inner = rect.shrink(b.px() * 2.0);
    let dy = inner.height() / super::meters::WAVE_LEN as f32;
    let cx = inner.center().x;
    for i in 0..n {
        let db = w.get(i);
        if db <= meter::MIN_DB {
            continue;
        }
        let half = meter::pos_of_db(db) * inner.width() * 0.5;
        let y1 = inner.bottom() - (n - 1 - i) as f32 * dy;
        let c = if db >= 0.0 {
            t.meter_clip
        } else if db >= -6.0 {
            t.meter_high
        } else {
            t.meter_low
        };
        b.rect(
            Rect::from_min_max(pos2(cx - half, y1 - dy), pos2(cx + half, y1)),
            Fill::Solid(c),
        );
    }
}

/// A switch's tip: its name and whether it is on (the hint and the screen reader read it).
/// // r37:finish
pub(super) fn state_tip(name: &str, on: bool) -> String {
    let state = crate::i18n::t(if on { "kit.state.on" } else { "kit.state.off" });
    format!("{name}: {state}")
}

/// The rings a desk knob wears at most: a mini knob grows 3 pt per ring.
const DESK_RINGS: usize = 2;

/// A desk control's modulation (ADR 0057, review 1): its rings and where modulation has it
/// now, and what it does with a modulator's handle dropped on it or an Alt-drag (or any
/// drag while a modulator maps) — the depth of its route, not its value. The strip's and
/// the master's pan, fader and width all go through here.
pub(super) struct DeskMod {
    target: cantus_core::AutoTarget,
    offer: Option<crate::kit::automate::Offer>,
    rings: [(f32, egui::Color32); crate::views::modulator::MAX_RINGS],
    n: usize,
    pub live: Option<f32>,
}

impl DeskMod {
    pub(super) fn new(
        app: &CantusApp,
        target: cantus_core::AutoTarget,
        pos: f32,
        s: &crate::kit::Style,
    ) -> Self {
        let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
        let (m, n) = app.mod_offer(&target, pos, s, &mut rings);
        if crate::kit::automate::probe::noting_learn() {
            crate::kit::automate::probe::note_learn(&format!("desk:{target:?}"), m.learn.is_some());
        }
        let automated = app.is_automated(&target);
        DeskMod {
            target,
            offer: Some(crate::kit::automate::Offer {
                automated,
                typing: false,
                modulation: Some(m),
            }),
            rings,
            n,
            live: m.live,
        }
    }

    /// The modulators' rings, as many as a desk knob wears.
    pub(super) fn rings(&self) -> &[(f32, egui::Color32)] {
        &self.rings[..self.n.min(DESK_RINGS)]
    }

    /// What the control's response did of its modulation, answered; `true` while its
    /// drags are the depth's (the value must not move).
    pub(super) fn input(&self, app: &mut CantusApp, ui: &Ui, resp: &Response) -> bool {
        if let Some(c) = crate::kit::automate::modulation_choice(ui, resp, self.offer) {
            app.modulation_choice(&self.target, c, resp.rect);
        }
        crate::kit::automate::depth_drag(ui, self.offer)
    }

    /// r48:desk — what drives it, as its signs say it (a clip, a controller out of learn
    /// mode, a VCA): a calm knob paints them itself.
    pub(super) fn drivers(&self) -> crate::kit::automate::Drivers {
        let Some(o) = self.offer else {
            return Default::default();
        };
        let mut d = o.drivers();
        d.modulated = false;
        d.mapped &= !o.learn().is_some_and(|l| l.mode);
        d
    }

    /// While a modulator's handle is dragged over it, the outline that says it takes it.
    pub(super) fn paint_drop(
        &self,
        b: &mut Brush,
        ui: &Ui,
        resp: Option<&Response>,
        rect: Rect,
        s: &crate::kit::Style,
    ) {
        if crate::kit::automate::handle_in_flight(ui.ctx())
            && resp.is_some_and(|r| r.contains_pointer())
        {
            crate::kit::automate::drop_target(b, rect, s);
        }
        // The signs of what drives it (round 39, ADR 0109): a clip, a controller (round 29,
        // review 1 of ADR 0062: not in learn mode, whose outline says it), a VCA; its rings
        // and live mark are the modulators'.
        if self.offer.is_some() {
            crate::kit::automate::signs(b, rect, s, self.drivers());
        }
        if resp.is_some_and(|r| r.hovered()) {
            crate::kit::automate::hint_drive(ui.ctx(), self.offer);
        }
    }
}

#[cfg(test)]
mod typed_tests {
    use super::{parse_pan, parse_send};

    #[test]
    fn a_pan_reads_as_its_readout_writes_it() {
        let near = |w: &str, want: f32| {
            let got = parse_pan(w).unwrap_or_else(|| panic!("{w:?} read"));
            assert!((got - want).abs() < 1e-6, "{w:?}: {got} for {want}");
        };
        near("C", 0.0);
        near("c", 0.0);
        near("0", 0.0);
        near("L30", -0.3);
        near("30 L", -0.3);
        near("l 30", -0.3);
        near("R15", 0.15);
        near("15", 0.15);
        near("-15", -0.15);
        near("\u{2212}15", -0.15);
        near("R150", 1.0);
        near("L12,5", -0.125);
        assert_eq!(parse_pan("left"), None, "no number, no pan");
    }

    #[test]
    fn a_send_level_reads_in_decibels_and_stops_at_unity() {
        let db = cantus_core::db_to_linear;
        assert!((parse_send("-6").unwrap() - db(-6.0)).abs() < 1e-6);
        assert!((parse_send("\u{2212}6 dB").unwrap() - db(-6.0)).abs() < 1e-6);
        assert_eq!(parse_send("0"), Some(1.0));
        assert_eq!(parse_send("+3"), Some(1.0));
        assert_eq!(parse_send("-inf"), Some(0.0));
        assert_eq!(parse_send("\u{2212}\u{221e} dB"), Some(0.0));
        assert_eq!(parse_send("off"), Some(0.0));
        assert_eq!(parse_send("loud"), None);
    }
}
