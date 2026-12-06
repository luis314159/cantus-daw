//! r45:tab-staff — the rhythmic tablature staff's sheet for the owner (ADR 0172's
//! amendment): the Score pane with a guitar part written «Pentagrama + tablatura» (its
//! toolbar showing the choice), a bass written as its tablature alone, in Night and Paper at
//! 100 and 125 %, in Spanish (or English); and the guitar's A4 page as the PDF lays it out,
//! with the PDF itself written beside it (`tools/score/pdf_png.py` turns it into a picture
//! with an independent renderer, pdfium).
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_tab_staff -- <out-dir> [es|en]
//! ```

use cantus_score::layout::{engrave, Format, LayoutOptions, Paper};
use cantus_score::samples::Passage;
use cantus_score::text::TextMeasure;
use cantus_ui::raster::shoot;
use cantus_ui::views::score_paint::{paint, Placement, ScoreInk};
use std::path::{Path, PathBuf};

fn context(dark: bool) -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let theme = if dark {
        cantus_ui::theme::slate_night()
    } else {
        cantus_ui::theme::slate_paper()
    };
    cantus_ui::theme::apply(&theme, &ctx);
    ctx
}

/// A project holding a passage as one clip on one track, each note with its techniques,
/// the track a plucked string (Exemplar's guitar profile) with the passage's score settings.
fn project_of(p: &Passage) -> cantus_core::Project {
    use cantus_core::*;
    let mut pr = Project::new(p.title);
    pr.key = p.key;
    pr.tempo_bpm = p.tempo.bpm_at(0.0);
    pr.time_signature = p.tempo.signature_at(Ticks(0));
    let part = &p.parts[0];
    let mut t = pr.make_track(part.name.clone());
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert(
        cantus_core::play_profile_inst::EXEMPLAR_PROFILE_KEY.into(),
        2.0,
    );
    t.instrument = InstrumentSpec::Native(spec);
    t.score = part.settings.clone();
    let end = part
        .notes
        .iter()
        .map(|n| n.start + n.len)
        .max()
        .unwrap_or(3840);
    let end = pr.tempo_map().bar_end(Ticks(end - 1));
    let mut c = pr.make_clip(p.title, Ticks(0), end);
    for n in &part.notes {
        let mut note = pr.make_note(Ticks(n.start), Ticks(n.len), n.pitch, n.velocity);
        note.tech = part.techs.get(&n.id).copied();
        c.notes.push(note);
    }
    t.clips.push(c);
    pr.tracks.push(t);
    pr
}

/// The Score pane as the application draws it: its toolbar and the part's systems.
fn pane(out: &Path, p: &Passage, lang: &str) {
    for (dark, theme) in [(true, "night"), (false, "paper")] {
        for zoom in [1.0f32, 1.25] {
            let ctx = context(dark);
            let mut app = cantus_ui::CantusApp::from_parts(
                Some(project_of(p)),
                cantus_engine::EngineHandle::dummy(),
                false,
            );
            let t = app.project().tracks[0].id;
            app.selected_track = Some(t);
            app.selected_clip = Some(app.project().tracks[0].clips[0].id);
            let path = out.join(format!(
                "{}-pane-{theme}-{}-{lang}.png",
                p.name,
                (zoom * 100.0) as u32
            ));
            shoot(
                &ctx,
                egui::vec2(1240.0, 430.0),
                zoom,
                3,
                Some(&path),
                |ui| {
                    cantus_ui::views::score_view::show(&mut app, ui);
                },
            );
            println!("{}", path.display());
        }
    }
}

/// The A4 page as the PDF lays it out (black on white), and the PDF itself.
fn page(out: &Path, p: &Passage) {
    let song = cantus_score::build::Song {
        title: p.title.into(),
        composer: "Cantus".into(),
        tempo: &p.tempo,
        key: p.key,
    };
    let score = cantus_score::build::build(&song, &p.parts, None);
    let e = engrave(
        &score,
        &LayoutOptions {
            format: Format::Pages(Paper::A4),
            text: TextMeasure::new(Some(cantus_ui::design::score_faces())),
            header: true,
        },
    );
    let pdf = cantus_score::pdf::write(
        &e,
        &Paper::A4,
        cantus_ui::design::score_faces(),
        &score.title,
        &score.composer,
    )
    .expect("the PDF");
    let pdf_path = out.join(format!("{}-a4.pdf", p.name));
    std::fs::write(&pdf_path, pdf).expect("the PDF written");
    println!("{}", pdf_path.display());
    let list = &e.pages[0].list;
    let space = 5.0;
    let size = egui::vec2(list.width * space, list.height * space);
    let ctx = context(false);
    let path = out.join(format!("{}-a4-layout.png", p.name));
    shoot(&ctx, size, 1.5, 2, Some(&path), |ui| {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, egui::Color32::WHITE);
        let pl = Placement {
            origin: rect.min,
            space,
        };
        let ink = ScoreInk {
            ink: egui::Color32::BLACK,
            selected: egui::Color32::BLACK,
        };
        paint(ui.painter(), list, &pl, &ink, &|_| false, rect);
    });
    println!("{}", path.display());
}

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/shoot-tab-staff".into()),
    );
    let lang = std::env::args().nth(2).unwrap_or_else(|| "es".into());
    let locale = if lang == "en" {
        cantus_ui::i18n::Locale::En
    } else {
        cantus_ui::i18n::Locale::Es
    };
    cantus_ui::i18n::set_locale(locale);
    std::fs::create_dir_all(&out).expect("out dir");
    let guitar = cantus_score::samples::guitar();
    pane(&out, &guitar, &lang);
    pane(&out, &cantus_score::samples::bass_tab(), &lang);
    page(&out, &guitar);
}
