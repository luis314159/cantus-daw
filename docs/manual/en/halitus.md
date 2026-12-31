# Halitus, the saxophone

*Cantus 0.1.0-beta.26 · [Leer en español](../es/halitus.md) · back to the [manual](README.md)*

Halitus is an alto and a tenor saxophone that are **played, not replayed**: there is no
recording in it and nothing to download. A reed beats against its mouthpiece, the air column
of the fingering you play answers it, and the sound leaves through the open holes and the
bell. A modelled player blows it, tongues it and moves the lip.

Its name is the Latin for breath (HA-li-tus).

**Add it** from the device picker (the **+** above the track headers, *Other instruments*).
A new Halitus is a plain alto that slurs the notes you overlap.

## Playing it

- **One note at a time**, as on a real saxophone. A chord plays only its last note.
- **Overlap two notes** and the second is **slurred**: the fingers move and the breath goes on.
  **Leave a gap** and the tongue starts it again. *Overlapping notes: Tongued* starts every
  note with the tongue, overlapped or not.
- **Velocity** sets how hard it is blown, from pianissimo to fortissimo. It changes the colour
  as well as the level: a loud saxophone is brighter.
- **With a breath controller**, choose *Dynamic from: Breath* (CC2) and a held note swells and
  falls as you blow. *Expression* does the same from CC11. While one of them is chosen, the
  velocity no longer sets the dynamic: **if the instrument seems stuck at one level, look
  there first**.
- **The sustain pedal holds no note.** A saxophone has none.
- **The pitch wheel** bends by the *Bend range* (2 semitones unless you change it).
- **The range** is the instrument's own: **D♭3 to A♭5** for the alto and **A♭2 to E♭5** for the
  tenor, as they sound (C4 is middle C). A note outside it is moved by octaves until it fits,
  and the editor says so.

You write and play the notes **as they sound**. A saxophonist reads other names for them: the
alto's part is written a major sixth higher, the tenor's a major ninth higher. To print a part
for a player, choose the written pitch in the score.

## The controls

| Control | What it does |
|---|---|
| **Instrument** | Alto or tenor |
| **Air** | More of the breath's noise in the tone, 0 to 12 dB. At 0 there is only what the reed makes by itself |
| **Vibrato** | How far the lip moves the pitch, 0 to 40 cents. At 0 there is none |
| **Vibrato rate** | 3 to 7 times a second |
| **Dynamic from** | Velocity, Breath (CC2) or Expression (CC11) |
| **Overlapping notes** | Slurred or Tongued |
| **Transpose**, **Fine** | Semitones and cents |
| **Bend range** | How far the pitch wheel goes |
| **Seed** | Another set of the small variations a player never repeats |
| **Gain** | The level that leaves it |

Every one of them, except the model a song was made with, can be automated and modulated. The
project's **tuning** (Project ▸ Tuning) reaches Halitus like every pitched instrument.

## The window

**Play** shows the saxophone itself. While a note sounds:

- the keys its player holds are marked on the instrument, and again in the chart beside it, one
  box for each hand. The bar next to the first circle is the octave key, the thumb's;
- the breath lights the tube as far as the first open hole, and leaves there;
- beside it you read the note as it sounds, the note the player reads (*written*) and the dynamic,
  *pp* to *ff*. A note moved by octaves into the range says so.

The breath's shape is computed from the note, the dynamic and the *Air*. It does not follow the
swell of a held note. With nothing sounding, the instrument is at rest.

On the right are the controls. *The reed* is the mouthpiece cut open: how far the reed swings at
this dynamic, and how far in the breath breaks up. *Vibrato* draws the pitch over the start of a
note. The brass line over the keyboard is the instrument's range.

**You can also take hold of the pictures:**

| Drag | It does |
|---|---|
| **The tube**: press it, or drag along it | Plays the note whose first open hole is there. Shift adds the octave key |
| **The mouthpiece**, along its cork | Fine: on is sharper, off is flatter |
| **The bell**, up and down | Gain |
| **The dot in the reed** | Air |
| **The dot on the vibrato**, up or sideways | Vibrato, and its rate |

Each drag is one undo step. A double-click on any of them, except the tube, puts it back at its
default. Everything has its knob too.

**Edit** has the same controls with the reed and the vibrato large, and the reed's opening over one
period of the note. **⋯ ▸ Classic** goes back to the plain view of cards.

## Presets

Four: *Alto, plain*, *Alto ballad*, *Tenor, plain* and *Smoky tenor*. The ballad and the smoky
one have a vibrato and more air.

## What it does not do yet

- Growl, slap tongue, altissimo and multiphonics are not in the model. Neither are the soprano
  and the baritone.
- Its held notes were compared with recordings of real saxophones one by one. Whole phrases
  have not been yet. If one sounds wrong to you, tell us which notes and how loud.

## What it is made of

The bore's resonances and the way the holes and the bell radiate are computed for each
fingering. The colour and the loudness at each dynamic were set from measurements of recorded
saxophones: TinySOL, Good-sounds, Karoryfer Weresax, VCSL and SaxTimbre, credited in *About*.
Halitus contains the measurements and none of the recordings.
