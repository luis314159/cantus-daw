# Round 45: the owner's third and fourth answers (2026-12-06)

| Item | His answer | Done in |
|---|---|---|
| The piano roll with techniques (design sheet) | The marks at the note's end, Técnica/Rasgueo in the toolbar and the lane under velocity all stay. He also noted *"las notas… no deberían tener los nombres de la nota en negro"*. Cause: since round 39 a Night note name started from a deep ink, so a light track colour kept it black. Now a Night fill that would get a dark name is deepened, keeping its hue. | int-fix 67303e1bf, bce489fe7 |
| The tablature | The lane under the roll stays the default, and **a rhythmic tab staff goes into the score and the PDF as a setting**. He saw it and said *"Me gusta así"*. | tab-staff (schema 96, ADR 0172 amendment) |
| The drum grid at the start of a part | *"Me gusta"*. He asked how EZdrummer and Superior Drummer show theirs, and was answered from memory. The drum-programming ideas (a groove library, saved grooves, song blocks, drummer tools, tap-to-find, a following drummer, articulations grouped under their piece) go to the BACKLOG. | — |
| The word for the hi-hat in Spanish | **«Hi-hat» everywhere**; the i18n test refuses «charles». | int-fix 31baea14b |
| Knobs on dark themes | **Glow by default, its halo a little softer**: ×0.75 on dark themes. He saw it and said *"Así está bien"*. Light themes keep Crisp + Fine 1. | int-fix dae7d12cf |
| Small titles in Regular | *"Así está bien"*. | polish |
| The spare room in one-row panels and Macros | *"Me gusta"*. | polish |
| Knob figures «±0 %» and «1.00 ×» | *"Me parece bien"*. | polish |
| The ride's blind test | **He told the recording from the struck plate every time.** Cymbal tuning stops, and under model 7 the cymbals play the recorded tables. The new plan is `research/cymbals-model7/next-plan.md`: a judge calibrated on his ear, analysis by synthesis, a von Kármán plate baked. Recordings are for analysis only: *"la oportunidad está en algo modelado"*. | tympanum e29473ab2, e02f5f900 |
