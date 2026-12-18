# tools/listen: the owner's listening pages

Two pages, both opened from a folder on disk (no server, no network):

- `escuchar.html` + `escuchar.js`: **the listening page for any instrument.** Per note, every
  version side by side with its spectrogram, a blind A/B against the real take (several rounds,
  «¿qué te delató?» after each answer), a 1-5 rating and a comment per version, the steps of
  the pass one by one, and a summary he copies or downloads. Every word that names the
  instrument, every clip and every question comes from the folder's `datos.js`. The page has no
  instrument-specific text in it.
- `abx.html` + `abx_blind.py`: a plain blind ABX between two renders (Arcus's).

The protocol these pages carry is `docs/MODELLING.md` M47. The artificial listener that should
run **before** a folder is built is `python tools/soundlab/lab.py listen <manifest.json>` (M38-M46):
the owner's time is for what the measurements cannot settle.

## A folder for any instrument

```
<folder>/
  escuchar.html, escuchar.js     copied from here
  datos.js                       window.ESCUCHA_DATA = { ... };
  <folder id>/<clip>.wav         one subfolder per note or phrase
  img/<folder id>--<clip>.jpg    written by spectrograms.py
  LEEME.md                       what he is listening to, in Spanish
```

`datos.js` holds one object:

| key | what |
|---|---|
| `title`, `subtitle` | the page's heading |
| `storage_key` | the `localStorage` key his answers are kept under; change it per pass so old answers don't load into a new folder |
| `reference` | the column the blind test compares against (usually `"real"`) |
| `columns` | `[{key, label, kbd}]`: the versions shown side by side, in order, each with its key on the keyboard |
| `blind` | the column keys the blind test may pit against `reference`; the first is the main one |
| `rate_question` | the text above the 1-5 ratings |
| `steps`, `steps_title`, `steps_help` | `[{key, version, label, desc}]`: the pass's steps, each a clip `<key>.wav` in the folders that have it; keys 1-9 play them |
| `best_question`, `best_from` | «¿cuál es la mejor?», offered over `best_from`'s columns plus the steps |
| `questions` | `[{id, label, opts}]`: the questions asked on every folder (attack, release, ...) |
| `general`, `general_placeholder` | the closing questions on the summary page |
| `folders` | `[{id, title, ref, room, focus, extra, steps, warn, dur, held, clips}]`: `clips` is `{column key: {file}}`, `extra` more questions for this folder only, `held` the second the held note ends (drawn on the pictures), `dur` written by `spectrograms.py` |

A subject writes it with its own script. The saxophone's is
`tools/soundlab/subjects/winds-sax/listen.py` (`write_data`), the model for a new one. Its
`FOLDER_TEXT` holds the folders' Spanish texts, `STEP_DESC` the steps', and `--aire 02:9` shows how
an extra clip (a control set away from its default) joins one folder as a step.

Every clip in a folder is matched to one loudness (−23 LUFS integrated) before it is written, and
the real take keeps its room. Name the room in `room`, since a room's tail is not the instrument
(M43).

## The pictures

```
python -I tools/listen/spectrograms.py <folder> [--fmax 6000]
```

Writes `img/<id>--<clip>.jpg`, with one time scale and one dB range per folder, and writes each
folder's `dur` back into `datos.js`. Needs numpy, matplotlib and Pillow (the sound lab's
environment).

## Checking the page

Open it in headless Chrome with an `onerror` trap before sending it (M27). A page that throws
shows him nothing. Never declare `top` or `name` at a script's top level: they are the window's
own.

## The zip for the chat

```
python -I tools/listen/chat_zip.py <folder> <out.zip> [--limit-mb 30]
```

Copies the folder beside the zip, leaving out `_*`, `*.bak` and `pairs.json`. It converts every
24- or 32-bit WAV to 16-bit with TPDF dither (a fixed seed, so two runs give the same bytes),
zips at deflate level 9, and exits 1 if the zip is over the limit (30 MB is what the chat
takes). If it is over the limit, shorten the clips or drop a folder. Do not lower the bit
depth further.
