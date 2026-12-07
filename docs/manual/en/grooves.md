# Grooves: a drum library of our own, and your own grooves

*Cantus 0.1.0-beta.22 · [Leer en español](../es/grooves.md) · back to the [manual](README.md)*

Cantus comes with a library of drum **grooves**: patterns a drummer plays for a verse, a
chorus, a bridge, an intro, an ending, and fills of a beat, half a bar, a bar or two. They
are written for Cantus and free forever (CC0), in 25 styles — worship (4/4 and the 6/8
ballad), gospel, pop, rock, hard rock and metal, punk, country, funk, soul and R&B,
hip-hop, trap, house, techno, drum and bass, reggae, ska, cumbia, bossa nova, samba, jazz
swing, blues shuffle, slow blues in 12/8, march and waltz. Every one is playable by a
drummer with two hands and two feet, with ghost notes, accents and a human hand.

A groove is not tied to a kit: its rows are the kick, the snare (and its rimshot,
cross-stick, flam…), the hi-hat closed, half-open, open or by the foot, the toms by height,
the cymbals. When you place it, each of them goes to the right key of **your** drum track —
Tympanum, Pulsus, a General MIDI kit, a plug-in with drum names.

## The Grooves panel

Open it from the sound browser's **Grooves** tab (it opens as a tab beside the browser), from
**View ▸ Panels ▸ Grooves**, from **Open Grooves** in a drum track's clip menu or the piano
roll's menu, or from the command palette (**Ctrl+Shift+P**, *Grooves*).

- **Search** by style, tag or name; filter by **metre**, **feel** (straight, swing, shuffle)
  and **tempo** (only what is written for the song's tempo), by **section**, and by
  **intensity** (click a bar; Shift+click a range).
- The styles sit on their shelves (Church, Pop and rock, Soul and urban, Electronic, Latin
  and Caribbean, Jazz and blues, Traditional). Click a style to open it: its grooves by
  section, each with its length, tempo range, intensity and a picture of its strokes
  (cymbals above, snare and toms in the middle, kick below — taller is louder).
- **Hear it**: the round button on a row plays it through the **selected drum track** — its
  kit and its effects — at the song's tempo, looping. Click again (or **Stop** at the foot)
  to stop. **Heard on** at the foot chooses the track: the selected drum track, any other drum
  track of the song, or a new Tympanum — choosing one while a groove plays hears it there.

## Placing a groove

- **Drag** a groove onto the arrangement: onto a drum track, it becomes a clip there; onto
  any other row (or under the last), on a new Tympanum track. Onto the **piano roll** or the
  **drum grid**, its notes go into the clip you are editing, at the bar under the pointer.
- **Double-click** a groove: it goes at the playhead, on the selected drum track (else a new
  one).

Each placement is **one undo step**. If your kit has no piece for a stroke (a shaker on a
drum kit), the panel says which ones were left out; a part a drummer would play on another
piece is played there (a cowbell part on the ride's bell, a clave on a cross-stick).

## Your own grooves

- **Save as groove…**: in the piano roll's menu (the selected notes, or the whole clip) and
  in a clip's right-click menu. Give it a name, a style, a section and tags; it is saved in
  your library and shows under **My grooves** in every project. What you played keeps its
  feel: each stroke sits on its grid with its own small push or lag.
- A saved groove's right-click menu: **Rename and tag…**, **Export as .mid…**, **Show the
  file**, **Delete**.
- **Import a .mid** (the button in the panel's head, or drop the file on the panel): its
  notes become one of your grooves — the keys read through the selected drum track's kit,
  else the General MIDI map.

Your grooves are text files in Cantus's data folder (`grooves/`), one per groove, readable
and easy to back up or share.
