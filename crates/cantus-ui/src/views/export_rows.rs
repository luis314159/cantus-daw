//! The export dialog's rows: what, format and quality, rate, channels, dither, loudness,
//! tags. Each row is a caption and a kit control; a menu field opens a kit menu.

use super::export_dialog::{band_row, pick, put, row};
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::Src;
use crate::kit::widgets::{menu_field, segmented};
use crate::kit::Style;
use cantus_export::{
    Channels, Depth, Dither, ExportSettings, Format, Mp3Mode, Rate, Scope, CEILINGS, LUFS_TARGETS,
    MP3_BITRATES, MP3_VBR, OGG_QUALITIES, RATES,
};
use egui::Ui;

/// The tails offered after the music, seconds.
const TAILS: [f32; 7] = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 15.0];

/// A row's control, at 100 %: what is left of the row after its caption, so every
/// control ends on the bands' right edge.
fn width(ui: &Ui) -> f32 {
    let s = Style::current();
    (ui.available_width() / s.k - 1.0).max(160.0)
}

fn seg(ui: &mut Ui, selected: usize, labels: &[Src<'_>], name: &str) -> Option<usize> {
    let mut i = selected;
    let wd = width(ui);
    let r = segmented(ui, &mut i, labels, name, wd).rect;
    let n = labels.len() as f32;
    for j in 0..labels.len() {
        let w = r.width() / n;
        let x = r.left() + w * j as f32;
        let seg = egui::Rect::from_min_size(egui::pos2(x, r.top()), egui::vec2(w, r.height()));
        put(ui, format!("{name}#{j}"), seg);
    }
    (i != selected).then_some(i)
}

fn field(ui: &mut Ui, value: &str, name: &str) -> egui::Response {
    let wd = width(ui);
    let r = menu_field(ui, value, false, false, name, wd).0;
    put(ui, name, r.rect);
    r
}

/// A check row of the kit (`interop::form::choice`), published as `name`; returns whether
/// it was clicked.
fn check(ui: &mut Ui, on: bool, label: &str, name: &str) -> bool {
    let r = ui.vertical(|ui| super::interop::form::choice(ui, on, true, label));
    put(ui, name, r.response.rect);
    r.inner
}

pub fn khz(hz: u32) -> String {
    if hz.is_multiple_of(1000) {
        format!("{} kHz", hz / 1000)
    } else {
        format!("{:.1} kHz", hz as f32 / 1000.0)
    }
}

/// Every row.
///
/// r51:panels — board 11: the numbers that matter as tiles first (length, size, loudness,
/// format), live as the choices change; then what, the format and the loudness; the rows
/// seldom touched (the tail, the sample rate, MP3's bit-rate mode) and the tags folded under
/// «Details».
pub fn body(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    numbers(app, ui, d);
    what(app, ui, d);
    format(app, ui, d);
    loudness(ui, d);
    let summary_words = t("panels51.export.details");
    let (_, r) = crate::kit::dialog_parts::details_at(
        ui,
        egui::Id::new("cantus-export-details"),
        &summary_words,
        |ui| {
            tail_row(ui, d);
            rate_row(app, ui, d);
            if d.format == Format::Mp3 {
                mp3_mode(app, ui, d);
            }
            tags(ui, d);
        },
    );
    put(ui, "details", r);
}

/// The song's length as the export renders it, in seconds: the range (or the song), and the
/// tail after it.
pub fn length_seconds(app: &CantusApp, d: &ExportSettings) -> f64 {
    let music = match super::export::range(app, d.scope) {
        Some((from, to)) => crate::views::bars::seconds_between(app.project(), from, to),
        None => crate::record_mode::song_seconds(app.project()),
    };
    music + d.tail_seconds as f64
}

/// How many files the export writes: one, or one per stem.
pub fn files(app: &CantusApp, d: &ExportSettings) -> usize {
    if d.scope == Scope::Stems {
        crate::views::interop::stem_specs(app.project(), d.stems.tracks, d.stems.master)
            .len()
            .max(1)
    } else {
        1
    }
}

/// The bytes the export will write, about: the format's rate of bytes over the length, for
/// each file (FLAC at about 55 % of the WAV it holds).
pub fn estimated_bytes(app: &CantusApp, d: &ExportSettings) -> u64 {
    let session = app.engine.sample_rate.round() as u32;
    let rate = d.file_rate(session) as f64;
    let ch = if d.channels == Channels::Mono {
        1.0
    } else {
        2.0
    };
    let secs = length_seconds(app, d);
    let per_second = match d.format {
        Format::Wav => rate * ch * f64::from(d.depth.bits()) / 8.0,
        Format::Flac => rate * ch * f64::from(d.flac_depth().bits()) / 8.0 * 0.55,
        Format::Mp3 => {
            let kbps = match d.mp3 {
                Mp3Mode::Cbr(k) => k as f64,
                Mp3Mode::Vbr(v) => vbr_kbps(v) as f64,
            };
            kbps * 1000.0 / 8.0
        }
        Format::Ogg => ogg_kbps(d.ogg_quality) as f64 * 1000.0 / 8.0,
    };
    (per_second * secs * files(app, d) as f64).round() as u64
}

/// «3:42», «0:07».
fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The four numbers that matter, as tiles over the form (board 11).
fn numbers(app: &CantusApp, ui: &mut Ui, d: &ExportSettings) {
    use crate::kit::dialog_parts::{tiles, Tile};
    let session = app.engine.sample_rate.round() as u32;
    let n = files(app, d);
    let length = Tile {
        value: clock(length_seconds(app, d)),
        unit: String::new(),
        what: if n > 1 {
            tf(
                "panels51.export.length_stems",
                &[("n", &n), ("tail", &format!("{:.1}", d.tail_seconds))],
            )
        } else {
            tf(
                "panels51.export.length",
                &[("tail", &format!("{:.1}", d.tail_seconds))],
            )
        },
    };
    let bytes = estimated_bytes(app, d);
    let (value, unit) = crate::record_mode::size_parts(bytes);
    let size = Tile {
        value,
        unit,
        what: t(if d.format == Format::Wav {
            "panels51.export.size_exact"
        } else {
            "panels51.export.size_about"
        }),
    };
    let loud = match (d.normalises(), d.loudness.target_lufs) {
        (true, Some(l)) => Tile {
            value: format!("{l:.0}").replace('-', "−"),
            unit: "LUFS".into(),
            what: tf(
                "panels51.export.ceiling",
                &[(
                    "dbtp",
                    &format!("{:.1}", d.loudness.ceiling_dbtp).replace('-', "−"),
                )],
            ),
        },
        _ => Tile {
            value: t("panels51.export.mixed"),
            unit: String::new(),
            what: t(if d.scope == Scope::Stems {
                "panels51.export.stems_level"
            } else {
                "panels51.export.not_normalised"
            }),
        },
    };
    let quality = match d.format {
        Format::Wav => match d.depth {
            Depth::Float32 => "32 f".to_string(),
            dd => format!("{} bit", dd.bits()),
        },
        Format::Flac => format!("{} bit", d.flac_depth().bits()),
        Format::Mp3 => match d.mp3 {
            Mp3Mode::Cbr(k) => format!("{k} kbps"),
            Mp3Mode::Vbr(v) => format!("V{v}"),
        },
        Format::Ogg => format!("q{}", d.ogg_quality),
    };
    let ch = if d.channels == Channels::Mono {
        t("export_audio.mono")
    } else {
        t("export_audio.stereo")
    };
    let format = Tile {
        value: d.format.label().to_string(),
        unit: quality,
        what: format!("{} · {ch}", khz(d.file_rate(session))),
    };
    let rects = tiles(ui, &[length, size, loud, format]);
    for (name, r) in ["tile.length", "tile.size", "tile.loudness", "tile.format"]
        .iter()
        .zip(rects)
    {
        put(ui, *name, r);
    }
}

/// The line under the range: the bars it covers (its last bar is the one holding its last
/// tick — the end is exclusive) and how long it lasts; `None` for the song and stems.
pub fn range_note(app: &CantusApp, scope: Scope) -> Option<String> {
    let (from, to) = super::export::range(app, scope)?;
    let p = app.project();
    // Through the tempo map and the metre changes (ADR 0060).
    let secs = crate::views::bars::seconds_between(p, from, to);
    let last = (to - cantus_core::Ticks(1)).max(from);
    let (a, b) = (
        crate::views::bars::bbt(p, from).0,
        crate::views::bars::bbt(p, last).0,
    );
    let key = if scope == Scope::Loop {
        "export_audio.loop"
    } else {
        "export_audio.selection"
    };
    Some(tf(
        key,
        &[("from", &a), ("to", &b), ("seconds", &format!("{secs:.1}"))],
    ))
}

fn what(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    band_row(ui, "export_audio.band.what");
    // Between markers (round 29, ADR 0060): the markers around the playhead, until two
    // are picked below.
    let markers_scope = match d.scope {
        Scope::Markers { .. } => d.scope,
        _ => default_markers(app),
    };
    let scopes = [
        Scope::Song,
        Scope::Selection,
        Scope::Loop,
        markers_scope,
        Scope::Stems,
    ];
    let labels = [
        Src::Key("export_audio.scope.song"),
        Src::Key("export_audio.scope.selection"),
        Src::Key("export_audio.scope.loop"),
        Src::Key("tempo.export.markers"),
        Src::Key("export_audio.scope.stems"),
    ];
    let at = scopes
        .iter()
        .position(|s| std::mem::discriminant(s) == std::mem::discriminant(&d.scope))
        .unwrap_or(0);
    if let Some(i) = row(ui, "export_audio.row.what", |ui| {
        seg(ui, at, &labels, "export_audio.row.what")
    }) {
        // A range the project does not have is not chosen: the segment stays where it
        // was and the note under it says what to do (until the dialog closes).
        if super::export::available(app, scopes[i]) {
            d.scope = scopes[i];
            app.export.asked = None;
        } else {
            app.export.asked = Some(scopes[i]);
        }
    }
    match app.export.asked {
        Some(Scope::Selection) => {
            super::workspace_settings::note(ui, &t("export_audio.no_selection"), true)
        }
        Some(Scope::Loop) => super::workspace_settings::note(ui, &t("export_audio.no_loop"), true),
        Some(Scope::Markers { .. }) => {
            // Fewer than two markers, or two that make no range (review 2).
            let key = if app.project().markers.len() < 2 {
                "tempo.export.no_markers"
            } else {
                "tempo.export.two_markers"
            };
            super::workspace_settings::note(ui, &t(key), true)
        }
        _ => {}
    }
    if let Scope::Markers { from, to } = d.scope {
        marker_rows(app, ui, d, from, to);
        // A marker of the pair gone while the dialog is open: said, never the song.
        if !super::export::available(app, d.scope) && app.export.asked.is_none() {
            super::workspace_settings::note(ui, &t("tempo.export.two_markers"), true);
        }
    }
    if let Some(text) = range_note(app, d.scope) {
        super::workspace_settings::note(ui, &text, false);
    }
    if d.scope == Scope::Stems {
        let at = usize::from(d.stems.tracks);
        let labels = [
            Src::Key("export_audio.stems.strips"),
            Src::Key("export_audio.stems.tracks"),
        ];
        if let Some(i) = row(ui, "export_audio.row.stems", |ui| {
            seg(ui, at, &labels, "export_audio.row.stems")
        }) {
            d.stems.tracks = i == 1;
        }
        let master_chain = !app.project().master.effects.is_empty();
        row(ui, "export_audio.row.include", |ui| {
            ui.vertical(|ui| {
                let master = t("interop.stems.master");
                if check(ui, d.stems.master, &master, "stems.master") {
                    d.stems.master = !d.stems.master;
                }
                let silent = t("interop.stems.keep_silent");
                if check(ui, d.stems.keep_silent, &silent, "stems.keep_silent") {
                    d.stems.keep_silent = !d.stems.keep_silent;
                }
                let through = t("master.stems.through");
                if master_chain && check(ui, d.stems.through_master, &through, "stems.through") {
                    d.stems.through_master = !d.stems.through_master;
                }
            });
        });
    }
}

/// The tail after the music (in «Details»).
fn tail_row(ui: &mut Ui, d: &mut ExportSettings) {
    let tail = format!("{:.1} s", d.tail_seconds);
    let f = row(ui, "export_audio.row.tail", |ui| {
        field(ui, &tail, "export_audio.row.tail")
    });
    let options: Vec<(u32, String)> = TAILS
        .iter()
        .map(|s| ((s * 10.0) as u32, format!("{s:.1} s")))
        .collect();
    if let Some(v) = pick(&f, &options, (d.tail_seconds * 10.0).round() as u32) {
        d.tail_seconds = v as f32 / 10.0;
    }
}

fn format(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    band_row(ui, "export_audio.band.format");
    let labels: Vec<Src<'_>> = Format::ALL.iter().map(|f| Src::Str(f.label())).collect();
    let at = Format::ALL.iter().position(|f| *f == d.format).unwrap_or(0);
    if let Some(i) = row(ui, "export_audio.row.format", |ui| {
        seg(ui, at, &labels, "export_audio.row.format")
    }) {
        d.format = Format::ALL[i];
    }
    match d.format {
        Format::Wav => {
            let depths = [Depth::Int16, Depth::Int24, Depth::Float32];
            let labels = [
                Src::Key("export_audio.depth.16"),
                Src::Key("export_audio.depth.24"),
                Src::Key("export_audio.depth.32f"),
            ];
            let at = depths.iter().position(|x| *x == d.depth).unwrap_or(1);
            if let Some(i) = row(ui, "export_audio.row.depth", |ui| {
                seg(ui, at, &labels, "export_audio.row.depth")
            }) {
                d.depth = depths[i];
            }
        }
        Format::Flac => {
            let labels = [
                Src::Key("export_audio.depth.16"),
                Src::Key("export_audio.depth.24"),
            ];
            let at = usize::from(d.flac_depth() == Depth::Int24);
            if let Some(i) = row(ui, "export_audio.row.depth", |ui| {
                seg(ui, at, &labels, "export_audio.row.depth")
            }) {
                d.depth = if i == 0 { Depth::Int16 } else { Depth::Int24 };
            }
        }
        Format::Mp3 => mp3_quality(app, ui, d),
        Format::Ogg => {
            let q = tf(
                "export_audio.ogg_q",
                &[("q", &d.ogg_quality), ("kbps", &ogg_kbps(d.ogg_quality))],
            );
            let f = row(ui, "export_audio.row.quality", |ui| {
                field(ui, &q, "export_audio.row.quality")
            });
            let options: Vec<(u8, String)> = OGG_QUALITIES
                .iter()
                .map(|q| {
                    (
                        *q,
                        tf("export_audio.ogg_q", &[("q", q), ("kbps", &ogg_kbps(*q))]),
                    )
                })
                .collect();
            if let Some(v) = pick(&f, &options, d.ogg_quality) {
                d.ogg_quality = v;
            }
        }
    }
    let at = usize::from(d.channels == Channels::Mono);
    let labels = [
        Src::Key("export_audio.stereo"),
        Src::Key("export_audio.mono"),
    ];
    if let Some(i) = row(ui, "export_audio.row.channels", |ui| {
        seg(ui, at, &labels, "export_audio.row.channels")
    }) {
        d.channels = if i == 0 {
            Channels::Stereo
        } else {
            Channels::Mono
        };
    }
    if d.dithers() {
        let modes = [Dither::Off, Dither::Tpdf, Dither::Shaped];
        let labels = [
            Src::Key("export_audio.dither.off"),
            Src::Key("export_audio.dither.tpdf"),
            Src::Key("export_audio.dither.shaped"),
        ];
        let at = modes.iter().position(|m| *m == d.dither).unwrap_or(1);
        if let Some(i) = row(ui, "export_audio.row.dither", |ui| {
            seg(ui, at, &labels, "export_audio.row.dither")
        }) {
            d.dither = modes[i];
        }
    }
}

/// libvorbis's nominal bitrate for 44.1 kHz stereo at a quality.
fn ogg_kbps(q: u8) -> u32 {
    [64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 500][q.min(10) as usize]
}

/// LAME's typical average for a VBR level.
fn vbr_kbps(v: u8) -> u32 {
    [245, 225, 190, 175, 165, 130, 115, 100, 85, 65][v.min(9) as usize]
}

/// MP3's bit-rate mode, constant or variable (in «Details»).
fn mp3_mode(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    remember_mp3(app, d);
    let vbr = matches!(d.mp3, Mp3Mode::Vbr(_));
    let labels = [Src::Key("export_audio.cbr"), Src::Key("export_audio.vbr")];
    if let Some(i) = row(ui, "export_audio.row.mode", |ui| {
        seg(ui, usize::from(vbr), &labels, "export_audio.row.mode")
    }) {
        d.mp3 = if i == 0 {
            Mp3Mode::Cbr(app.export.mp3_cbr.unwrap_or(320))
        } else {
            Mp3Mode::Vbr(app.export.mp3_vbr.unwrap_or(0))
        };
    }
}

/// Each mode keeps its own last choice while the dialog is open.
fn remember_mp3(app: &mut CantusApp, d: &ExportSettings) {
    match d.mp3 {
        Mp3Mode::Cbr(k) => app.export.mp3_cbr = Some(k),
        Mp3Mode::Vbr(v) => app.export.mp3_vbr = Some(v),
    }
}

/// MP3's quality: the bit rate, or the VBR level.
fn mp3_quality(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    remember_mp3(app, d);
    let (value, options): (String, Vec<(Mp3Mode, String)>) = match d.mp3 {
        Mp3Mode::Cbr(k) => (
            format!("{k} kbps"),
            MP3_BITRATES
                .iter()
                .map(|k| (Mp3Mode::Cbr(*k), format!("{k} kbps")))
                .collect(),
        ),
        Mp3Mode::Vbr(v) => (
            tf(
                "export_audio.vbr_level",
                &[("v", &v), ("kbps", &vbr_kbps(v))],
            ),
            MP3_VBR
                .iter()
                .map(|v| {
                    let text = tf(
                        "export_audio.vbr_level",
                        &[("v", v), ("kbps", &vbr_kbps(*v))],
                    );
                    (Mp3Mode::Vbr(*v), text)
                })
                .collect(),
        ),
    };
    let f = row(ui, "export_audio.row.quality", |ui| {
        field(ui, &value, "export_audio.row.quality")
    });
    if let Some(m) = pick(&f, &options, d.mp3) {
        d.mp3 = m;
    }
}

fn rate_row(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings) {
    let session = app.engine.sample_rate.round() as u32;
    let label = |r: Rate| match r {
        Rate::Session => tf("export_audio.rate.session", &[("rate", &khz(session))]),
        Rate::Hz(hz) => khz(hz),
    };
    let value = label(d.rate);
    let f = row(ui, "export_audio.row.rate", |ui| {
        field(ui, &value, "export_audio.row.rate")
    });
    let mut options = vec![(Rate::Session, label(Rate::Session))];
    for hz in RATES {
        if d.format.carries(hz) {
            options.push((Rate::Hz(hz), khz(hz)));
        }
    }
    if let Some(r) = pick(&f, &options, d.rate) {
        d.rate = r;
    }
    let written = d.file_rate(session);
    let asked = match d.rate {
        Rate::Session => session,
        Rate::Hz(hz) => hz,
    };
    if written != asked {
        let text = tf("export_audio.rate.instead", &[("rate", &khz(written))]);
        super::workspace_settings::note(ui, &text, false);
    }
}

fn loudness(ui: &mut Ui, d: &mut ExportSettings) {
    band_row(ui, "export_audio.band.loudness");
    if d.scope == Scope::Stems {
        super::workspace_settings::note(ui, &t("export_audio.stems_level"), false);
        return;
    }
    let target = |v: Option<f32>| match v {
        None => t("export_audio.loudness.off"),
        Some(l) => format!("{l:.0} LUFS"),
    };
    let value = target(d.loudness.target_lufs);
    let f = row(ui, "export_audio.row.target", |ui| {
        field(ui, &value, "export_audio.row.target")
    });
    let mut options = vec![(None, target(None))];
    options.extend(LUFS_TARGETS.iter().map(|l| (Some(*l), target(Some(*l)))));
    if let Some(v) = pick(&f, &options, d.loudness.target_lufs) {
        d.loudness.target_lufs = v;
    }
    if d.loudness.target_lufs.is_none() {
        return;
    }
    let ceil = |c: f32| format!("{c:.1} dBTP");
    let value = ceil(d.loudness.ceiling_dbtp);
    let f = row(ui, "export_audio.row.ceiling", |ui| {
        field(ui, &value, "export_audio.row.ceiling")
    });
    let options: Vec<(i32, String)> = CEILINGS
        .iter()
        .map(|c| ((c * 10.0).round() as i32, ceil(*c)))
        .collect();
    if let Some(v) = pick(
        &f,
        &options,
        (d.loudness.ceiling_dbtp * 10.0).round() as i32,
    ) {
        d.loudness.ceiling_dbtp = v as f32 / 10.0;
    }
    row(ui, "export_audio.row.peaks", |ui| {
        if check(
            ui,
            d.loudness.limit,
            &t("export_audio.limit"),
            "loudness.limit",
        ) {
            d.loudness.limit = !d.loudness.limit;
        }
    });
}

fn tags(ui: &mut Ui, d: &mut ExportSettings) {
    band_row(ui, "export_audio.band.tags");
    let wd = |ui: &Ui| width(ui);
    for (key, text) in [
        ("export_audio.tag.title", &mut d.tags.title),
        ("export_audio.tag.artist", &mut d.tags.artist),
        ("export_audio.tag.album", &mut d.tags.album),
        ("export_audio.tag.year", &mut d.tags.year),
        ("export_audio.tag.comment", &mut d.tags.comment),
    ] {
        row(ui, key, |ui| {
            let x = wd(ui);
            let r = w::text_field(ui, egui::Id::new(("export-tag", key)), text, key, x);
            put(ui, key, r.rect);
        });
    }
}

/// One line: what will be written.
pub fn summary(app: &CantusApp, d: &ExportSettings) -> String {
    let session = app.engine.sample_rate.round() as u32;
    let quality = match d.format {
        Format::Wav => match d.depth {
            Depth::Float32 => t("export_audio.depth.32f"),
            dd => tf("export_audio.bits", &[("n", &dd.bits())]),
        },
        Format::Flac => tf("export_audio.bits", &[("n", &d.flac_depth().bits())]),
        Format::Mp3 => match d.mp3 {
            Mp3Mode::Cbr(k) => format!("{k} kbps CBR"),
            Mp3Mode::Vbr(v) => format!("VBR V{v}"),
        },
        Format::Ogg => format!("q{}", d.ogg_quality),
    };
    let ch = if d.channels == Channels::Mono {
        t("export_audio.mono")
    } else {
        t("export_audio.stereo")
    };
    let mut line = format!(
        "{} · {quality} · {} · {ch}",
        d.format.label(),
        khz(d.file_rate(session))
    );
    if let (true, Some(l)) = (d.normalises(), d.loudness.target_lufs) {
        line.push_str(&format!(
            " · {l:.0} LUFS · {:.1} dBTP",
            d.loudness.ceiling_dbtp
        ));
    }
    line
}

/// The markers around the playhead as an export range: the one at or before it (the first
/// otherwise) and the next on a later tick — past markers sharing a tick, which make no
/// range (review 3); before the end, the last two that do.
pub fn default_markers(app: &CantusApp) -> Scope {
    let p = app.project();
    let at = app.engine.position();
    let ms = &p.markers;
    let pair = |a: usize| {
        let b = ms[a + 1..].iter().position(|m| m.tick > ms[a].tick)? + a + 1;
        Some((a, b))
    };
    let i = ms.iter().rposition(|m| m.tick <= at).unwrap_or(0);
    let found = (i..ms.len())
        .find_map(pair)
        .or_else(|| (0..i).rev().find_map(pair));
    let pick = |k: usize| ms.get(k).map_or(0, |m| m.id.0);
    let (a, b) = found.unwrap_or((i.saturating_sub(1), i));
    Scope::Markers {
        from: pick(a),
        to: pick(b),
    }
}

/// The two markers of a *between markers* export, each picked from the project's markers
/// by name.
fn marker_rows(app: &mut CantusApp, ui: &mut Ui, d: &mut ExportSettings, from: u64, to: u64) {
    let options: Vec<(u64, String)> = app
        .project()
        .markers
        .iter()
        .map(|m| (m.id.0, m.name.clone()))
        .collect();
    let name = |id: u64| {
        options
            .iter()
            .find(|(i, _)| *i == id)
            .map_or_else(String::new, |(_, n)| n.clone())
    };
    // A pair that makes no range (one marker twice, two on one tick) is not taken: the
    // pick stays as it was and the note says why (review 2: it exported the whole song).
    let mut choose = |app: &mut CantusApp, want: Scope| {
        if super::export::available(app, want) {
            d.scope = want;
            app.export.asked = None;
        } else {
            app.export.asked = Some(want);
        }
    };
    let f = row(ui, "tempo.export.from", |ui| {
        field(ui, &name(from), "tempo.export.from")
    });
    if let Some(v) = pick(&f, &options, from) {
        choose(app, Scope::Markers { from: v, to });
    }
    let f = row(ui, "tempo.export.to", |ui| {
        field(ui, &name(to), "tempo.export.to")
    });
    if let Some(v) = pick(&f, &options, to) {
        choose(app, Scope::Markers { from, to: v });
    }
}
