//! Chorda — the modelled grand piano (ADR 0059, BACKLOG §3e).
//!
//! **The model.** Every key is one, two or three **digital waveguide strings** (Smith,
//! *PASP*) struck by a **nonlinear, hysteretic felt hammer** (Chaigne & Askenfelt 1994;
//! Stulov 1995) solved against the strings with a fixed number of iterations. A string's
//! stiffness is a **dispersion filter** — second-order allpass sections (Abel, Välimäki &
//! Smith 2010) refined by Levenberg–Marquardt until every partial below 5 kHz lies within a
//! cent of the stiff-string law `f_n = n F₀ √(1 + B n²)` — and its losses a
//! **linear-phase loss filter** whose decay follows the measured `σ = b₁ + b₂ (kπ/L)²` (so
//! changing a decay never moves a pitch). The strings of a key meet at a **yielding bridge**
//! (Weinreich 1977): slightly detuned, they beat, and their in-phase motion drains through
//! the bridge faster than their out-of-phase motion — the two-stage decay. The bridge's
//! force goes on to a **post-voice stage**: the keys' own strings ringing in sympathy
//! (freed by the sustain pedal, continuously, or by held keys), the **phantom partials**
//! of the strings' tension modulation, and the **soundboard**. Dampers fall when a key is
//! released (the top keys have none), with the pedal's position setting how firmly — half
//! pedalling is continuous; the soft pedal shifts the hammers off one string and onto
//! softer felt.
//!
//! **What comes from where.** The keyboard's numbers (inharmonicity, tuning, string
//! lengths, decay, hammers) are `tables`: closed-form physics and published measurements,
//! computed off the audio thread, never fitted to a soundboard (ADR 0059 §patents).

#[path = "chorda_tables.rs"]
pub mod tables;

#[cfg(test)]
#[path = "chorda_tests_tables.rs"]
mod tests_tables;

#[path = "chorda_design.rs"]
pub mod design;

#[cfg(test)]
#[path = "chorda_tests_design.rs"]
mod tests_design;

#[path = "chorda_string.rs"]
pub mod string;

#[cfg(test)]
#[path = "chorda_testkit.rs"]
mod testkit;

#[cfg(test)]
#[path = "chorda_tests_string.rs"]
mod tests_string;

#[path = "chorda_voice.rs"]
pub mod voice;

#[path = "chorda_board.rs"]
pub mod board;

#[path = "chorda_conv.rs"]
pub mod conv;

#[path = "chorda_body.rs"]
pub mod body;

#[path = "chorda_room.rs"]
pub mod room;

#[path = "chorda_stage.rs"]
pub mod stage;

#[path = "chorda_noise.rs"]
pub mod noise;

#[path = "chorda_colour.rs"]
pub mod colour;

#[path = "chorda_voicing.rs"]
pub mod voicing;

// Round 42 (`chorda-presets`): the voicing a player moves by hand over the shipped one.
#[path = "chorda_user.rs"]
pub mod user;

#[path = "chorda_registers.rs"]
pub mod registers;

#[path = "chorda_engine.rs"]
mod engine;
pub use engine::{Chorda, ChordaSettings, Meter, CHUNK};

#[cfg(test)]
#[path = "chorda_tests_engine.rs"]
mod tests_engine;

#[cfg(test)]
#[path = "chorda_tests_piano.rs"]
mod tests_piano;

#[cfg(test)]
#[path = "chorda_tests_model2.rs"]
mod tests_model2;

#[cfg(test)]
#[path = "chorda_tests_registers.rs"]
mod tests_registers;

#[cfg(test)]
#[path = "chorda_tests_stage.rs"]
mod tests_stage;

#[cfg(test)]
#[path = "chorda_tests_hash.rs"]
mod tests_hash;

#[cfg(test)]
#[path = "chorda_tests_voicing3.rs"]
mod tests_voicing3;

#[cfg(test)]
#[path = "chorda_tests_law.rs"]
mod tests_law;

#[cfg(test)]
#[path = "chorda_tests_voicing4.rs"]
mod tests_voicing4;

#[cfg(test)]
#[path = "chorda_tests_voicing5.rs"]
mod tests_voicing5;

#[cfg(test)]
#[path = "chorda_tests_user.rs"]
mod tests_user;

#[cfg(test)]
#[path = "chorda_tunekit.rs"]
mod tunekit;

#[cfg(test)]
#[path = "chorda_tests_tuning.rs"]
mod tests_tuning;

#[cfg(test)]
#[path = "chorda_tests_tune_gate.rs"]
mod tests_tune_gate;

#[cfg(test)]
#[path = "chorda_tests_strings.rs"]
mod tests_strings;

#[cfg(test)]
#[path = "chorda_modekit.rs"]
mod modekit;

#[cfg(test)]
#[path = "chorda_tests_unison.rs"]
mod tests_unison;
