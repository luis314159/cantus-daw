# Round 51 — the drawn scene: a white bench end, a stepped bow, a loose fingertip, a fixed frame

**Branch:** `r51/scene`, from `c34533f56`. `da36739bd` (the four faults), `cae98a42d` (the upright's cheek), `3e6fe750e` (the black grands' fallboard), `7c69e2207` (the grands' rim and the keys' mirror), then a last pass of four commits: the front board (`f9998beb1`), the shading along a face's own edges (`da4f19ece`), the light finishes under white (`33a096a8c`) and the bands a picture is drawn in. `r51/faces-b` takes the first two in its round 6 and the branch's last commit once, later.

**Checked so far in a small harness only** (the scene engine, its tests and its pictures, without the rest of `cantus-ui`). This branch has never built `cantus-ui` itself, clippy, Linux or the app: the list below runs in the merge's build.

## What changed

- **The bench's end** was one white plate. It is flat and small, so the tall light behind it lined up with all of it at once. A flat face now shows a tall light only as far as that light falls to nothing somewhere on it (`streak_band`, `scene/prims.rs`).
- **The upright's right cheek** had a white tile, about 10 px wide at 200 %: the 2 cm slope behind the arm. There it was the key's highlight, which the slope mirrors within 4.3° all over, from every room's camera. A flat face that mirrors the key at every corner now shows none of its sharp lights (`facet_flat`, `scene/prims.rs`). The next closest face is 9.7° away, so no other face changes: in 24 pictures of the upright at 200 % (four finishes, night and paper, three rooms), every changed pixel is inside those 12 × 8.
- **The black grands' fallboard**, in the stage, the hall and the church, had a white plate over its bass quarter, cut hard at the cheek. The left tall light stands at 58° and that end of the board mirrors 57°, so the light was at its brightest just past the end, and clipped. A tall light that is past full at the end of a flat face is now drawn as a glow: dark at that end, brightest about a fifth in, at 0.55 of the light (`held_whole`, `scene/prims.rs`). That is how a photograph of a black Steinway shows it: 160 of 255 beside keys at 243, gone by the middle. A lid's rim is an edge, not a face, and keeps its line.
- **The bright tile over the emblem**, in every room, was a false reflection: the case's front board was lit as if it bulged between its two square corners. It has no band now, in any finish (`case_skin`, `scene/piano.rs`).
- **The lights in a grand's rim** had grey seams and wavy sides, and stood whiter than the ivories. Each strip of the curve drew its own part of the light: the softened edges of two half-clear shapes left a line at every joint, and each part leaned along its own slanted foot. A light is one shape now, with one gradient square to the wall's upright where it is brightest (`lacquer_curve`, `scene/prims.rs`). Two lights part only where the wall between them is dark. Its top bends softly instead of being clipped: 0.67–0.78 of white beside ivories at 0.87–1.0, where it was 0.91. This holds for every finish that shows a light there, black and walnut; white and maple show none and did not change.
- **The keys stand dimly mirrored** at the foot of a black grand's fallboard, 3.4 cm up and gone by then (`keys_mirrored`, `scene/piano.rs`). No photograph found shows it on wood, so only black lacquer has it.
- **A tall face is shaded along its own edges** (`level`, `scene/prims.rs`). Its gradient ran straight up the screen, so where the foot slants its levels crossed the face: grey wedges at the ends of a white grand's fallboard, its slip and its bench, and a sawtooth along the foot of the curved rim. This is every tall face of the drawn pianos and the drums' shells, in every finish.
- **A maple grand's fallboard** had a pale plate at its bass end: darkened to 0.55 it stopped counting as a light finish, and mirrored the tall light. A light finish's board mirrors none.
- **A white or a maple piano's brightest faces** bend toward 0.98 and keep their hue (`held_under_white`, `scene/light.rs`): a white bench's top was plain white from edge to edge. The ivories are left alone.
- **The dotted line across the soundboard** stood wherever a band of the picture's rows began. Cut every 100 rows, the worst rows were 100, 200, 300, 400 and 500; cut every 90, they were 90, 270, 360, 450 and 540. `tiny-skia` chops a stroke under a pixel wide a row outside the pixmap, and its first two rows come out wrong. A band draws four spare rows past each end now and throws them away, and is 96 rows tall whatever the picture's height (`CUT`, `scene/draw.rs`). Shared by one thread or many, a picture is the same to the bit. Cut at other rows it is not: the library rounds an edge it has chopped to a quarter of a pixel, so up to 0.12 % of the pixels differ by more than 8 levels, spread over the picture and in no line.
- **The bow's hair and grip** were fills without feathered edges and stepped at a slant. They are feathered strokes now.
- **The stopped note with no player** (and the plucked point) was a loose pink fingertip. It is a bead of the string's own light.
- **The frame.** A piano's and a bowed instrument's margins are shares of the picture, not points: the same framing at every size.

## To run in the merge's build

- clippy, with `-D warnings`
- `scene_vector`, `scene_identity`, `scene_backend`, `scene_px`, `scene_px_e2e`, `scene_lid_desk`
- `chorda_scene`, `chorda_scene_budget`
- `arcus_scene`, `arcus_hold`, `arcus_hold_budget`, `arcus_pick_e2e`, `arcus_upper_e2e`
- the lib tests filtered by `arcus::draw::body`
- `arcus_face_e2e` and `chorda_face_e2e`
- the Linux check (`tools/wsl/check.sh`)

## The hashes that moved (`tests/scene_identity.rs`)

| Picture (360 × 200) | Before the branch | After |
|---|---|---|
| `drawn-concert-studio-night` | `aea6071687d73038` | `6842de8a38d24cd1` |
| `drawn-upright-stage-paper` | `7ea3bd47be24001d` | `0b544d4753af3114` |
| `drawn-grand-hall-night` | `6dd831bb15f008a4` | `c41900ebdf000d69` |
| `drawn-kit-stage-night` | `d2c50e3c32061592` | `0e459254bb59a372` |
| `drawn-kit-studio-paper` | `008a4837c6ec4995` | `c5dbc98f7519e566` |
| `photo-concert-studio-night` | `45ba006fdfb46f4e` | `c7f936d189beb51a` |
| `photo-upright-stage-paper` | `dd344f2f81bfed7a` | `65dfa6c955ef65cd` |
| `photo-grand-hall-night` | `67fb18adb8fd2d9e` | `f14c045c86ffadc3` |

The six pianos moved first because of the frame: in so low a picture fixed margins left the piano 44 % of the height, and shares leave it 72 %. The two photographic kits did not move.

The last pass, each commit against the one before it, in pictures of 1194 × 794: pixels changed / by more than 8 levels of 255 / at the most.

| Picture | Along its edges | Under white | The bands |
|---|---|---|---|
| Concert, black, studio, night | 31301 / 109 / 17 | — | 26359 / 1216 / 61 |
| Upright, walnut, stage, day | 147937 / 16932 / 38 | — | 19625 / 792 / 62 |
| Grand, white, hall, night | 44435 / 13940 / 127 | 6425 / 327 / 14 | 20601 / 688 / 157 |
| Kit, maple, stage, night | 8416 / 153 / 59 | — | 35706 / 970 / 147 |
| Kit, black, studio, day | 4615 / 199 / 26 | — | 29941 / 746 / 116 |
| Cellist, stage, night | — | — | 3998 / 45 / 113 |
| Violin alone, studio, day | — | — | 12576 / 128 / 88 |

The front board moved no pinned picture: on a walnut concert grand, stage, night, 642 / 288 / 101. (`drawn-kit-studio-paper` is the maple kit; its sizes above were measured on the black one.)

## The scaling that became redundant in `r51/faces-b`

Two of its views scaled the scene's insets by hand. The engine does that now, and `12d6113d9` already took both out:

- `crates/cantus-ui/src/views/inst/arcus_front.rs` (226–238 at `28764ac26`)
- `crates/cantus-ui/src/views/inst/chorda_desk.rs` (189–193, and the last sentence of the function's comment)

`the_picture_is_framed_the_same_at_every_scale` (`tests/arcus_face_e2e.rs`) and `the_piano_is_framed_the_same_at_every_scale` (`tests/chorda_face_e2e.rs`) stay, and must pass without the scaling.

`crates/cantus-ui/src/views/inst/tympanum_mics.rs`, 142, keeps its `framed(close, …)`: it is the small picture's own close framing.

## Seen and left as it is

- The straight edge of the lid on the black grand and concert grand is a near-white line along its whole length. It was there before too, and it reads as the lid's edge catching the light.
- A walnut grand's fallboard still has a pale haze at its bass end, cut at the cheek: the tall light, weaker than on black.
- The open lid of a white grand by day mirrors the soundboard up to a hard curved edge.
