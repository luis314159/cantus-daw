//! r50:desk — *About ▸ With thanks to the community* (the approved board
//! `docs/round50/design/about`): it names only those whom the public COMMUNITY.md names as
//! having asked for something that shipped, word for word; it is in the window of the
//! application as assembled, whole at every interface size and in both languages; a name
//! opens its GitHub page and the last line GitHub's form.

use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::docs::{self, Doc};
use cantus_ui::i18n::{self, Locale};
use cantus_ui::views::about::{self, community, Link};
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};

/// The rows of COMMUNITY.md's *Shipped* table: who, what, version.
fn shipped_in(md: &str) -> Vec<(String, String, String)> {
    let table = md
        .split("## Shipped")
        .nth(1)
        .expect("a Shipped section")
        .split("\n## ")
        .next()
        .unwrap();
    table
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('|') && !l.starts_with("|---") && !l.starts_with("| Who"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 4, "{l}");
            let who = cells[0]
                .strip_prefix("[@")
                .and_then(|w| w.split(']').next())
                .unwrap_or_else(|| panic!("a GitHub name with its link: {l}"));
            assert!(
                cells[0].ends_with(&format!("({})", docs::profile(who))),
                "the link is {who}'s own: {l}"
            );
            (who.into(), cells[1].into(), cells[3].into())
        })
        .collect()
}

#[test]
fn the_band_says_what_community_md_says() {
    i18n::set_thread_locale(Locale::En);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../COMMUNITY.md");
    let md = std::fs::read_to_string(root).unwrap().replace('\r', "");
    let ours: Vec<_> = community::SHIPPED
        .iter()
        .map(|x| (x.who.to_string(), i18n::t(x.what), x.version.to_string()))
        .collect();
    assert_eq!(
        ours,
        shipped_in(&md),
        "views/about_community.rs and COMMUNITY.md's Shipped table name the same people"
    );
    // The reader of the table reads a table.
    let row = "\n## Shipped\n\n| Who | x | y | In |\n|---|---|---|---|\n\
               | [@a](https://github.com/a) | b | c | 1.0.0 |\n\n## On the way\n| [@z](q) | n | o |\n";
    assert_eq!(
        shipped_in(row),
        [("a".to_string(), "b".to_string(), "1.0.0".to_string())]
    );
}

/// The app as it starts, over a folder of its own.
fn assembled(ctx: &egui::Context, dir: &std::path::Path, locale: Locale) -> CantusApp {
    std::fs::write(
        dir.join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    std::env::set_var("CANTUS_DATA_DIR", dir);
    let files = Files::read(dir, Some(locale));
    cantus_ui::design::install_fonts(ctx);
    cantus_ui::design::install_style(ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(ctx, files, None, engine, None, None, None, false);
    app.workflow.start.close();
    app
}

fn texts(out: &egui::FullOutput) -> Vec<(String, Rect, Rect)> {
    fn walk(s: &egui::Shape, clip: Rect, v: &mut Vec<(String, Rect, Rect)>) {
        match s {
            egui::Shape::Text(t) => v.push((
                t.galley.text().to_string(),
                t.galley.rect.translate(t.pos.to_vec2()),
                clip,
            )),
            egui::Shape::Vec(x) => x.iter().for_each(|s| walk(s, clip, v)),
            _ => {}
        }
    }
    let mut v = Vec::new();
    for c in &out.shapes {
        walk(&c.shape, c.clip_rect, &mut v);
    }
    v
}

#[test]
fn it_is_whole_in_the_application_in_both_languages_at_every_size() {
    for (locale, words) in [
        (
            Locale::En,
            [
                "What they asked for, and Cantus now has.",
                "@kurotansan",
                "The notes of one track play another's instrument",
                "beta.25",
                "Missing something? Tell us on GitHub",
            ],
        ),
        (
            Locale::Es,
            [
                "Lo que pidieron y ya está en Cantus.",
                "@kurotansan",
                "Las notas de una pista tocan el instrumento de otra",
                "beta.25",
                "¿Falta algo? Cuéntalo en GitHub",
            ],
        ),
    ] {
        for zoom in [0.75f32, 1.0, 1.5, 2.0] {
            let dir = tempfile::tempdir().unwrap();
            let ctx = egui::Context::default();
            let mut app = assembled(&ctx, dir.path(), locale);
            i18n::set_thread_locale(locale);
            app.show_about = true;
            let mut run = |events: Vec<Event>, t: f64| {
                let mut input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0) / zoom)),
                    time: Some(t),
                    events,
                    ..Default::default()
                };
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(zoom);
                let mut out = ctx.run_ui(input, |ui| {
                    let mut f = eframe::Frame::_new_kittest();
                    eframe::App::ui(&mut app, ui, &mut f);
                });
                out.textures_delta.clear();
                texts(&out)
            };
            let mut t = 0.0;
            let mut shown = Vec::new();
            // Down to the band: the wheel, as a reader does, until its last line is in view.
            for _ in 0..80 {
                t += 0.1;
                let c = Pos2::new(960.0 / zoom, 540.0 / zoom);
                let seen = shown.iter().any(|(w, r, clip): &(String, Rect, Rect)| {
                    w == words[4] && clip.contains_rect(*r)
                });
                if seen {
                    break;
                }
                shown = run(
                    vec![
                        Event::PointerMoved(c),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: vec2(0.0, -40.0),
                            modifiers: Default::default(),
                            phase: egui::TouchPhase::Move,
                        },
                    ],
                    t,
                );
            }
            let at: Vec<Rect> = words
                .iter()
                .map(|w| {
                    let (_, r, clip) = shown
                        .iter()
                        .find(|(s, _, _)| s == w)
                        .unwrap_or_else(|| panic!("{locale:?} {zoom}: no {w:?}"));
                    assert!(
                        clip.expand(1.0).contains_rect(*r),
                        "{locale:?} {zoom}: {w:?} is cut ({r:?} in {clip:?})"
                    );
                    *r
                })
                .collect();
            for i in 0..at.len() {
                for j in i + 1..at.len() {
                    let x = at[i].intersect(at[j]);
                    assert!(
                        !x.is_positive() || x.width().min(x.height()) < 1.0,
                        "{locale:?} {zoom}: {:?} over {:?}",
                        words[i],
                        words[j]
                    );
                }
            }
        }
    }
    i18n::set_thread_locale(Locale::En);
}

#[test]
fn a_name_opens_its_page_and_the_last_line_the_form() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut app = assembled(&ctx, dir.path(), Locale::En);
    app.show_about = true;
    let mut t = 0.0;
    // Only the window's own view, so nothing is opened in this machine's browser.
    let mut run = |events: Vec<Event>| {
        t += 0.3;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 1200.0))),
            time: Some(t),
            events,
            ..Default::default()
        };
        let mut link = None;
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            link = about::show(&mut app, &ctx);
        });
        out.textures_delta.clear();
        (texts(&out), link)
    };
    let wheel = |y: f32| {
        vec![
            Event::PointerMoved(Pos2::new(640.0, 600.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, y),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            },
        ]
    };
    let ask = "Missing something? Tell us on GitHub";
    let mut shown = run(vec![]).0;
    for _ in 0..60 {
        if shown
            .iter()
            .any(|(w, r, clip)| w == ask && clip.contains_rect(*r))
        {
            break;
        }
        shown = run(wheel(-40.0)).0;
    }
    for _ in 0..6 {
        shown = run(vec![]).0; // the wheel's glide ends
    }
    for (words, want) in [
        ("@kurotansan", Link::Profile("kurotansan")),
        (ask, Link::Doc(Doc::RequestFeature)),
    ] {
        let p = shown
            .iter()
            .find(|(w, _, _)| w == words)
            .unwrap_or_else(|| panic!("no {words:?}"))
            .1
            .center();
        let b = |pressed| Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let (_, link) = run(vec![Event::PointerMoved(p), b(true), b(false)]);
        assert_eq!(link, Some(want), "{words}");
    }
    assert_eq!(docs::profile("kurotansan"), "https://github.com/kurotansan");
}
