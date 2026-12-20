//! The user's own Fluctus shapes (round 51, ADR 0194): files in the data folder
//! (`data_dir()/shapes/fluctus/*.shape`, JSON), across projects, under *Mine* in the
//! library. Saving one changes no project (as saving a preset does not); putting one on a
//! Fluctus is the core's one command (`cantus_core::fx::fluctus_shapes::shape_command`).
//!
//! Read in the file names' order (never the folder's listing order, which differs between
//! file systems); a file that does not read is left out and counted.

use cantus_core::fx::fluctus_shapes::{sanitize, ShapePoint};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The extension of a saved shape.
pub const EXT: &str = "shape";

/// Where the user's shapes live.
pub fn user_dir() -> PathBuf {
    crate::app::data_dir().join("shapes").join("fluctus")
}

/// A shape on disk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct ShapeFile {
    name: String,
    points: Vec<ShapePoint>,
}

/// One of the user's shapes: its name, its file's name and its points.
#[derive(Clone, Debug, PartialEq)]
pub struct UserShape {
    pub name: String,
    pub file: String,
    pub points: Vec<ShapePoint>,
}

/// The user's shapes in `dir`, by file name, and how many files did not read.
pub fn read_dir(dir: &Path) -> (Vec<UserShape>, usize) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return (Vec::new(), 0);
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(EXT))
        .collect();
    paths.sort();
    let mut bad = 0;
    let mut out = Vec::new();
    for p in paths {
        let read = std::fs::read_to_string(&p)
            .ok()
            .and_then(|t| serde_json::from_str::<ShapeFile>(&t).ok())
            .filter(|f| !f.points.is_empty());
        match read {
            Some(f) => out.push(UserShape {
                name: f.name,
                file: p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                points: sanitize(&f.points),
            }),
            None => bad += 1,
        }
    }
    (out, bad)
}

/// A file name for `name`: its letters and digits, the rest as dashes, never empty.
fn stem(name: &str) -> String {
    let mut s: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_lowercase();
    if s.is_empty() {
        "shape".into()
    } else {
        s
    }
}

/// Save `points` as `name` in `dir`, under a file name no other shape has; the file's name.
pub fn save(dir: &Path, name: &str, points: &[ShapePoint]) -> std::io::Result<String> {
    std::fs::create_dir_all(dir)?;
    let base = stem(name);
    let mut file = format!("{base}.{EXT}");
    let mut n = 2;
    while dir.join(&file).exists() {
        file = format!("{base}-{n}.{EXT}");
        n += 1;
    }
    let body = ShapeFile {
        name: name.trim().to_string(),
        points: sanitize(points),
    };
    let text = serde_json::to_string_pretty(&body).map_err(std::io::Error::other)?;
    // Written whole beside it, then moved in: a crash never leaves half a shape.
    let tmp = dir.join(format!(".{file}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, dir.join(&file))?;
    Ok(file)
}

/// Take the shape in `file` away.
pub fn delete(dir: &Path, file: &str) -> std::io::Result<()> {
    std::fs::remove_file(dir.join(file))
}

/// A name for the next shape saved: «My shape», «My shape 2» … the first not taken.
pub fn next_name(base: &str, taken: &[UserShape]) -> String {
    if !taken.iter().any(|s| s.name == base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|c| !taken.iter().any(|s| &s.name == c))
        .unwrap_or_else(|| base.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_saved_reads_back_in_name_order() {
        let d = tempfile::tempdir().unwrap();
        let a = save(
            d.path(),
            "Zig zag",
            &[[0.0, 1.0, 0.0, 2.0], [0.5, 0.0, 0.0, 2.0]],
        )
        .unwrap();
        let b = save(d.path(), "Zig zag", &[[0.0, 0.2, 0.3, 0.0]]).unwrap();
        let c = save(d.path(), "  ", &[[0.0, 2.0, 0.0, 0.0]]).unwrap();
        assert_eq!(
            (a.as_str(), b.as_str(), c.as_str()),
            ("zig-zag.shape", "zig-zag-2.shape", "shape.shape")
        );
        std::fs::write(d.path().join("broken.shape"), "{").unwrap();
        let (got, bad) = read_dir(d.path());
        assert_eq!(bad, 1);
        let files: Vec<&str> = got.iter().map(|s| s.file.as_str()).collect();
        assert_eq!(files, ["shape.shape", "zig-zag-2.shape", "zig-zag.shape"]);
        assert_eq!(got[0].points, vec![[0.0, 1.0, 0.0, 0.0]], "made safe");
        assert_eq!(got[2].name, "Zig zag");
        delete(d.path(), &a).unwrap();
        assert_eq!(read_dir(d.path()).0.len(), 2);
        assert_eq!(next_name("Zig zag", &got), "Zig zag 2");
    }
}
