# Prompt para la próxima sesión (ronda 44)

*Escrito el 2026-12-02 al cerrar la ronda 43. La ronda 43 trajo:*

- *Arcus en el selector, con dos canciones, en reposo y a su nivel;*
- *la imagen serena de pulido;*
- *los tambores golpeados de Tympanum como opción experimental;*
- *los shorts.*

*El dueño delega las decisiones con el criterio de la excelencia
(`decision-owner-delegates-excellence`). Copia el bloque de abajo tal cual en una sesión nueva de
Claude Code abierta en `F:\projects\cantus`.*

---

Lee primero:

- `CLAUDE.md`, con sus reglas, y `docs/MODELLING.md` antes de modelar o juzgar un instrumento;
- `docs/STATUS.md`: la cabecera, «The next session: what round 43 left» y la sección de la
  ronda 43;
- `docs/round43/integration.md`, con los merges, los puntos de control y el disco, y los
  informes `polish.md`, `tympanum.md`, `arcus-ship.md` y `arcus-fix.md`;
- `docs/RELEASING.md` (L1–L11) antes de cualquier release;
- la memoria: round-43-integration, decision-arcus-in-next-release, reference-shorts-machinery,
  machine-f-drive-build-quirks, feedback-work-standards-r36, feedback-no-leftovers,
  feedback-review-cost, feedback-release-lessons.

Busca la excelencia (Colosenses 3:23). Escríbeme en español.

## 1. El beta.19 ya está publicado (2026-12-03)

Se publicaron la etiqueta `v0.1.0-beta.19` (público `8f7559d3`), el release con sus 143
archivos, el master público y cantusdaw.com. Todas las ejecuciones salieron verdes a la primera:

- el ensayo, 46986649300;
- el release, 47033757938.

Falta una sola cosa y es del dueño: probar la actualización dentro de la app beta.18 → beta.19
en Windows (`docs/beta-checklist.md`). Es la primera que puede funcionar.

## 2. Lo que espera el oído del dueño

- **Arcus:** los resultados del ABX (los kits están en `C:\projects\daw-r43\listen\partes\`, y
  se leen con `tools/listening/abx_read.py`). También «Arcus en reposo y a su nivel» en la
  lista beta: los presets de contrabajo con arco quedan unos 4 LU por encima del chelo.
- **Tympanum:** sus dos páginas de escucha pendientes.

## 3. La ronda 44: dos o tres frentes, no cinco

- **Lo que la ronda 43 no alcanzó:**
  - el piano roll que se adapta a cada instrumento (decisión
    `decision-round43-piano-roll-first`);
  - las secciones de Arcus (`decision-arcus-sections`).
- **Tympanum:**
  - primero un golden del modelo 7, con su `DSP_VERSION`, antes de seguir afinándolo;
  - luego los platillos golpeados (`research/cymbals-model7/design`).
- **Deudas pequeñas:**
  - un candado para todas las pruebas que instalan un tema (hoy una prueba lo esquiva
    midiendo otra vez);
  - las celdas de Multiband, Latitudo y Culmen de la lista de pulido.

## 4. El disco y la máquina

- Una suite de Windows de todo el proyecto ocupa unos 85 GB.
- La imagen de WSL vive en `F:\wsl` y nunca encoge.
- Antes de cada suite: `df -h /c /f`, un target limpio, borrar los ejecutables de prueba viejos
  dentro de WSL y un vigilante que detenga solo su propio árbol (L11).
- Las mediciones de tiempo, en una ventana tranquila: pide antes a las demás sesiones que paren.
