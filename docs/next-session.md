# Prompt para la próxima sesión (ronda 52)

*Escrito el 2026-12-29 para **después de publicar 0.1.0-beta.26**, que junta las rondas 50 y 51 (no
hubo beta.25 pública). Lo que se comprobó: `docs/releases/v0.1.0-beta.26.preflight.md`. Al
publicarla, llena lo que dice ⟨EN BLANCO⟩:
commit de master ⟨EN BLANCO⟩, etiqueta pública ⟨EN BLANCO⟩, fecha ⟨EN BLANCO⟩. La cuenta de la ronda:
`docs/round51/integration.md`.*

Lee primero `CLAUDE.md`, `docs/STATUS.md` («The next session: what round 51 left»),
`docs/BACKLOG-excellence.md` §6p, la ADR 0202, y las memorias `round-51`, `feedback-design-first` y
`feedback-aim-for-ten`.

## 1. Primero, lo que deja la versión

- **La actualización dentro de la app, de beta.24 a beta.26**, en el equipo del dueño y antes de
  anunciarla (`docs/beta-checklist.md`, *La prueba de cada versión*; RELEASING L9).
- **Las respuestas en GitHub:** issues y discusiones, las dos. A quien pidió algo se le dice en qué
  versión salió, con calidez y sin fechas para lo que falta; cada respuesta, con la palabra del dueño.
- **Lo que cuenten de sus interfaces de audio** (*Copiar informe*): la recuperación es nueva y se ha
  probado en pocas.

## 2. La ronda 52, en este orden

0. **El trombón, para beta.27** (palabra del dueño, 2026-12-30: un 8 basta para su primera versión).
   El modelo está en el motor en la rama `r52/brass` (`08491c0da`, ADR 0203) y nadie lo ha oído ahí:
   primero una página a ciegas contra tomas reales, con frases ligadas; después su unidad y su ventana,
   con el diseño por delante.
1. **Lo que falta de la partitura de director** (issue #4; ADR 0202, `docs/round51/conductor.md`). La primera parte (pistas apiladas, ligaduras desde la técnica Legato,
   selección y edición entre pentagramas): salió en beta.26.
   Después, diseño primero:
   - **voces independientes** en un pentagrama, elegidas a mano: cambia el modelo, así que lleva
     esquema nuevo, migración y comando con su inverso;
   - **reguladores** (crescendo y diminuendo), de acuerdo con lo que suena;
   - **texto** escrito en la partitura (indicaciones, letra de ensayo);
   - **un pentagrama de percusión**: hoy las baterías quedan fuera de la partitura de varias pistas y
     solo van en el MusicXML.
2. **Los sonidos, a 10:**
   - **Tympanum, el hi-hat y la caja.** Mi nota de hoy: caja 7, hi-hat y platillos 6, bombo 7,5, toms 8.
     El dueño oyó un pandero en el hi-hat cerrado. Antes de tocar nada, §4 de abajo y
     `research/cymbals-model7/next-plan.md`: primero el juez, después el modelo.
   - **Halitus, las frases.** Una nota sostenida ya está cerca de un saxofón; ligar, picar y respirar
     una frase entera no se ha comparado con nadie. Lo que falta, con sus números:
     `docs/round51/sax.md`, *What is left, in order*.

Rondas pequeñas: dos o tres cosas, y versiones más seguidas.

## 3. Pendientes chicos

- **Halitus:** sin canción de demostración, 4,7 LU por encima de la referencia al insertarlo, 4 presets
  de los 24 que debe. Su ventana, con el escenario y el músico, ya está en el programa.
- **El oído del dueño** sobre *Dispersión* y *Bordonera* de Tympanum.
- **La cara de cada unidad en milisegundos:** las pruebas cuentan redibujos y memoria, no el tiempo en
  una tarjeta de vídeo; y una cara abierta como plug-in en otro programa (FL Studio).
- `docs/RELEASING.md`, paso 1, nombra `web/src/top.rs`: el sitio ya toma la versión de `Cargo.toml`.
- **Partir las suites largas en dos trabajos:** la interfaz en Windows, Linux y la Mac usaron 204, 222 y
  221 de los 240 minutos que admite RELEASING L2.
- **La miniatura de Aula en el selector** se puede dibujar antes de que su sala esté lista:
  `picker_snap.rs` debe esperar a `aula_store::pending()`, con su prueba.
- El oboe y el fagot esperan un tubo medido.
- De la ronda 50: `views/inst/tympanum_{cards,strips,stage}.rs` pasan de mil líneas; Monitor no aparece
  en el encabezado bajo el puntero (`shoot_arrange48`, `hover-voice`); una tecla MPE hacia un seguidor
  en Firmus o Pulsus, sin prueba propia.

## 4. Lo que no se toca

- **Los platillos de Tympanum** (`research/cymbals-model7/next-plan.md`): no los afines con el
  método viejo y no le pidas al dueño que grabe nada.
- **La revancha a ciegas contra FL:** espera las capturas del dueño.
- **Las casillas de `docs/beta-checklist.md`** son del dueño: nunca las marques.
- **Publicar, etiquetar, el repositorio público y master** necesitan su palabra cada vez.

## 5. Cómo se trabaja en esta máquina (lo aprendido en las rondas 47 a 51)

- **Una compilación de cargo a la vez:** `export CANTUS_SLOTS=1; nice -n 15 bash
  tools/build/slot.sh cargo …`, con 2 jobs. La RAM es el límite. Para si quedan menos de 10 GB
  libres en C: o 8 GB en F:.
- **Un `target-dir` por worktree**, nunca compartido (`docs/DEVELOPING.md` §4).
- **La suite completa:** `tools/test/suite-windows.sh` con `SUITE_PER_PACKAGE=1` (tres horas y
  media; cantus-ui sola: `tools/test/ui-batches.sh`; nunca `cargo test -p cantus-ui` entera, llena
  C:) y `CARGO_TARGET_DIR` puesto; Linux con `tools/wsl/guarded.sh` y `CANTUS_PER_PACKAGE=1`.
  Antes de una suite, pregunta a cada sesión viva (L11.6).
- **`cargo fmt --all` falla en Windows** (os error 206): rustfmt archivo por archivo, y el
  chequeo de formato de verdad en WSL.
- **Git dice a veces «Permission denied» al escribir un objeto:** comprueba el commit con
  `git show --stat` y `git fsck --connectivity-only HEAD`; si falta algo, vuelve a añadirlo.
- **Nunca toques** `F:\projects\video-work`, `F:\projects\daw-r42\integration`,
  `C:\projects\daw-winds\w0`, las carpetas `listen` y `downloads`, ni los archivos sin seguimiento
  del dueño en `F:\projects\cantus`.
- **Las pruebas de tiempo fallan con la máquina cargada:** comparan con una referencia medida al lado,
  y se repiten con `tools/test/loop-timing.sh`.
- **Una prueba que se pone un tema toma turno** (`theme_turn`), también si lo hace con
  `apply_appearance`: `tools/test/theme_turns.py` todavía no ve ese camino.
- **Disco:** C: y F: están casi llenos (16 y 17 GB libres el 2026-12-28): suites paquete por paquete.
  Los worktrees de las rondas 50 y 51 pueden irse cuando beta.26 haya salido y el dueño lo apruebe.
