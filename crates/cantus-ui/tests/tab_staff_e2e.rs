//! r45:tab-staff — the rhythmic tablature staff end to end (ADR 0172's amendment): through
//! `CantusApp::assemble` and the roll's own `show`, a guitar part is written with the
//! technique brush (palm mutes, a dead note) and strummed; the score engraves it as
//! «Pentagrama + tablatura» by default — the strings, the frets the tab lane shows, the
//! staff's beam groups under the tab — and the PDF the app exports carries both staves; the
//! choice is one undo step and is kept with the song; MusicXML carries the linked tab.

mod support;

use cantus_core::notation::TabStaff;
use cantus_core::note_art::Bow;
use cantus_core::play_profile::tech;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_score::display::{Item, FIGURE_HEIGHT};
use cantus_score::layout::tab::{FRET_SIZE, GAP};
use cantus_score::layout::{Format, Paper};
use cantus_ui::app::Files;
use cantus_ui::score::{self, Scope};
use cantus_ui::views::piano_roll::Tool;
use cantus_ui::views::tab_view::{self, Label};
use cantus_ui::{views, CantusApp};
use egui::{Event, Modifiers, PointerButton, Pos2};
use std::path::Path;
use std::sync::OnceLock;

const W: f32 = 1400.0;
const H: f32 = 900.0;

fn data() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

fn assembled(project: Project) -> CantusApp {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false)
}

/// A guitar on Exemplar's plucked profile, an empty two-bar clip.
fn guitar() -> Project {
    let mut p = Project::new("Tab");
    let mut t = p.make_track("Guitar");
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert(
        cantus_core::play_profile_inst::EXEMPLAR_PROFILE_KEY.into(),
        2.0,
    );
    t.instrument = InstrumentSpec::Native(spec);
    let c = p.make_clip("Riff", Ticks::ZERO, Ticks::beats(8));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// The roll on screen, frame by frame.
struct Roll {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
}

impl Roll {
    fn open(project: Project) -> Roll {
        let mut a = assembled(project);
        let (t, c) = ids(&a);
        a.select_clip(t, c);
        a.focus_piano_roll();
        let mut r = Roll {
            a,
            ctx: support::ctx(),
            time: 0.0,
        };
        r.frame(vec![]);
        r.frame(vec![]);
        r
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(Modifiers::NONE)];
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
            events: ev,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let mut out = self.ctx.run_ui(input, |ui| {
            views::tab_view::keys(a, ui.ctx());
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::piano_roll::show(a, ui));
        });
        out.textures_delta.clear();
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.time += 1.0;
        self.frame(vec![]);
    }

    fn at(&self, pitch: u8, beat: f32) -> Pos2 {
        self.a
            .piano_roll
            .point_of(pitch, beat)
            .unwrap_or_else(|| panic!("no row for {pitch}"))
    }

    fn notes(&self) -> Vec<Note> {
        let (t, c) = ids(&self.a);
        let mut n = self
            .a
            .project()
            .track(t)
            .unwrap()
            .clip(c)
            .unwrap()
            .notes
            .clone();
        n.sort_by_key(|n| (n.start, n.pitch));
        n
    }
}

fn ids(a: &CantusApp) -> (TrackId, ClipId) {
    let t = &a.project().tracks[0];
    (t.id, t.clips[0].id)
}

/// Write the part as a guitarist does in the roll: palm-muted eighths on the low E with
/// the brush, a dead note with it, two eighths without, then an E minor chord strummed
/// down.
fn written() -> Roll {
    use views::piano_roll::tech as brush;
    let mut r = Roll::open(guitar());
    let (t, c) = ids(&r.a);
    r.a.piano_roll.tool = Tool::Draw;
    r.a.piano_roll.grid = Ticks::EIGHTH;
    r.a.piano_roll.snap = true;
    r.a.piano_roll.last_note_length = Ticks::EIGHTH;
    // The guitar's range on screen above the tab lane: E2 to E4 (the rows from G4 down).
    r.a.piano_roll.top_lane = 68.0;
    brush::set_brush(&mut r.a, t, Some(tech::PALM_MUTE));
    r.frame(vec![]);
    for k in 0..4 {
        let p = r.at(40, k as f32 * 0.5 + 0.2);
        r.click(p);
    }
    brush::set_brush(&mut r.a, t, Some(tech::DEAD_NOTE));
    r.frame(vec![]);
    let p = r.at(40, 2.2);
    r.click(p);
    brush::set_brush(&mut r.a, t, None);
    r.frame(vec![]);
    for (k, pitch) in [(2.5f32, 43u8), (3.0, 45), (3.5, 43)] {
        let p = r.at(pitch, k + 0.2);
        r.click(p);
    }
    // The chord: drawn as a half note on beat 5, then strummed down. (Each click lands
    // inside its cell: a click on a note's edge would take that note.)
    r.a.piano_roll.last_note_length = Ticks::beats(2);
    r.frame(vec![]);
    for pitch in [40u8, 47, 52, 55, 59, 64] {
        let p = r.at(pitch, 4.2);
        r.click(p);
    }
    let chord: Vec<NoteId> = r
        .notes()
        .iter()
        .filter(|n| n.start == Ticks::beats(4))
        .map(|n| n.id)
        .collect();
    assert_eq!(
        chord.len(),
        6,
        "{:?} rows {:?}",
        r.notes()
            .iter()
            .map(|n| (n.start.0, n.pitch, n.length.0))
            .collect::<Vec<_>>(),
        r.a.piano_roll.shown_rows().len()
    );
    r.a.selected_notes = chord;
    assert!(brush::apply_strum(&mut r.a, t, c, Bow::Down));
    r.frame(vec![]);
    r
}

#[test]
fn a_guitar_part_written_in_the_roll_engraves_with_its_tab_and_exports_both_staves() {
    let r = written();
    let a = &r.a;
    let (t, c) = ids(a);
    let notes = r.notes();
    assert_eq!(notes.len(), 8 + 6, "{notes:?}");
    let pm: Vec<&Note> = notes
        .iter()
        .filter(|n| n.tech.is_some_and(|q| q.has(tech::PALM_MUTE)))
        .collect();
    assert_eq!(pm.len(), 4, "the brush's palm mutes");
    assert!(notes
        .iter()
        .any(|n| n.tech.is_some_and(|q| q.has(tech::DEAD_NOTE))));
    assert_eq!(
        notes
            .iter()
            .filter(|n| n.tech.is_some_and(|q| q.dir == Some(Bow::Down)))
            .count(),
        6,
        "the strum"
    );
    // The default for a guitar: the staff and its tablature.
    assert_eq!(a.project().track(t).unwrap().score.tab_staff, None);
    // The tab lane's numbers: what the tab staff must show.
    let tuning = tab_view::tuning_of(a, t).unwrap();
    let cells = tab_view::cells(&tuning, a.project().track(t).unwrap().clip(c).unwrap());
    let lane: std::collections::HashMap<u64, (u8, String)> = cells
        .iter()
        .map(|x| {
            let text = match x.label {
                Label::Fret(f) => f.to_string(),
                Label::Dead => "x".into(),
                Label::Harmonic(f) => format!("<{f}>"),
                Label::Off => "?".into(),
            };
            (x.id.0, (x.string, text))
        })
        .collect();
    // The score as the PDF engraves it (the same call the export makes).
    let mut cache = None;
    let cached = score::engraved(a, &mut cache, Scope::Track(t), Format::Pages(Paper::A4));
    let page = &cached.engraved.pages[0];
    let sys = &page.systems[0];
    assert_eq!(sys.tab_lines, vec![None, Some(6)], "a staff, then its tab");
    let top = sys.staff_tops[1];
    let bottom = top + 5.0 * GAP;
    // The strings: six lines, GAP apart.
    for k in 0..6 {
        let y = top + k as f32 * GAP;
        assert!(page.list.items.iter().any(
            |i| matches!(i, Item::Line { y0, y1, x1, x0, .. } if (y0 - y).abs() < 1e-3 && (y1 - y).abs() < 1e-3 && x1 > x0)
        ));
    }
    // The frets: every note's number on the lane's string, the lane's number.
    let mut seen = 0;
    for it in &page.list.items {
        if let Item::Fret {
            text,
            y,
            owner: Some(id),
            ..
        } = it
        {
            let s = ((y - FRET_SIZE * FIGURE_HEIGHT / 2.0 - top) / GAP).round() as u8 + 1;
            // A tied continuation (the strummed chord's notes end a little past the bar's
            // reading) is its number in parentheses.
            let tied = text.starts_with('(');
            let bare = text
                .trim_start_matches('(')
                .trim_end_matches(')')
                .to_string();
            assert_eq!(lane.get(id), Some(&(s, bare)), "note {id}");
            if !tied {
                seen += 1;
            }
        }
    }
    assert_eq!(seen, notes.len());
    // The rhythm: under the tab, the staff's beam groups (two groups of four eighths), a
    // half note's short stem under the chord; no stem starts above the last line.
    let beams = |lo: f32, hi: f32| {
        page.list
            .items
            .iter()
            .filter(|i| matches!(i, Item::Beam { y0, .. } if *y0 > lo && *y0 < hi))
            .count()
    };
    let staff_beams = beams(sys.staff_tops[0] - 8.0, sys.staff_tops[0] + 12.0);
    let tab_beams = beams(bottom, bottom + 8.0);
    let heads: Vec<(u64, f32)> = page
        .list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Glyph {
                x,
                owner: Some(o),
                glyph,
                ..
            } if glyph.name().starts_with("notehead") => Some((*o, *x)),
            _ => None,
        })
        .collect();
    assert_eq!(staff_beams, 2, "{heads:?}");
    assert_eq!(tab_beams, staff_beams, "the tab's rhythm is the staff's");
    let tab_stems: Vec<f32> = page
        .list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line {
                x0,
                y0,
                x1,
                y1,
                owner: Some(_),
                ..
            } if (x0 - x1).abs() < 1e-4 && *y0 > bottom => Some(y1 - y0),
            _ => None,
        })
        .collect();
    assert!(
        tab_stems.len() >= 8 + 1,
        "eight eighths and the chord: {tab_stems:?}"
    );
    assert!(
        tab_stems.iter().any(|l| *l < 2.0),
        "the half note's short stem"
    );
    // The techniques in tablature form: P.M. once, over the tab; the strum's arrow.
    let pm_words: Vec<f32> = page
        .list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, y, .. } if text == "P.M." => Some(*y),
            _ => None,
        })
        .collect();
    assert_eq!(pm_words.len(), 1);
    assert!(pm_words[0] < top);
    assert!(page.list.items.iter().any(
        |i| matches!(i, Item::Glyph { glyph, .. } if *glyph == cantus_score::Glyph::ArrowheadBlackUp)
    ));
    // The PDF the app exports: both staves' words and numbers, read back by lopdf.
    let mut a = r.a;
    let path = data().join("tab.pdf");
    assert!(a.export_pdf_to(Scope::Track(t), Paper::A4, &path));
    let doc = lopdf::Document::load(&path).expect("lopdf reads it");
    let text = doc.extract_text(&[1]).unwrap_or_default();
    assert!(text.contains("P.M."), "{text:?}");
    let digits = text.chars().filter(|c| c.is_ascii_digit()).count();
    assert!(digits >= notes.len() - 1, "the numbers: {text:?}");
    assert!(text.contains('x'));
}

#[test]
fn the_choice_is_one_undo_step_kept_with_the_song_and_carried_by_musicxml() {
    let mut r = written();
    let (t, _) = ids(&r.a);
    let a = &mut r.a;
    let mut st = a.project().track(t).unwrap().score.clone();
    st.tab_staff = Some(TabStaff::TabOnly);
    a.set_track_score(t, st);
    assert_eq!(
        a.project().track(t).unwrap().score.tab_staff,
        Some(TabStaff::TabOnly)
    );
    let s = score::score_of(a, Scope::Track(t));
    assert_eq!(s.parts[0].tab_staff, TabStaff::TabOnly);
    // The tab alone: one staff, a tablature.
    let mut cache = None;
    let c = score::engraved(a, &mut cache, Scope::Track(t), Format::Pages(Paper::A4));
    assert_eq!(c.engraved.pages[0].systems[0].tab_lines, vec![Some(6)]);
    // MusicXML: a TAB clef, no staff of notes.
    let xml = score::musicxml(a, Scope::Track(t));
    assert!(xml.contains("<sign>TAB</sign>") && !xml.contains("<staves>"));
    // Kept with the song.
    let file = cantus_project::format::ProjectFile::wrap(a.project().clone(), "test").unwrap();
    let back = cantus_project::format::parse(&file.to_json().unwrap(), true).unwrap();
    assert_eq!(
        back.file.project.tracks[0].score.tab_staff,
        Some(TabStaff::TabOnly)
    );
    // One undo step back to the instrument's default.
    a.undo();
    assert_eq!(a.project().track(t).unwrap().score.tab_staff, None);
    let xml = score::musicxml(a, Scope::Track(t));
    assert!(xml.contains("<staves>2</staves>"), "the linked tab again");
    // A MusicXML written with its linked tab comes back with the choice.
    let path = data().join("linked.musicxml");
    std::fs::write(&path, &xml).unwrap();
    assert!(a.import_musicxml_from(&path));
    let last = a.project().tracks.last().unwrap();
    assert_eq!(last.score.tab_staff, Some(TabStaff::StaffAndTab));
    assert_eq!(
        last.clips[0].notes.len(),
        r.notes().len(),
        "each note once: the tab's copies are not read twice"
    );
}

#[test]
fn under_the_roll_the_open_lane_is_the_tab() {
    let r = written();
    let a = &r.a;
    let (t, c) = ids(a);
    assert!(tab_view::is_open(a, t));
    let mut cache = None;
    let split = score::engraved(a, &mut cache, Scope::Clip(t, c), Format::Continuous);
    assert_eq!(split.engraved.pages[0].systems[0].tab_lines, vec![None]);
    let mut cache = None;
    let pane = score::engraved(
        a,
        &mut cache,
        Scope::Track(t),
        Format::Wrap { width: 120.0 },
    );
    assert_eq!(
        pane.engraved.pages[0].systems[0].tab_lines,
        vec![None, Some(6)]
    );
}
