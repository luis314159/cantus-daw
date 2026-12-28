# What stands between Cantus and excellent

*Requested by the owner on 2026-10-05 after round 19 ("agrega al backlog lo que debemos
para ser excelente"). Written from an honest assessment: the engineering is first-rank
(real-time safety, bit-identical renders, 1 400+ tests, a FabFilter-class effect family,
eight native instruments, professional recording); what is missing is mostly what only
**use** reveals, plus a set of features every top DAW has. Ordered by what pays most.
Each item says how we will know it is done.*

## 0. The final goal: undeniably the best DAW in the world (set by the owner, 2026-10-07)

*The owner: "The final goal is the best DAW in the world, among the free ones and the
commercial ones. Maybe not reachable at first, but in the future — in objective terms
(features, performance…). How much it is used is another matter we will work on in
parallel, but what we seek is that it can be undeniably said to be the best."*

"Undeniably" means **measured and published**, not claimed. This section defines the
scorecard, then lists what no other section of this backlog covers yet.

### 0.1 The scorecard — how we will know

A public, reproducible comparison (`docs/scorecard/`, re-run every release) against the
leaders: **FL Studio, Ableton Live, Bitwig Studio, Logic Pro, Cubase/Nuendo, Pro Tools,
Studio One, Reaper**, and the free ones (**Ardour, LMMS, Zrythm, Waveform Free**).

| Dimension | What is measured | "Best" means |
|---|---|---|
| **Performance** | DAWbench-style DSP and VI tests (§4b), the most tracks/plug-ins at 64/128/256 frames, round-trip latency, startup and project-load time, RAM, UI frame time with 200 tracks | first in every row on the same machine |
| **Audio quality** | summing null tests, offline = real time, deterministic renders, aliasing/THD of every effect and instrument against the references, 64-bit paths where they matter | provably transparent where it should be, and better-measured colour where it should not |
| **Stability** | crash rate per hour of use (opt-in reports), a plug-in crash never takes the session, 24-hour soaks, zero data loss in recovery tests | the lowest crash rate published by any DAW |
| **Features** | a matrix of every feature the leaders have (this backlog's §3–§3d and §0.2), each "have / better / missing" | no row "missing" against any leader; "better" in most |
| **Workflow speed** | timed tasks (a beat from scratch, a vocal comp, a mixdown, a stem export) by testers on each DAW | fastest median time on most tasks |
| **Built-in content** | instruments and effects judged blind against the leaders' stock ones (and against Serum/Vital, Kontakt, FabFilter, Valhalla) | preferred blind in most pairings |
| **Openness** | open source, open formats (DAWproject, CLAP/VST3 both ways), every platform, free | unique — no commercial DAW can match it |

*Round 37:* the **Features** dimension is published (`docs/scorecard/features.md`: 97 rows,
Cantus and twelve DAWs from their current manuals, each cell sourced) and the cross-DAW
start-up harness exists (`tools/scorecard/startup.ps1`); the measured dimensions follow with
their method (ADR 0102). The cross-DAW performance runs wait on REAPER being installed on the
owner's machine (FL Studio 24.1.2 is).

### 0.2 What the leaders have that no section above covers yet

- **Clip launching / session view** (Ableton, Bitwig): a grid of clips and scenes for
  live performance and sketching, recorded into the arrangement; follow actions.
  **Done in round 33** (ADRs 0076–0077, schema 46, keymap 14): the session view, follow
  actions, recording into slots and into the arrangement, clip envelopes, MIDI learn, and
  the Launchpad Mini MK3/X/Pro MK3 and APC mini mk2/APC40 mkII grids.
- **A modular environment** (Bitwig's Grid, Reaktor, Max for Live): build instruments and
  effects from modules inside the DAW, with polyphony and sample-accurate modulation.
- **Modulators everywhere** (Bitwig): LFOs, envelopes, step sequencers, followers, MIDI
  and math modulators on any parameter of any device, hosted plug-ins included.
  **Done in round 28** (ADR 0057, schema 28): LFO, envelope (from notes or an audio
  level), follower, steps and random on tracks, strips and the master, each driving up to
  32 parameters with bipolar depths over the automation, one level of nesting, *Modulate…*
  on every parameter control (a test opens every native editor and fails on one without
  it), Alt+drag for a depth, *Bake to automation*; hosted plug-ins' parameters are
  automation and modulation targets, delivered at their sample offsets. **Still open:**
  MIDI modulators (CC, pitch bend, pressure as sources driving any parameter) and math
  modulators (a formula, Fruity Formula Controller's role — §3b *Automation controller*).
  *Idea (2026-10-15, leaders' report):* the follower modulator is its own few lines
  (`cantus_core::modulator::eval::Follower`); dynfx's shared `dynfx_follow` could replace
  it, so one follower serves Impetus and the modulators.
- **Immersive and surround audio** (Logic, Nuendo, Pro Tools, Studio One): 5.1/7.1.4,
  **Dolby Atmos** beds and objects with an ADM BWF export, binaural rendering for
  headphones, ambisonics.
- **Video** (Logic, Cubase, Reaper, FL): a video track, frame-accurate sync, timecode,
  scoring to picture, export with the video.
- **Notation** (Logic, Cubase, Studio One): a score editor, lead sheets and chord
  symbols, print/MusicXML export.
- **Comping** of takes (Logic, Pro Tools, Studio One): swipe comping across loop takes,
  lanes per take, comp regions with crossfades (round 19 has takes — check what is left).
  **Done in round 28** (ADR 0058, schema 29): seam crossfades rendered in the engine
  (equal-power, 10 ms by default, per seam or for every seam), seams that move as a unit,
  quick swipe, alternate comps (*Comp A ▾*: switch, new, rename, delete), flatten and
  *flatten and merge* (a bounce, the takes kept), grouped comping by mixer group, and a
  swipe that keeps a window's pitch edits.
- **Post-production** (Pro Tools, Nuendo): AAF/OMF import/export, ADR tools, loudness
  for broadcast (EBU R128/ATSC A/85 reports), batch processing, a clip/region list.
- **Scripting and extensibility** (Reaper's ReaScript, Ableton's Max, Bitwig's
  controller API): a scripting API (Lua or WASM, sandboxed) for actions, tools and
  controller scripts; a package manager for community scripts and themes (ReaPack-style).
- **Sync and networking**: **Ableton Link**, MIDI clock and MTC in/out, OSC, **MIDI 2.0**
  and MPE end to end, network audio (AES67/Dante later).
  - *Round 33 (ADRs 0078–0079): Ableton Link (Rust, crate `cantus-link`), MIDI clock and
    MTC in and out are done. Left: OSC, network audio.*
  - *Round 33 (ADR 0080): MPE end to end is done; MIDI 2.0 has its resolution in the model
    and the translation layer (UMP per-note messages). Left, sized in the ADR: the UMP
    transport — Windows MIDI Services, ALSA UMP, CoreMIDI event lists, with MIDI-CI
    (≈ 2–3 weeks); CLAP `CLAP_EVENT_MIDI2` out (≈ 1 week); per-note controllers beyond
    bend, pressure and timbre (≈ 1 week, a schema bump).*
- **Tuning**: microtonal scales (Scala files, MTS-ESP), per-note tuning in the piano roll.
  - *Round 40 (the owner, 2026-11-13): microtuning for Chorda and Tympanum, for professionals, as an
    advanced option (designed; proposed for round 41, `docs/next-session.md`). One project tuning
    every pitched instrument follows, with a per-instrument override; Scala `.scl`/`.kbm` and
    MTS-ESP (client and master), tested with outside files and dumps. Chorda: diapason, historical
    temperaments rotated to any key and presets by key, stretch as a technician tunes it, unison
    width per register, a per-key editor with a strobe tuner, recorded pianos resampled per zone.
    Tympanum: each piece in semitones and cents shown as Hz and note, the two heads' tension apart,
    the toms tuned to the song's key, cymbal size or pitch. Default equal temperament at 440 Hz,
    null to the bit; about one builder-round and a half.*
- **Hardware integration**: external instruments and external effect inserts with
  automatic latency ping, CV/gate out through DC-coupled interfaces, per-device I/O presets.
- **Collaboration and safety of work**: project versions and snapshots (a history you can
  browse and branch), cloud backup, a collaboration mode (share a project, merge changes),
  bundled project export with every sample for moving between machines.
- **Touch and other form factors**: a touch-friendly mode (tablets, touch laptops), a
  remote/companion app for transport and mixing.
- **Sampling and sound design depth**: a slicer and sampler at Simpler/Sampler/Kontakt
  level (multisample mapping, round robins, scripting), a granular instrument, a physical
  modelling family, a drum sampler with per-pad chains (FL's FPC, Ableton's Drum Rack).
- **Pattern workflow** (FL's own strength): patterns and pattern clips, the step sequencer
  for every channel, the channel rack's graph editor — at least FL's depth, since FL is our
  reference.
- **Mixer depth**: unlimited routing with a routing matrix view, mixer snapshots and
  recall, VCA, per-strip oversampling switch, a channel strip à la SSL/Neve, "mix scenes".
- **Assistive intelligence** (Logic's Session Players, Mastering Assistant, Stem Splitter;
  Studio One's chord track): detailed in §7 (AI); listed here so the scorecard counts it.

### 0.3 The parallel track: people using it

Not the objective scorecard, but needed alongside it (the owner: "we must take care of
that in parallel"): the public beta and its feedback loop (`docs/BETA.md`), a website, a
community (forum/Discord), tutorials, presets and sounds made by the community, creators
who show what Cantus does, translations, and an honest public changelog. §6 covers the
product side.

**Done when** the scorecard, re-run on a release, shows Cantus first or tied-first in every
dimension against every leader — and anyone can re-run it and get the same answer.

### 0.4 The order after round 29 (requested 2026-10-20)

*The owner asked where Cantus stands against the market once round 29 lands, and what it
needs next, in order. The answer, in short: at the level of FL Studio Producer / Ableton
Standard in what people use every day (recording and comping, the arrangement, the piano
roll and channel rack, an FL-class mixer, automation and modulators, warp and a tempo map,
MIDI learn, freeze, isolated plug-ins), ahead in openness, price and a few built-in tools
(the pitch editor and Tonus, our effects exported as plug-ins, published exactness tests),
and behind in platforms, Ableton's session workflow, professional studio integration,
content and maturity. Nothing of that is measured yet: until the scorecard (§0.1) runs it
is an impression. The order below is the integrator's recommendation; the owner decides.*

1. **The public beta** (`docs/BETA.md`, `docs/beta-checklist.md`): the owner's hardware
   tests (UMC in duplex, ≥ 3 interfaces), complete songs, code signing, the public
   repository, the tag. Real users find the gaps no review can — nothing replaces it.
2. **Know where we stand, measured** (§0.1, §4b, §4e): the feature matrix against every
   leader (have / better / missing, from their current manuals), and the first measured
   runs on the owner's machine — a DAWbench-style comparison with REAPER and FL Studio,
   load and start-up times, a long soak. The performance work of §4b follows what it shows.
3. **The daily gaps an FL or Ableton user hits first** (one round): automation write /
   touch / latch and the piano roll's CC, pitch-bend, velocity and release lanes (§3
   *Automation*); arpeggiator, chord and scale tools as note effects, scale highlighting
   and snap, groove templates (§3 *MIDI*, §3e item 2); crossfades between overlapping clips
   and clip gain envelopes (§3 *Editing*); a command palette, an undo history panel,
   project and track templates (§3 *Workflow*); effects that sound on insert (§3b, option
   B, decided 2026-10-16).
4. **Other platforms** (§2): Linux first, then macOS (the owner, 2026-10-10) — macOS is
   where most Ableton, Logic and Bitwig users are, so it is what the market notices most;
   testing it needs a Mac (the owner's, or a CI runner and a tester). **Decided
   2026-10-20: round 30 is the platform round** — releases for Windows, Linux and macOS at
   its end. Round 29 ships Windows as planned. For macOS the owner can borrow a Mac, and
   will buy the Apple developer licence (signing, notarisation) and more GitHub Actions
   minutes (a subscription, or making the repository public) if they are needed.
5. **Ableton's core and live work** (§0.2): session view (clips and scenes, follow
   actions, recorded into the arrangement), Ableton Link, MIDI clock and MTC in and out,
   MPE end to end, then MIDI 2.0.
   **Done in round 33** except MIDI 2.0's transport (sized in ADR 0080).
6. **The professional studio** (§1, §0.2, §3, §3c, §4c): ARA 2 hosting (Melodyne and
   others inside Cantus; **round 36, ADR 0097: slice 1 built — clips bound to an ARA 2 VST3 plug-in play its render, its state saved, undo kept; slices 2–3 (its editor view and edits in undo, out of process) open**), Mackie Control / HUI surfaces, external instruments and effects
   with an automatic latency ping, the recording mode (§4c step 3), an audio editor
   (Edison-class: destructive edits, spectral view, noise reduction), mixer snapshots and
   VCA faders.
7. **Content and instruments** (§3e, §5): Chorda's sound by ear first (decided 2026-10-16),
   then §3e's order (the slicer, Pulsus's per-pad outputs and chains, spectral and granular
   Exemplar, physical modelling…), a larger free sound library and presets — the leaders'
   biggest visible advantage after platforms.
   **Done in round 37** (ADRs 0098–0101, 0104): Chorda model 2 with its perspective and its
   scene, Sectio, Pulsus III's per-pad outputs and chains, 511 presets heard before they are
   chosen and on the website, Cantus's own packs on demand — except the owner's ears (Chorda's
   third ABX, the kits and presets) and Sectio's 95 % target (§3e).
8. **Extensibility and safety of work** (§0.2): a sandboxed scripting API with a package
   manager, project versions and snapshots, bundled export, then collaboration.
9. **Assistive intelligence** (§7): the MCP server (phase B, with the demo builder's
   wishlist), stem separation, a mastering assistant — **done in round 34**; players that
   follow chords.
10. **The wider professional field** (§0.2): video, notation, surround and Atmos,
    AAF/OMF and loudness reports, microtonal tuning, a touch mode, a modular environment.

*Measured, round 37 (2026-11-04, `docs/scorecard/features.md`):* against the eight commercial
leaders' current manuals, Cantus is missing or partial in **22 rows** a leader has. Round 37
closes three (the slicer, per-pad outputs and chains, preset audition) — **done**. By how many leaders
have each, the next are: **convolution reverb** (7), **ripple edit / insert time** (6), **clip
groups** (6), **AU hosting** (5), **ARA out of process** (5), **a video track** (5), **surround
and Atmos** (4), a granular/spectral Exemplar (4), a step sequencer per melodic channel (4),
then ghost notes, physical models, scripting, project versions, AAF/OMF, multiple
arrangements, MIDI 2.0's transport, AAC, vocal synthesis and chord-following players. Only
Cantus documents an MCP agent interface (with Ardour's experimental one), open source, and
bit-exact determinism.

## Resumen (español)

**El orden después de la ronda 29 (§0.4, pedido el 2026-10-20).** Tras la ronda 29 Cantus
queda al nivel de FL Producer / Ableton Standard en lo diario, por delante en apertura,
precio y algunas herramientas integradas, y por detrás en plataformas, el flujo de sesión
de Ableton, integración de estudio profesional, contenido y madurez — sin medir aún. Lo que
falta, en orden recomendado (tú decides): **(1)** la beta pública (tus pruebas de hardware,
canciones completas, firma, repositorio público); **(2)** saber dónde estamos, medido: la
matriz de funciones contra cada líder y la comparación de rendimiento con REAPER y FL;
**(3)** los huecos diarios: modos de automatización escribir/tocar/enganchar y carriles de
CC en el piano roll, arpegiador/acordes/escalas, crossfades entre clips y envolventes de
ganancia, paleta de comandos, historial de deshacer, plantillas, efectos que suenan al
insertarlos; **(4)** Linux y luego macOS — decidido el 2026-10-20: la ronda 30 es la de plataformas, con releases de Windows, Linux y macOS al final; **(5)** vista de sesión (clips y escenas), Ableton
Link, reloj MIDI/MTC, MPE; **(6)** estudio profesional: ARA 2, superficies Mackie/HUI,
hardware externo con medición de latencia, el modo de grabación (§4c paso 3), un editor de
audio, snapshots y VCA; **(7)** el sonido de Chorda, más instrumentos y una librería de
sonidos mayor (hecho en la ronda 37: Chorda modelo 2 y su escena, Sectio, Pulsus III, 511
presets que se oyen antes de elegir y en la web, los paquetes de Cantus; faltan tus oídos); **(8)** scripting, versiones del proyecto, colaboración; **(9)** IA: servidor
MCP, separación de stems, asistente de masterización; **(10)** video, partitura, surround y
Atmos, AAF/OMF, microtonalidad, modo táctil, entorno modular.

**La meta final (§0)**: ser, sin discusión, el mejor DAW del mundo —entre los gratuitos y
los comerciales— en lo objetivo: una tabla de puntaje pública y reproducible contra FL,
Ableton, Bitwig, Logic, Cubase, Pro Tools, Studio One, Reaper, Ardour y los demás
(rendimiento, calidad de audio, estabilidad, funciones, velocidad de trabajo, contenido,
apertura), más lo que aún no cubre este backlog: clip launcher, entorno modular,
moduladores en todo (hecho en la ronda 28, salvo los moduladores MIDI y de fórmula),
audio inmersivo/Atmos, video, partituras, comping (hecho en la ronda 28), posproducción,
scripting, Link/OSC/MIDI 2.0, microtonalidad, hardware externo, versiones y colaboración,
modo táctil, muestreo profundo, patrones al nivel de FL y más mezcla. En paralelo: que la
gente lo use (beta, comunidad, tutoriales). **(6a)** El sitio cantusdaw.com (y cantusdaw.studio) con
backend: descargas, manuales, paquetes de sonidos, actualizaciones servidas desde nuestro
dominio y un conteo de usuarios sin telemetría (descargas, consultas de actualización
anónimas, registro opcional).

Lo que nos separa de "excelente", en orden: **(1)** uso real — hacer canciones completas
con Cantus y corregir cada fricción; **(2)** probar con hardware real (tu Behringer UMC,
otras interfaces, ASIO dúplex); **(3)** las funciones que toda DAW top tiene y aún no:
warp y pista de tempo, automatización (ronda 20), instrumentos externos (ronda 20), MIDI
learn, crossfades, congelar pistas, marcadores, un editor de audio; **(3b)** más efectos: pedales de distorsión y fuzz, chorus, flanger, un multiefecto tipo Distructor, corrección de afinación (tipo Newtone), manipulación de tiempo (tipo Gross Beat/NewTime), controlador de automatización por fórmula, clipper, analizador tipo Wave Candy, controlador X-Y, separador de transitorios, procesador de transitorios, y el resto de la familia que tienen las DAW más profesionales — en la ronda 28 llegaron el chorus (Concentus), el flanger (Flexus), el phaser (Phasis), el trémolo y autopaneo (Tremor), el vibrato (Vibrans), el modulador en anillo (Anulus), el desplazador de frecuencia (Translatio), el modelador de volumen (Fluctus), el clipper (Tonsor), el procesador de transitorios (Impetus), el separador de transitorios (Discrimen), el analizador (Speculum) y el afinador Tonus; **(3c)** un editor de afinación y tiempo para grabaciones, nivel Melodyne (notas como bloques, deriva, vibrato, formantes, timing; no destructivo; luego polifónico y ARA 2) — hecho en la ronda 28, salvo lo polifónico y ARA 2 (ARA 2: su primera parte en la ronda 36 — un clip vinculado a un plug-in ARA suena con su render, su estado se guarda y el deshacer lo conserva; faltan la ventana del editor del plug-in y sus ediciones en el deshacer, y ejecutarlo aislado); **(3d)** un afinador automático en tiempo real (tonalidad y escala, notas a elegir o desde MIDI, velocidad de corrección, formantes, baja latencia para monitorear al grabar) — hecho en la ronda 28: **Tonus**; **(3e)** más instrumentos, tras una investigación verificada (FL Studio 2026, Live 12.4, Logic 12, Bitwig 6.1, Reason 14, Fender Studio Pro 8, Cubase 15 y los mejores plug-ins; licencias y patentes comprobadas), en este orden: un cortador de muestras (tipo Slicex) dentro de Exemplar, arpegiador y herramientas de acordes y escala como efectos MIDI, terminar Pulsus con salidas y cadenas de efectos por pad, un piano de cola modelado (ahora por guías de onda y física publicada; el método de Modartt se evaluará cuando expire su patente estadounidense, verificada vigente hasta el 2027-10-20; revisión legal antes de publicarlo, que cubra también siete patentes activas de resonancia de piano de Casio, Kawai y Yamaha) — **Chorda**, hecho en la ronda 28; quedan la prueba a ciegas y la revisión legal (tuyas) y Chorda II (micrófonos, tapa, voicing por tecla), modos espectral y granular en Exemplar (el nivel del Sampler de Bitwig 6.1), resonadores por modelado físico (cuerdas, láminas, membranas), guitarra sobre el modelo de cuerda de Gravis con rasgueo en el piano roll, resíntesis aditiva para Partes (tipo Harmor), secciones orquestales con muestras CC0, un coro de vocales por formantes (el canto con letra después, cuando exista una voz grabada para Cantus con licencia libre: hoy no hay ninguna) y batería acústica multimicrófono (DRSKit, mezclada a estéreo al instalarla, en la ronda 28; los faders por micrófono esperan instrumentos con varias salidas); solo contenido CC0 bajo demanda hasta que decidas sobre CC-BY (Sonatina y Philharmonia quedan fuera), y más (chiptune, bucles tocables, sintetizador de texturas, MPE); **(4)** rendimiento con
sesiones grandes y un rendimiento por encima del mercado (procesamiento anticipado, motor multinúcleo, congelado automático en segundo plano, SIMD, benchmark publicado contra las demás DAW); **(5)** contenido (librería de sonidos, presets);
**(6)** configuración de audio directa (un chip siempre visible con interfaz, driver, frecuencia y buffer; asistente de primer uso; conectar y usar); un versículo de la Reina-Valera (1909, dominio público) en el idioma configurado en cada arranque (activado por defecto, con opción de apagarlo); producto: instalador, actualizaciones, firma de código, manual y tutoriales,
macOS/Linux; **(4c)** modo de grabación de alto rendimiento: un botón manual que pre-renderiza cada canal que entra al master (con efectos y automatizaciones, justo antes del fader) y deja el motor solo leyendo y sumando audio, para bajar el buffer sin cortes; el canal que graba sigue en vivo, el master y los controles de mezcla (fader, paneo, mute, solo) se eligen en vivo o bloqueados, y todo lo demás se bloquea con un aviso permanente hasta salir del modo; **(4d)** la GPU como acelerador opcional y configurable (exportar/congelar, convolución larga, trabajo espectral e IA, y un modo mixto CPU+GPU sobre el procesamiento anticipado; siempre con respaldo en CPU), tras un prototipo medido; **(4e)** el motor frente al mercado, para evaluar e investigar: una comparación medida tipo DAWbench contra REAPER y FL Studio, aislamiento de plug-ins, procesamiento anticipado, escala probada (200 pistas con 50 plug-ins de terceros, 10 minutos en vivo con interfaz real), división de voces para el resto de instrumentos y la extensión thread-pool de CLAP, warp/time-stretch, ARA 2, surround/Atmos, Linux y macOS, y modelos loom del núcleo concurrente; **(6d)** pedidos del dueño (2026-10-07): copiar/pegar (Ctrl+C/X/V) en el piano roll y el arreglo; clips enlazados (copiar un clip de instrumento o de audio da *el mismo clip*: editar uno cambia todos) con la opción "Hacer único"; mezclador con cableado entre canales como FL Studio y sin efectos del canal en la vista extra grande; un tema nuevo blanco con detalles azules (por defecto, con logo nuevo) y un tema oscuro con detalles azules; **(6e)** la barra superior al estilo de FL (hecha en la ronda 28); **(6h)** pedidos del dueño (2026-10-26): un diseño propio para cada plug-in nuestro, con su estilo, como los de FL; y los plug-ins externos abren su editor nativo, con un interruptor a la vista de Cantus de sus parámetros y la opción de guardarla como predeterminada por plug-in; **(7a)** pedido del dueño (2026-10-27): una voz cantada que funcione como instrumento — notas MIDI y letra a voz cantada, con la investigación del dueño en `research/ai/singing-voice.md` (evaluar OpenUtau con DiffSinger frente a ACE Studio, español e inglés primero, licencias de cada componente); seguir evaluando y construirlo después; **(6i)** pedido del dueño (2026-10-29; ronda 35): un personaje animado sobre la interfaz que baila al compás (la idea del Fruity Dance de FL, con personajes nuestros), animado con clips de automatización, moduladores, MIDI learn o notas; personajes incluidos para escoger y personajes importados (evaluar Rive, Lottie, hojas de sprites, DragonBones; glTF/VRM en 3D después; Spine y Live2D fuera por licencia), y exportar el clip como video con el audio para redes; también de compañía al trabajar y para quien graba o transmite su pantalla (YouTubers, streamers): una ventana pequeña siempre encima que baila con lo que suene, un modo para streaming que OBS capture limpio (fondo transparente o croma, tamaño y posición fijos) y un visualizador ligero, barato para dejarlo encendido todo el día — hecho en la ronda 35, salvo Rive y el 3D; **(7)** pulido: nivel de los instrumentos, accesibilidad, detalles visuales.

**(6l)** Ganar en cada punto a FL Studio 2026 y Bitwig 6.1 (pedido el 2026-11-19): FL trae
39 instrumentos y unos 48 efectos que procesan audio; Cantus 12 y unos 48. Falta un
instrumento de primera para cada familia de FL (resíntesis tipo Harmor, cuerdas modeladas,
bajo 303 con su secuenciador, un ROMpler con muchos presets, granular con modo scratch, voz
sintetizada), los efectos que FL tiene y Cantus no (delay multibanda, realzador de un knob,
realce de graves, EQ gráfico que se transforma, exciter, scratcher), las herramientas de
notas (Note Repeat, progresiones y Chord Stamp, Loop Starter, operadores por nota: chance,
repeticiones, ocurrencia) y la capa de interacción de Bitwig (barra inferior que enseña los
gestos, un "+" con buscador en cada punto de la cadena, capas y selectores de efectos e
instrumentos, modulación polifónica, páginas de knobs en todo dispositivo, herramientas
temporales, navegación por puntos de interés, desactivar pistas, pestañas de proyectos,
launcher y arreglo en una vista, perfiles de pantalla, modo táctil, la Grid), y no perder
lo que los usuarios de Bitwig echan de menos (comping MIDI, captura retroactiva, ARA,
video, versiones, contenido).

**(5, 2026-11-19)** Bancos de sonido por grupos, hechos por agentes en modo ingeniero de
audio: por estilo (trap, reguetón y latino, house, techno, drum & bass, lo-fi, pop, rock,
ambiental y cine, orquestal, alabanza e iglesia, chiptune) y por tipo (baterías, loops,
bajos, teclados, leads, pads, plucks, efectos, texturas, percusión del mundo), cada uno con
presets, one-shots, loops, kits y una plantilla. Primero con los motores de Cantus, directo
desde el código (presets como datos, renderizados sin abrir la app; cada sonido guardado
como receta para reconstruirlo), luego otras
herramientas solo con licencia limpia; nunca bibliotecas comerciales remuestreadas. Los
agentes no oyen: cada archivo pasa medidas (volumen por rol, pico, clics, afinación, loops
exactos, sin duplicados) y tú escuchas una muestra de cada banco antes de publicarlo. El método
no está fijo: manda el mejor resultado. Primero un banco piloto, escuchado a ciegas junto a
un buen pack del mismo estilo, y lo que pierda decide qué se cambia.

**(3e, 2026-11-19)** Chorda: validar la afinación de cada cuerda de cada tecla por separado,
dentro del instrumento completo (martillo, puente, tabla): las teclas de una cuerda (A0–F#1),
las dos de G1–F2, las tres desde F#2 y la segunda polarización del modelo 2; cada error con su
tolerancia razonada, un informe por tecla y una página para que veas cada cuerda.

**(8, 2026-11-19)** Las pruebas como las dice `docs/RELEASING.md`: la versión etiquetada
reutiliza el resultado del ensayo cuando el código es idéntico (nunca se salta nada más);
cargo-nextest con un proceso por prueba y la suite repartida en varias máquinas; un tema
visual por ventana en vez de uno por proceso; y en las ramas, primero lo afectado para
responder rápido, pero master siempre con la suite completa.

## 1. Real use — the test that matters most

- ~~**An effect never sent after another project was open**~~ — **done in round 41**
  (branch `r41/effect-ids`, ADR 0149). The engine knows an insert by its id, place and kind
  and takes a delivered unit first. Opening another project forgets what the engine and the
  plug-in host hold. A parked plug-in state goes back only into its own plug-in. The
  interface's twenty-odd id-keyed windows, memories and modes let go in
  `CantusApp::other_project`. `project_ids_e2e` covers every demo after every other,
  *Replace project* with undo and redo, and a delay's echoes not heard in the next song, to
  the bit; the sandbox's `project_ids` covers another plug-in under the same id. The entry
  as it was found:
  **An effect never sent after another project was open — first in the next version (the
  owner, 2026-11-19, on beta.15's candidate):** Aurora's master EQ showed no input and
  ignored its controls; a second EQ inserted beside it worked. Cause: `Backend::known_effects`
  (`cantus-engine/src/backend.rs`, `send_snapshot`) is a set of bare `EffectId`s, and ids
  restart from 1 in every project — opened after Neon Tide, whose id 35 was a strip's
  compressor, Aurora's master EQ (also 35) was taken as delivered and never sent; the
  master's takeover (`graph/master.rs`, ~L179: its own old units, then the incoming ones)
  found none and skipped the insert, counting a dropped event. On a strip the same id in
  the same place takes over the old unit before an incoming one (`processor_snap.rs`,
  ~L501), so a unit of another kind (or another song's state: a delay line, a reverb tail,
  an IR) could be configured with the new spec. In since round 22: not a regression;
  restarting Cantus clears it; beta.15's notes list it as a known issue (owner's decision:
  ship beta.15, fix first after). To do:
  - a project replaced (`CantusApp::replace_project`, opening a file, recovery — every path
    that puts another project in place) tells the backend, which forgets `known_effects`
    and Tabula's `known_pedals` and sends every unit fresh; the engine disposes every unit
    it held rather than taking any over;
  - and, so no other path can meet it, `known_effects` keyed by the effect's id *and* its
    place and kind, and a takeover that prefers a unit delivered for that id over one held;
  - the same audit for every other id-keyed cache that survives a project (instruments by
    `TrackId`, strips, pads, modulators, plug-in instances, telemetry rings, analyzers);
  - an e2e test through `CantusApp::assemble`: open a demo, then another whose ids
    collide in place and in kind with the first's (both orders, every demo pair), and every
    insert of the second processes (its analyzer fed, a control moving the output) and
    equals the same project opened alone, to the bit.

- **Cantus cannot read 32-bit integer FLAC** (found in the effects side round, 2026-11-13):
  `claxon` refuses it ("header without bits per sample info"); the CC0 guitar samples the side
  round renders with are 32-bit and were converted to WAV. A user dropping such a file in
  Exemplar or the browser meets the same error. Decide for the sample loading path: another
  decoder for more than 24 bits, or a clear message — and a test with a 32-bit file from
  outside.
- **Reduced motion** for Fragor's energy along the cables (and every unit's moving picture)
  when the app gets the setting (the effects side round; the site already follows
  `prefers-reduced-motion`).
- **Make complete songs in Cantus**, start to finish (record a real instrument and voice,
  program drums, arrange, mix, master, export), and log every moment of friction, however
  small. *Done when:* three songs of different styles were finished in Cantus alone and
  the friction log is empty or scheduled.
- **Bugs in the audio export dialog (the owner, 2026-10-09) — a beta blocker.** Several of
  its options do not work (which ones is not yet logged). Round 23: audit **every** control
  of the export dialog (format WAV/FLAC/MP3/Ogg, bit depth and dither, sample rate, range /
  selection / loop, loudness preset and normalisation, tail, stems / per-track, file name
  and folder, the progress bar still pulsing instead of `render_with_progress`), reproduce each
  failure, write a test per option (the exported file's format, length, rate, depth and
  loudness are checked against what the dialog said; offline render = real time), fix them,
  and add the dialog to the `shoot` examples. The owner lists the failing options when they
  have them.
- **Bug: text looks wrong after changing theme — sometimes (the owner, 2026-10-09).** The
  labels change to a strange look (font, weight, size or colour — to be pinned down) after a
  theme switch, not every time. Suspects: fonts/text styles re-applied per theme without a
  full reset, the glyph/font atlas or galley cache kept across the switch, a theme-dependent
  `FontId`/text style, or an unfinished repaint. Round 23: reproduce (switch themes
  repeatedly, with and without a UI-zoom change and a language change), write a test that
  renders the same view before and after a round trip of themes and requires identical
  pixels (`shoot`), fix the cause, and keep that test in the suite. Must be fixed before the
  new themes of §6d.4 ship.
- **To verify: bypassing the EQ shifts the song in time (2026-10-09, found while rendering the website's A/B excerpts).** Rendering the demos with every `Aequalis` slot bypassed lines up with the shipped render in *house* and *trap* (lag 0–1 frames) but is shifted by 487–570 frames (10–12 ms) in *ballad*, *funk* and *lofi*, whose EQs run in natural-phase or linear-phase mode. Either the whole mix moves by the plug-in latency when a slot is bypassed (harmless for a render, but a gap when bypass is toggled during playback) or one strip moves against the others (a delay-compensation bug). Write a test: bypass one linear-phase EQ and require the mix's other strips to stay sample-aligned; then say which it is.
- **Bug: the whole window flickers on both axes — every time (GitHub issue #1 on
  cantus-daw, opened 2026-11-14 by an outside user; logged 2026-11-17). Cause found and
  fixed on `fix/flicker` (ADR 0146); the reporter's machine still to
  confirm.** beta.14 portable (`0.1.0-beta.14-windows-x64-portable`), Windows 11 Home
  25H2, AMD Ryzen AI 9 465 (Radeon 800M-series integrated GPU, RDNA 3.5), 32 GB, Behringer
  UMC204HD on WASAPI. "The user interface keeps flickering along both the horizontal and
  vertical axes", from the start. Not seen on our machines. The window is eframe 0.36 with
  **glow (OpenGL)**, not wgpu. **The cause was ours, not the GPU's:** the
  screen-following scale of a fresh installation (ADR 0111 §7) read egui's `monitor_size`
  as points of the system's scale, but egui-winit divides it by *zoom × system scale*; so
  the zoom it chose changed the width it measured, and on most screens it alternated
  between two zooms every other frame (1 920 px at 100 %: 1.0 ↔ 1.25; the 2 880-px panels
  common on Ryzen AI laptops at every scale; 39 of 50 screen × scale × maximised cases) —
  the whole interface redrawn larger and smaller, both axes. The owner's 1 920 × 1 080 at
  125 % is one of the few that settle. The fix measures in egui-winit's units, only once
  the zoom has held for a pass, and decides once per screen; a watchdog logs and breaks
  any loop of the window's state no input asked for; Cantus's log is now a file
  (`data\logs\cantus.log` beside a portable copy, `%LOCALAPPDATA%\Cantus\logs\` installed,
  with the OpenGL driver's name); a safe-graphics start (`--safe-graphics`, `--no-splash`,
  `--vsync`, `--msaa`, `--scale`, `CANTUS_GRAPHICS`) is documented in
  `docs/troubleshooting-graphics.md`. The test that was asked for exists and failed before
  the fix: `crates/cantus-ui/tests/window_stability.rs` steps the app through `assemble`
  at 100–200 % × five screens × maximised/restored × the top bar's variants and requires
  no viewport command, the same scale and every word in place once settled. **For a
  beta.14 user now:** Ctrl + 0 (or any scale chosen in Settings) stops it for good. Still
  open: the reporter's confirmation; the steps in `docs/beta-checklist.md` (beta.14 at
  100 % reproduces it on the owner's laptop; the fixed build at 100/125/150/175 % on its
  AMD iGPU). Other suspects, kept in case a report survives the fix: winit's DPI loop
  between monitors of different scales (rust-windowing/winit#3040, #4600 — the 0.30
  backport PR #4694 is unmerged), the splash's one-off transition (Decorations, size,
  Maximized in one frame; emilk/egui#8243 at 125 %), AMD's OpenGL driver (whole-window
  blinking rather than shaking). The wgpu renderer is not added (ADR 0146 §5): measure its
  size and CI cost first, and only if a report survives. Reply on the issue only when the
  owner asks.
- **A small group of beta musicians** (FL, Ableton, Logic users), a public issue tracker,
  a feedback channel inside the app (opt-in, no telemetry by default). *Done when:* ten
  people outside the project have made a song and their reports are triaged.
- **Listening tests** for every native instrument and effect against its reference —
  someone has to *hear* them; the builders could only measure. *Done when:* each device
  has a listening note in its doc.

## 2. Hardware and platforms

- **Real interfaces**: Behringer UMC (the owner's), Focusrite Scarlett, a class-compliant
  USB mic, ASIO4ALL/FlexASIO; duplex on ASIO (Realtek's driver stalls — likely cpal's ASIO
  host); the loopback calibration with a real cable; hot-plug (device removed mid-session);
  sample-rate changes; Bluetooth outputs' latency. *Done when:* a compatibility table of
  at least five interfaces, all recording without dropouts at 128 samples.
- **MIDI controllers**: keyboards with knobs/pads, **MIDI learn** for any parameter,
  Mackie Control / HUI for faders and transport, controller templates. *Done when:* a
  generic controller maps in two clicks and a Mackie surface drives the mixer.
- **macOS and Linux** builds (cpal and the kit are portable; plug-in windows and ASIO-like
  low latency — CoreAudio, JACK/PipeWire — need work). *Done when:* release builds for
  three OSes pass the suite. **Linux first, then macOS (the owner, 2026-10-10):**
  - **Linux first** because the toolchain is free, a CI runner costs nothing, the test suite
    can run on it unchanged, and the open-source audio community lives there. Work: the
    audio backends (ALSA through **PipeWire and JACK**, the way to low latency on Linux);
    real-time priority in `cantus-rt` (rtkit / `SCHED_FIFO`, the Linux counterpart of
    MMCSS); **CLAP and VST3 hosting on Linux** (VST3 `.so` bundles) and plug-in windows on
    X11 and Wayland (today the open item of STATUS's hosting list); file dialogs and the
    system's fonts; the plug-in scanner; the installer as an **AppImage** (then a Flatpak,
    and `.deb`/`.rpm` if wanted); the website's download card (today it says "build from
    source" for Linux). The determinism work pays off here: the golden hashes and null
    tests must come out **identical** on Windows and Linux — a proof few DAWs can give.
  - **macOS second:** CoreAudio and its real-time workgroups, **Apple silicon (aarch64) and
    Intel**, AU hosting (listed in `idea.md`), window handling, a **signed and notarised**
    build (an Apple developer account, a yearly fee) and a `.dmg`; it needs Apple hardware to
    test on, so it waits for the first Linux release and a machine.
    **Prepared without a Mac, so the borrowed one only verifies (asked 2026-10-20; round
    30).** Everything below compiles and tests on GitHub's macOS runners (`macos.yml`
    exists and runs the suite by hand; minutes cost 10× while the repository is private):
    - *The app as a Mac app:* an `.app` bundle (Info.plist, `.icns` icon,
      `NSMicrophoneUsageDescription` or input is silently refused), a universal binary
      (aarch64 + x86_64 through `lipo`), `cantus-scan` and `cantus-sandbox` inside the
      bundle, a `.dmg` built in CI, data under `~/Library/Application Support/Cantus`.
    - *Signing in CI:* hardened runtime with the entitlements a DAW needs (audio input,
      `disable-library-validation` so third-party plug-ins load), `codesign` and
      `notarytool` steps with the secrets as placeholders, the auto-updater's macOS path.
      The Apple Developer account and its certificate can be set up before the Mac arrives
      (the certificate request can be made without one).
    - *Audio and real time:* CoreAudio through cpal (buffer size and rate, the device page
      without ASIO, aggregate devices listed), the pool workers joined to the device's
      **audio workgroup** and Mach time-constraint threads in `cantus-rt`.
    - *Isolation on macOS:* `cantus-rt`'s exchange uses a Linux futex — macOS needs its
      own wait (`os_sync_wait_on_address` on 14.4+, a Mach or named semaphore before),
      POSIX shared-memory names within 31 characters, the helper dying with Cantus (a
      kqueue `NOTE_EXIT` or a pipe), crash blame through signals and Mach exceptions.
    - *Plug-ins:* scanning `/Library/Audio/Plug-Ins/{CLAP,VST3}` and the user's, `.clap`
      and `.vst3` bundles, and **editor windows in Cocoa** (`window.rs` is Windows-only
      today: an `NSWindow` owning the plug-in's `NSView`, created by the helper when
      isolated); AU hosting and our effects as AU (through a CLAP-to-AU wrapper) — many
      Logic users' plug-ins are AU-first.
    - *The interface:* a macOS keymap preset (⌘ for Ctrl, ⌥ for Alt, the standard
      shortcuts), the global menu bar, trackpad pinch and two-finger scroll, Retina
      scaling checked in the shots, the system's fallback fonts for CJK, Finder drops.
    - *Proof:* the whole suite and the fuzz green on the macOS runner, and the golden
      hashes **identical** to Windows and Linux.
    - *Left for the Mac in hand (a checklist for that session):* an interface in duplex
      for 10 minutes, a real plug-in's editor, the microphone permission prompt, the
      `.dmg` installed and opened past Gatekeeper, the update from an older build,
      trackpad feel and Retina look, CPU measured on Apple silicon.
    - *The updater replacing the `.app` in place* (round 30 opens the verified `.dmg` for
      the user to drag, ADR 0067 §3): Sparkle's way — unpack, check the code signature and
      the team, swap the bundle, relaunch — once releases are signed and a Mac can test it.
    - **Round 30 (ADR 0066): all of the above is built** — the address wait (os_sync /
      ulock), short shm names, the helper's kqueue watch and crash blame, workgroups by
      device, bundles and Cocoa editors (also in the sandbox), the macOS keymap preset and
      the global menu bar, `packaging/macos` with `build-dmg.sh`, `macos.yml` on every
      push and the null hashes' macOS leg. The Mac-in-hand checklist is
      `docs/mac-session.md`. A `.cantus` opens from Finder and the Dock (the
      open-documents Apple Event, `cantus-launch/src/macopen.rs`). **Still to do:** AU
      hosting and our effects as AU.
  - **Both:** a CI matrix (Windows, Ubuntu, later macOS) that builds, runs the tests and
    produces the installers; one ADR for the platform layer (`cantus-rt` is the only crate
    with OS code — `cantus-engine` stays `forbid(unsafe_code)`); a compatibility table of
    distributions and interfaces tried, kept like the Windows one.
  - **iOS / iPadOS, after macOS (asked 2026-10-20):** iPad first — a DAW needs the screen;
    the iPhone later as a sketchpad or a remote for the desktop (FL Studio Mobile, Logic Pro
    for iPad and Cubasis are the references). What it takes: macOS done first (the same
    CoreAudio, Apple silicon, signing and an Apple developer account, and a Mac with Xcode to
    build); `aarch64-apple-ios` builds of the engine (MPL, portable) with AVAudioSession and
    real-time workgroups; a **touch mode** for the kit (§0.2: large targets, gestures, no
    hover, no right-click — the desktop's density does not carry over); **AUv3** in place
    of CLAP/VST3 — hosting AUv3 instruments and effects (iOS forbids child processes, so
    isolation becomes AUv3's own out-of-process model) and **exporting our effects and
    instruments as AUv3**, which also puts them inside GarageBand, Cubasis and Logic for
    iPad; files through the document picker and iCloud; background audio and the memory
    limits of iPadOS; projects that open on the desktop unchanged. **Licence:** the App
    Store's terms conflict with the GPL as published; the owner holds the application's
    copyright and the CLA's grant, so an App Store exception (an additional permission in
    the licence) is needed before any upload — a lawyer's check, like the CLA's.

## 3. Features every top DAW has

- **Time**: warp / time-stretch and pitch-shift for audio clips (élastique-class quality,
  or a free alternative like Rubber Band — licence check), a **tempo track** with ramps and
  **time-signature changes**, **markers** (named, with Start/Loop actions — STATUS round 12
  plan), audio quantize, tempo detection.
- **Automation** (round 20 builds clips and lanes): record automation by moving a control
  (write / touch / latch), automation in the piano roll (CC lanes, pitch bend, velocity
  and release), modulation of any parameter by an LFO or envelope (Bitwig-style).
  *Round 28:* modulation of any parameter is done (§0.2, ADR 0057), hosted plug-ins'
  parameters are automatable, and every control moved while a pass records becomes an
  automation clip; the write/touch/latch modes and the piano roll's lanes stay open.
- **Hosted instruments** (round 20) and **plug-in crash isolation** (a crashing plug-in
  must not take the session down — out-of-process hosting), per-plug-in CPU meter,
  plug-in presets browser, sidechain into hosted plug-ins.
- **Editing**: crossfades between overlapping clips (automatic and editable), clip gain
  envelopes, an audio editor window (Edison-like: destructive edits, spectral view, noise
  reduction, normalise, reverse a region — *done in round 36, ADR 0096; recording straight into the editor waits for the recording mode, ADR 0096 §10*), **pitch correction** (Newtone/Melodyne-lite
  for vocals — *done in round 28*: §3c's editor and §3d's Tonus), slicing to a sampler (*done in round 37*: Sectio, ADR 0099), consolidate / **bounce in place**, **freeze** tracks (§4c step 1), **low-latency monitoring** of armed tracks (§4c step 2),
  insert/delete time (STATUS round 12 plan), clip groups, ripple edit.
- **A section drag that moves the song** (round 39, des-arrange's sheets; `docs/round39/el-arrange.md`,
  ADR 0113): a drag of a section in the sections lane moves its bars on every track — Ctrl
  copies them, Shift inserts them — splitting the clips at its edges and shifting the rest of
  the song, with its automation, tempo changes and markers. Today the drag moves the section
  alone. It is ripple editing of the whole song, a feature of its own with insert/delete time
  above; **the owner places it** in a round.
- **MIDI**: arpeggiator and chord tools as MIDI effects, scale highlighting and
  snap-to-scale, ghost notes from other clips, groove/swing templates (STATUS: swing as a
  clip property), step-sequencer per melodic channel (FL's mini piano roll), MPE.
- **Mixing**: track folders and groups with VCA faders, a spectrum analyser and loudness
  meter on the master always visible, reference-track A/B, mixer snapshots, channel
  strip presets, send/return templates, a correlation meter on the master. *Round 28:* the
  top bar's master meter reads momentary/short-term/integrated LUFS and true peak (ADR
  0052), and Speculum (ADR 0056) on the master gives a spectrum, correlation and loudness
  view docked in the workspace or floating.
- **Workflow**: project templates, track templates, an undo history panel, a quick
  command palette (search any action), customizable toolbars (*round 28*: the top bar's
  groups are shown, hidden and reordered — ADR 0052), multiple arrangements
  (STATUS playlist plan), a project/media browser with previews (round 20 builds the
  sample browser), autosave and crash recovery proven under real crashes.
- **Export**: MP3/AAC/FLAC/Ogg encoders, export presets (streaming, CD, stems for a
  mastering engineer), render the time selection, loudness-normalised export.

## 3b. More effects — the family a top DAW ships (requested 2026-10-07) — **thirteen units done in round 28** (ADRs 0053, 0055, 0056)

*The owner: "more effects — distortion pedals, chorus, flanger, fuzz, pitch correction,
time manipulation, a Distructor, a formula controller, a clipper, a Wave Candy, an X-Y
controller, a transient splitter, a transient processor, or more of what the most
professional DAWs and the top plug-ins have." Backlog only, not scheduled.*

What exists: Aequalis (EQ), Comprimo (compressor), Terminus (limiter), Spatium (reverb),
Multiplex (multiband), Sibilus (de-esser), Porta (gate), Fervor (saturation/waveshaper —
the Blood Overdrive/WaveShaper role), Latitudo (stereo/mid-side), Culmen (maximizer), a
delay, the strip EQ. **Round 28 added thirteen**, each through the family's contract with
its editor, presets, page, manual section and a bit-identical CLAP/VST3 export: the
modulation family (ADR 0055) — **Concentus** (chorus), **Flexus** (flanger), **Phasis**
(phaser), **Tremor** (tremolo and auto-pan), **Vibrans** (vibrato), **Anulus** (ring
modulator), **Translatio** (frequency shifter), **Fluctus** (volume shaper); dynamics and
analysis (ADR 0056) — **Tonsor** (clipper), **Impetus** (transient processor), **Discrimen**
(transient splitter), **Speculum** (analyser); and **Tonus** (real-time pitch correction,
ADR 0053, §3d). The exported plug-ins now follow the host's transport (synced units keep
the other DAW's tempo) and take MIDI notes where a unit does (Tonus, Porta). **Done in round 31 (ADR 0071): every unit
decided — a starting preset or a reason for none; *Settings ▸ Editing* turns it off; our
exported plug-ins start there too.** The owner's decision, 2026-10-16 (option B): an inserted effect must *sound* at once, as in FL
and Ableton — today the modulation family enters at Mix/Depth 0 (the null rule), which reads
as "it does nothing". Inserting loads a musical starting preset (e.g. Concentus's *Juno I*),
while the parameters' defaults stay a null, so ADR 0018's rule and its tests are unchanged;
review every unit (old and new) for the same. Each new one
follows the family's rules (ADR 0018): a null test at its defaults, block-size independence, exact rest (`at_rest`/`skip`), deterministic
maths, the hand-drawn kit UI, a page in `docs/plugins/`, and the CLAP/VST3 export
bit-identical. Ours should end up better than the reference, not a clone.

**Asked for by name:**

| Effect | Reference | What makes it first-rank | Done when |
|---|---|---|---|
| **Distortion pedals** | Boss DS-1/RAT/Tube Screamer models, FL's Distructor chain | circuit-modelled stages (clipping diodes, tone stacks), oversampled, a pedalboard view | three pedal models sound like their circuits in a blind A/B against references |
| **Fuzz** | Fuzz Face, Big Muff | the transistor's bias/starve and gating, gated-fuzz splat | the bias knob reproduces the "dying battery" sound |
| **Chorus** ✓ *Concentus, round 28 (ADR 0055)* | Juno-60 chorus, Dimension D, FL's Chorus | BBD-style modulated delays, 1–4 voices, stereo spread, mono-safe | Juno I/II/I+II modes and a mono-compatibility meter — *met: the Juno sweeps within 0.01 ms and 1 % of the circuit's, Dimension 1–4, a mono check; the blind A/B is the owner's* |
| **Flanger** ✓ *Flexus, round 28 (ADR 0055)* | FL's Flanger, MXR/Electric Mistress | through-zero flanging, feedback ±, tempo-synced LFO and an envelope mode | through-zero null at the centre point holds to the bit — *met: exact zeros in the DSP, the engine and the editor's comb* |
| **Distructor-like multi-effect** | FL's Distructor | a rack of distortion + filter + modulation + delay modules in any order, macros, randomise | presets travel; each module is one of our units |
| **Pitch correction** ✓ *Tonus and the pitch editor, round 28 (ADRs 0053, 0054)* | Newtone, Melodyne, Auto-Tune, Waves Tune | real-time (§3d) **and** a graphic note editor for recordings (§3c) | a sung take corrected in both modes; formants preserved; no artefacts at the bar of Newtone — *met on synthetic voices; a real voice and the comparison with Newtone/Auto-Tune/Melodyne are the owner's* |
| **Time manipulation** | Gross Beat, NewTime, Ableton Warp, élastique | Gross Beat-style time/volume envelopes (stutter, half-time, tape stop, scratch) and NewTime-style warp markers/slices on audio | tape stop, half-time and stutter presets sample-exact at any tempo; warp markers on a clip (ties to §3 *Time*) |
| **Automation controller** — *partly: round 28's modulators (ADR 0057) are the LFO, envelope and follower (Peak Controller) roles, Fluctus the LFO Tool one; the **formula** is still open* | Fruity Formula Controller, Peak Controller, LFO Tool | a formula (sin, saw, inputs a/b/c, time, beat) or LFO/envelope drawing driving any parameter; an envelope follower from any strip | one controller drives several targets, recorded as automation if asked |
| **Clipper** ✓ *Tonsor, round 28 (ADR 0056)* | Fruity Soft Clipper, StandardCLIP, KClip | hard/soft/analog curves, oversampling, true-peak aware, clip meter | at threshold 0 dB it is a null; inter-sample overs measured — *met: the null to the bit, 1–16× on the residual, a true-peak ceiling that holds (−0.05 dBTP at 1×, −0.07 at 4–16×)* |
| **Analysis and visualisation** ✓ *Speculum, round 28 (ADR 0056)* | Wave Candy, SPAN, Insight, MiniMeters | oscilloscope, spectrum (FFT/constant-Q), spectrogram, vectorscope/goniometer, correlation, loudness (LUFS momentary/short/integrated, LRA, true peak), peak/RMS — resizable, docked or floating | it reads the same LUFS as the EBU test vectors; drawn at 60 fps under the frame budget — *met: Tech 3341 cases within ±0.1 LU, three open at 60 Hz losing no frame (FFT only; constant-Q is open)* |
| **X-Y controller** | Fruity X-Y Controller, XY pads | two (or more) parameters on one pad, inertia and paths, recordable, MIDI/automation mapping | a pad gesture records as two automation lanes |
| **Transient splitter** (the owner's "Transmitter") ✓ *Discrimen, round 28 (ADR 0056)* | Eventide SplitEQ (structural split), transient/tonal separators | low- or zero-latency transient detection splitting the signal into transient and sustain/tonal parts, each with its own dynamics and EQ, summing back to a null | both parts summed with no processing equal the input to the bit; zero-latency mode — *met: bit for bit in both modes* |
| **Transient processor** ✓ *Impetus, round 28 (ADR 0056)* | FL's Transient Processor, SPL Transient Designer | attack/sustain gain, detection on level not threshold, split-band option, sidechain | a drum loop shaped without a threshold; default is a null — *met* |

**Others the most professional DAWs and plug-in makers ship** (in rough order of use):

- **Modulation**: phaser (4–12 stages, Small Stone/Phase 90 models), tremolo and
  auto-pan (tempo-synced), vibrato, rotary speaker (Leslie), ring modulator, frequency
  shifter, a Kickstart/LFO Tool-style **volume shaper** for sidechain pumping without a key.
  *Done in round 28 (ADR 0055):* ✓ phaser (**Phasis**, 2–12 stages, Phase 90 and Small
  Stone presets), ✓ tremolo and auto-pan (**Tremor**), ✓ vibrato (**Vibrans**), ✓ ring
  modulator (**Anulus**), ✓ frequency shifter (**Translatio**, 69 dB sideband rejection),
  ✓ volume shaper (**Fluctus**). **Still open:** the rotary speaker as an effect (Organum
  has one inside it). *Idea (2026-10-15, modfx's report):* Anulus's carrier from a track's
  MIDI notes — left out (`TAKES_NOTES = false`) because the exported plug-ins had no note
  input; voice's note ports (ADR 0053) now give them one, so it is a small step.
- **Delay family**: tape echo (Space Echo), ping-pong and multi-tap, a ducking delay,
  reverse delay, a dub-style feedback filter — Valhalla/Echoboy as the bar.
  **Round 39 (ADR 0115):** Delay has its own window (the echoes drawn in time and dragged)
  and face. Two steps it left open, both the owner's to decide: **a synced time** (a new
  `sync`/`div` pair and the DSP to follow the tempo — today *At the tempo* sets the
  milliseconds once and says it does not follow), and **exporting Delay as a CLAP/VST3
  plug-in** (its editor already runs on `FxHost`; new ids are forever, so it waits for a
  yes).
- **Reverbs**: convolution (impulse responses, user IRs), plate and spring, shimmer — on
  top of Spatium's algorithmic halls.
- **Pitch and creative**: pitch shifter and harmonizer, formant shifter, vocoder
  (FL's Vocodex as the bar), granular effect, bitcrusher/sample-rate reducer, glitch/
  stutter, a filter with envelope and LFO (Autofilter), comb and resonator.
- **Dynamics**: dynamic EQ as its own unit and spectral dynamics (soothe-class resonance
  suppression), upward compression, a bus-glue compressor (SSL-style), opto and vari-mu
  models, a ducker.
- **Colour and analogue**: tape machine (wow/flutter, head bump, hiss), console channel
  emulation, an exciter/enhancer, amp and cabinet simulation with IR loading (guitar and
  bass — ties to recording), a lo-fi/vinyl unit.
- **Utility and repair**: tuner, phase/polarity and alignment, gain/utility, noise
  reduction and de-hum, de-click, de-reverb (the audio editor of §3 *Editing*), a
  mid/side and stereo imager beyond Latitudo, a loudness-match A/B.
- **Mastering extras**: linear-phase multiband, a mastering EQ with M/S per band (Aequalis
  has M/S), a reference-track comparator, a dither/noise-shaping unit on its own.

**Done when** each shipped unit passes the family's contract tests, has its manual page in
both languages, and holds up in a blind comparison against its reference.

**Tabula: each of Fragor's five circuits as its own pedal (requested 2026-11-18).** Fragor
enters Tabula today as one pedal — the whole unit, its face showing the overdrive's knobs
(ADR 0131's table). The owner wants the green overdrive, the op-amp distortion, the silicon
distortion, the germanium fuzz and the triangle muff each a stompbox of its own on the
board, with its own face and knobs, so that several drives can sit anywhere in the chain,
between other pedals, beyond Fragor's three slots. Each pedal is the same DK circuit and
equals Fragor with only that slot filled, to the bit; a Fragor board costs 0.25 of a core
today, one circuit a pedal about a third of that. Needs a schema bump, the new pedal kinds
in Tabula's table, their faces, presets and a showcase board.
*Round 41 (`pedals`, ADR 0152):* built — the five kinds, each Fragor with only its slot
filled to the bit (two circuits built, not ten), Fragor's keys, faces and art, 16 presets,
the *Stacked drives* board, an end-to-end test. Open, the owner's: the faces and the new
presets by eye and ear; and whether the five want a window of their own (Fragor's window on
one circuit — today the strip under the board holds what a player sets).

### 3c. Pitch and time editing of recordings — a Melodyne-class editor (requested 2026-10-07) — **done in round 28** (ADR 0054), except the "later" part

*The owner: "a tuner that works from a recording, to fix vocals and the like — Newtone or
something more professional." The real-time tuner of §3b is for the effect sound; this is
the editor for **fixing a performance** after it was recorded.*

**Reference and bar:** Celemony Melodyne (the standard), Synchro Arts RePitch, FL's
Newtone, Logic's Flex Pitch, Cubase VariAudio. The bar is Melodyne's: a corrected vocal
that nobody can hear was corrected.

**How it works:**

1. **Analysis** on a worker when a take lands (or on demand), cached beside the audio
   file: a pitch track (pYIN-style probabilistic YIN, or a small neural tracker of the
   CREPE kind if its licence and size fit), voiced/unvoiced, sibilants and breaths, then
   **notes** — each a blob with its centre pitch, its drift and its vibrato kept apart.
2. **The editor**: blobs on a piano-roll grid over the waveform. Per note: move pitch
   (snap to scale or free), *pitch centre* (pull toward the note, keeping the natural
   drift), *pitch drift* and *vibrato* depth, *formant*, *amplitude*, start/end and
   *timing* (stretch a note without touching its neighbours), split and join. Macros for
   the whole selection: *correct pitch* (%), *correct drift* (%), *quantise timing* to the
   grid or to another track. The key and scale detected from the take, editable.
3. **Resynthesis** that keeps the voice: a formant-preserving method (PSOLA for
   monophonic voice, or a WORLD-style vocoder — BSD), with transitions between notes
   smoothed so a moved note never clicks. The edit is **non-destructive**: the original
   file is never touched; the clip carries the edits (a schema bump) and renders them,
   offline equal to real time, so bounce and stems hear exactly what the editor plays.
4. **Workflow**: open from a clip (double-click → *Pitch*), A/B against the original,
   undo per edit (each a `Command`), a *Pitch* lane in the arrangement for small fixes,
   MIDI out of the detected notes (melody to an instrument), and doubling (a second voice a
   third above from the same take).

**Round 28 (ADR 0054, schema 27; the round-28 builders *voice* and *pitch*):** all four
landed on our own base (YIN/pYIN tracker and TD-PSOLA shifter, ADR 0053 — no GPL code, no
neural model). ✓ Analysis on a worker as a take lands, cached in the data folder, the
segmentation stored with the clip; ✓ the editor (a double-click on an audio clip, *Edit
pitch* in its menu and the inspector) with every per-note control above, split/join, the
three macros (quantise to the grid **or to another track's notes**), the key detected and
editable; ✓ a non-destructive render played in the source's place (the original plays
while it is pending, never silence; export waits for it); ✓ A/B, the **Pitch lane** in the
arrangement, MIDI out, *Double* (a third or a fifth above, in the key). Measured on
synthetic takes: corrections within 0.7 cent of the targets, formants kept at ± 3
semitones (envelope distance 0.3–2.7 dB, against 6.7–9.6 dB with formants moved), timing
edits leave the neighbours bit for bit, bounce = playback to the bit. **Owner's:** a real
sung take judged by ear (the *done when* below), and the blind comparison against Melodyne
and Newtone.

**Later, the hard part** (still open after round 28 — the editor is monophonic: one voice
or line; chords are not split): polyphonic editing (Melodyne's DNA — chords in a guitar or
piano recording), and **ARA 2 hosting** so a user who owns Melodyne or RePitch can use it
inside Cantus the way Studio One, Cubase and Logic do (ARA is a Celemony SDK under the
Apache licence). *Round 36 measured it (ADR 0097):* Apache-2.0, GPL-3.0 compatible, no fee, no signed agreement found; GO in three slices. **Slice 1 built in round 36**: a clip bound to an ARA 2 VST3 plug-in plays the plug-in's render (in Cantus's process, said on screen), its state saved with the project and kept through undo, schema 53, agent tools; tested with an ARA plug-in built from source that counts every breach of ARA's rules. Open: slice 2 (the plug-in's editor view in the clip's place, its edits as Cantus commands, delay compensation, renders on a worker), slice 3 (out of process over ARA IPC); the owner's: run `tools/ara/build-test-plugin.sh` once for Celemony's ARATestPlugIn test, confirm with Celemony there are no name/logo terms, and try a commercial ARA plug-in by ear (no plug-in is named as compatible until then).

**Licences to check before choosing:** Rubber Band (GPL — compatible with Cantus's
GPL-3.0-or-later), WORLD (BSD), pYIN's reference code (GPL), CREPE (MIT, a model file of
some megabytes). Our own implementation stays the default for deterministic renders.

**Done when** a real sung take (the owner's) is corrected in the editor with no audible
artefact at moderate corrections, formants preserved at ± 3 semitones, timing edits clean,
and the result bounces bit-identical to playback.

### 3d. A simple real-time auto-tuner (requested 2026-10-07) — **done in round 28**: Tonus (ADR 0053)

*The owner: "and a simple real-time one where you set scales or notes — the automatic kind
that works from the input." The partner of §3c: §3c fixes a take afterwards; this corrects
the voice as it comes in — for monitoring while recording, for live use, and for the hard
"T-Pain" effect.*

**References:** FL's Pitcher, Auto-Tune (Auto mode, Access/Artist), Waves Tune Real-Time,
Logic's Pitch Correction, MeldaProduction MAutoPitch and Auburn Graillon (free, the bar
for "simple").

**What it does:**

- **Target notes**: a key and a scale (major, minor, modes, pentatonic, blues, chromatic…),
  or **any set of notes** toggled on a one-octave keyboard (with *remove* and *bypass* per
  note), or **from MIDI** — the notes played on a keyboard or a MIDI clip become the
  targets (FL's Pitcher, Auto-Tune's MIDI mode). The key can follow the project's key.
- **Retune speed**: from 0 ms (the hard, robotic effect) to slow and natural;
  **humanise** (long notes keep more of their natural movement), **flex/tolerance** (small
  deviations left alone), vibrato kept, added or removed.
- **Formant preservation** and a formant shift; a **throat/gender** control; transpose.
- **Low latency** so a singer can monitor through it while recording (target: under
  3 ms at 48 kHz, reported to delay compensation), a mono-voice tracker that does not
  wobble on breaths and sibilants, and a *detected note* display with the correction amount.
- **Harmony** (later): one or two extra voices a scale step away or from MIDI chords, as
  Pitcher does.
- One knob to start: *Key*, *Scale*, *Speed*, *Amount* on the front; the rest folds away.

**How:** the tracker and resynthesis can share §3c's pitch detector and formant-preserving
shifter, in a streaming, fixed-latency form (PSOLA on the detected period). A family unit:
a null at 100 % bypass or with every note allowed and speed at its slowest; deterministic;
exact rest; exported to CLAP/VST3 like the rest.

**Done when** a sung line through it at retune speed 0 gives the hard effect cleanly, at a
natural speed corrects without audible artefacts, the latency is under the target, and MIDI
targets follow a keyboard in real time.

**Round 28 (ADR 0053, `docs/round28/voice.md`):** ✓ **Tonus** (`EffectKind::AutoTune`, the
picker's *Pitch* shelf) — key and 13 scales with per-note *on / remove / bypass*, the notes
held on MIDI or a MIDI melody as targets (at their own sample), speed 0–400 ms, amount,
humanise, flex, vibrato kept/scaled/created, formants kept or following, throat, transpose,
reference A4; the front row *Key, Scale, Speed, Amount*, the rest under *More*; the detected
note and correction drawn live; nine presets. **Latency 128 samples at 48 kHz (2.67 ms),
constant** — under the 144-sample target; speed 0 lands within 0.1 cent with no warble; a
legato note change at a natural speed makes no click; lowest f0 tracked 55 Hz. Exported
with a CLAP note port and a VST3 event bus, so MIDI targets work in other DAWs too (Porta's
MIDI trigger with it). Judged so far on synthetic voices; a real voice by ear and the blind
comparison with Auto-Tune / Newtone are the owner's. **Still later:** *Harmony* (above) —
the shifter can take a second synthesis lattice (ADR 0053); polyphonic input is out of
scope. *Idea (2026-10-15, voice's report):* a singer monitoring through Tonus hears the
project's largest latency, not Tonus's 2.7 ms — see §4c step 2.

### 3e. More instruments — the family a top DAW ships (requested 2026-10-10)

*The owner: "more instruments — the ones discussed and more, after research." Backlog
only, not scheduled. Research, verified against vendors' pages, release notes, licence files
and Google Patents on 2026-10-10: [`research/instruments-next/notes.md`](../research/instruments-next/notes.md)
(per DAW, per reference product, per candidate: techniques, papers, CPU, licences, patents,
and what could not be verified), on top of `research/instruments/` (rounds 17–18).*

**What the market ships now.** FL Studio 2026 (39 generators; Fruity Slicer 2 in 2025, a
rebuilt FLEX and multi-sample FPC pads in 2026), Live 12.4 Suite (21 instruments; Drum
Sampler; Collision, Tension and Electric in Standard), Logic Pro 12 (Alchemy, Sculpture,
Studio Piano/Bass/Strings/Horns, Session Players with the new Synth Player following Chord
ID), Bitwig 6.1 (a Sampler rebuilt with spectral stretch and 256-grain granular), Reason 14
(Europa, Grain, Kong…), Fender Studio Pro 8 (was Studio One), Cubase 15 (Drum Machine, and
**Omnivocal**, the first vocal synthesizer built into a DAW, in beta). The plug-ins that set
the bar: Serum 2, Vital, Pigments 7, Omnisphere 3, Zebra 3, Kontakt 8, Pianoteq 9, Keyscape,
BBC SO Discover, Splice INSTRUMENT (ex-LABS), Arcade, Battery 4, XO, Superior Drummer 3,
Ample Guitar 4, Strum GS-2, SWAM, Synthesizer V 2. **The 2025–26 bar moved to the sampler,
the note tools and the drum machine more than to new synths.**

**What exists** (rounds 17–18, ADR 0023, `docs/instruments/`): **Firmus**, **Calor**
(analog), **Unda** (wavetable, *with an additive engine, Partes, and a granular one, Grana*),
**Modulus** (FM), **Exemplar** (multisample sampler; SFZ, Decent Sampler, SF2), **Gravis**
(bass, *with a waveguide string engine*: dispersion, frets, pickups), **Lamina** (modelled
EP, *with a nonlinear hammer*), **Organum** (organ and rotary), **Pulsus II** (drums, *with
16 layers per pad, seeded round robin, chokes, a modal percussion voice and a per-pad output
hook*), and since round 28 **Chorda** (the modelled grand piano, item 4 — ADR 0059) and
the **DRSKit** acoustic kit in Exemplar (item 11, §5). Several items below therefore
**grow an existing engine** rather than start one.
Linked, not repeated: a modular environment, modulators, MPE and microtuning (§0.2); the
factory library (§5); players that follow chords and stem separation (§7); the vocal
*effects* (§3b–3d).

Each new instrument follows the family's rules (ADR 0023): a null test at its defaults,
block-size independence at tolerance 0, exact rest, deterministic maths (`cantus_dsp::math`;
every random choice a hash of seed, note and event), analysis (onsets, partials, pitch) run
offline with its *result* stored in the project, the hand-drawn kit with the
Play/Edit/Matrix shell, a page in `docs/instruments/`, voices that split across the pool with
the bits of one thread (ADR 0038; anything that couples voices — a piano's soundboard, a
choir's ensemble — is a post-voice stage summed in voice order), presets made by ear, and a
model version stored per instance so an improved model never changes an old song.

**Legal and content constraints.** Packs download on demand and never enter the repository
(ADR 0030); the manifest admits **CC0 only** until the owner rules on CC-BY. Verified: VSCO 2
CE, VCSL, Osiris Piano, Virtuosity Drums and the Karoryfer libraries are CC0; Salamander
Grand and the best multi-mic kits (DrumGizmo, Naked Drums) are CC-BY; **Sonatina is excluded**
(Sampling Plus 1.0, retired by Creative Commons in 2011, NC-like, unknown sources) and so are
Philharmonia's samples for redistribution; Pianobook, Decent Samples, Splice/Spitfire and BBC
SO libraries are link-only. **No permissively licensed singing voice, choir or acoustic
guitar exists** — open singing corpora are mostly non-commercial and the standard open
vocoder (OpenVPI NSF-HiFiGAN) is CC BY-NC-SA. `cantus-dsp` is MPL-2.0 (ADR 0047), so GPL references
(aubio, Rubber Band, Loris, reSID) are read, not ported; MIT/BSD ones (Signalsmith Stretch,
WORLD, Clouds, STK) may be.

**Proposed, in priority order** (value for FL-style producers first — beats, melody,
vocals — then what blind comparisons demand, then build cost on what exists):

| Instrument | Reference | What makes it first-rank | Done when |
|---|---|---|---|
| **1. Slicer** — *Sectio*, a mode of Exemplar — ✓ **done in round 37** (ADR 0099, schema 55) except the accuracy target: 91.9 % / 75.8 % within 10 ms (below the table) | FL Fruity Slicer 2 and Slicex, Ableton Simpler, Logic Quick Sampler, Bitwig 6.1 Sliced | **Technique:** spectral-flux onset detection with SuperFlux for sustained sounds and a beat grid by dynamic programming, offline; slice points stored in the project. Embedded markers read first (WAV cue, ACID); one sensitivity control; grid and manual slices; "dump to piano roll"; per-slice pitch, envelope, filter, reverse, choke; FL's *Random*, *Stutter*, *Quantize/Swing* as one-step commands; tempo-following by slice replay | ≥ 95 % of slice points within 10 ms of hand annotation on 50 CC0 loops; a loop replayed from its dumped MIDI equals the file to the bit; a tempo change keeps slices on the grid; drop-to-chopped in ≤ 2 clicks |
| **2. Arpeggiator, chord and scale tools** (note effects) | FL Arpeggiator and Chord tools, Ableton Arpeggiator/Chord/Scale and MIDI Tools, Kontakt 8.6 Tools, Serum 2's arp and clip sequencer | **Technique:** event processing on the absolute song tick (needs tempo and position in the instrument contract). Arp modes, rate with swing, gate, octaves, a step lane with probability and ratchets, latch; chord voicings with inversions and strum; scale lock to the project key; probability drawn from the note's hash | sample-accurate at block sizes 1/37/64/512; bounce = playback; a render from bar 5 equals bars 5… of a full render; works before native **and** hosted instruments; output recordable to the clip |
| **3. Pulsus III** — per-pad outputs and chains (finishing the drum sampler) — ✓ **done in round 37** (ADR 0100, schemas 56–57); the similarity map and any instrument on a pad open | Ableton Drum Rack, FL FPC, Logic Drum Machine Designer, Battery 4, XO | Wire the existing per-pad outputs to strips; a per-pad insert chain; any Cantus instrument on a pad; kit import from a folder (name parsing, then similarity) and SFZ; XO-style similarity map shared with the browser; 808/909-class one-shots rendered from Pulsus and released CC0 | 16 pads, each with its own chain, split to 16 strips in one click; the split kit sums to the unsplit kit to the bit; a folder becomes a mapped kit in one drop; chains at rest cost nothing |
| **4. Modelled grand piano** — *Chorda* — ✓ **Chorda I done in round 28** (ADR 0059; see below the table) | Pianoteq 9 (Oct 2025, ~50 MB), Logic Studio Piano, Keyscape, Garritan CFX | **Technique:** digital waveguide strings with dispersion allpasses, a nonlinear felt hammer (Lamina's, extended with hysteresis), two- and three-string unisons with two-stage decay, phantom partials, a multirate soundboard and a sustain-pedal resonance bank, all from closed-form physics and published measurements; continuous half-pedalling; no task-skipping under load (unlike Pianoteq) — see the plan below | partials within 1 cent of the stretch target on every key; per-partial decay within −25 %/+40 % of published measurements; half-pedal continuous; a blind test (≥ 20 listeners) shows no significant preference for Pianoteq 9 or a sampled grand; 64 pedal-down voices inside 25 % of a core at 256 frames; the legal review done |
| **5. Spectral and granular modes of Exemplar** (Unda's *Grana* grown) | Bitwig 6.1 Sampler (Spectral, Fragments), Ableton Granulator III, Logic Sample Alchemy, Serum 2 | **Technique:** granular scheduling on the sample clock with seeded draws (as Grana), a mip-mapped source so transposing up does not alias, sync/count density, loop and freeze, capture from any track; a phase-locked vocoder for stretch and pitch with formant preservation (Signalsmith Stretch, MIT, as reference), STFT grid anchored to the note, long stretches pre-rendered and cached. The same engine serves warp (§3) and the pitch editor (§3c) | bit-identical at every block size and offline = real time; +24 st grains with no alias above −90 dB; a 2× vocal stretch keeps formants and transients (onset smear ≤ 5 ms); 16 voices × 64 grains inside 10 % of a core |
| **6. Physical-model resonators** (exciter → resonator) | Ableton Collision and Tension, Logic Sculpture, AAS Chromaphone 3, Pigments Modal | **Technique:** exciters (pluck, pick, bow by a friction curve, mallet, noise, sample, live input) into waveguide strings (Gravis's) or modal bars, plates, membranes and tubes (Pulsus's modal voice), coupled, with a body; MPE pressure and slide on bow pressure and position | marimba, vibraphone, kalimba, steel pan, harp, nylon guitar, bowed cello and glass presets each judged "convincing in solo" by a 10-listener panel; pitch within 0.1 cent at any bend; renders repeat to the bit |
| **7. Guitar** (acoustic and electric) | Ample Guitar 4.1, AAS Strum GS-2, NI Session Guitarist | **Technique:** Gravis's string model × 6 with string assignment, an acoustic body, stable sympathetic coupling, pick direction, palm mute, harmonics; a **strummer written as note properties in Cantus's piano roll** (strum time, direction, mute) following the chord track — what no plug-in can do; CC0 Karoryfer electric guitars as Exemplar presets | a chord progression strums like a guitar and follows the chord track; nylon and steel presets judged "a guitar" in a mix by a 10-listener panel; a fretboard strip shows string and fret |
| **8. Additive resynthesis** (Unda's *Partes* grown) | FL Harmor, Logic Alchemy, Zebra 3, Serum 2 Spectral | **Technique:** sinusoids-plus-noise analysis with partial tracking and harmonic assignment, offline, stored as an asset; resynthesis on Partes's rotator bank (no alias by construction), image-to-spectrum, spectral morph between two analyses, the original attack kept | a resynthesised cello, voice and piano pass a 10-listener ABX as "the same instrument"; no partial ever above 0.45·fs (asserted); null at defaults |
| **9. Orchestral section players** | BBC SO Discover (free), Splice INSTRUMENT, Logic Studio Strings/Horns | An Exemplar front-end over **CC0 VSCO 2 CE and VCSL**: articulations by key-switch and by note property, CC1 dynamics across layers, CC11, scripted legato (overlap window and interval-aware crossfade — VSCO has no recorded transitions), release triggers, a section mixer. Honest aim: a finished sketch with zero friction, not a win over BBC SO; later, Cantus's own recordings | a four-bar string line with legato and a CC1 swell is rated "finished" by 7 of 10 producers; presets per section; every pack CC0 and on demand |
| **10. Vowel choir**, then lyric singing | Cubase 15 Omnivocal, Synthesizer V 2, Arturia Augmented VOICES, Hollywood Choirs | **Choir now:** FOF/formant synthesis (Rodet's CHANT, Klatt) with published vowel formants, seeded per-voice jitter, vowel morphing — no recorded voice needed. **Lyric singing later:** WORLD-style source–filter synthesis (BSD) with phoneme timing, gated on a voice recorded for Cantus by consenting singers and released CC0; any neural part single-threaded with a fixed reduction order, or rendered offline and cached | a vowel choir pad judged "usable in a mix" by 7 of 10 producers; bit-identical renders. Singing (later): ≥ 90 % word intelligibility and < 10 cents pitch error on sustained notes; every voice's licence and consent in the notices |
| **11. Acoustic drums** — *partly, round 28: DRSKit in Exemplar, a stereo mixdown (see below the table)* | Superior Drummer 3, EZdrummer 3, Addictive Drums 2 | Mic buses and bleed on Pulsus's layers (each mic a strip), CC4 hi-hat openness, repetition smoothing, CC0 kits (Virtuosity Drums with six mics; Karoryfer) and CC-BY multi-mic kits if ruled in; a browser of CC0 grooves we write | rock, jazz and funk kits with per-mic faders; no identical consecutive sample in a roll (asserted); rated "usable in a mix" against EZdrummer 3's stock kit by a 10-listener panel |

**Strings and winds, modelled and recorded, rendered as Chorda and Tympanum are (the owner,
2026-11-20).** *"¿Podríamos hacer un emulador de cuerdas y vientos con sonidos generados y
sampleados con renders profesionales como Chorda y Tympanum?"* This takes item 9 (section
players over CC0 samples) and item 6's bowed string further: an orchestral instrument family
with two voices, as Tympanum has them. A *modelled* voice is generated from physics. A
*recorded* voice plays CC0 libraries and Cantus's own recordings. A *hybrid* voice puts
recorded attacks under the modelled sustain. All three play in one professional render: the
players seated on a stage, the microphones you move, the room around them. The bar is
SWAM (modelled), BBC SO / Spitfire (recorded) and Logic's Studio Strings/Horns (ease).

- **The families.**
  - *Strings*: violin, viola, cello, double bass, solo and in sections.
  - *Woodwinds*: flute, oboe, clarinet, bassoon and saxophones.
  - *Brass*: trumpet, horn, trombone and tuba.
- **The modelled voice**, in `cantus-dsp` (MPL-2.0; STK is MIT and may be ported, GPL
  references are read only):
  - Strings: bowed waveguide strings with a friction bow (Fides's bow, round 41, and its
    body). The bow's pressure, speed and position, the string chosen, vibrato and a
    resonating body per instrument, measured against published body responses.
  - Winds: bores as waveguides with a nonlinear reed (clarinet, sax, oboe, bassoon), a jet
    (flute) or lips (brass), with tone holes, the bell's radiation, breath noise, and the
    player's breath and embouchure as controls.
  - The modelled voice plays legato, portamento and dynamics continuously, with no layers to
    switch between.
  - **Check patents before the design** (Audio Modeling's SWAM, Yamaha's VL family —
    several have expired); this backlog is not legal advice.
- **The recorded voice**: Exemplar's engine over CC0 libraries (VSCO 2 CE, VCSL), on demand
  (ADR 0030), and later Cantus's own recordings. Articulations by key-switch and note
  property: sustain, legato with interval-aware transitions, staccato, spiccato, pizzicato,
  tremolo, trills, harmonics, col legno and sordino; for winds, flutter and growl. Dynamics
  cross layers on CC1, with expression on CC11, and release triggers.
- **The render, Chorda and Tympanum's class**:
  - the stage drawn from its numbers, each player seated where the orchestra seats them,
    and a section's size (1–16 players) with seeded variation in each player's tuning,
    timing and vibrato;
  - the microphones: close, a Decca tree, outriggers and the room, each to its own strip if
    wanted (an instrument's named outputs, ADR 0124), and the hall's size and depth;
  - both looks (*Drawn* / *Photographic*) and every change visible, in both themes, inside
    the frame budget.
- **Playing**: MPE, breath controllers and CC1/CC11 drive expression; the piano roll carries
  each note's articulation and bowing (up/down) as note properties; legato follows overlap;
  a section can be split (divisi) across the notes of a chord.
- **Done when**:
  - A blind ABX against the recorded libraries Cantus can install is taken by the owner and
    his listeners, solo and in a four-bar phrase per family. The modelled voice is not told
    apart from the recording, or the result aims the next pass, as Chorda's ABX does.
  - A four-bar string line with legato and a CC1 swell is rated "finished" by 7 of 10
    producers, the bar item 9 set.
  - Pitch is within a cent across any bend; renders repeat to the bit; offline equals real
    time.
  - A 16-player section stays under a measured CPU budget, and its voices split across the
    pool.
  - Presets are made by ear, 24 for each family, and every pack is on demand with its
    licence shown.

**The instruments that make Cantus complete (the owner, 2026-11-24).** *"¿Qué otro instrumento
deberíamos simular dentro de Cantus para que quede más completo?"* Today Cantus has synths
(Unda, Calor, Modulus), keys (Chorda, Lamina, Organum), bass (Gravis), drums (Tympanum,
Pulsus), bowed strings (Arcus), the sampler (Exemplar) and the resonators (Fides). With the
guitar, the winds and the choir, a song in any style is made with no outside plug-in. The
order below is the recommendation; the owner chooses at round 43's start. Each one is
built as Chorda, Tympanum and Arcus were:
- Recordings are studied with one estimator for the model and the recordings
  (`tools/arcus/study`).
- The owner takes a blind ABX before it joins `InstrumentKind::ALL`.
- It gets the stage render in both looks, notes' articulations, the project's tuning and an
  end-to-end test.
- Patents and licences are checked before the design.

1. **Guitar: steel-string acoustic, nylon and electric.** It is the biggest gap: the most
   played instrument in pop, Latin and worship music, and Cantus has none. Most of the base
   exists: Gravis's string, Fides's pluck, the amp and cabinet simulation (§3b) and the
   study method.
   - **Strumming from the piano roll.** A chord becomes a down or up strum, with its spread
     between strings and its accent.
   - **Playing.** The string and fret are chosen (by the voicing, or by hand as a note
     property), with slides, hammer-ons, pull-offs, bends, natural and artificial harmonics,
     palm mute and dead notes.
   - **Noise and body.** Finger and pick noise on the strings, and the body's sympathy.
   - **The electric, one guitar for every style (the owner, 2026-11-24)**: clean, funk,
     country (the twang, chicken picking, the B-bender), pop, worship (clean with delay and
     swells), blues, rock, metal (7- and 8-string, drop tunings, high gain, palm-muted
     chugs, pinch harmonics) and jazz (a hollow body, flatwound strings).
     - **The guitar.** The pickups (bridge, middle and neck, single coil, P-90 or humbucker,
       the coil split) and the whammy bar.
     - **The sound around it.** Feedback and sustain from the amp's level, and Fragor's
       pedals and the amp/cabinet chain (§3b) as the rig.
     - **Ready in one choice.** A preset per style loads the guitar, the rig and the playing
       defaults together.
   - **The bar.** Ample Guitar and the modelled guitars of Logic and Native Instruments; FL
     Studio and Ableton ship no guitar at this level.
   - **Two more fretted voices in the family (the owner, 2026-11-24): a banjo and a lap
     steel, each with its tunings.** They share the guitar's string, pluck, strum tool and
     tablature.
   - **Tunings.** The tuning of the open strings is the instrument's own: presets plus any
     tuning typed string by string. It is separate from the project's temperament
     (ADR 0155), which still applies on top.
   - **The banjo.**
     - **Kinds.** Five-string (with its short drone fifth string), open-back or with a
       resonator; four-string tenor and plectrum; six-string banjo guitar.
     - **Tunings.** Five-string: open G (gDGBD), double C (gCGCD), open D (f♯DF♯AD), G modal or
       sawmill (gDGCD). Tenor: CGDA, Irish GDAE. Plectrum: CGBD.
     - **Body.** The head's tension and its bright, short decay.
     - **Playing.** Rolls as a tool (forward, backward, forward-reverse) and clawhammer.
   - **The steel guitars and the slide (the owner, 2026-11-24): the lap steel, the pedal
     steel and slide on any guitar.** The steel is played with a slide or bar.
     - **The lap steel.** Six, seven, eight and ten strings, single or double neck (console
       steel), and the resonator (Dobro-style squareneck). Tunings: C6, A6, E13, C13, B11,
       open E, open G (Dobro's GBDGBD), open D and E7.
     - **The pedal steel, built with the lap steel and not after it.** Ten strings (E9 and C6,
       or a twelve-string universal), its pedals and knee levers raising or lowering chosen
       strings, each set by the user. The pedals' and levers' moves are written in a lane,
       and played live from a MIDI pedal or CC.
     - **The bar or slide.** It moves every string under it together, so pitch glides
       continuously. Its vibrato, slants and lifts are written as the note's glides in the
       adaptive piano roll's bar lane.
     - **Slide on the guitars.** A bottleneck of glass or metal on the acoustic, the electric
       and the resonator, in open tunings: open G, open D, open E and DADGAD.
     - **Playing.** Picks or fingers, blocking, and volume-pedal swells.
2. **Winds: woodwinds and brass**, one instrument, its own and not part of Arcus. A bore is a
   waveguide with tone holes and a bell. Its exciter is a reed (clarinet, oboe, bassoon,
   saxophones), a jet at an edge (flute) or the lips (brass). Breath, embouchure and breath
   noise are its controls, MPE and breath controllers drive it, and it shares Arcus's note
   articulations, tuning, render and recorded voice (Exemplar on CC0 libraries). Its first
   patent check is Audio Modeling's SWAM and Yamaha's VL family; several of VL's have
   expired. The modelled-voice design is in the strings-and-winds item above.
   - **The order to the orchestra (the owner, 2026-12-09: *"vamos como sugieras para hacer
     las cosas excelentes"*):**
     1. Arcus's sections (`research/instruments-next/strings-sections-design.md`, approved
        2026-11-25). They build the player identity, divisi and the stage that every family
        will plug into.
     2. The winds' design study, written while the sections are built. It reads and writes
        only: `research/instruments-next/winds-design.md`.
     3. The winds' engine: the saxophone family first (the owner, 2026-11-25), then the other
        woodwinds, then brass, the hardest. Each family gets its sections through Arcus's
        mechanism.
     4. Last, the orchestra instrument, a layer over the sections: the project's shared stage
        and auto-orchestration.
     - **The judge comes before the model.** Round 45's cymbals passed every spectral test
       and the owner told them apart every time (`research/cymbals-model7/next-plan.md`).
       Spectral gates are necessary but not enough. Each wind starts with a perceptual judge
       calibrated on the owner's blind answers, and analysis by synthesis against the
       references. Only his ear decides what ships (`docs/MODELLING.md`).
   - **The saxophone family (the owner, 2026-11-25): "different kinds of sax."** It is the
     winds' first instrument to bring to the bar, because it carries so many styles
     (jazz, funk, pop, smooth, soul, norteño-sax, banda, cumbia, worship and classical).
     - **The kinds.** Soprano (straight and curved), alto, tenor and baritone, then
       sopranino and bass. Each has a conical bore measured from a real one, its keywork's
       tone holes, its range including altissimo, and its own body colour.
     - **The setup as a choice.** A classical mouthpiece (dark, round) or a jazz one, metal
       or hard rubber (bright, edgy). The reed's strength. The player's embouchure and the
       vocal tract, which shape the tone and the bends.
     - **Techniques per note**, in the adaptive piano roll's profile:
       - growl;
       - subtone;
       - altissimo;
       - bends, scoops, falls, doits and ghost notes;
       - flutter-tongue;
       - key clicks and pad noise;
       - multiphonics;
       - vibrato from the jaw;
       - slap tongue;
       - legato against tongued attacks;
       - the breath noise of a soft subtone.
       Breath, a breath controller, MPE pressure and CC2/CC11 drive it continuously.
     - **Playing characters,** as Arcus has them: a smooth or ballad voice, a funk section
       with tight stabs, a bebop line, a norteño-sax or banda voice, and a classical voice.
     - **Done when** an alto ballad phrase, a tenor funk riff and a norteño-sax line are
       blind-compared with recordings of real saxophones (CC0/CC BY references in
       `tools/sound-refs`, measured with the sound lab) and the owner cannot pick ours
       above chance. The tenor and the alto come first.
     - **Future task: a radiation that moves with the modes (round 51, Halitus round 25;
       `docs/round51/sax.md`, *Future task: the per-mode radiation*).** Today each note radiates
       through its own measured response (8 192 taps: the bell's pressure over the
       mouthpiece's, H = Z_t / Z_in, times a comb on that note's partials). Under a slur that
       response cannot follow the moving modes, so the engine feeds each response only its own
       fingering's pressure and keeps a short level guard. A radiation per mode would follow
       them. Feasibility (the reference's tenor 46, 52, 59, 64, 71 and alto 61, 73): H at each
       partial's nearest mode misses H at the partial by 1-3 dB median, 5-20 dB at worst, and
       the modes end near 5 kHz. So it is a new radiation (per-mode weights, a smooth per-note
       correction, a comb that follows the pitch, a broadband path above the modes), with its
       own goldens, behind a switch until rule I and the owner's ear approve it.
3. **Choir: "aah" and "ooh" by formants.** Pads and worship parts, sections of 1–16 voices
   with seeded variation, the vowel morphed by a control. Sung lyrics come later, under §7a,
   when a freely licensed recorded voice exists.
4. **Tuned percussion: marimba, vibraphone (with its motor), glockenspiel, xylophone,
   celesta, tubular bells.** It is cheap: Fides already models bars, so this needs the
   instrument's own render, presets made by ear and the mallets as exciters.
5. **Harp**, with its pedals (the scale set by the seven pedals), glissandi drawn from a chord
   and the pluck shared with the guitar. It completes the orchestra beside Arcus and the
   winds.
6. **Hand and Latin percussion: congas, bongos, cajón, shaker, tambourine and the rest** on
   Tympanum's engine, played by hand (strokes as note properties: open, slap, muted, heel).
7. **Mexican regional music: norteño, banda, sierreño, mariachi, son jarocho and the
   rest (the owner, 2026-11-24).**
   - **Research first.** Each instrument and its playing are confirmed with musicians and
     recordings before the design. The owner has heard a bajo sexto in norteño "played very
     percussively, as if struck", without being sure it is one.

     A first reading to be checked: norteño's bajo sexto (12 strings in six double courses)
     and bajo quinto (10 strings in five, common in today's norteño and sierreño) play the
     bass line and the chords together. The chords are struck with a pick and damped at
     once: the *apagado*, the chop that makes them sound like a drum.

     The study names every such technique as norteños call them and writes it as a
     technique in the adaptive piano roll.
   - **Norteño and conjunto.**
     - The diatonic button accordion (below).
     - The bajo sexto and bajo quinto, with that stroke.
     - The tololoche, an upright bass, plucked and slapped.
     - The drums.
     - The saxophone of norteño-sax.
   - **Sierreño.** The requinto (a 12-string guitar for the lead), the bajo quinto or sexto,
     and the tuba of sierreño con tuba.
   - **Banda sinaloense.** Its winds are covered by item 2's woodwinds and brass, plus the
     charchetas (alto horns) and the valve trombone. The rest:
     - **The tuba or sousaphone**, carrying the bass.
     - **The tambora**, a bass drum with a cymbal mounted on top.
     - **The tarola**, its snare.
     - **The ensemble.** Its swing, the tuba's articulation and the clarinets' trills and
       runs are written as techniques.
   - **Mariachi.** The vihuela, a small 5-string guitar strummed in its *mánicos*. The
     guitarrón (the bass), the violins (Arcus) and the trumpets (item 2).
   - **Son jarocho.** The jarana, the requinto jarocho, the arpa jarocha (item 5's harp in its
     tuning), the quijada (a jawbone) and the tarima, the dancers' platform.
   - **Marimba.** The Chiapas and Guatemalan marimba with its tremolo, item 4's bars at their
     size.
   - **Cumbia and tropical.** The güira, guacharaca, timbales and the accordion.
8. **The accordion (the owner, 2026-11-24).**
   - **Three kinds.** The diatonic button accordion of norteño (the GCF, FB♭E♭ and EAD three
     rows, push and pull giving different notes), the chromatic button accordion and the
     piano accordion.
   - **The bellows is the performance.** Pressure and direction are a control: a CC, a
     breath controller or the mod wheel. The bellows shakes and the turn of direction are
     techniques.
   - **Tuning and registers.** The reeds' wet tuning (dry, swing, tremolo and musette, its
     beating set by ear). The registers chosen by switches.
   - **The left hand.** The bass and chord buttons.
   - **Also.** The bandoneón and the concertina, as kinds of the same instrument.
   - **The harmonica (the owner, 2026-11-25): different types and tunings.** It shares the
     accordion's free-reed model. One reed for each blow or draw note, plus the player's vocal
     tract, which is what bends make audible.
     - **Types.**
       - The 10-hole diatonic (blues harp) in every key, A to G plus the low and high keys.
       - The chromatic, with a slide: 12 and 16 holes, solo tuning.
       - The tremolo harmonica (two reeds per note, detuned, the Asian and folk sound).
       - The octave harmonica.
       - The chord and bass harmonicas of harmonica ensembles.
     - **Tunings.**
       - For the diatonic: Richter (standard), Paddy Richter, Country, Natural minor,
         Harmonic minor, Melody Maker and Spiral.
       - For the chromatic: solo tuning and its variants.
       - Plus the project's own tuning (ADR 0155).
     - **Techniques as the performance**, all per note, in the adaptive piano roll's profile:
       - draw and blow bends, half-step and whole-step, the 3-hole draw's three bends;
       - overblows and overdraws;
       - vibrato (throat, diaphragm, hand);
       - hand effects (the cup's wah and tone);
       - tongue blocking with slaps, pulls and octaves, and chords;
       - warbles (trills between holes) and chugging rhythms.
       Breath pressure is a CC, a breath controller or MPE pressure.
     - **Played as a harmonica player thinks.** Hole numbers with blow/draw arrows, as a
       tablature view of the same notes (like the guitar's), so a part can be written the way
       harmonica tabs are.
     - **Done when** a blues, a country and a folk passage are blind-compared with recordings
       of real harmonicas. The study measures reed spectra, bends and the vocal tract's
       formants; CC0 or CC BY references are listed in `tools/sound-refs`.
9. **The world's instruments, family by family (the owner, 2026-11-24).** Each is built on the
   family's model (plucked, bowed, blown, struck), with its tunings, its own techniques and
   a recording study. Where a model cannot reach the bar yet, a CC0 recorded voice is used.
   - **Latin America.** The charango, the quena, the zampoña, the bombo legüero, the cuatro
     (Venezuelan and Puerto Rican), the tres cubano, the cavaquinho, the surdo, the pandeiro
     and the berimbau.
   - **Spain and flamenco.** The flamenco guitar, with rasgueado, golpe and alzapúa, and the
     cajón and palmas.
   - **Ireland and Scotland.** The fiddle (Arcus), the tin whistle, the uilleann pipes, the
     Highland bagpipes and the bodhrán.
   - **India.** The sitar, with its sympathetic strings and the curved bridge's buzz; the
     tanpura; the tabla, with its bols as techniques; the bansuri.
   - **The Middle East and North Africa.** The oud, the qanun, the ney and the darbuka.
     Maqam tunings come from the project's tuning (ADR 0155).
   - **East Asia.** The koto, the guzheng, the shamisen, the erhu, the shakuhachi and the
     taiko.
   - **Africa.** The kora, the mbira or kalimba, the balafon and the djembe.
   - **Elsewhere.**
     - The ukulele.
     - The steel pan.
     - The harmonica: blues, with its bends, and chromatic.
     - The church pipe organ: stops, ranks, the swell box and the room, for worship music
       beside Organum's tonewheel.

**Musicians and mannequins for every instrument (the owner, 2026-11-24).** Round 42 builds
them for Arcus as a shared figure module:
- **The figures:** the stylised musician, a realistic woman, a realistic man in a suit and a
  wooden mannequin.
- **How an instrument uses them:** it gives a seat or stand, hand targets with named grips,
  a head attachment and its occluders, and the figure plays it.
- **Next clients, each with its grips and poses:**
  - the guitar family: fretting, pick, strum, slide, the steel's bar;
  - Chorda's pianist: hands on the keys, the pedal foot;
  - Tympanum's drummer: sticks, the kick and hi-hat feet;
  - the winds: embouchure, the keys' fingers;
  - the accordion: the bellows.
- **Its faces are original, never a real person's likeness.**

**One piano roll that adapts to each instrument (the owner, 2026-11-24; before the guitar).**
*"Quisiera que evaluáramos si cada instrumento debería tener su piano roll o si nuestro piano
roll debería ser adaptativo por instrumento, de manera muy flexible, que permita que cada
instrumento se pueda tocar o programar lo más cercano a lo real de manera sencilla."* He plays
guitar: palm mutes, muted strings and strums must be easy. Today a note's articulation is a
closed list of six string marks (`Articulation` in `cantus-core/src/note_art.rs`), the same
for every instrument, so it cannot hold a guitar's or a wind's techniques.

**Decision to take in round 43's contract: one piano roll, adaptive; no editor per
instrument.** Cubase (Expression Maps), Logic (Articulation Sets) and Studio One (Sound
Variations) keep one editor with per-instrument maps, and FL and Ableton have neither. A
separate editor per instrument would split selection, quantize, copy and paste, the
shortcuts and the learning across instruments, and a part moved from the guitar to the
piano would lose its edits. To verify by research before the ADR.
- **An instrument's playing profile.** Each native instrument (and a hosted plug-in, through a
  map the user makes or imports) declares:
  - its techniques, as an open set of ids, not a global enum. Some combine: palm mute with a
    harmonic, sul ponticello with tremolo.
  - each technique's parameters, such as a bend's amount or a slide's target;
  - its continuous expressions;
  - its key names: drum names, a key-switch zone hidden;
  - its tools.

  The piano roll, the score, MusicXML, the MCP server and recording all read the same
  profile.
- **Easy to write.**
  - A technique brush in the toolbar: what you draw takes it.
  - A held key while drawing: M for a palm mute, X for a dead note.
  - A technique lane under the roll, painted across notes like a CC lane.
  - Each note shows its technique as a glyph and colour, never as text that collides.
  - The last technique used stays chosen.
- **Strumming as a tool.** A selected chord, or a drawn line, becomes a down or up strum, with
  its spread between strings, its accent and a humanise amount. Rhythm patterns are painted
  from a strip of ↓↑ strokes, as a guitarist thinks them.
- **Other views of the same notes, not other editors.**
  - Tablature for the guitar and the bass: the string and fret on each note, with an
    optional tab lane.
  - The drum grid with its names.
  - The score.

  Editing in any view edits the same notes.
- **Playing it live.** A key-switch zone or a pedal chooses the technique while recording, and
  a guitar MIDI pickup (one MPE channel per string) records the string and the bends.
- **Standards, and our instruments in other DAWs (the owner, 2026-11-24).**
  - **Profile ids follow MIDI 2.0.** Cantus follows the MIDI 2.0 Note-On Orchestral
    Articulation Profile (M2-123-UM v1.0, MMA/AMEI, 2024): the articulation travels in the
    Note On's attribute, across eight instrument categories. A technique the profile has
    keeps its code, so parts move between instruments and products.
  - **Imports.** Cubase's Expression Maps, Logic's Articulation Sets, Studio One's Sound
    Variations, Spitfire's UACC and Reaticulate import as maps for hosted libraries.
  - **Exports.** VST3's `IKeyswitchController` and Note Expression and CLAP's note expressions
    carry them out to other hosts.
  - **Instruments as plug-ins.** Our instruments ship as CLAP/VST3 plug-ins, today the effects
    only. Each technique is reachable four ways, so no host is left without it:
    - a key-switch and a CC, always;
    - the MIDI 2.0 Note On attribute where the host speaks it;
    - VST3's key-switch list, so Cubase builds its Expression Map by itself;
    - a CLAP extension.
  - **A white paper and the extension's draft.** Guitar techniques, strums, tab positions and
    the combined techniques are not in the profile. Cantus writes that gap down and proposes
    a CLAP draft extension (`free-audio/clap`, open). Contributing to the MIDI Association's
    profile work needs a membership, which is the owner's call.
- **A model change, migrated.** The six string marks become techniques of the bowed and
  recorded-string profiles, and old projects load unchanged (schema bump, fixture, undo fuzz).
- **Done when**:
  - the owner, as a guitarist, writes a strummed part with palm mutes and dead notes faster
    than in Cubase or Logic, and it sounds as he meant it;
  - a violin part with harmonics and col legno is written the same way;
  - a part copied between instruments keeps every technique the target understands and
    reports the others.

**Round 28 (2026-10-15; `docs/round28/sound.md`):**

- **Item 4 — Chorda I is built** (ADR 0059, `docs/instruments/chorda.md`), on the published
  path below: waveguide strings from published tables per key (Rigaud et al.'s
  inharmonicity and aural tuning, Bensa et al.'s strings, Chaigne & Askenfelt's hammers),
  designed dispersion (allpass sections refined until every partial below 5 kHz is within a
  cent), Stulov's hysteretic hammer, unisons at a resistive bridge (two-stage decay),
  phantom partials, dampers with a continuous half-pedal law, the soft pedal (una corda,
  its depth a control), the keys' own strings in sympathy, a multirate soundboard, 88
  voices across the pool, a stored `model`. Measured: every partial on all 88 keys within
  **0.50 cent** (44.1/48/96 kHz, at A 415 and the stiffest setting), T60 within −4 %/+1 % of
  Bensa et al., the half pedal continuous, **64 pedal-down voices in 19.5 % of a core** at
  256 frames, the family's nulls to the bit. Ten presets, the kit shell with the piano drawn
  from its numbers, the ballad demo plays it. A keyboard's design takes about two seconds
  at start (and after a sample-rate change); until it lands the piano is silent and its
  editor says so. **The owner's** (`docs/beta-checklist.md`): the blind test (≥ 20
  listeners against Pianoteq 9 and a sampled grand) — the last *done when* of item 4 — and
  the legal review against the patents ADR 0059 names. **Chorda II, open** (the research's
  second round, `research/instruments-next/notes.md` §6.4): **microphone perspectives**
  (Chorda I has one perspective), **the lid** (open, half, closed), and **per-key voicing
  curves** (a technician's key-by-key hammer and level adjustment); then, after
  2027-10-20, the evaluation of Modartt's approach (point 2 below).
- **Chorda must sound better — the owner, 2026-10-16: "no suena bien la verdad".** Its
  measurements pass (tuning, decay, half pedal, CPU) but the ear does not: measured physics
  is not yet a beautiful piano. Make it sound like a first-rank grand before Chorda II's
  extras, by ear against references: render the same phrases (soft chords, a fast run, a
  pedalled ballad, a ff chord, bass notes alone, the top octave) through Chorda, the
  Salamander Grand (installed in Exemplar), and, for the owner's ears, Pianoteq 9 / a sampled
  grand; compare spectra, attack transients, decay envelopes and the stereo image band by
  band and note by note, and close the gaps — the hammer's felt and noise (the "thump" and
  the strike), the soundboard's body and radiation (the woody resonance, not a filter), the
  attack's brightness across velocity, the release and damper sound, the bass's weight and
  the treble's sparkle without a metallic edge, the stereo spread of the strings and the
  room (a well-modelled close/player perspective and a convolution or algorithmic room).
  Ask the owner what they hear wrong (metallic? thin? dull? synthetic attack? no body?) to
  aim first. **Done when** the owner says it sounds good, and a blind preference test
  against the Salamander shows Chorda at least on par.
  **Round 37 (ADR 0098, schema 54): Chorda model 2**, voiced by measurement against the
  Salamander through the real engine (`examples/chorda_compare`): a body of two synthesised
  radiation responses, the action's noises, a room, a seeded variation per strike; then a
  second pass on the owner's first ABX (2026-11-05: ABX 15/16 both ways; Chorda 2 preferred
  to Chorda 1 7 of 7, the Salamander to Chorda 2 7 of 7 — *"muchos medios, algo borroso, un
  poco nasal"*), with **Chorda II's microphone perspective and lid** as controls (*Mics*,
  *Width*, *Lid*, the room's *Size*). Model 1 bit-identical for old songs. **Open:** the
  owner's third ABX (`F:\projects\daw-r37\abx-kit3\`), the perspective by ear, what still
  measures apart (the middle notes' 1–1.6 kHz +4–5 dB, the 3.2 kHz third −6 dB in phrases,
  the fortissimo chord's crest, the treble's late decay), and per-key voicing curves.
  **Round 38, first: voicing pass three before the third ABX** (owner, 2026-11-08). The
  third kit, measured against the Salamander on its seven phrases (loudness-matched,
  third-octave bands within 25 dB A-weighted of each phrase's loudest, octave-smoothed): the
  error went 4.2 → 3.2 dB from the first ABX's model 2 (model 1: 5.8 dB), but every one of the
  owner's words still measures in its direction — *graves* 60–125 Hz −6 to −10 dB; *medios*
  ~315 Hz +4 to +7 dB; *nasal* middle C 800–1 260 Hz +9 to +15 dB (the 3rd partial) and
  4 kHz −14 dB; *vivo, fuerte* the fortissimo chord's crest 17.6 against 25.4 dB (unchanged)
  and the fast run's envelope spread 10.5 against 14.7 dB; *agudos* +5 to +15 dB above
  6 kHz on loud and high phrases, −10 dB at 3–4 kHz on soft ones; and the top phrase's
  stereo almost uncorrelated (0.01 against 0.21). The owner chose to work on these before
  taking the ABX; a fourth kit follows when they close.
  **Round 40: candidate 16 ships as the default** (`DSP_VERSION` 7, ADR 0098's third
  amendment; the owner, 2026-11-14: *"Ship to master with Chorda's newest version (if it's
  the best) — but keep in the backlog listening and doing the ABX evaluation"*). It meets
  his bar in measures only (`docs/round40/chorda.md`, *Candidate 16*); nobody has heard it.
- **The owner's listening and blind ABX of Chorda's shipped default (candidate 16) against
  the Salamander** (round 40, owner 2026-11-14): the kit is published
  (https://claude.ai/artifact/Jpwa91Tz4V8rbcRrgiXMKg; offline FLAC zip
  `compartir\cantus-chorda-abx16.zip` for listeners outside the organisation; the preview
  `compartir\chorda-preview-16\`): the seven phrases, ABX (16 trials, binomial p), the
  preference per phrase and *"recording or synthesis?"*, by the owner and the listeners he
  hands it to. **Done when** his verdict and theirs are in `docs/round41/` (or the next
  round's) with the numbers: if the Salamander is still told apart and preferred, his words
  aim the next voicing pass (the knobs are merged; a new default is one commit:
  `DSP_VERSION` bump, the pins, ADR 0098); if not, Chorda's sound is called done.
  **Taken 2026-11-25** (`docs/round42/chorda-abx16-verdict.md`). The owner told Chorda and
  the Salamander apart 16/16 and preferred the Salamander on 5 of 7 phrases. He preferred
  candidate 16 over beta.14's voicing on 7 of 7. His aims for the next pass:
  - the ugly mids at middle C;
  - metallic fast runs with no mids;
  - the top octave's missing hammer and action noise;
  - Chorda's constant timbre cue;
  - colours a user can reach with the piano, the mics or EQ.
  The second listener's result is excluded: chance, with plays skipped and both catch
  questions failed.
- **Tympanum's blind listening kit and the owner's verdict** (round 40, owner 2026-11-14:
  *"the same for Tympanum"*): Tympanum is in the picker since round 40's close, its sound not
  yet judged blind. Build a kit like `chorda_abx` (`examples/tympanum_abx`, offline HTML,
  opaque salted file names, loudness-matched, a catch trial of a file against itself): each
  **modelled kit against the recorded kit it was measured from** (the studio kit against
  DRSKit, the jazz kit against Virtuosity) **piece by piece** (kick, snare centre and rim,
  hats closed and open, toms, ride, crash, at three velocities) **and in a groove** (the same
  MIDI through both, every mic and the room), the generated and the *Hybrid* voice each; ABX
  (16 trials, binomial p), preference, and *"recording or synthesis?"* per item. Published
  for the owner and his listeners as Chorda's is. **Done when** the owner's verdict is
  recorded with the numbers; Tympanum's sound is not called done before it (b11 passes 71 of
  162 measured checks; what still fails is in `docs/round40/tymp-engine.md`). After his
  verdict: a demo song that plays it and its mix presets (ADR 0101's floor; both held open by
  name in `demos.rs` and `preset_audit.rs`), and its picker thumbnail with its stage baked.
- **Sectio's onsets: a learned model** (round 37, ADR 0099) <!-- r37:integration -->: the
  brief's *≥ 95 % of slice points within 10 ms of hand annotation* is **not met** — 91.9 % on
  50 loops rendered by Cantus, 75.8 % on MDB Drums' 5 956 hand-annotated hits (88 % within
  20 ms, 91 % within 50 ms); brushed and ridden jazz 43–65 %. The spectral-flux detector's
  points lie a median 3.5 ms before the annotations, and its misses are soft hits it does not
  report at any sensitivity; adaptive whitening (58.6 %) and backtracking (44.6 %) measured
  worse. Next: a small learned onset detector (a CNN or RNN over a log-mel spectrogram, the
  Böck–Schlüter class) of our own, trained only on data whose licence allows it (MDB Drums is
  CC BY-NC-SA: measurement only, never training or shipping; check any pretrained model's
  licence — madmom's are non-commercial), run offline, deterministic
  (a fixed reduction order, `cantus_dsp::math`), with the hand-annotated CC0 loops the owner
  makes as a test set; *done when* ≥ 95 % within 10 ms on both sets without moving any point
  later than the attack's start.
- **Item 11 — DRSKit** (DrumGizmo, CC BY 4.0; ADR 0042's round-28 amendment) installs in one
  step from *Sound packs* (a 2.8 GB download, mixed at install into a 24-bit stereo kit of
  about 470 MB: per-microphone gain, pan, polarity and bleed), plays in Exemplar on General
  MIDI keys with the hi-hat choke, velocity layers and round robins taken **in order**, so
  a roll never repeats a hit (asserted); the piano roll and the channel rack show a row per
  drum by name (*drum rows*). **Still open:** **per-microphone faders** — they need an
  instrument with several outputs, each a strip (the *Mic buses* of this item and Pulsus
  III's per-pad outputs, item 3); CC4 hi-hat openness, repetition smoothing beyond round
  robin, more kits for the item's three styles (Virtuosity Drums, CC0, is a jazz kit), a
  browser of CC0 grooves, and the listening panel against EZdrummer 3. (Round 37, Pulsus III:
  per-pad outputs, chains per pad and SFZ kits are done, ADR 0100; an SFZ kit of several
  microphones keeps one position per key — per-microphone buses for Exemplar's DRSKit wait on
  `InstrumentUnit::process_buses`.)
- **The drum transcriber misses a brush snare** (round 37, drums) <!-- r37:drums -->: on the
  Jazz brushes factory kit (a brushed Pulsus snare, mostly noise) `transcribe_drums.rs` finds
  0 of its 28 snare hits, while every other kit's snare scores 0.67–1.00; the snare class's
  detector wants a body the brush does not have (round 34's audio-to-MIDI, ADR 0086).

- **Chorda's look per preset — the owner, 2026-11-06 (after the sound wins):** *"imágenes de
  pianos de los presets de fondo para que se vea diferente, y la sala y micros o cosas así muy
  pros para que se vean los cambios (tipos de pianos, colores, formas)."* The editor already
  draws the piano from its numbers (`views/inst/chorda_draw.rs`); grow it into a hand-drawn
  scene per preset: the instrument's shape and finish (concert grand, baby grand, upright;
  black lacquer, white, walnut), the lid at its position, the microphones drawn where the
  perspective control puts them, and the room's size and depth behind — every change of a
  control visible in the picture, both themes, inside the frame budget. Scheduled after
  Chorda wins the owner's ABX (round 37 pass two, or the round after). **✓ Round 37
  (ADR 0104, schema 58):** *the piano and its room* is Play's hero — concert grand, grand,
  parlour grand, upright in black, white, walnut, rosewood, each preset's look declared and
  held to its sound, the lid on its stick, the pair and a room pair on stands where the
  controls put them, a booth, a studio, a hall or a church; pickers for the look (never
  audible, one undo step). Open: the owner's eye against the premium libraries' artwork
  (`docs/round37/scene/`).
- **Every string of every key in tune, each measured alone inside the instrument (the owner,
  2026-11-19):** *"en Chorda deberíamos validar afinación de cada cuerda, cuerdas de una nota
  para ver que suenen afinadas también."* Today two things are checked: one string per key in
  the bare string model, every partial within a cent (`chorda_tests_string.rs`), and each key
  whole, its strings mixed, on the curve with its unison's beating bounded (round 40's gate,
  `chorda_tests_tune_gate.rs`). What is not: **each string of a key, alone, through the whole
  voice** (hammer, bridge, coupling, soundboard) at the shipped voicing. To build:
  - a voice hook that sounds one loop of a key and keeps the others still (off, not a sample
    changes — a null test);
  - for every key, every loop: the single-string keys A0–F#1 (21–30, `chorda_tables::strings`),
    both strings of G1–F2 (31–41), the three from F#2 (42 — the function's comment says D2:
    check which is meant), and model 2's horizontal-polarisation loop on the one- and
    two-string keys, struck at velocities 0.3, 0.6 and 0.9 and measured with `tunekit` —
    each loop's partials against its designed pitch (the curve plus its designed unison
    offset), the offsets inside a unison as designed per register, the polarisation loop
    against its own vertical string;
  - tolerances that each say why (a single-string key has no unison to hide in: it is held
    to the whole key's gate itself), a report per key in `docs/` and a page that shows the
    owner every string's error;
  - what it finds is fixed through the voicing lab (`tools/chorda-voicing`), with a
    `DSP_VERSION` bump and the measured size of the change when the sound moves, and the
    owner's ear on the keys that moved.
  - **Built in round 41** (`docs/round41/chorda-strings.md`, the page
    `docs/round41/chorda-strings.html`, `chorda_tests_strings.rs`): the felt
    (`Chorda::set_loops_kept`, a null at its default), every loop of every key at three
    velocities, all within tolerance — the worst E4's first string, +1.35 cents, mostly the
    technician's table; nothing retuned. `strings()` lays three from F#2 (its comment said
    D2). Open: the owner's ear; the key's thud pulls the weak fundamentals of G#1–C2 struck
    alone (a lab question for `knock`); a detune on the fraction moves partials 2–3 up to a
    cent off its fundamental's offset (a lab item if C#3's unison sounds too pure).

**The piano, as the owner decided it (2026-10-10):**

1. **Now — build it on the published path, which needs nothing from Modartt** (✓ done in
   round 28 as Chorda I, ADR 0059: a waveguide, no modal bank, no detuned or non-speaking
   loops): digital
   waveguide strings (J. O. Smith), dispersion filters for inharmonicity (Bank, Välimäki),
   nonlinear hammer models (Chaigne & Askenfelt, Stulov), double and triple strings with
   sympathetic resonance and two-stage decay (Weinreich), a multirate soundboard and a
   sustain-pedal resonance model — coefficients from closed-form physics and published
   measurements, **not** offline finite-element eigen-analysis of a coupled string–soundboard
   with real-time interpolation of the resulting coefficients. Lamina's nonlinear hammer is
   the base.
2. **Later — evaluate adding Modartt's approach** (finite-element modal coefficients
   interpolated in real time) once its patent has expired in every territory where Cantus
   ships, if measurements show it beats ours. The engine's model is versioned, so a second
   model can be added without changing any project's sound.
3. **Before release — a legal review** of our method against the claims of every relevant
   patent found (this backlog is not legal advice) — *the owner's, open; in
   `docs/beta-checklist.md` §2*. Verified on Google Patents: **US
   7,915,515** (Modartt) is active with every maintenance fee paid and expires
   **2027-10-20**; its claim 1 covers a presynthesis module that turns soundboard and string
   parameters into a damping and a frequency per partial for a real-time partial synthesizer
   — so a modal string bank needs the closest look, a waveguide the least; its European,
   French, Japanese and Chinese counterparts have **lapsed**. The review must also cover
   seven **active piano-resonance patents**: Casio US 8,178,772 (to ~2029), Yamaha US
   8,729,376 (~2032), Kawai US 9,330,648 (~2035), Casio US 10,109,268 (~2037), Yamaha US
   10,818,278 (duplex resonance, ~2038), Yamaha US 12,039,960 (~2041) and Casio US 11,881,196
   (~2042). The Karplus–Strong, Stanford waveguide and commuted-synthesis patents are expired.
   *Meanwhile*, Salamander Grand (CC BY 3.0) can download into Exemplar at once: the owner
   accepted CC BY with the credit shown (ADR 0042, 2026-10-10).

**Also worth adding** (after the table, by family):

- **Synths**: a *chip synth* (NES, Game Boy, SID, YM2612 styles; Plogue's chipsynth line as
  the bar — chipsounds is now legacy) by integer chip state and band-limited steps
  (minBLEP/polyBLEP): cheap, loved, deterministic by construction; a *hybrid/texture synth*
  (Omnisphere 3, Zebra 3, Modartt's new Airteq) once Unda, Exemplar's grains and the
  resonators exist — one Play page over all three; an *FM-plus* in the Sytrus class (Modulus
  can grow into it). Vintage polysynths and the 303 are covered by Calor and Gravis.
- **Samplers**: *playable loops* (Output Arcade: loops across the keys, synced and tuned,
  black-key modifiers) — falls out of the slicer plus the spectral mode; *disk streaming* in
  Exemplar (Kontakt-style preloaded heads) before large libraries; a *sample-instrument
  builder* with scripted round robins and legato.
- **Keys and acoustic**: clavinet, harpsichord, celesta and toy piano as Lamina or resonator
  models; tape keys (Mellotron-like) from CC0 recordings; brass and woodwinds by model (SWAM,
  which needs breath or MPE input) as research.
- **Voices**: lyric singing (item 10, gated); a *vocoder-choir* that sings a played chord
  from the user's own voice (shares §3d's tracker). **Avoid** Yamaha US 7,613,612 (active to
  ~2027-12: a choir made by applying one voice's envelope to a recorded ensemble spectrum) and
  check Yamaha US 11,756,558 (to ~2040) before any neural singing vocoder.
- **Playing**: an MPE-first instrument and on-screen MPE keyboard; drum-synth modules as
  small instruments (Pulsus covers the base); instrument racks (layer and split chains, FL's
  Layer channel); Session-Player-style drummer, bassist and keys that follow a chord track
  (§7), built on item 2.

**Done when** items 1–6 ship with the family's contract tests, a manual page in both
languages and presets made by ear; each meets its measurable criterion above and holds up in
its blind comparison; the piano's legal review is done; the scorecard's *sampling and sound
design* and *built-in content* rows (§0.1) show Cantus first or tied-first against every
DAW's stock instruments; and nothing in the repository is a third party's recording.

## 4. Performance at scale

- **A multicore engine**: the processor renders on one thread; top DAWs spread tracks
  and buses across cores with a dependency graph. *Done when:* a 100-track session with
  plug-ins plays at 128 samples on an 8-core laptop.
- Disk streaming of long audio (ADR 0025 left it), lazy loading of samples, a frame
  budget for 200-track arrangements, startup under two seconds.

## 4b. Performance beyond the market (requested 2026-10-05)

*The goal: more tracks and plug-ins than any DAW on the same machine, at a lower buffer,
with zero dropouts — proved by a published benchmark, not claimed.* The principle the best
engines share: **never do work twice, never do work nobody hears, and never let the
real-time path wait.**

**Chorda candidate 16 back under a quarter core** (2026-11-19, beta.15's release; ADR 0098
"What it costs"): 64 pedal-down voices take 26.5–26.9 % of one core on the owner's machine
(test build), beta.14's voice 20.7 %, model 1 17.7 % — over ADR 0059's 25 % by about a
tenth. Make the third pass's parts (second polarisation loop, uneven unison, arrival-time
lags, bass formant) cheaper **without moving a sample** (the c16/DSP 10 pins hold), until
`measure_model_2s_sixty_four_pedal_down_voices` passes again.

**The engine**
- **Anticipative processing** (REAPER's) / **dual-path buffers** (Cubase's ASIO-Guard,
  Logic's live vs playback): tracks that are *not* armed or monitored are rendered ahead
  of time on worker threads in large blocks; only the live path (armed tracks, the input,
  the instrument being played) runs at the 32–64-sample device buffer. This is the single
  biggest lever — it is how REAPER plays sessions others choke on.
- **A multicore graph scheduler**: the track/bus/send/sidechain graph (we already compute
  `strip_order` and delay compensation) split into tasks, run by a lock-free
  work-stealing pool of real-time threads; the critical path first; no allocation, no
  mutex, no syscall in the callback.
- **Real-time OS priority**: MMCSS "Pro Audio" on Windows (`AvSetMmThreadCharacteristics`)
  for the audio and worker threads, Mach real-time policy on macOS, `SCHED_FIFO` /
  rtkit on Linux; worker threads pinned to physical cores, away from the UI thread.
- **A render cache — automatic background freeze** (beyond the market): a track whose
  inputs (notes, parameters, automation, plug-in state) have not changed since its last
  render is played from a cached render on disk instead of being computed; any edit
  invalidates exactly what it touches. Heavy synths cost nothing once they stop changing.
  Ableton/FL/Cubase freeze only by hand.
- **Silence and tail awareness**: suspend any instrument or effect whose input is silent
  once its tail has died (CLAP `tail`, our units' `is_quiet`), wake it on the next event;
  extend the "idle track" skip we have to every node of the graph.
- **SIMD everywhere hot**: explicit AVX2/AVX-512/NEON with runtime dispatch in the DSP
  kernels (filters, oscillators, convolution, oversampling); synth voices processed 8 at
  a time across SIMD lanes; structure-of-arrays voice state.
- **FTZ/DAZ** set in the callback (STATUS round 17 measured 6 % on Sibilus for free).
- **Memory**: per-thread arenas built off the audio thread, cache-line-aligned buffers,
  no false sharing between workers, buffer reuse by liveness analysis of the graph.
- **Plug-in hosting at scale**: out-of-process sandboxes (crash isolation) sharing audio
  through shared memory with lock-free rings, grouped per process to keep the overhead
  low (Bitwig's model); per-plug-in CPU accounting; plug-ins that report latency changes
  handled without a dropout.
- **Disk**: memory-mapped, prefetched audio streaming with a lock-free reader; projects of
  hours of multitrack audio open instantly (peaks cached — round 19 did this for drawing).
- **Research**: GPU DSP for convolution and large FFT work (experimental), and how far
  sample-accurate parameter smoothing can be made branch-free.

**Offline**
- **Export faster than any DAW**: render independent tracks in parallel and in large
  blocks (no real-time constraint), stems in parallel, at 50–200× real time; the render
  cache makes re-exports near-instant.
- Plug-in scanning in parallel, cached, incremental; never blocking start-up.

**The interface**
- Start-up under one second to a playable project (lazy plug-in loading, a cached scan,
  instruments built on first note), project open under a second for 100 tracks.
- 120/144 Hz rendering with input-to-photon latency measured; virtualised views for
  1 000 tracks and 10 000 clips; waveforms and notes as cached meshes (rounds 9 and 19
  started this); zero work when idle (round 18 already guarantees no repaint).
- **What the first measured scorecard left** (round 37, `docs/scorecard/README.md`): Cantus's
  window is ready first (1.31 s; FL Studio 2.82 s, REAPER 1.94 s), but it loses four rows:
  - **Work after the window**: 6–42 s of start-up work after the window — trace it and move
    it off the start or make it lazy.
  - **Memory**: 267 MB private, against FL Studio's 133 and REAPER's 62.
  - **At rest**: 29 % of a core. The engine runs the demo's graph in silence (≈ 13 points:
    rest silent strips, the pad-chain idea above), and the dancer's 12 Hz breath redraws the
    whole window (≈ 16 points: draw it in its own layer or viewport, or breathe slower once
    nothing has moved for a while).
  - **Frame cost**: a full-window frame costs ≈ 16 ms of CPU — cache meshes, redraw only
    what changed.

  The same measuring found that the ticker's 17 ms became 0.3 ms in egui (144 frames a
  second), plus four views repainting outside it: fixed in round 37.
- **Round 38 (ADR 0106, `docs/round38/scorecard.md`)**: the work after the window and the
  at-rest rows are won — every strip, the master and Spatium rest exactly; nothing dances at
  start; Chorda is designed on intent; idle threads sleep (at rest 30 % → ≈ 2 % of a core,
  quiet 2.3 s). **Left, measured:**
  - **Memory** (237 MB on an empty song): Pulsus in each of 256 track slots (31 MB) → build
    kits with the UI's units as native instruments are; the event queue's 3.9 KB events
    (15.9 MB, the meters) → meters in a mailbox of their own, max-merged until read; the
    delay-line pool (12.4 MB) → start small and grow through `PdcNeed`; then the GL driver's.
  - **A frame's cost**: ≈ 4 ms on the main thread and ≈ 8 ms on the AMD GL driver's thread per
    whole-window frame — trace the driver's (vsync?) and redraw only what changed.
  - **The last 1–2 % at rest**: the audio callback's per-pass work for a resting desk (the
    rest checks, tracks, automation, meters) and the open input stream.
- **Round 50: the engine's own start has grown back 0.85 MB** since ADR 0107 (8.0 → 8.85 MB on
  beta.24, `memory_e2e`; its bound let it through until this round's 0.13 MB). Map it by size
  against round 39's (`what_the_parts_hold --nocapture`) and give back what an empty song does
  not use; the largest single blocks are 1 MB, the 256 track slots (0.9 MB) and 68 of 32 KB.
- **A node's measured cost counts the time its thread was preempted** (found at beta.25's
  rehearsal): the profiler's block time goes into a 0.1 EMA as it comes, so one empty strip
  timed while preempted (172 µs against 2 µs at rest) leaves the strips' bundle as a task of its
  own, and a single long chain loses the serial hint (ADR 0038 §6) until the next clustering, half
  a second later. It changes no sample: a loaded machine runs that half second on the pool when
  one thread would do. Reject the outliers (a sample far over the estimate counts only when the
  next ones agree, or the estimate takes the lower quantile), and hold the 80 % rule with fixed
  costs in a unit test of `graph/cluster.rs`, which has none today.

**Proof — a benchmark that keeps us honest**
- A reproducible **DAWbench-style suite** (DSP: N instances of a reference effect chain;
  VI: N voices of a reference synth; a 100-track mix) run on the same machine against
  REAPER, Ableton Live, FL Studio, Bitwig and Cubase; results published with the method.
- **Performance gates in CI**: per-kernel benchmarks, a frame-time budget (exists for the
  UI), callback time histograms; a regression fails the build.
- **A dropout detector with blame**: every xrun records which node ran long, shown to the
  user ("Spatium on Vocal took 3.1 ms") — no DAW tells you this today.
- *Done when:* Cantus sustains more instances than every DAW in the suite at 64 samples
  without a dropout, and exports faster than all of them, on a mid-range laptop.

**Free-running unit state anchored to song time** (round 34, review 2 of the listen builder;
ADR 0083): so a range render's pre-roll converges and an export started mid-song matches
the whole render's frames. Space's FDN modulation rotors and Organum's rotary angle turn
from the unit's reset, not from the song; `render.rs`, `stems.rs` and `freeze_render.rs`
start a range on the fractional sample of its first tick — `SeekFrac`'s whole-sample start
(`listen::begin`) for them too. A sound change: a `DSP_VERSION` bump with the measured size
(`preroll_by_unit` says which units remain).

**Every strip rests like a pad's chain** (round 37, drums; ADR 0100 §6, ADR 0031 §5.1)
<!-- r37:drums -->: a strip with inserts runs them on every pass, even on silence, though every
native insert carries an exact `at_rest`/`skip` contract. Round 37 rests **pad chains only**: a
chain with nothing in, its EQ and lines quiet, no key or note reaching it and every insert at
rest skips its inserts (`EngineStats::chain_rests`). Measured: the studio kit with a chain on
every pad and only the kick playing processes in 0.027 s against 0.018 s with no chain at all
(13 resting, 1 running), and the resting chains are the same bits as the same chains run as
ordinary strips. Extending it to every strip (sends' tails, keys, followers, frozen and
parked strips, the master) is the next step: the same exactness test over the strip fuzz.

- **Fragor's circuits, lane-wise or measured where their time goes (beta.16, 2026-11-20).**
  *Synth fuzz* (the germanium fuzz into the triangle muff, stereo, at 4x) cost 0.35-0.38 of a
  core against the pedal budget of 0.25 and held macOS back from beta.15. beta.16 cut it by
  21 %, the same bits (`tools/test/ab-compare.sh`, `fragor_tests::cpu_synth_fuzz_board`):
  - each circuit's sample with its sizes as constants;
  - the junctions' critical voltage worked out once;
  - the outputs kept from the sample that computed them.

  It is now 0.283 against a pedal budget of 0.30 (`preset_measure::budget`, the owner's
  choice). Measured and not kept: stepping the two channels' circuits phase by phase, so the
  processor overlaps them. It gave the same bits and 0-5 % *more* time, so the solver is not
  bound by latency. The arithmetic counted per sample (~100 ns) is a third of what a sample
  costs (~300 ns for the fuzz, a loaded machine), and nobody has seen where the rest goes:
  - **profile it first.** Windows has no sampling profiler installed (samply needs ETW and
    elevation; WSL has no `perf`); set one up and read Fragor's board on it;
  - then, by what it shows: the solver written lane-wise (`[f64; 2]` per value, left and right
    in one instruction where the two channels agree, per-lane selects where they branch: the
    pivot, the convergence), Estrin's scheme in `fast_exp` (a sound change: `DSP_VERSION`), or
    a tabulated junction as Arca's triodes have (`arca_fast.rs`).

  *Done when* the stereo fuzz-into-muff board costs no more than 0.25 of a core with the same
  sound, and Fragor's budget goes back to the tenth-plus Arca rule it had.

**The realistic figures' frame cost** (r42:arcus-polish2, 2026-11-25; the owner: "No te
preocupes por los tiempos, luego optimizamos o hacemos configurable" — the look first; High
is the default, Light and Auto the fast paths, ADR 0159 "The polish's cost"). Arcus's Play
view with the realistic violinist at High costs about +4 ms a frame at 100 % and +5.5 ms at
200 % over the instrument alone (release, `arcus_hold_budget`, a loaded machine), against
+0.7–1.0 ms at Light. Where it went, per frame (her violin, High; `probe::times`, the timing
probe this round used and took out):
  - the hand's curved patches (`fine_tri`): 1.3–2.0 ms at 100 %, 2.7–3.3 ms at 200 % — 834 /
    1 850 patches, every point lit, textured and toned on its own though each is shared
    with a neighbour (a per-frame cache of the corners' and the edges' points is
    arcus-hands' — round 42, in flight);
  - the per-triangle loop (facing, the neck's test, each corner's colour): ~1.0 ms — the
    left arm's two passes now share their classes and the lighting table is borrowed once
    (r42:arcus-polish2);
  - skinning, normals, the creases' occlusion: ~1.0 ms for both arms (the occlusion's 20
    capsules against every hand corner: a bounding test per capsule is the next lever);
  - tessellation of the arms' meshes: ~0.5 ms;
  - the arm's shadow on the trunk: 0.45 ms drawn per triangle, now a few soft bands from the
    arm's three pieces (~0.02 ms).

  *Next levers*: the patch cache above; cache the arm's skinning across frames while its
  joints move less than a pixel; the occlusion's capsules culled by distance; draw the
  sleeves (half the triangles) from a coarser mesh at High too, keeping the hand's.
  *Done when* High costs within 2 ms of the instrument alone at 100 % and 200 % on the
  owner's machine, with the look unchanged (the sheets compared pixel by pixel).

## 4c. A recording mode for high performance (requested 2026-10-10)

*The owner: "a partial pre-render of every channel that feeds the master — audio, instruments,
with all their effects and automation — each one on its own, just before the master, so while
recording audio only audio is played and summed. Less lag, a smaller buffer, and the musicians
hear everything more faithfully. Manual, always clear that you are in it; to change anything,
leave the mode and pre-render again."*

**What it is.** A manual action, **Prepare to record**, renders each strip that feeds the master
to its own file (32-bit float, at the project's rate), then enters **Recording mode**: the engine
stops running the project's instruments and effects and only reads those files and sums them,
through the live master. It is Freeze, applied to the whole project at once and held as a mode
with a name.

**What it buys, said honestly** (the page and the dialog must say it the same way): it does not
shorten the interface's own round trip (buffer, driver, converters). It lets the buffer go
lower without dropouts because the CPU is nearly idle, it removes the delay compensation of the
frozen strips, and the musician's own channel is the only live path. The status chip shows the
buffer, the measured round-trip and the CPU before and after.

**Decisions (the owner, 2026-10-10)**
- **The recording strip(s) stay live.** Armed strips keep their input, monitoring and chain in
  real time, so the musician hears themself with the least delay. Everything else is baked.
- **The master is a choice**: *live* (default — the real master chain runs on the sum, the
  musician hears the final mix) or *baked* (the whole project is one stereo reference; the
  lightest, but nothing of the master can move).
- **The mix controls are a choice**: *live* — fader, pan, mute and solo (with their automation,
  a gain curve) act at the sum, so "more of my guitar in the headphones" needs no exit — or
  *locked* — those controls are greyed too. To make that work the render is taken **after the
  inserts, sends and effect automation and before the fader and pan**; with the controls
  untouched the result is bit-identical to normal playback.
- **Any other change is blocked, with a notice.** While the mode is on, everything that would
  change the sound (notes, clips, effects, instruments, automation, routing, tempo) is greyed
  out and says "Recording mode — leave it to edit". It is never entered or left by itself.
- **A bar that cannot be missed** across the window while the mode is on: its name, the
  buffer and round-trip, the CPU saved, how many strips are baked, and **Leave**. Leaving keeps
  the rendered files by default (or discards them, the user's choice).
- **Re-entering is cheap**: each strip's render is keyed by a hash of everything that makes its
  sound (its model, its notes and clips, its effects and their settings, its automation, the
  hosted plug-ins' state, the tempo map); only the strips whose hash changed are rendered again.

**Design questions for the ADR**
- *Buses and returns:* the renders are the strips whose output goes to the master. A bus is one
  render that includes what it sums, so a strip inside a bus has no separate mix controls in the
  mode (they are greyed); sends feeding a return are baked into the return's render.
- *Storage:* 10 minutes of stereo float at 48 kHz is about 230 MB a strip; 30 strips is about
  7 GB. The files live beside the project and are **streamed** by a reader thread with a
  prefetch ring (the audio thread does no I/O, ADR 0005), never held whole in memory; the
  dialog shows the size before it starts. Consider 24-bit or lossless compression.
- *Hosted plug-ins* must render offline and deterministically; one that cannot is reported by
  name and stays live (or stops the preparation, the user's choice).
- *Taking a take:* the new recording lands on the live strip and joins the project when the mode
  is left; during the mode it plays through its own strip.
- *The state is the session's, not the project's:* a project reopens out of the mode (no schema
  bump), the cache index and files stay on disk and are checked by hash.

**Tests first** (CLAUDE.md): a null test (baked + summed equals the normal render to the bit,
mix controls included); block-size independence at tolerance 0; delay compensation keeps the
strips aligned; **every `Command` is classified as changing the sound or not, and a new one
fails the build until it is** (the edit lock cannot drift out of date — ADR 0004); a changed
strip invalidates exactly its own render; a crashed session reopens out of the mode;
`rt_memory.rs` counts zero allocations in the mode's audio path.

**Round 36 (ADR 0092): built** — *Prepare to record*, the master live or baked, the mix live
or locked, the lock (armed regions only), arming a baked track by bringing its strip live,
the bar, the agents, built on freeze; the mode is never an undo step; a pre-fader sender
keeps its fader and pan. Left: trading the baked strips' kept latency away (their renders keep it, so the mix stays bit-exact). <!-- r36:record -->

**What the others offer — replicate each piece first** (from memory, 2026-10-10: *verify each
against the product before it is quoted anywhere public*). None of them has the whole mode as
named here; each has a part, and the parts are worth having on their own:

| Piece | Where it exists | Cantus |
|---|---|---|
| Freeze one channel to audio, with its effects (and un-freeze) | Ableton *Freeze/Flatten*, Logic *Freeze*, Cubase *Freeze*, Reaper *Freeze track*, Studio One *Transform to Audio*, Pro Tools *Commit* | step 1 |
| Low-latency monitoring: while a track is armed, skip the plug-ins whose delay is above a limit | Logic *Low Latency Mode*, Cubase *Constrain Delay Compensation*, Pro Tools *Low Latency Monitoring*, Studio One *Low Latency Monitoring* | step 2 |
| A reduced-latency path for the live input while monitoring | Ableton *Reduced Latency When Monitoring* | step 2 |
| Bounce the backing to one stereo file and record against it | every DAW, by hand | the mode keeps the strips apart |
| **The whole project baked at once as a named mode, a banner, a lock, mix controls and master as choices** | none that I know of | step 3 — Cantus's own |

**Order of work** (so the mode is the last layer on two things every serious DAW needs anyway):
1. **Freeze a channel to audio** (§3), with the per-strip hash (a content key for what makes a
   strip's sound) and the on-disk cache. Freeze, Un-freeze and "frozen" shown on the strip.
2. **Low-latency monitoring** for armed strips: a limit (samples or ms) above which the
   plug-ins of a monitored strip are bypassed while recording, listed on screen by name, and
   restored on stop; plus the round-trip figure on the audio chip (§6b).
   *Idea (2026-10-15, from round 28's voice report): limit delay compensation on armed and
   monitored tracks.* Delay compensation aligns every strip to the project's largest
   latency, **the monitored input included**: a singer monitoring through Tonus (2.7 ms)
   hears themself 4 608 samples (96 ms at 48 kHz) late when a linear-phase EQ sits on
   *another* strip (`fx_tonus::monitoring_waits_for_the_projects_largest_latency` documents
   it). Step 2 should cover that case too, as Cubase's *Constrain Delay Compensation* does:
   while a track is armed and monitored, its live path is not held back for latent
   plug-ins elsewhere (or those are bypassed, named on screen), and the recorded take is
   still placed to the sample.
3. **The recording mode** above, on top of 1 and 2: *Prepare to record* freezes every strip that
   feeds the master in one go; the lock, the bar and the choices are this step.

**Where it helps, and where not** (the owner's question, 2026-10-10): it helps a heavy project
(big instruments, many latency plug-ins) on a modest machine recording at a low buffer; it gives
the musician a headphone mix that can still be changed (each strip stays apart, the fader is
live); and it removes the dropout in the middle of a good take. It does **not** shorten the
interface's own round trip, many musicians already solve the case by bouncing a stereo backing
or opening a clean project, it costs real disk (about 7 GB for a large project) and a lot of
care (hashes, the command lock, bit-exact tests), and it matters less as the multicore engine
(§4b, wave 2) gets faster. So: keep it, build it last, and let steps 1 and 2 earn their place
first.

**Related:** automatic background freeze (§4b, §3 "freeze tracks") shares the cache and the
per-strip hash; the CPU-saved figure reuses the callback histogram and dropout blame (§4b).
**Done when** a 40-strip project with heavy instruments records an audio take at the interface's
smallest stable buffer with a CPU load a fraction of normal playback's, the musician can tell
the mode is on at a glance, and leaving it, editing and coming back re-renders only what changed.


## 4c.2 Rendered tracks in the arrangement, and who decides when to render again (asked 2026-11-29)

The owner, 2026-11-29: *"Hay que pensar en un modo que adentro del arrangement pueda exportar
las pistas en wav por si el user quiere ahorrar CPU, y con un cambio que él decida si volver a
generar."*

**Three quarters of it already ship**, and that is the place to start from honestly:

- **Freeze** (ADR 0064, schema 37) plays a strip — everything it gathers and its chain up to
  the width — or a track's own source from a render instead of computing it, frees the CPU,
  unloads the hosted plug-ins of what then rests, and gives it back **live and bit for bit**
  when unfrozen. The render is found on disk by a **content key**: the SHA-256 of what makes
  the sound (the chain, everything gathered, the automation and modulators that reach it, the
  audio sources, the tempo map), plus the rate and `DSP_VERSION`. So the same sound is the same
  file **for any project** — an undo and a re-freeze cost nothing, and two songs sharing a bus
  share the file. No other DAW does that.
- **Bounce in place** (ADR 0064 §6) is the permanent half: a new track under the original, the
  original muted or removed, the audio on the grid, the automation and the modulators carried.
- **The recording mode** (§4c step 3) is already *"freeze applied to the whole project at once
  and held as a mode"* — but aimed at the latency of a take, not at the CPU of everyday work.
- `freeze_render::write_wav` already exists beside the cache writer.

**So what is actually missing is the part the owner is asking about: who decides when the render
is made again, and seeing what it costs.** Today an edit that would change a frozen sound is
*refused*, naming the target to unfreeze (`freeze_guard`). That is the only policy, and it is
the right default — but it is not the only sensible one.

**1. The gesture: *Rendir las pistas* in the arrangement.** A panel over the arrangement that
lists every track with **its measured share of the CPU** and what rendering it would save,
dearest first, a tick each; *until the load drops under X %* ticks them for you, in that order.
One command, one undo step, a progress bar with *Stop*, and the renders are ordinary freezes
underneath — so unfreezing is bit-exact and the cache is shared by content key. **Nobody shows
you "render these three and you save 38 %"**; every DAW makes you guess which track is the
expensive one.

**2. The choice he asked for, per project and overridable per track:**

| | what an edit does | what you hear | who it is for |
|---|---|---|---|
| **Blocked** (today) | refused, naming what to unfreeze | always the truth | the default; nothing can lie |
| **Deferred** (new) | allowed; the render is kept and marked **stale** | the OLD sound until you press *Render again* | writing and arranging on a modest machine |
| **Live again** (new) | allowed; that track quietly goes live, its CPU back | always the truth, at its price | a track being worked on inside a heavy song |

**3. The rule that makes *Deferred* safe, and it is not negotiable: a stale render never leaves
the project.** Export, stems, bounce, a master render, the plug-in build — each one renders what
is stale first, or refuses with the list. On screen the stale ones are marked on the track, in
the strip and in a transport chip (*"3 pistas rendidas están desactualizadas"*) that cannot be
missed, and *Render again* is one click from it. Without that rule, "deferred" is a machine for
shipping the wrong mix, and no setting is worth that.

**4. WAV where the user can see it.** The cache stays `.cfrz` (ADR 0050's block-checksummed
format: that is what makes a re-freeze instant and the file sharable by key). Beside it,
*Exportar las pistas rendidas a WAV* writes them as plain 32-bit float WAV into the project's
audio folder, named after the track, for handing to anyone — `write_wav` is already there. What
it does **not** do is show them as clips in the arrangement: "it is audio now" is what **bounce**
means, and keeping the two apart is what keeps the undo honest.

**5. The budget, which the backlog already wants** (§4b, *automatic background freeze*): with
*keep the load under X %* on, the engine renders the dearest eligible tracks in the background
and unfreezes whatever the user touches. The owner's own first customer is Tympanum's model 7 —
**106.8 % of a core for a busy kit** measured in round 43 against 7.0 % for the tables — which
with this mode costs nothing while he works on another track.

**Where it must be careful.** A live input anywhere in what a render plays refuses it (as bounce
already does); a frozen target whose render is stale must still refuse the edits that cannot be
deferred at all (a tempo change, the pan law, a project replaced — §4c's project-wide class);
and the stale badge must survive save and load, which means the model stores *the key the render
was made for* and *the key the target holds now* — one field more than `Frozen { content }`
carries today, and a schema bump.

**Done when** a project whose instruments cost more than one core plays under 20 % with its
tracks rendered, an edit inside a rendered track is allowed or refused exactly as the chosen
policy says, a stale render can be heard but cannot be exported, unrendering gives the live
sound back to the bit, and the panel's saved figure matches what the meter then shows.

**Related:** §4c (the recording mode shares the mode's banner and lock), §4b (the render cache
and the cost figures), ADR 0064 (what a render is and what a content key covers), ADR 0050 (the
cache file).


## 4c.3 Tympanum bakes its own pieces — the third voice (asked 2026-11-29)

The owner, right after §4c.2: *"esto de freeze debe ser un feature de Tympanum también… me
gustaría que Tympanum por sí solo pudiera hacer esto"*. He is right, and it is a different
feature from the DAW's: freeze renders **a track**, so you lose the instrument. This renders
**a piece**, so the kick can cost nothing while the snare you are sculpting stays alive — and
an instrument that can do it alone does it in a plug-in host too, where Cantus's freeze is not
there to help.

**Where it goes is already on screen.** A modelled kit chooses its voice today — `Generated` or
`Hybrid` (ADR 0124's third amendment, `tympanum_voice.rs`, the row drawn under the lit kit).
This is the third value: **`Baked` (horneada)**, and unlike the other two it is **per piece**,
which is the model change (a field per piece, so a schema bump; `voice` itself is already stored
text).

**What a bake is: the struck voice recording itself.** Off the audio thread, in the background,
with a progress bar and *Stop*: for the chosen piece, *N* velocity layers × *M* takes, the takes
differing because the strokes already wander by their causes (round 43: where a stroke lands and
how fast, drawn from the piece's own count — so the variation is physical, not drawn on the
sound), each tail trimmed at the measured noise floor. Stored in the **instrument's own** cache
— not the project's — keyed by the SHA-256 of that piece's physical parameters plus the rate and
`DSP_VERSION`, exactly as freeze keys a strip: **the same drum is the same file for every
project**, so re-baking after an undo costs nothing and two songs share the files.

**Who plays it: the measured path, unchanged.** It already does velocity layers, the level law,
round robin and the onsets. Generations 5 and 6 are tables from *somebody else's* recordings; a
bake is tables from **your own physics**. Almost nothing new runs on the audio thread, which is
why this is cheap to build and safe to ship.

**Store the audio, never a new fit.** The temptation is to identify the bake into a table, as
models 5 and 6 are. That is exactly what the owner rejected by ear (*"suena horroroso"*), and
round 43 measured why: a free parametric fit of a recorded hit lands 4.37 dB from it per cell —
**further than a different stroke of the same drum** (2.2–2.8 dB). A bake must be the physics
itself, bit for bit, not an approximation of it.

**What a bake cannot do, said plainly** — which is why it is per piece and never the default:

- a second stroke no longer meets a head that is **still moving** (the model's own argument for
  existing);
- the pieces stop **hearing each other** (the snare's buzz under the kick), unless what each
  hears is baked into it, which bakes a mix and not a piece;
- the per-stroke pitch glide and the stroke-to-stroke variation become **round robin among the
  takes you baked**;
- the continuous controls (tuning, ring, the hi-hat's pedal) stop moving, or need a **grid**
  (openness × velocity for a hat is the expensive case: say the file count before it starts).

So the rule on the face: **bake what is finished, keep alive what you are working on.**

**The regenerate switch, inside the instrument.** Touch a baked piece's parameter and, unlike
§4c.2's mix default, the default here is **live again** — you are sculpting, you must hear it —
with *stale* (keep playing the old bake, marked, until *Bake again*) and *blocked* as the other
two. An instrument is not a mix: the default differs on purpose.

**What it buys, measured.** Round 43's `full_kit_cost`, every generation in one run: a busy kit
takes **106.8 % of a core** under model 7 against **7.0 %** under the tables. Baking is the
economy tier the measurement called for — and it is **exact**, which a cheaper integrator never
is.

**And the export nobody offers**: *Export this kit as a sample pack* — the physical kit written
out as a real Cantus pack (and a DrumGizmo-shaped folder), its physical parameters recorded
inside it, free forever (the owner's decision on Cantus's own packs), playable in another DAW.
A modelled instrument that hands you the sample library it generated, with the drum that made it
still on screen.

**Disk.** Nine pieces × 8 velocities × 3 takes × ~3 s stereo float at 48 kHz ≈ 250 MB; at 24
bits with the tails trimmed, about half. A quality choice, with the figure shown before it runs.

### Built, 2026-11-30 (ADR 0169) — and what is still open

Built in four deliveries on `r43/tympanum`: `cantus_dsp::pulsus::bake` (the piece drives the
real bank and records itself), the baked voice inside the bank, the project's key with the
engine's workers and registry, and the face with its switch. **The kick: 35.6 % of a core
computed, 0.17 % baked — 209×.** A stroke on a drum at rest is the live voice's own stroke,
sample for sample, through the whole engine.

Four things above were settled differently once they were built, and the reasons are worth
keeping:

- **No schema bump.** The voice is already stored *text*, so the baked pieces are a text key
  (`bake`) of their indices and the switch another (`bake.when`). An older song opens with
  nothing baked, and one `SetInstrumentText` is its own exact inverse.
- **The pieces go on hearing each other.** The worry above — *"the pieces stop hearing each
  other… unless what each hears is baked into it, which bakes a mix"* — had a third answer: a
  take keeps the **air the piece pushed out** beside its sound, which is the piece's own source
  and not a mix of anything. A baked kick leaves a live snare's buzz under it unchanged, to the
  bit. What stays true is that a baked piece cannot **answer** the others.
- **A bake belongs to a piece, not to a table.** Building this found that the studio kit's four
  toms over three struck drums put two pieces in one place, where the second's stroke re-tuned
  the first while it still rang. Fixed in the bank (places per tom table), and every kit is now
  held to it by a test.
- **In memory, not on disk, for now.** A bake is deterministic, so the engine makes it again
  when a song that asks for it opens: the cache keyed by the content hash is a *speed*, not a
  meaning, and is the first of what is left.

**What is left here**, in the order it is worth doing:

1. ~~**The cache on disk**~~ **done, 2026-11-30** (ADR 0169's amendment,
   `inst::tympanum_bake_disk`): `<data>/cache/tympanum/<key>.cbake`, written when a worker
   finishes a bake and **read instead of rendered** when one is asked for again — tens of
   milliseconds against ten seconds for a kick, the same bits, because a bake is deterministic.
   The instrument's folder and not a project's, so the same drum is the same file for every
   song. The name is FNV-1a over what the bake is (the kit, the piece, its table, the tuning,
   ring and gain by their bits, the grid, the rate, the trim, `DSP_VERSION`) **and the file
   repeats that identity inside itself**, so a collision can only miss the cache and never
   serve one drum's sound for another's; a file that does not read whole is refused rather than
   played. Settings says what it holds, beside the sample cache, with a *Clear*; the folder
   keeps to 4 GB by letting the oldest go, and leaves alone anything written in the last ten
   minutes (another window may be writing it). Measured (`bake_weight`): a kick 23.7 MB, a
   snare 5, a rack tom 15, a floor tom 39 — a six-piece kit a little under 100 MB.
1b. **Streaming a bake from disk** — the part of item 1 that was *not* built, with the reason:
   it is what would let one session hold more than the registry's 512 MB, and a six-piece kit
   is a little under 100 MB, so that ceiling is six kits deep. Streaming a take means a disk
   read under a real-time deadline (ADR 0005) and the prefetching machine a sampled kit needs
   — a real cost with nothing to show until a kit asks for more than the budget. Build it when
   one does.
2. ~~**Export this kit as a sample pack**~~ **done, 2026-11-30** (ADR 0169's second
   amendment; `cantus_content::tympanum_pack`, `tympanum_pack_job`, the face's *Pack…* chip):
   the kit written out as a **DrumGizmo-shaped folder** — a `<drumkit>` file, a `Midimap.xml`,
   one `<instrument>` file a piece and a 24-bit WAV a take — which is an open format with a
   published layout, which Cantus already *reads* (written against the real DRSKit, whose files
   are the fixture the writer is held against), and which nothing has to be bought to open.
   `cantus-physics.json` goes with it: the model, `DSP_VERSION`, the kit, the rate and each
   piece's table, tuning, ring, gain and grid — the tables named rather than copied, because a
   table *is* the drum. One gain for the whole kit and only if something would clip, so the
   pieces keep their balance to the bit. The writer is in `cantus-content` (GPL) and the job in
   `cantus-ui`, never in the MPL engine (ADR 0047). The end-to-end test writes the kick's
   twenty-four strokes through `CantusApp::assemble` and **installs the folder back into
   Cantus** as anybody else's kit. Free forever, as the owner decided for Cantus's own packs:
   the sounds a user's copy generated are theirs, with no condition and no credit asked.
3. **A hat's grid** (openness × velocity): untouched, because no plate is a struck piece yet.
4. ~~**The kick's long tail, for the ear**~~ **done, 2026-11-30.** Measured on both sides
   first (`tools/tympanum-phys/tail.py`, `docs/round43/tympanum.md`): two recorded kits agree
   that a muffled kick is under −60 dB by about **one second**, its fundamental's T60 between
   **0.63 and 0.94 s**, while ours was still over −60 dB at nearly seven. The cause was in the
   fitted loss curve — σ dipped to **0.69 1/s at 70 Hz**, a T60 of ten seconds, which only the
   modes with a nodal diameter ever show, because they move no air for the radiation term to
   carry off, and the fit's judge never looked past 600 ms. **The fix was the judge and not the
   number**: `CANTUS_TAIL_T60` puts the recorded band's T60 into `fit_all.py`'s cost, with a
   drum that never comes to rest refused outright, and the whole loss group fitted again. The
   fit chose σ(70) = **2.33** — a tenth from the 2.25 the recording itself measures — and paid
   for the late energy it lost by **halving the batter's radiation resistance** (17.14 → 10.81),
   which is where it was cheapest. Its tail term is **0.0**. The match where it can be heard is
   unmoved (the audible cells 3.24 → 3.28 dB a cell), the band's T60 4.52 → **2.41 s** against
   the recording's 3.07, under −60 dB 3.79 → **1.88 s** — and the piece's bake fell from 39 MB
   that never came to rest to **23.7 MB, at rest in 3.33 s**. No `DSP_VERSION` bump: model 7 is
   unshipped and pins no hash (ADR 0168). The **pillow** — a friction patch that damps every
   mode and not only the ones that radiate — was not needed to get there and stays unbuilt; if a
   piece ever needs a tail shorter than its radiation can explain, that is the physics to add.
5. **The bake's in-zone level**, found by the groove demo and fixed the same day, is worth
   keeping here for the shape of what is left to look for: a velocity between two layers played
   the lower layer's take at the lower layer's level, so a ghost note sat **7.9 dB** under the
   live voice — a sampled kit's oldest flaw and not the drum's memory at all. A baked take is
   now brought to the level its own velocity asks for, read between the two layers' **measured**
   levels (the bake's own law, no table beside it), exactly 1 at a layer's own velocity. After
   it: each stroke **1.08 dB** from the live voice on average, 60 % within 1 dB, the worst 4.2.

**Tests first.** A baked stroke equals the live voice **to the bit** at every layer; unbaking
gives the live voice back; the key moves with any physical parameter and with the rate; a bake
renders a piece with the others silent (a bake is a piece, never a mix); the level law holds
across the layers; nothing is allocated on the audio thread; and the end-to-end test bakes
through `CantusApp::assemble` the way a user does.

**Related:** §4c.2 (the same three policies, a different default), ADR 0064 (what a content key
covers), ADR 0124's third amendment (the voice row this joins), ADR 0168 and
`docs/round43/tympanum.md` (the cost that asked for it).


## 4d. The GPU as an optional accelerator (asked 2026-10-10)

The owner asked whether the engine could use the GPU, optional and configurable, or CPU
and GPU together. **Not a replacement for the engine**: real-time audio is small blocks
under 1–5 ms deadlines, a CPU→GPU→CPU round trip costs latency, and no operating system
schedules the GPU with real-time guarantees. **Useful where the work is massively
parallel or not under a deadline**:

- **offline**: export, freeze, bounce (no deadline at all);
- **heavy parallel DSP**: partitioned convolution with long impulse responses, spectral
  work (time-stretch, the §3c pitch editor, denoise), the §7 AI models (stem separation),
  additive or physical-model synthesis with thousands of partials;
- **mixed CPU + GPU through anticipative processing** (§4b): tracks not being recorded or
  played live are computed ahead in large buffers, where the GPU's latency stops mattering;
  what is armed or played live stays on the CPU;
- **the interface**: waveforms, spectrograms, meters.

Rules: always a CPU fallback (a block the GPU misses is computed on the CPU, never a
dropout); a setting (*Off* / *Offline only* / *Mixed*); the GPU path in its own crate
(`wgpu`: Vulkan, DX12, Metal) so `cantus-engine` stays `forbid(unsafe_code)`; the
bit-exactness guarantee either kept with deterministic kernels or the GPU path declared
"equivalent within −120 dB" and excluded from it, documented per process. An integrated
GPU with shared memory (the owner's Ryzen 7 7735HS) has no PCIe trip — a good first
bench. **Order**: after anticipative processing and plug-in sandboxing; first a measured
prototype (GPU partitioned convolution vs. the CPU one: latency, CPU saved, misses), then
spectral and AI work if the numbers hold. *Done when:* a GPU-accelerated process is
measurably cheaper than its CPU twin at 256 frames with zero misses, and switching the GPU
off changes nothing but the CPU load.


## 4e. The engine against the market — to evaluate and research (asked 2026-10-10)

From an honest assessment the owner asked for (*how does our engine compare with the
market?*). **Already first-rank by design**: bit-exact determinism (offline = real time,
parallel = serial, any block size — tested, fuzzed; no commercial DAW is known to promise
it), real-time discipline enforced by tests (no allocation, lock or I/O on the audio
thread), a multicore pool that also splits one heavy instrument's voices (round 24,
ADR 0038), delay compensation, one build with ASIO and WASAPI. **Not yet proved against
anyone**: no number has been measured beside another DAW. Each item below is to be
evaluated and researched, with the section that holds it where one exists:

1. **A measured comparison** (the first step, so every other claim rests on data):
   DAWbench-style DSP and VI tests (§0.1, §4b "Proof") run on the same machine in Cantus,
   REAPER and FL Studio — most tracks/plug-ins at 64/128/256 frames, round-trip latency,
   CPU at a fixed load; published with the method.
2. **Plug-in crash isolation** (§4b "Plug-in hosting at scale"): a hosted plug-in that
   crashes takes Cantus with it today; Bitwig and REAPER's bridge isolate them. The most
   important gap for real users with third-party plug-ins.
3. **Anticipative processing** (§4b): REAPER-style rendering ahead of tracks not armed or
   played live, in large buffers — huge sessions at low latency; also the base for §4d's
   mixed CPU + GPU mode.
4. **Scale proved, not assumed**: sessions of 200 tracks with 50 third-party plug-ins
   (commercial synths and effects, not only ours) at 128/256 frames, a 10-minute live run
   on a real interface with zero overruns (BETA blocker 2's second half), and the UMC in
   duplex.
5. **Voice splitting for the remaining instruments** (ADR 0038 covers Calor, Unda,
   Exemplar): Modulus, Lamina, Organum, Gravis and Pulsus II; and the **CLAP
   `thread-pool` extension**, so hosted plug-ins can use the same pool (the same
   `cantus_rt::fork` could serve it).
6. **Audio features the market takes for granted, on the engine's side**: warp /
   time-stretch and pitch-shift of audio clips (§3), **ARA 2** so Melodyne and similar
   editors work inside a clip (new; weigh it against our own §3c editor), surround and
   Dolby Atmos (§0.2).
7. **Platforms** (§2): Linux first, then macOS.
8. **Proof of the concurrency core**: a loom model of `cantus_rt::fork` and the pool's
   queues and cells (only stress tests and the fuzz hold them today), and Miri where it
   applies.
9. **The GPU as an optional accelerator** (§4d).

*Done when:* item 1 is published and every item above has either landed with its own
measurement or been decided against with the reason written down.

## 5. Content

- A **factory sound library** (round 20 builds the content manager): CC0 drum kits,
  Cantus's own rendered kits (an original 808/909 family from Pulsus), instruments from
  CC0 sample libraries (Osiris Piano, VSCO 2 CE, VCSL, Karoryfer) loaded in Exemplar.
- **Presets**: a shared preset library across instruments with tags and audition through
  the user's own clip (research/instruments/family.md §6); dozens of musical presets per
  instrument and effect, made by ear. *✓ Round 37 (ADR 0101):* 511 factory presets at their
  floors (instruments ≥ 24, effects ≥ 12, kits 16), tagged by style and role, the library's
  as data; each rendered by a test in its role's ±2 LU window, unclipped, under its CPU
  budget; the browser filters, searches and auditions on a phrase or the user's clip; every
  unit's presets heard on the website; `find_presets`, `audition_preset`. **Open:** made by
  measurement — the owner's ears, first on the 20 presets their headroom holds under their
  window, the eight new kits and the sidechain (ducking) presets.
- **Instrument gain staging**: Lamina and Exemplar sit 8–9 LU under the others at unity
  (docs/round19/fixes-mix.md) — calibrate with a migration so old projects keep their sound.
  *Round 37 (ADR 0101, Gain staging):* the presets were fitted to one level per role instead
  of the units (no migration needed, schema 57 not taken); a kind-level calibration was
  measured and not made.
- Demo songs by real musicians, and template projects per genre.
- **A catalogue of free instruments and grouped sound packs with covers, inside Cantus (the
  owner, 2026-12-03)** — research and proposal in `research/content/catalogue-2026-12.md` (over
  round 20's `instruments.md` and `samples.md`). One view, two kinds of card: **Install**
  for open-source plug-ins, fetched from the author's own release, checked against a SHA-256 in
  Cantus's signed manifest, unpacked into the plug-in folder, scanned and offered in the picker,
  uninstalled exactly (Surge XT, Odin 2, OB-Xf, Dexed, Geonkick, Six Sines, Firefly Synth 2,
  JC303, RipplerX; the source mirrored beside Cantus's release); and **Get it** for freeware,
  which only opens the vendor's page and says what it asks (an account, an e-mail, iLok) —
  **BFD Player** (the "Player" the owner was told about: free 5 GB acoustic kit, VST3, needs a
  BFD account), MT Power Drum Kit 2, sforzando, TyrellN6, Vital, BBC SO Discover, Decent Sampler
  with Pianobook, Ample Guitar and Bass Lite. Spitfire LABS is gone (Splice INSTRUMENT). Packs
  get **groups** (pianos, drums and percussion, orchestra, bass, world, one-shots and loops,
  spaces) and **a cover each, drawn by Cantus** — never a vendor's mark — a manifest format
  bump; next packs: the rest of VSCO 2 CE, VCSL instruments, Freepats' electric percussion, SM
  Drums, the remaining Karoryfer CC0 sets. **His:** a BFD account to test BFD Player in Cantus
  before it is recommended; round 20's source-mirroring and GPL §7 questions. Surge XT and
  Odin 2 are installed on the build machine, so their compatibility pass needs nobody.
- **Chorda's added and movable microphones (the owner, 2026-11-12: after Chorda 3)**: on the
  modelled piano, *Add a microphone* and each mic's pattern, distance, aim and height (as
  Tympanum's modelled kits do in round 40), drawn in the scene where it stands; round 40's
  mixer has only Hammers, Player, Audience, Room and Mechanics. First the model must sound
  like the Salamander.
- **Photographic pictures on the GPU, CPU as fallback (the owner, 2026-11-12)** — analysis in
  round 40's `research-p3/gpu-scenes.md`: option B, **wgpu on its own headless device on the
  scene worker**, as another `PixelBackend` wrapping the CPU one (safe API, `forbid(unsafe_code)`,
  Metal/DX12/Vulkan/GL, ~4–8 MB binary); expected 7–20× end to end (full bake ~60–150 ms on the
  owner's 680M), so a glide shows the full picture. Setting *Auto · GPU · CPU*; lazy start (first
  bake on CPU while the GPU warms); Auto uses the low-power adapter (never wakes a dGPU — DPC
  latency); a self-test against CPU per adapter+driver and a crash mark; dispatches far under
  the 2-s TDR, a hard cap on the BVH loop; any error/time-out reruns on CPU; buffers freed after
  each bake, device dropped after ~30 s idle. Goldens stay on CPU; GPU compared by tolerance,
  bit-identical with itself. **Gate first (2–3 days)**: a headless-wgpu memory/timing probe per
  backend (go if a dropped device leaves ≤ ~10 MB, full bake ≤ ~150 ms, no new xruns), else
  faster CPU code instead (SIMD shading, fewer reflection rays). Port ~14–20 builder-days, round
  41–42, after the owner approves the Photographic look. Drawn stays on CPU.
- **Tympanum's Grooves (the owner, 2026-11-12: "después")**: a library of played MIDI grooves
  for the acoustic drummer (round 40 phase 3) — browse by style, tempo and feel, tap a rhythm
  to find one, drag to the arrangement, variations and fills per section; grooves written by
  us (CC0) or CC0/CC BY sources only.
- **Recorded pianos inside Chorda (the owner, 2026-11-12)**: "¿podríamos agregarlo como opción
  también adentro de Chorda de manera descargable?" Chorda's model menu offers, beside its
  modelled pianos, the downloadable recorded ones (the Salamander Grand · 8 or 16 layers, later
  others): chosen and not installed, the menu says its size (*Obtener · 742 MB*) and installs it
  from the pack; installed, the track plays it through Exemplar's engine with Chorda's face, its
  controls that apply (dynamics curve, tone, release, room, stereo width) and the same preset
  slots, so going between modelled and recorded keeps the notes, the automation that maps and
  the mixer strip, undoable. Nothing is downloaded by default (ADR 0030). Needs an ADR (who
  owns the sound: a Chorda "source" over Exemplar's sample engine, not a copy of it) and an
  e2e test through assemble with a synthetic pack in the Salamander's layout.
- **CC BY content (ADR 0042, the owner, 2026-10-10)**: CC0 *and* CC BY 3.0/4.0 packs are
  accepted, with the credit always shown (NC, ND, SA still refused). To do in
  `cantus-content`: the manifest test accepts `CC-BY-3.0`/`CC-BY-4.0` and requires a credit
  line and the licence file; *Sound packs…* and *About ▸ Credits* show the credits;
  `xtask notices` generates a *Content* section. First packs: Salamander Grand (for
  Exemplar, ahead of the modelled piano), Naked Drums, the DrumGizmo kits (not
  *Aasimonster*), Dustyroom's acoustic kit; VocalSet for the voice work.
  *Status:* ✓ the Salamander Grand (round 26, ADRs 0042 and 0050); ✓ **DRSKit 2.1** of the DrumGizmo
  kits — **done in round 28** (ADR 0042's round-28 amendment): manifest format 3 gives a
  pack a *build* step, so the 13-microphone kit is mixed to stereo as it installs
  (*Mixing the microphones: n of m hits*), size and our SHA-256 pinned, the disk space it
  needs (about 7.6 GB while installing) stated on the pack's page and checked before any
  download, the credit in the pack's page and *About ▸ Credits* with DrumGizmo's own
  words, an Exemplar kit on the picker's *Drums* shelf. **Naked Drums is refused for now:**
  the CC BY 4.0 on its SFZ port was put there by the people who converted it; Wilkinson
  Audio, the maker, never stated a licence. *Idea (2026-10-15, sound's report):* if
  Wilkinson Audio confirms a CC BY or CC0 licence in writing, add Naked Drums through the
  same build step (asking is the owner's, `docs/beta-checklist.md`). Dustyroom's kit and
  VocalSet are still open.
- **Cantus's own packs** ✓ round 37 (ADR 0101 §7): *Cantus One-Shots* (182 files, a note of
  every library instrument preset by role) and *Cantus Loops* (70 instrument loops and the
  sixteen kits' grooves), rendered at the round's final sound, CC0, hosted on the
  `content-r37` release with sizes and SHA-256 pinned (manifest format 4). Vetted and not
  added yet: the rest of VSCO 2 CE, Kenney's *Sci-fi* and *Impact Sounds* (CC0).
- **Sound banks by group, made by a team of audio-engineer agents (the owner, 2026-11-19)**:
  "hacer un banco de sonido con diferentes grupos … agentes en modo ingeniero de audio para
  generarlos ya sea con las herramientas de Cantus y otras." The step after round 37's
  presets and its two CC0 packs: complete **banks**, each a group a producer reaches for —
  FL's expansions and FL Cloud's sounds, Bitwig's packs, Ableton's Packs — each with its
  presets, one-shots, loops, kits and a template project, in one key and tempo family.
  - **Groups.** By style: trap and hip-hop, reggaeton and Latin, house, techno, drum & bass,
    lo-fi, pop, rock and band, ambient and cinematic, orchestral, worship and church
    (praise band, choir pads, organ, piano — Cantus's own audience), chiptune. By type,
    across styles: drum one-shots and kits, drum loops, basses (808, sub, plucked, synth),
    keys, leads, pads, plucks and arps, textures, FX (risers, impacts, sweeps, transitions),
    world percussion. Each bank starts at a floor (e.g. 64 presets, 150 one-shots, 40 loops,
    4 kits, a template) and is judged as a set.
  - **The method is whatever gives the best result** (the owner: "es una idea … al final debe
    ser lo que dé el mejor resultado"). Below is the starting route, not a rule: a **pilot
    bank** (one style, at its floor) goes first, the owner hears it blind beside a
    first-rank free or commercial pack of the same style, and what it loses on decides what
    changes — the route, the tools, the instruments' engines, or bringing in a human sound
    designer for that style. Each bank after it is judged the same way.
  - **Starting route: made from Cantus's own code, not through the app** (the owner: "no con
    el MCP sino directamente del código"). Round 37's route (ADR 0101) is the base: presets are data
    (one TOML file per unit under `crates/cantus-ui/presets/`), `examples/preset_tool.rs fit`
    renders and fits their levels, `examples/render_packs.rs` renders the packs,
    `tests/preset_render.rs` measures every preset. An engineer agent writes a bank's
    presets as data on Unda, Calor, Modulus, Exemplar, Gravis, Lamina, Organum, Chorda,
    Pulsus and Tympanum (and the effects' chains on them), plus its phrases, kits and
    loops as data (notes, pattern, tempo, key), then grows the tools into one
    `examples/render_bank.rs <bank>`: the offline engine renders every file headless, the
    measurements run, and a report says what failed and why; the agent iterates on the data.
    No app, no MCP round trip: fast, deterministic (offline = real time, the same bytes on
    every system), runnable in CI. Each file keeps its **recipe** (the data, the seed,
    `DSP_VERSION`), so a bank is rebuilt by one command when the DSP changes and every file
    has its provenance. Where an instrument lacks a parameter a sound needs, the gap is
    built in its engine first, with its null test.
  - **Other tools, only with a clean licence.** Audio rendered from free synths whose
    output is the user's (e.g. Surge XT; their factory presets and wavetables checked one by
    one), CC0 sources (Freesound CC0, Kenney) processed through Cantus, and CC BY with
    credit (ADR 0042). **Never** resampled commercial libraries or plug-ins whose EULA forbids
    redistributing their sounds as samples; never a sound copied from a reference — a
    reference is described (pitch, envelope, spectrum, loudness), not sampled. Each tool's
    terms are recorded in the bank's notes before its first file.
  - **Agents cannot hear: the gate is measured, the verdict is the owner's.** Every file
    passes: its role's loudness window (round 37's ±2 LU), true peak ≤ −1 dBTP, no DC, no
    clicks at the start or end, tails that decay below −90 dBFS or loop at a zero crossing,
    tuned notes within ±3 cents and named by their root, loops an exact number of bars at
    their tempo, no near-duplicates in a bank (a distance on spectral descriptors or an
    audio embedding — CLAP-class models are a research item: licence, size, local only).
    A second agent reviews each bank against its brief and the gate. Then **the owner
    listens** to a chosen sample per bank (a page with the sounds by group, as the ABX
    pages) and approves or sends back; nothing is published without it.
  - **Delivered on demand** (ADR 0030): each bank a pack with sizes and SHA-256 pinned,
    tagged for the browser (style, role, key, tempo, character), heard on the website; the
    upload to the public content release with the owner's OK.
  - **How it runs.** One agent per bank (a brief: references, floor, character), a reviewer,
    the owner's listening; at most about three building at once (RAM), never during a
    performance measurement. Feeds BACKLOG §6l items 4 (the ROMpler), 17 (Loop Starter) and
    42 (content against FL Cloud and Bitwig's packs), and §5's demo songs and templates.

## 6. Product

- **Installer** (MSI/NSIS on Windows, DMG, AppImage/Flatpak), **code signing** (Windows
  SmartScreen and macOS notarisation), **auto-update** with release notes, file
  associations for `.cantus`, a portable mode.
- **The Windows downloads' size** (beta.17, 2026-11-23): the setup is 399 MB, the portable
  zip 1 GB and the plug-ins package another 1 GB, while the macOS disk image is 78 MB for the
  same program. Find what each Windows asset carries that the dmg does not (debug
  information, duplicated binaries, the plug-ins built twice, uncompressed content) and
  shrink them. *Done when* every Windows asset is within 1.5× the dmg, or the release notes
  say why not, and a release check fails when an asset grows over 10 % without a line in
  the notes.
- **Manual and tutorials**: a user manual (EN/ES), first-run onboarding, contextual help
  (the hint bar exists), video tutorials, keyboard-shortcut cheat sheet.
- **Licensing and legal**: the decisions in `research/content/README.md` and
  `research/ai/README.md`; the trademark search for "Cantus"; credits/attribution screen.
- An opt-in crash reporter; a website (§6a: cantusdaw.com); a community (forum/Discord).

## 6a. The website and its backend — cantusdaw.com, cantusdaw.studio (requested 2026-10-07)

*The owner bought **cantusdaw.com** and **cantusdaw.studio**: "a page to download — maybe a
backend too — with manuals, sound packs, a count of users, maybe serving the updates."*

- **The site** (cantusdaw.com; cantusdaw.studio redirects to it, or hosts the community):
  home with what Cantus is and its values, **download** (the setup and the portable zip,
  SHA-256 sums and the signature shown, the detected OS and CPU), release notes and
  changelog, the **manual** in EN/ES (`xtask manual` already renders it to HTML), the
  plug-in pages (`docs/plugins/`), tutorials and videos, the scorecard (§0.1) when it
  exists, privacy and licences, the source on GitHub, donations.
- **Sound packs**: host and mirror the packs of `crates/cantus-content/manifest/content.json`
  (today they download from their authors' own servers — a mirror with the same pinned
  SHA-256s keeps them available), then Cantus's own packs and community packs.
- **Updates**: serve the update manifest from our domain (GitHub Releases stays the
  binary store or a fallback); signed manifests, staged roll-outs, a beta channel. Changes
  `crates/cantus-update` and ADR 0032.
- **Counting users without telemetry** — `PRIVACY.md` promises no telemetry, so: download
  counts on the site; the daily anonymous update check counted as a number of requests per
  version (no identifier, no IP kept); an **opt-in** account or registration for those who
  want news, cloud presets or the forum. Any change is written in `PRIVACY.md` first.
- **Backend** (small, open source like the rest): the manifest and pack mirror behind a
  CDN, download and update counters, opt-in accounts later (preset/pack sharing, the
  community's uploads with moderation), an opt-in crash-report endpoint (§6), a status
  page. Hosting with a free tier first (static site + object storage + a small API).
- **Legal and security**: HTTPS everywhere, the trademark check for "Cantus" (BETA.md)
  before the site goes public, the RVR1960 attribution, GDPR/LFPDPPP-compliant if accounts
  exist.

- **Landing page, in detail (2026-10-09)** — see also `docs/monetize.md` §7. **cantusdaw.com**
  is the front door: what Cantus is, a demo video/real-project music, downloads + release
  notes + system requirements, the manuals, a bug-report link, FAQ, privacy, a donation page,
  and a plain "what is free and what is optional" policy. **cantusdaw.studio** is the
  ecosystem: the catalogue of Cantus's own instruments and effects (also as stand-alone
  plug-ins when they exist), **extra audio packs** (free first, paid ones later), presets,
  the API/MCP and developer docs, creators' collaborations, licences. Start static (a static
  site + object storage behind a CDN) and add subdomains (`downloads.`, `docs.`, `status.`,
  `api.`) only when needed. The page uses the new white-and-blue look and logo (§6d.4).

**Done when** a user on a clean PC goes from a search to cantusdaw.com to a running Cantus
in under two minutes, the packs and updates come from our domain with their hashes, and the
user count on the site matches the published method.

- **The effects running live in the browser** (the effects side round's brief, 2026-11-13; the
  site's *Try it* plays rendered takes today, `docs/round-fx/site.md`): the units' DSP compiled
  to WASM in an AudioWorklet, the kit editor by egui on a canvas or a lighter control, the
  visitor's own file or microphone. Measure first the module's size against the site's budget,
  CPU at 128-frame quanta, whether `SharedArrayBuffer` (COOP/COEP on Cloudflare) is needed, and
  the output equal to the native render to the bit.

- **Instruments and effects to download on their own (the owner, 2026-11-26).** Some people
  come only for our instruments or plug-ins, not the DAW. The site gets a section for them:
  - **A catalogue page per unit:** its picture, sound takes, presets, formats (CLAP, VST3; AU
    when macOS signing allows) and platforms. Each unit has its own download (installer or
    zip per OS) with SHA-256 sums, the licence (GPL-3.0-or-later, the trademark note) and a
    pointer to the full DAW.
  - **"All effects" and "all instruments" bundles,** plus single-unit downloads, built by the
    release workflow from `cantus-plugins` (one binary per unit, as the bundler already does
    for the effects) and published with each release.
  - **The instruments as plug-ins:** Chorda, Arcus, Tympanum, Fides and the synths built as
    CLAP/VST3 instruments (MIDI in, MPE where the unit has it, the same editor and presets),
    with their sound packs downloading on demand into a shared folder exactly as in the app
    (ADR 0030). Today `cantus-plugins` builds the effects only, so this part is new work:
    host-side note input, the content download from inside a plug-in, the state round-trip,
    and a null test that the plug-in renders the same bits as the instrument in Cantus.
  - **Tested in other hosts,** with real installs (REAPER, Bitwig, FL Studio, Ableton Live,
    Studio One, Logic for AU), in `docs/beta-checklist.md`.

  **Done when** a visitor who never installs Cantus downloads one effect or one instrument
  from its page and plays it in their own DAW in under two minutes, and the plug-in sounds
  bit-identical to the unit inside Cantus.

## 6b. Audio setup that is direct (requested 2026-10-05)

Today the audio device lives in Settings ▸ Audio (round 19 made it complete); the owner
wants configuring audio — interface, driver, inputs/outputs, rate, buffer — to be easier
and more direct.

- **An audio chip always visible** in the transport or status bar: the interface's name,
  driver, rate, buffer and round-trip latency (e.g. `UMC204HD · ASIO · 48 k · 128 · 6.1 ms`),
  a light that turns amber on dropouts and red when the device is lost. One click opens a
  compact popover to switch interface, driver, rate and buffer *in place*, with the
  latency shown for each buffer size before choosing.
- **First-run setup**: pick the interface from pictures/names of what is connected,
  play a test tone on the chosen outputs, show live input meters ("speak or play — the
  meter should move"), suggest the best driver (ASIO when the interface has one) and a
  buffer, and offer the loopback calibration.
- **Plug-and-play**: detect an interface being connected or removed and offer to switch
  (and back) without restarting; remember settings **per interface**; recover cleanly
  when a device disappears mid-session (keep editing, say so, reconnect when it returns).
- **Inputs and outputs named and routed simply**: name the device's channels ("Mic 1",
  "Guitar", "Monitors L/R"), a routing matrix page, output to a second pair for a
  headphone cue mix.
- **Problems explained in words with a fix**: "the input runs at 44.1 kHz and the output
  at 48 kHz — use one interface or set both to 48 kHz [Fix]", "another app holds the
  device exclusively", "the ASIO driver stopped responding — [Restart audio]".
- *Done when:* a musician who has never opened Cantus records a guitar through a new
  interface in under a minute without opening Settings.

## 6c. A verse at every start — Cantus's Christian values (requested 2026-10-05)

The owner: *"every time it starts, show a verse from the Reina-Valera in the configured
language — our DAW has Christian values."* (The project's motto is Colossians 3:23.)

- On the splash screen (round 18 made one) and in the welcome/start view, a verse with its
  reference, in the interface language, chosen at random (or one per day), from a curated
  list — verses of encouragement, work, creativity, praise and music (Psalms 33:3, 96:1,
  150; Colossians 3:23; Ephesians 5:19; Exodus 35:31–35; 1 Chronicles 15:16…).
- **Translations and licences (decide before shipping):** Spanish **Reina-Valera 1909 is
  public domain** and can be bundled; **RVR1960 and RVR1995 are under copyright
  (Sociedades Bíblicas Unidas / American Bible Society)** and need written permission or
  their licence terms (usually a limit on how many verses may be quoted without
  permission — a curated list of a few hundred verses may fall inside a quotation
  allowance; check). English: the **King James Version** is public domain outside the UK
  (Crown patent in the UK); the World English Bible (WEB) is public domain everywhere.
  Other languages: public-domain translations per locale (e.g. Almeida for Portuguese,
  Louis Segond 1910 for French, Luther 1912 for German).
- Bundled as a small text file per locale (`locales/verses/<lang>.txt`), the reference
  shown in that language's book names; the translation's name and licence credited in
  About.
- **The owner's choice of translation (2026-10-05): RVR1960 with a short list if its
  terms allow it; otherwise the public-domain RV1909.** What was found (search on
  2026-10-05, American Bible Society rights page,
  https://bibles.com/pages/american-bible-society-rights-and-permissions): the RVR1960 may
  be quoted, in any form including electronic, **up to 500 verses without written
  permission**, provided the verses are not 50 % of a book of the Bible, are under 25 %
  of the total text of the work, **the work is available for non-commercial use**, and it
  carries the acknowledgement *"Reina-Valera 1960 © Sociedades Bíblicas en América
  Latina, 1960. Renovado © Sociedades Bíblicas Unidas, 1988. Utilizado con permiso."*
  **To research before shipping:** (1) whether a free GPL app counts as non-commercial
  when the GPL lets others sell copies — ask SBU/ABS in writing, or keep the verse file as
  separately licensed data that downstream sellers must drop; (2) the same terms for the
  other locales' modern translations; (3) read the terms on the publisher's own page, not
  only a search excerpt. **Decision (owner, 2026-10-05, later the same day): ship the RVR1960** under its quotation allowance — under 500 verses (aim 200–300), the acknowledgement in About and *RVR1960* after each reference — with the public-domain RV1909 kept as a selectable fallback. A written confirmation from SBU/ABS about the non-commercial clause is still worth asking for.
- **On by default, with an On/Off switch** (decided by the owner, 2026-10-05: *"so someone
  who does not share our beliefs and is bothered by it can turn it off — but ON by
  default"*): Settings ▸ General ▸ *Show a verse at start*, plus a small *don't show* link
  on the verse itself; remembered per user. A setting to choose the translation where
  several are available.
- *Done when:* every start shows a verse in the current language (unless switched off),
  from a translation whose licence allows it, credited in About.

## 6d. Editing, mixer and look — the owner's requests (2026-10-07)

Found while trying the round-22 build. Each one gets an ADR before code; every mutation is a
`Command` with an inverse and an arm in the undo fuzz (ADR 0004).

1. **Copy and paste (Ctrl+C / Ctrl+X / Ctrl+V) in the piano roll and the arrangement** —
   notes, clips and time selections; paste at the playhead or the selected time/track, with
   the grid snap; across projects (a clipboard format that survives a restart); the same
   keys in the channel rack. Cut/copy/paste/duplicate appear in the menus with their keys.
2. **Linked clips (FL's pattern clips, Ableton's linked clips).** A copied instrument clip
   (piano-roll content) in the arrangement is **the same clip**: editing one changes every
   copy. A **"Make unique"** command (context menu, toolbar, a key) detaches one copy into
   its own clip; and the inverse ("Link to…") where it makes sense. **Audio clips too**: copies
   share their settings (gain, fades, pitch, stretch/warp, reverse, per-clip effects) until
   made unique, so changing a setting once changes every copy. Shared clips show it on
   screen (a link mark in the header; a "×N" count; the selection highlights the siblings).
   Model change → schema bump + migration + `fixtures/vN.cantus`; old projects keep loading
   (every existing clip stays unique). Paste's default (linked or unique) is a setting.
3. **A better mixer — cabling between channels, as in FL Studio.** Routing drawn as cables
   between strips (send/route lines, with their level), made by dragging from one strip to
   another; a routing view/matrix; sidechain sources shown in the same way; the
   "Nothing feeds this strip yet" hint (seen on the Reverb/Delay strips) turns into a
   direct "route here" action. **Remove the channel's effect slots from the *Extra large*
   view** (the inserts live in the Inspector; the strip shows level, pan, sends and routing).
   Take the best of FL Studio's mixer and of Ableton, Bitwig, Logic, Studio One and
   Reaper's routing; study them in `research/` before designing (feature by feature, as
   for the rest of the mixer).
4. **A new default theme: white with blue details, and a logo to match.** A light theme
   built on white surfaces with blue accents, from the owner's reference screenshot
   (2026-10-09: the arrangement + extra-large mixer + inspector on near-white surfaces, cool
   grey-blue panel headers, saturated blue for the active/selected state — the transport
   toggles, the selected strip and fader, the focus rings — soft pastel track colours,
   dark-slate meters; the **current light look is the base**, to be unified and sharpened,
   not replaced), a new **logo** (the app icon, the title bar
   mark, the installer, the splash) drawn to go with it, and it becomes the **default**.
   The dark theme is redone as a **dark theme with blue details** (same accent family), so
   the two are one design in two lights. Tokens only (the kit's colour roles, ADR 0024; no
   literal colours in views); the old themes stay selectable; `shoot` PNGs of every view in
   both themes are the check; the logo ships as a vector source plus the `.ico`/PNG sizes.
   *Round 25 (look, ADR 0046):* shipped as **Daylight** and **Blue Hour**, two of eight new
   themes — but **not the default**: on 2026-10-10 the owner asked for the default to go
   with the website, so it is **Cantus Night** (copper and amber on night) with **Cantus
   Paper** as its twin. The icon became the website's tile-less mark, its colour a setting.

## 6e. The top bar — a transport zone with more in it (requested 2026-10-09) — **done in round 28** (ADR 0052)

The owner's reference is FL Studio's top strip (two screenshots, FL 12 and the current one):
a dense, well-grouped toolbar. Ours (metronome, loop, record, BPM, position, undo/redo,
view toggles, master meter) is sparse and the pieces float apart.

- **Regroup and densify** the zone around the metronome: transport (play, stop, record,
  loop), tempo block (BPM, tap, time signature), metronome with its count-in/pre-roll
  and volume in the same group, the song/pattern mode switch, snap/grid, the position as bars
  and time, the CPU / RAM / voices / dropout readout (today in the status bar), the master
  meter with a peak/LUFS toggle, and the project name/title; one visual group per function,
  separated by the kit's dividers, nothing that collides at any width.
- **More functions in reach**: tap tempo, metronome options (sound, accent, count-in bars),
  a pattern/arrangement selector, a mini-oscilloscope or spectrum, MIDI-input and
  record-arm indicators, the audio-device chip (§6b), a quick-search/command box, the
  tool/skin/zoom shortcuts; the owner can **show/hide and reorder** groups.
- **Responsive**: groups collapse into a menu in order of importance when the window is
  narrow (never overlap or clip), and the bar reads well at every UI zoom.
- Look: first-rank, in the new white-and-blue theme and its dark twin (§6d.4); judged
  against FL's top strip with `shoot` PNGs at several widths. Touches `crates/cantus-ui`
  only (a new area locale file; strings in EN and ES).

**Round 28 (ADR 0052, schema 26, keymap 8; `docs/round28/topbar.md`):** ✓ every group of
the first bullet, in FL's two rows: transport with the record options; BPM, **TAP**
(Shift+T: the mean of the last taps, one undo step a run) and an editable time signature;
the metronome with count-in, level, **sound** (Classic / Woodblock / Beep) and **accent**;
**PAT / SONG** (L: pattern mode plays the clip open in the rack or piano roll alone, looped,
through its track's chain — recording in it is refused with a hint); the focused editor's
snap; bars.beats.ticks and time; CPU / **RAM** / voices / dropouts (moved from the status
bar); the master meter with **PEAK / LUFS** (momentary, short-term, integrated since Play,
true peak — 0.38 % of a core); the project name renamed in place, the window title
following it. ✓ From the second bullet: the MIDI-input lamp, armed tracks, the audio chip
(moved from the status bar), the tools group (picker, appearance, zoom). ✓ *Customise top bar…*
shows, hides and reorders groups; ✓ narrow windows fold whole groups into **⋯**, where each
still works — a property test sweeps 800–3 840 px × 7 zooms × group sets × EN/ES (no
overlap, no clipping), and at 1920 px every group is on the bar in both languages.
**Owner's:** the look against FL's strip on the shots. **Not built, still open:** the
**mini-oscilloscope or spectrum** in the bar (Speculum, ADR 0056, gives a full one docked
or floating) and the **quick-search/command box** (no command palette exists yet — §3
*Workflow*; a new group is a `Group` variant, ADR 0052).

## 6f. How Cantus earns money — the owner's plan (`docs/monetize.md`, 2026-10-09)

The plan is in `docs/monetize.md` (Spanish). Its rule: **monetise around the free product,
never by restricting it** — the DAW and its essential functions stay free, no mandatory
account, no telemetry, privacy by default. Streams, in the order the plan proposes:

1. **Voluntary donations** (recurring tiers $3/$5/$10/$25 and one-offs; they unlock no
   musical feature; public thanks if the donor allows; periodic reports of the use of funds).
2. **Optional paid sound packs** (a few high-quality packs first, free ones to attract users;
   each states its content, format, licence; ADR 0030: packs never in the repository).
3. **Free instruments and effects** as the funnel, also as standalone plug-ins (CLAP/VST3,
   only announced once implemented and tested) to reach people who keep their DAW.
4. **Corporate sponsorship** (interface/controller makers, schools), with no control over
   the roadmap or the users' data.
5. **Grants and funds** (open source, culture, accessibility, low-latency audio; check the
   legal entity each requires).
6. **Professional services** (integration, support contracts, training, funded features).
7. **Optional hosted AI** only later and only if sustainable; bring-your-own-key and local
   models first (`docs/BACKLOG-excellence.md` §7).

Targets and phases are in the document (a planning goal of about US$14–16k gross a month for
$10k net; phases: reliable beta → public launch → API/MCP → paid packs → institutional
funding → hosted services). **Work this backlog implies**: a donation page and a
transparent "what is free" policy on cantusdaw.com (§6a); a pack store only when a pack
exists (digital delivery, receipts, tax handling); the **licence decision** (the repo says
GPL-3.0-or-later; check dependencies, sample/preset/brand licences separately); the
trademark search; the legal entity and the payment provider (Open Collective / GitHub Sponsors /
Patreon / Stripe-Paddle — compare fees and countries); the metrics of §10 of the plan, taken
without telemetry (opt-in surveys, downloads, anonymous update checks — §6a).

## 6g. Double-click to open, click the name to rename — FL's quick gestures (requested 2026-10-14) — **done in round 27** (ADR 0051)

The owner, during round 26: the arrangement and the inspector should open things the way FL
Studio does, with no hunting through menus. Each gesture gets a test that drives it in the
whole window, and Esc never loses work. **The owner's clarification of 2026-10-14 replaced
item 2's first wording ("rename by typing"): a track is renamed only by clicking exactly on
its name's letters, never by typing with a track selected.** All four landed in round 27
(`r27/gestures`, `crates/cantus-ui/tests/quick_gestures.rs`):

1. ✓ **Double-click a track header in the arrangement → open its instrument** (a native
   instrument's editor, Pulsus's, or a CLAP/VST3 plug-in's own window — brought to the front
   when it is open already). Firmus (edited in the inspector) and an audio track (its
   instrument never plays) select the track and show the inspector.
2. ✓ **Rename by clicking on the name's letters** (only there): the click also selects the
   track; the kit field opens in place with the name selected; Enter commits as one undo
   step (`SetTrackName`), **Esc cancels and closes** leaving the old name, a click away
   commits; no shortcut or the typing piano reads the keys while it is open. The letters
   show an I-beam and the hint *Click: rename*. Typing never starts a rename. (The mixer's
   strips and the rack's pads keep their double-click rename — ADR 0051 §2 says why.)
3. ✓ **Every *Open editor* brings the window to the front** — restored if minimised (from
   the tray, or the taskbar for a plug-in's window, which stays maximised if it was), its
   tab in front, its window raised, focused — for native instruments, Pulsus, effects (the
   mixer menu, the inspector's inserts) and hosted plug-in instruments and effects. The
   inspector's hosted row and a hosted effect's card read *Show* while the window is open
   (they used to close it); a plug-in that floats a window of its own keeps *Close* (Cantus
   cannot bring it forward). F8 and the rack's channel button bring an editor that is not
   in front forward and close only the one in front.
4. ✓ **Double-click a clip in the arrangement → open its editor, on it**: the piano roll
   (fitted to the clip, focused), or the channel rack when the rack shows the clip **with
   nothing lost** — decided from the content, not a stored hint (no schema change): every
   note a hit on a step of the clip's own grid, one pitch per channel on a melodic
   instrument (a melody opens the piano roll, as in FL; a kit may use all its pads); the
   rack opens at that grid, scrolled to the clip's track. Automation clips keep their
   editor; an audio clip (no audio editor exists) shows in the inspector; an empty lane
   still makes a clip.

## 6h. A look of its own for each plug-in, and hosted plug-ins in their own editor or ours (requested 2026-10-26)

*The owner: "make each plug-in have a custom design with its own style, as FL's do, each
with its own style; and external plug-ins should open their native editor on load, but it
should be possible to switch to Cantus's view and save that as the default for each
plug-in."*

1. **Each of our units with a face of its own** (FL's Fruity Love Philter, Gross Beat,
   Vocodex, Harmor; FabFilter's family; Arturia's and u-he's instruments are the
   reference). Today every editor shares the kit's one look (ADR 0024): readable, but one
   effect looks like the next. Each unit (the effects of §3b and every instrument of §3e)
   gets its own identity — a colour and material, a characteristic display (Concentus's
   BBD lines, Spatium's room, Tonsor's transfer curve, Chorda's soundboard…), its own
   control shapes and typography accents — drawn with the kit's vector primitives (no
   bitmaps: crisp at any scale, both themes), still the family's rules: label/value units,
   nothing overlapping, resizable, keyboard and screen-reader access, the same parameter
   menu (*Modulate…*, MIDI learn, automation) on every control. A style sheet per unit
   (`kit::skin`), not one-off painting code, so a unit's look is data. The exported
   CLAP/VST3 builds carry the same face.
   **Done when** every unit has its own skin shot in both themes at 100 % and 200 %, the
   frame budget holds with three editors open, and a test fails for a unit left on the
   plain look.
2. **Hosted plug-ins: their native editor or Cantus's view, chosen per plug-in**
   (Bitwig's and Ableton's device view of a plug-in's parameters, REAPER's generic UI are
   the reference). A hosted CLAP/VST3 opens its own editor by default, as today; a switch
   in its window (and the inspector) changes to **Cantus's view of it**: its parameters
   drawn with the kit (grouped by the plug-in's modules/pages, searchable, with meters
   where the plug-in reports them), every control with the parameter menu — and *Use as
   default for this plug-in* remembers the choice by the plug-in's id (in the settings,
   never in the project), with the inverse to go back. Works in and out of process
   (ADR 0063), for plug-ins with no editor at all (Cantus's view is then the only one),
   and the choice survives a rescan and an update of the plug-in.
   **Done when** a hosted plug-in switches views without losing state or automation, the
   default per plug-in is kept across restarts, and the generic view of a 500-parameter
   plug-in scrolls within the frame budget.
   ✓ **Done (2026-10-27, ADR 0073, `docs/round31/hosted-view.md`)**: its own editor on insert
   and pick, *Plug-in window | Cantus view* in Cantus's frame, the inspector and every
   insert's menu, *Use as default for this plug-in* by its id in the settings; Cantus's view
   grouped, searchable, with meters for what the plug-in reports read-only, the parameter
   menu on every control, only the rows in view drawn (500 parameters: 48 cells a frame);
   instruments too, in and out of process.

3. **Round-51 faces: features beyond the face (proposed 2026-12-20)** — *approved
   2026-12-20 by the owner («Dale a todas de una. Vamos»), built in round 51 on
   `r51/faces` after the five faces; design first (`docs/round51/faces/features.jpg`).*
   - **Delta listening** on Tonsor and Impetus: a button that plays only what the unit
     takes off or adds (FabFilter's and StandardCLIP's), wet minus dry aligned with the
     unit's latency. An engine path: a parameter whose default touches no sample (null
     tested), automatable and undoable.
   - **Fluctus trigger modes**: tempo sync (today's, the default), retrigger on each MIDI
     note, and retrigger on audio transients from a side-chain (with a sensitivity). Draw
     tools: pencil, line and random (seeded, so undoable and deterministic).
   - **Vibrans and Tremor**: dotted and triplet values in Sync.

   ✓ **Done (2026-12-20, `r51/faces`)**: Δ on Tonsor and Impetus (ADR 0195, schema 108;
   107 on the branch), Fluctus's Sync / Notes / Audio with a sensitivity and its pencil, line and
   random (ADR 0196, schema 109; 108 on the branch: both renumbered at integration after the sax's 107). Dotted and
   triplet Sync were already there in both units (the seventeen note values of
   `modfx::DIV_NAMES`, 1/4. and 1/4T among them); the new faces show them
   (`docs/round51/faces/built/vibrans.jpg`, `tremor-note-values.png`).

## 6i. A character that dances on screen, driven by automation (requested 2026-10-29) — **done in round 35** (ADRs 0087–0091), except Rive and 3D (below)

*The owner: an animation laid over the interface, animated with automation clips,
customised with characters people import (find the format that fits) and with characters
already included to choose from, so people make clips and entertaining things — "as the
studio has a little monkey that dances, taking little steps" (FL Studio's Fruity Dance is
the reference for the idea; ours is our own, never its character or art).*

- **A unit of its own** (a visual "instrument" on the mixer or a track, like FL's): a
  character drawn over the workspace (a floating, resizable window or docked, always on top
  if asked, transparent background), in vectors through the kit, crisp at any scale, within
  the frame budget, off the audio thread (it reads the transport and the parameters; it
  never touches a sample — a null test).
- **Driven by automation**: its parameters are ordinary automation and modulation targets
  (ADR 0057) — move/step (left, right, in place), pose or dance (a list of moves), speed,
  jump, turn, size, position on screen, mood/expression, colour — so automation clips, the
  modulators, MIDI learn and notes (a note per move, like a drum map) animate it; by default
  it dances **to the beat** (steps on the beats, follows the tempo and the transport) and can
  react to a track's level.
- **Characters included**: a family of our own original characters (family-friendly, both
  themes), each with its set of moves, chosen from a picker with previews.
- **Characters imported** — the format to evaluate first, by licence and by what it can do:
  **Rive** (`.riv`: vector, bones, state machines with inputs that map onto our parameters;
  MIT runtimes), **Lottie** (JSON from After Effects/LottieFiles; MIT players; a Rust
  renderer such as `velato` on vello), **sprite sheets** (PNG + JSON from Aseprite or
  TexturePacker: the simplest for pixel art), **DragonBones** (MIT, skeletal 2D), and for 3D
  later **glTF 2.0 / VRM** (open; skinned characters with their own per-model licences).
  Spine and Live2D need paid/proprietary runtimes: out unless the licence allows a free
  GPL app. A character file is checked and sandboxed (no scripts run), its licence shown.
- **For making clips**: export the animation with the song's audio as a video (MP4/WebM,
  square and vertical for social media; with §0.2 *Video*), or as a transparent overlay
  for a video editor; a green-screen option.
- **A companion while working and on stream** (the owner, the same day: nice to watch
  something that goes with the music while working, and to accompany whoever records their
  screen — common for YouTubers and streamers): a small always-on-top window that keeps
  dancing to whatever plays (the transport, the master's level and beat) without any
  automation; a **streaming mode** that capture software takes cleanly — its own window
  title for OBS/Streamlabs window capture, a transparent or chroma-key background, a fixed
  size and position kept between sessions, nothing of the rest of the interface in it — and
  a **light visualiser** beside the character (the master's spectrum or level, the bar and
  beat, the song's name and tempo) in the same style; cheap enough to leave on all day (its
  CPU and GPU cost measured and shown; it pauses when hidden or minimised).
- **Done when** an included character dances to the beat with no automation, an automation
  clip changes its moves exactly on the bars it was drawn, an imported Rive or Lottie
  character (and a sprite sheet) plays with its moves mapped to our parameters, the frame
  budget holds with it on screen, and a 30-second clip exports as a video with the audio in
  sync, and OBS captures the streaming window with a transparent background while the
  character follows the music for an hour with its cost measured.
- **Imported characters after round 35** (ADR 0089 measured them; Lottie, Aseprite and
  TexturePacker sheets and DragonBones landed). **Rive** waits for a round that can carry a
  C++ runtime: `rive-runtime` (MIT) is 1 936 C++ files (12.7 MB), 364 object kinds and two
  script VMs (Luau, WAMR) to compile out; it builds with premake5 and clang-cl (not in this
  machine's Build Tools) and draws only on the GPU. It takes: the runtime built in CI on
  Windows, Linux and macOS behind an FFI crate (the only `unsafe`), a tiny-skia
  implementation of its `Renderer` (paths, gradients, clips, blend modes, image meshes on
  our rasteriser), its state machines' inputs bound to our numbers by name, a fuzz harness
  for a C++ parser, and keeping up with a runtime that changes weekly — about a round of
  its own. **glTF 2.0 / VRM** later, after a 3D renderer (skinning, morph targets, MToon;
  each model's licence from its VRM `meta`). **Spine and Live2D stay out** while their
  licences need a licence per user (Spine) or a publication agreement per release for an
  application that loads users' models (Live2D).
- **A cooler lead character — the owner, 2026-11-06:** *"hacer otro personaje más cool, algo
  de anime o algo así pero más cool, para cambiar el principal."* A new **original**
  character in an anime-inspired style (our own design, never a known series' character, look
  or name; family-friendly like the rest) that becomes the default, the current one staying in
  the family. The owner's first ideas, the same day: *"quizás un robot y un ninja o algo
  así"* — sketch both (a sleek anime-style robot, a ninja) and let the owner pick, or ship
  both. Same bar as round 35 (super professional and fun; GIF previews shown to the
  owner before done): a character sheet first (silhouette, palette, outfit, expressions,
  turnarounds) for the owner to choose from, then the rig with the full dance vocabulary,
  beat-synced, both themes, inside the stage budget. **✓ Round 37 (ADR 0105, schema 59):
  Fuga** the ninja (the new default) and **Volta** the mecha, chosen by the owner from three
  rounds of sheets; every move and mood, moves of their own; old songs keep the songbird.
  Open: watching them in the running app (the stage and the companion).

## 6j. Round 39: every point of UX and graphics — the whole window, not crops (requested 2026-11-08)

*The owner, after beta.12: "FL aún se ve a años luz de Cantus … hay botones que se ven super
feos en el nuestro; FL se ve tan limpio y bonito, está excelente, con una calidad estupenda."
And: "la siguiente ronda quiero que nos enfoquemos en todos los puntos de UX y gráficos."
Round 37's blind judges scored Cantus 20 and 22 of 26, but they judged **crops**, element by
element; the owner judges the **whole window**, and there it loses. Round 39 is that round:
no other feature work.*

**The diagnosis (whole windows side by side, `research/ui/fl-look-2026-11/` vs
`docs/round37/finish/real-night.png`):**

1. **Cantus shouts, FL rests.** Saturated slabs everywhere (track headers, mixer strips,
   clips); FL is a calm cool slate with the user's colours muted, spent as accents.
2. **The base colour.** Cantus Night's warm brown-black reads muddy; FL's cool grey-blue
   reads clean.
3. **Words and boxes.** The mixer's label column (NUMBER, NAME, LEVEL, MUTE·SOLO, PAN, VOLUME,
   FX CHAIN, FROM SELECTED, ROUTING) makes it a form; "Slot 3 … Slot 10"; nearly every item
   framed. FL draws where we write.
4. **Buttons** (the owner's words: "super feos"): the finish of every button, toggle and
   icon — FL's are clean, evenly weighted, one family, crisp at every scale.
5. **Idle looks dead.** "−∞" in every strip and the top bar, empty black meter slabs.
6. **Type.** One size and weight everywhere, a small heavy clock; FL has a condensed face
   with character, a large thin clock and a clear hierarchy.
7. **Clip content.** MIDI reads as barcode dashes; FL's notes and waveforms read from afar.
8. **No focal point.** Browser, arrangement, mixer and inserts all weigh the same.

**The button study (2026-11-08, the owner's five crops of our top bar, mixer strip and
inspector next to FL at 3×):** the defect is the method, not one icon. Every glyph is a list
of coordinates typed on a 12-unit grid under rules (one stroke 1.2 units, the glyph 0.72 of
its key) and checked by tests that measure extents — consistent, and consistently wrong:
1. **Proportion.** FL's glyph is about a third of its key (play ≈ 30 % of the height, stop
   ≈ 20 %); ours fills 65–75 %. The air around the glyph is what reads as "clean".
2. **The key is a dark well, not a raised plastic cap.** FL's keys are flat, a little darker
   than the bar, with a 1-px dark edge and almost no gradient; ours have a strong top-light
   gradient, a light rim and a drop shadow — a 2006 "glossy" chiclet.
3. **The glyph is light grey with detail, not white and solid.** FL's ink is ≈ #c8d0d6 with
   a second tone for edges and inner lines (the play's lit side, the file's fold); ours is a
   flat white block (play, stop, skip) or a thick white outline.
4. **Small sizes need their own drawing.** Our gear, eyedropper, Ø and link rings turn to
   mush at 16–20 px; FL's icons are drawn for the size they are shown at.
5. **Colour only for state.** Our loop and magnet are thick orange strokes in a tinted key at
   rest; FL lights a whole segment (SONG in lime) only when it is on.
**The new method:** every control designed first as an SVG sheet at 1:1 and 4× beside FL's,
drawn for each size it appears at (16/20/24 px and their 150 %), approved by the owner on
the zoomed sheet, then rendered by the kit — measured rules come *from* the approved sheet,
not before it. Consider a human icon designer for the family (the owner's call).
**The owner's crops** (`research/ui/owner-crops-2026-11-08/`, private like every image
under `research/`): the transport group, the eyedropper and gear, snap and undo/redo, the
strip's phase/swap/link, the inspector's bulb and dot, and the 3× sheet beside FL. The
owner added (2026-11-09, "esta parte también está horrenda") **the top bar's overflow
panel**, the one that opens with Metronome, Windows, CPU/RAM and "Customise top bar…". Its
defects, all to be designed again from a blank sheet:
- boxes inside boxes;
- heavy capital section bars;
- the metronome glyph alone in a raised cap;
- *Count-in* and *Level* drawn as form fields, with a lone dropdown key beside them;
- seven saturated orange window keys with crude glyphs, and their shortcuts
  ("Alt+F8 F5 F6 F7 F9") crammed in a line that does not align with the keys;
- the CPU/RAM/voices/drops cells cramped in a boxed table of capitals;
- a large plain grey "Customise top bar…" button.
The panel needs a real layout: a hierarchy, alignment, each shortcut under its own key, and
live meters drawn as small graphs with their numbers, as FL's bar does.
**The owner's direction for it (2026-11-08):** "En la próxima sesión pon un agente a diseñar
y hagamos los elementos a mano, no elementos reciclados o haciendo las cosas fáciles — vamos
por lo difícil, a mano, que nos dé los mejores resultados." So round 39 opens with **a design
agent of its own** whose only job is to design: every control, icon and surface drawn from a
blank sheet for its size and place — no reused glyph, no generic shape scaled up or down, no
shortcut because a rule or a test passes. A builder turns only approved sheets into kit code.

**How the round works (different from round 37's):**

- **Direction first, at the system level** — palette, type scale and face (an OFL condensed
  family), density, spacing, the button and icon family, idle states — as **two or three
  whole-window directions**, captured from the real app next to FL at the same scale. The
  owner picks one; only then is the kit changed, and every view follows from the kit.
- **The owner's eyes on whole windows are the acceptance test**, not crop judges. Agents may
  still find defects, but they do not decide.
- **Every view, both themes, 100 % and 150 %:** the main window, the mixer and its inspector,
  arrangement, piano roll, channel rack, browser, every instrument and effect editor, the
  dialogs, Settings, the first-run setup, the menus and context menus.
- **UX in the same pass:** every click path the owner uses daily timed and shortened;
  an automated control says so on the knob (a clip that overrides it — round 38 found knobs
  that "stuck" because of automation clips); hover hints never empty; nothing truncated;
  every panel resizable and movable; keyboard reach.
- The frame budget stays measured: the new look may not cost frames.
- **The dancer is off at start** from round 38 on (the owner, 2026-11-08: "cada vez me gusta
  menos, quítalo"); it stays one click away.
- **The owner's choice (2026-11-09):** direction A, **Slate**, is the default theme; B
  (Graphite and gold) and C (Studio ink) are optional themes, each in Night and Paper
  (`docs/round39/briefs-phase-b.md`).

**The ten earlier themes, back** <!-- r39:integration --> (the owner, 2026-11-09: "agrega al
backlog el mantenerlos … después los actualizamos"). **Done in round 39** (*themes*, the owner
2026-11-10: "Recover all of them, and add more if you want"): the ten are back, redrawn in
round 39's system under their old ids, with four new themes (Evergreen Night and Paper,
Bordeaux, Print); an old setting opens in the theme it names (ADR 0111 §2,
`docs/round39/themes.md`).

**The dancers, reviewed and started again** <!-- r39:integration --> (the owner,
2026-11-09: "tengo dudas sobre los dancers, creo que no me están convenciendo … creo que ya
no va ni con el estilo").
- Saltator, the cast (Fuga, Volta, the family), the stage, the companion window and the video
  export (ADRs 0087–0091, 0105) stay in the app, unchanged, off at start since round 38.
- They are **out of the website and the README** from round 39 on.
- To do: decide with the owner what a character in Cantus should be — or whether it should be
  at all — in the Slate look; then redesign or retire it. Until then, nothing new is built on it.

**An old-school theme** <!-- r39:integration --> (the owner, 2026-11-09: "agrega un modo con
un estilo old school"). The owner's references are in
`research/ui/old-school-2026-11-09/` (private):
- a black rack sampler/mixer with orange and white silkscreen;
- a portable mixer of brushed aluminium channel modules, with skirted black knobs, a needle VU
  and one red fader cap;
- a grey DJ mixer with wooden side cheeks, twin VU meters and printed fader scales;
- a cream broadcast console with bakelite knobs, rotary faders and a bridge of VU meters.

What the theme would need:
- **Surfaces:** materials — brushed metal, enamel, anodised black and wood cheeks — drawn by
  the kit, not photographed.
- **Labels:** silkscreened, with printed scales beside the faders.
- **Meters:** needle VU meters that move with ballistics, as an option beside the modern meters.
- **Controls:** skirted and chicken-head knobs, and fader caps in the colours of the era.
- **Lamps:** small incandescent lamps for state.

Rules:
- One of the themes, never the default.
- It obeys every rule of the kit: tokens only, the frame budget, contrast, both scales.
- A Night variant (the black panel) and a Paper variant (the cream console).
- Inspired by the era, never a copy of a maker's panel, name or logo.

To do after round 39's kit lands, as a short round of its own: a design agent first (the owner
approves the sheets), then one or two builders. It needs the kit to draw *materials* (brushed
metal, enamel, anodised black, wood), a needle VU meter with real ballistics, period knobs and
fader caps, silkscreen labels and printed scales, and small lamps. Each finish (black panel,
cream console, brushed silver, wood) is a palette the user picks, and the colours stay
adjustable with the recolour tool (the owner, 2026-11-09: "que también se puedan cambiar los
colores").

**Very vintage ideas to analyse and explore** (the owner, 2026-11-09: "también me gustaría luces
de bulbos y válvulas … ideas muy muy vintage … deja que se debe analizar y explorar"). These are
not decisions. The design agent explores them, prototypes the promising ones, measures their
cost, and the owner chooses.

*Bulbs and valves*
- **Vacuum tubes that glow:**
  - a row of valves behind a grille or a window in the master section, their filaments warming
    from dark to amber when Cantus starts or the audio device opens, a few seconds as a real
    amp's warm-up (skippable);
  - their glow follows the master's level, softly, like a tube under load;
  - a dim blue getter flash at the top of each glass.
- **Magic-eye tuning indicators** (the green fan of an EM84/6E5-style tube) as an alternative
  level or tuning meter: the green wedge closes as the signal rises.
- **Nixie-tube digits** for the transport clock, the tempo and the position: orange glowing
  numerals stacked in glass with the faint unlit digits behind; a flicker-free cathode change.
- **Pilot lamps:**
  - jewelled lens lamps (red, amber, green, blue) for record, solo, clip, power and armed;
  - they fade on and off with a filament's lag rather than switching instantly;
  - an incandescent "ON AIR" / "RECORDING" sign that lights in record.
- **Edge-lit meter faces:** the VU's paper face lit warm from behind, slightly brighter at the
  centre, the needle casting a soft shadow.

*Meters and dials*
- Needle VU meters with true VU ballistics (300 ms) and a PPM option; twin meters in a bridge
  over the master; the peak lamp beside each needle.
- Large rotary dials with engraved scales and a pointer, like a radio's tuning dial, for the
  tempo or the master volume; a station-dial strip that slides behind glass for the song
  position.
- Oscilloscope and spectrum on a round green phosphor CRT with a bezel and a graticule, with
  afterglow on the trace.
- **Audio drawn as an old oscilloscope in the vintage mode** (the owner, 2026-11-10, with two
  reference photos of a 1970s four-channel audio scope and a bench oscilloscope: "que los audios
  se vieran tipo osciloscopio viejo para ese modo"). Every place Cantus draws sound, not only a
  scope panel, takes the phosphor look in that theme:
  - clips' waveforms in the arrangement, the audio editor, the browser's preview well and
    Sectio's slices as a green (or amber) phosphor trace on a dark screen, with bloom and a
    soft afterglow, over a faint graticule;
  - the master's goniometer and correlation as an XY (Lissajous) display on a round CRT behind a
    chrome bezel, quadrants labelled L / R as the four-channel scopes did, a pilot lamp in the
    corner; a bench-scope view (time base, trigger) for a strip's signal;
  - the trace persists and fades only while sound moves; at rest it is a still picture
    (round 38's rule), and the glow is drawn once per changed frame, never at the screen's
    rate for nothing; a reduced-motion setting keeps the trace without afterglow.
  The reference photos are private research (research/, never committed as textures); the
  screens are drawn by Cantus.

*Materials and hardware*
- Brushed aluminium, crackle paint, bakelite, cream enamel, walnut and teak cheeks, chrome
  bezels, rack ears with screws, rubber feet, a slight bevel and screw heads that don't line
  up perfectly.
- **Knobs:** chicken-head, skirted with a numbered scale, fluted aluminium, and chunky
  bakelite with an inlaid white line.
- **Faders:** long-throw with T-caps and a printed dB scale.
- **Switches:** toggle switches and rocker switches for mute and solo; rotary selectors that
  click into detents for routing; push-buttons that latch with a little travel.
- **Labels:** Dymo-style embossed tape labels for track names (the user's text, punched in
  white on coloured tape); typed paper labels on masking tape on the strips; hand-lettered
  scribble strips.
- **The mixer's routing as real jack cables** (the owner, 2026-11-09: "mixer con cables jack
  reales … para el modo vintage"). In the vintage theme the cables are patch cords:
  - 1/4" plugs with a metal sleeve, tip and ring and a strain-relief boot, seated in round jacks
    on each strip; bantam jacks in a patch-bay row;
  - cloth-covered cords with thickness, a shadow on the desk and a natural sag;
  - a short settle wobble when dropped, then still;
  - a red boot on a refused loop.
  The "Jack" cable style itself is built in round 39 as a fourth selectable style in every theme
  (`docs/round39/design/des-mixer/options-cables-jack-*`); the vintage theme makes it its
  default and adds the cloth cords and the patch-bay row.

*Media and motion*
- Reel-to-reel tape: spinning reels in the transport while playing, slowing when stopped; the
  tape counter as mechanical digits that roll.
- A cassette or cartridge look for the recording mode; a turntable platter for the browser's
  preview.
- Paper and film touches: a score-paper texture under the piano roll, an index-card look for
  presets.

*Sound and feel (to weigh carefully)*
- Optional UI sounds: a relay click on arming, the clunk of a latching switch, a tape motor
  when playing. Off by default; never in the audio path.
- Optional "warm-up" and "power-down" animations.
- A faint scanline or grain over the CRT views only.

*To analyse before building*
- Which ideas help a user work (a meter that reads better, a clock you see from across the
  room) and which are only decoration.
- The frame budget of glows, filaments and spinning reels: they must rest when nothing
  happens, as everything does since round 38.
- Contrast and legibility (nixie and amber on dark, cream at night).
- Accessibility: every animation can be reduced.
- How each piece degrades at 100 % on a small screen.
- Licences: no photographed textures from others; everything drawn or generated by Cantus.
- What stays shared with the modern themes, so the vintage theme does not fork the views.

**The retired themes, later (owner, 2026-11-09).** Done in round 39 (*themes*): every one is
back, re-expressed on Slate's structure with recessed keys and a round-39 face (ADR 0111 §2).

**One browser for every kind (round 39, r39:lo-rest; the owner decides).** des-views' browser
has a kinds switch, *All · Sounds · Plug-ins · Presets*: plug-ins (Cantus units filled,
hosted ones outlined, the format in words, favourites starred) and presets listed in the same
panel as the sounds, one search across them, the results grouped *by kind* ("Sounds 24",
"Presets 6") with filter chips that depend on it — a pack, "under 1 s" (a length), "+ Filter"
(format, key, tempo, licence). Cantus today keeps them apart: the browser lists sounds (its
family tabs *All · Drums · Loops · Melodic · FX*), the picker the instruments and effects,
the preset browser the presets; round 39 grouped the browser's search by pack or folder with
a place chip and a family chip. Bringing the three into one panel changes where plug-ins and
presets are found and dragged from — a structural decision for an ADR: which panel owns the
drag onto a track, what the picker becomes, the search index over presets and plug-ins.

**A pad's own mixer track in the rack (round 39, r39:lo-rest; the owner decides).** des-views
draws a mixer-track well on each pad of a kit ("3" under the kit's "3"). A pad plays through
its kit's strip unless it has an output of its own (ADR 0100, pad outputs), which only the
inspector shows. A well a pad can route from — FL's per-channel track on each drum — is a
model change (a pad's route in `PulsusParams`, its command and undo arm, a schema bump with a
migration) and the engine's pad-output routing made per pad from the rack.

**Two engine features des-mixer's inspector sheet draws (round 39 close-out, `lo-mixer`).**
The inspector was built to `docs/round39/design/des-mixer/inspector-*` without these two, because
the engine has neither; each is a feature of its own, with its null tests first:
- **Sidechain — *Hear the key*.** A switch in the inspector's Sidechain section that sends a
  keyed insert's key signal (the source strip's, as its detector hears it, after the key's EQ)
  to the output in place of the strip, to tune the key by ear — FabFilter Pro-C's and Ableton's
  "listen to the sidechain". The engine needs a per-insert audition tap that replaces the
  strip's output while it is on (never in an export, never saved as on), its latency
  compensated; the desk's keyed insert shows it lit. Tests: off touches no sample, to the bit;
  on, the strip's output equals the key's detector input.
- **Recording — *Before FX · After FX*.** A segmented choice in the Recording section: record
  the track's input as it arrives (today's only way) or as heard through the strip's inserts
  (Logic's and Studio One's "record with effects"), a choice per track kept in the project
  (a schema bump). The engine needs a recording tap after the strip's insert chain for the
  track's input, its latency compensated so the take lands on the grid. Tests: *Before FX*
  equals today's take to the bit; *After FX* equals the input rendered through the chain.
- **The picker's pictures ready before the first look** (round 41, found making the launch
  video). Each real-look thumbnail is drawn from its device's own editor a few a frame, when its
  tile is first asked for, so on a fresh profile the tiles further down the list show their
  card for a moment as you scroll (FL shows every picture at once). Make them during idle after
  start-up, a few a frame at background priority, from the disk cache first; the atlas keeps one
  page (r41/thumb-store), so warm the most-used first. Test: after the idle warm-up, opening
  either picker and scrolling to its end shows no card; the frame budget at rest is unchanged.

## 6k. Automation with Python, and hands in front of the camera (requested 2026-11-17)

The owner saw, on social media, music played and shaped with the hands in front of a camera
and found it fun. Two requests:

1. **Automate Cantus with Python** (and similar languages): scripts that run actions,
   build or edit a project, batch-process files, react to the transport, or act as a
   controller. Research and decide:
   - an embedded interpreter (CPython via PyO3, its size and licence, sandboxing, how
     scripts are installed and trusted) against an outside one;
   - an outside client library (`pip install cantus`) speaking to the running app over the
     MCP server that already exists (round 34, 63 tools) or a local socket/OSC API, so
     any language works;
   - how it meets §0.2's sandboxed scripting API (Lua/WASM), so there is one model of
     scripting, not two.

   Whatever runs, every change a script makes is a `Command` with undo, never on the
   audio thread, and never silent.
2. **Hands and fingers as a controller, with computer vision, in the box.** A webcam's
   hand tracking (evaluate MediaPipe Hands, Apache-2.0, and other on-device models: their
   licences, size, CPU/GPU cost, latency, Windows/Linux/macOS) turned into control
   signals Cantus already understands. A hand on the camera could drive **Tactus**, the
   X-Y pad (round fx); a pinch could be MIDI learn's source; a gesture could start
   recording.

   It ships with ready-made fun presets, for example:
   - a theremin (one hand's height the pitch, the other's the volume);
   - a filter sweep by raising the hand;
   - air drums (a strike gesture plays a pad);
   - a conductor's beat setting the tempo;
   - a fist to mute, an open hand to release.

   Measure the latency from hand to sound and state it. Rules:
   - processing on the device only;
   - the camera off by default;
   - a visible indicator whenever it is on;
   - nothing recorded or stored unless asked.

   Show the camera picture with the tracked hand in a small window, so it works for
   streamers and videos too (as the dancer's window does, §6i).

   **Native, in Rust (the owner, 2026-11-17):** everything that ships in the box is Cantus's
   own Rust, never a Python script:
   - the camera capture;
   - the hand tracking, run through `cantus-ml`'s ONNX Runtime (`ort`, already there for
     stems and audio-to-MIDI, DirectML/CoreML with a CPU fallback);
   - the gesture recognition;
   - the mapping to Tactus and to MIDI learn;
   - every preset (the theremin and the rest).

   Python is for what users write, not for what we ship.

   **How the presets would work (sketch, 2026-11-17).** One pipeline:
   - the camera at 60 fps where it can (30 at least);
   - 21 landmarks a hand;
   - smoothing by a One Euro filter, with a few ms of prediction;
   - features: height, side, pinch, openness, speed, pose;
   - a mapping onto what exists — Tactus's X/Y, modulators, notes, the transport.

   Each preset is a mapping, plus the instrument or effect it sets up, saved like any preset
   and recordable (Tactus's two lanes, notes as MIDI).
   - **Theremin:** the right hand's distance or side is the pitch (continuous, glided;
     optional snap to a scale, its strength a knob); the left hand's height is the volume
     (low = silent); the hand's own tremor is the vibrato. The voice is a Theremin preset
     of a Cantus synth (sine plus a little formant), or a small voice of its own.
   - **Filter sweep:** the hand's height drives the cutoff and its side the resonance
     (through Tactus); a pinch is a clutch that holds the value while the hand moves away.
   - **Air drums:** pads are zones of the picture; a strike is the fingertip's downward
     speed turning back (caught at the deceleration, before the bottom, to win back a
     frame); speed gives the velocity; it plays the kit's pads.
   - **Conductor:** the beat's lowest point (the ictus) taps the tempo, smoothed and within
     limits; the gesture's size is the dynamics.
   - **Fist / open hand:** poses from the fingers' bend (rules on the landmarks, no extra
     model), with hysteresis and a hold time, so a passing shape triggers nothing.

   Calibration: "show your hands" and a reach high and low, kept per user. The camera
   window draws the hand's skeleton and the zones.

   Latency is the honest limit: a 30 fps camera adds up to 33 ms plus about 5–10 ms of
   inference. That is fine for continuous control (theremin, sweeps) and harder for drums,
   which want 60–120 fps cameras, the early-strike catch, and an option to snap recorded
   hits to the grid. Measured and shown in the window.

**The scripting decision (recommended, 2026-11-17; the owner to confirm):** both, each for
what it is best at, and no embedded CPython.

- **A bridge for the user's own Python** (and any language):
  - what it is: a `cantus` package on PyPI talking to the running app over a local API, the
    MCP server's tools plus transport events, parameter streams and project edits;
  - why: users keep their own environment (numpy, OpenCV, PyTorch, Jupyter), any language
    can do the same, and there is no interpreter or its packages to ship;
  - safety: local only, a token the user grants, every change an undoable `Command`, a
    visible "script connected" mark.
- **Our own embedded, sandboxed language** for scripts that live in Cantus — the actions,
  tools, controller scripts and community packages of §0.2:
  - candidates: WASM (`wasmtime`, any source language) or Lua (`mlua`) — decide after a
    spike;
  - what it gives: deterministic, safe to share, no file or network access unless granted,
    cheap to start, the same on every platform;
  - where it never runs: the audio thread.
- **Embedded CPython: no.** It ships tens of MB, has version conflicts with the user's
  Python, its packages cannot be bundled sanely, and it cannot be sandboxed. The bridge gives
  users their real Python instead.

## 6l. Winning every point against FL Studio 2026 and Bitwig Studio 6.1 (requested 2026-11-19)

The owner asked how many plug-ins and instruments FL Studio ships against Cantus, whether
Cantus comes close to Bitwig's much-praised ease of use, and then: *add to the backlog
everything we would lack to win on every point.* The research is in
`research/catalogue/fl-studio-2026-plugins.md` (Image-Line's Compare Editions table and
manual, FL Studio 2026, build 26.1.7.5) and `research/ui/bitwig-usability-2026-11.md`
(Bitwig's 5.3 user guide, the 6.0 and 6.1 release notes, reviews). Cantus's side was read
from the code on 2026-11-19 (master 8adaf6b7), not tried by hand; an item marked
*(check first)* may already exist in part.

**Where it stands.** FL's All Plugins Edition counts 119 (39 instruments, 71 effects, 3
editors, 6 visual); about 45–48 of the effects process audio, the rest are controllers,
notebooks and modules. Cantus has 12 instruments (with the dancer) and about 48 effects:
level with FL on effects, behind on instruments, where FL repeats families (six
subtractive synths, four FM, five additive). Cantus already leads on a modelled piano,
multi-mic acoustic drums, a modelled organ and electric piano, a de-esser, a resonance
suppressor, audio repair, a reference comparator and a three-model bus compressor, none of
which FL ships. Against Bitwig, Cantus has most of the *power* (modulators on any parameter,
clip aliases as linked clips, comping, out-of-process plug-ins, MPE, warp, a session view)
and lacks much of the *interaction layer* that makes Bitwig easy. Winning means each row
below done, measured where it can be, and the scorecard (`docs/scorecard/`) re-run.

### A. Instruments: one first-rank instrument for every family FL covers

Not 39 clones: every category FL covers gets at least one Cantus instrument that a blind
comparison prefers (BACKLOG §0.1), then the counts follow from presets and modes.

1. **Additive resynthesis, Harmor class** — already §3e item 8 (Unda's *Partes* grown).
   *Done when* Harmor's signature moves exist: resynthesis of a dropped sample, image
   resynthesis, the blur/prism/harmonic-protection controls, under §3e's bounds.
2. **Modelled strings, Sakura and Plucked! class** — §3e items 6 and 7 (resonators,
   guitar). *Done when* a bowed and a plucked string play from one model with FL's
   macro-level simplicity (a few knobs, good presets).
3. **A 303-style bass with its own step sequencer** (FL's Transistor Bass): §3e says Gravis
   and Calor cover the sound; what is missing is the **built-in 16-step pattern with
   slide, accent and octave**, editable on the instrument's face, exportable to the piano
   roll. *Done when* an acid line is programmed without the piano roll.
4. **A ROMpler with a large preset library** (FL's FLEX, rebuilt in 2026): one instrument
   that browses hundreds of ready sounds across families (keys, pads, leads, basses,
   orchestral, world), each a preset of an existing engine or an on-demand CC0/CC BY pack
   (ADR 0030, ADR 0042). *Done when* a new user finds a usable sound of any family in
   under ten seconds, by type and by tag.
5. **A dedicated granular instrument** (Fruity Granulizer, Wave Traveller's scratch play):
   §3e item 5 (Exemplar's *Grains*) plus a **scratch/turntable mode** (play position by
   the mouse or an automation lane, Wave Traveller's role).
6. **Speech and image synthesis** (FL's Speech Synthesizer, BeepMap): text to speech with
   an open voice (licence checked) as a sound source, and an image drawn or dropped as a
   spectrogram (falls out of item 1). Low priority; listed so the catalogue has no hole.
7. **Every FL instrument family checked off in one table** in `docs/scorecard/` — FL's 39
   mapped to the Cantus instrument or mode that answers each, with the blind-test result
   where one exists. *Done when* no row says "none".

### B. Effects: close FL's last gaps

8. **Multiband delay** (FL's Multiband Delay): a delay per band (up to 16) with its own
   time, feedback and pan. Could be a mode of the Delay unit.
9. **A one-knob enhancer** (FL's Soundgoodizer, the Maximus-based "make it sound better"):
   a few curated multiband characters, one amount knob. Default off, null when at zero.
10. **A low-end enhancer** (FL's Low Lifter, Signature edition): sub-harmonic generation
    and low-end tightening, tuned to the song's key where one is set.
11. **A morphing graphic EQ** (FL's EQUO): bands drawn, several curves stored and morphed by
    one control or automation. Possibly a mode of Aequalis.
12. **An exciter/harmonic enhancer** by band (FL's Maximus/Emphasis family covers part;
    no Cantus unit names it).
13. **A scratcher** (Fruity Scratcher): turntable scratching of the insert's audio by a
    drawn or automated platter position.
14. **A visualizer** (ZGameEditor Visualizer) — the dancer (§6i) covers the fun part; a
    music video exporter with spectrum, waveform and image layers would complete it, and
    meets §0.2's video row.

### C. Notes and composition: FL's piano-roll tools and beyond

15. **Note Repeat** (FL 2024): hold a key or pad and it repeats at a chosen rate, with
    velocity and swing — live and while recording.
16. **Chord progression generator and Chord Stamp** (FL 2024, 2026): progressions by key
    and mood into the piano roll; a stamp that places a chord of the chosen type with
    voice leading. Cantus's harmony module (`cantus-core/src/harmony*.rs`) and the Chord
    note effect are the base *(check first)* what already reaches the piano roll.
17. **Loop Starter** (FL 2025): a few genre loops generated from on-demand packs into a new
    project, in its key and tempo, as starting material.
18. **Per-note operators** (Bitwig's Operators, which FL does not have): **chance** (with a
    seed), **repeats** (count or rate, with a velocity curve), **occurrence** (first / not
    first, fill on/off tied to a global *Fill* button) and **recurrence** (on these passes
    of a loop). Today `Note` has no such fields: a schema bump, edited in the inspector for
    a selection, deterministic by seed (offline = real time, to the bit).
19. **An expression overlay on the piano roll and on audio clips** (Bitwig 6.0, key X):
    pitch, gain, timbre and pressure curves drawn over the notes or waveform *(check
    first)* how much of `note_expr` is drawable today.
20. **Ghost notes** (FL, Bitwig, REAPER): the scorecard row M1 says partial; finish it.

### D. Bitwig's interaction layer: what makes it easy

21. **A footer that teaches**: for whatever is under the mouse, its full name, its value
    *and* its value after modulation, then every gesture available (`DRAG Adjust ·
    CTRL+CLICK Type value · DOUBLE-CLICK Default · ALT+DRAG Modulation depth`), updated
    live during a drag. Cantus has a status line and hover hints; they name things but do
    not teach gestures. *Done when* every kit control reports its gestures (a test walks
    the kit and fails on one that does not).
22. **One grammar for every control**, audited: double-click resets, Ctrl+click types a
    value, Shift+drag is fine, right-click offers the same menu (modulate, automate, MIDI
    learn, reset). A test drives each native editor's controls through all four.
23. **A "+" at every point of a chain** (before the first device and after each one, in the
    mixer, the inspector and the modulator slots) that opens a **pop-up browser** with the
    focus in its search field: type, arrow through results with **live preview**, Enter
    inserts there. Filters by key (category, vendor, favourites), presets of a device with
    → and back with ←.
24. **Containers**: effect **layers** (parallel chains, each with its own level, pan, mute)
    and an **effect selector** (one chain at a time, switchable and automatable), a
    **mid/side** and a **multiband** splitter as containers, and **chains inside devices**
    (an effect inside a delay's feedback loop, pre/post/wet chains). Shift-drag one device
    onto another to make a layer of both. Tabula's pedalboard is a start for effects.
25. **Instrument layers and an instrument selector** (FL's Layer, Bitwig's Instrument
    Layer/Selector): several instruments on one track from one note stream, with key and
    velocity splits and round robin.
26. **Per-voice (polyphonic) modulation**: a modulator runs one instance per note (an
    envelope or LFO per voice), shown in its own colour, for native instruments and for
    CLAP plug-ins that accept polyphonic modulation. Plus **voice stacking** (up to 16
    voices per note, with spread).
27. **Remote-control pages for every device**: pages of eight knobs per device and per
    track (as Tabula's macros, everywhere), assignable by click, followed by controllers
    on the selected device, and themselves modulation sources.
28. **Temporary tool switching**: hold a tool's key to use it, release to come back; tool
    keys 1–8 as Bitwig's (pointer, time selection, pencil, spray, knife, eraser, audition,
    step input); a smart pointer whose cursor says what a drag will do.
29. **Keyboard navigation by points of interest**: ←/→ jump to the next note edge, onset,
    fade or loop edge; Shift extends the selection; Alt moves by the grid.
30. **Deactivate a track or a device**: no CPU, no latency, content kept ("as good as
    deleted, nothing lost"); different from freeze. Alt+A.
31. **Several projects open in tabs**, with clips, devices and tracks dragged between them;
    one sounds at a time.
32. **Launcher and arranger in one view** (Bitwig's model, an option beside the session
    view of round 33): the clip slots beside the timeline on the same tracks, a per-track
    *back to arrangement* button, and a progress ring per playing clip.
33. **Drop gestures that build instruments**: one sample → Exemplar; with Alt → its
    spectral mode; with Ctrl → sliced (Sectio); several samples → round robin, with Alt →
    a Pulsus kit, with Ctrl → a tuned multisample (Bitwig 6.1).
34. **Display profiles**: named window layouts for one, two or three screens and for a
    tablet, chosen from the window header (Cantus has multi-monitor windows since the
    effects side round; the profiles are missing).
35. **Touch and pen mode** — already §0.2 *Touch and other form factors*; Bitwig's bar:
    a play view with a multitouch keyboard (sideways = micro-pitch, vertical = timbre,
    force = pressure), a radial gesture menu, one-touch buttons.
36. **A modular environment, The Grid's class** — already §0.2; its approachability is the
    bar: modules that auto-connect when dropped on a cable, cables that heal when a module
    is deleted, hidden default connections so a blank patch already plays, help on F1.
37. **Plug-in hosting modes**: today an option per plug-in (ADR 0063); add Bitwig's grouping
    (all together, by vendor, by plug-in, each instance) and a *Reload plug-in* button on
    a crashed device while playback goes on *(check first)* what the crash view offers.

### E. Keep the lead where Bitwig's users complain

Bitwig's reviews name what it lacks: pitch correction, ARA, video, MIDI comping,
retrospective capture, project versions, stem separation, a richer piano roll and more
stock content. Cantus has pitch correction (Tonus, the pitch editor), stems and FL's piano
roll as its reference; it should not lose those, and should close the rest:

38. **MIDI comping** (takes of note recordings, swiped like audio) — a Bitwig gap its
    reviews name in 2026; Logic has it.
39. **Retrospective capture** of MIDI and audio (FL 2026's Audio Logger, Ableton's
    Capture): what was played while stopped or not armed, kept and recoverable.
40. **ARA 2 finished** (scorecard P8) and **video** (W9) — already in the scorecard's open
    rows.
41. **Project versions and snapshots** (W8) — already §0.2 *Collaboration and safety of
    work*.
42. **Stock content to rival FL Cloud and Bitwig's packs** — §5; an on-demand library large
    enough that item 4's ROMpler and item 17's Loop Starter have material.

### F. Inputs into the mixer, without a key (the owner, 2026-11-20)

43. **A microphone or several inputs onto mixer strips, by mouse, at a glance.** The owner:
    "agregar un micro a una cinta de la mixer o varios inputs a diferentes cintas debería
    poderse sin shortcut … ¿se podría hacer más intuitivo?" What exists today:
    - an input on an audio track: its header's chip, which shows only when the row is
      tall enough; the inspector's *Recording* section; the track's menu;
    - on a strip: right-click ▸ *Recording* ▸ *Input ▸* and *Arm*, and only for a strip
      that already has a track on it. An empty strip offers no input, and no strip shows
      its input.

    FL's mixer has the input picker at the top of each insert's panel; Cubase, Studio One
    and REAPER create one track per chosen input in one dialog. To do:
    - **an input well on every strip** (the hand-drawn kit, its label and value, under the
      name): it shows *In 1*, *In 1-2* or *—*, opens the device's inputs by their names
      (*Channels & routing…*), and lights with the input's level while armed;
    - **on a strip with no track**, the same well makes, in one undo step, an audio track
      routed to that strip with that input, armed and monitoring on *Auto*, named after the
      input;
    - ***Add inputs…*** in the mixer's **+** menu and in the add-track menu: tick several
      inputs (mono or as pairs), get a strip and an audio track for each, named, armed and
      ready. This is the band and choir case from §5's worship group;
    - the arm dot and the input meter on the strip itself, as FL shows them;
    - the first-start *Record on…* and the manual's §4 pointing to these;
    - an end-to-end test through `CantusApp::assemble` with a fake device of 8 inputs: four
      chosen, four strips that record their own input, to the sample; and the picture
      checked with `shoot`.

    **The owner asked again on 2026-12-04**, with FL's insert panel as the picture
    (`C:\Users\luis1\Downloads\fl_fotos\mixer_externalaudio.png`). He asked whether choosing
    a strip's interface input is as easy in Cantus. It is not yet: it takes three clicks in
    the strip's menu, against one always-visible menu in FL. FL's panel also has three
    things the list above does not name:
    - **the input menu grouped by device and by width:** a band "*<driver> - stereo*" over
      the pairs, a band "*<driver> - mono*" over each channel, and *(none)* at the foot;
    - **the recording pickup selector** beside it: whether the strip records its input
      before or after its effects. Cantus has no such choice today; design it with ADR 0025
      in mind;
    - **delay compensation** beside the input, and the **output menu** at the panel's foot,
      on the same row, so the strip's in and out read as one unit.

### G. FL's look and units, from the owner's screenshots (2026-12-04)

44. **Study the owner's FL screenshots in another session.** The pictures are in
    `C:\Users\luis1\Downloads\fl_fotos\` (outside the repository; never commit them,
    `docs/BETA.md`). They cover:
    - the mixer: the intro, routing and its menu, the routing icons, sidechain, external
      audio;
    - effects: the plug-in bank, Fruity Limiter, Maximus;
    - automation: linking MIDI, the Peak Controller;
    - six general views of FL Studio, and two other screenshots.

    For each picture, set down what FL does better than Cantus today in look, in workflow
    and in what a unit shows, as measured items with the file's name. Each item goes to the
    section it belongs to (§6j look, §6l, §6h unit skins), with a Python mock-up for the
    owner before any visual change (CLAUDE.md; memory `feedback-desk-restraint`). Each unit
    keeps its own skin (`feedback-plugin-personality`).

    **Studied in round 45** (`docs/round45/fl-study.md`; crops, scripts and the eight mock-ups
    in `F:\projects\cantus-work\fl-research\r45\`, each waiting for the owner's word). 16
    distinct pictures (two are duplicates; `diagram.svg` is a carol's guitar tab, not FL).
    Measured against the 125 % renders of 2026-12-03:
    - **FL-1/2/3, the input on the strip** (§6l.F item 43, P1, mock m1): FL picks an input in
      2 clicks on any insert; Cantus needs 4 actions and a track. An arm dot on every strip
      (FL 1 click; Cantus 3 in a menu). FL's pickup (pre/post effects) and delay compensation
      sit beside the input; Cantus has neither there.
    - **FL-4, dry/wet on every insert row** (§6l, P2, m2): FL 1 drag; Cantus 2 clicks and a
      drag (behind ▸). A 20-px knob, its arc only away from 100 %.
    - **FL-5, strip headers of equal weight** (§6j, P2, m3): FL's bands share S 0.33–0.35 and
      V 0.69–0.77; Cantus's headers range OKLCH C 0.035–0.088 (×2.5). A: one lightness and
      chroma per hue; B: colour only on a 20-px number band.
    - **FL-6, routing read along one row** (§6l, P3): FL's ▲ / ring / dark knob / ▼ per strip,
      1 click to route; Cantus 2 clicks or a drag. Idea: draw FL's states in click-to-route.
    - **FL-7, sidechain the selection** (§6l, P2): FL keys n selected strips into one in
      3 clicks; Cantus needs n Alt-drags. Add the row, and *this strip to the selected*.
    - **FL-8, no words on a trace** (§6h, P1, m5; round 44's item 1): FL's limiters 0;
      Terminus's History 15. A lane for the per-bar figures, the scale in a margin.
    - **FL-9, knobs that fill their column** (§6h, P2, m4): Fruity Limiter 78 % of the column,
      a colour per section; Culmen 42 % (28 px in 66), one colour. 40 px and section colours.
    - **FL-10, the one knob as hero** (§6h, P2, m7): Soundgoodizer 72 % of its face; Nitor's
      *Amount* 6 %. 170 px with a 32-segment ring.
    - **FL-11, the unit's face in the picker** (§6h/§6j, P2, m8): one glyph per category today
      (six Dynamics cards share one); FL shows each plug-in's face. Sibilus is painted in EQ's
      colour under Dynamics.
    - **FL-12/13, section labels in a corner tab, controls in cells** (§6h, P3): for the units
      with empty bands.
    - **FL-14, a calmer title bar** (§6j, P3, m6): FL 4 targets, Cantus 18; a *Calm* setting
      keeps 10.
    - **FL-15/16, automation** (§6l): FL shows a mapping's curve and smoothing where the link
      is made, and Peak Controller's scope of input, output and LFO; Cantus's Controllers
      pane and Modulators section were not shot — to judge next.
    - **Cantus is ahead** on values with units on every knob, routing that explains itself,
      inserts named on the strips, the loudness panels, and MIDI learn (one click fewer).
    - **The owner's questions** (one line each, in Spanish, for his answer):
      - ¿Pozo de entrada en cada tira como en m1 (punto de grabación a la izquierda, «—» en
        tiras de instrumento, «+ In» en tiras vacías)?
      - ¿Perilla de mezcla en cada inserción (m2), con arco solo si no está al 100 %?
      - Cabeceras de tira: ¿A (mismo peso), B (solo la banda del número, como FL) u hoy? ¿Como
        ajuste, con su elección por defecto?
      - ¿Palabras fuera de la traza en todas las gráficas (m5), como regla de ADR 0175?
      - Culmen: ¿perillas de 40 px y un color por sección (m4)? ¿También Comprimo y Multiplex?
      - Nitor: ¿perilla de 170 px con anillo de segmentos (m7)?
      - Selector de efectos: ¿la cara real de cada unidad en su tarjeta (m8)?
      - Barra de título: ¿opción «Calma» (m6)? ¿Cuál por defecto?
      - ¿Añadimos al menú de la tira «Sidechain de las seleccionadas a esta tira» y «Esta tira
        a las seleccionadas», como FL?
      - ¿Elegir si una pista graba antes o después de sus efectos (como FL), o basta la
        grabadora en su ranura (§6m item 48)?

45. **The mixer knob's ring of light looks blurred in the light themes** (the owner,
    2026-12-05, with a screenshot of a lavender light theme's strips; fix it in passing in
    the next session).
    - **What he sees:** the accent arc around each pan and stereo knob reads as a smudge
      in the light themes only. The dark themes are fine.
    - **The likely cause:** the "soft glow" is two wide translucent strokes of the accent,
      ×3.2 and ×2.0 the line's width at alpha 0.10 and 0.20. It is in `kit/knob_slate.rs`,
      in the sphere's ring of light (`if sphere && steps.is_none() …`), and so is
      Graphite's groove glow just above it. On a dark strip that reads as light; on a pale
      one it reads as a blurred edge.
    - **A likely cure:**
      - in light themes, drop the glow layers, or keep one tight one;
      - give the arc a crisp edge;
      - keep the arc's contrast at 3:1 or more against the strip in every light theme.
    - **Then:** a Python mock-up of the two looks on the light themes for the owner's OK, and
      the kit's knob goldens changed on purpose.
    - **Round 45 (`polish`, ADR 0175 §4):** a setting, by the owner's rule that a new look is a
      setting with the original kept — Settings ▸ Appearance ▸ *Ring of light on light themes*:
      *Glow* (as it was, the default) or *Crisp*, drawn on his words of 2026-12-05 («hazlo más
      nítido; pon una línea donde iría el color de marca, rodeada con una línea»): an outlined
      body, one tight shadow, the pointer at 4.5:1. A wide channel round it was rejected
      («no tan marcado y no tan anchote»); the third take keeps the light's track where
      today's arc runs, the light solid in it, and only a **hairline** on its outer edge, in a
      quiet ink under 3:1 by design (ADR 0175 §4's exception). Two strengths kept after
      judging three at real size and drawn at 375 % (2.2:1 read as marked):
      `docs/round45/polish/perillas-linea-fina.png`. **Done (the owner, 2026-12-05: «Modo
      nítido y líneas a escoger, customizable»; «Nítido default en modo oscuro y muy suave
      como default en modo light»):** two settings, *Knob style* (Crisp / Glow) and *Line
      round the light* (none / Fine 1 / Fine 2), each kept apart for light and dark themes;
      Crisp + Fine 1 on light themes, Crisp alone on dark ones; every dark theme checked:
      `docs/round45/polish/perillas-oscuras.png`; previews in Appearance are `looks`'.

46. **Tabula: taking a pedal off, at a glance; Fragor on the guitar shelf** (the owner,
    2026-12-05, trying beta.20).
    - **Taking a pedal off** works today in two ways:
      - choose the pedal and press Delete;
      - the «Quitar» key at the foot of the *Su lugar en la pedalera* card.

      The owner did not find either. Add the gestures FL and every pedalboard plug-in
      have:
      - a right-click menu on a pedal: remove, duplicate, bypass, move to a lane;
      - dragging a pedal off the board removes it;
      - a small ✕ on the pedal while the mouse is over it.

      Each gesture is one `RemovePedal` command, so undo brings the pedal back.

      While there: `tabula.pedal.none` says «Elija…», the *usted* form. Use the voice the
      rest of the Spanish uses.
    - **Fragor's five circuits** (`fragor_od`, `_op`, `_si`, `_ge`, `_mf` in
      `picker_catalog.rs`) are filed under `C::Distortion` only. Tabula's shelf files each
      unit under its first category, so they are missing from *Guitarra y amplificador*.
      Give them `vec![C::Guitar, C::Distortion]`, as Arca (the amp) has. Also test that
      `tabula::shelves()` puts them under Guitar.
    - **Done in round 45 (`polish`):** the menu (*Bypass*, *Duplicate*, the lane, *Remove*),
      a drop off the board, the ✕ under the pointer — each one command and one undo;
      «Elige…»; Fragor's circuits on the guitar shelf; `tests/tabula_gestures_e2e.rs` through
      `CantusApp::assemble`.
56. **As many inserts as a strip needs, and an input row with room** (the owner, 2026-12-07,
    answering I0 of round 46's page: *"cuantas inserciones se pueden poner en un canal? fl
    studio 26 admite ilimitados, despues de un punto agregas slots nuevos uno por uno"*, and
    *"crees que esto busca la excelencia?"*).
    - **Today:** ten slots, fixed (`cantus_core::MAX_INSERTS`). The panel and the inspector
      show all ten, eight of them empty on a typical vocal strip.
    - **To build:** the used slots plus one empty slot that grows as the last one fills; no
      fixed limit in the model, the engine's chain built off the audio thread as now.
      DAWproject, CLAP/VST3 export, the MCP tools and the undo fuzz go past ten.
    - **The input row with the room this frees:** the interface's own channel name beside
      «Ent 1», a word on the pickup (before or after the effects), a label on the clock.
    - **Tests:** a strip with 32 inserts renders as serial = parallel, offline = real time;
      an old project with ten still loads; the e2e through `CantusApp::assemble`.
    - **A strip's output to the interface's outputs** (the owner, 2026-12-08, *"¿Tenemos el out
      channel de la interfaz en la mixer?"* … *"Añádelo"*): today a strip goes only to the
      master or another strip, and only the master picks a hardware pair (*Channels &
      routing…*). FL's insert panel offers the interface's outputs. To build in round 47
      (`inserts`): pairs and mono outputs in the strip's output menu, grouped as the input menu,
      with their names; summed when shared; planned by delay compensation; a fallback to the
      master when the device lacks them; what a mixdown does with them (ADR 0181); MCP; the e2e
      with a fake 8-output device; the owner's real interface on the checklist.
    - **Done in round 47 (`inserts`, ADR 0181, schema 101):** no fixed chain length
      (`MAX_INSERTS` a 256 sanity bound; the engine's room sized off the audio thread; 32
      inserts serial = parallel and offline = real time; every door past ten, DAWproject and
      MCP included); the slots grow as they fill by default, *Ten slots* and *Inspector only*
      as settings; the input row in two lines by default (the interface channel's own name
      from ASIO, «Pre FX / Post FX», «Latencia» / «Desfase»), *Labelled* and *One line* as
      settings; a strip's input and offset through MCP (`set_track`, `set_strip_input`); a
      strip straight to the interface's outputs (`device_out`, `set_strip_output`), e2e on a
      fake eight-output device. Open for the owner: his interface's names and outputs
      (`docs/beta-checklist.md`, *Ronda 47*). The looks are provisional for §6o item 59.

## 6m. A clip from a selection, and a recorder on the strip (the owner, 2026-12-05)

The owner, after asking about vocal risers: *"seleccionar un fragmento de audio o notas si es
un instrumento y generar un clip del fragmento"* and *"un plugin en un canal que pueda grabar
una entrada, escucharla después y exportarla al arrangement"*. He asked for a recommendation;
this is it.

47. **A clip from a selection, then what to make of it.**
    - **The base: *Clip from selection*.** A time range of an audio clip, or the selected
      notes of an instrument's clip, becomes a new audio clip, placed on the arrangement
      beside the source (or on a new track) in one undo step. Notes are rendered through
      their instrument and its strip's effects (the freeze path, ADR 0025's offline render),
      so what you hear is what you get. It is also how a sample is cut out to reuse.
    - **On top of it, *Make…*:** generators that keep their source and their settings, so the
      clip stays editable (re-render on a change, the way §4c.2's rendered tracks do):
      - **Riser:** the pitch rises over its length (semitones, a curve, formants kept or
        not), a filter opens, reverb and delay grow, the stereo widens, a hard cut at the
        end with an optional beat of silence; length in bars, aimed to end on the next
        section marker or the playhead.
      - **Reverse reverb swell** (the tail before the note), **downlifter** (the riser's
        mirror), **stutter/gate build**, **reverse**, **tape stop**.
      - Presets per kind; the owner's ear decides the defaults.
    - Reachable from the clip's menu, the piano roll's selection menu and a key; one
      e2e test per generator through `CantusApp::assemble` that renders the source, makes the
      clip and measures it (the riser's pitch at its end within a cent of its setting).
    - **Round 46 (`clip-make`, ADR 0180) built** *Clip from selection* (audio ranges and
      selected notes, nulling against bounce to the bit), the made clip (schema 100, its render
      service and disk cache), *Make… riser* and its mirror the **downlifter**, the panel, and
      the listening page; then, the same round, the **reverse swell**, the **reverse**, the
      **tape stop** and the **stutter/gate build** on the same render path, each with its
      presets, its tab and its own measured e2e — item 47's whole set.
      Open for the owner: ADR 0180's nine questions (provisional answers in code, one constant
      or preset row each) and the riser's defaults by ear.

48. **A recorder on the strip — FL's Edison, and better.**
    - **An effect that records what reaches its slot**: place it first for the dry input,
      last for the strip's wet sound, like any insert (the slot is the pre/post choice, named
      on its face: *"graba: entrada + 2 efectos"*). It passes the sound through untouched (a
      null test to the bit).
    - **Always listening (retroactive):** it keeps the last minutes (default 5, a memory cap
      shown), so a take played without pressing record is still there — Ableton's *Capture
      MIDI*, for audio.
    - **In its face:** the waveform, play, loop a selection, trim, normalise, and a *Make…*
      from item 47 (a riser from the take).
    - **To the arrangement:** drag the take or a selection onto a track, or *Send to the
      arrangement* (at the time it was played, on a new audio track routed back to this
      strip's input or as a plain clip — a choice); takes saved inside the project.
    - Real time: the buffer is allocated before the audio thread runs and written lock-free
      (`rt_memory.rs`); writing the file happens off the audio thread.
    - Done when an e2e test records a strip's input through `CantusApp::assemble`, sends it to
      the arrangement, and the clip plays back to the sample against the input.
    - **Done in round 47 (`recorder`, ADR 0182, schema 102): Memoria**, the owner's name. The
      unit passes the sound to the bit at every block size, keeps the last 5 minutes (1–30;
      every recorder's memory capped, 2 GiB by default, in Settings ▸ Cache), *Record*, *Arm*
      by level and *Stop*; takes in the project's pool with keep, trim, normalise and delete in
      one undo step each, and the crash journal; *Play* and *Loop*; *To arrangement* where it
      was played (through the strip or as a plain clip) and the drag from a take's tab;
      *Create…* a made clip (item 47); MCP `list_strip_recorders` and
      `send_take_to_arrangement`. `strip_rec_e2e` records through `CantusApp::assemble` and
      plays the take back equal to the bit to what was heard live. It is not exported as a
      plug-in (ADR 0182 §5). Open for the owner: a real interface and a real crash
      (`docs/beta-checklist.md`, *Ronda 47*).

## 6n. Drum programming to beat Superior Drummer (the owner, 2026-12-06)

The owner asked whether the drum grid adapted for Tympanum matches the best on the market. **Honest answer:** not yet.
- **Ahead:** one roll for every instrument, with techniques, tab, score and MusicXML. Tympanum is physical. Rows name piece and stroke, and the standard pieces are always shown.
- **Behind** (from memory, to verify): Superior Drummer 3 and EZdrummer 3 have:
  - grooves (libraries of thousands, browsed by style, tempo and feel, previewed through the kit at the song's tempo, dragged in);
  - a song track of sections;
  - Tap2Find;
  - articulations grouped under their piece;
  - drummer tools.

He asked about pasting preset rhythms and saving rhythms to repeat blocks. In order:

49. **A groove library of our own**, free forever like every Cantus pack (`decision-packs-always-free`): styles, fills and variations, previewed through the kit at the song's tempo, dragged and dropped. It is made by us (CC0), never copied from a commercial library.
50. **Saved grooves:** *Save as groove* on a selection, with a name and tags, into the user's library across projects. Patterns and linked clips (ADR 0037) already repeat a block that edits in one place; what is new is the library and carrying grooves between projects.
    - *Round 46 (`grooves`, ADR 0178): items 49 and 50 built — 448 grooves in 25 styles (CC0, a four-limb validator), the Grooves panel (filters, preview through the drum track's kit at the song's tempo, drag to the arrangement and the piano roll), Save as groove, `.mid` in and out, MCP `find_grooves` / `place_groove`. Open: the owner's ear on the library, and the word for it (ADR 0178 §1).* <!-- r46:grooves -->
51. **Song blocks for drums:** intro, verse, chorus and fill, each a linked groove, with *Vary* (simpler or busier) and *Fill every 4/8 bars*.
    - *Round 46 (`drum-song`, ADR 0179):* built — blocks over the sections as linked clips, *Vary* −3 … +3, fills every 4/8 bars with a crash after, clips edited by hand kept; the lane under the drum track. Open: a block's groove from the user's saved grooves (the library's builtin only today), a block for a section the user picks by hand.
52. **Drummer tools:**
    - flam, drag, roll and ruff as techniques of the drum profile;
    - note repeat;
    - humanise and swing per row;
    - a hi-hat openness lane (continuous; meets Tympanum's struck hi-hat when the cymbal plan delivers).
    - *Round 47 (`drummer`, ADR 0183, schema 103):* built — flam, drag, ruff and roll as techniques (Tympanum's own figures, a hosted kit's map, else grace notes and roll strokes; MusicXML out and back), drawn where they sound by default or as the score's sign (a setting); each row's swing and humanise (`SetDrumFeel`), shown as numbers beside the grid; note repeat writing real notes; the hi-hat openness lane (CC 4), live = recorded; MCP `set_drum_feel`, `repeat_notes`. The owner approved the swing, the humanise and the rudiments by ear (2026-12-08); his two notes on the hats and the snare are Tympanum's (§8). Open for the owner: his e-kit and his plug-in kits (`docs/beta-checklist.md`, *Ronda 47*). The grid's looks are provisional for §6o item 58. <!-- r47:drummer -->
53. **Find by tapping (Tap2Find), and a groove from audio:** audio to MIDI (round 34) turns a recording into a groove, or finds the nearest in the library.
54. **A following drummer** (as Logic's Drummer): a complexity/loudness pad, following the bass track's rhythm.
55. **Articulations grouped under their piece:** a parent row that folds, as Superior Drummer does. The owner may want a mock-up first.
    - *Round 46 (`drum-song`, ADR 0179):* built — a row per piece that folds, option A's marks, the stroke brush, a setting; the owner's answers to the mock-up pending (`docs/round46/drum-song/`).

## 6o. Design first, then code (the owner, 2026-12-08)

The owner, looking at round 47's mock-ups of the drum grid's *Repeat notes* card and the
insert panel: *"hacer esta pantalla (notas de la batería y plugins) mejor, rediseñarla bien…
quisiera que diseñemos con alguna herramienta y luego ese diseño copiarlo al código y no
directamente en código, así se sesgará menos y quedará más profesional, cómo se diseña en
equipos profesionales"*; the same for the transport's buttons and the arrangement's; a better
mixer proposed; *"no importa si es mucho trabajo, podemos hacer elementos a mano (como hace FL
Studio), pero el chiste es que se vea excelente, con una calidad inigualable en el mercado"*.

**Why:** every screen so far was designed *in code* (the kit's painters, `shoot` renders). What
is easy to draw with the painters biases the design. Professional teams design first in a
visual tool, review and iterate there, then build to the approved design and check the build
against it.

57. **The process** (how professional product teams work), set up before the screens below:
    - **A design tool** where screens are drawn freely at their real size, not in code: Figma
      (the industry standard; Dev Mode gives exact measures and exports) or Penpot (open
      source, SVG-native, self-hostable). Files and exports stay out of git until the
      repository's public rules are checked (`docs/BETA.md`); the approved PNG/SVG of each
      screen is kept with the round's docs.
    - **A design system first:** tokens (every theme's colours, type sizes, spacing, radii,
      strokes, shadows) taken from `kit/` and the themes, and the components drawn once with
      their variants and states (rest, hover, pressed, on, disabled, focused): buttons, toggles,
      segmented choices, knobs, faders, fields, menus, cards, tabs, slots.
    - **Screens from those components**, several directions side by side, compared with FL
      Studio, Ableton, Bitwig, Logic and Studio One at the same scale; the owner chooses.
    - **Hand-off:** each approved screen with its measures, states and assets (icons as SVG,
      hand-drawn elements as vector paths); then built in the kit to that spec.
    - **Visual QA:** a tool renders the built screen (`shoot`) at the design's size and overlays
      or diffs it against the approved design; a screen is done when they match (to a stated
      tolerance) and the owner accepts it.
58. **The drum grid and its cards** (round 47's *Repeat notes*, row feel and technique menus;
    the grid, its rows and lanes): redesigned in the tool, then built.
    - *Round 48 (`drum`, ADR 0185):* the grid built as the approved board «A final» — the calm rows by default, round 47's a choice; four note colourings derived from every theme, Jewel the default; the chosen row and its lanes; M and S a row; Settings' rows of tiles on a narrow page. The cards (*Repeat*, a row's feel) keep round 47's drawing.
59. **The insert panel and the strip's input row** (round 47's panel, ADR 0181 §6): redesigned
    in the tool, then built.
60. **The transport's buttons** — play, stop, record, loop and every control in that section
    (metronome, count-in, tempo, the clock, the modes) — designed as one family, each in all its
    states, then built.
61. **The arrangement's buttons** (its toolbar, tools, snap, zoom and lane controls), the same
    way.
62. **The mixer, redesigned:** a proposal in the tool — the strip, its meters and fader, the
    insert and send areas, the master — measured against FL's mixer (the owner's reference,
    feature by feature) and the best of the others; elements drawn by hand where that gives the
    quality (as FL does).
    - *Round 48 (`desk`, ADR 0184):* the mixer built as the approved boards — the calm knob, the bright heads, the tinted bodies, the quiet keys and caps, the master in gold — every look before it a choice. The insert panel (59) keeps round 47's drawing.
63. **Every instrument's and plug-in's face, with a personality of its own** (the owner,
    2026-12-08: *"checar los diseños de todo y hacer que todo luzca mejor, en especial
    instrumentos y plugins con más personalidad propia como FL Studio tiene los suyos"*): each
    unit redesigned through the same process — its own art direction, colours and hand-drawn
    elements (memory `feedback-plugin-personality`), judged beside FL's own plug-ins (Sytrus,
    Harmor, Flex, Fruity Limiter, Gross Beat…) at the same scale.
    - *Asked for again, 2026-12-11:* *"que cada instrumento y plugin se ven super originales y
      únicos con un diseño distinto"*, with FL's units and FabFilter's as the reference. §6h.1
      (ADR 0074) gave each unit a skin: its colours, material and display. What is asked for
      here goes further: each unit its own layout and controls too, so that no two share a
      silhouette.
    - *Round 49 (ADR 0190):* the three pilots built as the owner chose them — Concentus *La
      rueda*, Fragor *Cabezal*, Tympanum *Proscenio* —, each face before it a choice. The rest
      of the units go in groups of three or four, each with its boards and questions first.
64. **The tools** (the owner's choice, 2026-12-08): Penpot installed locally (Docker in WSL,
    its official MCP server) as the vector design tool; ChatGPT/Codex and Google's Antigravity
    installed for the owner to sign in — other models to widen the exploration (their image
    models make concept art Claude cannot) and to judge blind, so no one model grades its own
    taste. The research behind the process: `research/design-process/` (from
    `cantus-work/r47/design-research.md`).
    - *Round 47:* Penpot is installed locally and its MCP server is connected; a
      design-system pass in Penpot is under way.

## 6p. From the first users, and a night with a real interface (2026-12-14)

1. **A conductor's score** (public issue #4, an orchestral and lo-fi composer who pairs
   MuseScore with Cantus and BBC Symphony Orchestra / Kontakt 8). Today the Score pane (ADR
   0075) shows one track's staff. Wanted:
   - several selected tracks, or a folder's, stacked as one score in the Score pane, like
     Studio One's, Cubase's or Logic's score editors;
   - more than one voice on a staff (a piano's two hands, divisi strings), slurs, and
     articulation marks kept in step with the piano roll's Techniques lane;
   - selecting and nudging notes across the stacked staves together, heard as they move.
2. **MIDI from one track to another** — **done in round 50** (ADR 0191) (a user on GitHub, kurotansan, could not find it).
   Today a track's notes reach only effects that take notes (`EffectSlot::midi_from`, ADR
   0022): a gate's trigger, the ducker, the vocoder. Missing: a track whose notes also play
   another track's instrument (layering, one keyboard driving several instruments, a
   plug-in's MIDI out feeding another track), chosen where FL and Bitwig put it (the
   track's input), with its undo, freeze and loop checks.
3. **An interface that stops** — **done in round 50** (ADR 0192; the driver families in
   `docs/beta-checklist.md`, the release rule is RELEASING L13) (the owner's Behringer UMC404HD, Thesycon driver 5.57 from
   Windows Update, Windows 11 26H2, build 26300). The device stopped streaming for every
   program (winmm too), unplugging it cured it, and *Restart audio* could not. **It fails
   on the USB side, the cause still open** (2026-12-15): while it failed Windows reported
   *Device Descriptor Request Failed* on its port, below every program. Seated firmly and
   switched off and on it worked for 49 minutes, dropped and came back at 01:30Z, and hung
   for good at 02:25:37Z, when Cantus's log had been silent for 53 minutes (an open Cantus
   would have written the stall). Suspects: the cable or connector, the port's power, the
   interface, its driver; `device_watch.ps1` itself opened it every 15 s, so one run without
   it is owed. Cantus said the wrong thing either way. Wanted:
   - a ladder when no callback comes: another way to open the same device (polling, another
     buffer, exclusive), the one that works remembered per device; and when none does, a
     message that says so and offers checking the USB cable and connection, switching the
     interface off and on, ASIO, or another driver — not *Restart audio* again;
   - the check against Windows' own API inside Cantus, so the log says whether the device
     or Cantus stopped; a *Copy device report* button;
   - a hardware list by driver family (Thesycon, Focusrite's, Microsoft's class driver,
     XMOS, Realtek, Bluetooth) in `docs/beta-checklist.md`, and a release rule that audio
     device code passes at least two families.
4. **Monitor where it is looked for** — **done in round 50.** The owner looked for a track's Monitor (Off / Auto /
   On) on the mixer strip and could not find it: it lives in the inspector's *Recording*
   and under the pointer on an arrangement header. Put it on the strip beside M and S, as FL
   does; check why it did not show on the hovered voice header in `shoot_arrange48`'s
   `hover-voice`.
5. **The community in the app** — **done in round 50** (the owner, 2026-12-14). *Help ▸ About* gets a *Thanks to
   the community* band with `COMMUNITY.md`'s *Shipped* handles (read at build time, both
   locales). The release notes and `COMMUNITY.md` already credit them (round 49).

## 7. AI (research done in round 20: `research/ai/`)

Phase A tools foundation → B an MCP server → C the assistant panel → D local audio
intelligence (stems, audio-to-MIDI, mastering assistant) → E generative audio.

- **Phase B — done in round 34** (ADRs 0081–0083): the MCP server written by hand
  (`crates/cantus-mcp`, both protocol generations, the HTTP door on `127.0.0.1` off by
  default, the `cantus-mcp` bridge, permissions decided in Cantus, the card, the chip, the AI
  activity, Settings ▸ AI); about 60 tools, each call one undo step; everything the list
  below asked — `audition`, per-track analysis and the masking matrix, `lint_music`, the
  unit catalogue, `write_part`, `voice_chords`, `pedal_from_chart`, `automate`,
  `set_mix_targets`, presets, modulators, comping — and what Cantus needed inside: range
  renders from checkpoints, analysis taps, live = offline checked (`docs/round34/`).
- **Phase D — done in round 34** (ADRs 0084–0086): the mastering assistant on the master
  (nine platforms, genre curves or a reference, a chain of our own effects, A/B at matched
  loudness, one undo step; 21 demo cases within 0.07 LU); stems by HT-Demucs in the
  `cantus-ml` helper on ONNX Runtime (SDR 8.80 dB on MUSDB18-HQ, the paper's; schema 48,
  provenance and the "AI" badge); audio to MIDI — Basic Pitch note for note with Spotify's,
  our pitch tracker for a melody, our drum detector and Magenta's drum model.
- **Phase C (the assistant panel inside Cantus, bring-your-own-key and local models) and
  phase E (generative audio) stay open.**

**What an AI needs to make great music in Cantus — learned by doing (2026-10-15)** — every
item below **done in round 34** (phase B above). Round
28's demo builder composed and mixed *With All Your Heart* in code, which is what an AI
would do through MCP (`docs/round28/demo.md`). Its findings refine `research/ai/
mcp-server.md` §3 (the owner asked for them; to build with phase B):

- **Listen and get numbers back, in one call**: `audition(range, solo/mute set, master
  on/off)` → loudness per section (I, short-term, LRA), true peak, octave spectrum against a
  reference curve (a genre curve or the user's WAV), stereo correlation, clicks at section
  boundaries, and a link to the WAV. The demo's mix took four full 3-minute renders.
- **Per-track analysis in the mix** and a **masking matrix** (who fights in which band),
  not soloed guesses.
- **A music linter** (`lint_music`): notes ringing across a chord change, clashes with the
  sounding chord, doubled notes, out-of-scale notes — the demo's Fm7-under-E♭/G clash was
  found only by a reviewer.
- **A machine-readable catalogue** of every instrument and effect: keys, ranges, units,
  tapers, presets and what they set, latency, typical uses — generated from the parameter
  tables (the builder read Rust source to learn that `b1.shape = 0` is a bell). **Model
  limits up front** (±12 dB trims, strip counts).
- **Chunky musical tools, each one undo step**: `write_part(track, chart, pattern, feel)`,
  `voice_chords(chart, voices, range)`, `pedal_from_chart`, `automate(target, points in
  parameter units, shapes)`, `set_mix_targets(per-track LUFS)` solving the trims,
  `apply_preset`/`list_presets`, `add_modulator`/`route`, comping tools. Analysis tools take
  solo/mute sets. Drop `analyse_key_tempo` for generated projects (the AI knows them).
- **What Cantus needs inside for those tools**: a range render that starts from a cached
  state at section starts (render section 5 without 1–4); per-strip analysis taps during an
  offline render (Speculum's analysis headless on every strip); a cheap static harmony
  linter in core; a server-side "live = offline" check (the builder's own harness first
  diverged from the app by sending automation differently).

## 7a. A singing voice that plays like an instrument — MIDI and lyrics to a sung voice (requested 2026-10-27)

*The owner: "I want a voice generator that works like an instrument." Their research is in
`research/ai/singing-voice.md` (Spanish, kept as delivered): requirements, the workflow
(notes → voice profile → lyrics and phonemes → alignment → synthesis → validation → WAV),
the hard problems (pitch, timing, pronunciation, naturalness, several languages), the
technologies to evaluate (ACE Studio as the commercial reference, OpenUtau, DiffSinger, a
model of our own later), a data shape, a four-phase experiment, licences, the selection
criteria and the order. **To evaluate further, then build — after the current work.***

It extends §3e item 10 (the vowel choir now, lyric singing later) and its gate: every
voice, model weight, vocoder and dataset with a licence that allows redistribution in a
free DAW and the singers' consent, each with its provenance card (ADR 0030, ADR 0042).

What Cantus adds to the research's plan:

1. **An instrument track, not a separate program** — a *Vox* instrument on a track whose
   clips are ordinary note clips; the lyric is a property of each note (a syllable, and
   phonemes when edited), typed in the piano roll (Tab to the next note, a syllable
   spreading over several notes, *fit lyrics to notes* by syllabification per language),
   with a phoneme lane under the notes beside automation's lanes (§3 *Automation*, ADR
   0068) and the voice's expression (breath, tension, vibrato depth, gender/formant) as
   ordinary automatable parameters.
2. **Offline first, as the research says, but invisible**: the engine renders phrases in
   the background into a cache keyed by everything that changes the sound (as freeze and
   the pitch editor's renders do, ADR 0054/0064) and plays the cached audio, so offline
   equals real time to the bit and the audio thread never runs a model; an edited note
   re-renders only its phrase; a *rendering…* hatch on stale phrases.
3. **The engine behind an adapter in its own process** (as hosted plug-ins are, ADR 0063):
   a crash or a GPU failure never takes Cantus down; CPU always works, GPU when present
   (§4d); the model and voices download on demand (ADR 0030), never in the installer.
4. **Order:** (a) the research's phases 1–3 measured on the owner's machine (OpenUtau +
   a DiffSinger-family model with verified licences, compared with ACE Studio as a
   reference only, Spanish and English first), written up with the criteria table filled;
   (b) a decision (an ADR) on the engine and the voices we may ship; (c) the instrument,
   the lyric editing and the cache; (d) more languages; (e) a model of our own only if
   (a)–(d) show it is needed.

**Audimee-class voice tools (the owner, 2026-11-12: "algo como Audimee … generar voces con letras
y afinaciones y tipos de voces").** Audimee (audimee.com) is a web service for AI vocals: voice
**conversion** (a sung or hummed take re-sung by another voice model), a library of royalty-free
**voice models** (male/female, styles; ~10–13 on its free tier, 100+ paid, new ones weekly),
**harmonies** generated from one vocal (presets and manual intervals), **custom voice training**
from the user's own recordings, and vocal isolation; Starter ~$12/month with commercial rights
(third-party listings, 2026; confirm on its pricing page). Note-and-lyric *synthesis* is ACE
Studio 2 / Synthesizer V 2 territory (above); Audimee is *conversion*. **The owner prefers the
ACE Studio / Synthesizer V way (2026-11-12): notes + lyrics → a sung voice comes first** (the
*Vox* instrument above, with its voice types and expression); conversion and harmonies follow,
sharing its voice models. Cantus should do both, inside the DAW and free:
1. **Voice conversion on any audio clip or track**: *Re-sing with…* a voice model, keeping
   the take's timing, pitch (or the pitch editor's corrected pitch, ADR 0054) and phrasing;
   offline in the background with a cache, as item 2 above; dry/wet and formant/gender controls.
2. **Harmonies from one vocal**: choose intervals or follow the chord track (diatonic to the
   key), each harmony on its own track/strip, a voice model per part, humanised timing and
   pitch drift per part, a *Harmony stack* preset (3rds, 5ths, octave, choir-wide).
3. **Voice types**: a browser of voice models by range (soprano … bass), gender, style
   (pop, soul, choir, rap, lyrical) and language, each auditioned on the user's own phrase;
   only voices with redistributable licences and the singers' written consent (provenance
   cards, ADR 0042), downloaded on demand.
4. **Your own voice**: train a model from the user's recordings on the user's machine
   (consent screen; only their own voice or one they have rights to; never uploaded).
5. **Lyrics and pitch**: the *Vox* instrument above (notes + lyrics → voice), sharing the
   voice models with conversion, so a part can be written as notes or sung and converted.
6. Research first (as item 4 (a)): open conversion models with permissive licences
   (RVC-family and successors — check each model's and its training data's licence),
   quality vs Audimee and ACE Studio on the owner's machine, CPU/GPU cost; then an ADR.

**Done when** a melody typed in the piano roll with Spanish or English lyrics sings back in
the chosen voice within 10 cents on sustained notes and 20 ms of each syllable's onset,
≥ 90 % of words understood by listeners, renders identical offline and live, and every
component's licence and consent is in `THIRD-PARTY-NOTICES.md`.

## 8. Polish

- **The goldens on every architecture we claim (a Rust developer on Reddit, 2026-11-27).**
  The claim is "the same bits on x86-64 and aarch64". Today the whole suite runs on x86-64
  Windows, x86-64 Linux and Apple-silicon macOS (`release.yml`, `macos.yml`). Add an
  `ubuntu-24.04-arm` job (GitHub's free arm64 Linux runner) to `ci.yml`, and to the release's
  rehearsal; consider running the universal Mac build's Intel slice once per release
  (`arch -x86_64 cargo test` under Rosetta). *Done when* the golden and null tests pass on all
  four, and the README's determinism line names them.
- **The nylon guitar's low strings are dark (round 48's suite).** The strings of one timbre
  (`exemplar_builtin::nylon`) fixed the A4 the owner heard out of tune, but at A2 the first
  100 ms carry little above the second harmonic, so a palm mute darkens the note to 0.81 of
  its brightness where a recorded one gives 0.30. Brighten the bass strings (plucked nearer
  the bridge, the wound strings' partials) without bringing back a jump between two roots.
  After the owner's ear on the guitar as it is.
- **The suite as `docs/RELEASING.md` keeps it (the owner, 2026-11-19: "buscando siempre hacer
  todo con excelencia")** — build its practice:
  1. **The tagged run reuses the rehearsal's result**: when preflight has verified a green
     rehearsal on code identical but for `docs/releases/`, the tag's jobs build and package
     and skip the suite (their fmt, clippy and tests passed on that code); anything else and
     the whole suite runs. A test in xtask holds the condition, so a tag can never skip a
     suite its code has not passed.
  2. **`cargo-nextest`, a process per test, partitions across runners** in `ci.yml` and
     `release.yml`: the races of L5 gone by construction; the Windows suite split in about
     three jobs (each under its time limit with room); flaky tests reported, never passed
     by a silent retry; the doctests still run (nextest does not run them).
  3. **A theme per context**, not per process (cantus-03, 2026-11-19): `theme::apply`'s
     palette and the kit's tokens kept in the egui context they were applied to, so two
     windows (or two tests) can never repaint each other; then the turns of
     `instruments_scale_e2e` and `scene_vector` can go.
  4. **Affected crates first on a branch push** (`cargo metadata`'s reverse dependencies)
     for fast feedback; the whole suite still gates master.

- Accessibility (screen-reader semantics for the painted views, keyboard-only operation,
  colour-blind-safe meters), UI zoom tested at every step, high-DPI on every monitor.
- The visual details only use reveals: alignment, wording, empty states, error messages
  that tell you what to do, consistent icons; a design review of every view against FL.
- Localisation beyond EN/ES (PT, FR, DE, JA) once strings settle.
- ~~**A shared helper's crash blamed on no one**~~ — **closed** (beta.12's CI; round 39's
  `fixes`, then `abort-blame` after beta.14's CI and release runs failed `session_faults9`'s
  hundred aborts, 2 and 6 of 100). Two causes. `fixes`: a job never taken was laid the end
  (the neighbour blamed). `abort-blame`: the helper's main thread named the neighbour for a
  whole request or tick — its own bookkeeping and the writing of its answer included — so a
  lagging main thread still busy with the neighbour when the gain aborted made two
  candidates, nobody's. The mark now covers only calls into the plug-in (ADR 0063 §9); held
  on any machine by `CANTUS_TEST_SANDBOX_LAG` (7 of 7 nobody before, 0 after). What §9 left
  by design — a fail-fast while the main thread is truly in a neighbour's code, 1 of 100 on
  the next CI run — is now settled by the next end: both are suspects, laid on neither, and
  reloaded each runs alone for the session, so the culprit's next crash names it (ADR 0063
  §10, `CANTUS_TEST_SANDBOX_LAG_IN`; `docs/round39/abort-blame.md`). Telling the aborting
  thread at once would take the system's error reporting (a WER runtime-exception module)
  or a debugger on the helper: not needed now.
- **A scroll-bar zoom test that failed once** (round 39's integration, 2026-11-09):
  `views_nav::dragging_an_end_of_the_scroll_bar_zooms` failed once in the whole cantus-ui
  suite (`pulling the bar's end out did not zoom out: 26 → 26` — the press missed the thumb's
  end, so the drag scrolled or did nothing) and passed in 4 reruns and in 120 runs of its
  binary, four at a time beside a build. The test aims at the thumb's end from a formula of
  its own (the song's length plus eight bars, `g.ruler_top − 6`, 3 px inside the end) rather
  than from where the bar was drawn; suspects: a layout that moved between the frame the test
  measured and the one it pressed in (the kit's face arrives a pass after a theme switch, ADR
  0111), or the end handle's grab width at the kit's scale. To do: let the test take the
  handle's rect from the bar as drawn (`chrome::bar` could leave it in the frame's geometry),
  and log the geometry on failure.
- **Writes that survive a scanner** (seen 2026-11-03, round 36's integration): an agent's
  `export_project` overwriting a file it had just written failed once with *Access is denied*
  (os error 5) and passed on three reruns — Windows Defender (or an indexer) holding the new
  file for a moment. Every overwrite of a just-written file (exports, bounces, autosave,
  edits) should retry a sharing or access violation a few times over ~1 s before failing, as
  the atomic `.part`-then-rename writes already tolerate; a test with a file held open.
  *Round 37:* `cantus-mcp`'s `write_private` retries its rename while Windows holds the target
  (a taken-port test had failed once), with a held-file test; the other writers still to do.
- **Beat FL Studio's finish — inspired, never copied** (the owner, 2026-11-04, round 37: *"FL
  developed its graphics from zero; ours too — be inspired, do not copy; note the details and
  the quality; we have to beat it"*). Observations of FL Studio 24.1.2 and ten proposals in
  [`research/ui/fl-look-2026-11/notes.md`](../research/ui/fl-look-2026-11/notes.md): strips
  and rows tinted by their colour, vertical names on narrow strips, the meter inside the
  fader track, one colour per EQ band with region and note names on every frequency axis,
  clip content drawn in its own hue with previews in the clip browser, a drawn piano-roll
  keyboard, a hint line that is never empty and a large clock, system meters with numbers,
  richer browser rows (round 37's library builder), and one finish across the kit held by a
  test. Where Cantus is already ahead (label/value units, routing cables, numeric values,
  themes) stays. Each item shot in both themes at 75–200 % and judged by the owner's eyes.
  **✓ Round 37 (ADR 0103)**, thirteen deliveries, judged blind between them by fresh agents
  (on real captures from the seventh delivery on, 1:1 on both sides and two judges at a time
  from the eleventh; the last pair of judges Cantus 20 and 22 of 26; the scores in
  `docs/round37/integration.md`). **Open:** the owner's eyes on the thirteen crops in the
  real app; and the two elements FL Studio still won for both judges in both themes —
  **the toolbar icons** (four redraws: thin line glyphs read as "coarse, close to
  pixel-art", filled ones as "blobs", two-tone drawings as "abstract, blur together at this
  size"; FL's win as "grey-glass icons, more detailed and easier to tell apart" — a set
  drawn larger, with more inner detail and a material of their own, judged alone at 100 and
  125 %) and **the piano-roll keys** ("FL's keys better proportioned, larger, with shaded C
  rows"; ours "narrow, cramped"). The mixer and the arrangement were split votes.

<!-- r40:memory -->
- **Memory, after round 40 (ADR 0120; §4b).**
  - **Mapped on the scorecard's laptop:** a bare eframe window drawn with OpenGL on the AMD
    iGPU holds 105–109 MB of private bytes. That is most of Cantus's ~122 (`docs/round40/memory.md`).
  - **Measured and rejected:** wgpu instead (DX12 397 MB, Vulkan 482, GL 133) and the
    segment heap (no change).
  - **A CPU-presented window** (DIB section + tiny-skia + GDI blit) holds ~11 MB. A full
    1080p redraw of a synthetic DAW scene takes 37 ms single-threaded, a 320 × 200 damaged
    rect 3.7 ms. Worth it only with damage tracking, tiling across cores and a glyph cache:
    an option for an *idle* window (present from the CPU while nothing animates) or a
    low-memory mode, not a replacement. Owner's call.
  - **Still to give back:** the compensation pool's 32 start-up lines (2.25 MB) need
    `processor*.rs` (ADR 0120 §7). Other drivers' floors (NVIDIA, Intel, Mesa, macOS) are
    not mapped yet.

- **Delay synced to the tempo and Delay as a plug-in — built in round 40 (ADR 0119,
  `delay`).** §3b's two steps the owner said yes to (answer 22): `sync` and `note` (1/64 … 4/1,
  dotted, triplet) following the tempo and the tempo track (straight inside a ramp, a 50 ms
  crossfade on a jump), the line grown off the audio thread up to 48 s; *At the tempo* is the
  switch; *Cantus Delay* is the 25th CLAP/VST3 plug-in (CLAP `com.github.lalmazan.cantus.delay`,
  VST3 `625C4F90AB5A380458F1F1D3D1DCA44C`). **Open, the owner's:** his ears on the ramp and the
  jump, and Cantus Delay in another DAW (`docs/beta-checklist.md`, Ronda 40). Still open from §3b:
  multi-tap, ducking, reverse, a dub feedback filter. <!-- r40:delay -->

**Round 40, `pads` (ADR 0117, 0118; §6j's three items done).** A pad's own mixer track is chosen
from the rack's well (the model was round 37's `DrumPad::output`: no schema bump); *Hear the key*
audits a keyed insert's key live (never saved, never rendered); *Record: Before FX · After FX* is
a track's choice in the song (schema 62). Left, small: *Hear the key* on the master's keyed
inserts (the inspector's Sidechain section is a strip's); agents' tools for the three (a pad's
track, the record tap) — the MCP tool list is a golden file, a change of its own; an after-FX
take over a loop starts each pass after the first with the strip's lateness of the pass before
(zero without latent inserts).

**Round 40 phase 3 — `chorda-src` leaves (ADR 0125).** The model's five outputs play together on Main until the `chorda` builder's
renderer plays them apart (`chorda_source::MODEL_RENDERS_OUTPUTS`). Several recorded images at once fill the stream cache fast: four of bitKlavier's are ≈ 15 GB
of decoded cache files against the automatic 16 GB limit, and the measure's four-image pass
had a 317 ms block from the sweep evicting files it then read again — a cache backed by the
pack's own FLAC (decoded as it streams) or a limit that grows with what is on would keep
several images playable (ADR 0050). Accurate-Salamander plays its
*minimum* edition: its full editions gate sampled releases, hammer and pedal noise and the
pseudo pedal resonance behind controllers 20–24 (`locc`/`hicc` on regions), which Exemplar's
SFZ reader does not honour yet — reading region-level controller ranges would bring them.

- **The website's code in CI (beta.16, 2026-11-20; cantus-6f's note).** `web/` is a workspace
  of its own, and `ci.yml` neither lints nor tests it. Only `site.yml` (on a push to the public
  master that touches it) and `site-budget.yml` see it. So:
  - fmt and clippy lints in `web/src/` (`top.rs`, `audio.rs`, `proof.rs`, `platform.rs`) sat on
    master unseen until round 41's showcase;
  - a `/learn` test failed unseen;
  - the WebAssembly grew 3 KB over its 250 000-byte budget and was published that way
    (`aaf2ac14`).

  Add a `web` job to `ci.yml`:
  - `cargo fmt --check`;
  - clippy `-D warnings` for wasm32 and for `--features ssr --all-targets`;
  - `cargo test --features ssr`;
  - `trunk build --release` and `wasm_budget.py`.

  Run it on the paths `web/**` and the workspace files it reads. *Done when* a change to
  `web/` cannot reach master without them.

- **Fides after round 41** (§3e item 6, §6l A2; ADR 0150) <!-- r41:fides -->. Round 41 built the
  resonator: six exciters, twelve resonators, two coupled, seven bodies, MPE on the bow,
  25 presets. What its first round leaves, each *done when* the owner hears it:
  - **The live input** reaches the instrument: the processor hands an instrument track the
    audio of the track its sidechain names (as an effect's key is handed), and Fides's
    `Unit::process_input` plays it. *Done when* a voice on one track excites a Fides string
    on another, through `CantusApp::assemble` and the real engine.
  - **A blown exciter** (a jet into a pipe, a reed into a tube: the flute's and the
    clarinet's nonlinearities, Fletcher & Rossing ch. 16–17) beside the bow; today a bow on a
    tube whistles on a high mode and the pan flute is noise into a tube.
  - **Sympathetic strings** (a harp's, a sitar's): the body's input feeding a bank of
    undamped strings tuned to the song's key (ADR 0153 hands every unit the key).
  - **Each preset judged "convincing in solo" by the 10-listener panel** (the owner's), and
    a blind comparison against Chromaphone, Collision and Sculpture on the eight named
    instruments (BACKLOG §0's scorecard).

<!-- r42:strings-rec -->
- **Recorded strings, after round 42 (ADR 0158).** What the CC0 content cannot give and the
  round could not record: true legato intervals, release samples, more than two dynamics for
  VSCO's sections, a solo viola, non-vibrato sustains (but VSCO's bass). Next: Cantus's own
  CC0 quartet session (sustain and non-vibrato at 4–5 dynamics, up and down bows, legato
  intervals, harmonics, sordino, col legno; close and room); a spectral dynamics morph (not
  only the layers' crossfade and a filter); a hosted instrument's key-switch map driven by the note's articulation.
- **Instrument views reflow at narrow windows (round 42, `docs/round42/fix4-narrow.md`).**
  Below the shell's own size, nine instruments' Play and Edit views scroll instead of
  squeezing; Exemplar's cards wrap onto new rows. Make each of the nine reflow the same
  way, as FL's and Bitwig's device panels do, so a small laptop screen shows every control
  without scrolling sideways. `instruments_narrow_e2e` already holds every word whole.
- **A real piano opens two decibels of top for every decibel of body, and Chorda opens one
  (round 44, `docs/round44/piano-dynamic-law.md`).** Measured with
  `tools/chorda-voicing/piano_law.py` on two real grands at three microphone positions, sixteen
  velocity layers a note, every rung at the level it was recorded at. A real piano's law is
  **2.4 to 3.4 from C2 to C4** (and it is a *lower bound*: the soft rungs' top end is the
  recording's floor at −59 to −62 dB, which can only flatten the reading). **Chorda model 2
  reads 1.87 to 2.21.** At C4 its balance between top and body opens 23.7 dB across its velocity
  range where the same piano's own layers open 34.8 — about **eleven decibels of missing contrast
  between a pp and an ff**, a soft note too bright and a hard one that does not blaze. Chorda sits
  within 0.2 of the reference it is judged against, and that reference is the same library through
  the same path, so **an ABX between them is blind to this by construction**: every Chorda
  judgement since round 37 compared a model with a reference, and this compares the reference with
  the world. **The model answers, with two knobs it already has and ships unused.** Nine renders:
  `felt_p` (the exponent of Stulov's `F = K·u^p`, the hammer's whole nonlinearity and the obvious
  suspect) makes the law *worse* at every note — 0.86 at C2 by +0.9 — while the loudness span
  swells from +27 to +41 dB at C4: it is mostly a gain, and a stage that can only scale cannot fix
  a split. The action's noises (knock, landing, blow) contribute **nothing**: at zero the law is
  unchanged to 0.01. But `felt_soft` — a softer felt for soft and mezzo strikes alone, in the
  voicing since round 40 and defaulting to 1.0, which is off — leaves the hardest stroke's balance
  unchanged *to a tenth of a decibel* while the softest falls 9 to 13 dB, and at 0.2 with
  `vmin=1.9` (which brings back the dynamic range softening widens, loudness without colour)
  the law reads **2.87 / 2.83 / 2.21 / 2.48** at C2–C5: inside the real pianos' range at three of
  the four notes, within 0.4 at C4, and at a matched loudness inside the three grands' spread from
  ff down to −15 dB. **It is not a voicing** — no tuning gate, no analyses, no ABX, and both
  knobs touch playability — so what it needs is the owner's ear: the page is
  `CANTUS_WORK/listen/r44-pp/escuchar.html`, the same note at four dynamics with every clip at
  one loudness. C4 stays 0.4 short and saturated, and the register shaping (`felt_bass` 3.63, `felt_treble` 0.83) is where the rest would have to come from. **The measuring stick needs fixing too, and that is separate:**
  the Salamander's own sfz asks for `amp_veltrack=73`, which Exemplar applies to spec as 10.8 dB
  of gain flat in frequency, so the reference Chorda is judged against is the piano plus ten
  decibels that carry no brightness — for *judging* it should be rendered with `amp_veltrack=0`,
  as our own piano packs already write, while a pack a user loads keeps honouring its own file.
  Nothing here changes a shipped sound.

- **Chorda's candidate 19 is the shipped voicing from beta.20 on (round 44,
  `docs/round44/chorda-c19.md`, DSP_VERSION 23).** The law above, applied: `felt_soft` 0.5 below
  C4, the slowest hammer at 1.4, C2's law 2.45 through the app. The owner's ABX (2026-12-04):
  candidate 18 against 19 not told apart overall (11/16) but heard 7 of 7 in the pp phrases, the
  only ones it changes; preferences "same" six times of six; **his word, it ships.** Still told
  from the Salamander (15/16, which he prefers 4 to 1). **His notes, open:** (1) the reference is
  *sweeter, more mids*, ours *more metallic and bright* — measure the 300 Hz–2 kHz balance and
  the 3–6 kHz shelf against the two grands at a matched loudness before touching anything; (2) *a
  wood-like squeak of the hammers' mechanism* in the top phrase's first notes — find which noise
  (knock, landing, key return) and at which key and velocity; (3) **a "sweet" voicing mode** that
  emulates the warmer piano, today's sound kept as the other choice (his idea; a voicing preset
  over `UserVoicing`, judged blind against the Salamander).

- **Withdrawn: the first reading of the above, which said the extra span was 27.8 dB against 17.2
  and might be Exemplar's velocity curve (round 44, `docs/round44/chorda-dynamic-law-2.md`).** Measured while
  asking whether round 43's dynamic law could improve Chorda. It could, and the first thing it
  said is that **Chorda matches the reference it is judged against** - within a tenth of a slope
  unit of the engine-rendered Salamander in four windows of five, bass, middle and treble. The
  finding is about the reference. The two grands' **own layers** read **2.51-3.36** at C2-C4 (the
  fixed 2 kHz split); the **same Salamander through the engine** reads **1.52-2.00**. The control
  at C4, softest stroke to hardest:

  | C4, first 400 ms | low band | high band | the balance |
  |---|---|---|---|
  | through the engine | 25.6 -> 53.4 dB | 19.6 -> 50.0 dB | -6.0 -> -3.4 |
  | its own files | 44.7 -> 61.9 dB | 38.7 -> 58.5 dB | -6.1 -> -3.4 |

  **What was wrong with it.** The table's balance figures cannot be the bands the measurement
  defines (measured properly, the engine's softest measurable rung at C4 sits 52 dB under its low
  band, not 6, and opens 31 dB, not 2.6); it was computed inline and not kept, so which quantity
  it printed cannot be recovered. And the 27.8 dB span and the 1.52-2.00 slopes included each
  key's first rung, which the sweep's two-second spacing leaves sitting inside the previous key's
  hardest stroke - at velocity 20 the high band is 4 to 27 dB *under* the tail before it. The ten
  decibels turned out to be real and to be the library's own `amp_veltrack=73`, applied to spec.
  Kept here because the entry above is its correction, and because a table that decides a finding
  belongs in a committed script or in no document at all.
- **Arcus: reference material with dynamic layers, before any more timbre work (round 43/44).**
  The dynamic law that round 43 built for the drums - how much brighter an instrument gets as it
  is played harder, window by window across a ladder of dynamics - **cannot be measured on Arcus
  today**. Of 657 files in `cantus-refs/arcus`, exactly **two notes have a full p/mf/f triple**
  (`bass_arco_d2` and `cello_A2`), and the two disagree four to one in the first window: 4.32
  against 1.01. Three points cannot fit a curve and two notes cannot be each other’s control, so
  no number was reported rather than a noisy one (`docs/MODELLING.md` M5, M37). What is wanted is
  a reference set with several dynamics a note over several notes and registers - as the two
  grands have sixteen velocity layers a note, and DRSKit has twenty-six velocity takes a piece.
  Until then a bow-force probe would measure the library, not the model.

- **Tympanum model 7: the owner's ear is still owed, and the measurements wait on it (round 43,
  `docs/round43/tympanum.md`).** The struck drums shipped in beta.19 as an opt-in marked
  *experimental* (his words: «Opcional, marcado experimental»); the recorded tables stay what a new
  kit plays. **Four listening pages were written for him and none has been judged yet:**

  | | what it asks |
  |---|---|
  | `F:\projects\cantus-work\listen\r43-click-ab\escuchar.html` | the click's own exponent, before against after, on the snare, tom 1 and tom 3 - **the kick is repeated identically in both model columns as the control** |
  | `...\r43-tom2-ab\escuchar.html` | tom 2 with all three field feeds fitted together against one chosen by argmin |
  | `...\r43-kit-after\escuchar.html` | all five pieces against their own recordings |
  | `...\r43-click\escuchar.html` | the four that changed, against their recordings |

  **Leave the four folders where they are until he has judged them** - they are about 0.3 GB and
  were kept through a disk squeeze on purpose, because deleting a page he is about to open costs
  more than the space it frees.

  Each carries a blind test **between the two model versions**, not against the recording: under 6
  of 8 on a stroke means they are the same sound to his ear and the measurement decides; above it,
  his ear decides. Until he answers, every claim in `docs/round43/tympanum.md` is worded
  conservatively and the measured state stands as written — the judge (`cells.py`, mean |d| over
  every cell against the recordings) reads **kick 3.39 dB, tom 2 4.41, tom 1 4.48, tom 3 4.81,
  snare 5.02**, where a recorded table reads zero by construction. **This is feedback owed, not
  work owed:** nothing needs rebuilding either way, because model 1 is already the default and
  model 3 already says experimental. A "yes" removes the reservations from the round's wording; a
  "no" leaves them. If his ear disagrees with the numbers, that disagreement is itself a finding
  and goes in `docs/MODELLING.md` — it happened more than once this round.

  What round 44 owes the voice, in order, whatever he says:
  1. **A golden hash.** Model 7 has none: it is held by internal-consistency tests and nulls only,
     so a refactor could change how a drum sounds with every test green. Do it before tuning
     anything else, with its `DSP_VERSION` bump and the measured size of the change.
  2. **The stage that brings the field onto the recording can scale but cannot split** (M36): with
     three feeds in a band it drives them all into their ceiling — the kick's joint fit ends with 69
     band-gains pinned and tom 2's with none. This single limit is what blocks the snare, the kick
     and the joint fit at once.
  3. **The snare's first window**: 1.00 against the drum's 1.81. Five mechanisms were measured and
     none reaches it without costing more elsewhere.
  4. **The cymbals**, which no kit and no unit references yet.

- **Tympanum, what its blind kit measured (round 42, `docs/round42/tymp-abx.md`).** The
  generated studio kit vs DRSKit, through the engine, at its default level and mix. The
  owner's ABX (`listen/ABX-Tympanum.zip`) sets the order.
  - **Peaks.** It peaks above 0 dBFS: toms +3.1, pop groove +3.8, rock +1.8, snare +1.6,
    where DRSKit stays at −3 to −5. Its crest factor is 3–7 dB above the recording's. A user
    who bounces to fixed point clips, so its default gain and transient shaping must keep
    the recording's headroom.
  - **Toms.** The rack toms get quieter from velocity 80 to 120 (−0.6 and −0.7 dB), where
    DRSKit's grow +6 to +7. This is a dynamics bug.
  - **Kick and snare spans.** Soft to hard, the kick spans 10.5 dB vs 15.4 and the snare
    16.7 vs 13.1.
  - **Width.** Side/mid is far narrower: the snare is −14.4 vs −8.3 dB.
  - **Orientation.** The modelled kits face the audience (hats right) and the recorded kits
    the drummer (hats left), so switching kits moves the hats across. Decide one convention,
    or a switch, in ADR 0124.
- **Tympanum's closed hi-hat sounds like a tambourine (the owner's ear on round 47's
  drummer page, 2026-12-08: «los hi-hats suenan a pandero»).** Not the page: its hats carry
  no openness lane (a hat note plays its pad's own closed openness; Tympanum's map is
  0 closed, not inverted), a note's length changes nothing (1/32, a beat and a bar measure the
  same to the decibel, so no short note chokes it), and humanise's level is symmetric (mean
  factor 1.0). Measured on the studio kit's closed hat (key 42) struck alone at the page's
  velocities, offline at 48 kHz (`cargo run -p cantus-ui --example drummer_listen --
  --measure`): it rings **−20 dB at 150–175 ms and −40 dB at 500–575 ms**, with **44–50 % of
  its first 43 ms above 8 kHz** (centroid 7.4–8.0 kHz) — a closed hat that rings like a loose
  one, its sizzle sustained like jingles. It also grows **darker as it is struck harder**
  (centroid 7.65 kHz at velocity 58, 7.03 kHz at 127; above-8 kHz share 44 % → 33 %), where a
  stick on a closed hat brightens with force. The General MIDI stand-in (Pulsus Studio) is
  −20 dB at 20 ms and −40 dB at 35 ms. To measure against DRSKit's closed hats at the same
  velocities before anything is changed — this is the cymbal model's ground: round 47 did not
  tune it (the owner's rule), and the cymbal plan (`decision-cymbals-new-plan`) owns it.
- **Tympanum's snare lacks punch and strength (same page, same day: «a la caja le falta
  pegada y fuerza»).** Not the page's balance: kick and snare are played at the same
  velocities (100–104), the page normalises each take as a whole (one gain for every piece;
  the Tympanum takes peak at +1.0 and −1.4 dBFS before it), so their balance is the kit's.
  The page's velocities cost some body (struck at 127 the snare's first 50 ms is 2.8 dB
  louder than at 100), not the punch. Measured, studio kit, struck alone: **its peak is
  14 dB over its first 50 ms' RMS** (−3.9 against −17.9 dBFS at velocity 100) where the kick's
  is 8.6 dB — a spike with little body behind it; the body equals the kick's (−17.9 against
  −18.1 dBFS) while the spike is 5.6 dB over the kick's; it is mostly low (centroid 505 Hz at
  velocity 100, 0.6 % above 8 kHz: little wire); its **peak falls as it is struck harder**
  (−3.9 dBFS at 100, −3.0 at 104, −5.0 at 127) while its body grows only 2.8 dB. Round 42's
  blind-kit note (above) already found its crest 3–7 dB over DRSKit's; model 7's snare is the
  piece its judge reads worst (5.02 dB) and its first window is item 3 of the list above. To
  compare against DRSKit's snare at the same velocities (peak, 50 ms RMS, wire share, the
  peak's law) before any change, in the drum plan, not in a drummer round.
- **Arcus, after round 42 (ADR 0157; `docs/round42/arcus-match.md`, passes 1–4).** The gaps
  that the reference study measures (`research/instruments-next/bowed-refdb/`, judged by
  `tools/arcus/study_compare.py` on held-out notes):
  1. **Brightness by absolute bow force.** In Lampis's robot-bowed cello, the real string
     gains about 0.10 octave of centroid per doubling of force, with β and speed near zero.
     Arcus brightens with force relative to speed and β, so a player's pp→ff leaves its
     spectrum unchanged: the loud cello's centroid is 385 Hz against 523–741 Hz. The fix
     belongs in the junction, not an EQ.
  2. **The noise burst** at the start of the bow is still 7–22 dB outside the band per
     class, and **`t_steady`** is 0.09–0.13 s against 0.24–0.42 s.
  3. **A measured radiation model** for violin and viola (the body's directivity and
     its high-frequency rolloff, measured, e.g. the CNSM bridge admittances). The vibrato's
     amplitude modulation and the brightness are now a compromise between two bands; with
     this model both can sit inside.
  4. **The pluck's stiffness** (pizzicato's dispersion per string), and a reconstructed
     thermal-friction law: Woodhouse & Galluzzo 2025's conduction equation. Pass 4 used two
     time constants in its place, and that law measured worse than the hyperbolic one, so
     it stays an option.
  *Done when* every class's row sits in its band and the owner's ABX against the recordings
  cannot pick Arcus above chance.

**Arcus after its first round (round 42, ADR 0157; `docs/round42/arcus.md`).** <!-- r42:arcus -->
- **The violin and the viola** pass the same gate: at 48 kHz their upper notes leave the
  bow–bridge segment a few samples long (an oversampled junction, or a fractional-position bow).
- **Measured bodies**: a double bass's and a viola's admittance (borrowed instruments, Pérez
  Carrillo's glissando method), the CNSM violin admittance (CC BY 4.0) fitted; the cello's body
  checked against a measured one (Fritz 2007's thresholds).
- **The torsion's Q** brought towards the literature's tens with the attacks kept (a finite bow
  width, or the thermal friction refined) — the default's Q 5 is what the Guettler wedge needed.
- **The Schelleng upper limit**: ours falls as β^−0.23 where Schelleng's falls as 1/β; the lower
  limit moves with the bow's speed where Schoonderwaldt's machine found it fixed.
- **The next techniques** (harmonics, sordino, sul ponticello and tasto as their own sounds,
  col legno), **sections** (seeded players, divisi), the stage and the hybrid voice (§3e).
**Country musicians (the owner, 2026-11-26).** *"Más después crea músicos country, ve viendo
cómo hacerlo que queden cool."*
- **When:** after the concert pair is at 100 %. The same figure module (ADR 0159), the same
  hands and the same light pipeline.
- **The picker:** new holders in Settings ▸ Appearance ▸ what holds the instrument, chosen
  automatically when the Fiddle character or a country preset is on, and selectable by hand.
- **The figures:** original faces, never a real artist's likeness.
  - A fiddler in Western wear: a felt or straw cowboy hat, a pearl-snap Western shirt with
    yokes, a vest or denim jacket, jeans, a tooled belt and boots.
  - A bluegrass player: a hat, a button shirt with rolled sleeves, suspenders or a vest.
  - Women and men in both.
- **Posture and playing:** the fiddler's posture differs from the concert one. The violin
  sits lower on the chest or the shoulder, often without a shoulder rest. The wrist is looser
  and the bow is held further up the stick. The player stands and moves to the groove: a
  tapping foot and some sway, which waits for the expressive musician's motion work.
  Photographs of fiddlers are measured the way the concert players were (study only, never
  committed).
- **The stage:** a honky-tonk or a barn dance, or a festival stage with warm practical
  lights, wood and a neon sign glow. Procedural and drawn by us, never photographs.
- **The bar:** the owner judges it beside photographs of real fiddlers, in both looks and
  both themes, before it is done.

**The musician who plays expressively (the owner, 2026-11-25).** *"¿Nuestro músico se moverá
conforme se toca? ¿Hará expresiones en función de saltos (quinta, cuarta, etc., y la
emocionalidad que éstas dan), además de la velocidad y el vibrato?"* Today (ADR 0159) the arms
are live: the bow arm follows the bow, the left hand's fingers land on their stops and the
vibrato rocks the hand. The body, the head and the face are a baked picture that does not move.
- **Study first.** The literature on performers' ancillary (non-sound-producing) movement
  (Wanderley et al. on clarinettists; Dahl & Friberg; Thompson & Luck; violinists' motion
  capture, e.g. UPF's TELMI recordings, where the licence allows) is used to find what body
  sway, head and brow movement follow in real players: phrase structure, dynamics, leaps and
  their direction, tempo, vibrato, the bow's changes. Measure it rather than invent it.
- **Drive it from the music, ahead of time**, as the dancer reads the song (ADR 0087):
  - a breath and a lift before a phrase or a large leap; the head and the torso rise on an
    upward leap of a fourth, fifth or octave and settle on a descent;
  - a lean in with a crescendo or CC1, and stillness in fast passages;
  - the brow and the eyes with the vibrato's depth and long expressive notes;
  - a release at a phrase's end; seeded variation so no two takes move alike.
- **Make it possible to draw within the frame budget.** A torso and head that move a few
  degrees about the hips and the neck are a warp of the baked picture, or a handful of baked
  key poses blended. The face's expressions are a few baked variants (brows, lids, mouth)
  cross-faded. It needs measured costs in High and Light, and the eyes setting is kept.
- **Gates:** it is still at rest (ADR 0146's quiet window), it repeats to the bit for a
  given song, export equals the screen, and the owner judges it by eye in a GIF before it is
  done (as the dancer was).

- **A cymbal's stand, measured** (round 43/44): the ride's recordings carry two lines at ~47.5 and
  ~53.5 Hz that do not move with the stroke, appear on every articulation and every microphone,
  and thump and die in about 0.5 s - the stand or the floor, not the plate (`hihat-data` proved it
  by clamping the hat shut). The plate voice is right not to have them, so a **stand source**
  behind a switch is worth having for the mounted sound, off by default: a modelled cymbal should
  not carry one studio's hardware. Two modes, a fixed frequency, a short decay (DESIGN's T-10
  already reserves the place).

- **The plate's band field, and the obligation it carries** (round 43/44): the plate voice now has
  a measured broadband floor per third octave, driven by its own modes, because a bank of pure
  tones reads 20-23 dB a cell on the late-spectrum statistic where DRSKit's ride reads 9-10.5 and
  it sounds synthetic. It is a **parallel** path and not the energy-conserving chain, so when the
  chain is built its ratios have to be re-measured against it and may go to zero. The test that
  keeps this honest already exists and measures the render rather than the setting
  (`plate::field::tests::the_field_puts_the_late_spectrum_where_the_recording_is`).

<!-- r45:roll-views -->
**Round 45 `roll-views` left these for later (ADR 0172).**
- An engraved TAB staff (rhythm stems under the numbers) in the Score pane and the PDF, if the owner wants it
  beside the time-aligned tab lane (his answer to the design sheet).
- A note's fingering (`<fingering>`, left-hand finger numbers) has no place in `NoteTech`; MusicXML's are read
  and dropped.

<!-- r45:tympanum -->
- **Model 7's plates after round 45** (`docs/round45/tympanum.md`, ADR 0174). The ride is struck
  in the kit (bow, bell, edge; two lanes; the golden moved on purpose). What it left, in order:
  1. **The bell** — done in round 45's second session, **off by default until the owner's ear**:
     its own family of modes in the ride's bank (its lines, decays and weights) and its attack as a
     glow a band, 4.44/3.69/4.03 dB a cell against the tables' 5.41/7.47/6.87. Left: the owner's
     answer on the default (`listen/r45-tympanum/campana`), then a stored switch if he wants one
     (schema 95 is reserved); a bell-family stroke steps the bow's silent modes while it rings (a
     front cull of exactly-zero modes would halve that, bit-exact); G2 and G4's centroid still out.
  1b. **The plate's top rings too long** on every zone (+7 to +16 dB at 3.2–6.3 kHz after a second,
     the bow's own render): the band law over 3 kHz carries the per-mode scatter's longest modes
     (`M12` the other way round). Re-derive the per-mode law so the band decay is the measured
     one; it moves the bow, so a golden re-bless with its size.
  2. **The hi-hat** (closed, open, the foot; the pedal's position continuous: the design's clutch
     ring, §2), **the crashes** (their running transfer and the arrest ceiling, §4) and the
     china: still model 6 under `model` 3. The crash data is in a different shape from the ride's
     (`crash-data/partials-*.json`: no close microphone, 64 stable lines), so `emit_plate.py`
     has to learn it first.
  3. **A plate's bake** (ADR 0169): its takes must hold two lanes (and a zone each), and
     `can_bake` refuses a plate until they do.
  4. **The plates in the air exchange**: a ride heard by the snare's wires, the kick heard by the
     ride — unmeasured, left out.
  5. **The ride's own low-knee transfer at 500 Hz** (§3.3) and the attack's centroid on soft
     strokes (G4: 35–43 % dark at soft and mid).
