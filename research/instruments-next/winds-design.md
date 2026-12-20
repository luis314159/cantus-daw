# Winds: a design study for the modelled woodwinds and brass

*2026-12-09. The owner chose the order to the orchestra (BACKLOG "2. Winds: woodwinds and
brass", the note of 2026-12-09): Arcus's sections first, this study while they are built, then
the winds' engine with the **saxophone family first** (the owner, 2026-11-25), the other
woodwinds next and brass last. This file is the study behind that engine. It covers the
physics of each exciter and bore, the published models, the products and their patents, the
references Cantus may judge against, the judge and the gates, a design mapped onto what
Cantus already has, and a phased plan. It writes no code.*

It builds on these files and does not repeat them:

- `docs/MODELLING.md`: the rules M1–M37 and the gates G1–G7;
- `research/cymbals-model7/next-plan.md`: the judge first, analysis by synthesis, better
  references; the gate as "16 trials, at most 10 right";
- `research/instruments-next/strings-sections-design.md`: the player identity, the stage and
  divisi (its §4), which the winds plug into (§6.5 here);
- ADR 0157 (Arcus), ADR 0160 (the sound lab), ADR 0162 (Arcus's player), ADR 0170 (the
  adaptive piano roll and the playing profile), ADR 0171 (techniques as open ids), ADR 0124
  (Tympanum's paths and mics), ADR 0123 (named outputs), ADR 0038 (voices on the pool's
  lanes), ADR 0042 (the content licences), ADR 0047 (MPL engine crates).

## How to read the labels

The labels are the strings study's, with one added for patents:

| Label | Meaning |
|---|---|
| **[M]** | The product's manual, support documentation or a dataset's official licence page |
| **[R]** | An independent review (the outlet and author are named) |
| **[V]** | The vendor's product page: a claim, not a measurement |
| **[L]** | Published literature: the full text, or the abstract where it says so |
| **[P]** | A patent record (Google Patents, USPTO, Espacenet) |
| **[I]** | My inference: reasoning from the sources, not a source |
| **NV** | Could not be verified today: a secondary citation, a search snippet, or memory |

Sources are listed with URLs in §9. No audio and no dataset was downloaded. Pages and
abstracts were read as text. **No PDF could be read as text today**, so most [L] items rest on
HTML pages, abstracts, author pages and course notes, not on the full papers. That is a real
limit on this study and is said again in §8.

**Refused and not bypassed:**

- hal.archives-ouvertes.fr (bot protection), so every HAL-only paper is NV;
- acta-acustica.edpsciences.org (403);
- research-portal.st-andrews.ac.uk (403), quod.lib.umich.edu, the ICMC archive (403);
- pubmed (cookies), scilit.com (bot protection), Springer and JASA's publisher pages
  (redirected to a login, not followed);
- news.stanford.edu (403), sweetwater.com (403), native-instruments.com (429);
- upf.edu's Good-sounds page (403), the CSUC dataverse (access denied),
  grfia.dlsi.ua.es (connection reset).

**Legal note.** Nothing here is legal advice. The patent statuses in §3.3 come from public
records and term arithmetic. A patent professional should confirm anything this file marks
live, or any expiry it relies on, before a wind ships.

---

## 0. The short version

### 0.1 Key findings

1. **The saxophone is where models have failed, and it is the one we start with.**
   - Arturia Brass's IRCAM model gave "uncannily realistic" trumpets and saxophones "lacking
     in credibility" [R SOS 2006]. WIVI's brass was "good", its woodwinds "less convincing"
     [R Computer Music 2009]. A reviewer of SWAM calls saxes "usually a dead giveaway" [R
     Synth and Software 2025].
   - SWAM, the bar, is **not a pure model on its woodwinds**: reviewers say its woodwinds use
     samples (phase-synchronous sample morphing) while its solo brass is a pure model [R Synth
     and Software 2025; R SonicScoop 2020]. A pure modelled saxophone that passes a blind test
     would be new [I].
2. **What makes a saxophone a saxophone is known, and every piece of it is a model's job.**
   - The mouthpiece stands in for the cone's missing apex; without that volume the register
     interval stretches past an octave [L Wolfe, UNSW].
   - A truncated cone's resonances are inharmonic, and its lowest resonance is weak, which is
     why low notes are hard to play softly [L Scavone, MUMT 618; L UNSW].
   - At loud dynamics the reed **closes for part of each cycle**; the flow clips and the high
     harmonics rise much faster than the fundamental [L UNSW].
   - The open tone holes cut off near 800 Hz on a tenor and 1.3 kHz on a soprano, the bell
     near 1.8 and 2.6 kHz [L UNSW].
   - **Altissimo, bends and multiphonics are played with the vocal tract**: professionals tune
     a strong tract resonance just above the note; amateurs do not and cannot play altissimo
     (Chen, Smith & Wolfe, *Science* 2008; JASA 2011) [L abstract].
3. **Noise must be part of the oscillation, not added on top.** Gaussian noise added to a
   synthetic tone did not fuse; noise that modulates the reed or jet nonlinearity in step with
   the period did (Chafe, US 5,508,473, lapsed) [P]. Phase-randomised fluctuations of a
   flute's harmonics were indistinguishable from the original, filtered-noise ones were not,
   and fluctuations above 13 Hz changed preference (Nishimura et al. 2001) [L abstract].
4. **Brass sounds "brassy" because its waves steepen into shocks at fortissimo.**
   - A trombone crescendo raised the fundamental 8 dB and the 9th harmonic and above more than
     45 dB [L UNSW].
   - Shock waves form in trumpets and trombones at ff (Hirschberg et al. 1996) and their
     strength follows a "brassiness" parameter computed from the bore (Myers et al. 2012) NV.
   - Nonlinear propagation "strongly affects timbre" and also the playing frequency and the
     envelopes (Berjamin et al. 2017) [L abstract].
   - Brass is last for a good reason: its realism needs a nonlinear bore, not a linear one
     with a filter [I].
5. **The core methods are free to use.** The Stanford waveguide patents and the Yamaha
   VL-era wind patents (reed, conical bore from two delay lines, jet delay and edge tone,
   breath noise, brass) all expired between 2008 and 2013 [P]. The CNRS digital-impedance
   clarinet patent (US 7,534,953) expired in July 2025 [P]. STK is MIT-licensed and may be
   ported into the MPL crates with its notice [L licence file].
   - **One live patent sits near the design**: Casio's US 10,347,222 (to 2037) claims breath
     pressure from a sensor driving a mass-on-a-spring model whose output becomes the blowing
     pressure [P]. Cantus's breath smoothing should be a plain one-pole or slew, and counsel
     should read the claim before ship [I].
   - Yamaha's coupled reed-and-lip model, US 7,872,190, lapsed for fees, but its European
     counterpart EP 2 079 080 runs to 2029 and its national validations were not checked [P].
6. **The references are thin where the saxophone needs them most** (§4).
   - Shippable: VCSL's tenor (CC0; vibrato, non-vibrato, staccato), MTG's Good-sounds packs on
     Freesound for all four saxophones (CC BY 3.0; notes and **scales**), Karoryfer's Bear Sax
     (CC0, baritone, with **subtone and growl**) and Weresax (CC0, alto), TinySOL's alto
     (CC BY 4.0; five dynamics) [M].
   - Measure only: Iowa MIS alto and soprano (**anechoic**, pp/mf/ff, vibrato and not; terms
     "without restrictions" but no named licence), the TU Berlin directivity database (alto
     and tenor, 32 mics, CC BY-SA), UNSW's saxophone impedances (copyright) [M].
   - Missing under an open licence: **real legato phrases**, an anechoic tenor or baritone,
     tenor growl and subtone, altissimo, bends and falls, and multiphonics [M; I].
   - Filosax (24 h of jazz tenor) is out: non-commercial research only, by one named person
     [M].
7. **The judge must ask the right question.** Two real saxophones are told apart in a
   same-or-different ABX too. The test that the BACKLOG means, "the owner cannot pick ours",
   is an **identification** test: which of two is the model, over a pool of references played
   by different players on different horns [I]. §5.1 builds the judge and the gate on that.
8. **The judge needs owner answers that do not yet exist for winds.** His cymbal answers
   calibrate a cymbal judge, not a wind judge. Phase W0 therefore starts with a **ladder of
   known degradations** of real saxophone notes (noise removed, vibrato frozen, the attack
   swapped, the spectrum tilted, the pitch jitter removed) and two baseline models, so his
   first blind session gives the judge its thresholds before any model is tuned [I].
9. **Most of the realism lives in the player, not the horn.** Every product review says it:
   SWAM and Sample Modeling "depend entirely on intelligent use of the volume pedal"; the VL1
   "loses much of its appeal" on velocity alone [R SOS 1994, 2009, 2012]. A keyboard player
   must get a breathing player by default: an automatic breath and phrase shape, fitted to
   references, which Arcus's player layer (ADR 0162, the stroke's shape) already does for the
   bow [I].
10. **No 2023–2026 differentiable physical wind model was found.** DDSP and MIDI-DDSP play
    winds but are not physical (no regimes, multiphonics or tract) [L]. Analysis by synthesis
    on a physical sax is therefore Cantus's own work, and fitting a self-oscillating loop by
    gradient is a known-hard problem (§8) [I].

### 0.2 The recommended design in a few lines

- **One Winds instrument** (`Ventus` is a working name only; the owner names it), its own and
  not part of Arcus, with a **Family** (saxophones, clarinets, flutes, double reeds, brass)
  and an **Instrument** choice inside it (alto, tenor, …). Presets per instrument and per
  playing character.
- **The voice is exciter → bore → radiation, with the player around it:**
  - the **player**: breath pressure, embouchure, tongue, a vocal tract of two or three
    resonances, vibrato from the jaw or the air, all from Arcus's player layer
    (identity, expression, look-ahead) [I];
  - the **exciter**: a one-mass reed with a Bernoulli flow and beating (sax, clarinet), the
    same with a staple diffuser loss (double reeds), a jet with its delay and a saturating
    drive (flute), a two-mass lip (brass);
  - the **bore**: a **modal impedance per fingering** (10–40 complex modes), computed offline
    from a measured or published bore geometry with its tone holes, interpolated across a
    slur. A waveguide "cyclone" bore (Scavone) is the fallback and the baseline;
  - the **radiation**: a per-fingering filter that splits holes from bell, then a few-band
    directivity per instrument into Tympanum's stage paths;
  - **noise inside the loop**: turbulence that modulates the reed or jet in step with the
    period, plus a separate, fitted key and pad noise;
  - for **brass**, a nonlinear propagation stage (amplitude-dependent delay or a fitted
    steepening), validated against an offline finite-difference reference.
- **The judge first** (§5.1): an auditory-model distance (ERB loudness, a modulation
  filterbank, harmonic and noise parts, the attack at full resolution, transitions) whose
  weights are fitted to the owner's blind answers.
- **Analysis by synthesis** (§5.3): a Python twin of the Rust model, fitted per reference
  note on physical parameters (bore scale, reed stiffness and opening, tract resonances, noise
  levels, radiation), generalised to held-out notes and dynamics, the Rust render held to the
  twin to a stated tolerance.
- **Sections** reuse Arcus's layer (§6.5): one instance is 1–N players, each with its seeded
  identity and **its own horn and mouthpiece variant**, seated by the stage. Winds divide by
  **parts** (1st, 2nd …) rather than desks; a big-band or norteño section is distinct players
  on distinct parts from the start.
- **The cost** [I, estimates]: a saxophone voice with tract, noise and radiation near
  **0.3–0.6 % of a core** at 48 kHz, under Arcus's cello voice (0.48–0.82 %); brass with
  nonlinear propagation and 2× oversampling near **0.8–1.5 %**. A 5-player sax section with
  its stage about **3–4 %**; 16 brass players about **15–25 %**.

### 0.3 The phased plan in one table (details in §7)

| Phase | What | Why first | Done when |
|---|---|---|---|
| **W0. The judge** | The wind references in the sound lab (§4); the degradation ladder and two baselines (STK's Saxofony, a cyclone bore); the owner's first blind session; the judge fitted to it; the listening tools | Every later phase is judged by it. The cymbals proved that a judge not calibrated on his ear tunes the wrong thing | The judge predicts his held-out answers (§5.1) |
| **W1. Saxophones** | Tenor and alto first, then soprano and baritone; the modal bore per fingering, the reed with beating, the tract, the noise in the loop, the radiation; the player layer for breath; the techniques of BACKLOG item 2; analysis by synthesis; sections of 1–5 on the stage | The owner's choice; it carries the most styles; it is where models have failed | The owner cannot pick the model from a recording above chance (16 trials, at most 10 right) on an alto ballad phrase, a tenor funk riff and a norteño line, and the gates of §5.2 pass |
| **W2. Clarinet, flute, oboe, bassoon** | The cylindrical bore and the register key; the jet; the double reed and its staple; each family's techniques | The bore and reed code is shared with W1; the jet is new | The same test per instrument, with a phrase per instrument, and its gates |
| **W3. Brass** | Lips; nonlinear propagation; valves and slides; mutes; trumpet, horn, trombone, tuba; brass sections | The hardest physics and the most CPU | The same test, with an ff passage where the brassiness must be right |
| **Later** | Sopranino, bass sax; piccolo, alto flute, cor anglais, contrabassoon, bass clarinet; the orchestra instrument over the shared stage; hybrid recorded attacks only if the ABX asks for them | Each waits on the core | — |

---

## 1. The physics, exciter by exciter, and what makes each sound real or fake

### 1.1 Single reed on a conical bore: the saxophone

**The bore and the mouthpiece.**

- A cone closed at its apex has a harmonic series of resonances, like an open cylinder of the
  same length. A saxophone is a **truncated** cone; the mouthpiece is "shorter and fatter"
  than the missing tip with about its volume, and the mouthpiece with the reed's compliance
  stands in for it. Without that volume the register interval would be wider than an octave
  [L UNSW, Wolfe].
- Any truncated cone is inharmonic: the mode ratios of a frustum depend on β = x₀/(x₀+L)
  (Ayers et al. 1985), and the cone's input inertance gives the mode structure a high-pass
  shape, so the lowest modes of a long cone are weak [L Scavone, MUMT 618 week 10]. Benade
  (1976): the truncation's effect shrinks when the cavity equals the missing volume, but only
  for the low modes [L, same].
- Low fingerings are close to 1:2:3 and the series gets less harmonic higher up; tone-hole end
  effects flatten the upper resonances. A soft reed narrows the intervals, a hard reed widens
  them [L UNSW].
- A truncated cone is equivalent to a cylinder with the mouthpiece on its side; a stepped cone
  of the right size equals a "cylindrical saxophone" (Dalmont et al. 2000; Kergomard et al.,
  Acta Acustica 2019) NV.

**The reed.**

- The saxophone plays **below** the reed's own resonance. There is a minimum and a maximum
  blowing pressure. At loud dynamics **the reed closes for part of each cycle**: the flow
  waveform clips and the higher harmonics rise much faster than the fundamental [L UNSW].
- The idealised conical reed instrument has an analogy with the bowed string (Ollivier,
  Kergomard & Dalmont 2004) NV. [I] This is why Arcus's friction loop and a beating reed share
  a structure: a memoryless nonlinearity meeting a linear resonator, McIntyre, Schumacher &
  Woodhouse's frame (§2).

**The cutoffs and the radiation.**

- Open tone holes act as a high-pass filter: about 800 Hz on a tenor and 1.3 kHz on a
  soprano. The bell cuts in near 1.8 kHz (tenor) and 2.6 kHz (soprano); above that the horn
  is a "megaphone" [L UNSW].
- The saxophone radiates from its open holes and its bell; the bell matters most for the high
  harmonics and the lowest notes [L UNSW].
- The register (octave) key weakens and detunes the lowest resonance so the next takes over;
  the saxophone's two register holes serve written D5–F♯6 [L UNSW].

**The vocal tract.**

- In the standard range the tract is not tuned consistently, and the note sits near the peak
  of reed + mouth + bore impedance [L abstract, Chen, Smith & Wolfe, JASA 129, 2011].
- In altissimo and bugling a broad tract resonance **selects** which bore peak sets the note.
  The tract also selects multiphonic components and bends the pitch well away from the bore's
  peak [L abstract, same].
- Professionals tune a strong tract resonance a little above the note in altissimo; amateurs
  do not and cannot play there. Fingering written C7 without tract tuning sounds near the
  strongest bore peak, about 200 Hz [L UNSW SaxTract pages; Chen et al., *Science* 2008].
- The tract's effect on **timbre** is much weaker for listeners than for the player (bone
  conduction) [L UNSW]. [I] So the tract is first a **pitch and regime** control (bends,
  altissimo, multiphonics, growl), and only second a colour.
- Scavone, Lefebvre & da Silva (JASA 123, 2008) measured upstream against downstream
  impedance during bends, multiphonics and bugling NV.

**Growl.** No primary acoustics paper was found. It is a voice or hum into the horn while
playing NV. [I] The model is a second pressure source in the mouth, driven by a vocal-fold
oscillator at its own pitch, meeting the reed's nonlinearity; that gives sum and difference
tones and subharmonics, which is what a growl is heard as.

**What sounds real, and what gives a model away** [I, from the physics above and §3's
reviews]:

| Real | Fake |
|---|---|
| The brightness grows much faster than the level from mf to ff, because the reed starts to beat | A filter opening with the level: the same shape at every dynamic |
| Low notes are hard to play softly: they speak late, with air, and a little unstable | A low note that starts as cleanly at pp as at ff |
| Breath noise that rides the waveform (in step with the period) | Hiss beside the tone, which the ear hears as two sources |
| A tongued attack: a few ms of reed closed, then a growth of the fundamental at a finite rate, with the upper partials after | An envelope generator's attack on a full spectrum |
| A slur: the old note's resonance decays while the new one grows, with a short noisy instant, the speed depending on the interval and on the register break | A crossfade or a pitch glide |
| Pitch that leans with the dynamic and the embouchure, held by the player | A pitch fixed to the cent at every dynamic, or a drift nobody corrects |
| A different colour per note from the fingering (cross fingerings, the throat notes, the low B♭) | One colour moved up and down the range |

### 1.2 Single reed on a cylindrical bore: the clarinet

- Below about E4 the spectrum has strong 1st and 3rd harmonics and weak 2nd and 4th. The even
  harmonics grow in the throat register, and in the clarion register (speaker key open) the
  odd–even difference almost disappears [L UNSW, after Dickens et al. 2007, Almeida et al.
  2013].
- Overblown notes are slightly flat; the 5th resonance is about a semitone flat. Mouth
  pressure is about 3 kPa; the spectrum brightens with pressure; a harder reed takes more
  pressure before the nonlinearity is strong [L UNSW].
- The regimes of the Raman model are mapped against the reed's opening and the losses
  (Taillard & Kergomard 2015) [L abstract]. Nonlinear losses at the first open hole raise the
  oscillation threshold and lower the extinction one, with hysteresis (Szwarcberg et al.
  2024) [L abstract]; Dalmont & Frappé (2007) fitted a nonlinear loss coefficient of 0.7 NV.
- **Bends and the glissando.** Partly uncovering a hole raises the impedance peaks; above the
  first register the tract's resonance rivals the bore's; bending down is much easier than up.
  The *Rhapsody in Blue* glissando combines a sliding finger and the tract (Chen, Smith &
  Wolfe, JASA 126, 2009) [L abstract; L UNSW].
- **Timbre perception.** The clarinet's timbre space correlates with attack time, spectral
  centroid and the odd/even ratio, and the odd/even ratio predicts the beating regime (Barthet
  et al., Acta Acustica 2010) NV. Clarinet timbre varies stably with the phrasing (Barthet,
  Kronland-Martinet & Ystad, DAFx 2006) [L abstract].
- **Gives it away** [I]: the even harmonics present in the chalumeau; no change of the odd/even
  balance across the register break; the throat notes as full as the rest.

### 1.3 The double reed: oboe and bassoon

- Clarinet, oboe and bassoon follow the same pressure–flow law. The double reed differs by
  **pressure recovery in its conical staple**, which acts as a diffuser (Almeida, Vergez &
  Caussé, JASA 121, 2007) [L abstract].
- An earlier simple model showed the influence of aerodynamic losses in the embouchure
  (Vergez, Almeida, Caussé & Rodet 2003) NV. Guillemain's real-time double-reed model includes
  the confined jet and was tried on a cylinder and an oboe-like bore (EURASIP JASP 2004) NV.
- Both bores are conical, so the saxophone's bore code serves them [I]. That the reed and
  staple volume stands in for the missing apex was not found in a source; it is the
  saxophone's argument applied by analogy [I].
- **Gives it away** [I]: the oboe's nasal formant missing or fixed; the bassoon's tenor
  register too clean; no reed "buzz" in the attack. SWAM's oboe was "a tad more
  synthetic-sounding" until touch, dynamics and vibrato were adjusted, and clicked on
  descending wide legato intervals [R SOS 2019].

### 1.4 The air jet: the flute

- The jet travels at 20–60 m/s; a disturbance travels along it at about half that speed, and
  the travel time must match the period. Higher notes need a faster jet and a smaller lip
  opening [L UNSW].
- The Boehm flute's tone-hole lattice cuts off a little above 2 kHz; the end correction is about
  0.6 of the radius. At pp the fundamental dominates; as the dynamic rises the fundamental
  barely changes and the upper harmonics grow [L UNSW].
- Three aeroacoustic sources: vortex shedding at the labium is the main amplitude-limiting
  nonlinearity and makes the high frequencies; the mouth's turbulence noise is "not essential"
  to the oscillation but "a key part of the tone" (Verge & Hirschberg 1996) [L abstract].
- The jet-drive model predicts the steady amplitude (Verge, Hirschberg & Caussé 1997) NV, but
  is known to predict "numerous unrealistic aeolian regimes" NV. Inharmonicity strongly shapes
  hysteresis and quasi-periodicity (Terrien, Vergez & Fabre 2013) [L abstract]. **How fast the
  pressure changes moves the regime thresholds**, and skilled players move them a lot (Terrien
  et al. 2014) [L abstract]. The tract's phase shifts the even/odd balance of a recorder
  (Auvray et al. 2015) [L abstract].
- **Vibrato** on the flute is mainly an amplitude modulation of the upper partials near 5 Hz,
  from about 10 % of breath pressure, with little change of the fundamental's pitch (Fletcher
  1975) NV.
- **Gives it away** [I]: breath noise too low (SWAM's flute "lacked breathiness until the
  breath-noise intensity was raised" [R SOS 2019]); vibrato as a pitch wobble; an attack with no
  noise "chiff" before the tone.

### 1.5 The lips: trumpet, horn, trombone and tuba

- Mouth pressure runs from under 1 kPa to about 10 kPa. The lips play near a strong bore
  resonance, usually above it, and can be lipped down further than up. The mouthpiece's
  Helmholtz "pop" lowers the high resonances; the trumpet's resonances are near 2:3:4…, and the
  pedal note has no resonance of its own [L UNSW brass].
- The bass trombone is a "megaphone" above about 700–800 Hz; mutes put formants in the 1–3
  kHz band [L UNSW].
- **Adachi–Sato's two-dimensional lip** swings and stretches; modes 1–3 can oscillate on
  either side of the resonance, mode 4 and above only below it; the lips lead the pressure in
  low modes and lag in high ones (JASA 99, 1996) [L abstract of the ATR report].
- Trumpeters do **not** tune their tract systematically; the tract's peaks are weaker than the
  bore's (Chen, Smith & Wolfe, JASA 131, 2012) [L abstract]. [I] So the brass player's tract
  can be simpler than the saxophonist's.
- **Brassiness.**
  - A trombone crescendo: the fundamental +8 dB, the 9th harmonic and above more than +45 dB
    [L UNSW, loudness page].
  - At ff the wave steepens along the bore into a shock, stronger in trumpet and trombone than
    in flugelhorn or tuba (Hirschberg et al., JASA 99, 1996) NV for the paper; cited [L] on
    UNSW's brass page.
  - The spectral enrichment rises monotonically with a brassiness parameter B computed from the
    bore profile, and the ranking matches the spectral centroid (Myers et al., JASA 131, 2012)
    NV.
  - Nonlinear propagation also changes the playing frequency, the envelopes and playability
    (Berjamin, Lombard, Vergez & Cottanceau 2017) [L abstract].
- **Gives it away** [I]: an ff that is a louder mf; a "brass" made by a filter opening; the
  attack's lip buzz missing; Arturia Brass v1 "far too synthetic" [R Computer Music 2010].

### 1.6 Tone holes and the register key

- A tone hole is a lumped load on the bore. Keefe's transmission-matrix model (a T-section of
  series and shunt impedances, with negative series inertances) converts to travelling waves;
  holes are small next to the wavelength, so low-order reflection and transmission filters
  suffice. A 2-port junction models the bore alone, a 3-port also radiates outward [L Smith,
  PASP "Tonehole modeling"; Keefe 1982 NV].
- Scavone & Cook (ISMA 1998) model a hole continuously from open to closed, and a register
  hole, in real-time C++ [L abstract]. The wave-digital tone hole handles partly open holes
  with a moving state (van Walstijn & Scavone, ICMC 2000) [L abstract].
- A tone-hole lattice fitted to a real clarinet's measured input impedances exists (Silva,
  Guillemain, Kergomard & Dalmont 2006) [L abstract].
- [I] For Cantus the holes matter three ways: they **set each fingering's impedance** (and its
  colour: cross fingerings, the low notes); they **radiate** (§1.7); and **a hole half-shaded**
  is how bends, smears and some glissandi are played. A modal bore per fingering carries the
  first; the half-hole needs a continuous interpolation between two fingerings' modes.

### 1.7 The bell's radiation and directivity

- The low-frequency end correction of an unflanged pipe is 0.6133 of its radius (Levine &
  Schwinger 1948) NV; about 0.6 for the flute [L UNSW].
- Brass radiates roughly omnidirectionally at low frequency and narrows toward the bell's axis
  above about 1 kHz NV; playing dynamics did not change brass directivity (Pätynen & Lokki
  2010) NV here, [L] in the strings study.
- The saxophone's sound comes from the open holes and the bell together; which dominates
  depends on frequency and fingering [L UNSW]. [I] A saxophone's directivity therefore
  **changes with the note**, which a fixed pattern cannot give and a microphone at 30 cm
  hears.
- The TU Berlin database measured 41 instruments, including alto and tenor sax, clarinets,
  oboes, bassoons, flutes, horns, trumpet, trombones and tuba, on a 32-microphone sphere; the
  newer release is CC BY-SA 4.0 (measure only) [M].
- [I] The horn's bell points backward: in a hall most of its sound arrives from the back
  wall. The stage of §6.5 must model that, or a horn section will sound like a trumpet one.

### 1.8 The player: breath, tongue, vibrato and the techniques

**The tongued attack** (the clarinet is the measured case):

- A machine study: the time to 200 Pa in the barrel was 77, 41 and 32 ms, shorter as the
  tongue moved faster; the reed channel opens in about 7 ms; the fundamental grows at 475 ±
  20 dB/s, almost independent of the tongue's force; the 3rd harmonic stays 12–14 dB under the
  1st during the transient (Li, Almeida, Smith & Wolfe, JASA 140, 2016) [L UNSW].
- A saliva pull of about 20 ms precedes release (Inwood et al. 2016) [L UNSW].
- Eleven clarinettists: mean attacks of 33–48 ms portato and 29–38 ms staccato, shorter at
  forte and at fast tempo; a release stopped by the tongue is shorter (Pàmies-Vilà, Hofmann &
  Chatziioannou, Front. Psychol. 2018) [L].
- A staccato stop puts the tongue on the reed, so the decay is the bore's losses alone (Li et
  al. 2016a) [L UNSW].

**Vibrato.** The literature's rates are 5.5–8 Hz; the oboe's extent is smaller at a phrase's
start and end, and its rate rises as metrical stress falls (Timmers & Desain 2000) [L]. **No
measured saxophone, clarinet or bassoon vibrato numbers were found**; a JASA abstract "Vibrato
of saxophones" exists NV. Filosax annotates per-note vibrato rate and extent but is out (§4)
[M]. The numbers must come from Cantus's own references (VCSL's vibrato set, Iowa's vibrato
notes) [I].

**The techniques the BACKLOG asks of the saxophone, and their mechanism** [I, from §1.1–§1.7]:

| Technique | Mechanism in the model |
|---|---|
| Growl | A vocal-fold oscillator as a second mouth pressure, through the reed's nonlinearity |
| Subtone | A low embouchure force, more lip damping on the reed, a soft dynamic; more noise share |
| Altissimo | Upper-register fingerings plus a tract resonance tuned just above the note |
| Bend, scoop, fall, doit | The tract and the embouchure pulling the playing frequency off the bore peak; a fall or doit also slides the fingering through half-holes |
| Ghost note | A very short, very soft tongued attack below the regime's threshold: mostly noise |
| Flutter-tongue | The breath modulated at 20–30 Hz by the tongue (no measurement found) NV |
| Key clicks, pad noise | Event noises at fingering changes, fitted from recordings, at the horn's position |
| Multiphonics | Special fingerings whose impedance has two strong peaks not in harmonic ratio, and a tract that supports both |
| Jaw vibrato | A periodic embouchure force; it moves the pitch more than the level (the opposite of the flute) |
| Slap tongue | The tongue pulling the reed onto the facing and releasing it: a percussive pressure pulse into the bore |
| Legato against tongued | A slur changes the bore with the reed running; a tongued note stops the reed first |
| Breath of a soft subtone | The turbulence share rising as the flow falls |

None of these is a sample switch in this design. They are states of the player and the
exciter, which is why a model can play them continuously where a library has a key-switch [I].

---

## 2. The published models, with a verdict for a real-time engine at 48 kHz

Every verdict in the last column is [I].

### 2.1 Waveguides and the reference frame

| Model | What it is | Verdict at 48 kHz |
|---|---|---|
| **McIntyre, Schumacher & Woodhouse**, "On the oscillations of musical instruments", JASA 74 (1983) [L citation, damtp.cam.ac.uk; content NV] | A memoryless nonlinearity (reed, jet, bow) meeting a linear resonator through its reflection function | The frame for every wind here, and the one Arcus already lives in. Not a finished voice |
| **Smith's reed–bore waveguide** (ICMC 1986; PASP "Single reed instruments") [L PASP] | The reed as a pressure-dependent nonlinear reflection coefficient (its mass neglected), driven by Δp = Pm/2 − P_bore; the embouchure an offset into the reed table; the bell a crossover near 1.5 kHz for the clarinet | Tens of operations a sample and stable with a passive loop. It sounds like a "synth clarinet" until tone holes, the register vent, noise and the tract are added. A baseline |
| **STK** (Clarinet, Saxofony, BlowHole, Brass, Flute) [L headers and LICENSE] | MIT-style licence with no patent clause. Saxofony is a "faux conical bore", a "blowed string" excited at a point; BlowHole is Scavone & Cook's 3-port hole and 2-port vent; Brass a squared, clipped 2nd-order lip | Portable into the MPL crates with its notice. **The W0 baseline and a test oracle**, never the target |
| **Scavone's thesis**, Stanford 1997, STAN-M-100 [L abstract] | Conical air columns, the saxophone mouthpiece, the tract; tone holes as shunt and series impedances in 2- and 3-port forms; two ways round the unstable junctions at taper changes | The best single map of the saxophone for a model builder. Its PDF must be read (§8) |
| **The conical-bore instability** [L Smith "Conical bores"; L MUMT 618] | Where the taper decreases, the junction's impulse response grows exponentially (Agulló); a bilinear junction filter is unstable for γ < 0 (Martínez & Agulló 1988; Välimäki 1995) | The reason a piecewise-conical waveguide saxophone is fragile. A risk for any waveguide bore with a real profile |
| **Scavone's "cyclone" and "cylindrical saxophone"** (ICMC 2002) [L MUMT 618] | Cyclone: an input cylinder of x₀/3 (the missing volume) joined to a frustum by one first-order junction; inharmonic peaks, harmonic output, "saxophone-like". Cylindrical sax: two cylinders and a shunt "register hole", γ morphing clarinet ↔ sax | The cheapest credible saxophone. Keep it as the second W0 baseline and as a fallback; it cannot carry fingering-dependent colour without more work |
| **van Walstijn & Campbell**, JASA 2003, wave-digital bores NV | Piecewise-conical sections with wave variables, avoiding the waveguide's junction limits | The principled fix inside a waveguide frame. More engineering than a modal bore |
| **Välimäki, Karjalainen & Laakso**, ICMC 1993, fractional-delay bores with finger holes NV | Fractional delays for exact hole positions | Useful if the waveguide route is taken |

### 2.2 Modal and impedance-based approaches

| Model | What it is | Verdict at 48 kHz |
|---|---|---|
| **Chaigne & Kergomard**, *Acoustics of Musical Instruments* (Springer 2016); **Fletcher & Rossing**, *The Physics of Musical Instruments* (Springer 1998) NV (books, not read today) | The reference texts for impedance, regimes and radiation | Reading for the builder, not a model to port |
| **Guillemain, Kergomard & Voinier**, "Real-time synthesis of clarinet-like instruments using digital impedance models", JASA 118 (2005) NV for the abstract | Physical variables, not wave variables; an explicit scheme; every parameter analytic in the physical controls. Its patent, US 7,534,953 (CNRS), expired in July 2025 [P] | Cheap, explicit, stable, with physical controls. The best-documented real-time clarinet |
| **Guillemain & Terroir**, DAFx 2006 [L abstract] | The above with nonlinear losses at the first open hole, and a simpler real-time version | Adds the loss that sets thresholds and hysteresis (§1.2) |
| **Silva, Debut, Kergomard, Vergez et al.**, modal formulation, arXiv 0705.2803 (2007) [L abstract]; MoReeSC NV | The bore's impedance projected on its modes; the reed a one-degree oscillator; the threshold depends on the reed's frequency and damping | **The leading candidate for the saxophone and the double reeds**: 10–40 complex modes a fingering is cheap; inharmonic conical resonances and fingering colours come with the data; a slur needs the modes interpolated |
| **Szwarcberg, Colinot, Vergez & Jousserand**, Forum Acusticum 2023 [L abstract] | Poles and residues that depend on the RMS velocity, to model nonlinear end losses in a modal bore | The way to put §1.2's nonlinear losses into the modal bore |
| **OpenWInD** (Inria: 1-D finite elements, frequency and energy-consistent time domain); Ernoult et al., "Full waveform inversion for bore reconstruction", Acta Acustica 2021 NV | Reconstructs 14 design variables from measured impedance in about a minute | **An offline tool, GPL-3.0** NV: run outside the product to make impedances and modes as data; never copied into the MPL crates (ADR 0047) |
| **TubeLab** (Rozzi & Ferroni, arXiv 2609.22468, 2026) [L abstract] | Bore inverse design by the transfer-matrix method, within 1.21 cents of finite elements | Evidence that a transfer-matrix tool, which Cantus can write itself, is accurate enough to make the modal data |

### 2.3 Lips and jets

| Model | What it is | Verdict at 48 kHz |
|---|---|---|
| **Adachi & Sato**, JASA 99 (1996) [L abstract] | A two-dimensional lip that swings and stretches | A cheap 2-DOF ODE; high lip frequencies may need 2× oversampling. The W3 lip |
| **Vergez & Rodet** (IRCAM, ICMC 2001; France Telecom EP 1 043 710, 1999) NV | A 1-D lip found crude, then a 2-D geometry; nonlinear propagation by a per-section amplitude-dependent speed, hybrid linear/nonlinear for real time. Arturia Brass descends from it [R SOS 2006] | The real-time brassiness scheme to start from. The patent, filed 1999, is past twenty years [I, arithmetic] |
| **Berjamin, Lombard, Vergez & Cottanceau**, Acta Acustica 103 (2017) [L abstract] | Finite volumes with flux limiters and a one-mass lip | Not real time. **The offline ground truth** for fitting a cheap brassiness stage |
| **Bilbao**, brass FDTD and valves (DAFx 2011; NESS) [L abstract; L NESS page]; Harrison, Bilbao & Perry (CMJ 2015/16) NV | Time-varying valves, half-valve, multiphonics; nonlinear propagation "preliminary, no stability proof" | One voice is feasible with work; a section is heavy. An offline reference for valves |
| **Jet-drive and discrete vortex** (Verge 1994/1997; Auvray, Ernoult & Fabre, JASA 136, 2014) NV; **de la Cuadra**, Stanford PhD 2005 NV | The jet's delay, a saturating drive at the labium, the resonator | Delay + nonlinearity + resonator is cheap. Guard the spurious aeolian regimes. Noise in the loop is essential (§1.4) |

### 2.4 Recent work: differentiable, neural and hybrid

- **DDSP** (Engel, Hantrakul, Gu & Roberts, 2020) [L abstract]; Magenta's Tone Transfer
  names saxophone and flute [L]. **MIDI-DDSP** (Wu et al., ICLR 2022), Apache-2.0, 13 URMP
  instruments including every wind here, with note controls for volume, its fluctuation,
  vibrato, brightness, attack and the peak's position [L].
- **"Four decades of digital waveguides"** (Tablas de Paula, Smith, Välimäki & Reiss, arXiv
  2604.12878, 2026): waveguides can now be optimised with ML and differentiable DSP [L
  abstract]; winds are not named.
- **No 2023–2026 differentiable physical wind model was found.** The nearest: reed-parameter
  estimation (Chatziioannou & van Walstijn, DAFx 2009) NV; neural ODEs for physical models
  (Zheleznov, Bilbao, Wright & King, DAFx 2025) NV; bore inversion from impedance (OpenWInD,
  TubeLab) [L].
- **Perception of real against simulated.** A trumpet study with 26 listeners found leadpipe
  differences more noticeable when played by a musician than when simulated (Fréour et al.,
  Acta Acustica 2016) NV. Listeners told real from synthetic tones only about 60 % of the time
  in Risset & Mathews (1969) NV. Many micro-fluctuations are insignificant once the envelopes
  are kept (Grey & Moorer 1977) NV, but those above 13 Hz matter for the flute (Nishimura
  2001) [L abstract].

**Verdict on the recent work** [I]:

- DDSP and MIDI-DDSP are not physical: no regimes, squeaks, multiphonics, tract or growl. They
  are not the voice.
- They are useful two ways: as a **prior for the player** (how volume, vibrato and brightness
  move inside a note and a phrase), and as **embeddings** for the judge's learned part. Their
  weights were trained on URMP, whose licence is unstated (§4): measure only, never shipped.
- Analysis by synthesis is Cantus's own work: a differentiable twin of the physical model
  (§5.3), the cymbal plan's method made for a self-oscillating instrument.

### 2.5 The choice for Cantus

- **Saxophone and double reeds: the modal impedance bore per fingering**, after Silva et al.
  and Guillemain, with the reed as a one-mass oscillator with beating, the tract as two or
  three upstream modes, the nonlinear losses by RMS-dependent poles. The modal data come from
  an offline transfer-matrix tool of Cantus's own (TubeLab's method) on measured or published
  geometries, checked against UNSW's measured impedances where they exist (measure only) [I].
- **Clarinet: the same engine on a cylindrical bore**, with Guillemain's impedance model as
  the cross-check; the register key as a fingering whose first mode is weakened and detuned
  [I].
- **Flute: a jet with its delay and a saturating drive into the same modal bore**, the noise
  in the loop [I].
- **Brass: Adachi–Sato lips into a modal bore, with a nonlinear propagation stage** after
  Vergez–Rodet, fitted to an offline finite-volume or FDTD reference (Berjamin; Bilbao) [I].
- **The waveguide cyclone and STK stay as baselines** for W0 and as the regression floor every
  later model must beat on the judge [I].
- **The decision between modal and waveguide is measured, not argued**: in W1's first step both
  are fitted by analysis by synthesis to the same tenor notes and the judge says which gets
  closer (the cymbal plan's step 2) [I].

---

## 3. The products, what reviewers praise and fault, and the patents

Three corrections to the BACKLOG's wording, found while researching:

- SWAM is "Synchronous **Waves** Acoustic Modeling" [V Audio Modeling blog; R SOS 2019].
- Sample Modeling no longer sells saxophones; its Kontakt "Sax Brothers" was discontinued in
  2018 and the saxes continue only as SWAM [R SOS 2019]. Its current line is brass and strings
  [V].
- Modartt now has a wind-like product, **Airteq** (September 2026): "Dynamic Aerophone
  Modeling" of air in pipes, flute, reed and mixture pipes, full MPE, $99, Linux LV2 [V].
  Pianoteq itself has no winds [V].

### 3.1 The products

| Product | Method | Praised | Faulted |
|---|---|---|---|
| **Audio Modeling SWAM** (saxes, clarinets, flutes, double reeds, solo brass; engine 3) | Physical and behavioural modelling with "phase-synchronous sample morphing"; **the woodwinds use samples, the solo brass is a pure model** [R Synth and Software, Batzdorf 2025; R SonicScoop, Wang 2020]. About 80 MB RAM an instance [V KVR] | Saxes "ultra-real-sounding", the soprano "utterly convincing", legato "as smooth and natural as any I've heard" [R SOS, Stewart 2019]; every solo instrument "totally credible", 50 tracks on an M1 Max at 64 samples [R Batzdorf]; brass legato "among the most natural" [R SonicScoop] | The oboe "a tad more synthetic" until tuned; clicks on descending wide legato intervals (oboe, English horn); the flute lacking breath until breath noise was raised; clarinet key noise intrusive [R SOS 2019]. "Slightly synthy" note shapes mid-phrase; EWIs send a fixed velocity; breath-controlled vibrato cannot be set up [R Batzdorf]. Brass lacks aggression, dry presets, much CC11 editing [R SonicScoop]. A CC11 controller is required and the instrument warns without one NV. MPE fixed over several releases [M release notes] |
| **PolySWAM** | Chords from solo SWAM voices | — | A capture buffer "a few milliseconds long", traded against legato detection by a knob [M] |
| **Sample Modeling** (The Trumpet, solo winds and brass, Brass v4) | Phase-aligned samples ("Harmonic Alignment"), de- and re-convolution of body resonances for vibrato and portamento, an adaptive model [V] | "Stunningly realistic", legatos "amazingly fluid", no phasing across dynamics [R SOS, Stewart 2009]; "staggeringly accurate and lifelike… they sound real", tenor lines "an unbroken continuum" [R SOS 2012] | Results "depend entirely on intelligent use of the volume pedal"; monophonic; CPU so heavy that the trombone's glissando is capped at 3 semitones; the horn thin at loud top notes; vibrato overdone becomes "a leery big-band shake" [R SOS 2009, 2012] |
| **Yamaha VL1** (1994), **VL70-m** (1996) | Virtual Acoustic synthesis: waveguide bores and nonlinear exciters | "Stunning sense of realism"; embouchure adds brassy noise bursts before a note settles [R SOS, Russ 1994]; "even the transitions between notes sound real" [R SOS 1996] | 2-note polyphony, £3 999, about 1 000 parameters, factory-only instruments; loses "much of its appeal" with velocity alone, the breath controller "a marked improvement" [R SOS 1994]; some sounds "stutter and then lock onto the note" as the breath rises [R SOS 1996]; sales lost to sample playback for "lack of hands-on immediacy" [R MusicRadar 2016] |
| **Arturia Brass** | IRCAM's nonlinear multiple feedback loop (Vergez–Rodet lineage) | Trumpets "uncannily realistic" [R SOS 2006] | Saxophones "lacking in credibility"; 40 % CPU for one instrument; v1 needed a breath controller [R SOS 2006]; v1 "far too synthetic", Brass 2 still not "the Holy Grail" [R Computer Music 2010] |
| **Wallander WIVI** | Additive-style "visual instruments" (not physical modelling in the strict sense [R Audiofanzine]) | "Brass sounds are good" | "Woodwind sounds are less convincing"; a keyboard "intrinsically unable" to send the data a sustained line needs [R Computer Music 2009] |
| **Infinite Brass / Woodwinds** (Aaron Venture) | Phase-aligned chromatic samples with no crossfade seams; CC1 as "breath amount"; vibrato, flutter and growl combinable; up to 5 voices [V] | — | Convolution makes it CPU-heavy [V] |
| **Acoustic Samples VHorns** | Sampled and scripted | "Can feel highly realistic" [R Computer Music 2022] | Auto vibrato "tiresome" and "a little fake"; note endings unconvincing even in legato [R] |
| **NI Session Horns** | Sampled section | "Very believable" with care [R SOS 2013] | Legato at a fixed speed, so fast wide intervals sound late; unisons louder than chords [R] |
| **Airteq** (Modartt, 2026) | "Dynamic Aerophone Modeling" [V] | MPE, library, price NV | Pads and textures stronger than solo sounds NV (Bonedo, snippet) |
| **Pianoteq** (as the template for an accepted model) | Physical model | "Virtually impossible to distinguish… from huge single-piano sample libraries"; about 50 MB; not CPU-heavy [R SOS, Bigwood 2021] | Earlier versions had "a note of artificiality or sterility" [R] |
| **BBC Symphony Orchestra** (Spitfire) | Recorded | Flute legato "a joy"; flute vibrato "real played vibrato, not a mod-wheel synthetic wobble" [R SOS, Stewart 2019] | Clarinet and cor anglais legatos "need a little work"; clarinets have no vibrato; no horn or trumpet rips and falls [R] |
| **Spitfire legato** | Recorded transitions | — | Slow intervals timed to 125 ms, fast ones 75 ms, which the user must offset with a negative delay [M Spitfire support] |
| **Berlin Woodwinds** (Orchestral Tools) | Recorded | Flute and clarinet legatos "ultra-sleek" [R SOS 2013] | Monophonic legato needing overlap; clarinets without vibrato; tonguing patches that trigger on key release [R] |
| **Cinematic Studio Brass** | Recorded | Two legato speeds, longer transitions for trombone and tuba [R SOS 2019] | Dynamic crossfades "a little sudden" (kept so to avoid phasing on solos); the ambience vanishing as CC1 goes to zero [R] |

### 3.2 What this means for Cantus [I]

- **The bar is SWAM's saxophone, and SWAM's saxophone leans on samples.** A purely modelled
  saxophone that passes the owner's blind test beats the market's best method on the market's
  hardest instrument.
- **Beat what reviewers fault in SWAM:** clicks on wide descending slurs (a gate in §5.2);
  breath and key noise at wrong default levels (fitted, not guessed); MPE as an afterthought
  (MPE from the first build); no breath-to-vibrato route (a mapping); the hard need for a CC11
  controller (a player layer that breathes by itself for a keyboard player).
- **The VL1's lesson: few, physically named controls and good presets.** A thousand opaque
  parameters lost to sample playback, however real the sound. The "stutter then lock" of a note
  speaking is authentic but reads as a bug: the player must avoid it unless asked.
- **The libraries' openings:** fixed legato latency of 75–125 ms; crossfades between dynamic
  layers; clarinets without vibrato; ambience that vanishes on release; fixed-speed legato.
  Cantus offers zero added latency live, a stated and compensated look-ahead on playback
  (Arcus's rule), continuous dynamics and vibrato on every instrument, and the room as a real
  stage.
- **Sample Modeling's lesson:** monophony, pedal dependence and CPU caps were forgiven because
  the sound was real. Realism first, cost second, as the owner decided for Tympanum.
- **Airteq is the newest rival on Cantus's ground** (MPE, breath, Linux). Its solo sounds are
  said to be its weaker side; solo realism is where Cantus should win.

### 3.3 The patents

**Not legal advice.** US term: for a patent filed before 8 June 1995 and in force then, the
longer of 17 years from grant or 20 from the earliest US filing; after that, 20 years from
filing plus any adjustment [I, the statute as commonly stated].

| Patent | Subject | Filed / granted | Status |
|---|---|---|---|
| US 4,984,276 (Stanford, Smith) [P] | Digital signal processing using waveguide networks | priority 1986; granted 1991 | **Expired** 2008 |
| US 5,212,334 (Yamaha) [P] | Closed waveguide networks | 1990 / 1993 | **Expired** 2010 |
| US 5,448,010 (Stanford) [P] | Closed waveguide networks | 1993 / 1995 | **Expired** 2012 |
| US 5,248,844 (Yamaha, Kunimoto) [P] | Waveguide tone synthesiser | 1990 / 1993 | **Expired** 2010 |
| US 5,272,275 (Yamaha) [P] | Brass instrument type tone synthesiser | 1992 / 1993 | **Expired** 2012 |
| US 5,276,272 (Yamaha, Masuda) [P] | Wind instrument from its shape to its parameters | 1992 / 1994 | **Expired** 2012 |
| US 5,438,156 (Yamaha) [P] | Conical resonance tube by two parallel delay lines | 1992 / 1995 | **Expired** 2012 |
| US 5,521,328 (Yamaha, Kakishita) [P] | Jet delay and edge-tone noise | 1993 / 1996 | **Expired** 2013 |
| US 5,408,042 and the rest of US 4,984,276's "cited by" list (5,241,129; 5,180,877; 5,340,942; 5,461,189; 5,554,813; 5,144,096; 5,442,130) [P] | Breath noise convolved with the excitation, nonlinear functions, others | all filed before 1995 | **Expired** by the same arithmetic |
| US 5,508,473 (Stanford, Chafe) [P] | Period-synchronous noise in the nonlinearity | priority 1994 | **Lapsed** 2008 |
| US 7,534,953 (CNRS; Kergomard, Guillemain, Voinier) [P] | Real-time digital impedance model of a clarinet-like instrument | priority 2002 | **Expired** 18 July 2025 (adjusted) |
| EP 1 043 710 (France Telecom; Vergez–Rodet) NV | Trumpet model with nonlinear propagation | 1999 | Past 20 years from filing [I] |
| US 7,872,190 (Yamaha, Masuda) [P] | Coupled reed-and-lip model, equilibrium first, then the coupled vibration | 2009 / 2011 | **Expired, fee related** (Google) |
| EP 2 079 080 B1, its European counterpart [P] | The same | granted 2016; term to January 2029 | **National validations and annuities not checked**: treat as possibly live in Europe until checked |
| Sample Modeling's two patents (Tommasini; Tommasini & Lucato) [V] | Phase alignment of samples; modal resonances for vibrato and portamento with samplers | filed 2004, issued 2008 | Numbers not found; at 20 years from filing, probably expired 2024 [I]. Irrelevant to a pure model |
| Audio Modeling / SWAM | — | — | **No patent or application found** [M KB says the technology is "the property of" the company] |
| **US 10,347,222 (Casio)** [P] | Breath pressure from a sensor drives a mass-on-a-spring model stepped each sample; its output becomes the blowing pressure | 2017 / 2019 | **Active, to 2037** |
| US 10,297,239 (Casio), US 10,199,023 (Aodyo); Roland filings [P; NV for Roland's claims] | Controller hardware (tongue sensing, a mouthpiece chamber) | — | Active; hardware only |

**What it changes** [I]:

- The physical-model core (waveguides, conical bores, reeds, jets, lips, tone holes, breath
  noise, period-synchronous noise, the digital impedance model) is free of the patents found.
- **Casio's claim is the one to design around**: Cantus's breath input is smoothed by a one-pole
  or a slew limiter, never by a resonant mass-spring stage, and counsel reads claim 1 before a
  wind ships. The model's own reed is a mass-spring, but it is driven by the mouth pressure, not
  fed back as one; the distinction is for counsel to confirm.
- **EP 2 079 080** is checked in the European registers before any coupled reed–lip equilibrium
  method is used; the design here does not need it.

---

## 4. The references to judge against

The rule (ADR 0042): CC0 and CC BY 3.0/4.0 with credit may ship; NC, ND and SA may not.
Since its amendment of 2026-12-09, terms that are explicitly free "without restrictions"
(Iowa MIS) ship with credit too, and the owner ruled that Good-sounds is CC BY 4.0 despite
its conflicting texts. Files under other terms are measured locally and never shipped, as
the catalogue's `use = "measure"` does for Philharmonia. As the cymbal plan says,
**references are ground truth for analysis; the product is the model** (next-plan §4b). The
owner records nothing. **W0's search and downloads (2026-12-09) are in
`winds-references.md`**; the tables below were brought in line with it.

### 4.1 The saxophone references

| Source | What it holds | Licence (read on the source page) | Use |
|---|---|---|---|
| **VCSL, Tenor Saxophone and Saxello** (github sgossner/VCSL) | Tenor: non-vibrato sustains (about 23 notes, 2 layers), vibrato sustains (19 files), staccato. Room, rate and microphone not stated | "This collection is under a Creative Commons 0 license" [M] | **ship**; the CC0 tenor anchor |
| **MTG / Good-sounds packs on Freesound** (user MTG, packs 20239–20254) | Alto, tenor, baritone and soprano: single notes across the range; alto (228) and tenor (83) **scales**; each pack has a "played badly" twin. 48 kHz/24-bit mono, Neumann U87, the UPF studio (a room) | "Attribution 3.0" on each sound page read (one per instrument) [M]; every other file NV until checked | **ship-credit**; the only open soprano and baritone, and the only quasi-legato |
| **MTG Solo Sax SFZ** (sfzinstruments) | The same recordings mapped: soprano, alto, tenor, baritone; 2 layers (baritone 3) | The repository says CC BY 4.0 [M]; the source is CC BY 3.0 | ship-credit, crediting MTG under 3.0 |
| **Good-sounds full dataset** (Zenodo 820937) | 12 instruments incl. the four saxes, flute, clarinet, oboe, trumpet; up to 4 microphones a session; ADSR annotated; **one saxophonist ("raul") on all four saxes**; alto and tenor legato and staccato scales | **Conflict**: the licence field CC BY 4.0, the description CC BY-NC 4.0, MTG's page "CC BY-NC 4.0", MTG's Freesound copies CC BY 3.0, mirdata CC BY-SA 4.0, the 2025 CORA re-deposit CC BY 4.0 [M] | **ship-credit by the owner's ruling of 2026-12-09** (CC BY 4.0; ADR 0042's amendment), revisited if MTG answers otherwise; the e-mail is drafted. Downloaded: every sax note on the Neumann (`winds-good-sounds`) |
| **Karoryfer Weresax** (alto) | 256 files, chromatic, 2 layers, 2 round robins; a clean condenser and an overdriven dynamic | CC0-1.0 [M] | **ship**; a character recording, not neutral |
| **Karoryfer Bear Sax** (baritone, a 1926 Conn) | Sustain, marcato, staccato, **subtone and growl**; crossfaded dynamic layers | CC0-1.0 [M] | **ship**; the only free growl and subtone |
| **TinySOL** (IRCAM, Zenodo 3685367) | Alto sax (and bassoon, clarinet, flute, oboe; horn, C trumpet, trombone, bass tuba): ordinario, **three dynamics pp/mf/ff** on the saxophone (33 notes each, C♯3–A5; the "five dynamics" first written here was wrong); 44.1 kHz mono; 2 alto notes retuned digitally | CC BY 4.0 [M] | **ship-credit**; a dynamic ladder. Mark the retuned notes |
| **University of Iowa MIS** | **Anechoic**. Alto (1997, Michael Giles, KM 84 at 5 ft: pp/mf/ff, vibrato and not, D♭3–A♭5) and soprano (1997: the same, A♭3–E♭6); the "Post-2012" pages' single notes are ff, stereo 24-bit 44.1 kHz, player not stated. **No tenor or baritone** | "Since 1997, these recordings have been freely available on this website and may be downloaded and used for any projects, without restrictions" [M] | **ship-credit** since ADR 0042's amendment of 2026-12-09; the cleanest spectral reference |
| **SaxTimbre** (INESC TEC / U. Porto, Harvard Dataverse DVN/WSFBIJ, 2026) | **Tenor**: long tones with and without vibrato and quarter-tones on a **five-step dynamic ladder** (VerySoft–VeryLoud) on eight pitches from low B♭ to **altissimo** C; growl, subtone, slap, flutter, bisbigliando, multiphonics; a stereo pair, room not stated | "CC0 1.0" [M] | **ship**; the tenor's ladder and techniques (new, W0) |
| **ChoraleBricks** (AudioLabs Erlangen, Zenodo 20849469, 2025) | Alto (20 tracks) and **baritone** (18) sax playing **legato chorale lines** alone, with note and f0 annotations; flute, oboe, clarinet, trumpet too; a Schoeps at about 2 m in a treated room (not dry) | "cc-by-4.0"; the site: "licensed under a Creative Commons Attribution 4.0 International License" [M] | **ship-credit**; the first open legato phrases on alto and baritone (new, W0) |
| **clruwe on Freesound** (packs 7489, 7499, 7599–7607) | One player's alto (sustains, smears, growls), tenor (sustains, **down-bends, falls, growl, smears, staccato, trills, multiphonics**) and **baritone** (sustains, scoops, falls), dry, 44.1 kHz stereo | "Attribution 4.0" on each sound's page [M] | **ship-credit** (originals need a Freesound login; the previews are lossy) (new, W0) |
| **rockwehrmann on Freesound** | Alto (Howie Smith's horn): **subtone**, breath, multiphonics, slap, trills, glissandi, flutter, straight tones | "Creative Commons 0" [M] | **ship** (previews lossy) (new, W0) |
| **TU Berlin directivity database** (2017 and the newer CC BY-SA release) | Alto and tenor among 41 instruments; pp and ff; 32-microphone sphere; anechoic | CC BY-SA 4.0 (newer) [M]; the 2017 landing page shows none | **measure only**; the radiation and directivity |
| **UNSW saxophone acoustics** (Wolfe) | Soprano and tenor impedance spectra and sounds per fingering, multiphonics included | "© Joe Wolfe", no licence [M] | **measure only**; the bore check |
| **Medley-solos-DB** | Tenor sax (and clarinet, flute, trumpet), 3-s excerpts of real recordings | CC BY 4.0 [M] | ship-credit legally; weak (short, unknown sources) |
| **Wikimedia Commons "Sax growl.ogg"** | A baritone growl, 7.8 s, lossy | CC BY 3.0 [M] | ship-credit; one growl |
| **Philharmonia samples** | One "saxophone" set (kind unknown), MP3 | "must not be sold or made available 'as is'" [M] | measure only |
| **Filosax** (Foster & Dixon 2021) | 24 h of jazz tenor, 5 players, per-note vibrato annotations | "non-commercial research", "only by the individual signing" [M] | **out** |
| **Good-sounds "Vibrato Dataset"** (Zenodo 1016050) | Alto vibrato and non-vibrato pairs, legato, staccato | GNU AGPL-3.0 as the Rights field [M] | measure only |
| **OrchideaSOL** | Alto sax with extended techniques | audio under the Ircam Forum licence after registration; "free for non-commercial usages" NV | out; measure only if the Forum terms allow |
| **Audio-to-score real sax recordings** (Alicante) | — | CC BY-NC-SA 4.0 NV (site refused) | out |

### 4.2 The other winds

| Source | Winds | Licence | Use |
|---|---|---|---|
| **VSCO 2 CE** | Bassoon, clarinet, flute, oboe, piccolo; F horn, trombones, trumpet, tuba; **no saxophone** | CC0-1.0 [M] | ship |
| **Iowa MIS** | Flute, alto and bass flute, oboe, E♭/B♭/bass clarinet, bassoon, horn, trumpet, tenor and bass trombone, tuba; anechoic | as above [M] | ship-credit (ADR 0042 amendment 2026-12-09) |
| **TinySOL** | Bassoon, clarinet, flute, oboe; horn, C trumpet, trombone, bass tuba | CC BY 4.0 [M] | ship-credit; downloaded in W0 (`winds-tinysol`) |
| **Good-sounds** | Oboe, flute, clarinet, trumpet (and piccolo): notes, dynamics changes, attack and stability exercises, scales | CC BY 4.0 by the owner's ruling [M] | ship-credit; part downloaded in W0 |
| **ChoraleBricks** | Flute, oboe, English horn, clarinet, bass clarinet, trumpet, trombone, tuba, baritone horn and two kinds of horn (codes `fh`, `fho`, NV) playing chorale lines | CC BY 4.0 [M] | ship-credit; flute, oboe, clarinet, trumpet downloaded in W0 |
| **Karoryfer War Tuba** | Staccatissimo, staccato, sustain | CC0-1.0 [M] | ship |
| **Ixox Flute SFZ** | Flute | CC BY 4.0 [M] | ship-credit |
| **CBFdataset** (Chinese bamboo flute) | Vibrato, tremolo, trill, **flutter**, portamento, glissando | CC BY 4.0 [M] | ship-credit; technique shapes for the flute family |
| **TU Berlin Beethoven 8, anechoic** (Orchester Wiener Akademie) | Every wind part, period instruments NV | CC BY 4.0 [M] | ship-credit; **in-context anechoic phrases** for W2 and W3 |
| Aalto anechoic orchestra; URMP; Bach10 | Wind parts recorded alone | no licence found [M]; academic NV | measure only |
| NSynth | Brass, flute, reed families at 16 kHz | CC BY 4.0 [M] | low value (16 kHz) |
| Sonatina Symphonic Orchestra; Virtual Playing Orchestra | — | CC Sampling Plus; mixed incl. BY-SA [M; NV] | out (use the CC0 parts at their source) |
| McGill MUMS | — | no licence page; commercial, unobtainable NV | out |

### 4.3 What is missing, and how to get it without asking the owner to record

**Missing for the saxophone phase** [M; I] (as first written; W0's search closed part of it,
`winds-references.md` §5 has what is still open):

- **Legato phrases and slurs** under CC0 or CC BY. Only MTG's scales exist; Filosax is out.
  *W0: ChoraleBricks' alto and baritone chorales (CC BY), URMP's sax parts (CC0, not
  downloaded: one 12 GB archive), Freesound phrases (CC0/CC BY, mostly amateur).*
- **An anechoic tenor and baritone.** Iowa has alto and soprano only. *W0: still none open;
  TU Berlin's anechoic tenor is measure only.*
- Several dynamics on the soprano and baritone. *W0: Bear Sax's four layers (baritone);
  the soprano still has Iowa's three only.*
- Tenor growl and subtone, altissimo, bends, falls, key clicks and multiphonics under an open
  licence. *W0: SaxTimbre (CC0) and clruwe (CC BY) cover them, bar a vibrato phrase set.*
- The same note at several microphone distances (the full Good-sounds has it; its licence is
  unclear). *W0: the owner ruled it CC BY 4.0; the saxophones have a Neumann and an iPhone
  take only.*

**Ways to fill it, none of which asks the owner to record** [I]:

1. **Ask MTG to confirm the CC BY 4.0 of the 2025 CSUC re-deposit.** It is one e-mail, and it
   would unlock four microphones on the four saxes and the other winds. Writing to the authors
   is the owner's call, as in the strings study.
2. **Extend the Freesound query** pack by pack (CC0 and CC BY only, each file's licence read),
   for alto and tenor phrases, growl, subtone and altissimo.
3. **Public-domain recordings in context** (Musopen's Public Domain Mark files, period 78s as
   for the fiddle) for whole-phrase listening, never as isolated notes.
4. **A commissioned session** with a professional saxophonist, released CC0, as Cantus's own
   recordings were always meant to be (BACKLOG "later, Cantus's own recordings"). It costs the
   owner money, not his playing, and is his decision (§8).
5. **Accept Iowa's terms in ADR 0042** (an amendment naming "free, without restrictions" terms
   as acceptable to ship, or at least to put in a blind kit). *Done: the owner's decision of
   2026-12-09, ADR 0042's amendment of that date.*

**The reference rules from MODELLING.md, made for winds:**

- **M5, identify the take.** Each reference is checked by `pair.py --match` against the file
  the blind kit ships, and its player, horn, mouthpiece and room are written in the subject
  file where known.
- **M6, separate the recording from the instrument.** A room (MTG's studio, VCSL's) colours
  every note; Iowa's anechoic notes say what the horn is. Fit the horn on anechoic notes, the
  room on the rest, and never count the room's cells against the model.
- **Each physical instrument weighs one** (ADR 0160): VCSL's tenor, MTG's tenor and Medley's
  tenors are three instruments; the held-out band is honest only across them.
- **M37, the ladder.** The dynamic law needs a dynamic ladder: TinySOL's three levels (alto)
  and Iowa's three (alto, soprano) were the only ladders first found. W0 added SaxTimbre's
  five levels on the tenor (eight pitches, altissimo included) and Bear Sax's four velocity
  layers on the baritone; the soprano's law rests on Iowa's three.

---

## 5. The judge, the gates and the fit

### 5.1 The perceptual judge, calibrated on the owner's blind answers

**The question it must answer** [I]. Two real saxophones played by two people are told apart
in a same-or-different ABX; so is any model, however good. The cymbal gate compared the model
with *the* recording of *that* cymbal. A wind has no single "that saxophone". The BACKLOG's
bar is that the owner "cannot pick ours above chance". The test is therefore:

- **Identification, two-alternative**: each trial plays one model phrase and one recorded
  phrase of the same notes, dynamics and articulation, at matched loudness (BS.1770, as the
  sound lab does), and asks *which is the recording*. Across trials the recordings come from
  different horns and players (VCSL, MTG, Weresax, Iowa), and the model is fitted to each one's
  player and horn (§5.3), so it is compared like with like.
- **The pass**: 16 trials per stimulus group, at most 10 right (the cymbal plan's gate). The
  one-sided binomial p is 0.23 at 10 of 16 and 0.11 at 11; the count that would prove he hears
  it (p < 0.05) is 12. The gate is one trial stricter than bare significance, so a model that
  is only just detectable does not pass by luck [I, arithmetic]. ADR 0160's reader gives the
  power at this trial count; a listener right 75 % of the time still scores 10 or fewer of 16
  about one time in five, so a pass is confirmed by a second session before it ships [I].
- **A catch**: two recordings against each other, "which is the recording" answered at chance
  by construction, and a crude model he must find every time. They check that the page and the
  listener are working (ADR 0160's catch questions).
- **ABX same-or-different** stays for its own use: Full against Balanced renders, one seed
  against another, a change against the last version.

**The bootstrapping problem.** There are no wind answers yet. The cymbal answers calibrate a
cymbal judge. Phase W0 makes the first answers on purpose [I]:

1. **A degradation ladder of real notes.** From VCSL's and MTG's tenor and Iowa's alto, make
   versions with one known change at three or four strengths:
   - the noise between partials removed, or replaced by unsynchronised noise of the same
     spectrum (Chafe's effect);
   - the vibrato frozen to a sinusoid of the same mean rate and extent;
   - the pitch micro-fluctuation removed;
   - the attack's first 60 ms replaced by a synthetic envelope on the note's own spectrum;
   - the long-term spectrum tilted ±1, ±2, ±4 dB an octave above 1 kHz;
   - the dynamic law flattened (a mf's spectrum scaled to the ff's level);
   - a slur replaced by a crossfade of the two notes.
   Each is an identification trial against the untouched note. His answers give a threshold
   per cue in **his** ear: where he starts to hear it.
2. **Two baselines**: STK's Saxofony and a cyclone bore, rendered on the same notes. He will
   pick them nearly every time; those answers anchor the "obviously model" end.
3. **His words**, kept with each answer, as M24 asks: "muy limpio", "sin aire", "el ataque",
   located later in frequency and rate by the listening tools (§5.2, WG10).

**The features** (all from the same estimators the sound lab already owns where possible, ADR
0160) [I, after the cymbal plan §1 and §1 here]:

- **Loudness per ERB band** over time (a gammatone or ERB filterbank; specific loudness);
- **a modulation filterbank** per band, 0.5–64 Hz: vibrato (4–8 Hz), tremolo and flutter
  (15–30 Hz), growl's roughness (30–150 Hz as beating), the >13 Hz fluctuations of Nishimura;
- **harmonic and noise parts**, separated by a pitch-synchronous decomposition: the noise's
  level per band, and its **cyclostationarity** (how much of its energy is locked to the
  period: the fusion cue);
- **the attack at full resolution**: each harmonic's onset time and growth rate in dB/s over
  the first 100 ms, the pre-onset noise burst, the order the partials arrive in;
- **the dynamic law**: the slope of the energy above a split frequency against the energy
  under it across the ladder (M37), and the odd/even ratio for the clarinet;
- **pitch**: mean against target in cents, micro-fluctuation (SD and spectrum), the vibrato's
  rate, extent and their cycle-to-cycle jitter (the sound lab's vibrato estimator);
- **transitions**: a slur's duration, its pitch path, its level dip, its noise burst;
- **learned distances** beside them, never alone: ViSQOL Audio and CDPAM NV for their
  licences, and an embedding distance from a pretrained audio model (the cymbal plan names
  these). A learned model whose licence or training data is unclear is a measuring tool only.

**The fit of the judge.**

- A logistic model maps the feature distances of each trial to the probability the owner
  picked correctly. Its weights are fitted on two thirds of his answers and tested on the third
  held out by the SHA-256 rule (ADR 0160's split) [I].
- **The judge is used to tune only when it predicts his held-out answers** (for example an
  area under the ROC curve of 0.8 or better, and every pair he told apart scored as different).
  A judge that disagrees with his ear is not used to tune (next-plan §1).
- It is **refitted after every listening session**. Each delivery adds answers near the
  boundary, which is where a judge learns most.
- M8 applies: when the judge and a gate disagree, say so and say which was believed.

### 5.2 The gates: necessary, not sufficient

Each is measured on a render, against the held-out band of the references (ADR 0160), with
the window written down (M3). None is enough alone: the cymbals passed G1 and failed his ear.
Where a literature number exists it is a sanity check, not the band.

| | Gate | What it reads | Anchor |
|---|---|---|---|
| WG1 | **Long-term spectrum** per ERB band per dynamic, level matched, room cells left out (M6) | The horn's colour | The cymbal G1 |
| WG2 | **The dynamic law**: centroid, and the high/low energy slope, against loudness across the ladder | The reed beginning to beat; brassiness | Trombone +8 dB f₀ against > +45 dB above the 9th [L UNSW]; no wind slope published, so the band is ours |
| WG3 | **The attack** per articulation: the fundamental's 10–90 % rise and its growth in dB/s, the harmonics' order, the pre-onset noise | Tonguing | Clarinet 29–48 ms mean attacks; 475 dB/s; the 3rd 12–14 dB under during the transient [L] |
| WG4 | **The noise**: the noise-to-harmonic ratio per band in the attack, the sustain and the release, and its period-locked share | Breath that fuses | No measured NHR on real winds was found; the band is ours |
| WG5 | **The modulation spectrum** per band (the cymbal G3), and the vibrato's rate, extent, jitter and its AM/FM share | Life in the sustain | Vibrato 5.5–8 Hz in the literature [L]; the flute's is mostly AM NV |
| WG6 | **Slurs**: up and down by 1, 2, 5, 7 and 12 semitones, across the register break; duration, pitch path, level dip, noise burst; **no click** (no sample-to-sample step above the band's) | Legato, SWAM's fault | MTG's scales; VSCO's and Iowa's notes for W2 |
| WG7 | **Pitch**: settled mean within ±3 cents of the target at every dynamic once the player corrects; micro-fluctuation SD within the band; a bend to within a cent of the bend asked | Intonation | The BACKLOG's "within a cent across any bend" |
| WG8 | **Regimes**: a grid scan of every note × dynamic × articulation with no squeak, wrong register or silence unless asked; altissimo reached with the tract | Playability | — |
| WG9 | **The release**: the decay after a tongue stop and after a breath stop | Endings, VHorns' fault | Li et al. 2016a: a tongued stop is the bore's losses alone [L] |
| WG10 | **The owner's ear** on a page that filters and solos what he hears (`listen_plate.py`'s method, made for phrases) | What no gate names | M24, M25 |

**For brass, in W3**: WG2 grows a **shock gate** (the high-harmonic enrichment above a
threshold level against the offline nonlinear reference), and directivity is checked against
TU Berlin's measurements.

### 5.3 Analysis by synthesis

The cymbal plan's step 2, made for a self-oscillating instrument [I]:

- **A Python twin** of the Rust voice, in a framework with automatic differentiation (JAX or
  PyTorch), under `tools/winds-fit/` (GPL tools may be *used* there, never copied into the
  crates). A test holds the Rust render to the twin's on fixed controls to a stated tolerance,
  and the fitted data go through one emitter, never by hand (M31).
- **The parameters are physical**: a bore scale and taper correction, the reed's stiffness,
  damping and rest opening, the embouchure, two or three tract resonances, the noise levels
  and shapes, a radiation correction per band. A fitted parameter that no physical reading
  supports is slack (M35: the piece that should not need it must refuse it).
- **The loss**: the calibrated judge's differentiable proxies, a multi-resolution STFT loss,
  and loudness. Gradients through a self-oscillating loop are ill-conditioned (regime jumps,
  sensitivity to initial conditions), so the fit uses short windows, the steady state and the
  transient separately, and a gradient-free search (CMA-ES) on the few parameters that change
  the regime [I].
- **Per reference instrument, then generalised**: fit a horn to one player's notes at one
  dynamic; test it on the held-out notes and dynamics of the same horn; only a fit that
  generalises reaches the owner's ear (next-plan §2).
- **Two engines in the race**: the modal and the cyclone bores are fitted to the same notes
  first; the judge says which goes further (§2.5).
- **The player's expression is fitted too**: breath, vibrato and phrase shapes from the
  references' phrases and MTG's scales, with MIDI-DDSP as a measure-only prior where our own
  phrases are too few (§2.4).

### 5.4 The house invariants

| Test | What it holds |
|---|---|
| **Null at defaults** | Each new key at its default touches no sample. A new technique off is bit-exact against its absence |
| **Block-size independence** | 1, 64, 333 and 512 frames give the same bits, breath and MPE included, at tolerance 0 |
| **Offline equals real time** | The render and the live playback of one song are the same bits, look-ahead included; live input is causal and tested apart |
| **The pool equals serial** | A section on 1 thread and on 8 gives the same bits (ADR 0038) |
| **Determinism** | Every noise and draw depends on (seed, player, note id), never on time or a voice slot (Tympanum's `hit_draw`); `cantus_dsp::math` only |
| **Stability** | A fuzz over the controls' whole ranges (breath, embouchure, tract, MPE bends) finds no NaN, no Inf, no denormal stall and no growth: the self-oscillating loop is passive or guarded by an energy bound |
| **Rest** | A voice whose breath has stopped ends exactly when its bore is still |
| **Real time** | `rt_memory`: no allocation, lock or I/O on the audio thread, slurs and section changes included |
| **Golden hashes** | Change only on purpose, with a `DSP_VERSION` bump and the measured size of the change |
| **End to end** | Through `CantusApp::assemble`: a Winds *Tenor* plays a phrase with a slur, a growl and a breath-controller swell, sounds on its strips and stops |
| **Schema and undo** | A schema bump with a fixture; every new command in the undo fuzz; `cmd.*` strings in both locales |

### 5.5 The CPU budget

**Estimates** [I] (% of one core at 48 kHz; Arcus's cello voice is the measured comparison,
0.48–0.82 %, strings study §4.1):

| Part | Estimate |
|---|---|
| Reed or jet and the player's controls, a sample at a time | ≈ 0.05 % |
| A modal bore of 20–40 complex modes | ≈ 0.1–0.25 % |
| The tract (2–3 modes), the period-locked noise, the event noises | ≈ 0.05 % |
| The radiation (holes and bell, ~8 sections) and the output stage | ≈ 0.05–0.1 % |
| **A saxophone, clarinet, flute or double-reed voice** | **≈ 0.3–0.6 %** |
| A brass voice with 2× oversampling and a nonlinear propagation stage | **≈ 0.8–1.5 %** |
| The stage per player and mic set (Tympanum's paths; the strings study's figures) | ≈ 0.1 % |
| **A 5-player sax section with its stage and one late field** | **≈ 3–4 %** |
| **16 brass players** (4 horns, 3 trumpets, 3 trombones, tuba, doubled) | **≈ 15–25 %** |

**The gates**, as the house writes them (RELEASING L3–L5): ratios against a reference timed
beside them, never fixed milliseconds:

- a woodwind voice ≤ **1.0 ×** an Arcus cello voice timed beside it; a brass voice ≤ 2.0 ×;
- a section of N ≤ 1.1 × N solo voices; no single lane over one player × 1.2;
- the absolute numbers measured on a quiet bench by the integrator, never in a test.

---

## 6. The design for Cantus

### 6.1 One instrument, and what it shares with Arcus and Fides

**One Winds instrument** in `InstrumentKind::ALL` only after the owner's blind test (BACKLOG
item 2). Inside it:

- **Family**: Saxophones, Clarinets, Flutes, Double reeds, Brass.
- **Instrument**: per family (soprano straight and curved, alto, tenor, baritone; later
  sopranino and bass). A family's instruments share the exciter and the bore engine and differ
  in their data (bore geometry, fingering chart, tone holes, radiation, ranges).
- **Setup**: the mouthpiece (classical; jazz hard rubber; jazz metal), the reed's strength, a
  mute for brass. Each is data on the same engine.
- **Character**: playing presets (ballad, funk section, bebop, norteño/banda, classical), as
  Arcus's characters move force, speed and vibrato together.

**The code layout** (a sketch for the contract commit, in `cantus-dsp`, MPL-2.0) [I, after a
skim of `arcus*.rs` and `fides*.rs`]:

| Wind module | Role | Shared from |
|---|---|---|
| `ventus.rs` | The instrument: voices, render, controls | Arcus's shape: `arcus.rs` holds the instance, `arcus_play.rs` the notes and controllers |
| `ventus_play.rs` | Notes, slurs, tongued and breath attacks, the controllers, MPE | The note-on/slur/re-attack logic of `arcus_play.rs` (a slur keeps the exciter running, as a slur keeps the bow) |
| `ventus_player.rs` | Breath, embouchure, tongue, the tract's targets, vibrato, phrase shapes, look-ahead | **ADR 0162's player layer** and `arcus_shape.rs`'s stroke shape (a contour in dB that moves the *exciter's* control, never an amplitude envelope); the seeded identity of the strings study §4.2 |
| `ventus_reed.rs`, `ventus_jet.rs`, `ventus_lips.rs` | The exciters | The frame of `fides_exciter.rs`'s bow (a nonlinearity meeting a resonator inside its loop) |
| `ventus_bore.rs`, `ventus_bore_data.rs` | The modal bore per fingering, emitted by a tool, never edited by hand (M31) | Fides's modal body's complex one-poles (`fides_body.rs`: exact in frequency, continuous in size) |
| `ventus_pitch.rs`, `ventus_pitch_data.rs` | The played-pitch correction per note × dynamic × setup, measured offline; the player's lipping toward it | `arcus_pitch.rs` (offline-measured offsets) and `arcus_ear.rs` (the heterodyne ear, if a live correction is needed) |
| `ventus_radiate.rs` | Holes against bell per fingering, the directivity per band | Arcus's `arcus_eq.rs` match as the final correction to the references; Tympanum's paths for the stage |
| `ventus_render.rs` | Voices on the pool's lanes, summed in voice order | `arcus_render.rs` / `fides_render.rs` (ADR 0038) |

**What can be shared as code, not only as a pattern** [I]:

- the **player identity** and its per-note draws (one module for Arcus's and the winds'
  sections; a player is a player);
- the **expression and look-ahead** state of ADR 0162: a note's articulation, its start, the
  next note's distance, used for breaths, slurs and phrase shapes;
- the **render on lanes** and the **output stage**;
- the **stage**: seats, paths, mics, the late field (strings study §4.4);
- the **pitch-table method** (measure offline, correct deterministically, gate within a cent);
- the **technique ids** and the piano roll's profile (ADR 0170, ADR 0171).

What is not shared: the bow, the string and Fides's body. A bore is not a body: its losses
and radiation are the instrument [I].

### 6.2 The voice

```
player (breath p_m(t), embouchure, tongue, tract targets, vibrato)
   │
   ▼
mouth + tract (2–3 upstream modes; growl's vocal-fold source)
   │  Δp = p_mouth − p_bore
   ▼
exciter (reed: 1-mass, Bernoulli flow, beating and closure;
         jet: delay + saturating drive; lips: Adachi–Sato 2-mass)
   │  flow u(t)  ← turbulence noise modulated in step with the period
   ▼
bore (modal impedance per fingering, 10–40 complex modes;
      RMS-dependent losses; slur = interpolated modes; half-hole = continuous)
   │  [brass: nonlinear propagation stage]
   ▼
radiation (holes against bell per fingering; directivity per band)
   │  + key and pad noise events at the horn's position
   ▼
stage paths (Tympanum) → mics → named outputs
```

**The choices inside it** [I]:

- **Sample by sample at 48 kHz** for the reed and the bore; **2×** for brass lips at high
  partials and for the shock stage; the same rate for every block size.
- **The slur.** The two fingerings' mode sets are interpolated over the time the fingers take
  (a few ms, longer across the register break, seeded per player); the exciter runs through
  it. A slur is never a crossfade, and WG6 checks it has no click.
- **The tongued attack.** The tongue holds the reed closed (flow zero) while the mouth's
  pressure builds, then releases with a rate the articulation sets (Li et al.'s 7 ms opening);
  the regime grows by itself, and WG3 reads it against the references.
- **The player corrects the pitch.** The played pitch leans with dynamic and embouchure; an
  offline table per note × dynamic × setup corrects it, as Arcus's pitch does; a "player
  correction" amount (0 … 1) leaves some lean for realism.
- **Stability.** The loop's passivity is checked by a running energy bound; above it the
  exciter is limited, and a test proves the limiter never acts inside the playable region.

### 6.3 Controls and defaults

| Control | Default | Range | Notes |
|---|---|---|---|
| **Family / Instrument** | Saxophones / Tenor | §6.1 | sets the data |
| **Setup** | per character | mouthpiece, reed strength, mute | data on one engine |
| **Breath** | from the player (auto) | 0 … 1, or a controller | the mouth pressure; CC2, MPE pressure, CC11 or the auto player |
| **Embouchure** | 0.5 | 0 … 1 | lip force on the reed: subtone at low, edgy at high; pitch lean |
| **Tract** | auto | auto, or a manual resonance | bends and altissimo use it; a manual setting for sound design |
| **Growl** | 0 | 0 … 1 | the vocal-fold source's level; pitch by interval or fixed |
| **Breath noise** | 1 (fitted) | 0 … 2 | a scale on the fitted turbulence; 1 is the reference's |
| **Key noise** | 1 (fitted) | 0 … 2 | SWAM's fault was the wrong default here |
| **Vibrato** | from the character | depth, rate, onset delay; jaw or air | breath-controller vibrato as a route (SWAM lacks it) |
| **Tightness, Intonation spread** | the strings study's | its ranges | in a section only |
| **Player correction** | 0.85 | 0 … 1 | how far the player lips the pitch to target |
| **Seed** | from the track | a number | anti-phasing, the clash warning |

Every control at its default reads as the fitted default; "null at defaults" holds for the
amount keys (§5.4).

### 6.4 Playing: controllers, MPE and the articulations shared with Arcus

**Controllers** [I, from §3's faults]:

- **Breath controllers** (CC2 by default; TEC, Yamaha BC3, an EWI's breath, Robkoo, Greaten)
  drive Breath directly; the EWI's fixed velocity is ignored for the attack's strength, which
  comes from the breath's rise.
- **MPE from the first build**: per-note pressure is breath, per-note pitch bend is the bend
  (through the tract and embouchure, not a pitch shift), the timbre axis (CC74) is embouchure.
  An MPE chord is a section of distinct players.
- **CC11 and CC1** map to Breath for keyboard players with a pedal or a wheel.
- **Keyboard only**: the auto player breathes. Velocity sets the attack and the phrase's
  level; the player shapes each note (a swell and a fall measured from the references, as
  `arcus_shape.rs` does for the bow), breathes between phrases, and lets a long phrase tire.
  This is the answer to "depends entirely on the volume pedal" [R SOS 2009].
- **The breath input is smoothed by a one-pole or a slew**, not a resonant stage (§3.3,
  Casio).

**The articulations, as open ids** (ADR 0171's convention, stored by name, appended only):

- **Shared with Arcus**: legato (overlap), staccato, staccatissimo, tenuto, accent, marcato,
  the dynamics, portamento (as a glide where the instrument allows it), trill, tremolo (a
  fingered trill on a wind), the note's start (tongued or breath, as Arcus's *string* or
  *air*), the character.
- **The winds' own**: `wind.tongue.single|double|triple`, `wind.slur`, `wind.breath`,
  `wind.growl`, `wind.subtone`, `wind.altissimo`, `wind.bend`, `wind.scoop`, `wind.fall`,
  `wind.doit`, `wind.ghost`, `wind.flutter`, `wind.slap`, `wind.multiphonic.<n>`,
  `wind.keyclick`, `wind.vibrato.jaw|air`, and for brass later `brass.mute.<kind>`,
  `brass.rip`, `brass.shake`, `brass.halfvalve`.
- **The piano roll** shows them in the Winds profile (ADR 0170); the score writes them where
  MusicXML has a mark (`<technical>` fingering, falls and doits as `<articulations>`) NV for
  the full mapping.

**Latency.** Live: none added, as Arcus. On playback the player reads ahead: a breath before a
phrase starts early enough that the note sounds on the grid, and a slur's fingers prepare.

### 6.5 Sections and the stage, through Arcus's layer

Winds sections are not string sections [I]:

- An orchestra's woodwinds are **one player per part** (1st flute, 2nd flute…); unison
  doubling ("a2") is the exception. Horns are four, trumpets two to four.
- A **big-band sax section** is five distinct parts (alto 1, alto 2, tenor 1, tenor 2,
  baritone), the lead alto on top. A **norteño or banda** section is distinct players too.
- So winds divide by **parts**, not by desks. The strings study's "by stand" becomes "by part":
  with k notes, player i takes part (i mod k) from the top, and the lead plays part 1.

**What is reused from the strings study §4, unchanged** [I]:

- **The seeded identity** per player: the onset habit, the intonation bias and per-note
  scatter, the vibrato's rate, extent and phase, the slow drifts. For winds it adds **its own
  horn and mouthpiece**: a small seeded variation of the bore data (a few cents of each mode,
  ±1 dB of each radiation band) and of the reed's stiffness, so that "two solos are two
  players" (Ioannou's overdub result) holds for winds as for strings.
- **Player 0 is the lead and is the solo Winds to the bit**: the leader's null.
- **Divisi rules**: shared out by pitch and part, never by playing order; the live gathering
  in the onset spread at no added latency; continuity through slurs; manual parts as note
  properties (`section.div.<i>of<n>`, `section.solo`, `section.tutti`).
- **The stage**: seats, Tympanum's paths per player × mic, early reflections per seat group,
  one late field, Spot / Tree / Outriggers / Ambient as named outputs, the Perspective macro,
  the project-level stage of phase 43-B shared by every section.

**What the winds add to the stage** [I]:

- **Seatings**: the orchestra's woodwinds in two rows behind the violas and celli (flutes and
  oboes in front, clarinets and bassoons behind), the horns behind them, trumpets, trombones
  and tuba at the back on risers; a big band (saxes in front, trombones, trumpets on risers); a
  norteño or banda layout.
- **Directivity per band and per fingering** for the saxophone (holes against bell), and a
  **backward bell for the horn**, so its sound reaches the tree mostly from the back wall.
- **Spill** from geometry: a trumpet's spot hears the saxes in front of it.

**The cost** stays per player on its own lane; a 5-sax section ≈ 3–4 % with its stage (§5.5).
The hybrid render (shadows of full players) is not proposed for winds: sections are small and
parts are distinct [I].

---

## 7. The phased plan

**Phase 1 of the owner's order is W0 and W1 together**: the judge, then the saxophones.

### 7.1 W0: the judge and the references (before any model is tuned)

1. **The wind subject in the sound lab** (ADR 0160): the references of §4.1 in
   `tools/sound-refs/catalog.toml`, each licence read on its page and quoted, each
   physical instrument identified (M5). The estimators the lab lacks: the pitch-synchronous
   harmonic/noise split and its period-locked share, per-harmonic onset rates, slur analysis,
   the modulation filterbank per ERB band.
2. **The baselines**: STK's Saxofony (MIT, ported with its notice) and a cyclone bore, rendered
   on the reference notes.
3. **The degradation ladder** of §5.1 on VCSL's and MTG's tenor and Iowa's alto.
4. **The owner's first blind session**: identification trials over the ladder, the baselines
   and the catches, his words kept.
5. **The judge fitted**, its held-out prediction reported. If it cannot predict him, more
   ladder steps, not a model.
6. **The listening tools** for winds (M25): both files in step, analysers live, a band solo,
   the modulation spectrum per band, the noise share, a slur viewer.

**Done when** the judge predicts his held-out answers at the agreed bar, and every estimator is
pinned on signals of known answer (M1).

### 7.2 W1: the saxophones to the bar

1. **The modal bore tool** (offline, transfer-matrix, Cantus's own): tenor and alto
   geometries from published dimensions, checked against UNSW's impedances (measure only);
   the fingering chart with the register holes; the emitter to `ventus_bore_data.rs`.
2. **The race**: modal against cyclone, both fitted by analysis by synthesis on the same tenor
   notes; the judge picks the engine.
3. **The voice**: the reed with beating, the tract, the noise in the loop, the radiation, the
   slur, the tongue, the pitch tables; the house invariants (§5.4) from the first commit.
4. **The player**: breath shapes, vibrato and phrases fitted from VCSL, MTG and Iowa; the auto
   player for keyboards; MPE and breath controllers.
5. **The techniques** of BACKLOG item 2, each with its gate (Bear Sax for growl and subtone).
6. **Soprano and baritone** after tenor and alto pass.
7. **Sections of 1–5** on the shared stage (big band and norteño seatings).
8. **The blind test**, per the BACKLOG: an alto ballad phrase, a tenor funk riff and a
   norteño-sax line, each against recordings of real saxophones.

**Done when**: the owner, in the identification test of §5.1, scores at most 10 of 16 on each
of the three phrases and on held notes at pp, mf and ff, confirmed in a second session; WG1–WG9
pass against the held-out band; the house invariants and the CPU ratios hold; the end-to-end
test passes; 24 presets made by ear.

### 7.3 W2: clarinet, flute, oboe and bassoon

- **Clarinet** first (the cylindrical bore and the register key on W1's engine; Guillemain's
  model as the cross-check), then **oboe and bassoon** (the staple's diffuser loss on the
  conical engine), then **flute** (the jet: new exciter, noise as the tone's core).
- References: VSCO 2 CE (CC0), TinySOL (CC BY), Iowa (measure), TU Berlin's anechoic
  Beethoven 8 (CC BY) for phrases, CBFdataset (CC BY) for flute techniques.
- **Done when**: the identification test passes per instrument on a phrase and on held notes
  at three dynamics; the odd/even gate for the clarinet across the register break; the gates
  and invariants as W1.

### 7.4 W3: brass, last and hardest

- **The lips** (Adachi–Sato), the modal brass bore with the mouthpiece's pop, **the nonlinear
  propagation stage**, fitted against an offline finite-volume or FDTD reference (Berjamin;
  Bilbao), valves and the trombone's slide, mutes; trumpet, horn, trombone, tuba.
- References: VSCO 2 CE (CC0), Karoryfer War Tuba (CC0), Iowa (measure), TU Berlin (measure;
  directivity).
- **Done when**: the identification test passes per instrument, **with an ff passage** where the
  brassiness decides; the shock gate against the offline reference; the horn's backward bell
  on the stage; the CPU ratio for brass.

### 7.5 Later

- Sopranino and bass saxophone; piccolo, alto flute, cor anglais, contrabassoon, bass clarinet.
- **The orchestra instrument** over the shared stage, with auto-orchestration (BACKLOG order,
  step 4).
- **A hybrid voice** (recorded attacks under the modelled sustain) **only if** the ABX shows the
  modelled attack is what gives the model away and the model cannot be fixed.
- A commissioned CC0 recording session, if the owner chooses it (§4.3).

---

## 8. Risks and open questions

**The risks, biggest first** [I]:

1. **The judge may not learn his ear.** The cymbals showed that metrics can call a render close
   while he hears it every time. If the ladder's thresholds do not predict his answers on real
   models, W1 has no tuning signal and falls back to his ear alone, delivery by delivery, which
   is slow. Mitigation: more ladder steps near his thresholds, his words located by the tools
   (M24, M25), and learned distances as a second opinion.
2. **The references are thin where the saxophone needs them.** No open legato phrases, no
   anechoic tenor, one growl source (a baritone), no open altissimo or multiphonics. The
   phrase test the BACKLOG asks for (ballad, funk riff, norteño line) needs phrases; the
   MTG scales and in-context public-domain recordings are a weak stand-in. Mitigation: MTG's
   licence confirmed (one e-mail), the Freesound search widened, a commissioned CC0 session if
   the owner pays for one.
3. **Fitting a self-oscillating model by analysis by synthesis is hard.** Gradients through a
   reed–bore loop jump at regime changes and depend on the initial state; no published
   differentiable wind model was found to copy. Mitigation: steady state and transient fitted
   apart, a gradient-free search on the regime parameters, few physical parameters, the
   held-out notes as the check.
4. **Winds cannot be baked.** Tympanum's struck drums render offline because a hit is a single
   event; a wind is played continuously by breath. Every voice must run live, so brass's
   nonlinear propagation must be cheap, and the offline FDTD is only a reference to fit to.
5. **The modal bore's slur.** Interpolating two fingerings' mode sets is the method's weak
   point; a click or a phasey moment on wide descending slurs is exactly SWAM's fault. WG6 is
   there for it, and the waveguide is the fallback.
6. **The player is half the realism.** A perfect horn played by a mechanical breath is a
   VL1 on velocity alone. The phrase shapes must be fitted from references we barely have.
7. **CPU for brass sections.** 16 brass players with shocks and 2× could reach a quarter of a
   core; sections may need a lighter tier that the ABX accepts.
8. **The full papers were not read today.** No PDF could be read as text, so Scavone's thesis,
   Guillemain 2005, Myers et al. 2012, Hirschberg 1996 and Fletcher 1975 are cited from
   abstracts, course notes or secondary pages. The builder reads them before the design is
   fixed.

**Open questions for the owner:**

- The instrument's name (*Ventus* is a placeholder).
- Whether an e-mail to MTG about Good-sounds' licence may be sent in his name.
- Whether ADR 0042 should accept Iowa MIS's "without restrictions" terms, at least for a blind
  kit that stays on his machine.
- Whether to commission a CC0 saxophone session (his money; a player, a room, a day), and when.
- The identification test as the gate (§5.1), and "at most 10 of 16, twice" as the pass.
- Counsel's reading of Casio's US 10,347,222 and a check of EP 2 079 080's validations before a
  wind ships.

**Not verified today** (NV above): flute vibrato as AM (Fletcher 1975); every HAL-only paper;
Hirschberg's shock-wave paper and Myers's brassiness, beyond citations; the licences of ViSQOL,
CDPAM and OpenWInD; the brass in TinySOL; the Sample Modeling patents' numbers; Roland's
claims; the full Good-sounds licence; MTG's other Freesound files beyond one per instrument.

---

## 9. Sources

### Literature and course notes

- Wolfe, J., UNSW Music Acoustics: saxophone, clarinet, flute and brass acoustics, the
  saxophone tract pages, clarinet articulation, loudness.
  https://newt.phys.unsw.edu.au/jw/saxacoustics.html ;
  https://newt.phys.unsw.edu.au/jw/SaxTract.html ;
  https://www.phys.unsw.edu.au/jw/SaxTractSounds.html ;
  https://newt.phys.unsw.edu.au/jw/clarinetacoustics.html ;
  https://newt.phys.unsw.edu.au/jw/fluteacoustics.html ;
  https://phys.unsw.edu.au/jw/brassacoustics.html ;
  https://newt.phys.unsw.edu.au/jw/clarinet-articulations.html ;
  https://newt.phys.unsw.edu.au/jw/loudness.html ;
  https://newt.phys.unsw.edu.au/jw/Rhapsody-in-Blue.html
- Scavone, G., MUMT 618 notes, week 10 (conical bores, cyclone, cylindrical saxophone).
  https://caml.music.mcgill.ca/~gary/618/week10/node16.html (and nodes 11, 18, 19, 21)
- Scavone, G. (1997). PhD thesis, Stanford, STAN-M-100. https://ccrma.stanford.edu/~gary/thesis.html
- Smith, J. O., *Physical Audio Signal Processing*: single reed, tone holes, conical bores,
  lips. https://ccrma.stanford.edu/~jos/pasp/Single_Reed_Instruments.html ;
  https://ccrma.stanford.edu/~jos/pasp/Tonehole_Modeling.html ;
  https://ccrma.stanford.edu/~jos/pmupd/Conical_Bores.html ;
  https://ccrma.stanford.edu/~jos/pasp04/Modeling_Lips_Mouthpiece.html
- Scavone & Cook (1998), ISMA 98, 197–202. https://ccrma.stanford.edu/~jos/tonehole/tonehole.html
- van Walstijn & Scavone (2000), ICMC, 465–468. https://ccrma.stanford.edu/~jos/wdth/wdth.html
- McIntyre, Schumacher & Woodhouse (1983), JASA 74, 1325–1345.
  https://www.damtp.cam.ac.uk/user/mem2/papers/MUS-ACOUST/
- Chen, Smith & Wolfe (2008), *Science* 319, 726, doi 10.1126/science.1151411; (2009) JASA
  126, 1511–1520; (2011) JASA 129, 415–426; (2012) JASA 131, 722–727.
  https://repository.sutd.edu.sg/esploro/outputs/journalArticle/Saxophonists-tune-vocal-tract-resonances-in/9911764609846 ;
  https://repository.sutd.edu.sg/esploro/outputs/journalArticle/Pitch-bending-and-glissandi-on-the/9911654209846 ;
  https://repository.sutd.edu.sg/esploro/outputs/journalArticle/Do-trumpet-players-tune-resonances-of/9911763409846
- Taillard & Kergomard (2015), Acta Acustica u. w. Acustica 101, 279–291. https://arxiv.org/abs/1307.6325
- Szwarcberg, Vergez, Colinot & Jousserand (2024). https://arxiv.org/abs/2411.18185 ;
  Forum Acusticum 2023, https://arxiv.org/abs/2401.05751
- Almeida, Vergez & Caussé (2007), JASA 121, 536–546. https://arxiv.org/abs/physics/0607011
- Verge & Hirschberg (1996), ASA 132nd meeting. https://www.auditory.org/asamtgs/asa96haw/5aMU/5aMU6.html
- Terrien, Vergez & Fabre (2013), JSV 332. https://arxiv.org/abs/1207.7136 ; Terrien et al.
  (2014). https://arxiv.org/abs/1403.7487 ; Auvray et al. (2015). https://arxiv.org/abs/1601.05545
- Adachi & Sato (1996), JASA 99, 1200–1209; ATR TR-H-0177.
  https://results.atr.jp/35th/techreport/TR-H-0177/index.html
- Berjamin, Lombard, Vergez & Cottanceau (2017), Acta Acustica 103(1).
  https://dael.euracoustics.org/landing_pages/aaua/52300.html
- Myers et al. (2012), JASA 131, 678–688, doi 10.1121/1.3651093. https://core.ac.uk/download/28964818.pdf (NV)
- Vergez & Rodet (2001), ICMC. https://dept-info.labri.fr/~mrobine/TMJV/4.Synthese_Realiste/biblio/ICMC01VergezRodet.pdf (NV)
- Bilbao (2011), DAFx, brass valves. https://dafx.de/paper-archive/details/L_6rPtwCFNIgElNK7o_sNg ;
  NESS brass. https://www.ness.music.ed.ac.uk/archives/systems/brass-instruments-2.html
- Guillemain & Terroir (2006), DAFx. https://dafx.de/paper-archive/details/PLEWm2CpiDZ4Xbwpm7LzNg
- Silva et al. (2006), clarinet lattice. https://arxiv.org/abs/0901.1640 ; Silva et al. (2007),
  modal formulation. https://arxiv.org/abs/0705.2803
- Barthet, Kronland-Martinet & Ystad (2006), DAFx. https://dafx.de/paper-archive/details/y0KS08Mf_gUSYnktAJg9dg
- Pàmies-Vilà, Hofmann & Chatziioannou (2018), Front. Psychol. 9:617.
  https://pmc.ncbi.nlm.nih.gov/articles/PMC5936989
- Timmers & Desain (2000), ICMPC. https://www.mcg.uva.nl/mmm-2003/papers/mmm-35/mmm-35.html
- Nishimura, Kato & Ando (2001), Acoust. Sci. & Tech. 22(3), 227–238.
  https://www.jstage.jst.go.jp/article/ast/22/3/22_3_227/_article
- Engel et al. (2020), DDSP. https://arxiv.org/abs/2001.04643 ; Magenta Tone Transfer.
  https://magenta.tensorflow.org/tone-transfer ; Wu et al. (2022), MIDI-DDSP.
  https://arxiv.org/abs/2112.09312 , https://github.com/magenta/midi-ddsp
- Tablas de Paula, Smith, Välimäki & Reiss (2026). https://arxiv.org/abs/2604.12878
- Rozzi & Ferroni (2026), TubeLab. https://arxiv.org/abs/2609.22468
- STK licence and headers. https://raw.githubusercontent.com/thestk/stk/master/LICENSE ;
  https://raw.githubusercontent.com/thestk/stk/master/include/Saxofony.h ;
  https://raw.githubusercontent.com/thestk/stk/master/include/BlowHole.h
- NV, cited but not read: Keefe (1982) JASA 72; Levine & Schwinger (1948) Phys. Rev. 73;
  Hirschberg et al. (1996) JASA 99; Msallam et al. (2000) Acta Acustica 86; Fletcher (1975)
  JASA 57; Guillemain, Kergomard & Voinier (2005) JASA 118; Guillemain (2004) EURASIP JASP;
  van Walstijn & Campbell (2003) JASA; Ernoult et al. (2021) Acta Acustica 5, 47; Auvray,
  Ernoult & Fabre (2014) JASA 136; Fréour et al. (2016) Acta Acustica 102(6); Grey & Moorer
  (1977) JASA 62; Risset & Mathews (1969) Physics Today 22(2); de la Cuadra (2005) Stanford
  PhD; Chaigne & Kergomard (2016); Fletcher & Rossing (1998).

### Products: vendors, manuals and support

- Audio Modeling: https://audiomodeling.com/blog/the-journey-of-audio-modelingtm-and-the-swam-technology ;
  release notes https://kb.audiomodeling.com/support/solutions/articles/206000050989-swam-solo-woodwinds-release-notes ;
  PolySWAM https://kb.audiomodeling.com/support/solutions/articles/206000082861-how-do-voicing-algorithms-work-and-why-do-they-introduce-a-small-latency- ;
  ownership https://kb.audiomodeling.com/support/solutions/articles/206000041740-who-is-the-owner-of-the-swam-technology- ;
  KVR https://www.kvraudio.com/product/swam-saxophones-by-audio-modeling
- Sample Modeling: https://legacy.samplemodeling.com/tech ; https://www.samplemodeling.com/
- Modartt: https://www.modartt.com/airteq ; https://www.modartt.com/pianoteq_overview
- Aaron Venture: https://aaronventure.squarespace.com/infinite-brass
- Spitfire legato: https://support.spitfireaudio.com/en/articles/11815898-legato-insights-legendary-low-strings-and-sparkling-woodwinds

### Reviews

- Sound On Sound: SWAM (Stewart 2019) https://www.soundonsound.com/reviews/audio-modeling-swam-solo-instruments ;
  Sample Modeling Trumpet (2009) https://www.soundonsound.com/reviews/sample-modelling-trumpet ;
  solo winds and brass (2012) https://www.soundonsound.com/reviews/sample-modeling-solo-winds-brass ;
  VL1 (Russ 1994) https://www.soundonsound.com/reviews/yamaha-vl1 ;
  VL70-m (1996) https://www.soundonsound.com/reviews/yamaha-vl70m and https://www.soundonsound.com/reviews/yamaha-vl70m-0 ;
  Arturia Brass (2006) https://www.soundonsound.com/reviews/arturia-brass ;
  Session Horns (2013) https://www.soundonsound.com/reviews/native-instruments-session-horns ;
  Pianoteq 7 (2021) https://www.soundonsound.com/reviews/modartt-pianoteq-7 ;
  BBC SO (2019) https://www.soundonsound.com/reviews/spitfire-audio-bbc-symphony-orchestra ;
  Berlin Woodwinds (2013) https://www.soundonsound.com/reviews/orchestral-tools-berlin-woodwinds ;
  Cinematic Studio Brass (2019) https://www.soundonsound.com/reviews/cinematic-studio-brass
- Synth and Software (Batzdorf 2025): https://synthandsoftware.com/2025/01/audio-modeling-swam-instruments-the-synth-and-software-review/
- SonicScoop (Wang 2020): https://sonicscoop.com/?p=87084
- MusicRadar / Computer Music: VL1 retrospective https://www.musicradar.com/news/tech/blast-from-the-past-yamaha-vl1-634920 ;
  Arturia Brass 2 https://musicradar.com/reviews/tech/arturia-brass-2-245172 ;
  WIVI https://www.musicradar.com/reviews/tech/wallander-instruments-wivi-v2-191838 ;
  VHorns https://musicradar.com/reviews/tech/acoustic-samples-v-horns
- Audiofanzine on WIVI: https://en.audiofanzine.com/ensemble/wallander-instruments/WI-Visual-Instruments-Brass-1/editorial/reviews/what-s-a-wivi.html

### Patents

- https://patents.google.com/patent/US4984276A/en ; US5212334A ; US5448010A ; US5248844A ;
  US5272275A ; US5276272A ; US5438156A ; US5521328A ; US5508473A ; US7534953B2 ; US7872190B2 ;
  US10347222B2 ; US10297239B2 ; US10199023B2 (each at https://patents.google.com/patent/<number>/en)
- EP 2 079 080: https://data.epo.org/publication-server/rest/v1.2/patents/EP2079080NWB1/document.pdf
- Stanford OTL on the 1989 Yamaha licence: https://web.stanford.edu/group/OTL/documents/0103_au92.pdf

### References and datasets

- VCSL: https://github.com/sgossner/VCSL ; VSCO 2 CE: https://github.com/sgossner/VSCO-2-CE ,
  https://versilian-studios.com/vsco-community/
- MTG on Freesound: https://freesound.org/people/MTG/packs/ ; e.g.
  https://freesound.org/people/MTG/sounds/359187/ ; MTG Solo Sax SFZ:
  https://github.com/sfzinstruments/MTG.SoloSax/
- Good-sounds: https://zenodo.org/records/820937 ; CSUC re-deposit DOI 10.34810/DATA2314
  (https://b2find.eudat.eu/dataset/e21cc003-ab9a-5437-a748-d20c6c58f90b); mirdata loader
  https://mirdata.readthedocs.io/en/latest/_modules/mirdata/datasets/good_sounds.html ;
  vibrato dataset https://zenodo.org/records/1016050
- Karoryfer: https://github.com/sfzinstruments/karoryfer.weresax ,
  https://github.com/sfzinstruments/karoryfer.bear-sax ,
  https://github.com/sfzinstruments/karoryfer.war-tuba ; https://shop.karoryfer.com/pages/free-bear-sax
- Iowa MIS: https://theremin.music.uiowa.edu/MIS.html ;
  https://theremin.music.uiowa.edu/MISaltosaxophone.html
- TinySOL: https://zenodo.org/records/3685367 ; OrchideaSOL: https://zenodo.org/records/3740399
- Filosax: https://dave-foster.github.io/filosax ; https://zenodo.org/records/5643734
- Medley-solos-DB: https://zenodo.org/records/3464194 ; NSynth:
  https://magenta.tensorflow.org/datasets/nsynth ; URMP:
  https://labsites.rochester.edu/air/projects/URMP.html ; CBFdataset: https://zenodo.org/records/5744336
- Philharmonia: https://philharmonia.co.uk/audio-sound-samples/
- Wikimedia Commons growl: https://commons.wikimedia.org/wiki/File:Sax_growl.ogg
- TU Berlin: directivity https://depositonce.tu-berlin.de/handle/11303/6305.2 and
  https://arxiv.org/html/2307.02110v1 ; Beethoven 8 anechoic
  https://depositonce.tu-berlin.de/items/version/197
- Aalto anechoic: https://users.aalto.fi/~ktlokki/Sinfrec/sinfrec.html
- Ixox Flute: https://sfzinstruments.github.io/woodwinds/ixox_flute ; SSO:
  https://sfzinstruments.github.io/orchestra/sso
