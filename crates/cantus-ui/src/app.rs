//! The application: owns the command bus, the engine handle, selection and view state.
//! Every mutation goes through [`CantusApp::exec`] (ADR 0004); the engine only ever sees
//! compiled snapshots.

use crate::clips::{self, ClipRef};
use crate::design::{self, space};
use crate::i18n::{self, t, tf};
use crate::keyboard::{KeyEvent, KeyboardPiano};
use crate::keymap::{Action, Keymap};
use crate::layout::{self, Layouts};
use crate::recording::Recorder;
use crate::settings::{self, Settings};
use crate::theme;
use crate::views::workspace::{Pane, Workspace};
use crate::views::workspace_ticker::{self as ticker, Reason};
use crate::views::{
    self, arrangement::ArrangementView, arrangement::ClipDragResult, channel_rack::ChannelRackView,
    mixer::MixerView, piano_roll::PianoRollView,
};
use cantus_core::{
    Clip, ClipId, Color, Command, CommandBus, Dock, EffectId, EffectKind, GroupId, InstrumentSpec,
    MergeKey, Origin, Project, Send, StripId, Ticks, TrackId, MAX_GAIN_DB, MIN_GAIN_DB,
};
use cantus_engine::{CaptureTarget, EngineHandle, MidiInputs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// What the central area shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CentralView {
    PianoRoll,
    /// The channel rack. Beside the piano roll rather than beside the arrangement,
    /// because it is a *second editor for the same clip* and not a second timeline.
    ChannelRack,
    Mixer,
}

impl From<layout::Central> for CentralView {
    fn from(c: layout::Central) -> Self {
        match c {
            layout::Central::PianoRoll => CentralView::PianoRoll,
            layout::Central::ChannelRack => CentralView::ChannelRack,
            layout::Central::Mixer => CentralView::Mixer,
        }
    }
}

impl From<CentralView> for layout::Central {
    fn from(c: CentralView) -> Self {
        match c {
            CentralView::PianoRoll => layout::Central::PianoRoll,
            CentralView::ChannelRack => layout::Central::ChannelRack,
            CentralView::Mixer => layout::Central::Mixer,
        }
    }
}

/// Which view an editing command applies to.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EditFocus {
    Arrangement,
    PianoRoll,
    /// The mixer: the arrows walk the strips, M and S act on the selected one (§10).
    Mixer,
}

#[derive(Debug)]
pub struct Status {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

/// The label of `Command::ReplaceProject` (a DAWproject import, a recovery): undoing or
/// redoing it swaps the whole project, which bumps `CantusApp::epoch`.
const REPLACE_PROJECT: &str = "cmd.replace_project";

pub struct CantusApp {
    pub bus: CommandBus,
    pub engine: EngineHandle,
    pub path: Option<PathBuf>,
    pub selected_track: Option<TrackId>,
    /// The clip the piano roll is editing. Always one of [`Self::selected_clips`] when
    /// that is non-empty: the arrangement can have many clips selected, but only one of
    /// them is the one whose notes are on screen.
    pub selected_clip: Option<ClipId>,
    /// The arrangement's selection: every clip an arrangement-wide operation acts on.
    pub selected_clips: Vec<ClipRef>,
    /// A range of *time*, across every track, `(from, to)` with `from < to`.
    ///
    /// It lives here rather than in the arrangement's view state because it is a
    /// selection, like [`selected_clips`](Self::selected_clips), and because everything
    /// that will hang off it — insert and delete space, ripple, quantize starts,
    /// render-selection, consolidate — is an *application* operation reached from a menu
    /// or a key, not something the view does to itself.
    ///
    /// Not in the project: a selection is not part of the piece, any more than which clip
    /// is highlighted is.
    pub time_selection: Option<(Ticks, Ticks)>,
    /// The mixer strip the mixer and the inspector are showing. Follows the selected
    /// track's strip when a track is selected, and can be chosen on its own for a strip
    /// nothing feeds yet.
    pub selected_strip: Option<StripId>,
    /// The mixer's multi-selection (FL's Ctrl+Shift+click): the strips a ganged fader
    /// move, a *route selected here* or a submix act on. Meaningful only while it holds
    /// `selected_strip`; see [`Self::strip_selection`].
    pub selected_strips: Vec<StripId>,
    /// The arrangement's track selection beyond `selected_track` (ADR 0147): Ctrl+click and
    /// Shift+click on the headers. UI state, as `selected_strips` is.
    pub selected_tracks: Vec<TrackId>,
    pub selected_notes: Vec<cantus_core::NoteId>,
    /// Which half of the window the last edit gesture happened in. Cut, copy, paste,
    /// duplicate, delete and the arrow keys all mean different things depending on it, and
    /// "whatever you touched last" is the rule a musician can predict without being told.
    pub focus: EditFocus,
    pub arrangement: ArrangementView,
    pub piano_roll: PianoRollView,
    pub rack: ChannelRackView,
    pub mixer: MixerView,
    /// The Routing tab's matrix (round 25, `views::routing`).
    pub routing_view: views::routing::RoutingView,
    pub inspector: views::inspector::Inspector,
    /// The mix recorder: takes of the master or of a strip, written to WAV (`takes`).
    pub mix_recorder: crate::takes::MixRecorder,
    /// The Aequalis editor window (`views::eq_editor`).
    pub eq_editor: views::eq_editor::EqEditor,
    /// The Comprimo editor window (`views::comp_editor`).
    pub comp_editor: views::comp_editor::CompEditor,
    /// Every other plug-in's editor, and the frame they share (`views::fx`).
    /// fxb:vinculum — boxed: the effect editors' states (48 KB with the side round's units)
    /// kept `CantusApp` over its 128 KB budget and the boot's assemble over the main
    /// thread's stack (`tests/stack_budget.rs`).
    pub fx: Box<views::fx::FxEditors>,
    /// Moving work between Cantus and other DAWs: MIDI files, stems, DAWproject.
    pub interop: views::interop::Interop,
    /// File → Demo songs: the picker (round 19).
    pub demos: views::demos::Picker,
    /// The sample browser and the content manager (ADR 0030).
    pub samples: crate::samples::Samples,
    /// Updates from GitHub Releases (ADR 0032): the check, the notice, the window.
    pub update: views::update::UpdateUi,
    /// Plug-ins made to the market's standards, hosted (ADR 0019): what the scans found,
    /// and the open project's instances.
    pub plugins: cantus_host::PluginHost,
    /// Hosted plug-ins that stopped working, waiting for an answer on their card (round
    /// 29, ADR 0063, `views::plugin_notice`).
    pub plugin_crashes: views::plugin_notice::Crashes,
    /// The native instruments' editors (ADR 0023).
    pub inst: views::inst::InstEditors,
    /// Pulsus II's editor (round 17).
    pub pulsus: views::pulsus_editor::State,
    /// r42:editor-windows (ADR 0161): the editors parked beside each family's slot, and
    /// what the engine reports on.
    pub editors: crate::editor_windows::Editors,
    /// What swapping a device keeps beyond what it always keeps (round 20, `crate::swap`).
    pub swap_keep: crate::swap::Keep,
    /// Where the recorder's samples are drained into each frame; reused, never shrunk.
    capture_scratch: Vec<f32>,
    pub central: CentralView,
    /// The window's areas as tabs that dock, split, stack and float (ADR 0024 §5). During
    /// a window of its own's pass, that window's dock (ADR 0148, `crate::windows`).
    pub workspace: Workspace,
    /// Several screens (ADR 0148): every window of its own, and the screens.
    pub windows: crate::windows::Windows,
    pub recorder: Recorder,
    /// Every audio source's waveform peaks, computed off this thread (ADR 0025).
    pub peaks: crate::waveform::PeakStore,
    /// Audio recording: the pass in progress and what draws it (`record_session`).
    pub rec: crate::record_session::RecSession,
    /// The device picker, when open, and what it was opened for (`crate::picker`).
    pub picker: Option<crate::picker::PickPurpose>,
    /// The device picker's view: the catalogue, the search, favourites, thumbnails.
    pub picker_view: views::picker::PickerView,
    /// r42:tuning-face — the picker's pictures made ahead while the window is quiet.
    pub picker_warm: views::picker_warm::Warm,
    /// The preset browser (round 37, ADR 0101). // r37:library
    pub presets: crate::preset_browser::Browser, // r37:library
    /// The *Link to…* picker (round 26, ADR 0037).
    pub link_picker: views::link_picker::LinkPicker,
    /// The clip browser's filter and drag (round 26, ADR 0037).
    pub clip_browser: views::clip_browser::ClipBrowser,
    /// The Grooves panel (round 46, ADR 0178). // r46:grooves
    pub grooves: views::grooves::GrooveBrowser, // r46:grooves
    /// Who holds the engine's one audition voice (review r46 A3). // r46:grooves
    pub audition_voice: crate::audition_voice::Voice, // r46:grooves
    /// r47:recorder — the recorders' takes being written and kept (ADR 0182).
    pub strip_rec: crate::strip_rec::Service, // r47:recorder
    /// The audio chip, its popover, the first-run setup, plug-and-play (round 20).
    pub audio_setup: crate::audio_setup::AudioSetup,
    pub midi_port_names: Vec<String>,
    pub(crate) midi_inputs: Option<MidiInputs>,
    /// Link, MIDI clock and time code (round 33, ADR 0078–0079). r33:sync
    pub(crate) sync: crate::views::transport::sync_service::SyncService, // r33:sync
    /// Mackie Control and HUI surfaces (ADR 0095). r36:external
    pub surfaces: crate::surface::SurfaceService, // r36:external
    /// External units: the ping's state (ADR 0094). r36:external
    pub external: crate::external_service::ExternalService, // r36:external
    live_track_sent: Option<Option<TrackId>>,
    /// The look as the user set it: light and dark, a base theme for each, and every
    /// change on top (`kit::appearance`). Kept in `appearance.json`; an older `theme.json`
    /// is migrated into it.
    pub appearance: crate::kit::appearance::Appearance,
    /// Where [`Self::store_appearance`] writes. Public so tests can redirect it.
    pub appearance_path: PathBuf,
    appearance_watch: views::appearance_file::Watch,
    /// The appearance page's own state: search, undo, the element picked.
    pub appearance_page: views::appearance::Page,
    /// The window's and the taskbar's icon, in the colour the appearance names (ADR 0046).
    pub window_icon: crate::window_icon::WindowIcon,
    /// Whether the taskbar is light: what the automatic icon colour follows.
    pub taskbar: crate::window_icon::Taskbar,
    /// User preferences, from `settings.json` (`crate::settings`).
    pub settings: Settings,
    /// Where [`Self::store_settings`] writes. Public so tests can redirect it.
    pub settings_path: PathBuf,
    /// A scratch application, made to draw a picture (the picker's editor thumbnails,
    /// `views::picker_snap`): it never writes the user's files. Its settings are the
    /// defaults. Beta.20's integration found that its Chorda window's one-time notice
    /// stored them over the user's `settings.json` from the warm-up worker.
    pub scratch: bool,
    pub show_settings: bool,
    /// The running plug-in scan was started by Cantus itself at start: its end says
    /// something only if it found new plug-ins (round 30).
    pub scan_quiet: bool,
    /// The settings window's own state (a pending audio choice, an open list).
    pub settings_page: views::workspace_settings::Page,
    /// True while the appearance page (the colour editor) is open.
    pub show_theme_editor: bool,
    /// Set while the audio device is being reopened, to report the outcome once.
    audio_error: Option<String>,
    /// Every shortcut, from `keymap.toml` (`crate::keymap`).
    pub keymap: Keymap,
    /// Where [`Self::store_keymap`] writes. Public so tests can redirect it.
    pub keymap_path: PathBuf,
    /// Open while the shortcuts dialog is showing; holds the action being rebound.
    pub rebinding: Option<Action>,
    pub show_keymap: bool,
    /// Named window layouts, and the one in use (`crate::layout`).
    pub layouts: Layouts,
    /// Where [`Self::store_layouts`] writes. Public so tests can redirect it away from the
    /// user's real configuration directory.
    pub layouts_path: PathBuf,
    /// Open when the user is naming a layout; holds the text being typed.
    pub naming_layout: Option<String>,
    /// Areas to bring to the front once the dock is drawn (`show_pane`): a view drawn
    /// inside a tab cannot change the dock it is drawn in.
    pub(crate) panes_wanted: Vec<crate::views::workspace::Pane>,
    /// An area to bring forward and focus once the dock is back (unfolded, its tab the
    /// one shown): the inspector's *Show in the arrangement* (round 39, lo-mixer).
    pub(crate) pane_focus_wanted: Option<crate::views::workspace::Pane>,
    /// The egui pass whose keys were dispatched (`dispatch_keys` runs once a pass).
    keys_pass: Option<u64>,
    /// The keys' focus was moved by the keyboard (Ctrl+F6) and the mouse has not been
    /// pressed since (R2-B1): the time edits' keys act wherever the pointer rests.
    pub(crate) focus_by_keys: bool,
    pub(crate) theme_ctx: Option<egui::Context>,
    pub piano_roll_notes_drawn: usize,
    pub keyboard: KeyboardPiano,
    /// Typing keyboard plays the selected track (Ctrl+T toggles; off frees more keys).
    pub keyboard_piano: bool,
    /// Cut, copy and paste: what was copied, and a paste waiting on the system clipboard
    /// (ADR 0036, `crate::clipboard`).
    pub clipboard: crate::clipboard::ClipboardState,
    /// Which arrangement selection — clips or the time range — was touched last; an
    /// arrangement copy takes that one.
    pub last_selection: crate::clipboard::SelKind,
    pub status: Status,
    pub show_stats: bool,
    /// The top bar's own state: tap tempo, pattern mode's place, the RAM reading, the
    /// customise panel (round 28, `views::transport`).
    pub topbar: views::transport::TopBar,
    pub show_about: bool,
    /// The verse at start, while it shows (BACKLOG §6c; `views::verse`).
    pub verse: Option<views::verse::Card>,
    pub show_shortcuts: bool,
    pub request_quit: bool,
    synced_revision: u64,
    /// The effects of the last snapshot sent (`sync_engine` checks the engine has them).
    sent_effects: Vec<cantus_core::EffectId>,
    pub(crate) last_autosave: Instant,
    pub(crate) autosaved_revision: u64,
    /// Where unsaved projects autosave (and saved ones whose folder cannot be written).
    /// Public so tests and the soak harness can redirect it.
    pub autosave_dir: PathBuf,
    /// Autosave this often instead of the settings' interval (tests, the soak harness).
    pub autosave_every: Option<Duration>,
    /// An autosave problem was reported; it is not repeated every interval.
    pub(crate) autosave_warned: bool,
    /// The autosave being written on its thread (`autosave`).
    pub(crate) autosave_job: Option<crate::autosave::Job>,
    /// An autosave waiting for its hosted plug-ins' states since when, for which project
    /// (round 29, review isolation-5; isolation-6 #6, #34).
    pub(crate) autosave_gathering: Option<(Instant, u64)>,
    /// The most an autosave waits for its plug-ins' states (tests shorten it).
    pub autosave_gather_limit: Duration,
    /// *Save* written on its thread (`save_job`, round 24): the save in flight, one queued
    /// behind it, and what the *Save changes?* question waits to do.
    pub saving: crate::save_job::Saving,
    /// Bumped whenever the project is replaced (open, new, a demo, a recovery), so a
    /// result about the one before is recognised.
    pub(crate) epoch: u64,
    /// This session's journal (`recovery`): what a crash leaves for the next start.
    pub session: Option<crate::recovery::Session>,
    /// What a session that is gone left, offered at start (`views::recovery`).
    pub recovery: Option<crate::recovery_restore::Offer>,
    /// *Save changes?* asked before New or Open replace unsaved work (`views::unsaved`).
    pub unsaved_prompt: Option<views::unsaved::Then>,
    /// The export dialog and a running export (ADR 0033).
    pub export: views::export::ExportUi,
    /// Options ▸ Tuning… and MTS-ESP's link (round 42, ADR 0155-0156). // r42:tuning-face
    pub tuning: views::tuning::TuningUi,
    auditions: Vec<(TrackId, u8, Instant)>,
    frame_times: Vec<f32>,
    /// Automation (ADR 0027): the last tweaked parameter, the lanes as the knobs read
    /// them, the large editor's state.
    pub automation: crate::automation::AutoUi,
    /// Modulators in the interface (ADR 0057): mapping, the open lists, folded panels.
    pub modulators: views::modulator::ModUi,
    /// Note effects, the key's view and grooves in the interface (round 31, ADR 0069).
    pub notefx: crate::notefx_ui::NoteFxUi,
    /// r50:notes — the lists of the tracks to take notes from (ADR 0191).
    pub notes_from: crate::notes_from::NotesFromUi,
    /// A comp being flattened and merged (ADR 0058, review 1).
    pub merge_job: Option<crate::record_session::MergeJob>,
    /// The pitch editor's state (round 28, ADR 0054).
    pub pitch: crate::pitch::PitchUi,
    /// Freezing and bouncing in place (round 29, ADR 0064): the renders, their queue.
    pub freeze: crate::freeze::FreezeState,
    /// Warping (round 29, ADR 0061): imports waiting for their analysis, the selected
    /// marker, the quantise dialog, the warp editor, a bounce on its way.
    pub warp: crate::warp::WarpUi,
    /// MIDI learn and controller mapping (round 29, ADR 0062): the tap, the global map,
    /// the learn mode.
    pub controllers: crate::controllers::ControllerUi,
    /// The command palette, the undo history, the start page and the templates (round 31,
    /// ADR 0072).
    pub workflow: crate::workflow::WorkflowUi,
    pub dance_import: crate::dance_import::DanceImport, // r35:import
    /// The score (round 32, ADR 0075): the staff under the piano roll, the Score pane.
    pub score: crate::score::ScoreUi,
    /// r45:roll-views (ADR 0172): the tab lane and the drum grid's own state.
    pub roll_views: crate::views::tab_view::RollViews, // r45:roll-views
    pub session_view: crate::views::session::SessionView, // r33:launcher
    /// The session's conductor (ADR 0076 §7). // r33:session
    pub perform: crate::session_play::Conductor, // r33:session
    /// The MCP server and its pump (round 34, ADR 0081). // r34:mcp
    pub ai: crate::ai_mcp::AiState, // r34:mcp
    /// The one model store and helper client (round 34, ADR 0085). // r34:stems
    pub ml: crate::ml_service::MlService, // r34:stems
    pub listen: crate::ai_tools::listen::Service, // r34:listen — listening and the mastering assistant (ADRs 0083–0084)
    /// *Separate stems…*: its panel and the separations under way. // r34:stems
    pub stems: crate::stems_ui::StemsUi, // r34:stems
    pub video: crate::video_export::VideoUi,      // r35:video — Export video… (ADR 0088)
    /// Convert to MIDI: the dialog and the running conversion (ADR 0086). // r34:transcribe
    pub transcribe: crate::transcribe_ui::run::State, // r34:transcribe
    pub stage: crate::stage::StageState,          // r35:stage — the dancers on screen (ADR 0091)
    pub dance_live: crate::dance_live::DanceLive, // r35:dancer — the dancers' feeds and poses
    pub editor: crate::editor::EditorState,       // r36:editor — the audio editor (ADR 0096)
    /// The screen-following scale's state (ADR 0111 §7; issue #1, ADR 0146): one decision
    /// per screen, never measured with a zoom it just set; a scale pinned by `--scale`.
    pub screen_follow: crate::screen_scale::Follow,
    /// The window's watchdog (issue #1, ADR 0146): a loop of the window's state no input
    /// asked for is logged and broken.
    pub window_watch: crate::window_watch::Watch,
}

impl CantusApp {
    /// The machine-learning service (ADR 0085). // r34:stems
    pub fn ml(&self) -> &crate::ml_service::MlService {
        &self.ml
    }

    /// The machine-learning service, to start jobs and installs. // r34:stems
    pub fn ml_mut(&mut self) -> &mut crate::ml_service::MlService {
        &mut self.ml
    }

    /// `locale_from_flag` is whatever `--locale` asked for. It is passed in rather than
    /// read here because an explicit flag must win over the stored preference, and only
    /// the caller knows whether one was given.
    ///
    /// This opens everything on the calling thread; the desktop app goes through the
    /// splash instead (`crate::boot`), which reads the files and scans MIDI on a thread.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        project: Option<Project>,
        stress: bool,
        locale_from_flag: Option<i18n::Locale>,
    ) -> Self {
        let files = Files::read(&config_dir(), locale_from_flag);
        // The real window shows names in any script: the system's fonts after ours, read
        // when first needed (round 26). Tests and shots never arm it.
        crate::font_fallback::install_for_window(&cc.egui_ctx);
        design::install_style(&cc.egui_ctx);
        let waits = asio_unplugged(&files.settings);
        let engine = match &waits {
            Some(_) => EngineHandle::dummy(),
            None => start_engine(&files.settings),
        };
        let midi = engine
            .is_live()
            .then(|| MidiInputs::open_all(engine.midi_sender()));
        let owner = {
            use raw_window_handle::HasWindowHandle;
            cc.window_handle().ok().map(|h| h.as_raw())
        };
        let db = cantus_host::PluginDb::load(&data_dir().join("plugins.json"));
        let mut app = Self::assemble(
            &cc.egui_ctx,
            files,
            project,
            engine,
            midi,
            Some(db),
            owner,
            stress,
        );
        if let Some(key) = &waits {
            crate::audio_setup::plug::lose(&mut app, key);
        }
        app.start_session(&data_dir());
        app
    }

    /// With or without a device, instruments load beside the window and Exemplar streams
    /// (ADR 0050, review 18), within the limit Settings chose: what the real window does
    /// at start (tests choose).
    pub fn load_beside_the_window(&mut self) {
        Self::load_beside(&mut self.engine, &self.settings);
    }

    fn load_beside(engine: &mut EngineHandle, settings: &Settings) {
        engine.samples.set_background(true);
        engine.samples.set_streaming(true);
        settings.apply_sample_cache_limit();
    }

    /// What the real window starts beside itself, before its first snapshot (second
    /// review #4, #11, #12): the sample cache in the data folder with the limit Settings
    /// chose and its start sweep, instruments loading and streaming beside the window
    /// with or without a device, Exemplar's built-in sounds computed on a thread. Only
    /// [`Self::assemble`] calls it — the boot's path and `new`'s.
    fn start_window_services(engine: &mut EngineHandle, settings: &Settings) {
        Self::load_beside(engine, settings);
        // Exemplar's streamed samples are decoded once into this cache (ADR 0050); setting
        // it starts the sweep.
        cantus_engine::inst::stream::hub().set_cache_dir(data_dir().join("cache").join("samples"));
    }

    /// The sample cache's limit, its disk and what it holds — read at most every two
    /// seconds (Settings shows it).
    pub fn sample_cache_room(&mut self) -> cantus_engine::inst::stream::CacheRoom {
        let fresh = self
            .inst
            .sampler
            .cache_size
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(2));
        if let Some((_, room)) = fresh {
            return room;
        }
        let room = cantus_engine::inst::stream::hub().cache_room();
        self.inst.sampler.cache_size = Some((std::time::Instant::now(), room));
        room
    }

    /// Tidy the sample cache beside the window: entries whose source is gone (a pack
    /// removed) or changed, then the least recently used above the limit.
    pub fn sweep_sample_cache(&mut self) {
        let _ = std::thread::Builder::new()
            .name("cantus-cache-sweep".into())
            .spawn(|| {
                let _ = cantus_engine::inst::stream::hub().sweep();
            });
        self.inst.sampler.cache_size = None;
    }

    /// A pack's folder was deleted: its decoded samples leave the cache now, beside the
    /// window (a source whose drive is only away stays — second review #7).
    pub fn sweep_sample_cache_removed(&mut self, dir: PathBuf) {
        let _ = std::thread::Builder::new()
            .name("cantus-cache-sweep".into())
            .spawn(move || {
                let _ = cantus_engine::inst::stream::hub().sweep_removed(dir);
            });
        self.inst.sampler.cache_size = None;
    }

    /// *Clear cache*: every decoded file nothing plays now goes (beside the window); they
    /// are decoded again when needed.
    pub fn clear_sample_cache(&mut self) {
        let _ = std::thread::Builder::new()
            .name("cantus-cache-clear".into())
            .spawn(|| {
                let _ = cantus_engine::inst::stream::hub().clear_cache();
            });
        self.inst.sampler.cache_size = None;
        self.set_status(t("smp.cache.cleared"));
    }

    /// [`Self::assemble_boxed`], by value (the tests' way; the boot never moves it).
    #[allow(clippy::too_many_arguments)]
    pub fn assemble(
        ctx: &egui::Context,
        files: Files,
        project: Option<Project>,
        engine: EngineHandle,
        midi: Option<MidiInputs>,
        plugin_db: Option<cantus_host::PluginDb>,
        owner_window: Option<raw_window_handle::RawWindowHandle>,
        stress: bool,
    ) -> Self {
        *Self::assemble_boxed(
            ctx,
            files,
            project,
            engine,
            midi,
            plugin_db,
            owner_window,
            stress,
        )
    }

    /// Put the application together from what the boot gathered: the files read, the
    /// engine opened, the MIDI ports scanned, the plug-in database loaded. Boxed from the
    /// start (round 51): over 100 KB by value in every frame on the way, with the first
    /// compile running under them, had outgrown the start-up's share of a 1 MB main thread
    /// (`tests/stack_budget.rs`).
    #[allow(clippy::too_many_arguments)]
    pub fn assemble_boxed(
        ctx: &egui::Context,
        files: Files,
        project: Option<Project>,
        engine: EngineHandle,
        midi: Option<MidiInputs>,
        plugin_db: Option<cantus_host::PluginDb>,
        owner_window: Option<raw_window_handle::RawWindowHandle>,
        stress: bool,
    ) -> Box<Self> {
        let Files {
            settings,
            settings_path,
            appearance,
            appearance_path,
            layouts,
            layouts_path,
            keymap,
            keymap_path,
            controllers,
            controllers_path,
            controllers_load,
            project_path,
        } = files;
        views::workspace_style::install(ctx);
        ctx.set_zoom_factor(settings.ui_scale());
        // r40:tymp-engine — Tympanum's recorded kits are read from their packs (ADR 0124),
        // before the first snapshot asks for one.
        crate::tympanum_load::install(data_dir().join("Content"));
        // r40:fix-f — what a failed *Install from a file…* left (finding 5) goes at start.
        cantus_content::user_pack::clean_orphans(&data_dir().join("Content"));
        crate::kit::logo::set_disk_cache(Some(data_dir().join("cache")));
        let peak_cache = data_dir().join("cache").join("peaks");
        let mut engine = engine;
        Self::start_window_services(&mut engine, &settings);
        // Chorda's strings are not designed at start (round 38, ADR 0059 amended): they
        // took 7 s of CPU over ten threads in the seconds after the window, for a piano
        // most sessions never load. A project with Chorda asks for its tunings with its
        // first snapshot; the instrument picker asks for the reference keyboard when it
        // opens (`views::picker::open`), so the piano is ready by the time it is chosen.
        // This computer's choice of where third-party plug-ins run goes in before the
        // first sync: a start-up project's plug-ins load there at once, never within Cantus
        // first (review #14).
        // The plug-in database too, before the first sync: a start-up project's plug-ins
        // are found at once. The boot read it; without it (tests of this path), the data
        // folder's.
        // A project given to open (the command line, a file from the system, the boot's
        // read): the start page does not open over it (ADR 0072).
        let opening_a_file = project_path.is_some();
        let db_from_disk = plugin_db.is_some();
        let db_file = data_dir().join("plugins.json");
        let db = plugin_db.unwrap_or_else(|| cantus_host::PluginDb::load(&db_file));
        let mut app = Self::from_parts_db(
            project,
            engine,
            stress,
            Some(settings.plugin_isolation),
            project_path,
            Some((db, db_file)),
        );
        app.peaks.set_disk_cache(Some(peak_cache));
        // r51:conductor — what the song kept of its Score pane.
        crate::score_scope::read_back(&mut app);
        // Issue #1 (ADR 0146): the desktop's window watched, traced when asked.
        app.window_watch = crate::window_watch::Watch::for_window();
        // The pitch editor's analyses, beside the peaks (round 28, ADR 0054).
        app.engine
            .samples
            .pitch()
            .set_disk_cache(Some(data_dir().join("cache").join("pitch")));
        // Warping's analyses (transients, tempo, grid) beside them (round 29, ADR 0061).
        app.engine
            .samples
            .warp()
            .set_disk_cache(Some(data_dir().join("cache").join("warp")));
        // r46:clip-make — made clips' renders, kept by content (ADR 0180).
        app.engine
            .samples
            .make_service()
            .set_disk_cache(Some(data_dir().join("cache").join("make")));
        // And Tympanum's baked pieces beside those (round 43, ADR 0169 amended, BACKLOG
        // §4c.3): a bake is deterministic, so the same drum is the same file for every song
        // — a kick read back in milliseconds instead of baked again in seconds.
        cantus_engine::inst::tympanum_bake::set_cache_dir(Some(
            data_dir().join("cache").join("tympanum"),
        ));
        app.mixer.load_prefs(&layouts_path);
        app.settings = settings;
        app.settings_path = settings_path;
        // Units wear their own faces, or the plain look (round 32, ADR 0074).
        app.apply_unit_faces();
        // How the instruments' pictures are drawn (round 40, ADR 0126). r40:scene
        crate::scene::backend::set_default(app.settings.instrument_pictures);
        // The photographic renderer the setting's *Photographic* draws with. r40:scene-px
        views::inst::chorda::scene::hybrid::register();
        // The owner's look answers the workspace keeps a copy of (round 40). r40:look
        views::owner_look::apply(&mut app);
        // fx:colourways — and each unit kind its colourway (ADR 0127 §Colourways).
        app.apply_unit_colourways();
        app.apply_unit_views(); // fx:vetus
        views::piano_roll::tech::load_prefs(&mut app); // fix-ui (review B-L5)
        app.apply_starting_choices(); // fx3:start
        crate::strip_rec::apply_cap(&mut app); // r47:recorder — the recorders' memory cap

        // The user's automatic crossfades (round 31, ADR 0070) on the bus.
        app.apply_editing_settings();
        // Where third-party plug-ins run unless the project says (round 29, ADR 0063).
        views::plugin_notice::apply_default(&mut app);
        // Frozen renders' folders and low-latency monitoring (round 29, ADR 0064).
        crate::freeze::wire(&mut app);
        // r42:tuning-face — MTS-ESP from its standard place, loaded here on the main thread
        // (ADR 0156): the engine follows a master through it; Cantus publishes when it is one.
        views::tuning::load_mts(&mut app);
        app.appearance = appearance;
        app.appearance_path = appearance_path.clone();
        app.appearance_watch = views::appearance_file::Watch::new(appearance_path);
        app.theme_ctx = Some(ctx.clone());
        app.apply_appearance();
        app.layouts = layouts;
        app.layouts_path = layouts_path;
        // The device picker: the user's favourites and recents, and its pictures' cache.
        app.picker_view
            .load_prefs(crate::picker_prefs::default_path());
        app.picker_view
            .thumbs
            .enable(Some(data_dir().join("cache").join("thumbs")));
        // The layout in use: the main window's dock and its windows of their own (ADR 0148;
        // placed when the screens are read, at the first pass).
        let layout = app.layouts.current.clone();
        app.apply_layout_value(&layout);
        app.keymap = keymap;
        app.keymap_path = keymap_path;
        // r39:ux-b — Settings opens on the page chosen last (ADR 0110).
        if let Some(p) = app
            .settings
            .settings_page
            .as_deref()
            .and_then(views::workspace_settings::SettingsPage::from_key)
        {
            app.settings_page.page = p;
        }
        // New or changed plug-ins, looked for in the background as Cantus starts (round 30).
        if views::plugins::scans_at_start(app.settings.plugin_scan_at_start, db_from_disk, stress) {
            views::plugins::scan_at_start(&mut app);
        }
        // Plug-in windows are owned by the main window, so they stay above it.
        app.plugins.owner_window = owner_window;
        // MIDI learn (round 29, ADR 0062): the ports' tap (the boot opened them with one
        // that wakes this window; without ports, one is made here), the global map.
        app.controllers.tap = match &midi {
            Some(inputs) => inputs.tap().clone(),
            None => crate::controllers::waking_tap(ctx),
        };
        app.controllers.global = controllers;
        // A global map that lost something: said, naming where it is kept; one that could
        // not even be kept beside is never saved over (review 3, #30).
        match controllers_load {
            crate::controllers::GlobalLoad::Whole => {
                app.controllers.global_path = Some(controllers_path);
            }
            crate::controllers::GlobalLoad::Kept(kept) => {
                app.controllers.global_path = Some(controllers_path);
                let file = kept.display().to_string();
                app.set_error(tf("ctl.status.global_damaged", &[("file", &file)]));
            }
            crate::controllers::GlobalLoad::Unsafe => {
                let file = controllers_path.display().to_string();
                app.set_error(tf("ctl.status.global_unsaved", &[("file", &file)]));
                app.controllers.global_unsaved = Some(controllers_path);
            }
        }
        if let Some(inputs) = midi {
            app.midi_port_names = inputs.names.clone();
            app.midi_inputs = Some(inputs);
        }
        crate::views::transport::sync_service::wire(&mut app); // r33:sync
        crate::mpe::input::publish(&mut app); // r33:mpe — the MPE ports and zones (ADR 0080)
        crate::audio_setup::arm_first_run(&mut app);
        // The templates' folder, the recent projects and the palette's uses (round 31); the
        // start page at start, unless a project was given or the switch is off.
        crate::workflow::wire(&mut app);
        crate::workflow::open_at_start(&mut app, opening_a_file);
        crate::ai_mcp::wire(&mut app, ctx); // r34:mcp — the MCP server and its pump
        crate::ml_service::wire(&mut app, ctx); // r34:stems — the model store and helper client
        app
    }

    /// Build the application around an existing engine handle (headless tests use
    /// `EngineHandle::dummy()`).
    pub fn from_parts(project: Option<Project>, engine: EngineHandle, stress: bool) -> Self {
        Self::from_parts_with(project, engine, stress, None)
    }

    /// [`Self::from_parts`], with where hosted plug-ins run unless their project says
    /// (`None`: within Cantus), set before the project's plug-ins are first loaded.
    pub fn from_parts_with(
        project: Option<Project>,
        engine: EngineHandle,
        stress: bool,
        isolation: Option<cantus_core::PluginIsolation>,
    ) -> Self {
        Self::from_parts_at(project, engine, stress, isolation, None)
    }

    /// [`Self::from_parts_with`] for a project read from `path`: the path, and the frozen
    /// renders' folders, set before the first compile (round 29, review 2: a frozen project
    /// opened at start loaded every plug-in its renders replace, for one frame).
    pub fn from_parts_at(
        project: Option<Project>,
        engine: EngineHandle,
        stress: bool,
        isolation: Option<cantus_core::PluginIsolation>,
        path: Option<PathBuf>,
    ) -> Self {
        *Self::from_parts_db(project, engine, stress, isolation, path, None)
    }

    /// [`Self::from_parts_at`] with a plug-in database and where it is kept (the boot's,
    /// through `assemble`); `None` knows no plug-in.
    fn from_parts_db(
        project: Option<Project>,
        engine: EngineHandle,
        stress: bool,
        isolation: Option<cantus_core::PluginIsolation>,
        path: Option<PathBuf>,
        db: Option<(cantus_host::PluginDb, PathBuf)>,
    ) -> Box<Self> {
        let audio_error = if engine.is_live() {
            None
        } else {
            Some(crate::i18n::t("devices.no_device"))
        };
        // The boot hands its database over; the rest are tests, shots and the picker's thumbnails.
        let booted = db.is_some();
        // No plug-in database of the user's here: the boot reads it and `assemble` puts it
        // in place (with where it is kept). An app built from parts — the tests, the shots —
        // knows only the plug-ins it is given, whatever this computer has installed (round
        // 31: real plug-ins in the system folders turned 15 tests' "one scanned" into 5).
        let mut plugins = cantus_host::PluginHost::new(None, engine.sample_rate);
        if let Some((db, file)) = db {
            plugins.db = db;
            plugins.db_path = Some(file);
        }
        if let Some(mode) = isolation {
            plugins.default_isolation = mode;
        }
        let project = project.unwrap_or_else(|| {
            if stress {
                stress_project()
            } else {
                welcome_project()
            }
        });
        let mut app = Self::at_start(project, engine, plugins, stress);
        app.select_first();
        app.sync_live_track();
        if let Some(e) = audio_error {
            let text = tf("status.audio_failed", &[("error", &e)]);
            if booted {
                app.set_error(text);
            } else {
                // Said on the status line only: one line in the log for each thumbnail of the
                // picker read as a dead device, 58 of them at a first start (beta.26).
                app.status = Status {
                    text,
                    error: true,
                    at: Instant::now(),
                };
            }
        }
        app.path = path;
        app.engine.frozen.set_app_dir(crate::freeze::app_dir());
        // Automatic crossfades as the settings say (ADR 0070).
        app.apply_editing_settings();
        app.sync_engine();
        app
    }

    /// The application with everything at its start, boxed. In a frame of its own, gone
    /// before anything works on it: this one holds the whole value while it is written.
    #[inline(never)]
    fn at_start(
        project: Project,
        engine: EngineHandle,
        plugins: cantus_host::PluginHost,
        stress: bool,
    ) -> Box<Self> {
        let autosave_dir = data_dir().join("autosave");
        Box::new(CantusApp {
            bus: CommandBus::new(project),
            engine,
            path: None,
            selected_track: None,
            selected_clip: None,
            selected_clips: Vec::new(),
            time_selection: None,
            selected_strip: None,
            selected_strips: Vec::new(),
            selected_tracks: Vec::new(),
            selected_notes: Vec::new(),
            focus: EditFocus::PianoRoll,
            arrangement: ArrangementView::default(),
            piano_roll: PianoRollView::default(),
            rack: ChannelRackView::default(),
            mixer: MixerView::default(),
            routing_view: Default::default(),
            inspector: Default::default(),
            mix_recorder: crate::takes::MixRecorder::default(),
            eq_editor: views::eq_editor::EqEditor::default(),
            comp_editor: views::comp_editor::CompEditor::default(),
            fx: Box::default(),
            interop: Default::default(),
            demos: Default::default(),
            samples: Default::default(),
            update: Default::default(),
            plugins,
            plugin_crashes: Default::default(),
            inst: views::inst::InstEditors::default(),
            pulsus: views::pulsus_editor::State::default(),
            editors: Default::default(),
            swap_keep: Default::default(),
            capture_scratch: Vec::new(),
            central: CentralView::Mixer,
            workspace: Workspace::default(),
            recorder: Recorder::new(),
            peaks: Default::default(),
            rec: Default::default(),
            picker: None,
            picker_view: Default::default(),
            presets: Default::default(), // r37:library
            link_picker: Default::default(),
            clip_browser: Default::default(),
            grooves: Default::default(),        // r46:grooves
            audition_voice: Default::default(), // r46:grooves
            strip_rec: Default::default(),      // r47:recorder
            audio_setup: Default::default(),
            midi_port_names: Vec::new(),
            midi_inputs: None,
            sync: Default::default(), // r33:sync
            // r36:external
            surfaces: Default::default(),
            external: Default::default(),
            live_track_sent: None,
            appearance: Default::default(),
            appearance_path: views::appearance_file::path(&config_dir()),
            appearance_watch: Default::default(),
            appearance_page: Default::default(),
            window_icon: Default::default(),
            taskbar: Default::default(),
            theme_ctx: None,
            settings: Settings::default(),
            settings_path: settings::settings_path(&config_dir()),
            scratch: false,
            show_settings: false,
            scan_quiet: false,
            settings_page: Default::default(),
            show_theme_editor: false,
            audio_error: None,
            keymap: Keymap::default(),
            keymap_path: crate::keymap::keymap_path(&config_dir()),
            rebinding: None,
            show_keymap: false,
            layouts: Layouts::default(),
            layouts_path: layout::layouts_path(&config_dir()),
            naming_layout: None,
            panes_wanted: Vec::new(),
            pane_focus_wanted: None,
            keys_pass: None,
            focus_by_keys: false,
            piano_roll_notes_drawn: 0,
            keyboard: KeyboardPiano::default(),
            keyboard_piano: false,
            clipboard: Default::default(),
            last_selection: Default::default(),
            status: Status {
                text: t("status.ready"),
                error: false,
                at: Instant::now(),
            },
            show_stats: stress,
            topbar: Default::default(),
            show_about: false,
            verse: None,
            show_shortcuts: false,
            request_quit: false,
            synced_revision: u64::MAX,
            sent_effects: Vec::new(),
            last_autosave: Instant::now(),
            autosaved_revision: 0,
            autosave_dir,
            autosave_every: None,
            autosave_warned: false,
            autosave_job: None,
            autosave_gathering: None,
            autosave_gather_limit: crate::autosave::AUTOSAVE_GATHER,
            saving: Default::default(),
            epoch: 0,
            session: None,
            recovery: None,
            unsaved_prompt: None,
            export: Default::default(),
            tuning: Default::default(),      // r42:tuning-face
            picker_warm: Default::default(), // r42:tuning-face
            auditions: Vec::new(),
            frame_times: Vec::with_capacity(120),
            automation: Default::default(),
            modulators: Default::default(),
            notefx: Default::default(),
            notes_from: Default::default(), // r50:notes
            merge_job: None,
            pitch: Default::default(),
            freeze: Default::default(),
            warp: Default::default(),
            controllers: Default::default(),
            workflow: Default::default(),
            dance_import: Default::default(), // r35:import
            score: Default::default(),
            roll_views: Default::default(),   // r45:roll-views
            session_view: Default::default(), // r33:launcher
            perform: Default::default(),      // r33:session
            ai: Default::default(),           // r34:mcp
            ml: Default::default(),           // r34:stems
            listen: Default::default(),       // r34:listen
            stems: Default::default(),        // r34:stems
            video: Default::default(),        // r35:video
            transcribe: Default::default(),   // r34:transcribe
            screen_follow: Default::default(),
            window_watch: Default::default(),
            windows: Default::default(),
            stage: Default::default(),      // r35:stage
            dance_live: Default::default(), // r35:dancer
            editor: Default::default(),     // r36:editor
        })
    }

    // ---- project access -------------------------------------------------------------

    pub fn project(&self) -> &Project {
        self.bus.project()
    }

    /// Execute a command from the user. Returns `true` on success.
    pub fn exec(&mut self, cmd: Command) -> bool {
        if self.tempo_held(&cmd) {
            return false;
        }
        self.note_tweak(&cmd);
        let arm = crate::record_mode::arm_of(&cmd); // r36:record
        let notice = crate::record_mode::notice_key(&cmd); // r36:record
        let tempo_edit = crate::views::transport::sync_service::is_tempo_edit(&cmd); // r33:sync
                                                                                     // Another project in its place (an import, a recovery): what was about the last
                                                                                     // one is not about this one (review 2: the tempo lane's state).
        let replaces = matches!(cmd, Command::ReplaceProject { .. });
        // A write pass open now is this project's (integrated review #1): it ends here,
        // into this project's history, never into the one coming.
        if replaces {
            self.end_write_pass_here();
            self.before_other_project(); // r41:ids
        }
        match self.bus.execute(cmd, Origin::User) {
            Ok(()) => {
                if replaces {
                    self.other_project(); // r41:ids
                }
                crate::views::transport::sync_service::tempo_edited(self, tempo_edit); // r33:sync
                self.prune_editors(); // r42:editor-windows — a deleted track's editor goes
                true
            }
            // A frozen sound refused it (ADR 0064): which, and how to give it back.
            Err(cantus_core::CommandError::Frozen(target)) => {
                crate::freeze::refused(self, target);
                false
            }
            Err(cantus_core::CommandError::RecordingMode) => {
                // Arming a baked track: the offer to bring its strip live. // r36:record
                if !arm.is_some_and(|t| self.record_mode_arm_refused(t, false)) {
                    self.record_mode_notice_for(notice); // r36:record
                }
                false // r36:record
            }
            Err(e) => {
                self.set_error(e.to_string());
                false
            }
        }
    }

    pub fn exec_merging(&mut self, cmd: Command, key: MergeKey) -> bool {
        if self.tempo_held(&cmd) {
            return false;
        }
        self.note_tweak(&cmd);
        let arm = crate::record_mode::arm_of(&cmd); // r36:record
        let notice = crate::record_mode::notice_key(&cmd); // r36:record
        let tempo_edit = crate::views::transport::sync_service::is_tempo_edit(&cmd); // r33:sync
        match self.bus.execute_merging(cmd, Origin::User, key) {
            Ok(()) => {
                crate::views::transport::sync_service::tempo_edited(self, tempo_edit); // r33:sync
                self.prune_editors(); // r42:editor-windows
                true
            }
            Err(cantus_core::CommandError::Frozen(target)) => {
                crate::freeze::refused(self, target);
                false
            }
            Err(cantus_core::CommandError::RecordingMode) => {
                // Arming a baked track: the offer to bring its strip live. // r36:record
                if !arm.is_some_and(|t| self.record_mode_arm_refused(t, false)) {
                    self.record_mode_notice_for(notice); // r36:record
                }
                false // r36:record
            }
            Err(e) => {
                self.set_error(e.to_string());
                false
            }
        }
    }

    pub fn end_gesture(&mut self) {
        self.bus.end_gesture();
    }

    /// Whether an audio take is being written: what the tempo hold protects (review 5:
    /// notes are recorded in ticks, so a notes-only pass leaves the tempo free).
    pub fn audio_take_running(&self) -> bool {
        self.rec.pass.as_ref().is_some_and(|l| l.audio)
    }

    /// Whether undoing (`undo`) or redoing the step on top would move the tempo map, or
    /// put another song in place, while an audio take is written — refused, and said
    /// (review 5: undo and redo went around the hold).
    fn step_held(&mut self, undo: bool) -> bool {
        let step = if undo {
            self.bus.history().last().map(|e| &e.inverse)
        } else {
            self.bus.redo_history().last().map(|e| &e.command)
        };
        // Another song in place waits while any pass records: the pass belongs to the
        // song it was recorded into (review 6: a notes pass finished into another song).
        let replaces = step.is_some_and(|c| matches!(c, Command::ReplaceProject { .. }));
        if replaces && self.is_recording() {
            self.set_status(t("rec.status.song_held"));
            return true;
        }
        // So does it while automation is written: the pass is this song's (integrated
        // review #1).
        if replaces && self.write_pass_open() {
            self.set_status(t("automodes.status.song_held"));
            return true;
        }
        let held =
            self.audio_take_running() && step.is_some_and(cantus_core::tempo::keep::changes_tempo);
        if held {
            self.set_status(t("tempo.status.recording"));
        }
        held
    }

    /// Whether `cmd` would change the tempo map while audio records — refused, and said
    /// (review 4): the take is laid through the map it was played under, and a take not
    /// yet in the song cannot be kept where it was played by `tempo::keep`.
    pub(crate) fn tempo_held(&mut self, cmd: &Command) -> bool {
        let held = self.audio_take_running() && cantus_core::tempo::keep::changes_tempo(cmd);
        if held {
            self.set_status(t("tempo.status.recording"));
        }
        held
    }

    pub fn undo(&mut self) {
        if self.step_held(true) {
            return;
        }
        let replaced = self.bus.undo_label_key() == Some(REPLACE_PROJECT);
        if replaced {
            self.before_other_project(); // r41:ids
        }
        let had = self.bus.undo_label_key().is_some(); // r36:record
        if self.bus.undo().is_none() && had && self.bus.record_lock().is_some() {
            self.record_mode_notice(); // r36:record — the mode refused the step
        } // r36:record
        if replaced {
            // Another project is back: ids copied from this one mean other things there.
            self.other_project(); // r41:ids
        }
        self.validate_selection();
        self.prune_editors(); // r42:editor-windows — never an editor on what undo took away
    }

    pub fn redo(&mut self) {
        if self.step_held(false) {
            return;
        }
        let replaced = self.bus.redo_label_key() == Some(REPLACE_PROJECT);
        if replaced {
            self.before_other_project(); // r41:ids
        }
        let had = self.bus.redo_label_key().is_some(); // r36:record
        if self.bus.redo().is_none() && had && self.bus.record_lock().is_some() {
            self.record_mode_notice(); // r36:record — the mode refused the step
        } // r36:record
        if replaced {
            self.other_project(); // r41:ids
        }
        self.validate_selection();
        self.prune_editors(); // r42:editor-windows
    }

    pub(crate) fn validate_selection(&mut self) {
        let p = self.bus.project();
        let mut track_gone = false;
        if let Some(t) = self.selected_track {
            if p.track(t).is_none() {
                self.selected_track = None;
                self.selected_clip = None;
                track_gone = true;
            }
        }
        if let (Some(t), Some(c)) = (self.selected_track, self.selected_clip) {
            match p.track(t).and_then(|t| t.clip(c)) {
                Some(clip) => self.selected_notes.retain(|n| clip.note(*n).is_some()),
                None => {
                    self.selected_clip = None;
                    self.selected_notes.clear();
                }
            }
        }
        let p = self.bus.project();
        self.selected_clips
            .retain(|(t, c)| p.track(*t).and_then(|t| t.arranged(*c)).is_some()); // r33:session
        self.selected_strips.retain(|s| p.strip(*s).is_some());
        if self.selected_strip.is_some_and(|s| p.strip(s).is_none()) {
            self.selected_strip = None;
        }
        if self.selected_track.is_none() {
            self.select_first();
        }
        // r51:auto — the strip chosen with a track that is gone, and unused without it, is let
        // go with it: undoing a new track leaves the desk as it was (ADR 0199).
        let p = self.bus.project();
        let unused = |s| p.strip(s).is_some_and(|s| p.strip_is_free(s));
        if track_gone && self.selected_strip.is_some_and(unused) {
            let first = self.selected_track.and_then(|t| p.track(t));
            self.selected_strip = first.and_then(|t| t.strip);
        }
    }

    pub(crate) fn select_first(&mut self) {
        if let Some(t) = self.bus.project().tracks.first() {
            self.selected_track = Some(t.id);
            self.selected_clip = t.clips.first().map(|c| c.id);
        }
    }

    /// Write the layouts file, unless this is a [scratch](Self::scratch) application.
    fn write_layouts(&self) -> Result<(), String> {
        if self.scratch {
            return Ok(());
        }
        self.layouts.save(&self.layouts_path)
    }

    /// Fold the workspace's shape and the current view into the layout, then write the
    /// layouts file. Called whenever a layout changes and once on exit, so what is on disk
    /// is what the user was last looking at.
    pub fn store_layouts(&mut self, _ctx: &egui::Context) {
        self.layouts.current = self.capture_layout();
        if let Err(e) = self.write_layouts() {
            log::warn!("cannot write layouts file: {e}");
        }
    }

    pub fn save_layout_as(&mut self, name: &str, ctx: &egui::Context) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let mut layout = self.capture_layout();
        layout.name = name.to_string();
        self.layouts.save_layout(layout);
        self.store_layouts(ctx);
        self.set_status(tf("layout.saved", &[("name", &name)]));
    }

    pub fn apply_layout(&mut self, name: &str) {
        if !self.layouts.apply_named(name) {
            return;
        }
        let layout = self.layouts.current.clone();
        self.apply_layout_value(&layout);
        let label = self.layouts.current.display_name();
        // `store` would sync the live shape back over the one just applied, so the file is
        // written from the layout itself.
        if let Err(e) = self.write_layouts() {
            log::warn!("cannot write layouts file: {e}");
        }
        self.set_status(tf("layout.applied", &[("name", &label)]));
    }

    pub fn delete_layout(&mut self, name: &str, ctx: &egui::Context) {
        self.layouts.delete(name);
        self.store_layouts(ctx);
    }

    pub fn reset_layout(&mut self) {
        self.layouts.reset();
        let layout = self.layouts.current.clone();
        self.apply_layout_value(&layout);
        if let Err(e) = self.write_layouts() {
            log::warn!("cannot write layouts file: {e}");
        }
        self.set_status(t("layout.was_reset"));
    }

    /// Bring a view to the front of the lower zone (the `--mixer` and `--rack` flags, the
    /// tests): it becomes the central view and its tab shows.
    pub fn show_central(&mut self, view: CentralView) {
        self.central = view;
        self.reveal_pane(Pane::of_central(view));
    }

    /// Show the look the appearance describes, now: the mode's theme with the user's
    /// changes on top, installed for every view and every kit painter.
    pub fn apply_appearance(&mut self) {
        let Some(ctx) = self.theme_ctx.clone() else {
            return;
        };
        let dark = views::appearance_file::system_dark(&ctx);
        let t = self.appearance.resolve(dark);
        // The icon's colours first: the *Icon* logo tint reads them as the theme installs.
        let mark = self
            .appearance
            .icon
            .mark_on(&t.kit_tokens(), self.taskbar.light());
        crate::kit::logo::set_icon_colours(mark);
        self.window_icon.want(mark);
        crate::kit::fader::set_cap(self.appearance.fader); // r37:finish
        crate::kit::knob_slate::set_desk(self.appearance.knob); // r43:polish
        theme::apply(&t, &ctx);
        self.apply_track_colours(&t); // r51:theme — what new tracks take (ADR 0201)
        let on = self.appearance.quiet_light; // r51:theme — the picture past the song's end
        let light = on.then(|| crate::theme_light::of(&t.light)).flatten();
        self.arrangement.light.wear(light);
        self.appearance_page.system_dark = dark;
    }

    /// The taskbar went light or dark: the automatic icon's colours follow it, the look
    /// stays as it is (round 39, fixes).
    fn follow_taskbar(&mut self) {
        let Some(ctx) = self.theme_ctx.clone() else {
            return;
        };
        let dark = views::appearance_file::system_dark(&ctx);
        let t = self.appearance.resolve(dark);
        let mark = self
            .appearance
            .icon
            .mark_on(&t.kit_tokens(), self.taskbar.light());
        crate::kit::logo::set_icon_colours(mark);
        self.window_icon.want(mark);
    }

    /// Write the appearance file (it is also what a hand edit or another window changes;
    /// the app picks those up while it runs), and leave the chosen logo where the next
    /// launch's splash finds it.
    pub fn store_appearance(&mut self) {
        if self.scratch {
            return;
        }
        if let Err(e) = views::appearance_file::save(&self.appearance, &self.appearance_path) {
            log::warn!("cannot write appearance file: {e}");
        }
        self.appearance_watch.saw_write(&self.appearance_path);
        self.remember_splash();
    }

    /// Leave the logo the splash should show where the next launch finds it: the user's
    /// own when it is worn and read (r51:panels), else the chosen one of Cantus's.
    fn remember_splash(&mut self) {
        if self.scratch {
            return;
        }
        let logo = self.appearance.logo;
        let own = self.own_logo_image();
        let themed = logo.tint != crate::kit::logo::Tint::Original;
        let key = (
            logo,
            if themed {
                crate::kit::tokens::generation()
            } else {
                0
            },
            own.as_ref().map(|o| o.id),
        );
        if self.appearance_page.remembered != Some(key) {
            self.appearance_page.remembered = Some(key);
            crate::boot::remember_logo(logo, &crate::kit::tokens::current(), own);
        }
    }

    /// The folder the settings live in (the appearance file's): the user's own logo is
    /// copied there, never into a song (r51:panels).
    pub fn settings_dir(&self) -> std::path::PathBuf {
        self.appearance_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(config_dir)
    }

    /// The user's own logo, when it is worn and has been read (a worker reads it the first
    /// time; until then, and if it cannot be read, Cantus's is worn).
    pub fn own_logo_image(&self) -> Option<std::sync::Arc<crate::kit::logo_own::OwnImage>> {
        let own = self.appearance.own_logo.as_ref().filter(|o| o.on)?;
        match crate::kit::logo_own::current(&self.settings_dir(), &own.file) {
            crate::kit::logo_own::Now::Ready(img) => Some(img),
            _ => None,
        }
    }

    /// r51:panels — the window's icon and the splash follow the user's own logo once it is
    /// read; a steady frame only compares two ids.
    pub fn sync_own_logo(&mut self) {
        let want = self.own_logo_image();
        if self.window_icon.wanted_own() != want.as_ref().map(|o| o.id) {
            self.window_icon.want_own(want);
            self.remember_splash();
        }
    }

    /// Give the application its egui context (the window's, or a test's): the workspace's
    /// style and the look are installed at once.
    pub fn attach(&mut self, ctx: &egui::Context) {
        self.theme_ctx = Some(ctx.clone());
        views::workspace_style::install(ctx);
        self.apply_appearance();
    }

    /// The scale everything is drawn at. egui applies it to fonts and to the spacing grid
    /// together, so the layout keeps its proportions instead of only the text growing.
    pub fn apply_ui_scale(&mut self, ctx: &egui::Context, scale: f32) {
        let scale = scale.clamp(settings::MIN_UI_SCALE, settings::MAX_UI_SCALE);
        ctx.set_zoom_factor(scale);
        self.settings.ui_scale = scale;
        // r39:kit — the user's own choice: the scale no longer follows the screen.
        self.settings.ui_scale_follows_screen = false;
        self.store_settings();
        self.set_status(tf(
            "workspace.zoom_now",
            &[("pct", &format!("{:.0}", scale * 100.0))],
        ));
    }

    /// Ctrl + / Ctrl −: the next step of the global zoom (ADR 0024 §11).
    pub fn step_ui_scale(&mut self, ctx: &egui::Context, up: bool) {
        let now = self.settings.ui_scale();
        let next = settings::ui_scale_step(now, up);
        self.apply_ui_scale(ctx, next);
    }

    /// Units wear their own faces as the settings say (round 32, ADR 0074), on the thread
    /// that draws: at start (the boot's assemble) and whenever the choice changes.
    pub fn apply_unit_faces(&mut self) {
        crate::kit::skin::set_enabled(self.settings.unit_faces);
    }

    /// fx:colourways — every unit kind wears the colourway the settings name (ADR 0127
    /// §Colourways), on the thread that draws: at start and whenever one changes.
    pub fn apply_unit_colourways(&mut self) {
        crate::kit::skin::set_colourways(
            self.settings
                .unit_colourways
                .iter()
                .map(|(u, id)| (u.as_str(), id.as_str())),
        );
    }

    /// fx:colourways — choose `unit`'s colourway: kept in the settings and worn at once by
    /// every open window of that kind.
    pub fn set_unit_colourway(&mut self, unit: &str, id: &str) {
        self.settings
            .unit_colourways
            .insert(unit.to_string(), id.to_string());
        self.apply_unit_colourways();
        self.store_settings();
    }

    /// fx:vetus — the units' chosen views (ADR 0130), worn on the thread that draws.
    pub fn apply_unit_views(&mut self) {
        crate::views::fx::unit_view::set_views(
            self.settings
                .unit_views
                .iter()
                .map(|(u, id)| (u.as_str(), id.as_str())),
        );
    }

    /// fx:vetus — choose `unit`'s view: kept in the settings and shown at once.
    pub fn set_unit_view(&mut self, unit: &str, id: &str) {
        self.settings
            .unit_views
            .insert(unit.to_string(), id.to_string());
        self.apply_unit_views();
        self.store_settings();
    }

    pub fn store_settings(&mut self) {
        if self.scratch {
            return;
        }
        if let Err(e) = self.settings.save(&self.settings_path) {
            log::warn!("cannot write settings file: {e}");
        }
    }

    /// Reopen the audio device with the current settings.
    ///
    /// Two things keep a settings change from leaving the user in silence, which is the
    /// worst thing a settings dialog in an audio application can do. `EngineHandle::start`
    /// falls back to the system default when the named device is not there — unplugged
    /// since the settings were saved, say — and if it cannot open anything at all, the
    /// engine that is already running is left alone. Either way the status line names the
    /// device actually in use, so a fallback is visible rather than mysterious.
    pub fn restart_audio(&mut self) {
        // The running device is closed before the new one opens (round 21): ASIO loads one
        // driver at a time, and ASIO4ALL cannot open a device whose endpoint Cantus still
        // holds through WASAPI — opening the new engine first left it silent.
        // The loaded samples outlive the device (ADR 0050 §7): a new device does not decode
        // an instrument again.
        drop(self.close_engine());
        match EngineHandle::start(&self.settings.audio.to_config()) {
            Ok(engine) => self.adopt_engine(engine),
            Err(e) => {
                self.audio_error = Some(e.to_string());
                self.set_error(tf("settings.audio_failed", &[("error", &e.to_string())]));
            }
        }
        self.store_settings();
    }

    /// r50:desk — the engine taken out to be closed (here, or off this thread when its
    /// driver may block: `audio_setup::recover_run`): none plays until one is adopted; the
    /// samples and the playhead stay.
    pub(crate) fn close_engine(&mut self) -> EngineHandle {
        let at = self.engine.position();
        let mut closed = std::mem::replace(&mut self.engine, EngineHandle::dummy());
        self.engine.samples = std::mem::take(&mut closed.samples);
        // What stands in knows the rate and where the frozen renders are: one that did not
        // would have every one of them made again, at a rate nobody asked for.
        self.engine.frozen = std::mem::take(&mut closed.frozen);
        self.engine.sample_rate = closed.sample_rate;
        self.engine.seek(at);
        closed
    }

    /// An engine just opened in place of the one closed (`restart_audio`'s, or a test's
    /// manual one — r42 fix-engine, so the end-to-end tests reach it): the samples carried
    /// over, plug-ins reloaded, MIDI, sync, MPE, MTS-ESP's link, frozen renders and routing
    /// handed to it, and the project sent.
    pub fn adopt_engine(&mut self, engine: EngineHandle) {
        let samples = std::mem::take(&mut self.engine.samples);
        self.engine = engine;
        self.engine.samples = samples;
        self.engine
            .set_record_offset(self.settings.audio.record_offset_frames);
        // Hosted plug-ins load again, for the new engine and its rate.
        self.plugins.reload_all(self.engine.sample_rate);
        // Chorda's strings for the new rate come with the snapshot's Chorda tracks
        // and the instrument picker (round 38); a rate met before is kept.
        self.midi_inputs = None;
        self.controllers.reopened();
        if self.engine.is_live() {
            let inputs =
                MidiInputs::open_with(self.engine.midi_sender(), self.controllers.tap.clone());
            self.midi_port_names = inputs.names.clone();
            self.midi_inputs = Some(inputs);
        }
        crate::views::transport::sync_service::engine_replaced(self); // r33:sync
                                                                      // r33:mpe — the MPE ports and zones for the new engine (ADR 0080)
        crate::mpe::input::publish(self);
        // r42 fix-engine — nor MTS-ESP's link (review correctness 3).
        views::tuning::engine_replaced(self);
        // The new engine has never seen this project.
        self.synced_revision = u64::MAX;
        self.live_track_sent = None;
        // Nor its frozen renders' folders, nor low-latency monitoring (ADR 0064).
        crate::freeze::engine_replaced(self);
        self.sync_engine();
        self.sync_live_track();
        crate::audio_setup::apply_routing(self);
        self.audio_error = None;
        self.set_status(tf(
            "settings.audio_opened",
            &[
                ("device", &self.engine.device_name),
                ("rate", &(self.engine.sample_rate as u32)),
            ],
        ));
    }

    /// Rescan MIDI inputs — what a user reaches for after plugging a keyboard in.
    pub fn rescan_midi(&mut self) {
        if !self.engine.is_live() {
            return;
        }
        self.midi_inputs = None;
        self.controllers.reopened();
        let inputs = MidiInputs::open_with(self.engine.midi_sender(), self.controllers.tap.clone());
        self.midi_port_names = inputs.names.clone();
        self.midi_inputs = Some(inputs);
        crate::views::transport::sync_service::apply(self); // r33:sync
        crate::mpe::input::publish(self); // r33:mpe
        crate::controllers::grid::find(self); // r33:launcher
        self.publish_controller_filter(); // r33:launcher
        self.set_status(tf(
            "settings.midi_rescanned",
            &[("n", &self.midi_port_names.len())],
        ));
    }

    pub fn set_locale(&mut self, locale: i18n::Locale) {
        i18n::set_locale(locale);
        self.settings.locale = Some(locale.code().to_string());
        self.store_settings();
    }

    pub fn store_keymap(&mut self) {
        if self.scratch {
            return;
        }
        if let Err(e) = self.keymap.save(&self.keymap_path) {
            log::warn!("cannot write keymap file: {e}");
        }
    }

    pub fn apply_keymap_preset(&mut self, preset: crate::keymap::Preset) {
        self.keymap = preset.keymap();
        self.store_keymap();
        self.set_status(t(preset.label_key()));
    }

    pub fn set_status(&mut self, text: String) {
        self.status = Status {
            text,
            error: false,
            at: Instant::now(),
        };
    }

    pub fn set_error(&mut self, text: String) {
        log::warn!("{text}");
        self.status = Status {
            text,
            error: true,
            at: Instant::now(),
        };
    }

    // ---- selection ------------------------------------------------------------------

    /// Show a strip in the mixer and the inspector. If a track feeds it, that track is
    /// selected too, so the inspector shows the instrument playing into the strip.
    pub fn select_strip(&mut self, id: StripId) {
        self.selected_strip = Some(id);
        self.selected_strips.clear();
        let track = self.project().tracks_on_strip(id).next().map(|t| t.id);
        if let Some(t) = track {
            self.select_track(t);
            self.selected_strip = Some(id);
        }
        self.inspector.follow(views::inspector::Subject::Strip(id));
    }

    /// A click on the master on the desk: the inspector shows the master's chain (ADR
    /// 0026). The master is not a strip, so the strip selection is let go.
    pub fn select_master(&mut self) {
        self.selected_strip = None;
        self.selected_strips.clear();
        self.inspector.follow(views::inspector::Subject::Master);
    }

    /// The strips a mixer operation acts on: the multi-selection while the selected strip
    /// is part of it, else the selected strip alone.
    pub fn strip_selection(&self) -> Vec<StripId> {
        match self.selected_strip {
            Some(s) if self.selected_strips.contains(&s) => self.selected_strips.clone(),
            Some(s) => vec![s],
            None => Vec::new(),
        }
    }

    /// Ctrl+click on a strip: add it to the multi-selection, or take it out again.
    pub fn toggle_strip_selected(&mut self, id: StripId) {
        let mut multi = self.strip_selection();
        match multi.iter().position(|s| *s == id) {
            Some(i) => {
                multi.remove(i);
                if self.selected_strip == Some(id) {
                    if let Some(first) = multi.first().copied() {
                        self.select_strip(first);
                    }
                }
            }
            None => {
                multi.push(id);
                self.select_strip(id);
            }
        }
        self.selected_strips = multi;
    }

    // ---- mixer: faders in a group, routing, sends, submixes -----------------------

    /// A fader move from the mixer. With several strips selected, every one of them
    /// moves by the same amount — FL's ganged faders — as one gesture and one undo step.
    pub fn set_strip_gain(&mut self, id: StripId, gain_db: f32) {
        let selection = self.strip_selection();
        let Some(old) = self.project().strip(id).map(|s| s.gain_db) else {
            return;
        };
        if selection.len() > 1 && selection.contains(&id) {
            let delta = gain_db - old;
            let commands: Vec<Command> = selection
                .iter()
                .filter_map(|s| {
                    let current = self.project().strip(*s)?.gain_db;
                    let target = if *s == id { gain_db } else { current + delta };
                    Some(Command::SetStripGain {
                        id: *s,
                        gain_db: target.clamp(MIN_GAIN_DB, MAX_GAIN_DB),
                    })
                })
                .collect();
            self.exec_merging(
                Command::Batch {
                    label_key: "cmd.set_strip_gain".into(),
                    commands,
                },
                MergeKey::of(&("sgain-gang", id.0)),
            );
        } else {
            self.exec_merging(
                Command::SetStripGain { id, gain_db },
                MergeKey::of(&("sgain", id.0)),
            );
        }
    }

    /// Route every strip in `strips` into `target` (or the master), skipping the target
    /// itself and any route that would loop. One undo step (`routing_actions`: the
    /// destination becomes each strip's only output).
    pub fn route_strips_to(&mut self, strips: &[StripId], target: Option<StripId>) -> bool {
        self.replace_output(strips, target.unwrap_or(StripId::MASTER))
    }

    /// Add a unity send from every strip in `strips` into `target`, skipping the target,
    /// sends that already exist and routes that would loop. One undo step
    /// (`routing_actions`).
    pub fn send_strips_to(&mut self, strips: &[StripId], target: StripId) -> bool {
        self.add_sends(strips, target)
    }

    pub fn set_strip_send(&mut self, id: StripId, send: Send) {
        self.exec_merging(
            Command::SetStripSend { id, send },
            MergeKey::of(&("send", id.0, send.to.0)),
        );
    }

    pub fn remove_strip_send(&mut self, id: StripId, to: StripId) {
        self.exec(Command::RemoveStripSend { id, to });
    }

    /// FL's *create submix*: a new strip right after the last of `strips`, fed by all of
    /// them and going to the master — a group, in the one tree the mixer has (ADR 0014).
    /// Selected afterwards, so the next thing typed is its name.
    pub fn create_submix(&mut self, strips: &[StripId]) -> Option<StripId> {
        self.route_to_new_bus(strips, &[])
    }

    /// *Route the selected to a new bus* (ADR 0147): `strips` and `tracks` (the tracks'
    /// strips, or the tracks themselves where they feed the master with no strip) to a new
    /// strip right after them — *‹group› Bus* when they share a group, else *Bus n* — as
    /// one step of undo (`routing::plan::new_bus`), the tracks reaching it gathered in an
    /// arrangement folder named as the bus in that same step (ADR 0147 §5). The bus is
    /// selected.
    pub fn route_to_new_bus(&mut self, strips: &[StripId], tracks: &[TrackId]) -> Option<StripId> {
        use cantus_core::routing::plan;
        let p = self.project();
        let (sources, direct) = plan::bus_sources(p, strips, tracks);
        if sources.is_empty() && direct.is_empty() {
            return None;
        }
        let groups: Vec<_> = sources
            .iter()
            .map(|s| p.strip(*s).and_then(|st| st.group))
            .collect();
        let group = groups
            .first()
            .copied()
            .flatten()
            .filter(|g| groups.iter().all(|x| *x == Some(*g)))
            .and_then(|g| p.strip_group(g))
            .map(|g| g.name.clone());
        let name = match group {
            Some(g) => tf("routing.new_bus_group_name", &[("group", &g)]),
            None => {
                let n = plan::free_number(p, |n| tf("routing.new_bus_name", &[("n", &n)]));
                tf("routing.new_bus_name", &[("n", &n)])
            }
        };
        // ADR 0147 §5: the tracks reaching the bus go into a folder named as it, in the
        // same step (Live's and Bitwig's group); its colour the first of them's.
        let color = self
            .project()
            .tracks
            .iter()
            .find(|t| t.strip.is_some_and(|s| sources.contains(&s)) || direct.contains(&t.id))
            .map_or(cantus_core::Color::PALETTE[0], |t| t.color);
        let folder = cantus_core::TrackFolder {
            id: cantus_core::FolderId(self.bus.alloc_id()),
            name: name.clone(),
            color,
            open: true,
        };
        let strip = self.bus.new_strip(name);
        let id = strip.id;
        let cmd = plan::new_bus(self.project(), strips, tracks, strip, Some(folder))?;
        if self.exec(cmd) {
            self.select_strip(id);
            Some(id)
        } else {
            None
        }
    }

    /// The arrangement's track selection (ADR 0147): the Ctrl/Shift-clicked tracks when the
    /// selected track is among them, else the selected track alone.
    pub fn track_selection(&self) -> Vec<TrackId> {
        match self.selected_track {
            Some(t) if self.selected_tracks.contains(&t) => self.selected_tracks.clone(),
            Some(t) => vec![t],
            None => Vec::new(),
        }
    }

    /// Ctrl+click on a track's header: add it to the selection, or take it out again.
    pub fn toggle_track_selected(&mut self, id: TrackId) {
        let mut multi = self.track_selection();
        match multi.iter().position(|t| *t == id) {
            Some(i) => {
                multi.remove(i);
                if self.selected_track == Some(id) {
                    if let Some(first) = multi.first().copied() {
                        self.select_track(first);
                    }
                }
            }
            None => {
                multi.push(id);
                self.select_track(id);
            }
        }
        self.selected_tracks = multi;
    }

    /// Shift+click on a track's header: the run of tracks from the selected one to `id`,
    /// in the song's order.
    pub fn select_track_run(&mut self, id: TrackId) {
        let p = self.project();
        let (Some(from), Some(to)) = (
            self.selected_track.and_then(|t| p.track_index(t)),
            p.track_index(id),
        ) else {
            self.select_track(id);
            return;
        };
        let run: Vec<TrackId> = p.tracks[from.min(to)..=from.max(to)]
            .iter()
            .map(|t| t.id)
            .collect();
        self.select_track(id);
        self.selected_tracks = run;
    }

    /// Whether `id` is in the arrangement's track selection.
    pub fn track_selected(&self, id: TrackId) -> bool {
        self.selected_track == Some(id)
            || (self.selected_tracks.len() > 1
                && self
                    .selected_track
                    .is_some_and(|t| self.selected_tracks.contains(&t))
                && self.selected_tracks.contains(&id))
    }

    /// Move one strip `delta` places along its dock (the strip menu, Shift+wheel): the
    /// rules of `routing::order::nudge` — docks respected, a group hopped over, a member
    /// at its group's edge stepping out.
    pub fn move_strip(&mut self, id: StripId, delta: i32) {
        let cmd = cantus_core::routing::order::nudge(self.project(), &[id], delta);
        if let Some(cmd) = cmd {
            self.exec(cmd);
        }
    }

    pub fn remove_strip(&mut self, id: StripId) {
        if self.exec(Command::RemoveStrip { id }) {
            if self.selected_strip == Some(id) {
                self.selected_strip = None;
            }
            self.selected_strips.retain(|s| *s != id);
        }
    }

    pub fn unmute_all_strips(&mut self) {
        let commands: Vec<Command> = self
            .project()
            .strips
            .iter()
            .filter(|s| s.muted)
            .map(|s| Command::SetStripMute {
                id: s.id,
                muted: false,
            })
            .collect();
        if !commands.is_empty() {
            self.exec(Command::Batch {
                label_key: "cmd.unmute_strips".into(),
                commands,
            });
        }
    }

    pub fn clear_strip_solos(&mut self) {
        let commands: Vec<Command> = self
            .project()
            .strips
            .iter()
            .filter(|s| s.soloed)
            .map(|s| Command::SetStripSolo {
                id: s.id,
                soloed: false,
            })
            .collect();
        if !commands.is_empty() {
            self.exec(Command::Batch {
                label_key: "cmd.clear_strip_solos".into(),
                commands,
            });
        }
    }

    // ---- mixer: docks and groups ---------------------------------------------------

    /// Pin strips to a dock, or let them scroll. One undo step.
    pub fn set_strips_dock(&mut self, strips: &[StripId], dock: Dock) {
        let commands: Vec<Command> = strips
            .iter()
            .filter(|s| self.project().strip(**s).is_some_and(|st| st.dock != dock))
            .map(|s| Command::SetStripDock { id: *s, dock })
            .collect();
        if !commands.is_empty() {
            self.exec(Command::Batch {
                label_key: "cmd.set_strip_dock".into(),
                commands,
            });
        }
    }

    /// Commands that bring `members` together in desk order right after the first of
    /// them, so a group reads as one run behind one separator, and into the first one's
    /// dock. Moves are applied in order, each to the slot after the last, which keeps
    /// every later index valid.
    fn gather_commands(&self, members: &[StripId]) -> Vec<Command> {
        let p = self.project();
        let mut ordered: Vec<(usize, StripId)> = members
            .iter()
            .filter_map(|s| p.strip_index(*s).map(|i| (i, *s)))
            .collect();
        ordered.sort_unstable();
        ordered.dedup();
        let Some(&(first, head)) = ordered.first() else {
            return Vec::new();
        };
        let dock = p.strip(head).map(|s| s.dock).unwrap_or_default();
        let mut commands = Vec::new();
        for (k, (_, id)) in ordered.iter().enumerate() {
            commands.push(Command::MoveStrip {
                id: *id,
                index: first + k,
            });
            if p.strip(*id).is_some_and(|s| s.dock != dock) {
                commands.push(Command::SetStripDock { id: *id, dock });
            }
        }
        commands
    }

    /// A new group from `strips`: named, coloured with the next palette colour, members
    /// gathered into one run. One undo step. Returns the group.
    pub fn create_strip_group(&mut self, strips: &[StripId]) -> Option<GroupId> {
        if strips.is_empty() {
            return None;
        }
        // r40:tymp-ui — one band a strip (the owner's rule): strips of one instrument's
        // family make a group inside it; any other group takes each family whole.
        let strips = &crate::views::mixer::group::whole_families(self.project(), strips)[..];
        let n = self.project().strip_groups.len();
        let color = Color::PALETTE[(n + 3) % Color::PALETTE.len()];
        let name = tf("mixer.group.default_name", &[("n", &(n + 1))]);
        let id = GroupId(self.bus.alloc_id());
        let group = cantus_core::StripGroup {
            id,
            name,
            color,
            collapsed: false,
        };
        let mut commands = vec![Command::InsertStripGroup {
            index: n,
            group: Box::new(group),
        }];
        commands.extend(self.gather_commands(strips));
        commands.extend(strips.iter().map(|s| Command::SetStripGroup {
            id: *s,
            group: Some(id),
        }));
        self.exec(Command::Batch {
            label_key: "cmd.insert_strip_group".into(),
            commands,
        })
        .then_some(id)
    }

    /// Put strips into an existing group, gathered beside its other members.
    pub fn add_strips_to_group(&mut self, strips: &[StripId], group: GroupId) {
        // r40:tymp-ui — a family comes whole into a group outside it (the one-band rule).
        let strips = &crate::views::mixer::group::whole_families(self.project(), strips)[..];
        let mut members: Vec<StripId> = self
            .project()
            .strips_in_group(group)
            .map(|s| s.id)
            .collect();
        members.extend(
            strips
                .iter()
                .filter(|s| !members.contains(s))
                .copied()
                .collect::<Vec<_>>(),
        );
        let mut commands = self.gather_commands(&members);
        commands.extend(strips.iter().map(|s| Command::SetStripGroup {
            id: *s,
            group: Some(group),
        }));
        self.exec(Command::Batch {
            label_key: "cmd.set_strip_group".into(),
            commands,
        });
    }

    pub fn remove_strips_from_group(&mut self, strips: &[StripId]) {
        let commands: Vec<Command> = strips
            .iter()
            .map(|s| Command::SetStripGroup {
                id: *s,
                group: None,
            })
            .collect();
        self.exec(Command::Batch {
            label_key: "cmd.set_strip_group".into(),
            commands,
        });
    }

    /// Add strip `id` to `track`'s family on the desk (schema 70), or take it out (`None`):
    /// one undo step. Refused (with the reason on the status line) when the strip is not fed
    /// only by that family. // r40:tymp-ui
    pub fn attach_strip(&mut self, id: StripId, track: Option<cantus_core::TrackId>) -> bool {
        if let Some(t) = track {
            if !crate::views::mixer::group::fed_only_by(self.project(), id, t) {
                let p = self.project();
                let strip = p.strip(id).map(|s| s.name.clone()).unwrap_or_default();
                let name = p.track(t).map(|x| x.name.clone()).unwrap_or_default();
                self.set_error(tf(
                    "inst_mixer.left_band",
                    &[("strip", &strip), ("name", &name)],
                ));
                return false;
            }
        }
        self.exec(Command::SetStripAttached { id, track })
    }

    /// Take every member out and remove the group: the strips stay where they are.
    pub fn dissolve_strip_group(&mut self, group: GroupId) {
        let mut commands: Vec<Command> = self
            .project()
            .strips_in_group(group)
            .map(|s| Command::SetStripGroup {
                id: s.id,
                group: None,
            })
            .collect();
        commands.push(Command::RemoveStripGroup { id: group });
        self.exec(Command::Batch {
            label_key: "cmd.remove_strip_group".into(),
            commands,
        });
    }

    /// `--editor eq|comp`: an effect on the selected track's strip, set up to show what its
    /// editor does, with the editor open.
    pub fn demo_editor(&mut self, kind: &str) {
        if kind.starts_with("pulsus") {
            views::pulsus_editor::demo(self, kind);
            return;
        }
        if let Some(kind) = views::inst::kind_from_name(kind) {
            self.demo_instrument(kind);
            return;
        }
        let Some(strip) = self
            .selected_track
            .and_then(|t| self.project().track(t))
            .and_then(|t| t.strip)
        else {
            return;
        };
        let kind = match kind {
            "comp" | "compressor" => EffectKind::Compressor,
            "limiter" => EffectKind::Limiter,
            "space" | "reverb" => EffectKind::Space,
            "multiband" => EffectKind::Multiband,
            "deesser" => EffectKind::DeEsser,
            "gate" => EffectKind::Gate,
            "stereo" | "latitudo" => EffectKind::Stereo,
            "maximizer" | "culmen" => EffectKind::Maximizer,
            "saturator" | "fervor" => EffectKind::Saturator,
            "concentus" => EffectKind::Chorus,
            "flexus" => EffectKind::Flanger,
            "phasis" => EffectKind::Phaser,
            "tremor" => EffectKind::Tremolo,
            "vibrans" => EffectKind::Vibrato,
            "anulus" => EffectKind::RingMod,
            "translatio" => EffectKind::FreqShift,
            "fluctus" => EffectKind::VolumeShaper,
            "tonsor" => EffectKind::Clipper,
            "impetus" => EffectKind::Transient,
            "discrimen" => EffectKind::TransientSplit,
            "speculum" => EffectKind::Analyzer,
            "tonus" => EffectKind::AutoTune,
            "aula" | "convolution" => EffectKind::Aula, // r39:conv
            "cribrum" | "autofilter" => EffectKind::AutoFilter, // fx:contract
            "fragor" | "pedal" => EffectKind::Pedal,    // fx:contract
            "lapsus" | "timeshaper" => EffectKind::TimeShaper, // fx:contract
            "vetus" | "lofi" => EffectKind::LoFi,       // fx:contract
            "libra" | "utility" => EffectKind::Utility, // fx:contract
            "tabula" | "board" | "pedalboard" => EffectKind::Board, // fx3:contract
            "saltus" | "pitch" => EffectKind::PitchShift, // fx3:contract
            "rota" | "rotary" => EffectKind::Rotary,    // fx3:contract
            "arca" | "amp" => EffectKind::Amp,          // fx3:contract
            "loquax" | "vocoder" => EffectKind::Vocoder, // fxa:contract
            "fractus" | "glitch" => EffectKind::Glitch, // fxa:contract
            "caelum" | "shimmer" => EffectKind::Shimmer, // fxa:contract
            "vinculum" | "bus_compressor" => EffectKind::BusCompressor, // fxb:contract
            "lenis" | "resonance" => EffectKind::ResonanceSuppressor, // fxb:contract
            "cedo" | "ducker" => EffectKind::Ducker,    // fxb:contract
            "purus" | "repair" => EffectKind::Repair,   // fxc:contract
            "comparatio" | "reference" => EffectKind::Reference, // fxc:contract
            "nitor" | "enhancer" => EffectKind::Enhancer, // r41:contract
            "recorder" | "strip_rec" => EffectKind::Recorder, // r47:recorder
            "delay" | "echo" => EffectKind::Delay,      // r39:delay
            // r41:pedals — Fragor's circuits as pedals of their own (board-only).
            k if cantus_core::fx::fragor_pedal::STEMS.contains(&k) => {
                let i = cantus_core::fx::fragor_pedal::STEMS
                    .iter()
                    .position(|s| *s == k)
                    .unwrap_or(0);
                self.demo_pedal_board(strip, cantus_core::fx::fragor_pedal::KINDS[i]);
                return;
            } // r41:pedals
            _ => EffectKind::Eq,
        };
        self.add_effect(strip, kind);
        let Some(effect) = self
            .project()
            .effects_of(strip)
            .and_then(|e| e.last())
            .map(|e| e.id)
        else {
            return;
        };
        if kind == EffectKind::Eq {
            use cantus_dsp::EqShape;
            self.add_eq_band(strip, effect, EqShape::LowCut, 60.0, 0.0);
            self.add_eq_band(strip, effect, EqShape::Bell, 320.0, -4.0);
            self.add_eq_band(strip, effect, EqShape::Bell, 2_800.0, 5.0);
            self.add_eq_band(strip, effect, EqShape::HighShelf, 9_000.0, 3.0);
        } else if kind.param("thr").is_some() {
            self.exec(Command::SetEffectParam {
                strip,
                effect,
                key: "thr".into(),
                value: -30.0,
            });
        }
        views::fx::demo_setup(self, strip, effect, kind);
        self.open_effect_editor(strip, effect);
    }

    /// r41:pedals — a board-only pedal pictured as it is used: Tabula on `strip`, holding
    /// that pedal alone (its starting preset), chosen, the window open.
    fn demo_pedal_board(&mut self, strip: StripId, kind: EffectKind) {
        use cantus_core::fx::tabula::{Pedal, PedalId};
        self.add_effect(strip, EffectKind::Board);
        let Some((effect, ids)) =
            self.project()
                .effects_of(strip)
                .and_then(|e| e.last())
                .map(|e| {
                    (
                        e.id,
                        e.spec.pedals().iter().map(|p| p.id).collect::<Vec<_>>(),
                    )
                })
        else {
            return;
        };
        for pedal in ids {
            self.exec(Command::RemovePedal {
                strip,
                effect,
                pedal,
            });
        }
        self.exec(Command::InsertPedal {
            strip,
            effect,
            index: 0,
            pedal: Box::new(Pedal::new(
                PedalId(0),
                cantus_core::starting::starting_spec(kind),
            )),
            maps: Vec::new(),
        });
        self.open_effect_editor(strip, effect);
        self.fx.tabula.selected = Some(PedalId(0));
    } // r41:pedals

    // ---- the mix recorder ----------------------------------------------------------

    /// Where takes go: beside the project when it has been saved, else the app's data
    /// folder.
    pub fn recordings_dir(&self) -> PathBuf {
        match &self.path {
            Some(p) => {
                let stem = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Cantus".into());
                p.with_file_name(format!("{stem} {}", t("take.folder")))
            }
            None => data_dir().join("recordings"),
        }
    }

    /// What a take of `target` is called.
    pub fn capture_label(&self, target: CaptureTarget) -> String {
        match target {
            CaptureTarget::Off => String::new(),
            CaptureTarget::Master => t("mixer.master"),
            // An effect's host named as a strip: the master's chain (ADR 0026).
            CaptureTarget::Strip(id) if id.is_master() => t("mixer.master"),
            CaptureTarget::Strip(id) => {
                let n = self.project().strip_number(id).unwrap_or(0);
                let name = self.project().strip(id).map(|s| {
                    if s.name.is_empty() {
                        self.project()
                            .tracks_on_strip(id)
                            .next()
                            .map(|t| t.name.clone())
                            .unwrap_or_default()
                    } else {
                        s.name.clone()
                    }
                });
                match name.filter(|n| !n.is_empty()) {
                    Some(name) => format!("{} · {name}", tf("inspector.strip_n", &[("n", &n)])),
                    None => tf("inspector.strip_n", &[("n", &n)]),
                }
            }
        }
    }

    /// Whether the recorder is taking `target` right now.
    pub fn capturing(&self, target: CaptureTarget) -> bool {
        self.mix_recorder.is_recording() && self.engine.capture_target() == target
    }

    /// The ● on a strip or the master: start a take of it, or stop the one running. A
    /// take of another target is stopped first — one take at a time.
    pub fn toggle_capture(&mut self, target: CaptureTarget) {
        let same = self.capturing(target);
        self.stop_capture();
        if same {
            return;
        }
        if !self.engine.can_capture() {
            self.set_error(t("take.no_device"));
            return;
        }
        let label = self.capture_label(target);
        let dir = self.recordings_dir();
        match self
            .mix_recorder
            .start(&label, &dir, self.engine.sample_rate.round() as u32)
        {
            Ok(_) => {
                self.engine.set_capture(target);
                self.set_status(tf("take.started", &[("what", &label)]));
            }
            Err(e) => self.set_error(tf("take.failed", &[("error", &e)])),
        }
    }

    pub fn stop_capture(&mut self) {
        if !self.mix_recorder.is_recording() {
            return;
        }
        self.engine.set_capture(CaptureTarget::Off);
        self.pump_capture();
        match self.mix_recorder.stop() {
            Some(Ok(take)) => self.set_status(tf(
                "take.saved",
                &[
                    ("what", &take.label),
                    ("seconds", &format!("{:.1}", take.seconds)),
                ],
            )),
            Some(Err(e)) => self.set_error(tf("take.failed", &[("error", &e)])),
            None => {}
        }
    }

    /// Move whatever the engine recorded since the last frame to the take's writer.
    fn pump_capture(&mut self) {
        self.capture_scratch.clear();
        if self.engine.drain_capture(&mut self.capture_scratch) > 0 {
            self.mix_recorder.pump(&self.capture_scratch);
        }
    }

    pub fn toggle_strip_solo(&mut self, id: StripId) {
        if let Some(on) = self.project().strip(id).map(|s| s.soloed) {
            self.exec(Command::SetStripSolo { id, soloed: !on });
        }
    }

    pub fn toggle_strip_mute(&mut self, id: StripId) {
        if let Some(on) = self.project().strip(id).map(|s| s.muted) {
            self.exec(Command::SetStripMute { id, muted: !on });
        }
    }

    /// The strip the inspector's mixer section is about: the selected strip, else the
    /// selected track's.
    pub fn inspected_strip(&self) -> Option<StripId> {
        self.selected_strip.or_else(|| {
            self.selected_track
                .and_then(|t| self.project().track(t))
                .and_then(|t| t.strip)
        })
    }

    /// Add a strip at the end of the desk and select it.
    pub fn add_strip(&mut self) {
        let strip = self.bus.new_strip("");
        let id = strip.id;
        let index = self.project().strips.len();
        if self.exec(Command::InsertStrip {
            index,
            strip: Box::new(strip),
        }) {
            self.selected_strip = Some(id);
        }
    }

    /// Make the desk's strips up to number `n` (FL's next inserts: a click on an empty
    /// place beyond the last strip), one undo step, and select the last (round 39).
    pub fn add_strips_up_to(&mut self, n: usize) {
        let have = self.project().strips.len();
        if n <= have {
            return;
        }
        let mut commands = Vec::with_capacity(n - have);
        let mut last = None;
        for index in have..n {
            let strip = self.bus.new_strip("");
            last = Some(strip.id);
            commands.push(Command::InsertStrip {
                index,
                strip: Box::new(strip),
            });
        }
        if self.exec(Command::Batch {
            label_key: "cmd.insert_strip".into(),
            commands,
        }) {
            self.selected_strip = last;
        }
    }

    /// Route a track to a strip (or to the master), and follow it in the mixer.
    pub fn route_track(&mut self, track: TrackId, strip: Option<StripId>) {
        if self.exec(Command::SetTrackStrip { id: track, strip }) {
            self.selected_strip = strip;
        }
    }

    pub fn select_track(&mut self, id: TrackId) {
        self.inspector.follow(views::inspector::Subject::Track(id));
        self.last_selection = crate::clipboard::SelKind::Track;
        if self.selected_track != Some(id) {
            for ev in self.keyboard.release_all() {
                self.apply_key_event(ev);
            }
            self.selected_track = Some(id);
            self.selected_strip = self.project().track(id).and_then(|t| t.strip);
            // In pattern mode, the track's clip in the pattern playing, or none: choosing a
            // channel never changes the pattern (FL keeps it until another is chosen; review
            // 2: its first clip elsewhere made the playhead jump there).
            let in_pattern = self.topbar.pattern.region().map(|r| r.clip_of(id));
            self.selected_clip = match in_pattern {
                Some(clip) => clip,
                None => self
                    .project()
                    .track(id)
                    .and_then(|t| t.clips.first().map(|c| c.id)),
            };
            self.selected_clips = match (self.selected_track, self.selected_clip) {
                (Some(t), Some(c)) => vec![(t, c)],
                _ => Vec::new(),
            };
            self.selected_notes.clear();
        }
    }

    pub fn select_clip(&mut self, track: TrackId, clip: ClipId) {
        self.select_track(track);
        self.inspector
            .follow(views::inspector::Subject::Clip(track, clip));
        self.selected_clips = vec![(track, clip)];
        self.last_selection = crate::clipboard::SelKind::Clips;
        if self.selected_clip != Some(clip) {
            self.selected_clip = Some(clip);
            self.selected_notes.clear();
        }
        let view = self
            .project()
            .track(track)
            .and_then(|t| t.clip(clip))
            .map(|c| {
                // Centre the view on the clip's notes, and open on the *window* rather than on
                // content tick zero: a clip that has been trimmed or slipped has its music
                // somewhere else in the content, and empty grid would look like it had gone.
                let pitches = c.notes.iter().fold(None, |acc: Option<(u8, u8)>, n| {
                    Some(acc.map_or((n.pitch, n.pitch), |(l, h)| {
                        (l.min(n.pitch), h.max(n.pitch))
                    }))
                });
                (pitches, c.content_start().as_beats_f64() as f32)
            });
        if let Some((pitches, scroll)) = view {
            // Centre the *rows*, not the pitches: on a kit the two are different numbers,
            // and a kit with twelve pads scrolled to "pitch 60" would show empty grid.
            let axis = self.note_axis();
            if let Some((lo, hi)) = pitches {
                let rows = axis.len() as f32;
                let mid = match (axis.lane_of(lo), axis.lane_of(hi)) {
                    (Some(a), Some(b)) => (a + b) as f32 / 2.0,
                    _ => rows * 0.5,
                };
                let half = if axis.pads() { rows * 0.5 } else { 14.0 };
                self.piano_roll.top_lane = (mid + half + 1.0).clamp(1.0, rows);
            }
            self.piano_roll.scroll_beats = scroll;
        }
    }

    /// The vertical axis of the clip the piano roll is editing.
    ///
    /// Rebuilt on demand rather than cached: it is a handful of entries, and a cached copy
    /// would be one more thing that can be stale the frame after a pad is renamed. Every
    /// vertical operation asks for it, so there is exactly one answer to "what is above
    /// this note".
    pub fn note_axis(&self) -> views::piano_roll::Axis {
        let Some((t, c)) = self.selected_track.zip(self.selected_clip) else {
            return views::piano_roll::Axis::default();
        };
        // fix-ui (review B-H1): the screen's axis (the drum grid's rows, the key's fold),
        // so an arrow key moves a note to the row drawn above it.
        views::piano_roll::axis_for(self, t, c)
    }

    pub fn select_all_notes(&mut self) {
        if let (Some(t), Some(c)) = (self.selected_track, self.selected_clip) {
            if let Some(clip) = self.project().track(t).and_then(|t| t.clip(c)) {
                self.selected_notes = clip.notes.iter().map(|n| n.id).collect();
            }
        }
    }

    pub fn delete_selection(&mut self) {
        if let (Some(t), Some(c)) = (self.selected_track, self.selected_clip) {
            if !self.selected_notes.is_empty() {
                let ids = std::mem::take(&mut self.selected_notes);
                self.exec(Command::RemoveNotes {
                    track: t,
                    clip: c,
                    ids,
                });
            }
        }
    }

    pub fn quantize_selection(&mut self) {
        let (Some(t), Some(c)) = (self.selected_track, self.selected_clip) else {
            return;
        };
        let Some(clip) = self.project().track(t).and_then(|t| t.clip(c)) else {
            return;
        };
        let grid = self.piano_roll.grid;
        let targets: Vec<cantus_core::NoteId> = if self.selected_notes.is_empty() {
            clip.notes.iter().map(|n| n.id).collect()
        } else {
            self.selected_notes.clone()
        };
        let notes: Vec<_> = clip
            .notes
            .iter()
            .filter(|n| targets.contains(&n.id))
            .map(|n| cantus_core::Note {
                start: crate::views::bars::snap_content(
                    self.project(),
                    n.start,
                    grid,
                    clip.start - clip.offset,
                ),
                ..n.clone()
            })
            .filter(|n| clip.note(n.id).map(|o| o.start != n.start).unwrap_or(false))
            .collect();
        if !notes.is_empty() {
            self.exec(Command::Batch {
                label_key: "cmd.quantize".into(),
                commands: vec![Command::SetNotes {
                    track: t,
                    clip: c,
                    notes,
                }],
            });
        }
    }

    // ---- tracks & clips -------------------------------------------------------------

    pub fn add_track(&mut self) {
        let n = self.project().tracks.len() + 1;
        let track = self.bus.new_track(tf("track.new_name", &[("n", &n)]));
        let id = track.id;
        let index = self.project().tracks.len();
        if self.exec(Command::InsertTrack {
            index,
            track: Box::new(track),
        }) {
            self.select_track(id);
        }
    }

    pub fn delete_track(&mut self, id: TrackId) {
        // r37:drums — a kit's pad strips and chains go with its track: the bus does it.
        if self.exec(Command::RemoveTrack { id }) {
            self.validate_selection();
        }
    }

    pub fn create_clip(&mut self, track: TrackId, start: Ticks, length: Ticks) {
        let clip = self.bus.new_clip(t("clip.new"), start, length);
        let id = clip.id;
        if self.exec(Command::InsertClip {
            track,
            clip: Box::new(clip),
        }) {
            self.select_clip(track, id);
        }
    }

    pub fn delete_clip(&mut self, track: TrackId, clip: ClipId) {
        if self.exec(Command::RemoveClip { track, clip }) {
            self.validate_selection();
        }
    }

    // ---- clip selection and editing --------------------------------------------------

    /// The clips an arrangement-wide operation acts on.
    pub fn clip_selection(&self) -> Vec<ClipRef> {
        if !self.selected_clips.is_empty() {
            return self.selected_clips.clone();
        }
        match (self.selected_track, self.selected_clip) {
            (Some(t), Some(c)) => vec![(t, c)],
            _ => Vec::new(),
        }
    }

    /// Ctrl+click: add the clip to the selection, or take it out again.
    pub fn toggle_clip_selection(&mut self, track: TrackId, clip: ClipId) {
        self.last_selection = crate::clipboard::SelKind::Clips;
        if let Some(i) = self.selected_clips.iter().position(|r| *r == (track, clip)) {
            self.selected_clips.remove(i);
            // The piano roll cannot edit a clip that is no longer selected; hand it
            // whatever is still selected rather than leaving it showing a ghost.
            if self.selected_clip == Some(clip) {
                if let Some((t, c)) = self.selected_clips.first().copied() {
                    self.selected_track = Some(t);
                    self.selected_clip = Some(c);
                }
                self.selected_notes.clear();
            }
        } else {
            self.selected_clips.push((track, clip));
            self.selected_track = Some(track);
            self.selected_clip = Some(clip);
            self.selected_notes.clear();
        }
    }

    /// Replace the whole clip selection — what a marquee ends with.
    pub fn set_clip_selection(&mut self, clips: Vec<ClipRef>) {
        self.selected_clips = clips;
        self.last_selection = crate::clipboard::SelKind::Clips;
        if let Some((t, c)) = self.selected_clips.first().copied() {
            self.selected_track = Some(t);
            if self.selected_clip != Some(c) {
                self.selected_clip = Some(c);
                self.selected_notes.clear();
            }
        }
    }

    /// Set the time selection, normalising the ends and dropping an empty range.
    ///
    /// An empty selection is `None`, never `Some(t, t)`: every operation that hangs off
    /// this has to answer "is there a selection", and a zero-length one that answers yes
    /// is a bug in every one of them at once.
    pub fn set_time_selection(&mut self, from: Ticks, to: Ticks) {
        let (a, b) = if from <= to { (from, to) } else { (to, from) };
        let a = a.max(Ticks::ZERO);
        self.time_selection = (b > a).then_some((a, b));
        self.last_selection = crate::clipboard::SelKind::Time;
    }

    pub fn clear_time_selection(&mut self) {
        self.time_selection = None;
        self.last_selection = crate::clipboard::SelKind::Clips;
    }

    /// Put the loop brace on the time selection and switch looping on.
    ///
    /// Both, not one: a loop region you have to remember to enable separately is the sort
    /// of two-step that gets blamed on the transport.
    pub fn loop_to_selection(&mut self) {
        let Some((from, to)) = self.time_selection else {
            return;
        };
        self.exec(Command::Batch {
            label_key: "cmd.loop_to_selection".into(),
            commands: vec![
                Command::SetLoopRegion {
                    region: Some(cantus_core::LoopRegion {
                        start: from,
                        end: to,
                    }),
                },
                Command::SetLoopEnabled { enabled: true },
            ],
        });
    }

    /// Fit the time selection to the arrangement's width.
    ///
    /// A view change, so it is not a command and does not undo — nothing about the piece
    /// changed. A little margin on each side, because a selection whose edges are exactly
    /// on the edges of the window cannot be grabbed.
    pub fn zoom_to_selection(&mut self) {
        let Some((from, to)) = self.time_selection else {
            return;
        };
        let Some(geo) = self.arrangement.geometry() else {
            return;
        };
        let width = geo.width;
        let beats = (to - from).as_beats_f64() as f32;
        if beats <= 0.0 || width <= 0.0 {
            return;
        }
        let margin = 0.92;
        self.arrangement.px_per_beat = (width * margin / beats).clamp(2.0, 400.0);
        let visible = width / self.arrangement.px_per_beat;
        let centre = (from.as_beats_f64() as f32 + to.as_beats_f64() as f32) * 0.5;
        self.arrangement.scroll_beats = (centre - visible * 0.5).max(0.0);
    }

    /// Give every track the same height. The divider is for aiming; this is for agreeing.
    pub fn set_all_track_heights(&mut self, height: f32) {
        let commands: Vec<Command> = self
            .project()
            .tracks
            .iter()
            .filter(|t| (t.height() - height).abs() > 0.001)
            .map(|t| Command::SetTrackHeight { id: t.id, height })
            .collect();
        if commands.is_empty() {
            return;
        }
        self.exec(Command::Batch {
            label_key: "cmd.set_track_height".into(),
            commands,
        });
    }

    /// Move the selection one track up or down the list.
    pub fn step_track(&mut self, delta: i32) {
        let tracks = self.project().tracks.len();
        if tracks == 0 {
            return;
        }
        let current = self
            .selected_track
            .and_then(|id| self.project().track_index(id))
            .map(|i| i as i32)
            .unwrap_or(if delta > 0 { -1 } else { tracks as i32 });
        let next = (current + delta).clamp(0, tracks as i32 - 1) as usize;
        let id = self.project().tracks[next].id;
        self.select_track(id);
    }

    pub fn clear_clip_selection(&mut self) {
        self.selected_clips.clear();
    }

    /// Move the mixer's selection one strip left or right along the desk.
    pub fn step_strip(&mut self, delta: i32) {
        let strips: Vec<StripId> = self.project().strips.iter().map(|s| s.id).collect();
        if strips.is_empty() {
            return;
        }
        let current = self
            .selected_strip
            .and_then(|id| strips.iter().position(|s| *s == id))
            .map(|i| i as i32)
            .unwrap_or(if delta > 0 { -1 } else { strips.len() as i32 });
        let next = (current + delta).clamp(0, strips.len() as i32 - 1) as usize;
        self.select_strip(strips[next]);
        self.focus = EditFocus::Mixer;
    }

    /// Show or hide an area of the workspace (F5, F6, F7, F9, I).
    pub fn toggle_pane(&mut self, pane: Pane) {
        // Wherever it lives (ADR 0148 §3): F9 on a mixer in a window of its own hides it
        // there, and brings it back there.
        self.toggle_pane_anywhere(pane);
        if let Some(c) = pane.central() {
            if self.pane_visible(pane) {
                self.central = c;
            }
        }
    }

    /// Bring an area to the front if it is not on screen. Safe from inside a tab (the
    /// dock is checked out while its tabs draw): the request is kept and applied once the
    /// dock is drawn (`views::workspace_frame::show`).
    pub fn show_pane(&mut self, pane: Pane) {
        if !self.panes_wanted.contains(&pane) {
            self.panes_wanted.push(pane);
        }
    }

    /// Apply [`Self::show_pane`]'s requests (after the dock is drawn).
    pub(crate) fn apply_wanted_panes(&mut self) {
        for pane in std::mem::take(&mut self.panes_wanted) {
            if !self.pane_visible(pane) {
                self.toggle_pane(pane);
            }
        }
        if let Some(pane) = self.pane_focus_wanted.take() {
            let d = self.dock_of(pane).unwrap_or(crate::windows::Dock::Main);
            if self.dock(d).is_folded(pane) {
                self.dock_mut(d).unfold(pane);
            }
            self.reveal_pane(pane);
            self.follow_area_focus(pane);
        }
    }

    /// *Show in the arrangement* (round 39, the inspector's Automation): the track's
    /// automation lanes opened, the arrangement scrolled to the track and brought forward
    /// with the keys' focus. Opening the lanes is one undo step; nothing when they are open.
    pub fn show_automation_in_arrangement(&mut self, track: cantus_core::TrackId) {
        let Some(t) = self.project().track(track) else {
            return;
        };
        if !t.automation_open {
            self.exec(cantus_core::Command::SetTrackAutomationOpen {
                id: track,
                open: true,
            });
        }
        self.arrangement.reveal = Some(track);
        self.show_pane(crate::views::workspace::Pane::Arrangement);
        self.pane_focus_wanted = Some(crate::views::workspace::Pane::Arrangement);
        self.focus = EditFocus::Arrangement;
    }

    /// "Pick an element": turn the eyedropper on or off (ADR 0024 §2). While it is on,
    /// clicking anything selects it and opens its colours in the appearance page.
    pub fn toggle_pick(&mut self) {
        self.appearance_page.picking = !self.appearance_page.picking;
        if let Some(ctx) = &self.theme_ctx {
            crate::kit::inspect::set_enabled(ctx, self.appearance_page.picking);
        }
    }

    /// Shift+F10 outside the mixer (round 39, ADR 0110): while the arrangement is being
    /// edited, the selected clip's menu, else the selected track's; in another area, its
    /// tab's menu.
    pub fn open_context_menu_by_key(&mut self) {
        let Some(ctx) = self.theme_ctx.clone() else {
            return;
        };
        // The editors take turns by the edit focus (a click in one, Ctrl+F6); the other
        // areas by the dock's.
        let area = self.workspace.focused_area().unwrap_or(Pane::Arrangement);
        let editor = matches!(
            area,
            Pane::Arrangement | Pane::Mixer | Pane::PianoRoll | Pane::ChannelRack
        );
        if editor && self.focus == EditFocus::Arrangement {
            let clip = self.clip_selection().first().copied();
            if let Some((t, c)) = clip {
                crate::menu_keys::want(&ctx, crate::menu_keys::Wanted::Clip(t, c));
            } else if let Some(t) = self.selected_track {
                crate::menu_keys::want(&ctx, crate::menu_keys::Wanted::Track(t));
            }
        } else {
            self.workspace.open_tab_menu(area);
        }
    }

    /// The keys' focus follows the area the keyboard moved to (round 39, ADR 0110): the
    /// arrows and M / S act where the focused tab is lit.
    pub fn follow_area_focus(&mut self, pane: Pane) {
        // r51:conductor — the score's keys go with it; the staff under the roll is the roll's.
        let staff = pane == Pane::PianoRoll && self.score.place == views::score_view::Place::Split;
        if pane != Pane::Score && !staff {
            self.score.let_go();
        }
        match pane {
            Pane::Arrangement => self.focus = EditFocus::Arrangement,
            Pane::PianoRoll | Pane::ChannelRack => self.focus = EditFocus::PianoRoll,
            Pane::Mixer => self.focus = EditFocus::Mixer,
            _ => {}
        }
    }

    pub fn focus_arrangement(&mut self) {
        self.score.let_go(); // r51:conductor
        self.focus = EditFocus::Arrangement;
    }

    pub fn focus_piano_roll(&mut self) {
        // r51:conductor — a press on the staff under the roll is one on the roll too.
        if self.score.place != views::score_view::Place::Split {
            self.score.let_go();
        }
        self.focus = EditFocus::PianoRoll;
    }

    /// Whether an edit command should act on clips rather than on notes.
    ///
    /// Editing in the arrangement and then pressing Delete must delete the clip; editing
    /// in the piano roll and pressing Delete must delete the notes. Nothing else about
    /// the two selections tells them apart — both are usually non-empty — so the rule is
    /// simply which one the user touched last.
    pub fn editing_clips(&self) -> bool {
        self.focus == EditFocus::Arrangement && !self.clip_selection().is_empty()
    }

    pub fn select_all_clips(&mut self) {
        let all: Vec<ClipRef> = self
            .project()
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.id)))
            .collect();
        self.set_clip_selection(all);
    }

    /// One arrow-key press: clips or notes, by the grid or by the bar.
    fn nudge(&mut self, direction: i64, by_bar: bool) {
        // By a bar: the bar the selection begins in, through the metre changes (review 2:
        // the bar at the playhead put a clip off its bar lines) — the earliest item moves
        // to the same place a bar on, the rest keep their spacing.
        let p = self.project();
        let bar_from = |from: Ticks| crate::views::bars::add_bars(p, from, direction) - from;
        // r51:conductor — the notes selected on the score, whatever clips they are in.
        if self.score_moves() {
            let step = if by_bar || self.piano_roll.grid == crate::views::bars::BAR_GRID {
                bar_from(self.score_first().unwrap_or(self.engine.position()))
            } else {
                Ticks(self.piano_roll.grid.0 * direction)
            };
            self.score_nudge(step);
        } else if self.editing_clips() {
            // The *Bar* grid steps a bar of the metre too (review 5).
            let step = if by_bar || self.arrangement.grid == crate::views::bars::BAR_GRID {
                let first = self
                    .clip_selection()
                    .iter()
                    .filter_map(|r| clips::clip_of(p, *r).map(|c| c.start))
                    .min()
                    .unwrap_or(self.engine.position());
                bar_from(first)
            } else {
                Ticks(self.arrangement.grid.0 * direction)
            };
            self.nudge_clips(step);
        } else {
            let step = if by_bar || self.piano_roll.grid == crate::views::bars::BAR_GRID {
                let first = self.selected_note_values().and_then(|(t, c, sel)| {
                    let clip = p.track(t)?.clip(c)?;
                    let n = sel.iter().map(|n| n.start).min()?;
                    Some(clip.start - clip.offset + n)
                });
                bar_from(first.unwrap_or(self.engine.position()))
            } else {
                Ticks(self.piano_roll.grid.0 * direction)
            };
            self.nudge_selection(step);
        }
    }

    /// Run a batch, and select what it produced. Nothing happens if the batch is empty:
    /// an edit that changes nothing must not land in the undo history.
    pub(crate) fn exec_clip_batch(
        &mut self,
        label: &str,
        commands: Vec<Command>,
        select: Vec<ClipRef>,
    ) -> bool {
        if commands.is_empty() {
            return false;
        }
        let ok = self.exec(Command::Batch {
            label_key: label.to_string(),
            commands,
        });
        if ok && !select.is_empty() {
            self.set_clip_selection(select);
        }
        self.validate_selection();
        ok
    }

    /// Run `f` with the project and a source of fresh ids.
    ///
    /// A clip operation has to read the project *while* it allocates ids for the clips and
    /// notes it is about to build, and `CommandBus::alloc_id` borrows the bus. So the ids
    /// are taken from the project's counter directly and the bus is told afterwards
    /// ([`CommandBus::reserve_ids`]).
    pub(crate) fn with_ids<R>(&mut self, f: impl FnOnce(&Project, clips::Ids) -> R) -> R {
        let mut next = self.bus.project().next_id;
        let out = {
            let project = self.bus.project();
            let mut alloc = || {
                let id = next;
                next += 1;
                id
            };
            f(project, &mut alloc)
        };
        self.bus.reserve_ids(next);
        out
    }

    /// Split every selected clip the playhead runs through. Clips it misses are left
    /// alone rather than refused: cutting a whole track at a bar line is one gesture.
    pub fn split_clips_at_playhead(&mut self) {
        let at = self.engine.position();
        let sel = self.clip_selection();
        let (commands, select) = self.with_ids(|project, ids| {
            let mut commands = Vec::new();
            let mut select = Vec::new();
            for (track, id) in &sel {
                let Some(clip) = clips::clip_of(project, (*track, *id)) else {
                    continue;
                };
                select.push((*track, *id));
                let Some(cmds) = clips::split(project, *track, clip, at, ids) else {
                    continue;
                };
                for c in &cmds {
                    if let Command::InsertClip { clip, .. } = c {
                        select.push((*track, clip.id));
                    }
                }
                commands.extend(cmds);
            }
            (commands, select)
        });
        self.exec_clip_batch("cmd.split_clip", commands, select);
    }

    /// Glue the selected clips together, one track at a time. Clips on different tracks
    /// are separate pieces of music and are glued separately, not merged into one.
    pub fn glue_clips(&mut self) {
        let sel = self.clip_selection();
        let mut tracks: Vec<TrackId> = sel.iter().map(|r| r.0).collect();
        tracks.sort_by_key(|t| t.0);
        tracks.dedup();
        // r31 midi (ADR 0069): pieces that play differently (baked and not, other grooves)
        // are not glued — said, not silently skipped.
        // Only where the glue is a glue of notes: a selection holding audio or automation
        // takes their own paths (`clips::glue_any`) and is refused for their own reasons.
        let differ = tracks.iter().any(|tr| {
            self.project().track(*tr).is_some_and(|t| {
                let on: Vec<&Clip> = t
                    .clips
                    .iter()
                    .filter(|c| sel.contains(&(*tr, c.id)))
                    .collect();
                let notes = on
                    .iter()
                    .all(|c| c.audio.is_none() && c.automation.is_none());
                notes && clips::notes_disagree(&on)
            })
        });
        if differ {
            self.set_error(crate::i18n::t("notefx.glue_differs"));
        }
        let (commands, select) = self.with_ids(|project, ids| {
            let mut commands = Vec::new();
            let mut select = Vec::new();
            for track in tracks {
                let Some(t) = project.track(track) else {
                    continue;
                };
                let on_track: Vec<&Clip> = t
                    .clips
                    .iter()
                    .filter(|c| sel.contains(&(track, c.id)))
                    .collect();
                let keep = on_track
                    .iter()
                    .min_by_key(|c| (c.start, c.id.0))
                    .map(|c| c.id);
                if let Some(cmds) = clips::glue_in(project, track, &on_track, ids) {
                    if let Some(k) = keep {
                        select.push((track, k));
                    }
                    commands.extend(cmds);
                }
            }
            (commands, select)
        });
        self.exec_clip_batch("cmd.glue_clips", commands, select);
    }

    pub fn duplicate_clips(&mut self) {
        let sel = self.clip_selection();
        let link = self.settings.link_copies;
        let (commands, made) =
            self.with_ids(|project, ids| clips::duplicate(project, &sel, link, ids));
        self.exec_clip_batch("cmd.duplicate_clips", commands, made);
    }

    pub fn delete_clip_selection(&mut self) {
        let sel = self.clip_selection();
        let commands: Vec<Command> = sel
            .iter()
            .filter(|r| clips::clip_of(self.bus.project(), **r).is_some())
            .map(|r| Command::RemoveClip {
                track: r.0,
                clip: r.1,
            })
            .collect();
        if commands.is_empty() {
            return;
        }
        self.selected_clips.clear();
        // r40:ripple — with the ripple mode on, what followed each clip closes its gap.
        let cmd = self.rippled_delete(&sel, commands);
        self.exec(cmd);
        self.validate_selection();
    }

    /// Mute or unmute the selection. A mixed selection is muted, not toggled one by one:
    /// one press should leave the selection in a state you can see, not in two.
    pub fn toggle_clip_mute(&mut self) {
        let sel = self.clip_selection();
        let all_muted = !sel.is_empty()
            && sel
                .iter()
                .all(|r| clips::clip_of(self.bus.project(), *r).is_some_and(|c| c.muted));
        let commands = clips::set_mute(self.bus.project(), &sel, !all_muted);
        self.exec_clip_batch("cmd.set_clip_mute", commands, Vec::new());
    }

    pub fn toggle_clip_loop(&mut self) {
        let sel = self.clip_selection();
        let all_looping = !sel.is_empty()
            && sel.iter().all(|r| {
                clips::clip_of(self.bus.project(), *r).is_some_and(|c| c.content_length.is_some())
            });
        let commands = clips::set_loop(self.bus.project(), &sel, !all_looping);
        self.exec_clip_batch("cmd.set_clip_loop", commands, Vec::new());
    }

    /// Step the selection through the track palette, and off the end back to the track's
    /// own colour — so one key both colours a clip and clears it, and there is no state
    /// you can reach and not leave.
    pub fn cycle_clip_color(&mut self) {
        let sel = self.clip_selection();
        let current = sel
            .first()
            .and_then(|r| clips::clip_of(self.bus.project(), *r))
            .and_then(|c| c.color);
        let next = match current {
            None => Some(Color::PALETTE[0]),
            Some(c) => Color::PALETTE
                .iter()
                .position(|p| *p == c)
                .and_then(|i| Color::PALETTE.get(i + 1).copied()),
        };
        self.set_clip_color(next);
    }

    /// Start renaming the first selected clip. The arrangement draws the editor over the
    /// clip itself; this only says which one and with what text.
    pub fn begin_rename_clip(&mut self) {
        if let Some(r) = self.clip_selection().first().copied() {
            if let Some(clip) = clips::clip_of(self.bus.project(), r) {
                let name = clip.name.clone();
                self.arrangement.begin_rename_clip(r, name);
                self.focus_arrangement();
            }
        }
    }

    /// Commit an in-place rename. An empty name means the edit was abandoned (Escape) or
    /// emptied, and a clip with no name at all is worse than the one it had.
    pub fn rename_clip(&mut self, clip: ClipRef, name: String) {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let unchanged = clips::clip_of(self.bus.project(), clip).is_some_and(|c| c.name == name);
        if unchanged {
            return;
        }
        self.exec(Command::SetClipName {
            track: clip.0,
            clip: clip.1,
            name,
        });
    }

    pub fn set_clip_color(&mut self, color: Option<Color>) {
        let sel = self.clip_selection();
        let commands = clips::set_color(self.bus.project(), &sel, color);
        self.exec_clip_batch("cmd.set_clip_color", commands, Vec::new());
    }

    /// Move the selected clips along the timeline by `delta`, snapped by the caller.
    pub fn nudge_clips(&mut self, delta: Ticks) {
        let sel = self.clip_selection();
        let (commands, made) = self.with_ids(|project, ids| {
            clips::transpose_selection(project, &sel, delta, 0, false, false, ids)
        });
        self.exec_clip_batch("cmd.nudge", commands, made);
    }

    /// Apply a finished drag from the arrangement. One batch, one undo step, whatever the
    /// pointer did on the way there.
    pub fn commit_clip_drag(&mut self, anchor: ClipRef, result: ClipDragResult) {
        // Alt-drag of an audio clip's right edge stretches it (round 29, ADR 0061).
        if self.warp_stretch_drag(anchor, result) {
            return;
        }
        let sel = self.clip_selection();
        let link = self.settings.link_copies;
        let (mut commands, made) = self.with_ids(|project, ids| {
            clips::drag_commands(project, &sel, anchor, result, link, ids)
        });
        // fix-ui (reviews A-L4, B-M1): a clip moved or copied onto another track keeps what
        // that track plays; the rest is said.
        // Said only once the edit is made (review N4).
        let from = {
            let mut ts: Vec<TrackId> = sel.iter().map(|(t, _)| *t).collect();
            ts.dedup();
            match ts[..] {
                [t] => self
                    .project()
                    .track(t)
                    .and_then(|t| t.tech_map.as_deref().cloned()),
                _ => None,
            }
        };
        let kept = views::piano_roll::tech::keep_across_tracks(
            self.project(),
            &mut commands,
            from.as_ref(),
        );
        let label = match result {
            ClipDragResult::Move { copy: true, .. } => "cmd.duplicate_clips",
            ClipDragResult::Move { .. } => "cmd.move_clip",
            ClipDragResult::Slip { .. } => "cmd.set_clip_offset",
            _ => "cmd.set_clip_bounds",
        };
        // r40:ripple — with the ripple mode on, what follows a moved or lengthened clip goes
        // with it (ADR 0116 §4).
        if let Some(cmd) = self.rippled_drag(&sel, anchor, result, &commands, label) {
            let ok = self.exec(cmd);
            if ok {
                views::piano_roll::tech::report_kept(self, &kept);
            }
            if ok && !made.is_empty() {
                self.set_clip_selection(made);
            }
            self.validate_selection();
            return;
        }
        if self.exec_clip_batch(label, commands, made) {
            views::piano_roll::tech::report_kept(self, &kept);
        }
    }

    // ---- note editing (shared by tools, menus and shortcuts) ------------------------

    fn selected_clip_notes(&self) -> Option<(TrackId, ClipId, Vec<cantus_core::Note>)> {
        let (t, c) = (self.selected_track?, self.selected_clip?);
        let clip = self.project().track(t)?.clip(c)?;
        Some((t, c, clip.notes.clone()))
    }

    /// Notes to operate on: the selection, or nothing.
    fn selected_note_values(&self) -> Option<(TrackId, ClipId, Vec<cantus_core::Note>)> {
        let (t, c, notes) = self.selected_clip_notes()?;
        let sel: Vec<_> = notes
            .into_iter()
            .filter(|n| self.selected_notes.contains(&n.id))
            .collect();
        if sel.is_empty() {
            None
        } else {
            Some((t, c, sel))
        }
    }

    /// Remove notes; with a merge key consecutive erases form one undo step (eraser drag).
    pub fn erase_notes(&mut self, ids: Vec<cantus_core::NoteId>, merge: Option<MergeKey>) {
        let (Some(t), Some(c)) = (self.selected_track, self.selected_clip) else {
            return;
        };
        let ids: Vec<_> = {
            let Some(clip) = self.project().track(t).and_then(|tr| tr.clip(c)) else {
                return;
            };
            ids.into_iter()
                .filter(|id| clip.note(*id).is_some())
                .collect()
        };
        if ids.is_empty() {
            return;
        }
        self.selected_notes.retain(|n| !ids.contains(n));
        let cmd = Command::Batch {
            label_key: "cmd.erase".into(),
            commands: vec![Command::RemoveNotes {
                track: t,
                clip: c,
                ids,
            }],
        };
        match merge {
            Some(key) => {
                self.exec_merging(cmd, key);
            }
            None => {
                self.exec(cmd);
            }
        }
    }

    pub fn toggle_mute_notes(&mut self, ids: Vec<cantus_core::NoteId>) {
        let Some((t, c, notes)) = self.selected_clip_notes() else {
            return;
        };
        let targets: Vec<_> = notes.into_iter().filter(|n| ids.contains(&n.id)).collect();
        if targets.is_empty() {
            return;
        }
        // If any is unmuted, mute all; otherwise unmute all.
        let mute = targets.iter().any(|n| !n.muted);
        let notes = targets
            .into_iter()
            .map(|n| cantus_core::Note { muted: mute, ..n })
            .collect();
        self.exec(Command::Batch {
            label_key: "cmd.mute_notes".into(),
            commands: vec![Command::SetNotes {
                track: t,
                clip: c,
                notes,
            }],
        });
    }

    /// Split every note that spans `tick` (clip-relative) into two. Returns how many.
    pub fn slice_at(&mut self, tick: Ticks) -> usize {
        let Some((t, c, notes)) = self.selected_clip_notes() else {
            return 0;
        };
        let only_selected = !self.selected_notes.is_empty()
            && notes
                .iter()
                .any(|n| self.selected_notes.contains(&n.id) && n.start < tick && n.end() > tick);
        let mut shortened = Vec::new();
        let mut tails = Vec::new();
        for n in notes {
            if n.start < tick
                && n.end() > tick
                && (!only_selected || self.selected_notes.contains(&n.id))
            {
                let tail = self.bus.new_note(tick, n.end() - tick, n.pitch, n.velocity);
                // Each half keeps the expression it sounded (ADR 0080). // r33:mpe
                let (left, right) = cantus_core::model::note_expr::ops::split(
                    n.expr.as_deref(),
                    (tick - n.start).0,
                ); // r33:mpe
                tails.push(cantus_core::Note {
                    muted: n.muted,
                    expr: right,        // r33:mpe
                    release: n.release, // the note's own end (r42 fix2-model, review 6)
                    tech: n.tech,       // both halves keep it (r45:roll)
                    step: n.step,       // and these (r48:motor)
                    ..tail
                });
                shortened.push(cantus_core::Note {
                    length: tick - n.start,
                    expr: left, // r33:mpe
                    ..n
                });
            }
        }
        let count = tails.len();
        if count == 0 {
            return 0;
        }
        self.exec(Command::Batch {
            label_key: "cmd.slice".into(),
            commands: vec![
                Command::SetNotes {
                    track: t,
                    clip: c,
                    notes: shortened,
                },
                Command::InsertNotes {
                    track: t,
                    clip: c,
                    notes: tails,
                },
            ],
        });
        count
    }

    /// Move the selection in time (negative = earlier). Never before the clip start.
    pub fn nudge_selection(&mut self, delta: Ticks) {
        let Some((t, c, sel)) = self.selected_note_values() else {
            return;
        };
        let min_start = sel.iter().map(|n| n.start).min().unwrap_or(Ticks::ZERO);
        let delta = delta.max(-min_start);
        if delta == Ticks::ZERO {
            return;
        }
        let notes = sel
            .into_iter()
            .map(|n| cantus_core::Note {
                start: n.start + delta,
                ..n
            })
            .collect();
        self.exec(Command::Batch {
            label_key: "cmd.nudge".into(),
            commands: vec![Command::SetNotes {
                track: t,
                clip: c,
                notes,
            }],
        });
    }

    /// Move the selection up or down the editor's vertical axis.
    ///
    /// `semitones` is what it says on a keyboard. On a **kit** it is rows: ±1 is the next
    /// pad and ±12 — the octave keys — is four pads, which is a row of a 4×4 pad grid.
    /// Neither "a semitone" nor "an octave" names anything on a drum kit, and a key that
    /// silently did nothing would be worse than one that moves by the unit the layout
    /// actually has.
    pub fn transpose_selection(&mut self, semitones: i32) {
        // r51:conductor — over several clips the selection is the score's.
        if self.score_spans() {
            return self.score_transpose(semitones);
        }
        let Some((t, c, sel)) = self.selected_note_values() else {
            return;
        };
        let axis = self.note_axis();
        if axis.pads() {
            let rows = if semitones.abs() >= 12 {
                semitones.signum() * 4
            } else {
                semitones
            };
            // Refuse the whole move rather than piling the selection up against an end
            // stop: a transpose that squashed three pads onto one would not be undoable
            // by transposing back.
            if sel
                .iter()
                .any(|n| axis.moved(n.pitch, rows) == n.pitch && rows != 0)
            {
                return;
            }
            let notes: Vec<_> = sel
                .into_iter()
                .map(|n| cantus_core::Note {
                    pitch: axis.moved(n.pitch, rows),
                    ..n
                })
                .collect();
            if let Some(first) = notes.first() {
                self.audition(t, first.pitch);
            }
            self.exec(Command::Batch {
                label_key: "cmd.transpose".into(),
                commands: vec![Command::SetNotes {
                    track: t,
                    clip: c,
                    notes,
                }],
            });
            return;
        }
        if sel
            .iter()
            .any(|n| !(0..=127).contains(&(n.pitch as i32 + semitones)))
        {
            return;
        }
        // r31 midi: in the key, two notes that would land on one are not moved (ADR 0069).
        if crate::notefx_ui::squashes(self.project(), &self.notefx, &sel, semitones) {
            return;
        }
        let notes: Vec<_> = sel
            .into_iter()
            .map(|n| cantus_core::Note {
                // r31 midi: by the key's degrees while Snap to scale is on (ADR 0069).
                pitch: crate::notefx_ui::transpose(
                    self.project(),
                    &self.notefx,
                    n.pitch,
                    semitones,
                ),
                ..n
            })
            .collect();
        if let Some(first) = notes.first() {
            self.audition(t, first.pitch);
        }
        self.exec(Command::Batch {
            label_key: "cmd.transpose".into(),
            commands: vec![Command::SetNotes {
                track: t,
                clip: c,
                notes,
            }],
        });
    }

    /// Copy the selection right after itself (FL Ctrl+B / Live Ctrl+D). The offset is the
    /// selection's span rounded up to the grid, so repeated presses tile cleanly.
    pub fn duplicate_selection(&mut self) {
        let Some((t, c, sel)) = self.selected_note_values() else {
            return;
        };
        let start = sel.iter().map(|n| n.start).min().unwrap_or(Ticks::ZERO);
        let end = sel.iter().map(|n| n.end()).max().unwrap_or(Ticks::ZERO);
        let clip = self.project().track(t).and_then(|tr| tr.clip(c));
        let to_tl = clip.map_or(Ticks::ZERO, |clip| clip.start - clip.offset);
        let offset = self.copies_offset(to_tl + start, end - start);
        let (commands, ids) = self.copies_after(t, c, &sel, offset);
        if self.exec(Command::Batch {
            label_key: "cmd.duplicate".into(),
            commands,
        }) {
            self.selected_notes = ids;
        }
    }

    /// How far after notes that begin at `from` on the timeline and last `span` their copies
    /// go: `span` rounded up to the grid.
    pub(crate) fn copies_offset(&self, from: Ticks, span: Ticks) -> Ticks {
        let grid = self.piano_roll.grid;
        if grid == crate::views::bars::BAR_GRID {
            // Whole bars of the metre where the notes are, through its changes (review 5):
            // the fewest that hold the span, the copy at the same place in its bar.
            let p = self.project();
            let mut k = 1;
            loop {
                let o = crate::views::bars::add_bars(p, from, k) - from;
                if o >= span || k >= 4096 {
                    break o;
                }
                k += 1;
            }
        } else {
            Ticks(((span.0 + grid.0 - 1) / grid.0).max(1) * grid.0)
        }
    }

    /// The commands that copy `sel`, notes of a clip, `offset` later in it, and the copies.
    pub(crate) fn copies_after(
        &mut self,
        t: TrackId,
        c: ClipId,
        sel: &[cantus_core::Note],
        offset: Ticks,
    ) -> (Vec<Command>, Vec<cantus_core::NoteId>) {
        let end = sel.iter().map(|n| n.end()).max().unwrap_or(Ticks::ZERO);
        let copies: Vec<_> = sel
            .iter()
            .map(|n| {
                let mut m = self
                    .bus
                    .new_note(n.start + offset, n.length, n.pitch, n.velocity);
                m.muted = n.muted;
                // A copy plays as its note does: its expression, release and articulation
                // (r42 fix2-model, review 6).
                m.release = n.release;
                m.expr = n.expr.clone();
                m.tech = n.tech; // r45:roll
                m.step = n.step; // r48:motor
                m
            })
            .collect();
        let ids = copies.iter().map(|n| n.id).collect();
        let mut commands = vec![Command::InsertNotes {
            track: t,
            clip: c,
            notes: copies,
        }];
        // Grow the clip if the copies run past its end.
        if let Some(clip) = self.project().track(t).and_then(|tr| tr.clip(c)) {
            if clip.content_end() < end + offset {
                commands.insert(
                    0,
                    Command::SetClipBounds {
                        track: t,
                        clip: c,
                        start: clip.start,
                        length: end + offset - clip.offset,
                    },
                );
            }
        }
        // ...and the copies of a linked clip that showed what it showed (ADR 0037).
        let follow = cantus_core::links::follow_window(self.project(), (t, c), &commands);
        commands.extend(follow);
        (commands, ids)
    }

    // ---- appearance -----------------------------------------------------------------

    /// Show the appearance file in the OS file manager so the user can edit it.
    pub fn reveal_theme_file(&mut self) {
        let path = self.appearance_path.clone();
        if !path.exists() {
            self.store_appearance();
        }
        match reveal(&path) {
            Ok(_) => self.set_status(tf("status.theme_file", &[("path", &path.display())])),
            Err(e) => self.set_error(e.to_string()),
        }
    }

    pub fn reveal_keymap_file(&mut self) {
        let path = self.keymap_path.clone();
        match reveal(&path) {
            Ok(_) => self.set_status(tf("status.theme_file", &[("path", &path.display())])),
            Err(e) => self.set_error(e.to_string()),
        }
    }

    /// The appearance file changed on disk, or the system went dark or light: show it.
    fn poll_appearance(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.appearance_watch.poll() {
            match result {
                Ok(a) => {
                    self.appearance = a;
                    self.apply_appearance();
                }
                Err(e) => self.set_error(tf("status.theme_error", &[("error", &e)])),
            }
        }
        if self.appearance.mode == crate::kit::appearance::Mode::System
            && views::appearance_file::system_dark(ctx) != self.appearance_page.system_dark
        {
            self.apply_appearance();
        }
    }

    // ---- effects --------------------------------------------------------------------

    /// Add an insert to the end of a strip's chain.
    pub fn add_effect(&mut self, strip: StripId, kind: EffectKind) {
        let slot = self.new_insert(kind);
        let index = self
            .project()
            .effects_of(strip)
            .map(|e| e.len())
            .unwrap_or(0);
        self.exec(Command::InsertEffect {
            strip,
            index,
            slot: Box::new(slot),
        });
    }

    pub fn remove_effect(&mut self, strip: StripId, effect: EffectId) {
        self.exec(Command::RemoveEffect { strip, effect });
    }

    // ---- recording ------------------------------------------------------------------
    // Arming, inputs, the record options and a pass from start to end are in
    // `record_session` (ADR 0025).

    fn sync_live_track(&mut self) {
        if self.live_track_sent != Some(self.selected_track) {
            self.live_track_sent = Some(self.selected_track);
            self.engine.set_live_track(self.selected_track);
        }
    }

    // ---- transport ------------------------------------------------------------------

    pub fn toggle_play(&mut self) {
        if self.engine.is_playing() {
            if self.is_recording() {
                self.stop_recording();
            }
            self.stop_transport();
        } else {
            self.start_playback();
        }
    }

    pub fn stop(&mut self) {
        self.stop_groove_preview(); // r46:grooves — the transport's Stop stops a groove heard
        if self.is_recording() {
            self.stop_recording();
        }
        if self.engine.is_playing() {
            self.stop_transport();
        } else {
            self.seek(Ticks::ZERO);
        }
    }

    pub fn seek(&mut self, tick: Ticks) {
        self.engine.seek(tick.max(Ticks::ZERO));
    }

    /// Short preview of a pitch on a track (note drawn / moved).
    pub fn audition(&mut self, track: TrackId, pitch: u8) {
        self.engine.note_on(track, pitch, 96);
        self.auditions.push((track, pitch, Instant::now()));
    }

    /// r51:conductor — sound these notes together (a move on the score). What a track of
    /// theirs was still sounding stops first, so a key held down plays each step and piles
    /// nothing up.
    pub fn audition_together(&mut self, notes: &[(TrackId, u8)]) {
        let mut i = 0;
        while i < self.auditions.len() {
            if notes.iter().any(|(t, _)| *t == self.auditions[i].0) {
                let (track, pitch, _) = self.auditions.remove(i);
                self.engine.note_off(track, pitch);
            } else {
                i += 1;
            }
        }
        for (track, pitch) in notes {
            self.audition(*track, *pitch);
        }
    }

    /// r39:el-views — the pitches a click on the keyboard is sounding on `track` now, as
    /// a 128-bit set (the piano roll lights those keys).
    pub fn auditioned(&self, track: TrackId) -> u128 {
        self.auditions
            .iter()
            .filter(|(t, p, _)| *t == track && *p < 128)
            .fold(0, |set, (_, p, _)| set | 1u128 << *p)
    }

    pub(crate) fn apply_key_event(&mut self, ev: KeyEvent) {
        let Some(track) = self.selected_track else {
            return;
        };
        match ev {
            KeyEvent::On(p) => self.engine.note_on(track, p, self.keyboard.velocity),
            KeyEvent::Off(p) => self.engine.note_off(track, p),
        }
    }

    // ---- files ----------------------------------------------------------------------

    pub fn new_project(&mut self) {
        self.replace_project(self.new_in_the_look(welcome_project())); // r51:theme
    }

    /// Put `project` on the bus in the open one's place: the one way every replacement
    /// goes (New, a template, a demo, Open, a recovery). A recording and a write pass in
    /// progress belong to the project they rode, so they end into it first (the reviews of
    /// round 31: a pass finished into the next song); then the transport stops.
    pub(crate) fn reset_bus_to(&mut self, project: Project) {
        crate::editor::close(self); // r36:editor — another project: the window on this one's take closes
        self.close_preset_browser(); // r37:library — and the preset browser, its render cancelled
        self.end_passes();
        self.before_other_project(); // r41:ids
        self.stop_transport();
        self.bus.reset(project);
        // r41:ids — the old project is gone and the new one's ids start again from 1
        // (BACKLOG §1): every plug-in instance is let go, nothing parked for an id, and
        // what the engine holds is forgotten — the next snapshot sends every unit fresh.
        self.plugins.forget_project();
        self.engine.forget_project();
        self.sent_effects.clear();
        self.other_project();
    }

    /// r41:ids — another project is in place (opened, new, a demo, recovered, imported, a
    /// *Replace project* undone or redone): `epoch` moves, so what was copied from the last
    /// names nothing here, and the effect windows let go of the old project's ids — the
    /// open one, A/B's other side, the spec and the redo mark read for an id, and the
    /// views chosen for its plug-ins this session (ADR 0073: the new one opens by each
    /// plug-in's default). Where the floating window sits, what is typed in the plug-in
    /// menus and their grouping, and telemetry a test injected, stay. The engine needs no
    /// word: it knows an insert by its id, place and kind.
    pub(crate) fn other_project(&mut self) {
        self.epoch += 1;
        crate::score_scope::read_back(self); // r51:conductor
        let old = std::mem::take(&mut *self.fx);
        self.fx.pos = old.pos;
        self.fx.injected = old.injected;
        self.fx.hosted.search = old.hosted.search;
        self.fx.hosted.by_category = old.hosted.by_category;
        self.fx.hosted.folder = old.hosted.folder;
        // Every other window and choice that names a project id (the audit of round 41):
        // the EQ's and the compressor's windows (they check only that an insert of that id
        // exists), an instrument's A/B, preset and editor, the kit editor's pad and kit
        // name, the selections a step acts on, *Last tweaked*, the session view's
        // clipboard, a modulator's mapping mode, the pitch editor's notes, a hardware ping
        // in flight.
        self.eq_editor.open = None;
        self.comp_editor.open = None;
        self.inst.forget_project();
        self.editors.forget_project(); // r42:editor-windows
        self.pulsus.open = None;
        self.pulsus.selected = None;
        self.pulsus.kit_name.clear();
        self.selected_clips.clear();
        self.selected_tracks.clear();
        self.selected_strip = None;
        self.selected_strips.clear();
        self.time_selection = None;
        self.automation.last_tweaked = None;
        self.automation.last_tweaked_with = None;
        self.session_view.clipboard.clear();
        self.session_view.clipboard_scene = None;
        self.modulators.mapping = None;
        self.modulators.popup = None;
        // r42 fix-ui — the Tuning window on the old project closes, its cadence released
        // (a `Target::Track` id would name the new project's track of that id).
        views::tuning::project_replaced(self);
        self.pitch.view.selected.clear();
        self.pitch.view.quantise_to = None;
        // r48:kits — and what the round's views kept by a track's id: the rack's lanes,
        // folds and channels shown as steps, the marks of the tracks that went over, the
        // drum grid's chosen row and the rows shown by hand.
        self.rack.forget_project();
        self.arrangement.forget_project();
        self.piano_roll.drum_row = None;
        self.piano_roll.extra_rows.clear();
        crate::external_service::project_replaced(self);
        self.groove_preview_project_replaced(); // r46:grooves — the preview stops, «Heard on» forgotten
        self.validate_selection();
    }

    /// r41:ids — what belongs to the open project and must end into it before another takes
    /// its place: the session view's performance (and what arrangement record heard), a
    /// strip take of the mix recorder, a control surface's gesture.
    pub(crate) fn before_other_project(&mut self) {
        self.end_performance_here();
        self.stop_capture();
        crate::surface::service::gesture_end(self);
    }

    /// End a recording and a write pass in progress, into the open project (a question
    /// about unsaved changes, a replacement): the transport stops when one was running.
    pub(crate) fn end_passes(&mut self) {
        let running = self.is_recording() || self.write_pass_open();
        if self.is_recording() {
            self.stop_recording();
        }
        self.end_write_pass_here();
        if running {
            self.stop_transport();
        }
    }

    /// Put `project` in the place of the open one, as a new, unsaved session: what *New*
    /// and the demo picker do.
    pub fn replace_project(&mut self, project: Project) {
        // A save in flight writes the project being replaced: it lands first.
        self.wait_for_save();
        self.reset_bus_to(project); // r41:ids — `epoch` moves there
                                    // A crash card speaks of the project that was open (review #16).
        self.plugin_crashes = Default::default();
        self.path = None;
        self.sync_audio_base();
        self.selected_track = None;
        self.selected_clip = None;
        self.selected_notes.clear();
        self.select_first();
        self.seek(Ticks::ZERO);
    }

    /// Give the track a different instrument. A kit arrives with its pad names in the
    /// interface language, because "Closed hat" on a Spanish screen is a bug however good
    /// the hat sounds.
    pub fn set_instrument(&mut self, track: TrackId, spec: InstrumentSpec) {
        let spec = match spec {
            InstrumentSpec::Pulsus(mut kit) => {
                for pad in &mut kit.pads {
                    pad.name = localized_pad_name(pad);
                }
                // r37:drums — a kit loaded onto a split kit keeps its pads' outputs and
                // chains, by pitch, then by voice (ADR 0100).
                if let Some(old) = self
                    .project()
                    .track(track)
                    .and_then(|t| t.instrument.pulsus())
                {
                    cantus_core::padout::carry_outputs(old, &mut kit);
                }
                InstrumentSpec::Pulsus(kit)
            }
            // r37:chars — a dancer always names its character (ADR 0105): whichever way it
            // arrives (the inspector's menu, a snap, the instrument window), a new one
            // names the default of today.
            InstrumentSpec::Native(n) => InstrumentSpec::Native(crate::dance_live::new_spec(n)),
            other => other,
        };
        // r37:drums — what the old kit's pads played on goes with it: the bus does it.
        self.exec(Command::SetInstrument {
            track,
            spec: Box::new(spec),
        });
        self.rack.selected_pad = 0;
    }

    /// Add a pad of the given voice to the track's kit, on the next free pitch above its
    /// highest — so a new pad never shadows one already there — and select it.
    pub fn add_pad(&mut self, track: TrackId, voice: cantus_core::PadVoice) {
        use cantus_core::{DrumPad, PadVoice};
        let Some(kit) = self
            .project()
            .track(track)
            .and_then(|t| t.instrument.pulsus())
        else {
            return;
        };
        let pitch = kit
            .pads
            .iter()
            .map(|p| p.pitch)
            .max()
            .map(|m| m.saturating_add(1))
            .unwrap_or(36)
            .min(127);
        if kit.index_of_pitch(pitch).is_some() {
            return; // Every pitch above the top is taken: the kit is as big as it can be.
        }
        let mut pad = match voice {
            PadVoice::Kick => DrumPad::kick(),
            PadVoice::Snare => DrumPad::snare(),
            PadVoice::HiHat => DrumPad::closed_hat(),
            PadVoice::Clap => DrumPad::clap(),
            PadVoice::Tom => DrumPad::tom(pitch, "Tom", 0.0),
            PadVoice::Sample => {
                let mut p = DrumPad::snare();
                p.voice = PadVoice::Sample;
                p.decay = cantus_core::PadField::Decay.info(PadVoice::Sample).default;
                p
            }
        };
        pad.pitch = pitch;
        pad.choke = 0;
        pad.name = if voice == PadVoice::Sample {
            t("pad.voice.sample")
        } else {
            localized_pad_name(&pad)
        };
        pad.id = kit.next_id();
        let index = kit.pads.partition_point(|p| p.pitch < pitch);
        if self.exec(Command::InsertPad {
            track,
            pad: Box::new(pad),
        }) {
            self.rack.selected_pad = index;
        }
    }

    pub fn remove_pad(&mut self, track: TrackId, pad: usize) {
        let Some(id) = self
            .project()
            .track(track)
            .and_then(|t| t.instrument.pulsus())
            .and_then(|k| k.pad(pad))
            .map(|p| p.id)
        else {
            return;
        };
        if self.exec(Command::RemovePad { track, pad: id }) {
            self.rack.selected_pad = pad.saturating_sub(1);
        }
    }

    /// Choose a WAV for a pad. The dialog is the only part that cannot be tested headless;
    /// [`set_pad_sample`](Self::set_pad_sample) is the part that can.
    pub fn load_pad_sample(&mut self, track: TrackId, pad: usize) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("WAV", &["wav", "WAV"])
            .pick_file()
        {
            self.set_pad_sample(track, pad, Some(path.to_string_lossy().to_string()));
        }
    }

    /// Point a pad at a file and make it a sample pad, in one undo step. A pad with a file
    /// but a synthesized voice would be a pad that looks loaded and sounds like a drum
    /// machine, which is a support question waiting to be asked.
    pub fn set_pad_sample(&mut self, track: TrackId, pad: usize, path: Option<String>) {
        if let Some(p) = path.as_deref() {
            self.engine.samples.retry(std::path::Path::new(p));
        }
        let Some((id, is_sample)) = self
            .project()
            .track(track)
            .and_then(|t| t.instrument.pulsus())
            .and_then(|k| k.pad(pad))
            .map(|p| (p.id, p.voice == cantus_core::PadVoice::Sample))
        else {
            return;
        };
        let mut commands = vec![Command::SetPadSample {
            track,
            pad: id,
            path,
        }];
        if !is_sample {
            commands.push(Command::SetInstrumentParam {
                track,
                param: cantus_core::InstrumentParam::Pulsus {
                    pad: id,
                    field: cantus_core::PadField::Voice,
                },
                value: cantus_core::PadVoice::Sample.index() as f32,
            });
        }
        self.exec(Command::Batch {
            label_key: "cmd.set_pad_sample".into(),
            commands,
        });
    }

    pub fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Cantus project", &[cantus_project::FILE_EXTENSION])
            .pick_file()
        {
            self.open(&path);
        }
    }

    /// Open the project at `path`. A file that cannot be opened is refused with what is
    /// wrong with it in words, and the open project stays as it was (round 22).
    pub fn open(&mut self, path: &Path) {
        // A save in flight lands before anything is read (it may be this very file).
        self.wait_for_save();
        let loaded = match cantus_project::load(path, true) {
            Ok(l) => l,
            Err(cantus_project::StoreError::Format(cantus_project::FormatError::Integrity {
                ..
            })) => match cantus_project::load(path, false) {
                Ok(l) => {
                    self.set_error(t("status.integrity"));
                    l
                }
                Err(e) => {
                    self.set_error(crate::recovery_text::open_failed(path, &e));
                    return;
                }
            },
            Err(e) => {
                self.set_error(crate::recovery_text::open_failed(path, &e));
                // A recent project that is gone leaves the list (round 31).
                if !path.exists() {
                    self.workflow.recent.forget(path);
                }
                return;
            }
        };
        self.reset_bus_to(loaded.project); // r41:ids — `epoch` moves there
        self.plugin_crashes = Default::default();
        self.path = Some(path.to_path_buf());
        self.sync_audio_base();
        self.selected_track = None;
        self.selected_clip = None;
        self.selected_notes.clear();
        self.select_first();
        self.seek(Ticks::ZERO);
        if loaded.links_repaired > 0 {
            self.set_error(crate::links::repaired_text(loaded.links_repaired));
        } else if loaded.warps_repaired > 0 {
            self.set_error(crate::warp::repaired_text(loaded.warps_repaired));
        } else if loaded.gain_envs_repaired > 0 {
            // Gain envelopes out of range or order (ADR 0070, review 1).
            self.set_error(tf(
                "clipfx.status.envs_repaired",
                &[("n", &loaded.gain_envs_repaired)],
            ));
        } else if loaded.lateness_repaired > 0 {
            // Track delays a bounce could not have kept (review 3).
            self.set_error(tf(
                "freeze.lateness_repaired",
                &[("n", &loaded.lateness_repaired)],
            ));
        } else if let Some(from) = loaded.migrated_from {
            self.set_status(tf("status.migrated", &[("from", &from)]));
        } else if !self.status.error {
            self.set_status(tf("status.opened", &[("path", &path.display())]));
        }
        // First among the recent projects (round 31, ADR 0072); a project opened (from
        // Finder, the Dock, a drop) closes the start page.
        self.workflow.recent.note(path);
        self.workflow.start.close();
        crate::stems_ui::run::sweep_orphans(self); // r34:stems — stems a closed run left
    }

    /// *File ▸ Save* (Ctrl+S): written on a thread (`save_job`); the window goes on.
    pub fn save(&mut self) {
        // A save in flight already knows where it goes: an untitled project is not asked
        // for a name again (`save_job`).
        match self.save_target() {
            Some(p) => {
                self.start_save(&p);
            }
            None => self.save_as(),
        }
    }

    /// *File ▸ Save As…*: the file dialog, then a save on a thread (`save_job`).
    pub fn save_as(&mut self) {
        let name = format!("{}.{}", self.project().name, cantus_project::FILE_EXTENSION);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Cantus project", &[cantus_project::FILE_EXTENSION])
            .set_file_name(name)
            .save_file()
        {
            self.start_save(&path);
        }
    }

    /// Save to `path` and wait until it has landed (or failed): what scripts, the soak and
    /// tests use. The interface uses [`save`](Self::save) and
    /// [`start_save`](Self::start_save), which do not wait.
    pub fn save_to_path(&mut self, path: &Path) {
        self.start_save(path);
        self.wait_for_save();
    }

    /// The autosave interval: the settings', or the override tests and the soak use.
    pub fn autosave_interval(&self) -> Duration {
        self.autosave_every
            .unwrap_or_else(|| self.settings.autosave_interval())
    }

    /// File ▸ Export… (Ctrl+E): the export dialog (ADR 0033).
    pub fn export_dialog(&mut self) {
        // Already open: the choices being made stay.
        if !self.export.busy() && self.export.dialog.is_none() {
            views::export::open(self, None);
        }
    }

    /// Export the song to `path` on a background thread, in the format its extension
    /// names (WAV, FLAC, MP3, Ogg) with the remembered choices; poll with
    /// [`CantusApp::poll_export`] (called every frame) or [`CantusApp::export_in_progress`].
    pub fn export_to(&mut self, path: PathBuf) {
        if self.export.busy() {
            return;
        }
        let mut d = self.export.dialog.clone().unwrap_or_else(|| {
            let mut d = self.settings.export.clone();
            d.tags.title = self.project().name.clone();
            d
        });
        if let Some(f) = views::export::format_of(&path) {
            d.format = f;
        }
        if d.scope == cantus_export::Scope::Stems {
            d.scope = cantus_export::Scope::Song;
        }
        views::export::start_with(self, &path, Some(d));
    }

    pub fn export_in_progress(&self) -> bool {
        self.export.busy() || self.video.busy() // r35:video — one render at a time
    }

    pub fn poll_export(&mut self) {
        views::export::poll(self);
    }

    // ---- per-frame ------------------------------------------------------------------

    /// Relative audio paths resolve against the project's folder (ADR 0025 §2): when it
    /// changes (open, save, save as, new, a demo) the engine's cache is told and the audio
    /// is attached again with the next snapshot.
    pub(crate) fn sync_audio_base(&mut self) {
        let base = self.audio_base().map(Path::to_path_buf);
        if self.engine.samples.project_dir() != base.as_deref() {
            self.engine.samples.set_project_dir(base);
            self.synced_revision = u64::MAX;
        }
    }

    /// Send the engine a fresh snapshot on the next `sync_engine` even if the project did
    /// not change (what it is compiled from did: a count-in's click).
    pub(crate) fn force_resync(&mut self) {
        self.synced_revision = u64::MAX;
    }

    /// Send the project to the engine again at the next sync (a sample file came back).
    pub(crate) fn resync_engine(&mut self) {
        self.synced_revision = u64::MAX;
    }

    pub fn sync_engine(&mut self) {
        self.perform_frame(); // r33:session (the session's conductor, ADR 0076)
        self.sync_audio_base();
        // The frozen renders' folder follows the project before anything is compiled for
        // it (round 29, review 1).
        crate::freeze::follow_path(self);
        // A snapshot held back for its zones' starts: sent once they are read (third
        // review #6) — never a wait on this thread.
        self.engine.flush_pending();
        // A source the loader thread finished: attach it (ADR 0025 §9).
        if self.engine.samples.poll_loaded() {
            self.synced_revision = u64::MAX;
        }
        self.load_notes();
        // Notes pitched too high to stream played their start only: said once a session
        // (third review #9); the status bar's chip keeps the count.
        if self.engine.stats().stream_cut > 0 && !self.inst.sampler.cut_told {
            self.inst.sampler.cut_told = true;
            self.set_status(t("smp.cut_notes"));
        }
        // A plug-in let go a moment ago has its state as it is now: its slot loads with it
        // (round 29, review isolation-6 #24).
        if self.plugins.take_resync() {
            self.synced_revision = u64::MAX;
        }
        // An effect the last snapshot holds that the engine has no unit for: a remove and
        // its undo both went out before the engine handed the removed unit back, so the
        // undo's snapshot found it missing (round 22, soak). Send again: the unit goes too.
        if self
            .sent_effects
            .iter()
            .any(|id| !self.engine.knows_effect(*id))
        {
            self.synced_revision = u64::MAX;
        }
        // r36:ara — ARA plug-ins in step with the project; a new render needs a snapshot.
        if self
            .plugins
            .ara_sync(self.bus.project(), &mut self.engine, self.epoch)
        {
            self.synced_revision = u64::MAX; // r36:ara
        }
        self.ara_after_sync(); // r36:ara — the plug-in's edits and transport wishes

        // r42 fix-engine — the MTS-ESP master's table moved under a song that follows it.
        if views::tuning::master_moved(self) {
            self.synced_revision = u64::MAX;
            // r42 fix2-model (review 10): a frozen render in its tuning is made again.
            crate::freeze::master_moved(self);
        }
        self.send_snapshot();
        self.perform_after_sync(); // r33:session
    }

    /// The project to the engine when it changed since the last snapshot sent — and nothing
    /// else of `sync_engine` (no session conductor): `start_recording` calls it so a track
    /// armed this frame is armed in the recorder, without re-entering the conductor that
    /// may itself be starting the pass (r46 integration; review A1).
    pub(crate) fn send_snapshot(&mut self) {
        let rev = self.bus.revision();
        if rev != self.synced_revision {
            self.synced_revision = rev;
            // Pattern mode (ADR 0052): the current pattern alone, looped; a count-in's
            // forced click over whichever plays (review 2).
            // r33:session: pattern mode, the count-in's click, the session's projection
            // (ADR 0076).
            let mut snapshot = crate::session_play::compile_to_play(self, rev);
            // A parameter a recording pass has moved follows its controller (ADR 0062).
            self.latch_recorded(&mut snapshot);
            self.sent_effects.clear();
            self.sent_effects
                .extend(snapshot.effect_slots().map(|s| s.id));
            // Hosted plug-ins' units reach the engine before the snapshot that holds them.
            let notices = self.plugins.sync(self.bus.project(), &mut self.engine);
            self.host_notices(notices);
            self.engine.set_snapshot(snapshot);
        }
    }

    /// What sample loads had to say (ADR 0050, review 8): once per kind and batch, on the
    /// status line.
    fn load_notes(&mut self) {
        use cantus_engine::inst::stream::LoadNote;
        let notes = self.engine.samples.take_notes();
        if notes.is_empty() {
            return;
        }
        let unwritable: Vec<&String> = notes
            .iter()
            .filter_map(|n| match n {
                LoadNote::CacheUnwritable(e) => Some(e),
                _ => None,
            })
            .collect();
        let changed = notes
            .iter()
            .filter(|n| matches!(n, LoadNote::Changed(_)))
            .count();
        let damaged = notes
            .iter()
            .filter(|n| matches!(n, LoadNote::Damaged(_)))
            .count();
        let rechecked = notes
            .iter()
            .filter(|n| matches!(n, LoadNote::ChangedSinceCached(_)))
            .count();
        // Second review #5, #15: a cache file that could not be read is said once; a sample
        // that cannot be read at all, by name.
        if let Some((file, error)) = notes.iter().find_map(|n| match n {
            LoadNote::Unreadable(p, e) => Some((p, e)),
            _ => None,
        }) {
            self.set_error(tf(
                "smp.sample_unreadable",
                &[("file", &file.display()), ("error", error)],
            ));
        } else if let Some(e) = unwritable.first() {
            self.set_error(crate::i18n::tf_count(
                "smp.cache_unwritable",
                unwritable.len(),
                &[("error", e)],
            ));
        } else if changed > 0 {
            self.set_status(crate::i18n::tf_count("smp.sample_changed", changed, &[]));
        } else if damaged > 0 {
            self.set_status(crate::i18n::tf_count("smp.cache_damaged", damaged, &[]));
        } else if rechecked > 0 {
            self.set_status(crate::i18n::tf_count(
                "smp.sample_rechecked",
                rechecked,
                &[],
            ));
        }
    }

    /// What the plug-in host has to say, on the status line.
    fn host_notices(&mut self, notices: Vec<cantus_host::HostNotice>) {
        use cantus_host::HostNotice;
        for n in notices {
            match n {
                HostNotice::LoadFailed { name, error, .. } => self.set_error(tf(
                    "host.load_failed",
                    &[
                        ("name", &name),
                        ("error", &views::plugin_notice::load_words(&error)),
                    ],
                )),
                HostNotice::RestartFailed { error, .. } => self.set_error(tf(
                    "host.restart_failed",
                    &[("error", &views::plugin_notice::load_words(&error))],
                )),
                HostNotice::ScanDone(r) => {
                    // Plug-ins that were missing may be there now.
                    self.synced_revision = u64::MAX;
                    // The scan at start says something only when it found plug-ins
                    // (round 30: "3 new plug-ins: …").
                    let quiet = std::mem::take(&mut self.scan_quiet);
                    if !r.new.is_empty() {
                        self.set_status(views::plugins::found_text(&r.new));
                    } else if !quiet {
                        self.set_status(tf(
                            "host.scan_done",
                            &[
                                ("found", &r.plugins),
                                ("scanned", &r.scanned),
                                ("blocked", &r.blocked),
                            ],
                        ));
                    }
                }
                HostNotice::WindowClosed(_) | HostNotice::InstrumentWindowClosed(_) => {}
                // A hosted instrument that is not here (ADR 0028): the track keeps its
                // data and plays silence, and the status line says so.
                // On this computer but not loaded: Reload, never "install it" (review
                // isolation-5 #45).
                HostNotice::InstrumentLoadFailed { track, name, error } => {
                    let key = if self.plugins.instrument_load_error(track).is_some() {
                        "isolation.inst.not_loaded_status"
                    } else {
                        "hosted.missing_status"
                    };
                    self.set_error(tf(
                        key,
                        &[
                            ("name", &name),
                            ("why", &views::plugin_notice::load_words(&error)),
                        ],
                    ))
                }
                HostNotice::InstrumentRestartFailed { error, .. } => self.set_error(tf(
                    "host.restart_failed",
                    &[("error", &views::plugin_notice::load_words(&error))],
                )),
                // A plug-in that stopped working, and isolation without its helper (round
                // 29, ADR 0063): the crash card and the status line.
                HostNotice::PluginCrashed { .. }
                | HostNotice::InstrumentCrashed { .. }
                | HostNotice::IsolationUnavailable => views::plugin_notice::on_notice(self, n),
                // A plug-in window's change a freeze refused (round 29, review 2).
                HostNotice::Frozen(target) => crate::freeze::refused(self, target),
                // A plug-in let go kept the state it gave last: said (isolation-6 #24).
                HostNotice::StateKept { name, reason } => self.set_error(tf(
                    "isolation.kept_stale",
                    &[
                        ("name", &name),
                        ("reason", &views::plugin_notice::stale_words(&reason)),
                    ],
                )),
            }
        }
    }

    /// Turn this frame's key presses into actions, then run them.
    ///
    /// Nothing here knows which key does what — that is `keymap.toml` (ADR 0010). The one
    /// piece of policy left is the typing piano: while it is on it owns the bare letter
    /// keys, so those bindings are suppressed and the tools stay reachable on the numbers.
    pub fn global_shortcuts(&mut self, ctx: &egui::Context) {
        // r37:library — the preset browser takes its own keys only, before the shortcuts
        // (ADR 0101): every other key still reaches them.
        if self.presets.open && !ctx.egui_wants_keyboard_input() && !crate::kit::field::active(ctx)
        {
            let ask = crate::views::preset_browser_keys::take(self, ctx); // r37:library
            crate::views::preset_browser_keys::act(self, ask); // r37:library
        } // r37:library
          // The device picker reads every key while it is open (type to search).
          // A kit text field holds the keyboard — or just let it go with this very key
          // (the Esc or Enter that closed it): its keys are its own (round 26).
        if ctx.egui_wants_keyboard_input()
            || crate::kit::field::active(ctx)
            || self.rebinding.is_some()
            || self.picker.is_some()
        {
            return;
        }
        // The export dialog is modal: its keys are its own (Esc, Enter), and nothing
        // reaches the project behind it (round 23).
        if self.export.dialog.is_some() {
            return;
        }
        // r42 fix-ui — so is the Tuning window: Esc closes it (its own), and of the
        // keymap only Undo, Redo and its own key pass; the typing piano lets go of what it
        // holds and plays nothing behind the veil.
        if views::tuning::holds_keys(self) {
            self.tuning_window_keys(ctx);
            return;
        }
        // The score's keys while it has them (ADR 0075): before the keymap's.
        crate::score::keys(self, ctx);
        crate::views::tab_view::keys(self, ctx); // r45:roll-views (ADR 0172): the tab lane's
                                                 // A focused fader moves with the arrow keys. This dispatch runs before any panel
                                                 // is laid out, so without the claim the same press would nudge the note selection
                                                 // as well (`crate::widgets`).
        let arrows_taken = crate::widgets::arrow_keys_claimed(ctx);
        // r39:ux-b — a menu in front holds the keys it walks with: the arrows, Home, End,
        // Enter, Space and Esc are its own while it is open (ADR 0110, `menu_keys`); every
        // other shortcut still works (Shift+F10 opens another menu).
        let menu = crate::menu_keys::holds_keys(ctx);
        let walks = |map: &crate::keymap::Keymap, a: Action| {
            menu && map.bindings_for(a).iter().any(|b| {
                !b.command
                    && !b.alt
                    && matches!(
                        b.key,
                        egui::Key::Home
                            | egui::Key::End
                            | egui::Key::Enter
                            | egui::Key::Space
                            | egui::Key::Escape
                    )
            })
        };
        self.dispatch_keys(ctx, arrows_taken || menu, &walks);
    }

    /// One pass's keys, whoever holds the focus: the keymap's actions (but those `taken`
    /// says a focused view keeps for itself), the bare M / S rule, the paste that rides
    /// with Ctrl+V, and the typing piano — so a view that holds egui's focus (the Routing
    /// matrix) and forwards the rest here neither silences the piano nor leaves a note
    /// hanging. Runs once a pass, whichever caller comes first.
    pub(crate) fn dispatch_keys(
        &mut self,
        ctx: &egui::Context,
        arrows_taken: bool,
        taken: &dyn Fn(&crate::keymap::Keymap, Action) -> bool,
    ) {
        if views::tuning::holds_keys(self) {
            // r42 fix-ui — a view forwarding its keys while the Tuning window is open.
            self.tuning_window_keys(ctx);
            return;
        }
        let pass = crate::windows::pass_nr(ctx);
        if self.keys_pass == Some(pass) {
            return;
        }
        self.keys_pass = Some(pass);
        // R2-B1: a press of the mouse ends a focus the keyboard gave.
        if ctx.input(|i| i.pointer.any_pressed()) {
            self.focus_by_keys = false;
        }
        self.mixer.keys_on_pass(pass);
        // Ctrl+V's text comes with its event; a menu's paste waits for it (ADR 0036).
        self.take_paste_event(ctx);
        for action in self.keymap.pressed(ctx, self.keyboard_piano, arrows_taken) {
            if taken(&self.keymap, action) {
                continue;
            }
            if views::piano_roll::tech::takes(self, ctx, action) {
                continue; // r45:roll — M is a palm mute while drawing over the roll (ADR 0170)
            }
            // r40:ripple — the time edits' keys are the arrangement's alone (ADR 0116 §5;
            // review mid-round 40, C-3): over an editor's window or another area, Ctrl+Del
            // and Insert are that view's, and one key does one thing.
            let time_key = matches!(action, Action::InsertTime | Action::DeleteTime);
            if time_key {
                if let Err(why) = self.time_keys(ctx) {
                    self.say_time_keys_away(why);
                    continue;
                }
            }
            // A bare M or S mutes or solos the selected strip only while the mixer is what
            // is being edited; elsewhere the letters stay out of the way.
            let strip_key = matches!(action, Action::ToggleStripMute | Action::ToggleStripSolo);
            if strip_key && self.focus != EditFocus::Mixer && self.bare_binding_pressed(ctx, action)
            {
                continue;
            }
            self.run_action(action);
        }
        self.settle_paste(ctx);
        if self.keyboard_piano {
            // fix-ui (review B-M5): X held over the roll is a dead note, not an octave.
            let x = views::piano_roll::tech::takes_key(self, ctx, egui::Key::X);
            for ev in self.keyboard.poll_except(ctx, x) {
                self.apply_key_event(ev);
            }
        }
    }

    /// r42 fix-ui — one pass's keys while the Tuning window is open (it is modal, as the
    /// export dialog): Undo, Redo and its own shortcut run; nothing else reaches the
    /// project behind it (Delete, Space, Ctrl+N …), and the typing piano releases what it
    /// holds without playing more.
    fn tuning_window_keys(&mut self, ctx: &egui::Context) {
        let pass = crate::windows::pass_nr(ctx);
        if self.keys_pass == Some(pass) {
            return;
        }
        self.keys_pass = Some(pass);
        for ev in self.keyboard.release_all() {
            self.apply_key_event(ev);
        }
        for action in self.keymap.pressed(ctx, false, false) {
            if views::tuning::passes(action) {
                self.run_action(action);
            }
        }
    }

    /// Whether `action` fired this frame through a binding with no modifier.
    fn bare_binding_pressed(&self, ctx: &egui::Context, action: Action) -> bool {
        ctx.input(|i| {
            self.keymap
                .bindings_for(action)
                .iter()
                .any(|b| b.is_bare() && i.key_pressed(b.key))
        })
    }

    /// Do one thing. Every path into this — a shortcut, a menu item, a future script or
    /// MCP call — goes through the same match, so a binding can never do something a menu
    /// item cannot.
    pub fn run_action(&mut self, action: Action) {
        use Action::*;
        // Round 28 (ADR 0054): the pitch editor's keys while it has the focus.
        if crate::editor::action(self, action) {
            return; // r36:editor — the audio editor keeps Cut, Copy, Paste, Delete, Space while it is open
        }
        if self.pitch_action(action) {
            return;
        }
        // A selected warp marker takes Del (round 29, ADR 0061).
        if self.warp_action(action) {
            return;
        }
        // Round 29 (ADR 0060): markers and the tempo track.
        if self.tempo_action(action) {
            return;
        }
        // Round 29 (ADR 0064): freezing, bouncing in place, low-latency monitoring.
        if views::freeze_view::action(self, action) {
            return;
        }
        // r46:clip-make — *Clip from selection* (ADR 0180).
        if action == crate::keymap::Action::ClipFromSelection {
            self.clip_from_selection();
            return;
        }
        // Round 29 (ADR 0062): MIDI learn, *Link to controller*, the mappings pane.
        if self.controllers_action(action) {
            return;
        }
        // Round 31 (ADR 0072): the palette, the history, the templates.
        if crate::score::action(self, action) {
            return;
        }
        if views::session::action(self, action) {
            // r33:launcher
            return; // r33:launcher
        } // r33:launcher
        if crate::workflow::action(self, action) {
            return;
        }
        if crate::stage::action(self, action) {
            return; // r35:stage — the stage's keys (keymap 15)
        } // r35:stage
        match action {
            // Handled by `controllers_action` above.
            MidiLearnMode | LinkLastTweaked | ViewControllers => {}
            // Handled by `score::action` above.
            ShowScore | ViewScore => {}
            ToggleSessionView | SessionLaunch | SessionLaunchScene | SessionStopTrack // r33:launcher
            | SessionStopAll | SessionRecordSlot | SessionArrangementRecord // r33:launcher
            | SessionBackToArrangement | SessionCaptureScene | SessionInsertScene // r33:launcher
            | SessionScenePrev | SessionSceneNext | ToggleLink => {} // r33:launcher
            ToggleStage | ToggleCompanion | ToggleStreaming => {} // r35:stage
            // Handled by `workflow::action` above.
            CommandPalette | ViewHistory | NewFromTemplate | SaveAsTemplate | SaveTrackTemplate => {
            }
            // Handled by `tempo_action` above.
            AddMarker | PreviousMarker | NextMarker | LoopBetweenMarkers | SelectBetweenMarkers
            | ToggleTempoTrack => {}
            // Handled by `freeze_view::action` above.
            FreezeTrack | BounceInPlace | BounceSource | ToggleLowLatency => {}
            ClipFromSelection => {} // r46:clip-make: handled above
            PlayPause => self.toggle_play(),
            Stop => self.stop(),
            Record => {
                // Pattern mode records nothing: the take belongs to the song (ADR 0052).
                if !views::transport::pattern::refuse_record(self) {
                    self.toggle_record();
                }
            }
            TapTempo => views::transport::tap(self),
            TogglePatternMode => views::transport::pattern::toggle(self),
            ArmTrack => self.arm_selected(),
            AddAudioTrack => self.add_audio_track(),
            ToggleCountIn => self.toggle_count_in(),
            TogglePunch => self.toggle_punch(),
            ShowTakes => self.toggle_selected_takes(),
            ToStart => self.seek(Ticks::ZERO),
            ToggleLoop => {
                let enabled = !self.project().loop_enabled;
                self.exec(Command::SetLoopEnabled { enabled });
            }
            ToggleMetronome => {
                let enabled = !self.project().metronome;
                self.exec(Command::SetMetronome { enabled });
            }
            Panic => self.engine.panic(),
            NewProject => self.request_new(),
            DemoSongs => views::demos::show(self),
            OpenSettings => self.show_settings = true,
            Open => self.request_open(),
            Save => self.save(),
            SaveAs => self.save_as(),
            ExportWav => self.export_dialog(),
            ExportVideo => crate::video_export::open(self), // r35:video
            Undo => self.undo(),
            Redo => self.redo(),
            // Cut, copy, paste, duplicate, delete and the arrows all exist twice over:
            // once for notes and once for clips. Which one runs is decided by the half of
            // the window the user last edited in (`EditFocus`) — not by which is
            // non-empty, because both usually are, and not by a separate shortcut, because
            // then everyone would have to learn two. The clipboard goes by the focus alone:
            // a paste needs no selection, and a copy with none takes the whole clip or the
            // time range (ADR 0036, `crate::clipboard`).
            Cut => self.clipboard_cut(),
            Copy => self.clipboard_copy(),
            Paste => self.clipboard_paste(),
            // r51:conductor — the notes selected on the score, whatever clips they are in.
            Duplicate if self.score_moves() => self.score_duplicate(),
            Quantize if self.score_moves() => self.score_quantize(),
            Delete if self.score_moves() => self.score_delete(),
            Duplicate => {
                if self.editing_clips() {
                    self.duplicate_clips();
                } else {
                    self.duplicate_selection();
                }
            }
            SelectAll => {
                if self.editing_clips() {
                    self.select_all_clips();
                } else {
                    self.select_all_notes();
                }
            }
            // r51:window — the Select section's other two (board W15).
            SelectSameColor => self.select_same_color(),
            InvertSelection => self.invert_selection(),
            Delete => {
                // A cable selected on the focused desk is what Delete means there — never
                // the notes still selected in the piano roll (round 25).
                let cable = (self.focus == EditFocus::Mixer)
                    .then(|| self.mixer.deletable_cable())
                    .flatten();
                // Points selected in a piano roll lane (ADR 0068) go before the notes.
                let lane_points =
                    self.focus == EditFocus::PianoRoll && self.piano_roll.lanes.has_selection();
                if let Some(route) = cable {
                    self.remove_route(route);
                    self.mixer.clear_cable_selection();
                } else if lane_points {
                    if let Some((t, c)) = self.selected_track.zip(self.selected_clip) {
                        views::piano_roll::lanes::delete_selected(self, t, c);
                    }
                } else if self.editing_clips() {
                    self.delete_clip_selection();
                } else {
                    self.delete_selection();
                }
            }
            Quantize => self.quantize_selection(),
            ClearSelection => {
                // Esc closes what opened last (round 39, ADR 0110): while a menu, a dialog
                // or a panel that Esc closes is open, the key is that surface's.
                if self.theme_ctx.as_ref().is_some_and(crate::esc::any_open) {
                    return;
                }
                // A drag on the desk (or a route armed by a click) and a selected cable
                // take Esc for themselves — it cancels the drag, lets the cable go — and
                // nothing else is cleared with it (round 25).
                if self.mixer.claims_escape() {
                    return;
                }
                // r37:fixes — a preset heard (an agent's audition, the browser closed) is
                // the thing Esc stops first.
                let a = &self.presets.audition;
                if !self.presets.open && (a.rendering() || a.until.is_some()) {
                    self.stop_preset_audition();
                    return;
                }
                // r46:grooves — and a groove heard (review A2).
                if self.grooves.preview.playing.is_some() {
                    self.stop_groove_preview();
                    return;
                }
                // Esc closes the device window clicked last (round 20), or a floating one
                // under the pointer (FL); anywhere else it clears the selection.
                let closed = self.close_focused_device()
                    || self
                        .theme_ctx
                        .clone()
                        .is_some_and(|ctx| self.workspace.close_hovered_floating_device(&ctx));
                if closed {
                    // The window was the thing to clear.
                } else if self.appearance_page.picking {
                    self.toggle_pick();
                } else if self.focus == EditFocus::Arrangement && self.clip_browser.painting() {
                    // The arrangement's paint tool takes Esc before the selection does, when
                    // nothing above claimed it: it is put away (round 26, ADR 0037).
                    self.put_paint_away();
                } else if self.editing_clips() {
                    self.clear_clip_selection();
                    // Escape in the arrangement clears *both* selections. Two presses to
                    // clear what reads as one selected thing is the kind of detail that
                    // makes an editor feel unfinished.
                    self.clear_time_selection();
                } else {
                    self.selected_notes.clear();
                }
            }
            LoopToSelection => self.loop_to_selection(),
            // r40:ripple (ADR 0116).
            InsertTime => {
                self.insert_time();
            }
            DeleteTime => {
                self.delete_time();
            }
            CycleRipple => self.cycle_ripple(),
            ZoomToSelection => self.zoom_to_selection(),
            SelectPrevTrack => self.step_track(-1),
            SelectNextTrack => self.step_track(1),
            SplitClip => self.split_clips_at_playhead(),
            GlueClips => self.glue_clips(),
            ToggleClipMute => self.toggle_clip_mute(),
            ToggleClipLoop => self.toggle_clip_loop(),
            ClipColorNext => self.cycle_clip_color(),
            RenameClip => self.begin_rename_clip(),
            MakeUnique => self.make_unique_clips(),
            LinkClips => self.link_clips_to(None),
            SelectLinked => self.select_linked(),
            LinkTo => self.open_link_picker(None),
            // In the mixer the arrows walk the strips (§10).
            NudgeLeft if self.focus == EditFocus::Mixer && !self.score_moves() => {
                self.step_strip(-1)
            }
            NudgeRight if self.focus == EditFocus::Mixer && !self.score_moves() => {
                self.step_strip(1)
            }
            NudgeLeft => self.nudge(-1, false),
            NudgeRight => self.nudge(1, false),
            NudgeLeftBar => self.nudge(-1, true),
            NudgeRightBar => self.nudge(1, true),
            TransposeUp => self.transpose_selection(1),
            TransposeDown => self.transpose_selection(-1),
            TransposeOctaveUp => self.transpose_selection(12),
            TransposeOctaveDown => self.transpose_selection(-12),
            AutomateLastTweaked => {
                self.automate_last_tweaked();
            }
            // Round 31 (ADR 0068).
            ToggleAutomationArm => {
                let on = !self.auto_armed();
                self.set_auto_armed(on);
            }
            CycleTrackAutoMode => self.cycle_track_auto_mode(),
            // r39:lo-arrange — the arrangement's own tools while it is worked in (dir-a's
            // radio set: Select, Draw, Slice, Erase, Mute, Zoom); B stays its paint tool.
            ToolDraw | ToolSelect | ToolDelete | ToolMute | ToolSlice | ToolZoom
                if self.focus == EditFocus::Arrangement =>
            {
                views::arrangement::tools::pick_by_key(self, action);
            }
            ToolZoom => {}
            // r51:window — the Edit menu's magnet and following, as the menu does them.
            ToggleSnap => self.arrangement.snap = !self.arrangement.snap,
            ToggleFollow => self.arrangement.follow = !self.arrangement.follow,
            GridTriplets => {
                use views::arrangement::tools::toggle_triplets;
                if self.focus == EditFocus::Arrangement {
                    self.arrangement.grid = toggle_triplets(self.arrangement.grid);
                    self.arrangement.snap = true;
                } else {
                    self.piano_roll.grid = toggle_triplets(self.piano_roll.grid);
                }
            }
            ToolDraw => self.piano_roll.tool = views::piano_roll::Tool::Draw,
            // B in the arrangement: its paint tool, painting the clip browser's chosen tile
            // (round 26, ADR 0037), as B is the paint tool in FL's playlist.
            ToolPaint if self.focus == EditFocus::Arrangement => self.toggle_arrangement_paint(),
            ToolPaint => self.piano_roll.tool = views::piano_roll::Tool::Paint,
            ToolSelect => self.piano_roll.tool = views::piano_roll::Tool::Select,
            ToolDelete => self.piano_roll.tool = views::piano_roll::Tool::Delete,
            ToolMute => self.piano_roll.tool = views::piano_roll::Tool::Mute,
            ToolSlice => self.piano_roll.tool = views::piano_roll::Tool::Slice,
            ToolPlayback => self.piano_roll.tool = views::piano_roll::Tool::Playback,
            ToggleTypingPiano => {
                self.keyboard_piano = !self.keyboard_piano;
                for ev in self.keyboard.release_all() {
                    self.apply_key_event(ev);
                }
            }
            // FL's window keys toggle their area (ADR 0024 §5): hide it when it shows,
            // bring it to the front when it is behind a tab, put it back when it is gone.
            ViewPianoRoll => self.toggle_pane(Pane::PianoRoll),
            ViewChannelRack => self.toggle_pane(Pane::ChannelRack),
            ViewMixer => self.toggle_pane(Pane::Mixer),
            ViewRouting => self.toggle_pane(Pane::Routing),
            ViewArrangement => self.toggle_pane(Pane::Arrangement),
            ToggleInspector => self.toggle_pane(Pane::Inspector),
            ToggleBrowser => self.toggle_pane(Pane::Browser),
            ToggleClips => self.toggle_pane(Pane::Clips),
            CloseFloating => {
                if let Some(ctx) = self.theme_ctx.clone() {
                    self.workspace.close_floating_devices(&ctx);
                }
            }
            // The workspace's areas (round 39, ADR 0110): the one being worked in.
            MaximizeArea => {
                let p = self.workspace.focused_area().unwrap_or(Pane::Arrangement);
                self.workspace.toggle_maximise(p);
            }
            CollapseArea => {
                if let Some(p) = self.workspace.focused_area() {
                    self.workspace.toggle_fold(p);
                }
            }
            // r42:tuning-face — Options ▸ Tuning… (ADR 0155), or closed when open.
            OpenTuning => {
                if self.tuning.open.is_some() {
                    views::tuning::close(self);
                } else {
                    views::tuning::open(self, views::tuning::Target::Project);
                }
            }
            BrowsePresets => {
                // r39:ux-b — the preset browser on the selected track's instrument, or
                // closed when it is open (ADR 0110).
                if self.presets.open {
                    self.close_preset_browser();
                } else if let Some(track) = self.selected_track {
                    self.open_preset_browser(crate::preset_audition::Target::Track(track));
                    if !self.presets.open {
                        self.set_status(t("ux.paths.no_presets"));
                    }
                }
            }
            NextArea | PreviousArea => {
                let step = if action == NextArea { 1 } else { -1 };
                if let Some(p) = self.workspace.focus_step(step) {
                    self.follow_area_focus(p);
                    // R2-B1: the keyboard moved the focus; the keys act there wherever
                    // the mouse rests, until it is pressed.
                    self.focus_by_keys = true;
                }
            }
            // Several screens (ADR 0148 §7).
            Layout1 | Layout2 | Layout3 | Layout4 | Layout5 | Layout6 | Layout7 | Layout8
            | Layout9 => {
                let n = match action {
                    Layout1 => 1,
                    Layout2 => 2,
                    Layout3 => 3,
                    Layout4 => 4,
                    Layout5 => 5,
                    Layout6 => 6,
                    Layout7 => 7,
                    Layout8 => 8,
                    _ => 9,
                };
                self.apply_layout_number(n);
            }
            ToggleFullScreen => {
                // The window in front: the one whose pass is running.
                if let Some(ctx) = self.theme_ctx.clone() {
                    let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                }
            }
            MoveToNewWindow => self.move_focused_to_new_window(),
            ShowScreens => {
                // Over the window it was asked from.
                self.windows.map_open = true;
                self.windows.host = match self.windows.current {
                    Some(i) => self.windows.list[i].id(),
                    None => egui::ViewportId::ROOT,
                };
            }
            ZoomIn | ZoomOut | ZoomReset if self.windows.current.is_some() => {
                // Ctrl +/− in a window of its own: that window's own scale (ADR 0148 §5).
                if let Some(i) = self.windows.current {
                    let w = &mut self.windows.list[i];
                    w.scale = match action {
                        ZoomIn => Some(settings::ui_scale_step(w.zoom, true)),
                        ZoomOut => Some(settings::ui_scale_step(w.zoom, false)),
                        _ => None,
                    };
                }
            }
            ZoomIn | ZoomOut | ZoomReset => {
                if let Some(ctx) = self.theme_ctx.clone() {
                    match action {
                        ZoomIn => self.step_ui_scale(&ctx, true),
                        ZoomOut => self.step_ui_scale(&ctx, false),
                        _ => self.apply_ui_scale(&ctx, settings::DEFAULT_UI_SCALE),
                    }
                }
            }
            PickElement => self.toggle_pick(),
            ToggleInstrumentWindow => self.toggle_instrument_window(),
            ToggleDeviceKeyboard => {
                if let Some(ctx) = &self.theme_ctx {
                    views::workspace_device::request_keyboard_toggle(ctx);
                }
            }
            // The selection — or the group, when the selection is a whole group — one
            // place along its dock (round 25, the owner's answer 12).
            MoveStripLeft => {
                self.nudge_strips(-1);
            }
            MoveStripRight => {
                self.nudge_strips(1);
            }
            ToggleStripSolo => {
                if let Some(id) = self.selected_strip {
                    self.toggle_strip_solo(id);
                }
            }
            ToggleStripMute => {
                if let Some(id) = self.selected_strip {
                    self.toggle_strip_mute(id);
                }
            }
            ToggleMeterWave => {
                self.settings.mixer_meter_wave = !self.settings.mixer_meter_wave;
                self.store_settings();
            }
            // While the mixer is what is being edited: the selected strip's route menu,
            // opened by the desk where its ▼ chip is on its next frame.
            // ADR 0147: the selection of what is being edited to a new bus.
            RouteToNewBus => {
                if self.focus == EditFocus::Mixer {
                    let strips = self.strip_selection();
                    self.route_to_new_bus(&strips, &[]);
                } else {
                    let tracks = self.track_selection();
                    self.route_to_new_bus(&[], &tracks);
                }
            }
            RouteMenu => {
                if self.focus == EditFocus::Mixer
                    && self.selected_strip.is_some_and(|s| !s.is_master())
                {
                    self.mixer.want_route_menu();
                } else if self.focus != EditFocus::Mixer {
                    // r39:ux-b — elsewhere the platform's context-menu key opens what a
                    // right-click on the selection opens (ADR 0110).
                    self.open_context_menu_by_key();
                }
            }
        }
    }

    /// The last audio device error, while it stands (the settings window shows it).
    pub fn audio_error(&self) -> Option<&str> {
        self.audio_error.as_deref()
    }

    /// The shortcuts editor: every action, what it is bound to, and a click to rebind.
    fn keymap_dialog(&mut self, ctx: &egui::Context) {
        use crate::keymap::{Category, Preset};

        let was_rebinding = self.rebinding.is_some();
        // A rebind in progress swallows the next key press, so read it before the widgets
        // get a chance to act on it.
        if let Some(action) = self.rebinding {
            if let Some(binding) = captured_binding(ctx) {
                self.keymap.bind(action, binding);
                self.store_keymap();
                self.rebinding = None;
            } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.rebinding = None;
            }
        }

        let mut open = self.show_shortcuts;
        // r39:ux-b — Esc closes the shortcuts when they opened last and no key is being
        // caught for a binding (ADR 0110).
        crate::esc::open(ctx, crate::esc::Layer::Shortcuts);
        if !was_rebinding
            && !ctx.egui_wants_keyboard_input()
            && crate::esc::take(ctx, crate::esc::Layer::Shortcuts)
        {
            open = false;
        }
        let mut open_file = false;
        let mut apply_preset: Option<Preset> = None;
        let mut rebind: Option<Action> = None;
        let mut unbind: Option<(Action, crate::keymap::Binding)> = None;
        let conflicts = self.keymap.conflicts();

        let mut closed = false; // r39:el-controls
        crate::kit::dialog::window(t("keymap.title"))
            .collapsible(false)
            .open(&mut open)
            .default_size([space::GRID * 150.0, space::GRID * 140.0])
            .show(ctx, |ui| {
                closed = crate::kit::dialog::title(ui, &t("keymap.title")); // r39:el-controls
                ui.horizontal(|ui| {
                    ui.label(t("keymap.preset"));
                    // r39:el-controls — the presets a segmented choice, the file a button.
                    let mut at = Preset::ALL
                        .iter()
                        .position(|p| self.keymap.preset == p.id())
                        .unwrap_or(0);
                    let names: Vec<String> = Preset::ALL.iter().map(|p| t(p.label_key())).collect();
                    let labels: Vec<crate::kit::text::Src<'_>> = names
                        .iter()
                        .map(|n| crate::kit::text::Src::Str(n.as_str()))
                        .collect();
                    let width = 96.0 * labels.len() as f32;
                    if crate::kit::widgets::segmented(
                        ui,
                        &mut at,
                        &labels,
                        &t("keymap.preset"),
                        width,
                    )
                    .changed()
                    {
                        apply_preset = Preset::ALL.get(at).copied();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        open_file = crate::kit::dialog::compact_ui(
                            ui,
                            &t("keymap.open_file"),
                            crate::kit::dialog::Kind::Secondary,
                        )
                        .clicked();
                    });
                });
                ui.label(
                    egui::RichText::new(t("keymap.approximate"))
                        .text_style(design::caption())
                        .color(theme::p().text_dim),
                );
                if !conflicts.is_empty() {
                    ui.label(
                        egui::RichText::new(tf("keymap.conflicts", &[("n", &conflicts.len())]))
                            // r45:polish — the strong text with its accents open at
                            // this window's density (`design::strong_font`).
                            .font(design::strong_font(ui.ctx().pixels_per_point()))
                            .color(theme::p().danger),
                    );
                }
                ui.separator();

                // The list scrolls; the mouse help below it does not, because it is the
                // part a newcomer needs and would never scroll far enough to find.
                egui::ScrollArea::vertical()
                    .max_height(space::GRID * 88.0)
                    .show(ui, |ui| {
                        for category in Category::ALL {
                            ui.add_space(space::S2);
                            ui.label(
                                egui::RichText::new(t(category.label_key()).to_uppercase())
                                    .text_style(design::caption())
                                    .color(theme::p().text_dim),
                            );
                            // A grid, not a row of fixed widths: it sizes the name column
                            // to the longest name in the category, so the shortcuts line
                            // up however long the labels are in the current language.
                            egui::Grid::new(category.label_key())
                                .num_columns(2)
                                .spacing([space::S3, space::S1])
                                .min_row_height(space::ROW)
                                .show(ui, |ui| {
                                    for action in
                                        Action::ALL.into_iter().filter(|a| a.category() == category)
                                    {
                                        ui.label(t(&action.label_key()));
                                        ui.horizontal(|ui| {
                                            let bindings =
                                                self.keymap.bindings_for(action).to_vec();
                                            for b in &bindings {
                                                let clashes =
                                                    conflicts.iter().any(|c| c.binding == *b);
                                                // r39:el-controls — a key, a compact
                                                // button; a clash says so in red.
                                                let kind = if clashes {
                                                    crate::kit::dialog::Kind::Destructive
                                                } else {
                                                    crate::kit::dialog::Kind::Secondary
                                                };
                                                if crate::kit::dialog::compact_ui(
                                                    ui,
                                                    &b.display(),
                                                    kind,
                                                )
                                                .on_hover_text(t("keymap.clear"))
                                                .clicked()
                                                {
                                                    unbind = Some((action, *b));
                                                }
                                            }
                                            if bindings.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(t("keymap.unbound"))
                                                        .color(theme::p().text_dim),
                                                );
                                            }
                                            let listening = self.rebinding == Some(action);
                                            let label = if listening {
                                                t("keymap.press")
                                            } else {
                                                t("keymap.add")
                                            };
                                            let kind = if listening {
                                                crate::kit::dialog::Kind::Primary
                                            } else {
                                                crate::kit::dialog::Kind::Quiet
                                            };
                                            if crate::kit::dialog::compact_ui(ui, &label, kind)
                                                .clicked()
                                            {
                                                rebind =
                                                    if listening { None } else { Some(action) };
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                        }
                    });
                // The things a keymap cannot express: what the mouse and wheel do.
                ui.separator();
                ui.label(
                    egui::RichText::new(t("keymap.mouse").to_uppercase())
                        .text_style(design::caption())
                        .color(theme::p().text_dim),
                );
                for line in t("shortcuts.text").split(" · ") {
                    ui.label(egui::RichText::new(line).text_style(design::caption()));
                }
            });

        self.show_shortcuts = open && !closed;
        if !self.show_shortcuts {
            self.rebinding = None;
        }
        if open_file {
            self.reveal_keymap_file();
        }
        if let Some(preset) = apply_preset {
            self.apply_keymap_preset(preset);
        }
        if let Some(action) = rebind {
            self.rebinding = Some(action);
        }
        if let Some((action, binding)) = unbind {
            self.keymap.unbind(action, binding);
            self.store_keymap();
        }
    }

    /// The device editors (effects, instruments, the controllers' windows): each draws in
    /// the pass of the window whose dock holds its tab (`workspace_device`'s body), so a
    /// window holding an editor's tab calls this even when another window hosts the
    /// dialogs (fx/final: an instrument's editor moved to a window of its own vanished
    /// from it at a click in the main window).
    pub(crate) fn device_editors(&mut self, ctx: &egui::Context) {
        // r42:editor-windows (ADR 0161): each family's editor in its slot, then the ones
        // parked beside it (pinned, or several at once), each with its own state.
        self.draw_editor_windows(ctx);
    }

    /// Every window that floats over the layout: About, the shortcuts editor, the layout
    /// naming prompt. Public so headless tests can render them.
    pub fn dialogs(&mut self, ctx: &egui::Context) {
        // About (round 22): the kit's window, with the notices, privacy and credits.
        views::about::frame(self, ctx);
        if let Some(name) = self.naming_layout.clone() {
            let (name, save, close) = layout_name_dialog(ctx, name);
            if save && !name.trim().is_empty() {
                self.save_layout_as(&name, ctx);
            }
            self.naming_layout = if save || close { None } else { Some(name) };
        }
        self.device_editors(ctx);
        views::preset_browser::window(self, ctx); // r37:library
        if self.show_settings {
            views::workspace_settings::window(self, ctx);
        } else {
            // Closed however it was: the next opening raises it again.
            views::workspace_settings::closed(self);
        }
        if self.show_theme_editor {
            views::appearance::window(self, ctx);
        }
        if self.show_shortcuts {
            self.keymap_dialog(ctx);
        }
    }
}

impl CantusApp {
    /// One frame of the whole window: the toolbar, the workspace, the status bar, the
    /// floating windows. `eframe::App::ui` calls it; so do the splash (`crate::boot`) once
    /// the application is up, and the whole-window screenshots.
    pub fn frame(&mut self, root: &mut egui::Ui) {
        // r51:panels — the user's own logo, once read, for the window's icon and the splash.
        self.sync_own_logo();
        crate::font_fallback::note_input(root.ctx());
        crate::font_fallback::poll(root.ctx());
        let ctx = root.ctx().clone();
        let ctx = &ctx;
        if self.theme_ctx.is_none() {
            self.theme_ctx = Some(ctx.clone());
        }
        let frame_start = Instant::now();
        // Issue #1 (ADR 0146): the window's state watched; a loop no input asked for is
        // logged and broken — the screen is no longer followed, the zoom in effect stays.
        let now = ctx.input(|i| i.time);
        // Several screens (ADR 0148 §3): a click or a key here makes the main window the
        // one dialogs and editors open over.
        if crate::windows_pass::interacted(ctx) {
            self.windows.host = egui::ViewportId::ROOT;
        }
        let seen = crate::window_watch::Sample::of(ctx);
        let prompted = crate::window_watch::prompted(ctx);
        if self.window_watch.observe(now, seen, prompted) == crate::window_watch::Verdict::Tripped {
            self.screen_follow.stop();
        }
        // r39:kit — until the user picks a scale, it follows the screen (ADR 0111 §7), one
        // decision per screen (issue #1: it measured the zoom it had set, and flickered).
        if let Some(z) = self.screen_follow.wanted(&self.settings, ctx) {
            self.window_watch.note(format_args!(
                "the scale {z} {} (zoom now {}, monitor {:?} points, system scale {:?})",
                if self.screen_follow.pinned().is_some() {
                    "pinned for the session"
                } else {
                    "for the screen"
                },
                ctx.zoom_factor(),
                seen.monitor,
                seen.native_ppp
            ));
            if (z - ctx.zoom_factor()).abs() > 1e-3 {
                ctx.set_zoom_factor(z);
            }
            // A pinned scale is this session's only: the settings keep the user's own.
            if self.screen_follow.pinned().is_none() {
                self.settings.ui_scale = z;
            }
        }
        // macOS: the global menu bar kept in step with the keymap, its picks run (ADR 0066).
        crate::macos::menu::serve(self, ctx);
        // macOS: a project double-clicked in Finder or dropped on the Dock icon.
        crate::macos::open::serve(self, ctx);
        self.engine.poll();
        self.inst.prune_scenes(self.bus.project(), self.epoch); // r40:fix-f
        let parked = &self.editors.inst; // r51:halitus
        self.inst
            .keep_stands(|id| parked.iter().any(|(t, _)| t.0 == id));
        self.tick_play_count_in();
        // The playhead's wrap, before anything this frame is recorded (review 4, #17).
        self.note_playhead();
        // Writing automation (ADR 0068): a pass begins, follows the playhead, ends.
        self.auto_write_frame();
        self.poll_samples(ctx);
        crate::audio_setup::tick(self);
        // Hosted plug-ins: their requests, restarts, and what their windows did.
        let notices = self.plugins.idle(&mut self.bus, &mut self.engine);
        // Linux: an open editor's timers and X connection are served from these frames
        // (ADR 0065), so they keep coming while one is open, idle or not.
        #[cfg(target_os = "linux")]
        if self.plugins.any_window_open() {
            ctx.request_repaint_after(std::time::Duration::from_millis(15));
        }
        // What their windows moved: last tweaked, and recorded automation (ADR 0057).
        self.host_tweaks();
        // MIDI controllers (round 29, ADR 0062): what the tap heard since the last frame.
        self.controller_input();
        // Writing automation (ADR 0068): holds and releases, after the frame's messages.
        self.auto_write_settle();
        views::session::frame(self, ctx); // r33:launcher
        self.listen.sync_epoch(self.epoch); // r34:listen — a switched project's listens forgotten before agents' calls run
        crate::ai_mcp::frame(self, ctx); // r34:mcp — agents' calls, before the views draw
        self.ml.poll(); // r34:stems — model downloads and preparations
        crate::dance_live::frame_main(self, ctx); // r35:dancer — the dancers posed at what is heard
        crate::editor::frame(self, ctx); // r36:editor — the audio editor: its thread's results, an undo that moved the clip
        crate::transcribe_ui::run::frame(self, ctx); // r34:transcribe — Convert to MIDI
        self.host_notices(notices);
        // Hosted plug-ins that were loading in their helper when opened: in their view now
        // (ADR 0073).
        self.pump_hosted_opens();
        self.pump_capture();
        self.pump_analyser();
        self.poll_export();
        self.poll_recording();
        crate::strip_rec::tick(self); // r47:recorder — takes written off the audio thread, kept
        crate::strip_rec::drop_released(self, ctx); // r47:recorder — a take dragged onto a track
        self.poll_appearance(ctx);
        self.global_shortcuts(ctx);
        views::transport::title::sync(self, ctx);
        crate::shot_scene::tick(self, ctx); // r37:finish — CANTUS_SHOT_SCENE only
                                            // r37:fixes — an agent's preset audition plays with the browser closed too.
        if !self.presets.open && self.poll_preset_audition() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        self.sync_live_track();

        // Release auditions after 250 ms.
        let now = Instant::now();
        let mut i = 0;
        while i < self.auditions.len() {
            if now.duration_since(self.auditions[i].2) > Duration::from_millis(250) {
                let (track, pitch, _) = self.auditions.remove(i);
                self.engine.note_off(track, pitch);
            } else {
                i += 1;
            }
        }

        // The toolbar on top, the status bar below, the workspace between: every area of
        // the window a tab of the dock (ADR 0024 §5).
        let s = crate::kit::Style::current();
        let toolbar = (views::transport::HEIGHT * s.t.density).round();
        let status = (views::workspace_status::HEIGHT * s.t.density).round();
        egui::Panel::top(egui::Id::new("toolbar"))
            .frame(egui::Frame::NONE)
            .exact_size(toolbar)
            .resizable(false)
            .show(root, |ui| views::transport::show(self, ui));
        views::record_bar::banner(self, root); // r36:record — the recording mode's bar
        egui::Panel::bottom(egui::Id::new("status"))
            .frame(egui::Frame::NONE)
            .exact_size(status)
            .resizable(false)
            .show(root, |ui| views::workspace_status::show(self, ui));
        self.prepare_dock(egui::ViewportId::ROOT);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(s.t.panel))
            .show(root, |ui| views::workspace::show(self, ui));
        // Several screens (ADR 0148): the windows of their own, placed and shown.
        self.windows_frame(ctx);
        if self.hosts_overlays(egui::ViewportId::ROOT) {
            self.overlays(ctx);
        } else if self
            .workspace
            .panes()
            .iter()
            .any(|p| matches!(p, views::workspace::Pane::Device(_)))
        {
            // Its device tabs' editors draw here whichever window hosts the dialogs.
            self.device_editors(ctx);
        }
        self.every_pass(ctx);
        self.layouts.end_frame();

        self.sync_engine();
        self.poll_save(false);
        self.maybe_autosave();
        self.journal_tick();
        self.frame_end(ctx, frame_start);
    }

    /// The dialogs, cards and pickers: drawn in the pass of the window the user last
    /// clicked or typed in (ADR 0148 §3) — the main window's unless another has it.
    pub(crate) fn overlays(&mut self, ctx: &egui::Context) {
        self.dialogs(ctx);
        views::screens_map::frame(self, ctx); // multimon — Screens and windows (ADR 0148 §9)
        views::record_bar::frame(self, ctx); // r36:record — its questions
        views::interop::frame(self, ctx);
        views::export_dialog::show(self, ctx);
        views::tuning::show(self, ctx); // r42:tuning-face — Options ▸ Tuning…
        views::tuning::frame(self, ctx); // r42:tuning-face — its audition, MTS-ESP's master
        views::picker_warm::frame(self, ctx); // r42:tuning-face — pictures made ahead
        crate::video_export::frame(self, ctx); // r35:video — the video dialog and its export
        crate::transcribe_ui::view::show(self, ctx); // r34:transcribe
        crate::views::clip_make_panel::show(self, ctx); // r46:clip-make
        crate::editor::view::show(self, ctx); // r36:editor
        views::demos::frame(self, ctx);
        crate::ai_tools::listen::panel::frame(self, ctx); // r34:listen — the mastering assistant
        views::recovery::frame(self, ctx);
        views::unsaved::frame(self, ctx);
        views::verse::frame(self, ctx);
        views::picker::frame(self, ctx);
        views::link_picker::frame(self, ctx);
        crate::workflow::frame(self, ctx);
        crate::dance_import::frame(self, ctx); // r35:import
        views::warp_quantise::frame(self, ctx);
        crate::stems_ui::frame(self, ctx); // r34:stems — separations, and their panel
        views::modulator::popup::frame(self, ctx);
        // Round 31 (ADR 0069): the note-effect, groove and key lists.
        crate::notefx_menus::frame(self, ctx);
        crate::views::notes_from::frame(self, ctx); // r50:notes
        views::samples_browser::frame(self, ctx);
        views::audio_setup::frame(self, ctx);
        views::update::frame(self, ctx);
        views::appearance::pick(self, ctx);
    }

    /// What every window's pass ends with: the value pill, a handle's words, the focus ring.
    pub(crate) fn every_pass(&mut self, ctx: &egui::Context) {
        views::hint::value_pill(ctx);
        views::hint::from_cursor(ctx); // r39:ux-a — a resize edge or a handle says what it does (ADR 0109)
        crate::drive::frame(self, ctx); // r39:ux-a — a driven control's words, for the next frame (ADR 0109)
        design::paint_focus_ring(ctx, &theme::p());
    }

    /// The main window's frame's end: quitting, the frame time, the repaint policy.
    fn frame_end(&mut self, ctx: &egui::Context, frame_start: Instant) {
        if self.request_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && crate::freeze::keep_open_for_copies(self)
        {
            // Renders still copying into the project's folder: the window stays, its card
            // says so, and it closes when they are in (final review).
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            self.store_layouts(ctx);
            views::interop::stop_import(self);
            views::update::on_quit(self);
            self.close_session();
            crate::controllers::grid::release_all(self); // r33:launcher
        }

        let dt = frame_start.elapsed().as_secs_f32();
        if let Some(s) = self.windows.stats.as_mut() {
            s.note(None, f64::from(dt));
        }
        if self.frame_times.len() >= 120 {
            self.frame_times.remove(0);
        }
        self.frame_times.push(dt);
        self.tick(ctx);
    }

    /// The repaint policy (ADR 0024 §13): say what moves, and let the ticker ask for one
    /// frame at ≤ 60 Hz — or none at all when nothing does.
    fn tick(&mut self, ctx: &egui::Context) {
        if self.engine.is_playing() {
            ticker::moving(ctx, Reason::Playback);
        }
        if self.is_recording() {
            ticker::moving(ctx, Reason::Recording);
        }
        if !self.auditions.is_empty() {
            ticker::moving(ctx, Reason::Audition);
        }
        // Work in the background is collected ten times a second, not drawn at 60 (round 38:
        // the start-up plug-in scan of a fresh install drew the whole window 60 times a
        // second for as long as it ran — 36 % of a core).
        // r47:recorder — a recorder's take being written is collected as an export is.
        if self.export_in_progress() || self.plugins.scanning() || self.strip_rec.busy() {
            ticker::wake_after(ctx, Duration::from_millis(100));
        }
        // A hosted plug-in expects its requests served soon (CLAP `request_callback`): the
        // frame loop is the main thread's pump, so it keeps turning while one is loaded.
        if self.plugins.loaded_count() > 0 {
            ticker::moving(ctx, Reason::Plugins);
        }
        let m = self.engine.meters().master;
        if m[0].max(m[1]) > 1e-5 {
            ticker::moving(ctx, Reason::Meters);
        }
        // Listening's checkpoints let go when quiet: a frame then, idle or minimised.
        if let Some(after) = self.listen.quiet_wake(Instant::now()) {
            ticker::wake_after(ctx, after); // r34:listen
        }
        // Samples loading in the background (ADR 0050 §7): collect them and show how far.
        if self.engine.samples.loading() {
            ticker::wake_after(ctx, Duration::from_millis(50));
        }
        // A snapshot waiting for its zones' starts (at most 250 ms): look again soon.
        if self.engine.snapshot_pending() {
            ticker::wake_after(ctx, Duration::from_millis(5));
        }
        // A bake waiting for its trace (ADR 0057), a comp being merged (ADR 0058): carry
        // them on, and collect them when their worker is done, even with nothing else
        // moving.
        self.poll_merge();
        // Freezes and bounces rendering (round 29, ADR 0064).
        crate::freeze::tick(self, ctx);
        // Imports waiting for their analysis, a warped bounce being written (ADR 0061).
        if self.poll_warp() {
            ticker::wake_after(ctx, Duration::from_millis(50));
        }
        if self.modulators.pending_bake.is_some() || self.merge_job.is_some() {
            ticker::wake_after(ctx, Duration::from_millis(50));
        }
        // A save or an autosave being written: look again shortly to collect it.
        if self.autosave_job.is_some() || self.autosave_gathering.is_some() || self.save_in_flight()
        {
            ticker::wake_after(ctx, Duration::from_millis(100));
        }
        // An autosave that falls due: one wake-up at that moment, not a steady tick.
        if self.bus.is_dirty() && self.bus.revision() != self.autosaved_revision {
            let left = self
                .autosave_interval()
                .saturating_sub(self.last_autosave.elapsed());
            ticker::wake_after(ctx, left.max(Duration::from_millis(250)));
        }
        let tick = ticker::finish(ctx);
        // Several screens (ADR 0148 §10): the main window's pass is the windows' clock.
        self.drive_windows(ctx, tick);
        crate::repaint_log::frame(ctx);
    }

    /// The last two seconds' average frame time, in milliseconds (the stats readout).
    pub fn average_frame_ms(&self) -> f32 {
        if self.frame_times.is_empty() {
            0.0
        } else {
            self.frame_times.iter().sum::<f32>() / self.frame_times.len() as f32 * 1000.0
        }
    }

    /// For the tests (r42:arcus-polish2): the window's recent frames as if each took `ms`
    /// (what `figure::Quality::Auto` steps by — a slow machine without one).
    #[doc(hidden)]
    pub fn set_frame_ms_for_tests(&mut self, ms: f32) {
        self.frame_times.clear();
        self.frame_times.resize(120, ms / 1000.0);
    }
}

impl eframe::App for CantusApp {
    fn ui(&mut self, root: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.frame(root);
        // The taskbar going light or dark changes the automatic icon (read here, by the
        // real window only, at most every two seconds) — the icon's colours alone: the
        // whole look applied again made every cache keyed on the theme go cold and drew
        // the next frame as a first frame (round 39, fixes: the "stage_budget variance").
        if self.taskbar.poll() {
            self.follow_taskbar();
        }
        self.window_icon.sync(root.ctx(), frame);
    }
}

/// The layout's name dialog (final review): the kit's dialog in the middle of the window —
/// its panel and title bar, the name's field (it opens with the name selected; Enter
/// saves, Esc leaves), the kit's buttons, Save lit. Returns the words, whether to save and
/// whether to close.
fn layout_name_dialog(ctx: &egui::Context, mut name: String) -> (String, bool, bool) {
    use crate::kit::text::{self as ktext, Elide, Policy, Role, Text};
    use egui::{pos2, vec2, Align2, Rect};
    let s = crate::kit::Style::current();
    let k = s.k;
    let screen = ctx.content_rect();
    let size = vec2(360.0 * k, 150.0 * k).min(screen.size() - vec2(16.0, 16.0));
    let rect = Rect::from_center_size(screen.center(), size);
    let (mut save, mut close) = (false, false);
    egui::Area::new(egui::Id::new("cantus-layout-name"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            views::audio_parts::panel(ui, rect, &s);
            let head = Rect::from_min_size(rect.min, vec2(rect.width(), 32.0 * k));
            let glyph = crate::kit::glyph::Glyph::Inspector;
            if crate::kit::dialog::head(ui, head, &s, glyph, "layout.dialog_title") {
                close = true;
            }
            let x0 = rect.left() + 20.0 * k;
            let x1 = rect.right() - 20.0 * k;
            let label = Rect::from_min_max(
                pos2(x0, head.bottom() + 12.0 * k),
                pos2(x1, head.bottom() + 30.0 * k),
            );
            crate::kit::with_brush(ui.painter(), |b| {
                let _ = ktext::paint(
                    b,
                    label,
                    &Text::new(&t("layout.name"), Role::Body, s.t.text_dim)
                        .align(Align2::LEFT_CENTER)
                        .policy(Policy::Elide(Elide::End)),
                    s.tk(),
                );
            });
            let well = Rect::from_min_max(
                pos2(x0, label.bottom() + 4.0 * k),
                pos2(x1, label.bottom() + 4.0 * k + s.d(24.0)),
            );
            let hint = t("layout.name");
            let out = crate::kit::field::Field::new(egui::Id::new("layout-name"))
                .hint(&hint)
                .opens_when_shown()
                .show(ui, well, &mut name);
            match out.event {
                Some(crate::kit::field::Event::Commit) => save = out.enter,
                Some(crate::kit::field::Event::Cancel) => close = true,
                None => {}
            }
            // r51:panels — board 11's footer: Esc at the left, Cancel and Save at the right.
            let foot = Rect::from_min_max(
                pos2(
                    x0,
                    rect.bottom() - 14.0 * k - s.s(crate::kit::dialog::HEIGHT) - 26.0 * k,
                ),
                pos2(x1, rect.bottom()),
            );
            let mut row = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(foot)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let ok = !name.trim().is_empty();
            row.set_clip_rect(rect.shrink(1.0));
            let p = crate::kit::dialog_parts::footer_with(
                &mut row,
                None,
                Some(&t("layout.cancel")),
                Some(&t("layout.save")),
                ok,
            );
            save |= p.primary;
            close |= p.cancel && !crate::kit::field::active(ui.ctx());
        });
    // Esc with the field already let go leaves the dialog too — when it is what opened
    // last (r39:ux-b, ADR 0110).
    crate::esc::open(ctx, crate::esc::Layer::LayoutName);
    if !crate::kit::field::active(ctx) && crate::esc::take(ctx, crate::esc::Layer::LayoutName) {
        close = true;
    }
    (name, save, close)
}

/// What the application reads from disk before it can open — plain data, so the splash
/// reads it on a thread (ADR 0024 §12): the settings, the look, the layouts, the keymap.
pub struct Files {
    pub settings: Settings,
    pub settings_path: PathBuf,
    pub appearance: crate::kit::appearance::Appearance,
    pub appearance_path: PathBuf,
    pub layouts: Layouts,
    pub layouts_path: PathBuf,
    pub keymap: Keymap,
    pub keymap_path: PathBuf,
    /// The global controller map (round 29, ADR 0062), beside the keymap.
    pub controllers: cantus_core::controller::ControllerMap,
    pub controllers_path: PathBuf,
    /// What reading the global controller map's file found (kept beside as `.bad`, or not
    /// safe to save over).
    pub controllers_load: crate::controllers::GlobalLoad,
    /// The file the start-up project was read from, when it was one (round 29, review 2):
    /// known before the first compile, so its frozen renders are found then and the
    /// plug-ins they replace are never loaded.
    pub project_path: Option<PathBuf>,
}

impl Files {
    /// Read everything from `dir`, writing the files a fresh install should find there
    /// (the keymap, to be discovered and edited). Sets the interface language: an explicit
    /// `--locale` wins over the stored preference.
    pub fn read(dir: &Path, locale_from_flag: Option<i18n::Locale>) -> Files {
        let settings_path = settings::settings_path(dir);
        let mut settings = Settings::load(&settings_path);
        // The installer's privacy page: its update-check choice, applied once (round 26).
        settings::apply_installer_choices(dir, &mut settings);
        match locale_from_flag {
            Some(l) => i18n::set_locale(l),
            None => {
                if let Some(l) = settings.locale.as_deref().and_then(i18n::Locale::from_code) {
                    i18n::set_locale(l);
                }
            }
        }
        let (appearance, appearance_path) = views::appearance_file::load(dir);
        let layouts_path = layout::layouts_path(dir);
        let mut layouts = Layouts::load(&layouts_path);
        layouts.force();
        let keymap_path = crate::keymap::keymap_path(dir);
        let keymap = Keymap::load(&keymap_path);
        if !keymap_path.exists() {
            if let Err(e) = keymap.save(&keymap_path) {
                log::warn!("cannot write keymap file: {e}");
            }
        }
        let controllers_path = crate::controllers::global_path(dir);
        let (controllers, controllers_load) =
            crate::controllers::load_global_report(&controllers_path);
        Files {
            settings,
            settings_path,
            appearance,
            appearance_path,
            layouts,
            layouts_path,
            keymap,
            keymap_path,
            controllers,
            controllers_path,
            controllers_load,
            project_path: None,
        }
    }
}

/// r50 — the interface the settings' ASIO driver needs, when the system does not see it: that
/// driver is not loaded then (loading one without its interface has taken the program down).
/// The devices are listed (tens of ms) only for somebody on ASIO.
pub fn asio_unplugged(settings: &Settings) -> Option<String> {
    let asio = crate::audio_setup::recover::is_asio(settings.audio.driver.as_deref());
    if !asio || !cantus_engine::devices::asio_built() {
        return None;
    }
    let list = cantus_engine::hotplug::DeviceList::scan();
    let key = crate::audio_setup::plug::missing_at_start(settings, &list)?;
    log::warn!("audio: {key} is not plugged in; its ASIO driver is not loaded");
    Some(key)
}

/// Open the sound card the settings name — or the system's default when that one is gone,
/// or a silent engine when there is none at all.
pub fn start_engine(settings: &Settings) -> EngineHandle {
    match EngineHandle::start(&settings.audio.to_config()) {
        Ok(mut e) => {
            e.set_record_offset(settings.audio.record_offset_frames);
            e
        }
        Err(e) => {
            log::error!("audio: {e}");
            EngineHandle::dummy()
        }
    }
}

/// Where the application keeps the user's files: settings, look, layouts, keymap.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    if !linux_overridden() {
        return crate::linux_desktop::config_dir();
    }
    directories_fallback()
}

/// Linux keeps configuration and data in the XDG places (ADR 0065) unless
/// `CANTUS_DATA_DIR` or a portable copy puts everything in one folder.
#[cfg(target_os = "linux")]
fn linux_overridden() -> bool {
    std::env::var_os("CANTUS_DATA_DIR").is_some_and(|d| !d.is_empty())
        || cantus_update::install::portable_data_dir().is_some()
}

/// Show a file in the platform's file manager, selecting it where that is supported.
pub(crate) fn reveal(path: &Path) -> std::io::Result<std::process::Child> {
    #[cfg(target_os = "windows")]
    return std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(target_os = "macos")]
    return std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn();
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    return std::process::Command::new("xdg-open")
        .arg(path.parent().unwrap_or(path))
        .spawn();
}

/// The first real key pressed this frame, with its modifiers — or `None` while only
/// modifiers are held, so "Ctrl+…" can be typed without the Ctrl itself being captured.
fn captured_binding(ctx: &egui::Context) -> Option<crate::keymap::Binding> {
    ctx.input(|i| {
        let m = i.modifiers;
        i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                ..
            } if *key != egui::Key::Escape => Some(crate::keymap::Binding {
                key: *key,
                command: m.command,
                shift: m.shift,
                alt: m.alt,
            }),
            // Ctrl+C / X / V arrive as clipboard events, never as keys (ADR 0036).
            e => crate::keymap::captured_clipboard_binding(e, m),
        })
    })
}

/// Where the app keeps what is the user's and not a project's: presets, recordings with no
/// project, autosaves.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    if !linux_overridden() {
        return crate::linux_desktop::data_dir();
    }
    directories_fallback()
}

fn directories_fallback() -> PathBuf {
    // `CANTUS_DATA_DIR` puts everything elsewhere: the soak harness and the crash tests
    // run whole sessions without touching the user's own folder.
    if let Some(dir) = std::env::var_os("CANTUS_DATA_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    // A portable copy (ADR 0032) keeps everything beside its executable.
    if let Some(dir) = cantus_update::install::portable_data_dir() {
        return dir;
    }
    // macOS: the system's place for an application's own files (ADR 0066).
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        return PathBuf::from(home).join("Library/Application Support/Cantus");
    }
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                let mut p = PathBuf::from(h);
                p.push(".local/share");
                p.into_os_string()
            })
        })
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Cantus")
}

/// A new project that already makes a sound: one track, one 4-bar clip, a small motif.
/// What a new session opens with: keys and a kit, already playing a groove.
///
/// A DAW that opens on silence asks the musician to build a drum machine before they can
/// hear anything; this one opens on four bars of kick, snare and hats with a motif over
/// them, looping, so the first thing that happens is music. Each drum is **its own
/// track** with a one-pad kit — its own mixer strip, its own inserts, its own row in the
/// channel rack — which is the arrangement a musician who wants to treat the kick and the
/// snare differently needs, and the one FL's channel rack is built around.
///
/// [`starter_project`] is the smaller fixture the tests use; keeping the two apart means
/// a change to the groove cannot break a test about undo.
/// The shipped pads carry English names in `cantus-core`, which does no i18n. This maps
/// those onto the interface language; a name the user typed is left alone.
pub fn localized_pad_name(pad: &cantus_core::DrumPad) -> String {
    let key = match pad.name.as_str() {
        "Kick" => "pad.name.kick",
        "Rim" => "pad.name.rim",
        "Snare" => "pad.name.snare",
        "Closed hat" => "pad.name.closed_hat",
        "Open hat" => "pad.name.open_hat",
        "Low tom" => "pad.name.low_tom",
        "High tom" => "pad.name.high_tom",
        other => {
            return views::pulsus_editor::localized_name(other).unwrap_or_else(|| pad.name.clone())
        }
    };
    t(key)
}

pub fn welcome_project() -> Project {
    use cantus_core::{DrumPad, PulsusParams};
    let mut p = Project::new(t("app.untitled"));
    let bars2 = Ticks::beats(8);
    let length = Ticks::beats(16);
    p.loop_region = Some(cantus_core::LoopRegion {
        start: Ticks::ZERO,
        end: length,
    });
    p.loop_enabled = true;

    // Keys: a two-bar motif, repeating.
    let mut keys = p.make_track(t("track.keys"));
    let mut clip = p.make_clip(t("clip.motif"), Ticks::ZERO, length);
    clip.content_length = Some(bars2);
    let motif = [
        (0, 60),
        (1, 64),
        (2, 67),
        (3, 72),
        (4, 71),
        (5, 67),
        (6, 64),
        (7, 60),
    ];
    for (beat, pitch) in motif {
        let n = p.make_note(Ticks::beats(beat), Ticks::QUARTER - Ticks(60), pitch, 96);
        clip.notes.push(n);
    }
    keys.clips.push(clip);
    keys.gain_db = -6.0;
    p.tracks.push(keys);

    // The kit, one drum per track. Steps are 1/16ths over two bars.
    let step = Ticks::SIXTEENTH;
    let drum = |p: &mut Project, name: String, pads: Vec<DrumPad>, hits: &[(i64, u8, u8)]| {
        let mut t = p.make_track(name.clone());
        let pads = pads
            .into_iter()
            .map(|mut pad| {
                pad.name = localized_pad_name(&pad);
                pad
            })
            .collect();
        t.instrument = InstrumentSpec::Pulsus(PulsusParams::of(pads));
        let mut clip = p.make_clip(name, Ticks::ZERO, length);
        clip.content_length = Some(bars2);
        for (at, pitch, velocity) in hits {
            let n = p.make_note(step * *at, step, *pitch, *velocity);
            clip.notes.push(n);
        }
        t.clips.push(clip);
        p.tracks.push(t);
    };
    drum(
        &mut p,
        t("track.kick"),
        vec![DrumPad::kick()],
        &[(0, 36, 118), (10, 36, 100), (16, 36, 118), (26, 36, 104)],
    );
    drum(
        &mut p,
        t("track.snare"),
        vec![DrumPad::snare()],
        &[
            (4, 38, 110),
            (12, 38, 112),
            (20, 38, 110),
            (28, 38, 114),
            (30, 38, 46),
        ],
    );
    let mut hats = Vec::new();
    for i in (0..32).step_by(2) {
        let open = i == 14 || i == 30;
        let velocity = if i % 4 == 0 { 96 } else { 70 };
        hats.push((i, if open { 46 } else { 42 }, velocity));
    }
    drum(
        &mut p,
        t("track.hihat"),
        vec![DrumPad::closed_hat(), DrumPad::open_hat()],
        &hats,
    );
    p
}

pub fn starter_project() -> Project {
    let mut p = Project::new(t("app.untitled"));
    let mut track = p.make_track(tf("track.new_name", &[("n", &1)]));
    let mut clip = p.make_clip(t("clip.new"), Ticks::ZERO, Ticks::beats(16));
    let motif = [(0, 60), (1, 64), (2, 67), (3, 72)];
    for (beat, pitch) in motif {
        let n = p.make_note(Ticks::beats(beat), Ticks::QUARTER - Ticks(60), pitch, 100);
        clip.notes.push(n);
    }
    track.clips.push(clip);
    p.tracks.push(track);
    p
}

/// ADR 0003 guardrail: 20 000 notes in one clip, 8 tracks.
pub fn stress_project() -> Project {
    let mut p = Project::new("Stress");
    for t in 0..8 {
        let mut track = p.make_track(format!("Stress {}", t + 1));
        let mut clip = p.make_clip("Dense", Ticks::ZERO, Ticks::beats(640));
        let mut x = 12345u64 + t as u64;
        for i in 0..20_000 {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let pitch = 36 + ((x >> 33) % 60) as u8;
            let vel = 40 + ((x >> 40) % 87) as u8;
            let n = p.make_note(
                Ticks::SIXTEENTH * (i as i64 % 10_240),
                Ticks::SIXTEENTH,
                pitch,
                vel,
            );
            clip.notes.push(n);
        }
        clip.notes.sort_by_key(|n| (n.start, n.pitch));
        track.clips.push(clip);
        p.tracks.push(track);
    }
    p
}
