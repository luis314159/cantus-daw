# The instruments

[Cantus](../../README.md) · [The tour](README.md) · [Instruments](instruments.md) · [Effects](effects.md) · [Every feature](features.md) · [In depth](in-depth.md)

Thirteen instruments with a face of their own — click a picture for it full size, or a name below for what it does.

<table>
<tr>
<td align="center" valign="top" width="33%"><a href="../images/units/unda-dark.png"><img src="../images/units/thumbs/unda.jpg" alt="Unda, its window"></a><br><b>Unda</b><br><sub>Wavetable synth</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/calor-dark.png"><img src="../images/units/thumbs/calor.jpg" alt="Calor, its window"></a><br><b>Calor</b><br><sub>Analog-modelling polysynth</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/modulus-dark.png"><img src="../images/units/thumbs/modulus.jpg" alt="Modulus, its window"></a><br><b>Modulus</b><br><sub>FM synth</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="../images/units/exemplar-dark.png"><img src="../images/units/thumbs/exemplar.jpg" alt="Exemplar, its window"></a><br><b>Exemplar</b><br><sub>Multisampler</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/gravis-dark.png"><img src="../images/units/thumbs/gravis.jpg" alt="Gravis, its window"></a><br><b>Gravis</b><br><sub>Bass instrument</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/organum-dark.png"><img src="../images/units/thumbs/organum.jpg" alt="Organum, its window"></a><br><b>Organum</b><br><sub>Tonewheel organ</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="../images/units/lamina-dark.png"><img src="../images/units/thumbs/lamina.jpg" alt="Lamina, its window"></a><br><b>Lamina</b><br><sub>Electric piano</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/chorda-dark.png"><img src="../images/units/thumbs/chorda.jpg" alt="Chorda, its window"></a><br><b>Chorda</b><br><sub>Modelled grand piano</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/tympanum-dark.png"><img src="../images/units/thumbs/tympanum.jpg" alt="Tympanum, its window"></a><br><b>Tympanum</b><br><sub>Acoustic drummer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="../images/units/fides-dark.png"><img src="../images/units/thumbs/fides.jpg" alt="Fides, its window"></a><br><b>Fides</b><br><sub>Physical-modelling resonator</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/arcus-dark.png"><img src="../images/units/thumbs/arcus.jpg" alt="Arcus, its window"></a><br><b>Arcus</b><br><sub>Modelled bowed strings</sub></td>
<td align="center" valign="top" width="33%"><a href="../images/units/halitus-dark.png"><img src="../images/units/thumbs/halitus.jpg" alt="Halitus, its window"></a><br><b>Halitus</b><br><sub>Modelled saxophone</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><a href="../images/units/pulsus-dark.png"><img src="../images/units/thumbs/pulsus.jpg" alt="Pulsus II, its window"></a><br><b>Pulsus II</b><br><sub>Drum instrument</sub></td>
</tr>
</table>

<details>
<summary><b>Unda</b> — Wavetable synth. Three wavetable oscillators with additive and granular engines, and Serum and Surge table import.</summary>

<a href="../images/units/unda-dark.png"><img src="../images/units/unda-dark.png" alt="Unda — Wavetable synth, its window in Cantus"></a>

Unda has three oscillators, each with up to sixteen unison lanes and two warp slots, plus a sub and noise, two filters in series, in parallel or anywhere between, four envelopes and eight LFOs. Each oscillator can also run as an additive or a granular engine, and the same notes give the same samples live or bounced.

- 3 oscillators, up to 16 unison lanes each, two warps from 14 types
- Partes additive engine (up to 256 partials, stretch) and Grana granular engine
- Imports WAV wavetables (Serum, u-he and Surge markers) and Surge .wt files
- A zero-delay-feedback ladder that self-oscillates, plus state-variable modes
- Four DAHDSR envelopes, eight LFOs with drawable shapes, 85 modulation targets
- Aliasing of a full saw below −96 dB at the default 2× quality

<sub>26 factory presets — [hear them](https://cantusdaw.com/#unit-unda) · [light theme](../images/units/unda-light.png)</sub>

</details>
<details>
<summary><b>Calor</b> — Analog-modelling polysynth. Five self-oscillating filters and sixteen voice cards whose analog drift is reproducible.</summary>

<a href="../images/units/calor-dark.png"><img src="../images/units/calor-dark.png" alt="Calor — Analog-modelling polysynth, its window in Cantus"></a>

Calor is an analog-modelling polysynth with a fixed, readable signal path: three oscillators, a sub and noise into a mixer that drives the filter, a high-pass, five filter models in one slot, and the amplifier. Drift and voice-card variations come from the note and a seed, so the same notes give the same result live and rendered.

- Five zero-delay filters: ladder, cascade, diode, state-variable and Sallen-Key
- Every filter self-oscillates on its cutoff at 100 % resonance
- Sixteen voice cards with visible calibration errors, re-rolled one at a time
- Draft 1×, Good 2× or Best 4×: the same quality live and rendered
- Condition from Calibrated to Unruly; drift and variances in cents and dB
- Poly-mod, cross-mod, hard sync and a three-mode chorus

<sub>26 factory presets — [hear them](https://cantusdaw.com/#unit-calor) · [light theme](../images/units/calor-light.png)</sub>

</details>
<details>
<summary><b>Modulus</b> — FM synth. Eight-operator FM with a free matrix that reads and writes DX7 SysEx.</summary>

<a href="../images/units/modulus-dark.png"><img src="../images/units/modulus-dark.png" alt="Modulus — FM synth, its window in Cantus"></a>

Modulus has eight operators connected any to any through a matrix where every cell is an automatable, modulatable number. The 32 classic algorithms are templates, envelopes run in DX-style or time-breakpoint mode, and oversampling is chosen per voice so the quality setting changes the aliasing, never the timbre.

- 8 operators, any-to-any matrix; every cell automatable and modulatable
- Reads and writes DX7 SysEx, single voices and 32-voice cartridges
- 32 classic algorithm templates that leave every cell editable
- Auto oversampling per voice from Carson's rule; Tame keeps sidebands from folding
- Easy macros with Bake, and a four-corner morph pad
- An operator graph you drag to connect, and a spectrum of the patch's own sound

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-modulus) · [light theme](../images/units/modulus-light.png)</sub>

</details>
<details>
<summary><b>Exemplar</b> — Multisampler. A multisampler that reads SFZ, Decent Sampler and SF2/SF3, with alias-free resampling by default.</summary>

<a href="../images/units/exemplar-dark.png"><img src="../images/units/exemplar-dark.png" alt="Exemplar — Multisampler, its window in Cantus"></a>

Exemplar plays groups of zones mapped by key and velocity, with round robin, crossfades, release samples, loops and exclusive classes. Its resampler costs the same at any transposition, long samples stream from disk, and every edit, a thousand-zone import included, is one undo step.

- Imports WAV, AIFF, FLAC, Ogg, SFZ, Decent Sampler and SoundFont 2/3; exports SFZ
- High quality (default): spurious lines near −120 dBFS two octaves up
- Round robin in order, never the same sample twice in a row
- Loops forward, ping-pong or backward with crossfades; seam error shown in dB
- Long samples stream from disk, bit-identical to playback from memory
- Map editor: drag zones; dropped files are mapped by metadata or note names

<sub>32 factory presets — [hear them](https://cantusdaw.com/#unit-exemplar) · [light theme](../images/units/exemplar-light.png)</sub>

</details>
<details>
<summary><b>Gravis</b> — Bass instrument. One bass, three engines (808, synth and modelled string), with a drive that keeps the fundamental.</summary>

<a href="../images/units/gravis-dark.png"><img src="../images/units/gravis-dark.png" alt="Gravis — Bass instrument, its window in Cantus"></a>

Gravis is a bass instrument with three engines behind one mono/legato voice: an 808 with knock, click and exact harmonics; a synth with unison, ladder, diode and state-variable filters and an accent that climbs; and a physically modelled electric bass string with movable pickups and fret buzz.

- Drive adds harmonics while the fundamental moves less than 0.1 dB (measured)
- A sub one or two octaves down, locked to the main oscillator's phase
- String engine: 4–6 strings; finger, pick, slap, palm mute, hammer-ons, slides
- Two movable pickups set in millimetres, a piezo, fret buzz and a fretless option
- Synth accent with a sweep that climbs on runs of accented notes
- Glide by time or rate, a legato window and declick; pitch within 0.05 cent

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-gravis) · [light theme](../images/units/gravis-light.png)</sub>

</details>
<details>
<summary><b>Organum</b> — Tonewheel organ. A 91-wheel tonewheel organ with modelled key click and a rotary speaker, flat in CPU.</summary>

<a href="../images/units/organum-dark.png"><img src="../images/units/organum-dark.png" alt="Organum — Tonewheel organ, its window in Cantus"></a>

Organum is built the way the instrument is: 91 wheels that never stop, keys that close nine contacts each, drawbars, single-trigger percussion, a scanner vibrato and chorus, a preamp and a rotary speaker with a horn and a drum. Its cost does not depend on how many keys are held.

- Upper, lower and pedal drawbars; split points, or MIDI channels 2 and 3
- Key click modelled from contact bounce, seeded per note
- Single-trigger percussion: 2nd or 3rd harmonic, fast or slow decay
- Scanner vibrato and chorus, V1–V3 and C1–C3
- Rotary speaker: horn and drum with real spin-up, a brake and movable microphones
- Gear tuning within 0.71 cent of equal temperament below C8, or exact equal

<sub>24 factory presets — [hear them](https://cantusdaw.com/#unit-organum) · [light theme](../images/units/organum-light.png)</sub>

</details>
<details>
<summary><b>Lamina</b> — Electric piano. Tine and reed electric pianos modelled from hammer, tine or reed, and pickup, drawn to scale.</summary>

<a href="../images/units/lamina-dark.png"><img src="../images/units/lamina-dark.png" alt="Lamina — Electric piano, its window in Cantus"></a>

Lamina models two classic electric pianos from their parts: a hammer, a vibrating tine with its tone bar or a reed, and the pickup that hears the tip, whose nonlinearity makes the bark. Every geometric value is in millimetres and drawn at true scale in the editor.

- Tine and Reed engines; 73, 64 or 88 keys
- Pickup gap and offset dragged in millimetres; the bark grows with velocity
- Continuous sustain pedal with half-pedalling
- A key struck again while it rings is struck on the moving tine
- Tremolo as stereo pan or amplitude; preamp drive, bass and treble
- Hardness, decay and level curves across the keyboard

<sub>24 factory presets — [hear them](https://cantusdaw.com/#unit-lamina) · [light theme](../images/units/lamina-light.png)</sub>

</details>
<details>
<summary><b>Chorda</b> — Modelled grand piano. A grand piano played from its physics — strings, felt hammers, a soundboard, half pedalling — or a recorded piano with its own mixer.</summary>

<a href="../images/units/chorda-dark.png"><img src="../images/units/chorda-dark.png" alt="Chorda — Modelled grand piano, its window in Cantus"></a>

Chorda plays a grand piano from a physical model: each key's one to three strings struck by a felt hammer, meeting at a yielding bridge and ringing into a soundboard, with the other strings ringing in sympathy as their dampers allow. No sample excites anything; its numbers come from published measurements. It also plays recorded pianos — the Salamander Grand, bitKlavier's microphone images, Accurate-Salamander, two uprights, or your own SFZ, Decent Sampler or SF2 — each microphone and noise a named output in its own mixer, one click from a strip of its own, and the model's perspectives too. Its window is the piano in its room — drawn by default, photographic if you choose: the lid that opens, the microphones where they stand, the room chosen from a chip.

- Worst partial within 0.5 cent on the rendered sound, across all 88 keys
- Continuous sustain pedal with half-pedalling; the soft pedal shifts the hammers
- Sympathetic resonance of the other strings and a 40-mode soundboard
- Stretched tuning 0–200 %, string stiffness and A4 from 415 to 466 Hz
- Recorded pianos too: the Salamander, bitKlavier, two uprights or your own SFZ, Decent Sampler, SF2
- Its own mixer: each perspective a named output, one click from its own strip

<sub>33 factory presets — [hear them](https://cantusdaw.com/#unit-chorda) · [light theme](../images/units/chorda-light.png)</sub>

</details>
<details>
<summary><b>Tympanum</b> — Acoustic drummer. An acoustic kit in its room: modelled drums heard through microphones you move, or recorded multi-mic kits, every mic on a strip of its own.</summary>

<a href="../images/units/tympanum-dark.png"><img src="../images/units/tympanum-dark.png" alt="Tympanum — Acoustic drummer, its window in Cantus"></a>

Tympanum is Cantus's acoustic drummer, grown from Pulsus's engine. Its modelled kits — Studio Maple, and Jazz Birch measured off a public-domain recording — play at once, with nothing to download: modal voices heard through virtual microphones you move by pattern, distance and aim, where they stand in the picture of the kit in its room. Each hit is one draw shared by every microphone, so the kick, the overheads and the room agree; a bleed matrix sets how much of each piece each microphone hears, and each microphone goes to a strip of its own in one click. The hi-hat opens continuously on CC4. A Hybrid voice plays recorded attacks under the model, and six recorded multi-mic kits stream from disk, in their own room or in Cantus's — both downloaded on demand.

- Two modelled kits, instant, no download; their microphones moved by pattern, distance and aim
- The kit on a stage in its room, drawn or photographic: click a piece to play it, drag a microphone where it stands
- A bleed matrix: how much of each piece every microphone hears, cell by cell
- Each microphone to a strip of its own in one click; one draw per hit shared by every mic
- A Hybrid voice and six recorded multi-mic kits, downloaded on demand, streamed from disk
- The generated kit with every microphone at 7.3 % of a core; the hi-hat opened continuously by CC4

<sub>Two modelled kits on four grooves, through Vinculum, Tonsor and Terminus on its strip — [hear them](https://cantusdaw.com/#unit-tympanum) · [light theme](../images/units/tympanum-light.png)</sub>

</details>
<details>
<summary><b>Fides</b> — Physical-modelling resonator. Pluck, bow or strike strings, bars, plates, membranes, bells and glass: every note computed from the physics as you play.</summary>

<a href="../images/units/fides-dark.png"><img src="../images/units/fides-dark.png" alt="Fides — Physical-modelling resonator, its window in Cantus"></a>

Fides makes sound as acoustic instruments do: an exciter — a finger, a pick, a bow, a mallet, noise — sets an object ringing, and a body radiates it. Nothing is sampled, so each note answers to how hard, where and how long you play it; its window draws the instrument as a plan, and dragging on it moves where it is played. Marimba, vibraphone, kalimba, steel pan, harp, nylon guitar, a bowed cello and struck glass lead its presets.

- Five exciters: pluck, pick, a bow that sticks and slips, a mallet, and noise as a layer under any of them
- Twelve resonators — string, tube, pipe, bars, tine, plate, membrane, drumhead, bell, glass, steel pan — two at once, side by side or one into the other
- Seven bodies, from a guitar's and a cello's to a box and a shell, continuous in size and ring
- In tune: struck and plucked notes within 0.0014 cent from E1 to A6, at every bend
- MPE: pressure presses the bow, slide moves where it is played, a tuning per note
- The same notes give the same samples live and rendered, at any block size

<sub>25 factory presets — [hear them](https://cantusdaw.com/#unit-fides) · [manual](../manual/en/fides.md) · [light theme](../images/units/fides-light.png)</sub>

</details>
<details>
<summary><b>Arcus</b> — Modelled bowed strings. A violin, a viola, a cello and a double bass computed from a bow on a string, played by a classical player or a country fiddler.</summary>

<a href="../images/units/arcus-dark.png"><img src="../images/units/arcus-dark.png" alt="Arcus — Modelled bowed strings, its window in Cantus"></a>

Arcus is a bowed string modelled from the physics: a bow that sticks and slips on a string, the string's twist under the bow and each instrument's measured body, nothing sampled. It plays arco, legato, détaché, staccato, spiccato, pizzicato, tremolo and the fiddler's chop, each note with its own articulation and bow from the piano roll. A classical player shapes every stroke, its vibrato and its intonation; the Fiddle character bows two strings at once, rings the open strings in sympathy and digs in near the bridge. Its window shows the instrument on a stand or in a player's hands. Hear it in the demo songs *Cedar Creek* and *Canon in D*.

- Violin, viola, cello and double bass; the bowed pitch within a cent across the range
- Arco, legato, détaché, staccato, spiccato, pizzicato, tremolo and the chop, per note from the piano roll
- A classical player that shapes each stroke, its vibrato and its intonation by itself
- The Fiddle character: one bow on two strings, sympathetic open strings, a steel set and grit
- Velocity, mod wheel, expression, breath, aftertouch or MPE move the bow
- The same notes give the same samples live and rendered, at any block size

<sub>39 factory presets · [light theme](../images/units/arcus-light.png)</sub>

</details>
<details>
<summary><b>Halitus</b> — Modelled saxophone. An alto and a tenor saxophone computed from the reed to the bell. It is young: it does not sound like a real one yet.</summary>

<a href="../images/units/halitus-dark.png"><img src="../images/units/halitus-dark.png" alt="Halitus — Modelled saxophone, its window in Cantus"></a>

Halitus is a saxophone modelled from the physics: a reed that beats against the mouthpiece, the resonances of the tube under each fingering, and the sound that leaves through the bell and the open holes, blown and tongued by a modelled player. It plays no recording; its colour and its loudness were measured on recordings of real saxophones, credited in *Help ▸ About*. This is its first version. A single held note comes close to a real saxophone; whole phrases have not been compared with one yet, and it does not sound like a real one yet. Growl, subtone and the altissimo are not in it. Its window shows the note, its dynamic and where it falls in the instrument's range.

- Alto from C♯3 to A♭5 and tenor from A♭2 to E♭5, as they sound; a key outside moves by octaves into the range
- One reed, one note at a time: overlapping notes are slurred, or tongued if you prefer
- The velocity sets the dynamic, or a breath controller or the expression pedal moves it while the note sounds
- Air, for a breathier tone, and a vibrato with its own depth and rate
- Four presets to start from: a plain alto, an alto for ballads, a plain tenor and a smoky one
- The same notes give the same samples live and rendered, at any block size

<sub>4 factory presets · [light theme](../images/units/halitus-light.png)</sub>

</details>
<details>
<summary><b>Pulsus II</b> — Drum instrument. A drum instrument of synthesized and sampled pads: 808, 909 and modal voices, 16 layers per pad.</summary>

<a href="../images/units/pulsus-dark.png"><img src="../images/units/pulsus-dark.png" alt="Pulsus II — Drum instrument, its window in Cantus"></a>

Pulsus II is the drum instrument behind the channel rack: each pad is a kick, snare, metal, clap, tom/percussion or sample voice with its own envelope, pitch, filter, transient, drive and velocity section. Every choice a hit makes is seeded from the note, so a render from any bar equals the full render there.

- Kick models Pulsus, 808 and 909, tuned to F1 at Tune 0
- Modal snare, toms and percussion in five materials, and a modal cymbal
- Up to 16 sample layers per pad; round robin Stack, Cycle, Random or No repeat
- 16 choke groups with a fade time per pad; polyphony per pad
- Hi-hat pedal by MIDI controller opens the hat continuously and plays the chick
- Sixteen factory kits on the General MIDI map

<sub>16 factory kits — [hear them](https://cantusdaw.com/#unit-pulsus) · [light theme](../images/units/pulsus-light.png)</sub>

</details>

They share one modulation model — eight macros and a matrix you connect by dragging a
source onto a knob — one frame (Play · Edit · Matrix; Tympanum's Kit · Mixer · Matrix), and
the project's undo. Firmus, the simple synth every new track starts with, makes thirteen.
