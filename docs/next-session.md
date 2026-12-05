# Prompt para la próxima sesión (ronda 45)

*Escrito el 2026-12-05 al cerrar la ronda 44 y publicar el beta.20. La ronda 44 trajo:*

- *los números de la barra superior en cristal LCD, con tres caras;*
- *las herramientas del arreglo como iconos de línea, Violet Night y Ultraviolet Paper;*
- *el candidato 19 de Chorda (el piano suave se oscurece como uno de verdad);*
- *la corrección de los ajustes que las miniaturas del selector pisaban desde el beta.18.*

*El dueño delega las decisiones con el criterio de la excelencia
(`decision-owner-delegates-excellence`). Copia el bloque de abajo tal cual en una sesión nueva de
Claude Code abierta en `F:\projects\cantus`.*

---

Lee primero:

- `CLAUDE.md`, con sus reglas, y `docs/MODELLING.md` antes de modelar o juzgar un instrumento;
- `docs/STATUS.md`: la cabecera, «The next session: what round 44 left» y la sección de la
  ronda 44;
- `docs/round44/integration.md` (los merges, la falla de los ajustes y el disco) y
  `docs/round44/polish.md`, sobre todo «Moved to round 45»;
- `docs/RELEASING.md` (L1–L12) antes de cualquier release;
- la memoria: round-44-polish, decision-beta20-then-r45, feedback-no-quarantine-without-cause,
  machine-f-drive-build-quirks, feedback-work-standards-r36, feedback-no-leftovers,
  feedback-review-cost, feedback-release-lessons.

Busca la excelencia (Colosenses 3:23). Escríbeme en español.

## 1. El beta.20 ya está publicado

Mira la cabecera de `docs/STATUS.md`: la etiqueta, el release y el master público. Quedan
dos cosas del dueño, las dos en `docs/beta-checklist.md`:

- la actualización dentro de la app en Windows, beta.18 → beta.19 y beta.19 → beta.20;
- en el Mac prestado, que la apariencia elegida siga ahí tras reiniciar. La causa ya se
  encontró y se corrigió; falta verlo en un Mac de verdad.

## 2. La ronda 45: tres frentes, en este orden (el dueño, 2026-12-04)

1. **El piano roll que se adapta a cada instrumento** (`decision-round43-piano-roll-first`).
   Lleva dos rondas esperando; va primero.
2. **Tympanum:**
   - primero un golden del modelo 7, con su `DSP_VERSION`, antes de seguir afinándolo;
   - luego los platillos golpeados (`research/cymbals-model7/design`), con las reglas de
     `docs/MODELLING.md`.
3. **El pulido que quedó** (`docs/round44/polish.md`, «Moved to round 45», puntos 1–8):
   - unidad por unidad, cada pantalla propia contra las mismas reglas;
   - luego una revisión por familia.
   - El punto 8, la revancha a ciegas contra FL, ya tiene las capturas del dueño en
     `C:\Users\luis1\Downloads\fl_fotos\`. Estúdialas primero (BACKLOG §6l.G, punto 44):
     - nunca las metas al repositorio;
     - maqueta en Python y pide el visto bueno del dueño antes de cambiar nada visual.
   - El punto 9 ya se hizo en la integración (`8f86ebb60`).

**Deudas pequeñas, de pasada:**

- un candado para todas las pruebas que instalan un tema (hoy una prueba lo esquiva
  midiendo otra vez);
- la luz alrededor de los knobs del mixer se ve borrosa solo en los temas claros (BACKLOG
  §6l.G, punto 45). Haz una maqueta y pide el visto bueno del dueño antes.
- Tabula (BACKLOG §6l.G, punto 46):
  - quitar un pedal con clic derecho, arrastrándolo fuera o con una ✕;
  - los cinco circuitos de Fragor en el estante «Guitarra y amplificador».

**Si un frente acaba pronto:** el pozo de entrada de cada canal del mixer (BACKLOG §6l.F,
punto 43, con el panel de FL que mandó el dueño):
- el menú de entradas agrupado por driver, estéreo y mono;
- la toma pre o post efectos;
- la compensación del retardo.

Si no cabe, abre la ronda 46.

## 3. El disco y la máquina

- Otras sesiones comparten la máquina (fabrum, ventia):
  - antes de una suite, pregunta a **todas** (L11.6) y espera su respuesta;
  - una suite de Windows de todo el proyecto ocupa unos 85 GB; córrela paquete por paquete
    (`SUITE_PER_PACKAGE=1`, y `SUITE_FROM=<paquete>` para retomarla).
- La imagen de WSL vive en `F:\wsl` y nunca encoge.
- Antes de cada suite:
  - `df -h /c /f`;
  - borrar los ejecutables de prueba viejos dentro de WSL;
  - un vigilante que detenga solo su propio árbol (L11).
- `tools/wsl/check.sh clippy` ya corre `cargo fmt --all -- --check` primero. En Windows
  `cargo fmt --all` no corre (os error 206): usa `rustfmt --edition 2021 <archivos>`.
- Una falla intermitente se persigue el mismo día (L12): ninguna cuarentena con la causa
  desconocida.
- Las carpetas viejas se limpiaron el 2026-12-05 (STATUS, «what round 44 left», punto 4).
  Siguen sin tocarse:
  - `F:\projects\video-work`, que es del video y los shorts;
  - `F:\projects\daw-r42\integration`, el worktree vivo de los shorts;
  - las carpetas `listen` y `downloads`, con material de escucha y referencias.
