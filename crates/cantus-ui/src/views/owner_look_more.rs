//! Round 45's look choices (`looks`, ADR 0177; the owner's answers to the FL study,
//! `docs/round45/fl-answers.md`). His standing rule, said on six of the ten items: **a new
//! look is a setting, and the original stays a choice.** Each choice below has his pick as
//! its default and today's look kept beside it; they live in `settings.json` with the
//! other look choices (`look`, flattened: one object), never in the project.
//!
//! - **The insert row's mix knob** (item 2): a 20-pt knob before each insert's lamp, its arc
//!   only when the mix is not 100 % — or none, as before.
//! - **The strips' heads** (item 3): a bright band (*Bright band*, round 48's default);
//!   every colour at one OKLCH lightness and chroma, its hue kept (*Equal weight*); colour only on the number's band, as FL
//!   (*Number band*); or round 43's head (*Classic*).
//! - **The strips' icons** (round 45, the owner on 2026-12-05): the icon of the track routed
//!   to the strip — the one the user chose, else the one its instrument implies, as the
//!   arrangement draws it (the default) — or only an icon the user chose (round 44's).
//! - **Culmen's knobs** (item 5): 40-pt knobs, a colour per section, the arc only away from
//!   the default — or Culmen's original row.
//! - **Nitor's knob** (item 6): the one knob as the hero, 170 pt in a ring of 32 segments
//!   from Nitor's rose to its gold — or the original dial.
//! - **The picker's cards** (item 7): each unit's own face, or the category's drawing.
//! - **The device's title bar** (item 8): *Calm* (ten targets; the rest in ⋯ and on hover,
//!   the default) or *Full* (all eighteen, as before).
//! - **Comprimo's and Multiplex's knobs** (the owner's second answers): by section, as
//!   Culmen's (the default), or each unit's original.
//! - **Note names** (the same answers): *C D E…* (the default, in every language) or
//!   *Do Re Mi…*, everywhere a note is named (`crate::note_names`).

use serde::{Deserialize, Serialize};

/// Whether each insert row carries its mix knob.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InsertMix {
    /// A 20-pt knob before the lamp; its arc and value only off 100 % (the owner's answer).
    #[default]
    Knob,
    /// No knob: the mix in the mini view (before round 45).
    Hidden,
}

/// How a strip's head wears its colour.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StripHead {
    /// r48:desk — a bright band in the strip's colour, its number and its name on it in dark
    /// ink (the owner's board 3, ADR 0184): **the default** since 2026-12-10.
    #[default]
    Bright,
    /// The whole head, every colour at one OKLCH lightness and chroma (the owner's A, the
    /// default of rounds 45–47).
    Equal,
    /// Only the number's band coloured, the name on the strip's ground (the owner's B, FL's).
    Band,
    /// The whole head in the colour as the user chose it (round 43).
    Classic,
}

impl StripHead {
    pub const ALL: [StripHead; 4] = [
        StripHead::Bright,
        StripHead::Equal,
        StripHead::Band,
        StripHead::Classic,
    ];
}

/// Which icon a strip shows in its head.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StripIcons {
    /// The icon of the track routed to it, as the arrangement draws it (ADR 0177 §5).
    #[default]
    Track,
    /// Only an icon the user chose for the track (round 44).
    Chosen,
}

/// How Culmen's dense row of knobs is drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CulmenKnobs {
    /// 40-pt knobs, a colour per section, the arc only away from the default.
    #[default]
    Sections,
    /// The original 28-pt knobs in one colour.
    Original,
}

/// How Nitor's one knob is drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NitorKnob {
    /// 170 pt, a ring of 32 segments from rose to gold, the value and its name under it.
    #[default]
    Hero,
    /// The original 96-pt dial.
    Original,
}

/// What a card in the device picker shows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickerCards {
    /// The unit's own face, drawn small.
    #[default]
    Faces,
    /// The category's drawing (before round 45).
    Drawings,
}

/// How many targets the device's title bar shows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleBar {
    /// Ten: name, preset row, power, ⋯, minimise, close; the rest in ⋯ and on hover.
    #[default]
    Calm,
    /// All eighteen, always shown (before round 45).
    Full,
}

/// r46:input-well - whether every strip shows its input well (ADR 0176 §5; the owner's
/// answer 1: *"por default sin"*).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputWell {
    /// No well on the strips: the selected strip's input is in the insert panel and the
    /// inspector (the default).
    #[default]
    Hidden,
    /// Under each strip's head: the arm dot, the input, its level while armed (mock-up m1).
    Shown,
}

/// Round 45's look choices (flattened into [`super::owner_look::LookSettings`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MoreLooks {
    pub insert_mix: InsertMix,
    pub strip_head: StripHead,
    pub strip_icons: StripIcons,
    pub culmen_knobs: CulmenKnobs,
    pub nitor_knob: NitorKnob,
    pub picker_cards: PickerCards,
    pub title_bar: TitleBar,
    /// How notes are named: C D E… or Do Re Mi… (`crate::note_names`).
    pub note_names: crate::note_names::NoteNames,
    /// Comprimo's knobs by section (the owner's second answers, 2026-12-05) or its original.
    pub comprimo_knobs: CulmenKnobs,
    /// Multiplex's band card by section, as Culmen's, or its original.
    pub multiplex_knobs: CulmenKnobs,
    /// r46:input-well - the input well on every strip (ADR 0176 §5).
    pub input_well: InputWell, // r46:input-well
    /// r47:inserts - how many insert slots the panel shows (ADR 0181).
    pub insert_slots: crate::views::mixer_inserts::Slots, // r47:inserts
    /// r47:inserts - how the selected strip's input row is laid out (ADR 0181).
    pub input_row: crate::views::input_well::row::RowLook, // r47:inserts
}

thread_local! {
    /// The UI thread's copy, set where the look settings are published; painters read it.
    static LIVE: std::cell::Cell<MoreLooks> = const {
        std::cell::Cell::new(MoreLooks {
            insert_mix: InsertMix::Knob,
            strip_head: StripHead::Bright, // r48:desk
            strip_icons: StripIcons::Track,
            culmen_knobs: CulmenKnobs::Sections,
            nitor_knob: NitorKnob::Hero,
            picker_cards: PickerCards::Faces,
            title_bar: TitleBar::Calm,
            note_names: crate::note_names::NoteNames::Letters,
            comprimo_knobs: CulmenKnobs::Sections,
            multiplex_knobs: CulmenKnobs::Sections,
            input_well: InputWell::Hidden, // r46:input-well
            insert_slots: crate::views::mixer_inserts::Slots::Grow, // r47:inserts
            input_row: crate::views::input_well::row::RowLook::Lines, // r47:inserts
        })
    };
}

/// Hand the painters the choices (from `owner_look::publish`).
pub fn publish(m: MoreLooks) {
    LIVE.with(|l| l.set(m));
    // The MCP's sentences name notes as the user does (the structured fields keep letters).
    cantus_ai::tools_project::words::set_solfege(
        m.note_names == crate::note_names::NoteNames::Solfege,
    );
    crate::kit::shell::CALM_TITLE.store(
        m.title_bar == TitleBar::Calm,
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// The choices in force on this thread.
pub fn now() -> MoreLooks {
    LIVE.with(|l| l.get())
}

/// Run `f` with the choices `m` on this thread, then put back what was there: for the
/// painters' tests, the previews in Settings ▸ Appearance and the pictures.
pub fn with<R>(m: MoreLooks, f: impl FnOnce() -> R) -> R {
    let was = LIVE.with(|l| l.replace(m));
    let out = f();
    LIVE.with(|l| l.set(was));
    out
}

/// Run `f` with one choice changed by `edit`.
pub fn with_edit<R>(edit: impl FnOnce(&mut MoreLooks), f: impl FnOnce() -> R) -> R {
    let mut m = now();
    edit(&mut m);
    with(m, f)
}

pub fn insert_mix() -> InsertMix {
    now().insert_mix
}
pub fn strip_head() -> StripHead {
    now().strip_head
}
pub fn strip_icons() -> StripIcons {
    now().strip_icons
}
pub fn culmen_knobs() -> CulmenKnobs {
    now().culmen_knobs
}
pub fn nitor_knob() -> NitorKnob {
    now().nitor_knob
}
pub fn picker_cards() -> PickerCards {
    now().picker_cards
}
pub fn title_bar() -> TitleBar {
    now().title_bar
}
pub fn note_names() -> crate::note_names::NoteNames {
    now().note_names
}
pub fn comprimo_knobs() -> CulmenKnobs {
    now().comprimo_knobs
}
pub fn multiplex_knobs() -> CulmenKnobs {
    now().multiplex_knobs
}
// r46:input-well
pub fn input_well() -> InputWell {
    now().input_well
}
// r47:inserts
pub fn insert_slots() -> crate::views::mixer_inserts::Slots {
    now().insert_slots
}
// r47:inserts
pub fn input_row() -> crate::views::input_well::row::RowLook {
    now().input_row
}

/// Settings ▸ Appearance's rows for round 45's choices, under round 40's: each choice a
/// live preview of what it draws (`appearance_shows`), what the row changes under them.
pub fn settings_rows(
    app: &mut crate::app::CantusApp,
    look: &super::owner_look::LookSettings,
    next: &mut super::owner_look::LookSettings,
    ui: &mut egui::Ui,
) {
    use super::appearance_preview::{tiles, Choice, PIC, WIDE};
    use super::appearance_shows as sh;
    let m = look.more;
    // r46:input-well - the input well on every strip (ADR 0176 §5), beside the heads.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::input_well(p, r, s, InputWell::Hidden)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::input_well(p, r, s, InputWell::Shown)
    };
    if let Some(i) = tiles(
        ui,
        "input_well.look",
        "input_well.look.what",
        usize::from(m.input_well == InputWell::Shown),
        &[
            Choice {
                key: "input_well.look.hidden",
                paint: &a,
            },
            Choice {
                key: "input_well.look.shown",
                paint: &b,
            },
        ],
        WIDE,
    ) {
        next.more.input_well = [InputWell::Hidden, InputWell::Shown][i];
    }
    // r47:inserts - the insert panel's slots and the input row (ADR 0181 §6).
    {
        use super::appearance_shows_inserts as shi;
        use crate::views::input_well::row::RowLook;
        use crate::views::mixer_inserts::Slots;
        let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::insert_slots(p, r, s, Slots::Grow)
        };
        let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::insert_slots(p, r, s, Slots::Ten)
        };
        let c = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::insert_slots(p, r, s, Slots::Inspector)
        };
        let now = Slots::ALL
            .iter()
            .position(|x| *x == m.insert_slots)
            .unwrap_or(0);
        if let Some(i) = tiles(
            ui,
            "inserts.look.slots",
            "inserts.look.slots.what",
            now,
            &[
                Choice {
                    key: "inserts.look.slots.grow",
                    paint: &a,
                },
                Choice {
                    key: "inserts.look.slots.ten",
                    paint: &b,
                },
                Choice {
                    key: "inserts.look.slots.inspector",
                    paint: &c,
                },
            ],
            shi::SLOTS,
        ) {
            next.more.insert_slots = Slots::ALL[i];
        }
        // In the owner's order (2026-12-08): A two lines, B labelled, C one line.
        const ROWS: [RowLook; 3] = [RowLook::Lines, RowLook::Labelled, RowLook::Compact];
        let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::input_row(p, r, s, ROWS[0])
        };
        let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::input_row(p, r, s, ROWS[1])
        };
        let c = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
            shi::input_row(p, r, s, ROWS[2])
        };
        let now = ROWS.iter().position(|x| *x == m.input_row).unwrap_or(0);
        if let Some(i) = tiles(
            ui,
            "inserts.look.row",
            "inserts.look.row.what",
            now,
            &[
                Choice {
                    key: "inserts.look.row.lines",
                    paint: &a,
                },
                Choice {
                    key: "inserts.look.row.labelled",
                    paint: &b,
                },
                Choice {
                    key: "inserts.look.row.compact",
                    paint: &c,
                },
            ],
            shi::ROW,
        ) {
            next.more.input_row = ROWS[i];
        }
    }
    // The strips' heads.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::heads(p, r, s, StripHead::Equal)
    };
    // r48:desk — the bright band (ADR 0184).
    let d = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::heads(p, r, s, StripHead::Bright)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::heads(p, r, s, StripHead::Band)
    };
    let c = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::heads(p, r, s, StripHead::Classic)
    };
    let now = StripHead::ALL
        .iter()
        .position(|h| *h == m.strip_head)
        .unwrap_or(0);
    if let Some(i) = tiles(
        ui,
        "looks.head",
        "looks.head.what",
        now,
        &[
            Choice {
                key: "desk.head.bright",
                paint: &d,
            },
            Choice {
                key: "looks.head.equal",
                paint: &a,
            },
            Choice {
                key: "looks.head.band",
                paint: &b,
            },
            Choice {
                key: "looks.head.classic",
                paint: &c,
            },
        ],
        WIDE,
    ) {
        next.more.strip_head = StripHead::ALL[i];
    }
    // The strips' icons.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::icons(p, r, s, StripIcons::Track)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::icons(p, r, s, StripIcons::Chosen)
    };
    if let Some(i) = tiles(
        ui,
        "looks.icons",
        "looks.icons.what",
        usize::from(m.strip_icons == StripIcons::Chosen),
        &[
            Choice {
                key: "looks.icons.track",
                paint: &a,
            },
            Choice {
                key: "looks.icons.chosen",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.strip_icons = [StripIcons::Track, StripIcons::Chosen][i];
    }
    // The insert row's mix knob.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::insert_mix(p, r, s, InsertMix::Knob)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::insert_mix(p, r, s, InsertMix::Hidden)
    };
    if let Some(i) = tiles(
        ui,
        "looks.mix",
        "looks.mix.what",
        usize::from(m.insert_mix == InsertMix::Hidden),
        &[
            Choice {
                key: "looks.mix.knob",
                paint: &a,
            },
            Choice {
                key: "looks.mix.hidden",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.insert_mix = [InsertMix::Knob, InsertMix::Hidden][i];
    }
    // The device's title bar.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::title(p, r, s, TitleBar::Calm)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::title(p, r, s, TitleBar::Full)
    };
    if let Some(i) = tiles(
        ui,
        "looks.title",
        "looks.title.what",
        usize::from(m.title_bar == TitleBar::Full),
        &[
            Choice {
                key: "looks.title.calm",
                paint: &a,
            },
            Choice {
                key: "looks.title.full",
                paint: &b,
            },
        ],
        WIDE,
    ) {
        next.more.title_bar = [TitleBar::Calm, TitleBar::Full][i];
    }
    // The picker's cards: Comprimo's, its face where its picture is made.
    // The catalogue as the picker lists it (worked out once per change of what is installed).
    let sounds = app.samples.content().instruments();
    app.picker_view.refresh(&app.plugins.db, &sounds);
    let device = app.picker_view.device("cantus:comprimo").cloned();
    let face = super::owner_look_more::face_of(app, device.as_ref());
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::card(p, r, s, PickerCards::Faces, device.as_ref(), face)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::card(p, r, s, PickerCards::Drawings, device.as_ref(), None)
    };
    if let Some(i) = tiles(
        ui,
        "looks.cards",
        "looks.cards.what",
        usize::from(m.picker_cards == PickerCards::Drawings),
        &[
            Choice {
                key: "looks.cards.faces",
                paint: &a,
            },
            Choice {
                key: "looks.cards.drawings",
                paint: &b,
            },
        ],
        super::appearance_preview::CARD,
    ) {
        next.more.picker_cards = [PickerCards::Faces, PickerCards::Drawings][i];
    }
    // Culmen's knobs.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::culmen(p, r, s, CulmenKnobs::Sections)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::culmen(p, r, s, CulmenKnobs::Original)
    };
    if let Some(i) = tiles(
        ui,
        "looks.culmen",
        "looks.culmen.what",
        usize::from(m.culmen_knobs == CulmenKnobs::Original),
        &[
            Choice {
                key: "looks.culmen.sections",
                paint: &a,
            },
            Choice {
                key: "looks.culmen.original",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.culmen_knobs = [CulmenKnobs::Sections, CulmenKnobs::Original][i];
    }
    // Nitor's knob.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::nitor(p, r, s, NitorKnob::Hero)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::nitor(p, r, s, NitorKnob::Original)
    };
    if let Some(i) = tiles(
        ui,
        "looks.nitor",
        "looks.nitor.what",
        usize::from(m.nitor_knob == NitorKnob::Original),
        &[
            Choice {
                key: "looks.nitor.hero",
                paint: &a,
            },
            Choice {
                key: "looks.nitor.original",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.nitor_knob = [NitorKnob::Hero, NitorKnob::Original][i];
    }
    // Comprimo's knobs (the owner's second answers).
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::comprimo(p, r, s, CulmenKnobs::Sections)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::comprimo(p, r, s, CulmenKnobs::Original)
    };
    if let Some(i) = tiles(
        ui,
        "looks.comprimo",
        "looks.comprimo.what",
        usize::from(m.comprimo_knobs == CulmenKnobs::Original),
        &[
            Choice {
                key: "looks.comprimo.sections",
                paint: &a,
            },
            Choice {
                key: "looks.comprimo.original",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.comprimo_knobs = [CulmenKnobs::Sections, CulmenKnobs::Original][i];
    }
    // Multiplex's knobs.
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::multiplex(p, r, s, CulmenKnobs::Sections)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::multiplex(p, r, s, CulmenKnobs::Original)
    };
    if let Some(i) = tiles(
        ui,
        "looks.multiplex",
        "looks.multiplex.what",
        usize::from(m.multiplex_knobs == CulmenKnobs::Original),
        &[
            Choice {
                key: "looks.multiplex.sections",
                paint: &a,
            },
            Choice {
                key: "looks.multiplex.original",
                paint: &b,
            },
        ],
        PIC,
    ) {
        next.more.multiplex_knobs = [CulmenKnobs::Sections, CulmenKnobs::Original][i];
    }
    // How notes are named.
    use crate::note_names::NoteNames;
    let a = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::note_names(p, r, s, NoteNames::Letters)
    };
    let b = |p: &egui::Painter, r: egui::Rect, s: &crate::kit::Style| {
        sh::note_names(p, r, s, NoteNames::Solfege)
    };
    if let Some(i) = tiles(
        ui,
        "looks.notes",
        "looks.notes.what",
        usize::from(m.note_names == NoteNames::Solfege),
        &[
            Choice {
                key: "looks.notes.letters",
                paint: &a,
            },
            Choice {
                key: "looks.notes.solfege",
                paint: &b,
            },
        ],
        WIDE,
    ) {
        next.more.note_names = [NoteNames::Letters, NoteNames::Solfege][i];
    }
}

/// Comprimo's picture for the cards' preview, where the picker's atlas holds it (asked for
/// here, so the next frame has it once the picker has made it).
pub fn face_of(
    app: &mut crate::app::CantusApp,
    device: Option<&crate::picker_catalog::Device>,
) -> Option<(egui::TextureId, egui::Rect)> {
    let d = device?;
    let subject = with_edit(
        |m| m.picker_cards = PickerCards::Faces,
        || super::picker_grid::subject(d),
    )?;
    app.picker_view.thumbs.get(subject)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_owners_answers_and_the_live_copy_starts_there() {
        let d = MoreLooks::default();
        assert_eq!(d.insert_mix, InsertMix::Knob);
        assert_eq!(d.strip_head, StripHead::Bright); // r48:desk
        assert_eq!(d.strip_icons, StripIcons::Track);
        assert_eq!(d.culmen_knobs, CulmenKnobs::Sections);
        assert_eq!(d.nitor_knob, NitorKnob::Hero);
        assert_eq!(d.picker_cards, PickerCards::Faces);
        assert_eq!(d.title_bar, TitleBar::Calm);
        assert_eq!(d.note_names, crate::note_names::NoteNames::Letters);
        assert_eq!(d.comprimo_knobs, CulmenKnobs::Sections);
        assert_eq!(d.multiplex_knobs, CulmenKnobs::Sections);
        assert_eq!(d.input_well, InputWell::Hidden); // r46:input-well
                                                     // r47:inserts - the recommended picks (Grow + B), the originals kept as choices.
        assert_eq!(d.insert_slots, crate::views::mixer_inserts::Slots::Grow);
        assert_eq!(d.input_row, crate::views::input_well::row::RowLook::Lines);
        assert_eq!(now(), d, "the thread's copy before any settings load");
    }

    #[test]
    fn a_settings_file_from_before_round_45_reads_the_defaults_and_a_choice_round_trips() {
        let s: crate::settings::Settings = serde_json::from_str(r#"{"look":{}}"#).unwrap();
        assert_eq!(s.look.more, MoreLooks::default());
        let mut l = crate::views::owner_look::LookSettings::default();
        l.more.strip_head = StripHead::Band;
        l.more.title_bar = TitleBar::Full;
        l.more.insert_mix = InsertMix::Hidden;
        let json = serde_json::to_string(&l).unwrap();
        // Flattened: the choices sit beside round 40's in the one `look` object.
        assert!(json.contains("\"strip_head\":\"Band\""), "{json}");
        let back: crate::views::owner_look::LookSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back, l);
    }

    #[test]
    fn with_puts_back_what_was_there() {
        let before = now();
        with_edit(
            |m| m.title_bar = TitleBar::Full,
            || assert_eq!(title_bar(), TitleBar::Full),
        );
        assert_eq!(now(), before);
    }
}
