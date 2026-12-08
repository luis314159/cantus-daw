//! r47:recorder — round 47's recorder on the strip (ADR 0182; its face for the owner's
//! approval).
//!
//! **The field recorder**: a portable reel machine's brushed aluminium, a dark window where
//! the last minutes scroll by as a waveform, the record lamp's red as its lead (the take
//! being kept, the record key, the *now* edge) and its counter window's cyan as its second
//! voice (the kept takes, the selection, the playhead); dial knobs, lamp keys, an engraved
//! plate, condensed capitals and mono readouts (a recorder's time is read as a counter). No
//! other unit leads in red on brushed metal (`side.rs`'s tests).

use super::{
    chsl, Case, Display, KnobShape, Lettering, Material, Ornaments, Pair, Plate, Skin, SwitchShape,
    Tint, Weight,
};

/// The recorder's sheet.
pub const RECORDER: Skin = Skin {
    key: "fx.recorder",
    surface: Tint {
        hue: 214.0,
        sat: 0.05,
        amount: 0.80,
    },
    accent: Some(Pair {
        dark: chsl(2.0, 0.78, 0.60),
        light: chsl(2.0, 0.72, 0.44),
    }),
    accent2: Some(Pair {
        // A field recorder's lit counter window beside its record lamp: the takes. Red
        // beside amber, green, teal or blue is another unit's pair (the palette test).
        dark: chsl(192.0, 0.55, 0.64),
        light: chsl(196.0, 0.70, 0.30),
    }),
    material: Material::Brushed,
    display: Display::Glass,
    knob: KnobShape::Dial,
    switch: SwitchShape::Lamp,
    lettering: Lettering {
        case: Case::Upper,
        tracking: 0.10,
        weight: Weight::Medium,
        condensed: true,
        mono_values: true,
    },
    plate: Plate::Engraved,
    ornaments: Ornaments {
        screws: true,
        vents: false,
        rules: true,
        rack_ears: false,
    },
};
