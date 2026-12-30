# Una partitura de director

*Cantus 0.1.0-beta.26 · [Read in English](../en/score.md) · volver al [manual](README.md)*

El panel Partitura (*Vista ▸ Partitura*, **Alt+Shift+S**) lee una pista o muchas: las que
elijas, las de una carpeta o las de toda la canción, un pentagrama sobre otro, como las lee un
director. Todos los pentagramas se editan ahí, varios a la vez, y oyes lo que mueves. De qué
está hecha una partitura —cómo se leen las notas, las claves, MusicXML, la impresión— lo cuenta
la [sección del manual sobre la partitura](README.md#la-partitura-notación-musicxml-pdf-e-impresión).

![Una carpeta de cuerdas y un piano como una sola partitura, con su barra encima](../img/score-conductor-es.png)

## Qué muestra

Los cuatro primeros botones de la barra:

- **Pista**: la parte de la pista elegida.
- **Selección**: las pistas elegidas en el arreglo (**Ctrl+clic** en la cabecera de una pista
  la suma). Al elegir otras allí, la partitura cambia al momento.
- **Carpeta**: las pistas de una carpeta, abierta o cerrada. El campo de al lado dice cuál, y
  su menú las tiene todas.
- **Canción**: todas las pistas con notas.

El mismo menú tiene el **orden de las partes**: *el de la canción* (el del arreglo, de arriba
abajo) o *el de una orquesta* (maderas, metales, percusión, teclados, voces, cuerdas, según
cómo se llamen las pistas; las que no se reconocen van al final). Las vecinas de una misma
sección llevan un corchete, *Violines I* y *II* uno más pequeño para ellos, y desde el segundo
sistema los nombres son cortos: *Vln. I*, *Fl.*

Las pistas sin notas no ocupan pentagrama. **Las baterías se quedan fuera**, y el menú dice
cuántas: una batería se escribe en un pentagrama de percusión, que Cantus todavía no dibuja. Se
sigue oyendo, y el MusicXML de la canción la sigue llevando.

Lo que muestra el panel y el orden se guardan con la canción.

## Una parte

El campo **Parte** abre cómo se escribe una parte: su clave, uno o dos pentagramas, dónde se
dividen las manos, la altura escrita de un instrumento transpositor, el ritmo en que se lee, su
nombre en la página y si sus dinámicas se escriben a partir de la velocidad de las notas. Cada
cambio es un paso del historial. La parte es la de la pista elegida; elige otra en la lista
bajo los ajustes, o **haz clic en su nombre en el margen**, junto al color de su pista.

![El panel Parte sobre la partitura](../img/score-part-es.png)

## Ligaduras, arcos y dinámicas

Lo que pones en el carril **Técnicas** del piano roll está en la página: las notas en *Legato*
se unen con una ligadura que acaba en la nota a la que llega la frase; las direcciones de arco
y de púa, *pizz.* y *arco*, el staccato, los acentos, los armónicos y las demás tienen su signo,
y las dinámicas salen de las velocidades. Cambia el carril y la página lo sigue. Las notas que
suenan a la vez con duraciones distintas se escriben como voces separadas en el pentagrama, con
las plicas hacia arriba y hacia abajo.

## Editar en varios pentagramas

- **Haz clic** en una nota para elegirla; **Mayús+clic** suma o quita una.
- **Arrastra desde el blanco** para dibujar un recuadro: elige todas las notas que toca, en los
  pentagramas a los que llegue. El extremo derecho de la barra las cuenta. Con Mayús se conserva
  lo elegido; al pasar el borde, la página se desplaza.
- **Arrastra una nota elegida** hacia arriba o hacia abajo y todas van con ella, los mismos
  semitonos. Las oyes en cada paso, las cabezas pálidas muestran dónde estaban y una etiqueta
  dice cuánto se han movido. **Esc** las devuelve.
- Con la partitura como lo último pulsado, **Arriba** / **Abajo** las mueven un grado de la
  tonalidad, **Ctrl+Arriba** / **Ctrl+Abajo** una octava, **Izquierda** / **Derecha** por la
  rejilla; **Supr**, **Ctrl+D** (duplicar) y **Q** (cuantizar) también toman todos los
  pentagramas.

Cada una de estas cosas es un solo paso del historial para todas las pistas. Si una nota no
puede seguir —más allá de la más aguda o la más grave—, no se mueve ninguna. **Cortar** y
**Copiar** toman las notas de un solo clip, y lo dicen cuando las elegidas están en varios.

## Leer

- **Seguir** mantiene a la vista el cursor de reproducción mientras suena la canción.
- **Tamaño**: **−** y **+**, o **Ctrl** y la rueda; un clic en el porcentaje vuelve al 100 %.
- Cuando el principio de un sistema alto queda fuera de la vista, una franja sobre los
  pentagramas numera sus compases.
- En un panel estrecho la barra va cediendo: primero la cuenta, luego el nombre del panel y la
  palabra *Tamaño*; después las cuatro opciones pasan al menú de la fuente, y **Seguir** y
  **Exportar** al menú **⋯**.

Dibujar una orquesta lleva un momento. Cantus nunca lo espera: la última página se queda hasta
que la nueva está lista, y la primera vez ves los nombres de las partes y sus pentagramas vacíos.

## Fuera de Cantus

**Exportar** escribe lo que muestra el panel como MusicXML, como PDF (A4 o Carta) o en la
impresora. *Archivo ▸ Importar MusicXML…* trae una partitura, cada parte en su propia pista.

## Lo que todavía no hace

Reguladores y palabras de expresión escritas por ti (*cresc.*, *dolce*), elegir a mano la voz de
una nota, letra de canto, cifrado de acordes, un pentagrama de percusión, ocultar los
pentagramas que callan en todo un sistema y un PDF aparte para la parte de cada músico.
