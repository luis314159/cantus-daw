# Prompt para la próxima sesión (ronda 51)

*Escrito el 2026-12-17, al cerrar la ronda 50. La última versión publicada es **0.1.0-beta.24**.
La ronda 50 está en master, sin publicar:
las notas de una pista tocan otra, la interfaz que se detiene, Monitor en el canal del mezclador y
la comunidad en *Acerca de*. Su cuenta: `docs/round50/integration.md`.*

Lee primero `CLAUDE.md`, `docs/STATUS.md` («The next session: what round 50 left»),
`docs/BACKLOG-excellence.md` §6p y §6o (punto 63), y las memorias `round-50`,
`feedback-design-first` y `decision-orchestra-order`.

## 1. Lo que espera la palabra del dueño

- **Publicar beta.25.** Antes:
  - la regla L13 de `docs/RELEASING.md`: esta ronda cambia cómo se abre el audio, así que se prueba
    en dos familias de controladores, o el dueño acepta una por escrito;
  - un ensayo en GitHub, el primero con el trabajo de Linux dividido en dos;
  - `COMMUNITY.md` y `views/about_community.rs` ya dicen beta.25. Si las notas entre pistas no
    salen en esa versión, se cambian los dos.

## 2. La ronda 51: elegir dos o tres con él

- **El primer paso de una partitura de director** (§6p.1, issue #4): varias pistas apiladas en el
  panel Partitura. Diseño primero.
- **Las caras de las demás unidades** (§6o punto 63), en grupos de tres o cuatro, láminas y
  preguntas primero.
- **La memoria al arrancar** (§4b): el motor volvió a crecer 0,85 MB desde la ronda 39; la memoria
  es la fila del marcador que Cantus todavía pierde.
- **El instrumento de orquesta:** espera su escucha del saxofón
  (`F:\projects\cantus-work\listen\winds-w0\calibration-kit\`, unos 25 minutos).

A los usuarios de GitHub no se les dan fechas en público.

## 3. Pendientes chicos

- Medir en una versión *release* el tiempo de cuadro con las tres caras de la ronda 49 abiertas.
- Abrir una de esas caras como plug-in en otro programa (FL Studio).
- `views/inst/tympanum_{cards,strips,stage}.rs` pasan de mil líneas.
- `shoot_arrange48`, `hover-voice`: Monitor no aparece en el encabezado bajo el puntero.
- Dos arreglos del motor sin prueba propia: una tecla MPE hacia un seguidor en Firmus o Pulsus, y el
  sitio reservado en la cola para los controladores recibidos.

## 4. Lo que no se toca

- **Los platillos de Tympanum** (`research/cymbals-model7/next-plan.md`): no los afines con el
  método viejo y no le pidas al dueño que grabe nada.
- **La revancha a ciegas contra FL:** espera las capturas del dueño.
- **Las casillas de `docs/beta-checklist.md`** son del dueño: nunca las marques.
- **Publicar, etiquetar, el repositorio público y master** necesitan su palabra cada vez.

## 5. Cómo se trabaja en esta máquina (lo aprendido en las rondas 47 a 50)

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
- **Disco:** el worktree `C:\projects\daw-r50\desk` ya está unido y puede irse si el dueño lo
  aprueba, y `C:\projects\daw-r50` entero cuando beta.25 haya salido.
