//! The mastering assistant's window: the choices, what it hears against the target, the
//! octave balance drawn, the proposed chain and why, *Apply*, the A/B. Hand-drawn with the
//! kit (ADR 0024); movable, resizable, its body scrolls.

use super::{Done, Side};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::glyph::Glyph;
use crate::kit::text::{self, Role, Src, Text};
use crate::kit::{self, with_brush, Fill, Style};
use crate::views::workspace_settings as ws;
use crate::views::workspace_widgets as w;
use cantus_dsp::speculum::ear::{Reading, OCTAVES};
use egui::{pos2, vec2, Align2, Context, Id, Pos2, Rect, Sense, Ui, Vec2};

use super::super::targets::{CURVES, PLATFORMS};

/// The label column's width at 100 %.
const LABEL_W: f32 = 120.0;
const ROW_H: f32 = 26.0;

pub fn window(app: &mut CantusApp, ctx: &Context) {
    let s = Style::current();
    let screen = ctx.content_rect();
    let size = Vec2::new(620.0 * s.k, 800.0 * s.k).min(screen.size() - Vec2::new(32.0, 80.0));
    let mut open = true;
    egui::Window::new("cantus-mastering")
        .id(Id::new("cantus-mastering"))
        .title_bar(false)
        .frame(egui::Frame::NONE)
        .resizable(true)
        .default_size(size)
        .min_size(Vec2::new(400.0, 300.0).min(size))
        .default_pos(Pos2::new(
            screen.right() - size.x - 24.0,
            screen.top() + 60.0,
        ))
        .constrain(true)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.expand_to_include_rect(rect);
            ws::frame(ui, rect, &s);
            let header = Rect::from_min_size(rect.min, vec2(rect.width(), 30.0 * s.k));
            if ws::title(ui, header, &s, Glyph::Gear, "listen.panel.title") {
                open = false;
            }
            // r51:panels — the footer stays at the foot (board 11): Esc, *Listen again*,
            // Cancel and the primary; the body scrolls above it.
            let foot_h = (crate::kit::dialog::HEIGHT + 28.0) * s.k;
            let body = Rect::from_min_max(
                pos2(rect.left() + 20.0 * s.k, header.bottom() + 8.0 * s.k),
                pos2(rect.right() - 6.0 * s.k, rect.bottom() - foot_h),
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            let mut area = egui::ScrollArea::vertical()
                .id_salt("cantus-mastering-body")
                .auto_shrink([false, false]);
            if let Some(y) = app.listen.panel.scroll.take() {
                area = area.vertical_scroll_offset(y);
            }
            area.show(&mut child, |ui| {
                ui.set_width(body.width() - 14.0 * s.k);
                ui.spacing_mut().item_spacing = vec2(8.0 * s.k, 8.0 * s.k);
                contents(app, ui, &s);
            });
            let foot = Rect::from_min_max(
                pos2(rect.left() + 20.0 * s.k, rect.bottom() - foot_h),
                pos2(rect.right() - 20.0 * s.k, rect.bottom() - 8.0 * s.k),
            );
            let mut fui = ui.new_child(egui::UiBuilder::new().max_rect(foot));
            fui.set_clip_rect(rect.shrink(1.0));
            if footer(app, &mut fui) {
                open = false;
            }
        });
    list(app, ctx, &s);
    if !open {
        super::stop_ab(app);
        app.listen.panel.open = false;
        app.listen.panel.menu = None;
    }
}

/// A menu field with ‹ › that steps through `n` choices; the field itself opens their list
/// under it (`menu`).
#[allow(clippy::too_many_arguments)]
fn stepper(
    ui: &mut Ui,
    value: &str,
    name: &str,
    i: &mut usize,
    n: usize,
    width: f32,
    pick: super::Pick,
    menu: &mut Option<(super::Pick, Pos2)>,
) {
    let open = menu.is_some_and(|m| m.0 == pick);
    let (resp, c) = kit::widgets::menu_field(ui, value, true, open, name, width);
    if c.prev {
        *i = (*i + n - 1) % n;
    } else if c.next {
        *i = (*i + 1) % n;
    } else if c.open {
        *menu = if open {
            None
        } else {
            Some((pick, resp.rect.left_bottom() + vec2(0.0, 2.0)))
        };
    }
}

/// The open list of platforms or balances, over everything; a click outside closes it.
fn list(app: &mut CantusApp, ctx: &Context, s: &Style) {
    let Some((pick, at)) = app.listen.panel.menu else {
        return;
    };
    let names: Vec<String> = match pick {
        super::Pick::Platform => PLATFORMS.iter().map(|p| p.name.to_string()).collect(),
        super::Pick::Curve => CURVES.iter().map(|c| t(c.name_key)).collect(),
    };
    let sel = match pick {
        super::Pick::Platform => app.listen.panel.platform,
        super::Pick::Curve => app.listen.panel.curve,
    };
    let items: Vec<kit::menu::Item<'_>> = names
        .iter()
        .enumerate()
        .map(|(i, n)| kit::menu::Item::Action {
            label: Src::Str(n),
            check: kit::menu::Check::Radio(i == sel),
            shortcut: None,
            submenu: false,
            enabled: true,
        })
        .collect();
    let mut chosen = None;
    let area = egui::Area::new(Id::new("cantus-mastering-list"))
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .constrain(true)
        .show(ctx, |ui| {
            chosen = kit::widgets::menu_list(ui, &items, 220.0).1.clicked;
        });
    let _ = s;
    let p = &mut app.listen.panel;
    if let Some(i) = chosen {
        match pick {
            super::Pick::Platform => p.platform = i,
            super::Pick::Curve => p.curve = i,
        }
        p.menu = None;
    } else if area.response.clicked_elsewhere() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        p.menu = None;
    }
}

/// The footer (board 11): Esc cancels; *Listen again* once something was heard; Cancel;
/// the primary — *Listen and propose* before, *Apply to the master* after. Returns whether
/// the window closes.
fn footer(app: &mut CantusApp, ui: &mut Ui) -> bool {
    use crate::kit::dialog_parts as dp;
    let busy = app.listen.panel.running.is_some();
    let done = app.listen.panel.done.is_some();
    let replace = app.listen.panel.done.as_ref().is_some_and(|d| d.replace);
    let primary = if done {
        let removed = super::super::run::removed_names(app.project(), replace);
        if !removed.is_empty() {
            crate::i18n::tf_count("listen.panel.apply_replace", removed.len(), &[])
        } else if replace {
            t("listen.panel.apply")
        } else {
            t("listen.panel.apply_append")
        }
    } else {
        t("listen.panel.listen")
    };
    let again = t("panels51.dialog.master.again");
    let pressed = dp::footer(
        ui,
        done.then_some(again.as_str()),
        &t("record.ask.cancel"),
        &primary,
        !busy,
    );
    if pressed.primary {
        if done {
            super::apply(app);
        } else {
            super::start(app);
        }
    }
    if pressed.secondary && !busy {
        super::start(app);
    }
    pressed.cancel
}

/// A field's label above it (the board's three choices side by side).
fn above(ui: &mut Ui, key: &str, s: &Style) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0 * s.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            r,
            &Text::key(key, Role::Label, s.t.text_dim).align(Align2::LEFT_CENTER),
            s.tk(),
        );
    });
}

fn contents(app: &mut CantusApp, ui: &mut Ui, s: &Style) {
    use crate::kit::dialog_parts as dp;
    let has_chain = !app.project().master.effects.is_empty();
    let has_loop = app.project().loop_region.is_some();
    let busy = app.listen.panel.running.is_some();
    dp::lead(ui, &t("panels51.dialog.master.lead"));
    let reference = app.listen.panel.reference.as_ref().map(|(p, _)| {
        p.file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    });
    let mut load = false;
    let mut clear = false;
    let col_w = (ui.available_width() - 16.0 * s.k) / 3.0;
    {
        let p = &mut app.listen.panel;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0 * s.k;
            ui.vertical(|ui| {
                ui.set_width(col_w);
                above(ui, "listen.panel.platform", s);
                let name = PLATFORMS[p.platform].name;
                stepper(
                    ui,
                    name,
                    &t("listen.panel.platform"),
                    &mut p.platform,
                    PLATFORMS.len(),
                    col_w / s.k,
                    super::Pick::Platform,
                    &mut p.menu,
                );
            });
            ui.vertical(|ui| {
                ui.set_width(col_w);
                above(ui, "panels51.dialog.master.style", s);
                match &reference {
                    Some(file) => {
                        note(
                            ui,
                            &tf("listen.panel.reference_is", &[("file", file)]),
                            s,
                            false,
                        );
                    }
                    None => {
                        let words = t(CURVES[p.curve].name_key);
                        stepper(
                            ui,
                            &words,
                            &t("listen.panel.balance"),
                            &mut p.curve,
                            CURVES.len(),
                            col_w / s.k,
                            super::Pick::Curve,
                            &mut p.menu,
                        );
                    }
                }
            });
            ui.vertical(|ui| {
                ui.set_width(col_w);
                above(ui, "listen.panel.range", s);
                let labels = [
                    Src::Key("listen.panel.whole"),
                    Src::Key("listen.panel.loop"),
                ];
                let mut sel = usize::from(p.loop_only && has_loop);
                let can = has_loop || sel == 1;
                if crate::kit::chips::chips(ui, &mut sel, &labels, can, &t("listen.panel.range"))
                    .changed()
                {
                    p.loop_only = sel == 1;
                }
            });
        });
        // The platform's aim, and the balance from a reference instead of a style.
        let pl = &PLATFORMS[p.platform];
        let numbers = tf(
            "listen.panel.platform_numbers",
            &[
                ("lufs", &format!("{:.0}", pl.lufs)),
                ("ceiling", &format!("{:.1}", pl.ceiling_dbtp)),
            ],
        );
        ui.horizontal(|ui| {
            note(ui, &numbers, s, false);
            if reference.is_some() {
                clear = w::button(ui, Src::Key("listen.panel.clear"), 0.0, !busy).clicked();
            } else {
                load = w::button(ui, Src::Key("listen.panel.load"), 0.0, !busy).clicked();
            }
        });
        if has_chain {
            ui.horizontal(|ui| {
                w::row_label_left(ui, "listen.panel.chain_now", LABEL_W, ROW_H);
                let labels = [
                    Src::Key("listen.panel.replace"),
                    Src::Key("listen.panel.append"),
                ];
                let mut sel = usize::from(p.append);
                if crate::kit::chips::chips(
                    ui,
                    &mut sel,
                    &labels,
                    true,
                    &t("listen.panel.chain_now"),
                )
                .changed()
                {
                    p.append = sel == 1;
                }
            });
        }
    }
    if load {
        load_reference(app);
    }
    if clear {
        app.listen.panel.reference = None;
    }
    if let Some(r) = &app.listen.panel.running {
        let f = f32::from_bits(r.progress.load(std::sync::atomic::Ordering::Relaxed));
        let mut stop = false;
        ui.horizontal(|ui| {
            note(
                ui,
                &tf(
                    "listen.panel.listening",
                    &[("percent", &format!("{:.0}", f * 100.0))],
                ),
                s,
                false,
            );
            stop = w::button(ui, Src::Key("listen.panel.stop"), 0.0, true).clicked();
        });
        if stop {
            r.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    if let Some(e) = app.listen.panel.error.clone() {
        let width = ui.available_width();
        ws::wrapped(ui, &e, Role::Label, s.t.danger, width);
    }
    if app.listen.panel.done.is_some() {
        heard(app, ui, s);
    }
}

fn note(ui: &mut Ui, words: &str, s: &Style, warn: bool) {
    let color = if warn { s.t.danger } else { s.t.text_dim };
    let tx = Text::new(words, Role::Body, color).align(Align2::LEFT_CENTER);
    let width = ui
        .available_width()
        .min(text::measure(ui.ctx(), &tx, s.tk()).x + 4.0 * s.k);
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H * s.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(b, rect, &tx, s.tk());
    });
}

fn load_reference(app: &mut CantusApp) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(
            t("listen.panel.audio_files"),
            &["wav", "flac", "mp3", "ogg", "aif", "aiff"],
        )
        .pick_file()
    else {
        return;
    };
    match cantus_engine::samples::assets::decode_any(&path) {
        Ok(data) => {
            let mut ear = cantus_dsp::speculum::ear::Ear::new(data.rate as f32, 0.0);
            if data.channels >= 2 {
                let (l, r): (Vec<f32>, Vec<f32>) =
                    data.frames.chunks_exact(2).map(|f| (f[0], f[1])).unzip();
                ear.push(&l, &r);
            } else {
                ear.push(&data.frames, &data.frames);
            }
            app.listen.panel.reference = Some((path, ear.whole()));
        }
        Err(e) => app.listen.panel.error = Some(e),
    }
}

/// A level as the table shows it.
fn num(x: Option<f64>, unit: &str) -> String {
    match x {
        Some(v) if v.is_finite() => format!("{v:.1} {unit}"),
        _ => "—".into(),
    }
}

/// The table's rows: label key, then mix, master, target.
fn table_rows(d: &Done) -> Vec<(&'static str, String, String, String)> {
    let (a, b): (&Reading, &Reading) = (&d.proposal.before, &d.proposal.predicted);
    let tg = &d.proposal.target;
    let f = |x: f32| Some(x as f64);
    vec![
        (
            "listen.panel.integrated",
            num(a.integrated_lufs, "LUFS"),
            num(b.integrated_lufs, "LUFS"),
            num(Some(tg.platform.lufs), "LUFS"),
        ),
        (
            "listen.panel.true_peak",
            num(f(a.true_peak_dbtp), "dBTP"),
            num(f(b.true_peak_dbtp), "dBTP"),
            format!("≤ {:.1} dBTP", tg.platform.ceiling_dbtp),
        ),
        (
            "listen.panel.lra",
            num(a.range_lu, "LU"),
            num(b.range_lu, "LU"),
            format!("{:.0}–{:.0} LU", tg.lra.0, tg.lra.1),
        ),
        (
            "listen.panel.short_term",
            num(a.short_term_max_lufs, "LUFS"),
            num(b.short_term_max_lufs, "LUFS"),
            String::new(),
        ),
        (
            "listen.panel.width",
            num(f(a.width_db), "dB"),
            num(f(b.width_db), "dB"),
            num(f(tg.width_db), "dB"),
        ),
        (
            "listen.panel.mono",
            num(a.mono_loss_lu, "LU"),
            num(b.mono_loss_lu, "LU"),
            String::new(),
        ),
        (
            "listen.panel.correlation",
            a.correlation_min.map_or("—".into(), |c| format!("{c:.2}")),
            b.correlation_min.map_or("—".into(), |c| format!("{c:.2}")),
            String::new(),
        ),
    ]
}

/// What was heard and proposed (board 11): the three numbers that matter as tiles (now →
/// proposed, the target under), the chain as cards in their units' hues with why each is
/// there, the A/B; the full table and the octave chart folded under «Details».
fn heard(app: &mut CantusApp, ui: &mut Ui, s: &Style) {
    use crate::kit::dialog_parts::{self as dp, Tile};
    let k = s.k;
    let Some(d) = app.listen.panel.done.as_ref() else {
        return;
    };
    dp::head(ui, &t("panels51.dialog.master.heard"));
    let (a, b): (&Reading, &Reading) = (&d.proposal.before, &d.proposal.predicted);
    let tg = &d.proposal.target;
    let pair = |x: Option<f64>, y: Option<f64>| {
        let f = |v: Option<f64>| match v {
            Some(v) if v.is_finite() => format!("{v:.1}"),
            _ => "—".into(),
        };
        // No-break spaces: a value's first space parts the number from its unit.
        format!("{}\u{a0}→\u{a0}{}", f(x), f(y))
    };
    dp::tiles(
        ui,
        &[
            Tile {
                value: pair(a.integrated_lufs, b.integrated_lufs),
                unit: "LUFS".into(),
                what: tf(
                    "panels51.dialog.master.integrated",
                    &[("goal", &format!("{:.0}", tg.platform.lufs))],
                ),
            },
            Tile {
                value: pair(Some(a.true_peak_dbtp as f64), Some(b.true_peak_dbtp as f64)),
                unit: "dBTP".into(),
                what: tf(
                    "panels51.dialog.master.true_peak",
                    &[("goal", &format!("{:.1}", tg.platform.ceiling_dbtp))],
                ),
            },
            Tile {
                value: pair(a.range_lu, b.range_lu),
                unit: "LU".into(),
                what: tf(
                    "panels51.dialog.master.range",
                    &[
                        ("lo", &format!("{:.0}", tg.lra.0)),
                        ("hi", &format!("{:.0}", tg.lra.1)),
                    ],
                ),
            },
        ],
    );
    // The chain and why, a card per unit in its hue.
    dp::head(ui, &t("listen.panel.chain"));
    let lines: Vec<(String, String, egui::Color32)> = d
        .proposal
        .why
        .iter()
        .map(|why| {
            let args: Vec<(&str, &dyn std::fmt::Display)> = why
                .args
                .iter()
                .map(|(k, v)| (*k, v as &dyn std::fmt::Display))
                .collect();
            let hue = s.t.hue(crate::views::fx::frame::hue_of(why.kind));
            (t(why.kind.name_key()), tf(why.key, &args), hue)
        })
        .collect();
    for (unit, why, hue) in &lines {
        let width = ui.available_width();
        let lines_ = crate::kit::prose::wrap(ui.ctx(), why, Role::Label, s.tk(), width - 26.0 * k);
        let h = 24.0 * k + lines_.height() + 6.0 * k;
        let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        with_brush(ui.painter(), |b| {
            let rr = b.snap_rect(r);
            b.rrect(rr, s.r(6.0), Fill::Solid(dp::tile_fill(s)));
            b.rrect(
                Rect::from_min_size(rr.min, vec2(3.0 * k, rr.height())),
                s.r(1.5),
                Fill::Solid(*hue),
            );
            let _ = text::paint(
                b,
                Rect::from_min_size(
                    rr.min + vec2(14.0 * k, 3.0 * k),
                    vec2(width - 28.0 * k, 20.0 * k),
                ),
                &Text::new(unit, Role::Control, s.t.text).align(Align2::LEFT_CENTER),
                s.tk(),
            );
            let _ = crate::kit::prose::paint(
                b,
                Rect::from_min_size(
                    rr.min + vec2(14.0 * k, 23.0 * k),
                    vec2(width - 26.0 * k, lines_.height()),
                ),
                &lines_,
                Role::Label,
                s.tk(),
                s.t.text_dim,
                Align2::LEFT_TOP,
            );
        });
    }
    let replace = d.replace;
    let d_short = d.proposal.short_of_target_lu;
    let source = format!(
        "{} ({})",
        d.proposal.target.platform.source, d.proposal.target.platform.checked
    );
    let playing = app.listen.panel.ab.map(|(side, _)| side);
    let removed = super::super::run::removed_names(app.project(), replace);
    // Compare: Off · A · Mix · B · Master.
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(80.0 * k, 24.0 * k), Sense::hover());
        with_brush(ui.painter(), |b| {
            let _ = text::paint(
                b,
                r,
                &Text::key("panels51.dialog.master.compare", Role::Control, s.t.text)
                    .align(Align2::LEFT_CENTER),
                s.tk(),
            );
        });
        let labels = [
            Src::Key("listen.panel.ab_off"),
            Src::Key("listen.panel.ab_mix"),
            Src::Key("listen.panel.ab_master"),
        ];
        let mut sel = match playing {
            None => 0,
            Some(Side::Mix) => 1,
            Some(Side::Master) => 2,
        };
        if crate::kit::chips::chips(ui, &mut sel, &labels, true, &t("listen.panel.ab")).changed() {
            match sel {
                1 => super::play_ab(app, Side::Mix),
                2 => super::play_ab(app, Side::Master),
                _ => super::stop_ab(app),
            }
        }
    });
    let width = ui.available_width();
    // What must not be missed stays out of the fold.
    if let Some(lu) = d_short {
        ws::wrapped(
            ui,
            &tf("listen.panel.short", &[("lu", &format!("{lu:.1}"))]),
            Role::Label,
            s.t.danger,
            width,
        );
    }
    if !removed.is_empty() {
        ws::wrapped(
            ui,
            &tf("listen.panel.removes", &[("effects", &removed.join(", "))]),
            Role::Label,
            s.t.text_dim,
            width,
        );
    }
    if !super::super::run::post_moves(app.project()).is_empty() {
        ws::wrapped(
            ui,
            &t("listen.panel.post_moves"),
            Role::Label,
            s.t.danger,
            width,
        );
    }
    let Some(d) = app.listen.panel.done.as_ref() else {
        return;
    };
    dp::details(
        ui,
        Id::new("cantus-mastering-details"),
        &t("panels51.dialog.master.details"),
        |ui| {
            table(ui, d, s);
            ui.add_space(4.0 * k);
            let width = ui.available_width();
            let (chart, _) = ui.allocate_exact_size(vec2(width, 150.0 * k), Sense::hover());
            spectrum(ui, chart, d, s);
            ws::wrapped(
                ui,
                &t("listen.panel.ab_note"),
                Role::Label,
                s.t.text_dim,
                width,
            );
            ws::wrapped(
                ui,
                &tf("listen.panel.source", &[("source", &source)]),
                Role::Label,
                s.t.text_dim,
                width,
            );
        },
    );
}

/// The full table: a label column, then mix | proposed master | target.
fn table(ui: &mut Ui, d: &Done, s: &Style) {
    let k = s.k;
    let rows = table_rows(d);
    let width = ui.available_width();
    let h = ROW_H * k * (rows.len() + 1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let col = (width - LABEL_W * k) / 3.0;
    with_brush(ui.painter(), |b| {
        b.rrect(rect, s.r(4.0), Fill::Solid(s.t.strip));
        let cell = |i: usize, c: usize| {
            let x = if c == 0 {
                rect.left()
            } else {
                rect.left() + LABEL_W * k + col * (c - 1) as f32
            };
            let wdt = if c == 0 { LABEL_W * k } else { col };
            Rect::from_min_size(
                pos2(x, rect.top() + ROW_H * k * i as f32),
                vec2(wdt, ROW_H * k),
            )
            .shrink2(vec2(8.0 * k, 0.0))
        };
        for (c, key) in [
            "",
            "listen.panel.mix",
            "listen.panel.master",
            "listen.panel.goal",
        ]
        .iter()
        .enumerate()
        {
            if !key.is_empty() {
                let _ = text::paint(
                    b,
                    cell(0, c),
                    &Text::key(key, Role::Label, s.t.label).align(Align2::RIGHT_CENTER),
                    s.tk(),
                );
            }
        }
        for (i, (key, a, m, g)) in rows.iter().enumerate() {
            let r = i + 1;
            if r % 2 == 0 {
                b.rect(
                    Rect::from_min_size(
                        pos2(rect.left(), rect.top() + ROW_H * k * r as f32),
                        vec2(width, ROW_H * k),
                    ),
                    Fill::Solid(kit::color::with_alpha(s.t.text, 0.04)),
                );
            }
            let _ = text::paint(
                b,
                cell(r, 0),
                &Text::key(key, Role::Body, s.t.text_dim).align(Align2::LEFT_CENTER),
                s.tk(),
            );
            for (c, v, ink) in [(1, a, s.t.text_dim), (2, m, s.t.text), (3, g, s.t.text_dim)] {
                let _ = text::paint(
                    b,
                    cell(r, c),
                    &Text::new(v, Role::Value, ink).align(Align2::RIGHT_CENTER),
                    s.tk(),
                );
            }
        }
    });
}

/// The octave chart (see [`heard`]): every value relative to its own mean over 63 Hz …
/// 8 kHz, ±12 dB.
fn spectrum(ui: &Ui, rect: Rect, d: &Done, s: &Style) {
    let k = s.k;
    let shape = |o: &[f32; OCTAVES]| {
        let mean = (1..=8).map(|i| o[i]).filter(|x| x.is_finite()).sum::<f32>() / 8.0;
        std::array::from_fn::<f32, OCTAVES, _>(
            |i| if o[i].is_finite() { o[i] - mean } else { -40.0 },
        )
    };
    let mix = shape(&d.proposal.before.octaves_db);
    let master = shape(&d.proposal.predicted.octaves_db);
    let target = shape(&d.proposal.target.curve);
    let plot = Rect::from_min_max(
        pos2(rect.left() + 40.0 * k, rect.top() + 8.0 * k),
        pos2(rect.right() - 8.0 * k, rect.bottom() - 22.0 * k),
    );
    let y = |db: f32| plot.center().y - db.clamp(-12.0, 12.0) / 12.0 * plot.height() * 0.5;
    let colw = plot.width() / OCTAVES as f32;
    let x = |o: usize| plot.left() + colw * (o as f32 + 0.5);
    with_brush(ui.painter(), |b| {
        b.rrect(rect, s.r(4.0), Fill::Solid(s.t.strip));
        for db in [-12.0f32, -6.0, 0.0, 6.0, 12.0] {
            let c = if db == 0.0 { s.t.grid_strong } else { s.t.grid };
            b.hline(plot.left(), plot.right(), y(db), b.px(), c);
            let lr = Rect::from_min_max(
                pos2(rect.left(), y(db) - 8.0 * k),
                pos2(plot.left() - 4.0 * k, y(db) + 8.0 * k),
            );
            let _ = text::paint(
                b,
                lr,
                &Text::new(&format!("{db:+.0}"), Role::Micro, s.t.text_dim)
                    .align(Align2::RIGHT_CENTER),
                s.tk(),
            );
        }
        #[allow(clippy::needless_range_loop)] // `o` is also the band's place
        for o in 0..OCTAVES {
            let bar = Rect::from_min_max(
                pos2(x(o) - colw * 0.3, y(mix[o].max(0.0)).min(y(0.0))),
                pos2(x(o) + colw * 0.3, y(mix[o].min(0.0)).max(y(0.0))),
            );
            b.rect(bar, Fill::Solid(kit::color::with_alpha(s.t.text_dim, 0.45)));
            let words = cantus_dsp::speculum::ear::OCTAVE_NAMES[o];
            let lr =
                Rect::from_center_size(pos2(x(o), plot.bottom() + 11.0 * k), vec2(colw, 16.0 * k));
            let _ = text::paint(b, lr, &Text::new(words, Role::Micro, s.t.text_dim), s.tk());
        }
        let pts: Vec<Pos2> = (0..OCTAVES).map(|o| pos2(x(o), y(master[o]))).collect();
        b.polyline(&pts, 2.0 * k, s.t.brand_bright);
        for (o, v) in target.iter().enumerate() {
            b.circle_stroke(pos2(x(o), y(*v)), 3.5 * k, 1.5 * k, s.t.highlight);
        }
    });
    // The legend, under the title row of the chart.
    let legend = Rect::from_min_size(
        pos2(plot.left() + 6.0 * k, plot.top()),
        vec2(plot.width(), 14.0 * k),
    );
    with_brush(ui.painter(), |b| {
        let words = t("listen.panel.legend");
        let _ = text::paint(
            b,
            legend,
            &Text::new(&words, Role::Micro, s.t.text_dim).align(Align2::LEFT_CENTER),
            s.tk(),
        );
    });
}
