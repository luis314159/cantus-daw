# Shorts: vertical how-to videos of Cantus (TikTok, Reels, YouTube Shorts)

A short is a 30-odd-second vertical video (1080 × 1920, 30 fps, H.264 + AAC, −14 LUFS) that
shows one thing being done in the real program. Nothing is mocked up. The picture is the app
itself: `CantusApp::assemble` and the real engine, filmed by
[`crates/cantus-ui/examples/film.rs`](../../../crates/cantus-ui/examples/film.rs) with a drawn
cursor sending real egui events. The titles are an HTML page drawn over the picture.
The scripts for the next shorts are in `F:\projects\cantus-work\difusion\guiones-shorts.md`
(kept outside the repository, with the other outreach material).

## Making one

```sh
# once per change to film.rs (the ML helper too, for the stems short)
bash tools/build/slot.sh cargo build --release -j 2 -p cantus-ui --example film -p cantus-ml --bins
# the whole short, or one step: film | titles | cut | all
bash tools/video/shorts/make.sh stems es all
bash tools/video/shorts/make.sh stems en all
```

The output goes to `$WORK/shorts/<short>-<lang>/cantus-<short>-<lang>.mp4`, where `$WORK` is
`F:/projects/video-work` by default. Each step:

1. **film**: `film.exe --scene v-<short> --lang <lang> --fps 30 --scale 2 --frame 1080x1350`
   writes the picture as PNG frames (a 1080 × 1350 frame: the camera at 4:5, two pixels a
   point), the scene's own sound as a WAV, and `v-<short>.json`. The JSON holds the frame
   count and the times the scene noted (`d.note`), such as when each part was soloed.
2. **titles**: [`render.mjs`](render.mjs) renders [`short.html`](short.html) with
   [`short.js`](short.js) and [`short.css`](short.css) to transparent 1080 × 1920 PNG frames
   with headless Chrome (`web/tools/cdp.mjs`). Each caption starts at a fixed second, or at
   one of the times named in the scene's JSON, so the words follow what the film did.
3. **cut**: [`make.sh`](make.sh) lays the picture at y 300 under the titles. It brings the
   sound to −14 LUFS with one measured gain and a limiter at 0.84 (no dynamic levelling: it
   truncated the tail), fades it out over 1.2 s, and encodes at a constant 30 fps.

Run `--still <s>` on `render.mjs` for single title frames. A contact sheet of a cut:
`ffmpeg -i cut.mp4 -vf "fps=1/2,scale=270:-1,tile=8x2" -frames:v 1 sheet.png`.

## Adding a short

1. A take in `film.rs`, named `v-<short>`: a `take_<short>(o)` function and a line in
   `TAKES`. Scenes starting with `v-` run only when named.
   - Use the `Director`'s gestures: `go`, `click`, `right_click`, `text`/`text_in` to find a
     painted word, `header_button`, `track_named`.
   - Use its camera: `fit`, `frame_to`, `cut_to`.
   - Use its time: `idle`, `until`, `frames_for`, and `held` for work that must not show.
   - Note each moment a caption hangs on with `d.note("<name>_at", seconds)`.
2. The short's band, captions and credit in `SHORTS` in `short.js`, both languages.
3. Keep every word inside the phones' safe zone, x 64–930 and y 150–1540. The apps cover the
   top ~130 px, the bottom ~370 px and a column on the right.
4. Look at the cut: the contact sheet, the frame count (seconds × 30), ffprobe, and ebur128.

## What a take needs on the machine

- **The song:** the stems short plays Josh Woodward's *Morning Blue* (CC BY 3.0, from the
  Free Music Archive; the credit is on the end card and goes in every post's description).
  It is read from `CANTUS_SHORTS_SONG`, by default `F:\projects\video-work\shorts\src\Morning Blue.wav`.
  Music is never committed (ADR 0030).
- **The AI models:** they are copied from the ones a person installed
  (`%LOCALAPPDATA%\Cantus\Models`, or `CANTUS_FILM_MODELS`) into the scene's data folder
  before the app starts, so the dialog opens on an installed model. The stems short finds the
  helper through `CANTUS_ML_EXE`, which `make.sh` sets.
- **Tools:** ffmpeg (the launch video's pinned build under `$WORK/tools/ffmpeg`, or `FF=`),
  Node, Chrome (for `cdp.mjs`), and Python for the small calculations in `make.sh`.

## Lessons the first short paid for

- **A frame can take seconds to paint on a busy machine** (2.5 s each while another
  session's suite ran). Anything timed against real work cannot sit behind a fixed number of
  frames. The stems short's sped-up wait starts at the click and takes a frame each time the
  run's progress passes the next sixtieth. Its badge shows how much faster than real time it
  ran (`lapse_speed`).
- **Measure a wait from the gesture that starts it,** not from after the frames shown
  meanwhile: the first measure said 4 s for a 140 s separation. Better still, leave
  machine-dependent seconds out of the captions.
- **Copy the models before `assemble`:** the app reads its models at start-up; copied after,
  the dialog asks to download them.
- **Fold the editors' pane** and set heights through `menus::fit_window`. A track's height
  is a multiplier, and rows run past the pane otherwise.
- **Check each stem of the song** before the take: silent ones (this song's piano and
  "other") make dead solos.
