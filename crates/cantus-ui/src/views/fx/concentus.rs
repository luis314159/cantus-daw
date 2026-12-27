//! Concentus's editor: the chorus (Juno, Dimension) (ADR 0055).
//!
//! The references (TAL-Chorus-LX and the Juno's own buttons, Roland's Dimension D and its
//! clones, FL's Fruity Chorus, Arturia's and Waves' ensembles) show buttons and knobs; none
//! shows what the voices do, and none says what happens in mono — the commonest complaint
//! about a wide chorus. Here every voice's delay is drawn over two cycles, and a **mono
//! check** reads the output's L/R correlation and how much level its mono sum loses, with a
//! verdict in words.
//!
//! Since round 49 (ADR 0190) the window is **a wheel** (`concentus_wheel.rs`): the delays go
//! round one large dial with Mix as its hub. The face it wore before — these cards — stays
//! as *Classic* in the ⋯ menu (`unit_views`: `{"concentus": "classic"}`).

use super::canvas::{self, Ink};
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::modfx::{self, LfoCard};
use super::unit_view::{self, face};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::{Role, Src, Text};
use crate::kit::{with_brush, Fill, Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::concentus::{Concentus, ConcentusSettings, Mode, T_CORR, T_MONO_DB};
use cantus_dsp::modfx_lfo::Shape;
use egui::{pos2, vec2, Align2, Rect};
use std::fmt::Write as _;

const KIND: EffectKind = EffectKind::Chorus;

/// The wheel, the face of round 49.
#[path = "concentus_wheel.rs"]
pub mod wheel;

/// The unit's name for its view preference (`settings.json`'s `unit_views`).
pub const VIEW_UNIT: &str = "concentus";
/// Its two faces: the wheel (the default) and the one before it.
pub const VIEWS: [(&str, &str); 2] = [
    ("wheel", "face.concentus.new"),
    (face::CLASSIC, "face.classic"),
];

/// Factory presets: a label key and the parameters it sets.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// The models' names and what each does, by index.
const MODE_KEYS: [&str; 8] = [
    "concentus.mode.0",
    "concentus.mode.1",
    "concentus.mode.2",
    "concentus.mode.3",
    "concentus.mode.4",
    "concentus.mode.5",
    "concentus.mode.6",
    "concentus.mode.7",
];
const MODE_WORDS: [&str; 8] = [
    "concentus.words.0",
    "concentus.words.1",
    "concentus.words.2",
    "concentus.words.3",
    "concentus.words.4",
    "concentus.words.5",
    "concentus.words.6",
    "concentus.words.7",
];

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    /// The display's top ("6.7 ms"), formatted when it changes.
    top: (f32, String),
    /// Where the voices' display was drawn last frame.
    pub display: Option<Rect>,
    /// The mono check's last seconds of correlation (round 44: the card's room shows how
    /// it moved, not bare ground).
    corr: CorrHistory,
    /// What the wheel remembers (round 49).
    pub wheel: wheel::State,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    view: Option<&'static str>,
    /// r51 faces8 (ADR 0106): the last readings the unit sent while it sounded — what the
    /// face shows while it is silent (held, nothing moving); `None` before it has sounded
    /// and while it is bypassed.
    heard: Option<cantus_engine::Telemetry>,
    /// Whether this frame's readings carry sound, in or out: only then does the history
    /// take a point.
    sounding: bool,
}

impl State {
    /// How many points the mono check's history holds (tests: it grows while the unit
    /// sounds and holds while it is silent or bypassed).
    pub fn history_len(&self) -> usize {
        self.corr.len
    }
}

/// Whether the unit's last block carried sound, in or out (silence is −200 dBFS; a tail
/// dies far under −150) — Flexus's rule.
fn sounding(t: &[f32; 64]) -> bool {
    use cantus_dsp::modfx_clock::tel;
    t[tel::BLOCKS] > 0.0 && (t[tel::IN_PEAK] > -150.0 || t[tel::OUT_PEAK] > -150.0)
}

/// The correlation over the last few seconds, a point every [`CorrHistory::STEP`] seconds:
/// a ring that never grows (the UI thread's frames allocate nothing for it).
#[derive(Debug)]
struct CorrHistory {
    points: [f32; CorrHistory::N],
    at: usize,
    len: usize,
    clock: f32,
}

impl CorrHistory {
    const N: usize = 120;
    const STEP: f32 = 0.05;

    fn push(&mut self, dt: f32, v: f32) {
        self.clock += dt;
        while self.clock >= Self::STEP {
            self.clock -= Self::STEP;
            self.points[self.at] = v;
            self.at = (self.at + 1) % Self::N;
            self.len = (self.len + 1).min(Self::N);
        }
    }

    /// The points from the oldest to the newest.
    fn iter(&self) -> impl Iterator<Item = f32> + '_ {
        let start = (self.at + Self::N - self.len) % Self::N;
        (0..self.len).map(move |i| self.points[(start + i) % Self::N])
    }
}

impl Default for CorrHistory {
    fn default() -> Self {
        CorrHistory {
            points: [0.0; Self::N],
            at: 0,
            len: 0,
            clock: 0.0,
        }
    }
}

pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.concentus);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(
        &mut DawHost::new(app, strip, effect, "concentus"),
        &mut st,
        ui,
    );
    // The face chosen is the user's for every Concentus, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(VIEW_UNIT, id);
    }
    app.fx.concentus = st;
    out
}

pub fn editor(host: &mut dyn FxHost, st: &mut State, ui: &mut egui::Ui) -> frame::Out {
    // r51 faces8: bypassed, the unit is a wire and does not run, and the engine keeps its
    // last block's numbers. Read on, they held the mono check's figures and verdict up and
    // drew the history flat for as long as the bypass lasted: nothing is read instead (ADR
    // 0106, displays stop at rest — Vinculum's way).
    let bypassed = host.bypassed() == Some(true);
    let raw = if bypassed {
        [0.0; cantus_engine::TELEMETRY_LEN]
    } else {
        host.telemetry()
    };
    // r51 faces8: nothing moves in silence (ADR 0106). A stopped song's units still run
    // their blocks and the free LFO turns on: the face reads the unit only while it sounds,
    // and shows what it last heard, held, while it is silent (the wheel's voices stop, the
    // figures and the verdict stay, the history takes no point). The meter reads the
    // block as it is.
    st.sounding = sounding(&raw);
    if bypassed {
        st.heard = None;
    } else if st.sounding {
        st.heard = Some(raw);
    }
    let tel = st.heard.unwrap_or([0.0; cantus_engine::TELEMETRY_LEN]);
    let sr = host.sample_rate();
    let mut chips = std::mem::take(&mut st.chips);
    let chip = [chips.latency(0.0, sr)];
    let classic = face::classic(VIEW_UNIT);
    // The ⋯ menu's faces (ADR 0190), when units wear their own.
    let row = |(id, key): (&'static str, &'static str)| crate::kit::menu::Item::Action {
        label: Src::Key(key),
        check: crate::kit::menu::Check::Radio((id == face::CLASSIC) == classic),
        shortcut: None,
        submenu: false,
        enabled: true,
    };
    let rows = [
        crate::kit::menu::Item::Band(Src::Key("face.band")),
        row(VIEWS[0]),
        row(VIEWS[1]),
    ];
    let more: &[crate::kit::menu::Item<'_>] = if crate::kit::skin::enabled() {
        &rows
    } else {
        &[]
    };
    let look = frame::Look {
        kind: KIND,
        chips: &chip,
        meter: modfx::out_meter(&raw),
        more,
    };
    let cs = cantus_engine::fx::concentus::settings(host.spec());
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &cs)
        } else {
            wheel::body_ui(host, st, ui, s, body, &tel, &cs)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    // Row 0 is the band.
    if let Some((id, _)) = out
        .more
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| VIEWS.get(i))
    {
        unit_view::set_view(VIEW_UNIT, id);
        st.view = Some(id);
    }
    out
}

const SHAPES: [Shape; 2] = [Shape::Sine, Shape::Triangle];

const LFO: LfoCard = LfoCard {
    shapes: &SHAPES,
    edge: false,
    swing: false,
    spread: false,
    offset: false,
};

const MODE_W: f32 = 196.0;
const MONO_W: f32 = 212.0;

fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) {
    // In its own face, the unit's accent, never the theme's modulation hue (round 32).
    let s = &modfx::body(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    let row1 = (area.height() - row2 - gap).max(260.0 * k);
    let total = area.width() - 2.0 * gap;
    let (mw, nw) = (MODE_W * k, MONO_W * k);
    let r1: Vec<Rect> = g
        .row(row1, &[mw / total, (total - mw - nw) / total, nw / total])
        .collect();
    let sm = modfx::own(s, Function::Space);
    modfx::mode_card(
        host,
        ui,
        &sm,
        r1[0],
        "mode",
        "fx.concentus.mode",
        &MODE_KEYS,
        &MODE_WORDS,
        &|b, r, i, ink| mode_glyph(b, r, i, ink, k),
    );
    voices_card(host, st, ui, &sm, r1[1], tel, cs);
    mono_card(ui, st, &modfx::own(s, Function::Output), r1[2], tel, cs);

    let free = cs.mode == Mode::Free;
    let w = [
        controls::cells_width(&[Size::XL]) + 16.0,
        modfx::lfo_card_width(&LFO),
        controls::cells_width(&[Size::M; 3]) + 16.0,
        controls::cells_width(&[Size::M; 3]) + 16.0,
    ];
    let sum: f32 = w.iter().sum();
    let r2: Vec<Rect> = g.row(row2, &w.map(|x| x / sum)).collect();
    controls::card(
        ui,
        &sm,
        r2[0],
        Src::Key("concentus.card.mix"),
        None,
        |ui, _| {
            controls::param_with(ui, &sm, host, "mix", Size::XL, Some(&modfx::pct_pill));
        },
    );
    let smod = modfx::own(s, Function::Mod);
    // r45:polish — a model's greyed knobs show what the model plays (its rate, voices,
    // delay and depth), not the stored values Free voices keeps for later.
    let (name, why) = ("concentus.fixed", "concentus.fixed_tip");
    modfx::region_why(ui, r2[1], free, name, why, |ui| {
        modfx::lfo_card_with(host, ui, &smod, r2[1], &LFO, false, &mut |host, ui| {
            if free {
                modfx::rate_cell(host, ui, &smod, Size::M);
            } else {
                knob(ui, &smod, host, "rate", &modfx::hz_pill);
            }
        });
    });
    modfx::region_why(ui, r2[2], free, name, why, |ui| {
        controls::card(
            ui,
            &smod,
            r2[2],
            Src::Key("concentus.card.voices"),
            None,
            |ui, _| {
                knob(ui, &smod, host, "voices", &count_pill);
                knob(ui, &smod, host, "delay", &modfx::ms_pill);
                knob(ui, &smod, host, "depth", &modfx::ms_pill);
            },
        );
    });
    let so = modfx::own(s, Function::Output);
    controls::card(
        ui,
        &so,
        r2[3],
        Src::Key("concentus.card.output"),
        None,
        |ui, _| {
            controls::param_with(ui, &so, host, "spread", Size::M, Some(&modfx::pct_pill));
            controls::param_with(ui, &so, host, "tone", Size::M, Some(&tone_pill));
            controls::param_with(ui, &so, host, "out", Size::M, Some(&modfx::db_pill));
        },
    );
}

/// r45:polish — what a model fixes, as its greyed knobs show it: the rate, the voices, the
/// centre delay and the sweep it plays ([`Mode::voicing`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Fixed {
    pub rate: f32,
    pub voices: f32,
    pub delay: f32,
    pub depth: f32,
}

/// r45:polish — the voices a model plays, as the Voices knob counts them: one delay line
/// per channel, the right one at the opposite phase — what Free voices plays with one voice
/// (`cantus_dsp::concentus::Concentus::process`; [`delays_at`] draws both alike).
pub const MODEL_VOICES: f32 = 1.0;

/// r45:polish — what `mode` fixes; `None` for Free voices, whose knobs are the user's.
pub fn fixed(mode: Mode) -> Option<Fixed> {
    mode.voicing().map(|v| Fixed {
        rate: v.rate as f32,
        voices: MODEL_VOICES,
        delay: v.centre_ms,
        depth: v.sweep_ms,
    })
}

/// r45:polish — the value the cell of `key` shows: the model's when the model fixes it,
/// the stored one otherwise. The stored value is never written: it comes back with Free.
pub fn shown(spec: &EffectSpec, key: &str) -> f32 {
    let f = fixed(cantus_engine::fx::concentus::settings(spec).mode);
    match (f, key) {
        (Some(f), "rate") => f.rate,
        (Some(f), "voices") => f.voices,
        (Some(f), "delay") => f.delay,
        (Some(f), "depth") => f.depth,
        _ => spec.get(key),
    }
}

/// r45:polish — a cell of the voices or LFO card at the value it [`shown`]: the stored one
/// under Free voices (and the gestures), the model's under a model, greyed by the region
/// around it (no gesture reaches it; nothing is written back).
fn knob(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &'static str,
    pill: controls::Pill<'_>,
) {
    let spec = host.spec();
    let model = fixed(cantus_engine::fx::concentus::settings(spec).mode).is_some();
    let (Some(info), true) = (spec.param(key), model) else {
        controls::param_cell(ui, s, host, key, Size::M, Some(pill), None, None);
        return;
    };
    let v = shown(spec, key);
    let c = controls::Cell::param(info, v).size(Size::M).format(pill);
    let _ = c.show_in(ui, s, host, key);
}

fn tone_pill(v: f32, b: &mut String) {
    if v >= cantus_dsp::concentus::TONE_OPEN {
        b.push_str(frame::tr("concentus.open"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

/// Every voice's delay `c` cycles in, ms: the left and right of a model, or each free voice.
pub fn delays_at(cs: &ConcentusSettings, c: f64) -> [f32; 4] {
    let lfo = Concentus::lfo_of(cs);
    let at = |off: f64| modfx::lfo_at(&lfo, 0.0, c + off).0;
    match cs.mode.voicing() {
        Some(v) => {
            let l = v.centre_ms + v.sweep_ms * at(0.0);
            let r = v.centre_ms + v.sweep_ms * at(0.5 * f64::from(cs.spread));
            [l, r, l, r]
        }
        None => {
            let n = cs.voices.clamp(1, 4) as usize;
            let centre = cs.delay_ms.clamp(1.0, 30.0);
            let sweep = cs.depth_ms.clamp(0.0, 8.0).min((centre - 0.05).max(0.0));
            let mut out = [centre; 4];
            for (i, d) in out.iter_mut().enumerate().take(n) {
                *d = centre + sweep * at(i as f64 / n as f64);
            }
            if n == 1 {
                out[1] = centre + sweep * at(0.5 * f64::from(cs.spread));
            }
            out
        }
    }
}

/// How many curves the voices' display draws.
fn curves(cs: &ConcentusSettings) -> usize {
    match cs.mode {
        Mode::Free => (cs.voices.clamp(1, 4) as usize).max(2),
        _ => 2,
    }
}

fn voices_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) {
    let top = scale_top(st, cs);
    let norm = move |d: f32| 2.0 * d / top - 1.0;
    let n = curves(cs);
    let c2 = *cs;
    let v3 = move |c: f64| norm(delays_at(&c2, c)[2]);
    let v4 = move |c: f64| norm(delays_at(&c2, c)[3]);
    let all: [&dyn Fn(f64) -> f32; 2] = [&v3, &v4];
    let more = &all[..n.saturating_sub(2)];
    let hz = cs.mode.voicing().map(|v| v.rate);
    controls::card(
        ui,
        s,
        rect,
        Src::Key("concentus.card.delays"),
        None,
        |ui, cr| {
            let r = cr.body;
            st.display = Some(r);
            let curve = |c: f64| {
                let d = delays_at(cs, c);
                (norm(d[0]), norm(d[1]))
            };
            let extras = modfx::Extras {
                more,
                hz,
                marks: modfx::face::Marks::Buckets,
                ..Default::default()
            };
            modfx::movement_with(ui, s, r, host, tel, &curve, &st.top.1, "0 ms", &extras);
            if cs.mix == 0.0 {
                modfx::idle_note(ui, s, r, "concentus.idle");
            }
        },
    );
}

/// The voices' scale: the longest delay the model reaches, and a fifth again (and its
/// words, kept until it changes).
fn scale_top(st: &mut State, cs: &ConcentusSettings) -> f32 {
    let (centre, sweep) = match cs.mode.voicing() {
        Some(v) => (v.centre_ms, v.sweep_ms),
        None => (cs.delay_ms, cs.depth_ms),
    };
    let top = ((centre + sweep) * 1.2).max(1.0);
    if st.top.0 != top || st.top.1.is_empty() {
        st.top.0 = top;
        st.top.1.clear();
        let _ = write!(st.top.1, "{top:.1} ms");
    }
    top
}

/// The mono check's law: **safe** at a correlation of [`SAFE_CORR`] or more while the mono
/// sum loses less than [`SAFE_LOSS_DB`]; **thins** under [`THIN_CORR`] or at a loss of
/// [`THIN_LOSS_DB`] or more; **mostly safe** between. The wheel's ruler marks the losses and
/// its history's zones the correlations from these, so they move if the law does (r51
/// faces8).
pub(crate) const SAFE_CORR: f32 = 0.2;
pub(crate) const THIN_CORR: f32 = -0.2;
pub(crate) const SAFE_LOSS_DB: f32 = -3.0;
pub(crate) const THIN_LOSS_DB: f32 = -6.0;

/// The verdict's key for a correlation `corr` and a mono sum's loss `loss` (dB) at `mix`.
pub(crate) fn verdict(corr: f32, loss: f32, mix: f32) -> &'static str {
    if mix == 0.0 || (corr >= SAFE_CORR && loss > SAFE_LOSS_DB) {
        "concentus.mono.safe"
    } else if corr < THIN_CORR || loss <= THIN_LOSS_DB {
        "concentus.mono.thin"
    } else {
        "concentus.mono.mostly"
    }
}

/// What the mono check reads this frame — the correlation, the mono sum's loss and the
/// verdict's key — and, while the unit sounds, a point of its history; `None` while there is
/// nothing to read (it has not sounded yet, or it is bypassed: r51 faces8, no reading is
/// left standing and the history holds). Silent, `tel` is the last reading heard, held.
fn mono_read(
    st: &mut State,
    ui: &egui::Ui,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) -> Option<wheel::Mono> {
    if tel[cantus_dsp::modfx_clock::tel::BLOCKS] <= 0.0 {
        return None;
    }
    let corr = tel[T_CORR];
    if st.sounding {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        st.corr.push(dt, corr);
    }
    let loss = tel[T_MONO_DB];
    Some((corr, loss, verdict(corr, loss, cs.mix)))
}

/// The mono check: the correlation on a bar from −1 to +1, the mono sum's loss, a verdict.
fn mono_card(
    ui: &mut egui::Ui,
    st: &mut State,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) {
    // The cards of before read a unit that sends nothing as they always did: in mono.
    let (corr, loss, verdict) =
        mono_read(st, ui, tel, cs).unwrap_or((1.0, 0.0, verdict(1.0, 0.0, cs.mix)));
    let history = &st.corr;
    controls::card(
        ui,
        s,
        rect,
        Src::Key("concentus.card.mono"),
        None,
        |ui, cr| {
            let ink = Ink::of(s);
            let k = s.k;
            let inner = cr.body;
            let bar = Rect::from_min_size(
                pos2(inner.left() + 6.0 * k, inner.top() + 22.0 * k),
                vec2(inner.width() - 12.0 * k, 12.0 * k),
            );
            // Words on the card in the card's own text (in a unit's face the display's ink
            // may be of the other polarity); only the bar is a display.
            let (text, dim) = (s.t.text, s.t.text_dim);
            with_brush(&ui.painter_at(inner.expand(2.0)), |b| {
                let t = Text::key("concentus.mono.corr", Role::Micro, dim).caps(true);
                canvas::put(
                    b,
                    pos2(bar.left(), inner.top() + 4.0 * k),
                    Align2::LEFT_TOP,
                    &t,
                    k,
                    None,
                );
                b.rrect(bar, 3.0 * k, Fill::Solid(ink.ground));
                let mid = bar.center().x;
                b.vline(mid, bar.top(), bar.bottom(), b.px(), ink.grid_strong);
                let x = mid + corr.clamp(-1.0, 1.0) * bar.width() * 0.5;
                let fill = Rect::from_x_y_ranges(mid.min(x)..=mid.max(x), bar.y_range());
                let color = if corr < 0.0 { ink.danger } else { ink.ok };
                b.rect(fill, Fill::Solid(Ink::a(color, 0.8)));
                b.rrect_stroke(bar, 3.0 * k, b.px(), ink.edge);
                for (word, at, align) in [
                    ("\u{2212}1", bar.left(), Align2::LEFT_TOP),
                    ("0", mid, Align2::CENTER_TOP),
                    ("+1", bar.right(), Align2::RIGHT_TOP),
                ] {
                    let t = Text::new(word, Role::Micro, dim);
                    canvas::put(b, pos2(at, bar.bottom() + 2.0 * k), align, &t, k, None);
                }
                canvas::tag(
                    b,
                    pos2(bar.left(), bar.bottom() + 24.0 * k),
                    Align2::LEFT_TOP,
                    frame::tr("concentus.mono.sum"),
                    text,
                    k,
                    None,
                    format_args!("{loss:+.1} dB"),
                );
                let words = Text::key(verdict, Role::Body, text).caps(false);
                let said = canvas::put(
                    b,
                    pos2(bar.left(), bar.bottom() + 46.0 * k),
                    Align2::LEFT_TOP,
                    &words,
                    k,
                    None,
                );
                // Round 44: the rest of the card is how the correlation moved over the last
                // six seconds, on the bar's scale (−1 … +1), growing with the room.
                let top = said.bottom() + 14.0 * k;
                if inner.bottom() - top > 48.0 * k {
                    let t = Text::key("concentus.mono.history", Role::Micro, dim).caps(true);
                    let cap = canvas::put(b, pos2(bar.left(), top), Align2::LEFT_TOP, &t, k, None);
                    let plot = Rect::from_min_max(
                        pos2(bar.left(), cap.bottom() + 4.0 * k),
                        pos2(bar.right(), inner.bottom() - 6.0 * k),
                    );
                    b.rrect(plot, 3.0 * k, Fill::Solid(ink.ground));
                    let zy = b.snap_mid(plot.center().y);
                    b.hline(plot.left(), plot.right(), zy, b.px(), ink.grid_strong);
                    let n = CorrHistory::N as f32 - 1.0;
                    let len = history.len;
                    let mut last: Option<egui::Pos2> = None;
                    for (i, v) in history.iter().enumerate() {
                        let x = plot.right() - (len - 1 - i) as f32 / n * plot.width();
                        let y = plot.center().y - v.clamp(-1.0, 1.0) * plot.height() * 0.45;
                        let p = pos2(x, y);
                        if let Some(q) = last {
                            let c = if v < 0.0 { ink.danger } else { ink.ok };
                            b.segment(q, p, 1.4 * k, c, false);
                        }
                        last = Some(p);
                    }
                    b.rrect_stroke(plot, 3.0 * k, b.px(), ink.edge);
                }
            });
        },
    );
}

/// A model's picture: one sweep (Juno), two crossed (Dimension), several (Free).
fn mode_glyph(b: &mut crate::kit::Brush, r: Rect, i: usize, ink: egui::Color32, k: f32) {
    const N: usize = 17;
    let lines = match i {
        0..=2 => 1,
        3..=6 => 2,
        _ => 3,
    };
    let rate = match i {
        2 => 3.0,
        6 => 2.0,
        _ => 1.0,
    };
    for v in 0..lines {
        let mut pts = [egui::Pos2::ZERO; N];
        for (j, p) in pts.iter_mut().enumerate() {
            let x = j as f32 / (N - 1) as f32;
            let ph = x * rate + v as f32 / lines as f32;
            let tri = 1.0 - 4.0 * ((ph + 0.25).fract() - 0.5).abs();
            *p = pos2(
                r.left() + r.width() * x,
                r.center().y - tri * r.height() * 0.4,
            );
        }
        let c = if v == 0 {
            ink
        } else {
            crate::kit::color::with_alpha(ink, 0.5)
        };
        b.polyline(&pts, 1.4 * k, c);
    }
}

/// The rate the inspector's line names: a Juno or Dimension model's own, the LFO's in
/// the free modes.
pub fn preview_rate(spec: &EffectSpec) -> modfx::PreviewRate<'_> {
    match cantus_engine::fx::concentus::settings(spec).mode.voicing() {
        Some(v) => modfx::PreviewRate::Hz(v.rate as f32),
        None => modfx::PreviewRate::Spec(spec),
    }
}

pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let cs = cantus_engine::fx::concentus::settings(spec);
    let mode = frame::tr(MODE_KEYS[cs.mode.index()]);
    let words = modfx::PreviewWords {
        mode,
        rate: preview_rate(spec),
        amount: &modfx::Pct(cs.mix),
    };
    modfx::preview_strip(ui, spec, &words, &|c| {
        let d = delays_at(&cs, c)[0];
        let (centre, sweep) = match cs.mode.voicing() {
            Some(v) => (v.centre_ms, v.sweep_ms),
            None => (cs.delay_ms, cs.depth_ms.max(0.01)),
        };
        (d - centre) / sweep.max(0.01)
    })
}

/// The settings `--editor concentus` and the screenshot tool open it with: the Juno's
/// second button, at the instrument's own mix.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "concentus")
        .set_many(&[("mode", 1.0), ("mix", 0.5)], "cmd.fx_preset");
}

/// What a playing engine would feed the editor, for screenshots with no engine.
pub fn demo_feed(app: &mut CantusApp) {
    let Some(spec) = modfx::open_spec(app) else {
        return;
    };
    let mut d = Concentus::new(48_000.0);
    d.set(&cantus_engine::fx::concentus::settings(&spec));
    d.reset();
    modfx::demo_run(
        &mut |l, r, pos| {
            d.set_transport(&pos);
            d.process(l, r);
        },
        1.0,
    );
    let mut t = [0.0f32; 64];
    d.telemetry(&mut t);
    app.fx.injected = Some(t);
}

fn count_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec_in(mode: Mode) -> EffectSpec {
        let mut spec = EffectSpec::new(KIND);
        spec.set("mode", mode.index() as f32);
        spec
    }

    /// r45:polish — under each model (the Classic and Spatial ones) the greyed knobs show
    /// the model's own rate, voices, delay and depth — its constants in `cantus_dsp`, in
    /// figures as the display above says them — and the stored values stay as they were,
    /// to come back with Free voices.
    #[test]
    fn a_model_s_greyed_knobs_show_the_model_s_own_values() {
        let mut models = 0;
        for mode in Mode::ALL {
            let spec = spec_in(mode);
            let stored = EffectSpec::new(KIND);
            let Some(v) = mode.voicing() else {
                for key in ["rate", "voices", "delay", "depth"] {
                    assert_eq!(shown(&spec, key), spec.get(key), "{mode:?} {key}");
                }
                continue;
            };
            models += 1;
            assert_eq!(shown(&spec, "rate"), v.rate as f32, "{mode:?}");
            assert_eq!(shown(&spec, "delay"), v.centre_ms, "{mode:?}");
            assert_eq!(shown(&spec, "depth"), v.sweep_ms, "{mode:?}");
            assert_eq!(shown(&spec, "voices"), MODEL_VOICES, "{mode:?}");
            // The figures: the rate as the display's corner writes the model's.
            let (mut knob, mut display) = (String::new(), String::new());
            modfx::hz_pill(shown(&spec, "rate"), &mut knob);
            let _ = write!(display, "{:.2} Hz", v.rate);
            assert_eq!(knob, display, "{mode:?}");
            let (mut knob, mut constant) = (String::new(), String::new());
            modfx::ms_pill(shown(&spec, "delay"), &mut knob);
            modfx::ms_pill(v.centre_ms, &mut constant);
            assert_eq!(knob, constant, "{mode:?}");
            // Nothing written back: the user's own values wait for Free voices.
            for key in ["rate", "voices", "delay", "depth"] {
                assert_eq!(spec.get(key), stored.get(key), "{mode:?} {key}");
            }
        }
        assert_eq!(models, 7);
        // Classic I, II and I+II, by name: the Juno's own figures.
        assert_eq!(fixed(Mode::JunoI).map(|f| f.rate), Some(0.513));
        assert_eq!(fixed(Mode::JunoII).map(|f| f.rate), Some(0.863));
        assert_eq!(fixed(Mode::JunoBoth).map(|f| f.delay), Some(3.5));
    }

    /// r51 faces8: the wheel marks the law the verdict is said by — the ruler's −3 and −6 dB,
    /// the history's zones at +0.2 and −0.2 — and the verdict turns exactly there; the
    /// history the wheel names «last six seconds» holds six seconds.
    #[test]
    fn the_verdict_turns_where_the_wheel_marks_it() {
        let (safe, mostly, thin) = (
            "concentus.mono.safe",
            "concentus.mono.mostly",
            "concentus.mono.thin",
        );
        assert_eq!(verdict(SAFE_CORR, SAFE_LOSS_DB + 0.1, 0.5), safe);
        assert_eq!(verdict(SAFE_CORR - 0.01, SAFE_LOSS_DB + 0.1, 0.5), mostly);
        assert_eq!(verdict(SAFE_CORR, SAFE_LOSS_DB, 0.5), mostly);
        assert_eq!(verdict(THIN_CORR, THIN_LOSS_DB + 0.1, 0.5), mostly);
        assert_eq!(verdict(THIN_CORR - 0.01, 0.0, 0.5), thin);
        assert_eq!(verdict(0.9, THIN_LOSS_DB, 0.5), thin);
        assert_eq!(verdict(-1.0, -20.0, 0.0), safe, "at mix 0 the sound passes");
        // The board's ruler runs 0 … −9 dB and the history −1 … +1: the marks stand inside
        // them, in order.
        let losses = [0.0, SAFE_LOSS_DB, THIN_LOSS_DB, -9.0];
        assert!(losses.windows(2).all(|w| w[0] > w[1]), "{losses:?}");
        let corrs = [1.0, SAFE_CORR, 0.0, THIN_CORR, -1.0];
        assert!(corrs.windows(2).all(|w| w[0] > w[1]), "{corrs:?}");
        let span = CorrHistory::N as f32 * CorrHistory::STEP;
        assert!((span - 6.0).abs() < 1e-4, "{span} s");
    }

    /// The voices a model is shown with: Free voices set to the figures a model's knobs
    /// show (one voice, its rate, delay and depth, the triangle) draws the model's delays.
    #[test]
    fn free_voices_at_a_model_s_figures_draws_the_model_s_delays() {
        for mode in [Mode::JunoI, Mode::JunoII, Mode::JunoBoth, Mode::Dim2] {
            let f = fixed(mode).unwrap();
            let model = cantus_engine::fx::concentus::settings(&spec_in(mode));
            let mut free = spec_in(Mode::Free);
            free.set("voices", f.voices);
            free.set("rate", f.rate);
            free.set("delay", f.delay);
            free.set("depth", f.depth);
            free.set("shape", 1.0);
            let free = cantus_engine::fx::concentus::settings(&free);
            for i in 0..16 {
                let c = f64::from(i) / 8.0;
                let (a, b) = (delays_at(&model, c), delays_at(&free, c));
                for j in 0..2 {
                    assert!((a[j] - b[j]).abs() < 1e-3, "{mode:?} at {c}: {a:?} {b:?}");
                }
            }
        }
    }
}
