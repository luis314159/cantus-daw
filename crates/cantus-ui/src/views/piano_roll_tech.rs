//! r45:roll — the piano roll's techniques (ADR 0170): the technique brush (what a drawn note
//! takes; the last one stays chosen), the held keys while drawing (M a palm mute, X a dead
//! note — where the profile offers them), and copy and paste between instruments keeping what
//! the target offers and reporting the rest.

use crate::i18n::{t, tf};
use crate::kit;
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Src;
use cantus_core::model::Note;
use cantus_core::play_profile::{tech, Group, NoteTech, Tech, TechId};
use cantus_core::play_profile_inst::{Dropped, PlayProfile};
use cantus_core::play_profile_map::TechMap;

/// The track's playing profile (ADR 0170), built once per edit of the song.
pub fn profile(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
) -> std::sync::Arc<PlayProfile> {
    let rev = app.bus.revision();
    if let Some((r, t, p)) = &app.piano_roll.profile {
        if *r == rev && *t == track {
            return p.clone();
        }
    }
    let p = std::sync::Arc::new(
        app.project()
            .track(track)
            .map(cantus_core::play_profile_inst::track_profile)
            .unwrap_or_else(PlayProfile::plain),
    );
    app.piano_roll.profile = Some((rev, track, p.clone()));
    p
}

/// fix-ui (reviews B-H2, B-L5) — what the roll remembers between sessions, in the settings:
/// the brush **per playing family** (a guitar's palm mute stays with plucked tracks and never
/// reaches a piano), and the strum tool's settings.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RollPrefs {
    /// A family's word (`plucked`, `bowed` …) → its brush's technique, by name.
    pub brushes: std::collections::BTreeMap<String, String>,
    /// The strum's spread between two strings, ms; its accent and humanise, 0…1.
    pub spread_ms: f32,
    pub accent: f32,
    pub humanise: f32,
    /// The rhythm strip (`D-DU-UDU`).
    pub strip: String,
    /// r46:drum-song (ADR 0179) — the drum grid's strokes grouped under a row per piece
    /// («Por pieza») or one row per stroke (round 45's grid).
    pub drum_by_piece: bool, // r46:drum-song
    /// r46:drum-song — the stroke brush: the stroke a note drawn on a folded piece takes
    /// (`rimshot`, `open`…), empty for each piece's main stroke.
    pub drum_stroke: String, // r46:drum-song
    /// r47:drummer (ADR 0183) — how a rudiment reads on the drum grid
    /// (`drum_grid_paint::TechLook`: 0 its strokes where they sound, 1 the score's sign).
    pub drum_tech_look: u8, // r47:drummer
    /// r47:drummer — note repeat's rate, notes per beat (4: sixteenths; 6, 12 triplets).
    pub drum_repeat: u8, // r47:drummer
    /// r47:drummer — each repeated stroke's length, % of its step; how its velocities run
    /// (`drum_grid_repeat::VEL_*`: as played, rising, falling).
    pub drum_repeat_gate: u8, // r47:drummer
    pub drum_repeat_vel: u8, // r47:drummer
    /// r48:drum (ADR 0185) — the drum grid's look: 0 the calm rows, 1 round 47's
    /// (`drum_grid_calm::CLASSIC`); and how the calm one colours its notes
    /// (`kit::note_colours::NoteColours`, by its place in the settings' row).
    pub drum_grid_look: u8, // r48:drum
    pub drum_note_colours: u8, // r48:drum
    /// r51:w-editors — the keyboard names every key, black ones too («All»), or only each C
    /// (the default; the owner's request of 2026-12-21).
    pub key_names_all: bool,
    /// r51:w-editors — the piano roll's look: [`LOOK_LINED`] the board «Rejilla que se lee»
    /// (the default since round 51: three weights of line, 16-pt rows, ghosts in their own
    /// track's colour, a velocity scale), [`LOOK_CLASSIC`] round 45's.
    pub roll_look: u8,
}

/// r51:w-editors — the board's look and round 45's (`RollPrefs::roll_look`).
pub const LOOK_LINED: u8 = 0;
pub const LOOK_CLASSIC: u8 = 1;

/// r51:w-editors — whether the roll is drawn in the board's look.
pub fn lined(p: &RollPrefs) -> bool {
    p.roll_look != LOOK_CLASSIC
}

/// r51:w-editors — name every key on the keyboard (`true`) or only each C; kept in the
/// settings.
pub fn set_key_names(app: &mut crate::app::CantusApp, all: bool) {
    app.settings.roll.key_names_all = all;
    app.store_settings();
}

/// r51:w-editors — choose the roll's look ([`LOOK_LINED`] or [`LOOK_CLASSIC`]); kept in the
/// settings.
pub fn set_roll_look(app: &mut crate::app::CantusApp, look: u8) {
    app.settings.roll.roll_look = look.min(LOOK_CLASSIC);
    app.store_settings();
}

/// r47:drummer — where the toolbar's *Repeat* field was last drawn (its card opens under it;
/// the shots and the tests aim by it), in the context's temporary memory.
pub const REPEAT_FIELD: &str = "drummer-repeat-field";

/// r47:drummer — a repeat rate's words: `1/16`, `1/8T` (three in an eighth pair's time).
pub fn rate_words(per_beat: u8) -> String {
    let (n, trip) = match per_beat {
        3 | 6 | 12 | 24 => (u32::from(per_beat) * 8 / 3, true),
        n => (u32::from(n.max(1)) * 4, false),
    };
    format!("1/{n}{}", if trip { "T" } else { "" })
}

impl Default for RollPrefs {
    fn default() -> Self {
        let s = super::strum::Strum::default();
        RollPrefs {
            brushes: Default::default(),
            spread_ms: s.spread_ms,
            accent: s.accent,
            humanise: s.humanise,
            strip: "D-DU-UDU".to_string(),
            drum_by_piece: crate::views::drum_grid_groups::BY_PIECE_DEFAULT, // r46:drum-song
            drum_stroke: String::new(),                                      // r46:drum-song
            drum_tech_look: crate::views::drum_grid_paint::TECH_LOOK_DEFAULT, // r47:drummer
            drum_repeat: 4,                                                  // r47:drummer
            drum_repeat_gate: 50,                                            // r47:drummer
            drum_repeat_vel: 0,                                              // r47:drummer
            drum_grid_look: 0,                                               // r48:drum
            drum_note_colours: crate::kit::note_colours::NoteColours::DEFAULT, // r48:drum
            key_names_all: false,                                            // r51:w-editors
            roll_look: LOOK_LINED,                                           // r51:w-editors
        }
    }
}

impl RollPrefs {
    /// The brush for a profile: its family's, when the profile offers it.
    pub fn brush(&self, prof: &PlayProfile) -> Option<TechId> {
        self.brushes
            .get(family_word(prof.family))
            .and_then(|w| TechId::parse(w))
            .filter(|id| prof.offers(*id))
    }
}

/// A family's word in the settings.
pub fn family_word(f: cantus_core::play_profile_inst::Family) -> &'static str {
    use cantus_core::play_profile_inst::Family as F;
    match f {
        F::Plain => "plain",
        F::Bowed => "bowed",
        F::RecordedStrings => "recorded_strings",
        F::Plucked => "plucked",
        F::Piano => "piano",
        F::Drums => "drums",
        F::Hosted => "hosted",
    }
}

/// The brush's key in the settings: the family, or for a hosted instrument the plug-in
/// itself (fix-ui, review N2: one library's `user:3` is not another's).
pub fn brush_key(
    app: &crate::app::CantusApp,
    track: cantus_core::TrackId,
    prof: &PlayProfile,
) -> String {
    match app.project().track(track).map(|t| &t.instrument) {
        Some(cantus_core::InstrumentSpec::External(p)) => {
            format!("hosted:{:?}:{}", p.format, p.id)
        }
        _ => family_word(prof.family).to_string(),
    }
}

/// The brush on `track`: its family's (a hosted plug-in's own) technique when its profile
/// offers it, else none — a track whose instrument does not play the technique is never
/// stamped with it.
pub fn brush(app: &mut crate::app::CantusApp, track: cantus_core::TrackId) -> Option<TechId> {
    let prof = profile(app, track);
    let key = brush_key(app, track, &prof);
    app.settings
        .roll
        .brushes
        .get(&key)
        .and_then(|w| TechId::parse(w))
        .filter(|id| prof.offers(*id))
}

/// Choose the brush for `track`'s family (`None`: no technique), kept in the settings.
pub fn set_brush(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    pick: Option<TechId>,
) {
    let prof = profile(app, track);
    let key = brush_key(app, track, &prof);
    match pick {
        Some(id) => app.settings.roll.brushes.insert(key, id.name()),
        None => app.settings.roll.brushes.remove(&key),
    };
    app.store_settings();
}

/// The strum's settings and strip from the settings into the roll (at start).
pub fn load_prefs(app: &mut crate::app::CantusApp) {
    let p = app.settings.roll.clone();
    let v = &mut app.piano_roll;
    v.strum.spread_ms = p.spread_ms;
    v.strum.accent = p.accent.clamp(0.0, 1.0);
    v.strum.humanise = p.humanise.clamp(0.0, 1.0);
    if !super::strum::Stroke::parse(&p.strip).is_empty() {
        v.strip = p.strip;
    }
}

/// The roll's strum settings and strip into the settings (after a change).
pub fn store_prefs(app: &mut crate::app::CantusApp) {
    let v = &app.piano_roll;
    let p = &mut app.settings.roll;
    p.spread_ms = v.strum.spread_ms;
    p.accent = v.strum.accent;
    p.humanise = v.strum.humanise;
    p.strip = v.strip.clone();
    app.store_settings();
}

/// A technique's name in the interface's language (a track's own: its map's name).
pub fn tech_name(id: TechId, map: Option<&TechMap>) -> String {
    match id.name_key() {
        Some(k) => t(k),
        None => map
            .and_then(|m| m.own_name(id))
            .map(str::to_owned)
            .unwrap_or_else(|| id.name()),
    }
}

/// What the brush menu chose: a technique, or none (`Some(None)`); `None` when nothing was
/// clicked.
pub fn brush_menu(
    ui: &mut egui::Ui,
    profile: &PlayProfile,
    map: Option<&TechMap>,
    current: Option<TechId>,
) -> Option<Option<TechId>> {
    let names: Vec<String> = profile.techs.iter().map(|id| tech_name(*id, map)).collect();
    let mut items: Vec<Item<'_>> = vec![Item::Action {
        label: Src::Key("roll.brush.none"),
        check: Check::Radio(current.is_none()),
        shortcut: None,
        submenu: false,
        enabled: true,
    }];
    // Where each clickable item lands in `profile.techs` (the header bands take no clicks).
    let mut order: Vec<Option<TechId>> = vec![None];
    for g in Group::ALL {
        let ids: Vec<usize> = (0..profile.techs.len())
            .filter(|i| profile.techs[*i].group() == g)
            .collect();
        if ids.is_empty() {
            continue;
        }
        // r47:drummer — a kit's strokes are the drummer's rudiments.
        let band = if profile.family == cantus_core::play_profile_inst::Family::Drums
            && g == Group::Stroke
        {
            "drummer.band.rudiments"
        } else {
            g.name_key()
        };
        items.push(Item::Band(Src::Key(band)));
        order.push(None);
        for i in ids {
            items.push(Item::Action {
                label: Src::Str(&names[i]),
                check: Check::Radio(current == Some(profile.techs[i])),
                shortcut: match profile.techs[i] {
                    tech::PALM_MUTE => Some("M"),
                    tech::DEAD_NOTE => Some("X"),
                    _ => None,
                },
                submenu: false,
                enabled: true,
            });
            order.push(Some(profile.techs[i]));
        }
    }
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 200.0);
    clicks.clicked.map(|i| order.get(i).copied().flatten())
}

/// The technique a held key asks for while drawing (M a palm mute, X a dead note), when the
/// profile offers it and no modifier is down.
pub fn held(ctx: &egui::Context, profile: &PlayProfile) -> Option<TechId> {
    ctx.input(|i| {
        if !i.modifiers.is_none() {
            return None;
        }
        if i.key_down(egui::Key::M) && profile.offers(tech::PALM_MUTE) {
            Some(tech::PALM_MUTE)
        } else if i.key_down(egui::Key::X) && profile.offers(tech::DEAD_NOTE) {
            Some(tech::DEAD_NOTE)
        } else {
            None
        }
    })
}

/// fix-ui (reviews B-M5, B-L1) — whether the roll holds a bare `key` this frame: M (a palm
/// mute) and X (a dead note) while the pointer is over the grid with the Draw or Paint tool,
/// on a track whose profile plays the technique — and only while the roll is on screen (it
/// was drawn this pass or the last, for the track being edited), so a closed roll never
/// keeps the mixer's M. Everywhere else M mutes the selected strip and X raises the typing
/// keyboard's octave, as before.
pub fn takes_key(app: &crate::app::CantusApp, ctx: &egui::Context, key: egui::Key) -> bool {
    use super::Tool;
    let id = match key {
        egui::Key::M => tech::PALM_MUTE,
        egui::Key::X => tech::DEAD_NOTE,
        _ => return false,
    };
    let v = &app.piano_roll;
    if !matches!(v.tool, Tool::Draw | Tool::Paint) {
        return false;
    }
    let now = crate::windows::pass_nr(ctx);
    if v.shown_pass + 1 < now || v.shown_pass == 0 {
        return false;
    }
    let over = ctx
        .pointer_hover_pos()
        .is_some_and(|p| v.grid_rect.contains(p));
    over && v
        .profile
        .as_ref()
        .is_some_and(|(_, t, p)| Some(*t) == app.selected_track && p.offers(id))
}

/// Whether the roll takes a bare key's action this frame (ADR 0170): the mixer's M (mute the
/// selected strip) is a palm mute while drawing over the roll ([`takes_key`]).
pub fn takes(
    app: &crate::app::CantusApp,
    ctx: &egui::Context,
    action: crate::keymap::Action,
) -> bool {
    action == crate::keymap::Action::ToggleStripMute && takes_key(app, ctx, egui::Key::M)
}

/// The techniques a note drawn now is born with: the brush's, and a held key's over it.
pub fn born_with(brush: Option<TechId>, held: Option<TechId>) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for id in [brush, held].into_iter().flatten() {
        n = n.with(Tech::of(id));
    }
    n.non_empty()
}

/// Notes pasted on a track with this profile: each keeps what the profile offers; what it
/// drops is gathered for the report.
pub fn keep_on_paste(
    notes: &mut [Note],
    profile: &PlayProfile,
    from: Option<&TechMap>,
    to: Option<&TechMap>,
) -> Dropped {
    let mut all = Dropped::default();
    for n in notes.iter_mut() {
        if let Some(tq) = n.tech {
            let tq = by_name(tq, from, to, &mut all);
            let (kept, dropped) = profile.keep(&tq);
            n.tech = kept;
            all.merge(&dropped);
        }
    }
    all
}

/// fix-ui (review N2) — a hosted map's own techniques (`user:N`) carried into another map by
/// their **names**: `user:3` is one library's articulation and another's something else. An
/// own technique the target's map names alike takes its number there; one it does not is
/// dropped (and said). With no source map known, the note is left as it is.
pub fn by_name(
    n: NoteTech,
    from: Option<&TechMap>,
    to: Option<&TechMap>,
    dropped: &mut Dropped,
) -> NoteTech {
    let Some(from) = from else {
        return n;
    };
    let mut out = n;
    for t in n.iter().filter(|t| t.id.is_user()) {
        let target = from.own_name(t.id).and_then(|name| {
            to.and_then(|m| m.own.iter().find(|o| o.name == name))
                .map(|o| TechId::user(o.n))
        });
        out = out.without(t.id);
        match target {
            Some(id) => out = out.with(Tech::with(id, t.value)),
            None => {
                if !dropped.techs.contains(&t.id) {
                    dropped.techs.push(t.id);
                }
            }
        }
    }
    out
}

/// What a paste or a move onto other tracks left out: the techniques (and direction and
/// string) the targets do not play, and whether a linked copy was made unique for it.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub dropped: Dropped,
    pub map: Option<TechMap>,
    /// A linked clip had to become its own: its target plays less than its siblings.
    pub unlinked: bool,
    /// The clips were moved (not pasted or copied): the card says so (review W1).
    pub moved: bool,
}

/// fix-ui (reviews B-M1, A-L4) — clips pasted, copied or moved onto other tracks keep what
/// each target's profile plays (ADR 0170's one rule, `PlayProfile::keep`): an inserted
/// clip's notes are kept in place; a clip moved to another track gets a `SetNoteTech` after
/// its move, in the same batch (one undo step). A **linked** clip shares its notes with its
/// siblings, so one that would lose something becomes unique first (born unique, or *Make
/// unique* before its techniques change) — the siblings keep theirs.
pub fn keep_across_tracks(
    project: &cantus_core::Project,
    commands: &mut Vec<cantus_core::Command>,
    source: Option<&TechMap>,
) -> Kept {
    use cantus_core::Command;
    let prof_of = |track: cantus_core::TrackId| {
        project.track(track).map(|t| {
            (
                cantus_core::play_profile_inst::track_profile(t), // r47:drummer
                t.tech_map.as_deref().cloned(),
            )
        })
    };
    let mut out = Kept::default();
    let mut extra: Vec<(usize, Vec<Command>)> = Vec::new();
    // The link groups a clip left, and the clip that left (review N5).
    let mut left: Vec<(cantus_core::LinkId, cantus_core::ClipId)> = Vec::new();
    for (i, cmd) in commands.iter_mut().enumerate() {
        match cmd {
            Command::InsertClip { track, clip } => {
                if let Some((prof, m)) = prof_of(*track) {
                    let d = keep_on_paste(&mut clip.notes, &prof, source, m.as_ref());
                    if !d.is_empty() {
                        // What was left out is named by the map it came from.
                        out.map = out.map.take().or(source.cloned()).or(m);
                        if let Some(l) = clip.link.take() {
                            out.unlinked = true;
                            left.push((l, clip.id));
                        }
                    }
                    out.dropped.merge(&d);
                }
            }
            Command::MoveClipToTrack { from, to, clip } if from != to => {
                let Some(c) = project.track(*from).and_then(|t| t.clip(*clip)) else {
                    continue;
                };
                let Some((prof, m)) = prof_of(*to) else {
                    continue;
                };
                let from_map = project.track(*from).and_then(|t| t.tech_map.as_deref());
                let mut techs = Vec::new();
                for n in &c.notes {
                    if let Some(q) = n.tech {
                        let mut d0 = Dropped::default();
                        let q = by_name(q, from_map, m.as_ref(), &mut d0);
                        out.dropped.merge(&d0);
                        let (kept, d) = prof.keep(&q);
                        if kept != n.tech {
                            techs.push((n.id, kept));
                        }
                        out.dropped.merge(&d);
                    }
                }
                if techs.is_empty() {
                    continue;
                }
                out.map = out.map.take().or(from_map.cloned()).or(m);
                let mut after = Vec::new();
                out.moved = true;
                if let Some(l) = c.link {
                    left.push((l, c.id));
                    out.unlinked = true;
                    after.push(Command::SetClipLink {
                        track: *to,
                        clip: *clip,
                        link: None,
                    });
                }
                after.push(Command::SetNoteTech {
                    track: *to,
                    clip: *clip,
                    techs,
                });
                extra.push((i + 1, after));
            }
            Command::Batch {
                commands: inner, ..
            } => {
                let k = keep_across_tracks(project, inner, source);
                out.map = out.map.take().or(k.map);
                out.unlinked |= k.unlinked;
                out.dropped.merge(&k.dropped);
            }
            _ => {}
        }
    }
    for (at, cmds) in extra.into_iter().rev() {
        for (k, c) in cmds.into_iter().enumerate() {
            commands.insert(at + k, c);
        }
    }
    // fix-ui (review N5): a group the unique clip leaves with one member is no group — that
    // member is unlinked too (the same undo step gives both back).
    for (l, gone) in left {
        let mut members: Vec<(cantus_core::TrackId, cantus_core::ClipId)> = project
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter().map(move |c| (t.id, c)))
            .filter(|(_, c)| c.link == Some(l) && c.id != gone)
            .map(|(t, c)| (t, c.id))
            .collect();
        for c in commands.iter() {
            match c {
                Command::SetClipLink {
                    track,
                    clip,
                    link: Some(x),
                } if *x == l && *clip != gone => members.push((*track, *clip)),
                Command::InsertClip { track, clip } if clip.link == Some(l) => {
                    members.push((*track, clip.id))
                }
                _ => {}
            }
        }
        members.sort();
        members.dedup();
        if let [(track, clip)] = members[..] {
            commands.push(Command::SetClipLink {
                track,
                clip,
                link: None,
            });
        }
    }
    out
}

/// How long the paste's report card stays, seconds.
pub const REPORT_SECS: f64 = 8.0;

/// The card a paste that left techniques out shows (fix-ui, review B-M1): in the window's
/// card stack, beside the status line's words, until its time is up or its ✕.
#[derive(Clone, Debug)]
pub struct PasteReport {
    /// The card's title (`roll.paste.title` for a paste).
    pub title: String,
    pub body: String,
    /// The first technique left out: the card's picture.
    pub mark: Option<TechId>,
    pub at: std::time::Instant,
}

impl PasteReport {
    pub fn live(&self, now: std::time::Instant) -> bool {
        now.duration_since(self.at).as_secs_f64() < REPORT_SECS
    }
}

/// Say what a paste or a move left out: the status line and the card (nothing when it kept
/// everything).
pub fn report(app: &mut crate::app::CantusApp, d: &Dropped, map: Option<&TechMap>) {
    report_kept(
        app,
        &Kept {
            dropped: d.clone(),
            map: map.cloned(),
            unlinked: false,
            moved: false,
        },
    );
}

/// [`report`], for clips: a linked copy made unique is said too.
pub fn report_kept(app: &mut crate::app::CantusApp, k: &Kept) {
    let d = &k.dropped;
    let Some(mut text) = dropped_text(d, k.map.as_ref()) else {
        return;
    };
    if k.unlinked {
        text.push(' ');
        text.push_str(&t(if k.moved {
            "roll.move.unlinked"
        } else {
            "roll.paste.unlinked"
        }));
    }
    app.set_status(text.clone());
    app.piano_roll.paste_report = Some(PasteReport {
        title: t(if k.moved {
            "roll.move.title"
        } else {
            "roll.paste.title"
        }),
        body: text,
        mark: d.techs.first().copied(),
        at: std::time::Instant::now(),
    });
}

/// The toast that reports what a paste dropped (`None` when it dropped nothing).
pub fn dropped_text(d: &Dropped, map: Option<&TechMap>) -> Option<String> {
    if d.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = d.techs.iter().map(|id| tech_name(*id, map)).collect();
    if d.dir {
        parts.push(t("roll.paste.dir"));
    }
    if d.string {
        parts.push(t("roll.paste.string"));
    }
    Some(tf("roll.paste.dropped", &[("list", &parts.join(", "))]))
}

/// The spreads the strum menu offers, ms.
const SPREADS: [f32; 4] = [8.0, 12.0, 20.0, 40.0];
/// The rhythm strips it offers: a folk pattern, quarters, eighths, with a chuck, chucks.
const STRIPS: [&str; 5] = ["D-DU-UDU", "D-D-D-D-", "DUDUDUDU", "D-DUXUDU", "X-X-X-X-"];

/// r45:roll — the toolbar's technique brush and strum tool (ADR 0170).
pub fn toolbar(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::super::clips_chrome::Toolbar,
    id: egui::Id,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) {
    let prof = profile(app, track);
    let map = app
        .project()
        .track(track)
        .and_then(|t| t.tech_map.as_deref().cloned());
    if !prof.techs.is_empty() {
        let current = brush(app, track);
        let value = current.map_or_else(|| t("roll.brush.none"), |b| tech_name(b, map.as_ref()));
        let caption = t("roll.brush");
        if let Some(r) = bar.field(ui, id.with("brush"), Some(&caption), &value, 96.0, || {
            t("roll.brush.tip")
        }) {
            egui::Popup::menu(&r)
                .frame(egui::Frame::NONE)
                .show_fit(|ui| {
                    if let Some(pick) = brush_menu(ui, &prof, map.as_ref(), current) {
                        set_brush(app, track, pick);
                        ui.close();
                    }
                });
        }
    }
    // r47:drummer (ADR 0183) — note repeat on a kit: its rate, and its card.
    if prof.family == cantus_core::play_profile_inst::Family::Drums {
        repeat_field(app, ui, bar, id); // r48:drum
    }
    if !prof
        .tools
        .contains(&cantus_core::play_profile_inst::Tool::Strum)
    {
        return;
    }
    // The strip as its strokes (↓·↓↑·↑↓↑), never as the letters it is stored in.
    let value: String = super::strum::Stroke::parse(&app.piano_roll.strip)
        .iter()
        .map(|k| k.glyph())
        .collect();
    let caption = t("roll.strum");
    if let Some(r) = bar.field(ui, id.with("strum"), Some(&caption), &value, 84.0, || {
        t("roll.strum.tip")
    }) {
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| {
                if let Some(done) = strum_menu(app, ui, track, clip) {
                    if done {
                        ui.close();
                    }
                }
            });
    }
}

/// r47:drummer — note repeat's field and its card (a function of its own since r48:drum: the
/// calm grid's toolbar has it too).
pub(super) fn repeat_field(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::super::clips_chrome::Toolbar,
    id: egui::Id,
) {
    // The word rides in the value, not the caption: a folded bar drops captions, and a
    // bare «1/16» beside the grid's would read as a second grid.
    let rate = app.settings.roll.drum_repeat;
    let value = if rate == 0 {
        t("drummer.repeat.off")
    } else {
        crate::i18n::tf("drummer.repeat.value", &[("rate", &rate_words(rate))])
    };
    if let Some(r) = bar.field(ui, id.with("repeat"), None, &value, 96.0, || {
        t("drummer.repeat.tip")
    }) {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new(REPEAT_FIELD), r.rect));
        crate::views::drum_grid_repeat::field_card(app, &r); // r47:drummer
    }
}

/// The accents and humanises the strum menu offers, 0…1 (fix-ui, review B-M4).
const ACCENTS: [f32; 4] = [0.0, 0.15, 0.3, 0.5];
const HUMANISES: [f32; 4] = [0.0, 0.1, 0.2, 0.4];

/// One row of the strum menu and what it does.
#[derive(Copy, Clone, Debug, PartialEq)]
enum StrumPick {
    Down,
    Up,
    /// Arm the line: the next drag over the chords strums them (fix-ui, review B-M4).
    Line,
    Spread(f32),
    Accent(f32),
    Humanise(f32),
    Strip(&'static str),
    Rhythm,
}

/// A strum menu row: its words (a locale key or a value's words) and how it is drawn.
enum Row {
    Act(Option<&'static str>, String, Check),
    Band(&'static str),
    Sep,
}

impl Row {
    fn item(&self) -> Item<'_> {
        match self {
            Row::Act(key, words, check) => Item::Action {
                label: key.map_or(Src::Str(words), Src::Key),
                check: *check,
                shortcut: None,
                submenu: false,
                enabled: true,
            },
            Row::Band(k) => Item::Band(Src::Key(k)),
            Row::Sep => Item::Separator,
        }
    }
}

/// The strum menu's rows: the strokes, the line, the spread, accent and humanise beside it,
/// the rhythm strips and *fill with the rhythm*.
fn strum_rows(v: &super::PianoRollView) -> Vec<(Option<StrumPick>, Row)> {
    let key = |k: &'static str, c: Check| Row::Act(Some(k), String::new(), c);
    let words = |w: String, c: Check| Row::Act(None, w, c);
    let pct = |v: f32| format!("{:.0} %", v * 100.0);
    let mut rows = vec![
        (Some(StrumPick::Down), key("roll.strum.down", Check::Off)),
        (Some(StrumPick::Up), key("roll.strum.up", Check::Off)),
        (
            Some(StrumPick::Line),
            key("roll.strum.line", Check::Radio(v.strum_line)),
        ),
        (None, Row::Band("roll.strum.spread")),
    ];
    for ms in SPREADS {
        let c = Check::Radio(v.strum.spread_ms == ms);
        rows.push((Some(StrumPick::Spread(ms)), words(format!("{ms:.0} ms"), c)));
    }
    rows.push((None, Row::Band("roll.strum.accent")));
    for x in ACCENTS {
        let c = Check::Radio(v.strum.accent == x);
        rows.push((Some(StrumPick::Accent(x)), words(pct(x), c)));
    }
    rows.push((None, Row::Band("roll.strum.humanise")));
    for x in HUMANISES {
        let c = Check::Radio(v.strum.humanise == x);
        rows.push((Some(StrumPick::Humanise(x)), words(pct(x), c)));
    }
    rows.push((None, Row::Band("roll.strum.rhythm")));
    for strip in STRIPS {
        let glyphs: String = super::strum::Stroke::parse(strip)
            .iter()
            .map(|k| k.glyph())
            .collect();
        let c = Check::Radio(v.strip == strip);
        rows.push((Some(StrumPick::Strip(strip)), words(glyphs, c)));
    }
    rows.push((None, Row::Sep));
    rows.push((
        Some(StrumPick::Rhythm),
        key("roll.strum.apply_rhythm", Check::Off),
    ));
    rows
}

/// The strum menu; `Some(true)` when it did something that closes it.
fn strum_menu(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> Option<bool> {
    let rows = strum_rows(&app.piano_roll);
    let items: Vec<Item<'_>> = rows.iter().map(|(_, r)| r.item()).collect();
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 220.0);
    let pick = rows.get(clicks.clicked?)?.0?;
    Some(strum_pick(app, track, clip, pick))
}

/// Do what a strum menu row says; whether it closes the menu.
fn strum_pick(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
    pick: StrumPick,
) -> bool {
    use cantus_core::note_art::Bow;
    let v = &mut app.piano_roll;
    match pick {
        StrumPick::Down | StrumPick::Up => {
            let dir = if pick == StrumPick::Down {
                Bow::Down
            } else {
                Bow::Up
            };
            apply_strum(app, track, clip, dir);
            return true;
        }
        StrumPick::Line => {
            v.strum_line = !v.strum_line;
            v.strum_track = v.strum_line.then_some(track);
            return true;
        }
        StrumPick::Rhythm => {
            apply_rhythm(app, track, clip);
            return true;
        }
        StrumPick::Spread(x) => v.strum.spread_ms = x,
        StrumPick::Accent(x) => v.strum.accent = x,
        StrumPick::Humanise(x) => v.strum.humanise = x,
        StrumPick::Strip(x) => v.strip = x.to_string(),
    }
    store_prefs(app);
    false
}

/// The song's ticks a millisecond at its tempo.
fn ticks_per_ms(app: &crate::app::CantusApp) -> f64 {
    cantus_core::time::PPQ as f64 * app.project().tempo_bpm / 60_000.0
}

/// The selected notes of the clip.
fn selected(
    app: &crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> Vec<Note> {
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return Vec::new();
    };
    c.notes
        .iter()
        .filter(|n| app.selected_notes.contains(&n.id))
        .cloned()
        .collect()
}

/// fix-ui (review B-M3) — notes grouped into the chords a guitarist strikes: a chord is the
/// notes that start while its first note still sounds and within half a beat of it (a
/// strummed chord's spread notes are one chord again; the next chord starts a new one).
pub fn chords(notes: &[Note]) -> Vec<Vec<Note>> {
    let mut sorted: Vec<&Note> = notes.iter().collect();
    sorted.sort_by_key(|n| (n.start, n.pitch, n.id));
    let half = cantus_core::time::Ticks(cantus_core::time::PPQ / 2);
    let mut out: Vec<Vec<Note>> = Vec::new();
    for n in sorted {
        match out.last_mut() {
            Some(g) if n.start < g[0].end() && n.start - g[0].start <= half => g.push(n.clone()),
            _ => out.push(vec![n.clone()]),
        }
    }
    out
}

/// Strum `notes` chord by chord with `s`: the notes changed, every chord of two or more.
fn strummed(notes: &[Note], s: &super::strum::Strum, tpm: f64) -> Vec<Note> {
    chords(notes)
        .into_iter()
        .filter(|c| c.len() >= 2)
        .flat_map(|c| super::strum::strum(&c, s, tpm))
        .collect()
}

/// Strum the selected chords (ADR 0170), each on its own (fix-ui, review B-M3): one
/// `SetNotes`, one undo step.
pub fn apply_strum(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
    dir: cantus_core::note_art::Bow,
) -> bool {
    let s = super::strum::Strum {
        dir,
        ..app.piano_roll.strum
    };
    let notes = strummed(&selected(app, track, clip), &s, ticks_per_ms(app));
    if notes.is_empty() {
        app.set_status(t("roll.strum.none"));
        return false;
    }
    app.exec(cantus_core::Command::SetNotes { track, clip, notes })
}

/// fix-ui (review B-M4) — a strum drawn as a line over the chords: the chords whose notes
/// start in the line's span of time and sit on the rows it crosses are strummed; drawn up
/// the screen (from the low strings) a down strum, down the screen an up strum; a line
/// that leans across time sets the spread (its length over the strings), a vertical one
/// keeps the spread chosen. One undo step. `from`/`to` are content beats and pitches.
pub fn strum_line(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
    from: (f32, u8),
    to: (f32, u8),
) -> bool {
    use cantus_core::note_art::Bow;
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return false;
    };
    let (b0, b1) = (from.0.min(to.0), from.0.max(to.0));
    let (lo, hi) = (from.1.min(to.1), from.1.max(to.1));
    let slack = 0.125;
    let crossed: Vec<Note> = c
        .notes
        .iter()
        .filter(|n| {
            let b = n.start.as_beats_f64() as f32;
            b >= b0 - slack && b <= b1 + slack && n.pitch >= lo && n.pitch <= hi
        })
        .cloned()
        .collect();
    let dir = if to.1 >= from.1 { Bow::Down } else { Bow::Up };
    let mut s = super::strum::Strum {
        dir,
        ..app.piano_roll.strum
    };
    let tpm = ticks_per_ms(app);
    let strings = crossed
        .iter()
        .map(|n| n.pitch)
        .collect::<std::collections::BTreeSet<_>>();
    let span_ms = (b1 - b0) as f64 * cantus_core::time::PPQ as f64 / tpm;
    if span_ms >= 4.0 && strings.len() >= 2 {
        s.spread_ms = (span_ms / (strings.len() - 1) as f64).clamp(2.0, 120.0) as f32;
    }
    let notes = strummed(&crossed, &s, tpm);
    if notes.is_empty() {
        app.set_status(t("roll.strum.none"));
        return false;
    }
    app.exec(cantus_core::Command::SetNotes { track, clip, notes })
}

/// The line's gesture in the grid while it is armed: a drag draws it, letting go strums.
/// `true` when it took the pointer (the tools then leave it alone).
pub(super) fn strum_line_input(
    app: &mut crate::app::CantusApp,
    ui: &egui::Ui,
    geo: &super::Geo<'_>,
    resp: &egui::Response,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> bool {
    if !app.piano_roll.strum_line {
        return false;
    }
    // fix-ui (review N8): armed on one track, it lets go on another, or on a profile with no
    // strum — the grid is the tools' again, and the status line says so.
    let strums = profile(app, track)
        .tools
        .contains(&cantus_core::play_profile_inst::Tool::Strum);
    if !strums || app.piano_roll.strum_track.is_some_and(|t| t != track) {
        app.piano_roll.strum_line = false;
        app.piano_roll.strum_track = None;
        app.piano_roll.strum_drag = None;
        app.set_status(t("roll.strum.line_off"));
        return false;
    }
    if resp.hovered() {
        crate::kit::hint::set_text(
            ui.ctx(),
            &t("roll.strum.line"),
            &t("roll.strum.line_tip"),
            crate::kit::hint::Caps::NONE,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.piano_roll.strum_line = false;
        app.piano_roll.strum_drag = None;
        return true;
    }
    let press = ui.input(|i| i.pointer.press_origin());
    if resp.drag_started_by(egui::PointerButton::Primary) {
        if let Some(p) = press {
            app.piano_roll.strum_drag = Some((p, p));
        }
    }
    if resp.dragged_by(egui::PointerButton::Primary) {
        if let (Some(d), Some(p)) = (
            app.piano_roll.strum_drag.as_mut(),
            resp.interact_pointer_pos(),
        ) {
            d.1 = p;
        }
    }
    if resp.drag_stopped() {
        if let Some((p0, p1)) = app.piano_roll.strum_drag.take() {
            let at = |p: egui::Pos2| (geo.beats(p.x), geo.pitch_at(p.y));
            if strum_line(app, track, clip, at(p0), at(p1)) {
                app.piano_roll.strum_line = false;
            }
        }
    }
    true
}

/// The line while it is drawn.
pub(super) fn paint_strum_line(
    b: &mut crate::kit::Brush,
    v: &super::PianoRollView,
    s: &crate::kit::Style,
) {
    if let Some((p0, p1)) = v.strum_drag {
        b.segment(p0, p1, 2.0 * s.k, s.t.highlight, true);
        b.dot(p1, 3.0 * s.k, s.t.highlight);
    }
}

/// fix-ui (review B-M4) — the keys a track's live zone or its hosted map's key-switches
/// take: greyed on the roll's keyboard (they choose techniques, they play no note).
pub fn hidden_keys(app: &crate::app::CantusApp, track: cantus_core::TrackId) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    if let Some((_, t, p)) = &app.piano_roll.profile {
        if *t == track {
            out.extend(p.hidden_keys);
        }
    }
    if let Some(live) = app
        .project()
        .track(track)
        .and_then(|t| t.score.live.as_ref())
    {
        let keys = live.keys.iter().map(|k| k.key);
        if let (Some(lo), Some(hi)) = (keys.clone().min(), keys.max()) {
            out.push((lo, hi));
        }
    }
    out
}

/// The greyed band over those keys on the keyboard.
pub(super) fn paint_hidden(
    b: &mut crate::kit::Brush,
    geo: &super::Geo<'_>,
    keys: egui::Rect,
    ranges: &[(u8, u8)],
    s: &crate::kit::Style,
) {
    for (lo, hi) in ranges {
        let (Some(a), Some(z)) = (geo.axis.lane_of(*lo), geo.axis.lane_of(*hi)) else {
            continue;
        };
        let (a, z) = (a.min(z), a.max(z));
        let r = egui::Rect::from_min_max(
            egui::pos2(keys.left(), geo.y(z as f32 + 1.0)),
            egui::pos2(keys.right(), geo.y(a as f32)),
        );
        let r = b.snap_rect(r.intersect(keys));
        if r.height() <= 0.0 {
            continue;
        }
        b.rect(
            r,
            crate::kit::Fill::Solid(crate::kit::color::with_alpha(s.t.panel, 0.78)),
        );
        let px = b.px();
        b.hline(r.left(), r.right(), r.top(), px, s.t.text_dim);
        b.hline(r.left(), r.right(), r.bottom(), px, s.t.text_dim);
    }
}

/// Fill the selection's span with the rhythm strip, a stroke a grid step (ADR 0170): the
/// selected notes are the chord; one `Batch`, one undo step.
pub fn apply_rhythm(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> bool {
    use cantus_core::time::Ticks;
    let chord = selected(app, track, clip);
    if chord.is_empty() {
        app.set_status(t("roll.strum.none"));
        return false;
    }
    let from = chord.iter().map(|n| n.start).min().unwrap_or(Ticks::ZERO);
    let to = chord.iter().map(|n| n.end()).max().unwrap_or(from);
    let step = app.piano_roll.grid.max(Ticks(1));
    let strip = super::strum::Stroke::parse(&app.piano_roll.strip);
    let s = app.piano_roll.strum;
    let tpm = ticks_per_ms(app);
    // The chord's pitches once each, as the first stroke plays them.
    let mut pitches: Vec<Note> = Vec::new();
    for n in &chord {
        if !pitches.iter().any(|p| p.pitch == n.pitch) {
            pitches.push(n.clone());
        }
    }
    let bus = &mut app.bus;
    let notes = super::strum::pattern(&pitches, &strip, step, from, to, &s, tpm, || {
        bus.new_note(Ticks::ZERO, Ticks(1), 60, 1).id
    });
    let ids: Vec<_> = chord.iter().map(|n| n.id).collect();
    let new_ids: Vec<_> = notes.iter().map(|n| n.id).collect();
    let ok = app.exec(cantus_core::Command::Batch {
        label_key: "roll.strum".into(),
        commands: vec![
            cantus_core::Command::RemoveNotes { track, clip, ids },
            cantus_core::Command::InsertNotes { track, clip, notes },
        ],
    });
    if ok {
        app.selected_notes = new_ids;
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::model::Project;
    use cantus_core::note_art::Bow;
    use cantus_core::time::Ticks;

    #[test]
    fn a_note_is_born_with_the_brush_and_the_held_key_over_it() {
        assert_eq!(born_with(None, None), None);
        let n = born_with(Some(tech::HARMONIC), Some(tech::PALM_MUTE)).unwrap();
        assert!(n.has(tech::HARMONIC) && n.has(tech::PALM_MUTE));
        let n = born_with(Some(tech::DEAD_NOTE), Some(tech::PALM_MUTE)).unwrap();
        assert!(
            n.has(tech::DEAD_NOTE) && n.has(tech::PALM_MUTE),
            "two groups"
        );
        let n = born_with(Some(tech::PALM_MUTE), Some(tech::PALM_MUTE)).unwrap();
        assert_eq!(n.iter().count(), 1);
    }

    #[test]
    fn a_paste_onto_a_piano_keeps_nothing_and_says_what_it_dropped() {
        let mut p = Project::new("p");
        let mut notes: Vec<Note> = (0..3)
            .map(|i| p.make_note(Ticks::beats(i), Ticks::QUARTER, 50, 100))
            .collect();
        let mut g = NoteTech::of(tech::PALM_MUTE);
        g.dir = Some(Bow::Down);
        notes[0].tech = Some(g);
        notes[1].tech = Some(NoteTech::of(tech::DEAD_NOTE));
        let d = keep_on_paste(&mut notes, &PlayProfile::piano(), None, None);
        assert!(notes.iter().all(|n| n.tech.is_none()));
        assert_eq!(d.techs, vec![tech::PALM_MUTE, tech::DEAD_NOTE]);
        assert!(d.dir);
        let text = dropped_text(&d, None).unwrap();
        assert!(text.contains(&t("roll.tech.palm_mute")), "{text}");
        assert!(text.contains(&t("roll.tech.dead_note")), "{text}");
        assert_eq!(dropped_text(&Dropped::default(), None), None);
    }
}
