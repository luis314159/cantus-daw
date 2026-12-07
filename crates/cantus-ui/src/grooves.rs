//! The groove library in the application (round 46, ADR 0178): the user's own grooves on
//! disk (`data_dir()/grooves`, across projects, under *Mine*), the kit a track plays a groove
//! on, placing a groove as a clip in one undo step (on a track, on a new Tympanum track, or
//! into the clip being edited), and the preview through the drum track's own chain at the
//! song's tempo, looping until it is stopped.

use crate::app::CantusApp;
use crate::clips::ClipRef;
use crate::i18n::t;
use cantus_core::drumgroove::{DrumGroove, Role, MINE};
use cantus_core::drumgroove_kit::{place, KitMap};
use cantus_core::drumgroove_text as text;
use cantus_core::inst::tympanum::{cmd as tymp_cmd, KitRef, KIT_KEY};
use cantus_core::{
    ClipId, Command, InstrumentKind, InstrumentSpec, NativeSpec, Ticks, Track, TrackId,
};
use std::path::{Path, PathBuf};

/// The file extension of a saved groove.
pub const EXT: &str = "groove";

/// Where the user's grooves live.
pub fn user_dir() -> PathBuf {
    crate::app::data_dir().join("grooves")
}

/// The user's grooves in `dir`, by file name (never in the folder's listing order). A file
/// that does not read is left out; each groove's id is `mine/<file stem>`.
pub fn load_user_from(dir: &Path) -> Vec<DrumGroove> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(EXT))
        .collect();
    // By name ("my-beat" before "my-beat-2"), never in the folder's listing order.
    paths.sort_by_key(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()));
    let mut out = Vec::new();
    for p in paths.into_iter().take(2000) {
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else {
            continue;
        };
        let Ok(s) = std::fs::read_to_string(&p) else {
            continue;
        };
        if let Ok(f) = text::parse(&s, MINE) {
            if let Some(mut g) = f.grooves.into_iter().next() {
                g.id = format!("{MINE}{stem}");
                out.push(g);
            }
        }
    }
    out
}

/// Cantus's grooves and the user's saved ones, read from disk now — for code that has no
/// app at hand (song blocks, agents). The app's panel keeps its own, read once:
/// [`CantusApp::groove_lib`].
pub fn with_user_library() -> cantus_core::drumgroove_lib::GrooveLib {
    cantus_core::drumgroove_lib::GrooveLib::builtin().with(load_user_from(&user_dir()))
}

/// A file name for a groove's name: lower-case letters, digits and dashes.
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').chars().take(60).collect::<String>();
    if s.is_empty() {
        "groove".into()
    } else {
        s
    }
}

/// Save `g` in `dir` under a file of its name (a number added when another groove holds
/// it), written whole then moved into place. Returns the groove as saved (its `mine/` id).
pub fn save_user_to(dir: &Path, g: &DrumGroove) -> std::io::Result<DrumGroove> {
    std::fs::create_dir_all(dir)?;
    let base = slug(&g.name);
    let own = g.id.strip_prefix(MINE).map(str::to_string);
    let mut stem = base.clone();
    for n in 2..1000 {
        let taken = dir.join(format!("{stem}.{EXT}")).exists();
        if !taken || own.as_deref() == Some(stem.as_str()) {
            break;
        }
        stem = format!("{base}-{n}");
    }
    let mut saved = g.clone();
    saved.id = format!("{MINE}{stem}");
    let path = dir.join(format!("{stem}.{EXT}"));
    let tmp = dir.join(format!(".{stem}.{EXT}.tmp"));
    std::fs::write(&tmp, text::write_saved(&saved))?;
    std::fs::rename(&tmp, &path)?;
    Ok(saved)
}

/// The file of a saved groove.
pub fn user_path(dir: &Path, id: &str) -> Option<PathBuf> {
    let stem = id.strip_prefix(MINE)?;
    Some(dir.join(format!("{stem}.{EXT}")))
}

/// Delete a saved groove's file.
pub fn delete_user(dir: &Path, id: &str) -> std::io::Result<()> {
    match user_path(dir, id) {
        Some(p) => std::fs::remove_file(p),
        None => Ok(()),
    }
}

/// Rename a saved groove: its name, and its file to match. Returns it renamed.
pub fn rename_user(dir: &Path, g: &DrumGroove, name: &str) -> std::io::Result<DrumGroove> {
    let mut renamed = g.clone();
    renamed.name = name.trim().to_string();
    renamed.id = g.id.clone();
    let saved = save_user_to(dir, &renamed)?;
    if saved.id != g.id {
        let _ = delete_user(dir, &g.id);
    }
    Ok(saved)
}

/// The kit a track plays a groove on: Tympanum's pieces and articulations; else the
/// track's drum names (its own, its instrument's map); else General MIDI's.
pub fn kit_map(track: &Track) -> KitMap {
    if let InstrumentSpec::Native(n) = &track.instrument {
        if n.kind == InstrumentKind::AcousticDrums {
            if let Some(def) = tymp_cmd::definition(&KitRef::of(n)) {
                return KitMap::tympanum(&def);
            }
        }
    }
    let names = crate::views::drum_grid::names(track);
    if !names.is_empty() {
        let m = KitMap::from_names(&names);
        if m.has_own(Role::Kick) || m.has_own(Role::Snare) {
            return m;
        }
    }
    KitMap::gm()
}

/// Whether a track plays drums (a kit, a drum map, drum names).
pub fn is_drum_track(track: &Track) -> bool {
    crate::views::drum_grid::is_kit(track)
}

/// Tympanum on its studio kit: what a groove is placed on or heard through when no drum
/// track is chosen.
pub fn tympanum_spec() -> InstrumentSpec {
    let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
    let _ = spec.set_text(KIT_KEY, Some("model:studio".to_string()));
    InstrumentSpec::Native(spec)
}

/// A new track with Tympanum's studio kit on it.
pub fn new_drum_track(app: &mut CantusApp) -> Track {
    let mut track = app.bus.new_track(t("grooves.new_track"));
    track.instrument = tympanum_spec();
    track
}

/// What a clip from a groove is called: its style and its name.
pub fn clip_name(g: &DrumGroove) -> String {
    let name = display_name(g);
    if g.meta.style.is_empty() || g.is_mine() {
        return name;
    }
    format!("{} · {name}", style_name(&g.meta.style))
}

/// A style's name in the interface's language (its id when it has none).
pub fn style_name(id: &str) -> String {
    let key = cantus_core::drumgroove_lib::style_label_key(id);
    if crate::i18n::has(crate::i18n::Locale::En, &key) {
        t(&key)
    } else {
        id.to_string()
    }
}

/// A groove's name in the interface's language: a built-in one's locale key
/// (`grooves.name.<style>.<id>`), else the name it carries.
pub fn display_name(g: &DrumGroove) -> String {
    if !g.is_mine() {
        let key = format!("grooves.name.{}", g.id.replace(['/', '-'], "_"));
        if crate::i18n::has(crate::i18n::Locale::En, &key) {
            return t(&key);
        }
    }
    g.name.clone()
}

/// What a search reads of a groove, in both languages: its name, id, style, section (and
/// its other words: `grooves.kind.<id>.words`) and tags — the built-in ones' locale names and
/// the words they carry; a saved groove's name as the user typed it.
pub fn search_text(g: &DrumGroove) -> String {
    use crate::i18n::{t_in, Locale};
    let mut s = format!(
        "{} {} {} {}",
        g.name,
        g.id,
        g.meta.style,
        g.meta.tags.join(" ")
    );
    for l in [Locale::En, Locale::Es] {
        let mut add = |key: &str| {
            if crate::i18n::has(l, key) {
                s.push(' ');
                s.push_str(&t_in(l, key));
            }
        };
        if !g.is_mine() {
            add(&format!("grooves.name.{}", g.id.replace(['/', '-'], "_")));
        }
        add(&cantus_core::drumgroove_lib::style_label_key(&g.meta.style));
        let kind = g.meta.kind.label_key();
        add(&kind);
        add(&format!("{kind}.words"));
        add(&format!("grooves.feel.{}", g.meta.feel.family()));
        for tag in &g.meta.tags {
            add(&format!("grooves.tag.{}", tag.replace(['-', '.'], "_")));
        }
    }
    s.to_lowercase()
}

/// Whether every word of `text` is in a groove's [`search_text`], accents aside (no
/// words: every groove).
pub fn matches_words(g: &DrumGroove, text: &str) -> bool {
    let words: Vec<String> = text.split_whitespace().map(fold).collect();
    if words.is_empty() {
        return true;
    }
    let hay = fold(&search_text(g));
    words.iter().all(|w| hay.contains(w.as_str()))
}

/// Lower case, the Spanish accents taken off (so «tambo» finds «tambó», «guiro» «güiro»).
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}

/// The notes a groove writes on a track's kit, from `origin` (content ticks of a clip).
fn notes_for(
    app: &mut CantusApp,
    g: &DrumGroove,
    map: &KitMap,
    origin: Ticks,
) -> (Vec<cantus_core::Note>, Vec<Role>) {
    let placed = place(g, map, origin);
    let notes = placed
        .notes
        .iter()
        .map(|n| app.bus.new_note(n.start, n.length, n.pitch, n.velocity))
        .collect();
    (notes, placed.missing)
}

impl CantusApp {
    /// Place `g` on `track` at `at` (song ticks) as a clip of its own, in one undo step; the
    /// clip is selected. The roles the kit has no key for are kept in
    /// `self.grooves.missing` for the panel to say.
    pub fn place_groove(&mut self, g: &DrumGroove, track: TrackId, at: Ticks) -> Option<ClipRef> {
        let map = kit_map(self.project().track(track)?);
        let mut clip = self
            .bus
            .new_clip(clip_name(g), at.max(Ticks::ZERO), g.length);
        let (notes, missing) = notes_for(self, g, &map, Ticks::ZERO);
        clip.notes = notes;
        let id = clip.id;
        self.grooves.missing = missing;
        let ok = self.exec_clip_batch(
            "cmd.grooves.place",
            vec![Command::InsertClip {
                track,
                clip: Box::new(clip),
            }],
            vec![(track, id)],
        );
        ok.then(|| {
            self.select_clip(track, id);
            (track, id)
        })
    }

    /// Place `g` at `at` on a new Tympanum track (added at the bottom), in one undo step.
    pub fn place_groove_new_track(&mut self, g: &DrumGroove, at: Ticks) -> Option<ClipRef> {
        let track = new_drum_track(self);
        let tid = track.id;
        let map = kit_map(&track);
        let mut clip = self
            .bus
            .new_clip(clip_name(g), at.max(Ticks::ZERO), g.length);
        let (notes, missing) = notes_for(self, g, &map, Ticks::ZERO);
        clip.notes = notes;
        let id = clip.id;
        self.grooves.missing = missing;
        let index = self.project().tracks.len();
        let ok = self.exec_clip_batch(
            "cmd.grooves.place",
            vec![
                Command::InsertTrack {
                    index,
                    track: Box::new(track),
                },
                Command::InsertClip {
                    track: tid,
                    clip: Box::new(clip),
                },
            ],
            vec![(tid, id)],
        );
        ok.then(|| {
            self.select_track(tid);
            self.select_clip(tid, id);
            (tid, id)
        })
    }

    /// Write `g`'s notes into an existing clip from `content_at` (the clip's own ticks: a
    /// drop on the piano roll or the drum grid), in one undo step.
    pub fn place_groove_in_clip(
        &mut self,
        g: &DrumGroove,
        track: TrackId,
        clip: ClipId,
        content_at: Ticks,
    ) -> bool {
        let Some(t) = self.project().track(track) else {
            return false;
        };
        if t.clip(clip).is_none() {
            return false;
        }
        let map = kit_map(t);
        // A clip that does not repeat grows to hold the groove (its notes past its end would
        // never sound): in the same undo step.
        let grow = t.clip(clip).and_then(|c| {
            let end = content_at.max(Ticks::ZERO) + g.length - c.offset;
            (c.content_length.is_none() && end > c.length).then_some((c.start, end))
        });
        let (notes, missing) = notes_for(self, g, &map, content_at.max(Ticks::ZERO));
        self.grooves.missing = missing;
        if notes.is_empty() {
            return false;
        }
        let mut commands = Vec::new();
        if let Some((start, length)) = grow {
            commands.push(Command::SetClipBounds {
                track,
                clip,
                start,
                length,
            });
        }
        commands.push(Command::InsertNotes { track, clip, notes });
        self.exec(Command::Batch {
            label_key: "cmd.grooves.place".into(),
            commands,
        })
    }

    /// Place `g` at the playhead on the selected track — a drum track, else a new Tympanum
    /// track (a double-click on a groove).
    pub fn place_groove_at_playhead(&mut self, g: &DrumGroove) -> Option<ClipRef> {
        let at = self.engine.position();
        let at = crate::views::bars::snap_floor(self.project(), at, crate::views::bars::BAR_GRID);
        match self
            .selected_track
            .filter(|t| self.project().track(*t).is_some_and(is_drum_track))
        {
            Some(track) => self.place_groove(g, track, at),
            None => self.place_groove_new_track(g, at),
        }
    }

    /// The user's library, reread from disk (after a save, a rename, a delete, or when
    /// the panel opens).
    pub fn reload_user_grooves(&mut self) {
        self.grooves.user = load_user_from(&user_dir());
        self.grooves.loaded = true;
        self.grooves.merged = None;
    }

    /// Save a groove into the user's library; it is then listed under *Mine*.
    pub fn save_user_groove(&mut self, g: &DrumGroove) -> Option<DrumGroove> {
        let saved = save_user_to(&user_dir(), g).ok()?;
        self.reload_user_grooves();
        Some(saved)
    }
}

#[path = "grooves_preview.rs"]
mod preview;
pub use preview::{preview_project, Preview, PREVIEW_SECONDS};

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::drumgroove_lib::GrooveLib;

    #[test]
    fn a_name_becomes_a_safe_file_name() {
        assert_eq!(slug("Mi verso con aro"), "mi-verso-con-aro");
        assert_eq!(slug("  Ñandú — 6/8!  "), "nandu-6-8");
        assert_eq!(slug("///"), "groove");
    }

    #[test]
    fn saved_grooves_are_read_back_by_file_name_and_renamed() {
        let dir = tempfile::tempdir().unwrap();
        let mut g = GrooveLib::builtin().get("rock/verse-a").unwrap().clone();
        g.name = "My beat".into();
        g.id = String::new();
        let a = save_user_to(dir.path(), &g).unwrap();
        assert_eq!(a.id, "mine/my-beat");
        // A second of the same name takes a number, never the first's file.
        let b = save_user_to(dir.path(), &g).unwrap();
        assert_eq!(b.id, "mine/my-beat-2");
        let all = load_user_from(dir.path());
        assert_eq!(
            all.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(),
            ["mine/my-beat", "mine/my-beat-2"]
        );
        assert_eq!(all[0].hits, g.hits, "the hits read back exactly");
        // Saving the first again under its own id keeps its file.
        assert_eq!(save_user_to(dir.path(), &a).unwrap().id, a.id);
        let r = rename_user(dir.path(), &b, "Second").unwrap();
        assert_eq!(r.id, "mine/second");
        let ids: Vec<String> = load_user_from(dir.path())
            .into_iter()
            .map(|g| g.id)
            .collect();
        assert_eq!(ids, ["mine/my-beat", "mine/second"]);
        delete_user(dir.path(), "mine/second").unwrap();
        assert_eq!(load_user_from(dir.path()).len(), 1);
    }

    #[test]
    fn the_list_shows_shelves_styles_and_an_open_style_s_grooves_by_kind() {
        use crate::views::grooves::{rows, GrooveBrowser, Row};
        let lib = GrooveLib::builtin();
        let mut st = GrooveBrowser::default();
        let closed = rows(lib, &st, 120.0);
        assert!(matches!(closed[0], Row::Family(_)));
        assert!(
            closed.iter().all(|r| !matches!(r, Row::Groove(_))),
            "styles closed: no grooves"
        );
        assert_eq!(
            closed
                .iter()
                .filter(|r| matches!(r, Row::Style(..)))
                .count(),
            25
        );
        st.open.insert("rock".into());
        let open = rows(lib, &st, 120.0);
        let first_groove = open
            .iter()
            .position(|r| matches!(r, Row::Groove(_)))
            .unwrap();
        assert!(matches!(open[first_groove - 1], Row::Kind(..)));
        // Words search every style.
        st.open.clear();
        st.text = "bossa".into();
        assert!(rows(lib, &st, 120.0)
            .iter()
            .any(|r| matches!(r, Row::Groove(id) if id.starts_with("bossa/"))));
        // Fills only.
        st.text.clear();
        st.kind = Some(cantus_core::drumgroove::SectionKind::Fill);
        st.open.insert("rock".into());
        let fills = rows(lib, &st, 120.0);
        assert!(fills
            .iter()
            .filter_map(|r| match r {
                Row::Groove(id) => lib.get(id),
                _ => None,
            })
            .all(|g| g.is_fill()));
    }

    #[test]
    fn a_search_finds_grooves_in_either_language() {
        let lib = GrooveLib::builtin();
        let find = |w: &str| -> Vec<&str> {
            lib.all()
                .iter()
                .filter(|g| matches_words(g, w))
                .map(|g| g.id.as_str())
                .collect()
        };
        // «estribillo» and "chorus" find the choruses (and the pre-choruses: «preestribillo»);
        // «aro cruzado» the cross-stick ones.
        let es = find("estribillo");
        assert!(
            !es.is_empty()
                && es.iter().all(|id| matches!(
                    lib.get(id).unwrap().meta.kind,
                    cantus_core::drumgroove::SectionKind::Chorus
                        | cantus_core::drumgroove::SectionKind::PreChorus
                ))
        );
        let en = find("chorus");
        assert!(
            es.iter().all(|id| en.contains(id)),
            "every chorus by its English word too"
        );
        assert!(find("aro cruzado").contains(&"rock/verse-c"));
        assert!(find("cross-stick").contains(&"rock/verse-c"));
        // Accents aside: «guiro» finds the güiro.
        assert!(find("guiro").contains(&"cumbia/intro-b"));
        // A Spanish style name.
        assert!(find("alabanza").iter().all(|id| id.starts_with("worship")));
        assert!(matches_words(lib.get("rock/verse-a").unwrap(), ""));
    }

    #[test]
    fn every_built_in_groove_and_style_is_named_in_both_languages() {
        for g in GrooveLib::builtin().all() {
            let key = format!("grooves.name.{}", g.id.replace(['/', '-'], "_"));
            for l in [crate::i18n::Locale::En, crate::i18n::Locale::Es] {
                assert!(crate::i18n::has(l, &key), "{key} in {l:?}");
                for tag in &g.meta.tags {
                    let k = format!("grooves.tag.{}", tag.replace(['-', '.'], "_"));
                    assert!(crate::i18n::has(l, &k), "{k} in {l:?}");
                }
            }
        }
        for s in cantus_core::drumgroove_lib::STYLES {
            assert!(
                crate::i18n::has(crate::i18n::Locale::Es, &s.label_key()),
                "{}",
                s.id
            );
        }
        for r in Role::ALL {
            assert!(
                crate::i18n::has(crate::i18n::Locale::Es, &r.label_key()),
                "{r}"
            );
        }
    }
}
