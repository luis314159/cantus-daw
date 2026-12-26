//! The choice of Fragor's face (round 49, ADR 0190) — the head or *Classic*, the panel's
//! metal, the ends beside the pedals — its rows in the ⋯ menu, and the head's body.

use super::super::host::FxHost;
use super::super::unit_view::{self, face};
use super::{amp, ends, glass, panel, view};
use super::{board_ui, warm, Stage, State, KIND};
use crate::kit::skin::fragor_head as headpal;
use crate::kit::text::Src;
use crate::kit::{with_brush, Style};
use egui::{pos2, Rect};

/// What a row of the editor's ⋯ menu does.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// A band: nothing.
    Band,
    /// A view chosen: its unit and id (`unit_view`).
    View(&'static str, &'static str),
    Colourway(&'static str),
}

/// The view's unit of Fragor's face.
const VIEW_UNIT: &str = "fragor";
/// The head's own id (anything but `classic` shows it), and brass and no ends.
const HEAD: &str = "head";
const BRASS: &str = "brass";
const OFF: &str = "off";

/// Whether the window shows the head (else the board it was before, *Classic*).
pub fn shows_head() -> bool {
    !face::classic(VIEW_UNIT)
}

/// Whether the head's panel is the nickel one, and whether the In and Out ends stand
/// beside the pedals.
fn nickel() -> bool {
    unit_view::is(face::FRAGOR_PANEL, face::NICKEL, BRASS)
}

fn with_ends() -> bool {
    unit_view::is(face::FRAGOR_ENDS, face::ON, OFF)
}

/// The colourway's head.
fn head_of() -> &'static headpal::Head {
    let way = crate::kit::skin::colourway_of(crate::kit::skin::Unit::Effect(KIND));
    headpal::head(way.map_or("", |w| w.id))
}

/// Everything the ⋯ menu's rows depend on: the rows are built again only when it changes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct MenuKey {
    faces: bool,
    head: bool,
    nickel: bool,
    choose: bool,
    ends: bool,
    way: &'static str,
    dark: bool,
}

pub(super) fn menu_key() -> MenuKey {
    let unit = crate::kit::skin::Unit::Effect(KIND);
    MenuKey {
        faces: crate::kit::skin::enabled(),
        head: shows_head(),
        nickel: nickel(),
        choose: head_of().choose_panel,
        ends: with_ends(),
        way: crate::kit::skin::colourway_of(unit).map_or("", |w| w.id),
        dark: Style::current().t.dark,
    }
}

pub(super) fn menu_rows() -> (Vec<crate::kit::menu::Item<'static>>, Vec<Act>) {
    use crate::kit::menu::{Check, Item};
    let unit = crate::kit::skin::Unit::Effect(KIND);
    let ways = crate::kit::skin::colourways(unit);
    let wearing = crate::kit::skin::colourway_of(unit).map(|w| w.id);
    let dark = Style::current().t.dark;
    let mut items: Vec<Item<'static>> = Vec::with_capacity(ways.len() + 10);
    let mut acts = Vec::with_capacity(ways.len() + 10);
    let band = |items: &mut Vec<Item<'static>>, acts: &mut Vec<Act>, key: &'static str| {
        items.push(Item::Band(Src::Key(key)));
        acts.push(Act::Band);
    };
    let push = |items: &mut Vec<Item<'static>>,
                acts: &mut Vec<Act>,
                label: &'static str,
                check: Check,
                enabled: bool,
                act: Act| {
        items.push(Item::Action {
            label: Src::Key(label),
            check,
            shortcut: None,
            submenu: false,
            enabled,
        });
        acts.push(act);
    };
    // With the units' own faces off there is one face, the board, and nothing to choose.
    if crate::kit::skin::enabled() {
        let head = shows_head();
        band(&mut items, &mut acts, "face.band");
        push(
            &mut items,
            &mut acts,
            "face.fragor.new",
            Check::Radio(head),
            true,
            Act::View(VIEW_UNIT, HEAD),
        );
        push(
            &mut items,
            &mut acts,
            "face.classic",
            Check::Radio(!head),
            true,
            Act::View(VIEW_UNIT, face::CLASSIC),
        );
        if head {
            // A steel head's panel is steel already: nickel, and no choice.
            let choose = head_of().choose_panel;
            let nickel = !choose || nickel();
            band(&mut items, &mut acts, "face.fragor.panel");
            push(
                &mut items,
                &mut acts,
                "face.fragor.brass",
                Check::Radio(!nickel),
                choose,
                Act::View(face::FRAGOR_PANEL, BRASS),
            );
            push(
                &mut items,
                &mut acts,
                "face.fragor.nickel",
                Check::Radio(nickel),
                choose,
                Act::View(face::FRAGOR_PANEL, face::NICKEL),
            );
            let ends = with_ends();
            push(
                &mut items,
                &mut acts,
                "face.fragor.ends",
                if ends { Check::On } else { Check::Off },
                true,
                Act::View(face::FRAGOR_ENDS, if ends { OFF } else { face::ON }),
            );
        }
    }
    band(&mut items, &mut acts, "fragor.colourway");
    for w in ways {
        push(
            &mut items,
            &mut acts,
            w.name_key,
            Check::Swatch(
                crate::kit::skin::swatch(w.sheet, dark),
                wearing == Some(w.id),
            ),
            true,
            Act::Colourway(w.id),
        );
    }
    (items, acts)
}

/// The head (round 49): the amp head with its window and panel, the rug under it.
pub(super) fn head_body(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) {
    let m = amp::Map::of(body, s.k);
    let head = head_of();
    let metal = if head.choose_panel && nickel() {
        &headpal::NICKEL
    } else {
        &head.panel
    };
    let ends = with_ends();
    // Bypassed, nothing is left standing (round 51, ADR 0192): the head reads silence — its
    // meters empty with «—», no peak on the cycle, the level the picture is drawn at the
    // rest's, the tubes and the pedals' lamps at rest — whatever the last block reported.
    let bypassed = host.bypassed() == Some(true);
    let quiet;
    let tel = if bypassed {
        use cantus_dsp::fragor::telemetry as t;
        let mut q = *tel;
        q[t::IN_PEAK] = -120.0;
        q[t::OUT_PEAK] = -120.0;
        q[t::IN_LINEAR] = 0.0;
        for p in &mut q[t::PEDAL_PEAK..t::PEDAL_PEAK + 5] {
            *p = -120.0;
        }
        quiet = q;
        &quiet
    } else {
        tel
    };
    let meters = if bypassed { [-90.0; 2] } else { st.meters.0 };
    warm(st, ui, tel);
    let (curves, db, playing, empty) = view::shown(host, st, ui, tel);
    with_brush(&ui.painter_at(body), |b| {
        amp::case(b, &m, head, s.t.dark);
        let shown = glass::Shown {
            curves: &curves,
            db,
            playing,
            empty,
        };
        glass::window(b, &m, head, &shown);
    });
    let rug = headpal::rug(s.t.dark);
    let stage = Stage::Rug {
        m,
        rug,
        panel: metal,
        head,
        ends,
        body,
    };
    // Everything under the head is the board's: the rug, its fringe and its shadow.
    let under = Rect::from_min_max(pos2(body.left(), m.p(0.0, amp::CASE_BOTTOM).y), body.max);
    board_ui(host, st, ui, s, under, tel, &stage);
    // The jewel's light follows the tubes' warmth: 0.5 at rest.
    panel::panel(ui, s, host, &m, head, metal, meters, st.tubes, ends);
    if ends {
        ends::controls(ui, s, host, &m, metal, meters);
    }
}
