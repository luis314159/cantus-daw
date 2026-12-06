//! Arcus's notes and controllers (a child of `arcus`): building the instance, the notes on
//! and off (slur, re-bow, pluck), the bow's direction, the controllers, the tuning and the
//! notes' own articulation.

use super::voice::{NoteTech, Shared};
use super::*;
use crate::math;

impl Arcus {
    /// Build an instance (allocates: never on the audio thread).
    pub fn new(sample_rate: f32) -> Self {
        let hammer = HammerShape::new();
        let hammer_area = hammer.shape.iter().sum::<f32>() / hammer.shape.len() as f32;
        let s = ArcusSettings::default();
        let mut alloc = Allocator::new(s.poly);
        alloc.set_mode(s.mode, Default::default());
        let mut body = Body::new(sample_rate);
        body.set(&s.body());
        let mut out = Output::new(sample_rate);
        out.set(&s.output());
        Arcus {
            sr: sample_rate,
            s,
            voices: (0..MAX_VOICES + GHOSTS)
                .map(|_| Voice::new(sample_rate))
                .collect(),
            alloc,
            ctl: Controls::default(),
            sustain: false,
            clock: 0,
            lanes: Lanes::new(MAX_VOICES + GHOSTS, CHUNK),
            used: [false; MAX_VOICES + GHOSTS],
            worn: [false; MAX_VOICES + GHOSTS], // r43:arcus-fix
            buf_l: vec![0.0; CHUNK],
            buf_r: vec![0.0; CHUNK],
            body,
            upper_body: upper::body::UpperBody::new(sample_rate), // r42:arcus-upper
            rad_c: [0.0; 5],
            rad: [[0.0; 4]; 4],
            rad_c2: [0.0; 5],
            sym: sym::Sympathy::new(sample_rate), // r42 fiddle
            eq: eq::MatchEq::default(),
            out,
            hammer,
            hammer_area,
            tuning: [0.0; 128],
            pending: None,
            last_on: None,   // r42 arcus-expr
            shuffle: (0, 0), // r42 arcus-classical
            next_dir: BowDir::Down,
            table: Some(&pitch::TABLE),
            stolen: 0,
            newest: 0,
            peak: 0.0,
            cpu_ns: 0.0,
        }
    }

    pub fn settings(&self) -> &ArcusSettings {
        &self.s
    }

    pub fn sample_rate(&self) -> f32 {
        self.sr
    }

    /// New settings (audio thread, no allocation): the voices take them at their next
    /// control step.
    pub fn set(&mut self, s: &ArcusSettings) {
        self.s = *s;
        self.s.poly = s.poly.clamp(1, MAX_VOICES);
        // Model 2's match: the hair's noise and the pluck's ring on the settings the voices
        // read, the output's correction designed.
        let mut m = self.s.match_now();
        // r42 arcus-classical: a fiddler's violin keeps the correction the Fiddle character was
        // tuned with (`upper::tables::VIOLIN_FIDDLE_EQ`; ADR 0164's measured lines).
        let fid = shape::fiddler(&self.s);
        if self.s.model >= 2
            && fid > 0.0
            && self.s.matched.is_none()
            && self.s.instrument == tables::Instrument::Violin
        {
            for (g, f) in m.eq_db.iter_mut().zip(upper::tables::VIOLIN_FIDDLE_EQ) {
                *g += (f - *g) * fid;
            }
        }
        if self.s.bow_noise_db > -60.0 {
            self.s.bow_noise_db += m.noise_db;
        }
        self.s.pizz_decay *= m.pizz_decay;
        self.s.vib_depth *= m.vib_depth;
        self.s.vib_rate *= m.vib_rate;
        self.eq.design(&m, self.sr);
        self.alloc.set_polyphony(self.s.poly);
        self.alloc.set_mode(self.s.mode, Default::default());
        self.body.set(&self.s.body());
        self.upper_body.set(upper::body::shape_of(&self.s)); // r42:arcus-upper
                                                             // r42 arcus-classical: the classical violin's body radiates about 1 dB less in music (the air
                                                             // mode's roll-off, the 250 Hz hill lower): its output that much higher, so the bowed
                                                             // presets keep their one level (`arcus_level_e2e`); a fiddler's keeps its own.
        let mut out = self.s.output();
        if self.s.model >= 2 && self.s.instrument == tables::Instrument::Violin {
            out.gain_db += upper::tables::VIOLIN_CLASSICAL_TRIM_DB * (1.0 - fid);
        }
        self.out.set(&out);
        // r42 arcus-classical: model 2's air mode, a vented box's fourth-order roll-off
        // (`InstrumentSpec::air_hz`; the tools' `shape::Knobs::air_k` × it).
        let spec = self.s.instrument.spec();
        let air = spec.air_hz * self.s.shape_try.unwrap_or(shape::KNOBS).air_k;
        // (a whole fiddler's violin keeps its second-order corner: its body was tuned so)
        if self.s.model >= 2 && air > 0.0 && fid < 1.0 {
            self.rad_c = radiation_q(air, BW4_Q.0, self.sr);
            self.rad_c2 = radiation_q(air, BW4_Q.1, self.sr);
        } else {
            self.rad_c = radiation(spec.radiation_hz, self.sr);
            self.rad_c2 = [0.0; 5];
        }
        self.sym_tune(); // r42 fiddle
    }

    /// r42 fiddle — the sympathetic strings' tuning and coupling from the settings and the
    /// track's tuning.
    fn sym_tune(&mut self) {
        let spec = self.s.instrument.spec_crossed(self.s.cross);
        let mut off = [0.0f32; 4];
        for (o, st) in off.iter_mut().zip(spec.strings.iter()) {
            let t = crate::tuning::at(&self.tuning, st.open);
            *o = if t.is_finite() { t } else { 0.0 };
        }
        let ring = self.s.decay.max(0.05) as f64 * voice::steel_t60_of(&self.s);
        self.sym.set(spec, off, self.s.sym, ring);
        self.sym_taken();
    }

    /// r42 fiddle — which strings the voices are on now (at a note's event only: the
    /// samples never depend on where the blocks were cut).
    fn sym_taken(&mut self) {
        let mut m = 0u8;
        for v in self.voices.iter() {
            m |= v.strings_held();
        }
        self.sym.set_taken(m);
    }

    /// The pitch table the bowed notes are corrected by (`None`: none — the tool that
    /// measures the table plays without one).
    pub fn set_pitch_table(&mut self, table: Option<&'static pitch::PitchTable>) {
        self.table = table;
    }

    /// The track's tuning (ADR 0155): semitones each key sits from 12-TET at A440, `NAN`
    /// for a key it leaves unmapped. All zeros changes nothing, to the bit.
    pub fn set_tuning(&mut self, offsets: &[f32; 128]) {
        self.tuning = *offsets;
        self.sym_tune(); // r42 fiddle
    }

    /// The next note's own articulation and bow (ADR 0158).
    pub fn note_art(&mut self, id: u64, art: Option<Art>, bow: Option<BowDir>) {
        self.note_how(
            id,
            NoteHow {
                art,
                bow,
                ..NoteHow::default()
            },
        );
    }

    /// r42 arcus-expr — the next note's whole way of playing (ADR 0158, ADR 0162).
    pub fn note_how(&mut self, id: u64, how: NoteHow) {
        self.pending = Some((id, how));
    }

    /// r42 arcus-classical — the next note's length and the next note's distance from its end,
    /// frames (the playback's look-ahead, ADR 0166), after its [`Self::note_how`] if any.
    pub fn note_len(&mut self, id: u64, len: u32, next: Option<i32>) {
        let mut how = match self.pending {
            Some((pid, how)) if pid == id => how,
            _ => NoteHow::default(),
        };
        how.len = Some(len);
        how.next = next;
        self.pending = Some((id, how));
    }

    /// A controller, 0 … 1: `which` 0 CC1, 1 CC11, 2 breath (CC2), 3 aftertouch, 4 CC21,
    /// 5 CC65 (portamento on). Where each goes is `dyn.src`'s and `vib.src`'s choice.
    pub fn controller(&mut self, which: u8, value: f32) {
        let v = value.clamp(0.0, 1.0);
        let src = self.s.dyn_src;
        let vib = self.s.vib_src;
        match which {
            // r42:arcus-p5: CC1 the vibrato's when `vib.src` says the mod wheel.
            0 if vib == VibSource::ModWheel => self.ctl.vibrato = Some(v),
            0 if matches!(src, DynSource::Auto | DynSource::ModWheel) => self.ctl.dynamic = Some(v),
            1 => match src {
                DynSource::Expression => self.ctl.dynamic = Some(v),
                DynSource::Auto => self.ctl.expression = v,
                _ => {}
            },
            2 if vib == VibSource::Cc2 => self.ctl.vibrato = Some(v),
            2 if matches!(src, DynSource::Auto | DynSource::Breath) => self.ctl.dynamic = Some(v),
            3 if vib == VibSource::Aftertouch => self.ctl.vibrato = Some(v),
            3 if matches!(src, DynSource::Auto | DynSource::Aftertouch) => {
                self.ctl.dynamic = Some(v)
            }
            4 if vib == VibSource::Cc21 => self.ctl.vibrato = Some(v),
            5 => self.ctl.porta = v >= 0.5,
            _ => {}
        }
    }

    pub fn controls(&self) -> &Controls {
        &self.ctl
    }

    /// The pitch bend in semitones as the processor sends it (±2 for plain MIDI).
    pub fn pitch_bend(&mut self, semitones: f32) {
        self.ctl.bend = (semitones / 2.0).clamp(-1.0, 1.0);
    }

    pub fn sustain(&mut self, down: bool) {
        if down == self.sustain {
            return;
        }
        self.sustain = down;
        let mut released = [0usize; crate::voices::MAX_VOICES];
        let n = self.alloc.set_sustain(down, &mut released);
        for v in released.iter().take(n) {
            if let Some(v) = self.voices.get_mut(*v) {
                v.release();
            }
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active()).count()
    }

    pub fn polyphony(&self) -> usize {
        self.alloc.polyphony()
    }

    pub fn voices(&self) -> &[Voice] {
        &self.voices
    }

    /// r42 fix2-arcus — the exact power measures (`O(n²)` each) the violin's and the viola's
    /// body has taken: a modulated size takes none, a modulated ring at most its lattice.
    pub fn body_measures(&self) -> u32 {
        self.upper_body.measures()
    }

    pub fn newest(&self) -> &Voice {
        &self.voices[self.newest.min(MAX_VOICES - 1)]
    }

    /// The bow of a note that starts bowed: its own, or the alternation's next (a down-bow
    /// after silence).
    fn bow_for(&mut self, own: Option<BowDir>, silent: bool) -> BowDir {
        let d = match (own, self.s.dir) {
            (Some(d), _) => d,
            (None, DirMode::Down) => BowDir::Down,
            (None, DirMode::Up) => BowDir::Up,
            (None, DirMode::Alternate) if silent => BowDir::Down,
            (None, DirMode::Alternate) => self.next_dir,
        };
        self.next_dir = match d {
            BowDir::Down => BowDir::Up,
            BowDir::Up => BowDir::Down,
        };
        d
    }

    pub fn note_on(&mut self, key: u8, velocity: f32, id: u64) {
        self.renew_at_rest(); // r43:arcus-fix
        let how = match self.pending.take() {
            Some((pid, how)) if pid == id => how,
            _ => NoteHow::default(),
        };
        let art = how.art;
        if !self.tuning[(key as usize).min(127)].is_finite() {
            return; // a key the tuning's keyboard map leaves unmapped plays nothing
        }
        let silent = self.voices.iter().all(|v| !v.active());
        // r42 fiddle (ADR 0164): a note that starts with the last one on another string is
        // its double stop under the same bow (`pair`, a mono instrument).
        if self.s.pair >= 0.5 && self.s.mode != PlayMode::Poly && self.last_on == Some(self.clock) {
            let v = self.newest.min(MAX_VOICES - 1);
            let tech = NoteTech::of(self.s.technique, art);
            if matches!(tech, NoteTech::Arco | NoteTech::Staccato | NoteTech::Chop)
                && self.voices[v].active()
            {
                let sh = Shared {
                    s: &self.s,
                    sr: self.sr,
                    ctl: &self.ctl,
                    tuning: &self.tuning,
                    hammer: &self.hammer,
                    hammer_area: self.hammer_area,
                    table: self.table,
                    clock: self.clock,
                };
                if self.voices[v].join(&sh, key, id, velocity, &how) {
                    self.sym_taken();
                    return;
                }
            }
        }
        // r42 arcus-expr: the passage's speed, from the last note-on (none after silence).
        let fast = !silent
            && self
                .last_on
                .is_some_and(|t| (self.clock.saturating_sub(t) as f32) < bow::FAST_S * self.sr);
        self.last_on = Some(self.clock);
        let mono = self.s.mode != PlayMode::Poly;
        match self.alloc.note_on(key, id, velocity) {
            Action::Start {
                voice,
                key,
                id,
                velocity,
                stolen,
            } => {
                // A slur its own art asks for, on a mono voice still bowed (a sustained or
                // tremolo note: a staccato's or a spiccato's stroke is not slurred out of).
                let slur = art == Some(Art::Legato)
                    && mono
                    && voice < MAX_VOICES
                    && self.voices[voice].active()
                    && matches!(
                        self.voices[voice].technique(),
                        NoteTech::Arco | NoteTech::Tremolo
                    );
                // r42 arcus-classical: a fiddler slurs two or three fast separate notes into a
                // bow (the shuffle, `shape::shuffle`; the Fiddle character's lines carried a bow
                // change's cue on 49 % of their fast notes against the players' 11–20 %).
                let shuffled = !slur && self.shuffle_slurs(voice, art, mono, fast, key, id);
                if slur || shuffled {
                    self.glide(voice, key, id, velocity, Some(NoteTech::Arco), &how, fast);
                } else {
                    self.start(voice, key, id, velocity, stolen, &how, silent, fast);
                }
            }
            Action::Glide { voice, key, id } => {
                if voice >= MAX_VOICES {
                    return;
                }
                let sounding = self.voices[voice].technique();
                // r42 fix2-arcus — an overlapped note's own articulation reads as Exemplar's
                // does (ADR 0158, the sample libraries' convention): a sustain, a legato or
                // a tremolo slurs out of a sustained (or tremolo) note; a staccato, a
                // spiccato or a pizzicato is its own stroke. A note without one keeps the
                // instrument's rule: an arco instrument slurs, a plucked or tremolo one
                // never does.
                let slur = match art {
                    Some(Art::Sustain | Art::Legato | Art::Tremolo) => {
                        matches!(sounding, NoteTech::Arco | NoteTech::Tremolo)
                    }
                    Some(Art::Staccato | Art::Spiccato | Art::Pizzicato | Art::Chop) => false,
                    None => sounding != NoteTech::Pizzicato && self.s.technique == Technique::Arco,
                };
                if slur {
                    let tech = art.map(|a| NoteTech::of(self.s.technique, Some(a)));
                    self.glide(voice, key, id, velocity, tech, &how, fast);
                } else {
                    // The string rings on, the bow changes (or the finger plucks again).
                    self.start(voice, key, id, velocity, false, &how, false, fast);
                }
            }
            Action::Release { voice } => {
                if let Some(v) = self.voices.get_mut(voice) {
                    v.release();
                }
            }
            Action::Nothing => {}
        }
        self.sym_taken(); // r42 fiddle
    }

    /// r42 arcus-classical — whether a fiddler's shuffle slurs this note into the sounding bow:
    /// a fast separate note on a mono voice still bowed in a sustained stroke, with no
    /// articulation of its own (or a plain sustain), on a fiddler's bow (`shape::fiddler`).
    #[allow(clippy::too_many_arguments)]
    fn shuffle_slurs(
        &mut self,
        voice: usize,
        art: Option<Art>,
        mono: bool,
        fast: bool,
        key: u8,
        id: u64,
    ) -> bool {
        let fiddle = shape::fiddler(&self.s) > 0.0 && self.s.player > 0.0;
        let can = fiddle
            && mono
            && fast
            && voice < MAX_VOICES
            && self.voices[voice].active()
            && self.voices[voice].technique() == NoteTech::Arco
            && matches!(art, None | Some(Art::Sustain));
        if !can {
            self.shuffle = (0, 0);
            return false;
        }
        if self.shuffle.1 == 0 {
            self.shuffle = (0, shape::shuffle_len(self.s.seed, key, id));
        }
        self.shuffle.0 += 1;
        if self.shuffle.0 < self.shuffle.1 {
            true
        } else {
            self.shuffle = (0, 0);
            false
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn glide(
        &mut self,
        voice: usize,
        key: u8,
        id: u64,
        velocity: f32,
        tech: Option<NoteTech>,
        how: &NoteHow,
        fast: bool,
    ) {
        let sh = Shared {
            s: &self.s,
            sr: self.sr,
            ctl: &self.ctl,
            tuning: &self.tuning,
            hammer: &self.hammer,
            hammer_area: self.hammer_area,
            table: self.table,
            clock: self.clock,
        };
        self.voices[voice].glide_to(&sh, key, id, velocity, tech, how, fast);
        self.newest = voice;
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        &mut self,
        voice: usize,
        key: u8,
        id: u64,
        velocity: f32,
        stolen: bool,
        how: &NoteHow,
        silent: bool,
        fast: bool,
    ) {
        let (art, own_bow) = (how.art, how.bow);
        if voice >= MAX_VOICES {
            return;
        }
        let mono = self.s.mode != PlayMode::Poly;
        // One cello is one set of strings: a mono voice still ringing is re-bowed (or
        // plucked again) on its string; a poly voice taken by a new note fades out.
        let keep = mono && self.voices[voice].active();
        if stolen && !keep {
            let ghost = (MAX_VOICES..MAX_VOICES + GHOSTS)
                .find(|&g| !self.voices[g].active())
                .unwrap_or(MAX_VOICES);
            self.voices[ghost].clear();
            self.voices.swap(voice, ghost);
            self.voices[ghost].fade_out(self.sr);
            self.voices[voice].clear();
            self.stolen += 1;
        }
        // r45:roll — col legno battuto rides the plucked path, struck by the wood (ADR 0171).
        let tech = if how.wood == Some(super::Wood::Battuto) {
            NoteTech::Pizzicato
        } else {
            NoteTech::of(self.s.technique, art)
        };
        // r42 arcus-expr: the player's bow may have changed by itself (it ran out), so the
        // next re-bow on a sounding string goes the other way from where it moves now.
        // (Only for a sustained stroke: a tremolo's or a spiccato's strokes keep the
        // alternation's turn — its first stroke's way moved a tremolo preset's level 1–2 LU.)
        if self.s.player > 0.0 && keep && matches!(tech, NoteTech::Arco | NoteTech::Staccato) {
            if let Some(d) = self.voices[voice].bow_moving() {
                self.next_dir = match d {
                    BowDir::Down => BowDir::Up,
                    BowDir::Up => BowDir::Down,
                };
            }
        }
        let dir = if tech.is_bowed() {
            self.bow_for(own_bow, silent)
        } else {
            own_bow.unwrap_or(BowDir::Down)
        };
        let sh = Shared {
            s: &self.s,
            sr: self.sr,
            ctl: &self.ctl,
            tuning: &self.tuning,
            hammer: &self.hammer,
            hammer_area: self.hammer_area,
            table: self.table,
            clock: self.clock,
        };
        self.voices[voice].start(&sh, key, id, velocity, tech, dir, keep, how, fast);
        self.newest = voice;
    }

    pub fn note_off(&mut self, key: u8, id: u64) {
        // r42 fiddle: a double stop's or a drone's note is the voice's, not the allocator's.
        // (The allocator still hears the key, so its stack forgets it.)
        if self.s.pair >= 0.5 {
            let mut done = false;
            for v in self.voices.iter_mut().take(MAX_VOICES) {
                if v.second_is(key, id) {
                    v.release_second();
                    done = true;
                    break;
                }
                if v.orphan_is(key, id) {
                    v.release();
                    done = true;
                    break;
                }
            }
            match self.alloc.note_off(key, id) {
                Action::Release { voice } if !done => {
                    if let Some(v) = self.voices.get_mut(voice) {
                        v.release_note();
                    }
                }
                Action::Glide {
                    voice, id: back, ..
                } if !done => {
                    if let Some(v) = self.voices.get_mut(voice) {
                        v.release_to(back);
                    }
                }
                _ => {}
            }
            self.sym_taken();
            return;
        }
        if let Action::Release { voice } = self.alloc.note_off(key, id) {
            if let Some(v) = self.voices.get_mut(voice) {
                v.release();
            }
        }
        self.sym_taken(); // r42 fiddle
    }

    /// Stop the note at once (a choke): it fades out.
    pub fn choke(&mut self, key: u8, id: u64) {
        let found = (0..MAX_VOICES).find(|&u| {
            self.voices[u].active() && self.voices[u].id() == id && self.voices[u].key() == key
        });
        match found {
            Some(u) => {
                self.voices[u].fade_out(self.sr);
                let _ = self.alloc.note_off(key, id);
            }
            // r43:arcus-fix — a note that is not sounding as a voice's own (one held under a
            // slur's later note, which the voice moved on from; a double stop's or a drone's
            // second string) is let go as its note-off would let it go. Before, only the
            // voice's own note was choked: the allocator kept the other in its stack for
            // ever, glided back to it, and the voice it handed back was never let go (a
            // cello at its defaults never came to rest after such a history; the kind-wide
            // contract's `at_rest::arcus`).
            None => {
                self.note_off(key, id);
                return;
            }
        }
        self.sym_taken(); // r42 fiddle
    }

    /// A per-note expression: `0` tuning (semitones), `1` pressure, `2` slide (0 … 1).
    pub fn expression(&mut self, id: u64, which: u8, value: f32) {
        for v in self.voices.iter_mut().take(MAX_VOICES) {
            if v.active() && v.id() == id {
                v.expression(which, value);
            } else if v.second_is_id(id) {
                v.expression_second(which, value); // r42 fiddle
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        self.sustain(false);
        for v in 0..MAX_VOICES {
            if self.voices[v].active() && self.alloc.is_held(v) {
                let (key, id) = (self.voices[v].key(), self.voices[v].id());
                let _ = self.alloc.note_off(key, id);
            }
        }
        for v in self.voices.iter_mut() {
            v.release();
        }
        if self.s.mode != PlayMode::Poly {
            self.alloc.clear();
        }
        self.sym_taken(); // r42 fiddle
    }

    pub fn reset(&mut self) {
        // r43:arcus-fix — every voice as new, as a rest renews the played ones (`clear`
        // silenced them and kept what their notes left: a reset unit's next note was not a
        // new one's to the bit).
        self.worn = [true; MAX_VOICES + GHOSTS];
        self.renew();
        self.clock = 0;
        self.sustain = false;
        self.ctl = Controls::default();
        self.pending = None;
        self.stolen = 0;
        self.peak = 0.0;
    }

    /// r43:arcus-fix — at rest, the instance is made as new before its next note: the voices
    /// that played since the last time renewed (`Voice::renew`: the bow's place and way, the
    /// stroke's shape, the vibrato's walk, the pitch loop's trim, the strings' delays and
    /// loss), the allocator's slots and clock, the stages let go (`reset`: each already still,
    /// so no sample moves), and the player's memories of the last notes (the passage's speed,
    /// the shuffle, the alternation's next bow, the newest voice) — none of which a note after
    /// silence reads. What stays is the player's input: the settings, the tuning, the
    /// controllers (the dynamic's wheel *once moved*), the next note's own articulation.
    /// Nothing to do when nothing has played. No allocation.
    pub(super) fn renew_at_rest(&mut self) {
        if self.worn.iter().any(|w| *w) && self.at_rest() {
            self.renew();
        }
    }

    /// r43:arcus-fix — [`Self::renew_at_rest`]'s work, and [`Self::reset`]'s on every voice.
    fn renew(&mut self) {
        for (v, w) in self.voices.iter_mut().zip(self.worn.iter_mut()) {
            if std::mem::take(w) {
                v.renew(self.sr);
            }
        }
        self.alloc.renew();
        self.body.reset();
        self.upper_body.reset(); // r42:arcus-upper
        self.rad = [[0.0; 4]; 4];
        self.sym.reset(); // r42 fiddle
        self.eq.reset();
        self.out.reset();
        self.last_on = None;
        self.shuffle = (0, 0);
        self.next_dir = BowDir::Down;
        self.newest = 0;
        self.buf_l.fill(0.0);
        self.buf_r.fill(0.0);
        self.sym_taken(); // (no voice holds a string now)
    }

    /// Exactly at rest: no voice, the body and the output still.
    pub fn at_rest(&self) -> bool {
        self.voices.iter().all(|v| !v.active())
            && self.alloc.is_clear()
            && self.rad.iter().all(|r| *r == [0.0; 4])
            && self.sym.is_still() // r42 fiddle
            && self.eq.is_still()
            && self.body.is_still()
            && self.upper_body.is_still() // r42:arcus-upper
            && self.out.is_still()
    }

    /// The engine skipped `frames` samples at rest.
    pub fn skip(&mut self, frames: usize) {
        self.clock += frames as u64;
    }

    pub fn take_stolen(&mut self) -> u32 {
        std::mem::take(&mut self.stolen)
    }
}

/// r42:arcus-p5 — the radiation's second-order Butterworth high-pass at `hz` (`b₀ b₁ b₂ a₁
/// a₂`, all zeros for none): a box radiates a vibration under its lowest resonance poorly,
/// so what the bow pushes on the bridge slower than the strings sound — the static push
/// of a held bow, its reversal at a tremolo's every stroke and a bow change — is not heard.
pub(super) fn radiation(hz: f32, sr: f32) -> [f32; 5] {
    radiation_q(hz, std::f32::consts::FRAC_1_SQRT_2, sr)
}

/// r42 arcus-classical — model 2's classical hair noise over each instrument's match, dB:
/// the noise between the harmonics (the lab's HNR bands on the strings-hq subjects) sat in
/// the references' band on 50 % of the violin's cells, 45 % of the viola's and 63 % of the
/// cello's; +5 dB brought them to 70, 68 and 73 % (`docs/round42/arcus-classical.md`, pass 2)
/// — the viola +3, its crest factor's groups falling 11 → 9 of 12 at +5. The bass's stays.
///
/// It rides the held stroke only (`voice::step`: faded in over `CLASSICAL_NOISE_IN_S` once the
/// attack has settled — over the attack it held the upper strings' and the cello's captures
/// past Guettler and Askenfelt's limits), and a fiddler's bow keeps its tuned scratch.
pub(crate) fn classical_noise_db(inst: tables::Instrument) -> f32 {
    #[cfg(test)]
    if NO_CLASSICAL_NOISE.with(|c| c.get()) {
        return 0.0;
    }
    match inst {
        tables::Instrument::Violin | tables::Instrument::Cello => 5.0,
        tables::Instrument::Viola => 3.0,
        tables::Instrument::Bass => 0.0,
    }
}

#[cfg(test)]
thread_local! {
    /// The probes' switch: pass 1's bits on the pinned renders (`tests_classical::probe_pass2_size`).
    pub(crate) static NO_CLASSICAL_NOISE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// r42 arcus-classical — a fourth-order Butterworth's two sections' Q.
pub(super) const BW4_Q: (f32, f32) = (0.541_196_1, 1.306_563);

/// r42 arcus-classical — [`radiation`] at a section's own `q` (at 1/√2 the same bits).
pub(super) fn radiation_q(hz: f32, q: f32, sr: f32) -> [f32; 5] {
    if hz <= 0.0 {
        return [0.0; 5];
    }
    let w = std::f64::consts::TAU * hz as f64 / sr as f64;
    let (sn, cs) = math::sin_cos(w);
    let alpha = if q == std::f32::consts::FRAC_1_SQRT_2 {
        sn / std::f64::consts::SQRT_2
    } else {
        sn / (2.0 * q as f64)
    };
    let a0 = 1.0 + alpha;
    let b0 = 0.5 * (1.0 + cs) / a0;
    [
        b0 as f32,
        (-2.0 * b0) as f32,
        b0 as f32,
        (-2.0 * cs / a0) as f32,
        ((1.0 - alpha) / a0) as f32,
    ]
}
