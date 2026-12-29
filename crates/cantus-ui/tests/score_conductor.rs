//! r51:conductor (ADR 0202, public issue #4) — the conductor's score through the application
//! (`CantusApp::assemble`, the Score pane's own `show`, the real shortcuts): which tracks it
//! stacks, the selection over several staves and clips, moving and deleting it in one undo
//! step, what sounds, and that the window never waits for an orchestra's engraving.

mod support;

use cantus_core::arrange::{ArrangeCommand, FolderId, TrackFolder};
use cantus_core::pads::PulsusParams;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_score::layout::Format;
use cantus_score::{Glyph, Item};
use cantus_ui::app::Files;
use cantus_ui::score::{self, Scope};
use cantus_ui::score_scope::{pane_scope, tracks, Source};
use cantus_ui::score_select::NoteAt;
use cantus_ui::{views, CantusApp};
use egui::{Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const Q: i64 = 960;
const W: f32 = 1200.0;
const H: f32 = 800.0;

fn data() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// A track of quarters going up a C major scale from `low`, in one clip of `bars` bars.
fn part(p: &mut Project, name: &str, low: usize, bars: i64) -> Track {
    const SCALE: [u8; 15] = [48, 50, 52, 53, 55, 57, 59, 60, 62, 64, 65, 67, 69, 71, 72];
    let mut t = p.make_track(name);
    let mut c = p.make_clip(name, Ticks::ZERO, Ticks(bars * 4 * Q));
    for i in 0..bars * 4 {
        let pitch = SCALE[low + (i % 4) as usize];
        c.notes.push(p.make_note(Ticks(i * Q), Ticks(Q), pitch, 90));
    }
    t.clips.push(c);
    t
}

/// Violins, violas, a kit, a track with no notes, and cellos.
fn quartet() -> Project {
    let mut p = Project::new("Quartet");
    p.key = Some(Key::new(0, ScaleKind::Major));
    let mut all = vec![
        part(&mut p, "Violins I", 11, 2),
        part(&mut p, "Violas", 7, 2),
    ];
    let mut kit = part(&mut p, "Drums", 0, 2);
    kit.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
    all.push(kit);
    all.push(p.make_track("Empty"));
    all.push(part(&mut p, "Cellos", 0, 2));
    p.tracks = all;
    p
}

/// The Score pane on screen, frame by frame.
struct Pane {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    /// Where the last frame's staves were drawn.
    body: Rect,
}

impl Pane {
    fn open(project: Project, source: Source) -> Pane {
        cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let (engine, _proc) = EngineHandle::manual(48_000.0);
        let mut a = CantusApp::assemble(
            &egui::Context::default(),
            files,
            Some(project),
            engine,
            None,
            None,
            None,
            false,
        );
        let first = a.project().tracks[0].id;
        a.select_track(first);
        a.score.source = source;
        let mut p = Pane {
            a,
            ctx: support::ctx(),
            time: 0.0,
            body: Rect::NOTHING,
        };
        p.settle();
        p
    }

    fn frame(&mut self, modifiers: Modifiers, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(modifiers)];
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
            events: ev,
            modifiers,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let mut out = self.ctx.run_ui(input, |ui| {
            a.global_shortcuts(ui.ctx());
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::score_view::show(a, ui));
        });
        out.textures_delta.clear();
        // The staves are the only thing drawn with the music font, clipped to their area.
        let music = |s: &egui::Shape| match s {
            egui::Shape::Text(t) => t.galley.text().chars().any(|c| c as u32 >= 0xE000),
            _ => false,
        };
        if let Some(s) = out.shapes.iter().find(|s| music(&s.shape)) {
            self.body = s.clip_rect;
        }
    }

    /// Frames until the pane shows the project as it is. The bound only ends a hang.
    fn settle(&mut self) {
        let t0 = Instant::now();
        loop {
            self.frame(Modifiers::NONE, vec![]);
            if self.a.score.pane_current && self.a.score.pane_cache.is_some() {
                return;
            }
            assert!(t0.elapsed() < Duration::from_secs(120), "never engraved");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn key(&mut self, key: egui::Key, modifiers: Modifiers) {
        self.frame(
            modifiers,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
        );
        self.settle();
    }

    /// Click the head of a note, where the picture has it.
    fn click(&mut self, at: NoteAt, modifiers: Modifiers) {
        let cache = self.a.score.pane_cache.as_ref().unwrap();
        let id = cache.names.id(at.clip, None, at.note).expect("drawn");
        let head = cache.engraved.pages[0]
            .list
            .of_note(id)
            .find(|i| {
                matches!(
                    i,
                    Item::Glyph {
                        glyph: Glyph::NoteheadBlack,
                        ..
                    }
                )
            })
            .expect("a head")
            .bounds();
        let k = cantus_ui::kit::Style::current().k;
        let space = k * self.a.score.pane_space;
        let pad = 10.0 * k;
        let p = Pos2::new(
            self.body.left() + pad + (head[0] + head[2]) / 2.0 * space,
            self.body.top() + pad + (head[1] + head[3]) / 2.0 * space - self.a.score.pane_scroll,
        );
        assert!(self.body.contains(p), "{p:?} is out of {:?}", self.body);
        self.frame(modifiers, vec![Event::PointerMoved(p)]);
        for pressed in [true, false] {
            self.frame(
                modifiers,
                vec![Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers,
                }],
            );
        }
    }

    fn names(&self) -> Vec<String> {
        let c = self.a.score.pane_cache.as_ref().unwrap();
        c.score.parts.iter().map(|p| p.name.clone()).collect()
    }
}

/// The `i`-th note of a track's first clip.
fn note(a: &CantusApp, track: &str, i: usize) -> NoteAt {
    let t = a.project().tracks.iter().find(|t| t.name == track).unwrap();
    NoteAt {
        track: t.id,
        clip: t.clips[0].id,
        note: t.clips[0].notes[i].id,
    }
}

fn get(a: &CantusApp, at: NoteAt) -> Note {
    let clip = a.project().track(at.track).unwrap().clip(at.clip).unwrap();
    clip.note(at.note).unwrap().clone()
}

fn id_of(a: &CantusApp, track: &str) -> TrackId {
    a.project()
        .tracks
        .iter()
        .find(|t| t.name == track)
        .unwrap()
        .id
}

fn sounding(a: &CantusApp, at: NoteAt) -> Vec<u8> {
    let set = a.auditioned(at.track);
    (0..128u8).filter(|p| set & (1u128 << p) != 0).collect()
}

fn undo_steps(a: &mut CantusApp, before: &Project) -> usize {
    (1..=10)
        .find(|_| {
            a.undo();
            a.project().tracks == before.tracks
        })
        .expect("undone in ten steps")
}

#[test]
fn the_selected_tracks_stand_as_one_score_in_the_songs_order() {
    let mut p = Pane::open(quartet(), Source::Selection);
    // One track selected: its part, as ever.
    let vln = id_of(&p.a, "Violins I");
    assert_eq!(pane_scope(&p.a), Some(Scope::Track(vln)));
    assert_eq!(p.names(), ["Violins I"]);
    // Chosen from the bottom up; the kit and the track with no notes stay out.
    for t in ["Cellos", "Empty", "Drums", "Violas"] {
        let id = id_of(&p.a, t);
        p.a.toggle_track_selected(id);
    }
    assert_eq!(pane_scope(&p.a), Some(Scope::Tracks));
    p.settle();
    assert_eq!(p.names(), ["Violins I", "Violas", "Cellos"]);
    let c = p.a.score.pane_cache.as_ref().unwrap();
    assert_eq!(c.score.groups.len(), 1, "one bracket round the strings");
    // Another selection is another score, with no edit made.
    let cellos = id_of(&p.a, "Cellos");
    p.a.toggle_track_selected(cellos);
    p.settle();
    assert_eq!(p.names(), ["Violins I", "Violas"]);
    // A kit alone is still shown as it was.
    let drums = id_of(&p.a, "Drums");
    p.a.selected_tracks.clear();
    p.a.select_track(drums);
    p.settle();
    assert_eq!(p.names(), ["Drums"]);
}

#[test]
fn a_folder_and_the_song_are_scores_too() {
    let mut p = Pane::open(quartet(), Source::Song);
    assert_eq!(p.names(), ["Violins I", "Violas", "Cellos"]);
    let folder = FolderId(p.a.bus.alloc_id());
    let mut commands = vec![Command::Arrange(ArrangeCommand::InsertFolder {
        index: 0,
        folder: TrackFolder {
            id: folder,
            name: "Low strings".into(),
            color: Color::PALETTE[0],
            open: false,
        },
    })];
    for t in ["Violas", "Cellos", "Drums"] {
        commands.push(Command::Arrange(ArrangeCommand::SetTrackFolder {
            track: id_of(&p.a, t),
            folder: Some(folder),
        }));
    }
    assert!(p.a.exec(Command::Batch {
        label_key: "cmd.arrange.add_folder".into(),
        commands,
    }));
    p.a.score.source = Source::Folder(folder);
    p.settle();
    assert_eq!(p.names(), ["Violas", "Cellos"], "closed or open");
    // A shown track deleted: the score goes on without it.
    let violas = id_of(&p.a, "Violas");
    assert!(p.a.exec(Command::RemoveTrack { id: violas }));
    p.settle();
    assert_eq!(p.names(), ["Cellos"]);
    // The folder gone: the selected track's part.
    for _ in 0..2 {
        p.a.undo();
    }
    assert!(p.a.project().folder(folder).is_none());
    let vln = id_of(&p.a, "Violins I");
    assert_eq!(pane_scope(&p.a), Some(Scope::Track(vln)));
    p.settle();
    assert_eq!(p.names(), ["Violins I"]);
}

/// The kits are out of the picture, not out of the file: the song's MusicXML held every note
/// track before there was a conductor's score, and still does.
#[test]
fn the_songs_musicxml_still_holds_the_kits() {
    let p = Pane::open(quartet(), Source::Song);
    assert_eq!(tracks(&p.a, Scope::Song, false).len(), 3);
    let xml = score::musicxml(&p.a, Scope::Song);
    for t in ["Violins I", "Violas", "Drums", "Cellos"] {
        assert!(xml.contains(&format!("<part-name>{t}</part-name>")), "{t}");
    }
    let shown = score::score_of(&p.a, Scope::Song);
    assert!(shown.parts.iter().all(|p| p.name != "Drums"));
}

/// Issue #4's third point: notes of several staves chosen by clicking, moved with the arrow
/// keys, heard together, one undo step a press.
#[test]
fn notes_of_several_staves_move_as_one() {
    let mut p = Pane::open(quartet(), Source::Song);
    let start = p.a.project().clone();
    let (vln, vla, vc) = (
        note(&p.a, "Violins I", 1),
        note(&p.a, "Violas", 1),
        note(&p.a, "Cellos", 2),
    );
    p.click(vln, Modifiers::NONE);
    assert_eq!(p.a.score_notes(), [vln]);
    p.click(vla, Modifiers::SHIFT);
    p.click(vc, Modifiers::SHIFT);
    assert_eq!(p.a.score_notes(), [vln, vla, vc]);
    // The rest of the program sees its part of it: the last clip's.
    assert_eq!(p.a.selected_track, Some(vc.track));
    assert_eq!(p.a.selected_clip, Some(vc.clip));
    assert_eq!(p.a.selected_notes, [vc.note]);
    // Up a degree of C major: the cello's E to F, a half step, where the others go a whole one.
    let was = [vln, vla, vc].map(|n| get(&p.a, n).pitch);
    assert_eq!(was, [69, 62, 52]);
    p.key(egui::Key::ArrowUp, Modifiers::NONE);
    assert_eq!([vln, vla, vc].map(|n| get(&p.a, n).pitch), [71, 64, 53]);
    for n in [vln, vla, vc] {
        assert_eq!(sounding(&p.a, n), [get(&p.a, n).pitch], "each is heard");
    }
    assert_eq!(p.a.score_notes(), [vln, vla, vc], "still selected");
    // An octave, by the score's key and by the keymap's.
    p.key(egui::Key::ArrowDown, Modifiers::COMMAND);
    p.key(egui::Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!([vln, vla, vc].map(|n| get(&p.a, n).pitch), [71, 64, 53]);
    // Later by the grid.
    p.a.piano_roll.grid = Ticks(Q / 2);
    p.key(egui::Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        [vln, vla, vc].map(|n| get(&p.a, n).start.0),
        [Q + Q / 2, Q + Q / 2, 2 * Q + Q / 2]
    );
    let now = p.a.project().clone();
    assert_eq!(undo_steps(&mut p.a, &start), 4, "one step a press");
    for _ in 0..4 {
        p.a.redo();
    }
    assert!(p.a.project().tracks == now.tracks);
}

#[test]
fn a_note_that_cannot_follow_holds_the_others() {
    let mut p = Pane::open(quartet(), Source::Song);
    let (vln, vc) = (note(&p.a, "Violins I", 7), note(&p.a, "Cellos", 0));
    p.a.score_click(vln, false);
    p.a.score_click(vc, true);
    // The cello's first note cannot go earlier, nor the violin's last later: each would
    // leave what its clip shows.
    let before = p.a.project().clone();
    p.a.score_nudge(Ticks(-Q));
    p.a.score_nudge(Ticks(Q));
    assert!(p.a.project().tracks == before.tracks);
    // Out of the keyboard's range.
    p.a.score_transpose(127 - get(&p.a, vln).pitch as i32);
    assert_eq!(get(&p.a, vln).pitch, 127);
    let top = p.a.project().clone();
    p.a.score_step(1, false);
    p.a.score_step(1, true);
    p.a.score_transpose(1);
    assert!(p.a.project().tracks == top.tracks, "none moved");
    assert_eq!(undo_steps(&mut p.a, &before), 1, "and none left a step");
}

/// The piano roll's Delete takes the notes it shows; the score's takes its whole selection.
#[test]
fn delete_reaches_only_what_its_view_shows() {
    let mut p = Pane::open(quartet(), Source::Song);
    let (vln, vc) = (note(&p.a, "Violins I", 0), note(&p.a, "Cellos", 0));
    let has = |a: &CantusApp, n: NoteAt| {
        let c = a.project().track(n.track).unwrap().clip(n.clip).unwrap();
        c.note(n.note).is_some()
    };
    p.click(vln, Modifiers::NONE);
    p.click(vc, Modifiers::SHIFT);
    p.a.delete_selection();
    assert!(has(&p.a, vln) && !has(&p.a, vc));
    p.a.undo();
    let before = p.a.project().clone();
    p.settle();
    p.click(vln, Modifiers::NONE);
    p.click(vc, Modifiers::SHIFT);
    p.key(egui::Key::Delete, Modifiers::NONE);
    assert!(!has(&p.a, vln) && !has(&p.a, vc));
    assert!(p.a.score_notes().is_empty() && p.a.selected_notes.is_empty());
    assert_eq!(undo_steps(&mut p.a, &before), 1);
}

/// Something selected elsewhere: the notes on the other staves are no longer held, or the
/// next arrow key would move what nobody is looking at.
#[test]
fn a_selection_made_elsewhere_replaces_the_scores() {
    let mut p = Pane::open(quartet(), Source::Song);
    let (vln, vc) = (note(&p.a, "Violins I", 0), note(&p.a, "Cellos", 0));
    p.a.score_click(vln, false);
    p.a.score_click(vc, true);
    let other = note(&p.a, "Cellos", 3);
    p.a.selected_notes = vec![other.note];
    assert_eq!(p.a.score_notes(), [other]);
    // And back on the score, Shift adds to what is selected now.
    p.a.score_click(vln, true);
    assert_eq!(p.a.score_notes(), [other, vln]);
    // A click on a note deleted since the picture was drawn is a click on nothing.
    assert!(p.a.exec(Command::RemoveNotes {
        track: vc.track,
        clip: vc.clip,
        ids: vec![vc.note],
    }));
    p.a.score_click(vc, false);
    assert!(!p.a.score_notes().contains(&vc));
}

/// A linked clip on two staves holds one note twice: chosen in both places it moves once and
/// is deleted once. The halves of a split clip hold the same ids for different notes: a
/// click on one never takes the other.
#[test]
fn linked_and_split_clips_keep_their_notes_apart() {
    let mut song = quartet();
    let link = Some(LinkId(song.alloc_id()));
    song.tracks[0].clips[0].link = link;
    let mut copy = song.tracks[0].clips[0].clone();
    copy.id = ClipId(song.alloc_id());
    song.tracks[1].clips = vec![copy];
    let mut right = song.tracks[4].clips[0].clone();
    right.id = ClipId(song.alloc_id());
    right.start = Ticks(4 * Q);
    right.offset = Ticks(4 * Q);
    right.length = Ticks(4 * Q);
    song.tracks[4].clips[0].length = Ticks(4 * Q);
    song.tracks[4].clips.push(right);
    let mut p = Pane::open(song, Source::Song);
    let (a, b) = (note(&p.a, "Violins I", 0), note(&p.a, "Violas", 0));
    assert_eq!(a.note, b.note);
    let before = p.a.project().clone();
    p.a.score_take(&[a, b], false);
    p.a.score_step(1, false);
    assert_eq!(get(&p.a, a).pitch, 69);
    assert_eq!(get(&p.a, b).pitch, 69);
    p.a.score_delete();
    assert_eq!(undo_steps(&mut p.a, &before), 2);
    // The second bar's first note is the right half's.
    p.settle();
    let cellos = p.a.project().tracks[4].clone();
    let at = NoteAt {
        track: cellos.id,
        clip: cellos.clips[1].id,
        note: cellos.clips[1].notes[4].id,
    };
    p.click(at, Modifiers::NONE);
    assert_eq!(p.a.score_notes(), [at]);
}

/// While an engraving is on its way the last one stays; what lands is the newest edit's, and
/// one of another score never lands.
#[test]
fn the_last_engraving_stays_until_the_newest_lands() {
    let mut p = Pane::open(quartet(), Source::Song);
    let vln = note(&p.a, "Violins I", 0);
    p.a.score_click(vln, false);
    let pitch = |p: &Pane| {
        let c = p.a.score.pane_cache.as_ref().expect("a picture, always");
        match &c.score.parts[0].staves[0].bars[0].voices[0].events[0].kind {
            cantus_score::model::Kind::Chord(h) => h[0].pitch,
            k => panic!("{k:?}"),
        }
    };
    assert_eq!(pitch(&p), 67);
    // Edits faster than they can be engraved: each frame has a picture, never an older one
    // than the frame before.
    let mut last = 67;
    for _ in 0..12 {
        p.a.score_transpose(1);
        p.frame(Modifiers::NONE, vec![]);
        assert!(pitch(&p) >= last);
        last = pitch(&p);
    }
    p.settle();
    assert_eq!(pitch(&p), 79);
    // Asked for the song, then for one track: the track's part is there at once and the
    // song's, landing later, does not replace it.
    p.a.score_transpose(1);
    p.frame(Modifiers::NONE, vec![]);
    p.a.score.source = Source::Track;
    for _ in 0..20 {
        p.frame(Modifiers::NONE, vec![]);
        assert_eq!(p.names(), ["Violins I"]);
        std::thread::sleep(Duration::from_millis(5));
    }
    p.a.score.source = Source::Song;
    p.settle();
    assert_eq!((p.names().len(), pitch(&p)), (3, 80));
}

/// 24 parts of 200 bars. Measured against the engraving itself, timed beside it on the same
/// machine (RELEASING L3): a frame that only paints is a small part of it, and so is the
/// frame after an edit — were either to engrave, it would cost all of it and more.
#[test]
fn an_orchestras_frame_never_waits_for_its_engraving() {
    let mut song = Project::new("Orchestra");
    for i in 0..24 {
        let t = part(&mut song, &format!("Part {i}"), i % 11, 200);
        song.tracks.push(t);
    }
    let mut p = Pane::open(song, Source::Song);
    let format = Format::Wrap { width: 160.0 };
    let one = note(&p.a, "Part 3", 0);
    p.a.score_click(one, false);
    p.settle();
    let best = |t: &mut Duration, now: Instant| *t = (*t).min(now.elapsed());
    let (mut engraving, mut still, mut edited) = (Duration::MAX, Duration::MAX, Duration::MAX);
    for i in 0..5 {
        let now = Instant::now();
        score::engraved(&p.a, &mut None, Scope::Song, format);
        best(&mut engraving, now);
        let now = Instant::now();
        p.frame(Modifiers::NONE, vec![]);
        best(&mut still, now);
        let now = Instant::now();
        p.a.score_transpose(if i % 2 == 0 { 1 } else { -1 });
        p.frame(Modifiers::NONE, vec![]);
        best(&mut edited, now);
        assert!(
            !p.a.score.pane_current,
            "the edit's engraving is on its way"
        );
        p.settle();
    }
    println!("engraving {engraving:?}, a still frame {still:?}, an edited one {edited:?}");
    assert!(still * 4 < engraving, "{still:?} of {engraving:?}");
    assert!(edited * 2 < engraving, "{edited:?} of {engraving:?}");
}
