//! r45:roll — the strum tool (ADR 0170): a chord becomes a down or up strum — its notes
//! spread between the strings in time, the first string accented, a seeded humanise — and a
//! rhythm painted from a strip of strokes (↓ ↑, a muted chuck ✕, a rest) repeats the chord in
//! that rhythm, as a guitarist thinks it. Pure functions over notes: the view turns their
//! result into one `Batch` of `SetNotes`/`InsertNotes` and `SetNoteTech` — one undo step.

use cantus_core::model::{Note, NoteId};
use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::time::Ticks;

/// How a strum is played.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Strum {
    pub dir: Bow,
    /// The time between two strings, ms (a fast strum ~8, a slow arpeggiated one 40).
    pub spread_ms: f32,
    /// How much louder the first string is than the last, 0…1 (velocity points ×40).
    pub accent: f32,
    /// A seeded spread of each string's time and level, 0…1 (±30 % of the spread, ±8).
    pub humanise: f32,
}

impl Default for Strum {
    fn default() -> Strum {
        Strum {
            dir: Bow::Down,
            spread_ms: 12.0,
            accent: 0.3,
            humanise: 0.2,
        }
    }
}

/// One stroke of a rhythm strip.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Stroke {
    Down,
    Up,
    /// A muted chuck: every string a dead note, down.
    Chuck,
    Rest,
}

impl Stroke {
    pub const ALL: [Stroke; 4] = [Stroke::Down, Stroke::Up, Stroke::Chuck, Stroke::Rest];
    /// The glyph the strip shows.
    pub fn glyph(self) -> &'static str {
        match self {
            Stroke::Down => "↓",
            Stroke::Up => "↑",
            // × (U+00D7): the interface's faces have it; ✕ (U+2715) they draw as "?".
            Stroke::Chuck => "×",
            Stroke::Rest => "·",
        }
    }
    /// Read a strip written as text: `D` `U` `X` `-` (or the arrows themselves).
    pub fn parse(text: &str) -> Vec<Stroke> {
        text.chars()
            .filter_map(|c| match c {
                'D' | 'd' | '↓' => Some(Stroke::Down),
                'U' | 'u' | '↑' => Some(Stroke::Up),
                'X' | 'x' | '✕' | '×' => Some(Stroke::Chuck),
                '-' | '.' | '·' | '_' => Some(Stroke::Rest),
                _ => None,
            })
            .collect()
    }
}

/// A small deterministic generator (the same strum on every machine).
fn jitter(seed: u64, k: u64) -> f32 {
    let mut x = seed ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    (x >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
}

/// The chord strummed: its notes ordered by the strings a guitarist's pick meets them in (a
/// down strum from the lowest pitch, an up strum from the highest), each started `spread`
/// later than the one before, the first accented, the direction and the string (6 the lowest
/// of six, as MusicXML counts) in its techniques — every other technique it held kept. The
/// notes keep their ids; `ticks_per_ms` converts the spread at the song's tempo.
pub fn strum(chord: &[Note], s: &Strum, ticks_per_ms: f64) -> Vec<Note> {
    let mut order: Vec<&Note> = chord.iter().collect();
    order.sort_by_key(|n| (n.pitch, n.id));
    let count = order.len();
    // The strings, by pitch from the lowest note (before an up strum reverses the order).
    let strings = voice_strings(&order.iter().map(|n| n.pitch).collect::<Vec<_>>());
    if s.dir == Bow::Up {
        order.reverse();
    }
    let start = chord.iter().map(|n| n.start).min().unwrap_or(Ticks::ZERO);
    let seed = chord.iter().fold(0u64, |h, n| h.rotate_left(7) ^ n.id.0);
    order
        .into_iter()
        .enumerate()
        .map(|(i, n)| {
            let mut m = n.clone();
            let human = s.humanise.clamp(0.0, 1.0);
            let t = i as f64
                * s.spread_ms as f64
                * (1.0 + 0.3 * human as f64 * jitter(seed, i as u64) as f64);
            let at = start + Ticks((t * ticks_per_ms).round().max(0.0) as i64);
            let end = n.end().max(at + Ticks(1));
            m.start = at;
            m.length = end - at;
            let fall = if count > 1 {
                s.accent.clamp(0.0, 1.0) * 40.0 * (i as f32 / (count - 1) as f32)
            } else {
                0.0
            };
            let wobble = 8.0 * human * jitter(seed, 1000 + i as u64);
            m.velocity = (n.velocity as f32 - fall + wobble)
                .round()
                .clamp(1.0, 127.0) as u8;
            let mut tq = n.tech.unwrap_or(NoteTech::EMPTY);
            tq.dir = Some(s.dir);
            let by_pitch = if s.dir == Bow::Down { i } else { count - 1 - i };
            tq.string = strings.get(by_pitch).copied().flatten();
            m.tech = tq.non_empty();
            m
        })
        .collect()
}

/// A guitar's open strings in standard tuning, the lowest first (E2 A2 D3 G3 B3 E4).
const OPEN: [u8; 6] = [40, 45, 50, 55, 59, 64];

/// The strings a chord's notes (ascending pitches) are played on, as a guitarist voices it:
/// each note on the next string up whose open pitch is at or below it with the lowest fret,
/// leaving a string for every note above it. MusicXML's numbering: 1 the highest string, so the
/// lowest open string is 6. `None` for a note no string reaches, and for a chord of more than
/// six notes.
pub fn voice_strings(pitches: &[u8]) -> Vec<Option<u8>> {
    let n = pitches.len();
    if n > OPEN.len() {
        return vec![None; n];
    }
    let mut next = 0usize; // the lowest string index still free (0: the low E)
    pitches
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let last = OPEN.len() - (n - i); // leave a string for each note above
            let pick = (next..=last)
                .filter(|&j| OPEN[j] <= p)
                .min_by_key(|&j| p - OPEN[j]);
            match pick {
                Some(j) => {
                    next = j + 1;
                    Some((OPEN.len() - j) as u8)
                }
                None => {
                    next = (next + 1).min(OPEN.len());
                    None
                }
            }
        })
        .collect()
}

/// The chord repeated in the strip's rhythm from `from` to `to`: one stroke a `step`, the
/// strip repeated; each stroke a strum of the chord's pitches (a chuck: every string a dead
/// note, struck down), lasting to the next stroke. `new_id` gives the new notes their ids.
#[allow(clippy::too_many_arguments)]
pub fn pattern(
    chord: &[Note],
    strip: &[Stroke],
    step: Ticks,
    from: Ticks,
    to: Ticks,
    s: &Strum,
    ticks_per_ms: f64,
    mut new_id: impl FnMut() -> NoteId,
) -> Vec<Note> {
    let mut out = Vec::new();
    if chord.is_empty() || strip.iter().all(|k| *k == Stroke::Rest) || step.0 <= 0 {
        return out;
    }
    let mut at = from;
    let mut k = 0usize;
    while at < to {
        let stroke = strip[k % strip.len()];
        k += 1;
        if stroke != Stroke::Rest {
            // It rings to the next stroke that is not a rest (or to the end).
            let mut len = step;
            let mut j = k;
            while at + len < to && strip[j % strip.len()] == Stroke::Rest {
                len += step;
                j += 1;
            }
            let len = len.min(to - at);
            let notes: Vec<Note> = chord
                .iter()
                .map(|n| {
                    let mut m = n.clone();
                    m.id = new_id();
                    m.start = at;
                    m.length = len;
                    if stroke == Stroke::Chuck {
                        m.tech = Some(
                            m.tech
                                .unwrap_or(NoteTech::EMPTY)
                                .with(Tech::of(tech::DEAD_NOTE)),
                        );
                    }
                    m
                })
                .collect();
            let dir = if stroke == Stroke::Up {
                Bow::Up
            } else {
                Bow::Down
            };
            out.extend(strum(&notes, &Strum { dir, ..*s }, ticks_per_ms));
        }
        at += step;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::model::Project;

    fn chord(p: &mut Project) -> Vec<Note> {
        // An open E major: E2 B2 E3 G#3 B3 E4.
        [40u8, 47, 52, 56, 59, 64]
            .iter()
            .map(|k| p.make_note(Ticks::beats(1), Ticks::QUARTER, *k, 100))
            .collect()
    }

    #[test]
    fn a_down_strum_starts_at_the_lowest_string_and_spreads_upward() {
        let mut p = Project::new("s");
        let c = chord(&mut p);
        let s = Strum {
            humanise: 0.0,
            ..Strum::default()
        };
        let tpm = 960.0 / 500.0; // 120 BPM: a quarter is 500 ms
        let out = strum(&c, &s, tpm);
        assert_eq!(out.len(), 6);
        assert_eq!(out[0].pitch, 40);
        for w in out.windows(2) {
            assert!(w[1].start > w[0].start, "each string later");
            assert!(w[1].pitch > w[0].pitch);
            assert!(w[1].velocity <= w[0].velocity, "the first string accented");
        }
        assert_eq!(
            out[0].start,
            Ticks::beats(1),
            "the first string on the beat"
        );
        let last = out[5].start - out[0].start;
        assert_eq!(last.0, (5.0 * 12.0 * tpm).round() as i64);
        assert!(
            out.iter()
                .all(|n| n.end() == Ticks::beats(1) + Ticks::QUARTER),
            "ends kept"
        );
        let strings: Vec<_> = out
            .iter()
            .map(|n| n.tech.unwrap().string.unwrap())
            .collect();
        assert_eq!(strings, [6, 5, 4, 3, 2, 1]);
        assert!(out.iter().all(|n| n.tech.unwrap().dir == Some(Bow::Down)));
        // Up: from the top, the same strings.
        let up = strum(&c, &Strum { dir: Bow::Up, ..s }, tpm);
        assert_eq!(up[0].pitch, 64);
        assert_eq!(up[0].tech.unwrap().string, Some(1));
        assert_eq!(up[5].tech.unwrap().string, Some(6));
    }

    #[test]
    fn a_strum_keeps_the_techniques_and_humanises_the_same_way_every_time() {
        let mut p = Project::new("s");
        let mut c = chord(&mut p);
        c[0].tech = Some(NoteTech::of(tech::PALM_MUTE));
        let s = Strum::default();
        let a = strum(&c, &s, 1.92);
        let b = strum(&c, &s, 1.92);
        assert_eq!(a, b, "deterministic");
        assert!(a[0].tech.unwrap().has(tech::PALM_MUTE));
    }

    #[test]
    fn a_rhythm_strip_repeats_the_chord_in_its_strokes() {
        let mut p = Project::new("s");
        let c = chord(&mut p);
        let strip = Stroke::parse("D-DU-UDU");
        assert_eq!(strip.len(), 8);
        let mut next = 1000u64;
        let eighth = Ticks(Ticks::QUARTER.0 / 2);
        let out = pattern(
            &c,
            &strip,
            eighth,
            Ticks::ZERO,
            Ticks::beats(4),
            &Strum::default(),
            1.92,
            || {
                next += 1;
                NoteId(next)
            },
        );
        assert_eq!(out.len(), 6 * 6, "six strokes of six strings");
        // The first stroke rings through the rest after it: a quarter.
        assert_eq!(out[0].length, Ticks::QUARTER);
        let ups = out
            .iter()
            .filter(|n| n.tech.unwrap().dir == Some(Bow::Up))
            .count();
        assert_eq!(ups, 6 * 3);
        let chucks = pattern(
            &c,
            &Stroke::parse("X"),
            eighth,
            Ticks::ZERO,
            eighth,
            &Strum::default(),
            1.92,
            || {
                next += 1;
                NoteId(next)
            },
        );
        assert!(chucks.iter().all(|n| n.tech.unwrap().has(tech::DEAD_NOTE)));
        assert!(pattern(
            &c,
            &Stroke::parse("--"),
            eighth,
            Ticks::ZERO,
            eighth,
            &Strum::default(),
            1.92,
            || NoteId(1)
        )
        .is_empty());
    }

    /// The strings a guitarist plays a chord on (MusicXML: 1 the highest): an open E major on
    /// all six, an open D on the top four, a power chord on the bottom three; every fret
    /// playable.
    #[test]
    fn a_chord_is_voiced_on_the_strings_a_guitarist_plays_it_on() {
        let s = |p: &[u8]| {
            voice_strings(p)
                .into_iter()
                .map(|x| x.unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(s(&[40, 47, 52, 56, 59, 64]), [6, 5, 4, 3, 2, 1], "E major");
        assert_eq!(s(&[50, 57, 62, 66]), [4, 3, 2, 1], "D major");
        assert_eq!(s(&[40, 47, 52]), [6, 5, 4], "E5");
        assert_eq!(s(&[45, 52, 57, 61, 64]), [5, 4, 3, 2, 1], "A major");
        for chord in [
            &[40u8, 47, 52, 56, 59, 64][..],
            &[50, 57, 62, 66],
            &[45, 52, 57, 61, 64],
        ] {
            for (p, st) in chord.iter().zip(voice_strings(chord)) {
                let fret = p - OPEN[6 - st.unwrap() as usize];
                assert!(fret <= 12, "{p} on {st:?}: fret {fret}");
            }
        }
        assert!(
            voice_strings(&[30]).iter().all(|x| x.is_none()),
            "below the low E"
        );
        assert!(voice_strings(&[40; 7]).iter().all(|x| x.is_none()));
    }
}
