//! Tympanum's *Proscenium* face (round 49, ADR 0190; the approved boards
//! `docs/round49/design/tympanum-A-*`): a stage's black and brass — a quiet blue-black (or
//! warm paper) deck, one brass for every arc, rule and heading, and the footlight knob: a
//! black dome with a brass rim, its value a brass arc round it. The classic face keeps
//! [`super::TYMPANUM`].

use super::NO_ORNAMENTS;
use crate::kit::color::{mix, with_alpha, Hsl};
use crate::kit::knob::{angle, paint_live, paint_track, value_hue, Geometry, KnobLook};
use crate::kit::skin::{
    Case, Display, KnobShape, Lettering, Material, Pair, Plate, Skin, SwitchShape, Tint, Weight,
};
use crate::kit::{Brush, Fill, State, Style};
use egui::{Color32, Pos2, Vec2};

/// The knob's black cap, lit from above, and its pointer: a stage fitting, black in every
/// theme.
const CAP_TOP: Color32 = Color32::from_rgb(0x2b, 0x30, 0x39);
const CAP_FOOT: Color32 = Color32::from_rgb(0x0c, 0x0e, 0x12);
const POINTER: Color32 = Color32::from_rgb(0xf4, 0xf1, 0xea);
/// The brass rim's lit and shaded sides.
const RIM_LIT: Color32 = Color32::from_rgb(0xf0, 0xd5, 0x93);
const RIM_DARK: Color32 = Color32::from_rgb(0x8a, 0x6a, 0x2c);

/// The footlight knob.
fn footlight_knob(b: &mut Brush, c: Pos2, s: &Style, st: State, look: &KnobLook<'_>) {
    let g = Geometry::of(look.size, s);
    let f = |col: Color32| col.gamma_multiply(st.alpha());
    let hue = value_hue(s, st);
    paint_track(b, c, s, st, look, (g.track_r, g.track_w), g.r, hue);
    let br = g.body_r;
    // The brass rim, lit from above, and the black dome inside it.
    b.circle(c, br, Fill::V(f(RIM_LIT), f(RIM_DARK)));
    let cap = br - s.s(1.6);
    let lift = if st.hovered && !st.disabled {
        0.10
    } else {
        0.0
    };
    b.circle(
        c,
        cap,
        Fill::V(f(mix(CAP_TOP, POINTER, lift)), f(CAP_FOOT)),
    );
    b.circle_stroke(c, cap * 0.72, s.s(0.8), f(with_alpha(POINTER, 0.07)));
    let dir = Vec2::angled(angle(look.value.clamp(0.0, 1.0)));
    b.segment(
        c + dir * (cap * 0.30),
        c + dir * (cap * 0.88),
        g.pointer_w,
        f(POINTER),
        true,
    );
    paint_live(b, c, s, st, look, g.track_r, g.track_w);
}

/// The stage's shadows (the curtain's edges, the moulding's reveal), its footlights' glow
/// and their lamps: theatre's own, in every theme.
pub const STAGE_SHADE: Color32 = Color32::from_rgb(0x05, 0x07, 0x0a);
pub const STAGE_GLOW: Color32 = Color32::from_rgb(0xff, 0xd9, 0x9a);
pub const STAGE_LAMP: Color32 = Color32::from_rgb(0xff, 0xf1, 0xcf);

/// The pieces seen from above along the lip: chrome hoops and lugs, maple shells, coated
/// heads, the bass drum's black head and its ring, bronze and its grooves.
pub const CHROME_HI: Color32 = Color32::from_rgb(0xd8, 0xdc, 0xe2);
pub const CHROME_LO: Color32 = Color32::from_rgb(0x6b, 0x72, 0x7e);
pub const LUG: Color32 = Color32::from_rgb(0x3f, 0x45, 0x4f);
pub const MAPLE_HI: Color32 = Color32::from_rgb(0xd9, 0xa4, 0x62);
pub const MAPLE_LO: Color32 = Color32::from_rgb(0x8c, 0x58, 0x28);
pub const HEAD_HI: Color32 = Color32::from_rgb(0xf1, 0xec, 0xde);
pub const HEAD_LO: Color32 = Color32::from_rgb(0xc9, 0xc1, 0xac);
pub const HEAD_MARK: Color32 = Color32::from_rgb(0xb4, 0xab, 0x94);
pub const KICK_HEAD_HI: Color32 = Color32::from_rgb(0x3a, 0x3b, 0x40);
pub const KICK_HEAD_LO: Color32 = Color32::from_rgb(0x15, 0x16, 0x19);
pub const KICK_RING: Color32 = Color32::from_rgb(0xc9, 0x9f, 0x55);
pub const BRONZE_HI: Color32 = Color32::from_rgb(0xe8, 0xc4, 0x78);
pub const BRONZE_MID: Color32 = Color32::from_rgb(0xc4, 0x97, 0x4a);
pub const BRONZE_LO: Color32 = Color32::from_rgb(0x8f, 0x69, 0x2a);
pub const GROOVE: Color32 = Color32::from_rgb(0x7d, 0x5b, 0x22);
/// Where the last hit landed, on a cream head.
pub const SPOT: Color32 = Color32::from_rgb(0xc0, 0x46, 0x1f);
/// A port or a cymbal's centre hole.
pub const HOLE: Color32 = Color32::from_rgb(0x07, 0x08, 0x0a);

/// The brass, on a dark deck and on paper.
const BRASS: Pair = Pair {
    dark: Hsl {
        h: 40.0,
        s: 0.68,
        l: 0.65,
    },
    light: Hsl {
        h: 41.0,
        s: 1.0,
        l: 0.23,
    },
};

pub const TYMPANUM_STAGE: Skin = Skin {
    key: "inst.tympanum.stage",
    surface: Tint {
        hue: 220.0,
        sat: 0.04,
        amount: 0.20,
    },
    accent: Some(BRASS),
    accent2: Some(Pair {
        dark: Hsl {
            h: 26.0,
            s: 0.68,
            l: 0.64,
        },
        light: Hsl {
            h: 26.0,
            s: 0.80,
            l: 0.30,
        },
    }),
    material: Material::Plain,
    display: Display::Plain,
    knob: KnobShape::Custom(footlight_knob),
    switch: SwitchShape::Plain,
    // Its name as it is written, as the classic face's header sets it.
    lettering: Lettering {
        case: Case::AsIs,
        tracking: 0.01,
        weight: Weight::SemiBold,
        condensed: false,
        mono_values: false,
    },
    plate: Plate::Plain,
    ornaments: NO_ORNAMENTS,
};
