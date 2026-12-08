# Prompt para la próxima sesión (ronda 46)

*Escrito el 2026-12-06 al cerrar la ronda 45. A petición del dueño («Publica el beta.21 y
luego sigue con la ronda 46»), la ronda está en master y sale como **0.1.0-beta.21**. La ronda
45 trajo:*

- *el piano roll que se adapta a cada instrumento: técnicas por nota, guitarra y violín
  afinados contra grabaciones, tablatura, la rejilla de batería, marcas en la partitura,
  MusicXML y el pentagrama de tablatura con ritmo;*
- *el golden del modelo 7 de Tympanum;*
- *las pantallas de las unidades revisadas a 0 hallazgos;*
- *los aspectos del estudio de FL como ajustes, cada uno con su vista previa.*

*Los platillos volvieron a las tablas grabadas: el dueño distinguió el ride modelado en
todas las pruebas a ciegas.*

*El dueño delega las decisiones con el criterio de la excelencia
(`decision-owner-delegates-excellence`). Copia el bloque de abajo tal cual en una sesión nueva de
Claude Code abierta en `F:\projects\cantus`.*

---

Lee primero:

- `CLAUDE.md`, con sus reglas, y `docs/MODELLING.md` antes de modelar o juzgar un instrumento;
- `docs/STATUS.md`: la cabecera, «The next session: what round 45 left» y la sección de la
  ronda 45;
- `docs/round45/integration.md` (quién hizo qué, las dos revisiones, las suites y el disco),
  `fl-answers.md`, `owner-answers-2.md` y `owner-answers-3.md`;
- `docs/RELEASING.md` (L1–L12) antes de cualquier release;
- la memoria: round-45, feedback-questions-as-html, feedback-configurable-looks,
  decision-cymbals-new-plan, feedback-no-quarantine-without-cause,
  machine-f-drive-build-quirks, feedback-work-standards-r36, feedback-no-leftovers,
  feedback-review-cost.

Busca la excelencia (Colosenses 3:23). Escríbeme en español.

## 1. Primero: el beta.21

Mira la cabecera de `docs/STATUS.md`: la etiqueta, el release y el master público.

- **Si el release quedó a medias** (un ensayo o la corrida de la etiqueta en rojo): sigue
  `docs/RELEASING.md` (L7: lee todas las fallas, una sola corrección, otro ensayo) y termínalo
  antes de empezar la ronda. La autorización del dueño cubre este beta.21, no los siguientes
  (memoria `decision-r45-publish-beta21`).
- **Si ya salió:** la ronda 46 parte del master privado. No toques master, etiquetas ni el
  repositorio público sin que el dueño lo pida.

Las pruebas del dueño están en `docs/beta-checklist.md`, en *Ronda 45*. Si ya mandó
respuestas sobre el piano roll, atiéndelas antes que todo lo demás. El dueño insistió: «el
piano roll dinámico necesita una calidad excelente».

## 2. La ronda 46: tres frentes, en este orden

1. **El pozo de entrada del mixer** (BACKLOG §6l.F, punto 43). Las respuestas del dueño están
   en `fl-answers.md`, puntos 1 y 10:
   - la entrada siempre está en el inspector del canal elegido;
   - el pozo en cada canal es un ajuste, apagado por defecto;
   - la toma puede ser pre o post efectos, con pre por defecto.

   El menú agrupa las entradas por driver, en estéreo y en mono, y compensa el retardo. Usa la
   ADR 0176 y el esquema 97, que quedaron libres. Pruébalo con un driver real en dúplex, ASIO y
   WASAPI, y anota en `beta-checklist.md` lo que solo el dueño puede comprobar.
2. **Programar batería mejor que Superior Drummer**, primera parte (BACKLOG §6n, puntos
   49–51 y 55):
   - una biblioteca de grooves propia, CC0 y gratis para siempre;
   - guardar un groove;
   - bloques de canción con *Variar* y *Fill cada 4/8 compases*;
   - las articulaciones agrupadas bajo su pieza. Para esto, maqueta primero y espera el visto
     bueno del dueño.

   Los puntos 52–54 quedan para después: las herramientas del baterista, Tap2Find y el
   baterista que acompaña.
3. **Un clip desde una selección** (BACKLOG §6m, punto 47), con *Make… riser*. El grabador en
   el canal (punto 48) entra solo si un frente acaba pronto.

**No toques en esta ronda:**

- **Los platillos de Tympanum.** Siguen el plan de `research/cymbals-model7/next-plan.md`
  (memoria `decision-cymbals-new-plan`): un juez perceptual calibrado con las respuestas del
  dueño, análisis por síntesis y una placa de von Kármán precalculada. No los afines con el
  método viejo y no le pidas al dueño que grabe nada.
- **La revancha a ciegas contra FL** (pulido, punto 8). Espera las capturas del dueño a una
  escala conocida.

**Cómo trabajar con el dueño:**

- Sus preguntas y preferencias van en una página HTML local con imágenes nítidas, dibujadas
  grandes y nunca ampliadas. Cada pregunta dice «Hoy», «Se implementaría» y «Recomiendo», y la
  página termina con un botón que copia sus respuestas.
- No le preguntes de Tympanum en esas páginas.
- Si varios aspectos se ven bien, cada uno es un ajuste: su elección queda por defecto y el
  original se conserva.

## 3. El disco y la máquina

- Otras sesiones comparten la máquina (fabrum, ventia):
  - antes de una suite, pregunta a **todas** (L11.6) y espera su respuesta;
  - corre la suite de Windows paquete por paquete (`SUITE_PER_PACKAGE=1`, y cantus-ui por
    lotes con `tools/test/ui-batches.sh`).
- Pon los `target/` de los constructores en C: con `target-dir` en su `.cargo/config.toml`
  sin versionar, y bórralos al mergear. F: se llenó dos veces en la ronda 45.
- Los scripts de los constructores llevan guardas (`find` que devuelve −1, salida limitada) y
  se prefiere el Edit. En la ronda 45, un `python -` sin salida tomó 25 GB de memoria.
- Antes de cada suite:
  - `df -h /c /f`;
  - borrar los ejecutables de prueba viejos dentro de WSL; su target llegó a 73 GB.
- `tools/wsl/guarded.sh <rama> clippy` corre `fmt --check` primero. En la ronda 45 encontró
  cuatro archivos que los merges dejaron sin formato. En Windows `cargo fmt --all` no corre
  (os error 206): pasa `rustfmt --edition 2021 --check` por cada archivo que tocaste.
- Una falla intermitente se persigue el mismo día (L12): ninguna cuarentena con la causa
  desconocida.
- No se tocan:
  - `F:\projects\video-work`. El dueño: «No borres los videos! aun no los subo».
  - `F:\projects\daw-r42\integration`;
  - las carpetas `listen` y `downloads`.
- Los worktrees de `F:\projects\daw-r45` se borran solo cuando master ya tenga la ronda.
