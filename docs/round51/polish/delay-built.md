# Delay — as built (round 51, polish)

The approved board (`delay-slate.png` and its sisters, `delay-build.md`) in code. **Written
without building**: no test here has run yet. Nothing in `cantus-dsp` or `cantus-engine` changed;
every reading was already published. *Classic* is untouched.

| File (`crates/cantus-ui/src/views/fx/`) | What is in it |
|---|---|
| `delay_tape.rs` | the board's places, one reading a frame, how the repeats fall |
| `delay_tape_lately.rs` | the input heard lately, laid on the time axis; what feedback wrote back |
| `delay_tape_screen.rs` | covering, tube, rulers, the strip |
| `delay_tape_echoes.rs` | the three bodies, the stems, the meters |
| `delay_tape_ribbon.rs` | the oxide, its two traces, the heads |
| `delay_tape_handles.rs` | Time, Feedback, the play head |
| `delay_tape_deck.rs`, `delay_tape_keys.rs`, `delay_tape_note.rs` | dials; clock, feel, sides; note glyphs |

Colours: `boards_delay.rs`, from `python tools/design/r51faces2/gen_rust2.py --from r51polish delay`.

## What differs from the board, and why

1. **Feel keys with the clock free.** The board writes 250, 375 and 167 ms on all of them with
   420 ms set. A press gives the nearest note *with that feel*, which at 120 BPM is 500, 375 and
   333 ms. Each key shows the note and the time its press really gives.
2. **Seconds under a span of 1 s.** The board's half-second step would leave only «0». Finer round
   steps are used, in ms.
3. **Beats closer than 60 points** are thinned (two beats where the bar divides, then whole bars),
   as the sheet asks of the seconds.
4. **DRY and REC** are left out when the first repeat stands too close; a cut word is worse.
5. **The strip** tightens its gaps from 20 to 12 points, then leaves out its last facts, only when
   the «longer than the unit holds» or «mix at 0» message needs the room.
6. **The play head drags the time too**, by the same rules as the Time handle.
7. **Feedback's handle hides** while the third repeat is off the plot (only during a time drag).
8. **Modulation rings** stand at r+7 and r+10, inside the printed words with 4 points clear. They
   cross the scale's ticks.
9. **Drawing means**: the vinyl is the kit's embossed tile, not the board's noise; Night's bloom is
   the kit's glow, not a blur; a trace is shaded from its edge to its middle at each point, not by
   one gradient over the tape.
10. **A lit stem stops at 0 dB** and a meter 1.5 points inside its well.

## Rests

The tape moves only on a new telemetry block, and asks for frames only while something heard is
on it. A frame without a block is not rest: at the settings' longest buffer (4096 samples) a report
comes every fifth or sixth frame. Rest is half a second without one: the tape is then bare and
nothing more is asked. *Classic* judges its rest by the same time (it was one frame there too);
nothing else in it changed. Bypassed, the tape is bare at once. A unit reset empties it.

## What holds it

`tests/delay_picture_e2e.rs` reads the **painted vertices** at 200 % through the boot path and the
real engine: the bodies against `pass_gain`, the tape under the play head against `tel::ECHO_L/R`,
the stems against the input their time ago, the feel keys' times and their flat look, bypass, the
gestures' undo steps, and every word at the settings that crowd it in both languages.
`delay_face_e2e.rs` keeps the controls, *Classic* and rest. Unit tests: the nine glyphs differ, the
rulers' steps, the feedback ring's height; `boards_tests::delay_inks_hold`.

## Only a picture can tell

- The deck's metal: flutes, nickel band and dish at 100 % and 200 %, and on Paper.
- Whether the covering's grain is as quiet as the board's in the three themes.
- The heads' edge, the traces' dark cut where the two histories cross, Night's glow.
- The feel glyphs at 75 %; the 1/64 and 1/32 flags most of all.
- Modulation rings over the ticks, with a modulator on Feedback.

Shoot Slate, Night, Paper, Spanish and Free, and put them beside the boards.
