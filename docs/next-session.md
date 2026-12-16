# Prompt para la próxima sesión (ronda 50)

*Escrito el 2026-12-16, al cerrar la ronda 49. La ronda 49 está en master y publicada como
**0.1.0-beta.24** (Windows, Linux y macOS). Trajo una cara propia a Concentus, Fragor y Tympanum
(ADR 0190). Su cuenta: `docs/round49/integration.md`.*

Lee primero `CLAUDE.md`, `docs/STATUS.md` («The next session: what round 49 left»),
`docs/BACKLOG-excellence.md` §6p y §6o (punto 63), y las memorias `round-49`,
`feedback-design-first` y `decision-orchestra-order`.

## 1. Antes de la próxima versión

- **Dos bibliotecas con fallos de seguridad publicados** (`cargo audit`, el trabajo *Supply chain*
  de GitHub, está en rojo): `heapless` 0.8.0, que llega por `flacenc` (arreglado en 0.9.4), y
  `rustix` 1.1.4 (arreglado en 1.1.6).
- **Dividir el trabajo de Linux en GitHub:** tarda 296 de los 360 minutos. El de macOS ya se
  dividió (235 y 155).
- **El manual de la web es de la ronda 41:** `web/build-manual.ps1` y las entradas nuevas en
  `web/src/pages/learn.rs` (Arcus, grooves y afinación).
- Si el dueño trae las listas de Search Console (404 y redirecciones), las reglas van en
  `web/src/static_pages.rs`. *Always Use HTTPS* en Cloudflare lo activa él.

## 2. La ronda 50: elegir dos o tres con él

- **MIDI de una pista a otra** (BACKLOG §6p.2; lo pidió kurotansan): diseño primero. Con su
  deshacer, congelado y control de bucles.
- **El primer paso de una partitura de director** (§6p.1, issue #4): varias pistas apiladas en el
  panel Partitura.
- **El instrumento de orquesta:** espera su escucha del saxofón
  (`F:\projects\cantus-work\listen\winds-w0\calibration-kit\`, unos 25 minutos).
- **La interfaz que se detiene** (§6p.3), **Monitor en el canal del mezclador** (§6p.4) y **la
  comunidad en *Acerca de*** (§6p.5): chicos, caben al lado de una de las anteriores.
- **Las caras de las demás unidades** (§6o punto 63), en grupos de tres o cuatro, láminas y
  preguntas primero.

A los usuarios de GitHub no se les dan fechas en público.

## 3. Pendientes chicos de la ronda 49

- Medir en una versión *release* el tiempo de cuadro con las tres caras abiertas a la vez.
- Abrir una cara nueva como plug-in en otro programa (FL Studio).
- Una letra que falta en la tipografía (aviso en el registro del dueño, 2026-12-14 04:04Z).
- Tres archivos de Tympanum pasan de mil líneas.

## 4. Lo que no se toca

- **Los platillos de Tympanum** (`research/cymbals-model7/next-plan.md`): no los afines con el
  método viejo y no le pidas al dueño que grabe nada.
- **La revancha a ciegas contra FL:** espera las capturas del dueño.
- **Las casillas de `docs/beta-checklist.md`** son del dueño: nunca las marques.
- **Publicar, etiquetar, el repositorio público y master** necesitan su palabra cada vez.

## 5. Cómo se trabaja en esta máquina (lo aprendido en las rondas 47 a 49)

- **Una compilación de cargo a la vez:** `export CANTUS_SLOTS=1; nice -n 15 bash
  tools/build/slot.sh cargo …`, con 2 jobs. La RAM es el límite. Para si quedan menos de 10 GB
  libres en C: o 8 GB en F:.
- **Un `target-dir` por worktree**, nunca compartido (`docs/DEVELOPING.md` §4).
- **La suite completa:** `tools/test/suite-windows.sh` con `SUITE_PER_PACKAGE=1` (cantus-ui
  sola: `tools/test/ui-batches.sh`; nunca `cargo test -p cantus-ui` entera, llena C:) y
  `CARGO_TARGET_DIR` puesto; Linux con `tools/wsl/guarded.sh` y `CANTUS_PER_PACKAGE=1`. Antes de
  una suite, pregunta a cada sesión viva (L11.6).
- **`cargo fmt --all` falla en Windows** (os error 206): rustfmt archivo por archivo, y el
  chequeo de formato de verdad en WSL.
- **Nunca toques** `F:\projects\video-work`, `F:\projects\daw-r42\integration`, las carpetas
  `listen` y `downloads`, ni los archivos sin seguimiento del dueño en `F:\projects\cantus`.
- **Disco:** los worktrees de las rondas 47 y 48 (`C:\projects\daw-r47\*`,
  `C:\projects\daw-r48\*`, `F:\projects\daw-r47\integration`) ya están unidos a master y pueden
  irse si el dueño lo aprueba. El disco de WSL (150 GB en F:, 88 con datos) lo compacta el dueño.
