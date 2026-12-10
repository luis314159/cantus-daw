# The desk, audited: knobs, mixer, arrangement, channel rack

*2026-12-09. The owner asked: «ve si puedes hacer mejoras para la mixer y arrangement y el channel
rack (en especial los knobs)». This is a written, illustrated audit. It contains no code. The
proposals ranked highest are listed at the end (§6) for the designer to draw in Penpot. The owner
approves those drawings, and only then are they built.*

**Pictures in this folder**

| File | What it shows |
|---|---|
| `compare-knobs.png` | The knobs: FL and Cantus at the same scale, 1:1 and 3–4×, with measurements. |
| `compare-mixer.png` | Wide and Compact strips, plus a 2× strip head. |
| `compare-arrangement.png` | Headers and clips, 2× headers, and a whole song. |
| `compare-rack.png` | The rack, plus rows at 2×. |
| `knob-idea-desk.png` | Idea 1: the calm desk knob on a socket plate. 1:1 and 3×, all six states, three themes. |
| `knob-idea-rack.png` | Idea 2: one plain knob for the rack row. 1:1 and 3×, the states, three themes. |

The numbers in yellow on the pictures match the numbers in the sections below.

## 0. Sources and caveats

**FL Studio 24.1.2.** The owner's own captures from 2026-11-04 (1920 × 1020 at 100 %), taken from
the main tree's untracked folder `research/ui/fl-look-2026-11/screenshots/`. The integration
tree's copy of that folder holds only `notes.md`. For Compact strips and the step keys I used
Image-Line's manual pictures in `research/ui/screenshots/fl-studio/` (06, 12).

**Cantus.** The newest real captures at 100 % in the default theme, Slate Lapis Calm:

| View | Capture | Notes |
|---|---|---|
| Mixer, Wide | round 46, `docs/round46/input-well/panel-es-100.png` | |
| Mixer, Compact | round 47, `docs/round47/inserts/face-discrimen-es-night-100-before.png` | |
| Arrangement | the same round-47 shot | Only 8 tracks and 5 bars show: the mixer and a plug-in cover the rest. |
| Arrangement, whole song | round 40, `docs/images/window-night.png` | Lapis Intense theme. |
| Channel rack | round 40, `docs/images/rack.png` | Lapis Intense theme. |

- **No rack capture from round 43 or later exists.** Round 43 changed the rack's mini knob (cap 15
  of 20 pt). Before a rack design is approved, render the rack with `shoot` in Calm, Lapis Night
  and Paper. I did not, because the brief forbids cargo on this shared machine.
- **The brief's defaults differ from the code.** The brief said Graphite and Graphite-with-light
  are the mixer's defaults. The integration tree (`kit/appearance.rs`) says otherwise:
  - the mixer knob (desk knob) defaults to **Sphere** (`DeskKnob::Flat`, the owner's choice of
    2026-11-30, «plata + calma + esfera»);
  - the finish defaults to **Glow** with no line on dark themes (its halo ×0.75, 2026-12-06), and
    **Crisp** with the *Fine 1* line on light themes;
  - the fader defaults to **Studio** (2026-12-02).

  This audit takes the code as the truth.

## 1. Knobs (first)

### 1.1 What exists today

**Kit sizes.** `kit/knob.rs` holds the ring diameter at 100 %. Slate draws them a little smaller,
using its `geo` table in `kit/knob_slate.rs`.

| Size | Ring (`knob.rs`) | Slate | Where |
|---|---|---|---|
| Mini | 20 | 20; cap 15, groove 1.5 | Mixer strips and rack rows |
| S | 28 | 28 | |
| M | 36 | 32 | |
| Ml | 44 | 42 | |
| L | 56 | 52 | |
| XL | 80 | 76 | |

**The mixer knob scales with the strip.** Its radius is 9 pt in Compact (Ø18), 13 in Wide (Ø26)
and 14 in Large (Ø28) (`mixer_rows::preview_knob`).

**Families**

| Family | Where it lives | What it is |
|---|---|---|
| Kit knob | `knob.rs`, round 37 | The object knob: a cylinder in a well. |
| Slate knob | `knob_slate::paint` | A groove, a value arc drawn from the default *at all times*, a lit cap and a pointer. Every Slate surface uses it, including the **rack rows**, through `kit::widgets::Param` with `KnobSize::Mini` (`channel_rack.rs` 920–992). |
| Desk designs | mixer only (`desk_knob` in `mixer_rows.rs`) | **Sphere** (default), Graphite, Silver, Console, Lapis. |

**What is already a user setting** (Settings ▸ Appearance):

- the desk knob's design (the five desk designs above);
- the Sphere's finish, *Glow* or *Crisp*, chosen separately for dark and light themes;
- the *Line round the light*: None, Fine 1 or Fine 2;
- the fader cap: Studio, Metal, Chrome, Graphite, Console, Lapis or Ivory.

**Behaviours.** Every knob grows 8 % under the hand (round 44), and the default value is magnetic
(Alt drags through it).

**Not a setting, and on a separate design:** the rack's knob does not follow the desk setting at
all.

### 1.2 What loses to FL, and why (`compare-knobs.png`)

1. **The value relationship is inverted.** FL raises a body out of a sunk plate. Cantus sinks a dark
   ball into a hole. Grey levels (0–255) measured across the centre of a Wide pan knob:

   | | Around the knob | Body | Strip | Marks |
   |---|---|---|---|---|
   | FL | plate 52, socket line 45 | 64–71, lit at the top | 71 | 1–2 px edge at 41–47 |
   | Cantus Sphere/Glow | dish 35–39, 4 px wide (1) | 51–61 | 60 | pointer 188 |

   Repeated across twenty strips, Cantus's knobs make a row of black holes, each with a white
   tick. FL's make a row of quiet domes. The FL Compact body is even *lighter* than its strip
   (92 against 77).

2. **Marks at rest.** A centred Cantus pan knob shows three marks: the dark dish (1), a bright
   pointer at 10:1 (2), and the bipolar centre dot (3). Its arc, in a saturated accent (cyan or
   blue), shows whenever the pan is off centre (4).

   FL's centred mixer knob shows **none**. Its rack knob shows **one**: a pointer. The owner's word
   «calm» measures as *the number of things that catch the eye when nothing is happening*.

3. **Size against the strip.** The knob fills less of the strip than FL's does:

   | Strip | FL | Cantus |
   |---|---|---|
   | Wide | body Ø29, socket Ø40, in a 56 px strip (71 %) | body Ø24, dish Ø33, in a 62 px strip (53 %) |
   | Compact | socket Ø29 in a 30 px pitch (97 %) | knob Ø18 in a 32 px pitch (56 %) |

   A smaller knob with more detail reads as busier than a larger knob with less. **Caution:** the
   owner rejected a *bigger, brighter, glossier* pass. Size is offered only together with less
   detail, and drawn at both sizes so that he can choose (see `knob-idea-desk.png`).

4. **No plate.** FL's knob sits on a darker U-shaped plate. The plate gathers the LED and the knob
   into one place on the strip. Cantus's dish floats on the flat strip.

5. **Two vocabularies.** The mixer draws the Sphere. The rack draws the Slate knob: a groove, an
   arc from the default that is always lit in grey (5), a centre notch and a long pointer. FL draws
   one plain knob in both places.

   In the rack the default volume shows a lit arc of nearly 270°, so every row carries a heavy
   grey C-shape. In FL the rack knob is Ø18 with one white pointer, about 4 px long, starting at
   the rim, and a soft shadow below it.

6. **Shadow as glow.** The owner liked FL's knob shadow. FL's is one soft shadow, offset downward.
   Glow draws a dish, four halo rings, a rim lit on its lower lip and shaded on its upper edge, and
   a soft spot: five layers that read as a glow round the knob, not a shadow under it.

### 1.3 Proposals

**K1 · The calm Sphere (a third finish, «Calma»).** *Drawn in `knob-idea-desk.png`.*

- *What changes:*
  - At rest: no dish and no centre dot. The pointer is a short line from 0.48 r to 0.80 r,
    1.7 pt wide, in an ink chosen to reach **3:1** on the body (measured 3.1:1), not 10:1.
  - The value: the socket line itself (1 pt) is the value's track. Off the default it lights in
    the accent, 2 pt, between the default and the value (5.5:1 on the plate). There is no glow at
    rest.
  - Hover: the full track shows at a quiet 45 % mix, the body lifts 6 % toward the light (as
    today), and the pointer turns to the full text ink (7.1:1).
  - Drag: the lit arc gains one soft halo (alpha 0.24, blurred 1 pt), and the value appears in a
    pill.
  - Automated: the pointer and the arc turn violet (`auto`, 4.0:1 and 5.3:1), plus a 3 pt violet
    dot at six o'clock.
  - Disabled: a flat body, the pointer in the disabled ink, the socket line at half strength.
- *Why it matches or beats FL:* it has FL's restraint, with zero or one mark at rest. It also keeps
  what FL lacks: the value can always be read from the pointer at 3:1, and the lit arc shows at a
  glance any strip that is panned.
- *Risk:*
  - The body's edge is a *form* cue, under 3:1 by design. That needs ADR 0175 §4's decorative
    exception, as the Fine hairline already has. *Crisp* stays available for anyone who wants a
    3:1 edge.
  - The High contrast themes keep their classic knob, as they do today.
- *Setting:* **yes.** Add «Calma» to *Knob style* beside Glow and Crisp. Propose it as the dark
  default, after the owner's verdict on a whole window.

**K2 · A socket plate per strip head, with FL's single shadow.**

- *What changes:*
  - A rounded plate, 10–11 pt radius, 5 pt in from each strip edge, carries the knob, and the LED
    when there is one. Its colour is the strip mixed 40 % toward `well` on dark themes and 55 % on
    Paper (decorative: 1.2:1, the depth step).
  - The dish, the four halo rings and the rim arcs go. One shadow replaces them: the body's disc,
    offset 2 pt down, blurred 1.3 pt, at 50 % `inner_shadow` (35 % on Paper).
  - The socket line is 1 pt, with a lit lower lip.
- *Why:* this is FL's composition, the thing that won the comparisons («composition and calm»).
  The plate gives each strip head a focal place.
- *Risk:* a plate per strip adds a rectangle to each strip. At Compact pitch, if the plate's edge
  is too close to the strip's, the two edges merge into a stripe. The board must be judged at
  Compact.
- *Setting:* part of «Calma». No separate switch.

**K3 · The knob sized to the strip.**

- *What changes:*

  | Strip | Body | Socket | Share of the strip |
  |---|---|---|---|
  | Wide (62 pt) | Ø28 (today Ø24) | Ø37 | 60 % |
  | Compact (32 pt) | Ø20 | Ø27 | 84 % |
  | Large | Ø30 | | |

- *Why:* FL's proportion. It is also easier to hit with the mouse.
- *Risk:* the owner has rejected «bigger» before. Compact needs 6–8 pt more height, which comes from
  unboxing M and S (§2, M3). Draw both sizes in the board and let him choose.
- *Setting:* no. One proportion, chosen by the owner.

**K4 · One plain knob for the rack (and every Mini knob on the desk).** *Drawn in
`knob-idea-rack.png`.*

- *What changes:*
  - The rack's knob becomes the desk family's small knob: body Ø17 in the same 20 pt cell, a
    1 px edge, one shadow 1.6 pt low.
  - One pointer runs from 0.38 r to 0.86 r, 1.8 pt wide, in the text ink (9.3:1, readable at a
    glance as FL's is).
  - **No groove and no arc at rest.** On hover, a thin arc from the default to the value appears
    in a quiet ink (≥ 3:1). On drag the arc is in the accent; when automated, in violet.
- *Why:* the rack row becomes FL's (LED, two plain knobs), and the mixer and the rack speak one
  vocabulary.
- *Risk:*
  - Users lose the at-rest "distance from the default". The hover arc and the value tooltip
    replace it.
  - A modulated parameter still needs its rings; they stay as today.
- *Setting:* the rack's knob follows the desk setting (*Mixer and rack knobs*). Choosing Glow or
  Crisp keeps today's look.

**K5 · The lit arc in the strip's own colour (option).**

- *What changes:* when the value is off the default, the arc takes the strip's hue (raised to 3:1
  on the plate by `ensure_contrast`) instead of the global accent. Selection and focus keep the
  accent.
- *Why:* in a full mix the panned strips read by family. The accent stays for "you are here".
- *Risk:* channel hues next to each other can look like confetti. It is less likely than with the
  fader inserts, because only off-default knobs light.
- *Setting:* yes: *Knob light: accent | track colour*, defaulting to the accent.

**K6 · Paper and Night tuned, not merely recoloured.**

- *What changes:*
  - Paper: a white body lit from above, its edge `inner` mixed 30 % toward the text, the plate
    one step darker (`#D1DAF3`-ish), the pointer in the text ink, the arc in `#2443A8`.
  - Lapis Night: the body keeps the strip's blue at +13 % light at the top. Do not use a grey cap
    on blue: a neutral grey on a saturated blue reads as a hole again.
- *Risk:* none beyond checking each state at 3:1. The mock-up's notes give each ratio.

### 1.4 Ranking (knobs)

1. **K1**, the calm Sphere, with **K2**, its plate and single shadow: one board.
2. **K4**, one plain knob in the rack.
3. **K6**, Paper and Night (falls out of K1 and K4).
4. **K3**, size: decided on the drawn board.
5. **K5**, the track-colour light, as a setting.

## 2. Mixer (`compare-mixer.png`)

### 2.1 What loses to FL, and why

1. **Neutral bodies.** Every Cantus strip body is the same `#2E3847`. Only the selected strip
   changes (`#394C64`), and the hue lives only in the 24 pt band at the top.

   FL tints the *whole strip* by its colour, roughly 15–20 % of the hue into the strip value:

   | FL strip | Body colour |
   |---|---|
   | drums, blue | (52, 57, 72) |
   | hats, teal | (48, 65, 67) |
   | bus, orange | (65, 51, 45) |
   | lead, red | (72, 52, 52) |
   | master, olive | (79, 77, 57) |

   That is why FL's groups read from across the room. The tint was proposed on 2026-11-04
   (`fl-look-2026-11/notes.md` item 1) and was never built for strip bodies: `mixer_look` has
   only `sel_tint`.

2. **Colour confetti in the middle.** The Studio fader cap puts a filled square in the track's hue
   on every cap (2). Twenty caps at twenty heights scatter saturated dots across the calmest part of
   the window.

   FL keeps its caps silver and lights *only the selected* strips' caps green. The owner chose
   Studio on 2026-12-02 so that each fader is tied to its channel. With body tint (M1), that tie is
   made by the strip itself, and the cap can be quiet.

3. **Boxed words.** At rest a Wide strip shows four boxed buttons (∅, ⇄, M, S) (3) and a box round
   the EQ thumbnail (8). That is eleven separate marks in the strip head. FL's strip head has four:
   band, name, LED, knob. This is the owner's «boxed words» diagnosis.

4. **Form-like lists.** The inserts appear as bulleted words («• EQ • Comp ⚿ • Multi») (4), and
   the routing as words («4 rutas», «Bus de batería») (7).

   These carry information FL lacks, and they should stay. But they are set like a form: the same
   10 pt ink, left-aligned, in every strip.

5. **Dead area.** In Wide, empty strips 13 and 17–20 are drawn as full-height strips with fader
   grooves and nothing else (5). In Compact the whole right half is grooves.

   FL also shows unused inserts, but its strips keep their plates and LEDs, so they read as a
   bank, not as a void.

6. **No focal point.** The master is the same width and grey as any strip (6). Its band is a pale
   «M».

   FL's master is set apart: an olive tint, a wide stereo meter at the left, and a gap before
   strip 1. The eye starts there.

7. **Loud selection routing (Compact).** The strips routed to the selected one get a 1 px
   saturated orange outline the full strip height (9), and the cables are orange. With six strips
   routed, six orange verticals dominate the mixer.

8. **Meters.** Idle meters are thin black slots beside each fader. In the captures nothing plays,
   so there was nothing to judge. Cantus's wide stereo meters with peak lines remain ahead of FL
   (`notes.md`).

### 2.2 Proposals

**M1 · Strip body tint.**

- *What changes:* the strip body is the strip value mixed 10 % (Paper 8 %) toward the track hue.
  The band stays saturated. The selection adds the existing selection tint on top. Groups (a bus
  and its sources) share a hue family.
- *Why:* it is FL's single strongest gestalt cue. It makes colour a *grouping* signal, not
  confetti.
- *Risk:*
  - Text contrast on tinted bodies must stay ≥ 4.5:1. Compute the body, then `ensure_contrast`
    the inks: the theme's test across all themes already exists for this kind of check.
  - Warm hues on the dark body slide toward the "warm brown-black" the owner disliked. Cap the
    tint at 10 % and keep the base cool.
- *Setting:* **yes.** *Strip colour: band only | band and body (10 %) | band and body (18 %)*.
  Propose 10 % as the default.

**M2 · Quiet fader caps.**

- *What changes:* a new cap, «Studio — línea». It keeps Studio's charcoal body, and the track
  colour becomes a 2 pt index line instead of a filled square. The selected strip's cap shows the
  full insert. Studio stays as it is.
- *Why:* colour moves out of the middle of the window. The tie to the channel moves to the body
  (M1) and the index line.
- *Risk:* it reverses part of the owner's 2026-12-02 reason for Studio. Show both in one
  whole-window board.
- *Setting:* yes, a fader-cap choice. The owner keeps Studio unless the window board wins.

**M3 · Toggles unboxed at rest.**

- *What changes:*
  - ∅, ⇄, M and S become glyphs on the strip, with no box, in the secondary ink.
  - On hover each gets the key outline. When on, each gets its state colour as a filled key:
    M amber, S green or blue, ∅ and ⇄ the accent tint.
  - The EQ thumbnail loses its box and draws its curve straight on the plate's top edge.
- *Why:* five boxes fewer per strip, which is about a hundred fewer rectangles on a 20-strip mixer.
  A state that is *on* becomes the only box, so it is found at once.
- *Risk:* targets must keep their 20 pt hit area, so the glyphs must not shrink. Discoverability is
  helped by the hover outline and the hint line.
- *Setting:* no. This is the kit's rule for the desk.

**M4 · Inserts as a slot column, not a list.**

- *What changes:*
  - Each insert is a 14 pt row: a 4 × 4 LED in the effect's family colour, the short name, and a
    chevron on hover.
  - Empty slots are not drawn; one quiet «+» follows the last insert.
  - Compact keeps its dot count, but as LEDs in a row (on, bypassed).
- *Why:* it reads like FL's slot bank (`11-mixer-fx-slot-bank.png`), not like a form. A bypassed
  insert becomes visible.
- *Risk:* this is the same area as BACKLOG item 59 (the insert panel, round 47). Coordinate with
  that design so that the strip and the panel share one slot drawing.
- *Setting:* no.

**M5 · Unused strips as a quiet bank.**

- *What changes:*
  - A strip with no source and no routing is drawn at the strip value with no fader groove, no
    meter slot and no plate: only its number, at 40 % ink, and a «+» on hover.
  - In Compact, runs of empty strips after the last used one fold into one «+ 8 more» column.
- *Why:* it removes the void of grooves (5) and gives the eye one resting surface.
- *Risk:* FL users expect a fixed bank of numbered inserts. Keep the numbering visible.
- *Setting:* *Empty strips: show | fold* (default: show quietly).

**M6 · The master as the focal point.**

- *What changes:* the master strip is 1.5× the strip width and separated by a 6 pt gap. Its band
  is in the readout gold (`#E2B85A`, already the transport's clock ink), with dark text. Its meter
  is the tall stereo pair with LUFS under it. The other strips stay as they are.
- *Why:* every great desk has a place the eye starts. Cantus's master already carries LUFS.
- *Risk:* the width costs one strip of space at 1366 px. Check the fit in the 1366 shot.
- *Setting:* no.

**M7 · Routing highlight at 3:1, not saturated.**

- *What changes:* the routed strips get a 2 pt tick at the top of their band in the accent, plus
  the cables. The full-height orange outline goes.
- *Risk:* none.
- *Setting:* no.

### 2.3 Ranking (mixer)

1. **K1 + K2** (§1).
2. **M3**, toggles unboxed.
3. **M1**, body tint.
4. **M6**, the master as the focal point.
5. **M2**, quiet caps.
6. **M5**, quiet empty strips.
7. **M4**, slots, with item 59.
8. **M7**, the routing highlight.

## 3. Arrangement (`compare-arrangement.png`)

### 3.1 What loses to FL, and why

1. **A capsule of four buttons on every header (1).** M, S, arm and automation sit in a dark pill on
   the tinted tile. With the number, the name and the instrument line with its icon, that is seven
   marks per header at rest. FL's tile has three: name, icon, LED.
2. **Neighbour hues too close (2).** The four drum tracks are orange (173, 103, 75), tan
   (155, 116, 83), olive (154, 134, 89) and rose (148, 96, 98). Their hues are 15–25° apart, so
   they read as one warm brown slab: the owner's «saturated slabs» and «three near-identical
   reddish browns» (comparison #8, 2026-11-04). FL's palette spaces neighbours by about 60° or
   more (salmon, teal, slate blue).
3. **Clip content as dashes (3, 4).** Notes are 2 pt dashes in 44 pt rows. Drum hits are 6 × 6
   squares of equal size. This is the owner's «MIDI clips that read as barcode dashes».

   In the round-40 song (7) the drum lanes are vertical hairlines; chords are pale full-height
   slabs (8). FL draws notes in a lighter shade of the clip's own hue, with a darker name strip
   on top. Its automation clips show their filled curve.
4. **The chosen tool is a green slab (5).** It is a saturated fill outside a header or LED.
   Round 44 decided on «chosen in accent on a tint (A)». The capture shows green, so either a
   theme's accent or a regression: check it.
5. **The first clip's name band is saturated orange (6)** across the full clip width, brighter than
   any header. Section clips are cut every 8 bars (9), so each lane is a row of blocks with seams.
6. **Rows are 44 pt. FL's are 70.** Content has no room to read as music.

### 3.2 Proposals

**A1 · Header controls on demand.**

- *What changes:*
  - At rest the header shows number, name and instrument line, and **only the buttons that are
    on**: M lit amber, S lit, arm red, automation violet.
  - On hover of the row, all four appear as glyphs, with no capsule.
  - The capsule goes.
- *Why:* FL's tile is calm because it shows one LED. This shows *state*, which FL does not.
- *Risk:* discoverability. The hover shows them, and the keyboard and the hint line cover the rest.
- *Setting:* *Track buttons: always | on hover | when on* (default: when on).

**A2 · A palette spaced by hue.**

- *What changes:* new tracks take the next colour in a sequence ordered for the largest hue
  distance from the previous track. The 12 hues are the set already in the inspector's swatches,
  reordered. A drum kit split into lanes keeps *one* hue and varies its lightness (±8 % L), so it
  reads as one instrument.
- *Why:* neighbours become distinct tiles (FL's strength). Kits read as families.
- *Risk:* it touches the colours of existing projects only when tracks are made. No migration.
- *Setting:* no. The user can always recolour.

**A3 · Clip content drawn as music.**

- *What changes:*
  - **Notes:** the clip's own pitch range maps to the lane height minus a 12 pt name strip. Each
    note is at least 3 pt tall, with rounded ends, in the hue raised 35 % toward the light (3:1 on
    the clip body). Chords stack visibly.
  - **Drum hits:** vertical ticks from the bottom, their height ∝ velocity, 2 pt wide. Accents are
    taller, so the groove reads.
  - **The clip's name strip** is the hue darkened 25 %, holding the name, as FL's.
- *Why:* «you see what it does without opening it» (`notes.md`, the playlist).
- *Risk:*
  - Frame budget: the notes are cached per clip already (the clip textures). Verify with the
    frame-budget test.
  - Short rows need the 3 pt minimum.
- *Setting:* no.

**A4 · Rows of 56 pt by default.** The zoom keeps 44 and 72.

- *Why:* room for A3.
- *Risk:* fewer tracks fit on screen at 1080, about 13 instead of 16. The owner decides.
- *Setting:* the default row height, which already exists as a zoom.

**A5 · One section strip, not a band per clip.**

- *What changes:*
  - Section names live only in the section lane above the ruler (as today), at 12 pt semibold.
  - Clips do not repeat the section name, and the first clip loses its saturated band.
  - A section clip spanning several blocks draws one continuous body, with the seams as 1 pt lines
    at 20 % ink.
- *Setting:* no.

**A6 · Toolbar tools as one family (BACKLOG item 61).**

- *What changes:* the chosen tool is drawn in the accent on a tint (round 44's decision A), never a
  green fill.
- *Risk:* none. This is item 61's board.

### 3.3 Ranking (arrangement)

1. **A3**, content.
2. **A1**, buttons on demand.
3. **A2**, palette.
4. **A5**, sections.
5. **A4**, rows.
6. **A6**, the toolbar (already item 61).

## 4. Channel rack (`compare-rack.png`, `knob-idea-rack.png`)

*From the round-40 picture. Re-check every point on a fresh `shoot` before the board is
approved.*

### 4.1 What loses to FL, and why

1. **Knobs** (1): a groove, an arc that is always lit, a notch and a pointer. See §1.2, point 5.
2. **Black number boxes (2).** The mixer-track number is white on a near-black 22 × 20 box, a
   column of dark slabs beside the knobs. FL's number field is a recessed box one step off the
   panel, with its digits in grey.
3. **Flat name fields (3).** The name sits in a flat field one step lighter than the row, and the
   channel colour is only a 4 px edge at the far left. FL's name button is a *raised key* in the
   channel's colour: a vertical gradient, a 1 px lighter top and a darker foot. It is the row's
   focal point, and the one place the colour lives.
4. **A header of boxed fields (4).** «Grid [1/16 ▾]  Velocity (knob) [100]  Groove [None ▾]» is a
   form row. FL's rack header has the pattern, one swing knob and the step count.
5. **LEDs with a halo (5).** A soft green halo round each LED doubles its size. Comparison #6 of
   2026-11-04 already called this a «hazy LED halo».
6. **Beats told apart only by a 2 px gap (6).** FL alternates the off-step colour per beat (grey,
   then red-brown). The beat reads without counting.

**Where Cantus is ahead, and should stay:** velocity visible in each step, kit pads folded under
their kit row, and note-row previews of melodic channels (G). Comparison #9 already went to Cantus.

### 4.2 Proposals

**R1 · The plain knob (K4).** Drawn in `knob-idea-rack.png`.

**R2 · A quiet number field.**

- *What changes:* the field is the row mixed 45 % toward `well`, radius 3, digits in the
  secondary ink (≥ 4.5:1 on the field). It becomes a full field (outline, chevrons) only on hover.
- *Why:* the column of black slabs goes. The number stays readable.
- *Risk:* none.
- *Setting:* no.

**R3 · A raised name key in the channel's colour.**

- *What changes:*
  - The name button is the row mixed 34 % (top) to 24 % (foot) toward the channel hue, with a
    1 px lit top and a 1 px darker foot.
  - The name is 14 pt semibold, its ink `ensure_contrast` 4.5:1.
  - The selected channel is raised 8 % lighter with an accent outline.
  - The 4 px left edge goes, because the key carries the colour.
- *Why:* FL's row focal point, without its saturation. Combined with A2's spaced palette,
  neighbouring channels differ.
- *Risk:* kit sub-rows (Clap, Snare under Clap) need a calmer key: the same hue at half the mix,
  indented, so the hierarchy holds.
- *Setting:* no.

**R4 · Glass LEDs.**

- *What changes:* a 9 pt LED with a dark 1 pt ring and a small specular dot. No halo. Off, it is
  the ring around a dark lens.
- *Risk:* none. The same LED serves the mixer (FL uses one LED everywhere).
- *Setting:* no.

**R5 · Beat-grouped steps.**

- *What changes:* off steps alternate by beat, between the cell value and the cell mixed 6 %
  toward the channel hue: groups 1 and 3 plain, 2 and 4 tinted. On steps keep today's
  velocity-lit drawing.
- *Why:* the beat reads at a glance (FL). Velocity remains Cantus's advantage.
- *Risk:* with swing or with 3/4, group by the grid's beat, not by 4.
- *Setting:* no.

**R6 · The header as label/value units.**

- *What changes:* «Grid 1/16 · Velocity 100 · Groove None» as label/value units, with no boxes at
  rest. The values are in the primary ink; the box and chevron show on hover.
- *Why:* the owner's «form-like label columns and boxed words».
- *Risk:* the controls need visible affordance. The hover outline and the cursor change give it.
- *Setting:* no.

### 4.3 Ranking (rack)

1. **R1**, the knob.
2. **R3**, the name key.
3. **R2**, the number.
4. **R4**, LEDs.
5. **R5**, beats.
6. **R6**, the header.

## 5. One measure for "calm": marks at rest

The owner judges whole windows. To give the drawing and the build a number to hold, count the
**distinct marks a unit shows when nothing is happening**. A mark is anything that is not its
surface or its text: boxes, glyphs, arcs, dots, ticks and outlines.

| Unit | FL | Cantus today | Target |
|---|---|---|---|
| Wide strip head (band to M/S) | 4 | 11 | ≤ 6 |
| Compact strip head | 3 | 7 | ≤ 4 |
| Arrangement header | 3 | 7 | ≤ 4 (plus any *on* states) |
| Rack row, before the steps | 5 | 8 | ≤ 6 |
| Pan knob, centred | 0 | 3 | ≤ 1 |
| Rack knob | 1 | 4 | 1 |

These counts are mine, made by hand from the captures. A `shoot` overlay could count them
automatically later (BACKLOG 57's visual QA).

## 6. Draw these first in Penpot (six boards)

All sizes are in pt at 100 %. Each board is drawn in **Slate Lapis Calm, Lapis Night and Paper**,
seen at 1:1 *and* placed in a whole-window frame, because the owner judges the gestalt.

1. **«Knob · Desk · Calma» (K1 + K2 + K6).**
   - One 1100 × 620 board.
   - The Wide strip head (62 × 110), the Compact head (32 × 90) and the Large head (72 × 110),
     each at body Ø24 *and* Ø28 (Compact Ø18 and Ø20).
   - States: **rest centred, rest 35 L, hover, drag (with the value pill), automated, disabled**,
     plus a modulated one (its rings).
   - Start from `knob-idea-desk.png`.
2. **«Knob · Mini · plain» (K4 / R1).**
   - One 900 × 400 board.
   - The 20 pt cell with a Ø17 body. Pan and volume, each at the default and off it.
   - States: **rest, hover (arc from the default), drag, automated, disabled, modulated**.
   - Show it in a rack row and on a mixer send knob.
   - Start from `knob-idea-rack.png`.
3. **«Mixer · strip head» (M3 + M4 + M7 + the plate).**
   - 8 Wide strips (496 × 360) and 16 Compact strips (512 × 300).
   - Unboxed ∅ ⇄ M S, the slot column, the EQ line and the knob from board 1.
   - States per toggle: **rest, hover, on, disabled**. Per strip: **rest, selected, routed to the
     selection, armed, automated**.
4. **«Mixer · whole window» (M1 + M2 + M5 + M6).**
   - 1920 × 1080, 20 strips, the master, Wide and Compact.
   - Tint at 0, 10 and 18 %.
   - Caps: Studio against Studio-línea.
   - Empty strips: shown quietly, and folded.
   - This is the board the owner decides on.
5. **«Arrangement · headers and clips» (A1 + A2 + A3 + A5).**
   - 1280 × 640, ten tracks: drums as a kit, bass, chords, lead, a vocal audio clip and one
     automation clip.
   - Rows at 44 and 56.
   - Header states: **rest, hover, muted, soloed, armed, automated, selected**.
   - Clip states: **rest, selected, muted, being dragged**.
6. **«Rack · rows» (R2–R6 with board 2's knob).**
   - 1240 × 400: a header, a kit with two pads folded open, four melodic rows and 16 steps.
   - Row states: **rest, hover, selected, muted, a pad row**.
   - Step states: **off on a plain beat, off on a tinted beat, on at three velocities, playing**.

**Not in the first six:** K5 (the track-colour light: a setting tried on board 1 once that board
is approved), A4 (the row height, decided on board 5) and A6 (BACKLOG item 61, its own board).

## 7. What I could not find or do

- **No rack capture after round 40**, and no Lapis Night or Paper captures of the round-46/47
  mixer. I worked from Calm only and drew the other themes in the mock-ups. A `shoot` of the rack
  and the mixer in all three themes should precede board approval. That needs cargo, which was
  off limits here.
- **The FL screenshots the owner took** exist only in the main tree (`f:\projects\cantus`,
  untracked). The integration tree's `research/ui/fl-look-2026-11/` has the notes alone.
- **The green chosen-tool slab** in the round-47 arrangement: I did not confirm whether it is the
  theme's accent or a regression from round 44's «accent on a tint».
- **Measurements** are from screenshots: about ±1 px on diameters, and grey levels averaged over
  R, G and B. The contrast ratios quoted for the mock-ups are computed by WCAG on the drawn colours
  (see `knob-idea-*.png`).
