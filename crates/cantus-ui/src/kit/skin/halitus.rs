//! Halitus's face (round 51, ADR 0193; the design in `docs/round51/halitus-face.md`): «Club»
//! — petrol blue, brass and mother-of-pearl, the saxophone's own metal as its accent. One
//! sheet; the paint of its cards, its picture and its displays in the three rooms is
//! `boards_halitus.rs`. Never a copy of a product's dress.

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

/// Halitus: petrol (200°, 26° from Lapsus's teal body), brass and pearl, nearly grey. The
/// brass is 51° on the kit's matte ground, which has no texture either: the nearest accents
/// there, Phasis's and Speculum's, are 21° and 27° away. (The design settled 47° on the plain
/// ground, taking Tympanum's stage for 26°; its brass is 40°. The first sheet, 48° on brushed
/// metal, stood 2° from Aula's. `skin::tests::no_two_units_share_material_and_accent` sees
/// both.) The face's own paint keeps the boards' 47°. The breath's cyan is no
/// voice of the sheet: it belongs to the picture, and shows only what sounds.
pub const HALITUS: Skin = Skin {
    key: "inst.halitus",
    surface: Tint {
        hue: 200.0,
        sat: 0.42,
        amount: 0.85,
    },
    accent: Some(pair(51.0, 0.62, 0.62, 0.24)),
    accent2: Some(pair(190.0, 0.20, 0.80, 0.32)),
    material: Material::Matte,
    display: Display::Glass,
    knob: KnobShape::Cap,
    switch: SwitchShape::Pill,
    lettering: Lettering {
        case: Case::AsIs,
        tracking: 0.02,
        weight: Weight::SemiBold,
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
