//! The conductor's score as the user meets it: the bar, its menus and the *Part* panel by
//! the pointer, the margin's names, the box, the drag, the strip of bar numbers, and what
//! stands there when there is nothing to draw yet — words whole in every theme and size.

use super::*;
use cantus_core::notation::{ClefChoice, ScoreView};
use cantus_ui::i18n::Locale;
use cantus_ui::kit::text::probe;
use cantus_ui::views::score_bar::{drawn_at, Step};
use cantus_ui::views::score_view::Place;
use cantus_ui::views::{score_drag, score_part};

/// [`quartet`] with its strings in one folder and the kit too, and another folder.
fn foldered() -> (Project, FolderId, FolderId) {
    let mut p = quartet();
    let mut id = || FolderId(p.alloc_id());
    let (strings, other) = (id(), id());
    for (id, name) in [(strings, "Strings"), (other, "Nothing much")] {
        p.folders.push(TrackFolder {
            id,
            name: name.into(),
            color: Color::PALETTE[2],
            open: true,
        });
    }
    for t in &mut p.tracks {
        let to = if t.name == "Empty" { other } else { strings };
        t.folder = Some(to);
    }
    (p, strings, other)
}

impl Pane {
    fn at(&self, what: &'static str) -> Option<Rect> {
        drawn_at(&self.ctx, Place::Pane, what)
    }

    /// Click a control of the bar, and give what it opens a frame to be drawn.
    fn hit(&mut self, what: &'static str) {
        let r = self
            .at(what)
            .unwrap_or_else(|| panic!("no {what} in the bar"));
        self.press(r.center(), Modifiers::NONE);
        self.rest();
    }

    /// Click where `word` is written; the last one drawn, so a menu's before the bar's.
    fn word(&mut self, word: &str) {
        let at = self.texts.iter().rev().find(|t| t.0 == word);
        let at = at
            .unwrap_or_else(|| panic!("no {word:?} in {:?}", self.words))
            .1
            .center();
        self.press(at, Modifiers::NONE);
        self.rest();
    }

    fn rest(&mut self) {
        for _ in 0..3 {
            self.frame(Modifiers::NONE, vec![]);
        }
        self.settle();
    }

    fn says(&self, word: &str) -> bool {
        self.words.iter().any(|w| w == word)
    }

    /// Where a note's head is on the screen.
    fn head(&self, at: NoteAt) -> Rect {
        let c = self.a.score.pane_cache.as_ref().unwrap();
        let id = c.names.id(at.clip, at.note).expect("drawn");
        let items = &c.engraved.pages[0].list.items;
        let b = items
            .iter()
            .find(|i| i.head() == Some(id))
            .expect("a head")
            .bounds();
        let k = cantus_ui::kit::Style::current().k;
        let space = k * self.a.score.pane_space;
        let o = self.body.left_top() + egui::vec2(10.0 * k, 10.0 * k - self.a.score.pane_scroll);
        Rect::from_min_max(
            o + egui::vec2(b[0], b[1]) * space,
            o + egui::vec2(b[2], b[3]) * space,
        )
    }

    /// Hold the button from `a` through each of `to`; `up` lets it go at the last.
    fn drag(&mut self, a: Pos2, to: &[Pos2], modifiers: Modifiers, up: bool) {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        };
        self.frame(modifiers, vec![Event::PointerMoved(a)]);
        self.frame(modifiers, vec![button(a, true)]);
        for p in to {
            // Twice: the first may only tell a drag from a click.
            self.frame(modifiers, vec![Event::PointerMoved(*p)]);
            self.frame(modifiers, vec![Event::PointerMoved(*p)]);
        }
        if up {
            self.frame(modifiers, vec![button(*to.last().unwrap(), false)]);
            self.rest();
        }
    }
}

#[test]
fn the_bar_chooses_what_the_score_shows() {
    let (song, strings, other) = foldered();
    let mut p = Pane::open(song, Source::Track);
    assert_eq!(p.names(), ["Violins I"]);
    assert!(p.at("source").is_none(), "a track's part names itself");
    assert!(p.says("2 bars"), "{:?}", p.words);
    // Folder: the selected track's.
    p.hit("mode2");
    assert_eq!(p.a.score.source, Source::Folder(strings));
    assert_eq!(p.names(), ["Violins I", "Violas", "Cellos"]);
    assert!(p.says("3 parts, 2 bars"), "{:?}", p.words);
    // Its menu says what is left out, and why on the pointer.
    p.hit("source");
    assert!(p.says("1 drum kit not shown"), "{:?}", p.words);
    assert!(p.says("4 tracks") && p.says("1 track"), "{:?}", p.words);
    p.word("An orchestra's");
    assert_eq!(p.a.score.order, cantus_score::conductor::Order::Orchestra);
    p.hit("source");
    p.word("Nothing much");
    assert_eq!(p.a.score.source, Source::Folder(other));
    assert!(
        p.words.iter().any(|w| w.contains("no notes to write")),
        "{:?}",
        p.words
    );
    // Song, Selection, and Folder again: the last one shown, not the track's.
    p.hit("mode3");
    assert_eq!((p.a.score.source, p.names().len()), (Source::Song, 3));
    p.hit("mode1");
    assert_eq!((p.a.score.source, p.names().len()), (Source::Selection, 1));
    p.hit("mode2");
    assert_eq!(p.a.score.source, Source::Folder(other));
    // None of it is an edit.
    assert!(!p.a.bus.can_undo());
}

#[test]
fn a_song_without_folders_offers_none() {
    let mut p = Pane::open(quartet(), Source::Track);
    p.hit("mode2");
    assert_eq!(p.a.score.source, Source::Track);
}

#[test]
fn the_part_panel_sets_how_a_part_is_written() {
    let mut p = Pane::open(quartet(), Source::Song);
    let violas = id_of(&p.a, "Violas");
    let clef = |p: &Pane| p.a.project().track(violas).unwrap().score.clef;
    p.hit("part");
    p.word("Violas");
    assert_eq!(
        p.a.selected_track,
        Some(violas),
        "the part is the track selected"
    );
    let row = |p: &Pane, k: &str| score_part::row_at(&p.ctx, k).expect("a row").center();
    let at = row(&p, "score.clef");
    p.press(at, Modifiers::NONE);
    p.rest();
    p.word("Alto");
    assert_eq!(clef(&p), ClefChoice::Alto);
    // The panel is still there: the next setting is one more click.
    let at = row(&p, "score.grid");
    p.press(at, Modifiers::NONE);
    p.rest();
    p.word("Eighths");
    // The name, typed.
    let at = score_part::row_at(&p.ctx, "score.name").expect("a row");
    let at = Pos2::new(at.right() - 40.0, at.center().y);
    p.press(at, Modifiers::NONE);
    let was = p.a.project().track(violas).unwrap().score.clone();
    p.frame(Modifiers::NONE, vec![Event::Text("Vla.".into())]);
    // A space is a letter of the name: it runs no row of the menu round it.
    p.key(egui::Key::Space, Modifiers::NONE);
    p.frame(Modifiers::NONE, vec![Event::Text(" 1".into())]);
    assert_eq!(p.a.project().track(violas).unwrap().score, was);
    p.key(egui::Key::Enter, Modifiers::NONE);
    let t = p.a.project().track(violas).unwrap();
    let name = Some("Vla. 1".to_string());
    assert_eq!(
        t.score,
        cantus_core::notation::ScoreSettings { name, ..was }
    );
    assert_eq!(p.names()[1], "Vla. 1");
    // Three settings, three steps.
    for _ in 0..3 {
        p.a.undo();
    }
    assert_eq!(clef(&p), ClefChoice::Auto);
    assert!(!p.a.bus.can_undo());
}

#[test]
fn follow_and_size_and_the_narrow_bar() {
    let (song, strings, _) = foldered();
    let mut p = Pane::open(song, Source::Folder(strings));
    let on = p.a.score.follow;
    p.hit("follow");
    assert_eq!(p.a.score.follow, !on);
    p.hit("larger");
    assert!(p.says("110 %"), "{:?}", p.words);
    p.hit("smaller");
    p.hit("smaller");
    assert!(p.says("90 %"), "{:?}", p.words);
    p.hit("size");
    assert!(p.says("100 %"), "{:?}", p.words);
    // Every width: nothing cut before the last step, nothing over anything, and what gave
    // way never comes back as the bar narrows.
    let all = [
        "title", "mode0", "mode1", "mode2", "mode3", "source", "part", "follow", "smaller", "size",
        "larger", "export", "more",
    ];
    let mut last = Step::Whole;
    let mut seen = vec![];
    for w in (360..=1200).rev().step_by(20) {
        p.size.x = w as f32;
        p.frame(Modifiers::NONE, vec![]);
        probe::start();
        p.frame(Modifiers::NONE, vec![]);
        let cuts = probe::take();
        let step = p.a.score.bar_step;
        assert!(step >= last, "{w}: {step:?} after {last:?}");
        last = step;
        if !seen.contains(&step) {
            seen.push(step);
        }
        if w >= 440 {
            assert!(cuts.is_empty(), "{w} {step:?}: {cuts:?}");
        }
        let drawn: Vec<Rect> = all.iter().filter_map(|k| p.at(k)).collect();
        for (i, a) in drawn.iter().enumerate() {
            assert!(a.right() <= w as f32, "{w} {step:?}: {a:?}");
            for b in &drawn[i + 1..] {
                assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{w}: {a:?} {b:?}");
            }
        }
        for must in ["source", "part", "smaller", "size", "larger"] {
            assert!(p.at(must).is_some(), "{w} {step:?}: no {must}");
        }
    }
    assert!(seen.len() >= 6, "{seen:?}");
    // At its narrowest the four choices are in the source's menu, and the rest in "⋯".
    p.size.x = 460.0;
    p.rest();
    assert!(p.at("mode0").is_none() && p.at("export").is_none());
    p.hit("more");
    let on = p.a.score.follow;
    p.word("Follow");
    assert_eq!(p.a.score.follow, !on);
    p.key(egui::Key::Escape, Modifiers::NONE);
    p.hit("source");
    p.word("Song");
    assert_eq!(p.a.score.source, Source::Song);
}

#[test]
fn a_name_in_the_margin_sets_its_part() {
    let mut p = Pane::open(quartet(), Source::Song);
    let cellos = p
        .texts
        .iter()
        .find(|t| t.0 == "Cellos" && t.1.top() > 40.0)
        .expect("its name")
        .1;
    p.press(cellos.center(), Modifiers::NONE);
    assert_eq!(p.a.selected_track, Some(id_of(&p.a, "Cellos")));
    p.rest();
    assert_eq!(p.names().len(), 3, "the score is the same");
    // Of tracks selected together, the selection stays: the score would vanish with it.
    let ids = ["Violins I", "Violas", "Cellos"].map(|t| id_of(&p.a, t));
    p.a.score.source = Source::Selection;
    p.a.select_track(ids[0]);
    p.a.selected_tracks = ids.to_vec();
    p.rest();
    let violas = p
        .texts
        .iter()
        .find(|t| t.0 == "Violas" && t.1.top() > 40.0)
        .unwrap()
        .1;
    p.press(violas.center(), Modifiers::NONE);
    p.rest();
    assert_eq!(p.a.selected_track, Some(ids[1]));
    assert_eq!(p.names().len(), 3);
}

/// Beside each name, its track's colour; the chosen part's name in a cell of its own.
#[test]
fn each_part_wears_its_tracks_colour() {
    let (mut song, strings, _) = foldered();
    let colours = [2, 5, 9, 11].map(|i| Color::PALETTE[i % Color::PALETTE.len()]);
    for (t, c) in song.tracks.iter_mut().zip(colours) {
        t.color = c;
    }
    let mut p = Pane::open(song, Source::Folder(strings));
    p.rest();
    let marks: Vec<_> = ["Violins I", "Violas"]
        .iter()
        .map(|name| {
            let t = p.a.project().tracks.iter().find(|t| t.name == *name);
            let c = cantus_ui::theme::track_color(t.unwrap().color);
            let ink = cantus_ui::kit::color::track_mark(c, &cantus_ui::kit::Style::current().t);
            let at = p.texts.iter().find(|t| t.0 == *name && t.1.top() > 40.0);
            (ink, at.expect("its name").1)
        })
        .collect();
    assert_ne!(marks[0].0, marks[1].0);
    for (ink, name) in &marks {
        // At the left of its own name, and beside no other.
        let on: Vec<Pos2> = p
            .inks
            .iter()
            .filter(|(at, c)| c == ink && at.x < name.left() && at.y > 40.0)
            .map(|x| x.0)
            .collect();
        assert!(!on.is_empty(), "no {ink:?} by {name:?}");
        let mid = |r: &Rect| r.center().y;
        let other = marks.iter().find(|m| m.0 != *ink).unwrap().1;
        for at in on {
            let (own, not) = ((at.y - mid(name)).abs(), (at.y - mid(&other)).abs());
            assert!(own < not, "{ink:?} at {at:?} is not beside {name:?}");
        }
    }
}

/// Every control says what it does on the help line, and so does what is left out.
#[test]
fn every_control_has_its_hint() {
    let (song, strings, _) = foldered();
    let mut p = Pane::open(song, Source::Folder(strings));
    let over = |p: &mut Pane, at: Pos2| {
        for _ in 0..3 {
            p.frame(Modifiers::NONE, vec![Event::PointerMoved(at)]);
        }
        cantus_ui::kit::hint::current(&p.ctx).map_or_else(String::new, |h| h.name)
    };
    let mut seen = std::collections::HashSet::new();
    for what in [
        "mode0", "mode1", "mode2", "mode3", "source", "part", "follow", "smaller", "size",
        "larger", "export",
    ] {
        let at = p.at(what).expect("in the bar").center();
        let says = over(&mut p, at);
        assert!(
            !says.is_empty() && !says.contains("score."),
            "{what}: {says:?}"
        );
        assert!(seen.insert(says.clone()), "{what} says another's: {says:?}");
    }
    let name = p.texts.iter().find(|t| t.0 == "Violas" && t.1.top() > 40.0);
    let at = name.expect("its name").1.center();
    assert_eq!(over(&mut p, at), "Violas: click to set this part");
    let staves = p.body.center();
    assert!(over(&mut p, staves).starts_with("Click a note"));
    p.hit("source");
    let kits = p.texts.iter().find(|t| t.0 == "1 drum kit not shown");
    let at = kits.expect("in the menu").1.center();
    assert!(over(&mut p, at).starts_with("Drums are written"));
}

#[test]
fn a_box_takes_notes_of_several_staves() {
    let mut p = Pane::open(quartet(), Source::Song);
    let from = p.head(note(&p.a, "Violins I", 1));
    let to = p.head(note(&p.a, "Violas", 2));
    let (a, b) = (
        Pos2::new(from.left() - 5.0, from.top() - 40.0),
        Pos2::new(to.right() + 5.0, to.bottom() + 4.0),
    );
    p.drag(a, &[b], Modifiers::NONE, false);
    p.frame(Modifiers::NONE, vec![]);
    // Seen and counted while it is drawn, chosen when it is let go.
    assert!(p.says("4 notes on 2 tracks"), "{:?}", p.words);
    p.drag(a, &[b], Modifiers::NONE, true);
    let mut got = p.a.score_notes();
    let mut want: Vec<NoteAt> = ["Violins I", "Violas"]
        .iter()
        .flat_map(|t| [1, 2].map(|i| note(&p.a, t, i)))
        .collect();
    let key = |n: &NoteAt| (n.track.0, n.note.0);
    got.sort_by_key(key);
    want.sort_by_key(key);
    assert_eq!(got, want);
    // Shift adds; and what a box adds moves with the rest.
    let c = p.head(note(&p.a, "Cellos", 0));
    let (a, b) = (
        c.left_top() - egui::vec2(6.0, 6.0),
        c.right_bottom() + egui::vec2(6.0, 6.0),
    );
    p.drag(a, &[b], Modifiers::SHIFT, true);
    assert_eq!(p.a.score_notes().len(), 5);
    // An empty one, without it, lets them go.
    let white = Pos2::new(p.size.x - 200.0, p.size.y - ELSEWHERE - 40.0);
    p.drag(
        white,
        &[white + egui::vec2(60.0, 20.0)],
        Modifiers::NONE,
        true,
    );
    assert!(p.a.score_notes().is_empty());
    assert!(!p.a.bus.can_undo(), "choosing is no edit");
}

#[test]
fn dragging_a_note_moves_the_selection_and_says_how_far() {
    let mut p = Pane::open(quartet(), Source::Song);
    let (v, c) = (note(&p.a, "Violins I", 0), note(&p.a, "Cellos", 0));
    p.click(c, Modifiers::NONE);
    p.click(v, Modifiers::SHIFT);
    p.settle();
    let before = p.a.project().clone();
    let (pv, pc) = (get(&p.a, v).pitch, get(&p.a, c).pitch);
    assert_eq!((pv, pc), (67, 48));
    let at = p.head(v).center();
    let half = p.a.score.pane_space * cantus_ui::kit::Style::current().k * 0.5;
    let up = |n: f32| at - egui::vec2(0.0, n * half);
    // Two degrees up from G: B, four semitones; the cello's C goes up by as many.
    p.drag(at, &[up(1.0), up(2.0)], Modifiers::NONE, false);
    assert_eq!((get(&p.a, v).pitch, get(&p.a, c).pitch), (71, 52));
    assert_eq!(sounding(&p.a, v), [71]);
    assert_eq!(sounding(&p.a, c), [52]);
    p.settle();
    p.frame(Modifiers::NONE, vec![]);
    assert!(p.says("+4 semitones"), "{:?}", p.words);
    // The tag is in the white: over no note's head.
    let tag = score_drag::tag_at(&p.ctx).expect("drawn");
    for t in ["Violins I", "Violas"] {
        for i in 0..8 {
            let h = p.head(note(&p.a, t, i));
            assert!(!tag.intersects(h), "{tag:?} over {t} {i} {h:?}");
        }
    }
    // Let go: one step.
    p.frame(
        Modifiers::NONE,
        vec![Event::PointerButton {
            pos: up(2.0),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    p.rest();
    assert_eq!(undo_steps(&mut p.a, &before), 1);
    // Esc puts them back, with no step left; so does bringing them back by hand.
    p.settle();
    p.drag(at, &[up(3.0)], Modifiers::NONE, false);
    assert_eq!(get(&p.a, v).pitch, 72);
    p.key(egui::Key::Escape, Modifiers::NONE);
    assert_eq!(p.a.project().tracks, before.tracks);
    assert!(!p.a.bus.can_undo());
    p.drag(at, &[up(3.0), at], Modifiers::NONE, true);
    assert_eq!(p.a.project().tracks, before.tracks);
    assert!(!p.a.bus.can_undo());
    // Nor does a note go where another cannot follow.
    p.a.score_click(c, false);
    p.a.score_click(v, true);
    p.a.score_transpose(-48);
    p.settle();
    let low = get(&p.a, c).pitch;
    assert_eq!(low, 0);
    let at = p.head(v).center();
    p.drag(
        at,
        &[at + egui::vec2(0.0, 2.0 * half)],
        Modifiers::NONE,
        true,
    );
    assert_eq!((get(&p.a, c).pitch, get(&p.a, v).pitch), (0, 19));
}

#[test]
fn the_bars_are_numbered_over_a_score_scrolled_down() {
    let mut p = Pane::open(quartet(), Source::Song);
    p.size.y = 240.0;
    p.rest();
    assert!(!p.says("Bar"), "its top is in view");
    let sys = p.a.score.pane_cache.as_ref().unwrap().engraved.pages[0].systems[0].clone();
    p.a.score.pane_scroll = 10.0 + (sys.top + 6.0) * p.a.score.pane_space;
    p.rest();
    assert!(p.says("Bar") && p.says("1") && p.says("2"), "{:?}", p.words);
    // The wheel takes it back.
    p.frame(
        Modifiers::NONE,
        vec![
            Event::PointerMoved(p.body.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 4000.0),
                modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move,
            },
        ],
    );
    for _ in 0..60 {
        p.frame(Modifiers::NONE, vec![]);
    }
    assert_eq!(p.a.score.pane_scroll, 0.0);
    assert!(!p.says("Bar"));
}

#[test]
fn no_track_chosen_says_how_and_a_new_score_shows_its_staves_at_once() {
    let mut p = Pane::open(quartet(), Source::Selection);
    p.a.selected_track = None;
    p.a.selected_tracks.clear();
    p.settle();
    assert!(
        p.says("No tracks chosen") && p.says("No track"),
        "{:?}",
        p.words
    );
    assert!(p
        .words
        .iter()
        .any(|w| w.starts_with("Choose one in the arrangement")));
    // An orchestra asked for: until its first picture lands, its names on empty staves —
    // after a moment, so a small one never blinks.
    let mut song = Project::new("Orchestra");
    for i in 0..24 {
        let t = part(&mut song, &format!("Part {i}"), i % 11, 120);
        song.tracks.push(t);
    }
    let mut p = Pane::open(song, Source::Track);
    p.a.score.source = Source::Song;
    p.frame(Modifiers::NONE, vec![]);
    if p.a.score.pane_current {
        return; // Engraved within a frame: nothing to wait for.
    }
    assert!(!p.says("Part 7"), "patient at first");
    p.time += 0.2;
    p.frame(Modifiers::NONE, vec![]);
    p.frame(Modifiers::NONE, vec![]);
    if !p.a.score.pane_current {
        assert!(
            p.says("Part 7") && p.says("Drawing 24 parts…"),
            "{:?}",
            p.words
        );
    }
    p.settle();
    assert_eq!(p.names().len(), 24);
}

/// What the pane shows is kept with its song: a view, so choosing it is nothing to save.
#[test]
fn the_song_keeps_what_its_score_was_left_showing() {
    let (song, strings, _) = foldered();
    let mut p = Pane::open(song, Source::Track);
    let (dirty, revision) = (p.a.bus.is_dirty(), p.a.bus.revision());
    p.hit("mode2");
    p.hit("source");
    p.word("An orchestra's");
    assert_eq!(p.a.bus.is_dirty(), dirty, "not marked as changed");
    assert!(!p.a.bus.can_undo());
    let path = data().join("kept.cantus");
    p.a.save_to_path(&path);
    assert_eq!(p.a.bus.revision(), revision);
    assert_eq!(
        p.a.project().score_view,
        ScoreView::default(),
        "no edit of the song"
    );
    // Another song opens with its own; this one with what it had.
    let mut q = Pane::open(quartet(), Source::Song);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("score_view"));
    q.a.open(&path);
    q.settle();
    assert_eq!(q.a.score.source, Source::Folder(strings));
    assert_eq!(q.a.score.order, cantus_score::conductor::Order::Orchestra);
    assert_eq!(q.names().len(), 3);
}

/// Night, Paper and Slate, at 100, 150 and 200 %, in both languages: the bar, its three
/// menus, the drag's tag and the empty states with every word whole.
#[test]
fn every_word_is_whole_in_every_theme_and_size() {
    let themes = [
        cantus_ui::theme::slate_lapis_night(),
        cantus_ui::theme::slate_lapis_paper(),
        cantus_ui::theme::slate(),
    ];
    for theme in &themes {
        for ppp in [1.0, 1.5, 2.0] {
            for lang in [Locale::En, Locale::Es] {
                let (song, strings, _) = foldered();
                let mut p = Pane::open(song, Source::Folder(strings));
                cantus_ui::theme::apply(theme, &p.ctx);
                cantus_ui::i18n::set_thread_locale(lang);
                p.ppp = ppp;
                p.size = egui::vec2(1344.0, 760.0);
                p.rest();
                for what in ["", "source", "part", "export"] {
                    if !what.is_empty() {
                        p.hit(what);
                    }
                    probe::start();
                    p.frame(Modifiers::NONE, vec![]);
                    let cuts = probe::take();
                    let n = p.words.len();
                    assert!(
                        cuts.is_empty() && n > 8,
                        "{ppp} {lang:?} {what}: {cuts:?} of {n}"
                    );
                    if !what.is_empty() {
                        p.key(egui::Key::Escape, Modifiers::NONE);
                        p.rest();
                    }
                }
                p.a.score.source = Source::Selection;
                p.a.selected_track = None;
                p.a.selected_tracks.clear();
                p.settle();
                probe::start();
                p.frame(Modifiers::NONE, vec![]);
                let cuts = probe::take();
                assert!(cuts.is_empty(), "{ppp} {lang:?} with no track: {cuts:?}");
            }
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
}
