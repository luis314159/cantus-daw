//! **A piece baked**, Tympanum's own freeze (round 43, BACKLOG §4c.3): the physical voice
//! records itself once, and from then on that piece costs what a sample costs while the
//! pieces still being sculpted go on being computed.
//!
//! It is the instrument's, not the arrangement's. Cantus can freeze a track (ADR 0064), but
//! that takes the whole instrument with it — every piece at once, the kit no longer playable
//! — and it is not there at all when Tympanum plays inside another host. A kit where the kick
//! is finished and the snare is not should pay for the snare alone.
//!
//! The project holds the text key [`BAKE_KEY`]: the indices of the baked pieces
//! (`PieceDef::index`), ascending, comma-separated (`bake = "1,3"`; absent: none). So an
//! older song opens with nothing baked, and setting a piece is one [`Command::
//! SetInstrumentText`] — its own exact inverse, one undo step.
//!
//! **What is not stored is the audio.** A bake is made of the model's own physics and is
//! deterministic, so it is the same bits whenever it is made: the engine bakes a piece in the
//! background when a song that asks for it opens (seconds, once), and the audio never enters
//! the project file. A cache beside the freezes (ADR 0050) would only make that instant, and
//! is in §4c.3 as exactly that: a speed, never a meaning.

use crate::command::Command;
use crate::model::{Project, TrackId};
use crate::NativeSpec;

/// The text key: the baked pieces' indices, or absent.
pub const BAKE_KEY: &str = "bake";

/// The pieces a spec says are baked: their [`crate::inst::tympanum::kit::PieceDef::index`],
/// ascending and without repeats. Anything unreadable in the key is ignored rather than
/// refused — a song written by a later Cantus still opens, with the pieces it can read.
pub fn baked(spec: &NativeSpec) -> Vec<u16> {
    let mut v: Vec<u16> = spec
        .text(BAKE_KEY)
        .unwrap_or_default()
        .split(',')
        .filter_map(|x| x.trim().parse::<u16>().ok())
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Whether this piece is baked.
pub fn is_baked(spec: &NativeSpec, piece: u16) -> bool {
    baked(spec).contains(&piece)
}

/// What the key holds for a set of pieces (`None`: none of them — the key absent).
pub fn text(pieces: &[u16]) -> Option<String> {
    let mut v = pieces.to_vec();
    v.sort_unstable();
    v.dedup();
    if v.is_empty() {
        return None;
    }
    Some(v.iter().map(u16::to_string).collect::<Vec<_>>().join(","))
}

/// The command that bakes `piece` or gives it back its live voice: one `SetInstrumentText`,
/// one undo step, its own inverse. `None`: not a Tympanum, or already so.
pub fn set_baked(project: &Project, track: TrackId, piece: u16, on: bool) -> Option<Command> {
    let n = project.track(track)?.instrument.native()?;
    if n.kind != crate::InstrumentKind::AcousticDrums {
        return None;
    }
    let mut now = baked(n);
    match (on, now.iter().position(|&p| p == piece)) {
        (true, None) => now.push(piece),
        (false, Some(i)) => {
            now.remove(i);
        }
        // Already what is being asked for: no command, so no undo step either.
        _ => return None,
    }
    Some(Command::SetInstrumentText {
        track,
        key: BAKE_KEY.into(),
        text: text(&now),
    })
}

/// Give every piece its live voice back: one command, or `None` when none is baked. What an
/// edit does by default — the owner is sculpting, so the sound follows the hand (§4c.3's
/// first policy), and what a kit's *Bake all* undoes.
pub fn clear(project: &Project, track: TrackId) -> Option<Command> {
    let n = project.track(track)?.instrument.native()?;
    if n.kind != crate::InstrumentKind::AcousticDrums || baked(n).is_empty() {
        return None;
    }
    Some(Command::SetInstrumentText {
        track,
        key: BAKE_KEY.into(),
        text: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InstrumentKind, InstrumentSpec};

    fn spec(of: Option<&str>) -> NativeSpec {
        let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
        if let Some(x) = of {
            s.set_text(BAKE_KEY, Some(x.into())).unwrap();
        }
        s
    }

    /// Nothing is baked unless the key says so, and what it says is read in order, without
    /// repeats — and a key a later Cantus wrote does not stop a song from opening.
    #[test]
    fn the_key_names_the_baked_pieces_and_nothing_else() {
        assert!(baked(&spec(None)).is_empty());
        assert_eq!(baked(&spec(Some("3,1,1"))), vec![1, 3]);
        assert_eq!(baked(&spec(Some(" 2 , 5 "))), vec![2, 5]);
        assert_eq!(baked(&spec(Some("1,kick,7"))), vec![1, 7]);
        assert!(baked(&spec(Some("kick"))).is_empty());
        assert!(is_baked(&spec(Some("1,3")), 3));
        assert!(!is_baked(&spec(Some("1,3")), 2));
        assert_eq!(text(&[3, 1, 3]).as_deref(), Some("1,3"));
        assert_eq!(text(&[]), None);
    }

    /// One piece at a time, one command each, and nothing when it is already so — so an undo
    /// step is only ever made where something changed.
    #[test]
    fn baking_a_piece_is_one_command_and_its_own_inverse() {
        let mut p = Project::new("t");
        let mut t = p.make_track("Drums");
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
        let id = t.id;
        p.tracks.push(t);
        assert!(set_baked(&p, id, 1, false).is_none(), "already live");
        assert!(clear(&p, id).is_none(), "nothing is baked");
        match set_baked(&p, id, 1, true) {
            Some(Command::SetInstrumentText { key, text, .. }) => {
                assert_eq!(key, BAKE_KEY);
                assert_eq!(text.as_deref(), Some("1"));
            }
            other => panic!("{other:?}"),
        }
        // With two baked, taking one back leaves the other and clearing takes both.
        let t = p.tracks[0].instrument.native_mut().unwrap();
        t.set_text(BAKE_KEY, Some("1,3".into())).unwrap();
        assert!(set_baked(&p, id, 3, true).is_none(), "already baked");
        match set_baked(&p, id, 3, false) {
            Some(Command::SetInstrumentText { text, .. }) => {
                assert_eq!(text.as_deref(), Some("1"))
            }
            other => panic!("{other:?}"),
        }
        match clear(&p, id) {
            Some(Command::SetInstrumentText { text, .. }) => assert_eq!(text, None),
            other => panic!("{other:?}"),
        }
    }

    /// Not a Tympanum: no command at all (the key means nothing there).
    #[test]
    fn only_a_drum_kit_can_bake_a_piece() {
        let mut p = Project::new("t");
        let mut t = p.make_track("Synth");
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Analog));
        let id = t.id;
        p.tracks.push(t);
        assert!(set_baked(&p, id, 1, true).is_none());
        assert!(clear(&p, id).is_none());
    }
}
