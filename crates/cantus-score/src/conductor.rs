//! r51:conductor — several parts as one conductor's score (public issue #4, ADR 0202): what
//! section of the orchestra a part belongs to (its name first, in English, Spanish, Italian,
//! German, French or Portuguese; else the instrument its track plays), the short name later
//! systems carry, the brackets that join a section's staves and the bar lines through them,
//! and, when asked, the order an orchestral score lists its parts in (Gould, *Behind Bars*,
//! "Score layout").
//!
//! A score nothing here touched has no groups and no short names, and engraves as it did.

use crate::model::{Part, PartGroup, Score};

/// A family of the orchestra, in the order a score lists them.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Section {
    Woodwind,
    Brass,
    Percussion,
    /// Harp, keyboards, guitars: on their own staves, never bracketed together.
    Keyboard,
    Voice,
    Strings,
}

/// What a part's name says it is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Instrument {
    pub section: Section,
    /// Its place in the section, high to low as a score lists them.
    pub rank: u8,
    /// Its abbreviation, in the language of the name.
    pub short: &'static str,
}

use Section::*;

/// `(how a word of the name starts, section, rank, abbreviation)` — the first line that
/// matches wins, so the longer names come before the ones they begin with.
const NAMES: &[(&str, Section, u8, &str)] = &[
    ("piccolo", Woodwind, 0, "Picc."),
    ("flautin", Woodwind, 0, "Flín."),
    ("flute", Woodwind, 1, "Fl."),
    ("flaut", Woodwind, 1, "Fl."),
    ("flote", Woodwind, 1, "Fl."),
    ("oboe", Woodwind, 2, "Ob."),
    ("hautbois", Woodwind, 2, "Htb."),
    ("english horn", Woodwind, 3, "E. Hn."),
    ("cor anglais", Woodwind, 3, "C. A."),
    ("corno ingles", Woodwind, 3, "C. i."),
    ("contrabassoon", Woodwind, 7, "Cbsn."),
    ("contrafagot", Woodwind, 7, "Cfg."),
    ("bass clarinet", Woodwind, 5, "B. Cl."),
    ("clarinete bajo", Woodwind, 5, "Cl. b."),
    ("clarinet", Woodwind, 4, "Cl."),
    ("klarinet", Woodwind, 4, "Kl."),
    ("bassoon", Woodwind, 6, "Bsn."),
    ("fagot", Woodwind, 6, "Fg."),
    ("saxo", Woodwind, 8, "Sax."),
    ("sax", Woodwind, 8, "Sax."),
    ("french horn", Brass, 0, "Hn."),
    ("trompa", Brass, 0, "Tpa."),
    ("horn", Brass, 0, "Hn."),
    ("corno", Brass, 0, "Cor."),
    ("trumpet", Brass, 1, "Tpt."),
    ("trompet", Brass, 1, "Tpt."),
    ("tromba", Brass, 1, "Tr."),
    ("trombon", Brass, 2, "Tbn."),
    ("euphonium", Brass, 3, "Euph."),
    ("bombardino", Brass, 3, "Bomb."),
    ("tuba", Brass, 4, "Tba."),
    ("timpani", Percussion, 0, "Timp."),
    ("timbal", Percussion, 0, "Timb."),
    ("glockenspiel", Percussion, 1, "Glock."),
    ("xylophon", Percussion, 1, "Xyl."),
    ("xilofon", Percussion, 1, "Xil."),
    ("vibraphon", Percussion, 1, "Vib."),
    ("vibrafon", Percussion, 1, "Vib."),
    ("marimba", Percussion, 1, "Mar."),
    ("tubular bells", Percussion, 1, "T. B."),
    ("percus", Percussion, 2, "Perc."),
    ("drum", Percussion, 3, "Dr."),
    ("bateria", Percussion, 3, "Bat."),
    ("harpsichord", Keyboard, 3, "Hpsd."),
    ("clavecin", Keyboard, 3, "Clv."),
    ("harp", Keyboard, 0, "Hp."),
    ("arpa", Keyboard, 0, "Arp."),
    ("celesta", Keyboard, 1, "Cel."),
    ("piano", Keyboard, 2, "Pno."),
    ("klavier", Keyboard, 2, "Kl."),
    ("organ", Keyboard, 4, "Org."),
    ("guitarra", Keyboard, 5, "Guit."),
    ("guitar", Keyboard, 5, "Gtr."),
    ("mezzo", Voice, 1, "Mzo."),
    ("soprano", Voice, 0, "S."),
    ("contralto", Voice, 2, "A."),
    ("baritono", Voice, 4, "Bar."),
    ("baritone", Voice, 4, "Bar."),
    ("tenor", Voice, 3, "T."),
    ("alto", Voice, 2, "A."),
    ("choir", Voice, 6, "Ch."),
    ("coro", Voice, 6, "Coro"),
    ("violoncello", Strings, 3, "Vc."),
    ("violonchel", Strings, 3, "Vc."),
    ("violoncel", Strings, 3, "Vc."),
    ("chelo", Strings, 3, "Vc."),
    ("cello", Strings, 3, "Vc."),
    ("celli", Strings, 3, "Vc."),
    ("double bass", Strings, 4, "Db."),
    ("contrabass", Strings, 4, "Cb."),
    ("contrabaj", Strings, 4, "Cb."),
    ("kontrabass", Strings, 4, "Kb."),
    ("basses", Strings, 4, "Db."),
    ("violin", Strings, 0, "Vln."),
    ("violon", Strings, 0, "Vln."),
    ("geige", Strings, 0, "Vl."),
    ("viola", Strings, 2, "Vla."),
    ("viole", Strings, 2, "Vle."),
    ("bratsche", Strings, 2, "Br."),
    ("string", Strings, 5, "Str."),
    ("cuerda", Strings, 5, "Cdas."),
];

/// Lower case without accents: `Violín` is `violin`.
fn plain(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect()
}

/// The instrument a part's name says it is, when it says one.
pub fn instrument(name: &str) -> Option<Instrument> {
    let p = format!(" {}", plain(name));
    // A sax is one whatever its size ("Saxo tenor" is no singer).
    let sax = p.contains(" sax");
    NAMES
        .iter()
        .filter(|n| !sax || n.0.starts_with("sax"))
        .find(|(w, ..)| {
            p.match_indices(w)
                .any(|(i, _)| i > 0 && p.as_bytes()[i - 1] == b' ')
        })
        .map(|&(_, section, rank, short)| Instrument {
            section,
            rank,
            short,
        })
}

/// The number a name ends with, as written: "I", "2", "II".
fn number(name: &str) -> Option<&str> {
    let w = name.split_whitespace().last()?;
    let digits = w.len() <= 2 && w.chars().all(|c| c.is_ascii_digit());
    let roman = w.len() <= 4 && w.chars().all(|c| matches!(c, 'I' | 'V' | 'X'));
    (name.split_whitespace().count() > 1 && (digits || roman)).then_some(w)
}

/// The longest name a later system carries whole.
const SHORT: usize = 6;

/// The short name of a part on the systems after the first: the instrument's abbreviation
/// with its number ("Vln. II"), or the name's first letters.
pub fn short_name(name: &str) -> String {
    let name = name.trim();
    if name.chars().count() <= SHORT && instrument(name).is_none() {
        return name.to_string();
    }
    let base = match instrument(name) {
        Some(i) => i.short.to_string(),
        None => {
            let w = name.split_whitespace().next().unwrap_or("");
            let cut: String = w.chars().take(4).collect();
            if cut.chars().count() < w.chars().count() {
                format!("{cut}.")
            } else {
                cut
            }
        }
    };
    match number(name) {
        Some(n) => format!("{base} {n}"),
        None => base,
    }
}

/// The order the parts are listed in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Order {
    /// The song's: the arrangement's tracks, top to bottom.
    #[default]
    Song,
    /// An orchestral score's: woodwinds, brass, percussion, keyboards, voices, strings;
    /// what no name says goes last, in the song's order.
    Orchestra,
}

/// A part and the section its track's instrument belongs to when its name says none.
fn section(p: &Part, fallback: Option<Section>) -> Option<Section> {
    instrument(&p.name).map(|i| i.section).or(fallback)
}

/// Make a conductor's score of `score`: its parts in `order`, their short names, and the
/// brackets of neighbouring parts of one section. `sections` is each part's section by its
/// track's instrument, for the names that say none (missing entries: unknown). A score of
/// one part is left as it is. Returns where each part now standing was before.
pub fn arrange(score: &mut Score, sections: &[Option<Section>], order: Order) -> Vec<usize> {
    score.groups.clear();
    if score.parts.len() < 2 {
        return (0..score.parts.len()).collect();
    }
    let mut parts: Vec<(Part, Option<Section>, usize)> = std::mem::take(&mut score.parts)
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let s = section(&p, sections.get(i).copied().flatten());
            (p, s, i)
        })
        .collect();
    if order == Order::Orchestra {
        // Stable: two flutes, or two parts nothing names, keep the song's order.
        parts.sort_by_key(|(p, s, _)| match s {
            Some(s) => (0, Some(*s), instrument(&p.name).map_or(u8::MAX, |i| i.rank)),
            None => (1, None, 0),
        });
    }
    let kinds: Vec<Option<Section>> = parts.iter().map(|x| x.1).collect();
    let from = parts.iter().map(|x| x.2).collect();
    score.parts = parts
        .into_iter()
        .map(|(mut p, ..)| {
            p.short = short_name(&p.name);
            p
        })
        .collect();
    let mut i = 0;
    while i < kinds.len() {
        let mut j = i;
        while j + 1 < kinds.len() && kinds[j + 1] == kinds[i] {
            j += 1;
        }
        if let (true, Some(s)) = (j > i, kinds[i]) {
            if s != Keyboard {
                score.groups.push(PartGroup {
                    first: i,
                    last: j,
                    // Singers' bar lines stop at each staff: the words run between them.
                    bar_lines: s != Voice,
                    sub: false,
                });
                sub_groups(score, i, j);
            }
        }
        i = j + 1;
    }
    from
}

/// Violins I and II (and any instrument written on neighbouring staves, numbered) take a
/// thin bracket of their own outside the section's.
fn sub_groups(score: &mut Score, first: usize, last: usize) {
    let of = |k: usize| {
        let n = &score.parts[k].name;
        number(n).and(instrument(n)).map(|i| i.short)
    };
    let mut found = Vec::new();
    let mut i = first;
    while i <= last {
        let mut j = i;
        while j < last && of(i).is_some() && of(j + 1) == of(i) {
            j += 1;
        }
        // The whole section one instrument: its bracket says it already.
        if j > i && (i, j) != (first, last) {
            found.push(PartGroup {
                first: i,
                last: j,
                bar_lines: false,
                sub: true,
            });
        }
        i = j + 1;
    }
    score.groups.extend(found);
}

/// The section of a track by the instrument it plays, for a name that says none.
pub fn section_of(track: &cantus_core::model::Track) -> Option<Section> {
    use cantus_core::play_profile_inst::{profile_of, Family};
    match profile_of(&track.instrument, track.tech_map.as_deref()).family {
        Family::Bowed | Family::RecordedStrings => Some(Strings),
        Family::Drums => Some(Percussion),
        Family::Piano | Family::Plucked => Some(Keyboard),
        Family::Plain | Family::Hosted => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_says_its_instrument_in_the_users_language() {
        for (name, s, short) in [
            ("Violines I", Strings, "Vln. I"),
            ("Violins 2", Strings, "Vln. 2"),
            ("Violas", Strings, "Vla."),
            ("Violonchelos", Strings, "Vc."),
            ("Contrabajos", Strings, "Cb."),
            ("BBCSO Cellos leader", Strings, "Vc."),
            ("Corno inglés", Woodwind, "C. i."),
            ("Trompas", Brass, "Tpa."),
            ("Trompeta 1", Brass, "Tpt. 1"),
            ("Trombones", Brass, "Tbn."),
            ("Saxo tenor", Woodwind, "Sax."),
            ("Tenor Sax", Woodwind, "Sax."),
            ("Piano", Keyboard, "Pno."),
            ("Batería", Percussion, "Bat."),
        ] {
            assert_eq!(instrument(name).map(|i| i.section), Some(s), "{name}");
            assert_eq!(short_name(name), short, "{name}");
        }
        for name in ["Lead", "Pad cálido", "Thorns", "Bajo", ""] {
            assert_eq!(instrument(name), None, "{name}");
        }
        assert_eq!(short_name("Lead"), "Lead");
        assert_eq!(short_name("Atmósfera lejana"), "Atmó.");
    }

    fn score(names: &[&str]) -> Score {
        let tempo = cantus_core::tempo::TempoMap::constant(
            120.0,
            cantus_core::time::TimeSignature {
                numerator: 4,
                denominator: 4,
            },
        );
        let song = crate::build::Song {
            title: String::new(),
            composer: String::new(),
            tempo: &tempo,
            key: None,
        };
        let parts: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| crate::build::PartSource {
                name: n.to_string(),
                notes: vec![crate::read::SourceNote {
                    id: i as u64,
                    start: 0,
                    len: 960,
                    pitch: 60,
                    velocity: 90,
                }],
                settings: Default::default(),
                techs: Default::default(),
            })
            .collect();
        crate::build::build(&song, &parts, None)
    }

    fn groups(s: &Score) -> Vec<(usize, usize, bool)> {
        s.groups.iter().map(|g| (g.first, g.last, g.sub)).collect()
    }

    #[test]
    fn neighbours_of_one_section_are_bracketed() {
        let mut s = score(&["Piano", "Violines I", "Violines II", "Violas", "Lead"]);
        arrange(&mut s, &[], Order::Song);
        assert_eq!(groups(&s), [(1, 3, false), (1, 2, true)]);
        assert_eq!(s.parts[2].short, "Vln. II");
        // A track with a name of its own joins by what it plays.
        let mut s = score(&["Tema", "Violas"]);
        arrange(&mut s, &[Some(Strings), None], Order::Song);
        assert_eq!(groups(&s), [(0, 1, false)]);
        // Two keyboards are not a section; one part is left alone.
        let mut s = score(&["Piano", "Arpa"]);
        arrange(&mut s, &[], Order::Song);
        assert!(s.groups.is_empty());
        let mut s = score(&["Violines I"]);
        let before = s.clone();
        arrange(&mut s, &[], Order::Orchestra);
        assert_eq!(s, before);
    }

    #[test]
    fn an_orchestral_score_lists_its_parts_high_to_low() {
        let mut s = score(&["Lead", "Cellos", "Piano", "Trompas", "Violins I", "Flauta"]);
        arrange(&mut s, &[], Order::Orchestra);
        let names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["Flauta", "Trompas", "Piano", "Violins I", "Cellos", "Lead"]
        );
        assert_eq!(groups(&s), [(3, 4, false)]);
    }
}
