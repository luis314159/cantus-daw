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

/// A saved groove's file that does not read, and why: listed under *Mine*, never dropped
/// without a word (review r46 #7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// Its file name.
    pub file: String,
    pub reason: String,
}

/// What the user's folder holds: the grooves that read and the files that do not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserGrooves {
    pub grooves: Vec<DrumGroove>,
    pub unreadable: Vec<Unreadable>,
}

/// The user's grooves in `dir`, by file name (never in the folder's listing order). A file
/// that does not read is left out ([`read_user_dir`] says which and why); each groove's id
/// is `mine/<file stem>`.
pub fn load_user_from(dir: &Path) -> Vec<DrumGroove> {
    read_user_dir(dir).grooves
}

/// The user's grooves in `dir` and the files that do not read, each with its reason — by
/// file name (never in the folder's listing order); each groove's id is `mine/<file stem>`.
pub fn read_user_dir(dir: &Path) -> UserGrooves {
    let mut out = UserGrooves::default();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(EXT))
        .collect();
    // By name ("my-beat" before "my-beat-2"), never in the folder's listing order.
    paths.sort_by_key(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()));
    for p in paths.into_iter().take(2000) {
        let file = p
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let reason = match p.file_stem().and_then(|s| s.to_str()) {
            None => "its name is not Unicode".to_string(),
            Some(stem) => match std::fs::read_to_string(&p) {
                Err(e) => e.to_string(),
                Ok(s) => match text::parse(&s, MINE) {
                    Ok(f) => match f.grooves.into_iter().next() {
                        Some(mut g) => {
                            g.id = format!("{MINE}{stem}");
                            out.grooves.push(g);
                            continue;
                        }
                        None => "no groove in it".to_string(),
                    },
                    Err(e) => e.to_string(),
                },
            },
        };
        out.unreadable.push(Unreadable { file, reason });
    }
    out
}

/// The names Windows keeps for devices, in any case and with any extension — a file
/// `con.groove` cannot be made there.
pub fn is_reserved(stem: &str) -> bool {
    let s = stem.to_ascii_lowercase();
    let s = s.split('.').next().unwrap_or("").trim_end_matches(' ');
    matches!(s, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || ((s.starts_with("com") || s.starts_with("lpt"))
            && s.len() == 4
            && s.as_bytes()[3].is_ascii_digit())
}

/// A temporary file of this process's own beside `stem`'s (two Cantus windows saving one
/// name never share one).
fn unique_tmp(dir: &Path, stem: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".{stem}.{}-{n}.{EXT}.tmp", std::process::id()))
}

/// Put `tmp` at `path` unless a file is there already (`Ok(false)`): atomically, by a hard
/// link; on a file system without them, by taking the name first (`create_new`).
fn place_new(tmp: &Path, path: &Path) -> std::io::Result<bool> {
    use std::io::ErrorKind;
    match std::fs::hard_link(tmp, path) {
        Ok(()) => {
            let _ = std::fs::remove_file(tmp);
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(_) => match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_) => std::fs::rename(tmp, path).map(|_| true),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
            Err(e) => Err(e),
        },
    }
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
    } else if is_reserved(&s) {
        // «Con», «nul», «COM1»: names Windows keeps (review r46).
        format!("{s}-groove")
    } else {
        s
    }
}

/// Save `g` in `dir` under a file of its name (a number added when another groove holds
/// it, up to 999), written whole to a temporary file of this process's own, read back to
/// prove it loads, then put in place — a name another groove holds is never overwritten
/// (two windows saving one name at once each get a file; past 999 the save fails with
/// `AlreadyExists`). Returns the groove as saved (its `mine/` id).
pub fn save_user_to(dir: &Path, g: &DrumGroove) -> std::io::Result<DrumGroove> {
    use std::io::{Error, ErrorKind};
    std::fs::create_dir_all(dir)?;
    let base = slug(&g.name);
    let own = g.id.strip_prefix(MINE).map(str::to_string);
    for n in 1..1000 {
        let stem = if n == 1 {
            base.clone()
        } else {
            format!("{base}-{n}")
        };
        let mut saved = g.clone();
        saved.id = format!("{MINE}{stem}");
        let written = text::write_saved(&saved);
        // Never «saved» and then left out when the folder is read (review r46 #7).
        match text::parse(&written, MINE) {
            Ok(f) if f.grooves.len() == 1 => {}
            Ok(_) => return Err(Error::new(ErrorKind::InvalidData, "no groove written")),
            Err(e) => return Err(Error::new(ErrorKind::InvalidData, e.to_string())),
        }
        let path = dir.join(format!("{stem}.{EXT}"));
        let tmp = unique_tmp(dir, &stem);
        std::fs::write(&tmp, &written)?;
        let placed = if own.as_deref() == Some(stem.as_str()) {
            // Its own file: replaced, whole.
            std::fs::rename(&tmp, &path).map(|_| true)
        } else {
            place_new(&tmp, &path)
        };
        match placed {
            Ok(true) => return Ok(saved),
            Ok(false) => {
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
        }
    }
    Err(Error::new(
        ErrorKind::AlreadyExists,
        format!("999 grooves are called {base}"),
    ))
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
        // never sound): in the same undo step — but never into the next clip on the track
        // (a song block, a fill, a crash: hits doubled). It stops at the neighbour; what
        // did not fit is left out and said (review r46 C2, ADR 0178 §8).
        let c = t.clip(clip).expect("checked");
        let from = content_at.max(Ticks::ZERO);
        let wanted = from + g.length - c.offset;
        let room = t
            .clips
            .iter()
            .filter(|o| o.id != clip && o.start >= c.start + c.length)
            .map(|o| o.start - c.start)
            .min();
        let (c_start, c_length, repeats) = (c.start, c.length, c.content_length.is_some());
        let end = if repeats {
            c_length
        } else {
            match room {
                Some(room) => wanted.min(room).max(c_length),
                None => wanted.max(c_length),
            }
        };
        let grow = (!repeats && end > c_length).then_some((c_start, end));
        let offset = c.offset;
        let (mut notes, missing) = notes_for(self, g, &map, from);
        self.grooves.missing = missing;
        // What would sound past the clip's (new) end never sounds: left out, and said.
        let before = notes.len();
        if !repeats {
            notes.retain(|n| n.start - offset < end);
        }
        let cut = wanted - end;
        if !repeats && notes.len() < before && cut > Ticks::ZERO {
            let beat = self.project().time_signature.ticks_per_beat().0.max(1);
            let beats = (cut.0 + beat - 1) / beat;
            let words = if beats == 1 {
                crate::i18n::t("grooves.cut.one")
            } else {
                crate::i18n::tf("grooves.cut.many", &[("n", &beats)])
            };
            self.grooves.note = Some(words.clone());
            self.set_status(words);
        }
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
        let read = read_user_dir(&user_dir());
        self.grooves.user = read.grooves;
        self.grooves.unreadable = read.unreadable;
        self.grooves.loaded = true;
        self.grooves.merged = None;
    }

    /// Save a groove into the user's library; it is then listed under *Mine*.
    pub fn save_user_groove(&mut self, g: &DrumGroove) -> Option<DrumGroove> {
        self.save_user_groove_why(g).ok()
    }

    /// [`Self::save_user_groove`], with the reason a save failed (999 grooves of one name,
    /// a folder that cannot be written).
    pub fn save_user_groove_why(&mut self, g: &DrumGroove) -> Result<DrumGroove, String> {
        let saved = save_user_to(&user_dir(), g).map_err(|e| e.to_string())?;
        self.reload_user_grooves();
        Ok(saved)
    }
}

#[path = "grooves_preview.rs"]
mod preview;
pub use preview::{preview_project, preview_project_at, Preview, PREVIEW_SECONDS};

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::drumgroove_lib::GrooveLib;

    /// Review r46 C1: a point on any of a track's lanes — takes, automation, pitch, song
    /// blocks — is that track's.
    #[test]
    fn a_point_on_any_lane_of_a_track_is_that_track_s() {
        use crate::views::arrangement::TrackRow;
        use crate::views::grooves::track_row_at;
        let row = |top: f32, takes: f32, auto: f32, pitch: f32, blocks: f32| TrackRow {
            top,
            height: 40.0,
            takes,
            auto,
            pitch,
            blocks,
        };
        // Track 0 with every lane kind, a closed folder's member, then a plain track.
        let mut closed = row(330.0, 0.0, 0.0, 0.0, 0.0);
        closed.height = 0.0;
        let rows = [
            row(0.0, 60.0, 80.0, 50.0, 100.0),
            closed,
            row(330.0, 0.0, 0.0, 0.0, 0.0),
        ];
        for (y, lane) in [
            (20.0, "the row"),
            (70.0, "a take lane"),
            (150.0, "an automation lane"),
            (210.0, "the pitch lane"),
            (300.0, "the song blocks' lane"),
            (329.9, "the last pixel of its lanes"),
        ] {
            assert_eq!(track_row_at(&rows, y), Some(0), "{lane}");
        }
        assert_eq!(track_row_at(&rows, 330.0), Some(2));
        assert_eq!(track_row_at(&rows, 370.0), None, "under every row");
        assert_eq!(track_row_at(&rows, -1.0), None);
    }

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

    fn beat(name: &str) -> DrumGroove {
        let mut g = GrooveLib::builtin().get("rock/verse-a").unwrap().clone();
        g.name = name.into();
        g.id = String::new();
        g
    }

    /// Review r46: a name that slugs to a name Windows reserves gets a file it can open.
    #[test]
    fn a_name_windows_reserves_gets_a_safe_file_name() {
        for name in [
            "con",
            "CON",
            "Nul",
            "aux",
            "prn",
            "com1",
            "COM9",
            "lpt1",
            "Lpt9",
            "com0",
            "con.txt",
            "nul.groove",
            " AUX ",
            "prn!",
        ] {
            assert!(!is_reserved(&slug(name)), "{name:?} → {:?}", slug(name));
        }
        assert!(is_reserved("CON.txt") && is_reserved("nul") && is_reserved("Com3"));
        assert!(!is_reserved("console") && !is_reserved("com10") && !is_reserved("con-2"));
        assert_eq!(slug("con"), "con-groove");
        assert_eq!(slug("con.txt"), "con-txt", "no dot: not reserved");
        let dir = tempfile::tempdir().unwrap();
        let saved = save_user_to(dir.path(), &beat("Con")).unwrap();
        assert_eq!(saved.id, "mine/con-groove");
        assert_eq!(load_user_from(dir.path()).len(), 1);
    }

    /// Review r46 #6: a name with « #» (and the rest a person types) reads back exactly.
    #[test]
    fn a_saved_name_with_a_hash_reads_back_exactly() {
        let dir = tempfile::tempdir().unwrap();
        let mut g = beat("Funk #2 — 100% «#fav»");
        g.meta.tags = vec!["#fav".into(), "a#b".into()];
        save_user_to(dir.path(), &g).unwrap();
        let back = load_user_from(dir.path());
        assert_eq!(back[0].name, "Funk #2 — 100% «#fav»");
        assert_eq!(back[0].meta.tags, ["#fav", "a#b"]);
    }

    /// Review r46: past the last number a name can take, the save fails — it never
    /// overwrites another groove, and leaves no temporary file.
    #[test]
    fn a_save_never_overwrites_another_groove() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("busy.groove"), "first").unwrap();
        for n in 2..1000 {
            std::fs::write(dir.path().join(format!("busy-{n}.groove")), format!("{n}")).unwrap();
        }
        let e = save_user_to(dir.path(), &beat("Busy")).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        let read = |f: &str| std::fs::read_to_string(dir.path().join(f)).unwrap();
        assert_eq!(read("busy-999.groove"), "999");
        assert_eq!(read("busy.groove"), "first");
        let left = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(left, 0, "no temporary file left behind");
    }

    /// Review r46: two windows saving one name at once each keep their groove (a temporary
    /// file of each one's own, the name taken atomically).
    #[test]
    fn saves_of_one_name_at_once_keep_every_groove() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_path_buf();
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let p = path.clone();
                std::thread::spawn(move || save_user_to(&p, &beat("Same")).unwrap().id)
            })
            .collect();
        let mut ids: Vec<String> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 8, "eight files: {ids:?}");
        let read = read_user_dir(&path);
        assert_eq!(read.grooves.len(), 8);
        assert!(read.unreadable.is_empty(), "{:?}", read.unreadable);
        assert_ne!(unique_tmp(&path, "x"), unique_tmp(&path, "x"));
        assert!(unique_tmp(&path, "x")
            .to_string_lossy()
            .contains(&std::process::id().to_string()));
    }

    /// Review r46 #7: a file that does not read is listed with its reason, never dropped;
    /// a groove in every metre a project holds saves and loads back.
    #[test]
    fn a_file_that_does_not_read_is_listed_with_its_reason() {
        let dir = tempfile::tempdir().unwrap();
        save_user_to(dir.path(), &beat("Good")).unwrap();
        std::fs::write(dir.path().join("broken.groove"), "groove x\nmeter 4/64\n").unwrap();
        std::fs::write(dir.path().join("empty.groove"), "# nothing\n").unwrap();
        let read = read_user_dir(dir.path());
        assert_eq!(read.grooves.len(), 1);
        let files: Vec<&str> = read.unreadable.iter().map(|u| u.file.as_str()).collect();
        assert_eq!(files, ["broken.groove", "empty.groove"]);
        assert!(
            read.unreadable[0].reason.contains("4/64"),
            "{:?}",
            read.unreadable
        );
        assert!(!read.unreadable[1].reason.is_empty());
        // The panel lists them on the open shelf, after the grooves that read.
        {
            use crate::views::grooves::{rows, GrooveBrowser, Row};
            let lib = GrooveLib::builtin().with(read.grooves.clone());
            let mut st = GrooveBrowser {
                unreadable: read.unreadable.clone(),
                ..Default::default()
            };
            st.open.insert("mine".into());
            let list = rows(&lib, &st, 120.0);
            assert_eq!(list[0], Row::Mine(1));
            assert!(matches!(&list[1], Row::Groove(id) if id == "mine/good"));
            assert_eq!(list[2..4], [Row::Unreadable(0), Row::Unreadable(1)]);
            // A shelf of nothing but unreadable files still shows.
            let only = GrooveBrowser {
                unreadable: read.unreadable.clone(),
                ..Default::default()
            };
            assert_eq!(rows(GrooveLib::builtin(), &only, 120.0)[0], Row::Mine(0));
        }
        for (n, d) in [(1, 1), (7, 32), (255, 16), (13, 8), (3, 2)] {
            let mut g = beat(&format!("M {n} {d}"));
            g.meta.meter = cantus_core::time::TimeSignature::new(n, d);
            g.length = g.meta.meter.ticks_per_bar();
            g.hits.retain(|h| h.at < g.length);
            save_user_to(dir.path(), &g).unwrap();
        }
        assert_eq!(read_user_dir(dir.path()).grooves.len(), 6);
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
        // «estribillo», «coro» (review r46 C6: the section is «Estribillo», «coro» still
        // finds it) and "chorus" find every chorus; «estribillo» finds nothing but choruses,
        // pre-choruses («preestribillo»), fills into one («Subida al estribillo») and an
        // ending on one («Golpes del último estribillo»); «aro
        // cruzado» the cross-stick ones.
        use cantus_core::drumgroove::SectionKind as K;
        let choruses: Vec<&str> = lib
            .all()
            .iter()
            .filter(|g| g.meta.kind == K::Chorus)
            .map(|g| g.id.as_str())
            .collect();
        assert!(!choruses.is_empty());
        for w in ["estribillo", "coro", "chorus", "Estribillo"] {
            let found = find(w);
            assert!(choruses.iter().all(|id| found.contains(id)), "{w}");
        }
        assert!(find("estribillo").iter().all(|id| matches!(
            lib.get(id).unwrap().meta.kind,
            K::Chorus | K::PreChorus | K::Fill | K::Ending
        )));
        assert!(find("estrofa")
            .iter()
            .any(|id| lib.get(id).unwrap().meta.kind == K::Verse));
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
