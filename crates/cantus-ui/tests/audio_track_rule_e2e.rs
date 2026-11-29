//! Round 43, `polish` (the second sweep): a loop dropped on the arrangement, a bounce or a
//! stem makes a track with no input, its clips audio and the default synth. Its header said
//! *Audio · loop* while the inspector showed the synth's oscillators and filter, and a
//! double-click on it opened a synth nobody plays. Now one rule
//! (`record_session::is_audio_track`) names it in both places: the inspector shows its
//! audio clip, not an instrument.
//!
//! Through `CantusApp::assemble` (`paths_rig`), with a WAV dropped from the system as a user
//! drops one.

mod paths_rig;

use cantus_ui::i18n::t;
use egui::Vec2;
use paths_rig::*;

fn wav(path: &std::path::Path) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..48_000usize {
        let v = ((i % 200) as f32 / 200.0 - 0.5) * 8000.0;
        w.write_sample(v as i16).unwrap();
        w.write_sample(v as i16).unwrap();
    }
    w.finalize().unwrap();
}

#[test]
fn a_dropped_loops_track_is_audio_in_its_header_and_in_the_inspector() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Perc loop.wav");
    wav(&file);
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.idle(4);
    let before = r.app.project().tracks.len();
    let hint = t("arrange.drop_hint");
    let at = r
        .texts
        .iter()
        .find(|x| x.text == hint)
        .map(|x| x.rect.center())
        .expect("the arrangement's empty lanes say a file may be dropped there");
    r.drop_files(at, std::slice::from_ref(&file));
    r.idle(6);
    let p = r.app.project();
    assert_eq!(p.tracks.len(), before + 1, "the drop made a track");
    let tr = p.tracks.last().unwrap().clone();
    assert!(tr.input.is_none(), "a dropped loop takes no input");
    assert!(
        !tr.clips.is_empty() && tr.clips.iter().all(|c| c.audio.is_some()),
        "its clip is audio"
    );
    assert!(
        cantus_ui::record_session::is_audio_track(&tr),
        "an audio track"
    );

    // The header names it so.
    let audio = t("arrange.kind.audio");
    assert!(
        r.texts
            .iter()
            .any(|x| x.text.starts_with(audio.as_ref() as &str)),
        "the header says {audio:?}"
    );

    // The inspector shows its audio clip, not a synth's oscillators.
    r.app.selected_track = Some(tr.id);
    r.app.selected_clip = None;
    r.idle(6);
    let words: Vec<&str> = r.texts.iter().map(|x| x.text.as_str()).collect();
    assert!(
        !words.contains(&(t("inspector.oscillators").as_ref() as &str)),
        "no synth in an audio track's inspector: {words:?}"
    );
    assert!(
        words.contains(&(t("audioclips.inspector.band").as_ref() as &str)),
        "its audio clip's section: {words:?}"
    );

    // A double-click on its header shows the inspector, never a synth's window.
    r.app.open_track_instrument(tr.id);
    r.idle(3);
    assert!(
        !r.app.instrument_window_open(tr.id),
        "no synth's window opened for an audio track"
    );
}
