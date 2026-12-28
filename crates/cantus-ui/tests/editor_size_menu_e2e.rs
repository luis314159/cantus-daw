//! The size chosen on an editor's ⋯ menu is the window's (round 51, faces 7). End to end:
//! `CantusApp::assemble` driven as a person drives it (`paths_rig`), the size chosen by
//! clicking ⋯, *Size…* and its row, on a window that stays open. Three units, one for each way
//! an editor is hosted: Chorda (a native instrument whose board fills its window, a tab of the
//! dock floating), Culmen (an effect whose board fills its window, an area of its own) and
//! Pulsus (its window designed at the shell's one size; a tab too, with its own menus).
//!
//! - The window grows and shrinks with the scale, its board with it, from its top-left
//!   corner; 100 % → 150 % → 100 % is the first size to a point.
//! - Without the room it is as large as fits, whole; and 100 % after it is the first size.
//! - Near the workspace's corner it moves only as far as it must to stay inside.
//! - Resized by hand, what it is now is what grows and shrinks.
//! - The grip and the menu give one size: the scale is never applied twice.
//! - Closed and opened again, or maximised and restored, it is the window it was, however
//!   often: by egui's own rect of it.
//! - Maximised it stays maximised, and is restored at the scale chosen meanwhile; docked it
//!   stays docked, as large as its leaf; pinned it stays pinned and sized, and pinned where
//!   it shares its leaf it floats with its board whole.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

mod paths_rig;

use cantus_core::*;
use cantus_ui::kit::shell::Shell;
use cantus_ui::views::fx;
use cantus_ui::views::inst;
use cantus_ui::views::pulsus_editor;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_device as device;
use egui::{Pos2, Rect, Vec2};
use paths_rig::*;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Unit {
    Chorda,
    Culmen,
    Pulsus,
    Arcus,
    Modulus,
}

impl Unit {
    /// The instrument on its track (Culmen's is only there for its strip).
    fn kind(self) -> InstrumentKind {
        match self {
            Unit::Arcus => InstrumentKind::BowedString,
            Unit::Modulus => InstrumentKind::Fm,
            _ => InstrumentKind::Chorda,
        }
    }
}

const UNITS: [Unit; 3] = [Unit::Chorda, Unit::Culmen, Unit::Pulsus];
/// The two that are tabs of the dock: the ones a person resizes by their edges.
const TABS: [Unit; 2] = [Unit::Chorda, Unit::Pulsus];

/// Native instruments, which `open_inst_editor` opens.
const NATIVE: [Unit; 3] = [Unit::Arcus, Unit::Chorda, Unit::Modulus];

/// A screen with room for each at 150 %, and one without room for any at 200 %.
const LARGE: Vec2 = Vec2::new(3000.0, 2000.0);
const SMALL: Vec2 = Vec2::new(1900.0, 1060.0);

/// The editor open on its face, with what the checks need of it.
struct Open {
    r: Rig,
    unit: Unit,
    key: device::DeviceKey,
    shell: Shell,
    designed: Vec2,
}

fn open(unit: Unit, screen: Vec2) -> Open {
    let mut p = Project::new("Sizes");
    let strip = p.strips[0].id;
    let mut t = p.make_track("Track");
    t.strip = Some(strip);
    t.instrument = match unit {
        Unit::Pulsus => InstrumentSpec::Pulsus(PulsusParams::studio()),
        _ => InstrumentSpec::Native(NativeSpec::new(unit.kind())),
    };
    let track = t.id;
    p.tracks.push(t);
    let mut r = Rig::new(p);
    let (key, shell, designed) = match unit {
        Unit::Chorda | Unit::Arcus | Unit::Modulus => {
            r.app.open_instrument_window(track);
            r.app.inst.view = inst::View::Play;
            (
                inst::editor_id(track).value(),
                Shell::new(("inst", track.0)),
                inst::editor_size(unit.kind()),
            )
        }
        Unit::Pulsus => {
            r.app.open_instrument_window(track);
            (
                pulsus_editor::editor_id(track).value(),
                Shell::new(("pulsus", track.0)),
                cantus_ui::kit::shell::INSTRUMENT,
            )
        }
        Unit::Culmen => {
            let kind = EffectKind::Maximizer;
            r.app.add_effect(strip, kind);
            let effects = &r.app.project().strip(strip).unwrap().effects;
            let effect = effects.last().unwrap().id;
            r.app.open_effect_editor(strip, effect);
            (
                fx::device_id(effect).value(),
                fx::frame::shell_of(kind),
                fx::frame::designed_size(kind),
            )
        }
    };
    r.idle(12);
    // Opened on a laptop's window it floats at its own size; then the screen it is tested on.
    r.size = screen;
    r.idle(12);
    let o = Open {
        r,
        unit,
        key,
        shell,
        designed,
    };
    assert!(o.floats(), "{unit:?} floats");
    let d = o.window().size() - designed;
    assert!(d.min_elem() > -1.0 && d.max_elem() < 20.0, "{unit:?}: {d}");
    o
}

impl Open {
    /// The window as its shell drew it: header, body and footer.
    fn window(&self) -> Rect {
        let shown = device::shown(&self.r.ctx, self.key).expect("the editor drew");
        shown.0
    }

    fn layer(&self) -> egui::LayerId {
        device::with_registry(&self.r.ctx, |reg| reg.get(self.key).and_then(|e| e.layer))
            .expect("the editor's layer")
    }

    /// The window with its frame and its tab bar.
    fn outer(&self) -> Rect {
        let id = self.layer().id;
        let at = self.r.ctx.memory(|m| m.area_rect(id));
        at.expect("the window's area")
    }

    fn area(&self) -> Rect {
        device::workspace_area(&self.r.ctx).expect("the workspace")
    }

    fn floats(&self) -> bool {
        let pane = Pane::Device(self.key);
        self.unit == Unit::Culmen || self.r.app.workspace.is_floating(pane)
    }

    /// `pct` chosen with the mouse: ⋯, *Size…*, its row; Pulsus's by its size key, which its
    /// bar shows under the pointer (its menu's row has a test of its own).
    fn choose(&mut self, pct: &str) {
        self.choose_by(pct, self.unit != Unit::Pulsus);
    }

    /// `pct` chosen by the ⋯ menu's row, or else by the size key.
    fn choose_by(&mut self, pct: &str, row: bool) {
        let header = device::shown(&self.r.ctx, self.key).expect("drawn").1;
        self.r.hover(header.center());
        self.r.idle(2);
        if row {
            let more = self.r.control_named(header, "More");
            self.r.click(more.center());
            let row = self.r.must("Size\u{2026}");
            self.r.click(row.center());
        } else {
            let key = self.r.control_named(header, "Size");
            self.r.click(key.center());
        }
        let row = self.r.must(pct);
        self.r.click(row.center());
        let chosen = self.shell.chosen_scale(&self.r.ctx) * 100.0;
        assert_eq!(format!("{chosen:.0} %"), pct, "{:?}: chosen", self.unit);
        self.r.idle(12);
    }

    /// The board's scale, by what it draws: Chorda's picture (597 points on its board).
    fn board(&self) -> Option<f32> {
        let picture = self.r.app.inst.chorda.desk.hits.picture;
        (self.unit == Unit::Chorda).then(|| picture.width() / 597.0)
    }

    /// Put by hand with its window's corner at `at`.
    fn move_to(&mut self, at: Pos2) {
        if self.unit == Unit::Culmen {
            let to = Rect::from_min_size(at, self.window().size());
            device::remember_place(&self.r.ctx, self.key, to);
        } else {
            device::settle(&self.r.ctx, self.key, at);
        }
        self.r.idle(8);
        let got = self.outer().min;
        assert!(
            (got - at).length() < 2.0,
            "{:?}: {got:?}, {at:?}",
            self.unit
        );
    }

    /// Whole: at least its designed size at the scale its shell draws, and inside the
    /// workspace.
    fn whole(&self) -> Result<(), String> {
        let (window, k) = (self.window(), self.shell.scale(&self.r.ctx));
        let need = self.designed * k;
        if window.width() < need.x - 1.0 || window.height() < need.y - 1.0 {
            return Err(format!("{:?} for a face of {need:?}", window.size()));
        }
        let (outer, area) = (self.outer(), self.area());
        if !area.expand(1.0).contains_rect(outer) {
            return Err(format!("{outer:?} leaves the workspace {area:?}"));
        }
        Ok(())
    }
}

/// What went wrong, each with its unit: every one is seen in one run.
#[derive(Default)]
struct Bad(Vec<String>);

impl Bad {
    fn hold(&mut self, ok: bool, said: impl FnOnce() -> String) {
        if !ok {
            self.0.push(said());
        }
    }

    fn near(&mut self, what: &str, got: Vec2, want: Vec2, by: f32) {
        let d = (got - want).abs();
        self.hold(d.max_elem() <= by, || {
            format!("{what}: {got:?}, not {want:?}")
        });
    }

    /// One window, to a point on every side.
    fn same(&mut self, what: &str, now: Rect, was: Rect) {
        let d = (now.min - was.min).abs().max((now.max - was.max).abs());
        self.hold(d.max_elem() <= 1.0, || {
            format!(
                "{what}: {now:?} ({:?}), was {was:?} ({:?})",
                now.size(),
                was.size()
            )
        });
    }

    fn whole(&mut self, what: &str, o: &Open) {
        if let Err(e) = o.whole() {
            self.0.push(format!("{what}: {e}"));
        }
    }

    fn end(self) {
        assert!(self.0.is_empty(), "{}", self.0.join("\n"));
    }
}

#[test]
fn the_size_chosen_is_the_window_s_and_100_percent_brings_the_first_one_back() {
    let mut bad = Bad::default();
    for unit in UNITS {
        let mut o = open(unit, LARGE);
        let (first, board) = (o.window(), o.board());
        for (pct, k) in [("150 %", 1.5), ("75 %", 0.75), ("150 %", 1.5)] {
            o.choose(pct);
            let what = format!("{unit:?} at {pct}");
            let now = o.window();
            bad.near(&what, now.size(), first.size() * k, 2.0);
            let moved = (now.min - first.min).length();
            bad.hold(moved < 1.5, || format!("{what}: its corner moved {moved}"));
            bad.whole(&what, &o);
            if let (Some(a), Some(b)) = (board, o.board()) {
                let grew = b / a;
                bad.hold((grew / k - 1.0).abs() < 0.01, || {
                    format!("{what}: its board drawn at {grew} of the first")
                });
            }
        }
        o.choose("100 %");
        let what = format!("{unit:?} back at 100 %");
        bad.near(&what, o.window().size(), first.size(), 1.0);
        let moved = (o.window().min - first.min).length();
        bad.hold(moved < 1.5, || format!("{what}: its corner moved {moved}"));
    }
    bad.end();
}

/// Pulsus's ⋯ menu has the row the other editors' have: under a Calm title bar the size key
/// shows only while the pointer is on it.
#[test]
fn pulsus_s_size_is_chosen_in_its_menu_too() {
    let mut bad = Bad::default();
    let mut o = open(Unit::Pulsus, LARGE);
    let first = o.window().size();
    for (pct, k, by) in [("150 %", 1.5, 2.0), ("100 %", 1.0, 1.0)] {
        o.choose_by(pct, true);
        let what = format!("Pulsus at {pct} by its menu");
        bad.near(&what, o.window().size(), first * k, by);
        bad.whole(&what, &o);
    }
    bad.end();
}

#[test]
fn without_the_room_it_is_as_large_as_fits_and_whole() {
    let mut bad = Bad::default();
    for unit in UNITS {
        let mut o = open(unit, SMALL);
        let first = o.window().size();
        o.choose("200 %");
        let what = format!("{unit:?} at 200 % on {SMALL:?}");
        let (now, room) = (o.window().size(), o.area().size());
        bad.whole(&what, &o);
        bad.hold(now.x > first.x * 1.1 && now.y > first.y * 1.1, || {
            format!("{what}: {now:?} from {first:?}")
        });
        // One way or the other it takes the room there is.
        let spare = room - o.outer().size();
        bad.hold(spare.min_elem() < 24.0, || {
            format!("{what}: {spare:?} left")
        });
        // The shape it had, not stretched to the screen's.
        let shape = (now.x / now.y) / (first.x / first.y);
        bad.hold((shape - 1.0).abs() < 0.02, || {
            format!("{what}: {now:?} is another shape than {first:?}")
        });
        o.choose("100 %");
        let what = format!("{unit:?} back at 100 % on {SMALL:?}");
        bad.near(&what, o.window().size(), first, 1.0);
    }
    bad.end();
}

#[test]
fn by_the_workspace_s_corner_it_moves_only_as_far_as_it_must() {
    let mut bad = Bad::default();
    for unit in UNITS {
        let mut o = open(unit, LARGE);
        let first = o.window().size();
        let at = o.area().max - o.outer().size() - Vec2::splat(30.0);
        o.move_to(at);
        o.choose("150 %");
        let what = format!("{unit:?} from {at:?}");
        bad.near(&what, o.window().size(), first * 1.5, 2.0);
        bad.whole(&what, &o);
        let left = o.area().max - o.outer().max;
        bad.hold(left.max_elem() < 24.0, || {
            format!("{what}: moved {left:?} further than it must")
        });
    }
    bad.end();
}

#[test]
fn resized_by_hand_what_it_is_now_grows_and_shrinks() {
    let mut bad = Bad::default();
    for unit in TABS {
        let mut o = open(unit, LARGE);
        let first = o.window().size();
        let corner = o.outer().max - Vec2::splat(2.0);
        o.r.drag(corner, corner + Vec2::new(160.0, 90.0));
        o.r.idle(4);
        let hand = o.window().size();
        let grew = hand - first;
        assert!(
            grew.x > 100.0 && grew.y > 50.0,
            "{unit:?} by hand: {grew:?}"
        );
        o.choose("150 %");
        let what = format!("{unit:?} from {hand:?} by hand");
        bad.near(&what, o.window().size(), hand * 1.5, 2.0);
        bad.whole(&what, &o);
        o.choose("100 %");
        bad.near(&what, o.window().size(), hand, 1.0);
        // By hand at another scale: that size is the one that shrinks.
        o.choose("150 %");
        let corner = o.outer().max - Vec2::splat(2.0);
        o.r.drag(corner, corner + Vec2::new(-90.0, -60.0));
        o.r.idle(4);
        let hand = o.window().size();
        o.choose("100 %");
        let what = format!("{unit:?} from {hand:?} by hand at 150 %");
        bad.near(&what, o.window().size(), hand / 1.5, 1.5);
    }
    bad.end();
}

#[test]
fn the_grip_s_scale_is_applied_once() {
    let mut bad = Bad::default();
    for unit in UNITS {
        let mut o = open(unit, LARGE);
        let first = o.window();
        // The shell's grip, at its footer's right end.
        let grip = first.max - Vec2::new(9.0, 10.0);
        o.r.drag(grip, grip + first.size() * 0.3);
        o.r.idle(12);
        let k = o.shell.chosen_scale(&o.r.ctx);
        assert!(k > 1.1 && k < 1.6, "{unit:?}: the grip chose {k}");
        let what = format!("{unit:?} by its grip, at {k}");
        bad.near(&what, o.window().size(), first.size() * k, 2.0);
        bad.whole(&what, &o);
    }
    bad.end();
}

/// Read from egui's own memory of the window, never from the place the app remembers: three
/// times over, so what is lost each time adds up.
#[test]
fn closed_and_opened_again_it_is_the_window_it_was() {
    let mut bad = Bad::default();
    for unit in NATIVE {
        for pct in ["100 %", "125 %"] {
            let mut o = open(unit, LARGE);
            if pct != "100 %" {
                o.choose(pct);
            }
            let track = o.r.app.inst.open.expect("the editor is open");
            let first = o.outer();
            for n in 1..=3 {
                o.r.app.close_inst_editor();
                o.r.idle(4);
                let gone = device::shown(&o.r.ctx, o.key).is_none();
                assert!(gone, "{unit:?} at {pct}: closed");
                o.r.app.open_inst_editor(track);
                o.r.idle(12);
                let what = format!("{unit:?} at {pct}, opened again {n}");
                bad.same(&what, o.outer(), first);
            }
        }
    }
    bad.end();
}

#[test]
fn maximised_and_restored_it_is_the_window_it_was() {
    let mut bad = Bad::default();
    for unit in [Unit::Arcus, Unit::Chorda, Unit::Modulus, Unit::Pulsus] {
        for pct in ["100 %", "125 %"] {
            let mut o = open(unit, LARGE);
            if pct != "100 %" {
                o.choose(pct);
            }
            let first = o.outer();
            for n in 1..=3 {
                device::toggle_maximise(&o.r.ctx, o.key);
                o.r.idle(12);
                let full = o.outer();
                assert!(full.width() > 2900.0, "{unit:?} maximised: {full:?}");
                device::toggle_maximise(&o.r.ctx, o.key);
                o.r.idle(12);
                let what = format!("{unit:?} at {pct}, restored {n}");
                bad.same(&what, o.outer(), first);
            }
        }
    }
    bad.end();
}

#[test]
fn maximised_it_stays_so_and_is_restored_at_the_scale_chosen() {
    let mut bad = Bad::default();
    for unit in UNITS {
        let mut o = open(unit, LARGE);
        let first = o.window();
        device::toggle_maximise(&o.r.ctx, o.key);
        o.r.idle(12);
        let full = o.window();
        assert!(full.width() > 2900.0, "{unit:?} maximised: {full:?}");
        o.choose("150 %");
        let what = format!("{unit:?} maximised");
        let still = device::is_maximised(&o.r.ctx, o.key);
        bad.hold(still, || format!("{what}: no longer"));
        bad.near(&what, o.window().size(), full.size(), 1.0);
        device::toggle_maximise(&o.r.ctx, o.key);
        o.r.idle(12);
        let what = format!("{unit:?} restored at 150 %");
        bad.near(&what, o.window().size(), first.size() * 1.5, 2.0);
        bad.whole(&what, &o);
        o.choose("100 %");
        let what = format!("{unit:?} restored, back at 100 %");
        bad.near(&what, o.window().size(), first.size(), 1.0);
    }
    bad.end();
}

/// Docked beside other tabs, a pin floats it in a new window: its frame and its tab bar go
/// round the board, not out of it. By egui's own rect of the window, to a point.
#[test]
fn pinned_out_of_a_shared_leaf_its_board_is_whole() {
    let mut bad = Bad::default();
    for unit in [Unit::Arcus, Unit::Chorda, Unit::Pulsus] {
        let mut o = open(unit, LARGE);
        let pane = Pane::Device(o.key);
        // What the window has round what its shell draws; and the board as it first opened.
        let round = o.outer().size() - o.window().size();
        let board = o.board();
        for (pct, k) in [("100 %", 1.0), ("125 %", 1.25)] {
            if k > 1.0 {
                o.choose(pct);
            }
            o.r.app.workspace.toggle_float(pane);
            o.r.idle(12);
            assert!(!o.floats(), "{unit:?} docked");
            let dock = &o.r.app.workspace.dock;
            let tab = dock.iter_all_tabs().find(|(_, p)| **p == pane);
            let leaf = tab.and_then(|(path, _)| dock.leaf(path.node_path()).ok());
            let tabs = leaf.map_or(0, |l| l.tabs.len());
            assert!(tabs > 1, "{unit:?} shares its leaf: {tabs}");
            device::set_pinned(&o.r.ctx, o.key, true);
            o.r.idle(12);
            assert!(o.floats(), "{unit:?} pinned floats");
            let what = format!("{unit:?} pinned at {pct}");
            let (outer, need) = (o.outer(), o.designed * k);
            // A few points to spare, as when it first opens; never one short.
            let spare = outer.size() - round - need;
            bad.hold(spare.min_elem() >= -1.0 && spare.max_elem() < 20.0, || {
                format!("{what}: {outer:?} has {spare:?} over a face of {need:?}")
            });
            bad.whole(&what, &o);
            if let (Some(a), Some(b)) = (board, o.board()) {
                bad.hold(b / a > k * 0.99, || {
                    format!("{what}: its board drawn at {} of the first", b / a)
                });
            }
            device::set_pinned(&o.r.ctx, o.key, false);
            o.r.idle(2);
        }
    }
    bad.end();
}

#[test]
fn docked_it_stays_docked_and_pinned_it_stays_pinned() {
    let mut bad = Bad::default();
    for unit in TABS {
        let mut o = open(unit, LARGE);
        let first = o.window().size();
        // Pinned, floating: it grows, still pinned.
        device::set_pinned(&o.r.ctx, o.key, true);
        o.r.idle(4);
        o.choose("125 %");
        let what = format!("{unit:?} pinned");
        bad.near(&what, o.window().size(), first * 1.25, 2.0);
        let still = device::is_pinned(&o.r.ctx, o.key) && o.floats();
        bad.hold(still, || format!("{what}: no longer"));
        o.choose("100 %");
        bad.near(&what, o.window().size(), first, 1.0);
        device::set_pinned(&o.r.ctx, o.key, false);
        // Docked: its leaf is its size.
        o.r.app.workspace.toggle_float(Pane::Device(o.key));
        o.r.idle(12);
        assert!(!o.floats(), "{unit:?} docked");
        let leaf = o.window();
        for pct in ["150 %", "100 %"] {
            o.choose(pct);
            let what = format!("{unit:?} docked at {pct}");
            bad.hold(!o.floats(), || format!("{what}: it floats"));
            bad.near(&what, o.window().size(), leaf.size(), 1.0);
            let moved = (o.window().min - leaf.min).length();
            bad.hold(moved < 1.0, || format!("{what}: moved {moved}"));
        }
    }
    bad.end();
}
