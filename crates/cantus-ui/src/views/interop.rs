//! Moving work between Cantus and the other DAWs (ADR 0021): the File menu's entries,
//! their dialogs, a MIDI file dropped on the arrangement, the stems a stems export takes
//! (it runs in the export dialog, ADR 0033), and a report of whatever an import or an
//! export could not carry.
//!
//! Every import is one step of the undo history: a MIDI file is one `Batch` of new tracks,
//! a DAWproject one `ReplaceProject`.

use crate::app::CantusApp;
use crate::design::{self, space};
use crate::i18n::{t, tf};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6

use cantus_core::{Command, InstrumentSpec, Project, Ticks};
use cantus_engine::{stem_file_name, StemSource, StemSpec};
use cantus_project::{dawproject, midi, Report, Severity};
use std::path::{Path, PathBuf};

/// The dialogs and the report.
#[derive(Default)]
pub struct Interop {
    pub midi_export: Option<MidiExportDialog>,
    pub midi_import: Option<MidiImportDialog>,
    pub report: Option<ReportWindow>,
    /// A `.dawproject` being written on its own thread (its audio can be gigabytes): where,
    /// and what it will say.
    pub exporting: Option<(PathBuf, std::sync::mpsc::Receiver<std::io::Result<Report>>)>,
    /// A `.dawproject` being read on its own thread (its audio copied to disk as it goes —
    /// round 29's second review).
    pub importing: Option<Importing>,
}

/// A `.dawproject` being read on its own thread, and — read — waiting for a moment it can
/// land (round 29's third review: it replaced the project mid-recording, mid-drag, or
/// over one opened since).
pub struct Importing {
    pub name: String,
    rx: std::sync::mpsc::Receiver<Result<dawproject::ImportedFile, dawproject::DawProjectError>>,
    /// The project it was asked over (`CantusApp::epoch`): another opened since, it never
    /// replaces that one.
    epoch: u64,
    /// Where its audio is copied: let go with it when it never lands.
    media: PathBuf,
    /// Set, it stops between two files (a quit).
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    /// Read, and since when it has waited.
    ready: Option<(dawproject::ImportedFile, std::time::Instant)>,
    /// Its wait for a take to end said (once).
    said: bool,
}

/// How long a read import waits for a gesture left open (nothing seals it) before it
/// lands anyway, seconds — a recording it always waits for.
const IMPORT_HOLD_S: f64 = 30.0;

/// An import's error in the interface's language: Cantus's own conditions by their keys,
/// only the system's reason as it came (round 29's third review).
pub fn import_error(e: &dawproject::DawProjectError) -> String {
    use dawproject::zip::ZipError as Z;
    use dawproject::DawProjectError as E;
    match e {
        E::Zip(Z::NotZip) => t("interop.error.not_zip"),
        E::Zip(Z::Truncated) | E::Zip(Z::Damaged) => t("interop.error.damaged"),
        E::Zip(Z::Method(part, m)) => tf(
            "interop.error.method",
            &[("part", part), ("method", &m.to_string())],
        ),
        E::Zip(Z::Crc(part)) | E::Zip(Z::Inflate(part)) => {
            tf("interop.error.corrupt", &[("part", part)])
        }
        E::Zip(Z::TooLarge(part)) => tf("interop.error.too_large", &[("part", part)]),
        E::Zip(Z::Write(file, why)) => tf("interop.error.write", &[("file", file), ("error", why)]),
        E::NoProject => t("interop.error.no_project"),
        E::Xml(why) => tf("interop.error.xml", &[("error", why)]),
        E::NotDawProject(root) => tf("interop.error.not_dawproject", &[("root", root)]),
        E::Io(why) => why.clone(),
        E::Stopped => t("interop.status.import_stopped"),
    }
}

/// What "Export MIDI…" writes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MidiScope {
    Song,
    Track,
    Clip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MidiExportDialog {
    pub scope: MidiScope,
    pub ppq: u16,
    /// The notes as played (grooves and note effects written out) or as written (round
    /// 31, ADR 0069).
    pub played: bool,
    /// r42 fix2-model (review 7): each tuned track's tuning written as MIDI Tuning
    /// Standard messages at its start (`midi::ExportOptions::tuning`). Off by default.
    pub tuning: bool,
}

/// The resolutions offered, in ticks per quarter note.
pub const PPQ_CHOICES: [u16; 5] = [96, 192, 480, 960, 1920];

#[derive(Clone, Debug)]
pub struct MidiImportDialog {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    /// Read by beats, for the summary.
    pub preview: midi::MidiImport,
    pub keep_time: bool,
    pub apply_tempo: bool,
    pub at: Ticks,
}

#[derive(Clone, Debug)]
pub struct ReportWindow {
    pub title: String,
    pub report: Report,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// One report line in the interface's language — its singular when it counts one and the
/// language has one (`{key}_one`: round 29's second review, never "1 take(s)").
pub fn report_line(item: &cantus_project::ReportItem) -> String {
    let args: Vec<(&str, &dyn std::fmt::Display)> = item
        .args
        .iter()
        .map(|(k, v)| (*k, v as &dyn std::fmt::Display))
        .collect();
    let one = format!("{}_one", item.key);
    let single = item.args.iter().any(|(k, v)| *k == "n" && v == "1") && t(&one) != one;
    tf(if single { &one } else { item.key }, &args)
}

// ---- the File menu ------------------------------------------------------------------

// r39:ux-b — each File-menu row's work, shared with the command palette (ADR 0110).

/// *Import MIDI…*: the system's file dialog, then the import's own.
pub fn import_midi_dialog(app: &mut CantusApp) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("MIDI", &midi::EXTENSIONS)
        .pick_file()
    {
        open_midi_import(app, &path);
    }
}

/// *Export MIDI…*: the selected clip, or the song.
pub fn export_midi_dialog(app: &mut CantusApp) {
    let scope = if app.selected_clip.is_some() {
        MidiScope::Clip
    } else {
        MidiScope::Song
    };
    app.interop.midi_export = Some(MidiExportDialog {
        scope,
        ppq: midi::DEFAULT_PPQ,
        played: true,
        tuning: false,
    });
}

/// *Export stems…*: the export dialog on stems (nothing while an export runs).
pub fn export_stems_dialog(app: &mut CantusApp) {
    if !app.export.busy() {
        crate::views::export::open(app, Some(cantus_export::Scope::Stems));
    }
}

/// *Import DAWproject…*.
pub fn import_dawproject_dialog(app: &mut CantusApp) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("DAWproject", &[dawproject::EXTENSION])
        .pick_file()
    {
        import_dawproject_from(app, &path);
    }
}

/// *Export DAWproject…*.
pub fn export_dawproject_dialog(app: &mut CantusApp) {
    let name = format!("{}.{}", app.project().name, dawproject::EXTENSION);
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("DAWproject", &[dawproject::EXTENSION])
        .set_file_name(name)
        .save_file()
    {
        export_dawproject_to(app, &path);
    }
}

// ---- every frame --------------------------------------------------------------------

/// Take dropped files, and show whichever dialog is open.
pub fn frame(app: &mut CantusApp, ctx: &egui::Context) {
    poll_export(app, ctx);
    poll_import(app, Some(ctx));
    dropped_files(app, ctx);
    midi_export_window(app, ctx);
    midi_import_window(app, ctx);
    report_window(app, ctx);
}

// ---- MIDI ---------------------------------------------------------------------------

/// A track name for what the file says about the track, in the interface's language.
pub fn track_name(label: &midi::TrackLabel) -> String {
    match label {
        midi::TrackLabel::Named(n) => n.clone(),
        midi::TrackLabel::NamedChannel(n, c) => {
            tf("interop.track.named_channel", &[("name", n), ("n", c)])
        }
        midi::TrackLabel::Program(p) => p.to_string(),
        midi::TrackLabel::Drums => t("interop.track.drums"),
        midi::TrackLabel::Channel(c) => tf("interop.track.channel", &[("n", c)]),
    }
}

/// Whether a song is empty enough for a MIDI file to set its tempo, metre and markers
/// by default: no clips, and no tempo track, metre change or marker either (review 4: a
/// click map set up first was wiped by a dropped groove).
pub fn empty_song(p: &Project) -> bool {
    p.content_end() == Ticks::ZERO
        && p.tempo_points.is_empty()
        && p.metre_changes.is_empty()
        && p.markers.is_empty()
}

/// Whether a MIDI file sets the song's tempo, metre and markers by default (the dialog's
/// choice, and a drop's).
pub fn sets_tempo_by_default(app: &CantusApp) -> bool {
    // Not while audio records: the tempo holds then, and the notes come in at the song's
    // (review 5: a drop was refused whole for a tempo the user did not ask to set).
    empty_song(app.project()) && !app.audio_take_running()
}

/// Where an import lands by default: the bar the playhead is in, or the start of an empty
/// project.
fn default_at(app: &CantusApp) -> Ticks {
    if app.project().content_end() == Ticks::ZERO {
        return Ticks::ZERO;
    }
    crate::views::bars::bar_start(app.project(), app.engine.position()).max(Ticks::ZERO)
}

/// Read a file and open the import dialog on it.
pub fn open_midi_import(app: &mut CantusApp, path: &Path) {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            app.set_error(tf(
                "interop.status.import_failed",
                &[("file", &file_name(path)), ("error", &e)],
            ));
            return;
        }
    };
    match midi::read(&bytes, &midi::ImportOptions::default()) {
        Ok(preview) => {
            let empty = sets_tempo_by_default(app);
            app.interop.midi_import = Some(MidiImportDialog {
                path: path.to_path_buf(),
                bytes,
                preview,
                keep_time: false,
                apply_tempo: empty,
                at: default_at(app),
            });
        }
        Err(e) => app.set_error(tf(
            "interop.status.import_failed",
            &[("file", &file_name(path)), ("error", &e)],
        )),
    }
}

/// Add a MIDI file's tracks to the project as one undo step, at `at`, before track
/// `index` (or after the last). Returns whether anything was imported.
pub fn import_midi(
    app: &mut CantusApp,
    bytes: &[u8],
    name: &str,
    keep_time: bool,
    apply_tempo: bool,
    at: Ticks,
    index: Option<usize>,
) -> bool {
    // The tempo holds while audio records: the notes come in at the song's (review 6: the
    // whole import was refused).
    let apply_tempo = apply_tempo && !app.audio_take_running();
    let target_bpm = (!apply_tempo).then(|| app.project().tempo_bpm);
    let opts = midi::ImportOptions {
        // Keeping the bars with the song's tempo set from the file keeps its whole tempo
        // map (round 29, ADR 0060); into a song whose tempo stays, its bars at one tempo.
        tempo_mode: if keep_time {
            midi::TempoMode::Seconds
        } else if apply_tempo {
            midi::TempoMode::Map
        } else {
            midi::TempoMode::Beats
        },
        target_bpm,
    };
    let import = match midi::read(bytes, &opts) {
        Ok(i) => i,
        Err(e) => {
            app.set_error(tf(
                "interop.status.import_failed",
                &[("file", &name), ("error", &e)],
            ));
            return false;
        }
    };
    let place = midi::Placement {
        at,
        index,
        apply_tempo,
        max_tracks: cantus_engine::MAX_TRACKS,
    };
    let mut next = app.bus.project().next_id;
    let mut built = {
        let mut ids = || {
            let id = next;
            next += 1;
            id
        };
        midi::import_commands(app.bus.project(), &import, &place, &mut ids, &track_name)
    };
    app.bus.reserve_ids(next);
    // The shipped pads, in the interface's language, as a kit made in the app has them; and
    // the look's colours, as a track made in the app takes them (round 51, ADR 0201).
    let own = app.bus.track_colours();
    for c in &mut built.commands {
        if let Command::InsertTrack { track, .. } = c {
            let slot = cantus_core::Color::PALETTE
                .iter()
                .position(|c| *c == track.color);
            track.color = slot.map_or(track.color, |i| own[i]);
            if let InstrumentSpec::Pulsus(kit) = &mut track.instrument {
                for pad in &mut kit.pads {
                    pad.name = crate::app::localized_pad_name(pad);
                }
            }
        }
    }
    if built.tracks.is_empty() {
        app.set_error(tf("interop.status.midi_empty", &[("file", &name)]));
        return false;
    }
    let ok = app.exec(Command::Batch {
        label_key: "cmd.import_midi".into(),
        commands: built.commands,
    });
    if !ok {
        return false;
    }
    if let Some((track, clip)) = built.first_clip {
        app.select_clip(track, clip);
    }
    let mut report = import.report;
    report.items.extend(built.report.items);
    app.set_status(tf(
        "interop.status.midi_imported",
        &[
            ("tracks", &built.tracks.len()),
            (
                "notes",
                &import.tracks.iter().map(|t| t.notes.len()).sum::<usize>(),
            ),
            ("file", &name),
        ],
    ));
    if !report.is_lossless() {
        app.interop.report = Some(ReportWindow {
            title: tf("interop.report.title_import", &[("file", &name)]),
            report,
        });
    }
    true
}

/// Write the chosen part of the project as a MIDI file.
pub fn export_midi_to(app: &mut CantusApp, path: &Path, scope: MidiScope, ppq: u16) -> bool {
    export_midi_notes(app, path, scope, ppq, true)
}

/// [`export_midi_notes`] with the tuning written as MIDI Tuning Standard messages or not
/// (r42 fix2-model, review 7; `midi::ExportOptions::tuning`).
pub fn export_midi_with(
    app: &mut CantusApp,
    path: &Path,
    scope: MidiScope,
    ppq: u16,
    played: bool,
    tuning: bool,
) -> bool {
    export_midi_opts(app, path, scope, ppq, played, tuning)
}

/// [`export_midi_to`], the notes as played (each clip's groove, each track's note effects
/// written out) or as written (round 31, ADR 0069).
pub fn export_midi_notes(
    app: &mut CantusApp,
    path: &Path,
    scope: MidiScope,
    ppq: u16,
    played: bool,
) -> bool {
    export_midi_opts(app, path, scope, ppq, played, false)
}

fn export_midi_opts(
    app: &mut CantusApp,
    path: &Path,
    scope: MidiScope,
    ppq: u16,
    played: bool,
    tuning: bool,
) -> bool {
    let scope = match (scope, app.selected_track, app.selected_clip) {
        (MidiScope::Clip, Some(track), Some(clip)) => midi::Scope::Clip { track, clip },
        (MidiScope::Track | MidiScope::Clip, Some(track), _) => midi::Scope::Track(track),
        _ => midi::Scope::Song,
    };
    let notes = if played {
        midi::Notes::Played
    } else {
        midi::Notes::Written
    };
    let hook = crate::notefx_ui::midi_hook;
    // r50:notes — as played, a track that takes another's notes plays them (ADR 0191).
    let song = if played {
        crate::notes_from::written(app.project())
    } else {
        std::borrow::Cow::Borrowed(app.project())
    };
    let result = midi::export_with(
        &song,
        &midi::ExportOptions {
            scope,
            ppq,
            notes,
            tuning,
        },
        Some(&hook),
    )
    .map_err(|e| e.to_string())
    .and_then(|bytes| std::fs::write(path, bytes).map_err(|e| e.to_string()));
    match result {
        Ok(()) => {
            app.set_status(tf("interop.status.exported", &[("file", &file_name(path))]));
            true
        }
        Err(e) => {
            app.set_error(tf(
                "interop.status.export_failed",
                &[("file", &file_name(path)), ("error", &e)],
            ));
            false
        }
    }
}

fn dialog(title: String, id: &str) -> egui::Window<'static> {
    crate::kit::dialog::window(title) // r39:el-controls
        .id(egui::Id::new(id.to_string()))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
}

/// A dialog's explanation: long-form text, wrapped, in the dim text colour — the one place
/// a sentence belongs (ADR 0024 §3: Plex Sans for dialogs and help).
fn hint(ui: &mut egui::Ui, text: String) {
    ui.label(
        egui::RichText::new(text)
            .text_style(design::caption())
            .color(crate::kit::Style::current().t.text_dim),
    );
}

/// A paragraph of a report: wrapped, in the text colour or dimmed.
fn para(ui: &mut egui::Ui, text: String, dim: bool) {
    let t = crate::kit::Style::current().t;
    ui.label(
        egui::RichText::new(text)
            .text_style(egui::TextStyle::Body)
            .color(if dim { t.text_dim } else { t.text }),
    );
}

/// The dialogs' parts, drawn with the kit: a band over each group of rows, choices and
/// switches as lamps beside their words, fields as wells, buttons as caps.
pub(crate) mod form {
    use crate::kit::light::{self, RaisedOpts};
    use crate::kit::text::{self, Elide, Policy, Role, Text};
    use crate::kit::{led, well, with_brush, State, Style, Tok};
    use egui::{Align2, Rect, Response, Sense, Ui, Vec2};

    /// The narrowest a dialog's rows are.
    const WIDTH: f32 = 300.0;

    fn row(ui: &mut Ui, h: f32, sense: Sense) -> (Rect, Response, Style) {
        let s = Style::current();
        let w = ui.available_width().max(WIDTH);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, s.s(h)), sense);
        (r, resp, s)
    }

    /// A title naming the group of rows under it: r51:panels — board 11's quiet section
    /// title (Section, the text's ink, no bar: «the bars were the heaviest thing in a
    /// dialog»).
    pub fn band(ui: &mut Ui, key: &str) {
        let (r, _, s) = row(ui, 24.0, Sense::hover());
        with_brush(ui.painter(), |b| {
            b.register(r, "section", &[Tok::Text], &[]);
            let t = Text::key(key, Role::Section, s.t.text)
                .align(Align2::LEFT_BOTTOM)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, r.shrink2(Vec2::new(0.0, s.s(2.0))), &t, s.tk());
        });
    }

    /// One choice of several, or a switch: a lamp beside its words, lit when `on`.
    /// Returns whether it was clicked.
    pub fn choice(ui: &mut Ui, on: bool, enabled: bool, label: &str) -> bool {
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (r, resp, s) = row(ui, 22.0, sense);
        let hovered = enabled && resp.hovered();
        with_brush(ui.painter(), |b| {
            b.register(
                r,
                "choice",
                &[Tok::Led, Tok::Text, Tok::TextDim, Tok::Panel],
                &[],
            );
            if hovered {
                b.rrect(
                    r,
                    s.r(2.0),
                    crate::kit::Fill::Solid(crate::kit::color::shade(
                        s.t.panel,
                        if s.t.dark { 0.04 } else { -0.04 },
                    )),
                );
            }
            let c = egui::pos2(r.left() + s.s(12.0), r.center().y);
            led::paint(
                b,
                c,
                s.s(11.0),
                on,
                &s,
                Tok::Led,
                Tok::Panel,
                if enabled { 1.0 } else { 0.45 },
            );
            let ink = if !enabled {
                s.t.placeholder
            } else if on {
                s.t.text
            } else {
                s.t.text_dim
            };
            let tr = Rect::from_min_max(egui::pos2(c.x + s.s(12.0), r.top()), r.max);
            let t = Text::new(label, Role::Body, ink)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::Middle));
            let _ = text::paint(b, tr, &t, s.tk());
        });
        enabled && resp.clicked()
    }

    /// A caption in its cell and a value in a well beside it; `field` adds ▾ (it opens a
    /// list). Returns the well's response.
    pub fn value(ui: &mut Ui, caption: &str, value: &str, field: bool) -> Response {
        let (r, _, s) = row(ui, 26.0, Sense::hover());
        let cap = Rect::from_min_size(r.min, Vec2::new(r.width() * 0.4, r.height()));
        let well_r = Rect::from_min_max(
            egui::pos2(cap.right() + s.s(6.0), r.top() + s.s(2.0)),
            r.max - Vec2::new(0.0, s.s(2.0)),
        );
        let resp = ui.interact(
            well_r,
            ui.id().with(("form-value", caption)),
            if field {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            b.register(cap, "caption", &[Tok::TextDim], &[]);
            let t = Text::new(caption, Role::Label, s.t.text_dim)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, cap, &t, s.tk());
            if field {
                well::menu_field(b, well_r, &s, st, value, false);
            } else {
                well::readout(b, well_r, &s, st, value, false);
            }
        });
        resp
    }

    /// A push button: a cap with its word; `primary` wears the highlight.
    pub fn button(ui: &mut Ui, label: &str, primary: bool, enabled: bool) -> bool {
        let s = Style::current();
        if s.t.system.recessed() {
            // r39:el-controls — the kit's dialog buttons (`kit::dialog`).
            let kind = if primary {
                crate::kit::dialog::Kind::Primary
            } else {
                crate::kit::dialog::Kind::Secondary
            };
            return crate::kit::dialog::button_ui(ui, label, kind, enabled);
        }
        let t = Text::new(label, Role::Control, s.t.text);
        let w = text::measure(ui.ctx(), &t, s.tk()).x + s.s(28.0);
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w.max(s.s(76.0)), s.s(26.0)), sense);
        // r39:ux-a — its word on the help line (ADR 0109).
        let resp = crate::views::hint::said_with(resp, || label.to_string());
        let mut st = State::of(&resp, false);
        st.disabled = !enabled;
        with_brush(ui.painter(), |b| {
            b.register(
                r,
                "button",
                &[
                    Tok::PanelRaised,
                    Tok::Highlight,
                    Tok::HighlightGlyph,
                    Tok::Text,
                ],
                &[],
            );
            let base = if primary {
                s.t.highlight
            } else {
                s.t.panel_raised
            };
            let base = if st.active {
                crate::kit::color::shade(base, -0.03)
            } else if st.hovered {
                crate::kit::color::shade(base, 0.04)
            } else {
                base
            };
            light::raised(
                b,
                r,
                s.r(3.0),
                base,
                RaisedOpts {
                    drop: !st.active,
                    k: s.k,
                    alpha: st.alpha(),
                    depth: s.t.depth,
                    ..Default::default()
                },
            );
            let ink = if primary {
                s.t.highlight_glyph
            } else {
                s.t.text
            };
            let t = Text::new(label, Role::Control, ink.gamma_multiply(st.alpha()))
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, r.shrink2(Vec2::new(s.s(8.0), 0.0)), &t, s.tk());
        });
        enabled && resp.clicked()
    }

    /// How far a job has got: a well filling with the selection colour, the percentage in it.
    pub fn progress(ui: &mut Ui, f: f32) {
        let (r, _, s) = row(ui, 22.0, Sense::hover());
        let mut pct = String::with_capacity(6);
        {
            use std::fmt::Write as _;
            let _ = write!(pct, "{:.0} %", f.clamp(0.0, 1.0) * 100.0);
        }
        with_brush(ui.painter(), |b| {
            well::paint(b, r, &s, State::REST, None);
            let fill =
                Rect::from_min_size(r.min, Vec2::new(r.width() * f.clamp(0.0, 1.0), r.height()))
                    .shrink(s.s(2.0));
            b.register(r, "progress", &[Tok::Well, Tok::Selection, Tok::Text], &[]);
            b.rrect(
                fill,
                s.r(1.5),
                crate::kit::Fill::Solid(crate::kit::color::with_alpha(s.t.selection, 0.55)),
            );
            let t = Text::new(&pct, Role::Value, s.t.text);
            let _ = text::paint(b, r, &t, s.tk());
        });
    }

    /// A row of buttons, right-aligned, the way a dialog ends.
    pub fn buttons<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
        if Style::current().t.system.recessed() {
            return crate::kit::dialog::footer(ui, add); // r39:el-controls
        }
        ui.add_space(8.0);
        // One button high: a layout given the rest of the window's height centres the
        // buttons in it, far under the words (round 24, the recovery dialog's shots).
        let s = Style::current();
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), s.s(26.0)),
            egui::Layout::right_to_left(egui::Align::Center),
            add,
        )
        .inner
    }
}

fn midi_export_window(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(mut d) = app.interop.midi_export.clone() else {
        return;
    };
    let track_name = app
        .selected_track
        .and_then(|id| app.project().track(id))
        .map(|t| t.name.clone());
    let clip_name = app
        .selected_track
        .zip(app.selected_clip)
        .and_then(|(t, c)| app.project().track(t)?.clip(c))
        .map(|c| c.name.clone());
    // Whether the song has a tuning to write (r42 fix2-model, review 7).
    let tuned = !app.project().tuning.is_default()
        || app.project().tracks.iter().any(|t| !t.tuning.is_follow());
    let (mut export, mut close) = (false, false);
    dialog(t("interop.midi_export.title"), "cantus-midi-export").show(ctx, |ui| {
        if crate::kit::dialog::title(ui, &t("interop.midi_export.title")) {
            close = true; // r39:el-controls
        }
        // r51:panels — wide enough for three tiles and two cards side by side.
        ui.set_width(crate::kit::Style::current().s(520.0));
        // r51:panels — board 11: the choices as cards, each with what it writes.
        use crate::kit::dialog_parts::{self as dp, Card};
        dp::lead(ui, &t("panels51.dialog.midi_export.lead"));
        let scopes = [MidiScope::Song, MidiScope::Track, MidiScope::Clip];
        let mut sc = scopes.iter().position(|x| *x == d.scope).unwrap_or(0);
        let tn = track_name.clone().unwrap_or_default();
        let cn = clip_name.clone().unwrap_or_default();
        let cards = [
            Card {
                word: t("panels51.dialog.midi_export.song"),
                line: t("panels51.dialog.midi_export.song_line"),
                recommended: false,
                enabled: true,
            },
            Card {
                word: t("panels51.dialog.midi_export.track"),
                line: if tn.is_empty() {
                    t("panels51.dialog.midi_export.none")
                } else {
                    tn
                },
                recommended: false,
                enabled: track_name.is_some(),
            },
            Card {
                word: t("panels51.dialog.midi_export.clip"),
                line: if cn.is_empty() {
                    t("panels51.dialog.midi_export.none")
                } else {
                    cn
                },
                recommended: false,
                enabled: clip_name.is_some(),
            },
        ];
        if dp::cards(
            ui,
            egui::Id::new("cantus-midi-export-scope"),
            &t("interop.midi_export.what"),
            &mut sc,
            &cards,
        ) {
            d.scope = scopes[sc];
        }
        let mut pl = usize::from(!d.played);
        let notes = [
            Card {
                word: t("notefx.midi.played"),
                line: t("panels51.dialog.midi_export.played_line"),
                recommended: true,
                enabled: true,
            },
            Card {
                word: t("notefx.midi.written"),
                line: t("panels51.dialog.midi_export.written_line"),
                recommended: false,
                enabled: true,
            },
        ];
        if dp::cards(
            ui,
            egui::Id::new("cantus-midi-export-notes"),
            &t("notefx.midi.band"),
            &mut pl,
            &notes,
        ) {
            d.played = pl == 0;
        }
        dp::details(
            ui,
            egui::Id::new("cantus-midi-export-details"),
            &t("panels51.dialog.midi_export.details"),
            |ui| {
                let field =
                    form::value(ui, &t("interop.midi_export.ppq"), &d.ppq.to_string(), true);
                egui::Popup::menu(&field)
                    .frame(egui::Frame::NONE)
                    .show_fit(|ui| {
                        use crate::kit::menu::{Check, Item};
                        use crate::kit::text::Src;
                        let labels = PPQ_CHOICES.map(|p| p.to_string());
                        let items: [Item<'_>; 5] = std::array::from_fn(|i| Item::Action {
                            label: Src::Str(&labels[i]),
                            check: Check::Radio(PPQ_CHOICES[i] == d.ppq),
                            shortcut: None,
                            submenu: false,
                            enabled: true,
                        });
                        if let Some(i) = crate::kit::widgets::menu_list(ui, &items, 160.0).1.clicked
                        {
                            d.ppq = PPQ_CHOICES[i];
                            ui.close();
                        }
                    });
                hint(ui, t("interop.midi_export.ppq_hint"));
                hint(ui, t("interop.midi_export.note"));
                hint(
                    ui,
                    t(if d.played {
                        "notefx.midi.played_hint"
                    } else {
                        "notefx.midi.written_hint"
                    }),
                );
            },
        );
        // r42 fix2-model (review 7, ADR 0155): the tuning, as MIDI Tuning Standard messages.
        form::band(ui, "tuning.midi.band");
        if form::choice(ui, d.tuning && tuned, tuned, &t("tuning.midi.write")) {
            d.tuning = !d.tuning;
        }
        hint(
            ui,
            t(if tuned {
                "tuning.midi.hint"
            } else {
                "tuning.midi.none"
            }),
        );
        let p = crate::kit::dialog_parts::footer(
            ui,
            None,
            &t("interop.cancel"),
            &t("interop.export"),
            true,
        );
        close |= p.cancel;
        export = p.primary;
    });
    app.interop.midi_export = (!close && !export).then_some(d.clone());
    if export {
        let base = match d.scope {
            MidiScope::Song => app.project().name.clone(),
            MidiScope::Track => track_name.unwrap_or_default(),
            MidiScope::Clip => clip_name.unwrap_or_default(),
        };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("MIDI", &midi::EXTENSIONS)
            .set_file_name(format!("{base}.mid"))
            .save_file()
        {
            export_midi_with(app, &path, d.scope, d.ppq, d.played, d.tuning && tuned);
        }
    }
}

fn midi_import_window(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(mut d) = app.interop.midi_import.take() else {
        return;
    };
    let (mut import, mut close) = (false, false);
    let p = &d.preview;
    let changes = (p.tempo_points.len() > 1).then(|| (p.tempo_points.len() - 1).to_string());
    // Only a file read keeping its map has one to keep (review 2: an SMPTE file's
    // events all sat at tick 0, and the hint promised a map the import never kept).
    let has_map = p.tempo_mode == cantus_project::midi::TempoMode::Map
        && (p.tempo_points.len() > 1 || !p.metre_changes.is_empty() || !p.markers.is_empty());
    let sig = p
        .time_signature
        .unwrap_or(app.project().time_signature)
        .to_string();
    let bar = crate::views::bars::bbt(app.project(), d.at).0;
    dialog(t("interop.midi_import.title"), "cantus-midi-import").show(ctx, |ui| {
        if crate::kit::dialog::title(ui, &t("interop.midi_import.title")) {
            close = true; // r39:el-controls
        }
        // r51:panels — wide enough for three tiles and two cards side by side.
        ui.set_width(crate::kit::Style::current().s(520.0));
        // r51:panels — board 11: where it lands in one sentence, the file's numbers as
        // tiles, the tempo's choice as cards.
        use crate::kit::dialog_parts::{self as dp, Card, Tile};
        dp::lead(
            ui,
            &tf(
                "panels51.dialog.midi_import.lead",
                &[("file", &file_name(&d.path)), ("bar", &bar)],
            ),
        );
        dp::tiles(
            ui,
            &[
                Tile {
                    value: p.tracks.len().to_string(),
                    unit: t("panels51.dialog.midi_import.tracks"),
                    what: tf(
                        "panels51.dialog.midi_import.format",
                        &[("format", &p.format)],
                    ),
                },
                Tile {
                    value: p.note_count().to_string(),
                    unit: t("panels51.dialog.midi_import.notes"),
                    what: t("panels51.dialog.midi_import.notes_what"),
                },
                Tile {
                    value: format!("{}", p.tempo_bpm),
                    unit: "BPM".into(),
                    what: changes.as_ref().map_or_else(
                        || t("panels51.dialog.midi_import.one_tempo"),
                        |n| tf("panels51.dialog.midi_import.changes", &[("n", n)]),
                    ),
                },
            ],
        );
        if changes.is_some() {
            let mut kt = usize::from(d.keep_time);
            let cards = [
                Card {
                    word: t("panels51.dialog.midi_import.bars"),
                    line: t("panels51.dialog.midi_import.bars_line"),
                    recommended: true,
                    enabled: true,
                },
                Card {
                    word: t("panels51.dialog.midi_import.time"),
                    line: t("panels51.dialog.midi_import.time_line"),
                    recommended: false,
                    enabled: true,
                },
            ];
            if dp::cards(
                ui,
                egui::Id::new("cantus-midi-import-keep"),
                &t("panels51.dialog.midi_import.keep"),
                &mut kt,
                &cards,
            ) {
                d.keep_time = kt == 1;
            }
        }
        let apply = tf(
            "interop.midi_import.apply_tempo",
            &[("bpm", &p.tempo_bpm), ("sig", &sig)],
        );
        // Not while audio records: the tempo holds then (review 6).
        let free = !app.audio_take_running();
        if form::choice(ui, d.apply_tempo && free, free, &apply) {
            d.apply_tempo = !d.apply_tempo;
        }
        let map_mode = p.tempo_mode == cantus_project::midi::TempoMode::Map;
        if d.apply_tempo && !d.keep_time && map_mode && bar > 1 {
            // Dropped later in the song: the file's map starts at that bar (review 2).
            hint(ui, tf("tempo.midi.map_at", &[("bar", &bar)]));
        } else if d.apply_tempo && !d.keep_time && has_map {
            hint(ui, t("tempo.midi.map_kept"));
        }
        let p = dp::footer(ui, None, &t("interop.cancel"), &t("interop.import"), true);
        close |= p.cancel;
        import = p.primary;
    });
    if import {
        let name = file_name(&d.path);
        import_midi(app, &d.bytes, &name, d.keep_time, d.apply_tempo, d.at, None);
    } else if !close {
        app.interop.midi_import = Some(d);
    }
}

// ---- stems --------------------------------------------------------------------------

/// The stems an export writes, named `NN Name.wav`: every strip by its number and the
/// name the desk shows (plus, when some track goes straight to the master, `00` for those
/// tracks), or every track by its number; and the master mix as `00` when asked.
pub fn stem_specs(project: &Project, tracks: bool, master: bool) -> Vec<StemSpec> {
    let mut specs = Vec::new();
    if master {
        specs.push(StemSpec {
            source: StemSource::Master,
            file_name: stem_file_name(0, &t("interop.stems.master_name")),
        });
    }
    if tracks {
        for (i, tr) in project
            .tracks
            .iter()
            .enumerate()
            .take(cantus_engine::MAX_TRACKS)
        {
            specs.push(StemSpec {
                source: StemSource::Track(i),
                file_name: stem_file_name(i + 1, &tr.name),
            });
        }
    } else {
        // r37:fixes — a pad's chain straight to the master (its kit has no strip) is part
        // of the Direct stem.
        if project.tracks.iter().any(|t| t.strip.is_none())
            || project
                .strips
                .iter()
                .any(|s| s.kind == cantus_core::vca::StripKind::Chain && s.output.is_none())
        {
            specs.push(StemSpec {
                source: StemSource::Direct,
                file_name: stem_file_name(0, &t("interop.stems.direct")),
            });
        }
        for (i, s) in project
            .strips
            .iter()
            .enumerate()
            .take(cantus_engine::MAX_STRIPS)
        {
            if !s.on_desk() {
                continue; // r37:drums — a pad's chain: in its kit's strip (or in Direct)
            }
            let name = if s.name.is_empty() {
                project
                    .tracks_on_strip(s.id)
                    .next()
                    .map(|t| t.name.clone())
                    .unwrap_or_default()
            } else {
                // r40:integration — an instrument's output strip: *Drums · Snare Top*.
                crate::views::mixer::group::full_name(project, s.id)
            };
            specs.push(StemSpec {
                source: StemSource::Strip(i),
                file_name: stem_file_name(i + 1, &name),
            });
        }
    }
    specs
}

// ---- DAWproject ---------------------------------------------------------------------

/// Write the project to `path` as a `.dawproject`, its audio clips carrying their files
/// (round 29, ADR 0061) — on a thread of its own, the archive streamed to the file (the
/// window never waits for gigabytes of audio); said when done. Returns whether it started.
pub fn export_dawproject_to(app: &mut CantusApp, path: &Path) -> bool {
    if app.interop.exporting.is_some() {
        app.set_status(t("interop.status.export_busy"));
        return false;
    }
    let project = crate::notes_from::written(app.project()).into_owned(); // r50:notes
    let base = app.audio_base().map(Path::to_path_buf);
    let dest = path.to_path_buf();
    let (tx, rx) = std::sync::mpsc::channel();
    let started = std::thread::Builder::new()
        .name("cantus-dawproject".into())
        .spawn(move || {
            let r =
                dawproject::export_to(&project, crate::app::APP_VERSION, base.as_deref(), &dest);
            let _ = tx.send(r);
        })
        .is_ok();
    if started {
        app.interop.exporting = Some((path.to_path_buf(), rx));
        app.set_status(tf(
            "interop.status.exporting",
            &[("file", &file_name(path))],
        ));
    }
    started
}

/// Every frame: a `.dawproject` written on its thread is said done (or failed).
fn poll_export(app: &mut CantusApp, ctx: &egui::Context) {
    let Some((path, rx)) = &app.interop.exporting else {
        return;
    };
    let result = match rx.try_recv() {
        Ok(r) => r,
        Err(std::sync::mpsc::TryRecvError::Empty) => {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            Err(std::io::Error::other(t("interop.status.export_stopped")))
        }
    };
    let path = path.clone();
    app.interop.exporting = None;
    match result {
        Ok(report) => {
            app.set_status(tf(
                "interop.status.exported",
                &[("file", &file_name(&path))],
            ));
            if !report.is_lossless() {
                app.interop.report = Some(ReportWindow {
                    title: tf(
                        "interop.report.title_export",
                        &[("file", &file_name(&path))],
                    ),
                    report,
                });
            }
        }
        Err(e) => app.set_error(tf(
            "interop.status.export_failed",
            &[("file", &file_name(&path)), ("error", &e)],
        )),
    }
}

/// Read the `.dawproject` at `path` on a thread of its own — its audio copied from the
/// archive to disk as it goes, never the archive in memory, a file next to it found there
/// (round 29's second review) — and open it once read ([`poll_import`]). Returns whether
/// it started.
pub fn import_dawproject_from(app: &mut CantusApp, path: &Path) -> bool {
    let name = file_name(path);
    if app.interop.importing.is_some() {
        app.set_status(t("interop.status.import_busy"));
        return false;
    }
    let media = crate::warp::media_dir(&name);
    let file = path.to_path_buf();
    let (tx, rx) = std::sync::mpsc::channel();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (dir, flag) = (media.clone(), stop.clone());
    let worker = std::thread::Builder::new()
        .name("cantus-dawproject-read".into())
        .spawn(move || {
            let _ = tx.send(dawproject::import_file_until(&file, &dir, &flag));
        })
        .ok();
    let started = worker.is_some();
    if started {
        app.interop.importing = Some(Importing {
            name: name.clone(),
            rx,
            epoch: app.epoch,
            media,
            stop,
            worker,
            ready: None,
            said: false,
        });
        app.set_status(tf("interop.status.importing", &[("file", &name)]));
    }
    started
}

/// Every frame: a `.dawproject` read on its thread is opened (or said failed) — once it can
/// land: never over a project opened since it was asked (said, its copied audio let go),
/// never while a pass records or the pointer holds a drag, nor while another gesture is
/// open (up to [`IMPORT_HOLD_S`]); landing, every drag of the last project let go.
pub fn poll_import(app: &mut CantusApp, ctx: Option<&egui::Context>) {
    let repaint = |ctx: Option<&egui::Context>| {
        if let Some(ctx) = ctx {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    };
    let Some(imp) = app.interop.importing.as_mut() else {
        return;
    };
    if imp.ready.is_none() {
        let result = match imp.rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return repaint(ctx),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                Err(dawproject::DawProjectError::Stopped)
            }
        };
        match result {
            Ok(f) => imp.ready = Some((f, std::time::Instant::now())),
            Err(e) => {
                let imp = app.interop.importing.take().expect("an import");
                let _ = std::fs::remove_dir_all(&imp.media);
                app.set_error(tf(
                    "interop.status.import_failed",
                    &[("file", &imp.name), ("error", &import_error(&e))],
                ));
                return;
            }
        }
    }
    let Some(imp) = app.interop.importing.as_ref() else {
        return;
    };
    if imp.epoch != app.epoch {
        let imp = app.interop.importing.take().expect("an import");
        let _ = std::fs::remove_dir_all(&imp.media);
        app.set_error(tf(
            "interop.status.import_abandoned",
            &[("file", &imp.name)],
        ));
        return;
    }
    let held = imp
        .ready
        .as_ref()
        .is_some_and(|(_, at)| at.elapsed().as_secs_f64() < IMPORT_HOLD_S);
    let pointer = ctx.is_some_and(|c| c.input(|i| i.pointer.any_down()));
    let recording = app.is_recording();
    if recording || pointer || (held && app.bus.open_gesture().is_some()) {
        // Held by a take: said once, so the song's replacement at its end comes as no
        // surprise (round 29's final review: tempo's notice was lost in the merge).
        if recording && !imp.said {
            let text = tf("interop.status.import_waits", &[("file", &imp.name)]);
            if let Some(imp) = app.interop.importing.as_mut() {
                imp.said = true;
            }
            app.set_status(text);
        }
        return repaint(ctx);
    }
    let imp = app.interop.importing.take().expect("an import");
    let Some((f, _)) = imp.ready else {
        return;
    };
    let mut report = f.report;
    for file in f.unwritten {
        report.dropped("interop.report.d_audio_unwritten", vec![("file", file)]);
    }
    open_imported(app, f.project, report, &imp.name);
}

/// Wait for a `.dawproject` on its way and open it (tests).
pub fn wait_import(app: &mut CantusApp) {
    while app.interop.importing.is_some() {
        poll_import(app, None);
        if app.interop.importing.is_some() {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

/// A quit: an import on its way is stopped between two files, waited for, and the audio
/// it copied let go — never left half written (round 29's third review).
pub fn stop_import(app: &mut CantusApp) {
    if let Some(mut imp) = app.interop.importing.take() {
        imp.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(w) = imp.worker.take() {
            let _ = w.join();
        }
        let _ = std::fs::remove_dir_all(&imp.media);
    }
}

/// Replace the project with a `.dawproject`'s, as one undo step.
pub fn import_dawproject(app: &mut CantusApp, bytes: &[u8], name: &str) -> bool {
    import_dawproject_in(app, bytes, name, None)
}

/// [`import_dawproject`] of an archive in `folder`: the files it references outside
/// itself are found next to it.
pub fn import_dawproject_in(
    app: &mut CantusApp,
    bytes: &[u8],
    name: &str,
    folder: Option<&Path>,
) -> bool {
    let imported = match dawproject::import_from(bytes, folder) {
        Ok(i) => i,
        Err(e) => {
            app.set_error(tf(
                "interop.status.import_failed",
                &[("file", &name), ("error", &import_error(&e))],
            ));
            return false;
        }
    };
    let mut project = imported.project;
    let mut report = imported.report;
    // The audio the archive carries, put on disk (round 29, ADR 0061); what could not be
    // written is said.
    for file in crate::warp::place_media(&mut project, &imported.media, name) {
        report.dropped("interop.report.d_audio_unwritten", vec![("file", file)]);
    }
    open_imported(app, project, report, name)
}

/// Open a project read from a `.dawproject` in place of the one open (one undo step).
fn open_imported(app: &mut CantusApp, mut project: Project, report: Report, name: &str) -> bool {
    for track in &mut project.tracks {
        if let InstrumentSpec::Pulsus(kit) = &mut track.instrument {
            for pad in &mut kit.pads {
                pad.name = crate::app::localized_pad_name(pad);
            }
        }
    }
    let first = project.tracks.first().map(|t| t.id);
    // A save in flight writes the project being replaced: it lands first (`save_job`).
    app.wait_for_save();
    // A pass in progress belongs to the song it was recorded into (tempo's review 5), as
    // `replace_project` has it; and a gesture to the project it was begun on (round 29's
    // third review).
    if app.is_recording() {
        app.stop_recording();
    }
    app.end_gesture();
    app.arrangement.let_go();
    app.warp.view.let_go();
    app.stop_transport();
    if !app.exec(Command::ReplaceProject {
        project: Box::new(project),
    }) {
        return false;
    }
    // Another project: what was copied from the one before names other things here.
    app.epoch += 1;
    app.plugin_crashes = Default::default();
    app.path = None;
    app.sync_audio_base();
    app.selected_track = None;
    app.selected_clip = None;
    app.selected_notes.clear();
    app.selected_clips.clear();
    app.selected_strips.clear();
    app.selected_strip = None;
    if let Some(id) = first {
        app.select_track(id);
    }
    app.seek(Ticks::ZERO);
    app.set_status(tf("interop.status.dawproject_imported", &[("file", &name)]));
    app.interop.report = Some(ReportWindow {
        title: tf("interop.report.title_import", &[("file", &name)]),
        report,
    });
    true
}

// ---- the report ---------------------------------------------------------------------

fn report_window(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(w) = &app.interop.report else {
        return;
    };
    let mut close = false;
    crate::kit::dialog::window(w.title.clone()) // r39:el-controls
        .id(egui::Id::new("cantus-interop-report"))
        .collapsible(false)
        .resizable(true)
        .default_width(space::GRID * 110.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            if crate::kit::dialog::title(ui, &w.title) {
                close = true; // r39:el-controls
            }
            let dropped: Vec<_> = w.report.dropped_items().collect();
            let kept: Vec<_> = w
                .report
                .items
                .iter()
                .filter(|i| i.severity == Severity::Info)
                .collect();
            egui::ScrollArea::vertical()
                .max_height(space::GRID * 90.0)
                .show(ui, |ui| {
                    if dropped.is_empty() {
                        para(ui, t("interop.report.lossless"), false);
                    } else {
                        form::band(ui, "interop.report.dropped");
                        for item in dropped {
                            para(ui, format!("\u{2022} {}", report_line(item)), false);
                        }
                    }
                    if !kept.is_empty() {
                        ui.add_space(space::S3);
                        form::band(ui, "interop.report.kept");
                        for item in kept {
                            para(ui, format!("\u{2022} {}", report_line(item)), true);
                        }
                    }
                });
            // r51:panels — board 11's footer, its one key at the right.
            let p = crate::kit::dialog_parts::footer_with(
                ui,
                None,
                None,
                Some(&t("interop.close")),
                true,
            );
            close |= p.primary || ui.input(|i| i.key_pressed(egui::Key::Escape));
        });
    if close {
        app.interop.report = None;
    }
}

// ---- dropping files -----------------------------------------------------------------

/// Where a MIDI file dropped at `pos` lands: the tick under the pointer, snapped as the
/// arrangement snaps, and before the track below the one it was dropped on — or, off the
/// arrangement, the default place.
pub fn drop_target(app: &CantusApp, pos: Option<egui::Pos2>) -> (Ticks, Option<usize>) {
    let geo = app.arrangement.geometry();
    let inside = |g: &crate::views::arrangement::TimelineGeometry, p: egui::Pos2| {
        p.x >= g.left && p.x <= g.left + g.width && p.y >= g.ruler_top
    };
    match (geo, pos) {
        (Some(g), Some(p)) if inside(&g, p) => {
            let mut at = crate::views::beats_to_ticks(g.beats(p.x)).max(Ticks::ZERO);
            if app.arrangement.snap {
                at = crate::views::bars::snap_floor(app.project(), at, app.arrangement.grid);
            }
            let index = g.row_at(p.y).map(|r| r + 1);
            (at, index)
        }
        _ => (default_at(app), None),
    }
}

fn dropped_files(app: &mut CantusApp, ctx: &egui::Context) {
    crate::padout_ui::poll_kit(app, false); // r37:drums — a kit read on its thread lands
    let (files, hovering, pos) = ctx.input(|i| {
        (
            i.raw.dropped_files.clone(),
            !i.raw.hovered_files.is_empty(),
            i.pointer.latest_pos(),
        )
    });
    if hovering {
        paint_drop_hint(app, ctx);
    }
    // Audio files become clips where they were dropped (ADR 0025), all in one undo step.
    let audio: Vec<PathBuf> = files
        .iter()
        .map(|f| f.path().to_path_buf())
        .filter(|p| crate::audio_files::is_audio_path(p))
        .collect();
    if !audio.is_empty() {
        crate::audio_files::drop_audio(app, &audio, pos);
    }
    for f in files {
        if crate::audio_files::is_audio_path(f.path()) {
            continue;
        }
        // r37:drums — a folder or an SFZ file: a kit (ADR 0100 §7).
        if crate::padout_ui::drop_kit(app, ctx, f.path(), pos) {
            continue;
        }
        // A Cantus project dropped on the window opens, as *Open* opens one (ADR 0066).
        if let Some(p) = crate::macos::open::project_of(&[f.path().to_path_buf()]) {
            app.request_open_path(p);
            continue;
        }
        let name = file_name(f.path());
        let lower = name.to_lowercase();
        let is_project = lower.ends_with(&format!(".{}", dawproject::EXTENSION));
        // From its file, found next to it, read on a thread (round 29's second review: a
        // drop read the whole archive here, and against no folder at all).
        if is_project && !f.path().as_os_str().is_empty() {
            import_dawproject_from(app, f.path());
            continue;
        }
        let bytes = match f.bytes() {
            Ok(b) => b,
            Err(e) => {
                app.set_error(tf(
                    "interop.status.import_failed",
                    &[("file", &name), ("error", &e)],
                ));
                continue;
            }
        };
        if midi::is_midi_path(Path::new(&lower)) {
            let (at, index) = drop_target(app, pos);
            let empty = sets_tempo_by_default(app);
            import_midi(app, &bytes, &name, false, empty, at, index);
        } else if is_project {
            import_dawproject(app, &bytes, &name);
        } else {
            app.set_error(tf("audioclips.drop.unsupported", &[("file", &name)]));
        }
    }
}

/// While a file is dragged over the window: say what dropping it does.
fn paint_drop_hint(app: &CantusApp, ctx: &egui::Context) {
    use crate::kit::text::{self, Elide, Policy, Role, Text};
    use crate::kit::{color::with_alpha, light, Fill, Style, Tok};
    let rect = app
        .arrangement
        .geometry()
        .map(|g| {
            egui::Rect::from_min_max(
                egui::pos2(g.left, g.ruler_top),
                egui::pos2(
                    g.left + g.width,
                    g.bottom().max(g.body_top + space::S8 * 2.0),
                ),
            )
        })
        .unwrap_or_else(|| ctx.content_rect());
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("interop.drop"),
    ));
    // Where it lands, in the selection colour (ADR 0024 §10: a drag shows where it
    // lands), and what dropping does on a plate of its own over it.
    let s = Style::current();
    crate::kit::with_brush(&painter, |b| {
        b.register(
            rect,
            "drop_target",
            &[Tok::Selection, Tok::Panel, Tok::Text],
            &[],
        );
        let r = rect.shrink(space::S1);
        b.rrect(r, s.r(3.0), Fill::Solid(with_alpha(s.t.selection, 0.10)));
        b.rrect_stroke(r, s.r(3.0), 2.0, s.t.selection);
        let tx = Text::key("audioclips.drop.hint", Role::Title, s.t.text)
            .policy(Policy::Elide(Elide::End));
        let w = text::measure(b.ctx(), &tx, s.tk()).x.min(r.width() - 40.0);
        let plate = egui::Rect::from_center_size(r.center(), egui::vec2(w + 32.0, s.s(34.0)));
        light::raised(b, plate, s.r(3.0), s.t.panel, light::RaisedOpts::default());
        let _ = text::paint(b, plate.shrink2(egui::vec2(16.0, 0.0)), &tx, s.tk());
    });
}
