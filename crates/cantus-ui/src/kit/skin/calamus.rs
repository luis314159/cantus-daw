//! Calamus's face (round 51, ADR 0193): a saxophone's lacquered brass — brushed metal in
//! a warm gold, the keys' mother-of-pearl as the second voice, the read-out behind glass.
//! A placeholder sheet in the house's family (`instruments.rs` lists it) until the design
//! round's own face for the saxophone (`r51/design`) replaces it; never a copy of a
//! product's dress.

use super::{
    Case, Display, KnobShape, Lettering, Material, Pair, Plate, Skin, SwitchShape, Tint, Weight,
};
use crate::kit::color::Hsl;

const fn pair(h: f32, s: f32, dark_l: f32, light_l: f32) -> Pair {
    Pair {
        dark: Hsl { h, s, l: dark_l },
        light: Hsl { h, s, l: light_l },
    }
}

/// Calamus: brushed brass and pearl. The gold (48°) on brushed metal, where Calor's copper
/// (24°) is the only warm neighbour; Chorda's and Lamina's golds are lacquer (the house
/// rule: no two faces share a material and an accent within 20°).
pub const CALAMUS: Skin = Skin {
    key: "inst.calamus",
    surface: Tint {
        hue: 42.0,
        sat: 0.14,
        amount: 0.8,
    },
    accent: Some(pair(48.0, 0.72, 0.66, 0.29)),
    accent2: Some(pair(200.0, 0.40, 0.72, 0.30)),
    material: Material::Brushed,
    display: Display::Glass,
    knob: KnobShape::Cap,
    switch: SwitchShape::Pill,
    lettering: Lettering {
        case: Case::AsIs,
        tracking: 0.05,
        weight: Weight::Medium,
        condensed: false,
        mono_values: false,
    },
    plate: Plate::Engraved,
    ornaments: super::Ornaments {
        screws: false,
        vents: false,
        rules: true,
        rack_ears: false,
    },
};
