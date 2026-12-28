//! The plug-in family's editors, and the frame they share (ADR 0017, ADR 0020, ADR 0024 §8).
//!
//! Every plug-in's editor is a module here (Aequalis and Comprimo are `views::eq_editor`
//! and `views::comp_editor`) that owns its display, its small read-only picture for the
//! inspector (`preview`), its factory presets, and the demo set-up the screenshot tool
//! uses. What they share is written once:
//!
//! - **The device frame** ([`frame`]): the kit's shell — the header is the title bar, with
//!   the presets, A/B, the device's undo, the bypass, ⋯ and the size; the footer is the
//!   help line with the latency chip — wired to the editor's host.
//! - **Where editors go on screen**: [`open_window`], the one function that decides it.
//! - **The controls** ([`controls`]) and **the displays' paint** ([`canvas`]), all through
//!   the kit, at the device's scale and in its hue.
//! - **The host** ([`host`]): every editor asks [`host::FxHost`] for what it needs, so the
//!   same editor runs in Cantus and in the exported plug-ins' windows ([`Editor`]).
//! - **A/B** kept by the host: switching is one command, so it is one step of the project's
//!   undo, like everything else. **Presets**: the kind's factory list plus the user's own,
//!   saved as JSON under the app's data folder, per kind.
//! - **What the engine reports** for the open editor: the analyser's (input, output) pairs
//!   and the unit's telemetry (`Meters::fx`).

use crate::app::CantusApp;
use crate::i18n::t;
use cantus_core::{Command, EffectId, EffectKind, EffectSpec, MergeKey, StripId};
use std::collections::{BTreeMap, HashMap, VecDeque};

/// Anulus, the ring modulator (round 28).
pub mod anulus;
/// Aula, the convolution reverb (round 39, ADR 0112). // r39:conv
pub mod aula;
/// What round 51's faces of their own share: the board's map, words, the ⋯ menu's faces,
/// knobs drawn as their board draws them. // r51:faces
pub mod board;
/// What round 51's polished boards share over it: keys, wells, metal, a line's ends, whether
/// a unit's readings still arrive. // r51:polish
pub mod board_parts;
/// What the displays paint with: tokens, and measured words on plates.
pub mod canvas;
/// Concentus, the chorus (Juno, Dimension) (round 28).
pub mod concentus;
/// The kit's controls at the device's scale and hue, bound to the host's parameters.
pub mod controls;
pub mod deesser;
/// Delay, the stereo delay: its echoes drawn in time (round 39, ADR 0115). // r39:delay
pub mod delay;
/// Discrimen, the transient splitter (round 28).
pub mod discrimen;
/// What the dynamics family's editors share: rates from counters, histories (round 28).
pub mod dynfx;
/// Flexus, the through-zero flanger (round 28).
pub mod flexus;
/// Fluctus, the LFO Tool-style volume shaper (round 28).
pub mod fluctus;
/// The device frame: the kit's shell wired to the host, and where editors go on screen.
pub mod frame;
pub mod gate;
/// What an editor needs from whatever runs it: Cantus, or a plug-in host (ADR 0020).
pub mod host;
/// Impetus, the transient processor (round 28).
pub mod impetus;
pub mod limiter;
pub mod maximizer;
/// What the modulation family's editors share: the LFO card, the movement display (round 28).
pub mod modfx;
pub mod multiband;
/// Phasis, the phaser (round 28).
pub mod phasis;
/// Fervor, the saturator (ADR 0026).
pub mod saturator;
pub mod space;
/// Speculum, the analyser (Wave Candy / SPAN class) (round 28).
pub mod speculum;
pub mod stereo;
/// Tonsor, the clipper, with true peak (round 28).
pub mod tonsor;
/// Tonus, the real-time auto-tuner (round 28).
pub mod tonus;
/// Translatio, the frequency shifter (round 28).
pub mod translatio;
/// Tremor, tremolo and auto-pan (round 28).
pub mod tremor;
/// Vibrans, the vibrato (round 28).
pub mod vibrans;

// fx:contract — the fx side round's five editors (ADRs 0127–0130).
/// Cribrum, the auto filter (fx side round). // fx:contract
pub mod cribrum;
/// Fragor, the distortion and fuzz pedals (fx side round). // fx:contract
pub mod fragor;
/// Lapsus, the time and volume shaper (fx side round). // fx:contract
pub mod lapsus;
/// Libra, the utility (fx side round). // fx:contract
pub mod libra;
// fx3:contract — the side round's wave 3 (ADRs 0131–0134).
/// Arca, amp and cabinet (fx side round, wave 3). // fx3:contract
pub mod arca;
/// Caelum, the shimmer reverb (fx side round, wave A). // fxa:contract
pub mod caelum;
/// Cedo, the ducker (fx side round, wave B). // fxb:contract
pub mod cedo;
/// Comparatio, the reference comparator (fx side round, wave C). // fxc:contract
pub mod comparatio;
/// Fractus, the glitch sequencer and grain cloud (fx side round, wave A). // fxa:contract
pub mod fractus;
/// What wave A's editors share: cells sized to their words. // fxa
pub mod fxa_cells;
/// Vetus, lo-fi (fx side round). // fx:contract
pub mod fxd; // fxd:contract — the X-Y pad's and the formula controller's windows
pub mod fxd_art; // fxd
pub mod fxd_edit; // fxd — what the controllers' windows do (step 3)
pub mod fxd_formula; // fxd
pub mod fxd_window; // fxd — the controllers' windows in the app (step 3)
pub mod fxd_xy; // fxd
/// Lenis, the resonance suppressor (fx side round, wave B). // fxb:contract
pub mod lenis;
/// Loquax, the vocoder (fx side round, wave A). // fxa:contract
pub mod loquax;
/// Nitor, the one-knob enhancer (round 41, ADR 0151). // r41:contract
pub mod nitor;
/// Pedals drawn: enclosures, knobs, footswitches, cables — reusable by any board. // fx:fragor
/// The pedals' artwork: textures, illustrations, lettering. // fx:fragor
pub mod pedal_art;
pub mod pedal_draw;
/// Purus, the real-time repair unit (fx side round, wave C). // fxc:contract
pub mod purus;
/// Rota, the rotary speaker (fx side round, wave 3). // fx3:contract
pub mod rota;
/// Saltus, pitch (fx side round, wave 3). // fx3:contract
pub mod saltus;
pub mod saltus_art; // fx3:saltus
/// Tabula, the pedalboard (fx side round, wave 3). // fx3:contract
pub mod tabula;
/// Tabula's artwork: the motifs of the whole range on its pedals. // fx3:tabula
pub mod tabula_art;
/// Tabula's board: its layout and its drawing. // fx3:tabula
pub mod tabula_board;
/// Tabula's edits from its window: each gesture one step of undo. // fx3:tabula
pub mod tabula_edit;
/// Tabula's pedal faces: one row per unit (each unit's builder edits its own). // fx3:contract
pub mod tabula_faces;
/// A board's pedal as an effect of its own, for the unit's full editor. // fx3:tabula
pub mod tabula_host;
pub mod unit_view;
/// Valve-amp parts drawn: tubes, grille, jewel lights, brass. // fx:fragor
pub mod valve_draw;
pub mod vetus; // fx:vetus — a unit's chosen drawing (Vetus's record or cassette)
/// Vinculum, the bus compressor (fx side round, wave B). // fxb:contract
pub mod vinculum;

/// How many recent (input, output) pairs of the analysed effect are kept for displays.
pub const PAIRS: usize = 16_384;

/// A preset: a label key (or a plain name, for the user's own) and the parameters it sets.
/// Parameters it does not name go back to their defaults.
pub type FactoryPreset = (&'static str, &'static [(&'static str, f32)]);

/// State of the plug-in editors behind this module.
#[derive(Debug, Default)]
pub struct FxEditors {
    /// The effect whose editor is open, and its kind.
    pub open: Option<(StripId, EffectId, EffectKind)>,
    /// Recent (input, output) mono pairs of the open effect, oldest first.
    pub pairs: VecDeque<(f32, f32)>,
    /// Telemetry injected by demos and tests, used instead of the engine's while set.
    pub injected: Option<cantus_engine::Telemetry>,
    /// The other side of A/B for each effect that has one: its parameters, and whether B
    /// is the one showing.
    ab: HashMap<EffectId, (BTreeMap<String, f32>, bool)>,
    pub limiter: limiter::State,
    pub space: space::State,
    pub multiband: multiband::State,
    pub deesser: deesser::State,
    pub gate: gate::State,
    pub stereo: stereo::State,
    pub maximizer: maximizer::State,
    pub saturator: saturator::State,
    pub concentus: concentus::State,
    pub flexus: flexus::State,
    pub phasis: phasis::State,
    pub tremor: tremor::State,
    pub vibrans: vibrans::State,
    pub anulus: anulus::State,
    pub translatio: translatio::State,
    pub fluctus: fluctus::State,
    pub tonsor: tonsor::State,
    pub impetus: impetus::State,
    pub discrimen: discrimen::State,
    pub speculum: speculum::State,
    pub tonus: tonus::State,
    pub aula: aula::State,             // r39:conv
    pub cribrum: cribrum::State,       // fx:contract
    pub fragor: fragor::State,         // fx:contract
    pub lapsus: lapsus::State,         // fx:contract
    pub vetus: vetus::State,           // fx:contract
    pub libra: libra::State,           // fx:contract
    pub tabula: tabula::State,         // fx3:contract
    pub saltus: saltus::State,         // fx3:contract
    pub rota: rota::State,             // fx3:contract
    pub arca: arca::State,             // fx3:contract
    pub loquax: loquax::State,         // fxa:contract
    pub fractus: fractus::State,       // fxa:contract
    pub caelum: caelum::State,         // fxa:contract
    pub vinculum: vinculum::State,     // fxb:contract
    pub lenis: lenis::State,           // fxb:contract
    pub cedo: cedo::State,             // fxb:contract
    pub purus: purus::State,           // fxc:contract
    pub nitor: nitor::State,           // r41:contract
    pub comparatio: comparatio::State, // fxc:contract
    pub delay: delay::State,           // r39:delay
    /// r47:recorder — the recorder on the strip's face (ADR 0182).
    pub strip_rec: crate::views::strip_rec::State,
    /// The X-Y pad's and the formula controller's window (fxd step 3).
    pub fxd: fxd_window::State, // fxd
    /// Hosted plug-ins' editors and menus (`views::plugins`).
    pub hosted: crate::views::plugins::State,
    /// The open editor's frame: its preset, its lists.
    pub chrome: frame::Chrome,
    /// Where the floating editor sits (every effect's editor opens where the last was).
    pub pos: Option<egui::Pos2>,
    /// The footer's chips, formatted when they change.
    pub chips: frame::ChipText,
    /// The open effect's parameters as the host read them, and the project revision they
    /// were read at: an editor at rest copies nothing (`host::DawHost::new`).
    pub(crate) spec_cache: Option<(u64, EffectId, EffectSpec)>,
    /// The step a device's own undo put on the redo list, and the revision after it: its
    /// redo is offered while nothing else has changed the project.
    pub(crate) redo_mark: Option<(EffectId, u64)>,
}

impl FxEditors {
    /// Feed (input, output) pairs directly — what the engine's analyser tap does — for
    /// screenshots and tests with no engine. Interleaved: in, out, in, out…
    pub fn feed(&mut self, interleaved: &[f32]) {
        for p in interleaved.chunks_exact(2) {
            if self.pairs.len() == PAIRS {
                self.pairs.pop_front();
            }
            self.pairs.push_back((p[0], p[1]));
        }
    }

    /// Whether B is showing for this effect.
    pub fn on_b(&self, effect: EffectId) -> bool {
        self.ab.get(&effect).is_some_and(|(_, b)| *b)
    }
}

impl CantusApp {
    /// The telemetry of `effect`, a unit of `kind`: injected (demos, tests), or the
    /// engine's when its last readings are that unit's — zeros (at rest) until then. The
    /// engine keeps the last analysed unit's numbers until the next one reports: an editor
    /// opened on another effect, or on a unit replaced under the same id, read them as its
    /// own for a block or more (2026-11-27: Multiplex took another kind's slot 22 for its
    /// sample rate, 1.52 Hz, and a clamp in its curve panicked — the soak under load).
    pub fn fx_telemetry_of(&self, effect: EffectId, kind: EffectKind) -> cantus_engine::Telemetry {
        if let Some(t) = self.fx.injected {
            return t;
        }
        let m = self.engine.meters();
        if m.fx_of == Some((effect, kind)) {
            m.fx
        } else {
            [0.0; cantus_engine::TELEMETRY_LEN]
        }
    }

    pub(crate) fn open_fx_editor(&mut self, strip: StripId, effect: EffectId, kind: EffectKind) {
        // r42:editor-windows (ADR 0161): parked beside its slot, it comes back into it; a
        // new one makes room — the unpinned effect editors close (closing one forgets the
        // hosted plug-in waiting in its frame, ADR 0073), a pinned one is parked.
        if self.fx.open.map(|o| o.1) != Some(effect) && !self.unpark_effect(effect) {
            self.room_for_effect(crate::editor_windows::EffectSlot::Fx);
        }
        self.fx.open = Some((strip, effect, kind));
        self.fx.pairs.clear();
        self.editors.live_effect = Some(effect);
        self.sync_editor_engine();
    }

    pub fn close_fx_editor(&mut self) {
        // Closed (by hand, or for another editor): a hosted plug-in waiting in it for its
        // helper no longer opens its own window when it is in (ADR 0073).
        self.forget_waiting_frame(EffectId(u64::MAX));
        if self.fx.open.take().is_some() {
            self.sync_editor_engine(); // r42:editor-windows — the analyser follows
        }
    }

    /// The hosted insert whose Cantus frame is open, unless it is `keep`: no longer waited
    /// for (`views.pending`).
    fn forget_waiting_frame(&mut self, keep: EffectId) {
        if let Some((_, e, EffectKind::External)) = self.fx.open {
            if e != keep {
                self.fx
                    .hosted
                    .views
                    .forget_pending(crate::views::plugin_notice::Target::Insert(e));
            }
        }
    }

    pub(crate) fn pump_fx_pairs(&mut self, pairs: &[f32]) {
        // r42:editor-windows — only into the editor the analyser looks at (ADR 0161).
        if self
            .fx
            .open
            .is_some_and(|o| self.editors.analysed == Some(o.1))
        {
            self.fx.feed(pairs);
        }
    }

    /// Set one parameter; a gesture merges frame to frame into one undo step.
    pub fn set_fx_param(
        &mut self,
        strip: StripId,
        effect: EffectId,
        key: &str,
        value: f32,
        gesture: bool,
    ) {
        let cmd = Command::SetEffectParam {
            strip,
            effect,
            key: key.to_string(),
            value,
        };
        if gesture {
            self.exec_merging(cmd, MergeKey::of(&("fx", effect.0, key)));
        } else {
            self.exec(cmd);
        }
    }

    /// Replace an effect's parameters with `params`, as one command: keys it names are
    /// set, every other stored key is cleared back to its default.
    pub fn apply_fx_params(
        &mut self,
        strip: StripId,
        effect: EffectId,
        params: &BTreeMap<String, f32>,
        label_key: &str,
    ) {
        let Some(slot) = self.project().effect(strip, effect).cloned() else {
            return;
        };
        // fx3:tabula — a board preset brings its pedals: the whole board in one step.
        if slot.spec.kind == EffectKind::Board && tabula::load_board(self, strip, effect, params) {
            return;
        }
        // fxb:cedo — a preset naming no Auto floor commits its crossover's.
        let completed;
        let params = if slot.spec.kind == EffectKind::Ducker {
            let mut m = params.clone();
            cantus_core::fx::cedo::complete_floor(&mut m);
            completed = m;
            &completed
        } else {
            params
        };
        let mut commands = Vec::new();
        // fxa:loquax — a look (Loquax's microphone): set when the map names it (a factory
        // preset suggests its object, a user's keeps the one it was saved with), left as it
        // is when it does not (an older preset, the other side of A/B).
        let kind = slot.spec.kind;
        for info in kind.params() {
            if kind.is_look(info.key) {
                if let Some(v) = params.get(info.key) {
                    if slot.spec.get(info.key) != *v {
                        commands.push(Command::SetEffectParam {
                            strip,
                            effect,
                            key: info.key.to_string(),
                            value: *v,
                        });
                    }
                }
                continue;
            }
            match params.get(info.key) {
                Some(v) => {
                    if slot.spec.params.get(info.key) != Some(v) {
                        commands.push(Command::SetEffectParam {
                            strip,
                            effect,
                            key: info.key.to_string(),
                            value: *v,
                        });
                    }
                }
                None => {
                    if slot.spec.kind.sparse() {
                        if slot.spec.params.contains_key(info.key) {
                            commands.push(Command::ClearEffectParam {
                                strip,
                                effect,
                                key: info.key.to_string(),
                            });
                        }
                    } else if slot.spec.get(info.key) != info.default {
                        commands.push(Command::SetEffectParam {
                            strip,
                            effect,
                            key: info.key.to_string(),
                            value: info.default,
                        });
                    }
                }
            }
        }
        // fxa:fractus — a Fractus preset's lanes ride in its map (`fractus::to_flat`): set in
        // the same step; a map with none clears them.
        if kind == EffectKind::Glitch {
            let want = cantus_core::fx::fractus::pattern_of_flat(params);
            let now = slot.spec.fractus.as_deref();
            for lane in 0..cantus_core::fx::fractus::LANES {
                let w = want.as_ref().map_or(&[][..], |p| p.lane(lane));
                if w != now.map_or(&[][..], |p| p.lane(lane)) {
                    commands.push(Command::SetFractusLane {
                        strip,
                        effect,
                        lane: lane as u8,
                        blocks: w.to_vec(),
                    });
                }
            }
        }
        // fxb:cedo — a Cedo preset's shape rides in its map (`cedo::to_flat`): set in the
        // same step; a map with none draws the classic pump again.
        if slot.spec.kind == EffectKind::Ducker {
            let want = cantus_core::fx::cedo::shape_of_flat(params);
            if want.as_ref() != slot.spec.cedo.as_deref() {
                commands.push(Command::SetCedoShape {
                    strip,
                    effect,
                    shape: want.map(Box::new),
                    pedal: None,
                });
            }
        }
        if !commands.is_empty() {
            self.exec(Command::Batch {
                label_key: label_key.into(),
                commands,
            });
        }
    }

    /// Switch between A and B: the showing side is kept, the other one applied — one
    /// command, so one step of undo.
    pub fn toggle_ab(&mut self, strip: StripId, effect: EffectId) {
        let Some(current) = self
            .project()
            .effect(strip, effect)
            .map(|e| preset_map(&e.spec))
        // fxa:fractus, fxb:cedo (its lanes, its shape too)
        else {
            return;
        };
        let (mut other, on_b) = self
            .fx
            .ab
            .remove(&effect)
            .unwrap_or_else(|| (current.clone(), false));
        // fxa:loquax — A/B compares the sound: a look (Loquax's microphone) stays.
        if let Some(kind) = self.project().effect(strip, effect).map(|e| e.spec.kind) {
            other.retain(|k, _| !kind.is_look(k));
        }
        self.apply_fx_params(strip, effect, &other, "cmd.fx_ab");
        self.fx.ab.insert(effect, (current, !on_b));
    }

    /// Copy the showing side onto the other one.
    pub fn copy_ab(&mut self, effect: EffectId, params: &BTreeMap<String, f32>) {
        let on_b = self.fx.on_b(effect);
        self.fx.ab.insert(effect, (params.clone(), on_b));
    }
}

/// The folder a kind's user presets live in.
pub fn user_preset_dir(kind: EffectKind) -> std::path::PathBuf {
    crate::app::data_dir()
        .join("presets")
        .join(format!("{kind:?}").to_lowercase())
}

/// The user's presets for a kind, by name.
pub fn user_presets(kind: EffectKind) -> Vec<(String, BTreeMap<String, f32>)> {
    let mut out = Vec::new();
    if let Ok(dir) = std::fs::read_dir(user_preset_dir(kind)) {
        for entry in dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if let Ok(params) = serde_json::from_str::<BTreeMap<String, f32>>(&text) {
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                out.push((name, params));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// What a preset of `spec` holds (a user's saved one, the other side of A/B): its values,
/// and the content a flat map carries — a board's pedals (fx3:tabula), Fractus's lanes
/// (fxa:fractus), Cedo's shape (fxb:cedo).
pub fn preset_map(spec: &EffectSpec) -> BTreeMap<String, f32> {
    match spec.kind {
        EffectKind::Board => tabula::preset_params(spec),
        EffectKind::Glitch => {
            cantus_core::fx::fractus::to_flat(&spec.params, spec.fractus.as_deref())
        }
        EffectKind::Ducker => cantus_core::fx::cedo::to_flat(&spec.params, spec.cedo.as_deref()),
        _ => spec.params.clone(),
    }
}

/// Save the current parameters as a user preset.
pub fn save_user_preset(
    kind: EffectKind,
    name: &str,
    params: &BTreeMap<String, f32>,
) -> Result<(), String> {
    // fxa:loquax — a user's preset keeps the look it was saved with (Loquax's object), its
    // default written out when it was never moved, so loading it always sets it.
    let mut params = params.clone();
    for info in kind.params().iter().filter(|i| kind.is_look(i.key)) {
        params.entry(info.key.to_string()).or_insert(info.default);
    }
    let params = &params;
    let clean: String = name
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '-' } else { c })
        .collect();
    let clean = clean.trim();
    if clean.is_empty() {
        return Err(t("preset.empty_name"));
    }
    let dir = user_preset_dir(kind);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(params).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{clean}.json")), text).map_err(|e| e.to_string())
}

/// A kind's factory presets: those written in code, then its data presets (round 37,
/// ADR 0101, `crate::preset_data`). // r37:library
pub fn factory_presets(kind: EffectKind) -> &'static [FactoryPreset] {
    crate::preset_data::effect_presets(kind, code_presets(kind)) // r37:library
}

/// A kind's factory presets written in code. // r37:library
pub fn code_presets(kind: EffectKind) -> &'static [FactoryPreset] {
    match kind {
        EffectKind::Eq => crate::views::eq_editor::FACTORY_PRESETS,
        EffectKind::Compressor => crate::views::comp_editor::FACTORY_PRESETS,
        EffectKind::Limiter => limiter::FACTORY_PRESETS,
        EffectKind::Space => space::FACTORY_PRESETS,
        EffectKind::Multiband => multiband::FACTORY_PRESETS,
        EffectKind::DeEsser => deesser::FACTORY_PRESETS,
        EffectKind::Gate => gate::FACTORY_PRESETS,
        EffectKind::Stereo => stereo::FACTORY_PRESETS,
        EffectKind::Maximizer => maximizer::FACTORY_PRESETS,
        EffectKind::Saturator => saturator::FACTORY_PRESETS,
        EffectKind::Chorus => concentus::FACTORY_PRESETS,
        EffectKind::Flanger => flexus::FACTORY_PRESETS,
        EffectKind::Phaser => phasis::FACTORY_PRESETS,
        EffectKind::Tremolo => tremor::FACTORY_PRESETS,
        EffectKind::Vibrato => vibrans::FACTORY_PRESETS,
        EffectKind::RingMod => anulus::FACTORY_PRESETS,
        EffectKind::FreqShift => translatio::FACTORY_PRESETS,
        EffectKind::VolumeShaper => fluctus::FACTORY_PRESETS,
        EffectKind::Clipper => tonsor::FACTORY_PRESETS,
        EffectKind::Transient => impetus::FACTORY_PRESETS,
        EffectKind::TransientSplit => discrimen::FACTORY_PRESETS,
        EffectKind::Analyzer => speculum::FACTORY_PRESETS,
        EffectKind::AutoTune => tonus::FACTORY_PRESETS,
        EffectKind::Aula => aula::FACTORY_PRESETS, // r39:conv
        EffectKind::AutoFilter => cribrum::FACTORY_PRESETS, // fx:contract
        EffectKind::Pedal => fragor::FACTORY_PRESETS, // fx:contract
        EffectKind::TimeShaper => lapsus::FACTORY_PRESETS, // fx:contract
        EffectKind::LoFi => vetus::FACTORY_PRESETS, // fx:contract
        EffectKind::Utility => libra::FACTORY_PRESETS, // fx:contract
        EffectKind::Board => tabula::factory_presets(), // fx3:tabula
        EffectKind::PitchShift => saltus::FACTORY_PRESETS, // fx3:contract
        EffectKind::Rotary => rota::FACTORY_PRESETS, // fx3:contract
        EffectKind::Amp => arca::FACTORY_PRESETS,  // fx3:contract
        EffectKind::Vocoder => loquax::FACTORY_PRESETS, // fxa:contract
        EffectKind::Glitch => fractus::FACTORY_PRESETS, // fxa:contract
        EffectKind::Shimmer => caelum::FACTORY_PRESETS, // fxa:contract
        EffectKind::BusCompressor => vinculum::FACTORY_PRESETS, // fxb:contract
        EffectKind::ResonanceSuppressor => lenis::FACTORY_PRESETS, // fxb:contract
        EffectKind::Ducker => cedo::FACTORY_PRESETS, // fxb:contract
        EffectKind::Repair => purus::FACTORY_PRESETS, // fxc:contract
        EffectKind::Enhancer => nitor::FACTORY_PRESETS, // r41:contract
        EffectKind::Reference => comparatio::FACTORY_PRESETS, // fxc:contract
        EffectKind::Delay => delay::FACTORY_PRESETS, // r39:delay
        _ => &[],
    }
}

/// **Where every effect editor goes on screen** (ADR 0024 §5, §8) — the one function
/// that decides it. Today each editor is a floating window of its own
/// ([`frame::place`]), sized by its kind's design and scale, with no egui title bar;
/// when the workspace's docks exist, this is the line that makes it a dock tab, and no
/// editor changes.
pub fn open_window(
    ctx: &egui::Context,
    id: egui::Id,
    pos: &mut Option<egui::Pos2>,
    kind: EffectKind,
    add: impl FnOnce(&mut egui::Ui) -> frame::Out,
) -> bool {
    open_window_sized(ctx, id, pos, kind, frame::designed_size(kind), add)
}

/// How much of its designed height an editor may give up before it shrinks as a whole.
pub const MIN_HEIGHT_SHARE: f32 = 0.70;

/// Round 44, the owner's rule for an editor taller than the workspace (choice B of the
/// mock-ups): its words and controls keep their size; the window gives up height — the
/// display shrinks, the cards do not — down to [`MIN_HEIGHT_SHARE`] of its design. Only
/// past that (or when it is too wide too) does [`Shell::fit_within`](crate::kit::shell)
/// draw it smaller. `k` is the scale chosen for it; `room` the workspace, in points.
pub fn give_height(designed: egui::Vec2, k: f32, room: egui::Vec2) -> egui::Vec2 {
    if designed.x * k <= room.x && designed.y * k > room.y {
        egui::vec2(
            designed.x,
            (room.y / k.max(0.01)).max(designed.y * MIN_HEIGHT_SHARE),
        )
    } else {
        designed
    }
}

/// [`open_window`] at a size of the editor's own at 100 % (a hosted plug-in's generic
/// editor fits its parameters).
pub fn open_window_sized(
    ctx: &egui::Context,
    id: egui::Id,
    pos: &mut Option<egui::Pos2>,
    kind: EffectKind,
    designed: egui::Vec2,
    add: impl FnOnce(&mut egui::Ui) -> frame::Out,
) -> bool {
    use crate::views::workspace_device as device;
    // A device of the workspace (round 20): closed from outside (Esc, the tray), kept
    // open but not drawn while minimised, over the workspace while maximised, and back
    // where it floated last.
    let key = id.value();
    let st = device::register_area(ctx, key, frame::hue_of(kind), || {
        crate::i18n::t(kind.name_key())
    });
    if st.closed {
        return false;
    }
    if st.minimised {
        return true;
    }
    if st.raise {
        // *Open the editor* on an editor already open (round 27, ADR 0051): above the
        // other windows. The area is `frame::place`'s, at the middle order.
        ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
    }
    // Round 43, `polish`: never larger than the workspace — at the interface's 200 % on a
    // 1080p screen an editor at its chosen scale ran off the screen with its controls out of
    // reach. It shows at the largest scale that fits, and keeps inside the workspace.
    let shell = frame::shell_of(kind);
    let room = device::workspace_area(ctx).unwrap_or_else(|| ctx.content_rect());
    let given = give_height(designed, shell.chosen_scale(ctx), room.size());
    let gave = given != designed;
    let designed = given;
    shell.fit_within(ctx, designed, room.size());
    // r51:faces7 — nor does a scale just chosen put it past the workspace's edge (of a
    // maximised one, once it is restored).
    let scaled = st.maximised.is_none() && device::note_scale(ctx, key, shell.chosen_scale(ctx));
    let fitted = shell.fitted(ctx) || gave || scaled;
    let size = designed * shell.scale(ctx);
    let (at, size) = match st.maximised {
        Some(area) => (area.min, area.size()),
        None => match st.place {
            Some(p) => (frame::position(ctx, Some(p), size), size),
            // r42:editor-windows (ADR 0161): opening for the first time where the last one
            // was — unless that covers another editor on screen, then where it covers them
            // least (several editors side by side).
            None => {
                let want = frame::position(ctx, *pos, size);
                // Inside the workspace (never over the top bar or the status line).
                let area = device::workspace_area(ctx).unwrap_or_else(|| ctx.content_rect());
                let r = device::free_spot(ctx, key, size, area, Some(want));
                (r.min, size)
            }
        },
    };
    // A window shrunk to fit, or that gave up height, sits wholly inside the workspace.
    let at = if fitted && st.maximised.is_none() {
        egui::pos2(
            at.x.clamp(room.left(), (room.right() - size.x).max(room.left())),
            at.y.clamp(room.top(), (room.bottom() - size.y).max(room.top())),
        )
    } else {
        at
    };
    let mut out = frame::Out::default();
    frame::place(ctx, id, at, size, |ui| out = add(ui));
    device::note_layer(ctx, key, egui::LayerId::new(egui::Order::Middle, id));
    let whole = egui::Rect::from_min_size(at, size);
    let header = egui::Rect::from_min_max(at, egui::pos2(whole.right(), out.body.top()));
    device::note_shown(ctx, key, whole, header, out.window);
    if st.maximised.is_none() {
        let to = at + out.moved;
        *pos = Some(to);
        device::remember_place(ctx, key, egui::Rect::from_min_size(to, size));
    }
    // Meters and histories move with the audio: at most 60 frames a second, through the
    // ticker (16 ms asked of egui directly drew at the screen's rate, round 38). An editor
    // that knows it is still asks for none (Delay's, round 39, ADR 0115).
    if !out.at_rest {
        crate::views::workspace_ticker::moving(ctx, crate::views::workspace_ticker::Reason::Live);
    }
    !out.close
}

/// The device id of an effect's editor window: its key among the workspace's devices.
pub fn device_id(effect: cantus_core::EffectId) -> egui::Id {
    egui::Id::new(("fx-editor", effect.0))
}

/// One of the effect editors that run on any [`host::FxHost`], with its state — for a
/// host that shows one editor on its own: the exported plug-in's window (ADR 0020).
pub enum Editor {
    Gate(Box<gate::State>),
    Stereo(Box<stereo::State>),
    Multiband(Box<multiband::State>),
    Space(Box<space::State>),
    Limiter(Box<limiter::State>),
    DeEsser(Box<deesser::State>),
    Comp(Box<crate::views::comp_editor::State>),
    Eq(Box<crate::views::eq_editor::EqEditor>),
    Maximizer(Box<maximizer::State>),
    Saturator(Box<saturator::State>),
    Concentus(Box<concentus::State>),
    Flexus(Box<flexus::State>),
    Phasis(Box<phasis::State>),
    Tremor(Box<tremor::State>),
    Vibrans(Box<vibrans::State>),
    Anulus(Box<anulus::State>),
    Translatio(Box<translatio::State>),
    Fluctus(Box<fluctus::State>),
    Tonsor(Box<tonsor::State>),
    Impetus(Box<impetus::State>),
    Discrimen(Box<discrimen::State>),
    Speculum(Box<speculum::State>),
    Tonus(Box<tonus::State>),
    Aula(Box<aula::State>),             // r39:conv
    Cribrum(Box<cribrum::State>),       // fx:contract
    Fragor(Box<fragor::State>),         // fx:contract
    Lapsus(Box<lapsus::State>),         // fx:contract
    Vetus(Box<vetus::State>),           // fx:contract
    Libra(Box<libra::State>),           // fx:contract
    Tabula(Box<tabula::State>),         // fx3:contract
    Saltus(Box<saltus::State>),         // fx3:contract
    Rota(Box<rota::State>),             // fx3:contract
    Arca(Box<arca::State>),             // fx3:contract
    Loquax(Box<loquax::State>),         // fxa:contract
    Fractus(Box<fractus::State>),       // fxa:contract
    Caelum(Box<caelum::State>),         // fxa:contract
    Vinculum(Box<vinculum::State>),     // fxb:contract
    Lenis(Box<lenis::State>),           // fxb:contract
    Cedo(Box<cedo::State>),             // fxb:contract
    Purus(Box<purus::State>),           // fxc:contract
    Nitor(Box<nitor::State>),           // r41:contract
    Comparatio(Box<comparatio::State>), // fxc:contract
    Delay(Box<delay::State>),           // r39:delay
}

impl Editor {
    /// The editor of `kind`, if it runs on [`host::FxHost`].
    pub fn of(kind: EffectKind) -> Option<Editor> {
        match kind {
            EffectKind::Gate => Some(Editor::Gate(Box::default())),
            EffectKind::Stereo => Some(Editor::Stereo(Box::default())),
            EffectKind::Multiband => Some(Editor::Multiband(Box::default())),
            EffectKind::Space => Some(Editor::Space(Box::default())),
            EffectKind::Limiter => Some(Editor::Limiter(Box::default())),
            EffectKind::DeEsser => Some(Editor::DeEsser(Box::default())),
            EffectKind::Compressor => Some(Editor::Comp(Box::default())),
            EffectKind::Eq => Some(Editor::Eq(Box::default())),
            EffectKind::Maximizer => Some(Editor::Maximizer(Box::default())),
            EffectKind::Saturator => Some(Editor::Saturator(Box::default())),
            EffectKind::Chorus => Some(Editor::Concentus(Box::default())),
            EffectKind::Flanger => Some(Editor::Flexus(Box::default())),
            EffectKind::Phaser => Some(Editor::Phasis(Box::default())),
            EffectKind::Tremolo => Some(Editor::Tremor(Box::default())),
            EffectKind::Vibrato => Some(Editor::Vibrans(Box::default())),
            EffectKind::RingMod => Some(Editor::Anulus(Box::default())),
            EffectKind::FreqShift => Some(Editor::Translatio(Box::default())),
            EffectKind::VolumeShaper => Some(Editor::Fluctus(Box::default())),
            EffectKind::Clipper => Some(Editor::Tonsor(Box::default())),
            EffectKind::Transient => Some(Editor::Impetus(Box::default())),
            EffectKind::TransientSplit => Some(Editor::Discrimen(Box::default())),
            EffectKind::Analyzer => Some(Editor::Speculum(Box::default())),
            EffectKind::AutoTune => Some(Editor::Tonus(Box::default())),
            EffectKind::Aula => Some(Editor::Aula(Box::default())), // r39:conv
            EffectKind::AutoFilter => Some(Editor::Cribrum(Box::default())), // fx:contract
            EffectKind::Pedal => Some(Editor::Fragor(Box::default())), // fx:contract
            EffectKind::TimeShaper => Some(Editor::Lapsus(Box::default())), // fx:contract
            EffectKind::LoFi => Some(Editor::Vetus(Box::default())), // fx:contract
            EffectKind::Utility => Some(Editor::Libra(Box::default())), // fx:contract
            EffectKind::Board => Some(Editor::Tabula(Box::default())), // fx3:contract
            EffectKind::PitchShift => Some(Editor::Saltus(Box::default())), // fx3:contract
            EffectKind::Rotary => Some(Editor::Rota(Box::default())), // fx3:contract
            EffectKind::Amp => Some(Editor::Arca(Box::default())),  // fx3:contract
            EffectKind::Vocoder => Some(Editor::Loquax(Box::default())), // fxa:contract
            EffectKind::Glitch => Some(Editor::Fractus(Box::default())), // fxa:contract
            EffectKind::Shimmer => Some(Editor::Caelum(Box::default())), // fxa:contract
            EffectKind::BusCompressor => Some(Editor::Vinculum(Box::default())), // fxb:contract
            EffectKind::ResonanceSuppressor => Some(Editor::Lenis(Box::default())), // fxb:contract
            EffectKind::Ducker => Some(Editor::Cedo(Box::default())), // fxb:contract
            EffectKind::Repair => Some(Editor::Purus(Box::default())), // fxc:contract
            EffectKind::Enhancer => Some(Editor::Nitor(Box::default())), // r41:contract
            EffectKind::Reference => Some(Editor::Comparatio(Box::default())), // fxc:contract
            EffectKind::Delay => Some(Editor::Delay(Box::default())), // r39:delay
            _ => None,
        }
    }

    /// The editor in its device frame, filling `ui`.
    pub fn show(&mut self, host: &mut dyn host::FxHost, ui: &mut egui::Ui) -> frame::Out {
        match self {
            Editor::Gate(st) => gate::editor(host, st, ui),
            Editor::Stereo(st) => stereo::editor(host, st, ui),
            Editor::Multiband(st) => multiband::editor(host, st, ui),
            Editor::Space(st) => space::editor(host, st, ui),
            Editor::Limiter(st) => limiter::editor(host, st, ui),
            Editor::DeEsser(st) => deesser::editor(host, st, ui),
            Editor::Comp(st) => crate::views::comp_editor::editor(host, st, ui),
            Editor::Eq(st) => crate::views::eq_editor::editor(host, st, ui),
            Editor::Maximizer(st) => maximizer::editor(host, st, ui),
            Editor::Saturator(st) => saturator::editor(host, st, ui),
            Editor::Concentus(st) => concentus::editor(host, st, ui),
            Editor::Flexus(st) => flexus::editor(host, st, ui),
            Editor::Phasis(st) => phasis::editor(host, st, ui),
            Editor::Tremor(st) => tremor::editor(host, st, ui),
            Editor::Vibrans(st) => vibrans::editor(host, st, ui),
            Editor::Anulus(st) => anulus::editor(host, st, ui),
            Editor::Translatio(st) => translatio::editor(host, st, ui),
            Editor::Fluctus(st) => fluctus::editor(host, st, ui),
            Editor::Tonsor(st) => tonsor::editor(host, st, ui),
            Editor::Impetus(st) => impetus::editor(host, st, ui),
            Editor::Discrimen(st) => discrimen::editor(host, st, ui),
            Editor::Speculum(st) => speculum::editor(host, st, ui),
            Editor::Tonus(st) => tonus::editor(host, st, ui),
            Editor::Aula(st) => aula::editor(host, st, ui), // r39:conv
            Editor::Cribrum(st) => cribrum::editor(host, st, ui), // fx:contract
            Editor::Fragor(st) => fragor::editor(host, st, ui), // fx:contract
            Editor::Lapsus(st) => lapsus::editor(host, st, ui), // fx:contract
            Editor::Vetus(st) => vetus::editor(host, st, ui), // fx:contract
            Editor::Libra(st) => libra::editor(host, st, ui), // fx:contract
            Editor::Tabula(st) => tabula::editor(host, st, ui), // fx3:contract
            Editor::Saltus(st) => saltus::editor(host, st, ui), // fx3:contract
            Editor::Rota(st) => rota::editor(host, st, ui), // fx3:contract
            Editor::Arca(st) => arca::editor(host, st, ui), // fx3:contract
            Editor::Loquax(st) => loquax::editor(host, st, ui), // fxa:contract
            Editor::Fractus(st) => fractus::editor(host, st, ui), // fxa:contract
            Editor::Caelum(st) => caelum::editor(host, st, ui), // fxa:contract
            Editor::Vinculum(st) => vinculum::editor(host, st, ui), // fxb:contract
            Editor::Lenis(st) => lenis::editor(host, st, ui), // fxb:contract
            Editor::Cedo(st) => cedo::editor(host, st, ui), // fxb:contract
            Editor::Purus(st) => purus::editor(host, st, ui), // fxc:contract
            Editor::Nitor(st) => nitor::editor(host, st, ui), // r41:contract
            Editor::Comparatio(st) => comparatio::editor(host, st, ui), // fxc:contract
            Editor::Delay(st) => delay::editor(host, st, ui), // r39:delay
        }
    }
}

/// The window of the open editor (Porta, Terminus, Spatium, Multiplex, Sibilus, a hosted
/// plug-in), drawn every frame while one is open.
pub fn window(app: &mut CantusApp, ctx: &egui::Context) {
    // Speculums docked in the workspace, each its own tab (ADR 0056).
    speculum::docked(app, ctx);
    let Some((strip, effect, kind)) = app.fx.open else {
        return;
    };
    if app.project().effect(strip, effect).is_none() {
        app.close_fx_editor();
        return;
    }
    let open = match kind {
        EffectKind::Gate
        | EffectKind::Multiband
        | EffectKind::Space
        | EffectKind::Limiter
        | EffectKind::DeEsser
        | EffectKind::Stereo
        | EffectKind::Maximizer
        | EffectKind::Saturator
        | EffectKind::Chorus
        | EffectKind::Flanger
        | EffectKind::Phaser
        | EffectKind::Tremolo
        | EffectKind::Vibrato
        | EffectKind::RingMod
        | EffectKind::FreqShift
        | EffectKind::VolumeShaper
        | EffectKind::Clipper
        | EffectKind::Transient
        | EffectKind::TransientSplit
        | EffectKind::Analyzer
        | EffectKind::AutoTune
        | EffectKind::Aula // r39:conv
        | EffectKind::AutoFilter // fx:contract
        | EffectKind::Pedal // fx:contract
        | EffectKind::TimeShaper // fx:contract
        | EffectKind::LoFi // fx:contract
        | EffectKind::Utility // fx:contract
        | EffectKind::Board // fx3:contract
        | EffectKind::PitchShift // fx3:contract
        | EffectKind::Rotary // fx3:contract
        | EffectKind::Amp // fx3:contract
        | EffectKind::Vocoder // fxa:contract
        | EffectKind::Glitch // fxa:contract
        | EffectKind::Shimmer // fxa:contract
        | EffectKind::BusCompressor // fxb:contract
        | EffectKind::ResonanceSuppressor // fxb:contract
        | EffectKind::Ducker // fxb:contract
        | EffectKind::Repair // fxc:contract
        | EffectKind::Reference // fxc:contract
        | EffectKind::Enhancer // r41:contract
        | EffectKind::Delay // r39:delay
        | EffectKind::Recorder // r47:recorder
        | EffectKind::External => {
            let mut pos = app.fx.pos;
            let mut designed = frame::designed_size(kind);
            if let Some(h) = app
                .fx
                .hosted
                .editor
                .wanted
                .filter(|_| kind == EffectKind::External)
            {
                designed.y = h;
            }
            let open = open_window_sized(
                ctx,
                egui::Id::new(("fx-editor", effect.0)),
                &mut pos,
                kind,
                designed,
                |ui| match kind {
                    EffectKind::Gate => gate::framed(app, ui, strip, effect),
                    EffectKind::Multiband => multiband::framed(app, ui, strip, effect),
                    EffectKind::Space => space::framed(app, ui, strip, effect),
                    EffectKind::Limiter => limiter::framed(app, ui, strip, effect),
                    EffectKind::DeEsser => deesser::framed(app, ui, strip, effect),
                    EffectKind::Stereo => stereo::framed(app, ui, strip, effect),
                    EffectKind::Maximizer => maximizer::framed(app, ui, strip, effect),
                    EffectKind::Saturator => saturator::framed(app, ui, strip, effect),
                    EffectKind::Chorus => concentus::framed(app, ui, strip, effect),
                    EffectKind::Flanger => flexus::framed(app, ui, strip, effect),
                    EffectKind::Phaser => phasis::framed(app, ui, strip, effect),
                    EffectKind::Tremolo => tremor::framed(app, ui, strip, effect),
                    EffectKind::Vibrato => vibrans::framed(app, ui, strip, effect),
                    EffectKind::RingMod => anulus::framed(app, ui, strip, effect),
                    EffectKind::FreqShift => translatio::framed(app, ui, strip, effect),
                    EffectKind::VolumeShaper => fluctus::framed(app, ui, strip, effect),
                    EffectKind::Clipper => tonsor::framed(app, ui, strip, effect),
                    EffectKind::Transient => impetus::framed(app, ui, strip, effect),
                    EffectKind::TransientSplit => discrimen::framed(app, ui, strip, effect),
                    EffectKind::Analyzer => speculum::framed(app, ui, strip, effect),
                    EffectKind::AutoTune => tonus::framed(app, ui, strip, effect),
                    EffectKind::Aula => aula::framed(app, ui, strip, effect), // r39:conv
                    EffectKind::AutoFilter => cribrum::framed(app, ui, strip, effect), // fx:contract
                    EffectKind::Pedal => fragor::framed(app, ui, strip, effect), // fx:contract
                    EffectKind::TimeShaper => lapsus::framed(app, ui, strip, effect), // fx:contract
                    EffectKind::LoFi => vetus::framed(app, ui, strip, effect), // fx:contract
                    EffectKind::Utility => libra::framed(app, ui, strip, effect), // fx:contract
                    EffectKind::Board => tabula::framed(app, ui, strip, effect), // fx3:contract
                    EffectKind::PitchShift => saltus::framed(app, ui, strip, effect), // fx3:contract
                    EffectKind::Rotary => rota::framed(app, ui, strip, effect), // fx3:contract
                    EffectKind::Amp => arca::framed(app, ui, strip, effect), // fx3:contract
                    EffectKind::Vocoder => loquax::framed(app, ui, strip, effect), // fxa:contract
                    EffectKind::Glitch => fractus::framed(app, ui, strip, effect), // fxa:contract
                    EffectKind::Shimmer => caelum::framed(app, ui, strip, effect), // fxa:contract
                    EffectKind::BusCompressor => vinculum::framed(app, ui, strip, effect), // fxb:contract
                    EffectKind::ResonanceSuppressor => lenis::framed(app, ui, strip, effect), // fxb:contract
                    EffectKind::Ducker => cedo::framed(app, ui, strip, effect), // fxb:contract
                    EffectKind::Repair => purus::framed(app, ui, strip, effect), // fxc:contract
                    EffectKind::Enhancer => nitor::framed(app, ui, strip, effect), // r41:contract
                    EffectKind::Reference => comparatio::framed(app, ui, strip, effect), // fxc:contract
                    EffectKind::Delay => delay::framed(app, ui, strip, effect), // r39:delay
                    EffectKind::Recorder => crate::views::strip_rec::framed(app, ui, strip, effect), // r47:recorder
                    _ => crate::views::plugins::framed(app, ui, strip, effect),
                },
            );
            app.fx.pos = pos;
            open
        }
        // Every other kind has no editor of its own (Aequalis and Comprimo have their
        // windows in `views::eq_editor` and `views::comp_editor`).
        _ => false,
    };
    if !open {
        app.close_fx_editor();
    }
}

/// The inspector's picture of an effect with an editor behind this module.
pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    match spec.kind {
        EffectKind::Limiter => limiter::preview(ui, spec),
        EffectKind::Space => space::preview(ui, spec),
        EffectKind::Multiband => multiband::preview(ui, spec),
        EffectKind::DeEsser => deesser::preview(ui, spec),
        EffectKind::Gate => gate::preview(ui, spec),
        EffectKind::Stereo => stereo::preview(ui, spec),
        EffectKind::Maximizer => maximizer::preview(ui, spec),
        EffectKind::Saturator => saturator::preview(ui, spec),
        EffectKind::Chorus => concentus::preview(ui, spec),
        EffectKind::Flanger => flexus::preview(ui, spec),
        EffectKind::Phaser => phasis::preview(ui, spec),
        EffectKind::Tremolo => tremor::preview(ui, spec),
        EffectKind::Vibrato => vibrans::preview(ui, spec),
        EffectKind::RingMod => anulus::preview(ui, spec),
        EffectKind::FreqShift => translatio::preview(ui, spec),
        EffectKind::VolumeShaper => fluctus::preview(ui, spec),
        EffectKind::Clipper => tonsor::preview(ui, spec),
        EffectKind::Transient => impetus::preview(ui, spec),
        EffectKind::TransientSplit => discrimen::preview(ui, spec),
        EffectKind::Analyzer => speculum::preview(ui, spec),
        EffectKind::AutoTune => tonus::preview(ui, spec),
        EffectKind::Aula => aula::preview(ui, spec), // r39:conv
        EffectKind::AutoFilter => cribrum::preview(ui, spec), // fx:contract
        EffectKind::Pedal => fragor::preview(ui, spec), // fx:contract
        EffectKind::TimeShaper => lapsus::preview(ui, spec), // fx:contract
        EffectKind::LoFi => vetus::preview(ui, spec), // fx:contract
        EffectKind::Utility => libra::preview(ui, spec), // fx:contract
        EffectKind::Board => tabula::preview(ui, spec), // fx3:contract
        EffectKind::PitchShift => saltus::preview(ui, spec), // fx3:contract
        EffectKind::Rotary => rota::preview(ui, spec), // fx3:contract
        EffectKind::Amp => arca::preview(ui, spec),  // fx3:contract
        EffectKind::Vocoder => loquax::preview(ui, spec), // fxa:contract
        EffectKind::Glitch => fractus::preview(ui, spec), // fxa:contract
        EffectKind::Shimmer => caelum::preview(ui, spec), // fxa:contract
        EffectKind::BusCompressor => vinculum::preview(ui, spec), // fxb:contract
        EffectKind::ResonanceSuppressor => lenis::preview(ui, spec), // fxb:contract
        EffectKind::Ducker => cedo::preview(ui, spec), // fxb:contract
        EffectKind::Repair => purus::preview(ui, spec), // fxc:contract
        EffectKind::Enhancer => nitor::preview(ui, spec), // r41:contract
        EffectKind::Reference => comparatio::preview(ui, spec), // fxc:contract
        EffectKind::Delay => delay::preview(ui, spec), // r39:delay
        EffectKind::Recorder => crate::views::strip_rec::preview(ui, spec), // r47:recorder
        _ => {
            let s = crate::kit::Style::current();
            let name = frame::tr(spec.kind.name_key());
            controls::readout(ui, &s, name, false, name, ui.available_width())
        }
    }
}

/// `--editor <kind>`: the demo settings a kind's screenshot is taken with.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId, kind: EffectKind) {
    match kind {
        EffectKind::Compressor => crate::views::comp_editor::demo_setup(app, strip, effect),
        EffectKind::Limiter => limiter::demo_setup(app, strip, effect),
        EffectKind::Space => space::demo_setup(app, strip, effect),
        EffectKind::Multiband => multiband::demo_setup(app, strip, effect),
        EffectKind::DeEsser => deesser::demo_setup(app, strip, effect),
        EffectKind::Gate => gate::demo_setup(app, strip, effect),
        EffectKind::Stereo => stereo::demo_setup(app, strip, effect),
        EffectKind::Maximizer => maximizer::demo_setup(app, strip, effect),
        EffectKind::Saturator => saturator::demo_setup(app, strip, effect),
        EffectKind::Chorus => concentus::demo_setup(app, strip, effect),
        EffectKind::Flanger => flexus::demo_setup(app, strip, effect),
        EffectKind::Phaser => phasis::demo_setup(app, strip, effect),
        EffectKind::Tremolo => tremor::demo_setup(app, strip, effect),
        EffectKind::Vibrato => vibrans::demo_setup(app, strip, effect),
        EffectKind::RingMod => anulus::demo_setup(app, strip, effect),
        EffectKind::FreqShift => translatio::demo_setup(app, strip, effect),
        EffectKind::VolumeShaper => fluctus::demo_setup(app, strip, effect),
        EffectKind::Clipper => tonsor::demo_setup(app, strip, effect),
        EffectKind::Transient => impetus::demo_setup(app, strip, effect),
        EffectKind::TransientSplit => discrimen::demo_setup(app, strip, effect),
        EffectKind::Analyzer => speculum::demo_setup(app, strip, effect),
        EffectKind::AutoTune => tonus::demo_setup(app, strip, effect),
        EffectKind::Aula => aula::demo_setup(app, strip, effect), // r39:conv
        EffectKind::AutoFilter => cribrum::demo_setup(app, strip, effect), // fx:contract
        EffectKind::Pedal => fragor::demo_setup(app, strip, effect), // fx:contract
        EffectKind::TimeShaper => lapsus::demo_setup(app, strip, effect), // fx:contract
        EffectKind::LoFi => vetus::demo_setup(app, strip, effect), // fx:contract
        EffectKind::Utility => libra::demo_setup(app, strip, effect), // fx:contract
        EffectKind::Board => tabula::demo_setup(app, strip, effect), // fx3:contract
        EffectKind::PitchShift => saltus::demo_setup(app, strip, effect), // fx3:contract
        EffectKind::Rotary => rota::demo_setup(app, strip, effect), // fx3:contract
        EffectKind::Amp => arca::demo_setup(app, strip, effect),  // fx3:contract
        EffectKind::Vocoder => loquax::demo_setup(app, strip, effect), // fxa:contract
        EffectKind::Glitch => fractus::demo_setup(app, strip, effect), // fxa:contract
        EffectKind::Shimmer => caelum::demo_setup(app, strip, effect), // fxa:contract
        EffectKind::BusCompressor => vinculum::demo_setup(app, strip, effect), // fxb:contract
        EffectKind::ResonanceSuppressor => lenis::demo_setup(app, strip, effect), // fxb:contract
        EffectKind::Ducker => cedo::demo_setup(app, strip, effect), // fxb:contract
        EffectKind::Repair => purus::demo_setup(app, strip, effect), // fxc:contract
        EffectKind::Enhancer => nitor::demo_setup(app, strip, effect), // r41:contract
        EffectKind::Reference => comparatio::demo_setup(app, strip, effect), // fxc:contract
        EffectKind::Delay => delay::demo_setup(app, strip, effect), // r39:delay
        EffectKind::Recorder => crate::views::strip_rec::demo_setup(app, strip, effect), // r47:recorder
        EffectKind::Eq => crate::views::eq_editor::demo_setup(app, strip, effect),
        _ => {}
    }
}

/// For screenshots and tests with no engine: feed the open editor what a playing engine
/// would (pairs through [`FxEditors::feed`], telemetry through `FxEditors::injected`).
pub fn demo_feed(app: &mut CantusApp, kind: EffectKind) {
    modfx::set_demo_tempo(app.project().tempo_bpm); // r45:polish
    match kind {
        EffectKind::Compressor => crate::views::comp_editor::demo_feed(app),
        EffectKind::Limiter => limiter::demo_feed(app),
        EffectKind::Space => space::demo_feed(app),
        EffectKind::Multiband => multiband::demo_feed(app),
        EffectKind::DeEsser => deesser::demo_feed(app),
        EffectKind::Gate => gate::demo_feed(app),
        EffectKind::Stereo => stereo::demo_feed(app),
        EffectKind::Maximizer => maximizer::demo_feed(app),
        EffectKind::Saturator => saturator::demo_feed(app),
        EffectKind::Chorus => concentus::demo_feed(app),
        EffectKind::Flanger => flexus::demo_feed(app),
        EffectKind::Phaser => phasis::demo_feed(app),
        EffectKind::Tremolo => tremor::demo_feed(app),
        EffectKind::Vibrato => vibrans::demo_feed(app),
        EffectKind::RingMod => anulus::demo_feed(app),
        EffectKind::FreqShift => translatio::demo_feed(app),
        EffectKind::VolumeShaper => fluctus::demo_feed(app),
        EffectKind::Clipper => tonsor::demo_feed(app),
        EffectKind::Transient => impetus::demo_feed(app),
        EffectKind::TransientSplit => discrimen::demo_feed(app),
        EffectKind::Analyzer => speculum::demo_feed(app),
        EffectKind::AutoTune => tonus::demo_feed(app),
        EffectKind::Aula => aula::demo_feed(app), // r39:conv
        EffectKind::AutoFilter => cribrum::demo_feed(app), // fx:contract
        EffectKind::Pedal => fragor::demo_feed(app), // fx:contract
        EffectKind::TimeShaper => lapsus::demo_feed(app), // fx:contract
        EffectKind::LoFi => vetus::demo_feed(app), // fx:contract
        EffectKind::Utility => libra::demo_feed(app), // fx:contract
        EffectKind::Board => tabula::demo_feed(app), // fx3:contract
        EffectKind::PitchShift => saltus::demo_feed(app), // fx3:contract
        EffectKind::Rotary => rota::demo_feed(app), // fx3:contract
        EffectKind::Amp => arca::demo_feed(app),  // fx3:contract
        EffectKind::Vocoder => loquax::demo_feed(app), // fxa:contract
        EffectKind::Glitch => fractus::demo_feed(app), // fxa:contract
        EffectKind::Shimmer => caelum::demo_feed(app), // fxa:contract
        EffectKind::BusCompressor => vinculum::demo_feed(app), // fxb:contract
        EffectKind::ResonanceSuppressor => lenis::demo_feed(app), // fxb:contract
        EffectKind::Ducker => cedo::demo_feed(app), // fxb:contract
        EffectKind::Repair => purus::demo_feed(app), // fxc:contract
        EffectKind::Enhancer => nitor::demo_feed(app), // r41:contract
        EffectKind::Reference => comparatio::demo_feed(app), // fxc:contract
        EffectKind::Delay => delay::demo_feed(app), // r39:delay
        EffectKind::Recorder => crate::views::strip_rec::demo_feed(app), // r47:recorder
        EffectKind::Eq => crate::views::eq_editor::demo_feed(app),
        _ => {}
    }
}

#[cfg(test)]
mod give_height_tests {
    use super::{give_height, MIN_HEIGHT_SHARE};
    use egui::vec2;

    /// Round 44, rule B: a tall editor keeps its scale and gives up height; past 70 % of
    /// its design, or when it is too wide too, it is left to shrink as a whole.
    #[test]
    fn a_tall_editor_gives_up_height_before_it_shrinks() {
        // Loquax at 125 % on a 1080p workspace: 1025 pt tall, about 800 of room.
        let room = vec2(1500.0, 800.0);
        let g = give_height(vec2(1340.0, 1025.0), 1.0, room);
        assert_eq!(g, vec2(1340.0, 800.0));
        // Fits already: untouched.
        assert_eq!(
            give_height(vec2(1000.0, 640.0), 1.0, room),
            vec2(1000.0, 640.0)
        );
        // Never under 70 % of its design.
        let g = give_height(vec2(1000.0, 1400.0), 1.0, room);
        assert_eq!(g.y, 1400.0 * MIN_HEIGHT_SHARE);
        // Too wide as well: the whole is scaled instead, nothing given.
        assert_eq!(
            give_height(vec2(1600.0, 1025.0), 1.0, room),
            vec2(1600.0, 1025.0)
        );
        // At 200 % the room in the editor's own points is half.
        let g = give_height(vec2(700.0, 500.0), 2.0, room);
        assert_eq!(g, vec2(700.0, 400.0));
    }
}
