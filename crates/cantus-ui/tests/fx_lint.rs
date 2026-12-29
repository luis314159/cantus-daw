//! The effect editors keep the look (ADR 0024 §3, §4, §14): no bare words and no stock
//! egui widget in the files that draw them, no text painted unmeasured, no font named by
//! size, no colour spelled out or read from the old palette — everything goes through the
//! kit (`views/fx/controls.rs`, `views/fx/canvas.rs`) and its tokens.

use std::path::PathBuf;

/// Every file of the effect editors, the device frame and the hosted plug-ins' editor:
/// all on the kit. Every file under `views/fx/` is checked without being named (the walk
/// in the test; integration review: new helpers there were missed); a new file of theirs
/// elsewhere goes here.
const ON_THE_KIT: &[&str] = &[
    "views/comp_editor.rs",
    // r35:dancer — Saltator's window (ADR 0087).
    // r37:scene — Chorda's scene (ADR 0104): its palette is kit/skin/scene.rs.
    "views/inst/chorda_scene.rs",
    "views/inst/chorda_scene_geo.rs",
    "views/inst/chorda_scene_gear.rs",
    "views/inst/chorda_scene_mesh.rs",
    "views/inst/chorda_scene_piano.rs",
    "views/inst/chorda_scene_raster.rs",
    "views/inst/chorda_scene_room.rs",
    "views/inst/chorda_scene_shade.rs",
    "views/inst/chorda_scene_view.rs",
    // r42:arcus-look — Arcus's picture (ADR 0126's amendment): its palette is
    // kit/skin/scene_bowed.rs.
    "views/inst/arcus_draw.rs",
    "views/inst/arcus_draw_body.rs",
    "views/inst/chorda_scene_px_bowed.rs",
    "scene/bowed.rs",
    "scene/bowed_draw.rs",
    "scene/bowed_fit.rs",
    "scene/bowed_head.rs",
    "scene/bowed_mesh.rs",
    "scene/bowed_props.rs",
    // r51:halitus — the saxophone on its stage: its palette is kit/skin/boards_halitus.rs.
    "views/inst/halitus.rs",
    "views/inst/halitus_art.rs",
    "views/inst/halitus_front.rs",
    "views/inst/halitus_front_bands.rs",
    "views/inst/halitus_front_hands.rs",
    "views/inst/halitus_front_parts.rs",
    "views/inst/halitus_read.rs",
    "views/inst/halitus_reed.rs",
    "views/inst/halitus_scene.rs",
    "views/inst/halitus_vib.rs",
    // r49:tympanum — the Proscenium face and the editor under it (ADR 0190).
    "views/inst/tympanum.rs",
    "views/inst/tympanum_bake.rs",
    "views/inst/tympanum_cards.rs",
    "views/inst/tympanum_console.rs",
    "views/inst/tympanum_face.rs",
    "views/inst/tympanum_face_mixer.rs",
    "views/inst/tympanum_kit_change.rs",
    "views/inst/tympanum_kits.rs",
    "views/inst/tympanum_mics.rs",
    "views/inst/tympanum_piece.rs",
    "views/inst/tympanum_row.rs",
    "views/inst/tympanum_stage.rs",
    "views/inst/tympanum_strips.rs",
    "views/inst/tympanum_voice.rs",
    // r51:faces3 — Exemplar's station (ADR 0190): its palette is kit/skin/boards_exemplar.rs.
    "views/inst/sampler_station.rs",
    "views/inst/sampler_station_glass.rs",
    "views/inst/sampler_station_rows.rs",
    "views/inst/dancer.rs",
    "views/inst/dancer_controls.rs",
    "views/inst/dancer_moves.rs",
    "views/inst/dancer_pick.rs",
    "views/inst/dancer_stage.rs",
    // Round 29, warp (ADR 0061).
    "views/warp.rs",
    "views/warp_bar.rs",
    "views/warp_quantise.rs",
    "views/inspector_warp.rs",
    "views/arrangement_warp.rs",
    "views/comp_editor/desk.rs",
    "views/comp_editor/history.rs",
    "views/comp_editor/key.rs",
    "views/comp_editor/transfer.rs",
    // r51:faces4 — Comprimo's paper and needle: its palette is kit/skin/boards_comprimo.rs.
    "views/comp_editor/paper.rs",
    "views/comp_editor/paper_chart.rs",
    "views/comp_editor/paper_deck.rs",
    "views/comp_editor/paper_key.rs",
    "views/eq_editor.rs",
    "views/eq_editor_display.rs",
    "views/eq_editor_panel.rs",
    "views/eq_editor_parse.rs",
    "views/fx/anulus.rs",
    "views/fx/canvas.rs",
    "views/fx/concentus.rs",
    "views/fx/controls.rs",
    "views/fx/deesser.rs",
    "views/fx/discrimen.rs",
    "views/fx/flexus.rs",
    "views/fx/fluctus.rs",
    "views/fx/frame.rs",
    "views/fx/gate.rs",
    "views/fx/host.rs",
    "views/fx/impetus.rs",
    "views/fx/limiter.rs",
    "views/fx/maximizer.rs",
    "views/fx/maximizer_bands.rs",
    "views/fx/maximizer_cards.rs",
    "views/fx/maximizer_curve.rs",
    "views/fx/maximizer_demo.rs",
    "views/fx/maximizer_display.rs",
    "views/fx/maximizer_learn.rs",
    "views/fx/maximizer_meters.rs",
    "views/fx/mod.rs",
    "views/fx/multiband.rs",
    "views/fx/phasis.rs",
    "views/fx/saturator.rs",
    "views/fx/saturator_curve.rs",
    "views/fx/saturator_harm.rs",
    "views/fx/space.rs",
    "views/fx/space_curve.rs",
    "views/fx/space_tail.rs",
    "views/fx/speculum.rs",
    "views/fx/stereo.rs",
    "views/fx/stereo_map.rs",
    "views/fx/stereo_scope.rs",
    "views/fx/tonsor.rs",
    "views/fx/tonus.rs",
    "views/fx/tonus_demo.rs",
    "views/fx/tonus_graph.rs",
    "views/fx/tonus_keys.rs",
    "views/fx/translatio.rs",
    "views/fx/tremor.rs",
    "views/fx/vibrans.rs",
    "views/fx/cribrum.rs",      // fx:contract
    "views/fx/fragor.rs",       // fx:contract
    "views/fx/lapsus.rs",       // fx:contract
    "views/fx/vetus.rs",        // fx:contract
    "views/fx/libra.rs",        // fx:contract
    "views/fx/tabula.rs",       // fx3:contract
    "views/fx/tabula_faces.rs", // fx3:contract
    "views/fx/saltus.rs",       // fx3:contract
    "views/fx/rota.rs",         // fx3:contract
    "views/fx/arca.rs",         // fx3:contract
    "views/arrangement_markers.rs",
    "views/arrangement_tempo.rs",
    "views/bars.rs",
    "views/pitch.rs",
    "views/pitch_bar.rs",
    "views/pitch_input.rs",
    "views/pitch_lane.rs",
    "views/pitch_paint.rs",
    "views/pitch_panel.rs",
    "views/plugin_notice.rs",
    // Round 29, freeze (ADR 0064).
    "views/freeze_view.rs",
    "views/freeze_monitor.rs",
    "views/plugins.rs",
    "views/audio_notice.rs",
    // Round 29, controllers (ADR 0062): the mappings pane.
    "views/controllers.rs",
];

/// What a file on the kit never says.
const BANNED: &[(&str, &str)] = &[
    (
        "selectable_label",
        "a bare text toggle: controls::led or controls::segmented",
    ),
    (
        "selectable_value",
        "a bare text toggle: controls::segmented",
    ),
    ("toggle_value", "a bare text toggle: controls::led"),
    ("ui.button(", "a stock button: controls::key"),
    ("small_button", "a stock button: controls::key"),
    ("egui::Button", "a stock button: controls::key"),
    (
        "ComboBox",
        "a stock combo box: controls::field and controls::list",
    ),
    ("menu_button", "a stock menu: frame::popup_list"),
    ("radio_value", "a stock radio: controls::segmented"),
    ("checkbox(", "a stock checkbox: controls::led"),
    ("RichText", "loose words: kit text in a box"),
    ("ui.label(", "loose words: kit text in a box"),
    ("painter.text(", "text painted unmeasured: canvas::put"),
    ("p.text(", "text painted unmeasured: canvas::put"),
    ("FontId", "a font by size: a text role"),
    ("theme::p()", "the old palette: the kit's tokens"),
    ("Color32::from_rgb", "a colour spelled out: a token"),
    ("sheet_rgb(", "a colour spelled out: a skin sheet's token"),
    ("Color32::from_gray", "a colour spelled out: a token"),
    ("Color32::WHITE", "a colour spelled out: a token"),
    ("Color32::BLACK", "a colour spelled out: a token"),
    (
        "on_hover_text",
        "an egui tooltip: the help line (kit::hint)",
    ),
];

#[test]
fn the_editors_on_the_kit_say_no_bare_word_and_draw_no_stock_widget() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    let mut files: Vec<String> = ON_THE_KIT.iter().map(|s| s.to_string()).collect();
    for e in std::fs::read_dir(src.join("views").join("fx")).unwrap() {
        let name = e.unwrap().file_name().to_string_lossy().into_owned();
        if name.ends_with(".rs") {
            files.push(format!("views/fx/{name}"));
        }
    }
    files.sort();
    files.dedup();
    assert!(files.iter().any(|f| f == "views/fx/speculum_draw.rs"));
    for rel in &files {
        let text = std::fs::read_to_string(src.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        let mut in_tests = false;
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("#[cfg(test)]") {
                in_tests = true;
            }
            if in_tests || code.starts_with("//") {
                continue;
            }
            for (bad, why) in BANNED {
                if line.contains(bad) {
                    found.push(format!("src/{rel}:{}: `{bad}` — {why}", n + 1));
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
