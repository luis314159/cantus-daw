//! # cantus-dsp
//!
//! Allocation-free, deterministic DSP building blocks. No internal dependencies, no
//! threads, no I/O — every type here can run on the audio thread (ADR 0005).
//!
//! | Module | What |
//! |---|---|
//! | [`osc`] | PolyBLEP band-limited oscillators |
//! | [`env`] | analog-style ADSR |
//! | [`filter`] | trapezoidal state-variable filter |
//! | [`eq`] | biquad sections and the three-band channel EQ |
//! | [`aequalis`] | the parametric EQ: matched filters, cuts, dynamic bands |
//! | [`comprimo`] | the compressor: styles as readable detectors, sidechain key, delta |
//! | [`smoother`] | one-pole parameter smoothing |
//! | [`firmus`] | the built-in subtractive polysynth |
//! | [`pulsus`] | the built-in synthesized drum kit |
//! | [`click`] | metronome click |
//! | [`nulltest`] | render comparison harness |
//! | [`math`] | the transcendental functions, the same bits on every machine |
//! | [`par`] | an instrument's voices on several threads with the bits of one (ADR 0038) |

#![forbid(unsafe_code)]
// `next()` is the conventional name for a per-sample generator in DSP code.
#![allow(clippy::should_implement_trait)]

pub mod aequalis;
pub mod anulus;
// r42:arcus (ADR 0157): the bowed string's DSP
pub mod arcus;
// r39:conv — Aula, the convolution reverb (ADR 0112)
pub mod aula;
pub mod aula_conv;
pub mod aula_fft;
pub mod aula_gen;
pub mod aula_kernel;
pub mod aula_shape;
pub mod beat;
pub mod caelum; // fx-a:caelum
pub mod calor;
pub mod chorda;
pub mod click;
pub mod comprimo;
pub mod concentus;
pub mod culmen;
pub mod delay;
pub mod denoise; // r36:editor — noise reduction by profile and the spectral region (ADR 0096)
pub mod discrimen;
pub mod dynfx_follow;
pub mod dynfx_meter;
pub mod dynfx_os;
pub mod dynfx_transient;
pub mod env;
pub mod eq;
pub mod exemplar;
pub mod expr_glide;
pub mod fervor;
pub mod fides; // r41:fides (ADR 0150): the resonator instrument's DSP
pub mod filter;
pub mod firmus;
pub mod flexus;
pub mod fluctus;
pub mod gravis;
pub mod halitus; // r51:sax (ADR 0193): the saxophone
pub mod held_steps; // r48:motor
pub mod impetus;
pub mod lamina;
pub mod latitudo;
pub mod lenis; // fx-b:lenis
pub mod makes; // r46:clip-make (ADR 0180 §6): reverse swell, reverse, tape stop, stutter
pub mod math;
pub mod modfx_clock;
pub mod modfx_hilbert;
pub mod modfx_lfo;
pub mod modfx_line;
pub mod modmatrix;
pub mod modulus;
pub mod multiplex;
pub mod nulltest;
pub mod onset;
pub mod organum;
pub mod osc;
pub mod outmix; // r40:p3 (ADR 0123): a named output's mix on its lane — tymp-engine
pub mod par;
pub mod phasis;
pub mod pitch;
pub mod porta;
pub mod psola;
pub mod pulsus;
pub mod rest;
pub mod reverb;
pub mod riser; // r46:clip-make (ADR 0180): the made clips' riser and downlifter
pub mod sectio; // r37:piano (ADR 0099): the slicer's analysis
pub mod sibilus;
pub mod smoother;
pub mod spatium;
pub mod spectrum;
pub mod speculum;
pub mod stretch;
pub mod terminus;
pub mod tonsor;
pub mod tonus;
pub mod translatio;
pub mod tremor;
pub mod tuning; // r42:tuning — the project's tuning table every pitched unit reads
pub mod tympanum; // r40:p3 (ADR 0124): the acoustic drummer's DSP — tymp-engine
pub mod tympanum_residual; // r40:drums-hyb (ADR 0124 amended): the hybrid voice — a recorded residual under the model
pub mod unda;
pub mod va;
pub mod vibrans;
pub mod voices;

// fx:contract — the fx side round's five units (ADRs 0127–0130).
pub mod cribrum; // fx:contract
pub mod fragor; // fx:contract
pub mod lapsus; // fx:contract
pub mod libra; // fx:contract
pub mod vetus; // fx:contract

// fx3:contract — the side round's wave 3 (ADRs 0131–0134).
pub mod arca; // fx3:contract
pub mod rota; // fx3:contract
pub mod saltus; // fx3:contract
pub mod tabula; // fx3:contract
pub mod vinculum; // fx:vinculum — the bus compressor (side round, wave B; no contract yet)

// fx-a:loquax — the side round's wave A: Loquax, the vocoder (DSP first).
pub mod loquax; // fx-a:loquax

// fx-a:fractus — wave A: the glitch sequencer and grain cloud (its DSP).
pub mod fractus; // fx-a:fractus

pub mod cedo; // fx-b:cedo

// fx-e:purus — Purus, the real-time repair unit (de-hum, de-reverb; DSP phase).
pub mod purus; // fx-e:purus

// fx-c:comparatio — the reference-track comparator (DSP phase; no kind yet).
pub mod comparatio; // fx-c:comparatio

// r41:nitor — the one-knob enhancer (ADR 0151).
pub mod nitor; // r41:nitor

/// The version of the numbers this crate renders. Two builds with the same `DSP_VERSION`
/// render the same project to the same bits, on any machine; a change that moves any
/// unit's output bits (an algorithm, a coefficient, a [`math`] function) bumps it — once,
/// in the commit that re-blesses every golden, whose message gives the reason and the
/// size of the change. A render cache keys its pages on it.
///
/// | Version | Change |
/// |---|---|
/// | 1 | the version that introduced the constant (round 21): std's transcendentals |
/// | 2 | [`math`]: every transcendental from the pinned pure-Rust `libm` (ADR 0031 R9) |
/// | 3 | round 22: [`math::powf`] in `f32` our own (correctly rounded, ~4× faster) and [`math::db_to_gain`] at the per-sample gains; counter-based TPDF dither (R10), so Terminus and Culmen rest with it on; Aequalis's dynamic release lands on 0 dB |
/// | 4 | round 25: the 0 dB pan law and the balance are exactly unity at centre and on the near side (`cos(π/4)·√2` was 0.99999994 in `f32`): a centred strip under that law is one rounding step louder (≤ 6e-8 of the signal); no golden hash moved |
/// | 5 | round 28: an Aequalis band raised (by its knob, automation or a modulator) from exactly 0 dB while no other band was active glides to its gain instead of staying flat for good (`is_active` sees a gain still gliding); that case moves by the whole of the gain asked, every other render is unchanged — no golden hash moved |
/// | 6 | round 37 (piano, voicing pass two): Chorda's model 2 — new this round, merged once — re-voiced (its body's response, its strings' voicing, its output, the perspective stage); model 1 and every other unit unchanged — no golden hash moved r37:piano |
/// | 7 | round 40 (Chorda toward the Salamander, voicing pass three): Chorda's model 2 ships candidate 16 (`chorda::voicing::c16`; beta.14's voicing is [`chorda::voicing::Voicing::beta14`]); model 1 and every other unit unchanged — no golden hash moved, model 2's own pin re-made |
/// | 8 | fx/final (wave D's finding, ADR 0027 amended): at a jump (a start, a seek, a loop's wrap, a sync start or jump) every unit a lane or modulator drives takes its values at once (`snap`) instead of gliding ~20 ms from its stored ones, and Firmus takes its first settings at once — a render or playback from bar N is the whole render from bar N. Only renders with a lane on a native effect or instrument move, in what their glides were at the start (an EQ band held at +9 dB: 5.6e-2 in the first 20 ms, 1.3e-3 by 50 ms, under 3e-5 after, nothing after 0.5 s; what entered a delay line, a reverb or an LFO's phase in those milliseconds is carried in their tails) — no golden hash moved (v5, the Pulsus kits v1, v14 and v1 from bar 2, the post-fader sends) |
/// | 9 | fx/final (Gravis at the Free phase): an ended voice's oscillators stand still (the synth's main, unison and second phases, the 808's phase) instead of running on to the end of the block it ended in and standing in idle ones — the next note's phase was the block split's, so a render and real time disagreed (8.2e-1 live against the render). Only Gravis at the Free phase moves, from the first note after a voice has ended (the synth engine drawn over its range: up to 1.29 from its second chord, a phase moved; the 808 at its defaults: the same bits) — no golden hash moved |
/// | 10 | round 40, the technician's pass (the owner heard Bb2, B2, C3 out of tune): Chorda's model 2 ships candidate 16 with its unisons centred on their keys, its strings tuned on their bridge, detune room in every loop, sixteen unisons redrawn and a measured table on the keyboard (`chorda::voicing::tune`; candidate 16 is [`chorda::voicing::Voicing::candidate16`], pinned); model 1, beta.14's voicing and every other unit unchanged — no golden hash moved, model 2's own pin re-made (ADR 0098's fourth amendment) |
/// | 11 | round 41, the unison pass (the owner heard E4, C#3, D3, C3, B2 and E5 "as if one string inside the key were out of tune"): Chorda's model 2 ships the technician's pass with every unison beatless — no beat the ear counts in five seconds on partials 1–3, the strings alone within half a cent of each other there, every bridge resonance's pull on partials 1–3 held under 0.1 Hz, each key's unison width, stiffness scatter, pattern and bridge share chosen to keep its level, and the table re-measured (`chorda::voicing::unison`; `DSP_VERSION` 10's voicing is [`chorda::voicing::Voicing::technician`], pinned); model 1, every earlier voicing and every other unit unchanged — no golden hash moved, model 2's own pin re-made (ADR 0098's fifth amendment) |
/// | 12 | round 42 (Fides's bowed pitch, round 41's leftover): Fides's model 2 — a waveguide drawn by the bow meets Arcus's friction junction ([`fides::bow2`]: the hyperbolic rosin curve, the stick's and the slip's ends timed between samples, the bridge's corner while bowed, the grip scaled down above 350 Hz) and a closed loop that hears the fundamental's phase ([`arcus::ear`]) — every bowed key C2–A♯7 within a cent at five bowings (model 1: +4.6 … −9.0); a new Fides stores model 2, a song keeps its own; model 1 and every other unit unchanged — no golden hash moved, the factory presets' bowed waveguides (Bowed cello, Bowed strings pad) the only renders that differ (`fides_pick_e2e`'s probe, `FIDES_MODEL`) |
/// | 13 | round 42, Arcus pass 5 (`docs/round42/arcus-match.md`, *Pass 5*; ADR 0157's pass-5 amendment): what a musical demo found and the owner's natural vibrato — the tremolo in tune (a light stroke under the Helmholtz limit, the pitch loop's ear cut at every reversal and held through a tremolo, its own measured table), the bow change's force eased with the speed and a quick re-bow, a re-bow's finger over 6 ms, the spiccato's bounce, the bodies' radiation a Butterworth at 0.55 of the lowest open string, model 2's vibrato the players' (the study cycle by cycle); Arcus only (unshipped), every other unit unchanged — no golden hash moved, `upper_tests::LOWER_HASHES` re-made (the seven cello and bass renders' RMS −3.2 … +1.3 dB, their difference at the signal's level: every note on purpose) |
/// | 14 | round 42, Arcus pass 6 (`docs/round42/arcus-match.md`, *Pass 6*; ADR 0157's pass-6 amendment): the cello's measured body radiates to 10 kHz — its cloud of modes 640 Hz – 10 kHz (55, was 33 to 5.2 kHz: above it the body radiated nothing and the match's correction stood at its +12 dB cap on that silence), the match fitted again over it on the same two thirds, the cello's trim 2.8 dB lower so its level holds; `fides::body::BODY_MODES` 64 (every other body keeps its modes, its bits and its cost: the loop runs over the chunks a body uses); Arcus only (unshipped), every other unit unchanged — no golden hash moved, `upper_tests::LOWER_HASHES` re-made (the cello's renders' RMS −0.03 … +0.20 dB, their difference −2.9 … −11.5 dB re each; the bass's to the bit) |
/// | 15 | round 42, Arcus played like a human (`docs/round42/arcus-expr.md`; ADR 0162): Arcus's player on by default (`player` 1) — the bow tracked along the stick (a stroke from silence near the frog for a down-bow, the tip for an up-bow, the middle in a fast passage, or the note's own part), the attack's force × the arm's weight there (±7.5 %, the cello and the bass), the sustained stroke's fall 85 % made up by the player (pronation: ±1.1 % left), a stroke from the string whose force eases into the stroke's (or from the air, landing moving), no vibrato on an open string in a passage and little in a fast détaché, a shift's longer finger and its vibrato stopping; the note's bow start, part and string (schema 83); `player` 0 is pass 6's Arcus to the bit (`upper_tests::PASS6_HASHES`); Arcus only (unshipped), every other unit unchanged — no golden hash moved, `upper_tests::LOWER_HASHES` re-made (the seven renders' RMS −1.93 … +0.30 dB, the bowed ones' difference at the signal's level, the held-out third: the bass 17 rows better and 15 worse, the cello 6 and 12, by tenths — `docs/round42/arcus-expr.md` §3) |
/// | 16 | round 42, Chorda's candidate 17 (`docs/round42/chorda-c17.md`; ADR 0098's sixth amendment; the owner's blind test of candidate 16 told it from the Salamander 16/16): Chorda's model 2 ships the action's knock as a grand's case rings it — its noise 90 Hz–1.7 kHz at 24 dB an octave above, a slower second stage (τ 0.16 s), the keybed's thud a little longer and its treble share lower, the dampers' hold after the pedal, an undamped key's release thump — and middle C's third partial (785 Hz, the nasal mid) and its neighbours' voiced as the Salamander and the bitKlavier keep them (`chorda::voicing::c17`; `DSP_VERSION` 11–15's voicing is [`chorda::voicing::Voicing::unison`], pinned), every part fitted against both recorded grands on held-out keys; a new `colour` (0: none, to the bit) moves the middle toward a recorded grand's; model 1, every earlier voicing and every other unit unchanged — no golden hash moved, model 2's own pin re-made (the pinned phrase: max \|Δ\| 0.142, RMS of Δ 0.0253 = −31.9 dBFS, its RMS 0.2180 → 0.2191, +0.05 dB) |
/// | 17 | round 42, the country fiddle (`docs/round42/fiddle.md`; ADR 0164): Arcus may bow two strings with one bow (`bow.pair`: a double stop or a drone in one voice, one gesture, the hair's noise shared, the force split by `bow.tilt`, the contact at one distance from the bridge, `dstop.just` tuning it towards the just ratio) and leaves a string the bow crosses from ringing; its open strings ring in sympathy through the bridge (`sym`); its bow has grit (`bow.grit`: the hair's noise rising near the bridge and with the force), shared out note by note by the dynamic (`bow.bite`); its strings may be steel (`steel`) and cross-tuned (`tuning.strings`, the violin's); its body heard by one close microphone (`body.mic`) through a fiddle's bridge (`body.bridge`, on the modes); `Articulation::Chop` (from the air at the frog, past the Helmholtz region). Each at its default changes nothing, to the bit: no golden hash and no `LOWER_HASHES` render moved; the fiddle preset turns them on |
/// | 18 | round 42, Chorda's candidate 18 (`docs/round42/chorda-c18.md`; ADR 0098's seventh amendment; the owner's blind test of candidate 17: the top's knock "a knock with reverb", something in the two lowest notes, middle C's give-away mid): Chorda's model 2 ships the top keys' mechanics dry — from C6 to C7 and up the knock a 15 ms burst rising over its first quarter, its band to 2.7 kHz, its slow ring three quarters as loud and long and under 1.5 kHz (the recorded grands' top keys fall 100–120 dB/s, candidate 17's 63) — the bass's knock and hammer blow at 0.3 at A0 (log to C4: they stood 10–20 ms before the string's tone as a thump of their own) and middle C's fifth partial voiced 6 dB down (`chorda::voicing::c18` over candidate 17, [`chorda::voicing::Voicing::c17`], pinned); new knock parts (the first stage's rise, the slow stage's own band, the top's shape, the bass's knock and blow), each neutral at its default; model 1, every earlier voicing and every other unit unchanged — no golden hash moved, model 2's own pin re-made (the pinned phrase against candidate 17: max \|Δ\| 0.087, RMS of Δ 0.0139 = −37.2 dBFS, its RMS 0.2191 → 0.2178, −0.05 dB) |
/// | 19 | round 42, Tympanum's level law (`docs/round42/tympanum-real.md`; ADR 0124's sixth amendment; 18 is Chorda's candidate 18): model 5's tables blended two velocity layers into levels the recordings never had — measured through Pulsus, the studio kick at velocity 56 was louder than at 80 and its 100 → 127 step +0.6 dB, the 12″ tom fell 2.8 dB from 80 to 96, the jazz ride at 127 was 5.7 dB under 104 — so each table's first 80 ms now follow a law (`pulsus_measured_law.rs`): the studio kit's DRSKit's own (as Tympanum's recorded path plays it), the jazz kit's its own made monotone (rising at least 0.1 dB a velocity unit), every hardest hit where the calibration put it; and the jazz kit's 10″ and 12″ toms (table 22) lose the stick burst no other drum had, which made their first 3 ms 0.4–10 kHz from take to take (`BURST`); only Tympanum's modelled kits move (Pulsus never plays model 5): no golden hash holds them. At the integration (unshipped, so the row carries it): a model 6 kick's or tom's stroke starts its bands on the measured noise draw (`FRESH_NOISE`: a re-struck tom had come out 2.6 dB under its fresh self) and a `model` 2 layer's stick burst is at least every softer layer's (the jazz ride's 127 fell under its 112); the cymbals' re-strike bloom back for model 6's drums — no golden moved (`cantus-engine` 1 522 green). |
/// | 20 | round 42, Arcus's classical sound (`docs/round42/arcus-classical.md`; ADR 0166): the player's stroke shape — the bow's speed and the dynamic it is read at rising from silence, sagging, breathing and tapering after the key, the bow lifted moving; the vibrato's way back into a note inside a phrase; the player's intonation in a passage (a seeded error corrected as heard, a semitone's tendency; never a note from silence); model 2's string — the free ring after the lift at the family's pluck T60, the pluck's DC blocker at 1/1024 of its fundamental (its partials 3–4 cents flat before) and its contact with the period, the violin's and the viola's corner with the force, the viola's and the cello's vibrato × 0.8; the upper strings' pitch table measured again with the player on; a fiddler's bow (`bow.pair`) keeps its own player (the shuffle, a soft fast change, a late vibrato). Arcus only (unshipped), every other unit unchanged — no golden hash moved, `upper_tests::LOWER_HASHES` and `PASS6_HASHES` re-made (the size in the round's doc) |
/// | 21 | round 43: **Exemplar's plucked strings were out of tune**, and the owner heard it — *"en Exemplar la guitarra suena desafinada… el A4 se escucha como una nota doble pero una desafinada"* (the *Paper Lanterns* demo, `smp.preset.nylon`). The built-in plucks are Karplus–Strong rings whose period the code took as `n + 0.5` samples; it is **`n − 0.5`** — the ring is read before it is written and the two-tap average takes the older of the two, so the half sample comes off the delay instead of being added to it. That sign went into `tune_ct`, the correction the engine applies, so each plucked zone played **sharp by its own error: +2.6, +10.3 and +41.2 cents**, and in a key crossfade two zones of one preset beat against each other — at A4 the nylon's zones stood **30.9 cents apart, eight beats a second**, which is the double note he heard, and why at A4 and not elsewhere (the other crossfade is 7.7 cents). Now the ring is chosen to put its period nearest the pitch asked for (675, 169 and 43 samples, each one longer than before, so each is a slightly different string) and the correction is the one that period asks for: −0.653, +0.632 and −14.712 cents. **Rendered and measured, both zones sound A4 to −0.2 cents and 0.0 cents apart** (`a4-antes.wav` / `a4-despues.wav`, by hand). `n − 0.5` is verified three ways — a sweep over six ring lengths and two seeds to 0.02 cents, the rendered A4 back through its own ratio to 0.11 cents, and the rendered test that ships. Five factory presets had it: nylon, harp, lofi_nylon, latin_guitar, showcase. No golden hash moved (none holds Exemplar's plucks: `null_tests` 7, `inst_pulsus` 26, `send_tap` 7 green), and the row carries the change because the numbers the crate renders moved |
/// | 22 | round 43, Arcus fixed for beta.19 (`docs/round43/arcus-fix.md`; ADR 0157's r43:arcus-fix amendment): **its level** — each instrument's output lifted by its plain factory preset's `gain` (`arcus::tables::LIFT_*_DB`: the cello and the bass +8, the violin +5.9, the viola +4.4 dB — round 42's plain presets') and every preset's `gain` lowered by it, so a new Arcus at `gain` 0 plays at one level in music whichever instrument and the cello at its defaults sits at the instruments' reference (−19.3 LUFS on the staging triad, 8.6 LU under it before) and the presets inside the browser's windows (net: the violin's bowed −1.1 … −1.4 dB, the bass's bowed +2.9 … +4.8, eleven others −2.3 … +0.6, fourteen unchanged); a gain stage alone — `upper_tests::the_lift_is_a_gain_and_nothing_else` measures each pinned render exactly the lift over itself at `gain` −lift (+8.0000 dB), the largest difference under 1e-7 of its peak; **its rest** — a choke of a note held under a slur lets it go (a cello bowed on for ever after one), and a rested Arcus renews its voices, allocator and stages before its next note (`arcus_tests_rest.rs`: the next notes are a new instance's to the bit; before, a pizzicato re-pluck differed by about 1e-6 of its level) — no render that never rests moved. Arcus only (unshipped), every other unit unchanged — no golden hash moved, `upper_tests::LOWER_HASHES` and `PASS6_HASHES` re-made for the lift |
/// | 23 | round 44, Chorda's candidate 19 (`docs/round44/chorda-c19.md`; ADR 0098's ninth amendment; a real piano's dynamic law measured, `docs/round44/piano-dynamic-law.md`): two grands at three microphone positions open about two decibels of top for every decibel of body (the slope of the band over 2 kHz against the band under it across a note's velocity ladder, 2.4–3.4 from C2 to C4) and candidate 18 opened one (1.81–2.20), 13–18 dB too bright at C4 twenty decibels under its own ff at the same loudness. Chorda's model 2 ships the soft and mezzo strokes' felt softer from A0 to E4 (`felt_soft` 0.5, faded to none by E5 and from velocity 115: the hardest stroke's balance unchanged to a tenth of a decibel; 0.2 went further and took the bass's mf floor between its partials 9–16 dB under the grands), the slowest hammer faster so the dynamic range stays a piano's (`vmin` 1.4: every note's ladder inside the grands' own, a pp darker at the same velocity at C2, C3 and C4; at 1.9 a pp at C4 came out brighter), and the top octave as it was (`vmin_treble` takes back what `vmin` added from C7 up); the law C2 2.51, C3 2.43, C4 2.00, C5 2.00, C6 1.60, the balance at a matched loudness 5.74 → 2.87 dB RMS outside the grands' span over C2–C6 with no note further out; the one regression, the bass's mf floor between its partials 1.22 → 1.84 (`chorda::voicing::c19` over candidate 18, [`chorda::voicing::Voicing::c18`], pinned); model 1, every earlier voicing and every other unit unchanged — no golden hash moved, model 2's own pin re-made (the pinned phrase against candidate 18: max \|Δ\| 0.024, RMS of Δ 0.0058 = −44.7 dBFS, its RMS 0.2178 → 0.2197, +0.08 dB) |
/// | 24 | round 44, Chorda's candidate 19 **at candidate 18's level** (`docs/round44/chorda-c19.md`, *The level*; ADR 0098's ninth amendment): 23's faster slowest hammer lifted the soft and mezzo strokes, and Chorda's factory presets came out 0.6–1.1 dB louder on the browser's phrase (mean +0.77; `tests/preset_render.rs` failed on Linux with twenty-one of them past their window's +2 LU — a Windows run had passed on a test binary cargo had not rebuilt, which still held candidate 18). Model 2's output trimmed by that mean, 0.03995 → 0.036561 (−0.77 dB, in `chorda::voicing::c19::SPEC`): a gain after the strings, so the law, every balance and the owner's blind test (every clip at one loudness, his word 2026-12-04: it ships) are unchanged, and against candidate 18 at this level the hardest stroke is still candidate 18's to the bit and the top octave its own (`chorda_tests_law.rs`). Model 2 only, 23 never shipped; model 2's pin re-made (the pinned phrase against candidate 18: max \|Δ\| 0.079, RMS of Δ 0.0175 = −35.1 dBFS, its RMS 0.2178 → 0.2010, −0.69 dB; against 23, −0.77 dB exactly) |
/// | 25 | round 45, Tympanum's model 7 (`docs/round45/tympanum.md`; ADR 0173): **model 7 is pinned by a golden** for the first time — its five struck drums each alone (three strokes at three velocities, each into the last one's ring), each baked (ADR 0169: both layers, between them, the takes coming round) and all five together hearing each other (`pulsus_struck_golden_tests.rs`), and the studio kit's groove through a `Unit` at `model` 1, 2 and 3 (`tympanum_tests.rs`), every render at two block sizes that must agree to the bit before it is hashed. **No sample moved at the pinning**: the struck voice is the one beta.19 and beta.20 shipped (`git diff 4ab2c5dec -- crates/cantus-dsp/src/pulsus*.rs` is empty; `tools/tympanum-phys/golden_delta.py` on the dumps reads *same bits*). **Then the struck ride** (ADR 0174): under model 7 the ride's table is a struck plate — its bow, bell and edge as three drives of one plate, the stroke a force on the recorded ride's level law and a Hertz contact's colour, two lanes so a pair hears it broad and a mono microphone hears it at all; the unit's groove at model 3 against the pinned one: max \|Δ\| 0.63, RMS of Δ −23.8 dBFS, its RMS +0.55 dB; the five drums' own goldens the same bits. Model 7 (Tympanum's `model` 3, experimental and opt-in) only; models 1 and 2 (the recorded tables, every new Tympanum) and every other unit unchanged — no golden hash moved r45:tympanum |
/// | 26 | round 51, **Halitus**, the saxophone (`docs/round51/sax.md`; ADR 0193): a new unit, the port of `modal_sax.py` v15 — the reed loop at 96 kHz on the bore's modes (summed in four lanes: the reference's order agrees to 2.0e-13, the shipped one to the test's 1e-9), radiated through the bell's 8 192-tap FIR, the reference's player, the register guard (a breath dip to 0.7, at most twice a note), the tuning table held on 16 seeds. **Pinned by a golden from its first version** (`halitus_golden_tests.rs`: an alto phrase at 48 kHz and a tenor line with vibrato, «Aire» and a breath controller at 44.1 kHz, each at two block sizes that agree to the bit). Every other unit unchanged — no other golden hash moved. Re-blessed once in the round, before shipping, for the voice's cost (a mono path in Aula's convolver, the decimator folded as a half-band, one `exp2` a shelf): the six listening notes moved by at most −133.8 dB re their peak, Aula's own bits unchanged |
/// | 27 | round 51, **Halitus's rounds 4 and 5** (`docs/round51/sax.md`; ADR 0193, amended): the port moves from `modal_sax.py` v15 to v27, one change for both rounds. Round 4 (v16–v20): the shimmer stage removed, the jitter halved, the alto's loud turbulence trimmed by register, the breath's and the pitch's wander low-passed at 3 Hz, **the tongue's push on the reed's forcing** (a new term in the loop, 0 at mf and under) and the low alto's accent, v19's calibration, a 0.15 Hz drift on the breath. Round 5 (v21–v27): per-note tables (the soft second register's breath, the turbulence with the jitter following it down, the lip leak beside the note, the wanders and **the colour's own wander**), the held note's sag (−0.28 dB/s about onset + 1.25 s), **the bore voiced by v25's constants fitted to the free takes alone** (`halitus_unsw.rs`, the UNSW-derived numbers and the fallback source removed; one tuning table) and the anechoic takes' release (v27). The loop still equals the Python within 1e-9 on v25's voicing with the push fed in; the breath table re-tuned on 16 seeds. Both goldens moved completely, as new noises and terms must (`CANTUS_GOLDEN_DUMP` against `DSP_VERSION` 26's dumps: the alto phrase's RMS −15.9 → −14.3 dBFS, the difference's RMS +3.1 dB re the old; the tenor line's −15.6 → −15.1 dBFS, the difference −3.2 dB re the old); the listener's readings of the seven listening clips are in the report. Halitus only — every other unit unchanged, no other golden hash moved |
/// | 28 | round 51, **Halitus's round 6** (`docs/round51/sax.md`, *Round 6*; ADR 0193, amended): what the owner's blind test and the listener still caught. **The sag on the level's breath only** — v24's −0.28 dB/s rode the colour's law too and darkened the held note −0.56 dB/s where 99 TinySOL alto and 46 VCSL tenor takes darken −0.16 and −0.11, so the long clips began 2–5 dB over their middle (listening clip 02's attack peak, median of four seeds, 5.54 → 4.18 dB re its steady part; 05's 5.17 → 4.07); **the tongue's push on the lowest notes at every dynamic** (`data::LOW_PUSH`: 2.0 to alto C♯3 and tenor C3, gone by alto E3 and tenor D3 — those notes swelled in 280–840 ms at pp–mf where SaxTimbre's soft takes rise in 62–162; the tenor's B♭2 left its register on seed 8 at pp and mf); **the breath table re-tuned** with the scaled bore's lower mode searched for the top notes — all 320 entries hold on 16 seeds (round 5: 17 failed), 19 on a neighbour dynamic's breath. The 16-seed hold on the core ladder 2 jumps in 576 → 0. Both goldens moved (`CANTUS_GOLDEN_DUMP` against 27's dumps: the alto phrase's RMS −14.3 → −14.5 dBFS, max \|Δ\| 0.094, the difference's RMS −40.1 dBFS = −25.8 dB re the phrase; the tenor line's −15.14 → −15.17 dBFS, max \|Δ\| 0.027, the difference −47.2 dBFS = −32.0 dB re the line). Halitus only — every other unit unchanged, no other golden hash moved |
/// | 29 | round 51, **Halitus's round 7** (`docs/round51/sax.md`, *Round 7*; ADR 0193, amended): the port moves to `modal_sax.py` v31 (winds/w0's round 7). **The colour follows 0.4 of the held breath's slow course** (v29): the colour's breath is the level's with its wander and drift scaled by `data::COLOUR_HOLD` about 1, the attack, the accent and the release keeping the whole law; following all of it the held note's brightness moved 1.18 dB a dB of level (r 0.81) where 99 TinySOL alto takes move 0.57 (r 0.48), 124 Weresax alto 0.51 and 46 VCSL tenor −0.41 — now 0.61 (r 0.47; the ladder's 24 notes × 4 seeds, sag off), and listening clip 05's slow attack on seed 0 (340 ms) is gone. **v24's colour wander turns about the cross-power octave** (the tuner's `held_terms`): the tuning table's levels and pivots measured again (`refinish_halitus.py`: levels +0.35 dB median, −0.51 to +1.55; pivots +0.07 octave median), every note at the same loudness. **Tenor C3 and E3 f/ff get their own leak points** (v31: −35/−37 and −44/−45 dB, fitted to one VCSL take each; they read 6–10 dB under them at 0.2–2 kHz). v30 (the reference's drift drawn stationary) moves nothing here: the engine's drift always was. Both goldens moved (`CANTUS_GOLDEN_DUMP` against 28's dumps: the alto phrase −14.50 → −13.77 dBFS RMS, the difference −20.9 dB re it; the tenor line −15.17 → −14.59 dBFS, −21.6 dB). Halitus only — every other unit unchanged, no other golden hash moved |
/// | 30 | round 51, **Halitus's round 8** (`docs/round51/sax.md`, *Round 8*; ADR 0193, amended): the port moves to `modal_sax.py` v35 (winds/w0's round 8). **The register vent gets its losses** (v32, Keefe's open hole: the chimney walls' and the edge's resistance; it had the radiation's alone, ~1/35 of them) and **the neck's vent** takes over from written A5 up (v33: 2 cm under the tenor's top, 3 cm the alto's): the second register's lower mode 3–9 dB down, tenor G♯4–B♭4's margin over it +4.3/+0.2 → +9.2/+8.7 dB (a real tenor's +4.9/+6.2), the first register to the bit; the table tuned again over alto 65–80 and tenor 60–75 on 16 seeds borrows 6 entries where it borrowed 19 (tenor 66–69 at their own breath), tenor E♭5 p/pp hold on 14 and 9 of 16. **The breath settles after the tongue, on the level only** (v34, `data::SETTLE`: mf −2 dB over 90 ms, f/ff 0.06 over 80): the mf onset's level at 50–100 ms +0.1 → −0.3 dB re the held note (takes −0.8), the 2 ms attack peak 2.3 → 1.7 dB (takes 1.4). **The tongue's push at every dynamic**, the alto's low accent at mf, v22's turbulence where the vents moved the air (alto 73/78, tenor 70) and alto A♭3 mf's hiss (v35): the reference's battery 32 → 22 gate failures on 2 seeds. Both goldens moved (`CANTUS_GOLDEN_DUMP` against 29's dumps: the alto phrase −13.77 → −13.77 dBFS RMS, the difference −9.7 dB re it; the tenor line −14.59 → −14.53 dBFS, its tongued attacks decorrelating it, +4.1 dB). A note on a voice that rested starts its radiation convolver's block grid at the stream's start, as a new unit's (the at-rest twin differed by an ulp; no golden moved by it). Halitus only — every other unit unchanged, no other golden hash moved |
/// | 31 | round 51, **Halitus's round 9** (`docs/round51/sax.md`, *Round 9*; ADR 0193, amended): the port moves to `modal_sax.py` v36 (winds/w0's round 9). **The onset's colour at mf**: the takes' mf onsets are 4 / 2.5 / 1 dB darker than their held note at 25-50 / 50-100 / 100-200 ms and the loop, at full beating from 25 ms, cannot carry it (a 3-6 % mouth-pressure dip moved its brightness under 0.1 dB); the tilt −3 e^(−t/80 ms) dB an octave from the tongue's release (`data::ONSET_COLOUR`, `Tick::oc`), turned about the note's power octave like v24's wander: the reference's mf gap to the takes +4.0 / +2.5 / +1.1 → +0.7 / +0.2 / +0.4 dB, its attack peak 1.7 → 1.6 dB (takes 1.4). **The alto's pp swell**: v34's settle per instrument, the alto's pp 0.75 over 100 ms (its takes come in 6-13 dB under the held level at 25-50 ms; the tenor's at it): listening clip 03's peak 2.51 → 1.08 dB re steady in the reference. Both goldens moved (`CANTUS_GOLDEN_DUMP` against 30's dumps: the alto phrase −13.77 → −13.80 dBFS RMS, the difference −28.7 dB re it; the tenor line −14.53 → −14.53 dBFS, −47.7 dB). Halitus only — every other unit unchanged, no other golden hash moved |
/// | 32 | round 51, **Halitus's round 10** (`docs/round51/sax.md`, *Round 10*; ADR 0193, amended): the port moves to `modal_sax.py` v37 (winds/w0's round 10). **The colour law's smoothing critically damped** (`data::LAW_CRIT`, `noise::Biquad::crit`/`law`): v7's 8 Hz Butterworth, run forward and back, overshot a step by 3.2 % about 80 ms after the tongue's release, so every attack brightened about 0.3 dB an octave over its held colour at 50-150 ms, a filter's ring and not a breath; two real poles at 8 Hz / √(√2 − 1) keep −3 dB at 8 Hz and never overshoot (the attack's, the accent's and the release's breath tables and the held breath's causal pair alike). The reference's onset brightness over its held note, model minus takes at 25-50 / 50-100 / 100-200 ms: ff −0.2 / +1.4 / +0.5 → −0.7 / +0.8 / +0.5 dB, pp −0.2 / +1.7 / +1.9 → −0.0 / +1.2 / +1.9; per cell the alto ff's mean gap 1.60 → 1.28 dB. Both goldens moved (`CANTUS_GOLDEN_DUMP` against 31's dumps: the alto phrase −13.80 → −13.83 dBFS RMS, max |Δ| 0.113, the difference −31.4 dB re it; the tenor line −14.53 → −14.53 dBFS, max |Δ| 0.019, −45.4 dB). Halitus only — every other unit unchanged, no other golden hash moved |
/// | 33 | round 51, **Halitus's round 11** (`docs/round51/sax.md`, *Round 11*; ADR 0193, amended): the port moves to `modal_sax.py` v39 (winds/w0's round 11; v38's firmer breath at tenor B♭2 withdrawn — it held in the reference only through its per-render search and sat a near-octave reed there, odd harmonics 3-8 dB under the even where the takes' are −0.7 to +7.2 dB over them; the engine and the reference agree there to 1e-12 on the same inputs). **The mf note blooms, then relaxes** (`data::BLOOM`, `Articulation::bloom`): the takes' held mf note is +0.7-1.5 dB louder and +0.9-1.8 dB brighter than at 1.5-2.4 s for about a second, gone by ~1.8 s, and the model was flat; a raised-cosine fall from t1 to t2 after the tongue's release on the breath's level (tenor +7 %) and its colour (both +8 %), the loop untouched. The engine's mf course against the takes on held-out notes (mean |error| level / brightness, dB): alto 0.18 / 0.83 → 0.21 / 0.37, tenor 0.89 / 1.25 → 0.15 / 0.25; the Rust battery 39 → 29 gate failures on 33 cells × 4 seeds (tenor 46 mf's slow attack and 50/60 mf's blunt peak gone, nothing new). Both goldens moved (`CANTUS_GOLDEN_DUMP` against 32's dumps: the alto phrase −13.83 → −13.81 dBFS RMS, max |Δ| 0.042, the difference −30.4 dB re it; the tenor line −14.53 → −14.40 dBFS, max |Δ| 0.074, −25.5 dB); the bloom table at zero renders 32's hashes to the bit. Halitus only — every other unit unchanged, no other golden hash moved |
/// | 34 | round 51, **Halitus's round 12** (`docs/round51/sax.md`, *Round 12*; ADR 0193, amended): the port moves to `modal_sax.py` v40 (winds/w0's round 12). **Tenor B♭2 f and ff play their fundamental**: the octave check (odd partials over −15 dB re even) had passed a near-octave reed there (−7.5 to −4.1 dB, its GRAIN), where its 15 takes read −0.7 to +7.2; v40's floor per note (`modal_sax.PARITY_FLOOR`, B♭2 −3 dB) is read by the tuner and G8, and the table's B♭2 f and ff were tuned again on 16 seeds (×1.03 → ×0.94, ×1.00 → ×0.91: +5.3 to +7.1 dB). **A start never blends two registers of the bore** (`voice::by_dynamic_start`): tenor E♭5 mf plays the note's own mode (scale 0.98) and f the scaled bore's lower mode (1.71), and every velocity between them sounded 2–4 semitones off; a start between two dynamics whose scales differ by over 5 % now takes the nearer one whole, its level on the loudness law, every other place to the bit. The engine's battery 29 → 26 gate failures on 33 cells × 4 seeds (B♭2 ff's GRAIN gone; its rise 64–78 → 84–266 ms, the fundamental's slow start), G8 59 → 60 of 60. Neither golden moved (neither phrase plays these notes); the seven listening clips are DSP 33's to the byte. Halitus only — every other unit unchanged, no other golden hash moved |
/// | 35 | round 51, **Halitus's round 13** (`docs/round51/sax.md`, *Round 13*; ADR 0193, amended): the port moves to `modal_sax.py` v41 (winds/w0's round 13). **The bottom octave's colour**: the tenor's calibration curve was +10 to +13 dB at 112 Hz and +6 to +7 at 141 Hz, points that reach only tenor 44–53's fundamentals, fitted on renders that played those notes in the octave or a near-octave reed (MODELLING M73); since `DSP_VERSION` 34 they play their fundamental and the curve lifted it to −1 to −4 dB re the whole against the takes' −10 to −17. v41 holds the tenor's curve at its 178 Hz value below 178 Hz (`data::TENOR_EQ`, pooled and per class; no number fitted), moves the tenor's turbulence at 44–54 (`noise_db`) down by the level the loudness law then adds, and the table's tenor 44–53 levels and pivots are measured again (+0.7 to +6.5 dB). The fundamental's share at tenor 44 / 46 soft, mid, loud: −6 / −10 / −13 and −9 / −11 / −15 dB (takes −14 / −14 / −15 and −14 / −12 / −16); the engine's battery 26 → 26 gate failures on 33 cells × 4 seeds, G8 60 of 60. The tenor's golden moved (`CANTUS_GOLDEN_DUMP` against 34's dumps: the line −14.40 → −14.32 dBFS, max |Δ| 0.121, the difference −13.5 dB re the old); the alto's did not. Halitus only — every other unit unchanged, no other golden hash moved |
/// | 36 | round 51, **Halitus's round 15** (`docs/round51/sax.md`, *Round 15*; ADR 0193, amended): the port moves to `modal_sax.py` v47 (winds/w0's round 15). **Each note's reed under the lip and the flow its own motion displaces** (`NoteData::reed`, `Reed::set_reed`): v1-v46 played every note on one reed (2 kHz, q_r 0.6) and no reed flow; the reed's resonance now rises from 1.53 kHz at the bottom note to 1.78 kHz at the top as a published tenor reed's does under a lip loaded 250 to 1000 g (Tonetti & Piana 2025, CC BY 3.0), its damping twice that foam lip's (q_r 0.22-0.31), and its motion displaces −τ dx/dt (the equivalent volume 0.085 × the missing apex at 250 g, smaller as the reed stiffens; none while the reed is on the lay or the tongue holds it), fitted to the takes; the loop still equals the Python within 1e-9. **v46's calibration** fitted on it (the tenor's curve held flat under 178 Hz as v41's, the alto's change held under 224 Hz) and **v47's palm-key breath** (tenor B♭4-C5 mf +0.02/+0.06/+0.04: at the class's breath B♭4 played its bore's lower mode). The table tuned again (320 entries on 6 seeds, B♭4 pp/p on 16; 9 on a neighbour's breath); G8 60 of 60, the engine's battery 26 → 20 gate failures on 33 cells × 4 seeds (both builds), the CPU ratio to the cello median 1.18 (35: 1.19). Both goldens moved (`CANTUS_GOLDEN_DUMP` against 35's dumps: the alto phrase −13.81 → −13.67 dBFS RMS, max \|Δ\| 0.985, the difference +2.4 dB re the old; the tenor line −14.32 → −14.96 dBFS, max \|Δ\| 1.067, −2.6 dB), the loop's noise taking another course. Halitus only — every other unit unchanged, no other golden hash moved |
pub const DSP_VERSION: u32 = 36;

pub use aequalis::{Aequalis, BandSettings, EqShape, Placement};
pub use click::Click;
pub use comprimo::{CompMeter, CompSettings, Comprimo, Listen, Style};
pub use delay::{DelaySettings, StereoDelay};
pub use env::{Adsr, Stage};
pub use eq::{BandShape, Biquad, ChannelEq};
pub use filter::{FilterMode, Svf};
pub use firmus::{Firmus, FirmusSettings, MAX_VOICES};
pub use osc::{PolyBlepOsc, Wave};
pub use pulsus::{DrumVoice, PadSettings, Pulsus, SampleRef, MAX_DRUM_VOICES, MAX_PADS};
pub use reverb::{Reverb, ReverbSettings};
pub use smoother::Smoother;
pub use spectrum::SpectrumAnalyser;

/// The crate's tests that time something take turns (docs/RELEASING.md L3): beta.16's
/// release run failed on Linux with Chorda's model 2 timed 2.13 times model 1 while the
/// other timing tests of the binary ran beside it. Each takes this first.
#[cfg(test)]
pub(crate) fn timing_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the timing tests compare with: a fixed loop of plain DSP timed beside them (L3).
#[cfg(test)]
pub(crate) mod timing_reference;
