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

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::make::{MakeKind, StutterSettings};

    #[test]
    fn a_saved_preset_is_read_back_by_a_later_load_and_a_name_is_replaced() {
        let d = tempfile::tempdir().unwrap();
        let p = |name: &str, steps: u8| UserPreset {
            name: name.into(),
            bars: 2,
            make: MakeKind::Stutter(StutterSettings {
                steps,
                ..StutterSettings::default()
            }),
        };
        assert_eq!(fresh_name(d.path(), Kind::Stutter, "Mío"), "Mío 1");
        save(d.path(), p("Mío 1", 3)).unwrap();
        save(d.path(), p("Mío 2", 5)).unwrap();
        save(d.path(), p("Mío 1", 6)).unwrap();
        let back = load(d.path(), Kind::Stutter);
        assert_eq!(back.len(), 2);
        assert_eq!(back[1], p("Mío 1", 6), "a name saved again is replaced");
        assert_eq!(fresh_name(d.path(), Kind::Stutter, "Mío"), "Mío 3");
        // Another kind's list is its own; a damaged file is no presets.
        assert!(load(d.path(), Kind::Riser).is_empty());
        std::fs::write(d.path().join("riser.json"), "{not json").unwrap();
        assert!(load(d.path(), Kind::Riser).is_empty());
    }
}
