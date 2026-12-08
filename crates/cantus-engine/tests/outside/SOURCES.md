# Files from outside Cantus, used by the engine's tests

| File | Where it comes from | Licence | What reads it |
|---|---|---|---|
| `gmd-drummer3-s2-18_rock_100.mid` | The Groove MIDI Dataset v1.0.0 (Magenta, Google), `drummer3/session2/18_rock_100_beat_4-4.mid`, byte for byte (SHA-256 `5d4cd386a3b21cdb2993e0413408b3025bb572084718a135962f8ed484abe6dd`). Played by a human drummer on a Roland TD-11; Gillick, Roberts, Engel, Eck and Bamman, *Learning to Groove with Inverse Sequence Transformations*, ICML 2019. <https://magenta.tensorflow.org/datasets/groove> | CC BY 4.0 | `tests/drummer.rs` (r47:drummer): its hi-hat pedal (CC 4: 90 closed … 0 open — at every closed hat 42 after the first pedal message the pedal reads 90, at the open hat 46 it reads 0, at the chick 44 it reads 18; 22 CC 4 messages; 480 ticks a beat, 100 BPM). Those values were read with a plain SMF walk independent of Cantus's reader. |
