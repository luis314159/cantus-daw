//! Round 51 (integration): a take lane is too short for a clip's strip, so a take's name is
//! written over its content; when the take's file is missing, the content writes «MISSING»
//! and the file's name there too. The two never overlap: the name owns the start of the
//! line and the missing file's words begin after it (`shoot_rec` showed them garbled one
//! over the other).
//!
//! Reached as a user reaches it: `CantusApp::assemble` (the paths rig), an audio track with
//! three recorded takes whose files are gone, its take lanes open, a take chosen.

mod paths_rig;

use cantus_core::audio::AudioSource;
use cantus_core::{AudioSourceId, Command, Ticks};
use paths_rig::*;

fn bars(n: i64) -> Ticks {
    Ticks::beats(4 * n)
}

#[test]
fn a_take_s_name_and_its_missing_file_never_write_over_each_other() {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut r = Rig::new(cantus_ui::starter_project());
    r.idle(2);
    r.app.add_audio_track();
    let track = r.app.selected_track.expect("the audio track");
    let mut takes = Vec::new();
    for k in 1..=3u8 {
        let id = AudioSourceId(r.app.bus.alloc_id());
        r.app.exec(Command::InsertAudioSource {
            source: AudioSource {
                id,
                name: format!("Lead vocal take {k}"),
                path: format!("C:/nowhere/Audio/Lead vocal take {k}.wav"),
                sample_rate: 48_000,
                channels: 1,
                frames: 48_000 * 10,
                sha256: None,
                recorded: true,
            },
        });
        let mut clip = r
            .app
            .bus
            .new_clip(format!("Lead vocal \u{b7} Take {k}"), bars(1), bars(4));
        clip.audio = Some(cantus_core::AudioRegion::of(id));
        clip.lane = k;
        takes.push(clip.id);
        r.app.exec(Command::InsertClip {
            track,
            clip: Box::new(clip),
        });
    }
    r.app.comp_swipe(track, 1, bars(1), bars(3));
    r.app.exec(Command::SetTrackTakesOpen {
        id: track,
        open: true,
    });
    r.app.arrangement.px_per_beat = 30.0;
    r.app.arrangement.scroll_beats = 0.0;
    // Each take chosen in turn: a chosen clip always says its name.
    let missing = cantus_ui::i18n::t("audioclips.missing");
    let mut seen_pairs = 0;
    for (k, clip) in takes.iter().enumerate() {
        r.app.select_clip(track, *clip);
        r.idle(6);
        let name = format!("Lead vocal \u{b7} Take {}", k + 1);
        let file = format!("Lead vocal take {}.wav", k + 1);
        let at = |t: &str| {
            r.texts
                .iter()
                .filter(|p| p.text == t)
                .map(|p| p.seen)
                .collect::<Vec<_>>()
        };
        let names = at(&name);
        assert!(!names.is_empty(), "{name} is written: {:?}", texts(&r));
        let theirs: Vec<egui::Rect> = r
            .texts
            .iter()
            .filter(|p| p.text == missing || p.text.starts_with(&file[..file.len() - 4]))
            .map(|p| p.seen)
            .filter(|w| {
                names
                    .iter()
                    .any(|n| (w.center().y - n.center().y).abs() < 8.0)
            })
            .collect();
        assert!(
            !theirs.is_empty(),
            "the missing file says so on the take's line: {:?}",
            texts(&r)
        );
        for n in &names {
            for w in &theirs {
                let both = n.intersect(*w);
                assert!(
                    both.width() <= 0.5 || both.height() <= 0.5,
                    "«{name}» {n:?} and the missing file's words {w:?} overlap"
                );
                seen_pairs += 1;
            }
        }
    }
    assert!(seen_pairs >= 3, "every take was looked at");
}

fn texts(r: &Rig) -> Vec<(String, egui::Rect)> {
    r.texts.iter().map(|p| (p.text.clone(), p.seen)).collect()
}
