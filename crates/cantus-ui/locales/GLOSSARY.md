# Cantus's glossary — one word per concept

A user who reads one thing named two ways doubts it is the same control. Each concept below
has one word in each language; `i18n::tests::spanish_says_one_word_per_concept` fails when a
Spanish string uses a word this list sets aside. (Round 43, `polish`; the second sweep.)

| Concept | English | Spanish | Not in Spanish |
|---|---|---|---|
| A mixer strip (a channel of the mixer) | strip, channel | canal | franja, tira |
| A stored set of a unit's values | preset | preset | preajuste |
| The first, neutral preset | Init | Inicial | — |
| The picker's tile sizes | S · M · L | P · M · G | — |
| How much a compressor turns down what passes its threshold | ratio | Ratio | proporción, relación, razón |
| How fast a dynamics unit lets go | release | Liberación | relajación |
| How far ahead a detector hears | lookahead | Anticipación | lookahead (in Spanish text) |
| The bend around a threshold | knee | Transición | rodilla |
| A stereo side's letter (a pan, a meter, a scope) | L · R | I · D | L, R (`i18n::side_left/right`) |
| A dotted note value, a triplet | 1/8D · 1/8T | 1/8P · 1/8T (puntillo, tresillo) | 1/8D |
| How long a sound takes to die away (envelopes, reverbs, delays, pedals) | decay | Caída | decaimiento |
| An amp's supply giving way under a loud note | sag | Hundimiento | caída (for sag) |
| How far a drum's pitch falls · how fast it falls | pitch drop · pitch fall | Bajada de tono · Tiempo de bajada | caída de tono, velocidad del tono |
| How fast a modulator or a repeat moves | rate | Velocidad | ritmo, frecuencia (for a rate) |
| The middle and the sides of a stereo signal | Mid/Side, M/S | Medio/Lateral, M/L | M/S, mid/side (in Spanish text) |
| The three loudness windows (momentary · short-term · integrated) | M · S · I | M · C · Int | S (short-term) |
| The 5 Hz high-pass that takes out a DC offset | DC filter | Filtro DC | Filtro CC, Quitar DC (*CC* is a MIDI controller in Cantus) |
| An oversampling factor | 1× · 2× · 4× | 1× · 2× · 4× | 1x (a letter x, in either language) |
| A peak measured between the samples | true peak | Pico real | pico verdadero, true peak (in Spanish text) |
| A unit that cuts peaks flat | clipper | Recortador | clipper (in Spanish text) |
| Another strip's signal heard by a detector | sidechain (one word) | cadena lateral (feminine) | side chain (English), sidechain (Spanish text) |
| A rate locked to the song's tempo | Sync | Al tempo | A tempo |
| A hum notch that follows the drifting fundamental | Followed | Automática | Seguida |
| The chorus effect (a studio word: *coro* is the choir) | chorus | Chorus | coro (for the effect) |
| A song's sections (arrangement clips, song blocks, grooves; round 46) | verse · pre-chorus · chorus | Estrofa · Preestribillo · Estribillo | Verso, Pre-coro, Coro (*coro* is the choir; both still find a chorus groove in a search) |
| A fill half a bar long (song blocks, grooves; round 46) | Half bar | Medio compás | ½ compás |
| FL's channel rack (a studio word) | channel rack | rack de canales | — |
| A note technique's group: how the note is struck or drawn | Stroke | Golpe | Ataque (an envelope's attack) |
| The group of hammer-on, pull-off and slide (left-hand techniques, as Spanish guitar teaching names them) | Connection | Mano izquierda | Ligado (*Legato* is a technique of the stroke group), Enlaces (*enlazar* is a linked clip) |
| A fretted part written as fret numbers | tablature, Tab | Tablatura | Tab (alone, in Spanish text) |
| A fiddler's percussive bow stroke | Chop | Chop | Chop (golpe) |
| No capo on the neck | No capo | Sin cejilla | Sin (alone) |
| A pick's direction | Downstroke · Upstroke | Hacia abajo · Hacia arriba (under «Púa») | Golpe abajo (*Golpe* is the stroke group) |
| How long a sound holds: an envelope's level, a pedal (MIDI controller 64, the piano's right pedal), a fuzz's or a shaper's tail | sustain | Sostenido (pedal: *Pedal de sostenido*) | Sostén, Sustain, Derecho (for the pedal) |
| How long an envelope or a gate stays open before it lets go | hold | Retención | Sostén, Mantener, Mantenimiento (for a time) |
| The pair of cymbals on a stand, closed by a pedal (the owner, 2026-12-06) | hi-hat | Hi-hat (plural *hi-hats*) | Charles, Contratiempo (for the cymbal; *contratiempo* stays the off-beat) |
| How far a filter or a time follows the key played | key track | Seguimiento de tecla (short *Seguim.*) | Tecla (for the amount) |
| The modulation chips of the channel's aftertouch and pitch bend, and of MPE's bend | AT · PB · BEND | AT · PB · INFL | POST; INFL for both bends |

Where *franja* names something that is not a strip, the test lists the key: a lane of
markers (`tempo.midi.map_kept`, `tempo.midi.map_at`), a band of gain (`lim.display_tip`),
a crossover's band (`cedo.tip.crossover`), the ruler's loop band (`arrangement.ruler_tip`). *Tira* alone is the verb (*pulsa y tira*); after
an article it is the noun, and the test refuses it.

The owner chose the four dynamics words on 2026-12-03 (round 44): *Ratio*, as a studio says it;
*Liberación* and *Anticipación*, as they already stood across Cantus; and *Transición* for the
knee (*rodilla* sounds wrong to him).

Round 45 (`polish`) settled the rest after two visual reviews: one word for decay, rate,
mid/side, the DC filter, true peak and the sidechain; the × sign for every oversampling factor;
*Chorus* and *rack* kept on purpose as studio words, as *Presets*, *Groove* and *Shelf* are.
Round 45 (`fix-ui`, review C-9) settled the piano roll's technique words: *Golpe* for the
stroke group, *Mano izquierda* for the connection group, *Tablatura* always, *Chop* alone, *Sin
cejilla*.
*Velocidad* also names a note's MIDI velocity, as every Spanish manual does: a rate always
reads beside its Hz or its note value, a velocity beside its 0–127, so the two never stand in
one place without their figure.

A new word for a concept already here goes into this table first, with the test.

Sustain had four Spanish words (round 45, the second `polish` session): *Sostenido*, *Sostén*, *Sustain* and *Derecho* for the pedal; it is *Sostenido* everywhere, the pedal *Pedal de sostenido* (its help line still says it is the right pedal), and a filter envelope's sustain *Sostenido del filtro* (never *F sostenido*, which reads as F sharp). *Sostén* also named Pulsus's and the 808's hold: a hold time is *Retención*, as the gate's and the kit's. What holds Arcus's picture is *Sujeto por*, not *Sostenido por*.

## Short forms

A cell too narrow for its label shows the label's `<key>.short` (`kit::text::Policy::Abbreviate`,
only when the whole label does not fit). Round 45 (`polish`, the third session) wrote Unda's and
Pulsus's again after the family review read them as cryptic tags among title-case words
(«TECLA» beside «Corte · Resonancia · Saturación», «ENV→CRT», «BAJADA · T. BAJADA»):

- A short form is written in its label's case; the painter sets capitals where the role does.
- It is the concept's own word from the table above when that fits (*Caída*, *Corte*), else
  that word cut after a consonant with a full stop (*Reten.*, *Liber.*, *Sost.*, *Reson.*,
  *Desaf.*); never another word (*Bordón* is a string, not *Bordonera*: *Bord.*). "Fits" is
  measured in the cell, in capitals where the cell sets them: the round-45 integration cut
  *Seguimiento*, *Retardo*, *Anchura*, *Estéreo* and their neighbours in Unda's 42- and 58-pt
  cells (`instruments_narrow_e2e`), now *Seguim.* (Unda's 42-pt cell *Seg.*), *Retar.*, *Anch.*, *Estér.*, *Entr.*,
  *Semil.*, *Apil.*, *Gan.*, *C. at.*/*C. caí.*/*C. lib.*, *Disp. tabl.*, *Fase al.*; Arcus's
  ring *Reson.*, Fides's rates *Vel. vib.* (as Arcus's) and *Vel. trém.*
- One concept keeps one short form in every unit, and two concepts in one unit never share one:
  Unda's spread *Disp. tabl.* and spray *Disp.*; a delay *Retar.* and a hold *Reten.*;
  Pulsus's layer fade *Fundido* and choke fade *Fund.cor.*. An arrow keeps its arrow and loses
  its spaces (*Vel.→caída*; where the cell is short, the dot before it too: *Env→cor.*).

`i18n::tests::unda_and_pulsus_short_forms_are_in_their_label_s_case_and_say_one_thing` holds
both languages to it, and the modulation chips to one tag each.
