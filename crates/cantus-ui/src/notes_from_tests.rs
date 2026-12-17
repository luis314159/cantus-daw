//! Round 50, ADR 0191: what the lists offer and why not, and the notes a track receives as
//! clips — at their place and pitch, through a chain of tracks and their note effects.

use super::*;
use cantus_core::notefx::{NoteEffect, NoteFxType};

fn song(names: &[&str]) -> (Project, Vec<TrackId>) {
    let mut p = Project::new("layers");
    let mut ids = Vec::new();
    for name in names {
        let t = p.make_track(*name);
        ids.push(t.id);
        p.tracks.push(t);
    }
    (p, ids)
}

/// A clip of two notes a beat long from beat `at`.
fn phrase(p: &mut Project, track: TrackId, at: i64) {
    let mut c = p.make_clip("phrase", Ticks::beats(at), Ticks::beats(4));
    for (beat, pitch) in [(0, 60), (2, 64)] {
        c.notes
            .push(p.make_note(Ticks::beats(beat), Ticks::beats(1), pitch, 100));
    }
    p.track_mut(track).unwrap().clips.push(c);
}

fn take(p: &mut Project, track: TrackId, from: NotesFrom) {
    Command::SetTrackNotesFrom {
        track,
        from: Some(from),
    }
    .apply(p)
    .unwrap();
}

/// Where each note is heard, and its pitch.
fn heard(clips: &[Clip]) -> Vec<(i64, u8)> {
    let mut v: Vec<(i64, u8)> = (clips.iter())
        .flat_map(|c| (c.notes.iter()).map(|n| ((c.start + n.start - c.offset).0, n.pitch)))
        .collect();
    v.sort_unstable();
    v
}

fn received(p: &Project, track: TrackId) -> Vec<Clip> {
    let mut next = p.next_id;
    received_clips(p, track, &mut || {
        next += 1;
        next
    })
}

#[test]
fn the_list_greys_a_track_that_would_make_a_loop_and_says_why() {
    crate::i18n::set_thread_locale(crate::i18n::Locale::En);
    let (mut p, t) = song(&["Chords", "Strings", "Pad", "Bass"]);
    take(&mut p, t[1], NotesFrom::of(t[0]));
    take(&mut p, t[2], NotesFrom::of(t[1]));
    let rows = candidates(&p, t[1]);
    let row = |id: TrackId| rows.iter().find(|r| r.id == id).unwrap();
    assert_eq!(rows.len(), 3, "itself is not offered");
    assert!(row(t[0]).enabled && row(t[3]).enabled);
    assert!(!row(t[2]).enabled);
    assert_eq!(row(t[2]).note, "already takes from Strings");
    // Two tracks away: named by the one next to it.
    let far = candidates(&p, t[0]);
    let pad = far.iter().find(|r| r.id == t[2]).unwrap();
    assert!(!pad.enabled);
    assert_eq!(pad.note, "already takes from Strings");
}

#[test]
fn received_notes_are_written_where_and_as_they_are_heard() {
    let (mut p, t) = song(&["Chords", "Strings", "Pad"]);
    phrase(&mut p, t[0], 4);
    let mut from = NotesFrom::of(t[0]);
    from.transpose = 12;
    take(&mut p, t[1], from);
    take(&mut p, t[2], NotesFrom::of(t[1]));
    let b = |n: i64| Ticks::beats(n).0;
    assert_eq!(heard(&received(&p, t[1])), [(b(4), 72), (b(6), 76)]);
    // The one below hears what the middle one plays: its own notes and the ones it takes.
    phrase(&mut p, t[1], 8);
    assert_eq!(
        heard(&received(&p, t[2])),
        [(b(4), 72), (b(6), 76), (b(8), 60), (b(10), 64)]
    );
    // Its source muted, it plays on; a muted clip gives nothing.
    p.track_mut(t[0]).unwrap().muted = true;
    assert_eq!(received(&p, t[1]).len(), 1);
    p.track_mut(t[0]).unwrap().clips[0].muted = true;
    assert!(received(&p, t[1]).is_empty());
}

#[test]
fn a_source_s_note_effects_are_in_what_is_taken_after_them_only() {
    let (mut p, t) = song(&["Chords", "Strings"]);
    phrase(&mut p, t[0], 0);
    let fx = NoteEffect::new(cantus_core::NoteFxId(p.next_id), NoteFxType::Chord);
    p.next_id += 1;
    p.track_mut(t[0]).unwrap().note_fx.push(fx);
    take(&mut p, t[1], NotesFrom::of(t[0]));
    let played = heard(&received(&p, t[1]));
    assert!(played.len() > 2, "a chord's notes: {played:?}");
    let written = NotesFrom {
        tap: NoteTap::Written,
        ..NotesFrom::of(t[0])
    };
    take(&mut p, t[1], written);
    assert_eq!(heard(&received(&p, t[1])).len(), 2);
}

#[test]
fn a_file_with_no_place_for_the_link_gets_the_notes() {
    let (mut p, t) = song(&["Chords", "Strings", "Bass"]);
    phrase(&mut p, t[0], 0);
    assert!(matches!(written(&p), std::borrow::Cow::Borrowed(_)));
    take(&mut p, t[1], NotesFrom::of(t[0]));
    let w = written(&p);
    let s = w.track(t[1]).unwrap();
    assert!(s.notes_from.is_none());
    assert_eq!(heard(&s.clips), heard(&p.track(t[0]).unwrap().clips));
    assert_eq!(w.track(t[2]), p.track(t[2]));
}

#[test]
fn the_keys_reach_a_track_through_the_ones_above_it() {
    let (mut p, t) = song(&["Chords", "Strings", "Pad", "Bass"]);
    take(&mut p, t[1], NotesFrom::of(t[0]));
    take(&mut p, t[2], NotesFrom::of(t[1]));
    assert!(hear_the_keys(&p, t[2], &[t[0]]));
    assert!(hear_the_keys(&p, t[1], &[t[0], t[1]]));
    assert!(!hear_the_keys(&p, t[0], &[t[0], t[1]]));
    assert!(!hear_the_keys(&p, t[1], &[t[1], t[3]]));
}

/// What plays only when it is launched is not written into the arrangement, and that is said:
/// "nothing to write" beside a column full of clips told nobody why.
#[test]
fn clips_in_the_session_are_not_written_and_it_says_so() {
    use cantus_core::session::{Scene, SessionClip, Slot};
    let (mut p, t) = song(&["Chords", "Strings"]);
    take(&mut p, t[1], NotesFrom::of(t[0]));
    assert_eq!(can_write(&p, t[1]), Err("notes_from.write.empty"));
    let scene = cantus_core::session::SceneId(p.alloc_id());
    p.session.scenes.push(Scene::new(scene, ""));
    let mut c = p.make_clip("loop", Ticks::ZERO, Ticks::beats(4));
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks::beats(1), 60, 100));
    p.track_mut(t[0]).unwrap().slots.push(Slot {
        scene,
        clip: Some(SessionClip::new(c)),
        stop: true,
    });
    assert_eq!(can_write(&p, t[1]), Err("notes_from.write.session"));
    assert_eq!(before_bounce(&p, t[1]), Ok(false), "a bounce has none");
    for l in crate::i18n::Locale::ALL {
        crate::i18n::set_thread_locale(l);
        assert!(!crate::i18n::t("notes_from.write.session").starts_with("notes_from"));
    }
    // With something in the arrangement too, that is written.
    phrase(&mut p, t[0], 4);
    assert_eq!(can_write(&p, t[1]), Ok(()));
    assert_eq!(received(&p, t[1]).len(), 1);
}
