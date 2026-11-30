//! **A modelled kit written out as a sample pack** (round 43, BACKLOG §4c.3 item 2; ADR 0169's
//! second amendment): the physical drums bake themselves (`cantus_dsp::pulsus::bake`) and this
//! writes those takes out as a **DrumGizmo-shaped kit** — a folder another program can load,
//! with the physics that made it recorded inside.
//!
//! **Why DrumGizmo's shape.** It is an open format with a published layout, Cantus already
//! *reads* it (`drumgizmo`, `user_pack_dg` — written against the real DRSKit, which is in
//! `tests/fixtures/drskit_minimal`), and a folder of plain WAVs with XML beside them is the
//! one drum-kit shape nothing has to be bought to open. So the export comes back in through
//! *Install from a file…* like anybody else's kit, which is how the end-to-end test proves it:
//! out through this writer, back through the reader that was written for somebody else's files.
//!
//! **What a piece becomes.** One instrument a piece, its own channel (a baked take is the
//! piece's own lane, so there is nothing of the other pieces in it to bleed), and one WAV a
//! take — layer by layer, in order, with DrumGizmo's `power` read from the velocity the layer
//! was struck at. The takes of one layer share a power, which is exactly what DrumGizmo's
//! round robin is for: they are the drum's own successive strokes.
//!
//! **What it is not.** It is a sampled kit, with everything §4c.3 says a sampled kit cannot do
//! (the velocities quantised to the layers, the takes coming round again, no stroke on a head
//! that is still moving, and the pieces no longer answering each other). The physics is still
//! in Cantus; this is what you hand to someone who does not have it.

use cantus_dsp::pulsus::bake::Baked;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// A piece to write: what it is called in the kit, the key that plays it, and its bake.
pub struct Piece<'a> {
    /// The instrument's name, which is also its folder: letters, digits, `_` and `-` only
    /// (the XML, the file names and other programs' readers all have to live with it).
    pub name: String,
    /// The MIDI key the kit's midimap gives it (General MIDI: kick 36, snare 38, toms…).
    pub key: u8,
    pub bake: &'a Baked,
}

/// What was written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Written {
    /// The kit file, relative to the folder — what *Install from a file…* is given.
    pub kit_file: String,
    pub samples: usize,
    pub bytes: u64,
    /// Samples that had to be clamped on the way to 24 bits. The gain below is chosen so
    /// that this is zero; it is counted rather than assumed, and a test holds it at zero.
    pub clipped: u64,
    /// What every sample was multiplied by: 1 unless a stroke stood over full scale, in
    /// which case the whole kit is scaled by one number so nothing clips and the pieces keep
    /// their balance exactly. Said in the README and in `cantus-physics.json`.
    pub gain: f32,
}

/// A name a folder, a file and another program's XML reader can all take.
fn safe(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    out.truncate(48);
    if out.trim_matches('_').is_empty() {
        out = "Piece".into();
    }
    out
}

/// XML's five, so a kit's name can be anything the user typed.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// The velocity take `i` of a bake belongs to, and which layer that is.
fn layer_of(b: &Baked, i: usize) -> (usize, u8) {
    let per = b.per_layer.max(1);
    let l = (i / per).min(b.velocities.len().saturating_sub(1));
    (l, b.velocities.get(l).copied().unwrap_or(100))
}

/// Write `pieces` into `dir` as a DrumGizmo kit named `kit`.
///
/// `physics` is written beside it as `cantus-physics.json`, whole and unread: the caller is
/// the one that knows what the drums are made of, and a pack that cannot say what made it is
/// a pack nobody can go back from.
///
/// `on` is called as each sample is written (`done`, `all`) and `stop` gives up — a kit is
/// seconds of writing and hundreds of megabytes, so it belongs to a job with a bar.
pub fn export(
    dir: &Path,
    kit: &str,
    pieces: &[Piece<'_>],
    rate: u32,
    physics: &str,
    stop: &AtomicBool,
    on: &mut dyn FnMut(usize, usize),
) -> Result<Written, String> {
    if pieces.is_empty() {
        return Err("a kit with no pieces".into());
    }
    let names: Vec<String> = pieces.iter().map(|p| safe(&p.name)).collect();
    // Two pieces of one name would be one folder: the second's samples would land on the
    // first's. Numbered apart instead of refused, since a kit's names are not ours.
    let mut unique: Vec<String> = Vec::with_capacity(names.len());
    for n in names.iter() {
        let mut name = n.clone();
        // The number climbs until the name is free. It has to climb: a kit holding both
        // “Tom” twice *and* a “Tom-2” would otherwise ask for a name already taken for ever.
        let mut k = 2;
        while unique.contains(&name) {
            name = format!("{n}-{k}");
            k += 1;
        }
        unique.push(name);
    }
    let names = unique;
    let all: usize = pieces.iter().map(|p| p.bake.count()).sum();
    if all == 0 {
        return Err("a kit whose pieces hold no takes".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    // One gain for the whole kit, and only if something would clip: the pieces keep their
    // balance to the bit, which is the point of exporting the physics rather than a mix.
    let mut peak = 0.0f32;
    for p in pieces {
        for i in 0..p.bake.count() {
            for x in p.bake.nth(i).0 {
                peak = peak.max(x.abs());
            }
        }
    }
    // Full scale, less one step of 24 bits: at exactly 1.0 the last step has nowhere to go.
    const LIMIT: f32 = 1.0 - 1.0 / 8_388_608.0;
    let gain = if peak > LIMIT { LIMIT / peak } else { 1.0 };

    let mut out = Written {
        kit_file: format!("{}.xml", safe(kit)),
        gain,
        ..Written::default()
    };
    let mut done = 0usize;
    let mut scaled: Vec<f32> = Vec::new();
    for (p, name) in pieces.iter().zip(&names) {
        let folder = dir.join(name).join("samples");
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let mut samples: Vec<(String, f32, String)> = Vec::with_capacity(p.bake.count());
        for i in 0..p.bake.count() {
            if stop.load(Ordering::Relaxed) {
                return Err("stopped".into());
            }
            let (_, vel) = layer_of(p.bake, i);
            let take = p.bake.nth(i).0;
            scaled.clear();
            scaled.extend(take.iter().map(|x| x * gain));
            let file = format!("{}-{name}.wav", i + 1);
            let at = folder.join(&file);
            out.clipped += crate::wav::write_24(&at, rate, 1, &scaled)?;
            out.bytes += std::fs::metadata(&at).map(|m| m.len()).unwrap_or(0);
            out.samples += 1;
            done += 1;
            on(done, all);
            // DrumGizmo chooses by `power`, 0 to 1: the velocity the layer was struck at.
            samples.push((
                format!("{name}-{}", i + 1),
                vel as f32 / 127.0,
                format!("samples/{file}"),
            ));
        }
        write_instrument(&dir.join(name).join(format!("{name}.xml")), name, &samples)?;
    }
    write_kit(dir, &out.kit_file, kit, &names)?;
    write_midimap(dir, pieces, &names)?;
    std::fs::write(dir.join("cantus-physics.json"), physics)
        .map_err(|e| format!("cantus-physics.json: {e}"))?;
    std::fs::write(
        dir.join("README.md"),
        readme(kit, pieces, &names, rate, &out),
    )
    .map_err(|e| format!("README.md: {e}"))?;
    Ok(out)
}

/// One instrument's file: its samples, each with its power and its one channel.
fn write_instrument(
    path: &Path,
    name: &str,
    samples: &[(String, f32, String)],
) -> Result<(), String> {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str(&format!(
        "<instrument version=\"2.0\" name=\"{}\">\n <samples>\n",
        esc(name)
    ));
    for (sname, power, file) in samples {
        x.push_str(&format!(
            "  <sample name=\"{}\" power=\"{power:.6}\">\n   <audiofile channel=\"{}\" file=\"{}\" filechannel=\"1\"/>\n  </sample>\n",
            esc(sname),
            esc(name),
            esc(file)
        ));
    }
    x.push_str(" </samples>\n</instrument>\n");
    std::fs::write(path, x).map_err(|e| format!("{}: {e}", path.display()))
}

/// The kit file: a channel a piece, and each instrument its own channel — a baked take is the
/// piece's own lane, so there is nothing of the others in it for a bleed fader to pull down.
fn write_kit(dir: &Path, file: &str, kit: &str, names: &[String]) -> Result<(), String> {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str(&format!(
        "<drumkit name=\"{}\" description=\"{} \u{2014} Tympanum's physical drums, baked\">\n  <channels>\n",
        esc(kit),
        esc(kit)
    ));
    for n in names {
        x.push_str(&format!("    <channel name=\"{}\"/>\n", esc(n)));
    }
    x.push_str("  </channels>\n  <instruments>\n");
    for n in names {
        x.push_str(&format!(
            "    <instrument name=\"{0}\" file=\"{0}/{0}.xml\">\n      <channelmap in=\"{0}\" out=\"{0}\" main=\"true\"/>\n    </instrument>\n",
            esc(n)
        ));
    }
    x.push_str("  </instruments>\n</drumkit>\n");
    let path = dir.join(file);
    std::fs::write(&path, x).map_err(|e| format!("{}: {e}", path.display()))
}

/// The keys: the same ones the kit plays on in Cantus, so a groove written here plays there.
fn write_midimap(dir: &Path, pieces: &[Piece<'_>], names: &[String]) -> Result<(), String> {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<midimap>\n");
    for (p, n) in pieces.iter().zip(names) {
        x.push_str(&format!(
            "  <map note=\"{}\" instr=\"{}\"/>\n",
            p.key,
            esc(n)
        ));
    }
    x.push_str("</midimap>\n");
    let path = dir.join("Midimap.xml");
    std::fs::write(&path, x).map_err(|e| format!("{}: {e}", path.display()))
}

/// What the folder says about itself: where it came from, what it can and cannot do, and the
/// licence. English, because it leaves Cantus and goes wherever the user sends it.
fn readme(kit: &str, pieces: &[Piece<'_>], names: &[String], rate: u32, w: &Written) -> String {
    let mut s = format!("# {kit} — a Tympanum kit, baked\n\n");
    s.push_str(
        "Every WAV here is a stroke of a **physically modelled** drum, rendered by Cantus's\n\
         Tympanum (model 7, the struck drum) — not a recording of one, and not a fit of a\n\
         recording either: each file is the model's own output, sample for sample.\n\n\
         The folder is a DrumGizmo kit, so DrumGizmo and anything else that reads the format\n\
         can load it, and *Install from a file…* brings it back into Cantus as a sample kit.\n\n",
    );
    s.push_str(&format!(
        "- Kit file: `{}` (its keys are in `Midimap.xml`)\n- {} pieces, {} samples, {:.1} MB, {rate} Hz, 24-bit mono\n",
        w.kit_file,
        pieces.len(),
        w.samples,
        w.bytes as f64 / (1024.0 * 1024.0)
    ));
    if w.gain < 1.0 {
        s.push_str(&format!(
            "- Every sample is multiplied by {:.4} so that nothing clips at 24 bits. One number for\n  the whole kit, so the pieces keep their balance exactly.\n",
            w.gain
        ));
    }
    s.push_str("\n## The pieces\n\n");
    for (p, n) in pieces.iter().zip(names) {
        s.push_str(&format!(
            "- **{n}** — key {}, {} velocity layers, {} takes each ({} samples)\n",
            p.key,
            p.bake.velocities.len(),
            p.bake.per_layer,
            p.bake.count()
        ));
    }
    s.push_str(
        "\n## What a sample pack cannot do\n\n\
         The drums that made this are still physics; these files are a sampled kit of them, and\n\
         a sampled kit has limits the model does not:\n\n\
         - a velocity between two layers plays the layer under it;\n\
         - after the takes of a layer, a stroke comes round again;\n\
         - a stroke never meets a head that is still moving from the last one;\n\
         - the pieces no longer answer each other (no snare buzzing under the kick).\n\n\
         `cantus-physics.json` holds the parameters the drums were made of, so the kit can be\n\
         made again — with any velocity, any number of strokes and every piece hearing the\n\
         others — in Cantus.\n\n\
         ## Licence\n\n\
         These sounds were generated by your copy of Cantus from physical models; they are\n\
         yours, to use, change and sell, with no condition and no credit asked. Cantus's own\n\
         sound packs are free forever.\n",
    );
    s
}

/// Where a kit would be written by default under `root`: a folder named after the kit.
pub fn folder_for(root: &Path, kit: &str) -> PathBuf {
    root.join(safe(kit))
}

#[cfg(test)]
#[path = "tympanum_pack_tests.rs"]
mod tests;
