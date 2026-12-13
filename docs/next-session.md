# Prompt para la próxima sesión (ronda 49)

*Escrito el 2026-12-13, al publicar el beta.23. Las rondas 47 y 48 están en master y salieron
juntas como **0.1.0-beta.23** (etiqueta `v0.1.0-beta.23` en cantus-daw, `04f6d06d9`; corrida
48938985503, verde en los tres sistemas). La ronda 48 trajo el diseño aprobado del dueño en
código (mixer, mandos, arreglo, rack de canales, rejilla de batería, cada aspecto anterior como
ajuste) y la probabilidad, repetición, paneo y tono fino de cada nota (ADRs 0184–0189,
esquema 104). Su cuenta: `docs/round48/integration.md`.*

Lee primero `CLAUDE.md`, `docs/STATUS.md` («The next session: what round 48 left»),
`docs/BACKLOG-excellence.md` §6o (puntos 57 y 63) y las memorias `feedback-plugin-personality`,
`feedback-design-first`, `feedback-desk-restraint`, `feedback-configurable-looks` y
`desk-redesign-boards` (cómo se llevó la ronda 48 del diseño al código).

## 1. La ronda 49: cada instrumento y plugin con una cara propia (BACKLOG §6o, punto 63)

El dueño lo pidió el 2026-12-08 y otra vez el 2026-12-11: *«dale más personalidad a cada
instrumento digital y plugin… así como los de FL Studio, FabFilter, que cada instrumento y
plugin se ven super originales y únicos con un diseño distinto»*. La ronda 32 (ADR 0074) ya dio
a cada unidad su piel: colores, material y una pantalla característica. Lo que pide ahora va más
lejos: **cada unidad con su propia composición y sus propios controles, que ninguna comparta
silueta con otra**. FL (Sytrus, Harmor, Gross Beat, Vocodex, Fruity Love Philter, Fruity
Limiter) y la familia de FabFilter son la referencia; Arturia y u-he para los instrumentos.

**Primero diseño, después código** (memoria `feedback-design-first`). Es el mismo proceso que la
ronda 48 siguió con la mesa:

1. **Tres pilotos, muy distintos entre sí:** **Tympanum** (batería modelada), **Fragor** (la
   pedalera) y **Concentus** (el chorus BBD). Antes de dibujar, fotos «antes» de los tres
   (`cargo run -p cantus-ui --example shoot`) en Calma, Noche y Papel.
2. **Dos direcciones por piloto**, dibujadas en Penpot (local, Docker en WSL; si su servidor MCP
   no conecta, pide al dueño que lo arranque). Cada una con su idea de arte (material, color,
   forma del control principal, tipografía de acento, cómo se ve su pantalla viva), en su
   tamaño real, al lado de la unidad de FL o FabFilter equivalente a la misma escala.
3. **Una página HTML local con las preguntas** (memoria `feedback-questions-as-html`): para
   cada piloto, *Hoy / Se implementaría / Recomiendo*, imágenes, radios, mi elección marcada y
   un botón para copiar las respuestas. El dueño elige; nada se programa antes.
4. **Con su aprobación, el código:** cada cara como hoja de estilo de la unidad (`kit::skin`,
   ADR 0074), no pintura suelta; la regla de la familia sigue (unidades etiqueta/valor, nada que
   se encime, redimensionable, teclado y lector de pantalla, el mismo menú de parámetro —
   *Modular…*, aprender MIDI, automatización— en cada control). La cara de antes queda como
   ajuste (memoria `feedback-configurable-looks`). Las versiones CLAP/VST3 exportadas llevan la
   misma cara.
5. **Hecho cuando:** cada piloto está fotografiado en los tres temas a 100 % y 200 %, comparado
   con su lámina aprobada (lo que difiera, a propósito y con motivo), el presupuesto de cuadro
   aguanta con tres editores abiertos, el comprobador de pantallas (ADR 0175) no encuentra nada
   bajo 4.5:1, cortado ni encimado, y hay una prueba de extremo a extremo que abre cada cara por
   donde la abre el usuario.
6. **Después**, el resto de unidades por grupos de tres o cuatro, cada grupo con su página de
   preguntas, mientras quede ronda.

Una ADR para la decisión (el siguiente número libre en `docs/adr/`). Rondas pequeñas: los tres
pilotos primero; la revisión del árbol integrado a mitad de ronda.

## 2. Antes del beta.24: el trabajo de macOS en GitHub

En la corrida etiquetada del beta.23, el trabajo de macOS tardó **338 de los 360 minutos** que
permite GitHub (342 en el ensayo): su suite (~203 min), la imagen de disco (~64) y los plug-ins
(~64) van uno tras otro; Linux tardó 288. Divídelo como se dividió el de Windows (`4fdba1f42`:
pruebas en un trabajo, empaquetado en otro), o reutiliza el resultado del ensayo en la corrida
etiquetada (`docs/RELEASING.md`, «How the suite runs» 1 y 2; BACKLOG §8). Con una prueba en
xtask que sostenga la división, como la de Windows.

## 3. Pendientes chicos de la ronda 48

- **Los nombres en la mezcladora compacta:** cuando el escritorio es bajo, cada canal muestra
  solo su número (como la lámina aprobada; antes el nombre subía por el canal). Recomendado
  mostrar el nombre donde quepa. **Pregunta al dueño antes de cambiarlo.**
- **Las cuerdas graves de la guitarra de nylon** suenan oscuras (BACKLOG §8): después del oído
  del dueño sobre la guitarra actual, nunca antes.
- `docs/round48/integration.md`, *Left*: las filas de Apariencia que no son mosaicos a
  960 × 600 y 200 %, la tecla *Tresillo* que sobresale 8 pt, la herramienta encendida de los
  carriles, los cuerpos de clip de Papel muy juntos (díselo al dueño con una imagen).

## 4. Lo que no se toca

- **Los platillos de Tympanum** (`research/cymbals-model7/next-plan.md`): no los afines con el
  método viejo y no le pidas al dueño que grabe nada.
- **La revancha a ciegas contra FL:** espera las capturas del dueño.
- **Las casillas de `docs/beta-checklist.md`** son del dueño: nunca las marques.
- **Publicar:** la autorización cubrió el beta.23. Un beta.24, una etiqueta, el repositorio
  público o una unión a master necesitan su palabra.

## 5. Cómo se trabaja en esta máquina (lo aprendido en las rondas 47 y 48)

- **Una compilación de cargo a la vez:** `export CANTUS_SLOTS=1; nice -n 15 bash
  tools/build/slot.sh cargo …`, con 2 jobs. La RAM es el límite. Para si quedan menos de 10 GB
  libres en C: o 8 GB en F:.
- **Un `target-dir` por worktree**, nunca compartido (`docs/DEVELOPING.md` §4).
- **La suite completa:** `tools/test/suite-windows.sh` con `SUITE_PER_PACKAGE=1` y
  `CARGO_TARGET_DIR` puesto; Linux con `tools/wsl/guarded.sh` y `CANTUS_PER_PACKAGE=1`. Antes de
  una suite, pregunta a cada sesión viva (L11.6).
- **`cargo fmt --all` falla en Windows** (os error 206): rustfmt archivo por archivo, y el
  chequeo de formato de verdad en WSL.
- **Nunca toques** `F:\projects\video-work`, `F:\projects\daw-r42\integration`, las carpetas
  `listen` y `downloads`, ni los archivos sin seguimiento del dueño en `F:\projects\cantus`.
- **Disco:** los worktrees de las rondas 47 y 48 (`C:\projects\daw-r47\*`,
  `C:\projects\daw-r48\*`, `F:\projects\daw-r47\integration`) ya están unidos a master y pueden
  irse si el dueño lo aprueba. El disco de WSL (150 GB en F:, 88 con datos) lo compacta el dueño.
