//! What the desk shows, worked out once per project revision rather than once a frame:
//! the items of each dock in desk order, where each strip sits, what each strip is called
//! and coloured, the routes the cable band draws, each strip's chain in one line, and —
//! per selected strip — which strips it could send to without closing a loop.
//!
//! This is what makes the 64-strip desk cheap (ADR 0024 §13): the old desk walked the
//! routing graph for every strip every frame to build a menu nobody had open (O(N³),
//! 2.8 ms and 8,064 allocations at 64 strips). Here the graph is walked once when the
//! project or the selection changes, into buffers that keep their capacity; the cable
//! band reads `edges` and `place` and allocates nothing a frame (ADR 0041 §12).

use crate::app::CantusApp;
use cantus_core::routing::{self, Edge, EdgeKind};
use cantus_core::{Color, Dock, EffectSlot, GroupId, StripId};

/// What the desk draws, left to right, in one dock: strips and the separators of the
/// groups they sit in. A collapsed group is its separator alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    /// The gap before a user group's band, carrying the group (r40:tymp-ui: its band is
    /// the group's mark; this is the space before it).
    Separator(GroupId),
    /// The gap after a band, or before an instrument's family (r40:tymp-ui).
    Gap,
    /// A strip, and its index in the project's strips.
    Strip(StripId, usize),
    /// r48:desk — the unused strips at the desk's end, folded into one column: the first's
    /// project index and how many.
    Fold { first: usize, count: usize },
    /// r51:auto — docked, a strip nothing uses yet: its place, [`PLACE`] wide whatever the
    /// other strips' width.
    Place(StripId, usize),
}

impl Item {
    /// The strip it is, whole or an empty place, and its project index.
    pub fn strip(&self) -> Option<(StripId, usize)> {
        match *self {
            Item::Strip(id, i) | Item::Place(id, i) => Some((id, i)),
            Item::Separator(_) | Item::Gap | Item::Fold { .. } => None,
        }
    }
}

/// Where a strip's name comes from, so it is borrowed at paint time, never copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// The strip's own name.
    Own,
    /// The name of the track at this index (the first one feeding the strip).
    Track(usize),
    /// Nothing: the number says it all.
    None,
}

/// What a strip shows that is derived from the rest of the project.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub label: Label,
    /// Its own colour, else its first track's, else its group's.
    pub color: Option<Color>,
    /// It goes somewhere other than the master (an output to a strip, or a send): its
    /// port is filled.
    pub goes: bool,
    /// The icon of its first track that wears one (round 39, ADR 0113 §4): drawn on the
    /// strip's head in the track's colour.
    pub glyph: Option<crate::views::track_glyphs::TrackGlyph>,
    /// r45:looks — the icon of the first track playing into it (ADR 0177 §5): its chosen
    /// one, else its type's. Which of the two a head draws is the user's choice
    /// (Settings ▸ Appearance ▸ *Strip icons*), read where it is drawn.
    pub lead: Option<HeadIcon>,
}

/// r45:looks — the icon a strip's head shows (ADR 0177 §5).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum HeadIcon {
    /// An icon the user chose for the track.
    Glyph(crate::views::track_glyphs::TrackGlyph),
    /// The icon the track's instrument implies, as the arrangement draws it.
    Kind(cantus_core::TrackIcon),
}

impl Info {
    /// r45:looks — the icon the strip shows under the user's choice: the first routed
    /// track's own (its chosen icon, else its type's), or only a chosen icon (round 44).
    pub fn head_icon(&self) -> Option<HeadIcon> {
        use crate::views::owner_look_more::{strip_icons, StripIcons};
        match strip_icons() {
            StripIcons::Track => self.lead,
            StripIcons::Chosen => self.glyph.map(HeadIcon::Glyph),
        }
    }
}

/// One insert as a strip lists it: the kind's short name ("Comp"), the unit's
/// ("Comprimo"), whether it plays, and whether a sidechain keys it.
#[derive(Clone, Debug, PartialEq)]
pub struct Insert {
    pub kind: String,
    pub unit: String,
    pub on: bool,
    pub keyed: bool,
    /// r48:desk — the effect's family, whose colour its lamp wears (ADR 0184, board 3).
    pub family: crate::kit::Function,
    /// The strip its key listens to (a project index).
    pub key_src: Option<usize>,
}

fn inserts_of(p: &cantus_core::Project, effects: &[EffectSlot]) -> Vec<Insert> {
    effects
        .iter()
        .map(|e| Insert {
            kind: short_name(e),
            unit: crate::history_text::effect_name(e),
            on: !e.bypass,
            keyed: e.sidechain.is_some(),
            family: crate::views::fx::frame::hue_of(e.spec.kind), // r48:desk
            key_src: e.sidechain.and_then(|k| p.strip_index(k)),
        })
        .collect()
}

/// Points an EQ thumbnail is sampled at, 20 Hz … 20 kHz.
pub const EQ_PTS: usize = 64;

/// One strip's EQ thumbnail: its response in dB and what it was made from.
#[derive(Clone, Copy, Debug)]
pub struct EqThumb {
    key: u64,
    pub db: [f32; EQ_PTS],
    /// Anything shapes the sound (a flat EQ is one quiet line).
    pub shaped: bool,
    /// Where its bands are, as a share of the thumbnail's width (20 Hz … 20 kHz, by
    /// octaves): the strip's own three when they shape it, else the first EQ insert's first
    /// three playing bands (r39:lo-mixer — Large's band dots on the real bands).
    pub dots: [Option<f32>; 3],
}

impl Default for EqThumb {
    fn default() -> Self {
        EqThumb {
            key: u64::MAX,
            db: [0.0; EQ_PTS],
            shaped: false,
            dots: [None; 3],
        }
    }
}

/// What a thumbnail is made of, as a hash: the strip's bands and every EQ insert's switch
/// and parameters.
fn eq_key(eq: Option<&cantus_core::StripEq>, effects: &[EffectSlot]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let Some(eq) = eq {
        for b in &eq.bands {
            (b.freq_hz.to_bits(), b.gain_db.to_bits(), b.q.to_bits()).hash(&mut h);
        }
    }
    for e in effects
        .iter()
        .filter(|e| e.spec.kind == cantus_core::EffectKind::Eq)
    {
        e.bypass.hash(&mut h);
        for (k, v) in &e.spec.params {
            (k, v.to_bits()).hash(&mut h);
        }
    }
    h.finish()
}

impl EqThumb {
    /// Bring the thumbnail up to date with `eq` and `effects`; a hash when nothing moved.
    fn update(&mut self, eq: Option<&cantus_core::StripEq>, effects: &[EffectSlot]) {
        let key = eq_key(eq, effects);
        if key == self.key {
            return;
        }
        self.key = key;
        let sr = 48_000.0;
        let mut strip = cantus_dsp::ChannelEq::default();
        let own = eq.filter(|e| !e.is_flat());
        if let Some(e) = own {
            for (i, b) in e.bands.iter().enumerate() {
                strip.set_band(i, sr, b.freq_hz, b.gain_db, b.q);
            }
        }
        let inserts: Vec<_> = effects
            .iter()
            .filter(|e| e.spec.kind == cantus_core::EffectKind::Eq && !e.bypass)
            .map(|e| cantus_engine::eq_bands(&e.spec))
            .collect();
        let at = |hz: f32| ((hz.max(20.0) / 20.0).log10() / 3.0).clamp(0.0, 1.0);
        self.dots = [None; 3];
        match own {
            Some(e) => {
                for (d, b) in self.dots.iter_mut().zip(&e.bands) {
                    *d = Some(at(b.freq_hz));
                }
            }
            None => {
                if let Some(bands) = inserts.first() {
                    for (d, b) in self.dots.iter_mut().zip(bands.iter().filter(|b| b.active)) {
                        *d = Some(at(b.freq));
                    }
                }
            }
        }
        self.shaped = false;
        for (i, d) in self.db.iter_mut().enumerate() {
            let f = i as f32 / (EQ_PTS - 1) as f32;
            let hz = 20.0 * 1000f32.powf(f);
            let mut v = 0.0;
            if own.is_some() {
                v += strip.magnitude_db(sr, hz);
            }
            for bands in &inserts {
                v += cantus_dsp::Aequalis::response_db(bands, sr, hz);
            }
            *d = v;
            self.shaped |= v.abs() > 0.05;
        }
    }
}

/// Where a strip's port is, in any width mode: its dock, and how many strips and group
/// separators come before it there. A strip folded into a collapsed group sits at its
/// separator (`folded`), where its cables gather.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub dock: Dock,
    pub strips: u16,
    pub seps: u16,
    pub folded: bool,
    /// r51:auto — how many empty places ([`Item::Place`]) come before it, and whether it is
    /// one itself.
    pub places: u16,
    pub thin: bool,
}

impl Place {
    /// The port's x from the dock's first item, for a strip pitch of `pitch` points.
    pub fn x(self, pitch: f32) -> f32 {
        if self.folded {
            self.left(pitch) + SEPARATOR * 0.5
        } else {
            self.left(pitch) + (self.width(pitch) - 2.0) * 0.5
        }
    }

    /// Where its column starts.
    pub fn left(self, pitch: f32) -> f32 {
        f32::from(self.strips) * pitch
            + f32::from(self.places) * PLACE
            + f32::from(self.seps) * SEPARATOR
    }

    /// How wide its column is.
    pub fn width(self, pitch: f32) -> f32 {
        if self.thin {
            PLACE
        } else {
            pitch
        }
    }
}

/// An edge end that is the master, in [`Desk::ends`].
pub const MASTER_END: u32 = u32::MAX;

/// The width of a group separator, in points at 100 %.
pub const SEPARATOR: f32 = 12.0; // r40:tymp-ui — a band's gap (the groups sheets)
/// The `+` after the last strip of the middle.
pub const ADD: f32 = 24.0;
/// r51:desk — docked, the `+` is the board's 28-pt boxed key (board «Calma que se lee», 1b);
/// r51:auto — with the 6 pt after it, the 40 of `mixer_width::COLUMN`.
pub const ADD_DOCKED: f32 = super::width::COLUMN - 6.0;
/// r51:auto — an empty strip's place on a docked desk.
pub const PLACE: f32 = super::width::PLACE;
/// r51:desk — the boxed key's side.
pub const ADD_KEY: f32 = 28.0;

#[derive(Debug, Default)]
pub struct Desk {
    /// r51:desk — the desk shares the window with the arrangement drawn above it ([`docked`]),
    /// set by the view before each refresh.
    pub docked: bool,
    revision: Option<u64>,
    locale: Option<crate::i18n::Locale>,
    strips: usize,
    pub left: Vec<Item>,
    pub middle: Vec<Item>,
    pub right: Vec<Item>,
    /// Per project strip.
    pub info: Vec<Info>,
    /// Per project strip: where its port is.
    pub place: Vec<Place>,
    /// Every route once (`routing::edges`), in the project's order.
    pub edges: Vec<Edge>,
    /// Per edge: the project indices of its source and destination (`MASTER_END` for
    /// the master), so a frame never searches the strips.
    pub ends: Vec<(u32, u32)>,
    /// Per project strip: the index in `edges` of its output; its sends follow in order.
    pub first_edge: Vec<u32>,
    /// Per edge: a sounding send to where the output already reaches (answer 5).
    pub doubled: Vec<bool>,
    /// Per project strip, and the master's: the chain in one line ("EQ · Comp · +1"),
    /// empty without inserts.
    pub chain: Vec<String>,
    pub master_chain: String,
    /// Per project strip: the VCAs' marks (round 36, ADR 0093).
    pub vca_marks: Vec<super::vca_ui::VcaMark>, // r36:mix
    /// The most sends any strip has: the Extra large send list's rows follow it.
    pub most_sends: usize,
    pub any_solo: bool,
    pub any_muted: bool,
    /// Per project strip, and the master's: its inserts as the strip lists them (round 39,
    /// des-mixer: the insert rows in the strip).
    pub inserts: Vec<Vec<Insert>>,
    pub master_inserts: Vec<Insert>,
    /// Per project strip: how many routes leave it (option C's "3 routes").
    pub routes_out: Vec<u16>,
    /// Per project strip: how many strips send into it, and how many output into it.
    pub sends_in: Vec<u16>,
    pub outputs_in: Vec<u16>,
    /// Per project strip: silent because another strip is soloed (not its own mute).
    pub silenced: Vec<bool>,
    /// r51:auto — per project strip: every track that plays into it is muted in the
    /// arrangement. That mute is the track's, not the strip's; its M says so all the same.
    pub track_muted: Vec<bool>,
    /// Per project strip: its tracks have an input (its arm key shows).
    pub armable: Vec<bool>,
    /// r50:desk — per project strip: how its tracks with an input are heard; none, no key.
    pub heard: Vec<Option<super::monitor::Heard>>,
    /// Per project strip a VCA reaches: what the VCAs add to its fader, in dB (the tick
    /// across its groove).
    pub vca_offset: Vec<Option<f32>>,
    /// Per project strip, and the master's: the EQ the strip's thumbnail draws — its own
    /// three bands and its playing Aequalis inserts — sampled at [`EQ_PTS`] points, worked
    /// out again only when what it is made of changes (round 39, des-mixer's EQ row).
    pub eq: Vec<EqThumb>,
    pub master_eq: EqThumb,
    /// Per project strip: anything feeds it (`routing::is_fed`) — no Route here plate.
    pub fed: Vec<bool>,
    /// Where the send arrows were worked out for: (revision, selected strip).
    routes_for: Option<(u64, Option<StripId>)>,
    /// Per project strip: routing the selected strip into it would close a loop.
    pub would_cycle: Vec<bool>,
    stack: Vec<usize>,
    /// The right dock's strips and separators as docked (whether pinned or not).
    right_docked: (u16, u16, u16),
    /// The right dock scrolls with the middle (the desk too narrow for it beside the
    /// master and the left dock: final review), and what the lists were built for.
    unpin_right: bool,
    built_unpinned: Option<bool>,
    /// r48:desk — the user unfolded the empty strips (until the setting changes), and what
    /// the lists were folded for.
    pub unfolded: bool,
    built_fold: Option<(bool, Option<StripId>)>,
    /// r51:auto — docked: the empty strips folded out of sight at the middle's end (the
    /// first's project index and how many): «+N» over the add key.
    pub tucked: Option<(usize, usize)>,
    /// r51:auto — the hand is on the desk ([`super::width`]): which strips are empty places
    /// stays as it was, so none widens or narrows under it. Set by the view before each
    /// refresh.
    pub held: bool,
    /// Which strips were empty places when the lists were last built, for which dock, and
    /// whether a held hand kept one from changing.
    known: Vec<(StripId, bool)>,
    built_docked: bool,
    stale: bool,
    /// An empty place that shows only because it is the chosen strip: choosing a strip never
    /// changes the width, so the rule does not count it.
    uncounted: usize,
    /// r51:auto — per project strip: what plays into it, for a docked Large's head (the
    /// instrument's name, or the input of a track that records).
    pub player: Vec<String>,
    /// r40:tymp-ui — the instruments' families (their strips grouped under a band).
    pub fam: super::group::Families,
}

impl Desk {
    /// r51:desk — the `+` column's width: wider docked, where it holds the boxed key.
    pub fn add_w(&self) -> f32 {
        if self.docked {
            ADD_DOCKED
        } else {
            ADD
        }
    }

    /// Bring the cache up to date with the project; a no-op while nothing changed.
    pub fn refresh(&mut self, app: &CantusApp) {
        let rev = app.bus.revision();
        let p = app.project();
        let locale = crate::i18n::locale();
        // r48:desk — *Empty strips: fold*.
        // r51:desk — docked under the arrangement, folded until the user chooses.
        let wants = app.settings.look.desk.empties(self.docked)
            == crate::views::owner_look_desk::EmptyStrips::Fold;
        self.unfolded &= wants;
        let fold = (wants && !self.unfolded, app.selected_strip);
        let refold = match self.built_fold {
            Some(was) => was.0 != fold.0 || (fold.0 && was.1 != fold.1),
            None => fold.0,
        };
        if self.revision != Some(rev)
            || self.strips != p.strips.len()
            || self.locale != Some(locale)
            || self.built_unpinned != Some(self.unpin_right)
            || self.built_docked != self.docked
            || (self.stale && !self.held)
            || refold
        {
            self.rebuild(app);
            if self.docked {
                self.places(app, fold.0.then_some(fold.1));
            } else {
                self.known.clear();
                self.stale = false;
                self.tucked = None;
                if fold.0 {
                    self.fold_unused(fold.1);
                }
            }
            self.built_docked = self.docked;
            self.built_fold = Some(fold);
            self.revision = Some(rev);
            self.strips = p.strips.len();
            self.locale = Some(locale);
        }
        let key = (rev, app.selected_strip);
        if self.routes_for != Some(key) {
            self.routes(app);
            self.routes_for = Some(key);
        }
    }

    /// The width the right dock takes pinned, at `pitch`.
    pub fn right_docked_width(&self, pitch: f32) -> f32 {
        f32::from(self.right_docked.0) * pitch
            + f32::from(self.right_docked.1) * SEPARATOR
            + f32::from(self.right_docked.2) * PLACE
    }

    /// r51:auto — what a docked desk has to fit, in every dock: the strips in use (a folded
    /// group is one), the empty places that show, the gaps round the bands. The chosen strip
    /// counts as it would unchosen.
    pub fn load(&self) -> super::width::Load {
        let mut load = super::width::Load::default();
        for item in self.left.iter().chain(&self.middle).chain(&self.right) {
            match item {
                Item::Strip(..) | Item::Fold { .. } => load.strips += 1,
                Item::Place(..) => load.places += 1,
                Item::Separator(_) | Item::Gap => load.gaps += 1,
            }
        }
        load.places -= self.uncounted.min(load.places);
        load
    }

    /// The desk worked out again from nothing, what the view and the user set of it kept.
    pub fn forget(&mut self) {
        let folds = std::mem::take(&mut self.fam.folds);
        *self = Desk {
            docked: self.docked,
            held: self.held,
            known: std::mem::take(&mut self.known),
            built_docked: self.built_docked,
            unfolded: self.docked && self.unfolded,
            ..Desk::default()
        };
        self.fam.folds = folds;
    }

    /// r51:auto — docked, the strips nothing uses become empty places, and with `fold` those
    /// after the middle's last used strip fold into «+N» (the chosen one, if it is among
    /// them, keeps its place in sight).
    fn places(&mut self, app: &CantusApp, fold: Option<Option<StripId>>) {
        let mut thin = std::mem::take(&mut self.known);
        // While the hand is on the desk a strip keeps what it was.
        let keep = self.held && self.built_docked;
        self.stale = false;
        let was =
            |thin: &[(StripId, bool)], id: StripId| thin.iter().find(|k| k.0 == id).map(|k| k.1);
        let mut known = Vec::with_capacity(self.info.len());
        for (i, s) in app.project().strips.iter().enumerate() {
            let now = self.unused(i) && self.fam.folded_at(i).is_none();
            let shown = match was(&thin, s.id).filter(|_| keep) {
                Some(before) => {
                    self.stale |= before != now;
                    before
                }
                None => now,
            };
            known.push((s.id, shown));
        }
        thin.clear();
        self.known = known;
        let mut right = (0u16, 0u16, 0u16);
        for (dock, items) in [
            (Dock::Left, &mut self.left),
            (Dock::Middle, &mut self.middle),
            (Dock::Right, &mut self.right),
        ] {
            for item in items.iter_mut() {
                if let Item::Strip(id, i) = *item {
                    if self.known.get(i).is_some_and(|k| k.1) {
                        *item = Item::Place(id, i);
                    }
                }
                let docked_right = dock == Dock::Right
                    || item.strip().is_some_and(|(_, i)| {
                        app.project()
                            .strips
                            .get(i)
                            .is_some_and(|s| s.dock == Dock::Right)
                    });
                if docked_right {
                    match item {
                        Item::Strip(..) | Item::Fold { .. } => right.0 += 1,
                        Item::Separator(_) | Item::Gap => right.1 += 1,
                        Item::Place(..) => right.2 += 1,
                    }
                }
            }
        }
        // (The gaps of a right dock that scrolls with the middle: as counted while pinned.)
        right.1 = right.1.max(self.right_docked.1);
        self.right_docked = right;
        self.uncounted = 0;
        self.tucked = None;
        let gone = match fold {
            Some(chosen) => self.tuck(app.project(), chosen),
            None => Vec::new(),
        };
        self.settle_places(&gone);
    }

    /// Fold the empty places at the end of the middle's own strips out of sight; their
    /// project indices.
    fn tuck(&mut self, p: &cantus_core::Project, chosen: Option<StripId>) -> Vec<usize> {
        // A right dock that scrolls with the middle stands after them: they are before it.
        let right = |item: &Item| {
            item.strip()
                .and_then(|(_, i)| p.strips.get(i))
                .is_some_and(|s| s.dock == Dock::Right)
        };
        let end = self
            .middle
            .iter()
            .position(right)
            .map_or(self.middle.len(), |at| {
                // (And the gap before that dock's first band.)
                let gap = at > 0 && matches!(self.middle[at - 1], Item::Gap | Item::Separator(_));
                at - usize::from(gap)
            });
        let start = self.middle[..end]
            .iter()
            .rposition(|it| !matches!(it, Item::Place(..)))
            .map_or(0, |k| k + 1);
        let mut kept = None;
        let mut gone = Vec::new();
        for item in self.middle.drain(start..end) {
            match item.strip() {
                Some((id, _)) if chosen == Some(id) => kept = Some(item),
                Some((_, i)) => gone.push(i),
                None => {}
            }
        }
        if let Some(item) = kept {
            self.middle.insert(start, item);
            self.uncounted = 1;
        }
        self.tucked = gone.first().map(|f| (*f, gone.len()));
        gone
    }

    /// Every strip's place again from the items as they stand (the empty ones narrow, the
    /// folded ones, `gone`, at the middle's end): what the cables and the bands hang from.
    fn settle_places(&mut self, gone: &[usize]) {
        for (dock, items) in [
            (Dock::Left, &self.left),
            (Dock::Middle, &self.middle),
            (Dock::Right, &self.right),
        ] {
            let mut at = Place {
                dock,
                strips: 0,
                seps: 0,
                folded: false,
                places: 0,
                thin: false,
            };
            for item in items {
                match *item {
                    Item::Strip(_, i) => {
                        self.place[i] = at;
                        at.strips += 1;
                    }
                    Item::Place(_, i) => {
                        self.place[i] = Place { thin: true, ..at };
                        at.places += 1;
                    }
                    Item::Separator(_) | Item::Gap => at.seps += 1,
                    Item::Fold { .. } => at.strips += 1,
                }
            }
            if dock == Dock::Middle {
                for i in gone {
                    self.place[*i] = Place { thin: true, ..at };
                }
            }
        }
        for i in 0..self.place.len() {
            if let Some(rep) = self.fam.hidden_by(i) {
                self.place[i] = Place {
                    folded: true,
                    ..self.place[rep]
                };
            }
        }
    }

    /// Let the right dock scroll with the middle (or pin it again); returns whether that
    /// changed — the lists are rebuilt on the next [`Self::refresh`].
    pub fn set_unpinned(&mut self, unpin: bool) -> bool {
        std::mem::replace(&mut self.unpin_right, unpin) != unpin
    }

    /// r48:desk — fold the unused strips after the middle's last used one (the chosen one
    /// counts as used) into one column, where there are two or more.
    fn fold_unused(&mut self, selected: Option<StripId>) {
        let mut first = None;
        let mut count = 0;
        for item in self.middle.iter().rev() {
            match *item {
                Item::Strip(id, i) if self.unused(i) && selected != Some(id) => {
                    first = Some(i);
                    count += 1;
                }
                _ => break,
            }
        }
        if let Some(first) = first.filter(|_| count >= 2) {
            let keep = self.middle.len() - count;
            self.middle.truncate(keep);
            self.middle.push(Item::Fold { first, count });
        }
    }

    fn rebuild(&mut self, app: &CantusApp) {
        let p = app.project();
        self.fam.build(p); // r40:tymp-ui
        self.place.clear();
        self.place.resize(
            p.strips.len(),
            Place {
                dock: Dock::Middle,
                strips: 0,
                seps: 0,
                folded: false,
                places: 0,
                thin: false,
            },
        );
        for (dock, items) in [
            (Dock::Left, &mut self.left),
            (Dock::Middle, &mut self.middle),
            (Dock::Right, &mut self.right),
        ] {
            items.clear();
            // r40:tymp-ui — bands: gaps round each top-level band, a folded band as its one
            // strip, what it folds placed at it (`mixer_group::lay`).
            super::group::lay(&self.fam, p, dock, items, &mut self.place);
        }
        // The right dock as docked; where the desk has no room for it pinned, after the
        // middle's last item, scrolling with it.
        let count = |items: &[Item]| {
            items.iter().fold((0u16, 0u16), |(st, se), i| match i {
                Item::Strip(..) | Item::Fold { .. } | Item::Place(..) => (st + 1, se),
                Item::Separator(_) | Item::Gap => (st, se + 1),
            })
        };
        let docked = count(&self.right);
        self.right_docked = (docked.0, docked.1, 0);
        self.built_unpinned = Some(self.unpin_right);
        if self.unpin_right && !self.right.is_empty() {
            let (strips, seps) = count(&self.middle);
            for place in self.place.iter_mut().filter(|p| p.dock == Dock::Right) {
                place.dock = Dock::Middle;
                place.strips += strips;
                place.seps += seps;
            }
            let right = std::mem::take(&mut self.right);
            self.middle.extend(right);
        }
        self.info.clear();
        super::vca_ui::marks(p, &mut self.vca_marks); // r36:mix
        self.fed.clear();
        self.fed
            .extend(p.strips.iter().map(|s| routing::is_fed(p, s.id)));
        routing::edges_into(p, &mut self.edges);
        let index = |id: StripId| p.strip_index(id).map_or(MASTER_END, |i| i as u32);
        self.ends.clear();
        self.ends
            .extend(self.edges.iter().map(|e| (index(e.from), index(e.to))));
        self.first_edge.clear();
        self.first_edge.extend(
            self.edges
                .iter()
                .enumerate()
                .filter(|(_, e)| e.kind == EdgeKind::Output)
                .map(|(i, _)| i as u32),
        );
        self.doubled.clear();
        self.doubled.extend(
            self.edges.iter().map(|e| {
                matches!(e.kind, EdgeKind::Send { .. }) && routing::doubled(p, e.from, e.to)
            }),
        );
        self.chain.clear();
        self.chain
            .extend(p.strips.iter().map(|s| chain_text(&s.effects)));
        self.master_chain = chain_text(&p.master.effects);
        self.inserts.clear();
        self.inserts
            .extend(p.strips.iter().map(|s| inserts_of(p, &s.effects)));
        self.master_inserts = inserts_of(p, &p.master.effects);
        // How many routes leave each strip: its output to a strip, its sends, its keys.
        self.routes_out.clear();
        self.routes_out.extend(p.strips.iter().map(|s| {
            let keys = p
                .strips
                .iter()
                .filter(|o| o.effects.iter().any(|e| e.sidechain == Some(s.id)))
                .count()
                // r41:key-wiring — and the instruments it keys (ADR 0154).
                + p.tracks.iter().filter(|t| t.key() == Some(s.id)).count();
            (usize::from(s.output.is_some()) + s.sends.len() + keys) as u16
        }));
        self.sends_in.clear();
        self.sends_in.resize(p.strips.len(), 0);
        self.outputs_in.clear();
        self.outputs_in.resize(p.strips.len(), 0);
        for s in &p.strips {
            if let Some(i) = s.output.and_then(|o| p.strip_index(o)) {
                self.outputs_in[i] += 1;
            }
            for send in &s.sends {
                if let Some(i) = p.strip_index(send.to) {
                    self.sends_in[i] += 1;
                }
            }
        }
        let soloed: Vec<StripId> = p.strips.iter().filter(|s| s.soloed).map(|s| s.id).collect();
        self.silenced.clear();
        self.silenced.extend(p.strips.iter().map(|s| {
            !soloed.is_empty()
                && !s.soloed
                && !s.muted
                && !s.feeds().any(|t| soloed.contains(&t))
                && !p
                    .strips
                    .iter()
                    .any(|o| o.soloed && o.feeds().any(|t| t == s.id))
        }));
        self.eq.resize(p.strips.len(), EqThumb::default());
        for (t, s) in self.eq.iter_mut().zip(&p.strips) {
            t.update(Some(&s.eq), &s.effects);
        }
        self.master_eq.update(None, &p.master.effects);
        self.vca_offset.clear();
        self.vca_offset
            .extend(p.strips.iter().enumerate().map(|(i, s)| {
                let governed = self.vca_marks.get(i).is_some_and(|m| m.governed > 0);
                governed.then(|| {
                    p.vca_governing(s.id)
                        .iter()
                        .filter_map(|v| p.strip(*v))
                        .map(|v| v.gain_db)
                        .sum()
                })
            }));
        self.armable.clear();
        self.armable.extend(
            p.strips
                .iter()
                .map(|s| p.tracks_on_strip(s.id).next().is_some()),
        );
        self.track_muted.clear(); // r51:auto
        self.track_muted.extend(p.strips.iter().map(|s| {
            let mut on_it = p.tracks_on_strip(s.id).peekable();
            on_it.peek().is_some() && on_it.all(|t| t.muted)
        }));
        self.heard.clear(); // r50:desk
        self.heard
            .extend(p.strips.iter().map(|s| super::monitor::of(p, s.id)));
        self.player.clear(); // r51:auto
        self.player
            .extend(p.strips.iter().map(|s| player_of(p, s.id)));
        self.most_sends = 0;
        self.any_solo = false;
        self.any_muted = false;
        for s in &p.strips {
            let first = p.tracks.iter().position(|t| t.strip == Some(s.id));
            let label = if !s.name.is_empty() {
                Label::Own
            } else if let Some(i) = first {
                Label::Track(i)
            } else {
                Label::None
            };
            let color = s
                .color
                .or_else(|| first.map(|i| p.tracks[i].color))
                .or_else(|| s.group.and_then(|g| p.strip_group(g)).map(|g| g.color));
            let glyph = p
                .tracks
                .iter()
                .filter(|t| t.strip == Some(s.id))
                .find_map(|t| t.glyph.as_deref())
                .and_then(crate::views::track_glyphs::by_id);
            // r45:looks — ADR 0177 §5: the first track playing into the strip (directly or
            // through its instrument's own outputs, a kit's pads), in the arrangement's
            // order, gives its icon: the one the user chose, else its type's.
            let lead = p.tracks_on_strip(s.id).next().map(|t| {
                t.glyph
                    .as_deref()
                    .and_then(crate::views::track_glyphs::by_id)
                    .map_or(HeadIcon::Kind(t.icon()), HeadIcon::Glyph)
            });
            self.info.push(Info {
                label,
                color,
                goes: s.output.is_some() || !s.sends.is_empty(),
                glyph,
                lead, // r45:looks
            });
            self.most_sends = self.most_sends.max(s.sends.len());
            self.any_solo |= s.soloed;
            self.any_muted |= s.muted;
        }
    }

    /// Which strips the selected strip could not route into without a loop: every strip
    /// that reaches it (through outputs, sends and sidechain keys), and itself. One walk
    /// upstream from the selection, instead of one walk per strip per frame.
    fn routes(&mut self, app: &CantusApp) {
        let p = app.project();
        let n = p.strips.len();
        self.would_cycle.clear();
        self.would_cycle.resize(n, false);
        let Some(sel) = app.selected_strip.and_then(|s| p.strip_index(s)) else {
            return;
        };
        // An edge a → b means "a must be processed before b" (a feeds b, or b's
        // effects are keyed from a). Routing sel → x closes a loop iff x reaches sel.
        self.would_cycle[sel] = true;
        self.stack.clear();
        self.stack.push(sel);
        while let Some(to) = self.stack.pop() {
            let to_id = p.strips[to].id;
            for (from, s) in p.strips.iter().enumerate() {
                if self.would_cycle[from] {
                    continue;
                }
                let feeds = s.feeds().any(|t| t == to_id);
                let keys = p.strips[to].keys().any(|k| k == s.id);
                if feeds || keys {
                    self.would_cycle[from] = true;
                    self.stack.push(from);
                }
            }
        }
    }

    /// A strip's name as the desk shows it, borrowed from the project.
    pub fn name<'a>(&self, app: &'a CantusApp, index: usize) -> &'a str {
        let p = app.project();
        match self.info.get(index).map(|i| i.label) {
            Some(Label::Own) => p.strips.get(index).map_or("", |s| s.name.as_str()),
            Some(Label::Track(t)) => p.tracks.get(t).map_or("", |t| t.name.as_str()),
            _ => "",
        }
    }

    pub fn info(&self, index: usize) -> Option<&Info> {
        self.info.get(index)
    }

    /// Whether anything feeds the strip at `index` (fed when unknown: no plate).
    pub fn fed(&self, index: usize) -> bool {
        self.fed.get(index).copied().unwrap_or(true)
    }

    /// r48:desk — whether nothing uses the strip at `index` yet: nothing plays into it, it
    /// goes nowhere but the master, it has no insert and no name.
    pub fn unused(&self, index: usize) -> bool {
        !self.fed(index)
            && self.inserts.get(index).is_none_or(Vec::is_empty)
            && self
                .info
                .get(index)
                .is_some_and(|i| !i.goes && i.label == Label::None)
    }

    /// The chain line of a strip (`None`: the master's).
    pub fn chain(&self, index: Option<usize>) -> &str {
        match index {
            Some(i) => self.chain.get(i).map_or("", String::as_str),
            None => &self.master_chain,
        }
    }
}

/// r51:auto — what plays into a strip, in a word or two: the first track's instrument, or the
/// input it records from; nothing where the track says no more than its name.
fn player_of(p: &cantus_core::Project, id: StripId) -> String {
    let Some(t) = p.tracks.iter().find(|t| t.strip == Some(id)) else {
        return String::new();
    };
    if crate::record_session::is_audio_track(t) {
        let mut s = String::new();
        if let Some(i) = &t.input {
            crate::record_session::input_label(i, &mut s);
        }
        return s;
    }
    match &t.instrument {
        cantus_core::InstrumentSpec::External(x) => x.name.clone(),
        spec => crate::swap::instrument_name(spec),
    }
}

/// The short name an insert goes by in a chain line: "EQ", "Comp", a plug-in's own name.
pub fn short_name(e: &EffectSlot) -> String {
    use cantus_core::EffectKind as K;
    let key = match e.spec.kind {
        K::External => {
            return e
                .spec
                .external
                .as_ref()
                .map(|x| x.name.clone())
                .unwrap_or_default()
        }
        K::Eq => "mixer.chain.eq",
        K::Compressor => "mixer.chain.compressor",
        K::Limiter => "mixer.chain.limiter",
        K::Space => "mixer.chain.space",
        K::Multiband => "mixer.chain.multiband",
        K::DeEsser => "mixer.chain.deesser",
        K::Gate => "mixer.chain.gate",
        K::Saturator => "mixer.chain.saturator",
        K::Stereo => "mixer.chain.stereo",
        K::Maximizer => "mixer.chain.maximizer",
        K::Delay => "mixer.chain.delay",
        K::Reverb => "mixer.chain.reverb",
        K::Chorus => "mixer.chain.concentus",
        K::Flanger => "mixer.chain.flexus",
        K::Phaser => "mixer.chain.phasis",
        K::Tremolo => "mixer.chain.tremor",
        K::Vibrato => "mixer.chain.vibrans",
        K::RingMod => "mixer.chain.anulus",
        K::FreqShift => "mixer.chain.translatio",
        K::VolumeShaper => "mixer.chain.fluctus",
        K::Clipper => "mixer.chain.tonsor",
        K::Transient => "mixer.chain.impetus",
        K::TransientSplit => "mixer.chain.discrimen",
        K::Analyzer => "mixer.chain.speculum",
        K::AutoTune => "mixer.chain.tonus",
        K::Aula => "mixer.chain.aula",                 // r39:conv
        K::AutoFilter => "mixer.chain.cribrum",        // fx:contract
        K::Pedal => "mixer.chain.fragor",              // fx:contract
        K::TimeShaper => "mixer.chain.lapsus",         // fx:contract
        K::LoFi => "mixer.chain.vetus",                // fx:contract
        K::Utility => "mixer.chain.libra",             // fx:contract
        K::Board => "mixer.chain.tabula",              // fx3:contract
        K::PitchShift => "mixer.chain.saltus",         // fx3:contract
        K::Rotary => "mixer.chain.rota",               // fx3:contract
        K::Amp => "mixer.chain.arca",                  // fx3:contract
        K::Vocoder => "mixer.chain.loquax",            // fxa:contract
        K::Glitch => "mixer.chain.fractus",            // fxa:contract
        K::Shimmer => "mixer.chain.caelum",            // fxa:contract
        K::BusCompressor => "mixer.chain.vinculum",    // fxb:contract
        K::ResonanceSuppressor => "mixer.chain.lenis", // fxb:contract
        K::Ducker => "mixer.chain.cedo",               // fxb:contract
        K::Repair => "mixer.chain.purus",              // fxc:contract
        K::Reference => "mixer.chain.comparatio",      // fxc:contract
        K::Enhancer => "mixer.chain.nitor",            // r41:contract
        K::FragorOverdrive => "mixer.chain.fragor_od", // r41:contract
        K::FragorOpAmp => "mixer.chain.fragor_op",     // r41:contract
        K::FragorSilicon => "mixer.chain.fragor_si",   // r41:contract
        K::FragorFuzz => "mixer.chain.fragor_ge",      // r41:contract
        K::FragorMuff => "mixer.chain.fragor_mf",      // r41:contract
        K::Recorder => "mixer.chain.recorder",         // r47:recorder
    };
    crate::i18n::t(key)
}

/// What separates the names in a chain line: a middle dot between thin spaces, so
/// "EQ · Comp · +1" fits a 76-pt strip.
pub const CHAIN_SEP: &str = "\u{2009}\u{b7}\u{2009}";

/// A chain in one line (the owner's answer 7): the first two inserts by their short
/// names, then how many more — "EQ · Comp · +1"; empty without inserts.
pub fn chain_text(effects: &[EffectSlot]) -> String {
    let mut out = String::new();
    for e in effects.iter().take(2) {
        if !out.is_empty() {
            out.push_str(CHAIN_SEP);
        }
        out.push_str(&short_name(e));
    }
    if effects.len() > 2 {
        out.push_str(CHAIN_SEP);
        out.push_str(&format!("+{}", effects.len() - 2));
    }
    out
}

/// r51:desk — the desk shares the window with the arrangement: the arrangement was drawn
/// this pass or the last (`now`), and the desk is on the main surface, not floating.
pub fn docked(app: &CantusApp, now: u64) -> bool {
    use crate::views::workspace::Pane;
    app.session_view
        .arrangement_pass
        .is_some_and(|p| p + 1 >= now)
        // On the main surface: not floating in a window of its own. (Asked of the main
        // surface alone: `Workspace::is_floating` walks every surface through a list it
        // makes, two allocations a frame — found by backtrace in round 51's pass 4.)
        && app
            .workspace
            .dock
            .find_main_surface_tab(&Pane::Mixer)
            .is_some()
}

/// The width of an item at a strip pitch of `pitch` points.
pub fn item_width(item: &Item, pitch: f32) -> f32 {
    match item {
        Item::Separator(_) | Item::Gap => SEPARATOR,
        Item::Strip(..) | Item::Fold { .. } => pitch,
        Item::Place(..) => PLACE,
    }
}

/// The width a run of items takes.
pub fn items_width(items: &[Item], pitch: f32) -> f32 {
    items.iter().map(|i| item_width(i, pitch)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::{Command, EffectKind, Send};
    use cantus_engine::EngineHandle;

    #[test]
    fn loops_are_found_by_one_walk_upstream() {
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let ids: Vec<StripId> = a.project().strips.iter().map(|s| s.id).collect();
        // 1 → 2 (output), 2 sends to 3; select 3: routing 3 into 1, 2 or itself loops.
        a.exec(Command::SetStripOutput {
            id: ids[0],
            output: Some(ids[1]),
        });
        a.set_strip_send(ids[1], Send::new(ids[2]));
        a.end_gesture();
        a.selected_strip = Some(ids[2]);
        let mut d = Desk::default();
        d.refresh(&a);
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(
                d.would_cycle[i],
                a.project().routing_would_cycle(ids[2], Some(*id)) || i == 2,
                "strip {}",
                i + 1
            );
        }
        assert!(d.would_cycle[0] && d.would_cycle[1] && d.would_cycle[2]);
        assert!(!d.would_cycle[3]);
    }

    #[test]
    fn the_desk_is_rebuilt_only_when_the_project_changes() {
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let mut d = Desk::default();
        d.refresh(&a);
        let n = d.middle.len() + d.left.len() + d.right.len();
        assert_eq!(n, a.project().strips.len());
        let rev = d.revision;
        d.refresh(&a);
        assert_eq!(d.revision, rev);
        a.add_strip();
        d.refresh(&a);
        assert_eq!(
            d.middle.len() + d.left.len() + d.right.len(),
            a.project().strips.len()
        );
    }

    /// The band's inputs, per revision: every route once with the doubled flag, each
    /// strip's place in its dock (a folded member at its separator), the port fill, the
    /// chain line and the send list's depth.
    #[test]
    fn edges_places_and_chains_follow_the_project() {
        crate::i18n::default_thread_locale(crate::i18n::Locale::En);
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let ids: Vec<StripId> = a.project().strips.iter().map(|s| s.id).collect();
        // 1 → 2 by its output, and a send 1 → 3 (2 does not reach 3: not doubled);
        // 2 sends to 3 and 1's output reaches 3 through 2... only once 2 sends there:
        // then 1's send to 3 is doubled.
        a.exec(Command::SetStripOutput {
            id: ids[0],
            output: Some(ids[1]),
        });
        a.set_strip_send(ids[0], Send::new(ids[2]));
        a.end_gesture();
        let mut d = Desk::default();
        d.refresh(&a);
        assert_eq!(d.edges, routing::edges(a.project()));
        let send = d
            .edges
            .iter()
            .position(|e| e.from == ids[0] && e.to == ids[2])
            .unwrap();
        assert!(!d.doubled[send]);
        a.set_strip_send(ids[1], Send::new(ids[2]));
        a.end_gesture();
        d.refresh(&a);
        let send = d
            .edges
            .iter()
            .position(|e| e.from == ids[0] && e.to == ids[2])
            .unwrap();
        assert!(d.doubled[send], "the return hears strip 1 twice");
        assert!(d.info[0].goes && d.info[1].goes && !d.info[3].goes);
        assert_eq!(d.most_sends, 1);
        // Places: strip 4 has three strips before it in the middle.
        let p4 = d.place[3];
        assert_eq!(
            (p4.dock, p4.strips, p4.seps, p4.folded),
            (Dock::Middle, 3, 0, false)
        );
        assert_eq!(p4.x(32.0), 3.0 * 32.0 + 15.0);
        // A chain line.
        a.add_effect(ids[0], EffectKind::Eq);
        a.add_effect(ids[0], EffectKind::Compressor);
        a.add_effect(ids[0], EffectKind::Limiter);
        d.refresh(&a);
        assert_eq!(
            d.chain(Some(0)),
            format!("EQ{CHAIN_SEP}Comp{CHAIN_SEP}+1"),
            "the owner's example"
        );
        assert_eq!(d.chain(Some(1)), "");
    }

    /// r39:lo-mixer — Large's band dots sit on the strip's real bands: a strip whose EQ is
    /// not flat puts its three dots at its bands' frequencies (by octaves over 20 Hz …
    /// 20 kHz), moved when a band moves; a flat strip has none; an EQ insert's playing
    /// bands take their place when the strip's own EQ is flat.
    #[test]
    fn the_band_dots_follow_the_strips_real_bands() {
        use cantus_core::EqField;
        let mut a = CantusApp::from_parts(None, EngineHandle::dummy(), false);
        let id = a.project().strips[0].id;
        let mut d = Desk::default();
        d.refresh(&a);
        assert!(!d.eq[0].shaped, "flat at first");
        assert_eq!(d.eq[0].dots, [None; 3], "a flat strip has no dots");
        for (band, gain) in [(0u8, 2.0f32), (1, -2.5), (2, 1.6)] {
            a.exec(Command::SetStripEq {
                id,
                band,
                field: EqField::Gain,
                value: gain,
            });
        }
        a.exec(Command::SetStripEq {
            id,
            band: 1,
            field: EqField::Freq,
            value: 632.0,
        });
        d.refresh(&a);
        let t = d.eq[0];
        assert!(t.shaped, "the EQ shapes it");
        let at = |hz: f32| (hz / 20.0).log10() / 3.0;
        for (dot, hz) in t.dots.iter().zip([100.0f32, 632.0, 8_000.0]) {
            let f = dot.expect("a dot per band");
            assert!((f - at(hz)).abs() < 1e-4, "{f} at {hz} Hz");
        }
        // The curve dips where the bell is: the sample nearest the dot is the lowest.
        let i = (t.dots[1].unwrap() * (EQ_PTS - 1) as f32).round() as usize;
        let low = (0..EQ_PTS)
            .min_by(|x, y| t.db[*x].total_cmp(&t.db[*y]))
            .unwrap();
        assert!(i.abs_diff(low) <= 2, "the bell's dot {i} at the dip {low}");
        // Flat again, an EQ insert's bands lead the dots.
        for band in 0..3u8 {
            a.exec(Command::SetStripEq {
                id,
                band,
                field: EqField::Gain,
                value: 0.0,
            });
        }
        a.add_effect(id, EffectKind::Eq);
        d.refresh(&a);
        let spec = &a.project().strips[0].effects[0].spec;
        let want: Vec<f32> = cantus_engine::eq_bands(spec)
            .iter()
            .filter(|b| b.active)
            .take(3)
            .map(|b| at(b.freq.max(20.0)))
            .collect();
        let got: Vec<f32> = d.eq[0].dots.iter().flatten().copied().collect();
        assert_eq!(
            got.len(),
            want.len(),
            "a dot per playing band of the insert"
        );
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w.clamp(0.0, 1.0)).abs() < 1e-4);
        }
    }
}
