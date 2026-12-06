# Round 45 — `roll-views`: the same notes, other views (ADR 0172; schema 94)

Base: `r45/roll` at **2e6c062aa** ("ADR 0170 and the types"). Worktree
`C:\projects\daw-r45\roll-views`, branch `r45/roll-views`. Read `docs/round45/BUILDING.md`,
`CLAUDE.md`, ADR 0170, `research/ui/playing-profile-verified.md`, and the types:
`cantus-core/src/play_profile.rs` (`TechId` on MIDI 2.0 codes + a Cantus range + a track's own,
`Group`, `Tech`, `NoteTech` — `Copy`, 32 bytes), `play_profile_inst.rs` (`PlayProfile`,
`profile_of`, `keep()`), `play_profile_map.rs` (`TechMap`, `SetTechMap`); `Note::tech`,
`NoteEvent::tech`, `Command::SetNoteTech`. BACKLOG §3e "One piano roll that adapts to each
instrument" is the spec ("Other views of the same notes, not other editors"; "Playing it live").

**`roll` keeps building on `r45/roll`** (the profiles per instrument, the engine's delivery, the
guitar and Arcus techniques, all of `views/piano_roll*.rs`). Never edit its files; if you need a
hook in the piano roll (a view switch, a lane), ask the integrator, who arranges it with `roll`.
Merge `r45/roll` into your branch when `roll` tells the integrator a new base is ready — never
rebase.

**What to build:**

1. **Tablature** for the guitar and the bass: each note's string and fret (from the profile's
   tuning and the note's `string` technique where set; otherwise the lowest-position fingering
   rule — research how Guitar Pro and MuseScore choose, and say which rule and why in ADR 0172),
   as a **view of the same notes** (a switch in the editor, or a tab lane under the roll —
   design sheet first, shots in `docs/round45/roll-views/`), techniques as tab marks (PM, X,
   harmonics <12>, slides /\, bends with their amount, h/p), editing in the tab edits the notes
   (typing a fret number on a string moves the note to that pitch; one undo step each).
2. **The drum grid with its names**: a kit's notes as named rows (the profile's key names:
   Tympanum, Pulsus, General MIDI for hosted drums, a user map), only the used rows by default;
   the same notes as the roll.
3. **The score's technique marks** (`views/score_*.rs`): staccato, tenuto, accent, harmonics,
   pizz./arco, col legno, palm mute, dead notes (x note heads), strums (arpeggio marks with
   direction) — standard engraving (Gould, *Behind Bars*; cite).
4. **MusicXML's techniques**, read and written (`<technical>`: `<harmonic>`, `<fingering>`,
   `<string>`/`<fret>`, `<hammer-on>`, `<pull-off>`, `<bend>`, `<palm-mute>` via `<other-technical>`
   where the standard lacks it; `<articulations>`), **tested with files from outside**: MusicXML 4.0's
   own samples (W3C) and real exports from MuseScore and Guitar Pro (CC-licensed or the spec's).
5. **The MCP server's tools** for techniques (`cantus-ai`): read a clip's techniques, set them on
   notes, list a track's profile; `mcp-tools-list.json` golden updated on purpose.
6. **Playing it live**: a key-switch zone (configurable keys, hidden in the roll) and a pedal/CC
   choose the technique while recording; recorded notes carry it.
7. **Cubase's Expression Map import** if it fits (`.expressionmap` XML → a `TechMap`), tested with
   real files; otherwise say so in the report — it then goes to BACKLOG, not silence.

**Done when:** a guitar part written in the piano roll reads correctly as tab and as score with its
techniques, and an edit in the tab is the same edit in the roll (an e2e through
`CantusApp::assemble`); a drum part shows named rows; a MusicXML file from MuseScore with
techniques imports and exports without losing them; the MCP tools round-trip; a recorded
key-switched part keeps its techniques; `docs/round45/roll-views.md`.
