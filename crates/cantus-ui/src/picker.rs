//! The device picker (round 20, ADR 0029): one place to choose an instrument or an effect
//! — to add one, or to swap the one that is there — whether it is ours (native) or a
//! hosted CLAP/VST3 plug-in.
//!
//! **Contract (round 20).** The types and the two methods below are what every builder
//! codes against. The `browser` builder owns the picker's view (the gallery of every
//! device, `views/picker*.rs`) and this file's `open_picker`; the `device-ux` builder owns
//! `apply_pick` (what adding or swapping does: keeping notes, position, mix and bypass)
//! and every entry point that opens the picker (window chrome, track header, mixer slot,
//! inspector, rack). The `hosted-inst` builder makes `PickChoice::Hosted` work for
//! instruments.

use crate::app::CantusApp;
use cantus_core::{EffectId, EffectKind, InstrumentKind, StripId, TrackId};

/// What the picker was opened for: it decides which devices are offered (instruments or
/// effects) and what choosing one does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickPurpose {
    /// A new track with the chosen instrument, inserted at `index` (the end when `None`).
    AddInstrument { index: Option<usize> },
    /// Give this track another instrument; its clips and notes stay.
    ReplaceInstrument { track: TrackId },
    /// r50:notes — a new track under this one that plays its notes (ADR 0191).
    AddLayer { source: TrackId },
    /// A new insert at the end of this strip's chain (`StripId::MASTER` for the master).
    AddEffect { strip: StripId },
    /// Swap this insert for another kind, in the same place.
    ReplaceEffect { strip: StripId, effect: EffectId },
}

impl PickPurpose {
    /// Whether this purpose chooses among instruments (else among effects).
    pub fn wants_instrument(&self) -> bool {
        matches!(
            self,
            PickPurpose::AddInstrument { .. }
                | PickPurpose::ReplaceInstrument { .. }
                | PickPurpose::AddLayer { .. }
        )
    }
}

/// What was chosen.
#[derive(Clone, Debug, PartialEq)]
pub enum PickChoice {
    /// The basic synth every track starts with.
    Firmus,
    /// The classic synthesized kit.
    Pulsus,
    /// A native instrument (ADR 0023).
    Instrument(InstrumentKind),
    /// A native effect.
    Effect(EffectKind),
    /// A hosted CLAP/VST3 plug-in, instrument or effect (ADR 0019, 0028).
    Hosted(Box<cantus_host::PluginInfo>),
    /// An instrument an installed sound pack offers, played by Exemplar (round 26).
    Sound(Box<crate::views::samples_content::sounds::SoundChoice>),
    /// A track template of the user's (round 31, ADR 0072), by its file: a new track with
    /// its instrument, strip, inserts, sends and routing.
    TrackTemplate(std::path::PathBuf),
}

/// What a device dragged out of the browsing panel carries (round 20): drop targets — a
/// track header, the arrangement's empty lanes, a mixer slot — read it with
/// `response.dnd_release_payload::<DevicePayload>()` and act with `apply_pick`, choosing
/// the purpose their place means (an empty slot: `AddEffect`; a filled one:
/// `ReplaceEffect`; a track: `ReplaceInstrument`; empty lanes: `AddInstrument`).
#[derive(Clone, Debug, PartialEq)]
pub struct DevicePayload(pub PickChoice);

impl DevicePayload {
    /// Whether it is an instrument (else an effect).
    pub fn is_instrument(&self) -> bool {
        match &self.0 {
            PickChoice::Firmus
            | PickChoice::Pulsus
            | PickChoice::Instrument(_)
            | PickChoice::Sound(_)
            | PickChoice::TrackTemplate(_) => true,
            PickChoice::Effect(_) => false,
            PickChoice::Hosted(info) => info.kind == cantus_host::PluginKind::Instrument,
        }
    }
}

impl CantusApp {
    /// Open the picker for `purpose` (it is drawn by `views::picker`, owned by the browser
    /// builder): instruments or effects as the purpose wants, the search empty, the device
    /// being replaced — or the last one chosen — selected.
    pub fn open_picker(&mut self, purpose: PickPurpose) {
        crate::views::picker::open(self, purpose);
    }

    /// Do what `purpose` asked with `choice`, as one undo step, and close the picker
    /// (round 20, device-ux; the work is in [`crate::swap`]):
    ///
    /// - **AddInstrument**: a track named after the instrument, at `index`, selected, its
    ///   window open.
    /// - **ReplaceInstrument**: the same track — clips, notes, strip, inserts, colour, and
    ///   its name unless it was a default one — with the new instrument; between native
    ///   instruments the matching settings come along (`CantusApp::swap_keep`).
    /// - **AddEffect**: at the end of the chain, its editor open.
    /// - **ReplaceEffect**: in the same place, with its mix, bypass, key and note source
    ///   where the new kind takes them (`Command::ReplaceEffect`).
    ///
    /// A choice that does not fit the purpose (an effect for a track, a hosted instrument
    /// before ADR 0028 lands: [`crate::swap::available`]) changes nothing and says why.
    pub fn apply_pick(&mut self, purpose: PickPurpose, choice: PickChoice) {
        self.picker = None;
        if !crate::swap::available(&purpose, &choice) {
            if matches!(&choice, PickChoice::Hosted(i) if i.kind == cantus_host::PluginKind::Instrument)
            {
                self.set_status(crate::i18n::t("swap.status.hosted_instrument"));
            }
            return;
        }
        // A track template (round 31, ADR 0072): a new track of its own, one undo step.
        if let PickChoice::TrackTemplate(path) = &choice {
            if let PickPurpose::AddInstrument { index } = purpose {
                // After the selected track when the place is not said (the picker, the
                // devices panel), as the palette puts it.
                let index = index.unwrap_or_else(|| crate::views::palette::track_index(self));
                self.insert_track_template(path, index);
            }
            return;
        }
        // A pack's instrument (round 26): an Exemplar holding its samples.
        if let PickChoice::Sound(sound) = &choice {
            self.apply_sound(purpose, sound);
            return;
        }
        // A hosted instrument (ADR 0028): through the host, which loads it first.
        if let PickChoice::Hosted(info) = &choice {
            if info.kind == cantus_host::PluginKind::Instrument {
                match purpose {
                    PickPurpose::ReplaceInstrument { track } => {
                        // Loaded: open in its view (ADR 0073).
                        if self.set_hosted_instrument(track, info) {
                            self.open_inst_editor(track);
                        }
                    }
                    // r50:notes — the track is made with its plug-in on it: one step.
                    PickPurpose::AddLayer { source } => {
                        let mut track = self.bus.new_track("");
                        match self.plugins.make_instrument(track.id, info) {
                            Ok(spec) => {
                                track.instrument = spec;
                                let key = self.plugins.inst_load_key(track.id);
                                if let Some(t) = self.insert_layer(source, track, key) {
                                    self.open_inst_editor(t);
                                }
                            }
                            Err(e) => self.set_error(crate::i18n::tf(
                                "host.load_failed",
                                &[("name", &info.name), ("error", &e)],
                            )),
                        }
                    }
                    PickPurpose::AddInstrument { .. } => {
                        self.add_track();
                        if let Some(t) = self.project().tracks.last().map(|t| t.id) {
                            if self.set_hosted_instrument(t, info) {
                                self.selected_track = Some(t);
                                self.open_inst_editor(t);
                            }
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        match purpose {
            PickPurpose::AddInstrument { index } => {
                self.add_instrument_track(index, &choice);
            }
            PickPurpose::ReplaceInstrument { track } => {
                self.replace_instrument(track, &choice);
            }
            PickPurpose::AddLayer { source } => {
                self.add_instrument_layer(source, &choice);
            }
            PickPurpose::AddEffect { strip } => {
                self.add_picked_effect(strip, &choice);
            }
            PickPurpose::ReplaceEffect { strip, effect } => {
                self.replace_effect_with(strip, effect, &choice);
            }
        }
    }
}
