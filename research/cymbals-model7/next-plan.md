# Tympanum's struck cymbals: the next plan (written 2026-12-06, round 45)

## Why a new plan

On 2026-12-06 the owner took the ride's blind test (`F:\projects\cantus-work\listen\r45-tympanum\ride\index.html`: the bow, bell and edge at three strengths, recording against the struck plate) and **told the recording from the model every time**. That held even where our judge (`pair.py --plate`, `gates.py`) said the struck bow and edge were 2–3 dB per cell closer to the recording than the recorded tables are.

This is round 43's lesson again (MODELLING.md: four cymbal deliveries sounded wrong with every spectral test green). The method of rounds 43–45 cannot be tuned into a cymbal that passes the ear:
- identify modes from recordings;
- fit decays and weights per band;
- stand in for the nonlinearity with a slow amplitude drift.

His words: *"necesitamos otro plan para rehacer los discos, un mejor análisis de lo original para modelarlo en función de lo real… una nueva estrategia más poderosa de análisis, interpretar lo analizado a lo real para simularlo bien."*

**Decision (integrator, 2026-12-06):**
- Cymbal tuning stops.
- Under model 7 the cymbals play the recorded tables again, while the drums stay struck, until a plate passes his blind test.
- The bell family (ADR 0174 amendment) stays in the code, off.
- This plan is for a later session; the owner suggested it may suit a more capable model.

## What we know (do not re-derive)

Read `research/cymbals-model7/` (README, `design/`, `reports/`), `docs/round43/tympanum.md` (the plate sections), `docs/round45/tympanum.md`, ADRs 0168, 0169, 0173 and 0174, and MODELLING.md (M1–M36). In short:
- A cymbal's diameter cannot be recovered from its sound. Only the ride is triangulable.
- The mode set above ~1 kHz must be generated, not identified: the analysis runs out of order at 87.5 modes/kHz.
- The decay ladder peaks around 0.7–1.4 kHz and falls more than a decade above. No single σ(f) law bends like that.
- The bell is not "the bow's modes struck elsewhere". 40 of its 67 lines sit on the bow's lines, but they decay 1.6–4.9× longer below 410 Hz and 0.46–0.8× above 850 Hz.
- The plate's top rings too long on every zone: +7 to +16 dB at 3.2–6.3 kHz after a second (BACKLOG 1b).
- DRSKit's files fade out over their last 22.5 %. Below 160 Hz is bleed and the stand. The ambience mics are non-linear rooms.
- What made the ride "más real" on 2026-12-01 was amplitude movement (a 3 dB drift per mode), not the mode set.

## The strategy

### 1. A perceptual judge, calibrated on the owner's ear (first, before any model)
- Build an auditory-model distance:
  - gammatone or ERB filterbank;
  - envelope modulation filterbank (0.5–64 Hz), since the shimmer, beating and "wash" live there;
  - roughness and fluctuation strength;
  - the temporal evolution of the spectral centroid and spread over 0–8 s;
  - the attack's first 20 ms at full resolution.
- Compare it with learned metrics (ViSQOL, CDPAM, an embedding distance from a pretrained audio model).
- **Calibrate it on his blind-test answers:**
  - Every pair he told apart must score as different.
  - Pairs he could not tell apart (once some exist) must score as close.
- Keep his ABX logs as a dataset (`F:\projects\cantus-work\listen\` and `respuestas.txt`).
- A judge that disagrees with his ear is not used to tune.

### 2. Analysis by synthesis, not identification
- Fit a parametric plate to each recording with **differentiable synthesis**: DDSP-style modal bank plus filtered noise, written in a framework with autodiff (JAX or PyTorch). The loss is the calibrated judge plus multi-resolution STFT and loudness terms.
- The parameters must have physical meaning: thickness and profile, the bell's dome, the hole and the felt, the contact stiffness, loss per band, the coupling strength. The fit should then generalise to other strengths and zones instead of memorising one take.
- Validate on held-out takes (another strength, another zone) before anything reaches his ear.

### 3. The physics the current model lacks: nonlinearity
- A cymbal's shimmer and its crash "bloom" come from **geometric nonlinearity**. Large deflection couples the modes, and energy cascades from the struck band upward over hundreds of ms (wave turbulence).
- The real model is the **von Kármán plate**:
  - finite differences (Bilbao, *Numerical Sound Synthesis*, ch. 13–14, energy-conserving schemes);
  - or modal with cubic coupling coefficients (Ducceschi & Touzé, the modal approach to the von Kármán plate and its turbulent cascade);
  - for shells, Chaigne, Touzé and Thomas on gongs and cymbals.
- It is expensive (cores per stroke), **but Tympanum already bakes** (ADR 0169). Simulate offline, with time to spare, then play the bake. Real-time cost stops mattering; quality first, as the owner decided (`decision-tympanum-quality-first`).
- Fit the nonlinear plate through the same analysis-by-synthesis loop, so its free parameters (thickness profile, damping, contact) come from the recordings, judged by the calibrated judge.

### 4. Better references
- The owner may be able to record cymbals:
  - several known cymbals (maker, size, weight);
  - close, overhead and room mics;
  - strokes at several strengths and zones;
  - a choke, and a hi-hat at several openings.
- One such session outweighs any amount of analysis of DRSKit. Write the recording guide (positions, levels, a slate per take) for him when this plan starts.
- Meanwhile look for permissively licensed multitrack cymbal libraries (CC0 or CC BY 3.0/4.0, ADR 0042) with per-strike, per-zone takes and no editorial fades.

### 4b. The owner's direction on references (2026-12-06)
*"No creo que podamos ganar con grabaciones en el mercado… veo más la oportunidad en algo modelado; eso aún nadie ha hecho algo realmente bueno y realista."*

Recordings are therefore **ground truth for analysis only**. They are never shipped and never distributed. The product is the model. The owner does not need to record anything. The starting references, found 2026-12-06 (check each licence before use; measure-only files stay local, as with the CC BY 2.5 violin):
- **University of Iowa MIS, cymbals** (theremin.music.uiowa.edu/MIScymbals.html and the 2012 set): strokes recorded in an **anechoic chamber**. The plate without a room is the best ground truth for the fit.
- **DrumGizmo kits:** MuldjordKit (CC BY 4.0, up to 16 channels); CrocellKit and Aasimonster (licences to confirm). Several cymbals with close, overhead and room mics and many velocity layers, from the same family as DRSKit.
- **Freesound quartertone packs:** separate bow, bell and edge strokes with velocity in the file name; licence per file.
- **Voxengo Drum Service cymbals:** 96 kHz, 4 stroke strengths per piece; "as is", so measure only.

### 5. The gate
- A plate ships only when the owner, blind, cannot tell it from the recording above chance.
- Track it as "16 trials, at most 10 right" per zone and strength; a binomial p > 0.05 against guessing.
- The calibrated judge decides what goes to his ear. Only his ear decides what ships.

## Order of work, when this plan starts
1. Build the perceptual judge and calibrate it on his existing answers. This is the cheap step that tells us whether the rest will be judged correctly.
2. Run analysis by synthesis on the linear modal plate as a baseline. Measure how far the best linear plate can get according to the judge; if it cannot get close, nonlinearity is proven necessary.
3. Fit the von Kármán plate offline, then bake it.
4. Run his blind test, ride first, then hi-hat and crash.

## Where the code stands (round 45)
- `pulsus_struck_plate*.rs`: the linear plate, two lanes, zones, the bell family (off), the level law and the choke.
- Tools: `tools/tympanum-phys/` (`plate_zones.py`, `bell_shape.py`, `bell_glow.py`, `emit_plate.py`, `gates.py`, `pair.py --plate`, `golden_delta.py`).
- Model 7's golden (ADR 0173) guards the drums. The cymbal rows will be re-blessed when the plates are switched off under model 7.
