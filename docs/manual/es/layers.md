# Capas: las notas de una pista en varios instrumentos

*Cantus 0.1.0-beta.25 · [Read in English](../en/layers.md) · volver al [manual](README.md)*

Una pista puede tocar **las notas de otra pista** con su propio instrumento. Escribe o toca una
parte una vez y óyela a la vez en un piano, unas cuerdas y un pad; cambia una nota y cambia en
todas las capas. También sirve al revés: que un plug-in que genera notas (un arpegiador, un
secuenciador) toque uno de los instrumentos de Cantus.

## Añadir una capa

Clic derecho en la pista ▸ **Añadir una capa…** y elige un instrumento. Cantus crea debajo una
pista que ya toma sus notas, con su color, su nivel y su canal en la mesa. Es un solo paso de
deshacer.

Para usar una pista que ya tienes, selecciónala y elige la pista de la parte en el inspector,
bajo su instrumento: **Notas de**. **Esta pista** le devuelve las suyas. Una pista que haría un
bucle (ya toma sus notas de esta) sale apagada y dice de quién las toma.

Una nota azul en la cabecera de la pista dice de quién toma las notas. Haz clic en ella para
elegir otra.

## Qué toma

- **Toma**: en qué punto de la otra pista:
  - **Antes de sus efectos**: las notas tal como están escritas o se tocan.
  - **Tras sus efectos**: lo que toca su instrumento: los pasos de un arpegio, las notas de un
    acorde.
  - **Las que genera su plug-in**: las notas que envía un plug-in CLAP o VST3 de esa pista.
    Aparece cuando el instrumento de la pista es un plug-in.
- **Transponer**: hasta 48 semitonos arriba o abajo. Una nota que se sale del teclado no suena.

Las notas de la otra pista **se suman** a las propias: puedes añadir a una capa lo que solo toca
ella. Pasan por los efectos de notas de la capa. El pedal, las ruedas, la presión y la expresión
por nota van con ellas.

## Silenciar, solo y la mesa

Silenciar calla un instrumento, no sus notas: **una pista silenciada sigue alimentando sus
capas**, así que una pista puede estar solo para dar las notas. Cada capa tiene su canal; para
moverlas juntas, envíalas a un mismo bus.

## Hacer suyas las notas

- **Grabar.** Arma la capa y graba: guarda las notas que oye y, desde entonces, toca solo esas.
  Es la forma de conservar lo que genera un plug-in y lo que tocan los clips de sesión. En un
  bucle, cada vuelta es una toma con todas sus notas.
- **Escribir las notas que recibe**, en el menú de la pista, hace lo mismo al instante, sin
  reproducir, con lo que suena en el arreglo.

En ambos casos la pista deja de tomar las notas de la otra, para que ninguna suene dos veces.
Deshacer lo devuelve todo en un paso.

## Conviene saber

- Un archivo MIDI exportado como suena, y un DAWproject, llevan escritas las notas de la capa.
- Congelar una capa congela también las notas que toma: para editar la parte, descongela antes
  la capa.
- Pasar a audio una capa, o un canal con capas, escribe antes las notas en ellas.
- Una pista de audio no tiene notas, y no se ofrece.
