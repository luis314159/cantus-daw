//! The views. Each is a plain function `show(app, ui)`; state that must survive between
//! frames lives in a small struct owned by `CantusApp`.
//!
//! The window is a workspace (ADR 0024 §5): every view is a tab of the dock
//! ([`workspace`]), under the toolbar ([`transport`]) and over the status bar
//! ([`workspace_status`]).

pub mod about;
pub mod appearance;
pub mod appearance_file;
mod appearance_light; // r51:theme
pub mod appearance_logo; // r51:panels — Logo and icon (R3)
pub mod appearance_look;
pub mod appearance_panels;
pub mod appearance_preview; // r45:looks — the look rows' previews (ADR 0177)
pub mod appearance_shows; // r45:looks — the previews' painters (ADR 0177)
pub mod appearance_shows_inserts; // r47:inserts — the insert panel's two looks (ADR 0181 §6)
pub mod ara_menu; // r36:ara — the clip menu's ARA section (ADR 0097)
pub mod arrangement;
pub mod audio_art;
pub mod audio_chip;
pub mod audio_drivers;
pub mod audio_firstrun;
pub mod audio_notice;
pub mod audio_parts;
pub mod audio_popover;
pub mod audio_popover_lists;
pub mod audio_recover; // r50:desk — an interface that stops (ADR 0192)
pub mod audio_routing;
pub mod audio_setup;
pub mod auto_curve;
pub mod auto_editor;
pub mod auto_modes;
pub mod bars;
pub mod channel_rack;
pub mod clip_browser;
mod clip_make_more; // r46:clip-make
pub mod clip_make_panel; // r46:clip-make
mod clip_make_picture; // r46:clip-make
mod clip_make_rows; // r46:clip-make
pub mod clips_chrome;
pub mod comp_editor;
pub mod controllers;
pub mod demos;
pub mod device_chrome;
/// A drum kit's row names in the interface's language (round 28).
pub mod drum_names;
pub mod eq_editor;
pub mod export;
pub mod export_dialog;
pub mod export_rows;
pub mod fx;
pub mod grooves; // r46:grooves (ADR 0178): the Grooves panel
pub mod grooves_paint; // r46:grooves
pub mod grooves_rows; // r46:grooves
pub mod grooves_save; // r46:grooves
pub mod hint;
pub mod history;
pub mod input_well; // r46:input-well — a strip's input row, menu and well (ADR 0176)
pub mod inspector;
pub mod inst;
pub mod interop;
pub mod link_picker;
pub mod mixer;
pub mod modulator;
pub mod notes_from; // r50:notes (ADR 0191)
pub mod owner_look; // r40:look
pub mod owner_look_desk; // r48:desk — the desk's look choices (ADR 0184)
pub mod owner_look_more; // r45:looks — round 45's look choices (ADR 0177)
pub mod palette;
pub mod piano_roll;
pub mod piano_roll_settings; // r51:w-editors
pub mod picker;
pub mod picker_cover;
pub mod picker_details;
pub mod picker_grid;
pub mod picker_keys;
pub mod picker_layout;
pub mod picker_panel;
pub mod picker_side;
pub mod picker_snap;
pub mod picker_thumbs;
pub mod picker_warm; // r42:tuning-face — the picker's pictures made during idle (BACKLOG §6j)
pub mod pitch;
pub mod pitch_lane;
pub mod plugin_notice;
pub mod preset_browser; // r37:library
pub mod preset_browser_keys; // r37:library
pub mod preset_browser_rows; // r37:library
mod ruler_mark; // r51:theme
pub mod start_page;
pub mod strip_outs; // r47:inserts — a strip's output: master, strip or device output (ADR 0181 §7)
pub mod strip_rec; // r47:recorder — the recorder on the strip's face (ADR 0182)
pub mod template_name;
/// r39:el-arrange — a track's own icon: the library and its picker (ADR 0113).
pub mod track_glyphs;
pub mod video_export; // r35:video — the video dialog (ADR 0088)
                      // Round 29 (ADR 0064): freezing and low-latency monitoring on screen.
pub mod clipfx_settings;
pub mod drum_blocks; // r46:drum-song (ADR 0179): the song blocks' lane
pub mod drum_grid; // r45:roll-views (ADR 0172): a kit's named rows
pub mod drum_grid_feel; // r47:drummer (ADR 0183): each row's swing and humanise
pub mod drum_grid_groups; // r46:drum-song (ADR 0179): the strokes grouped under their piece
pub mod drum_grid_look; // r48:drum
pub mod drum_grid_paint; // r46:drum-song (ADR 0179): the grouped grid drawn
pub mod drum_grid_repeat; // r47:drummer (ADR 0183): note repeat's card and its strokes
pub mod freeze_monitor;
pub mod freeze_view;
pub mod mixer_inserts; // r37:finish — the insert panel (ADR 0103)
pub mod plugin_view;
pub mod plugin_view_inst;
pub mod plugins;
pub mod pulsus_editor;
pub mod record_bar; // r36:record (ADR 0092): the banner, the questions, the popover rows
pub mod record_options;
pub mod recovery;
pub mod ripple_settings; // r40:ripple
pub mod room; // r39:el-views — the design's names for the tokens
pub mod route_menu;
pub mod routing;
pub mod samples_browser;
pub mod samples_content;
pub mod samples_detail; // r37:finish — the chosen sound's card (ADR 0103)
pub mod samples_paint;
pub mod samples_peaks; // r37:finish — a WAV thumbnail read in pieces (ADR 0103)
pub mod samples_thumbs; // r37:finish — the browser's row details (ADR 0103)
/// Painting an engraved score (round 32, ADR 0075).
pub mod score_bar;
pub mod score_drag; // r51:conductor
mod score_empty; // r51:conductor
pub mod score_margin; // r51:conductor
mod score_menus; // r51:conductor
pub mod score_paint;
pub mod score_part; // r51:conductor
pub mod score_view;
pub mod screens_map; // multimon — Screens and windows (ADR 0148 §9)
pub mod session; // r33:launcher
pub mod settings_audio;
pub mod tab_view; // r45:roll-views (ADR 0172): the tab lane under the piano roll
pub mod transport;
pub mod tuning; // r42:tuning-face — Options ▸ Tuning… (ADR 0155, 0156)
pub mod unsaved;
pub mod update;
pub mod verse;
pub mod warp;
pub mod warp_quantise;
pub mod window_bar; // multimon — a window of its own's bar (ADR 0148 §4)
pub mod workspace;
pub mod workspace_device;
pub mod workspace_fold; // r39:ux-b
pub mod workspace_frame;
pub mod workspace_settings;
pub mod workspace_skin;
pub mod workspace_status;
pub mod workspace_style;
pub mod workspace_ticker;
pub mod workspace_widgets;

use cantus_core::{Ticks, PPQ};

pub fn ticks_to_beats(t: Ticks) -> f32 {
    t.0 as f32 / PPQ as f32
}

pub fn beats_to_ticks(b: f32) -> Ticks {
    Ticks((b * PPQ as f32).round() as i64)
}

/// Grid choices for snapping (label key, ticks).
pub const GRIDS: [(&str, i64); 8] = [
    ("grid.bar", PPQ * 4),
    ("grid.half", PPQ * 2),
    ("grid.quarter", PPQ),
    ("grid.eighth", PPQ / 2),
    ("grid.sixteenth", PPQ / 4),
    ("grid.thirtysecond", PPQ / 8),
    ("grid.triplet8", PPQ / 3),
    ("grid.triplet16", PPQ / 6),
];
