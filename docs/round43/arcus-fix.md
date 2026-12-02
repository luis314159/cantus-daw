# Round 43 — `arcus-fix`: Arcus rests as good as new, and sits at the library's level

*Branch `r43/arcus-fix` (worktree `C:\projects\daw-r43\arcus-fix`, from `r43/integration`
5ce107ce0). Two Arcus defects the kind-wide tests listed as pending when Arcus joined `ALL`
(`docs/round43/arcus-ship.md`), fixed before beta.19 without touching its tone, bow model or
body — the owner is judging the timbre in a blind ABX. ADR 0157's two r43:arcus-fix
amendments; `DSP_VERSION` 22.*

## 1. The rest

**What the contract found, measured here.** `inst_contract`'s `at_rest::arcus` listed two
faults. Neither was a decaying stage: every Arcus stage (radiation, sympathy, body, upper body,
the match EQ, the output's cuts) already lets go to exact zeros on the control grid.

- *Never at rest* (`default #2`: a cello at its defaults, 30 s of silence): a voice in
  *Hold*, its key never let go. In legato a note held under a slur's later note is no longer a
  voice's own — the voice moved on, the allocator keeps the older note in its stack. `choke`
  choked only a voice's own note; a choke of the held-under note never reached the allocator,
  which kept it for ever, glided back to it at the next release and never let its voice go —
  a stuck note, bowing on. The random patches' "no rest" within their 4 s were long rings
  (sympathy, the bass's pizzicato), not required by the contract, and all rest given time.
- *Not as good as new*: (a) the contract's history leaves the controllers at 0, and Arcus's
  dynamic follows the mod wheel or pressure **once it has moved** (`Controls::dynamic`) — a
  unit whose wheel sits at its bottom is not a new one, whose wheel never moved. That is the
  player's input, not the instrument's memory. Handing the new and reset twins the same
  controllers took every "differs" failure away on the contract. (b) A finer fuzz on the DSP
  (below) found what notes leave on a voice: a pizzicato re-plucked after a rest differed from
  a new instance's from its first sample, by about 1e-6 of its level (the string's delays and
  loss, the bow's place and way, the stroke's shape, the vibrato's walk, the rate it ran at).

**The fix** (`cantus_dsp::arcus`):

- `Arcus::choke` lets a note that is not a voice's own go as its note-off would.
- A rested Arcus is **renewed before its next note** (`renew_at_rest`, at `note_on`, only
  when `at_rest()` and something has played): the played voices made as new in place —
  `Voice::renew`, `BowedString::renew`, `pair::Second::renew`, `upper::Rate::renew`,
  `upper::Decimator::renew`, each rebuilt by the same constructor a new one uses, around the
  heap it keeps (no allocation; a new and a renewed one cannot drift, there is one field
  list) — the allocator's slots and clock (`voices::Allocator::renew`), the still stages
  reset, the player's memories of the last notes cleared. `reset` renews every voice the same
  way (it used to `clear` them). Nothing changes before a rest: no pinned render moved.
- The contract's twins made new or reset are handed the controllers where the history left
  them (`last_controls`); `REST_PENDING` is empty.

Effect: an idle Arcus is at rest once its last note has rung out, so the engine skips it as it
does every other kind; the next note after silence is a new instance's to the bit. **CPU at
rest was not measured** (no timing measurements on this machine now): the skip is the
engine's generic `at_rest` path, which every kind already uses; a ratio test (Arcus idle
after a phrase against the same project with no Arcus, timed beside it) should be run in a
quiet window if a number is wanted.

**Tests** (`crates/cantus-dsp/src/arcus_tests_rest.rs`, 5): a default Arcus, new or come to
rest, writes exact zeros (blocks of 1 … 4096) — the null; a note choked under a slur, and a
double stop's second string choked, let it rest; after random histories (notes, chokes, every
articulation, CC1/CC11/breath/aftertouch, bend, the pedal, pressure, all-notes-off) on 19
settings (every instrument × technique of the variety, a fiddler's pair with sympathy, the
four instruments' defaults), four seeds each, the next notes equal a new instance's **at
tolerance 0**; one history, its 10 s of silence and the wake are the same bits in blocks of
1, 37, 256, 4096 and random; and a renewed (and a reset) instance's whole state — every
field's `Debug`, telemetry and scratch lanes apart — is a new one's.

## 2. The level

**Before** (r43:arcus-ship): a new Arcus (legato cello, `gain` 0) at **−27.3 LUFS** on the
staging triad, **−8.6 LU** from the reference (−18.7 ± 4.5); **19 of 39 presets** outside the
browser's ±2 LU windows — the violins' bowed +2.8 … +3.2 LU, the bowed basses −4.5 … −6.5,
the plucks +2.1 … +4.0, the viola's tremolo −2.4 (and the cello's MPE at −2.1 on this tree).

**Why the windows and the music phrase disagreed.** Both measures side by side
(`arcus_level_e2e`'s new `both_level_measures_table`, ignored): on the music phrase
(`arcus_level`, a cantabile line with CC1 in each instrument's register) every bowed preset
sat at −21 ± 0.4; on the browser's lead phrase (velocity-only, C4–C5) the violins read 4 LU
over the cellos they equal in music, and on the bass phrase's short notes a bowed bass reads
5 LU under its role, which itself sits 2 LU over the lead. No gain puts all four instruments
at one music level *and* inside the windows (the fit was searched: infeasible even at a 2 LU
spread).

**The fix — a gain stage only** (ADR 0157's level amendment):

- Each instrument's output trim (`InstrumentSpec::trim_db`, after the cuts, nothing after it)
  lifted by round 42's plain preset `gain`: `arcus::tables::LIFT_CELLO_DB` 8, `LIFT_BASS_DB`
  8, `LIFT_VIOLIN_DB` 5.9, `LIFT_VIOLA_DB` 4.4 dB; every preset's `gain` lowered by it. A new
  Arcus at `gain` 0 plays at one level in music whichever instrument.
- Each preset then moved as little as puts its role phrase within 1.8 LU of its role's target
  (net moves: the violin's bowed −1.1 … −1.4, the bass's bowed +2.9 … +4.8 dB, the plucks
  −0.1 … −2.3, the viola's tremolo +0.6, the cello's double stops and MPE +0.2 / +0.4, the
  Fiddle −0.2, the violin's tremolo −0.1; the other 14 unchanged).
- `arcus_level` holds each **instrument's** presets within 1.5 LU of each other in music, at
  its level (`arcus_level::level`: violin −0.8, viola −0.1, cello −0.4, bass +3.8 LU from
  −21) — the nearest the windows allow; the pass-5 bug it guards was 6–7 LU.
- `tools/arcus/presets.sh fit` (`fides_listen … arcus`) fits to those levels and then into
  the window, so a refit keeps both.

**After**:

| | before | after |
|---|---|---|
| new Arcus (cello, `gain` 0) on the staging triad | −27.3 LUFS (−8.6 LU) | **−19.3 LUFS (−0.6 LU)** |
| presets outside the browser's ±2 LU | 19 of 39 | **0** (all within ±1.84) |
| bowed presets in music, per instrument | one family, spread 0.80 LU | cello 0.75, bass 1.38, violin 1.32, viola 0.40 LU |
| a bass pizzicato chord, velocity 127, `gain` 0 | — | −2.7 dBFS peak (`inst_arcus`) |

The lift is proved a gain alone: `upper_tests::the_lift_is_a_gain_and_nothing_else` renders
each of the seven pinned cello and bass renders at `gain` 0 and at `gain` −lift — exactly
+8.0000 dB apart, the largest difference from the scaled render under 1e-7 of its peak
(9.6e-8 at a peak of 1.07). **`DSP_VERSION` 22**; `LOWER_HASHES` and `PASS6_HASHES` re-made
for the lift only (the rest's renewal moved none of them). No golden hash, no other kind.

## 3. The two demos

Their mixes were made against the old levels; each Arcus track's channel trim takes back its
preset's net move, so every insert and the strings' bus see what they saw: *Canon in D* both
violins +1.4 dB, the double bass −3.3; *Cedar Creek* the fiddle +0.2, the bass +0.1. Drives
untouched (4.5 and 6.6 dB).

Rendered whole (`render_demos -- C:/projects/daw-r43/listen/arcus-demos-fix --whole fiddle
canon`) and compared sample by sample with `C:\projects\daw-r43\listen\arcus-demos\`:

| | old | new | old − new, re old |
|---|---|---|---|
| *Cedar Creek* whole | −14.2 LUFS, −1.18 dBTP | **−14.2 LUFS, −1.18 dBTP** | −72.3 dB |
| Fiddle / Double bass (Arcus) | −15.0 / −19.7 LUFS | −15.0 / −19.7 | −72.0 / −71.9 dB |
| Banjo, Guitar, Drums | −23.0, −23.7, −27.4 | the same | bit-identical |
| *Canon in D* whole | −14.1 LUFS, −1.25 dBTP | **−14.1 LUFS, −1.33 dBTP** | −14.6 dB (the continuo) |
| Violin I / II, Viola, Cello, Double bass (Arcus) | −18.0 / −18.1, −20.1, −20.1, −20.7 | the same | −71.0 … −71.7 dB; the cello bit-identical |
| Continuo (Chorda) | −27.2 | −29.0 | +2.3 dB — not this branch |

Every Arcus stem keeps its level to 0.000 dB and differs from the old by about −71 dB (the
tenth-of-a-dB gains summed in another order). The continuo differs because the old files were
rendered (2026-11-30 20:21) before arcus-ship's last commit put the baroque Chorda at A = 440
(79de527c6, 2026-12-01): a different pitch, not a level; this branch touches no Chorda file.
The demos tests: `levels` (fiddle bars 42–50 −13.9 LUFS, the canon's 16–24 −13.2; whole songs
−14.2 / −14.1), `master_drive` (the set drives still land −14.18 and −14.09 LUFS under −1.2
dBTP), and the suite (14 passed, `every_track_of_every_demo_is_heard` and
`every_demo_plays_at_one_concert_pitch` among them).

## 4. Suites run (Windows, this branch)

- `cantus-dsp --lib`: 1 560 passed, 0 failed, 122 ignored.
- `cantus-engine`: `inst_contract` 55 (no kind pending), `inst_arcus` 9, `rt_memory` 68,
  `tuning_instruments` 12, `arcus_image` 1.
- `cantus-ui`: `preset_render` 1 (+1 filtered), `instrument_reference` 1, `arcus_level_e2e`
  2 (with the table), `arcus_ship_e2e` 2, `arcus_pick_e2e` 2, `demos` 14 (+3 ignored, run:
  `levels` and `master_drive` for both songs).
- `cargo clippy -p cantus-dsp -p cantus-engine -p cantus-ui --all-targets -- -D warnings`;
  `rustfmt` file by file on every touched file.
- **Not run**: the Linux check in WSL, the whole `cantus-ui` suite, any timing measurement.

## 5. What remains

- **The owner's ear** (`docs/beta-checklist.md`, *Ronda 43 — Arcus en reposo y a su nivel*):
  the two songs in `arcus-demos-fix\` should sound as before; a new Arcus should now sit with a
  new piano or synth; the bowed basses sit about 4 LU over a cello in a legato line at equal
  faders — what the browser's bass window asks of a bow that speaks slowly on short notes.
  If he finds them hot, the music levels are one constant each (`arcus_level::level`) and the
  default one per instrument (`LIFT_*_DB`).
- **For the integrator**: `DSP_VERSION` 22 is taken here; if another round-43 branch (the
  Tympanum builder's) bumps it too, the rows merge into one number. `voices::Allocator::renew`
  is new and shared by no other instrument yet.
