//! r51: a Spanish readout writes its decimals with the point, as every other number of the
//! app («−2.5 dB», «2.5 compases», «1.9 s»): what the window paints through
//! `CantusApp::assemble`, what the source formats and what the Spanish lines say.

mod paths_rig;

#[path = "../examples/shots_common/board5.rs"]
mod board5;

use cantus_core::Ticks;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::views::workspace::Pane;
use paths_rig::*;
use std::path::{Path, PathBuf};

/// The places of `s` where a comma stands between two digits.
fn commas(s: &str) -> usize {
    let c: Vec<char> = s.chars().collect();
    c.windows(3)
        .filter(|w| w[0].is_ascii_digit() && w[1] == ',' && w[2].is_ascii_digit())
        .count()
}

fn bar(n: f64) -> Ticks {
    Ticks((Ticks::beats(4).0 as f64 * n).round() as i64)
}

/// No text of the last frame has a decimal comma, and one of them says `want`.
fn says(r: &Rig, what: &str, want: &str) {
    let bad: Vec<&str> = r
        .texts
        .iter()
        .map(|t| t.text.as_str())
        .filter(|t| commas(t) > 0)
        .collect();
    assert!(bad.is_empty(), "{what}: {bad:?}");
    let all: Vec<&str> = r.texts.iter().map(|t| t.text.as_str()).collect();
    assert!(all.iter().any(|t| t.contains(want)), "{what}: {all:?}");
}

/// A clip's gain, a length of bars in the status line, and *Make…*'s panel.
#[test]
fn what_the_window_paints_in_spanish_has_no_decimal_comma() {
    let tmp = tempfile::tempdir().unwrap();
    let songs = tmp.path().join("song");
    std::fs::create_dir_all(&songs).unwrap();
    // The board's song (a comp at −2.5 dB) and one of its takes, plain, on a track of its own.
    let mut song = board5::board(&songs);
    let take = song.audio_pool[0].id;
    let mut plain = song.make_track("Voz sola");
    let clip = song.make_audio_clip("Voz sola", take, bar(2.0), bar(6.5));
    plain.clips.push(clip);
    let voice = plain.id;
    song.tracks.push(plain);
    let mut r = Rig::in_dir(tmp.path(), Some(song));
    set_thread_locale(Locale::Es);
    r.app.workspace.toggle_maximise(Pane::Arrangement);
    r.app.arrangement.px_per_beat = 18.5;
    r.idle(4);
    says(&r, "the arrangement", "\u{2212}2.5 dB");

    r.app.set_time_selection(bar(2.0), bar(4.5));
    assert!(r.app.insert_time());
    // (Off the window: a control's hint stands where the status line speaks.)
    r.hover(egui::pos2(-50.0, -50.0));
    r.idle(2);
    says(&r, "time inserted", "2.5 compases");
    r.app.undo();

    // *Make… riser* of a take's bar and a half: 120 BPM, three seconds.
    r.app.select_track(voice);
    r.app.set_time_selection(bar(2.25), bar(3.75));
    r.app.last_selection = cantus_ui::clipboard::SelKind::Time;
    r.app.make_riser();
    r.idle(4);
    let open = cantus_ui::views::clip_make_panel::editing().is_some();
    assert!(open, "the panel is open");
    says(&r, "Make\u{2026}", "3.0 s");
    set_thread_locale(Locale::En);
}

fn files(dir: &Path, ends: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ends, out);
        } else if p.to_string_lossy().ends_with(ends) {
            out.push(p);
        }
    }
}

/// Nothing in the source turns a point into a comma (reading a typed comma as a point is
/// another thing, and stays).
#[test]
fn no_code_writes_a_decimal_comma() {
    let mut all = Vec::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    files(&src, ".rs", &mut all);
    assert!(all.len() > 100, "{} files", all.len());
    let mut bad = Vec::new();
    for f in &all {
        let text = std::fs::read_to_string(f).unwrap();
        let dense: String = text.split_whitespace().collect();
        for from in ["'.'", "\".\""] {
            for to in ["','", "\",\""] {
                for call in ["replace", "replacen"] {
                    if dense.contains(&format!("{call}({from},{to}")) {
                        bad.push(f.clone());
                    }
                }
            }
        }
        if dense.split("replace_range(").skip(1).any(|rest| {
            rest.chars()
                .take(80)
                .collect::<String>()
                .contains(",\",\")")
        }) {
            bad.push(f.clone());
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// The Spanish lines that are readouts — a value in braces or facts parted by dots, not
/// sentences — in every area of the interface. (The units' own lines, `locales/fx` and
/// `locales/inst`, are their builders'; a sentence of prose may keep its comma.)
#[test]
fn a_spanish_readout_line_has_no_decimal_comma() {
    let mut all = Vec::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales/areas");
    files(&dir, ".es.txt", &mut all);
    assert!(all.len() > 20, "{} files", all.len());
    let mut bad = Vec::new();
    for f in &all {
        for line in std::fs::read_to_string(f).unwrap().lines() {
            let Some((key, said)) = line.split_once(" = ") else {
                continue;
            };
            let readout = said.contains('{') || said.contains('\u{b7}');
            let prose = said.contains(". ") || said.ends_with('.');
            if !key.starts_with('#') && readout && !prose && commas(said) > 0 {
                bad.push(line.to_string());
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
