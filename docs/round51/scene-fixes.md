# Round 51 — the drawn scene: a white bench end, a stepped bow, a loose fingertip, a fixed frame

**Branch:** `r51/scene`, from `c34533f56`. Three commits: `da36739bd` (the four faults), which `r51/faces-b` already builds in its round 6; `cae98a42d` (the upright's cheek), which goes in as a small merge after that round; and the black grands' fallboard, which waits for no one and may follow it.

**Checked so far in a small harness only** (the scene engine, its tests and its pictures, without the rest of `cantus-ui`). This branch has never built `cantus-ui` itself, clippy, Linux or the app: the list below runs in the merge's build.

## What changed

- **The bench's end** was one white plate. It is flat and small, so the tall light behind it lined up with all of it at once. A flat face now shows a tall light only as far as that light falls to nothing somewhere on it (`streak_band`, `scene/prims.rs`).
- **The upright's right cheek** had a white tile, about 10 px wide at 200 %: the 2 cm slope behind the arm. There it was the key's highlight, which the slope mirrors within 4.3° all over, from every room's camera. A flat face that mirrors the key at every corner now shows none of its sharp lights (`facet_flat`, `scene/prims.rs`). The next closest face is 9.7° away, so no other face changes: in 24 pictures of the upright at 200 % (four finishes, night and paper, three rooms), every changed pixel is inside those 12 × 8.
- **The black grands' fallboard**, in the stage, the hall and the church, had a white plate over its bass quarter, cut hard at the cheek. The left tall light stands at 58° and that end of the board mirrors 57°, so the light was at its brightest just past the end, and clipped. A tall light that is past full at the end of a flat face is now drawn as a glow: dark at that end, brightest about a fifth in, at 0.55 of the light (`held_whole`, `scene/prims.rs`). That is how a photograph of a black Steinway shows it: 160 of 255 beside keys at 243, gone by the middle. A lid's rim is an edge, not a face, and keeps its line.
- **The bright tile over the emblem**, in every room, was a false reflection: the case's front board was lit as if it bulged between its two square corners. On black lacquer it has no band now (`case_skin`, `scene/piano.rs`).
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

## The six hashes that moved (`tests/scene_identity.rs`)

| Picture (360 × 200) | Before | After |
|---|---|---|
| `drawn-concert-studio-night` | `aea6071687d73038` | `c0f57131300e1f5b` (`da36739bd`), then `5d6931cdf5a6dfc7` |
| `drawn-upright-stage-paper` | `7ea3bd47be24001d` | `627f0837a7620f92` (`da36739bd`), then `f780b76dd4de51df` |
| `drawn-grand-hall-night` | `6dd831bb15f008a4` | `b38c1b267909dd12` |
| `photo-concert-studio-night` | `45ba006fdfb46f4e` | `c7f936d189beb51a` |
| `photo-upright-stage-paper` | `dd344f2f81bfed7a` | `65dfa6c955ef65cd` |
| `photo-grand-hall-night` | `67fb18adb8fd2d9e` | `f14c045c86ffadc3` |

All six are pianos, and all six moved because of the frame: in so low a picture fixed margins left the piano 44 % of the height, and shares leave it 72 %. The three drawn ones also carry the bench's rule. `drawn-upright-stage-paper` moved a second time with the cheek: 70 pixels of 1194 × 794 at 200 %, by up to 129 levels of 255, all inside the slope's 12 × 8 px. `drawn-concert-studio-night` moved a second time with the tile over the emblem: 276 pixels of 1194 × 794 at 200 %, by up to 213 levels. The four kit hashes did not move.

## The scaling that became redundant in `r51/faces-b`

Two of its views scaled the scene's insets by hand. The engine does that now, and `12d6113d9` already took both out:

- `crates/cantus-ui/src/views/inst/arcus_front.rs` (226–238 at `28764ac26`)
- `crates/cantus-ui/src/views/inst/chorda_desk.rs` (189–193, and the last sentence of the function's comment)

`the_picture_is_framed_the_same_at_every_scale` (`tests/arcus_face_e2e.rs`) and `the_piano_is_framed_the_same_at_every_scale` (`tests/chorda_face_e2e.rs`) stay, and must pass without the scaling.

`crates/cantus-ui/src/views/inst/tympanum_mics.rs`, 142, keeps its `framed(close, …)`: it is the small picture's own close framing.

## Seen and left as it is

- The straight edge of the lid on the black grand and concert grand is a near-white line along its whole length. It was there before too, and it reads as the lid's edge catching the light.
- A photograph shows the keys mirrored dimly at the foot of the fallboard. The drawn one has no such mirror.
