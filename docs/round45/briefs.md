# Round 45 — the builders' briefs

Read `docs/round45/BUILDING.md` first (ownership, numbers, rules), then `CLAUDE.md`, the BACKLOG
item and the research your brief names. Each **done when** is the owner's bar; what only his
ears or eyes settle is handed to him through the integrator, never decided for him.

## `roll` — one piano roll that adapts to each instrument (ADRs 0170, 0171; schema 91–93)

**The owner, 2026-11-24:** *"que cada instrumento se pueda tocar o programar lo más cercano a lo
real de manera sencilla"*. He plays guitar: palm mutes, dead notes and strums must be easy. Read
BACKLOG §3e from "One piano roll that adapts to each instrument" to its *Done when* — it is the
spec. Today a note's articulation is a closed list (`Articulation` in
`cantus-core/src/note_art.rs`, ADR 0158), the same for every instrument.

1. **Verify before deciding** (`research/ui/playing-profile-verified.md`): Cubase's Expression
   Maps, Logic's Articulation Sets, Studio One's Sound Variations, Reaticulate, Spitfire's UACC,
   and the **MIDI 2.0 Note-On Orchestral Articulation Profile (M2-123-UM v1.0)**: its
   categories, its articulation codes and the note-on attribute's layout, from the published
   document (cite page and table). What a technique is in each, how combined techniques work,
   what is per note against per range, and how each shows a technique on a note. Mark every
   claim verified or not.
2. **ADR 0170 and the model.** One piano roll, adaptive; no editor per instrument (verify the
   BACKLOG's reasoning). An instrument's **playing profile**: its techniques as an **open set of
   ids** (MIDI 2.0's codes where the profile has them, a Cantus range beside them for what it
   lacks — the guitar's), techniques that combine (palm mute + harmonic, ponticello + tremolo),
   each technique's parameters (a bend's amount, a slide's target), continuous expressions, key
   names (drums; a key-switch zone hidden), and tools. The note's techniques must stay
   real-time safe on their way to the instrument (no allocation; `NoteEvent` is `Copy` today).
   **A model change, migrated:** the seven `Articulation`s, `Bow`, `BowStart`, `BowPart` and
   `string` become techniques of the bowed and recorded-string profiles; every old fixture
   loads and plays to the bit (schema 91+, fixtures, a migration, undo-fuzz arms for every new
   command). **Commit the ADR and the types first, and tell the integrator** — `roll-views`
   starts from that commit.
3. **Profiles for every native instrument:** Arcus (bowed), Exemplar's recorded strings and its
   plucked/guitar presets, Chorda (pedals, una corda as what they are), Tympanum and Pulsus (key
   names, the drum grid's rows), the synths (a plain profile). A hosted plug-in gets a **map the
   user makes** (key-switch, CC, program change per technique), stored with the track.
4. **The instruments play them (ADR 0171).** The engine delivers a note's techniques
   (`InstrumentUnit::note_art`'s path, widened). **A guitar that answers:** Exemplar's built-in
   pluck (Karplus–Strong, `exemplar_builtin.rs`) and its guitar presets play **palm mute, dead
   note, natural harmonic, slide, bend, hammer-on/pull-off**, measured against a recorded guitar
   (find a CC0/CC BY reference, ADR 0042) and listened to. Arcus keeps every sound it has.
   **Null:** a note without techniques plays to the bit as before; no golden moves (if one must,
   `DSP_VERSION` 26 in one commit with the measured size).
5. **The piano roll** (a design sheet to the owner first — shoot it, put it in
   `docs/round45/roll/`, tell the integrator, and build on while he looks):
   - a technique brush in the toolbar (what you draw takes it); a held key while drawing (M palm
     mute, X dead note — check the keymap for collisions); the last technique stays chosen;
   - a technique lane under the roll, painted across notes like a CC lane;
   - each note shows its technique as a glyph and colour, never as text that collides (zoom in
     and out, 100 % and 125 %, every theme pair);
   - **the strum tool:** a selected chord, or a drawn line, becomes a down or up strum with its
     spread between strings, accent and humanise; rhythm painted from a strip of ↓↑ strokes;
   - copy and paste between instruments keeps every technique the target understands and
     **reports** the others (a toast, not silence).
6. **Done when:** a strummed guitar part with palm mutes and dead notes is written with the
   brush, the held keys and the strum tool, and sounds as meant through `CantusApp::assemble`
   (an e2e test that renders it and measures the palm mute's shorter, darker note and the dead
   note's pitchless click); a violin part with harmonics and col legno on Arcus the same way;
   a part copied between instruments reports what it dropped; old projects load unchanged;
   the owner's ear on a listening page (`F:\projects\cantus-work\listen\r45-roll\`) — "faster
   than Cubase or Logic" is his to say, so give him the steps beside the sound.

## `roll-views` — the same notes, other views (wave 2; ADR 0172; schema 94)

Starts from `roll`'s ADR-and-types commit. Brief written by the integrator when it starts.
Scope: tablature for guitar and bass (string and fret per note, a tab lane), the drum grid with
its names, the score's technique marks, MusicXML's techniques (tested with MusicXML files from
outside — the W3C samples or MuseScore's exports), the MCP server's tools for techniques, a
technique chosen live while recording (a key-switch zone, a pedal), and Cubase's Expression Map
import if it fits (tested with real `.expressionmap` files).

## `tympanum` — model 7's golden, then the struck cymbals (ADRs 0173, 0174; `DSP_VERSION` 25)

Read `docs/MODELLING.md` whole, `docs/round43/tympanum.md` (its last sections: "What model 7 is
not guarded by: a golden" and the plate), ADRs 0168 and 0169, and
`research/cymbals-model7/` (README, `design/DESIGN.md`, `design/BRIEF.md`, the reports — the
verifiers overturned five claims; the corrections in the round-43 log stand).

1. **The golden first, before any more tuning.** A pinned hash of model 7's struck kit (each
   piece, live and baked, at more than one velocity, offline at two block sizes), the
   `DSP_VERSION` bump to 25 in the same commit, and the measured size of the change
   (`CANTUS_GOLDEN_DUMP`). Models 5 and 6's goldens stay to the bit. ADR 0173 (or 0168's
   amendment) says what the golden covers and what it does not.
2. **The struck cymbals**, in the design's order (the ride's bow first): the plate
   (`pulsus_struck_plate*.rs`, built in round 43 and referenced by no kit) wired into the kit
   behind model 7 — `struck::kit::stands_in` extended to the cymbal tables, the main and side
   lanes — then the bell and the edge, the hi-hat (closed, open, foot; the pedal's position as
   a continuous control), the crashes and the china if the design reaches them. Every MODELLING
   gate before a delivery; the judges are `cells.py` and `pair.py --plate` on stretches of time,
   both mics summed, **before** any sound goes to the owner.
3. **Deliveries to the owner's ear** as they become listenable: a listening page with the
   recording, the tables (model 1) and the struck plate, and a blind ABX, under
   `F:\projects\cantus-work\listen\r45-tympanum\`; tell the integrator what he should listen to
   and what question each page asks.
4. **The model stays experimental and opt-in** (memory `decision-struck-drums-experimental`)
   until the owner says otherwise; the default kit (model 1) does not change by a bit.
5. **Done when:** the golden guards model 7; the ride, the hi-hat and the crash play struck
   under model 7 through a `Unit` and through `CantusApp::assemble` (extend
   `the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums`); the cost of a
   full struck kit is measured side by side (the integrator re-measures quiet); the bake covers
   the plates (ADR 0169); the owner has the pages. The snare's joint fit (round 43's log, "the
   next serious step for the snare is in the fitter") only after all that, if time remains.

## `polish` — each unit's own display against the same rules, then a review per family (ADR 0175)

Read `docs/round44/polish.md` whole (its §7–8 and "Moved to round 45"), the private reviews
`F:\projects\cantus-work\fl-research\review2-*.md` and `review3-*.md` (pictures and coordinates),
the FL study's `README.md` and `comparativa-r44.md` there, ADR 0024 and the kit, and memories
`ui-quality-bar`, `feedback-desk-restraint`, `feedback-plugin-personality`,
`feedback-themes-legible`.

1. **Items 1–7 of "Moved to round 45", unit by unit**: words crossed by curves and guides;
   contrast inside units' own painters (measure on the glyph body, not the peak pixel —
   `tools/polish/contrast.py`); the mixer's and Paper's small inks; small SemiBold at 125 %
   (the «i»'s dot and accents — a cure in how the face is rasterised at that size, measured);
   Tympanum's stage blank in the first frame of each theme; Spanish, one word per concept (and
   the inspector's Spanish strip view shot); the layout items. Each unit's display redrawn
   against the same written rules — **write the rules into ADR 0175 first** (curves never cross
   words, text at 4.5:1 and marks at 3:1 on the glyph body in every theme, no cut figure, one
   word per concept), then a checker in `tools/shots/check_units.py` that measures them on the
   shots, then the units.
2. **Then one review per family** (effects; instruments; views) on fresh shots of every theme
   pair at 100 % and 125 % — at most three read-only reviewers; fix what they find; a second
   pass only on the delta.
3. **The small debts:**
   - **one lock for every test that installs a theme** (today one test dodges it by measuring
     again): extend `tools/test/theme_turns.py`'s turn to every binary that applies a theme,
     and remove the dodge;
   - **item 45, the light themes' knob glow**: a Python mock-up of the two looks on every light
     theme for the owner (to `docs/round45/polish/`), then the kit's knob goldens changed on
     purpose after his word;
   - **item 46, Tabula**: a right-click menu on a pedal (remove, duplicate, bypass, move to a
     lane), dragging a pedal off the board removes it, a small ✕ on hover — each one
     `RemovePedal` command, undone in one step; `tabula.pedal.none` in the Spanish the rest
     uses; Fragor's five circuits under `C::Guitar` first, with a test that `tabula::shelves()`
     shows them there;
   - **the arrangement's icons on the mixer's strips** (the owner, 2026-12-05): a strip shows
     the icon of the track routed to it (the same glyph, `Track::icon()` and the user's chosen
     glyph), and a strip with no track or several tracks gets a sensible rule (decide, write it
     in ADR 0175; a strip's own icon if needed, schema 96). A Python or shot mock-up to the
     owner first.
4. **Item 8, the blind rematch against FL**, after `fl-study`'s findings are approved: the same
   method as round 43's rematch (`docs/round43/polish.md`).
5. **Done when:** the checker passes on every unit in every theme pair at 100 % and 125 %; the
   family reviews converge; the debts are closed with tests (Tabula's gestures through
   `CantusApp::assemble`); the owner has the mock-ups and the rematch result.

## `fl-study` — what FL does better, from the owner's screenshots (no cargo)

BACKLOG §6l.G item 44. The pictures are in `C:\Users\luis1\Downloads\fl_fotos\` — **never copy
one into the repository** (`docs/BETA.md`); crops for your notes go to
`F:\projects\cantus-work\fl-research\r45\`. For each picture: what FL does better than Cantus
today in look, workflow and what a unit shows, as measured items (sizes, contrast, spacing,
counts of clicks) with the file's name; compare against Cantus's shots of the same view
(`cargo run -p cantus-ui --example shoot` is run for you by `polish` or the integrator — ask; or
use the latest shots in `F:\projects\cantus-work\fl-research\shots\`). Each item names the
section it belongs to (§6j look, §6l, §6h unit skins) and gets a Python mock-up for the owner
before anyone codes it. Write `docs/round45/fl-study.md` (words only) and append the items to
BACKLOG §6l.G item 44.

## `input-well` — if a front ends early (ADR 0176; schema 97)

BACKLOG §6l.F item 43 with the owner's FL panel (`mixer_externalaudio.png`): the input well
on every strip, the menu grouped by driver and width, the recording pickup pre/post effects
(ADR 0025 in mind), delay compensation beside it, the output menu on the same row; an empty
strip's well makes an armed audio track in one undo step; *Add inputs…*; the e2e with a fake
8-input device. Brief written by the integrator when it starts.
