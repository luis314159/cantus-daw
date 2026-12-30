//! # cantus-ui
//!
//! The egui front end (ADR 0003). Holds a `CommandBus`, talks to the engine through an
//! `EngineHandle`, and never touches audio state directly.

#![forbid(unsafe_code)]

// The tool table for agents (round 34, ADRs 0081–0086).
pub mod ai_mcp; // r34:mcp — the MCP server, its pump and host (ADR 0081)
pub mod ai_tools;
pub mod app;
pub mod ara; // r36:ara — ARA 2 plug-ins on audio clips (ADR 0097)
pub mod audio_clips;
pub mod audio_files;
pub mod audio_setup;
pub mod audition_voice; // r46:grooves (review A3): who holds the one audition voice
pub mod auto_write;
pub mod automation;
pub mod autosave;
pub mod boot;
pub mod bounce;
pub mod clip_make; // r46:clip-make (ADR 0180)
pub mod clip_make_presets; // r46:clip-make
pub mod clipboard;
pub mod clipfx;
pub mod clips;
pub mod comping;
/// MIDI learn and controller mapping (round 29, ADR 0062).
pub mod controllers;
pub mod controllers_feedback;
pub mod controllers_input;
pub mod controllers_learn;
pub mod controllers_words;
pub mod count_in;
pub mod dance_import; // r35:import
pub mod dance_live; // r35:dancer — the dancers live on the interface (ADR 0087)
pub mod dance_texture; // r35 contract — a stage as a texture (ADR 0087)
pub mod demos;
pub mod design;
pub mod docs;
pub mod drive; // r39:ux-a — what drives a control, in words (ADR 0109)
pub mod font_fallback;
pub mod freeze;
pub mod gestures;
pub mod grooves; // r46:grooves (ADR 0178): the groove library in the app
pub mod hosted_inst;
pub mod hosted_view;
pub mod i18n;
pub mod icons;
pub mod inst_choices;
pub mod keyboard;
pub mod keymap;
pub mod kit;
pub mod layout;
pub mod links;
#[cfg(target_os = "linux")]
pub mod linux_desktop;
pub mod ml_service; // r34:stems — the model store and helper client (ADR 0085)
pub mod mpe; // r33:mpe
pub mod note_names; // r45:looks — the one place a note is named for the user (ADR 0177 §8)
pub mod notefx_menus;
pub mod notefx_ui;
pub mod notes_from; // r50:notes
pub mod older_releases; // r48 — preference files an older release also reads (ADR 0184)
pub mod padout_ui; // r37:drums — Split to strips, Merge back (ADR 0100)
pub mod record_mode; // r36:record (ADR 0092)
pub mod scene; // r40:p3 — the instruments' scenes as projected vectors (ADR 0126), builder `scene`
pub mod screens; // multimon — several screens (ADR 0148)
pub mod select_more; // r51:window — «Same colour» and «Invert selection»
pub mod shot_scene; // r37:finish — a capture scene for the real app (ADR 0103)
pub mod starting_choice; // fx3:start
pub mod stems_ui; // r34:stems — Separate stems… (ADR 0085)
pub mod strip_rec; // r47:recorder — the recorder on the strip's takes (ADR 0182)
pub mod tympanum_load;
pub mod tympanum_pack_job; // r43:tympanum — a modelled kit written out as a sample pack
pub mod windows; // multimon — windows of their own (ADR 0148)
pub mod windows_docks; // multimon
pub mod windows_layouts; // multimon — the built-in layouts for several screens
pub mod windows_pass; // multimon
mod windows_root; // multimon // r40:tymp-engine — Tympanum's recorded kits read from their packs (ADR 0124)
                  // macOS's menu bar (round 30, ADR 0066); its model is tested everywhere.
pub mod arcus_level; // r42:arcus-p5 — Arcus's presets levelled on a musical phrase
pub mod editor; // r36:editor — the audio editor (ADR 0096)
pub mod editor_windows; // r42:editor-windows — pinned editors, several at once (ADR 0161)
mod editor_windows_park; // r42:editor-windows
pub mod engines;
pub mod esc; // r39:ux-b — Esc closes what opened last (ADR 0110)
pub mod external_service; // r36:external — external units and the ping (ADR 0094)
pub mod graphics_options; // issue #1 — safe-graphics start (ADR 0146)
pub mod history_text;
pub mod inserts_clip;
pub mod live_tech; // r45:roll-views (ADR 0172): techniques chosen while recording
pub mod macos;
pub mod menu_commands;
pub mod menu_keys; // r39:ux-b — every kit menu answers the keyboard (ADR 0110) // r39:ux-b — menu rows the palette runs too (ADR 0110)
pub mod palette_index;
pub mod perf_status;
pub mod picker;
pub mod picker_catalog;
pub mod picker_prefs;
pub mod picker_query;
pub mod pitch;
pub mod preset_audition; // r37:library — presets heard before they are chosen (ADR 0101)
pub mod preset_browser; // r37:library
pub mod preset_catalog; // r37:library
pub mod preset_data; // r37:library
pub mod preset_measure; // r37:library
pub mod preset_query; // r37:library
pub mod preset_tags; // r37:library
pub mod quick_devices; // r39:ux-b — recent devices one click away (ADR 0110)
pub mod raster;
pub mod recent;
pub mod record_pass;
pub mod record_session;
pub mod recording;
pub mod recovery;
pub mod recovery_restore;
pub mod recovery_session;
pub mod recovery_text;
pub mod repaint_log; // round 38: what keeps the window drawing, written to a file when asked
pub mod ripple_ui; // r40:ripple — insert and delete time, the section drag (ADR 0116)
pub mod routing_actions;
pub mod samples;
pub mod save_job;
/// The score: its view state, files and edits (round 32, ADR 0075).
pub mod score;
pub mod score_job; // r51:conductor (ADR 0202): engraved off the interface's thread
pub mod score_scope; // r51:conductor: the tracks a score shows
pub mod score_select; // r51:conductor: the score's selection over several clips
pub mod screen_scale;
pub mod sectio_ui; // r37:piano (ADR 0099): Sectio in the app
pub mod session_play; // r33:session (ADR 0076)
pub mod session_play_rec; // r33:session
pub mod settings;
pub mod stage; // r35:stage — the stage over the workspace, the companion, streaming (ADR 0091)
pub mod startup_probe;
pub mod surface; // r36:external — Mackie Control and HUI surfaces (ADR 0095)
pub mod swap;
pub mod takes;
pub mod tech_import; // r45:roll-views (ADR 0172): Cubase's Expression Maps onto a track
pub mod templates;
pub mod tempo_ui;
pub mod theme;
pub mod theme_added;
pub mod theme_family;
pub mod theme_five; // r51:theme — Vitral, Obsidiana, Talavera, Aurora, Neón
pub mod theme_graphite;
pub mod theme_light; // r51:theme — the still pictures past the song's end (ADR 0201)
pub mod theme_redrawn;
pub mod theme_slate;
pub mod theme_slate_lapis;
pub mod theme_slate_lapis_calm; // r43:polish — the calm room
pub mod theme_studio_ink;
pub mod track_colours; // r51:theme — a theme's eight colours for tracks (ADR 0201)
pub mod transcribe_ui; // r34:transcribe — Convert to MIDI (ADR 0086)
pub mod verse;
pub mod video_export; // r35:video — Export video… (ADR 0088)
pub mod views;
pub mod warp;
pub mod waveform;
pub mod widgets;
pub mod window_icon;
pub mod window_watch; // issue #1 — the window's watchdog (ADR 0146)
pub mod workflow;

pub use app::{starter_project, stress_project, welcome_project, CantusApp, APP_VERSION};

use std::path::PathBuf;

#[derive(Debug, Default, Clone)]
pub struct LaunchOptions {
    /// Project file to open at startup.
    pub project: Option<PathBuf>,
    /// Load the 20 000-note stress project (ADR 0003 guardrail).
    pub stress: bool,
    /// Force a locale (`en`, `es`).
    pub locale: Option<String>,
    /// Open at this window size instead of maximized (also handy for screenshots).
    pub window: Option<(f32, f32)>,
    /// Start in the mixer instead of the piano roll.
    pub mixer: bool,
    /// Start in the channel rack, for the same reason as `--mixer`.
    pub rack: bool,
    /// Select this track (by index) at startup, so a view of a particular track can be
    /// looked at without driving the arrangement — synthetic input is unreliable here.
    pub track: Option<usize>,
    /// Open the shortcuts editor at startup (handy for a look without hunting the menu).
    pub shortcuts: bool,
    /// Open the settings dialog at startup, for the same reason.
    pub settings: bool,
    /// Put an effect with an editor (`eq` or `comp`) on the selected track's strip and open
    /// its editor at startup — a look at an editor without driving the inspector.
    pub editor: Option<String>,
    /// Start the transport at startup, so meters and analysers have something to show.
    pub play: bool,
    /// The splash's logo and the window's icon, baked into the executable at build time
    /// (`crates/cantus-app/build.rs`). Without them the splash renders the logo itself.
    pub art: Option<boot::Art>,
    /// How the window is opened: vsync, multisampling, the splash, a fixed scale
    /// (`--safe-graphics` and its parts, `CANTUS_GRAPHICS`; issue #1, ADR 0146).
    pub graphics: graphics_options::Graphics,
}

impl LaunchOptions {
    /// What the flags ask of the application once it is open.
    pub fn apply_flags(&self, app: &mut CantusApp) {
        if self.mixer {
            app.show_central(app::CentralView::Mixer);
        }
        if self.rack {
            app.show_central(app::CentralView::ChannelRack);
        }
        if let Some(id) = self
            .track
            .and_then(|i| app.project().tracks.get(i).map(|t| t.id))
        {
            app.select_track(id);
        }
        app.show_shortcuts = self.shortcuts;
        app.show_settings = self.settings;
        if let Some(kind) = self.editor.as_deref() {
            app.demo_editor(kind);
        }
        if self.play {
            app.toggle_play();
        }
        // issue #1 — a scale fixed for the session (`--scale`, `--safe-graphics`).
        if let Some(scale) = self.graphics.scale() {
            app.screen_follow.pin(scale);
        }
    }
}

/// The window's options: the splash (ADR 0024 §12) — 520 × 320, no decorations, centred
/// — or, with `--no-splash`/`--safe-graphics`, the main window itself, decorated,
/// resizable, maximised or at `--window`'s size; vsync and multisampling as asked
/// (issue #1, ADR 0146). `verse` makes the splash tall enough for the verse.
pub fn native_options(options: &LaunchOptions, verse: bool) -> eframe::NativeOptions {
    let g = &options.graphics;
    let alpha = stage::companion::alpha_wanted() && g.alpha_allowed(); // r35:stage
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(i18n::t("app.title"))
        .with_app_id("cantus")
        .with_transparent(alpha); // r35:stage — see `alpha_wanted`
    viewport = if g.splash() {
        viewport
            .with_inner_size(boot::size(verse))
            .with_decorations(false)
            .with_resizable(false)
    } else {
        let (size, maximized) = match options.window {
            Some((w, h)) => (egui::vec2(w, h), false),
            None => (boot::MAIN_SIZE, true),
        };
        viewport
            .with_inner_size(size)
            .with_min_inner_size(boot::MIN_SIZE)
            .with_decorations(true)
            .with_resizable(true)
            .with_maximized(maximized)
    };
    if let Some(icon) = boot::icon(options.art.as_ref()) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    eframe::NativeOptions {
        viewport,
        centered: true,
        multisampling: g.msaa(),
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: g.vsync(),
            ..Default::default()
        },
        // Linux: an X11 window (XWayland on Wayland) so plug-in editors stay above it.
        #[cfg(target_os = "linux")]
        event_loop_builder: linux_desktop::event_loop_hook(),
        ..Default::default()
    }
}

/// Run the desktop application until the window closes.
///
/// The window opens as the splash (ADR 0024 §12) — 520 × 320, no decorations, centred —
/// and becomes the main window once everything is in (`boot`); `native_options` says how.
pub fn run(options: LaunchOptions) -> anyhow::Result<()> {
    let started = std::time::Instant::now();
    // An explicit `--locale` wins over the stored preference; the title is drawn in it.
    if let Some(l) = options.locale.as_deref().and_then(i18n::Locale::from_code) {
        i18n::set_locale(l);
    }
    // The verse at start (§6c): one small file read now, to know whether the splash is
    // tall enough for a verse, and in which language.
    let verse = verse::Launch::read(
        &app::config_dir(),
        options.locale.as_deref().and_then(i18n::Locale::from_code),
        verse::seed_now(),
    );
    // An AppImage puts itself in the applications menu (ADR 0065).
    #[cfg(target_os = "linux")]
    linux_desktop::integrate_appimage();
    let native = native_options(&options, verse.shown.is_some());
    log::info!(
        "{} (the window: {})",
        options.graphics.summary(),
        if options.graphics.splash() {
            "the splash, then the main window"
        } else {
            "the main window at once"
        }
    );
    // macOS: listen for the projects Finder and the Dock ask to open (ADR 0066).
    cantus_launch::macopen::install();
    let result = eframe::run_native(
        // r35:stage (the result kept: see below)
        "Cantus",
        native,
        Box::new(move |cc| {
            // One already asked for (a double-click that launched Cantus) is the project to
            // open, as a path on the command line would be.
            let mut options = options;
            macos::open::at_launch(&mut options.project);
            let shell = boot::Shell::Booting(boot::Boot::new(cc, options).with_verse(verse));
            // The start-up benchmark's probe (round 20), only when asked for.
            Ok(match std::env::var_os(startup_probe::VAR) {
                Some(path) => Box::new(startup_probe::Probe::new(shell, started, path.into())),
                None => Box::new(shell) as Box<dyn eframe::App>,
            })
        }),
    );
    // r35:stage — a graphics driver with no configuration that has alpha: start again
    // without it (the companion window then has no see-through backdrop).
    if let Err(eframe::Error::NoGlutinConfigs(..)) = &result {
        if stage::companion::alpha_wanted() {
            return stage::companion::restart_without_alpha(); // r35:stage
        } // r35:stage
    } // r35:stage
    result.map_err(|e| anyhow::anyhow!("{e}")) // r35:stage
}
