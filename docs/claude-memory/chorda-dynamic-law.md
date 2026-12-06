---
name: chorda-dynamic-law
description: "Round 44 measured a real piano's dynamic law (2.4-3.4 at C2-C4) vs Chorda (1.87-2.21); c19 (felt_soft 0.5) approved by the owner's ABX 2026-12-04 for beta.20; his sweeter-piano mode idea for later"
metadata:
  node_type: memory
  type: project
  originSessionId: 4829f3c9-bec4-4bbb-a6ab-3957ae8fd6b3
  modified: 2026-12-03T14:24:10.037Z
---

Measured 2026-12-03 on `r44/chorda-law` (commits 038185a37 … d42c1377a, **not merged**):
`docs/round44/piano-dynamic-law.md`, tool `tools/chorda-voicing/piano_law.py`, probe
`probes/c16/law.sh`, listening page `tools/chorda-voicing/pp_page.py` →
`F:\projects\cantus-work\listen\r44-pp\escuchar.html` (48 clips; **awaiting the owner's ear**).

- **A real piano opens ~2 dB of top per dB of body**: the law (energy over 2 kHz against energy
  under it, across a note's velocity ladder) reads **2.4–3.4 from C2 to C4**, flattening to
  1.6–2.7 by C6, on bitKlavier Grand at two mic positions and the Salamander, their own files.
  It is a **lower bound** — the soft layers' high band stops falling at −59…−62 dB, the
  recording's floor. One note at one point spans **17–27 dB**, not the ~40 dB usually quoted for
  a piano (that figure is the softest note's pp against the loudest note's ff, across the keyboard).
- **Chorda model 2 reads 1.87–2.21** and is *inside* the real range at C5–C6. The sweep it was
  tuned against ran C5–C8 until round 44 extended it to C2 — it is right where the old measurement
  looked. At C4, 20 dB under its own ff, it is **13–18 dB too bright at the same loudness**:
  easing off lowers the volume without softening the tone.
- **`felt_soft` is the knob** (in the voicing since round 40, defaults to 1.0 = off): it leaves the
  hardest stroke's balance unchanged to 0.1 dB while the softest falls 9–13 dB. `felt_soft=0.2`
  plus `vmin=1.9` reads 2.87/2.83/2.21/2.48 at C2–C5. **`felt_p` is refuted** — raising the felt
  exponent makes the law worse at every note and swells the loudness span +27→+41 dB at C4.
  The action's noises (knock, landing, blow) change the law by 0.01, i.e. nothing.
- **Caveat for any judgement against a sampled reference:** Salamander's own sfz carries
  `amp_veltrack=73`, which Exemplar applies to SFZ 1's formula as **10.8 dB of gain flat in
  frequency**, so the rendered reference is dynamically wider than the piano it was recorded from.
  Removing it restores the files' own law within 0.1–0.4. Our own packs write `amp_veltrack=0`.
  For *judging*, render the reference with `amp_veltrack=0`; the user's pack keeps its own file.

Related: [[decision-chorda-like-salamander]], [[round-44-polish]], [[feedback-work-standards-r36]].

**Candidate 19, applied 2026-12-03 at the owner's word ("aplica el candidato y hazme un ABX")** on
`r44/chorda-law` (commits 52537c085, f5308921f; **not on master**): `felt_soft` 0.5 from A0 to E4
(faded by E5), `vmin` 1.4, `vmin_treble` 0.712×0.95/1.4 (top octave = c18's). DSP_VERSION 23, pin
`0x0b65_ad31_7bcb_e422`, c18 named and pinned. Law C2 2.51, C3 2.43, C4 2.00 (c18 2.20/2.12/1.81);
matched-loudness score 5.74 → 2.87. **One named regression**: the bass's mf floor between partials
1.22 → 1.84 (too clean). Felt 0.2 reached the grands (1.82) but made the bass 9–16 dB too clean;
vmin 1.9 made C4's pp brighter. Blind kit **abx5-10a2aba846** (`F:\projects\cantus-work\listen\ABX-Chorda19.zip`,
key in `chorda-abx19-key`): the extra part (c18 vs c19) decides. Shipped c18 fails tuning gate 2 at
91–98 (+5.0) — pre-existing. Report: `docs/round44/chorda-c19.md`.

**Owner's verdict, 2026-12-04 (kit abx5-10a2aba846, on headphones): c19 ships in beta.20.** His
word: "pongamos la versión nueva sin problema".
- c19 vs c18: he could not tell them apart (11/16, p = 0.105; he answered "b" 14/16 times).
  Preference was "same" in all 6, and both catch trials passed.
- c19 vs the Salamander: still distinguishable (15/16). Preferences went Salamander 4, c19 1, same 2.
- His notes are for later, not this release:
  - the Salamander is sweeter, with more mids; ours is more metallic and bright;
  - a wood-like hammer-mechanism squeak in the "top" phrase's first notes;
  - he wants a voicing mode that emulates the sweeter piano while keeping today's sound.
- The JSON is in `F:\projects\cantus-work\listen\chorda-abx19-results\`. Told cantus-1e and
  cantus-a3 (who owns r44/chorda-law).

**Level fix, 2026-12-04 (228a07c5b, DSP_VERSION 24):** Linux preset_render caught c19 lifting
Chorda's factory presets +0.77 dB (21 past +2 LU). c19's spec now trims `output` 0.03995 → 0.036561;
pin `0xd10c_aa03_90f5_89d6`; law tests compare with `c18_level()`. The 12-03 "preset_render passes on
Windows" was a stale test binary still holding c18 (cargo did not rebuild it) — see
[[gotcha-stale-test-binary]]. Verdict recorded in docs/round44/chorda-c19.md + BACKLOG.

Linux verified 2026-12-05: r44/integration a90685721 (contains 228a07c5b) passed WSL whole workspace 8 877 / 0 failed / 234 ignored, and release rehearsal 47473957153 plus the tag's run 47507939363 were green on Linux, Windows and macOS. c19 ships in beta.20 at DSP_VERSION 24.
beta.20 PUBLISHED 2026-12-05 by cantus-52 (public tag at 5eb4a8ed, run 47507939363 green on 3 OS, site on beta.20); private master cbfa01c1d holds all of round 44 + docs/next-session.md (round 45). New branches base on it.
