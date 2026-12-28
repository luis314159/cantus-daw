//! Halitus — the saxophone (round 51, ADR 0193): its parameter model. The DSP is
//! `cantus_dsp::halitus`, the unit `cantus_engine::inst::halitus`, the editor
//! `cantus_ui::views::inst::halitus`. The name is the Latin for breath (HA-li-tus): the round
//! built it as Calamus, «the reed», and the owner renamed it on 2026-12-19 (ADR 0193).
//!
//! The modal saxophone of the winds' analysis (`docs/winds/analysis.md`, `port-plan.md`): a
//! beating reed on the bore's computed modes, radiated through the bell and the open holes,
//! played by a modelled player. Alto and tenor. Few controls, on purpose: the reference was
//! judged by ear as it stands, and each control here is one the plan names — «Aire» (the
//! breath noise the owner asked for), the jaw's vibrato, the dynamic's source, the tuning.
//!
//! Keys are forever once shipped. Every control at its default touches no sample.

use super::{find, InstParamInfo};
use crate::effect::p;
use crate::model::TrackIcon;

pub const NAME_KEY: &str = "instrument.halitus";
/// No wind icon exists yet (the icon set is the design round's): a saxophone leads as a
/// voice does.
pub const ICON: TrackIcon = TrackIcon::Vocal;
/// Offered in the instrument picker: the owner approved moving the model into the engine
/// (2026-12-18, «Otra pasada breve y ya pasarlo al motor»); his ear on the Rust renders is
/// the next gate (`docs/round51/sax.md`).
pub const READY: bool = true;
/// The model version stored with every new instance (ADR 0059's rule). 1: round 51's port of
/// `modal_sax.py` v15.
pub const MODEL: f32 = 1.0;

/// Set, never automated or modulated: the model a song was made with.
pub const SET_KEYS: [&str; 1] = ["model"];

/// Defines [`PARAMS`] and, in the same order, the index constants of [`ix`].
macro_rules! params {
    ($( $id:ident = ($key:literal, $label:literal, $min:expr, $max:expr, $def:expr, $unit:literal, $log:expr, $step:expr) ),* $(,)?) => {
        /// Index of each parameter in [`PARAMS`].
        pub mod ix {
            #[allow(
                non_camel_case_types,
                clippy::upper_case_acronyms,
                clippy::enum_variant_names,
                dead_code
            )]
            #[repr(usize)]
            enum I { $($id),* }
            $( pub const $id: usize = I::$id as usize; )*
        }
        pub const PARAMS: &[InstParamInfo] = &[ $( p($key, $label, $min, $max, $def, $unit, $log, $step) ),* ];
    };
}

params! {
    MODEL = ("model", "halitus.model", 1.0, 1.0, MODEL, "", false, true),
    // 0 Alto · 1 Tenor
    INST = ("inst", "halitus.inst", 0.0, 1.0, 0.0, "", false, true),
    // «Aire»: the turbulence in the reed channel over the reference's, dB (0: none added).
    AIRE = ("aire", "halitus.aire", 0.0, 12.0, 0.0, "dB", false, false),
    // The jaw's vibrato: 0 cents is none (the reference's own branch); its rate.
    VIB_DEPTH = ("vib.depth", "halitus.vib.depth", 0.0, 40.0, 0.0, "ct", false, false),
    VIB_RATE = ("vib.rate", "halitus.vib.rate", 3.0, 7.0, 4.85, "Hz", false, false),
    // 0 Velocity · 1 Breath (CC2) · 2 Expression (CC11)
    DYN_SRC = ("dyn.src", "halitus.dyn.src", 0.0, 2.0, 0.0, "", false, true),
    BEND = ("bend", "halitus.bend", 0.0, 12.0, 2.0, "st", false, true),
    TRANSPOSE = ("transpose", "halitus.transpose", -24.0, 24.0, 0.0, "st", false, true),
    FINE = ("fine", "halitus.fine", -100.0, 100.0, 0.0, "ct", false, false),
    SEED = ("seed", "halitus.seed", 0.0, 9999.0, 0.0, "", false, true),
    // Round 25: 0 Tongued · 1 Slurred — a note that starts while the last is held is slurred
    LEGATO = ("legato", "halitus.legato", 0.0, 1.0, 1.0, "", false, true),
    GAIN = ("gain", "inst.gain", -48.0, 12.0, 0.0, "dB", false, false),
}

/// How many parameters there are: the length of the engine's value array.
pub const COUNT: usize = PARAMS.len();

/// The instruments, in `inst`'s order (locale keys `halitus.inst_kind.<name>`).
pub const INSTRUMENTS: [&str; 2] = ["alto", "tenor"];
/// The dynamic's sources, in `dyn.src`'s order (locale keys `halitus.dyn_src_kind.<name>`).
pub const DYN_SOURCES: [&str; 3] = ["vel", "breath", "expr"];
/// How overlapping notes play, in `legato`'s order (locale keys `halitus.legato_kind.<name>`).
pub const LEGATO_KINDS: [&str; 2] = ["tongued", "slurred"];

pub fn params() -> &'static [InstParamInfo] {
    PARAMS
}

/// The modulation sources it produces (tags from `modulation::SOURCES`): the macros and the
/// controllers. The order is the engine's source array's.
pub const SOURCES: &[&str] = &[
    "macro1", "macro2", "macro3", "macro4", "macro5", "macro6", "macro7", "macro8", "mw", "at",
    "pb", "expr", "sus",
];

pub fn param(key: &str) -> Option<&'static InstParamInfo> {
    find(PARAMS, key).or_else(|| super::modulation::param(key))
}

/// The index of a key in [`PARAMS`].
pub fn index(key: &str) -> Option<usize> {
    PARAMS.iter().position(|i| i.key == key)
}

pub fn is_text_key(key: &str) -> bool {
    super::modulation::is_text_key(key)
}

pub fn is_asset_key(key: &str) -> bool {
    let _ = key;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_table_follows_the_list() {
        assert_eq!(PARAMS[ix::MODEL].key, "model");
        assert_eq!(PARAMS[ix::GAIN].key, "gain");
        assert_eq!(ix::GAIN, COUNT - 1);
        assert_eq!(PARAMS[ix::INST].max as usize + 1, INSTRUMENTS.len());
        assert_eq!(PARAMS[ix::DYN_SRC].max as usize + 1, DYN_SOURCES.len());
        for (i, info) in PARAMS.iter().enumerate() {
            assert_eq!(index(info.key), Some(i));
            assert!(
                info.min <= info.default && info.default <= info.max,
                "{}",
                info.key
            );
        }
        for k in SET_KEYS {
            assert!(index(k).is_some(), "{k}");
        }
    }

    #[test]
    fn every_colour_control_is_off_at_its_default() {
        // the plan's null rule: «Aire», the vibrato, the tuning and the gain touch nothing
        for k in ["aire", "vib.depth", "fine", "transpose", "gain"] {
            assert_eq!(param(k).unwrap().default, 0.0, "{k}");
        }
    }
}
