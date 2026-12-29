# Halitus, el saxofón

*Cantus 0.1.0-beta.26 · [Read in English](../en/halitus.md) · volver al [manual](README.md)*

Halitus es un saxofón alto y un tenor que **se tocan, no se reproducen**: no lleva ninguna
grabación ni hay nada que descargar. Una caña bate contra su boquilla, la columna de aire de la
digitación que tocas le responde, y el sonido sale por los agujeros abiertos y la campana. Un
intérprete modelado sopla, ataca con la lengua y mueve el labio.

Su nombre es el latín de aliento (HA-li-tus).

**Añádelo** desde el selector de dispositivos (el **+** sobre las cabeceras de pista, *Otros
instrumentos*). Un Halitus nuevo es un alto sencillo que liga las notas que solapas.

## Tocarlo

- **Una nota a la vez**, como en un saxofón real. De un acorde suena solo la última nota.
- **Solapa dos notas** y la segunda se **liga**: se mueven los dedos y el aire sigue. **Deja un
  hueco** y la lengua la ataca de nuevo. *Notas solapadas: Picadas* ataca cada nota con la
  lengua, solapada o no.
- **La velocidad** fija la fuerza del soplo, de pianísimo a fortísimo. Cambia el color además
  del nivel: un saxofón fuerte es más brillante.
- **Con un controlador de soplo**, elige *Dinámica desde: Soplo* (CC2) y una nota sostenida
  crece y baja según soplas. *Expresión* hace lo mismo desde CC11. Mientras una de las dos está
  elegida, la velocidad ya no fija la dinámica: **si el instrumento parece clavado en un nivel,
  mira ahí primero**.
- **El pedal de sostenido no sostiene notas.** Un saxofón no lo tiene.
- **La rueda de tono** mueve la afinación según el *Rango de inflexión* (2 semitonos si no lo
  cambias).
- **El registro** es el del propio instrumento: **de Re♭3 a La♭5** en el alto y **de La♭2 a
  Mi♭5** en el tenor, tal como suenan (Do4 es el do central). Una nota fuera de él se mueve por
  octavas hasta que cabe, y el editor lo dice.

Escribes y tocas las notas **como suenan**. Un saxofonista las lee con otro nombre: la parte del
alto se escribe una sexta mayor más arriba, y la del tenor una novena mayor más arriba. Para
imprimirle su parte a un músico, elige la altura escrita en la partitura.

## Los controles

| Control | Qué hace |
|---|---|
| **Instrumento** | Alto o tenor |
| **Aire** | Más ruido del soplo en el tono, de 0 a 12 dB. En 0 queda solo el que hace la caña |
| **Vibrato** | Cuánto mueve el labio la afinación, de 0 a 40 cents. En 0 no hay |
| **Velocidad del vibrato** | De 3 a 7 veces por segundo |
| **Dinámica desde** | Velocidad, Soplo (CC2) o Expresión (CC11) |
| **Notas solapadas** | Ligadas o Picadas |
| **Transponer**, **Afinación fina** | Semitonos y cents |
| **Rango de inflexión** | Hasta dónde llega la rueda de tono |
| **Semilla** | Otro juego de las pequeñas variaciones que un músico nunca repite |
| **Ganancia** | El nivel con que sale |

Todos, salvo el modelo con que se hizo la canción, se pueden automatizar y modular. La
**afinación** del proyecto (Proyecto ▸ Afinación) llega a Halitus como a todo instrumento
afinado.

## La ventana

**Tocar** muestra el propio saxofón. Mientras suena una nota:

- las llaves que pulsa el saxofonista se marcan sobre el instrumento, y otra vez en la tabla de al
  lado, con un recuadro para cada mano. La barra junto al primer círculo es la llave de octava, la
  del pulgar;
- el soplo ilumina el tubo hasta el primer agujero abierto, y sale por ahí;
- al lado lees la nota como suena, la que lee el músico (*escrita*) y la dinámica, de *pp* a *ff*.
  Una nota llevada por octavas a su registro lo dice.

La forma del soplo se calcula con la nota, la dinámica y el *Aire*. No sigue la crecida de una nota
sostenida. Si no suena nada, el instrumento está en reposo.

A la derecha están los controles. *La caña* es la boquilla abierta por la mitad: cuánto se mueve la
caña en esta dinámica y hasta dónde se rompe el aire. *Vibrato* dibuja la afinación al comienzo de
una nota. La línea de latón sobre el teclado es el registro del instrumento.

**También puedes agarrar los dibujos:**

| Arrastra | Qué hace |
|---|---|
| **El tubo**: púlsalo, o recórrelo | Toca la nota cuyo primer agujero abierto está ahí. Mayús añade la llave de octava |
| **La boquilla**, a lo largo del corcho | Afinación fina: hacia dentro sube, hacia fuera baja |
| **La campana**, arriba y abajo | Ganancia |
| **El punto de la caña** | Aire |
| **El punto del vibrato**, arriba o a los lados | Vibrato, y su velocidad |

Cada arrastre es un solo paso de deshacer. Un doble clic en cualquiera de ellos, menos en el tubo,
lo devuelve a su valor inicial. Todo tiene además su perilla.

**Editar** tiene los mismos controles con la caña y el vibrato en grande, y la abertura de la caña a
lo largo de un periodo de la nota. **⋯ ▸ Clásica** vuelve a la vista sencilla de tarjetas.

## Presets

Cuatro: *Alto, sencillo*, *Alto de balada*, *Tenor, sencillo* y *Tenor ahumado*. El de balada y
el ahumado llevan vibrato y más aire.

## Lo que todavía no hace

- El growl, el slap, el sobreagudo y los multifónicos no están en el modelo. Tampoco el soprano
  ni el barítono.
- Sus notas sostenidas se compararon una por una con grabaciones de saxofones reales. Las frases
  completas, todavía no. Si alguna te suena mal, dinos qué notas y con qué fuerza.

## De qué está hecho

Las resonancias del tubo y la forma en que radian los agujeros y la campana se calculan para
cada digitación. El color y la sonoridad en cada dinámica se ajustaron con mediciones de
saxofones grabados: TinySOL, Good-sounds, Karoryfer Weresax, VCSL y SaxTimbre, acreditados en
*Acerca de*. Halitus contiene las mediciones y ninguna de las grabaciones.
