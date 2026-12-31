# A conductor's score

*Cantus 0.1.0-beta.26 · [Leer en español](../es/score.md) · back to the [manual](README.md)*

The Score pane (*View ▸ Score*, **Alt+Shift+S**) reads one track, or many: the tracks you
choose, a folder's or the whole song's, one staff over another, as a conductor reads them.
Every staff can be edited there, several at once, and you hear what you move. What a score
is made of — how notes are read, clefs, MusicXML, printing — is in the
[manual's section on the score](README.md#the-score-notation-musicxml-pdf-and-printing).

![A folder of strings and a piano as one score, the bar over it](../img/score-conductor.png)

## What it shows

The bar's first four buttons:

- **Track** — the selected track's part.
- **Selection** — the tracks selected in the arrangement (**Ctrl+click** on a track's header
  adds it). Choosing others there changes the score at once.
- **Folder** — a folder's tracks, open or closed. The field beside it names the folder; its
  menu lists them all.
- **Song** — every track with notes.

The same menu has the **order of the parts**: *the song's* (the arrangement's, top to
bottom) or *an orchestra's* (woodwinds, brass, percussion, keyboards, voices, strings, by
what the tracks are called; what no name says goes last). Neighbours of one section stand in
one bracket, *Violins I* and *II* in a smaller one of their own, and from the second system
on the names are short: *Vln. I*, *Fl.*

Tracks without notes take no staff. **Drum kits are left out**, and the menu says how many: a
kit needs a percussion staff, which Cantus does not draw yet. It still sounds, and the song's
MusicXML still holds it.

What the pane shows, and the order, are kept with the song.

## One part

The **Part** field opens how one part is written: its clef, one staff or two, where the hands
split, the written pitch of a transposing instrument, the rhythm it is read on, its name on
the page and whether its dynamics are written from the notes' velocity. Each change is one
undo step. The part is the selected track's; choose another in the list under the settings,
or **click its name in the margin**, beside its track's colour.

![The Part panel over the score](../img/score-part.png)

## Slurs, bows and dynamics

What you set in the piano roll's **Techniques** lane is on the page: notes under *Legato* are
joined by a slur that ends on the note the phrase reaches, bow and stroke directions, *pizz.*
and *arco*, staccato, accents, harmonics and the rest have their signs, and dynamics come from
the velocities. Change the lane and the page follows. Notes that sound together with different
lengths are written as separate voices on the staff, stems up and stems down.

## Editing over several staves

- **Click** a note to choose it; **Shift+click** adds or takes one away.
- **Drag from the white** to draw a box: every note it touches is chosen, on as many staves as
  it reaches. The right end of the bar counts them. Shift keeps what was chosen; past the edge
  the page scrolls.
- **Drag a chosen note** up or down and all the chosen ones go with it, by the same semitones.
  You hear them at each step, the pale heads show where they were, and a tag says how far they
  have gone. **Esc** puts them back.
- With the score clicked last, **Up** / **Down** move them a step of the song's key,
  **Ctrl+Up** / **Ctrl+Down** an octave, **Left** / **Right** along the grid; **Delete**,
  **Ctrl+D** (duplicate) and **Q** (quantize) take every staff too.

Each of these is one undo step for all the tracks. If one note cannot follow — past the top or
the bottom of the pitches — none moves. **Cut** and **Copy** take the notes of one clip only,
and say so when the chosen ones are in several.

## Reading

- **Follow** keeps the playhead in view while the song plays.
- **Size**: **−** and **+**, or **Ctrl** and the wheel; click the percentage to go back to
  100 %.
- When a tall system's top is out of view, a strip over the staves numbers its bars.
- In a narrow pane the bar gives way: first the count, then the pane's name and the word
  *Size*; then the four choices go into the source's menu, and **Follow** and **Export** into
  the **⋯** menu.

An orchestra takes a moment to engrave. Cantus never waits for it: the last page stays until
the new one is ready, and the first time you see the parts' names and their empty staves.

## Out of Cantus

**Export** writes what the pane shows as MusicXML, as a PDF (A4 or Letter) or to the printer.
*File ▸ Import MusicXML…* brings a score in, each part on a track of its own.

## What it does not do yet

Hairpins and expression words you write yourself (*cresc.*, *dolce*), choosing a note's voice
by hand, lyrics, chord symbols, a percussion staff, hiding the staves that rest through a
system, and a separate PDF for each player's part.
