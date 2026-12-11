//! The user's preference files read by more than one release (ADR 0184, round 48).
//!
//! `appearance.json` and `settings.json` are one per machine: a build being tried and the
//! release installed beside it share them, and a user may go back to an older release. Two
//! things must then hold:
//!
//! - **An older release reads what this one writes.** It reads an enum strictly, so one
//!   choice it has never heard of would cost it the whole file — every theme the user made,
//!   in `appearance.json`. A value a released build cannot read is written as the nearest it
//!   can, with the real one beside it under [`KEY`], where an older release never looks
//!   ([`text`], [`read`]). **A new variant of an enum that a release already writes gets a
//!   row in [`APPEARANCE`] or [`SETTINGS`].**
//! - **This one reads what a newer one wrote**, or a file edited by hand: a value it cannot
//!   read keeps its default and everything else stays the user's ([`lenient`]).

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

/// The key the real values are kept under.
pub const KEY: &str = "newer";

/// A value new in this release: where it is, what it is and what an older one reads in its
/// place (both as JSON).
pub type Row = (&'static [&'static str], &'static str, &'static str);

/// `appearance.json`'s values that beta.22 cannot read.
pub const APPEARANCE: &[Row] = &[(&["fader"], r#""StudioLine""#, r#""Studio""#)];

/// `settings.json`'s. A kind's whole knob choice comes before its finish alone: what an
/// older release reads is then *its* default, which this one knows as Calma when it comes
/// back (`views::owner_look_desk::settle`).
pub const SETTINGS: &[Row] = &[
    (
        &["look", "knobs_dark"],
        r#"{"finish":"Calm","line":"None"}"#,
        r#"{"finish":"Glow","line":"None"}"#,
    ),
    (
        &["look", "knobs_light"],
        r#"{"finish":"Calm","line":"None"}"#,
        r#"{"finish":"Crisp","line":"Fine1"}"#,
    ),
    (&["look", "knobs_dark", "finish"], r#""Calm""#, r#""Glow""#),
    (
        &["look", "knobs_light", "finish"],
        r#""Calm""#,
        r#""Crisp""#,
    ),
    (&["look", "strip_head"], r#""Bright""#, r#""Equal""#),
];

fn at<'a>(v: &'a mut Value, path: &[&str]) -> Option<&'a mut Value> {
    path.iter().try_fold(v, |v, k| v.get_mut(*k))
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// Make `v`, a preferences file about to be written, one an older release reads.
fn write(v: &mut Value, rows: &[Row]) {
    let mut kept = Map::new();
    for (path, now, then) in rows {
        if let Some(x) = at(v, path).filter(|x| **x == json(now)) {
            kept.insert(path.join("."), std::mem::replace(x, json(then)));
        }
    }
    if let Some(file) = v.as_object_mut().filter(|_| !kept.is_empty()) {
        file.insert(KEY.into(), Value::Object(kept));
    }
}

/// `file`'s text, one an older release reads. (Through its text, not `to_value`: a number
/// is written as short as the type that holds it says it.)
pub fn text<T: Serialize>(file: &T, rows: &[Row]) -> serde_json::Result<String> {
    let mut v: Value = serde_json::from_str(&serde_json::to_string(file)?)?;
    write(&mut v, rows);
    serde_json::to_string_pretty(&v)
}

/// Bring back what [`write`] set aside — unless an older release has changed it since.
pub fn read(v: &mut Value, rows: &[Row]) {
    let Some(kept) = v.as_object_mut().and_then(|f| f.remove(KEY)) else {
        return;
    };
    for (path, now, then) in rows {
        if kept.get(path.join(".")) != Some(&json(now)) {
            continue;
        }
        if let Some(x) = at(v, path).filter(|x| **x == json(then)) {
            *x = json(now);
        }
    }
}

/// As much of `file` as a `T` can hold: each value that cannot be read is left at its
/// default, however deep it is, and the rest are kept. An item of a list that cannot be
/// read even so is left out.
pub fn lenient<T: Serialize + DeserializeOwned + Default>(file: Value) -> Option<T> {
    let ok = |v: &Value| T::deserialize(v).is_ok();
    let mut root = serde_json::to_value(T::default()).ok()?;
    graft(&mut root, &mut Vec::new(), file, &ok);
    T::deserialize(&root).ok()
}

enum Step {
    Key(String),
    Item(usize),
}

fn spot<'a>(root: &'a mut Value, path: &[Step]) -> &'a mut Value {
    path.iter().fold(root, |v, s| match s {
        Step::Key(k) => &mut v[k.as_str()],
        Step::Item(i) => &mut v[*i],
    })
}

/// Put `value` where `path` says if the whole still reads; else as much of it as does.
/// Returns whether anything was put there; where nothing was, what was there is back.
fn graft(
    root: &mut Value,
    path: &mut Vec<Step>,
    value: Value,
    ok: &dyn Fn(&Value) -> bool,
) -> bool {
    let was = std::mem::replace(spot(root, path), value.clone());
    if ok(root) {
        return true;
    }
    match value {
        Value::Object(fields) => {
            let base = match &was {
                Value::Object(_) => was.clone(),
                _ => Value::Object(Map::new()),
            };
            *spot(root, path) = base;
            // What it may hold less than, and which of its fields are then still to be put.
            let left = if ok(root) {
                Some(fields)
            } else {
                without(root, path, &fields, ok)
            };
            if let Some(left) = left {
                for (k, v) in left {
                    let had = spot(root, path).get(&k).is_some();
                    path.push(Step::Key(k.clone()));
                    let put = graft(root, path, v, ok);
                    path.pop();
                    if !put && !had {
                        if let Some(o) = spot(root, path).as_object_mut() {
                            o.remove(&k);
                        }
                    }
                }
                return true;
            }
        }
        Value::Array(items) => {
            *spot(root, path) = Value::Array(Vec::new());
            if ok(root) {
                for v in items {
                    let Some(list) = spot(root, path).as_array_mut() else {
                        break;
                    };
                    let i = list.len();
                    list.push(Value::Null);
                    path.push(Step::Item(i));
                    let put = graft(root, path, v, ok);
                    path.pop();
                    if let Some(list) = spot(root, path).as_array_mut().filter(|_| !put) {
                        list.pop();
                    }
                }
                return true;
            }
        }
        _ => {}
    }
    *spot(root, path) = was;
    false
}

/// A struct whose fields have no default (one of the user's themes) cannot be begun empty: put
/// `fields` where `path` says without the one that cannot be read, or the two, and return
/// those. `None`, and nothing said of what is there, when that is not enough.
fn without(
    root: &mut Value,
    path: &[Step],
    fields: &Map<String, Value>,
    ok: &dyn Fn(&Value) -> bool,
) -> Option<Map<String, Value>> {
    let keys: Vec<&String> = fields.keys().collect();
    let one = keys.iter().map(|k| vec![*k]);
    let two = (0..keys.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    for out in one.chain(two.map(|(i, j)| vec![keys[j], keys[i]])) {
        let (out, kept): (Map<_, _>, Map<_, _>) = fields
            .clone()
            .into_iter()
            .partition(|(k, _)| out.contains(&k));
        *spot(root, path) = Value::Object(kept);
        if ok(root) {
            return Some(out);
        }
    }
    None
}

/// Keep a copy of a preferences file that cannot be wholly read, beside it, before anything
/// is written over it: `appearance.json.bak`.
pub fn back_up(path: &std::path::Path) {
    let mut to = path.as_os_str().to_owned();
    to.push(".bak");
    if let Err(e) = std::fs::copy(path, &to) {
        log::warn!("cannot copy {} to a .bak: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::appearance::Appearance;
    use crate::kit::fader::FaderCap;
    use crate::kit::knob_slate::{KnobChoice, KnobFinish, LightLine};
    use crate::settings::Settings;
    use crate::theme::Theme;
    use crate::views::appearance_file;
    use crate::views::owner_look_more::StripHead;

    /// What beta.22 (private 2fc46872b) reads where this release has more to say.
    const CAPS_22: [&str; 7] = [
        "Graphite", "Console", "Studio", "Lapis", "Ivory", "Metal", "Chrome",
    ];
    const FINISHES_22: [&str; 2] = ["Glow", "Crisp"];
    const HEADS_22: [&str; 3] = ["Equal", "Band", "Classic"];

    fn text<'a>(v: &'a Value, path: &[&str]) -> &'a str {
        path.iter().fold(v, |v, k| &v[*k]).as_str().expect("a word")
    }

    /// Whatever the user picks, beta.22 can read both files; and this release reads its
    /// own choice back.
    #[test]
    fn beta_22_reads_what_this_release_writes_and_nothing_chosen_is_lost() {
        for cap in FaderCap::ALL {
            let a = Appearance {
                fader: cap,
                themes: vec![crate::theme::slate()],
                ..Appearance::default()
            };
            let json = a.to_json();
            let v: Value = serde_json::from_str(&json).unwrap();
            let cap22 = text(&v, &["fader"]);
            assert!(CAPS_22.contains(&cap22), "{cap22}");
            assert_eq!(Appearance::from_json(&json).unwrap(), a);
        }
        let dir = tempfile::tempdir().unwrap();
        let path = crate::settings::settings_path(dir.path());
        for finish in KnobFinish::ALL {
            for line in LightLine::ALL {
                for head in StripHead::ALL {
                    let mut s = Settings::default();
                    s.look.knobs_dark = KnobChoice { finish, line };
                    s.look.knobs_light = KnobChoice { finish, line };
                    s.look.more.strip_head = head;
                    s.save(&path).unwrap();
                    let v: Value =
                        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
                    for k in ["knobs_dark", "knobs_light"] {
                        let f = text(&v, &["look", k, "finish"]);
                        assert!(FINISHES_22.contains(&f), "{f}");
                    }
                    let h = text(&v, &["look", "strip_head"]);
                    assert!(HEADS_22.contains(&h), "{h}");
                    assert_eq!(Settings::load(&path), s);
                }
            }
        }
    }

    /// There and back: beta.22 opens the files, writes them its own way (nothing of ours in
    /// them), and this release still shows its knobs; what was changed there stays changed.
    #[test]
    fn a_visit_to_beta_22_costs_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = crate::settings::settings_path(dir.path());
        Settings::default().save(&path).unwrap();
        let visit = |change: &dyn Fn(&mut Value)| {
            let mut v: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            v.as_object_mut().unwrap().remove(KEY);
            v["look"].as_object_mut().unwrap().remove("desk");
            change(&mut v);
            std::fs::write(&path, v.to_string()).unwrap();
            Settings::load(&path)
        };
        assert_eq!(visit(&|_| ()).look, Settings::default().look);
        let s = visit(&|v| v["look"]["knobs_dark"]["finish"] = "Crisp".into());
        assert_eq!(s.look.knobs_dark.finish, KnobFinish::Crisp);
        assert_eq!(s.look.knobs_light, KnobChoice::CALM);

        // Changed in an older release that kept our key: the change wins.
        let mut v: Value = serde_json::from_str(&Appearance::default().to_json()).unwrap();
        v["fader"] = "Metal".into();
        assert_eq!(
            Appearance::from_json(&v.to_string()).unwrap().fader,
            FaderCap::Metal
        );
    }

    /// A choice only a newer release knows, or a slip in a file edited by hand, costs that
    /// one choice: not the look round it, and never the user's themes.
    #[test]
    fn one_unreadable_value_costs_that_value_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = crate::settings::settings_path(dir.path());
        let mut s = Settings::default();
        s.autosave_seconds += 7;
        s.look.more.strip_head = StripHead::Classic;
        s.look.knobs_dark = KnobChoice {
            finish: KnobFinish::Crisp,
            line: LightLine::Fine2,
        };
        let mut v = serde_json::to_value(&s).unwrap();
        v["look"]["knobs_dark"]["finish"] = "FromTheFuture".into();
        v["look"]["arrange"]["row"] = 44.5.into();
        std::fs::write(&path, v.to_string()).unwrap();
        let got = Settings::load(&path);
        assert_eq!(got.autosave_seconds, s.autosave_seconds);
        assert_eq!(got.look.more.strip_head, StripHead::Classic);
        assert_eq!(got.look.knobs_dark.line, LightLine::Fine2);
        assert_eq!(got.look.knobs_dark.finish, KnobFinish::Calm, "its default");
        assert_eq!(got.look.arrange, s.look.arrange);

        let mine = |name: &str| Theme {
            name: name.into(),
            ..crate::theme::slate()
        };
        let a = Appearance {
            themes: vec![mine("One"), mine("Two")],
            ..Appearance::default()
        };
        let mut v = serde_json::to_value(&a).unwrap();
        v["fader"] = "FromTheFuture".into();
        v["themes"][1]["logo"] = "FromTheFuture".into();
        v["themes"][0]["dark"] = "perhaps".into();
        v["themes"].as_array_mut().unwrap().push(Value::from(3));
        let file = appearance_file::path(dir.path());
        std::fs::write(&file, v.to_string()).unwrap();
        let (got, _) = appearance_file::load(dir.path());
        assert_eq!(got.fader, FaderCap::default());
        // (Of the second, its name and every colour; the first says no more of its light.)
        assert_eq!(got.themes.len(), 2, "both, and nothing that is none");
        assert_eq!(got.themes[1], a.themes[1]);
        assert_eq!(got.themes[0].name, "One");
        assert_eq!(got.themes[0].accent, a.themes[0].accent);
        let bak = std::fs::read_to_string(dir.path().join("appearance.json.bak")).unwrap();
        assert_eq!(bak, v.to_string(), "the file as it was, kept");
        // Not a preferences file at all: the defaults, and a copy of what it was.
        std::fs::write(&file, "themes = mine").unwrap();
        assert_eq!(appearance_file::load(dir.path()).0, Appearance::default());
        assert!(dir.path().join("appearance.json.bak").exists());
    }
}
