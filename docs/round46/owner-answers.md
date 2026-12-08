# Round 46 — the owner's answers (2026-12-07)

His answers to the page `F:\projects\cantus-work\r46\preguntas.html`, pasted in the chat. They
are kept here word for word, in Spanish, followed by what each one changed.

```text
- I0 · La fila de entrada en el panel y el inspector: Me gusta así — Consideras practico y que usa bien el espacio esto? crees que esto busca la excelencia?
Oye cuantas inserciones se pueden poner en un canal? fl studio 26 admite ilimitados, despues de un punto agregas slots nuevos uno por uno dependiendo los que necesites, tenemos algo asi o es limitado los slots de plugins?
- I1 · El pozo en cada canal (ajuste, apagado por defecto): Me gusta así
- I2 · Una entrada en un canal que solo tiene instrumento: A: pista de audio junto al instrumento
- I3 · El reloj: compensación de retardo por canal: lo que recomiendas — Construirlo ya
- G1 · El nombre de la biblioteca de ritmos: A: Grooves + el feel se llama Swing
- G2 · El panel de Grooves (la maqueta): Me gusta así
- D1 · Golpes agrupados bajo su pieza (la maqueta): Por pieza por defecto, la de hoy como opción
- D2 · Cómo se lee un golpe en una fila plegada: A: marca corta
- D3/D4 · Plegado al abrir y orden de las piezas: lo que recomiendas — Ambas
- D5 · Dónde viven los bloques de la canción: A2: carril bajo la pista (construido)
- D6/D7 · Un clip editado a mano y las secciones con el mismo nombre: lo que recomiendas — Las dos así
- C0 · El panel del riser (la maqueta): Me gusta, título «Crear…»
- C1 · Dónde queda el clip nuevo: A: pista nueva, silenciado
- C10 · Invertir, Parada de cinta y Crecida: ¿qué pasa con el original?: A: empieza silenciado
- C2-C6 · Los ajustes por defecto del riser: Así, y decido por oído en la página
- C7-C9 · Ventana, tecla y nombres: Así
```

## What each answer did

| Item | Answer | In the code |
|---|---|---|
| I0 | As built. He asked whether it is practical and excellent, and how many inserts a strip takes | As built. The answer to his questions and what follows from them are below |
| I1, I2, I3 | As built (A; the per-strip offset) | Nothing to change |
| G1 | A: the library is «Grooves», the clip's timing feel is «Swing» | The feel's strings in `locales/areas/notefx.{en,es}.txt` and its section in both manuals |
| G2 | As built | Nothing to change |
| D1–D7 | The recommended answers, D5 = A2 (as built) | Nothing to change; the constants' comments say they are his |
| C0 | As built, titled «Crear…» | `clip_make.es.txt`: «Crear…», «Crear… riser», «Ajustes de Crear…»; the checklist |
| C1 | A: a new track, muted | As built (`clip_make::NEW_CLIP_MUTED`) |
| C10 | A: a reverse, a tape stop or a reverse swell starts muted | `clip_make::lay_kind` mutes a made clip moved where its selection plays, unmutes it when it moves back before the next section, and leaves the user's choice alone within one place; one undo step. Test: `clip_make_e2e::a_kind_laid_where_the_selection_plays_starts_muted` |
| C2–C9 | As built; the riser's defaults by ear on the listening page | Nothing to change |

## I0: his two questions

**Is the input row practical and excellent?** It works and is compact, but it is not excellent
yet. Four things hold it back, measured on the page's pictures:

- The insert panel shows all ten slots, eight of them empty («Hueco 3» … «Hueco 10»), while
  the input row above them is crowded.
- «Ent 1» does not say which interface or channel it is.
- The pickup toggle (before or after the effects) is an icon with no word.
- The clock reads «5.0 ms» with no label.

**How many inserts?** Ten per strip (`cantus_core::MAX_INSERTS`), fixed. The owner says FL
Studio now takes as many as are needed and adds a slot as the last one fills.

Both answers point the same way. Show the used slots plus one empty slot that grows as it
fills, lift the limit, and let the space this frees go to the input row: the interface's own
channel name, a word on the pickup, and a label on the clock. This is round 47's first front
(`docs/next-session.md`, BACKLOG §6l.F).
