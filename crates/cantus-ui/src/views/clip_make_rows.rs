//! r46:clip-make — the *Make…* panel's body (ADR 0180 §5, the mock-up): the kinds as tabs,
//! the presets and *Save…*, the picture, *Listen to*, and the groups of the kind open — each
//! laid at the mock-up's places, its knobs with their value arcs and their words. The riser's
//! and the downlifter's groups are here; the other kinds' in `clip_make_more`.

use super::clip_make_panel::{
    bar_beat, bars_of, decimal, list, preset_names, relay, save_preset, set, Open,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::widgets::{Param, Segmented};
use crate::kit::{band, with_brush, Fill, State, Style};
use cantus_core::make::{Aim, Kind, Make, MakeKind, MakeVoice, RiserSettings};
use egui::{Align2, Pos2, Rect, Sense, Ui, Vec2};

/// The delay's notes, in beats.
pub(super) const NOTES: [(f64, &str); 3] = [(0.25, "1/16"), (0.5, "1/8"), (1.0, "1/4")];
const SILENCES: [f64; 3] = [0.0, 0.5, 1.0];

/// Words in `rect`, dimmed or not.
pub(super) fn words(ui: &Ui, rect: Rect, w: &str, dim: bool) {
    let s = Style::current();
    with_brush(ui.painter(), |b| {
        let ink = if dim { s.t.text_dim } else { s.t.text };
        let tx = Text::new(w, Role::Body, ink).align(Align2::LEFT_CENTER);
        let _ = text::paint(b, rect, &tx, s.tk());
    });
}

/// A group: its sheet and its band, the band's words in caps.
pub(super) fn deck(ui: &Ui, rect: Rect, key: &str) {
    let s = Style::current();
    with_brush(ui.painter(), |b| {
        b.rrect(rect, 3.0 * s.k, Fill::Solid(s.t.panel));
        let band = Rect::from_min_size(rect.min, Vec2::new(rect.width(), s.d(band::BAND)));
        band::section(b, band, &s, State::REST, Src::Key(key), None, false);
    });
}

/// A rect `(x, y, w, h)` points from `o`.
pub(super) fn at(o: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let k = Style::current().k;
    Rect::from_min_size(o + Vec2::new(x * k, y * k), Vec2::new(w * k, h * k))
}

/// A knob centred at `at` (its label above, its value under), sending through `apply`.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &Open,
    make: &Make,
    at: Pos2,
    big: bool,
    key: &str,
    mut value: f32,
    range: std::ops::RangeInclusive<f32>,
    default: f32,
    log: bool,
    fmt: fn(f32, &mut String),
    apply: impl Fn(&mut Make, f32),
) {
    let s = Style::current();
    let size = if big {
        crate::kit::knob::KnobSize::L
    } else {
        crate::kit::knob::KnobSize::M
    };
    let w = if big { 110.0 } else { 80.0 } * s.k;
    let cell = Rect::from_center_size(at, Vec2::new(w, 116.0 * s.k));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(cell)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    let name = t(key);
    let before = value;
    let resp = Param::new(&mut value, range, default)
        .format(fmt)
        .log(log)
        .size(size)
        .cell(Src::Key(key))
        .name(&name)
        .show(&mut child);
    if value != before {
        let mut m = make.clone();
        apply(&mut m, value);
        if m.is_valid() {
            set(app, o, key, m);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
}

/// A segmented choice at `rect`; the index chosen when it changed.
pub(super) fn seg(
    ui: &Ui,
    rect: Rect,
    selected: usize,
    labels: &[Src<'_>],
    name: &str,
) -> Option<usize> {
    let (_, chosen) = Segmented::new(selected, labels)
        .name(name)
        .show_at(ui, rect);
    chosen.filter(|c| *c != selected)
}

/// A key at `rect`; whether it was clicked.
pub(super) fn key(ui: &mut Ui, rect: Rect, words: &str, enabled: bool) -> bool {
    let k = Style::current().k;
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    crate::views::audio_parts::button(&mut c, words, false, enabled, rect.width() / k).clicked()
}

pub(super) fn fmt_semis(v: f32, b: &mut String) {
    use std::fmt::Write;
    let _ = write!(b, "{v:+.0} st");
}
pub(super) fn fmt_pct(v: f32, b: &mut String) {
    use std::fmt::Write;
    let _ = write!(b, "{v:.0} %");
}
fn fmt_hz(v: f32, b: &mut String) {
    use std::fmt::Write;
    if v >= 19_950.0 {
        b.push_str(&t("make.open"));
    } else if v >= 1_000.0 {
        let _ = write!(b, "{} kHz", decimal(f64::from(v) / 1_000.0, 1));
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}
pub(super) fn fmt_db(v: f32, b: &mut String) {
    use std::fmt::Write;
    let _ = write!(b, "{v:.0} dB");
}
pub(super) fn fmt_curve(v: f32, b: &mut String) {
    b.push_str(&t(if v > 15.0 {
        "make.curve.late"
    } else if v < -15.0 {
        "make.curve.early"
    } else {
        "make.curve.linear"
    }));
}
pub(super) fn fmt_beats(v: f32, b: &mut String) {
    let places = if v.fract() == 0.0 { 0 } else { 1 };
    b.push_str(&tf("make.beats", &[("n", &decimal(f64::from(v), places))]));
}
pub(super) fn fmt_count(v: f32, b: &mut String) {
    use std::fmt::Write;
    let _ = write!(b, "{v:.0}");
}

/// The body: tabs, presets, the picture, *Listen to*, the groups.
pub fn body(app: &mut CantusApp, ui: &mut Ui, o: &mut Open, make: &Make) {
    let s = Style::current();
    let k = s.k;
    let width = ui.available_width() / k;
    let (area, _) = ui.allocate_exact_size(Vec2::new(width * k, 548.0 * k), Sense::hover());
    let org = area.min;
    let kind = make.kind.kind();
    // The kinds, in the mock-up's order; another lays that kind for the same selection.
    let tabs: Vec<Src<'_>> = Kind::ALL.iter().map(|k| Src::Key(k.label_key())).collect();
    let i = Kind::ALL.iter().position(|x| *x == kind).unwrap_or(0);
    if let Some(j) = seg(
        ui,
        at(org, 0.0, 0.0, 634.0, 30.0),
        i,
        &tabs,
        &t("make.kind"),
    ) {
        let next = Kind::ALL[j];
        o.preset = 0;
        relay(
            app,
            o,
            make,
            next.default_make(),
            next.presets()[0].bars,
            None,
        );
        return;
    }
    // The presets: the factory's, then the user's; *Save…* keeps the settings as one.
    words(ui, at(org, 668.0, 0.0, 56.0, 30.0), &t("make.preset"), true);
    let (names, mine) = preset_names(kind);
    let shown = names.get(o.preset).cloned().unwrap_or_default();
    let field = at(org, 724.0, 0.0, (width - 724.0 - 128.0).max(120.0), 30.0);
    if let Some(p) = list(ui, o, "preset", field, &shown, &names) {
        o.preset = p;
        let factory = kind.presets();
        let (m, bars) = match factory.get(p) {
            Some(f) => ((f.make)(), f.bars),
            None => match mine.get(p - factory.len()) {
                Some(u) => (u.make.clone(), u.bars),
                None => return,
            },
        };
        relay(app, o, make, m, bars, None);
        return;
    }
    if key(
        ui,
        at(org, width - 118.0, 0.0, 118.0, 30.0),
        &t("make.save"),
        true,
    ) {
        save_preset(app, o, make);
    }
    // The picture.
    super::clip_make_picture::picture(app, ui, at(org, 0.0, 42.0, width, 238.0), o, make);
    // *Listen to*: the result or the source; and what the window is.
    words(ui, at(org, 0.0, 290.0, 34.0, 26.0), &t("make.hear"), true);
    let hear = [Src::Key("make.hear.result"), Src::Key("make.hear.source")];
    let hr = at(org, 34.0, 290.0, 200.0, 26.0);
    if let Some(j) = seg(ui, hr, usize::from(o.source), &hear, &t("make.hear")) {
        o.source = j == 1;
    }
    let rate = {
        let p = app.project();
        p.track(o.track)
            .and_then(|t| t.clip(o.clip))
            .and_then(|c| c.audio.as_ref())
            .and_then(|a| p.audio_source(a.source))
            .map_or(48_000, |s| s.sample_rate)
    };
    let info = tf(
        "make.source",
        &[
            ("secs", &decimal(make.window_s(rate), 1)),
            ("len", &decimal(make.seconds, 1)),
        ],
    );
    words(ui, at(org, 250.0, 290.0, width - 250.0, 26.0), &info, true);
    let top = 328.0;
    match &make.kind {
        MakeKind::Riser(rs) | MakeKind::Downlifter(rs) => {
            let rs = rs.clone();
            length_deck(app, ui, o, make, at(org, 0.0, top, 186.0, 220.0));
            pitch_deck(app, ui, o, make, &rs, at(org, 194.0, top, 236.0, 220.0));
            filter_deck(app, ui, o, make, &rs, at(org, 438.0, top, 186.0, 220.0));
            space_deck(app, ui, o, make, &rs, at(org, 632.0, top, 196.0, 220.0));
            width_deck(app, ui, o, make, &rs, at(org, 836.0, top, 96.0, 220.0));
            end_deck(
                app,
                ui,
                o,
                make,
                &rs,
                at(org, 940.0, top, width - 940.0, 220.0),
            );
        }
        _ => super::clip_make_more::decks(app, ui, o, make, org, top, width),
    }
}

/// LONGITUD: the big number with − +, *Ends on* and where it ends and starts, *Aim again*.
pub(super) fn length_deck(app: &mut CantusApp, ui: &mut Ui, o: &mut Open, make: &Make, rect: Rect) {
    let s = Style::current();
    let k = s.k;
    deck(ui, rect, "make.band.length");
    let x = rect.left() + 12.0 * k;
    let w = rect.width() - 24.0 * k;
    let bars = bars_of(app, o);
    let field = Rect::from_min_size(Pos2::new(x, rect.top() + 34.0 * k), Vec2::new(w, 36.0 * k));
    with_brush(ui.painter(), |b| {
        crate::kit::well::paint(b, field, &s, State::REST, None);
        let n = Rect::from_min_size(
            field.min + Vec2::new(8.0 * k, 0.0),
            Vec2::new(34.0 * k, field.height()),
        );
        let n_words = bars.to_string();
        let big = Text::new(&n_words, Role::Title, s.t.text).align(Align2::CENTER_CENTER);
        let _ = text::paint(b, n, &big, s.tk() * 1.6);
        let u = Rect::from_min_size(
            field.min + Vec2::new(46.0 * k, 0.0),
            Vec2::new(70.0 * k, field.height()),
        );
        let unit = Text::key("make.bars_unit", Role::Body, s.t.text_dim).align(Align2::LEFT_CENTER);
        let _ = text::paint(b, u, &unit, s.tk());
    });
    for (j, (sign, delta)) in [("−", -1i32), ("+", 1)].iter().enumerate() {
        let left = field.right() - (52.0 - 26.0 * j as f32) * k;
        let br = Rect::from_min_size(
            Pos2::new(left, field.top() + 6.0 * k),
            Vec2::new(22.0 * k, 24.0 * k),
        );
        let next = (bars as i32 + delta).clamp(1, 16) as u32;
        if key(ui, br, sign, next != bars) {
            relay(app, o, make, make.kind.clone(), next, None);
        }
    }
    let line =
        |y: f32, h: f32| Rect::from_min_size(Pos2::new(x, rect.top() + y * k), Vec2::new(w, h * k));
    words(ui, line(80.0, 20.0), &t("make.aim"), true);
    let aims = [Aim::Section, Aim::Marker, Aim::Playhead];
    let names: Vec<String> = ["make.aim.section", "make.aim.marker", "make.aim.playhead"]
        .iter()
        .map(|x| t(x))
        .collect();
    let i = aims.iter().position(|a| *a == o.aim).unwrap_or(0);
    if let Some(j) = list(ui, o, "aim", line(102.0, 26.0), &names[i], &names) {
        o.aim = aims[j];
        super::clip_make_panel::aim_again(app, o, make, bars);
    }
    let (start, end, target) = {
        let p = app.project();
        let c = p.track(o.track).and_then(|t| t.clip(o.clip));
        let (st, en) = c.map_or((cantus_core::Ticks::ZERO, cantus_core::Ticks::ZERO), |c| {
            (c.start, c.end())
        });
        let name = p
            .sections
            .iter()
            .find(|x| x.start == en)
            .map(|x| x.name.clone())
            .or_else(|| {
                p.markers
                    .iter()
                    .find(|m| m.tick == en)
                    .map(|m| m.name.clone())
            });
        (st, en, name)
    };
    let (bar, _, _) = app.project().time_signature.bbt(end);
    let ends = match target {
        Some(n) => tf("make.ends_on", &[("name", &n), ("bar", &bar)]),
        None => tf("make.ends_at", &[("at", &bar_beat(app, end))]),
    };
    words(ui, line(140.0, 20.0), &ends, false);
    words(
        ui,
        line(160.0, 20.0),
        &tf("make.starts_at", &[("at", &bar_beat(app, start))]),
        true,
    );
    if key(ui, line(186.0, 26.0), &t("make.aim_again"), true) {
        super::clip_make_panel::aim_again(app, o, make, bars);
    }
}

fn pitch_deck(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    rs: &RiserSettings,
    rect: Rect,
) {
    let k = Style::current().k;
    deck(ui, rect, "make.band.pitch");
    let y = rect.top() + 96.0 * k;
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 66.0 * k, y),
        true,
        "make.semitones",
        rs.semitones,
        -24.0..=24.0,
        12.0,
        false,
        fmt_semis,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.semitones = v.round();
            }
        },
    );
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 176.0 * k, y),
        false,
        "make.curve",
        rs.tension * 100.0,
        -100.0..=100.0,
        60.0,
        false,
        fmt_curve,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.tension = v / 100.0;
            }
        },
    );
    let x = rect.left() + 12.0 * k;
    words(
        ui,
        Rect::from_min_size(
            Pos2::new(x, rect.top() + 160.0 * k),
            Vec2::new(200.0 * k, 18.0 * k),
        ),
        &t("make.formants"),
        true,
    );
    let fr = Rect::from_min_size(
        Pos2::new(x, rect.top() + 182.0 * k),
        Vec2::new(rect.width() - 24.0 * k, 26.0 * k),
    );
    let v = [Src::Key("make.voice.tape"), Src::Key("make.voice.voice")];
    let i = usize::from(rs.voice == MakeVoice::Voice);
    if let Some(j) = seg(ui, fr, i, &v, &t("make.formants")) {
        let mut m = make.clone();
        if let Some(r) = m.kind.riser_mut() {
            r.voice = if j == 0 {
                MakeVoice::Tape
            } else {
                MakeVoice::Voice
            };
        }
        set(app, o, "voice", m);
        app.end_gesture();
    }
}

fn filter_deck(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    rs: &RiserSettings,
    rect: Rect,
) {
    let k = Style::current().k;
    deck(ui, rect, "make.band.filter");
    let y = rect.top() + 92.0 * k;
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 34.0 * k, y),
        false,
        "make.filter_from",
        rs.filter_from_hz,
        20.0..=20_000.0,
        250.0,
        true,
        fmt_hz,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.filter_from_hz = v;
            }
        },
    );
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 94.0 * k, y),
        false,
        "make.filter_to",
        rs.filter_to_hz,
        20.0..=20_000.0,
        20_000.0,
        true,
        fmt_hz,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.filter_to_hz = v;
            }
        },
    );
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 154.0 * k, y),
        false,
        "make.resonance",
        rs.resonance * 100.0,
        0.0..=90.0,
        15.0,
        false,
        fmt_pct,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.resonance = v / 100.0;
            }
        },
    );
    let nr = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0 * k, rect.top() + 166.0 * k),
        Vec2::new(rect.width() - 20.0 * k, 20.0 * k),
    );
    words(ui, nr, &t("make.filter_note"), true);
    let nr2 = nr.translate(Vec2::new(0.0, 20.0 * k));
    words(ui, nr2, &t("make.filter_note2"), true);
}

fn space_deck(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    rs: &RiserSettings,
    rect: Rect,
) {
    let k = Style::current().k;
    deck(ui, rect, "make.band.space");
    let y = rect.top() + 92.0 * k;
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 50.0 * k, y),
        false,
        "make.reverb",
        rs.reverb * 100.0,
        0.0..=100.0,
        40.0,
        false,
        fmt_pct,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.reverb = v / 100.0;
            }
        },
    );
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.left() + 146.0 * k, y),
        false,
        "make.delay",
        rs.delay * 100.0,
        0.0..=100.0,
        25.0,
        false,
        fmt_pct,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.delay = v / 100.0;
            }
        },
    );
    let row = |y: f32, x: f32, w: f32| {
        Rect::from_min_size(
            Pos2::new(rect.left() + x * k, rect.top() + y * k),
            Vec2::new(w * k, 26.0 * k),
        )
    };
    words(ui, row(156.0, 12.0, 40.0), &t("make.note"), true);
    let names: Vec<String> = NOTES.iter().map(|(_, w)| w.to_string()).collect();
    let i = NOTES
        .iter()
        .position(|(b, _)| (*b - rs.delay_beats).abs() < 1e-9)
        .unwrap_or(1);
    if let Some(j) = list(
        ui,
        o,
        "note",
        row(156.0, 56.0, rect.width() / k - 68.0),
        &names[i],
        &names,
    ) {
        let mut m = make.clone();
        if let Some(r) = m.kind.riser_mut() {
            r.delay_beats = NOTES[j].0;
        }
        set(app, o, "delay-note", m);
        app.end_gesture();
    }
    words(
        ui,
        row(188.0, 12.0, rect.width() / k - 20.0),
        &t("make.space_note"),
        true,
    );
}

fn width_deck(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    rs: &RiserSettings,
    rect: Rect,
) {
    let s = Style::current();
    let k = s.k;
    deck(ui, rect, "make.band.width");
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.center().x, rect.top() + 92.0 * k),
        false,
        "make.width_end",
        rs.width * 100.0,
        0.0..=200.0,
        150.0,
        false,
        fmt_pct,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.width = v / 100.0;
            }
        },
    );
    let wr = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 168.0 * k),
        Vec2::new(rect.width() - 8.0 * k, 20.0 * k),
    );
    with_brush(ui.painter(), |b| {
        let tx =
            Text::key("make.width_from", Role::Body, s.t.text_dim).align(Align2::CENTER_CENTER);
        let _ = text::paint(b, wr, &tx, s.tk());
    });
}

fn end_deck(
    app: &mut CantusApp,
    ui: &mut Ui,
    o: &mut Open,
    make: &Make,
    rs: &RiserSettings,
    rect: Rect,
) {
    let k = Style::current().k;
    deck(ui, rect, "make.band.end");
    knob(
        app,
        ui,
        o,
        make,
        Pos2::new(rect.center().x, rect.top() + 88.0 * k),
        false,
        "make.level_from",
        rs.level_from_db,
        -48.0..=0.0,
        -12.0,
        false,
        fmt_db,
        |m, v| {
            if let Some(r) = m.kind.riser_mut() {
                r.level_from_db = v.round();
            }
        },
    );
    let x = rect.left() + 12.0 * k;
    let w = rect.width() - 24.0 * k;
    let line =
        |y: f32, h: f32| Rect::from_min_size(Pos2::new(x, rect.top() + y * k), Vec2::new(w, h * k));
    words(ui, line(146.0, 18.0), &t("make.silence"), true);
    let i = SILENCES
        .iter()
        .position(|b| (*b - rs.silence_beats).abs() < 1e-9)
        .unwrap_or(0);
    let lbl = [Src::Key("make.silence.none"), Src::Str("½"), Src::Str("1")];
    if let Some(j) = seg(ui, line(166.0, 24.0), i, &lbl, &t("make.silence")) {
        let mut m = make.clone();
        if let Some(r) = m.kind.riser_mut() {
            r.silence_beats = SILENCES[j];
        }
        set(app, o, "silence", m);
        app.end_gesture();
    }
    words(ui, line(194.0, 18.0), &t("make.beat_word"), true);
}
