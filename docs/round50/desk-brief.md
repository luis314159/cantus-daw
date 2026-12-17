# Brief: the desk builder (r50/desk)

Read `CLAUDE.md`, `docs/round50/BUILDING.md`, the boards `audio-stops`, `monitor-A` and `about` in
`docs/round50/design/`, and `docs/BACKLOG-excellence.md` §6p (what the users asked).

## 1 · An interface that stops (ADR 0192, yours to write)
Today `audio_setup/apply.rs::auto_restart` restarts once and, within a minute, leaves the same
button. Build a recovery instead:
- A pure state machine in its own file (`audio_setup/recover.rs`): given what the device is, what
  it was opened with and what it supports, an ordered, short list of ways to open it (the same
  again; a buffer of 512, or the next larger one; the device's own rate; the other driver *mode*
  of the same device). Never another interface, never an ASIO driver whose interface is not
  plugged in, never the same way twice. Clock and device are injected, so tests need no hardware.
- A way **works** only when the device calls back steadily for a couple of seconds: opening
  without an error is not enough.
- If a take is being recorded, it is finished and saved **first**, then the tries start. The song
  is never touched.
- While it tries: board state 1 (what it is trying, n of m). Works: board state 2, and that way is
  remembered in the interface's own profile. Nothing worked: board state 3, with *Try again*,
  *Use the speakers* and *Copy report*; keep listening, and open it by itself when it answers.
- The title “Windows gets no sound from it either” may only be said when that was really tested
  (a plain shared-mode open got no callbacks). Otherwise say what is known. On Linux and macOS
  name the system's own layer. Steps name only what applies (no ASIO advice where no ASIO
  driver for it is installed or on another system).
- The report holds the audio equipment, the ways tried and their errors. Never the song, file
  names, the user's name or folders: test that.
- The user can cancel, and a change of device by hand ends the recovery.

## 2 · Monitor on the mixer strip
`MonitorMode` (No / Auto / Yes) exists on the track's input and is edited in
`views/inspector_record.rs`. Add the headphones button of board A beside M and S, only on strips
fed by a track with an audio input. A click goes No → Auto → Yes; the right click opens the menu.
A strip fed by several such tracks sets them all in one undo step, and shows when they differ.
Same command, words, MIDI learn and AccessKit manners as M and S. The narrowest strips must still
fit. The icon is drawn by the kit, in the family of its line icons.

## 3 · The community in *About*
The band of board `about`: who asked for something that shipped, by GitHub user name, with what it
was and the version. One small table in code, beside a test that it agrees with the *Shipped*
table of `COMMUNITY.md`; empty table, no band. `@kurotansan` (notes from one track to another)
goes into both tables with this round's release, 0.1.0-beta.25 — add them now. Nobody in the list is
there without being public in `COMMUNITY.md` already. A click opens the GitHub profile in the
browser, as the window's other links do.

## Order
Recovery first (tests, then code), then Monitor, then About. Commit each on its own. Photograph
every state (`cargo run -p cantus-ui --example shoot -- <dir> …`, or a small example of your own)
into `docs/round50/desk/`, look at them beside the boards, and correct what differs. Add the
steps only real hardware can confirm to `docs/beta-checklist.md`, with its boxes unticked.
