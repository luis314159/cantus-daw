# Prompt para la próxima sesión (ronda 47)

*Escrito el 2026-12-09, al publicar el beta.22. La ronda 46 está en master y salió como
**0.1.0-beta.22** (etiqueta `v0.1.0-beta.22` en cantus-daw, `098bb730`), con las respuestas del
dueño aplicadas. La ronda 47 ya empezó en la sesión cantus-33 (`r47/integration`): este prompt
es para quien la retome. La ronda 46 trajo:*

- *el pozo de entrada del mixer: la entrada en el inspector, un menú agrupado, el pozo en cada
  canal como ajuste, la toma antes o después de los efectos y un desfase de ±100 ms por canal,
  probado con drivers reales (WASAPI y ASIO por FlexASIO);*
- *una biblioteca propia de 448 grooves de batería en 25 estilos (CC0), el panel Grooves y los
  grooves guardados;*
- *la batería por pieza y por secciones: bloques de canción con Variar y Fill cada 4/8;*
- *Clip de la selección y Crear… riser, con seis generadores que recuerdan su fuente.*

*El dueño delega las decisiones con el criterio de la excelencia
(`decision-owner-delegates-excellence`). Copia el bloque de abajo tal cual en una sesión nueva de
Claude Code abierta en `F:\projects\cantus`.*

---

Lee primero:

- `CLAUDE.md`, con sus reglas, y `docs/MODELLING.md` antes de modelar o juzgar un instrumento;
- `docs/STATUS.md`: la cabecera, «The next session: what round 46 left» y la sección de la
  ronda 46;
- `docs/round46/integration.md` (quién hizo qué, la revisión de media ronda, los drivers
  reales, las suites y el disco) y los informes de los constructores en `docs/round46/`;
- `docs/RELEASING.md` (L1–L12) antes de cualquier release;
- la memoria: round-46, feedback-questions-as-html, feedback-configurable-looks,
  decision-cymbals-new-plan, feedback-no-quarantine-without-cause,
  machine-f-drive-build-quirks, feedback-work-standards-r36, feedback-no-leftovers,
  feedback-review-cost.

Busca la excelencia (Colosenses 3:23). Escríbeme en español.

## 1. Primero: lo que dejó el beta.22

- **Las respuestas del dueño** a la página de la ronda 46 ya están en master
  (`docs/round46/owner-answers.md`): «Grooves» para la biblioteca y «Swing» para el feel, el
  título «Crear…», y los clips creados donde suena la selección empiezan silenciados.
- **Sus pruebas** están en `docs/beta-checklist.md`: las cuatro secciones *Ronda 46* y la
  actualización dentro de la app de beta.21 a beta.22 (L9). Son suyas; no las marques tú.
- **La autorización para publicar** cubrió el beta.22, no los siguientes. No toques master,
  etiquetas ni el repositorio público sin que el dueño lo pida.
- El submenú *Ver ▸ Paneles ▸* de la barra de macOS compiló por primera vez en el ensayo del
  beta.22; nadie lo ha abierto en una Mac real.
- **Para el próximo release:** en el beta.22, el trabajo de macOS tardó 327 de los 360 minutos
  que permite GitHub, y el de Linux 280. Parte también sus suites, como ya se partió la de
  Windows (`test` y `test-ui`), o reutiliza el resultado del ensayo en la corrida etiquetada
  (`docs/RELEASING.md`, «How the suite runs» 1 y 2).

## 2. La ronda 47: tres frentes, en este orden

1. **Tantas inserciones como necesite un canal** (BACKLOG §6l, punto 56). El dueño preguntó
   cuántas admite un canal: hoy son 10 fijas (`MAX_INSERTS`), y FL añade huecos según se
   llenan. Muestra los huecos usados más uno vacío que crece, sin límite fijo en el modelo.
   Usa el espacio que se libera en la fila de entrada: el nombre del canal de la interfaz, una
   palabra en la toma (antes o después de los efectos) y una etiqueta en el reloj. El dueño
   preguntó si esa fila «busca la excelencia»: todavía no, por esas cuatro cosas.
2. **El grabador en el canal** (BACKLOG §6m, punto 48): un efecto que graba lo que llega a su
   ranura y deja pasar el sonido intacto (prueba nula al bit), siempre escuchando los últimos
   minutos, con su forma de onda, recorte, normalizar y un *Crear…* del punto 47.
3. **Las herramientas del baterista** (BACKLOG §6n, punto 52): flam, drag, roll y ruff como
   técnicas del perfil de batería, repetición de nota, humanizar y swing por fila, y un carril
   de apertura del hi-hat. Maqueta primero lo que se vea y espera el visto bueno del dueño.

Y algo pequeño que dejó la ronda 46: **la entrada y el desfase por MCP**. `set_track` cambia
ganancia, paneo, mute y solo, pero no la entrada de un canal ni su desfase.

Los puntos 53 y 54 (Tap2Find, el baterista que acompaña) quedan para después.

**No toques en esta ronda:**

- **Los platillos de Tympanum.** Siguen el plan de `research/cymbals-model7/next-plan.md`
  (memoria `decision-cymbals-new-plan`). No los afines con el método viejo y no le pidas al
  dueño que grabe nada.
- **La revancha a ciegas contra FL** (pulido, punto 8). Espera las capturas del dueño a una
  escala conocida.

**Cómo trabajar con el dueño:**

- Sus preguntas y preferencias van en una página HTML local con imágenes nítidas, dibujadas
  grandes y nunca ampliadas. Cada pregunta dice «Hoy», «Se implementaría» y «Recomiendo», y la
  página termina con un botón que copia sus respuestas.
- No le preguntes de Tympanum en esas páginas.

## 3. El disco y la máquina

- Otras sesiones comparten la máquina (fabrum, ventia y otras de Cantus):
  - antes de una suite, pregunta a **todas** (L11.6) y espera su respuesta;
  - corre la suite de Windows paquete por paquete (`SUITE_PER_PACKAGE=1`, y cantus-ui por
    lotes); en la ronda 46 tardó unas 2 h 10 min en C:.
- Pon los `target/` de los constructores en C: con `target-dir` en su `.cargo/config.toml`
  sin versionar, y bórralos al mergear.
- Antes de cada suite:
  - `df -h /c /f`;
  - borra solo los **ejecutables** de prueba viejos dentro de WSL
    (`find ~/cantus-ci/target/debug/deps -maxdepth 1 -type f -executable -delete`). Un patrón
    por nombre borra también los `.rlib` y obliga a compilar todo de nuevo.
- `tools/wsl/guarded.sh <rama> clippy` corre `fmt --check` primero. En Windows `cargo fmt
  --all` no corre (os error 206): pasa `rustfmt --edition 2021 --check` por **todos** los
  archivos `.rs` que la ronda añadió o cambió (`git diff --name-only --diff-filter=AM
  <base>..HEAD -- '*.rs'`), los `lib.rs` incluidos. En la ronda 46 los merges dejaron tres
  `lib.rs` desordenados.
- Una falla intermitente se persigue el mismo día (L12): ninguna cuarentena con la causa
  desconocida.
- No se tocan:
  - `F:\projects\video-work`. El dueño: «No borres los videos! aun no los subo».
  - `F:\projects\daw-r42\integration`;
  - las carpetas `listen` y `downloads`.
- La ronda 46 ya está en master: sus constructores no tienen worktree. Del integrador quedan
  `F:\projects\daw-r46\integration` y su `targets/`; bórralos cuando la ronda 47 tenga su
  propio worktree de integración. Las carpetas `downloads` se conservan.
- Empieza la ronda 47 desde master (`git worktree add -b r47/contract ../daw-r47/integration
  master`), no desde `r46/integration`.
