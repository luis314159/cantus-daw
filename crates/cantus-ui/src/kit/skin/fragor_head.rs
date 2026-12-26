//! The colours of Fragor's head and rug (round 49, ADR 0190: *Cabezal*): an amplifier head
//! over a rug, physical objects that keep their paint in every theme, as the pedals do
//! (`skin::pedals`). The painters (`views/fx/fragor_*.rs`) light these and name no colour of
//! their own. The head stays oxblood in every room; the room only changes the rug. The
//! panel is brass, or nickel by the person's choice; the Cream and Steel colourways keep the
//! composition and change the covering, the metal and the light in the window.

use super::super::color::Hsl;

const fn hsl(h: f32, s: f32, l: f32) -> Hsl {
    Hsl { h, s, l }
}

/// The metal of the control panel (and of the ends' faces): its two ends and the inks
/// screen-printed on it, in three steps (round 51, batch 8: the polished *Cabezal*) — the
/// names, the values, and the units and scales.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Panel {
    pub top: Hsl,
    pub bottom: Hsl,
    /// The names (GATE, OVERSAMPLING), the wordmark, the knobs' dots and notches.
    pub ink: Hsl,
    /// The values' figures: 5.8:1 on the metal's lower end.
    pub value: Hsl,
    /// The units and the scales: 4.56:1 on the metal's lower end.
    pub dim: Hsl,
    /// The brushing's shade.
    pub grain: Hsl,
}

/// Brass: its lower end a step lighter in round 51 (the polished board's #b89b58, was
/// hsl 41.0 0.398 0.518), so the units' ink reads at 4.56:1 on it.
pub const BRASS: Panel = Panel {
    top: hsl(42.4, 0.541, 0.667),
    bottom: hsl(41.9, 0.403, 0.533),
    ink: hsl(36.5, 0.657, 0.069),
    value: hsl(32.3, 0.394, 0.129),
    dim: hsl(36.6, 0.441, 0.182),
    grain: hsl(40.0, 0.474, 0.280),
};

/// Nickel: the same three inks in its own blue-grey, at the brass's contrasts.
pub const NICKEL: Panel = Panel {
    top: hsl(212.7, 0.124, 0.825),
    bottom: hsl(213.8, 0.095, 0.671),
    ink: hsl(213.3, 0.209, 0.084),
    value: hsl(213.3, 0.200, 0.185),
    dim: hsl(213.3, 0.200, 0.243),
    grain: hsl(216.0, 0.150, 0.350),
};

/// The glass window: its frame, the ground's three stops, the lit trace and its highlight,
/// the words, the graticule, the outline of an even harmonic and the note going in.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glass {
    pub frame: Hsl,
    pub top: Hsl,
    pub mid: Hsl,
    pub bottom: Hsl,
    pub trace: Hsl,
    pub light: Hsl,
    pub label: Hsl,
    pub grid: Hsl,
    pub hatch: Hsl,
    pub input: Hsl,
}

const AMBER_GLASS: Glass = Glass {
    frame: hsl(20.0, 0.333, 0.018),
    top: hsl(28.0, 0.455, 0.065),
    mid: hsl(22.5, 0.286, 0.055),
    bottom: hsl(20.0, 0.300, 0.039),
    trace: hsl(36.6, 0.903, 0.594),
    light: hsl(38.5, 1.0, 0.771),
    label: hsl(36.2, 0.403, 0.645),
    grid: hsl(34.7, 0.345, 0.216),
    hatch: hsl(37.0, 0.671, 0.725),
    input: hsl(36.2, 0.268, 0.539),
};

const RED_GLASS: Glass = Glass {
    frame: hsl(205.7, 0.226, 0.030),
    top: hsl(206.7, 0.231, 0.076),
    mid: hsl(205.7, 0.226, 0.061),
    bottom: hsl(205.7, 0.226, 0.045),
    trace: hsl(7.4, 1.0, 0.667),
    light: hsl(9.3, 1.0, 0.824),
    label: hsl(205.3, 0.157, 0.763),
    grid: hsl(201.0, 0.185, 0.212),
    hatch: hsl(210.0, 0.190, 0.918),
    input: hsl(210.0, 0.100, 0.586),
};

/// The head's covering, piping, window and the metal it wears.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Head {
    pub tolex: [Hsl; 2],
    pub grain: Hsl,
    pub pipe: Hsl,
    pub panel: Panel,
    /// Whether the panel may be nickel (a steel head's is steel already).
    pub choose_panel: bool,
    pub glass: Glass,
}

/// Oxblood, brass and amber: Fragor's own (the *Valve* colourway).
pub const VALVE: Head = Head {
    tolex: [hsl(352.7, 0.398, 0.163), hsl(351.4, 0.412, 0.100)],
    grain: hsl(358.1, 0.302, 0.416),
    pipe: hsl(41.9, 0.361, 0.767),
    panel: BRASS,
    choose_panel: true,
    glass: AMBER_GLASS,
};

/// Cream covering with a brown piping, brass and amber.
pub const CREAM: Head = Head {
    tolex: [hsl(42.2, 0.415, 0.745), hsl(42.1, 0.308, 0.637)],
    grain: hsl(39.3, 0.266, 0.427),
    pipe: hsl(24.4, 0.429, 0.247),
    panel: BRASS,
    choose_panel: true,
    glass: AMBER_GLASS,
};

/// Charcoal steel, a nickel panel and a signal red.
pub const STEEL: Head = Head {
    tolex: [hsl(212.3, 0.086, 0.296), hsl(216.0, 0.104, 0.188)],
    grain: hsl(211.4, 0.100, 0.586),
    pipe: hsl(210.0, 0.137, 0.800),
    panel: NICKEL,
    choose_panel: false,
    glass: RED_GLASS,
};

/// The head of a colourway (`valve`, `cream`, `steel`; anything else: Fragor's own).
pub fn head(colourway: &str) -> &'static Head {
    match colourway {
        "cream" => &CREAM,
        "steel" => &STEEL,
        _ => &VALVE,
    }
}

/// The rug under the pedals, one per room: its ground and field, the border's two colours,
/// the fringe, the cloth tape under each pedal and the words written straight on it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rug {
    pub ground: Hsl,
    pub field: Hsl,
    pub motif: Hsl,
    pub motif2: Hsl,
    pub fringe: Hsl,
    pub tape: Hsl,
    pub tape_ink: Hsl,
    pub ink: Hsl,
}

const RUG_DARK: Rug = Rug {
    ground: hsl(220.0, 0.280, 0.147),
    field: hsl(219.2, 0.277, 0.184),
    motif: hsl(20.7, 0.437, 0.480),
    motif2: hsl(38.2, 0.478, 0.594),
    fringe: hsl(38.2, 0.088, 0.510),
    tape: hsl(42.9, 0.269, 0.796),
    tape_ink: hsl(30.0, 0.167, 0.094),
    ink: hsl(28.7, 0.141, 0.720),
};

const RUG_LIGHT: Rug = Rug {
    ground: hsl(38.2, 0.239, 0.639),
    field: hsl(38.6, 0.263, 0.686),
    motif: hsl(11.9, 0.522, 0.361),
    motif2: hsl(209.4, 0.333, 0.312),
    fringe: hsl(37.7, 0.139, 0.492),
    tape: hsl(44.0, 0.652, 0.955),
    tape_ink: hsl(30.0, 0.167, 0.094),
    ink: hsl(22.9, 0.208, 0.150),
};

pub const fn rug(dark: bool) -> &'static Rug {
    if dark {
        &RUG_DARK
    } else {
        &RUG_LIGHT
    }
}

// The hardware, the same on every head: chromed corners and jacks, the leather handle, the
// tube sockets and envelopes, the bakelite knobs, the slide, the toggle and the pilot.
pub const CHROME_TOP: Hsl = hsl(214.3, 0.101, 0.865);
pub const CHROME_BOTTOM: Hsl = hsl(215.0, 0.053, 0.443);
pub const CHROME_EDGE: Hsl = hsl(216.0, 0.079, 0.247);
pub const WHITE: Hsl = hsl(0.0, 0.0, 1.0);
pub const BLACK: Hsl = hsl(0.0, 0.0, 0.0);
pub const STRAP_TOP: Hsl = hsl(18.5, 0.213, 0.239);
pub const STRAP_BOTTOM: Hsl = hsl(20.0, 0.290, 0.061);
pub const STITCH: Hsl = hsl(30.6, 0.207, 0.555);
pub const SOCKET_TOP: Hsl = hsl(21.2, 0.168, 0.198);
pub const SOCKET_BOTTOM: Hsl = hsl(22.5, 0.250, 0.063);
pub const SOCKET_EDGE: Hsl = hsl(30.9, 0.238, 0.288);
pub const GETTER_TOP: Hsl = hsl(202.5, 0.174, 0.910);
pub const GETTER_BOTTOM: Hsl = hsl(208.0, 0.061, 0.520);
pub const MICA: Hsl = hsl(42.9, 0.350, 0.765);
pub const ANODE_EAR: Hsl = hsl(32.7, 0.047, 0.539);
pub const ENVELOPE: Hsl = hsl(195.7, 0.315, 0.857);
pub const BAR_TOP: Hsl = hsl(37.9, 1.0, 0.696);
pub const BAR_BOTTOM: Hsl = hsl(31.0, 0.792, 0.302);
pub const BAR_CORE: Hsl = hsl(42.4, 1.0, 0.900);
pub const KNOB_TOP: Hsl = hsl(348.0, 0.045, 0.218);
pub const KNOB_BOTTOM: Hsl = hsl(330.0, 0.083, 0.047);
pub const KNOB_SHINE: Hsl = hsl(345.0, 0.039, 0.400);
pub const KNOB_LINE: Hsl = hsl(41.7, 0.742, 0.939);
/// The round bakelite collar under the panel's pointer knobs (round 51, batch 8): its lit
/// top (its foot is [`KNOB_BOTTOM`]), its inner ring, and the pivot's hub and rim.
pub const COLLAR_TOP: Hsl = hsl(340.0, 0.042, 0.278);
pub const COLLAR_RING: Hsl = hsl(342.9, 0.033, 0.414);
pub const HUB: Hsl = hsl(348.0, 0.063, 0.155);
pub const HUB_EDGE: Hsl = hsl(342.9, 0.040, 0.347);
pub const SLOT_DARK: Hsl = hsl(30.0, 0.444, 0.071);
pub const SLIDE_TOP: Hsl = hsl(342.9, 0.050, 0.276);
pub const SLIDE_BOTTOM: Hsl = hsl(340.0, 0.111, 0.053);
pub const SLIDE_RIDGE: Hsl = hsl(36.0, 0.248, 0.802);
pub const LED_DARK: Hsl = hsl(34.7, 0.345, 0.216);
pub const LED_LIT: Hsl = hsl(35.9, 1.0, 0.639);
pub const LEVER: Hsl = hsl(213.3, 0.164, 0.892);
pub const LEVER_TIP: Hsl = hsl(212.7, 0.050, 0.567);
pub const PILOT: Hsl = hsl(36.9, 1.0, 0.618);
pub const PILOT_LIT: Hsl = hsl(38.5, 1.0, 0.771);
pub const PILOT_MID: Hsl = hsl(32.7, 0.880, 0.510);
pub const PILOT_DEEP: Hsl = hsl(29.1, 1.0, 0.271);
pub const JACK_TOP: Hsl = hsl(220.0, 0.070, 0.253);
pub const JACK_BOTTOM: Hsl = hsl(225.0, 0.080, 0.098);
pub const JACK_EDGE: Hsl = hsl(216.9, 0.056, 0.453);
pub const JACK_HOLE: Hsl = hsl(240.0, 0.111, 0.035);
pub const JACK_RING: Hsl = hsl(212.7, 0.113, 0.810);
pub const JACK_WORD: Hsl = hsl(40.0, 0.243, 0.927);
/// The woven cloth of the head's wings (with the ends on): its ground, warp and weft.
pub const CLOTH: Hsl = hsl(350.0, 0.170, 0.080);
pub const CLOTH_WARP: Hsl = hsl(33.5, 0.246, 0.343);
pub const CLOTH_WEFT: Hsl = hsl(36.6, 0.268, 0.533);
/// The ends' needle meter: its case, cream face, ink and red zone.
pub const METER_CASE: Hsl = hsl(18.5, 0.213, 0.190);
pub const METER_FACE_TOP: Hsl = hsl(43.1, 0.696, 0.910);
pub const METER_FACE: Hsl = hsl(43.1, 0.619, 0.876);
pub const METER_INK: Hsl = hsl(30.0, 0.448, 0.114);
pub const METER_HOT: Hsl = hsl(9.4, 0.714, 0.384);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::contrast;

    /// Words on the metal, on the glass, on the tape and on the rug read at 4.5:1, in every
    /// colourway, on brass and on nickel, in both rooms.
    #[test]
    fn every_word_reads() {
        for panel in [BRASS, NICKEL] {
            for ground in [panel.top, panel.bottom] {
                for (word, ink, floor) in [
                    ("ink", panel.ink, 6.5),
                    ("value", panel.value, 5.6),
                    ("unit / scale", panel.dim, 4.5),
                ] {
                    let c = contrast(ink.rgb(), ground.rgb());
                    assert!(c >= floor, "panel {word} {c:.2}");
                }
            }
            // The three steps stay steps: names darker than values, values than units.
            let l = |h: Hsl| h.l;
            assert!(l(panel.ink) < l(panel.value) && l(panel.value) < l(panel.dim));
        }
        for head in [VALVE, CREAM, STEEL] {
            let g = head.glass;
            for ground in [g.top, g.mid, g.bottom] {
                for (word, ink) in [("label", g.label), ("light", g.light), ("trace", g.trace)] {
                    let c = contrast(ink.rgb(), ground.rgb());
                    assert!(c >= 4.5, "{word} on the glass {c:.2}");
                }
            }
        }
        for dark in [true, false] {
            let r = rug(dark);
            let c = contrast(r.tape_ink.rgb(), r.tape.rgb());
            assert!(c >= 4.5, "tape {c:.2}");
            for ground in [r.ground, r.field] {
                let c = contrast(r.ink.rgb(), ground.rgb());
                assert!(c >= 4.5, "rug ink {c:.2} (dark: {dark})");
            }
        }
        for ground in [JACK_TOP, JACK_BOTTOM] {
            assert!(contrast(JACK_WORD.rgb(), ground.rgb()) >= 4.5);
        }
        for ground in [METER_FACE, METER_FACE_TOP] {
            assert!(contrast(METER_INK.rgb(), ground.rgb()) >= 4.5);
        }
    }

    #[test]
    fn each_colourway_has_its_head() {
        assert_eq!(head("valve"), &VALVE);
        assert_eq!(head("cream"), &CREAM);
        assert_eq!(head("steel"), &STEEL);
        assert_eq!(head("a later one"), &VALVE);
        assert!(!STEEL.choose_panel && STEEL.panel == NICKEL);
    }
}
