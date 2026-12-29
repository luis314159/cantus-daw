//! The splash (ADR 0024 §12), like FL's: the window **starts as the splash** — 520 × 320,
//! no decorations, centred — showing the logo, the wordmark, the version and a progress
//! line, while the application opens behind it; then the same window turns into the main
//! one.
//!
//! - **What runs where.** The files (settings, the look, the layouts, the keymap), the
//!   project's parsing and the plug-in database are read on a thread; so is the MIDI scan
//!   (701 ms measured with no ports at all). The fonts and the audio stream open on the
//!   main thread, one stage per frame, so the splash keeps drawing.
//! - **The logo.** The first launch shows #2 as designed, baked into the executable at
//!   build time at 1× and 2× (`crates/cantus-app/build.rs`), so the first frame needs no
//!   rendering. From the second launch on the user's chosen logo and tint are shown, from
//!   the images the running application leaves in its cache ([`remember_logo`]).
//! - **The application** is `enum Shell { Booting, Running }`: the same `eframe::App`
//!   paints the splash, then the application.

use crate::app::{self, CantusApp, Files};
use crate::kit::color::{shade, with_alpha};
use crate::kit::logo::{self, LogoChoice};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{with_brush, Fill, Style, Tokens};
use crate::{i18n, LaunchOptions};
use cantus_core::Project;
use cantus_engine::{EngineHandle, MidiInputs};
use egui::{Align2, ColorImage, Rect, TextureHandle, TextureOptions, Vec2};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// The splash window's size, in points (without the verse).
pub const SIZE: Vec2 = Vec2::new(520.0, 320.0);

/// The splash window's size: taller by the verse's band when a verse shows (§6c).
pub fn size(verse: bool) -> Vec2 {
    if verse {
        SIZE + Vec2::new(0.0, crate::views::verse::SPLASH_BAND)
    } else {
        SIZE
    }
}
/// The logo's side on the splash, in points (baked at 1× and 2× of this).
pub const LOGO: f32 = 184.0;

/// An image baked into the executable: its side in pixels and its RGBA bytes.
#[derive(Copy, Clone, Debug)]
pub struct Baked {
    pub side: u32,
    /// Premultiplied RGBA for the splash; straight RGBA for the icon.
    pub rgba: &'static [u8],
}

/// What the executable brings baked in (ADR 0024 §12).
#[derive(Copy, Clone, Debug)]
pub struct Art {
    /// Logo #2 at 1× and 2× of [`LOGO`].
    pub logo_1x: Baked,
    pub logo_2x: Baked,
    /// The mark (ADR 0046) at 64 px in its designed colours: the window's icon where the
    /// application cannot set its own (off Windows) until the first frame does.
    pub icon: Baked,
}

/// The application: the splash while it opens, then itself.
#[allow(clippy::large_enum_variant)]
pub enum Shell {
    Booting(Boot),
    Running(Box<CantusApp>),
    /// The application lent to a window of its own's pass (ADR 0148,
    /// `windows_pass::lend`): taken back at the shell's next call.
    Lent,
}

/// What the thread reads.
struct Read {
    files: Files,
    project: Option<(Project, PathBuf)>,
    /// The project named on the command line that could not be opened, and why: said on
    /// the status line once the window is up (round 22), not only in the log.
    refused: Option<(PathBuf, cantus_project::StoreError)>,
    /// It opened, but its integrity hash did not match.
    integrity_warning: bool,
    /// It opened, with this many clips taken out of link groups they did not match.
    links_repaired: usize,
    warps_repaired: usize,
    lateness_repaired: usize,
    gain_envs_repaired: usize,
    plugins: cantus_host::PluginDb,
}

/// One step of opening, one per frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    Fonts,
    Files,
    Audio,
    Midi,
    Assemble,
}

impl Stage {
    fn key(self) -> &'static str {
        match self {
            Stage::Start | Stage::Fonts | Stage::Files => "workspace.splash.files",
            Stage::Audio => "kit.splash.audio",
            Stage::Midi => "kit.splash.midi",
            Stage::Assemble => "kit.splash.song",
        }
    }

    fn progress(self) -> f32 {
        match self {
            Stage::Start => 0.05,
            Stage::Fonts => 0.15,
            Stage::Files => 0.3,
            Stage::Audio => 0.5,
            Stage::Midi => 0.7,
            Stage::Assemble => 0.9,
        }
    }
}

/// The splash's state.
pub struct Boot {
    options: LaunchOptions,
    stage: Stage,
    fonts: bool,
    read: Option<Receiver<Read>>,
    got: Option<Read>,
    engine: Option<EngineHandle>,
    /// The interface of an ASIO driver not loaded, for it is not plugged in.
    waits: Option<String>,
    midi: Option<Receiver<MidiInputs>>,
    midi_got: Option<Option<MidiInputs>>,
    logo: Option<TextureHandle>,
    owner: Option<raw_window_handle::RawWindowHandle>,
    started: Instant,
    /// The verse chosen at launch (§6c), and whether *Don't show again* was clicked.
    verse: crate::verse::Launch,
    hide_verse: bool,
}

impl Boot {
    pub fn new(cc: &eframe::CreationContext<'_>, options: LaunchOptions) -> Boot {
        let owner = {
            use raw_window_handle::HasWindowHandle;
            cc.window_handle().ok().map(|h| h.as_raw())
        };
        // The splash's own look, whatever the theme: the default's, Slate Lapis Night (ADR
        // 0111, amended 2026-11-18), in its face (the fonts stage installs it; the saved
        // theme follows at assembly).
        let look = crate::theme_slate_lapis::slate_lapis_night_tokens();
        crate::kit::system::set_face(look.system.face);
        crate::kit::tokens::install(look);
        let logo = splash_image(&cc.egui_ctx, options.art.as_ref());
        Boot {
            options,
            stage: Stage::Start,
            fonts: false,
            read: None,
            got: None,
            engine: None,
            waits: None,
            midi: None,
            midi_got: None,
            logo,
            owner,
            started: Instant::now(),
            verse: crate::verse::Launch::default(),
            hide_verse: false,
        }
    }

    /// The verse to show on the splash and then in the window (`verse::Launch::read`,
    /// done before the window opens, which it sizes).
    pub fn with_verse(mut self, verse: crate::verse::Launch) -> Boot {
        self.verse = verse;
        self
    }

    /// Take one step. Returns the application once everything is in.
    /// The next stage. The application comes back boxed, and is built in a frame of its
    /// own ([`Self::assemble`]): this one is inlined into the window's `ui`, so a value held
    /// here sits on the main thread's stack (1 MB on Windows) under every stage — the
    /// engine's start included (round 39's start-up crash).
    fn step(&mut self, ctx: &egui::Context) -> Option<Box<CantusApp>> {
        match self.stage {
            Stage::Start => {
                let (tx, rx) = channel();
                let dir = app::config_dir();
                let locale = self
                    .options
                    .locale
                    .as_deref()
                    .and_then(i18n::Locale::from_code);
                let path = self.options.project.clone();
                let ctx2 = ctx.clone();
                std::thread::spawn(move || {
                    let files = Files::read(&dir, locale);
                    let mut refused = None;
                    let mut integrity_warning = false;
                    let mut links_repaired = 0;
                    let mut warps_repaired = 0;
                    let mut lateness_repaired = 0;
                    let mut gain_envs_repaired = 0;
                    let project = path.and_then(|p| {
                        let first = cantus_project::load(&p, true);
                        // As *Open* does: a hash that does not match opens with a warning.
                        let loaded = match first {
                            Err(cantus_project::StoreError::Format(
                                cantus_project::FormatError::Integrity { .. },
                            )) => {
                                integrity_warning = true;
                                cantus_project::load(&p, false)
                            }
                            other => other,
                        };
                        match loaded {
                            Ok(l) => {
                                links_repaired = l.links_repaired;
                                warps_repaired = l.warps_repaired;
                                lateness_repaired = l.lateness_repaired;
                                gain_envs_repaired = l.gain_envs_repaired;
                                Some((l.project, p))
                            }
                            Err(e) => {
                                log::error!("could not open {}: {e}", p.display());
                                refused = Some((p, e));
                                None
                            }
                        }
                    });
                    let plugins =
                        cantus_host::PluginDb::load(&app::data_dir().join("plugins.json"));
                    let _ = tx.send(Read {
                        files,
                        project,
                        refused,
                        integrity_warning,
                        links_repaired,
                        warps_repaired,
                        lateness_repaired,
                        gain_envs_repaired,
                        plugins,
                    });
                    ctx2.request_repaint();
                });
                self.read = Some(rx);
                self.stage = Stage::Fonts;
            }
            Stage::Fonts => {
                // The real window: the system font fallback armed (round 26).
                crate::font_fallback::install_for_window(ctx);
                crate::design::install_style(ctx);
                self.fonts = true;
                self.stage = Stage::Files;
            }
            Stage::Files => {
                if let Some(r) = self.read.as_ref().and_then(|rx| rx.try_recv().ok()) {
                    self.got = Some(r);
                    self.stage = Stage::Audio;
                }
            }
            Stage::Audio => {
                let settings = &self.got.as_ref()?.files.settings;
                // r50 — an ASIO driver is not loaded while its interface is unplugged.
                self.waits = app::asio_unplugged(settings);
                let engine = match &self.waits {
                    Some(_) => cantus_engine::EngineHandle::dummy(),
                    None => app::start_engine(settings),
                };
                if engine.is_live() {
                    let (tx, rx) = channel();
                    let sender = engine.midi_sender();
                    let ctx2 = ctx.clone();
                    // The controller tap (round 29, ADR 0062): mapped messages wake the
                    // window; `assemble` keeps the tap for rescans and restarts.
                    let tap = crate::controllers::waking_tap(ctx);
                    std::thread::spawn(move || {
                        let _ = tx.send(MidiInputs::open_with(sender, tap));
                        ctx2.request_repaint();
                    });
                    self.midi = Some(rx);
                } else {
                    self.midi_got = Some(None);
                }
                self.engine = Some(engine);
                self.stage = Stage::Midi;
            }
            Stage::Midi => {
                if self.midi_got.is_none() {
                    if let Some(m) = self.midi.as_ref().and_then(|rx| rx.try_recv().ok()) {
                        self.midi_got = Some(Some(m));
                    }
                }
                if self.midi_got.is_some() {
                    self.stage = Stage::Assemble;
                }
            }
            Stage::Assemble => {
                return self.assemble(ctx);
            }
        }
        None
    }

    /// The last stage: the application assembled, boxed. Never inlined into [`Self::step`]:
    /// the application is large, and its frame is only on the stack while it is built.
    #[inline(never)]
    fn assemble(&mut self, ctx: &egui::Context) -> Option<Box<CantusApp>> {
        let read = self.got.take()?;
        let engine = self.engine.take()?;
        let midi = self.midi_got.take().flatten();
        let (project, path) = match read.project {
            Some((p, path)) => (Some(p), Some(path)),
            // Nothing to open: the program opens on a demo (round 19), so the first
            // thing anybody hears is what Cantus can do.
            None if !self.options.stress => (Some(crate::demos::startup_project()), None),
            None => (None, None),
        };
        // Its file known before the first compile (round 29, review 2).
        let mut files = read.files;
        files.project_path = path.clone();
        let mut app = Box::new(CantusApp::assemble(
            ctx,
            files,
            project,
            engine,
            midi,
            Some(read.plugins),
            self.owner,
            self.options.stress,
        ));
        if path.is_some() {
            app.path = path;
        }
        if let Some(key) = &self.waits {
            crate::audio_setup::plug::lose(&mut app, key);
        }
        if let Some((p, e)) = &read.refused {
            app.set_error(crate::recovery_text::open_failed(p, e));
        } else if read.integrity_warning {
            app.set_error(crate::i18n::t("status.integrity"));
        } else if read.links_repaired > 0 {
            app.set_error(crate::links::repaired_text(read.links_repaired));
        } else if read.warps_repaired > 0 {
            app.set_error(crate::warp::repaired_text(read.warps_repaired));
        } else if read.gain_envs_repaired > 0 {
            app.set_error(crate::i18n::tf(
                "clipfx.status.envs_repaired",
                &[("n", &read.gain_envs_repaired)],
            ));
        } else if read.lateness_repaired > 0 {
            app.set_error(crate::i18n::tf(
                "freeze.lateness_repaired",
                &[("n", &read.lateness_repaired)],
            ));
        }
        // The journal of this session, after reading what gone ones left (round 22).
        app.start_session(&app::data_dir());
        self.options.apply_flags(&mut app);
        if self.hide_verse {
            crate::views::verse::turn_off(&mut app);
        } else if let Some(v) = self.verse.shown {
            app.verse = Some(crate::views::verse::Card::new(v.reference));
        }
        log::info!(
            "opened in {:.0} ms",
            self.started.elapsed().as_secs_f64() * 1000.0
        );
        Some(app)
    }
}

/// What the splash shows of the verse: the passage, or the word that it will not show.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum SplashVerse {
    None,
    Shown(crate::verse::Shown),
    Hidden,
}

/// Paint the splash over `ui`'s whole rect: the logo, and — once the fonts are in — the
/// wordmark, the version and the step `key`; the progress bar at `progress` (0…1); the
/// verse's band under it all. Returns where the verse went, and whether *Don't show
/// again* was clicked.
fn paint(
    ui: &mut egui::Ui,
    logo: Option<&TextureHandle>,
    key: &str,
    progress: f32,
    fonts: bool,
    verse: SplashVerse,
) -> (Option<crate::views::verse::Painted>, bool) {
    let rect = ui.max_rect();
    let s = Style::new(crate::theme_slate_lapis::slate_lapis_night_tokens());
    let t = s.t;
    let full = size(verse != SplashVerse::None);
    // The splash's own window is its size; a main window opened at once (`--no-splash`,
    // issue #1) shows the splash at its own size in the middle.
    let card = if rect.width() > full.x * 1.5 && rect.height() > full.y * 1.5 {
        Rect::from_center_size(rect.center(), full)
    } else {
        rect
    };
    let k = (card.width() / full.x).min(card.height() / full.y).max(0.1);
    let at = |x: f32, y: f32| card.min + Vec2::new(x, y) * k;
    let band = Rect::from_min_max(at(0.0, SIZE.y), at(SIZE.x, full.y));
    let mut clicked = false;
    let mut hover = None;
    if let SplashVerse::Shown(_) = verse {
        let hit = crate::views::verse::splash_hide_rect(band, k);
        let r = ui.interact(
            hit,
            egui::Id::new("cantus-splash-hide-verse"),
            egui::Sense::click(),
        );
        clicked = r.clicked();
        hover = r.hover_pos();
        if r.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    with_brush(ui.painter(), |b| {
        b.rect(rect, Fill::V(shade(t.ink, 0.04), shade(t.ink, -0.05)));
        b.rrect_soft(
            Rect::from_center_size(at(150.0, 150.0), Vec2::splat(300.0 * k)),
            150.0 * k,
            Fill::Solid(with_alpha(t.brand, 0.035)),
            220.0 * k,
        );
        let l = Rect::from_min_size(at(36.0, 44.0), Vec2::splat(LOGO * k));
        if let Some(tex) = logo {
            b.foreign(tex.id(), b.snap_rect(l));
        }
        if fonts {
            let wm = Rect::from_min_size(at(244.0, 96.0), Vec2::new(250.0, 56.0) * k);
            let _ = text::paint(
                b,
                wm,
                &Text::new("Cantus", Role::Section, t.text)
                    .caps(true)
                    .align(Align2::LEFT_CENTER),
                3.2 * k,
            );
            let v = Rect::from_min_size(at(248.0, 150.0), Vec2::new(240.0, 18.0) * k);
            let _ = text::paint(
                b,
                v,
                &Text::new(crate::APP_VERSION, Role::Value, t.text_dim).align(Align2::LEFT_CENTER),
                k,
            );
            let p = Rect::from_min_size(at(248.0, 238.0), Vec2::new(236.0, 16.0) * k);
            let _ = text::paint(
                b,
                p,
                &Text::key(key, Role::Body, t.text_dim)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                k,
            );
        }
        let bar = b.snap_rect(Rect::from_min_size(
            at(248.0, 260.0),
            Vec2::new(236.0, 4.0) * k,
        ));
        b.rrect(bar, 2.0 * k, Fill::Solid(with_alpha(t.text_dim, 0.25)));
        let done = Rect::from_min_size(
            bar.min,
            Vec2::new(bar.width() * progress.clamp(0.0, 1.0), bar.height()),
        );
        b.rrect(b.snap_rect(done), 2.0 * k, Fill::Solid(t.brand));
        let painted = match verse {
            SplashVerse::Shown(v) if fonts => {
                Some(crate::views::verse::paint_splash(b, band, v, &t, k, hover))
            }
            SplashVerse::Hidden if fonts => {
                let _ = text::paint(
                    b,
                    band.shrink2(Vec2::new(40.0 * k, 0.0)),
                    &Text::key("verse.hidden", Role::Body, t.text_dim)
                        .align(Align2::CENTER_CENTER)
                        .policy(Policy::Elide(Elide::End)),
                    k,
                );
                None
            }
            _ => None,
        };
        b.rrect_stroke(
            b.snap_rect(card).shrink(b.px() * 0.5),
            0.0,
            b.px(),
            with_alpha(t.text, 0.08),
        );
        (painted, clicked)
    })
}

/// r51:panels — the splash in miniature over `ui`'s rect, wearing `logo` (Settings ›
/// Appearance › Logo and icon shows what the next start will look like).
pub fn paint_preview(ui: &mut egui::Ui, logo: Option<&TextureHandle>) {
    let _ = paint(ui, logo, "kit.splash.song", 0.62, true, SplashVerse::None);
}

/// The splash as the screenshots show it: the logo rendered on the spot, the MIDI scan
/// under way.
pub fn paint_splash(root: &mut egui::Ui, progress: f32) {
    let _ = paint_splash_with(root, progress, SplashVerse::None);
}

/// The splash with a verse, as the screenshots and the tests show it; returns where the
/// verse went.
pub fn paint_splash_with(
    root: &mut egui::Ui,
    progress: f32,
    verse: SplashVerse,
) -> Option<crate::views::verse::Painted> {
    let ctx = root.ctx().clone();
    let id = egui::Id::new("cantus-splash-shot");
    let tex = ctx.data(|d| d.get_temp::<TextureHandle>(id)).or_else(|| {
        let t = splash_image(&ctx, None)?;
        ctx.data_mut(|d| d.insert_temp(id, t.clone()));
        Some(t)
    });
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(root, |ui| {
            paint(ui, tex.as_ref(), "kit.splash.midi", progress, true, verse).0
        })
        .inner
}

impl Shell {
    /// The application, once it runs. // r35:stage
    pub fn running(&self) -> Option<&CantusApp> {
        match self {
            Shell::Running(app) => Some(app),        // r35:stage
            Shell::Booting(_) | Shell::Lent => None, // r35:stage
        } // r35:stage
    } // r35:stage
} // r35:stage

// r40:memory — egui makes its font atlas as wide as the driver's largest texture (16 384
// texels on the scorecard's machine) and the OpenGL driver keeps copies of every texture
// in the process: a narrower atlas holds the same glyphs in fewer private bytes (ADR 0120
// §4: −2.2 MB mapped on an empty song). Only egui's own reading of the side is lowered —
// the painter still takes any texture the driver can — so 4 096 keeps a panel-sized
// texture on a 4K screen inside egui's debug-build check.
/// The widest texture side egui is told of.
pub const TEXTURE_SIDE: usize = 4096;

/// Lower the texture side the window's input reports to [`TEXTURE_SIDE`] (the shell does
/// it before every pass; egui keeps the last side it was told of).
pub fn cap_texture_side(raw: &mut egui::RawInput) {
    if let Some(side) = raw.max_texture_side.as_mut() {
        *side = (*side).min(TEXTURE_SIDE);
    }
}

impl Shell {
    /// The application back from a window's pass (ADR 0148).
    fn reclaim(&mut self) {
        if matches!(self, Shell::Lent) {
            if let Some(app) = crate::windows_pass::take_back() {
                *self = Shell::Running(app);
            }
        }
    }
}

impl eframe::App for Shell {
    /// macOS: a text edit chosen in the menu bar while a field had the focus, handed to egui
    /// as the events its key makes (ADR 0066). Nothing is queued elsewhere.
    ///
    /// Several screens (ADR 0148): eframe calls this before every window's pass — a window of
    /// its own gets its own screen's scale (`windows_pass::adjust_input`) and the application
    /// is lent to its pass; the main window's pass takes it back.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.reclaim();
        crate::macos::menu::inject(raw_input);
        cap_texture_side(raw_input); // r40:memory
        if raw_input.viewport_id != egui::ViewportId::ROOT {
            if let Shell::Running(app) = self {
                crate::windows_pass::adjust_input(app, ctx, raw_input);
            }
            if matches!(self, Shell::Running(_)) {
                if let Shell::Running(app) = std::mem::replace(self, Shell::Lent) {
                    crate::windows_pass::lend(app);
                }
            }
        }
    }

    // r35:stage — the companion window's transparency and its dancing while this window is
    // minimised (ADR 0091 §2).
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        crate::stage::companion::clear_color(self.running(), visuals) // r35:stage
    } // r35:stage

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.reclaim();
        if let Shell::Running(app) = self {
            crate::stage::companion::logic(app, ctx); // r35:stage
        } // r35:stage
    } // r35:stage

    fn ui(&mut self, root: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.reclaim();
        let ctx = root.ctx().clone();
        match self {
            // Never seen: a window's pass kept it (its next call gives it back).
            Shell::Lent => ctx.request_repaint(),
            // The app's own frame, whole (final review: the shell had a copy of it that
            // missed the taskbar's poll): one path, so the two cannot drift.
            Shell::Running(app) => eframe::App::ui(&mut **app, root, frame),
            Shell::Booting(boot) => {
                let (key, progress, fonts) = (boot.stage.key(), boot.stage.progress(), boot.fonts);
                let logo = boot.logo.clone();
                let verse = match boot.verse.shown {
                    Some(_) if boot.hide_verse => SplashVerse::Hidden,
                    Some(v) => SplashVerse::Shown(v),
                    None => SplashVerse::None,
                };
                let hide = egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(root, |ui| {
                        paint(ui, logo.as_ref(), key, progress, fonts, verse).1
                    })
                    .inner;
                boot.hide_verse |= hide;
                if let Some(app) = boot.step(&ctx) {
                    // The window's title is the project's (ADR 0052), from the first frame.
                    let title = crate::views::transport::title::title_of(&app);
                    become_main_window(&ctx, &boot.options, &title);
                    *self = Shell::Running(app);
                }
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
    }
}

/// The main window's size before it is maximised (and the restored size a maximised one
/// comes back to), and the smallest it can be made.
pub const MAIN_SIZE: Vec2 = Vec2::new(1280.0, 800.0);
pub const MIN_SIZE: Vec2 = Vec2::new(960.0, 600.0);

/// What the splash is told to become the main window, titled with the project (ADR 0052):
/// decorations back, resizable, no largest size, the saved size or maximised — each sent once,
/// in this order (the size before the maximise: winit forgets a maximise a later size asks for).
/// With no splash (`--no-splash`, `--safe-graphics`; issue #1, ADR 0146) the window was
/// made the main window already: only its title and its opacity.
pub fn main_window_commands(options: &LaunchOptions, title: &str) -> Vec<egui::ViewportCommand> {
    use egui::ViewportCommand as C;
    let mut v = vec![C::Title(title.to_string())];
    if !options.graphics.splash() {
        v.push(C::Transparent(false)); // r35:stage
        return v;
    }
    v.push(C::Decorations(true));
    // The splash was made with alpha so the stage's companion window can be see-through
    // (ADR 0091 §2); the main window itself is opaque. // r35:stage
    v.push(C::Transparent(false)); // r35:stage
    v.push(C::Resizable(true));
    // The splash was made fixed, and on X11 winit keeps a fixed window's size as its largest
    // and never forgets it: `Resizable(true)` alone gave the main window 520 × 320 as the most
    // it could be (discussion #7, “Make the window resizable”). No limit, said aloud.
    v.push(C::MaxInnerSize(Vec2::INFINITY));
    v.push(C::MinInnerSize(MIN_SIZE));
    match options.window {
        Some((w, h)) => v.push(C::InnerSize(Vec2::new(w, h))),
        None => {
            v.push(C::InnerSize(MAIN_SIZE));
            v.push(C::Maximized(true));
        }
    }
    v
}

/// The splash turns into the main window (`main_window_commands`), once.
fn become_main_window(ctx: &egui::Context, options: &LaunchOptions, title: &str) {
    for c in main_window_commands(options, title) {
        ctx.send_viewport_cmd(c);
    }
}

/// Where the running application leaves the splash's images of the chosen logo.
fn cache_path(scale: u32) -> PathBuf {
    app::config_dir()
        .join("cache")
        .join(format!("splash-{scale}x.png"))
}

/// The splash's logo: the user's, from the cache the application left; else the one baked
/// into the executable; else rendered now (tests, and builds without the art).
fn splash_image(ctx: &egui::Context, art: Option<&Art>) -> Option<TextureHandle> {
    let two = ctx.pixels_per_point() > 1.25;
    let scale = if two { 2 } else { 1 };
    let img = read_png(&cache_path(scale))
        .or_else(|| {
            art.map(|a| {
                let baked = if two { a.logo_2x } else { a.logo_1x };
                let side = baked.side as usize;
                ColorImage::from_rgba_premultiplied([side, side], baked.rgba)
            })
        })
        .or_else(|| {
            let px = (LOGO * scale as f32) as u32;
            let t = crate::theme_slate_lapis::slate_lapis_night_tokens();
            let svg = logo::svg_for(logo::Logo::DEFAULT, logo::Tint::Original, &t, px);
            logo::render_svg(&svg, px)
        })?;
    Some(ctx.load_texture("cantus-splash-logo", img, TextureOptions::LINEAR))
}

fn read_png(path: &Path) -> Option<ColorImage> {
    let bytes = std::fs::read(path).ok()?;
    let pix = tiny_skia::Pixmap::decode_png(&bytes).ok()?;
    Some(ColorImage::from_rgba_premultiplied(
        [pix.width() as usize, pix.height() as usize],
        pix.data(),
    ))
}

/// Leave the chosen logo where the next launch's splash finds it (on a worker: the
/// detailed logos take tens of milliseconds to render). The default, as designed, needs
/// nothing: it is baked into the executable.
///
/// r51:panels — the user's own logo (`own`), when it is worn, is what the splash shows.
pub fn remember_logo(
    choice: LogoChoice,
    tokens: &Tokens,
    own: Option<std::sync::Arc<crate::kit::logo_own::OwnImage>>,
) {
    let dir = app::config_dir().join("cache");
    if choice.is_default() && own.is_none() {
        for scale in [1, 2] {
            let _ = std::fs::remove_file(cache_path(scale));
        }
        return;
    }
    let t = *tokens;
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        for scale in [1u32, 2] {
            let px = (LOGO * scale as f32) as u32;
            if let Some(o) = &own {
                if let Some(bytes) = o.render(px).and_then(|p| p.encode_png().ok()) {
                    let _ = std::fs::write(cache_path(scale), bytes);
                }
                continue;
            }
            let svg = logo::svg_for(choice.logo(), choice.tint, &t, px);
            let Some(img) = logo::render_svg(&svg, px) else {
                continue;
            };
            let Some(mut pix) = tiny_skia::Pixmap::new(px, px) else {
                continue;
            };
            for (d, s) in pix.pixels_mut().iter_mut().zip(&img.pixels) {
                if let Some(c) =
                    tiny_skia::PremultipliedColorU8::from_rgba(s.r(), s.g(), s.b(), s.a())
                {
                    *d = c;
                }
            }
            if let Ok(bytes) = pix.encode_png() {
                let _ = std::fs::write(cache_path(scale), bytes);
            }
        }
    });
}

/// The window's icon at creation, from the art baked into the executable.
///
/// On Windows this is an *empty* icon on purpose: eframe would otherwise set its own copy
/// of the baked icon (resampled to the taskbar's size) whenever the window first becomes
/// active, which can be after the application has given it the user's colour
/// (`window_icon`). Until the first frame of the application, the taskbar shows the
/// executable's icon, which is the same mark at every size.
pub fn icon(art: Option<&Art>) -> Option<egui::IconData> {
    if cfg!(windows) {
        return Some(egui::IconData::default());
    }
    let a = art?;
    Some(egui::IconData {
        rgba: a.icon.rgba.to_vec(),
        width: a.icon.side,
        height: a.icon.side,
    })
}
