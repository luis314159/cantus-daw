//! What the hand does with Halitus's pictures (a child of `views::inst::halitus::front`):
//!
//! - **the tube** plays: a press on it sounds the note whose first open hole is there, by the
//!   on-screen keyboard's own path; along it the notes follow, slurred or tongued as
//!   *Overlapping notes* says; Shift adds the octave key;
//! - **the mouthpiece**, along its cork: `fine`. On is sharper, off flatter, as a player
//!   tunes;
//! - **the bell**, up and down: `gain`;
//! - **the bead at the end of the breath's noise**: `aire`; **the one on the vibrato's
//!   crest**: `vib.depth` up and down, `vib.rate` sideways.
//!
//! A drag is one undo step, a double-click puts the control back; each has its knob too.

use super::parts::{id, reading, Cx};
use super::scene::{bore, end_of, nearest, Stage};
use super::{fingers, reed, vib, Face};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use cantus_core::{Command, MergeKey, TrackId};
use egui::{CursorIcon, Pos2, Rect, Sense, Vec2};

/// What the hand has hold of, and the value it had when taken.
#[derive(Copy, Clone, Debug)]
pub(super) struct Grip {
    what: Held,
    from: Pos2,
    /// Whether the hand has moved since: a press alone changes nothing.
    moved: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Held {
    /// The tube, playing.
    Tube,
    Mouth(f32),
    Bell(f32),
    /// The breath's bead: how far from its middle it was taken.
    Breath(f32),
    /// The vibrato's: the same, and the crest it stands on while held.
    Crest(Vec2, i32),
    /// Nothing there.
    Air,
}

/// The parts of the picture a hand can take.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Part {
    Mouth,
    Bell,
    Tube,
}

/// Cents to a point along the cork, and decibels to a point up the bell.
const CENTS: f32 = 2.0;
const DECIBELS: f32 = 0.25;
/// How hard a note is played from the tube.
const VELOCITY: u8 = 90;
/// How far past a part's edge the hand still has it, points of the picture.
const NEAR: f32 = 4.0;

/// How far along the bore the cork's own end is.
fn cork(inst: usize) -> f32 {
    let [x, y] = super::super::places(inst).cork;
    nearest(inst, Pos2::new(x, y)).0
}

/// The part of the picture at `q` (its own points), and how far along the bore that is.
fn part(inst: usize, q: Pos2) -> Option<(Part, f32)> {
    let lip = &super::super::places(inst).lip;
    let mut within = false;
    for (i, [ax, ay]) in lip.iter().enumerate() {
        let [bx, by] = lip[(i + 1) % lip.len()];
        if (*ay > q.y) != (by > q.y) && q.x < (bx - ax) * (q.y - ay) / (by - ay) + ax {
            within = !within;
        }
    }
    let (s, off) = nearest(inst, q);
    if within {
        return Some((Part::Bell, s));
    }
    let half = bore(inst, s)[2];
    if s < cork(inst) {
        // The mouthpiece is wider than its bore.
        return (off * half <= half.max(8.0) + NEAR).then_some((Part::Mouth, s));
    }
    (off * half <= half + NEAR).then_some((Part::Tube, s))
}

/// The written notes the tube plays: the first register's and the palm keys'.
fn plays() -> impl Iterator<Item = u8> {
    (58..=73u8).chain(86..=89)
}

/// The written note whose first open hole is nearest `s` along the bore; `octave` presses the
/// thumb's key with it.
fn written(inst: usize, s: f32, octave: bool) -> u8 {
    let far = |w: &u8| (end_of(inst, fingers::written(*w).first) - s).abs();
    let near = plays()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(58);
    if octave && near <= 73 {
        near + 12
    } else {
        near
    }
}

/// The key to press for the written note `w`: what it sounds, less the instrument's own
/// transposition, which the engine adds.
fn key(inst: usize, w: u8, transpose: f32) -> u8 {
    let up = i32::from(fingers::WRITTEN_UP[inst]);
    (i32::from(w) - up - transpose.round() as i32).clamp(0, 127) as u8
}

/// Whether the primary button went down this frame on `resp`.
fn taken(ui: &egui::Ui, resp: &egui::Response) -> Option<Pos2> {
    let down = ui.input(|i| i.pointer.primary_pressed());
    let at = ui.input(|i| i.pointer.press_origin());
    at.filter(|_| down && resp.is_pointer_button_down_on())
}

/// Follow the hand: where it is, once it has moved; and whether it still holds.
fn follow(ui: &egui::Ui, grip: &mut Option<Grip>) -> Option<(Held, Vec2)> {
    let g = grip.as_mut()?;
    let q = ui.input(|i| i.pointer.interact_pos())?;
    g.moved |= (q - g.from).length() > 2.0;
    g.moved.then_some((g.what, q - g.from))
}

/// Let go when the button is up: what was held, if it had moved.
fn let_go(ui: &egui::Ui, grip: &mut Option<Grip>, ours: impl Fn(Held) -> bool) -> bool {
    let up = ui.input(|i| !i.pointer.primary_down());
    match *grip {
        Some(g) if up && ours(g.what) => {
            *grip = None;
            g.moved
        }
        _ => false,
    }
}

/// The help line for a part: its control, its value, and what the hand does there.
fn say(ui: &egui::Ui, c: &Cx<'_>, key: &str, tip: &str) {
    let Some(info) = c.spec.kind.param(key) else {
        return;
    };
    let mut said = String::new();
    reading(key, info.unit, c.spec.get(key), &mut said);
    let said = format!("{}. {}", super::parts::minus(&said), t(tip));
    hint::set_text(ui.ctx(), &t(info.label_key), &said, Caps::NONE);
}

/// `keys` back at their defaults, one undo step; none when they are there already.
fn home(app: &mut CantusApp, track: TrackId, keys: &[&str]) {
    let Some(spec) = app.native_of(track) else {
        return;
    };
    let to = |key: &str| spec.kind.param(key).map_or(0.0, |i| i.default);
    if keys.iter().all(|key| spec.get(key) == to(key)) {
        return;
    }
    let commands = keys.iter().map(|key| Command::SetInstrumentValue {
        track,
        key: (*key).to_string(),
        value: to(key),
    });
    app.exec(Command::Batch {
        label_key: "cmd.set_instrument_value".into(),
        commands: commands.collect(),
    });
    app.end_gesture();
}

/// The picture under the hand: the tube, the mouthpiece and the bell, inside `d`. The note the
/// hand asks for on the tube.
pub(super) fn stage(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (st, d): (&Stage, Rect),
) -> Option<(u8, u8)> {
    let inst = st.inst;
    let area = Rect::from_min_size(st.o, st.size).intersect(d);
    let resp = ui.interact(area, id(c.track, "stage"), Sense::click_and_drag());
    let at = |q: Pos2| part(inst, st.back(q));
    if let Some(q) = taken(ui, &resp) {
        let what = match at(q).map(|a| a.0) {
            Some(Part::Tube) => Held::Tube,
            Some(Part::Mouth) => Held::Mouth(c.spec.get("fine")),
            Some(Part::Bell) => Held::Bell(c.spec.get("gain")),
            None => Held::Air,
        };
        face.grip = Some(Grip {
            what,
            from: q,
            moved: false,
        });
    }
    let k = st.k();
    match follow(ui, &mut face.grip) {
        Some((Held::Mouth(was), by)) => {
            let cents = (was + CENTS * by.dot(st.along()) / k).round();
            set(app, c, "fine", cents);
        }
        Some((Held::Bell(was), by)) => {
            let db = ((was - DECIBELS * by.y / k) * 10.0).round() / 10.0;
            set(app, c, "gain", db);
        }
        _ => {}
    }
    let ours = |h: Held| matches!(h, Held::Tube | Held::Mouth(_) | Held::Bell(_) | Held::Air);
    let held = face.grip.map(|g| g.what).filter(|h| ours(*h));
    if let_go(ui, &mut face.grip, ours) && !matches!(held, Some(Held::Tube | Held::Air)) {
        app.end_gesture();
    }
    let over = resp.hover_pos().and_then(at);
    if resp.double_clicked() {
        match over.map(|a| a.0) {
            Some(Part::Mouth) => home(app, c.track, &["fine"]),
            Some(Part::Bell) => home(app, c.track, &["gain"]),
            _ => {}
        }
    }
    spots(face, st, inst);
    let shift = ui.input(|i| i.modifiers.shift);
    let hot = match held {
        Some(Held::Mouth(_)) => Some(Part::Mouth),
        Some(Held::Bell(_)) => Some(Part::Bell),
        Some(Held::Tube) => Some(Part::Tube),
        Some(_) => None,
        None => over.map(|a| a.0),
    };
    let (cursor, note) = match hot {
        Some(Part::Mouth) => {
            say(ui, c, "fine", "halitus.hint.mouthpiece");
            (CursorIcon::ResizeHorizontal, None)
        }
        Some(Part::Bell) => {
            say(ui, c, "gain", "halitus.hint.bell");
            (CursorIcon::ResizeVertical, None)
        }
        Some(Part::Tube) => {
            // Once pressed the hand need not keep to the tube: the nearest place on it plays.
            let q = ui.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()));
            let s = q.map(|q| nearest(inst, st.back(q)).0);
            let n = s.map(|s| written(inst, s, shift));
            if let Some(w) = n {
                let sounds = w - fingers::WRITTEN_UP[inst];
                let name = super::read::note(sounds);
                hint::set_text(ui.ctx(), &name, &t("halitus.hint.tube"), Caps::NONE);
            }
            (CursorIcon::PointingHand, n)
        }
        None => return None,
    };
    ui.ctx().set_cursor_icon(cursor);
    let down = ui.input(|i| i.pointer.primary_down());
    let note = note.filter(|_| down && held == Some(Held::Tube))?;
    Some((key(inst, note, c.spec.get("transpose")), VELOCITY))
}

/// Where the parts are, for the tests: each note's place on the tube, the mouthpiece's middle
/// and the bell's.
fn spots(face: &mut Face, st: &Stage, inst: usize) {
    let spot = |[x, y]: [f32; 2]| Rect::from_center_size(st.p(x, y), Vec2::splat(4.0 * st.k()));
    for w in plays() {
        let end = end_of(inst, fingers::written(w).first);
        let [x, y, _] = bore(inst, end);
        let name = format!("tube.{}", w - fingers::WRITTEN_UP[inst]);
        face.hits.note(name, spot([x, y]));
    }
    let [x, y, _] = bore(inst, 0.5 * cork(inst));
    face.hits.note("mouthpiece", spot([x, y]));
    let lip = &super::super::places(inst).lip;
    let n = lip.len() as f32;
    let mid = |i: usize| lip.iter().map(|q| q[i]).sum::<f32>() / n;
    face.hits.note("bell", spot([mid(0), mid(1)]));
}

/// `key` at `v`, held to its range, in the gesture under way.
fn set(app: &mut CantusApp, c: &Cx<'_>, key: &str, v: f32) {
    let Some(info) = c.spec.kind.param(key) else {
        return;
    };
    let v = v.clamp(info.min, info.max);
    if v != c.spec.get(key) {
        app.set_inst_value(c.track, key, v, true);
    }
}

/// A bead's place under the hand.
fn bead(ui: &mut egui::Ui, c: &Cx<'_>, what: &str, at: Pos2) -> egui::Response {
    let r = Rect::from_center_size(at, Vec2::splat(22.0 * c.m.k));
    let resp = ui.interact(r, id(c.track, what), Sense::click_and_drag());
    if resp.hovered() || resp.is_pointer_button_down_on() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    resp
}

/// The bead at the end of the breath's noise: `aire`. Whether it is lit.
pub(super) fn breath(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    cut: &reed::Cut,
    aire: f32,
) -> bool {
    let at = cut.bead(aire);
    let resp = bead(ui, c, "breath", at);
    if let Some(q) = taken(ui, &resp) {
        face.grip = Some(Grip {
            what: Held::Breath(at.x - q.x),
            from: q,
            moved: false,
        });
    }
    let ours = |h: Held| matches!(h, Held::Breath(_));
    if face.grip.is_some_and(|g| ours(g.what)) {
        if let Some((Held::Breath(off), by)) = follow(ui, &mut face.grip) {
            let x = face.grip.map_or(0.0, |g| g.from.x) + by.x + off;
            set(app, c, "aire", (cut.aire(x) * 10.0).round() / 10.0);
        }
    }
    if let_go(ui, &mut face.grip, ours) {
        app.end_gesture();
    }
    if resp.double_clicked() {
        home(app, c.track, &["aire"]);
    }
    if resp.hovered() {
        say(ui, c, "aire", "halitus.hint.turbulence");
    }
    face.hits.note("breath.bead", resp.rect);
    resp.hovered() || face.grip.is_some_and(|g| ours(g.what))
}

/// The bead on the vibrato's crest: `vib.depth` and `vib.rate`, one command for both. The
/// crest it stands on, and whether it is lit.
pub(super) fn vibrato(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    plot: &vib::Plot,
    (depth, rate): (f32, f32),
) -> (i32, bool) {
    let held = |face: &Face| match face.grip {
        Some(Grip {
            what: Held::Crest(off, n),
            ..
        }) => Some((off, n)),
        _ => None,
    };
    let n = held(face).map_or_else(|| vib::crest(rate), |h| h.1);
    let at = c.m.p(plot.x(vib::when(n, rate)), plot.y(depth));
    let resp = bead(ui, c, "crest", at);
    if let Some(q) = taken(ui, &resp) {
        face.grip = Some(Grip {
            what: Held::Crest(at - q, n),
            from: q,
            moved: false,
        });
    }
    if let Some((off, n)) = held(face) {
        if let Some((_, by)) = follow(ui, &mut face.grip) {
            let q = face.grip.map_or(at, |g| g.from) + by + off;
            // The screen's point on the board.
            let o = c.m.p(0.0, 0.0);
            let (x, y) = ((q.x - o.x) / c.m.k, (q.y - o.y) / c.m.k);
            let cents = plot.cents(y).round();
            let hz = (vib::rate_at(n, plot.s(x)) * 20.0).round() / 20.0;
            both(app, c, cents, hz);
        }
    }
    if let_go(ui, &mut face.grip, |h| matches!(h, Held::Crest(..))) {
        app.end_gesture();
    }
    if resp.double_clicked() {
        home(app, c.track, &["vib.depth", "vib.rate"]);
    }
    if resp.hovered() {
        say(ui, c, "vib.depth", "halitus.hint.crest");
    }
    face.hits.note("vib.bead", resp.rect);
    (n, resp.hovered() || held(face).is_some())
}

/// The vibrato's two numbers in the gesture under way: one command, so one undo step.
fn both(app: &mut CantusApp, c: &Cx<'_>, cents: f32, hz: f32) {
    let kept = |key: &str, v: f32| {
        let info = c.spec.kind.param(key);
        info.map_or(v, |i| v.clamp(i.min, i.max))
    };
    let new = [
        ("vib.depth", kept("vib.depth", cents)),
        ("vib.rate", kept("vib.rate", hz)),
    ];
    if new.iter().all(|(key, v)| c.spec.get(key) == *v) {
        return;
    }
    let commands = new.map(|(key, value)| Command::SetInstrumentValue {
        track: c.track,
        key: key.into(),
        value,
    });
    app.exec_merging(
        Command::Batch {
            label_key: "cmd.set_instrument_value".into(),
            commands: commands.into(),
        },
        MergeKey::of(&("inst", c.track.0, "halitus.front", "crest")),
    );
}

/// Sound the note the hand asks for, on the tube or on the keyboard; nothing asked, or the
/// pointer gone from the window, lets go. The new note comes before the old one goes, so
/// *Overlapping notes* says whether they are slurred.
pub(super) fn play(app: &mut CantusApp, ui: &egui::Ui, track: TrackId, asked: Option<(u8, u8)>) {
    let here = ui.input(|i| i.pointer.primary_down() && i.pointer.latest_pos().is_some());
    let asked = asked.filter(|_| here);
    let playing = app.inst.held.first().copied();
    if asked.map(|a| a.0) == playing {
        return;
    }
    let before = std::mem::take(&mut app.inst.held);
    if let Some((key, velocity)) = asked {
        app.engine.note_on(track, key, velocity);
        app.inst.held.push(key);
    }
    for key in before {
        app.engine.note_off(track, key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each note of the tube is played at its own hole, on both instruments, Shift an octave
    /// up; and the mouthpiece and the bell are where the picture has them.
    #[test]
    fn the_tube_plays_the_note_whose_hole_is_there() {
        for inst in [0, 1] {
            for w in plays() {
                let end = end_of(inst, fingers::written(w).first);
                assert_eq!(written(inst, end, false), w, "{inst} {w}");
                let up = if w <= 73 { w + 12 } else { w };
                assert_eq!(written(inst, end, true), up);
                let [x, y, _] = bore(inst, end);
                let got = part(inst, Pos2::new(x, y)).map(|p| p.0);
                // (The lowest note's way out is the bell itself, which is the gain's.)
                let want = if w == 58 { Part::Bell } else { Part::Tube };
                assert_eq!(got, Some(want), "{inst} {w}");
            }
            let [x, y, _] = bore(inst, 0.5 * cork(inst));
            assert_eq!(part(inst, Pos2::new(x, y)).unwrap().0, Part::Mouth);
            assert_eq!(part(inst, Pos2::new(400.0, 60.0)), None);
            assert_eq!(key(inst, 69, 0.0), 69 - fingers::WRITTEN_UP[inst]);
            assert_eq!(key(inst, 69, 3.0), 66 - fingers::WRITTEN_UP[inst]);
        }
    }
}
