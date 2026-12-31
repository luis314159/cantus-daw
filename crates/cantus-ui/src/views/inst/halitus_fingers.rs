//! Which keys a saxophonist holds for each note, and what they do to the holes (round 51, the
//! face of Halitus; `tools/design/r51halitus/fingering.py` is the same table, that the design
//! was drawn with).
//!
//! The alto and the tenor share their fingerings by the **written** note (the alto sounds a
//! major sixth lower, the tenor a major ninth). The table is the first, the most common
//! fingering of each note in a published chart, both of whose pages were read note by note:
//! «E-flat Alto Saxophone Fingering Chart» and «B-flat Tenor Saxophone Fingering Chart», the
//! appendix of a band method, as Lakeville High School's band publishes it:
//! <https://lhsbandofgold.org/wp-content/uploads/2020/10/Fingering-Chart-Saxophones.pdf>
//! (first and second registers, B flat 3 to F6 written).

/// The touches a player presses, in the order of [`Fingering::held`]'s bits: the left hand's
/// three pearls, its little finger's four, the right hand's three, its little finger's two,
/// the palm's three, the right hand's side keys, and the thumb's octave key.
pub const TOUCHES: [&str; 19] = [
    "t1", "t2", "t3", "tGs", "tCs", "tB", "tBb", "r1", "r2", "r3", "tEb", "tC", "palmD", "palmEb",
    "palmF", "sideE", "sideC", "sideBb", "tOct",
];

/// The cups those touches move, in the order of [`Fingering::moved`]'s bits.
pub const CUPS: [&str; 24] = [
    "smC", "B", "bis", "A", "G", "Fs", "F", "E", "D", "Eb", "C", "Cs", "Gs", "pE", "sC", "sBb",
    "pD", "pEb", "pF", "lB", "lBb", "hFs", "oct1", "oct2",
];

/// Down the bore: the cup over each hole, and the written note it gives when it is the first
/// one open. After the last, the bell.
pub const LADDER: [(&str, u8); 21] = [
    ("hFs", 90),
    ("pF", 89),
    ("pE", 88),
    ("pEb", 87),
    ("pD", 86),
    ("smC", 73),
    ("B", 72),
    ("bis", 71),
    ("A", 70),
    ("sBb", 70),
    ("G", 69),
    ("Gs", 68),
    ("Fs", 67),
    ("F", 66),
    ("E", 65),
    ("D", 64),
    ("Eb", 63),
    ("C", 62),
    ("Cs", 61),
    ("lB", 60),
    ("lBb", 59),
];

/// The bell, the last way out, and the note it gives.
pub const BELL: (&str, u8) = ("bell", 58);

/// The cups a spring keeps shut: a touch opens them.
const SHUT_AT_REST: [&str; 10] = [
    "hFs", "pF", "pE", "pEb", "pD", "Gs", "Eb", "Cs", "sC", "sBb",
];

/// The written notes the table has: B flat 3 to F6.
pub const WRITTEN: std::ops::RangeInclusive<u8> = 58..=89;

/// How far over the sounding note each instrument's written one is, semitones.
pub const WRITTEN_UP: [u8; 2] = [9, 14];

/// The bit of touch `name`.
const fn bits(names: &[&str], list: &[&str]) -> u32 {
    let mut out = 0;
    let mut i = 0;
    while i < names.len() {
        let mut j = 0;
        while j < list.len() {
            if same(names[i], list[j]) {
                out |= 1 << j;
            }
            j += 1;
        }
        i += 1;
    }
    out
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn t(names: &[&str]) -> u32 {
    bits(names, &TOUCHES)
}

/// Written 58 … 73, the octave key up.
const LOW: [u32; 16] = [
    t(&["t1", "t2", "t3", "r1", "r2", "r3", "tC", "tBb"]),
    t(&["t1", "t2", "t3", "r1", "r2", "r3", "tC", "tB"]),
    t(&["t1", "t2", "t3", "r1", "r2", "r3", "tC"]),
    t(&["t1", "t2", "t3", "r1", "r2", "r3", "tC", "tCs"]),
    t(&["t1", "t2", "t3", "r1", "r2", "r3"]),
    t(&["t1", "t2", "t3", "r1", "r2", "r3", "tEb"]),
    t(&["t1", "t2", "t3", "r1", "r2"]),
    t(&["t1", "t2", "t3", "r1"]),
    t(&["t1", "t2", "t3", "r2"]),
    t(&["t1", "t2", "t3"]),
    t(&["t1", "t2", "t3", "tGs"]),
    t(&["t1", "t2"]),
    t(&["t1", "t2", "sideBb"]),
    t(&["t1"]),
    t(&["t2"]),
    0,
];

/// Written 86 … 89, the palm keys' notes (with the octave key).
const HIGH: [u32; 4] = [
    t(&["palmD"]),
    t(&["palmD", "palmEb"]),
    t(&["palmD", "palmEb", "sideE"]),
    t(&["palmD", "palmEb", "palmF", "sideE"]),
];

/// The thumb's octave key.
pub const OCTAVE: u32 = t(&["tOct"]);

/// A note's fingering.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Fingering {
    /// The note a player reads.
    pub written: u8,
    /// The touches held, by [`TOUCHES`]' order, the octave key's with them.
    pub held: u32,
    /// The cups that leave their place of rest, by [`CUPS`]' order.
    pub moved: u32,
    /// The first open hole down the bore ([`LADDER`]'s name, or [`BELL`]'s).
    pub first: &'static str,
}

impl Fingering {
    /// Whether touch `name` is held.
    pub fn holds(&self, name: &str) -> bool {
        self.held & bits(&[name], &TOUCHES) != 0
    }

    /// Whether the octave key is.
    pub fn octave(&self) -> bool {
        self.held & OCTAVE != 0
    }

    /// The touches held, by name.
    pub fn touches(&self) -> impl Iterator<Item = &'static str> + '_ {
        named(self.held, &TOUCHES)
    }

    /// Everything that has moved, touches and cups, by name.
    pub fn down(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.touches().chain(named(self.moved, &CUPS))
    }

    /// Whether the hole under cup `name` is open.
    pub fn open(&self, name: &str) -> bool {
        SHUT_AT_REST.contains(&name) == (self.moved & bits(&[name], &CUPS) != 0)
    }
}

fn named(set: u32, list: &'static [&'static str]) -> impl Iterator<Item = &'static str> {
    list.iter()
        .enumerate()
        .filter(move |(i, _)| set & (1 << i) != 0)
        .map(|(_, n)| *n)
}

/// The cups the linkages move under `held`.
fn cups(held: u32, written: u8) -> u32 {
    let on = |names: &[&str]| held & bits(names, &TOUCHES) != 0;
    let mut out = 0;
    let mut put = |yes: bool, cup: &str| {
        if yes {
            out |= bits(&[cup], &CUPS);
        }
    };
    put(on(&["t1", "t2"]), "smC");
    put(on(&["t1"]), "B");
    put(on(&["t2"]), "bis");
    put(on(&["t2"]), "A");
    put(on(&["t3"]), "G");
    put(on(&["r1", "r2", "r3"]), "Fs");
    for (touch, cup) in [
        ("r1", "F"),
        ("r2", "E"),
        ("r3", "D"),
        ("tEb", "Eb"),
        ("tC", "C"),
        ("tCs", "Cs"),
        ("tGs", "Gs"),
        ("sideE", "pE"),
        ("sideC", "sC"),
        ("sideBb", "sBb"),
        ("palmD", "pD"),
        ("palmEb", "pEb"),
        ("palmF", "pF"),
    ] {
        put(on(&[touch]), cup);
    }
    // The low B flat's touch takes the low B's cup down with its own.
    put(on(&["tB", "tBb"]), "lB");
    put(on(&["tBb"]), "lBb");
    // The automatic octave: the body's vent up to G sharp, the neck's from A.
    if held & OCTAVE != 0 {
        put(written < 81, "oct1");
        put(written >= 81, "oct2");
    }
    out
}

/// The fingering of the written note `w`, held to the table's own notes.
pub fn written(w: u8) -> Fingering {
    let w = w.clamp(*WRITTEN.start(), *WRITTEN.end());
    let held = match w {
        86.. => HIGH[usize::from(w - 86)] | OCTAVE,
        74.. => LOW[usize::from(w - 12 - 58)] | OCTAVE,
        _ => LOW[usize::from(w - 58)],
    };
    let mut f = Fingering {
        written: w,
        held,
        moved: cups(held, w),
        first: BELL.0,
    };
    if let Some((hole, _)) = LADDER.iter().find(|(hole, _)| f.open(hole)) {
        f.first = hole;
    }
    f
}

/// The fingering of the sounding note `key` on instrument `inst` (0 alto, 1 tenor).
pub fn of(inst: usize, key: u8) -> Fingering {
    written(key.saturating_add(WRITTEN_UP[inst.min(1)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_dsp::halitus::Instrument;

    /// The 64 notes the two instruments reach: (instrument, sounding key).
    fn notes() -> Vec<(usize, u8)> {
        let mut out = Vec::new();
        for (i, inst) in [Instrument::Alto, Instrument::Tenor]
            .into_iter()
            .enumerate()
        {
            let (lo, hi) = inst.range();
            out.extend((lo..=hi).map(|n| (i, n)));
        }
        assert_eq!(out.len(), 64);
        out
    }

    /// Under each fingering's keys, the first hole left open down the bore gives its note: in
    /// the second register the one an octave under it, and the palm keys' their own.
    #[test]
    fn the_first_open_hole_gives_every_note() {
        for (inst, n) in notes() {
            let f = of(inst, n);
            assert_eq!(f.written, n + WRITTEN_UP[inst], "{inst} {n}");
            let gives = LADDER
                .iter()
                .chain([&BELL])
                .find(|(h, _)| *h == f.first)
                .unwrap()
                .1;
            let want = match f.written {
                74..=85 => f.written - 12,
                w => w,
            };
            assert_eq!(gives, want, "{inst} {n}: {f:?}");
            assert_eq!(f.octave(), f.written >= 74, "{inst} {n}");
        }
    }

    /// The published chart, read again and written here a second time, in its own words: the
    /// left hand's fingers, the right's, the keys named beside them. `o` is the octave key.
    #[test]
    fn the_table_is_the_published_chart_s() {
        // L: the left hand's 1 2 3; R: the right's; then the little fingers', side and palm keys.
        const CHART: [(u8, &str, &str, &str); 32] = [
            (58, "123", "123", "C Bb"),
            (59, "123", "123", "C B"),
            (60, "123", "123", "C"),
            (61, "123", "123", "C C#"),
            (62, "123", "123", ""),
            (63, "123", "123", "Eb"),
            (64, "123", "12", ""),
            (65, "123", "1", ""),
            (66, "123", "2", ""),
            (67, "123", "", ""),
            (68, "123", "", "G#"),
            (69, "12", "", ""),
            (70, "12", "", "side-Bb"),
            (71, "1", "", ""),
            (72, "2", "", ""),
            (73, "", "", ""),
            (74, "123", "123", "o"),
            (75, "123", "123", "o Eb"),
            (76, "123", "12", "o"),
            (77, "123", "1", "o"),
            (78, "123", "2", "o"),
            (79, "123", "", "o"),
            (80, "123", "", "o G#"),
            (81, "12", "", "o"),
            (82, "12", "", "o side-Bb"),
            (83, "1", "", "o"),
            (84, "2", "", "o"),
            (85, "", "", "o"),
            (86, "", "", "o palm-D"),
            (87, "", "", "o palm-D palm-Eb"),
            (88, "", "", "o palm-D palm-Eb side-E"),
            (89, "", "", "o palm-D palm-Eb palm-F side-E"),
        ];
        for (w, left, right, keys) in CHART {
            let mut want: Vec<String> = left.chars().map(|c| format!("t{c}")).collect();
            want.extend(right.chars().map(|c| format!("r{c}")));
            want.extend(keys.split_whitespace().map(|k| {
                match k {
                    "o" => "tOct",
                    "C" => "tC",
                    "C#" => "tCs",
                    "B" => "tB",
                    "Bb" => "tBb",
                    "Eb" => "tEb",
                    "G#" => "tGs",
                    "side-Bb" => "sideBb",
                    "side-E" => "sideE",
                    "palm-D" => "palmD",
                    "palm-Eb" => "palmEb",
                    "palm-F" => "palmF",
                    other => panic!("{other}"),
                }
                .to_string()
            }));
            want.sort();
            let f = written(w);
            let mut got: Vec<String> = f.touches().map(str::to_string).collect();
            got.sort();
            assert_eq!(got, want, "written {w}");
        }
        for (inst, n) in notes() {
            assert_eq!(of(inst, n), written(n + WRITTEN_UP[inst]));
        }
    }

    /// Every name in the tables is a touch or a cup: a misspelt one has no bit.
    #[test]
    fn every_name_has_its_bit() {
        for (i, n) in TOUCHES.iter().enumerate() {
            assert_eq!(bits(&[n], &TOUCHES), 1 << i, "{n}");
        }
        for (h, _) in LADDER {
            assert_eq!(bits(&[h], &CUPS).count_ones(), 1, "{h}");
        }
        for h in SHUT_AT_REST {
            assert_eq!(bits(&[h], &CUPS).count_ones(), 1, "{h}");
        }
        assert_eq!(LOW[0].count_ones(), 8);
        assert_eq!(OCTAVE, 1 << 18);
    }
}
