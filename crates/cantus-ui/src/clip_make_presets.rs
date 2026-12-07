//! r46:clip-make — a user's *Make…* presets (*Save…* in the panel, ADR 0180 §5): per kind, a
//! JSON list in `data_dir()/make-presets/<kind>.json`, across projects and restarts. A file
//! that cannot be read is no presets (said nowhere: the factory ones are there).

use cantus_core::make::{Kind, UserPreset};
use std::path::{Path, PathBuf};

/// Where they are kept.
pub fn dir() -> PathBuf {
    crate::app::data_dir().join("make-presets")
}

fn file(dir: &Path, kind: Kind) -> PathBuf {
    dir.join(format!("{}.json", kind.id()))
}

/// The user's presets of `kind` in `dir`, in the order saved.
pub fn load(dir: &Path, kind: Kind) -> Vec<UserPreset> {
    std::fs::read_to_string(file(dir, kind))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<UserPreset>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.make.kind() == kind && p.make.is_valid())
        .collect()
}

/// Save `preset` in `dir` (one of the same name is replaced); written whole under a name of
/// its own and renamed, so a crash leaves the old list.
pub fn save(dir: &Path, preset: UserPreset) -> std::io::Result<()> {
    let kind = preset.make.kind();
    let mut all = load(dir, kind);
    all.retain(|p| p.name != preset.name);
    all.push(preset);
    std::fs::create_dir_all(dir)?;
    let text = serde_json::to_string_pretty(&all).map_err(std::io::Error::other)?;
    let part = file(dir, kind).with_extension("json.part");
    std::fs::write(&part, text)?;
    std::fs::rename(&part, file(dir, kind))
}

/// A name not taken among `kind`'s presets in `dir`: "Mío 1", "Mío 2"…
pub fn fresh_name(dir: &Path, kind: Kind, stem: &str) -> String {
    let taken = load(dir, kind);
    (1..)
        .map(|n| format!("{stem} {n}"))
        .find(|n| !taken.iter().any(|p| &p.name == n))
        .unwrap_or_else(|| stem.to_string())
}
