//! r45:roll-views — Cubase's Expression Maps in (ADR 0172): a `.expressionmap` file becomes a
//! hosted instrument's technique map (`TechMap`, ADR 0170) and its remote keys a live
//! key-switch zone.
//!
//! Steinberg publishes no schema; the layout read here is the files' own, as Cubase writes
//! them (verified against real maps under the MIT licence, `tests/outside/`): an
//! `<InstrumentMap>` whose `slots` member lists `PSoundSlot` objects, each with
//!
//! - `remote` (`PSlotThruTrigger`): the key (`data1`, −1 none) that chooses the slot live;
//! - `action` (`PSlotMidiAction`) and its `midiMessages`: `POutputEvent`s — `status` 144 a
//!   note-on (`data1` the key, `data2` the velocity), 176 a controller, 192 a program change;
//! - `sv`: the `USlotVisuals` (articulations) the slot plays — `text` (the symbol's words),
//!   `description`, `group` (Cubase's exclusive group, 0–3);
//! - `name`'s `s`: the slot's name.
//!
//! The first slot is the ordinario (the map's default) when it plays no articulation. Every
//! other slot of one articulation, or of none, maps to a technique: a Cantus one when its
//! words — the symbol's text, the slot's name, the articulation's description, in that order —
//! name one (*pizz.*, *legato*, *con sord.*, *trem* …) and no slot took it before; else one of
//! the track's own, named after the slot. A slot that combines articulations has no single
//! technique: it is reported, not guessed.

use cantus_core::notation::{LiveKey, LiveTech};
use cantus_core::play_profile::{tech, Group, TechId};
use cantus_core::play_profile_map::{OwnTech, TechMap, TechMapEntry, TechOut, MAX_OUTS};

/// What an import made.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub name: String,
    pub map: TechMap,
    /// The slots' remote keys as a live zone (`None` when the map has none).
    pub live: Option<LiveTech>,
    /// Slots left out, by name: combined articulations, a technique mapped twice, more than a
    /// map holds.
    pub skipped: Vec<String>,
}

/// The words Expression Maps name articulations with, and Cantus's technique for them.
fn known(words: &str) -> Option<TechId> {
    let w = words.trim().trim_end_matches('.').to_lowercase();
    Some(match w.as_str() {
        "pizz" | "pizzicato" => tech::PIZZICATO,
        "legato" | "leg" | "slur" => tech::LEGATO,
        "stacc" | "staccato" | "stac" => tech::STACCATO,
        "staccatissimo" => tech::STACCATISSIMO,
        "spicc" | "spiccato" => tech::SPICCATO,
        "trem" | "tremolo" => tech::TREMOLO,
        "con sord" | "con sordino" | "mute" | "muted" => tech::CON_SORDINO,
        "sul pont" | "sul ponticello" => tech::SUL_PONTICELLO,
        "sul tasto" => tech::SUL_TASTO,
        "col legno" | "col legno battuto" => tech::COL_LEGNO,
        "col legno tratto" => tech::COL_LEGNO_TRATTO,
        "harm" | "harmonic" | "harmonics" => tech::HARMONIC,
        "marc" | "marcato" | "strong accent" => tech::MARCATO,
        "acc" | "accent" | "accented" => tech::ACCENT,
        "loure" | "louré" | "mezzo staccato" => tech::LOURE,
        "portato" => tech::PORTATO,
        "bartok" | "bartok pizz" | "snap pizz" => tech::BARTOK,
        "flaut" | "flautando" => tech::FLAUTANDO,
        "detache" | "détaché" => tech::DETACHE,
        "sus" | "sustain" | "long" | "longs" | "arco" | "open" | "normal" | "ord" | "ordinario" => {
            tech::SUSTAIN
        }
        "palm mute" | "pm" | "p.m" => tech::PALM_MUTE,
        "dead" | "dead note" | "ghost" => tech::DEAD_NOTE,
        "chop" => tech::CHOP,
        _ => return None,
    })
}

fn val<'a>(n: roxmltree::Node<'a, 'a>, tag: &str, name: &str) -> Option<&'a str> {
    n.children()
        .find(|c| c.has_tag_name(tag) && c.attribute("name") == Some(name))
        .and_then(|c| c.attribute("value"))
}

fn int(n: roxmltree::Node, name: &str) -> Option<i32> {
    val(n, "int", name).and_then(|v| v.parse().ok())
}

fn member<'a>(n: roxmltree::Node<'a, 'a>, name: &str) -> Option<roxmltree::Node<'a, 'a>> {
    n.children()
        .find(|c| c.has_tag_name("member") && c.attribute("name") == Some(name))
}

fn objs<'a>(n: roxmltree::Node<'a, 'a>) -> impl Iterator<Item = roxmltree::Node<'a, 'a>> {
    n.children()
        .filter(|c| c.has_tag_name("list"))
        .flat_map(|l| l.children().filter(|c| c.has_tag_name("obj")))
}

/// A slot's output messages.
fn outs(slot: roxmltree::Node) -> Vec<TechOut> {
    let Some(action) = slot
        .children()
        .find(|c| c.has_tag_name("obj") && c.attribute("name") == Some("action"))
    else {
        return Vec::new();
    };
    let Some(msgs) = member(action, "midiMessages") else {
        return Vec::new();
    };
    objs(msgs)
        .filter_map(|e| {
            let status = int(e, "status")?;
            let d1 = int(e, "data1").unwrap_or(0).clamp(0, 127) as u8;
            let d2 = int(e, "data2").unwrap_or(0).clamp(0, 127) as u8;
            Some(match status & 0xF0 {
                0x90 => TechOut::Key {
                    key: d1,
                    velocity: d2.max(1),
                },
                0xB0 => TechOut::Cc { cc: d1, value: d2 },
                0xC0 => TechOut::Program { program: d1 },
                _ => return None,
            })
        })
        .take(MAX_OUTS)
        .collect()
}

/// Read a `.expressionmap` file's text.
pub fn read(xml: &str) -> Result<Imported, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if !root.has_tag_name("InstrumentMap") {
        return Err("not an Expression Map (no <InstrumentMap>)".into());
    }
    let name = val(root, "string", "name").unwrap_or("").to_string();
    let slots = member(root, "slots").ok_or("no sound slots")?;
    let mut map = TechMap::default();
    let mut keys: Vec<LiveKey> = Vec::new();
    let mut skipped = Vec::new();
    let mut first = true;
    for slot in objs(slots).filter(|o| o.attribute("class") == Some("PSoundSlot")) {
        let slot_name = member(slot, "name")
            .and_then(|m| val(m, "string", "s"))
            .unwrap_or("")
            .to_string();
        let arts: Vec<roxmltree::Node> = member(slot, "sv")
            .map(|m| objs(m).collect())
            .unwrap_or_default();
        let remote = slot
            .children()
            .find(|c| c.has_tag_name("obj") && c.attribute("name") == Some("remote"))
            .and_then(|r| int(r, "data1"))
            .filter(|k| (0..=127).contains(k))
            .map(|k| k as u8);
        let out = outs(slot);
        let was_first = std::mem::replace(&mut first, false);
        if arts.is_empty() && was_first {
            map.default = out;
            if let Some(k) = remote {
                keys.push(LiveKey { key: k, tech: None });
            }
            continue;
        }
        if arts.len() > 1 || map.entries.len() >= cantus_core::play_profile_map::MAX_ENTRIES {
            skipped.push(slot_name);
            continue;
        }
        let (text, desc, group) = match arts.first() {
            Some(a) => (
                val(*a, "string", "text").unwrap_or(""),
                val(*a, "string", "description").unwrap_or(""),
                int(*a, "group").unwrap_or(0),
            ),
            None => ("", "", 0),
        };
        let named = known(text)
            .or_else(|| known(&slot_name))
            .or_else(|| known(desc))
            .filter(|id| !map.entries.iter().any(|e| e.tech == *id));
        let id = match named {
            Some(id) => id,
            None => {
                if map.own.len() >= cantus_core::play_profile_map::MAX_OWN {
                    skipped.push(slot_name);
                    continue;
                }
                let label = [slot_name.as_str(), desc, text]
                    .into_iter()
                    .find(|s| !s.trim().is_empty())
                    .unwrap_or("?")
                    .trim()
                    .chars()
                    .take(40)
                    .collect::<String>();
                let n = map.own.len() as u16;
                let g = if group > 0 {
                    Group::Colour
                } else {
                    Group::Stroke
                };
                map.own.push(OwnTech {
                    n,
                    name: label,
                    group: g as u8,
                });
                TechId::user(n)
            }
        };
        if let Some(k) = remote {
            if !keys.iter().any(|x| x.key == k) {
                keys.push(LiveKey {
                    key: k,
                    tech: Some(id.name()),
                });
            }
        }
        map.entries.push(TechMapEntry { tech: id, out });
    }
    // The keys the library's key-switches sit on: hidden from the roll.
    let ks: Vec<u8> = map
        .entries
        .iter()
        .flat_map(|e| e.out.iter())
        .chain(map.default.iter())
        .filter_map(|o| match o {
            TechOut::Key { key, .. } => Some(*key),
            _ => None,
        })
        .collect();
    map.hidden_keys = ks.iter().min().zip(ks.iter().max()).map(|(a, b)| (*a, *b));
    map.check()?;
    keys.truncate(cantus_core::notation::MAX_LIVE_KEYS);
    let live = (!keys.is_empty()).then_some(LiveTech { keys, pedal: None });
    Ok(Imported {
        name,
        map,
        live,
        skipped,
    })
}
