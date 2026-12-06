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
    /// Slots left out, by name: combined articulations, more than a map holds.
    pub skipped: Vec<String>,
    /// r45 fix-engine (review C-3) — every slot Cantus left out or cannot send whole, and why:
    /// what the import tells the user (never a silent drop).
    pub left_out: Vec<LeftOut>,
}

/// r45 fix-engine (review C-3) — a slot left out, or kept without something it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub slot: String,
    pub why: Skip,
}

/// Why a slot is in [`Imported::left_out`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Skip {
    /// It plays several articulations at once: no one technique (left out).
    Combined,
    /// The map holds no more techniques (left out).
    Full,
    /// It routes its notes to MIDI channel `channel` (0-based, as Cubase stores it): a technique
    /// map sends messages, it moves no notes (kept, without the channel).
    Channel { channel: u8 },
    /// One of its output messages is of a kind a map does not send (poly or channel pressure,
    /// pitch bend: `status` its high nibble), so it was kept without it.
    Unsendable { status: u8 },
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

/// A slot's output messages, and what of it a map cannot send (r45 fix-engine, C-3): the
/// statuses of the messages it left out, and the MIDI channel its action routes notes to.
fn outs(slot: roxmltree::Node) -> (Vec<TechOut>, Vec<u8>, Option<u8>) {
    let Some(action) = slot
        .children()
        .find(|c| c.has_tag_name("obj") && c.attribute("name") == Some("action"))
    else {
        return (Vec::new(), Vec::new(), None);
    };
    let channel = int(action, "channel")
        .filter(|c| (0..16).contains(c))
        .map(|c| c as u8);
    let Some(msgs) = member(action, "midiMessages") else {
        return (Vec::new(), Vec::new(), channel);
    };
    let mut unsent = Vec::new();
    let out = objs(msgs)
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
                other => {
                    unsent.push(other as u8);
                    return None;
                }
            })
        })
        .take(MAX_OUTS)
        .collect();
    (out, unsent, channel)
}

/// r45 fix-engine (review C-3) — the keys the roll hides: the library's key-switch zone, the
/// largest run of key-switches with no octave's gap between them (the lowest run on a tie). A
/// key-switch an octave or more from the others is left visible rather than hiding the
/// playing range between them.
fn zone(keys: &[u8]) -> Option<(u8, u8)> {
    let mut k: Vec<u8> = keys.to_vec();
    k.sort_unstable();
    k.dedup();
    let mut best: Option<(usize, u8, u8)> = None;
    let mut i = 0;
    while i < k.len() {
        let mut j = i;
        while j + 1 < k.len() && k[j + 1] - k[j] < 12 {
            j += 1;
        }
        let n = j - i + 1;
        if best.is_none_or(|(m, _, _)| n > m) {
            best = Some((n, k[i], k[j]));
        }
        i = j + 1;
    }
    best.map(|(_, lo, hi)| (lo, hi))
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
    let mut left_out: Vec<LeftOut> = Vec::new();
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
        let (out, unsent, channel) = outs(slot);
        // r45 fix-engine (C-3): what a map cannot send, said.
        let said = |left_out: &mut Vec<LeftOut>| {
            if let Some(channel) = channel {
                left_out.push(LeftOut {
                    slot: slot_name.clone(),
                    why: Skip::Channel { channel },
                });
            }
            for status in &unsent {
                left_out.push(LeftOut {
                    slot: slot_name.clone(),
                    why: Skip::Unsendable { status: *status },
                });
            }
        };
        let was_first = std::mem::replace(&mut first, false);
        if arts.is_empty() && was_first {
            said(&mut left_out);
            map.default = out;
            if let Some(k) = remote {
                keys.push(LiveKey { key: k, tech: None });
            }
            continue;
        }
        if arts.len() > 1 || map.entries.len() >= cantus_core::play_profile_map::MAX_ENTRIES {
            left_out.push(LeftOut {
                slot: slot_name.clone(),
                why: if arts.len() > 1 {
                    Skip::Combined
                } else {
                    Skip::Full
                },
            });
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
                    left_out.push(LeftOut {
                        slot: slot_name.clone(),
                        why: Skip::Full,
                    });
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
                let g = if group > 0 {
                    Group::Colour
                } else {
                    Group::Stroke
                };
                // r45 fix-engine (review A-M5): the id carries the group.
                let id = TechId::own(g, map.own.len() as u16);
                map.own.push(OwnTech {
                    n: id.0 & 0x3FFF,
                    name: label,
                    group: g as u8,
                });
                id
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
        said(&mut left_out);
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
    map.hidden_keys = zone(&ks); // r45 fix-engine (C-3)
    map.check()?;
    keys.truncate(cantus_core::notation::MAX_LIVE_KEYS);
    let live = (!keys.is_empty()).then_some(LiveTech { keys, pedal: None });
    Ok(Imported {
        name,
        map,
        live,
        skipped,
        left_out,
    })
}
