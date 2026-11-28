# Round 43, polish — the visual audit (phase 1)

*2026-11-28, branch `r43/polish`. No interface code was changed for this audit. The bar is the
owner's, said again on this day: Cantus must beat FL Studio, Bitwig, Studio One and Logic Pro
**beyond dispute** in looks, finish and use — "as if our product had been worked on in secret
for ten years more than theirs" — with components made by hand, nothing generic.*

## How it was looked at

- **103 pictures** from the CPU renderer, all on a 1920 × 1080 screen, in the default theme
  (Slate Lapis Night), on the song the program opens on (*Neon Tide*, playing in a loop):
  16 views × English and Spanish × the interface at 100 % and at 200 % (960 × 540 points),
  and 24 instrument and effect editors. The tool is new and does not touch the interface:
  `cargo run -p cantus-ui --example shoot_polish -- <dir> [--lang=en|es] [--zoom=1|2] [case…]`.
- **Crops at a whole multiple, nearest-neighbour** (`tools/polish/crop.py`), so a pixel stays
  a pixel; **contrast measured on the pixels** (`tools/polish/contrast.py`: the commonest
  colour of a rectangle against the colour farthest from it).
- **Compared with** `research/ui/fl-look-2026-11/` (FL Studio 24, the owner's copy) and
  `research/ui/screenshots/` (Bitwig Studio 6, Logic Pro, Studio One). The reference crops
  and the five side-by-side sheets shown to the owner are in
  `research/ui/round43-polish/screenshots/` — git-ignored like every picture of another
  product (ADR 0049), so they live only in the `polish` worktree.
- The pictures of each finding are in `docs/round43/polish-audit/`.

**What this audit did not see.** The real window on a screen (every picture is the CPU
renderer's); the light theme and the other 22 themes (phase 2 measures each change in all
24); hover and pressed states beyond one menu row; the session view, the score, the audio
editor and the recording mode; Tympanum's editor (another session's files).

## The short of it

The **device editors are first-rank** — Chorda's room, Comprimo's paper and needle, Calor's
wood, Aequalis's graph stand beside anything in the four products. The **channel rack** is
close. **The shell around them is where Cantus loses**: the window is one sheet of navy with
almost no depth, the content does not wear its colour, the things a hand grabs (fader caps,
knobs, track buttons) are flat marks without material, and at 100 % the small type is too
small and too dim. The same window at 200 % looks far better — which says the drawing is
sound and its **sizes, contrast and finish at 100 %** are what fail.

Findings are ordered by how much each would lift the first impression. **1–5 are the ones
shown to the owner first.**

---

## 1. The room has no depth: nine surfaces inside 1.13 : 1

![the whole window](polish-audit/01-window.png)
![the surfaces, measured](polish-audit/01-surfaces.png)

Status bar, empty lane, inspector, the desk between strips `#0c204c` · insert well `#0f2352` ·
empty strip `#0f2454` · track header `#112657` · top bar and mixer strip `#13295d`. From the
darkest to the lightest the contrast is **1.13 : 1**; no neighbour pair passes 1.04 : 1. Only
the selected strip (`#2d4c84`, 1.65 : 1) stands out. Panels, wells and bars are told apart by
hairlines alone, so the window reads as one flat blue sheet and nothing sits *on* anything.
ADR 0024's audit found the same of the old look ("surfaces differ by 1.08 : 1").

FL's ladder (ADR 0024 §2, measured) runs `#1f282d` → `#727c81` in seven steps: **3.5 : 1**,
each step 1.15–1.5 : 1, and every raised part has a lit top edge. Bitwig puts near-black
wells under mid-grey panels. Logic separates by plane and shadow.

**Proposal.** Keep Slate Lapis's hue and accent (the owner's choice) and give the room a
real ladder of **five planes** — *well* (sunken: lanes, meter and insert wells, fields),
*ground* (the desk, the gaps between docks), *panel* (inspector, browser, headers, strips),
*raised* (bars, tabs, cards, keys), *lit* (hover, selection) — each **≥ 1.25 : 1** from the
next, 2.5 : 1 or more from well to raised. Apply ADR 0024 §4's lighting recipe where it is
missing: a 1-px lit top edge on every raised plane, a 1-px inner shade on every well, a soft
2-px drop under bars and floating windows, a darker 2-px gutter between docks. Held by a
test on rendered pixels in all 24 themes (adjacent planes ≥ 1.2 : 1), beside the existing
text and non-text contrast tests.

## 2. Clips do not wear their track's colour, and their content is grey dashes

![the arrangement's clips](polish-audit/02-clips.png)

Every clip body is a dark grey-navy (kick `#232747`, bass `#192256`: 1.3 : 1 against the
lane), and every note inside is the same off-white, whatever the track. The track's colour
lives only in a 4-px stripe at the far left of the header. Only the first row's clips show a
name band ("Drop"); the other eight rows have none. A selected clip turns into pale slabs
and loses what little colour it had. From across the room the song is a barcode.

Bitwig and FL fill the clip with the track's colour and draw the content in a lighter or
darker tone of the same hue; every clip carries its name; Logic the same with a glossy band.

**Proposal.** The clip body in the track's colour (the theme's pastel band, at one
lightness, ADR 0024 §2), the notes or waveform in a light tone *of that hue*, a name band
on every clip that is tall enough (name elided in the middle), drum hits as small rounded
blocks sized by velocity. Selection is an accent outline and a slight lift — the content
keeps its colour (finding 12). Clip content ≥ 3 : 1 on its body in every theme (the test
exists; its colours change).

## 3. The mixer's parts have no material — and forty empty strips fill the desk

![the mixer, Wide](polish-audit/03a-mixer-wide.png)
![a fader and its Mute and Solo at 500 %](polish-audit/03b-fader.png)
![strips 11–47, empty](polish-audit/03c-empty-strips.png)

At 500 % a fader cap is a flat rectangle with a line; the groove a 2-px dark stripe; the
meter's well cannot be seen until signal fills it; pan and width knobs are 11-px discs whose
pointer is two pixels. FL's cap at the same zoom has a bevel, a specular band and a centre
line, its LED a glow, its knob a ring and a shadow (`ref-fl-fader.png`). Logic's cap is
brushed metal over a scale printed on every strip. Between the M/S row and the readout a
Wide strip is 560 px of empty navy with one hairline in it.

At the window's opening size the desk also draws **strips 11–47 as ghost faders** — thirty
seven empty strips with a number, a dim line and a dim cap — which makes the mixer look
unfinished rather than roomy.

**Proposal.** Redraw by hand, in the kit, at the size they are used: the **fader cap**
(bevel, specular, grip lines, the track's colour as a thin band; 18 × 30 pt in Wide), the
**groove** as a well with the dB ticks ADR 0024 §4 asks for *on every strip*, the **meter
well** visible at rest with its own scale marks and a peak-hold line, **knobs at 20 pt**
with a value arc from the default and a ring, **M / S / arm** as keys with a lit state.
Give the strip its track colour as a soft tint from the header down (FL's "colourful mixer",
ADR 0024 §6, low by default). Empty strips are not drawn as faders: one quiet "+" well after
the last used strip, the rest plain desk. Each part goes into the gallery's golden images at
1×, 1.5×, 2×.

## 4. At 100 % the small type is too small and too dim

![the foot of the strips at 300 %](polish-audit/04a-strip-foot.png)
![the inspector's labels at 250 %](polish-audit/04b-inspector-labels.png)

Measured on the pixels (text needs 4.5 : 1; these are the best case, the glyph's core):

| What | Contrast |
|---|---|
| a strip's default route, "Master" | **1.82 : 1** |
| the "+" of an empty insert or send | **1.98 : 1** |
| an empty strip's number | **1.96 : 1** |
| a note's name inside the note ("C5") | **1.91 : 1** |
| a compact strip's number | 3.36 : 1 |
| a strip's name while another is soloed | 3.49 : 1 |
| the inspector's kind ("Clip") | 3.58 : 1 |
| the meter scale, "4 routes" | 3.72 : 1 |
| the inspector's labels ("Start", "Length") | 4.16 : 1 |
| a track's M / S, its number, its instrument | 4.8–4.9 : 1 (passes, at 7 px of cap height) |

And the sizes: track buttons, strip numbers, the scale, section labels and unit suffixes sit
at 8.5–10 pt, so a cap is 6–7 px tall on a 1080p screen. The same window at 200 % reads
beautifully. FL's smallest working text is about 12 px, bolder and condensed; Logic's 11 pt
at full contrast.

**Proposal.** One step up for the small roles at 100 % (`micro` 8.5 → 9.5, `label` 11 → 11.5
with Medium weight where it is Regular, nothing a hand must read under 9.5 pt); `text_dim`
raised until it measures ≥ 4.5 : 1 on *every* plane of finding 1, and a separate *quiet*
ink (≥ 3 : 1) for what is deliberately recessive — a default route, an empty slot's "+" —
which today falls under 2 : 1. The existing contrast tests gain these cases, in 24 themes.

## 5. Track headers: loose letters instead of controls

![track headers at 300 %](polish-audit/05-headers.png)

Mute, Solo, arm and automation are four 7-px glyphs floating on the header: no key under
them, no rest state, and a lit one changes only the glyph's colour. The track's colour is a
4-px edge; the meter a 3-px bar; the instrument's name a dim second line. Bitwig draws
arm / S / M as a joined key group with a pan bar and a dB readout; Logic as raised keys with
an icon of the source; FL makes the whole header a coloured tile.

**Proposal.** A header drawn as one object: a **colour chip** carrying the track's number
(the track's colour at full strength, as in the rack), the name at `body` weight, the
instrument as a small pill with its glyph, and **M / S / arm / automation as kit keys**
(18 × 16 pt, raised at rest, lit in mute lilac, solo amber, record red) joined in a group;
the meter 6 pt wide in a well with a peak line. Same row grammar as the rack's rows, so the
two views read as one product.

---

## 6. Four families of button in one window

![the grey key in the inspector](polish-audit/08a-button-grey.png)
![a dialog's keys](polish-audit/08b-buttons-dialog.png)
![Settings' keys](polish-audit/08c-buttons-settings.png)

*Extract groove* is a grey metal key — the only grey object in a blue window. A dialog's
*Save* is a flat lapis slab, its *Cancel* a flat dark one; Settings mixes a disabled flat
*Apply* with outlined keys; toolbars use chips with a dot. Dropdowns and fields are flat
rounded rectangles one shade darker than their ground, with no inner shade: they read as a
generic component kit, not as Cantus's own.

**Proposal.** One key, drawn once, in three ranks — *primary* (accent, one per dialog),
*standard*, *quiet* — and one well for dropdowns and fields, all with §4's recipe (lit top
edge, face gradient, drop; inner shade for wells) at a strength that shows at 100 %. The grey
key goes. Golden images for each rank × rest, hover, pressed, disabled, focus.

## 7. The piano roll hides its own notes

![the piano roll at 200 %](polish-audit/07a-pianoroll.png)
![a drum clip's roll, interface at 200 %](polish-audit/07b-drum-roll-200.png)

Note names inside the notes measure 1.9 : 1; the grid's lines 1.15 : 1, so bars, beats and
steps cannot be told apart; ghost notes (1.5 : 1 slabs) weigh almost as much as the clip's
own muted teal notes; velocity stems are 1-px lines without heads. A drum clip's roll shows
its pad name on a **white slab half the height of the view**, the brightest object in the
window.

**Proposal.** Notes in the track's colour with a lit top edge and a dark name at ≥ 4.5 : 1
(or a light one, whichever the colour takes); three grid weights (bar 3 : 1, beat 2 : 1,
step 1.4 : 1) and alternate-bar shading; ghosts as outlines; velocity as lollipops in the
note's colour; pad rows as dark tiles with a colour chip, like the rack's rows.

## 8. Idle states read as broken

![the inspector's EQ at rest](polish-audit/09a-eq-idle.png)
![the CPU graph at rest](polish-audit/09b-cpu-idle.png)

A flat EQ is a hairline with three rings; the CPU graph at 0 % is an underline before the
number; an idle meter has no well; an empty arrangement is 480 px of navy with one sentence
the playhead crosses. Round 37's lesson ("dead idle states") is back in new clothes.

**Proposal.** Every instrument of the window is drawn at rest: the EQ's graph with its
frequency grid and band handles on a well; the CPU and meter wells with their scales; the
empty arrangement with ruled lanes continuing down and the hint on a quiet card clear of the
playhead.

## 9. Two headers where one would do

![a folded pane's tab over the mixer's](polish-audit/10a-double-tabs.png)
![a device window's tab over its header](polish-audit/10b-device-header.png)

A dock with one tab draws a tab row ("Arrangement ✕") and under it a toolbar that starts
with the same word. A folded arrangement leaves its tab row above the mixer's. A device
window has a tab ("Calor (Chords) ✕") above a header that says "CALOR (Chords)" and has its
own close key. Each costs 24–28 px and reads as scaffolding. FL, Bitwig and Logic give a
pane one header.

**Proposal.** A dock holding a single tab merges tab and toolbar into one row (title at the
left, tools, the pane's menu and close at the right); a floating device window shows its
tab row only when it holds more than one editor.

## 10. The compact mixer speaks in dots

![the compact strips' head](polish-audit/11a-compact-top.png)
![their foot](polish-audit/11b-compact-foot.png)

"····" under a name is the number of inserts; blue dots at the foot are sends; red dots
something else; M and S are stacked letters. Nothing names them: ADR 0024 §6's **legend
column** ("names the rows once for the whole desk") is not there.

**Proposal.** The legend column at the desk's left edge, as decided; insert count as small
slot ticks in a well; sends as mini bars in the send's colour; every mark with a hint.

## 11. One selection, five looks

![a selected track and its clip](polish-audit/12-selection.png)

A selected track's header is a lighter slab; its clip turns to pale bars; a selected strip
is a slab of `#2d4c84`; a selected tab an underline; a selected rack row a lighter band; a
selected browser row another. **Proposal.** One grammar: the accent as a 1.5-px outline plus
one step of lift (finding 1's *lit* plane), the content's own colour kept.

## 12. The top bar: thin pictograms, a small clock

![the bar's left half at 200 %](polish-audit/06a-topbar-left.png)
![its right half](polish-audit/06b-topbar-right.png)

The view keys are 1-px outlines at 14 px that differ by little; the transport's keys have no
raised body (FL's are the most "made" objects in its window); the clock is 26 pt of thin
gold with its unit under the time rather than above; the CPU well is finding 8. The icons
were redrawn several times in rounds 37–39 and the owner rejected the first set: this is a
proposal to raise their **weight and body**, not to start again.

**Proposal.** 1.5-px strokes with a filled second tone at 16 px on raised keys; the
transport group as one bevelled block with a lit Play; the clock one size up with tabular
figures.

## 13. The browser is a file list

![sound rows](polish-audit/13a-browser-rows.png)
![the preview player](polish-audit/13b-browser-player.png)

Rows are a file name and "WAV" where the length is not yet known; the row's waveform glyph
is the same for every sound; the player's waveform is a flat line until played. FL's rows
carry artwork, length, a real mini waveform, tempo and tags.

**Proposal.** A cached mini waveform and the length on every row (read from the header, off
the UI thread), the pack's cover in the tree, key and tempo chips where known, the player's
waveform drawn before the first play.

## 14. Settings ▸ Appearance speaks of rounds

![theme headings](polish-audit/14-jargon.png)

"Round 39's families", "From earlier rounds, redrawn", "New": the project's own history as
headings a musician reads. **Proposal:** "Cantus", "Classic", "More themes" (both locales).

## 15. A value painted under its own marker

![the inspector's Volume](polish-audit/16-overlap.png)

In the inspector's *Level*, the unity marker's two triangles are painted over the digits of
"+1,0 dB" when the value sits near 0 dB. The same row writes a decimal **comma** in Spanish
while the EQ beside it writes "+0.0" with a point. **Proposal:** the marker in the well's
edge, never over the readout; one number format per locale, from one function.

## 16. Two rows, one widget id (a defect, not a look)

![the debug overlay in Receives](polish-audit/15-dup-id.png)

When a strip is the key of two effects from the same source, the inspector's *Receives*
draws two rows with one id: a debug build prints egui's red "First use of widget ID" over
them. What a release build does with the two rows was not tried. **Proposal:** salt the id
with the receiving effect; a test with two receives from one source.

## 17. Spanish and 200 %: three cuts

![a route cut at 200 %](polish-audit/21a-truncated-route.png)
![a label cut in the inspector](polish-audit/21b-truncated-label.png)
![a strip's name wrapping beside its number](polish-audit/21c-header-wrap.png)

"→ Bus de ba…" (the route's name cut at the end, not the middle); "A salvo de instantá…"
(a label wider than the inspector's label column); "10 Bus de batería" wrapping onto the
number's line while every other strip keeps number and name apart. **Proposal:** middle
elision for names, a two-line label where the column is narrow, the name's own two lines
under the number.

## 18. A floating device has no edge against the room

![a device window's corner](polish-audit/20-device-edge.png)

The editors are the best-drawn things in the program, and they float on the navy with a
hairline and almost no shadow. **Proposal:** a 1-px lit edge and a 12-px soft shadow
(ADR 0024 §4), and a slight dimming of the room behind the front editor.

## 19. The picker's cards share one picture

![the instrument picker](polish-audit/19-picker.png)

In these pictures every synth is the same glyph on the same gradient (BACKLOG §6j has "the
picker's pictures ready before the first look"; whether the real window fills them in a
moment later was not seen here). **Proposal:** bundle the native units' thumbnails so the
first open already shows each instrument's own face.

## 20. Settings' sentences float

![Settings ▸ Audio](polish-audit/18-settings-loose.png)

"the interface's own driver: the shortest path", "Fine for most playing; a tight take may
feel a little late." and the status lines sit as loose words beside and under their
controls (ADR 0024 §3: "no loose words"). **Proposal:** a help line under each row in the
quiet ink, aligned to the value column; the round-trip slider and its reading as one object.

---

## What already stands with the best

- The device editors (finding 18 is about their frame, not their faces).
- The channel rack's rows and pads; its knobs only need finding 3's size.
- The dialogs' structure (Export, Settings, the picker's layout), the menu's rows, the
  status line's wording, the piano's keys since round 39.
- The interface at 200 %: no collision found beyond finding 17's three and finding 15's.

## Phase 2, proposed order of deliveries

Each is one small delivery with before and after pictures from the same `shoot_polish`
cases, every change measured in the 24 themes (text 4.5 : 1, non-text 3 : 1), golden images
changed in the same commit.

| # | Delivery | Findings |
|---|---|---|
| A | The room: five planes, edges, gutters, shadows; the small type and the dim inks | 1, 4, 18 |
| B | Colour in the content: clips, notes, selection | 2, 7, 11 |
| C | The things a hand grabs: fader, groove, meter well, knobs, keys, track headers | 3, 5, 6, 12 |
| D | The mixer's desk: empty strips, legend column, compact marks, strip tint | 3, 10 |
| E | Rest states, one header per pane, the browser's rows | 8, 9, 13 |
| F | Words and small defects: Appearance's headings, the marker, the id, the cuts, Settings | 14–17, 19, 20 |

A changes tokens and the kit only, so every view gains at once and B–E build on it. C is
drawn part by part against the references at 500 %, each part shown to the owner before it
spreads.
