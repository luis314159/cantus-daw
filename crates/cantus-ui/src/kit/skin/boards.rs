//! The colours of round 51's faces of their own (ADR 0190's way, the boards in
//! `docs/round51/faces/`): Tremor's amplifier, Tonsor's blade, Impetus's two knobs,
//! Vibrans's ribbon and Fluctus's editor. Each face is a physical object with its own paint
//! in three rooms — the dark one (Slate), the darker one (Night) and the light one (Paper) —
//! and its displays stay dark in every room, as the app's do. The painters
//! (`views/fx/*_board.rs`) light these and name no colour of their own; the contrast of
//! every ink on what it is read on is held by the tests below (text 4.5:1, marks 3:1).
//!
//! A dark theme between Slate Lapis and its Night takes the two dark rooms mixed by how dark
//! its device ground is ([`night`]); a light theme takes Paper.

use super::super::color::{mix, Hsl};
use super::super::tokens::Tokens;
use egui::Color32;

const fn hsl(h: f32, s: f32, l: f32) -> Hsl {
    Hsl { h, s, l }
}

/// How far a dark theme is from Slate Lapis (0) to its Night (1), by its device ground's
/// lightness (Slate Lapis's `#151b26`, Night's `#030d25`).
pub fn night(t: &Tokens) -> f32 {
    if !t.dark {
        return 0.0;
    }
    let l = Hsl::of(t.device_ground).l;
    ((0.116 - l) / (0.116 - 0.078)).clamp(0.0, 1.0)
}

/// A face's palette: its colours (`Hsl`, one room) and its numbers (alphas), and the
/// resolved inks for a theme.
macro_rules! board_pal {
    ($(#[$m:meta])* $name:ident, $ink:ident { $($c:ident),* $(,)? } { $($n:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Copy, Clone, Debug, PartialEq)]
        pub struct $name {
            $(pub $c: Hsl,)*
            $(pub $n: f32,)*
        }

        /// The palette resolved for a theme.
        #[derive(Copy, Clone, Debug, PartialEq)]
        pub struct $ink {
            /// A light room (Paper).
            pub light: bool,
            $(pub $c: Color32,)*
            $(pub $n: f32,)*
        }

        impl $name {
            /// `a` mixed toward `b` by `f`.
            pub fn between(a: &Self, b: &Self, f: f32, light: bool) -> $ink {
                $ink {
                    light,
                    $($c: mix(a.$c.rgb(), b.$c.rgb(), f),)*
                    $($n: a.$n + (b.$n - a.$n) * f,)*
                }
            }

            /// The palette of `rooms` (Slate, Night, Paper) for theme `t`.
            pub fn pick(rooms: &[Self; 3], t: &Tokens) -> $ink {
                if t.dark {
                    Self::between(&rooms[0], &rooms[1], night(t), false)
                } else {
                    Self::between(&rooms[2], &rooms[2], 0.0, true)
                }
            }
        }
    };
}

#[path = "boards_tremor.rs"]
mod tremor;
pub use tremor::*;
#[path = "boards_tonsor.rs"]
mod tonsor;
pub use tonsor::*;
#[path = "boards_impetus.rs"]
mod impetus;
pub use impetus::*;
#[path = "boards_vibrans.rs"]
mod vibrans;
pub use vibrans::*;
#[path = "boards_fluctus.rs"]
mod fluctus;
pub use fluctus::*;

// Round 51's second batch (docs/round51/faces2.md).
#[path = "boards_aula.rs"]
mod aula;
pub use aula::*;
#[path = "boards_anulus.rs"]
mod anulus;
pub use anulus::*;
#[path = "boards_translatio.rs"]
mod translatio;
pub use translatio::*;
#[path = "boards_phasis.rs"]
mod phasis;
pub use phasis::*;
#[path = "boards_delay.rs"]
mod delay;
pub use delay::*;
#[path = "boards_speculum.rs"]
mod speculum;
pub use speculum::*;
#[path = "boards_discrimen.rs"]
mod discrimen;
pub use discrimen::*;
#[path = "boards_nitor.rs"]
mod nitor;
pub use nitor::*;

// The third batch (docs/round51/faces3.md).
#[path = "boards_flexus.rs"]
mod flexus;
pub use flexus::*;
#[path = "boards_saltus.rs"]
mod saltus;
pub use saltus::*;
#[path = "boards_exemplar.rs"]
mod exemplar;
pub use exemplar::*;
#[path = "boards_porta.rs"]
mod porta;
pub use porta::*;
#[path = "boards_tonus.rs"]
mod tonus;
pub use tonus::*;
#[path = "boards_culmen.rs"]
mod culmen;
pub use culmen::*;

// The fourth batch (docs/round51/faces4.md).
#[path = "boards_comprimo.rs"]
mod comprimo;
pub use comprimo::*;
#[path = "boards_multiplex.rs"]
mod multiplex;
pub use multiplex::*;
#[path = "boards_comparatio.rs"]
mod comparatio;
pub use comparatio::*;
#[path = "boards_fides.rs"]
mod fides;
pub use fides::*;
#[path = "boards_fractus.rs"]
mod fractus;
pub use fractus::*;
#[path = "boards_lamina.rs"]
mod lamina;
pub use lamina::*;
#[path = "boards_pulsus.rs"]
mod pulsus;
pub use pulsus::*;
#[path = "boards_rota.rs"]
mod rota;
pub use rota::*;

// The fifth batch (docs/round51/faces5.md).
#[path = "boards_sibilus.rs"]
mod sibilus;
pub use sibilus::*;
#[path = "boards_terminus.rs"]
mod terminus;
pub use terminus::*;
#[path = "boards_spatium.rs"]
mod spatium;
pub use spatium::*;
#[path = "boards_latitudo.rs"]
mod latitudo;
pub use latitudo::*;
#[path = "boards_calor.rs"]
mod calor;
pub use calor::*;
#[path = "boards_gravis.rs"]
mod gravis;
pub use gravis::*;
#[path = "boards_modulus.rs"]
mod modulus;
pub use modulus::*;
#[path = "boards_unda.rs"]
mod unda;
pub use unda::*;
// The seventh batch (docs/round51/faces7.md).
#[path = "boards_caelum.rs"]
mod caelum;
pub use caelum::*;
#[path = "boards_cedo.rs"]
mod cedo;
pub use cedo::*;
#[path = "boards_organum.rs"]
mod organum;
pub use organum::*;
#[path = "boards_vetus.rs"]
mod vetus;
pub use vetus::*;
#[path = "boards_vinculum.rs"]
mod vinculum;
pub use vinculum::*;
#[path = "boards_arca.rs"]
mod arca;
pub use arca::*;
#[path = "boards_chorda.rs"]
mod chorda;
pub use chorda::*;
#[path = "boards_arcus.rs"]
mod arcus;
pub use arcus::*;

// The sixth batch (docs/round51/faces6.md).
#[path = "boards_cribrum.rs"]
mod cribrum;
pub use cribrum::*;
#[path = "boards_fervor.rs"]
mod fervor;
pub use fervor::*;
#[path = "boards_lapsus.rs"]
mod lapsus;
pub use lapsus::*;
#[path = "boards_lenis.rs"]
mod lenis;
pub use lenis::*;
#[path = "boards_loquax.rs"]
mod loquax;
pub use loquax::*;
#[path = "boards_purus.rs"]
mod purus;
pub use purus::*;
#[path = "boards_aequalis.rs"]
mod aequalis;
pub use aequalis::*;
#[path = "boards_libra.rs"]
mod libra;
pub use libra::*;

// The saxophone's (docs/round51/halitus-face.md).
#[path = "boards_halitus.rs"]
mod halitus;
pub use halitus::*;

#[cfg(test)]
#[path = "boards_tests.rs"]
mod tests;
