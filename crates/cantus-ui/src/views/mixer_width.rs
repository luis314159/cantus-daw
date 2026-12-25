//! r51:auto — how wide the strips are (ADR 0199). On its own the mixer keeps the three
//! widths of ADR 0024; **docked** under the arrangement it has six, two for each of the
//! three layouts, and until the user chooses one it takes the widest at which every strip
//! fits ([`pick`]).
//!
//! Fixed steps, never a continuous width: a song growing to 44 tracks moves its faders five
//! times, not forty. The rule keeps no history — the same song in the same room gives the
//! same desk, so an undo puts the strips back exactly where they were. Pure arithmetic, no
//! egui; when a change may be shown is [`Mover`]'s.

use super::layout::WidthMode;

/// An empty strip on a docked desk, whatever the others' width: its number and nothing else.
pub const PLACE: f32 = 32.0;
/// The docked desk's last column: «+N» over the add key.
pub const COLUMN: f32 = 40.0;
/// How long the strips take to their new width.
pub const MOVE: f64 = 0.160;
/// A width still changing this lately is an edge being dragged: the strips wait for it.
pub const QUIET: f64 = 0.150;

/// One of the widths a strip has.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Step {
    /// Compact, 32 pt: the name up the strip.
    #[default]
    Compact,
    /// Compact with room, 46 pt: the name across.
    CompactRoomy,
    /// Wide, 62 pt.
    Wide,
    /// Wide with room, 90 pt: the units by their names, a send with its value.
    WideRoomy,
    /// Large as the mixer on its own has it, 96 pt: every row stacked.
    Large,
    /// Large on a docked desk, 124 pt: the inserts, the EQ and the sends beside the fader.
    Beside,
    /// The same with room, 168 pt: each insert's kind too.
    BesideRoomy,
}

impl Step {
    /// The docked desk's six, the widest first.
    pub const DOCKED: [Step; 6] = [
        Step::BesideRoomy,
        Step::Beside,
        Step::WideRoomy,
        Step::Wide,
        Step::CompactRoomy,
        Step::Compact,
    ];

    /// The strip's pitch in points at 100 %.
    pub fn pitch(self) -> f32 {
        match self {
            Step::Compact => WidthMode::Compact.pitch(),
            Step::CompactRoomy => 46.0,
            Step::Wide => WidthMode::Wide.pitch(),
            Step::WideRoomy => 90.0,
            Step::Large => WidthMode::Xl.pitch(),
            Step::Beside => 124.0,
            Step::BesideRoomy => 168.0,
        }
    }

    /// The layout it belongs to: which of the three keys it is.
    pub fn layout(self) -> WidthMode {
        match self {
            Step::Compact | Step::CompactRoomy => WidthMode::Compact,
            Step::Wide | Step::WideRoomy => WidthMode::Wide,
            Step::Large | Step::Beside | Step::BesideRoomy => WidthMode::Xl,
        }
    }

    /// The parts a strip this wide is drawn with. Beside its fader a docked Large keeps the
    /// Wide strip's own controls, at their size.
    pub fn parts(self) -> WidthMode {
        match self {
            Step::Beside | Step::BesideRoomy => WidthMode::Wide,
            s => s.layout(),
        }
    }

    /// The layout's roomier width.
    pub fn roomy(self) -> bool {
        matches!(
            self,
            Step::CompactRoomy | Step::WideRoomy | Step::BesideRoomy
        )
    }

    /// The inserts, the EQ and the sends stand beside the fader.
    pub fn beside(self) -> bool {
        matches!(self, Step::Beside | Step::BesideRoomy)
    }

    /// Beside the fader: how wide the fader's own column is.
    pub fn core(self) -> f32 {
        if self.roomy() {
            66.0
        } else {
            58.0
        }
    }

    /// The master's width.
    pub fn master_w(self) -> f32 {
        super::look::master_w(self.layout())
    }

    /// The width the mixer on its own has in `mode`.
    pub fn alone(mode: WidthMode) -> Step {
        match mode {
            WidthMode::Compact => Step::Compact,
            WidthMode::Wide => Step::Wide,
            WidthMode::Xl => Step::Large,
        }
    }

    /// The width a docked desk has with `mode` chosen: 32, 62 or 124.
    pub fn chosen(mode: WidthMode) -> Step {
        match mode {
            WidthMode::Compact => Step::Compact,
            WidthMode::Wide => Step::Wide,
            WidthMode::Xl => Step::Beside,
        }
    }

    /// Ctrl+wheel on a docked desk: the next of the three chosen widths wider (`dir` > 0) or
    /// narrower than this one; none past the ends.
    pub fn stepped(self, dir: i32) -> Option<WidthMode> {
        let wide = |m: &WidthMode| Step::chosen(*m).pitch();
        if dir > 0 {
            WidthMode::ALL.into_iter().find(|m| wide(m) > self.pitch())
        } else {
            WidthMode::ALL
                .into_iter()
                .rev()
                .find(|m| wide(m) < self.pitch())
        }
    }
}

/// What a docked desk has to fit.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Load {
    /// The strips in use, in every dock: a folded group is one.
    pub strips: usize,
    /// The empty places that show ([`PLACE`] each).
    pub places: usize,
    /// The gaps round the groups' bands.
    pub gaps: usize,
}

/// The width the desk takes at `step`: the master and the gap after it, the strips, the
/// empty places, the groups' gaps and the last column.
pub fn needs(step: Step, load: Load) -> f32 {
    step.master_w()
        + super::size::MASTER_GAP
        + load.strips as f32 * step.pitch()
        + load.places as f32 * PLACE
        + load.gaps as f32 * super::desk::SEPARATOR
        + COLUMN
}

/// The room a docked desk has for [`needs`] in a panel `width` wide: less its margins.
pub fn room(width: f32) -> f32 {
    width - super::size::LEGEND - super::size::RIGHT
}

/// The widest step at which everything fits `room`; the narrowest, which scrolls, when
/// nothing does.
pub fn pick(room: f32, load: Load) -> Step {
    Step::DOCKED
        .into_iter()
        .find(|s| needs(*s, load) <= room)
        .unwrap_or(Step::Compact)
}

/// What the desk shows of the width on its way to a new one, and whether the panel's edge is
/// still moving.
#[derive(Copy, Clone, Debug, Default)]
pub struct Mover {
    /// The pitch and the master's width a change started from, and when.
    from: Option<(f32, f32, f64)>,
    /// The panel's width last seen, when it last changed, and whether it is being dragged.
    seen: Option<(f32, f64)>,
    dragged: bool,
}

impl Mover {
    /// The panel is `width` wide at `now`: true while its edge is being dragged (it changed
    /// twice within [`QUIET`]) — one change alone is a panel opening, and does not wait.
    pub fn edge_moving(&mut self, width: f32, now: f64) -> bool {
        match self.seen {
            Some((w, at)) if (w - width).abs() > 0.5 => {
                self.dragged = now - at < QUIET;
                self.seen = Some((width, now));
            }
            Some((_, at)) => self.dragged &= now - at < QUIET,
            // The first sight of it is long ago: the first change is no drag.
            None => self.seen = Some((width, f64::NEG_INFINITY)),
        }
        self.dragged
    }

    /// Start towards a new width from what shows now.
    pub fn start(&mut self, pitch: f32, master: f32, now: f64) {
        self.from = Some((pitch, master, now));
    }

    /// No move: what shows is the step's own width.
    pub fn stop(&mut self) {
        self.from = None;
    }

    pub fn moving(&self) -> bool {
        self.from.is_some()
    }

    /// The pitch and the master's width that show at `now` on the way to `to`: fast at first,
    /// settling at the end.
    pub fn at(&mut self, to: Step, now: f64) -> (f32, f32) {
        let end = (to.pitch(), to.master_w());
        let Some((pitch, master, t0)) = self.from else {
            return end;
        };
        let f = ((now - t0) / MOVE).clamp(0.0, 1.0) as f32;
        if f >= 1.0 {
            self.from = None;
            return end;
        }
        let e = 1.0 - (1.0 - f).powi(3);
        (pitch + (end.0 - pitch) * e, master + (end.1 - master) * e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The document's song: `n` tracks, two returns, one empty place in the right dock.
    fn song(n: usize) -> Load {
        Load {
            strips: n + 2,
            places: 1,
            gaps: 0,
        }
    }

    /// The document's three desks in a 1920 window, and how many tracks each step holds:
    /// one more track is one step narrower.
    #[test]
    fn each_boundary_is_the_documents_table() {
        for (desk, most) in [
            (1622.0, [6, 9, 14, 21, 30, 44]),
            (1906.0, [8, 11, 17, 25, 36, 53]),
            (1322.0, [4, 6, 10, 16, 23, 35]),
        ] {
            for (k, n) in most.into_iter().enumerate() {
                let step = Step::DOCKED[k];
                assert_eq!(pick(desk, song(n)), step, "{desk}: {n} tracks");
                let next = Step::DOCKED.get(k + 1).copied().unwrap_or(Step::Compact);
                assert_eq!(pick(desk, song(n + 1)), next, "{desk}: {} tracks", n + 1);
            }
        }
    }

    /// 1 to 200 tracks: a longer song is never wider, everything fits until the narrowest,
    /// the narrowest scrolls; and the blank the document promises.
    #[test]
    fn a_longer_song_is_never_wider_and_everything_fits_until_the_narrowest() {
        for room in [500.0f32, 900.0, 1322.0, 1622.0, 1906.0, 3400.0] {
            let mut last = f32::INFINITY;
            for n in 1..200 {
                let s = pick(room, song(n));
                assert!(s.pitch() <= last, "{room}: {n}");
                last = s.pitch();
                if s != Step::Compact {
                    assert!(needs(s, song(n)) <= room, "{room}: {n}");
                }
                assert_eq!(s, pick(room, song(n)), "no history");
            }
            assert_eq!(last, 32.0, "{room}: at last the narrowest, and it scrolls");
        }
        for n in 4..=44 {
            let blank = 1.0 - needs(pick(1622.0, song(n)), song(n)) / 1622.0;
            assert!((0.0..0.28).contains(&blank), "{n} tracks: {blank}");
        }
        assert!(needs(Step::Compact, song(60)) > 1622.0);
    }

    /// A folded group is one strip (its members come off the load), a band's gaps and the
    /// empty places count, and the inserts panel's width comes off the room.
    #[test]
    fn groups_places_and_the_inserts_panel_count() {
        assert_eq!(pick(1622.0, song(9)), Step::Beside);
        let grouped = Load { gaps: 4, ..song(9) };
        assert_eq!(
            pick(1622.0, grouped),
            Step::WideRoomy,
            "four gaps do not fit"
        );
        // Ten with four of them folded into one.
        assert_eq!(pick(1622.0, song(10)), Step::WideRoomy);
        assert_eq!(pick(1622.0, song(7)), Step::Beside);
        // *Show* for the empty strips: each takes its place, not a strip's width.
        let shown = Load {
            places: 5,
            ..song(9)
        };
        assert_eq!(pick(1622.0, shown), Step::WideRoomy);
        assert_eq!(
            needs(Step::Beside, shown) - needs(Step::Beside, song(9)),
            128.0
        );
        assert_eq!(pick(1622.0 - 300.0, song(9)), Step::WideRoomy);
    }

    #[test]
    fn ctrl_wheel_steps_to_the_next_chosen_width_and_stops_at_the_ends() {
        use WidthMode::*;
        for (s, up, down) in [
            (Step::Compact, Some(Wide), None),
            (Step::CompactRoomy, Some(Wide), Some(Compact)),
            (Step::Wide, Some(Xl), Some(Compact)),
            (Step::WideRoomy, Some(Xl), Some(Wide)),
            (Step::Beside, None, Some(Wide)),
            (Step::BesideRoomy, None, Some(Xl)),
        ] {
            assert_eq!(s.stepped(1), up, "{s:?}");
            assert_eq!(s.stepped(-1), down, "{s:?}");
        }
        for m in WidthMode::ALL {
            assert_eq!(Step::chosen(m).layout(), m);
            assert_eq!(Step::alone(m).layout(), m);
            assert_eq!(Step::alone(m).pitch(), m.pitch(), "on its own: as before");
        }
    }

    /// A panel that opens changes the width once: nothing waits. An edge dragged changes it
    /// frame after frame: the strips wait until it has been still for [`QUIET`].
    #[test]
    fn an_edge_being_dragged_is_told_from_a_panel_opening() {
        let mut m = Mover::default();
        assert!(!m.edge_moving(1600.0, 1.0));
        assert!(!m.edge_moving(1300.0, 2.0), "a panel opened");
        assert!(!m.edge_moving(1300.0, 2.05));
        assert!(!m.edge_moving(1290.0, 3.0), "a drag's first change");
        assert!(m.edge_moving(1280.0, 3.02));
        assert!(m.edge_moving(1270.0, 3.04));
        assert!(m.edge_moving(1270.0, 3.10), "held still a moment");
        assert!(!m.edge_moving(1270.0, 3.20), "released");
    }

    #[test]
    fn a_move_goes_from_what_shows_to_the_new_width_and_ends() {
        let mut m = Mover::default();
        assert_eq!(m.at(Step::Wide, 5.0), (62.0, 93.0));
        m.start(124.0, 144.0, 5.0);
        assert_eq!(m.at(Step::Wide, 5.0), (124.0, 144.0));
        let (a, _) = m.at(Step::Wide, 5.04);
        let (b, _) = m.at(Step::Wide, 5.10);
        assert!(124.0 > a && a > b && b > 62.0, "{a} {b}");
        assert_eq!(m.at(Step::Wide, 5.0 + MOVE), (62.0, 93.0));
        assert!(!m.moving());
    }
}
