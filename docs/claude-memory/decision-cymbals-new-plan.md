---
name: decision-cymbals-new-plan
description: "Owner 2026-12-06 told the struck ride from the recording on every blind trial. Cymbal tuning stopped; under model 7 cymbals play recorded tables; a new plan (perceptual judge calibrated on his ABX, analysis by synthesis, von Kármán plate baked, better references) waits for a later and maybe stronger session"
metadata:
  node_type: memory
  type: project
  originSessionId: 2bde5368-13f8-40a3-852b-513e7004bf3a
  modified: 2026-12-06T16:57:42.402Z
---

On 2026-12-06 the owner took the r45 ride blind test (`F:\projects\cantus-work\listen\r45-tympanum\ride\index.html`). He wrote: *"He atinado todas… necesitamos otro plan para rehacer los discos, un mejor análisis de lo original… quizás esto lo podamos hacer después con un modelo más listo que tú… una nueva estrategia más poderosa de análisis."* That happened although the judge said the struck bow and edge beat the tables by 2–3 dB per cell.

Decided (integrator, under his excellence mandate):
- Cymbal tuning stops.
- Under model 7 the cymbals play the **recorded tables**, while kick, snare and toms stay struck.
- The plate and bell-family code stay, off.

The plan is `research/cymbals-model7/next-plan.md` (r45/tympanum 3cf9f6b58). In order:
1. A perceptual judge (auditory model, modulation spectrum, attack), **calibrated on his ABX answers**. A judge that disagrees with his ear never tunes.
2. Analysis by synthesis: a differentiable modal plate plus noise fitted to recordings with that judge as the loss.
3. Geometric nonlinearity: the von Kármán plate (Bilbao FD / Ducceschi–Touzé modal), simulated offline and **baked** (ADR 0169), so real-time cost does not matter.
4. Better references: his own multitrack cymbal recordings if he can make them.

The gate: his blind test at chance (16 trials, at most 10 right).

**Why:** spectral and statistical gates kept passing plates his ear rejects (rounds 43 and 45). The missing piece is the nonlinear energy cascade, plus a judge tied to his perception.

**How to apply:**
- Do not launch more cymbal tuning with the old method.
- When cymbals come back, start from next-plan.md, step 1.
- Do NOT ask him to record cymbals; he said the free references suffice (see below).

See [[decision-tympanum-quality-first]], [[round-43-tympanum]], [[round-45]].

**Owner, same day:** recordings are for analysis only, never shipped ("no creo que podamos ganar con grabaciones… la oportunidad está en algo modelado"). He need not record anything. Start references: Iowa MIS anechoic cymbals, DrumGizmo kits (MuldjordKit CC BY 4.0, 16 ch), Freesound quartertone zones, Voxengo (measure only). Plan section 4b (r45/tympanum 25196e3b1).
