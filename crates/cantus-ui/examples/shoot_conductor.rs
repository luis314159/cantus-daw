//! The conductor's score as the application draws it (round 51, ADR 0202): the Score pane
//! with its bar and menus, reached by the pointer, in the states of the approved design
//! (`docs/round51/conductor/`) — to be laid beside those pictures.
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_conductor -- <out-dir> [option=value]… [state]…
//!   theme=slate,night,paper   scale=1,1.5,2   lang=es,en   (night and paper, 2, es)
//! ```

use cantus_core::arrange::{FolderId, TrackFolder};
use cantus_core::{Color, Project, Ticks, TrackId};
use cantus_score::build::PartSource;
use cantus_score::samples;
use cantus_ui::raster::shoot_events;
use cantus_ui::score_scope::Source;
use cantus_ui::score_select::NoteAt;
use cantus_ui::views::score_bar::drawn_at;
use cantus_ui::views::score_view::{self, Place};
use cantus_ui::CantusApp;
use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::cell::RefCell;

const STRINGS: [u32; 6] = [0xe05a87, 0xe06262, 0xe08a3c, 0xe0b030, 0x9b72de, 0x3fb4d8];

fn colour(v: u32) -> Color {
    Color {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// A name of the song in the language of the picture.
fn named(name: &str) -> String {
    const EN: [(&str, &str); 24] = [
        (
            "Pasaje para cuerdas y piano",
            "Passage for strings and piano",
        ),
        ("Cuerdas y piano", "Strings and piano"),
        ("Maderas", "Woodwinds"),
        ("Metales", "Brass"),
        ("Percusión", "Percussion"),
        ("Violines I", "Violins I"),
        ("Violines II", "Violins II"),
        ("Violonchelos", "Cellos"),
        ("Contrabajos", "Double basses"),
        ("Flautín", "Piccolo"),
        ("Flautas", "Flutes"),
        ("Corno inglés", "English horn"),
        ("Clarinetes", "Clarinets"),
        ("Clarinete bajo", "Bass clarinet"),
        ("Fagotes", "Bassoons"),
        ("Contrafagot", "Contrabassoon"),
        ("Trompas", "Horns"),
        ("Trompetas", "Trumpets"),
        ("Timbales", "Timpani"),
        ("Arpa", "Harp"),
        ("Batería", "Drums"),
        ("Oboes", "Oboes"),
        ("Trombones", "Trombones"),
        ("Tuba", "Tuba"),
    ];
    let english = cantus_ui::i18n::locale() == cantus_ui::i18n::Locale::En;
    let of = EN.iter().find(|x| english && x.0 == name);
    of.map_or(name, |x| x.1).to_owned()
}

/// One track of a sample's part, its eight bars twice.
fn track(p: &mut Project, src: &PartSource, c: u32) -> TrackId {
    let mut t = p.make_track(named(&src.name));
    t.score = src.settings.clone();
    t.color = colour(c);
    let bars = 8 * 4 * 960;
    let mut clip = p.make_clip(named(&src.name), Ticks::ZERO, Ticks(2 * bars));
    for turn in 0..2 {
        for n in &src.notes {
            let at = Ticks(n.start + turn * bars);
            let mut note = p.make_note(at, Ticks(n.len), n.pitch, n.velocity);
            note.tech = src.techs.get(&n.id).copied();
            clip.notes.push(note);
        }
    }
    t.clips.push(clip);
    let id = t.id;
    p.tracks.push(t);
    id
}

fn song() -> Project {
    let strings = samples::ensemble();
    let mut p = Project::new(named("Pasaje para cuerdas y piano"));
    p.key = strings.key;
    p.tempo_bpm = strings.tempo.bpm_at(0.0);
    let folder = |p: &mut Project, name: &str, c: u32| {
        let id = FolderId(p.alloc_id());
        p.folders.push(TrackFolder {
            id,
            name: named(name),
            color: colour(c),
            open: true,
        });
        id
    };
    let of = [
        folder(&mut p, "Cuerdas y piano", STRINGS[0]),
        folder(&mut p, "Maderas", 0x45a8d0),
        folder(&mut p, "Metales", 0xd9b23c),
        folder(&mut p, "Percusión", 0x8f6fd6),
    ];
    for (i, src) in samples::winds().iter().enumerate() {
        let (f, c) = match i {
            0..=7 => (1, 0x45a8d0),
            8..=11 => (2, 0xd9b23c),
            12 => (3, 0x8f6fd6),
            _ => (3, 0x4fb38c),
        };
        track(&mut p, src, c);
        p.tracks.last_mut().unwrap().folder = Some(of[f]);
    }
    for (src, c) in strings.parts.iter().zip(STRINGS) {
        track(&mut p, src, c);
        p.tracks.last_mut().unwrap().folder = Some(of[0]);
    }
    let mut kit = strings.parts[4].clone();
    kit.name = "Batería".into();
    track(&mut p, &kit, 0x808890);
    let kit = p.tracks.last_mut().unwrap();
    kit.folder = Some(of[0]);
    kit.instrument = cantus_core::InstrumentSpec::Pulsus(Default::default());
    p
}

/// What the hand does, a step a frame once the picture is ready.
enum Do {
    /// Click a control of the bar.
    Hit(&'static str),
    Move(Box<dyn Fn(&CantusApp) -> Pos2>),
    Down,
    Wait,
}

/// The screen place of a note's head: `track`, the note's number, after the bar's height.
fn head(a: &CantusApp, name: &str, i: usize) -> Rect {
    let t = a
        .project()
        .tracks
        .iter()
        .find(|t| t.name == named(name))
        .unwrap();
    let c = a.score.pane_cache.as_ref().expect("drawn");
    let id = c
        .names
        .id(t.clips[0].id, t.clips[0].notes[i].id)
        .expect("drawn");
    let items = &c.engraved.pages[0].list.items;
    let b = items
        .iter()
        .find(|i| i.head() == Some(id))
        .unwrap()
        .bounds();
    let k = a.score.pane_space;
    let o = vec2(10.0, 38.0 - a.score.pane_scroll);
    Rect::from_min_max(
        (o + vec2(b[0], b[1]) * k).to_pos2(),
        (o + vec2(b[2], b[3]) * k).to_pos2(),
    )
}

fn choose(a: &mut CantusApp, of: &[(&str, std::ops::Range<usize>)]) {
    let mut notes = Vec::new();
    for (name, r) in of {
        let t = a
            .project()
            .tracks
            .iter()
            .find(|t| t.name == named(name))
            .unwrap();
        let c = &t.clips[0];
        notes.extend(c.notes[r.clone()].iter().map(|n| NoteAt {
            track: t.id,
            clip: c.id,
            note: n.id,
        }));
    }
    a.score.place = Place::Pane;
    a.set_score_notes(notes, None);
}

struct Shot {
    name: &'static str,
    size: Vec2,
    set: fn(&mut CantusApp),
    script: Vec<Do>,
    /// Take the first frames, not the finished picture.
    early: bool,
}

fn select(a: &mut CantusApp, name: &str) {
    let id = a
        .project()
        .tracks
        .iter()
        .find(|t| t.name == named(name))
        .unwrap()
        .id;
    a.select_track(id);
}

fn folder(a: &mut CantusApp, name: &str) {
    let f = a
        .project()
        .folders
        .iter()
        .find(|f| f.name == named(name))
        .unwrap()
        .id;
    a.score.source = Source::Folder(f);
}

fn quintet(a: &mut CantusApp) {
    select(a, "Violines I");
    folder(a, "Cuerdas y piano");
}

fn orchestra(a: &mut CantusApp) {
    select(a, "Flautas");
    a.score.source = Source::Song;
}

fn shots() -> Vec<Shot> {
    let wide = vec2(1344.0, 760.0);
    let shot = |name, size, set, script| Shot {
        name,
        size,
        set,
        script,
        early: false,
    };
    let white = |a: &CantusApp| head(a, "Violines I", 6).left_top() - vec2(14.0, 34.0);
    let end = |a: &CantusApp| {
        pos2(
            head(a, "Violines I", 11).left() - 14.0,
            head(a, "Violas", 20).bottom() + 24.0,
        )
    };
    let lead = |a: &CantusApp| head(a, "Violas", 18).center();
    vec![
        shot(
            "caja",
            wide,
            quintet,
            vec![
                Do::Move(Box::new(white)),
                Do::Down,
                Do::Move(Box::new(end)),
                Do::Wait,
            ],
        ),
        shot(
            "elegidas",
            wide,
            |a| {
                quintet(a);
                choose(
                    a,
                    &[
                        ("Violines I", 6..11),
                        ("Violines II", 4..8),
                        ("Violas", 16..32),
                    ],
                );
            },
            vec![],
        ),
        shot(
            "mover",
            wide,
            |a| {
                quintet(a);
                choose(
                    a,
                    &[
                        ("Violines I", 6..8),
                        ("Violines II", 4..6),
                        ("Violas", 16..20),
                    ],
                );
            },
            vec![
                Do::Move(Box::new(lead)),
                Do::Down,
                Do::Move(Box::new(move |a| lead(a) - vec2(0.0, 7.0))),
                Do::Wait,
            ],
        ),
        shot("cuerdas", wide, quintet, vec![]),
        shot("fuente", wide, quintet, vec![Do::Hit("source")]),
        shot(
            "parte",
            wide,
            |a| {
                quintet(a);
                select(a, "Violas");
            },
            vec![Do::Hit("part")],
        ),
        shot("estrecha", vec2(620.0, 760.0), quintet, vec![]),
        shot(
            "estrecha-menu",
            vec2(620.0, 760.0),
            quintet,
            vec![Do::Hit("source")],
        ),
        shot("orquesta", wide, orchestra, vec![]),
        shot(
            "orquesta-50",
            wide,
            |a| {
                orchestra(a);
                a.score.pane_space = 3.5;
            },
            vec![],
        ),
        shot(
            "orquesta-bajada",
            wide,
            |a| {
                orchestra(a);
                select(a, "Trompetas");
                a.score.pane_scroll = 700.0;
                a.score.follow = false;
            },
            vec![],
        ),
        shot(
            "seleccion-vacia",
            wide,
            |a| {
                a.score.source = Source::Selection;
                a.selected_track = None;
                a.selected_tracks.clear();
            },
            vec![],
        ),
        Shot {
            name: "preparando",
            size: wide,
            set: orchestra,
            script: vec![],
            early: true,
        },
        shot("pista", wide, |a| select(a, "Piano"), vec![]),
        shot("barra-1040", vec2(1040.0, 200.0), quintet, vec![]),
        shot("barra-900", vec2(900.0, 200.0), quintet, vec![]),
        shot("barra-780", vec2(780.0, 200.0), quintet, vec![]),
        shot("barra-470", vec2(470.0, 200.0), quintet, vec![]),
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let given = |what: &str, or: &str| -> Vec<String> {
        let v = args.iter().find_map(|a| a.strip_prefix(what));
        v.unwrap_or(or).split(',').map(str::to_owned).collect()
    };
    let states: Vec<&String> = args.iter().skip(1).filter(|a| !a.contains('=')).collect();
    let (themes, langs) = (given("theme=", "night,paper"), given("lang=", "es"));
    let scales = given("scale=", "2");
    let mut turns = Vec::new();
    for theme in &themes {
        for lang in &langs {
            turns.extend(scales.iter().map(|k| (theme.as_str(), lang.as_str(), k)));
        }
    }
    let out = std::path::PathBuf::from(args.first().map_or("target/shoot-conductor", |a| a));
    std::fs::create_dir_all(&out).expect("the folder");
    for (name, lang, k) in turns {
        let theme = match name {
            "slate" => cantus_ui::theme::slate(),
            "paper" => cantus_ui::theme::slate_lapis_paper(),
            _ => cantus_ui::theme::slate_lapis_night(),
        };
        let ppp: f32 = k.parse().expect("a scale");
        cantus_ui::i18n::set_thread_locale(match lang {
            "en" => cantus_ui::i18n::Locale::En,
            _ => cantus_ui::i18n::Locale::Es,
        });
        for mut s in shots() {
            if !states.is_empty() && !states.iter().any(|a| *a == s.name) {
                continue;
            }
            let ctx = egui::Context::default();
            cantus_ui::font_fallback::enable_music();
            cantus_ui::design::install_fonts(&ctx);
            cantus_ui::design::install_style(&ctx);
            cantus_ui::theme::apply(&theme, &ctx);
            let mut a =
                CantusApp::from_parts(Some(song()), cantus_engine::EngineHandle::dummy(), false);
            (s.set)(&mut a);
            a.engine.seek(Ticks(2400));
            let a = RefCell::new(a);
            let path = out.join(format!("{}-{name}-{lang}-{}.png", s.name, ppp * 100.0));
            let mut at = Pos2::ZERO;
            s.script.reverse();
            let button = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let mut up = false;
            shoot_events(
                &ctx,
                s.size,
                ppp,
                if s.early { 14 } else { 90 },
                Some(&path),
                |i, ctx| {
                    let a = a.borrow();
                    if !s.early {
                        std::thread::sleep(std::time::Duration::from_millis(
                            if a.score.pane_current { 2 } else { 60 },
                        ));
                    }
                    if up {
                        up = false;
                        return vec![button(at, false)];
                    }
                    let ready = a.score.pane_current && a.score.pane_cache.is_some();
                    if i < 4 || !ready {
                        return vec![];
                    }
                    match s.script.pop() {
                        Some(Do::Hit(what)) => {
                            at = drawn_at(ctx, Place::Pane, what)
                                .expect("in the bar")
                                .center();
                            up = true;
                            vec![Event::PointerMoved(at), button(at, true)]
                        }
                        Some(Do::Move(to)) => {
                            at = to(&a);
                            vec![Event::PointerMoved(at)]
                        }
                        Some(Do::Down) => vec![button(at, true)],
                        Some(Do::Wait) | None => vec![],
                    }
                },
                |ui| score_view::show(&mut a.borrow_mut(), ui),
            );
            println!("{}", path.display());
        }
    }
}
