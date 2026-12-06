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
| FL's channel rack (a studio word) | channel rack | rack de canales | — |
| A note technique's group: how the note is struck or drawn | Stroke | Golpe | Ataque (an envelope's attack) |
| The group of hammer-on, pull-off and slide (left-hand techniques, as Spanish guitar teaching names them) | Connection | Mano izquierda | Ligado (*Legato* is a technique of the stroke group), Enlaces (*enlazar* is a linked clip) |
| A fretted part written as fret numbers | tablature, Tab | Tablatura | Tab (alone, in Spanish text) |
| A fiddler's percussive bow stroke | Chop | Chop | Chop (golpe) |
| No capo on the neck | No capo | Sin cejilla | Sin (alone) |
| A pick's direction | Downstroke · Upstroke | Hacia abajo · Hacia arriba (under «Púa») | Golpe abajo (*Golpe* is the stroke group) |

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
