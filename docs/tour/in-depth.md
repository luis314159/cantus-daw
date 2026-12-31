# In depth: what the latest versions added

[Cantus](../../README.md) · [The tour](README.md) · [Instruments](instruments.md) · [Effects](effects.md) · [Every feature](features.md) · [In depth](in-depth.md)

The highlights above, at full length. How to read the references: **ADR** numbers are the
decision records in [`docs/adr/`](../adr/) (one per structural choice, with its tests);
a **round** is one development cycle, recorded in [`docs/STATUS.md`](../STATUS.md); a
**beta** (beta.14, beta.15…) is a public release on the
[releases page](https://github.com/luis314159/cantus-daw/releases).

- **A saxophone, a conductor's score, new faces, five themes** (beta.26). **Halitus** is an alto and a tenor
  modelled from the reed to the bell (ADR 0193): young, close to a real one on a held note,
  not yet compared over whole phrases. 54 effects and instruments were redrawn one by one,
  and the whole window with them. Stained Glass, Obsidian & Marigold, Talavera, Aurora and
  Neon Rain are the new themes. The Score pane reads a folder or the whole song on one page
  (ADR 0202), edited across its staves. One track plays the notes of another; an audio interface that
  stops is looked after, and the take saved first; exports read the true peak exactly.
  [All of it](../releases/v0.1.0-beta.26.md).
- **A new look, drawn by hand: Slate** (ADRs 0108, 0111). Three whole-window directions were
  drawn from blank sheets beside FL Studio, and Slate was chosen: a calm grey-blue room, panels
  set apart by value rather than lines, one azure accent spent only on state, your track
  colours as a stripe and a tint until a track is selected, Barlow Semi Condensed with
  figures that never shift. Every icon is drawn for each size it sits at; **316 track icons**
  in 17 families; a top bar in one row; the mixer and its inspector, the cables (four styles),
  the piano roll's keyboard, the rack and the browser redrawn; logo #03. **Slate Lapis** —
  Slate in a night-blue room, lapis on the selection and the logo's gold on the clock, the
  playhead and the loop — is the default; Slate itself, Graphite and gold and Studio ink sit
  beside it, each dark and light, with the ten themes of
  earlier versions redrawn in its system and four new ones — twenty-four, each measured easy
  to read. Delay has a window of its own. It costs no frames: the whole window draws no more
  than before, and nothing redraws at rest.
- **Easier every day** (ADRs 0109, 0110, 0113, 0114). A control moved by automation, a
  modulator, a controller or a VCA says so and how to take it back; the help line is never
  empty and no word is cut off; recent instruments and effects one right-click away; every
  area folds, maximises and is reached from the keyboard. The arrangement gains **sections**,
  **folders**, a mode per automation lane, a track's own icon, and a tool row — Select, Draw,
  Slice, Erase, Mute, Zoom — with **Follow**.
- **Sounds for every style, heard before you choose** (ADRs 0098–0101, 0104). **Factory
  presets** for every unit (more than 750 today), tagged by style and role, each one levelled and checked by a test, auditioned on
  a phrase or on your own clip before it touches the song — and **heard on the
  [website](https://cantusdaw.com/#units)** before you download anything.
  - **Chorda, model 2**: mics, lid and room, shown as a piano in its room rendered in 3-D.
  - **Sectio** slices a loop across Exemplar's keys.
  - **Pulsus** gives every pad its own output and effect chain.
  - **Two sound packs of our own**, public domain (CC0), downloaded when you ask.
- **Measured against FL Studio and REAPER, wins and losses alike** (ADRs 0102, 0106, 0107).
  On the same quiet laptop, like against like (beta.14): on an empty song Cantus's window is
  ready in **0.76 s** against REAPER 7.85's 1.76 s, on a beat starter in **0.77 s** against FL
  Studio 24.1.2's 2.49 s, and it is done working sooner. **At rest it uses less CPU than both**
  (1.1–1.5 % of a core against REAPER's 2.3–3.7 %, 2 % against FL Studio's 6.6 %): a channel
  whose effects hear silence stops running them, to the same bits. It still holds **more
  memory** than both. Round 39's engine makes its parts as the song needs them: beta.14 holds
  **140 MB** on an empty song and **143 MB** on the beat starter (237 and 239 in beta.13),
  against REAPER's 62 and FL Studio's 133: still behind both. The
  [scorecard](../scorecard/README.md) says so, with the method to repeat every number.
- **The recording mode** (ADR 0092). *Prepare to record* bakes every strip that feeds the
  master and leaves only what you record live, so a heavy song plays at a low buffer: on the
  development machine, 64 tracks with effects went from 224–590 % of each block's time
  live to 2–4 % in the mode, with no disk underrun in a minute at any buffer from 32 to 1024
  frames. Mix controls stay live; leaving gives the song back bit for bit.
  [More below](README.md#the-recording-mode--the-whole-song-baked-only-your-take-live).
- **A professional studio** (ADRs 0093–0097). VCA faders, mixer snapshots and scene cues; an
  audio editor with a spectrogram, noise reduction by profile and declick; outboard synths
  and effects on time after an automatic latency ping; Mackie Control and HUI surfaces;
  ARA 2 plug-ins on audio clips.

- **A look drawn by hand, FL Studio first** (ADR 0024). Every knob, fader, meter, slot and
  window frame is painted by Cantus's own vector kit, crisp at any zoom from 75 % to 200 %
  and on 4K. Thirty-four themes, **Slate Lapis** by default (ADR 0111); the taskbar icon is the Cantus
  mark, in the colour you choose.
- **An FL-style mixer with cables.** Drag from a strip's port to another strip (a send, the
  only output with Ctrl, a sidechain key with Alt), pre- or post-fader sends, a routing
  matrix (Alt+F9), submixes, groups and a per-channel sheet in the inspector.
- **Linked clips and a clip browser.** A copied pattern stays the same clip until you make
  it unique; the clip browser (Alt+F5) shows every clip as a tile to drag in or paint with
  (B), as in FL's playlist.
- **Forty-three effects, two controllers and thirteen instruments of its own** — now with
  **Fides**, the physical-modelling resonator (plucked, bowed and struck strings, bars,
  plates, membranes, bells and glass), **Nitor** (one-knob enhancer), **Tympanum**, the
  acoustic drummer (modelled kits with microphones you move, recorded
  multi-mic kits, each mic on its own strip), **Chorda** playing recorded pianos too, with its
  own mixer, **Cribrum** (auto filter), **Fragor** (distortion pedals), **Lapsus** (time
  shaper), **Vetus** (lo-fi), **Libra** (utility), **Tabula** (pedalboard), **Saltus**
  (pitch), **Arca** (amp), **Rota** (rotary speaker), **Loquax** (vocoder), **Fractus**
  (glitch sequencer), **Caelum** (shimmer reverb), **Vinculum** (bus compressor), **Lenis**
  (resonance suppressor), **Cedo** (ducker), **Purus** (repair) and **Comparatio** (reference
  comparator), the controllers **Tactus** (X-Y pad) and **Calculus** (formula), and **Aula**,
  a convolution reverb at zero latency (ADR 0112) — researched against the best on the market
  and measured — [each one shown below](instruments.md), with what it does — plus free sound
  packs, among them the **Salamander Grand Piano**, streamed from disk.
- **Each unit wears its own face** (ADR 0074): its colour, material, controls and the
  display that tells its story, drawn in vectors in light and dark themes. The CLAP and
  VST3 versions wear the same face in any DAW; *Units wear their own faces* switches back
  to the plain look.
- **The score from the piano roll** (ADR 0075). A clip or a track as an engraved staff —
  spelled in the song's key, beamed and tied as an engraver would — beside the piano roll
  or in a pane of its own; edit on the staff, export **MusicXML** and vector **PDF**, print.
- **A session view, in sync, with per-note expression** (ADRs 0076–0080). Live's clip
  grid beside the arrangement (Tab), played from the keyboard, the mouse, MIDI learn or a
  Launchpad or APC; **Ableton Link**, **MIDI clock** and **MTC** in and out; **MPE** from the
  controller to the piano roll's per-note lanes and the instruments.
- **AI that works with you, on your computer** (ADRs 0081–0086). Claude and the other
  assistants drive Cantus through **MCP**, every change one undo step and edits asked
  first; **stem separation** and **audio to MIDI** by models downloaded from their makers
  when you ask; a **mastering assistant** that proposes a chain of our own effects per
  platform.
- **Works with the market's DAWs.** Hosts **CLAP and VST3** plug-ins; ships its own effects as
  **CLAP/VST3** for any other DAW, bit-identical to the native ones; **MIDI files**, **stems**
  and **DAWproject** in and out.
- **Fast, and tested to stay fast.** An audio thread that never allocates, nothing redrawn
  when nothing moves, and more than 8 000 tests — null tests that hold offline renders bit-identical
  to playback, golden images that hold the look, and a frame budget that fails the build
  when the UI gets slow.
