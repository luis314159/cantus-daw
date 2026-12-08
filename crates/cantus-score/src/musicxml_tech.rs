//! r45:roll-views — a note's techniques in MusicXML 4.0 (ADR 0172), read and written with
//! the W3C Music Notation CG's element names (w3.org/2021/06/musicxml40):
//!
//! | Cantus | MusicXML |
//! |---|---|
//! | staccato, staccatissimo, spiccato, sustain (tenuto) | `<articulations>`: `<staccato/>`, `<staccatissimo/>`, `<spiccato/>`, `<tenuto/>` |
//! | accent, marcato (the stress group: with any duration) | `<accent/>`, `<strong-accent/>` |
//! | louré (a tenuto with a staccato), portato | `<detached-legato/>` (a `<tenuto/>` with a `<staccato/>` read as it); portato with `<other-articulation>portato</other-articulation>` |
//! | pizzicato | the note's `pizzicato="yes"`; *pizz.* … *arco* words over a passage |
//! | Bartók pizzicato, tap | `<technical>`: `<snap-pizzicato/>`, `<tap/>` |
//! | natural / artificial harmonic | `<harmonic><natural/></harmonic>`, `<harmonic><artificial/></harmonic>` |
//! | the string, and where tablature is written the fret | `<string>`, `<fret>` |
//! | hammer-on, pull-off | `<hammer-on>`, `<pull-off>`: `start` on the note before, `stop` on this one |
//! | slide (from the note before) | `<slide>` (`<glissando>` read as it too): `start` and `stop` |
//! | bend, its release | `<bend><bend-alter>` semitones `</bend-alter>` (`<release/>` for the release) |
//! | vibrato | `<ornaments><wavy-line>` start and stop |
//! | tremolo | `<ornaments><tremolo type="single">3</tremolo>` |
//! | flam, drag, ruff (r47:drummer, ADR 0183) | one, two, three `<grace/>` notes of the note's pitch before it: a flam's `slash="yes"`, a drag's and a ruff's beamed; read back from graces of the note's pitch |
//! | roll (r47:drummer) | the drummer's three strokes `<tremolo type="single">3</tremolo>` with `<other-technical>roll</other-technical>` |
//! | the direction | `<up-bow/>`, `<down-bow/>`; on a chord of three notes or more `<arpeggiate direction>` (a down stroke sounds upward) |
//! | the dead note | `<notehead>x</notehead>` |
//! | palm mute, col legno, sul ponticello … (no element) | `<other-technical>` with the words players read ("palm mute", "col legno battuto"); every other Cantus technique by its stored name |
//!
//! Read also: the words a passage is marked with (`<direction>` `<words>`: *pizz.*, *arco*,
//! *col legno*, *sul pont.*, *con sord.*, *ord.*, *P.M.* with its dashes) carry into every
//! note until they are cancelled. `<fingering>` has no place in a note's techniques and is
//! left out.

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, Group, NoteTech, Tech, TechId};
use cantus_core::tab::Place;

/// The words MusicXML files mark techniques with, and what Cantus reads them as. `None` as
/// the technique cancels the passage's run of that group (*arco*, *ord.*, *senza sord.*).
const WORDS: &[(&str, Option<TechId>, Group)] = &[
    ("pizz", Some(tech::PIZZICATO), Group::Stroke),
    ("pizzicato", Some(tech::PIZZICATO), Group::Stroke),
    ("snap pizz", Some(tech::BARTOK), Group::Stroke),
    ("col legno", Some(tech::COL_LEGNO), Group::Stroke),
    ("col legno batt", Some(tech::COL_LEGNO), Group::Stroke),
    ("col legno battuto", Some(tech::COL_LEGNO), Group::Stroke),
    (
        "col legno tratto",
        Some(tech::COL_LEGNO_TRATTO),
        Group::Stroke,
    ),
    ("trem", Some(tech::TREMOLO), Group::Stroke),
    ("tremolo", Some(tech::TREMOLO), Group::Stroke),
    ("spicc", Some(tech::SPICCATO), Group::Stroke),
    ("spiccato", Some(tech::SPICCATO), Group::Stroke),
    ("legato", Some(tech::LEGATO), Group::Stroke),
    ("detache", Some(tech::DETACHE), Group::Stroke),
    ("détaché", Some(tech::DETACHE), Group::Stroke),
    ("arco", None, Group::Stroke),
    ("ord", None, Group::Stroke),
    ("ordinario", None, Group::Stroke),
    ("normal", None, Group::Stroke),
    ("nat", None, Group::Stroke),
    ("sul pont", Some(tech::SUL_PONTICELLO), Group::Colour),
    ("sul ponticello", Some(tech::SUL_PONTICELLO), Group::Colour),
    ("sul tasto", Some(tech::SUL_TASTO), Group::Colour),
    ("flaut", Some(tech::FLAUTANDO), Group::Colour),
    ("flautando", Some(tech::FLAUTANDO), Group::Colour),
    ("con sord", Some(tech::CON_SORDINO), Group::Colour),
    ("con sordino", Some(tech::CON_SORDINO), Group::Colour),
    ("mute", Some(tech::CON_SORDINO), Group::Colour),
    ("senza sord", None, Group::Colour),
    ("senza sordino", None, Group::Colour),
    ("no mute", None, Group::Colour),
    ("open", None, Group::Colour),
    ("p.m", Some(tech::PALM_MUTE), Group::Colour),
    ("pm", Some(tech::PALM_MUTE), Group::Colour),
    ("palm mute", Some(tech::PALM_MUTE), Group::Colour),
    ("let ring", None, Group::Colour),
    ("sul tast", Some(tech::SUL_TASTO), Group::Colour),
    ("without mute", None, Group::Colour),
];

/// The words a technique without a MusicXML element is written with.
fn written(id: TechId) -> Option<&'static str> {
    Some(match id {
        x if x == tech::PALM_MUTE => "palm mute",
        x if x == tech::COL_LEGNO => "col legno battuto",
        x if x == tech::COL_LEGNO_TRATTO => "col legno tratto",
        x if x == tech::SUL_PONTICELLO => "sul ponticello",
        x if x == tech::SUL_TASTO => "sul tasto",
        x if x == tech::CON_SORDINO => "con sordino",
        x if x == tech::FLAUTANDO => "flautando",
        x if x == tech::DETACHE => "detache",
        x if x == tech::LEGATO => "legato",
        _ => return None,
    })
}

/// Words as Cantus reads them: lower case, trimmed, a trailing full stop dropped.
fn norm(s: &str) -> String {
    let t = s.trim().to_lowercase();
    t.trim_end_matches('.').trim().to_string()
}

/// A word's technique and group (`Some((None, g))`: it cancels group `g`'s run).
pub fn word(s: &str) -> Option<(Option<TechId>, Group)> {
    let w = norm(s);
    if let Some((_, id, g)) = WORDS.iter().find(|(k, _, _)| *k == w) {
        return Some((*id, *g));
    }
    // A Cantus technique by its stored name ("bow.start.air", "chop").
    TechId::parse(s.trim()).map(|id| (Some(id), id.group()))
}

/// What the passage's words have switched on, carried into each note that follows.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Runs {
    pub stroke: Option<TechId>,
    pub colour: Option<TechId>,
    /// r45 fix-engine (review C-6) — the wavy line a vibrato runs under (its `number`), and
    /// a trill's line (not vibrato), until their `stop`.
    pub vibrato: Option<u8>,
    pub trill: Option<u8>,
}

/// r45 fix-engine (review C-1) — the words that send the bow back to its ordinary place:
/// *ord.* ends sul ponticello, sul tasto and flautando as well as a stroke's run (Gould,
/// *Behind Bars*, pp. 401–408); a mute waits for *senza sord.*, a palm mute for its dashes.
const ORDINARY: &[&str] = &["ord", "ordinario", "normal", "nat", "naturale"];

impl Runs {
    /// A `<words>` direction read.
    pub fn words(&mut self, s: &str) {
        if ORDINARY.contains(&norm(s).as_str()) {
            self.stroke = None;
            let place = [tech::SUL_PONTICELLO, tech::SUL_TASTO, tech::FLAUTANDO];
            if self.colour.is_some_and(|c| place.contains(&c)) {
                self.colour = None;
            }
            return;
        }
        match word(s) {
            Some((id, Group::Stroke)) => self.stroke = id,
            Some((id, Group::Colour)) => self.colour = id,
            _ => {}
        }
    }

    /// r45 fix-engine (review C-6) — after a `<note>` is read: the wavy lines it starts or
    /// stops (a vibrato's carries into the notes under it; a trill's, started beside a
    /// `<trill-mark/>`, is no vibrato).
    pub fn note(&mut self, note: roxmltree::Node) {
        for orn in note
            .children()
            .filter(|c| c.has_tag_name("notations"))
            .flat_map(|c| c.children())
            .filter(|c| c.has_tag_name("ornaments"))
        {
            let trill = orn.children().any(|c| c.has_tag_name("trill-mark"));
            for w in orn.children().filter(|c| c.has_tag_name("wavy-line")) {
                let n = w
                    .attribute("number")
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(1);
                match w.attribute("type") {
                    Some("start") if trill => self.trill = Some(n),
                    Some("start") => self.vibrato = Some(n),
                    Some("stop") if self.trill == Some(n) => self.trill = None,
                    Some("stop") if self.vibrato == Some(n) => self.vibrato = None,
                    _ => {}
                }
            }
        }
    }
    /// The end of a palm mute's dashes.
    pub fn dashes_stop(&mut self) {
        if self.colour == Some(tech::PALM_MUTE) {
            self.colour = None;
        }
    }
    /// A note's own techniques with the passage's in the groups it leaves empty.
    pub fn apply(&self, t: NoteTech) -> NoteTech {
        let mut t = t;
        let vibrato = self.vibrato.map(|_| tech::VIBRATO);
        for id in [self.stroke, self.colour, vibrato].into_iter().flatten() {
            if t.get(id.group()).is_none() {
                t = t.with(Tech::of(id));
            }
        }
        t
    }
}

/// A `<note>`'s own techniques (its `<notations>`, its notehead, its `pizzicato`), with the
/// passage's `runs` in the groups it leaves empty. `None` when it has none.
pub fn read(note: roxmltree::Node, runs: &Runs) -> Option<NoteTech> {
    let mut t = NoteTech::EMPTY;
    let set = |t: &mut NoteTech, x: Tech| {
        if t.get(x.id.group()).is_none() {
            *t = t.with(x);
        }
    };
    if note.attribute("pizzicato") == Some("yes") {
        set(&mut t, Tech::of(tech::PIZZICATO));
    }
    if let Some(h) = note.children().find(|c| c.has_tag_name("notehead")) {
        if h.text().map(str::trim) == Some("x") {
            set(&mut t, Tech::of(tech::DEAD_NOTE));
        }
    }
    let marks = note
        .children()
        .filter(|c| c.has_tag_name("notations"))
        .flat_map(|c| c.children())
        .filter(|c| c.is_element());
    // A tenuto with a staccato is one stroke of its own (louré, ADR 0170).
    let (mut tenuto, mut staccato) = (false, false);
    for group in marks {
        match group.tag_name().name() {
            "arpeggiate" => {
                t.dir = match group.attribute("direction") {
                    Some("up") => Some(Bow::Down),
                    Some("down") => Some(Bow::Up),
                    _ => t.dir,
                }
            }
            "slide" | "glissando" if group.attribute("type") == Some("stop") => {
                set(&mut t, Tech::of(tech::SLIDE))
            }
            // MuseScore writes these straight under <notations> (the schema puts them in
            // <technical>): read both.
            "hammer-on" if group.attribute("type") == Some("stop") => {
                set(&mut t, Tech::of(tech::HAMMER_ON))
            }
            "pull-off" if group.attribute("type") == Some("stop") => {
                set(&mut t, Tech::of(tech::PULL_OFF))
            }
            _ => {}
        }
        for n in group.children().filter(|c| c.is_element()) {
            let stop = n.attribute("type") == Some("stop");
            match n.tag_name().name() {
                "staccato" => {
                    staccato = true;
                    set(&mut t, Tech::of(tech::STACCATO))
                }
                "detached-legato" => set(&mut t, Tech::of(tech::LOURE)),
                "staccatissimo" => set(&mut t, Tech::of(tech::STACCATISSIMO)),
                "spiccato" => set(&mut t, Tech::of(tech::SPICCATO)),
                "tenuto" => {
                    tenuto = true;
                    set(&mut t, Tech::of(tech::SUSTAIN))
                }
                "accent" => set(&mut t, Tech::of(tech::ACCENT)),
                "strong-accent" => set(&mut t, Tech::of(tech::MARCATO)),
                "snap-pizzicato" => set(&mut t, Tech::of(tech::BARTOK)),
                "tap" => set(&mut t, Tech::of(tech::TAP)),
                "up-bow" => t.dir = Some(Bow::Up),
                "down-bow" => t.dir = Some(Bow::Down),
                "harmonic" => {
                    let artificial = n.children().any(|c| c.has_tag_name("artificial"));
                    set(
                        &mut t,
                        Tech::of(if artificial {
                            tech::HARMONIC_ARTIFICIAL
                        } else {
                            tech::HARMONIC
                        }),
                    );
                }
                "string" => {
                    // r45 fix-engine (review C-7): as written, for any string a tuning
                    // holds; a number no instrument has is left out.
                    if let Some(s) = n.text().and_then(|s| s.trim().parse::<u8>().ok()) {
                        if (1..=cantus_core::play_profile::MAX_STRING).contains(&s) {
                            t.string = Some(s);
                        }
                    }
                }
                "hammer-on" if stop => set(&mut t, Tech::of(tech::HAMMER_ON)),
                "pull-off" if stop => set(&mut t, Tech::of(tech::PULL_OFF)),
                "bend" => {
                    let alter: f32 = n
                        .children()
                        .find(|c| c.has_tag_name("bend-alter"))
                        .and_then(|c| c.text())
                        .and_then(|s| s.trim().parse().ok())
                        .unwrap_or(2.0);
                    // A release, a pre-bend released, or a negative amount bends down to
                    // the note (MuseScore writes a release as a negative amount alone).
                    let release = n
                        .children()
                        .any(|c| c.has_tag_name("release") || c.has_tag_name("pre-bend"))
                        || alter < 0.0;
                    let cents = (alter.abs() * 100.0).round().clamp(0.0, 1200.0) as i16;
                    let id = if release {
                        tech::RELEASE_BEND
                    } else {
                        tech::BEND
                    };
                    // A bend of nothing (a held bend) is no technique of its own.
                    if cents > 0 {
                        set(&mut t, Tech::with(id, cents));
                    }
                }
                // r45 fix-engine (review C-6): a trill's line is no vibrato.
                "wavy-line"
                    if n.attribute("type") == Some("start")
                        && !group.children().any(|c| c.has_tag_name("trill-mark")) =>
                {
                    set(&mut t, Tech::of(tech::VIBRATO))
                }
                "tremolo" => {
                    let marks: u8 = n.text().and_then(|s| s.trim().parse().ok()).unwrap_or(3);
                    let ty = n.attribute("type").unwrap_or("single");
                    if ty == "unmeasured" || (ty == "single" && marks >= 3) {
                        set(&mut t, Tech::of(tech::TREMOLO));
                    }
                }
                "other-technical" | "other-articulation" => {
                    if let Some((Some(id), _)) = n.text().and_then(word) {
                        set(&mut t, Tech::of(id));
                    }
                }
                _ => {}
            }
        }
    }
    if tenuto && staccato {
        let s = t.get(Group::Stroke).map(|x| x.id);
        if s == Some(tech::STACCATO) || s == Some(tech::SUSTAIN) {
            t = t.cleared(Group::Stroke).with(Tech::of(tech::LOURE));
        }
    }
    runs.apply(t).non_empty()
}

/// Which notes begin a connection (a hammer-on, a pull-off, a slide) to the next: the
/// MusicXML elements that open on the note before the one that holds the technique.
pub fn opens(t: &NoteTech) -> Option<&'static str> {
    let k = t.get(Group::Connect)?;
    Some(match k.id {
        x if x == tech::HAMMER_ON => "hammer-on",
        x if x == tech::PULL_OFF => "pull-off",
        x if x == tech::SLIDE => "slide",
        _ => return None,
    })
}

/// The `<notehead>` a technique asks for.
pub fn notehead(t: Option<&NoteTech>) -> Option<&'static str> {
    let t = t?;
    if t.has(tech::DEAD_NOTE) {
        Some("x")
    } else if t.has(tech::HARMONIC_ARTIFICIAL) {
        Some("diamond")
    } else {
        None
    }
}

/// Whether a note is played pizzicato: the note's own `pizzicato="yes"`.
pub fn pizzicato(t: Option<&NoteTech>) -> bool {
    t.is_some_and(|t| t.has(tech::PIZZICATO))
}

/// A semitone count as MusicXML writes it: "2", "0.5", "1.5".
fn semis(cents: i16) -> String {
    let c = if cents == 0 { 200 } else { cents.abs() };
    let s = c as f32 / 100.0;
    if (s - s.round()).abs() < 1e-6 {
        format!("{}", s.round() as i32)
    } else {
        format!("{s}")
    }
}

/// The `<notations>` children of a note: its techniques (`t`), its place on a fretted
/// instrument, whether its chord is strummed (`arpeggio`: three notes or more with a
/// direction), and the connections it opens to the next note (`opening`).
pub fn notations(
    t: Option<&NoteTech>,
    place: Option<Place>,
    arpeggio: bool,
    opening: &[&str],
) -> Vec<String> {
    let mut out = Vec::new();
    let mut articulations = String::new();
    let mut technical = String::new();
    let mut ornaments = String::new();
    let mut other = String::new();
    if let Some(t) = t {
        for x in t.iter() {
            match x.id {
                id if id == tech::STACCATO => articulations.push_str("<staccato/>"),
                id if id == tech::STACCATISSIMO => articulations.push_str("<staccatissimo/>"),
                id if id == tech::SPICCATO => articulations.push_str("<spiccato/>"),
                id if id == tech::SUSTAIN => articulations.push_str("<tenuto/>"),
                id if id == tech::ACCENT => articulations.push_str("<accent/>"),
                id if id == tech::MARCATO => articulations.push_str("<strong-accent/>"),
                id if id == tech::LOURE => articulations.push_str("<detached-legato/>"),
                id if id == tech::PORTATO => articulations
                    .push_str("<other-articulation>portato</other-articulation><detached-legato/>"),
                id if id == tech::BARTOK => technical.push_str("<snap-pizzicato/>"),
                id if id == tech::TAP => technical.push_str("<tap/>"),
                id if id == tech::HARMONIC => technical.push_str("<harmonic><natural/></harmonic>"),
                id if id == tech::HARMONIC_ARTIFICIAL => {
                    technical.push_str("<harmonic><artificial/></harmonic>")
                }
                id if id == tech::BEND => technical.push_str(&format!(
                    "<bend><bend-alter>{}</bend-alter></bend>",
                    semis(x.value)
                )),
                id if id == tech::RELEASE_BEND => technical.push_str(&format!(
                    "<bend><bend-alter>-{}</bend-alter><release/></bend>",
                    semis(x.value)
                )),
                id if id == tech::VIBRATO => {
                    ornaments.push_str("<wavy-line type=\"start\"/><wavy-line type=\"stop\"/>")
                }
                id if id == tech::TREMOLO => {
                    ornaments.push_str("<tremolo type=\"single\">3</tremolo>")
                }
                // r47:drummer — a roll's strokes as the score writes them, named so it reads
                // back as a roll; a flam's, a drag's and a ruff's graces are notes of their own.
                id if id == tech::ROLL => {
                    ornaments.push_str("<tremolo type=\"single\">3</tremolo>");
                    other.push_str("<other-technical>roll</other-technical>");
                }
                id if cantus_core::rudiment::graces_of(id) > 0 => {}
                id if id == tech::HAMMER_ON => {
                    technical.push_str("<hammer-on number=\"1\" type=\"stop\"/>")
                }
                id if id == tech::PULL_OFF => {
                    technical.push_str("<pull-off number=\"1\" type=\"stop\"/>")
                }
                id if id == tech::SLIDE => out.push("<slide number=\"1\" type=\"stop\"/>".into()),
                // Said elsewhere: the note's attribute, its notehead.
                id if id == tech::PIZZICATO || id == tech::DEAD_NOTE => {}
                id => {
                    let w = written(id).map_or_else(|| id.name(), str::to_string);
                    other.push_str(&format!(
                        "<other-technical>{}</other-technical>",
                        crate::musicxml::escape(&w)
                    ));
                }
            }
        }
        // r45 fix-engine (review C-2): `arpeggio` only for a strummed (fretted) part; a
        // bowed chord keeps its bow mark.
        match (t.dir, arpeggio) {
            (Some(d), true) => out.push(format!(
                "<arpeggiate direction=\"{}\"/>",
                if d == Bow::Down { "up" } else { "down" }
            )),
            (Some(Bow::Down), false) => technical.insert_str(0, "<down-bow/>"),
            (Some(Bow::Up), false) => technical.insert_str(0, "<up-bow/>"),
            (None, _) => {}
        }
    }
    for o in opening {
        match *o {
            "slide" => out.insert(0, "<slide number=\"1\" type=\"start\"/>".into()),
            e => technical.push_str(&format!("<{e} number=\"1\" type=\"start\"/>")),
        }
    }
    match place {
        Some(p) => technical.push_str(&format!(
            "<string>{}</string><fret>{}</fret>",
            p.string, p.fret
        )),
        None => {
            if let Some(s) = t.and_then(|t| t.string) {
                technical.push_str(&format!("<string>{s}</string>"));
            }
        }
    }
    technical.push_str(&other);
    if !articulations.is_empty() {
        out.push(format!("<articulations>{articulations}</articulations>"));
    }
    if !technical.is_empty() {
        out.push(format!("<technical>{technical}</technical>"));
    }
    if !ornaments.is_empty() {
        out.push(format!("<ornaments>{ornaments}</ornaments>"));
    }
    out
}

const STEPS: [&str; 12] = ["C", "C", "D", "D", "E", "F", "F", "G", "G", "A", "A", "B"];
const ALTERS: [i8; 12] = [0, 1, 0, 1, 0, 0, 1, 0, 1, 0, 1, 0];

/// `<staff-details>` for a fretted part: each string's tuning (MusicXML's line 1 the lowest
/// string) and the capo.
pub fn staff_details(t: &cantus_core::tab::Tuning) -> String {
    let mut x = String::from("        <staff-details>\n");
    for (line, key) in t.open.iter().rev().enumerate() {
        let pc = usize::from(key % 12);
        let alter = if ALTERS[pc] != 0 {
            format!("\n            <tuning-alter>{}</tuning-alter>", ALTERS[pc])
        } else {
            String::new()
        };
        x.push_str(&format!(
            "          <staff-tuning line=\"{}\">\n            <tuning-step>{}</tuning-step>{alter}\n            <tuning-octave>{}</tuning-octave>\n          </staff-tuning>\n",
            line + 1,
            STEPS[pc],
            i32::from(*key) / 12 - 1
        ));
    }
    if t.capo > 0 {
        x.push_str(&format!("          <capo>{}</capo>\n", t.capo));
    }
    x.push_str("        </staff-details>\n");
    x
}

/// r45:tab-staff — `<staff-details>` for a tablature staff (staff `number` of its part, or
/// every staff): its lines, one per string, then each string's tuning and the capo.
pub fn tab_staff_details(t: &cantus_core::tab::Tuning, number: Option<usize>) -> String {
    let plain = staff_details(t);
    let open = match number {
        Some(n) => format!("        <staff-details number=\"{n}\">\n"),
        None => "        <staff-details>\n".to_string(),
    };
    let lines = format!("          <staff-lines>{}</staff-lines>\n", t.strings());
    plain.replacen("        <staff-details>\n", &(open + &lines), 1)
}

/// A part's tuning from its `<staff-details>` (MusicXML's line 1 the lowest string).
pub fn read_tuning(details: roxmltree::Node) -> Option<cantus_core::tab::Tuning> {
    let mut lines: Vec<(u32, u8)> = Vec::new();
    for st in details
        .children()
        .filter(|c| c.has_tag_name("staff-tuning"))
    {
        let line: u32 = st.attribute("line")?.parse().ok()?;
        let text = |n: &str| {
            st.children()
                .find(|c| c.has_tag_name(n))
                .and_then(|c| c.text())
                .map(str::trim)
        };
        let pc: i32 = match text("tuning-step")? {
            "C" => 0,
            "D" => 2,
            "E" => 4,
            "F" => 5,
            "G" => 7,
            "A" => 9,
            "B" => 11,
            _ => return None,
        };
        let alter: f32 = text("tuning-alter")
            .and_then(|a| a.parse().ok())
            .unwrap_or(0.0);
        let octave: i32 = text("tuning-octave")?.parse().ok()?;
        let key = (octave + 1) * 12 + pc + alter.round() as i32;
        lines.push((line, key.clamp(0, 127) as u8));
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort_by_key(|(l, _)| std::cmp::Reverse(*l));
    let capo = details
        .children()
        .find(|c| c.has_tag_name("capo"))
        .and_then(|c| c.text())
        .and_then(|c| c.trim().parse().ok())
        .unwrap_or(0);
    let t = cantus_core::tab::Tuning {
        open: lines.into_iter().map(|(_, k)| k).collect(),
        capo,
    };
    t.is_valid().then_some(t)
}

/// r47:drummer (ADR 0183) — how many grace notes a note's rudiment writes before it: a
/// flam's one, a drag's two, a ruff's three.
pub fn graces(t: Option<&NoteTech>) -> usize {
    cantus_core::rudiment::of(t).map_or(0, |(id, _)| cantus_core::rudiment::graces_of(id))
}

/// r47:drummer — grace `k` of `n` before a note written `step`/`alter`/`octave`: a flam's an
/// eighth with its slash, a drag's and a ruff's beamed sixteenths, stems up (Weinberg's
/// *Guide to Standardized Drumset Notation*, PAS).
pub fn grace_note(
    n: usize,
    k: usize,
    pitch: (char, i8, i8),
    voice: usize,
    staff: Option<usize>,
) -> String {
    let (step, alter, octave) = pitch;
    let mut x = String::from(
        "      <note>
",
    );
    x.push_str(if n == 1 {
        "        <grace slash=\"yes\"/>
"
    } else {
        "        <grace/>
"
    });
    x.push_str(&format!(
        "        <pitch>
          <step>{step}</step>
"
    ));
    if alter != 0 {
        x.push_str(&format!(
            "          <alter>{alter}</alter>
"
        ));
    }
    x.push_str(&format!(
        "          <octave>{octave}</octave>
        </pitch>
        <voice>{voice}</voice>
"
    ));
    x.push_str(if n == 1 {
        "        <type>eighth</type>
"
    } else {
        "        <type>16th</type>
"
    });
    x.push_str(
        "        <stem>up</stem>
",
    );
    if let Some(s) = staff {
        x.push_str(&format!(
            "        <staff>{s}</staff>
"
        ));
    }
    if n > 1 {
        let b = match k {
            0 => "begin",
            k if k + 1 == n => "end",
            _ => "continue",
        };
        x.push_str(&format!(
            "        <beam number=\"1\">{b}</beam>
        <beam number=\"2\">{b}</beam>
"
        ));
    }
    x.push_str(
        "      </note>
",
    );
    x
}

/// r47:drummer — reading graces: the grace notes before a note of their pitch are its
/// rudiment (one a flam, two a drag, three or more a ruff); graces of another pitch — a
/// melody's ornaments — are left out, as before.
#[derive(Clone, Debug, Default)]
pub struct Graces {
    pending: Vec<u8>,
    offered: bool,
}

impl Graces {
    /// A grace note of `pitch` read.
    pub fn grace(&mut self, pitch: u8) {
        if self.offered {
            self.pending.clear();
            self.offered = false;
        }
        self.pending.push(pitch);
    }

    /// A note read (`chord`: it sounds with the note before): its techniques with the
    /// rudiment its graces make, where its stroke has none.
    pub fn note(&mut self, chord: bool, pitch: u8, t: Option<NoteTech>) -> Option<NoteTech> {
        if !chord && self.offered {
            self.pending.clear();
        }
        self.offered = true;
        let n = self.pending.iter().filter(|p| **p == pitch).count();
        if n == 0 {
            return t;
        }
        self.pending.retain(|p| *p != pitch);
        let id = match n {
            1 => tech::FLAM,
            2 => tech::DRAG,
            _ => tech::RUFF,
        };
        let mut x = t.unwrap_or_default();
        if x.get(Group::Stroke).is_none() {
            x = x.with(Tech::of(id));
        }
        x.non_empty()
    }
}
