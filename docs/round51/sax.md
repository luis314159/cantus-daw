# Round 51 — sax: Calamus, the saxophone in the engine

Branch `r51/sax`. The decision is ADR 0193 and the plan `docs/winds/port-plan.md`. The
reference is `tools/soundlab/subjects/winds-sax/modal_sax.py` v15. Schema 107.

## What a user gets

- **Calamus** in the instrument picker, under *Other instruments*: an **alto** or a **tenor**
  saxophone, modelled. It is the reference's reed loop on the bore's computed modes, radiated
  through the bell, and played by the reference's player.
- **One reed.** A new note tongues the last one shut, and its tail rings out. A key outside the
  range is moved by octaves into it, and the display says so.
- **Velocity is the dynamic**: pp at 32, mf at 64, ff at 112. Or a breath controller (CC2) or
  the expression pedal (CC11) moves it continuously (*Dynamic from*).
- **Controls**:
  - *Air* («Aire», 0–12 dB);
  - *Vibrato* (0–40 cents) and its rate (3–7 Hz);
  - *Bend range*, *Transpose*, *Fine*, *Seed*, *Gain*.

  Each one at its default changes no sample.
- **Four factory presets**: *Alto, plain*, *Alto ballad*, *Tenor, plain*, *Smoky tenor*.
- **The editor** is a plain kit panel. Its display shows the note, the instrument, the dynamic
  and the range. Its face is a placeholder, brushed brass and pearl. The seam for the design
  round's scene is `views::inst::calamus::scene`.
- **The credit** for the CC BY recordings the colour and the levels were measured from is in
  *Help ▸ About* and in THIRD-PARTY-NOTICES.

## Where it is

| Crate | What |
|---|---|
| `cantus-dsp` | `calamus.rs` and its parts: `_reed` (loop, decimator), `_bore` (tables, FFT, radiation), `_player`, `_noise`, `_voice`, `_resample`, `_unit`, `_unsw` (the UNSW constants alone), the generated `_data.rs`, `_rad.bin`, `_tuning.rs`; tests `_tests`, `_tests_engine`, `_golden_tests`; `examples/calamus_render.rs` |
| `cantus-core` | `inst/calamus.rs` (`InstrumentKind::Reed`, its parameters) |
| `cantus-engine` | `inst/calamus.rs` (the unit), `listen_fork.rs` (800 KB); tests `inst_calamus`, `calamus_image`, `rt_memory`'s Calamus case, the contract's `per_kind` |
| `cantus-project` | schema 107, `migrate_106_to_107`, `fixtures/v107.cantus`, `schema_107_keeps_the_saxophone` |
| `cantus-ui` | `views/inst/calamus.rs`, `kit/skin/calamus.rs`, the picker, the choices' words, `locales/areas/calamus.{en,es}.txt`, About's credit; test `calamus_e2e` |
| `cantus-ai`, `cantus-bench` | the catalogue's entry, the bench's name |
| `tools/soundlab/subjects/winds-sax/port/` | `emit_calamus.py`, `loop_ref.py`, `tune_calamus.py`, `calamus_tuning_rs.py`, `gate_calamus.py` |
| `xtask` | the notices' paragraph |
