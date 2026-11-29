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

Where *franja* names something that is not a strip, the test lists the key: a lane of
markers (`tempo.midi.map_kept`, `tempo.midi.map_at`), a band of gain (`lim.display_tip`),
a crossover's band (`cedo.tip.crossover`), the ruler's loop band (`arrangement.ruler_tip`). *Tira* alone is the verb (*pulsa y tira*); after
an article it is the noun, and the test refuses it.

A new word for a concept already here goes into this table first, with the test.
