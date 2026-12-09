//! r47:recorder — the recorder on the strip's face (ADR 0182; for the owner's approval):
//! a field recorder in brushed aluminium (`kit/skin/side_r47.rs`).
//!
//! - **The line over the display** says what the slot hears («Graba: entrada + 2 efectos»,
//!   from its place in the chain), its state (listening, armed, recording and the take's
//!   counter) and the memory its minutes hold.
//! - **The display** shows the last minutes scrolling to the *now* edge on the right, the
//!   takes kept while the ring still holds them as cyan bands, the take being recorded
//!   in red; a drag selects part of the buffer. Chosen, a take fills it: its trim dimmed
//!   outside two handles, its selection, its playhead.
//! - **The takes** in a row of tabs under it, the buffer first.
//! - **The cards**: recording (record, arm on signal at its threshold, stop), listening (on
//!   or off, its minutes, keep the last seconds or the selection), the take (play, loop,
//!   normalise, *Crear…*, send to the arrangement — through this strip or as a plain clip —,
//!   delete).

use super::fx::fxa_cells::{self as cells, Item};
use super::fx::host::{DawHost, FxHost};
use super::fx::{controls, frame};
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::Src;
use crate::kit::{with_brush, Style};
use cantus_core::fx::strip_rec::Takes;
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_engine::fx::strip_rec_ring::{RecRing, RecState};
use egui::{Rect, Sense, Vec2};
use std::sync::Arc;

#[path = "strip_rec_paint.rs"]
pub mod paint;
#[path = "strip_rec_wave.rs"]
pub mod wave;

const KIND: EffectKind = EffectKind::Recorder;

/// The designed size at 100 %: the line, the display, the takes' tabs and a row of cards.
pub fn designed_size() -> Vec2 {
    Vec2::new(1240.0, 700.0)
}

/// How long *Keep the last* keeps, in seconds.
pub const KEEP_LAST: f64 = 30.0;

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    /// The buffer's picture.
    pub peaks: wave::RingPeaks,
    /// The take shown on the display (`None`: the buffer).
    pub shown: Option<u32>,
    /// A selection on the display: frames of the ring (the buffer) or of the take's file.
    pub sel: Option<(u64, u64)>,
    /// A drag under way on the display: where it began, and what it moves.
    drag: Option<(u64, paint::Grip)>,
    /// A trim being dragged, not yet committed: (first, end).
    pub trim: Option<(u64, u64)>,
    /// Where the parts were drawn last frame (tests point at them).
    pub display: Option<Rect>,
    pub keys: Vec<(&'static str, Rect)>,
    pub tabs: Vec<(Option<u32>, Rect)>,
}

impl State {
    /// Show `take` of recorder `effect` (`None`: its buffer), as a click on its tab does.
    pub fn show(&mut self, effect: EffectId, take: Option<u32>) {
        if self.effect != Some(effect) {
            *self = State {
                effect: Some(effect),
                ..State::default()
            };
        }
        self.shown = take;
        self.sel = None;
        self.trim = None;
        self.drag = None;
    }
}

/// What a key asked for this frame, done once the drawing is over.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Act {
    Record,
    Arm,
    Stop,
    KeepLast,
    KeepSelection,
    Show(Option<u32>),
    Play,
    Loop,
    Normalise,
    Make,
    Send,
    Delete,
    Trim(u64, u64),
}

/// The recorder's face in Cantus's own window.
pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.strip_rec);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let mut acts = Vec::new();
    let out = {
        let mut host = DawHost::new(app, strip, effect, "strip_rec");
        editor(&mut host, &mut st, ui, &mut acts)
    };
    for a in acts {
        act(app, &mut st, strip, effect, a);
    }
    app.fx.strip_rec = st;
    out
}

/// What the face reads of the app each frame, before it draws.
pub struct Seen {
    pub strip: StripId,
    pub effect: EffectId,
    pub slot: String,
    pub ring: Option<Arc<RecRing>>,
    pub takes: Takes,
    /// Where each take kept in this session began in the ring.
    pub starts: Vec<(u32, u64)>,
    /// The shown take's peaks, once read.
    pub take_peaks: Option<Arc<crate::waveform::SourcePeaks>>,
    /// The take being written now (its frames so far).
    pub writing: Option<u64>,
    /// Every recorder's memory and the cap (bytes).
    pub memory: (u64, Option<u64>),
    pub error: Option<String>,
    /// What the face plays of this recorder: (take, the file's frame heard now, looped).
    pub playing: Option<(u32, u64, bool)>,
    /// Its strip is frozen: it hears nothing, so it records nothing.
    pub frozen: bool,
}

fn seen(app: &mut CantusApp, strip: StripId, effect: EffectId, shown: Option<u32>) -> Seen {
    let takes = crate::strip_rec::takes(app, strip, effect);
    let starts = takes
        .list
        .iter()
        .filter_map(|t| Some((t.id, app.strip_rec.start_of(effect, t.id)?)))
        .collect();
    let take_peaks = shown
        .and_then(|id| takes.take(id))
        .and_then(|t| app.project().audio_source(t.source).cloned())
        .and_then(|source| {
            let base = app.path.as_deref().and_then(std::path::Path::parent);
            match app.peaks.lookup(&source, base, None) {
                crate::waveform::Lookup::Ready(p) => Some(p),
                _ => None,
            }
        });
    let store = app.engine.strip_recs_mut();
    let memory = (store.bytes(), store.cap_bytes());
    let playing = app
        .strip_rec
        .play
        .as_ref()
        .filter(|p| p.effect == effect)
        .map(|p| (p.take, p.frame_now(), p.looped));
    Seen {
        strip,
        effect,
        playing,
        frozen: crate::strip_rec::frozen(app, strip),
        slot: crate::strip_rec::slot_words(app, strip, effect),
        ring: crate::strip_rec::ring(app, effect),
        takes,
        starts,
        take_peaks,
        writing: app.strip_rec.written(effect),
        memory,
        error: app.strip_rec.error.clone(),
    }
}

/// The face on its host (Cantus's window only: its takes live in the project).
pub fn editor(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    acts: &mut Vec<Act>,
) -> frame::Out {
    let look = frame::Look {
        kind: KIND,
        chips: &[],
        meter: None,
        more: &[],
    };
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        body_ui(host, st, ui, s, body, acts)
    });
    st.chrome = chrome;
    out
}

const LISTEN: &[Item] = &[
    Item::Switch(
        "listen",
        "strip_recorder.p.listen",
        &["strip_recorder.onoff.0", "strip_recorder.onoff.1"],
    ),
    Item::Knob("minutes", "strip_recorder.p.minutes"),
];
const ARM: &[Item] = &[Item::Knob("thr", "strip_recorder.p.thr")];
const SEND: &[Item] = &[Item::Switch(
    "send",
    "strip_recorder.p.send",
    &[
        "strip_recorder.send.0",
        "strip_recorder.send.1",
        "strip_recorder.send.2",
    ],
)];

/// The line, the display, the tabs and the cards.
fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    acts: &mut Vec<Act>,
) {
    let k = s.k;
    let Some(seen) = host
        .daw()
        .map(|(app, strip, effect)| seen(app, strip, effect, st.shown))
    else {
        return;
    };
    if st.shown.is_some_and(|id| seen.takes.take(id).is_none()) {
        st.shown = None;
        st.sel = None;
    }
    if let Some(ring) = &seen.ring {
        st.peaks.update(ring);
    }
    let mut g = Grid::new(body, s);
    with_brush(&ui.painter_at(body), |b| {
        crate::kit::light::ambient(b, body, &s.t);
    });
    let card_h = controls::card_height(crate::kit::knob::KnobSize::M) * k;
    let line = g.full(26.0 * k);
    let rest = g.rest();
    let tabs_h = 28.0 * k;
    let display_h = (rest.height() - card_h - tabs_h - 2.0 * s.d(4.0)).max(160.0 * k);
    let display = g.full(display_h);
    let tabs = g.full(tabs_h);
    st.display = Some(display);
    let spec = host.spec().clone();
    with_brush(&ui.painter_at(line), |b| {
        paint::line(b, s, line, &seen, &spec)
    });
    paint::display(ui, s, display, st, &seen, acts);
    paint::tabs(ui, s, tabs, st, &seen, acts);
    st.keys.clear();
    cards(host, ui, s, &mut g, card_h, st, &seen, acts);
    let moving = seen
        .ring
        .as_ref()
        .is_some_and(|r| r.state() != RecState::Idle)
        || seen.writing.is_some()
        || seen.playing.is_some();
    if moving || spec.get("listen") >= 0.5 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }
}

/// A verb's key at `rect`: [`controls::paint_key`]'s raised key, its word, its hint.
fn key_at(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    word: &'static str,
    lit: bool,
    enabled: bool,
) -> bool {
    let resp = ui.interact(rect, ui.id().with(("strip_rec.key", word)), Sense::click());
    let mut state = crate::kit::State::of(&resp, lit);
    if !enabled {
        state.disabled = true;
    }
    if state.hovered {
        crate::kit::hint::set_text(ui.ctx(), frame::tr(word), "", crate::kit::hint::Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        controls::paint_key(b, rect, s, state, Src::Key(word))
    });
    enabled && resp.clicked()
}

/// Keys in a grid of `cols` columns over `area`, each a row tall; what was pressed.
fn keys(
    ui: &mut egui::Ui,
    s: &Style,
    area: Rect,
    cols: usize,
    list: &[(&'static str, bool, bool, Act)],
    placed: &mut Vec<(&'static str, Rect)>,
) -> Option<Act> {
    let gap = s.d(4.0);
    let row = s.d(controls::ROW);
    let rows = list.len().div_ceil(cols.max(1));
    let w = (area.width() - gap * (cols as f32 - 1.0)) / cols as f32;
    let top = area.center().y - (rows as f32 * row + (rows as f32 - 1.0) * gap) / 2.0;
    let mut out = None;
    for (i, &(word, lit, enabled, a)) in list.iter().enumerate() {
        let (c, r) = (i % cols, i / cols);
        let rect = Rect::from_min_size(
            egui::pos2(
                area.left() + c as f32 * (w + gap),
                top + r as f32 * (row + gap),
            ),
            Vec2::new(w, row),
        );
        placed.push((word, rect));
        if key_at(ui, s, rect, word, lit, enabled) {
            out = Some(a);
        }
    }
    out
}

/// The row of cards: recording, listening, the take.
#[allow(clippy::too_many_arguments)]
fn cards(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    g: &mut Grid,
    h: f32,
    st: &mut State,
    seen: &Seen,
    acts: &mut Vec<Act>,
) {
    let k = s.k;
    let state = seen.ring.as_ref().map(|r| r.state());
    // A frozen strip's recorder hears nothing: no take to start (its words say why).
    let has_ring = seen.ring.is_some() && !seen.frozen;
    let recording = state == Some(RecState::Recording);
    let armed = state == Some(RecState::Armed);
    let take = st.shown.is_some();
    let playing = seen.playing.filter(|p| Some(p.0) == st.shown);
    let (play_lit, loop_lit) = (playing.is_some_and(|p| !p.2), playing.is_some_and(|p| p.2));
    let rects: Vec<Rect> = g.row(h, &[0.24, 0.30, 0.46]).collect();
    let mut placed = Vec::new();
    // Recording: the three keys beside the threshold.
    let (pressed, _) = controls::card(
        ui,
        s,
        rects[0],
        Src::Key("strip_recorder.card.rec"),
        None,
        |ui, _| {
            for it in ARM {
                if let Item::Knob(key, label) = *it {
                    cells::knob(host, ui, s, key, frame::tr(label), None, None);
                }
            }
            let area = ui.available_rect_before_wrap();
            keys(
                ui,
                s,
                area,
                1,
                &[
                    (
                        "strip_recorder.k.record",
                        recording,
                        // Lit while it records, never greyed: pressed again it goes on.
                        has_ring,
                        Act::Record,
                    ),
                    (
                        "strip_recorder.k.arm",
                        armed,
                        has_ring && !recording,
                        Act::Arm,
                    ),
                    (
                        "strip_recorder.k.stop",
                        false,
                        recording || armed,
                        Act::Stop,
                    ),
                ],
                &mut placed,
            )
        },
    );
    acts.extend(pressed);
    // Listening: on or off, its minutes, and keeping what it heard.
    let sel = st.sel.is_some() && !take;
    let (pressed, _) = controls::card(
        ui,
        s,
        rects[1],
        Src::Key("strip_recorder.card.listen"),
        None,
        |ui, _| {
            cells::switch(host, ui, s, &LISTEN[0]);
            if let Item::Knob(key, label) = LISTEN[1] {
                cells::knob(host, ui, s, key, frame::tr(label), None, None);
            }
            let area = ui.available_rect_before_wrap();
            keys(
                ui,
                s,
                area,
                1,
                &[
                    ("strip_recorder.k.keep_last", false, has_ring, Act::KeepLast),
                    (
                        "strip_recorder.k.keep_sel",
                        false,
                        has_ring && sel,
                        Act::KeepSelection,
                    ),
                ],
                &mut placed,
            )
        },
    );
    acts.extend(pressed);
    // The take: what can be done with the one shown.
    let (pressed, _) = controls::card(
        ui,
        s,
        rects[2],
        Src::Key("strip_recorder.card.take"),
        None,
        |ui, _| {
            cells::switch(host, ui, s, &SEND[0]);
            let area = ui.available_rect_before_wrap();
            keys(
                ui,
                s,
                area,
                3,
                &[
                    ("strip_recorder.k.play", play_lit, take, Act::Play),
                    ("strip_recorder.k.loop", loop_lit, take, Act::Loop),
                    ("strip_recorder.k.normalise", false, take, Act::Normalise),
                    ("strip_recorder.k.make", false, take, Act::Make),
                    ("strip_recorder.k.send", false, take, Act::Send),
                    ("strip_recorder.k.delete", false, take, Act::Delete),
                ],
                &mut placed,
            )
        },
    );
    acts.extend(pressed);
    let _ = k;
    st.keys = placed;
}

/// Do what a key asked, once the frame is drawn.
fn act(app: &mut CantusApp, st: &mut State, strip: StripId, effect: EffectId, a: Act) {
    use crate::strip_rec as rec;
    match a {
        Act::Record => rec::record(app, effect),
        Act::Arm => rec::arm(app, effect),
        Act::Stop => rec::stop(app, effect),
        Act::KeepLast => {
            rec::keep_last(app, strip, effect, KEEP_LAST);
        }
        Act::KeepSelection => {
            if let Some((a, b)) = st.sel.take() {
                rec::keep_span(app, strip, effect, a.min(b), a.max(b));
            }
        }
        Act::Show(id) => {
            st.shown = id;
            st.sel = None;
            st.trim = None;
        }
        Act::Trim(first, end) => {
            if let Some(id) = st.shown {
                rec::trim(app, strip, effect, id, first, end);
            }
            st.trim = None;
        }
        Act::Normalise => {
            if let Some(id) = st.shown {
                rec::normalise(app, strip, effect, id);
            }
        }
        Act::Delete => {
            if let Some(id) = st.shown.take() {
                rec::delete(app, strip, effect, id);
            }
            st.sel = None;
        }
        Act::Play | Act::Loop => {
            let Some(id) = st.shown else {
                return;
            };
            let looped = a == Act::Loop;
            let same = app
                .strip_rec
                .play
                .as_ref()
                .is_some_and(|p| p.effect == effect && p.take == id && p.looped == looped);
            if same {
                rec::play::stop(app);
                return;
            }
            let Some(t) = rec::takes(app, strip, effect).take(id).cloned() else {
                return;
            };
            if let Some(span) = rec::send::span_of(&t, st.sel) {
                rec::play::play(app, strip, effect, id, span, looped);
            }
        }
        Act::Make => {
            if let Some(id) = st.shown {
                rec::make_from_take(app, strip, effect, id, st.sel);
            }
        }
        Act::Send => {
            if let Some(id) = st.shown {
                rec::send_take(app, strip, effect, id, st.sel, None);
            }
        }
    }
}

/// Settings ▸ Cache: the cap on every recorder's memory together, what they hold now.
pub fn settings_row(app: &mut CantusApp, ui: &mut egui::Ui) {
    use crate::kit::knob::KnobSize;
    use crate::kit::widgets::Param;
    use crate::views::workspace_settings::{note, LABEL_W};
    use crate::views::workspace_widgets as w;
    const MAX_MB: f32 = 16_384.0;
    const MIN_MB: f32 = 64.0;
    let default_mb = (cantus_engine::fx::strip_rec_ring::DEFAULT_CAP_BYTES >> 20) as f32;
    w::band(ui, Src::Key("strip_recorder.settings.band"));
    let mut mb = app
        .settings
        .strip_rec_cap_mb
        .filter(|m| *m > 0)
        .map_or(default_mb, |m| m as f32)
        .clamp(MIN_MB, MAX_MB);
    let before = mb;
    let mut reset = false;
    ui.horizontal(|ui| {
        w::row_label(ui, "strip_recorder.settings.cap", LABEL_W, 70.0);
        let name = crate::i18n::t("strip_recorder.settings.cap");
        Param::new(&mut mb, MIN_MB..=MAX_MB, default_mb)
            .format(|v, b| {
                use std::fmt::Write as _;
                let _ = write!(b, "{} MB", v.round() as u64);
            })
            .log(true)
            .size(KnobSize::S)
            .cell(Src::Key("strip_recorder.settings.cap.cell"))
            .name(&name)
            .show(ui);
        let chosen = app.settings.strip_rec_cap_mb.is_some();
        reset = w::button(ui, Src::Key("strip_recorder.settings.default"), 0.0, chosen).clicked();
    });
    let held = app.engine.strip_recs().bytes();
    note(
        ui,
        &crate::i18n::tf(
            "strip_recorder.settings.held",
            &[
                ("size", &crate::record_mode::size_text(held)),
                ("n", &app.engine.strip_recs().all().count()),
            ],
        ),
        false,
    );
    let changed = if reset {
        app.settings.strip_rec_cap_mb = None;
        true
    } else if (mb - before).abs() > f32::EPSILON {
        app.settings.strip_rec_cap_mb = Some(mb.round() as u32);
        true
    } else {
        false
    };
    if changed {
        crate::strip_rec::apply_cap(app);
        app.store_settings();
    }
}

/// The inspector's line: listening, its minutes («Escucha · 5 min»).
pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let s = Style::current().function(frame::hue_of(spec.kind));
    let w = format!(
        "{} \u{b7} {:.0} min",
        crate::i18n::t(if spec.get("listen") >= 0.5 {
            "strip_recorder.listening"
        } else {
            "strip_recorder.off"
        }),
        spec.get("minutes")
    );
    controls::readout(
        ui,
        &s,
        &w,
        false,
        frame::tr(spec.kind.name_key()),
        ui.available_width(),
    )
}

/// `--editor recorder`: as inserted (listening, its default minutes).
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "strip_rec").set_many(&[("listen", 1.0)], "cmd.fx_preset");
}

/// What a playing engine would leave in the recorder, for screenshots with no engine: the
/// real unit fed 100 s of a sung phrase over a pulse while the song plays, two takes kept
/// from it (written to files as the app writes them), and — when `recording` — a third
/// being recorded.
pub fn demo_feed_with(app: &mut CantusApp, recording: bool) {
    use cantus_engine::fx::FxUnit as _;
    let Some((strip, effect, _)) = app.fx.open else {
        return;
    };
    let Some(spec) = super::fx::modfx::open_spec(app) else {
        return;
    };
    let rate = 48_000u32;
    let frames = cantus_core::fx::strip_rec::ring_frames(spec.get("minutes"), rate as f32);
    let ring = app.engine.strip_recs_mut().ring(effect, frames, rate);
    let mut unit = cantus_engine::fx::strip_rec::Unit::new(effect, rate as f32);
    unit.configure(&spec);
    let _ = unit.supply(cantus_engine::effects::EffectMemory::StripRec(Some(
        ring.clone(),
    )));
    let n = 512usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut t = 0.0f64;
    let mut feed = |unit: &mut cantus_engine::fx::strip_rec::Unit, secs: f64, t: &mut f64| {
        let end = *t + secs;
        while *t < end {
            for i in 0..n {
                let (a, b) = phrase(*t + i as f64 / f64::from(rate));
                l[i] = a;
                r[i] = b;
            }
            unit.set_position(&cantus_engine::fx::SongPosition {
                playing: true,
                tempo_bpm: 120.0,
                seconds: *t,
                ..Default::default()
            });
            unit.process(&mut l, &mut r, None);
            *t += n as f64 / f64::from(rate);
        }
    };
    feed(&mut unit, 100.0, &mut t);
    let dir = std::env::temp_dir().join("cantus-strip-rec-demo");
    for (i, (a, z)) in [(31.0, 44.5), (58.0, 71.0)].into_iter().enumerate() {
        let w = ring.written();
        let at = |secs: f64| w - ((t - secs) * f64::from(rate)) as u64;
        let span = cantus_engine::fx::strip_rec_take::Span::Fixed {
            from: at(a),
            to: at(z),
        };
        let path = dir.join(format!("demo take {}.wav", i + 1));
        // The demo's own file of an earlier run (a take's file is never written over).
        let _ = std::fs::remove_file(&path);
        if let Ok(file) =
            cantus_engine::fx::strip_rec_take::TakeJob::spawn(ring.clone(), span, path)
                .and_then(|j| j.wait().map_err(std::io::Error::other))
        {
            crate::strip_rec::keep_written(app, strip, effect, at(a), file);
        }
    }
    if recording {
        ring.record();
        feed(&mut unit, 9.4, &mut t);
    }
    // The takes' pictures, read before the shot.
    let base = app
        .path
        .as_deref()
        .and_then(std::path::Path::parent)
        .map(|p| p.to_path_buf());
    for t in crate::strip_rec::takes(app, strip, effect).list {
        if let Some(src) = app.project().audio_source(t.source).cloned() {
            let _ = app.peaks.lookup(&src, base.as_deref(), None);
        }
    }
    app.peaks.wait_idle(std::time::Duration::from_secs(10));
}

/// [`demo_feed_with`], listening.
pub fn demo_feed(app: &mut CantusApp) {
    demo_feed_with(app, false);
}

/// The demo's music at `t` seconds: a sung phrase (a voice's harmonics under a vibrato,
/// sung for 3 s of every 4.5) over a soft pulse.
fn phrase(t: f64) -> (f32, f32) {
    use cantus_dsp::math::{exp, sin};
    use std::f32::consts::TAU;
    let tf = t as f32;
    let beat = (tf % 0.5) / 0.5;
    let pulse = 0.25 * exp(-beat * 9.0) * sin(TAU * 55.0 * tf);
    let ph = tf % 4.5;
    let sung = if ph < 3.0 {
        let env = (ph / 0.15).min(1.0) * ((3.0 - ph) / 0.4).min(1.0);
        let notes = [220.0f32, 246.9, 261.6, 293.7, 329.6, 293.7];
        let f = notes[((tf / 4.5) as usize + (ph / 1.0) as usize) % notes.len()];
        let vib = 1.0 + 0.006 * sin(TAU * 5.5 * tf);
        let mut v = 0.0;
        for h in 1..6 {
            v += sin(TAU * f * vib * h as f32 * tf) / (h * h) as f32;
        }
        0.55 * env * v * (0.75 + 0.25 * sin(TAU * 0.13 * tf))
    } else {
        0.0
    };
    (0.6 * sung + pulse, 0.5 * sung + 0.9 * pulse)
}
