//! Internationalization (ADR 0007). No UI string is written inline: every label goes
//! through [`t`] / [`tf`].

use std::sync::{OnceLock, RwLock};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Es,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::En, Locale::Es];

    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Es => "es",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Es => "Español",
        }
    }

    pub fn from_code(code: &str) -> Option<Locale> {
        Locale::ALL.into_iter().find(|l| l.code() == code)
    }

    /// The main table, then one file per plug-in (`locales/fx/`), so each plug-in's
    /// strings are owned by its own file.
    fn sources(self) -> &'static [&'static str] {
        match self {
            Locale::En => &[
                include_str!("../locales/en.txt"),
                include_str!("../locales/fx/eq.en.txt"),
                include_str!("../locales/fx/compressor.en.txt"),
                include_str!("../locales/fx/limiter.en.txt"),
                include_str!("../locales/fx/space.en.txt"),
                include_str!("../locales/fx/multiband.en.txt"),
                include_str!("../locales/fx/deesser.en.txt"),
                include_str!("../locales/fx/gate.en.txt"),
                include_str!("../locales/areas/host.en.txt"),
                include_str!("../locales/areas/export.en.txt"),
                include_str!("../locales/areas/engine.en.txt"),
                include_str!("../locales/areas/interop.en.txt"),
                include_str!("../locales/areas/instruments.en.txt"),
                include_str!("../locales/inst/wavetable.en.txt"),
                include_str!("../locales/inst/analog.en.txt"),
                include_str!("../locales/inst/fm.en.txt"),
                include_str!("../locales/inst/sampler.en.txt"),
                include_str!("../locales/inst/bass.en.txt"),
                include_str!("../locales/inst/epiano.en.txt"),
                include_str!("../locales/inst/organ.en.txt"),
                include_str!("../locales/inst/pulsus.en.txt"),
                include_str!("../locales/areas/kit.en.txt"),
                include_str!("../locales/areas/workspace.en.txt"),
                include_str!("../locales/areas/mixer.en.txt"),
                include_str!("../locales/areas/inspector.en.txt"),
                include_str!("../locales/areas/effects.en.txt"),
                include_str!("../locales/areas/views.en.txt"),
                include_str!("../locales/fx/saturator.en.txt"),
                include_str!("../locales/fx/stereo.en.txt"),
                include_str!("../locales/fx/maximizer.en.txt"),
                include_str!("../locales/areas/recording.en.txt"),
                include_str!("../locales/areas/audioclips.en.txt"),
                include_str!("../locales/areas/master.en.txt"),
                include_str!("../locales/areas/demos.en.txt"),
                include_str!("../locales/areas/devices.en.txt"),
                include_str!("../locales/areas/audio_recover.en.txt"), // r50:desk
                include_str!("../locales/areas/strip_monitor.en.txt"), // r50:desk
                include_str!("../locales/areas/community.en.txt"),     // r50:desk
                include_str!("../locales/areas/linux.en.txt"),
                include_str!("../locales/areas/automation.en.txt"),
                include_str!("../locales/areas/picker.en.txt"),
                include_str!("../locales/areas/samples.en.txt"),
                include_str!("../locales/areas/swap.en.txt"),
                include_str!("../locales/areas/hosted.en.txt"),
                include_str!("../locales/areas/verse.en.txt"),
                include_str!("../locales/areas/update.en.txt"),
                include_str!("../locales/areas/ship.en.txt"),
                include_str!("../locales/areas/perf.en.txt"),
                include_str!("../locales/areas/about.en.txt"),
                include_str!("../locales/areas/export_audio.en.txt"),
                include_str!("../locales/areas/recovery.en.txt"),
                include_str!("../locales/areas/clipboard.en.txt"),
                include_str!("../locales/areas/save.en.txt"),
                include_str!("../locales/areas/links.en.txt"),
                include_str!("../locales/areas/routing.en.txt"),
                include_str!("../locales/areas/cables.en.txt"),
                include_str!("../locales/areas/matrix.en.txt"),
                include_str!("../locales/areas/look.en.txt"),
                include_str!("../locales/areas/gestures.en.txt"),
                include_str!("../locales/fx/concentus.en.txt"),
                include_str!("../locales/fx/flexus.en.txt"),
                include_str!("../locales/fx/phasis.en.txt"),
                include_str!("../locales/fx/tremor.en.txt"),
                include_str!("../locales/fx/vibrans.en.txt"),
                include_str!("../locales/fx/anulus.en.txt"),
                include_str!("../locales/areas/aula.en.txt"), // r39:conv
                include_str!("../locales/fx/delay.en.txt"),   // r39:delay
                include_str!("../locales/fx/translatio.en.txt"),
                include_str!("../locales/fx/fluctus.en.txt"),
                include_str!("../locales/fx/tonsor.en.txt"),
                include_str!("../locales/fx/impetus.en.txt"),
                include_str!("../locales/fx/discrimen.en.txt"),
                include_str!("../locales/fx/speculum.en.txt"),
                include_str!("../locales/fx/tonus.en.txt"),
                include_str!("../locales/fx/cribrum.en.txt"), // fx:contract
                include_str!("../locales/fx/fragor.en.txt"),  // fx:contract
                include_str!("../locales/fx/lapsus.en.txt"),  // fx:contract
                include_str!("../locales/fx/vetus.en.txt"),   // fx:contract
                include_str!("../locales/fx/libra.en.txt"),   // fx:contract
                include_str!("../locales/fx/tabula.en.txt"),  // fx3:contract
                include_str!("../locales/fx/saltus.en.txt"),  // fx3:contract
                include_str!("../locales/fx/rota.en.txt"),    // fx3:contract
                include_str!("../locales/fx/arca.en.txt"),    // fx3:contract
                include_str!("../locales/fx/loquax.en.txt"),  // fxa:contract
                include_str!("../locales/fx/fractus.en.txt"), // fxa:contract
                include_str!("../locales/fx/caelum.en.txt"),  // fxa:contract
                include_str!("../locales/fx/controllers.en.txt"), // fxd:contract
                include_str!("../locales/fx/vinculum.en.txt"), // fxb:contract
                include_str!("../locales/fx/lenis.en.txt"),   // fxb:contract
                include_str!("../locales/fx/cedo.en.txt"),    // fxb:contract
                include_str!("../locales/fx/purus.en.txt"),   // fxc:contract
                include_str!("../locales/fx/comparatio.en.txt"), // fxc:contract
                include_str!("../locales/fx/nitor.en.txt"),   // r41:contract
                include_str!("../locales/fx/fragor_pedal.en.txt"), // r41:contract
                include_str!("../locales/inst/chorda.en.txt"),
                include_str!("../locales/areas/topbar.en.txt"),
                include_str!("../locales/areas/pitch.en.txt"),
                include_str!("../locales/areas/modulators.en.txt"),
                include_str!("../locales/areas/comping.en.txt"),
                include_str!("../locales/areas/drums.en.txt"),
                include_str!("../locales/areas/tempo.en.txt"),
                include_str!("../locales/areas/warp.en.txt"),
                include_str!("../locales/areas/controllers.en.txt"),
                include_str!("../locales/areas/isolation.en.txt"),
                include_str!("../locales/areas/freeze.en.txt"),
                include_str!("../locales/areas/macos.en.txt"),
                include_str!("../locales/areas/automodes.en.txt"),
                include_str!("../locales/areas/notefx.en.txt"),
                include_str!("../locales/areas/clipfx.en.txt"),
                include_str!("../locales/areas/start.en.txt"), // fx3:start
                include_str!("../locales/areas/workflow.en.txt"),
                include_str!("../locales/areas/hostedview.en.txt"),
                include_str!("../locales/areas/skin.en.txt"),
                include_str!("../locales/areas/score.en.txt"),
                include_str!("../locales/areas/session.en.txt"),
                include_str!("../locales/areas/sync.en.txt"),
                include_str!("../locales/areas/mpe.en.txt"),
                include_str!("../locales/areas/ai.en.txt"),
                include_str!("../locales/areas/listen.en.txt"),
                include_str!("../locales/areas/stems.en.txt"),
                include_str!("../locales/areas/transcribe.en.txt"),
                include_str!("../locales/areas/dance.en.txt"),
                include_str!("../locales/areas/cast.en.txt"),
                include_str!("../locales/areas/dance_import.en.txt"),
                include_str!("../locales/areas/video.en.txt"),
                include_str!("../locales/areas/stage.en.txt"),
                include_str!("../locales/areas/record.en.txt"),
                include_str!("../locales/areas/mix.en.txt"),
                include_str!("../locales/areas/external.en.txt"),
                include_str!("../locales/areas/editor.en.txt"),
                include_str!("../locales/areas/ara.en.txt"),
                include_str!("../locales/areas/slicer.en.txt"), // r37
                include_str!("../locales/areas/padout.en.txt"), // r37
                include_str!("../locales/areas/library.en.txt"), // r37
                include_str!("../locales/areas/scorecard.en.txt"), // r37
                include_str!("../locales/areas/scene.en.txt"),  // r37:scene
                include_str!("../locales/areas/ux_signs.en.txt"), // r39:ux-a
                include_str!("../locales/areas/el_views.en.txt"), // r39:el-views
                include_str!("../locales/areas/lo_mixer.en.txt"), // r39:lo-mixer
                include_str!("../locales/areas/ux_panels.en.txt"), // r39:ux-b
                include_str!("../locales/areas/arrange.en.txt"), // r39:el-arrange
                include_str!("../locales/areas/lo_arrange.en.txt"), // r39:lo-arrange
                include_str!("../locales/areas/ripple.en.txt"), // r40:ripple
                include_str!("../locales/areas/owner_look.en.txt"), // r40:look
                include_str!("../locales/areas/pads.en.txt"),   // r40:pads
                include_str!("../locales/areas/tympanum.en.txt"), // r40:p3
                include_str!("../locales/areas/tympanum-bake.en.txt"), // r43:tympanum
                include_str!("../locales/areas/fides.en.txt"),  // r41:contract
                include_str!("../locales/areas/arcus.en.txt"),  // r42:contract
                include_str!("../locales/areas/arcus_upper.en.txt"), // r42:arcus-upper
                include_str!("../locales/areas/tuning.en.txt"), // r42:contract
                include_str!("../locales/areas/strings_rec.en.txt"), // r42:contract
                include_str!("../locales/areas/arcus_expr.en.txt"), // r42 arcus-expr
                include_str!("../locales/areas/arcus_fiddle.en.txt"), // r42 fiddle
                include_str!("../locales/areas/arcus_classical.en.txt"), // r42 arcus-classical
                include_str!("../locales/areas/halitus.en.txt"), // r51:sax
                include_str!("../locales/areas/tempo_digits.en.txt"), // r51:w-editors
                include_str!("../locales/areas/key_names.en.txt"), // r51:w-editors
                include_str!("../locales/areas/roll51.en.txt"), // r51:w-editors
                include_str!("../locales/areas/inspector51.en.txt"), // r51:w-editors
                include_str!("../locales/areas/browser51.en.txt"), // r51:w-editors
                include_str!("../locales/areas/topbar51.en.txt"), // r51:w-editors
                include_str!("../locales/areas/chorda_source.en.txt"), // r40:p3
                include_str!("../locales/areas/inst_mixer.en.txt"), // r40:p3
                include_str!("../locales/areas/screens.en.txt"), // multimon (ADR 0148, proposed)
                include_str!("../locales/areas/editor_windows.en.txt"), // r42:editor-windows
                include_str!("../locales/areas/roll.en.txt"),   // r45:contract
                include_str!("../locales/areas/roll_views.en.txt"), // r45:contract
                include_str!("../locales/areas/tympanum_plates.en.txt"), // r45:contract
                include_str!("../locales/areas/input_well.en.txt"), // r45:contract
                include_str!("../locales/areas/notes_from.en.txt"), // r50:notes
                include_str!("../locales/areas/looks.en.txt"),  // r45:looks
                include_str!("../locales/areas/grooves.en.txt"), // r46:contract
                include_str!("../locales/areas/drum_song.en.txt"), // r46:contract
                include_str!("../locales/areas/clip_make.en.txt"), // r46:contract
                include_str!("../locales/areas/inserts.en.txt"), // r47:contract
                include_str!("../locales/areas/strip_recorder.en.txt"), // r47:contract
                include_str!("../locales/areas/drummer.en.txt"), // r47:contract
                include_str!("../locales/areas/desk.en.txt"),   // r48:contract
                include_str!("../locales/areas/drum_look.en.txt"), // r48:contract
                include_str!("../locales/areas/arrange_look.en.txt"), // r48:contract
                include_str!("../locales/areas/faces.en.txt"),  // r49:contract
                include_str!("../locales/areas/face_concentus.en.txt"), // r49:contract
                include_str!("../locales/areas/face_fragor.en.txt"), // r49:contract
                include_str!("../locales/areas/face_tympanum.en.txt"), // r49:contract
                include_str!("../locales/areas/face_tremor.en.txt"), // r51:faces
                include_str!("../locales/areas/face_tonsor.en.txt"), // r51:faces
                include_str!("../locales/areas/face_impetus.en.txt"), // r51:faces
                include_str!("../locales/areas/face_vibrans.en.txt"), // r51:faces
                include_str!("../locales/areas/face_fluctus.en.txt"), // r51:faces
                include_str!("../locales/areas/face_delta.en.txt"), // r51:faces (ADR 0195)
                include_str!("../locales/areas/face_aula.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_anulus.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_translatio.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_phasis.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_delay.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_speculum.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_discrimen.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_nitor.en.txt"), // r51:faces2
                include_str!("../locales/areas/face_flexus.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_saltus.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_exemplar.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_porta.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_tonus.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_culmen.en.txt"), // r51:faces3
                include_str!("../locales/areas/face_comprimo.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_multiplex.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_comparatio.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_fides.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_fractus.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_lamina.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_pulsus.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_rota.en.txt"), // r51:faces4
                include_str!("../locales/areas/face_sibilus.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_terminus.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_spatium.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_latitudo.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_calor.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_gravis.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_modulus.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_unda.en.txt"), // r51:faces5
                include_str!("../locales/areas/face_cribrum.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_fervor.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_lapsus.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_lenis.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_loquax.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_purus.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_aequalis.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_libra.en.txt"), // r51:faces6
                include_str!("../locales/areas/face_caelum.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_cedo.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_organum.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_vetus.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_vinculum.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_arca.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_chorda.en.txt"), // r51:faces7
                include_str!("../locales/areas/face_arcus.en.txt"), // r51:faces7
                include_str!("../locales/areas/rack_look.en.txt"), // r48:contract
                include_str!("../locales/areas/appearance51.en.txt"), // r51:panels
                include_str!("../locales/areas/logo_own.en.txt"), // r51:panels
                include_str!("../locales/areas/panels51.en.txt"), // r51:panels
            ],
            Locale::Es => &[
                include_str!("../locales/es.txt"),
                include_str!("../locales/fx/eq.es.txt"),
                include_str!("../locales/fx/compressor.es.txt"),
                include_str!("../locales/fx/limiter.es.txt"),
                include_str!("../locales/fx/space.es.txt"),
                include_str!("../locales/fx/multiband.es.txt"),
                include_str!("../locales/fx/deesser.es.txt"),
                include_str!("../locales/fx/gate.es.txt"),
                include_str!("../locales/areas/host.es.txt"),
                include_str!("../locales/areas/export.es.txt"),
                include_str!("../locales/areas/engine.es.txt"),
                include_str!("../locales/areas/interop.es.txt"),
                include_str!("../locales/areas/instruments.es.txt"),
                include_str!("../locales/inst/wavetable.es.txt"),
                include_str!("../locales/inst/analog.es.txt"),
                include_str!("../locales/inst/fm.es.txt"),
                include_str!("../locales/inst/sampler.es.txt"),
                include_str!("../locales/inst/bass.es.txt"),
                include_str!("../locales/inst/epiano.es.txt"),
                include_str!("../locales/inst/organ.es.txt"),
                include_str!("../locales/inst/pulsus.es.txt"),
                include_str!("../locales/areas/kit.es.txt"),
                include_str!("../locales/areas/workspace.es.txt"),
                include_str!("../locales/areas/mixer.es.txt"),
                include_str!("../locales/areas/inspector.es.txt"),
                include_str!("../locales/areas/effects.es.txt"),
                include_str!("../locales/areas/views.es.txt"),
                include_str!("../locales/fx/saturator.es.txt"),
                include_str!("../locales/fx/stereo.es.txt"),
                include_str!("../locales/fx/maximizer.es.txt"),
                include_str!("../locales/areas/recording.es.txt"),
                include_str!("../locales/areas/audioclips.es.txt"),
                include_str!("../locales/areas/master.es.txt"),
                include_str!("../locales/areas/demos.es.txt"),
                include_str!("../locales/areas/devices.es.txt"),
                include_str!("../locales/areas/audio_recover.es.txt"), // r50:desk
                include_str!("../locales/areas/strip_monitor.es.txt"), // r50:desk
                include_str!("../locales/areas/community.es.txt"),     // r50:desk
                include_str!("../locales/areas/linux.es.txt"),
                include_str!("../locales/areas/automation.es.txt"),
                include_str!("../locales/areas/picker.es.txt"),
                include_str!("../locales/areas/samples.es.txt"),
                include_str!("../locales/areas/swap.es.txt"),
                include_str!("../locales/areas/hosted.es.txt"),
                include_str!("../locales/areas/verse.es.txt"),
                include_str!("../locales/areas/update.es.txt"),
                include_str!("../locales/areas/ship.es.txt"),
                include_str!("../locales/areas/perf.es.txt"),
                include_str!("../locales/areas/about.es.txt"),
                include_str!("../locales/areas/export_audio.es.txt"),
                include_str!("../locales/areas/recovery.es.txt"),
                include_str!("../locales/areas/clipboard.es.txt"),
                include_str!("../locales/areas/save.es.txt"),
                include_str!("../locales/areas/links.es.txt"),
                include_str!("../locales/areas/routing.es.txt"),
                include_str!("../locales/areas/cables.es.txt"),
                include_str!("../locales/areas/matrix.es.txt"),
                include_str!("../locales/areas/look.es.txt"),
                include_str!("../locales/areas/gestures.es.txt"),
                include_str!("../locales/fx/concentus.es.txt"),
                include_str!("../locales/fx/flexus.es.txt"),
                include_str!("../locales/fx/phasis.es.txt"),
                include_str!("../locales/fx/tremor.es.txt"),
                include_str!("../locales/fx/vibrans.es.txt"),
                include_str!("../locales/fx/anulus.es.txt"),
                include_str!("../locales/areas/aula.es.txt"), // r39:conv
                include_str!("../locales/fx/delay.es.txt"),   // r39:delay
                include_str!("../locales/fx/translatio.es.txt"),
                include_str!("../locales/fx/fluctus.es.txt"),
                include_str!("../locales/fx/tonsor.es.txt"),
                include_str!("../locales/fx/impetus.es.txt"),
                include_str!("../locales/fx/discrimen.es.txt"),
                include_str!("../locales/fx/speculum.es.txt"),
                include_str!("../locales/fx/tonus.es.txt"),
                include_str!("../locales/fx/cribrum.es.txt"), // fx:contract
                include_str!("../locales/fx/fragor.es.txt"),  // fx:contract
                include_str!("../locales/fx/lapsus.es.txt"),  // fx:contract
                include_str!("../locales/fx/vetus.es.txt"),   // fx:contract
                include_str!("../locales/fx/libra.es.txt"),   // fx:contract
                include_str!("../locales/fx/tabula.es.txt"),  // fx3:contract
                include_str!("../locales/fx/saltus.es.txt"),  // fx3:contract
                include_str!("../locales/fx/rota.es.txt"),    // fx3:contract
                include_str!("../locales/fx/arca.es.txt"),    // fx3:contract
                include_str!("../locales/fx/loquax.es.txt"),  // fxa:contract
                include_str!("../locales/fx/fractus.es.txt"), // fxa:contract
                include_str!("../locales/fx/caelum.es.txt"),  // fxa:contract
                include_str!("../locales/fx/controllers.es.txt"), // fxd:contract
                include_str!("../locales/fx/vinculum.es.txt"), // fxb:contract
                include_str!("../locales/fx/lenis.es.txt"),   // fxb:contract
                include_str!("../locales/fx/cedo.es.txt"),    // fxb:contract
                include_str!("../locales/fx/purus.es.txt"),   // fxc:contract
                include_str!("../locales/fx/comparatio.es.txt"), // fxc:contract
                include_str!("../locales/fx/nitor.es.txt"),   // r41:contract
                include_str!("../locales/fx/fragor_pedal.es.txt"), // r41:contract
                include_str!("../locales/inst/chorda.es.txt"),
                include_str!("../locales/areas/topbar.es.txt"),
                include_str!("../locales/areas/pitch.es.txt"),
                include_str!("../locales/areas/modulators.es.txt"),
                include_str!("../locales/areas/comping.es.txt"),
                include_str!("../locales/areas/drums.es.txt"),
                include_str!("../locales/areas/tempo.es.txt"),
                include_str!("../locales/areas/warp.es.txt"),
                include_str!("../locales/areas/controllers.es.txt"),
                include_str!("../locales/areas/isolation.es.txt"),
                include_str!("../locales/areas/freeze.es.txt"),
                include_str!("../locales/areas/macos.es.txt"),
                include_str!("../locales/areas/automodes.es.txt"),
                include_str!("../locales/areas/notefx.es.txt"),
                include_str!("../locales/areas/clipfx.es.txt"),
                include_str!("../locales/areas/start.es.txt"), // fx3:start
                include_str!("../locales/areas/workflow.es.txt"),
                include_str!("../locales/areas/hostedview.es.txt"),
                include_str!("../locales/areas/skin.es.txt"),
                include_str!("../locales/areas/score.es.txt"),
                include_str!("../locales/areas/session.es.txt"),
                include_str!("../locales/areas/sync.es.txt"),
                include_str!("../locales/areas/mpe.es.txt"),
                include_str!("../locales/areas/ai.es.txt"),
                include_str!("../locales/areas/listen.es.txt"),
                include_str!("../locales/areas/stems.es.txt"),
                include_str!("../locales/areas/transcribe.es.txt"),
                include_str!("../locales/areas/dance.es.txt"),
                include_str!("../locales/areas/cast.es.txt"),
                include_str!("../locales/areas/dance_import.es.txt"),
                include_str!("../locales/areas/video.es.txt"),
                include_str!("../locales/areas/stage.es.txt"),
                include_str!("../locales/areas/record.es.txt"),
                include_str!("../locales/areas/mix.es.txt"),
                include_str!("../locales/areas/external.es.txt"),
                include_str!("../locales/areas/editor.es.txt"),
                include_str!("../locales/areas/ara.es.txt"),
                include_str!("../locales/areas/slicer.es.txt"), // r37
                include_str!("../locales/areas/padout.es.txt"), // r37
                include_str!("../locales/areas/library.es.txt"), // r37
                include_str!("../locales/areas/scorecard.es.txt"), // r37
                include_str!("../locales/areas/scene.es.txt"),  // r37:scene
                include_str!("../locales/areas/ux_signs.es.txt"), // r39:ux-a
                include_str!("../locales/areas/el_views.es.txt"), // r39:el-views
                include_str!("../locales/areas/lo_mixer.es.txt"), // r39:lo-mixer
                include_str!("../locales/areas/ux_panels.es.txt"), // r39:ux-b
                include_str!("../locales/areas/arrange.es.txt"), // r39:el-arrange
                include_str!("../locales/areas/lo_arrange.es.txt"), // r39:lo-arrange
                include_str!("../locales/areas/ripple.es.txt"), // r40:ripple
                include_str!("../locales/areas/owner_look.es.txt"), // r40:look
                include_str!("../locales/areas/pads.es.txt"),   // r40:pads
                include_str!("../locales/areas/tympanum.es.txt"), // r40:p3
                include_str!("../locales/areas/tympanum-bake.es.txt"), // r43:tympanum
                include_str!("../locales/areas/fides.es.txt"),  // r41:contract
                include_str!("../locales/areas/arcus.es.txt"),  // r42:contract
                include_str!("../locales/areas/arcus_upper.es.txt"), // r42:arcus-upper
                include_str!("../locales/areas/tuning.es.txt"), // r42:contract
                include_str!("../locales/areas/strings_rec.es.txt"), // r42:contract
                include_str!("../locales/areas/arcus_expr.es.txt"), // r42 arcus-expr
                include_str!("../locales/areas/arcus_fiddle.es.txt"), // r42 fiddle
                include_str!("../locales/areas/arcus_classical.es.txt"), // r42 arcus-classical
                include_str!("../locales/areas/halitus.es.txt"), // r51:sax
                include_str!("../locales/areas/tempo_digits.es.txt"), // r51:w-editors
                include_str!("../locales/areas/key_names.es.txt"), // r51:w-editors
                include_str!("../locales/areas/roll51.es.txt"), // r51:w-editors
                include_str!("../locales/areas/inspector51.es.txt"), // r51:w-editors
                include_str!("../locales/areas/browser51.es.txt"), // r51:w-editors
                include_str!("../locales/areas/topbar51.es.txt"), // r51:w-editors
                include_str!("../locales/areas/chorda_source.es.txt"), // r40:p3
                include_str!("../locales/areas/inst_mixer.es.txt"), // r40:p3
                include_str!("../locales/areas/screens.es.txt"), // multimon (ADR 0148, proposed)
                include_str!("../locales/areas/editor_windows.es.txt"), // r42:editor-windows
                include_str!("../locales/areas/roll.es.txt"),   // r45:contract
                include_str!("../locales/areas/roll_views.es.txt"), // r45:contract
                include_str!("../locales/areas/tympanum_plates.es.txt"), // r45:contract
                include_str!("../locales/areas/input_well.es.txt"), // r45:contract
                include_str!("../locales/areas/notes_from.es.txt"), // r50:notes
                include_str!("../locales/areas/looks.es.txt"),  // r45:looks
                include_str!("../locales/areas/grooves.es.txt"), // r46:contract
                include_str!("../locales/areas/drum_song.es.txt"), // r46:contract
                include_str!("../locales/areas/clip_make.es.txt"), // r46:contract
                include_str!("../locales/areas/inserts.es.txt"), // r47:contract
                include_str!("../locales/areas/strip_recorder.es.txt"), // r47:contract
                include_str!("../locales/areas/drummer.es.txt"), // r47:contract
                include_str!("../locales/areas/desk.es.txt"),   // r48:contract
                include_str!("../locales/areas/drum_look.es.txt"), // r48:contract
                include_str!("../locales/areas/arrange_look.es.txt"), // r48:contract
                include_str!("../locales/areas/faces.es.txt"),  // r49:contract
                include_str!("../locales/areas/face_concentus.es.txt"), // r49:contract
                include_str!("../locales/areas/face_fragor.es.txt"), // r49:contract
                include_str!("../locales/areas/face_tympanum.es.txt"), // r49:contract
                include_str!("../locales/areas/face_tremor.es.txt"), // r51:faces
                include_str!("../locales/areas/face_tonsor.es.txt"), // r51:faces
                include_str!("../locales/areas/face_impetus.es.txt"), // r51:faces
                include_str!("../locales/areas/face_vibrans.es.txt"), // r51:faces
                include_str!("../locales/areas/face_fluctus.es.txt"), // r51:faces
                include_str!("../locales/areas/face_delta.es.txt"), // r51:faces (ADR 0195)
                include_str!("../locales/areas/face_aula.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_anulus.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_translatio.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_phasis.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_delay.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_speculum.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_discrimen.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_nitor.es.txt"), // r51:faces2
                include_str!("../locales/areas/face_flexus.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_saltus.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_exemplar.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_porta.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_tonus.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_culmen.es.txt"), // r51:faces3
                include_str!("../locales/areas/face_comprimo.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_multiplex.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_comparatio.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_fides.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_fractus.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_lamina.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_pulsus.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_rota.es.txt"), // r51:faces4
                include_str!("../locales/areas/face_sibilus.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_terminus.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_spatium.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_latitudo.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_calor.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_gravis.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_modulus.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_unda.es.txt"), // r51:faces5
                include_str!("../locales/areas/face_cribrum.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_fervor.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_lapsus.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_lenis.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_loquax.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_purus.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_aequalis.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_libra.es.txt"), // r51:faces6
                include_str!("../locales/areas/face_caelum.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_cedo.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_organum.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_vetus.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_vinculum.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_arca.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_chorda.es.txt"), // r51:faces7
                include_str!("../locales/areas/face_arcus.es.txt"), // r51:faces7
                include_str!("../locales/areas/rack_look.es.txt"), // r48:contract
                include_str!("../locales/areas/appearance51.es.txt"), // r51:panels
                include_str!("../locales/areas/logo_own.es.txt"), // r51:panels
                include_str!("../locales/areas/panels51.es.txt"), // r51:panels
            ],
        }
    }
}

// r40:memory — a locale's table is parsed the first time that locale is read (ADR 0120 §5):
// an English session never parses Spanish, a Spanish one parses English only if a key is
// missing (none is: the test below). A value borrows the bundled text unless it holds an
// escape. Areas are still listed in `sources`; only the parsing changed.
//
// fx/final — the table is one sorted slice, exactly as long as its keys, looked up by
// binary search (ADR 0120 §6, amended): a hash map's buckets double at a power of two, and
// with the side round's 2 600 keys English was filled into 32 768 buckets — 1.31 MB where
// 0.66 MB had held it (`memory_e2e`: an empty song 5.2 → 5.9 MB). The slice is 40 bytes a
// key (13 896 keys: 0.53 MB) and grows with them, never by doubling. A lookup is fourteen
// comparisons of short strings, beside the `String` every `t` returns.
type Value = std::borrow::Cow<'static, str>;

/// A locale's keys and values, sorted by key, each key once (the last source's value).
#[derive(Debug, Default)]
struct Table(Box<[(&'static str, Value)]>);

impl Table {
    /// The pairs in source order; a key given again takes the later value (as the map's
    /// `insert` did).
    fn from_pairs(mut pairs: Vec<(&'static str, Value)>) -> Table {
        // Latest first, then a stable sort: the first of each run of a key is its last value.
        pairs.reverse();
        pairs.sort_by(|a, b| a.0.cmp(b.0));
        pairs.dedup_by(|later, kept| later.0 == kept.0);
        Table(pairs.into_boxed_slice())
    }

    fn get(&self, key: &str) -> Option<&Value> {
        self.0
            .binary_search_by(|(k, _)| (*k).cmp(key))
            .ok()
            .map(|i| &self.0[i].1)
    }

    fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    #[cfg(test)]
    fn keys(&self) -> impl Iterator<Item = &&'static str> {
        self.0.iter().map(|(k, _)| k)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
impl std::ops::Index<&str> for Table {
    type Output = Value;
    fn index(&self, key: &str) -> &Value {
        self.get(key).expect("no such key")
    }
}

fn parse_into(source: &'static str, pairs: &mut Vec<(&'static str, Value)>) {
    for line in source.lines() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            let v = if v.contains("\\n") {
                std::borrow::Cow::Owned(v.replace("\\n", "\n"))
            } else {
                std::borrow::Cow::Borrowed(v)
            };
            pairs.push((k.trim(), v));
        }
    }
}

#[cfg(test)]
fn parse(source: &'static str) -> Table {
    let mut pairs = Vec::new();
    parse_into(source, &mut pairs);
    Table::from_pairs(pairs)
}

/// `locale`'s table, parsed on first use.
fn table(locale: Locale) -> &'static Table {
    static TABLES: [OnceLock<Table>; Locale::ALL.len()] =
        [const { OnceLock::new() }; Locale::ALL.len()];
    TABLES[locale as usize].get_or_init(|| {
        PARSED[locale as usize].store(true, std::sync::atomic::Ordering::Relaxed);
        let sources = locale.sources();
        // Room for every line: no doubling while parsing (the slice is cut to the keys).
        let lines = sources.iter().map(|s| s.lines().count()).sum();
        let mut pairs = Vec::with_capacity(lines);
        for source in sources {
            parse_into(source, &mut pairs);
        }
        Table::from_pairs(pairs)
    })
}

static PARSED: [std::sync::atomic::AtomicBool; Locale::ALL.len()] =
    [const { std::sync::atomic::AtomicBool::new(false) }; Locale::ALL.len()];

/// Whether `locale`'s table has been parsed in this process (`memory_e2e`: a session in one
/// language parses that one).
pub fn parsed(locale: Locale) -> bool {
    PARSED[locale as usize].load(std::sync::atomic::Ordering::Relaxed)
}

fn current() -> &'static RwLock<Locale> {
    static CURRENT: OnceLock<RwLock<Locale>> = OnceLock::new();
    CURRENT.get_or_init(|| RwLock::new(detect_system_locale()))
}

fn detect_system_locale() -> Locale {
    let lang = std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .or_else(|_| std::env::var("LANGUAGE"))
        .unwrap_or_default()
        .to_lowercase();
    if lang.starts_with("es") {
        Locale::Es
    } else {
        Locale::En
    }
}

thread_local! {
    /// The language this thread has chosen, over the process-wide one. The application
    /// sets both from its one UI thread, so for it they never differ; tests run on many
    /// threads at once, and each one keeps the language it asked for instead of racing
    /// the others (and the machine's `LANG`).
    static THIS_THREAD: std::cell::Cell<Option<Locale>> = const { std::cell::Cell::new(None) };
}

/// The left side's letter in the interface's language: "L", "I" in Spanish (round 44, the
/// owner: I/D in all the Spanish — a pan, a meter, a scope; `GLOSSARY.md`).
pub fn side_left() -> &'static str {
    match locale() {
        Locale::Es => "I",
        Locale::En => "L",
    }
}

/// r45:polish — the mid's letter: "M" in both languages (Medio).
pub fn mid_letter() -> &'static str {
    "M"
}

/// r45:polish — the side's letter: "S", "L" in Spanish (Lateral; `GLOSSARY.md`: Mid/Side is
/// M/L, as Aequalis's «M | L» — never a lone English «S»).
pub fn side_letter() -> &'static str {
    match locale() {
        Locale::Es => "L",
        Locale::En => "S",
    }
}

/// The right side's letter: "R", "D" in Spanish.
pub fn side_right() -> &'static str {
    match locale() {
        Locale::Es => "D",
        Locale::En => "R",
    }
}

pub fn locale() -> Locale {
    THIS_THREAD
        .with(|l| l.get())
        .unwrap_or_else(|| *current().read().unwrap())
}

/// Change the interface language: for the process, and for this thread. The
/// application's (its boot and *Settings*): the threads that never chose — the workers it
/// starts — speak it. A test or a tool that wants a language for itself uses
/// [`set_thread_locale`]: written from one test, the process's language is what every other
/// test running beside it reads where it never chose one (round 31: a test switching to
/// Spanish for a moment made another test's English report line come out Spanish).
pub fn set_locale(locale: Locale) {
    *current().write().unwrap() = locale;
    THIS_THREAD.with(|l| l.set(Some(locale)));
}

/// Choose this thread's language, and only this thread's: what tests do (each test runs on
/// a thread of its own, the language it asks for never reaching another).
pub fn set_thread_locale(locale: Locale) {
    THIS_THREAD.with(|l| l.set(Some(locale)));
}

/// This thread speaks `locale` until the guard is dropped, then what it spoke before —
/// for code that runs on the interface's thread and wants a language of its own for a
/// moment (an agent's tool answering in English while the window speaks Spanish: round
/// 37's review, item 8). // r37:fixes
#[must_use = "the language goes back when the guard is dropped"]
pub fn scoped_thread_locale(locale: Locale) -> ThreadLocaleGuard {
    let before = THIS_THREAD.with(|l| l.replace(Some(locale)));
    ThreadLocaleGuard { before }
}

/// See [`scoped_thread_locale`].
pub struct ThreadLocaleGuard {
    before: Option<Locale>,
}

impl Drop for ThreadLocaleGuard {
    fn drop(&mut self) {
        THIS_THREAD.with(|l| l.set(self.before));
    }
}

/// Give this thread `locale` unless it already chose one. For test helpers: a test that
/// reads painted text gets English whatever the machine's `LANG`, and a test that switched
/// to Spanish keeps it.
pub fn default_thread_locale(locale: Locale) {
    THIS_THREAD.with(|l| {
        if l.get().is_none() {
            l.set(Some(locale));
        }
    });
}

/// Look up a key. Falls back to English, then to the key itself (never panics: a missing
/// translation must never take the DAW down).
pub fn t(key: &str) -> String {
    t_in(locale(), key)
}

/// Whether `locale`'s own table has `key` (no English stand-in).
pub fn has(locale: Locale, key: &str) -> bool {
    table(locale).contains_key(key)
}

/// A key's text in `locale` (English when that language lacks it, else the key).
pub fn t_in(locale: Locale, key: &str) -> String {
    table(locale)
        .get(key)
        .or_else(|| table(Locale::En).get(key))
        .map(|v| v.to_string())
        .unwrap_or_else(|| key.to_string())
}

/// [`tf`] in `locale`.
pub fn tf_in(locale: Locale, key: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut s = t_in(locale, key);
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), &value.to_string());
    }
    s
}

/// Look up a key and substitute `{name}` placeholders.
pub fn tf(key: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut s = t(key);
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), &value.to_string());
    }
    s
}

/// A message that counts `n` things: the `{key}_one` key when `n` is 1 (and the key
/// exists), else `key` with `{n}` filled in, plus `args`.
pub fn tf_count(key: &str, n: usize, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let one = format!("{key}_one");
    let key = if n == 1 && t(&one) != one {
        one.as_str()
    } else {
        key
    };
    let mut all: Vec<(&str, &dyn std::fmt::Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    tf(key, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_has_every_english_key() {
        let en = table(Locale::En);
        for l in Locale::ALL {
            let table = table(l);
            let missing: Vec<_> = en.keys().filter(|k| !table.contains_key(k)).collect();
            assert!(missing.is_empty(), "{l:?} is missing {missing:?}");
            let extra: Vec<_> = table.keys().filter(|k| !en.contains_key(k)).collect();
            assert!(extra.is_empty(), "{l:?} has extra keys {extra:?}");
        }
    }

    /// Round 43, `polish` (the second sweep): one Spanish word per concept, as
    /// `locales/GLOSSARY.md` lists them — a mixer strip is a *canal* (never a *franja* or a
    /// *tira*), a preset a *preset* (never a *preajuste*). The keys where *franja* is
    /// another thing (a lane of markers, a band of gain, a crossover's band) are named.
    #[test]
    fn spanish_says_one_word_per_concept() {
        const FRANJA_IS_NOT_A_STRIP: [&str; 5] = [
            "arrangement.ruler_tip",
            "tempo.midi.map_kept",
            "tempo.midi.map_at",
            "lim.display_tip",
            "cedo.tip.crossover",
        ];
        const ARTICLES: [&str; 9] = [
            "la", "las", "una", "unas", "esta", "estas", "otra", "otras", "última",
        ];
        let es = table(Locale::Es);
        let mut found = Vec::new();
        for (key, value) in es.0.iter() {
            let lower = value.to_lowercase();
            let words: Vec<&str> = lower
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            for (i, w) in words.iter().enumerate() {
                let before = i.checked_sub(1).map(|j| words[j]);
                let bad = match *w {
                    "preajuste" | "preajustes" => Some("preset"),
                    // Round 44, the owner's dynamics words (GLOSSARY.md).
                    "rodilla" | "rodillas" => Some("transición"),
                    "relajación" | "relajaciones" => Some("liberación"),
                    "proporción" | "proporciones" => Some("ratio"),
                    "lookahead" => Some("anticipación"),
                    // r45:polish — round 45's sweep (GLOSSARY.md): decay is «caída», short-term
                    // loudness «C», the DC filter «Filtro DC» (CC is a MIDI controller), a
                    // clipper «recortador», true peak «pico real», bars «compases».
                    "decaimiento" | "decaimientos" | "decaim" => Some("caída"),
                    "clipper" => Some("recortador"),
                    "verdadero" if before == Some("pico") => Some("pico real"),
                    "cc" if before == Some("filtro") => Some("filtro DC"),
                    // fix-ui (round 45, review C-9; GLOSSARY.md): a technique's words. The
                    // stroke group is «Golpe» (*ataque* is an envelope's attack), the hammer-on,
                    // pull-off and slide group «Mano izquierda» (*Legato* is a technique,
                    // *enlazar* a linked clip), a fretted
                    // part «tablatura», the fiddle's chop «Chop».
                    "ataque" if key.starts_with("roll.") => Some("golpe"), // fix-ui
                    "ligado" | "ligados" if key.starts_with("roll.") => Some("mano izquierda"), // fix-ui
                    "enlaces" if key.starts_with("roll.") => Some("mano izquierda"), // fix-ui
                    "tab" => Some("tablatura"),                                      // fix-ui
                    "golpe" if before == Some("chop") => Some("chop"),               // fix-ui

                    // r45:polish — sustain is «sostenido» (an envelope's level, a pedal, a
                    // tail), a hold time «retención»; «sostén» said both.
                    "sostén" => Some("sostenido, or retención for a hold"),
                    "sustain" => Some("sostenido"),
                    // r45:polish (third session) — a hold time is «retención» (Unda's,
                    // Exemplar's and the gate's said «mantenimiento»).
                    "mantenimiento" => Some("retención"),
                    // The owner, 2026-12-06: the hi-hat is «hi-hat» in Spanish too.
                    "charles" => Some("hi-hat"),
                    // r46:grooves (review C6) — a song's sections are the app's words
                    // (demos, song blocks): «coro» is the choir. A search's other words
                    // (`.words`) still find a chorus by «coro».
                    "verso" | "versos" | "coro" | "coros" | "precoro"
                        if key.starts_with("grooves.") && !key.ends_with(".words") =>
                    {
                        Some("estrofa, preestribillo, estribillo")
                    }
                    "franja" | "franjas" if !FRANJA_IS_NOT_A_STRIP.contains(key) => Some("canal"),
                    // *Tira* after an article is the noun; alone it is the verb ("pulsa y tira").
                    "tira" | "tiras" if before.is_some_and(|b| ARTICLES.contains(&b)) => {
                        Some("canal")
                    }
                    _ => None,
                };
                if let Some(want) = bad {
                    found.push(format!("{key}: {w:?} (say {want:?})"));
                }
            }
            // r45:polish — the sign of a factor is ×, never a letter x ("2x", "16x"); a typed
            // value's parser hint is the one place it stays as the user types it.
            let factor_x = value
                .split(|c: char| c.is_whitespace() || c == '·' || c == '/' || c == '|')
                .any(|w| {
                    w.len() > 1
                        && w.ends_with('x')
                        && w[..w.len() - 1].chars().all(|c| c.is_ascii_digit())
                });
            if factor_x && *key != "eq.type_hint" {
                found.push(format!("{key}: a factor with a letter x (say ×)"));
            }
        }
        assert!(found.is_empty(), "words outside the glossary: {found:#?}");
    }

    /// r45:polish (third session) — a short form is written in its label's case: the painter
    /// sets capitals where the role does (`kit::text`), so a short form in capitals read as
    /// a cryptic tag among title-case words (Unda's «TECLA» beside «Corte · Resonancia»,
    /// Pulsus's «ENV→CRT»; the family review). Unda's and Pulsus's, in both languages; and
    /// two concepts never share one short form in a unit (Unda's spread and spray, a delay
    /// and a hold), nor two of the modulation chips one tag.
    #[test]
    fn unda_and_pulsus_short_forms_are_in_their_label_s_case_and_say_one_thing() {
        let mut bad = Vec::new();
        for loc in [Locale::En, Locale::Es] {
            let tab = table(loc);
            let mut per_unit: std::collections::BTreeMap<&str, Vec<(&str, String)>> =
                Default::default();
            for (key, value) in tab.0.iter() {
                let unit = ["unda.", "pulsus.", "pad."]
                    .into_iter()
                    .find(|u| key.starts_with(u));
                let (Some(unit), true) = (unit, key.ends_with(".short")) else {
                    continue;
                };
                let letters: Vec<char> = value.chars().filter(|c| c.is_alphabetic()).collect();
                // An acronym (HP, CC, MPE) is capitals in any case; a word is not.
                let words_in_caps = value
                    .split(|c: char| !c.is_alphabetic())
                    .any(|w| w.chars().count() > 3 && w.chars().all(|c| c.is_uppercase()));
                if letters.len() > 3 && words_in_caps {
                    bad.push(format!("{loc:?} {key} = {value:?}: in capitals"));
                }
                let unit = if unit == "pad." { "pulsus." } else { unit };
                per_unit
                    .entry(unit)
                    .or_default()
                    .push((*key, value.to_lowercase()));
            }
            for (unit, forms) in per_unit {
                for (i, (k, v)) in forms.iter().enumerate() {
                    for (k2, v2) in &forms[i + 1..] {
                        let label = |k: &str| t_in(loc, k.trim_end_matches(".short"));
                        // One label (two keys naming one concept, e.g. two delays) may share.
                        if v == v2 && label(k) != label(k2) {
                            bad.push(format!("{loc:?} {unit}: {k} and {k2} both {v:?}"));
                        }
                    }
                }
            }
            let chips: Vec<String> = tab
                .0
                .iter()
                .filter(|(k, _)| k.starts_with("mod.chip."))
                .map(|(_, v)| v.to_string())
                .collect();
            let mut seen = std::collections::BTreeSet::new();
            for c in chips {
                if !seen.insert(c.clone()) {
                    bad.push(format!("{loc:?}: two modulation chips say {c:?}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// r40:memory — a value is borrowed from the bundled text unless it holds an escaped
    /// line break, which still becomes a real one.
    #[test]
    fn an_escaped_line_break_is_a_line_break() {
        let v = t_in(Locale::En, "stage.obs.transparent");
        assert!(v.contains("\n1. ") && !v.contains("\\n"), "{v:?}");
        let parsed = parse("a = one\\ntwo\nb = plain");
        assert_eq!(parsed["a"], "one\ntwo");
        assert!(matches!(parsed["b"], std::borrow::Cow::Borrowed("plain")));
    }

    /// fx/final (ADR 0120 §6, amended) — the sorted table: each key once, a key given again
    /// (in one source or a later one) holds its last value, as the map's `insert` did; the
    /// slice is exactly as long as the keys (no bucket rounding); every key is found.
    #[test]
    fn the_table_holds_each_key_once_with_its_last_value() {
        let mut pairs = Vec::new();
        parse_into("b = 1\na = 2\n# c = no\nb = 3", &mut pairs);
        parse_into("c = 4\na = 5", &mut pairs);
        let t = Table::from_pairs(pairs);
        assert_eq!(t.len(), 3);
        assert_eq!((&*t["a"], &*t["b"], &*t["c"]), ("5", "3", "4"));
        assert!(t.get("d").is_none() && t.get("").is_none());
        for l in Locale::ALL {
            let table = table(l);
            let mut seen = 0;
            for k in table.keys() {
                assert!(table.contains_key(k), "{l:?}: {k} not found");
                seen += 1;
            }
            assert_eq!(seen, table.len());
            assert!(
                table.0.windows(2).all(|w| w[0].0 < w[1].0),
                "{l:?}: sorted, once"
            );
        }
    }

    /// **The struck drums are offered as experimental, in every locale** (round 43: the owner
    /// chose "opcional, marcado experimental", and model 1 stays what a new kit plays). A label
    /// that loses the word in one language offers a different instrument to a Spanish reader
    /// than to an English one, which is the whole reason the locales are tested at all.
    #[test]
    fn the_struck_model_is_offered_as_experimental_in_every_locale() {
        for l in Locale::ALL {
            let table = table(l);
            for key in ["tympanum.model_6", "tympanum.model_7"] {
                let s = &table[key];
                assert!(
                    s.to_lowercase().contains("experimental"),
                    "{l:?}: {key} is {s:?}, which does not say experimental"
                );
            }
            // and its tip must not still claim the kick is the only piece that is modelled
            let tip = table["tympanum.model_7_tip"].to_lowercase();
            assert!(
                tip.contains("snare") || tip.contains("caja"),
                "{l:?}: model 7's tip does not mention the snare: {tip:?}"
            );
        }
    }
    #[test]
    fn placeholders_substitute() {
        set_thread_locale(Locale::En);
        assert_eq!(tf("track.new_name", &[("n", &3)]), "Track 3");
        assert_eq!(t("nonexistent.key"), "nonexistent.key");
    }
}
