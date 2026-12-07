# Grooves: una biblioteca de batería propia, y tus grooves

*Cantus 0.1.0-beta.22 · [Read in English](../en/grooves.md) · volver al [manual](README.md)*

Cantus trae una biblioteca de **grooves** de batería: los patrones que toca un baterista
para una estrofa, un estribillo, un puente, una intro, un final, y rellenos de un tiempo, medio
compás, un compás o dos. Están escritos para Cantus y son gratis para siempre (CC0), en 25
estilos: alabanza (4/4 y la balada en 6/8), góspel, pop, rock, hard rock y metal, punk,
country, funk, soul y R&B, hip-hop, trap, house, techno, drum and bass, reggae, ska,
cumbia, bossa nova, samba, jazz swing, blues shuffle, blues lento en 12/8, marcha y vals.
Todos se pueden tocar con dos manos y dos pies, con notas fantasma, acentos y una mano
humana.

Un groove no está atado a un kit: sus filas son el bombo, la caja (y su golpe de aro, aro
cruzado, flam…), el hi-hat cerrado, medio abierto, abierto o con el pie, los toms por
altura, los platillos. Al colocarlo, cada uno va a la tecla correcta de **tu** pista de
batería: Tympanum, Pulsus, un kit General MIDI, un plug-in con nombres de tambores.

## El panel de grooves

Ábrelo con la pestaña **Grooves** del navegador de sonidos (se abre como pestaña junto al
navegador), con **Ver ▸ Paneles ▸ Grooves**, con **Abrir Grooves** en el menú de un clip de
batería o en el del piano roll, o con la paleta de comandos (**Ctrl+Mayús+P**, *Grooves*).

- **Busca** por estilo, etiqueta o nombre; filtra por **compás**, **sensación** (recta,
  swing, shuffle) y **tempo** (solo lo escrito para el tempo de la canción), por
  **sección** y por **intensidad** (clic en una barra; Mayús+clic, un rango).
- Los estilos están en sus estantes (Iglesia, Pop y rock, Soul y urbano, Electrónica,
  Latina y caribeña, Jazz y blues, Tradicional). Clic en un estilo para abrirlo: sus grooves
  por sección, cada uno con su largo, su rango de tempo, su intensidad y un dibujo de sus
  golpes (platillos arriba, caja y toms en medio, bombo abajo; más alto es más fuerte).
- **Escúchalo**: el botón redondo de una fila lo toca en la **pista de batería elegida** —
  su kit y sus efectos, aunque su canal del mezclador esté silenciado u otro esté en solo —
  al tempo de la canción en el cursor (el que se ve al pie), en bucle. Otro clic, **Detener**
  al pie, el **Detener** del transporte, **Esc**, cerrar el panel o abrir otro proyecto lo
  paran; escuchar un sonido, un preset o el A/B de masterización también (una sola escucha a
  la vez). **Escuchar en**, al pie, elige la pista: la de batería seleccionada, cualquier otra
  pista de batería de la canción o un Tympanum nuevo; al elegir una mientras suena, se oye ahí.

## Colocar un groove

- **Arrástralo** al arreglo: sobre una pista de batería (su fila o cualquiera de sus
  carriles: tomas, automatización, afinación, bloques de canción) se vuelve un clip ahí;
  sobre otra fila (o debajo de la última), en una pista de Tympanum nueva. Sobre el **piano roll** o la
  **rejilla de batería**, sus notas entran en el clip que editas, en el compás bajo el
  puntero; el clip crece para contenerlo, pero nunca encima del clip siguiente: lo que no
  cabe se omite y el panel lo dice.
- **Doble clic** en un groove: va en el cursor de reproducción, en la pista de batería
  elegida (si no, en una nueva).

Cada colocación es **un solo paso de deshacer**. Si tu kit no tiene pieza para un golpe (un
shaker en una batería), el panel dice cuáles se omitieron; lo que un baterista tocaría en
otra pieza se toca ahí (un cencerro en la campana del ride, una clave en aro cruzado).

## Tus propios grooves

- **Guardar como groove…**: en el menú del piano roll (las notas elegidas, o el clip entero)
  y en el menú de clic derecho de un clip. Ponle nombre, estilo, sección y etiquetas; se
  guarda en tu biblioteca y aparece en **Mis grooves** en cualquier proyecto. Lo que tocaste
  conserva su sensación: cada golpe queda en su rejilla con su pequeño adelanto o retraso.
  Cualquier nombre sirve («Funk #2», «100 %»), en cualquier compás de la canción; si ya
  existe uno con ese nombre, el nuevo lleva un número — nunca se sobrescribe otro groove. Un
  archivo de la carpeta que no se puede leer aparece en **Mis grooves** con el motivo.
- El menú de clic derecho de un groove guardado: **Renombrar y etiquetar…**, **Exportar
  como .mid…**, **Mostrar el archivo**, **Eliminar**.
- **Importar un .mid** (el botón en la cabecera del panel, o suelta el archivo en el panel):
  sus notas se vuelven uno de tus grooves; las teclas se leen con el kit de la pista de
  batería elegida, o con el mapa General MIDI.

Tus grooves son archivos de texto en la carpeta de datos de Cantus (`grooves/`), uno por
groove, legibles y fáciles de respaldar o compartir.
