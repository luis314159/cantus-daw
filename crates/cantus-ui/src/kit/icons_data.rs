//! The icon family's drawings (round 39, `icons`, second pass — approved by the owner on
//! 2026-11-09): every glyph drawn for each key height it sits in (16, 20, 24, 30, 36 device
//! pixels), as the design source has them (`docs/round39/design/icons/glyphs-n-*.js`, with
//! the first pass's drawings it reuses expanded). Generated; edit the design, not this file.
//! Round 44 (the owner found the arrangement's tools heavy in beta.19 and chose line icons):
//! `select`, `draw`, `slice`, `erase`, `muteTool` and `zoom` are line drawings of one stroke,
//! the scissors, the eraser, the magnifier and the pencil with an object's detail (blades and
//! their screw, the sleeve, the glass's light, the ferrule and the graphite) — written here
//! from `tools/icons/tools44.py`, not in the design source; the transport's (`toStart`,
//! `play`, `stop`, `record`, `loop`, `metronome`) polished likewise from
//! `tools/icons/transport44.py` (round 44, the owner's word).
//! Inks are named, not given: `var(--main)`, `var(--second)`, `var(--rec)`, `var(--cut)` and
//! the classes `f1 f2 fr s1 s2 cut scut` take the key's state ([`super::icons`]).

/// (name, key height in device pixels, SVG body on a canvas that is the key).
pub const DRAWINGS: &[(&str, u16, &str)] = &[
    (
        "play",
        16,
        r#"<g transform="scale(0.6667)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.6" stroke-linejoin="round" d="M8.6 6.4 L18.4 12 L8.6 17.6 Z"/></g>"#,
    ),
    (
        "play",
        20,
        r#"<g transform="scale(0.8333)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.6" stroke-linejoin="round" d="M8.6 6.4 L18.4 12 L8.6 17.6 Z"/></g>"#,
    ),
    (
        "play",
        24,
        r#"<g transform="scale(1.0000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.6" stroke-linejoin="round" d="M8.6 6.4 L18.4 12 L8.6 17.6 Z"/></g>"#,
    ),
    (
        "play",
        30,
        r#"<g transform="scale(1.2500)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.6" stroke-linejoin="round" d="M8.6 6.4 L18.4 12 L8.6 17.6 Z"/></g>"#,
    ),
    (
        "play",
        36,
        r#"<g transform="scale(1.5000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.6" stroke-linejoin="round" d="M8.6 6.4 L18.4 12 L8.6 17.6 Z"/></g>"#,
    ),
    (
        "pause",
        16,
        r#"<rect class="f1" x="5" y="5" width="2" height="6"/><rect class="f1" x="9" y="5" width="2" height="6"/>"#,
    ),
    (
        "pause",
        20,
        r#"<rect class="f1" x="6" y="6" width="3" height="8"/><rect class="f1" x="11" y="6" width="3" height="8"/>"#,
    ),
    (
        "pause",
        24,
        r#"<rect class="f1" x="8" y="7" width="3" height="10"/><rect class="f1" x="13" y="7" width="3" height="10"/>"#,
    ),
    (
        "pause",
        30,
        r#"<rect class="f1" x="10" y="9" width="3" height="12" rx="0.5"/><rect class="f1" x="17" y="9" width="3" height="12" rx="0.5"/>"#,
    ),
    (
        "pause",
        36,
        r#"<rect class="f1" x="12" y="11" width="4" height="14" rx="1"/><rect class="f1" x="20" y="11" width="4" height="14" rx="1"/>"#,
    ),
    (
        "stop",
        16,
        r#"<g transform="scale(0.6667)"><rect fill="var(--main)" x="7.6" y="7.6" width="8.8" height="8.8" rx="1.6"/></g>"#,
    ),
    (
        "stop",
        20,
        r#"<g transform="scale(0.8333)"><rect fill="var(--main)" x="7.6" y="7.6" width="8.8" height="8.8" rx="1.6"/></g>"#,
    ),
    (
        "stop",
        24,
        r#"<g transform="scale(1.0000)"><rect fill="var(--main)" x="7.6" y="7.6" width="8.8" height="8.8" rx="1.6"/></g>"#,
    ),
    (
        "stop",
        30,
        r#"<g transform="scale(1.2500)"><rect fill="var(--main)" x="7.6" y="7.6" width="8.8" height="8.8" rx="1.6"/></g>"#,
    ),
    (
        "stop",
        36,
        r#"<g transform="scale(1.5000)"><rect fill="var(--main)" x="7.6" y="7.6" width="8.8" height="8.8" rx="1.6"/></g>"#,
    ),
    (
        "record",
        16,
        r#"<g transform="scale(0.6667)"><circle stroke="var(--rec)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="12" cy="12" r="6.4"/><circle fill="var(--rec)" cx="12" cy="12" r="4.3"/></g>"#,
    ),
    (
        "record",
        20,
        r#"<g transform="scale(0.8333)"><circle stroke="var(--rec)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="12" cy="12" r="6.4"/><circle fill="var(--rec)" cx="12" cy="12" r="4.3"/></g>"#,
    ),
    (
        "record",
        24,
        r#"<g transform="scale(1.0000)"><circle stroke="var(--rec)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="12" cy="12" r="6.4"/><circle fill="var(--rec)" cx="12" cy="12" r="4.3"/></g>"#,
    ),
    (
        "record",
        30,
        r#"<g transform="scale(1.2500)"><circle stroke="var(--rec)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="12" cy="12" r="6.4"/><circle fill="var(--rec)" cx="12" cy="12" r="4.3"/></g>"#,
    ),
    (
        "record",
        36,
        r#"<g transform="scale(1.5000)"><circle stroke="var(--rec)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="12" cy="12" r="6.4"/><circle fill="var(--rec)" cx="12" cy="12" r="4.3"/></g>"#,
    ),
    (
        "toStart",
        16,
        r#"<g transform="scale(0.6667)"><rect fill="var(--main)" x="5.8" y="6.6" width="2.4" height="10.8" rx="1"/><path fill="var(--main)" stroke="var(--main)" stroke-width="1.4" stroke-linejoin="round" d="M18.2 7 L10.4 12 L18.2 17 Z"/></g>"#,
    ),
    (
        "toStart",
        20,
        r#"<g transform="scale(0.8333)"><rect fill="var(--main)" x="5.8" y="6.6" width="2.4" height="10.8" rx="1"/><path fill="var(--main)" stroke="var(--main)" stroke-width="1.4" stroke-linejoin="round" d="M18.2 7 L10.4 12 L18.2 17 Z"/></g>"#,
    ),
    (
        "toStart",
        24,
        r#"<g transform="scale(1.0000)"><rect fill="var(--main)" x="5.8" y="6.6" width="2.4" height="10.8" rx="1"/><path fill="var(--main)" stroke="var(--main)" stroke-width="1.4" stroke-linejoin="round" d="M18.2 7 L10.4 12 L18.2 17 Z"/></g>"#,
    ),
    (
        "toStart",
        30,
        r#"<g transform="scale(1.2500)"><rect fill="var(--main)" x="5.8" y="6.6" width="2.4" height="10.8" rx="1"/><path fill="var(--main)" stroke="var(--main)" stroke-width="1.4" stroke-linejoin="round" d="M18.2 7 L10.4 12 L18.2 17 Z"/></g>"#,
    ),
    (
        "toStart",
        36,
        r#"<g transform="scale(1.5000)"><rect fill="var(--main)" x="5.8" y="6.6" width="2.4" height="10.8" rx="1"/><path fill="var(--main)" stroke="var(--main)" stroke-width="1.4" stroke-linejoin="round" d="M18.2 7 L10.4 12 L18.2 17 Z"/></g>"#,
    ),
    (
        "skipFwd",
        16,
        r#"<path class="f1" d="M4 5 L8 8 L4 11 Z M8 5 L12 8 L8 11 Z"/>"#,
    ),
    (
        "skipFwd",
        20,
        r#"<path class="f1" d="M5 6 L10 10 L5 14 Z M10 6 L15 10 L10 14 Z"/>"#,
    ),
    (
        "skipFwd",
        24,
        r#"<path class="f1" d="M6 7 L12 12 L6 17 Z M12 7 L18 12 L12 17 Z"/>"#,
    ),
    (
        "skipFwd",
        30,
        r#"<path class="f1" d="M8 9 L15 15 L8 21 Z M15 9 L22 15 L15 21 Z"/>"#,
    ),
    (
        "skipFwd",
        36,
        r#"<path class="f1" d="M10 11 L18 18 L10 25 Z M18 11 L26 18 L18 25 Z"/>"#,
    ),
    (
        "skipBack",
        16,
        r#"<path class="f1" d="M12 5 L8 8 L12 11 Z M8 5 L4 8 L8 11 Z"/>"#,
    ),
    (
        "skipBack",
        20,
        r#"<path class="f1" d="M15 6 L10 10 L15 14 Z M10 6 L5 10 L10 14 Z"/>"#,
    ),
    (
        "skipBack",
        24,
        r#"<path class="f1" d="M18 7 L12 12 L18 17 Z M12 7 L6 12 L12 17 Z"/>"#,
    ),
    (
        "skipBack",
        30,
        r#"<path class="f1" d="M22 9 L15 15 L22 21 Z M15 9 L8 15 L15 21 Z"/>"#,
    ),
    (
        "skipBack",
        36,
        r#"<path class="f1" d="M26 11 L18 18 L26 25 Z M18 11 L10 18 L18 25 Z"/>"#,
    ),
    (
        "loop",
        16,
        r#"<g transform="scale(0.6667)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M14 5.6 L18 8.4 L14 11.2 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M10 12.8 L6 15.6 L10 18.4 Z"/></g>"#,
    ),
    (
        "loop",
        20,
        r#"<g transform="scale(0.8333)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M14 5.6 L18 8.4 L14 11.2 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M10 12.8 L6 15.6 L10 18.4 Z"/></g>"#,
    ),
    (
        "loop",
        24,
        r#"<g transform="scale(1.0000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M14 5.6 L18 8.4 L14 11.2 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M10 12.8 L6 15.6 L10 18.4 Z"/></g>"#,
    ),
    (
        "loop",
        30,
        r#"<g transform="scale(1.2500)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M14 5.6 L18 8.4 L14 11.2 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M10 12.8 L6 15.6 L10 18.4 Z"/></g>"#,
    ),
    (
        "loop",
        36,
        r#"<g transform="scale(1.5000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.2 14.2 V12.2 A3.8 3.8 0 0 1 10 8.4 H14.6"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M17.8 9.8 V11.8 A3.8 3.8 0 0 1 14 15.6 H9.4"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M14 5.6 L18 8.4 L14 11.2 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.6" stroke-linejoin="round" d="M10 12.8 L6 15.6 L10 18.4 Z"/></g>"#,
    ),
    (
        "metronome",
        16,
        r#"<g transform="scale(0.6667)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.2" stroke-linejoin="round" d="M10.2 4.6 L13.8 4.6 L17.4 18.4 L6.6 18.4 Z"/><path fill="var(--cut)" stroke="var(--cut)" stroke-width="0.6" stroke-linejoin="round" d="M11 7.2 L13 7.2 L14.9 15.2 L9.1 15.2 Z"/><path stroke="var(--main)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12 16.2 L15.6 4.2"/><rect fill="var(--main)" x="12.8" y="8.6" width="2.6" height="1.6" rx="0.5" transform="rotate(16.7 14.1 9.4)"/><circle fill="var(--second)" cx="12" cy="16.4" r="0.9"/><rect fill="var(--main)" x="5.6" y="18.6" width="12.8" height="1.6" rx="0.8"/></g>"#,
    ),
    (
        "metronome",
        20,
        r#"<g transform="scale(0.8333)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.2" stroke-linejoin="round" d="M10.2 4.6 L13.8 4.6 L17.4 18.4 L6.6 18.4 Z"/><path fill="var(--cut)" stroke="var(--cut)" stroke-width="0.6" stroke-linejoin="round" d="M11 7.2 L13 7.2 L14.9 15.2 L9.1 15.2 Z"/><path stroke="var(--main)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12 16.2 L15.6 4.2"/><rect fill="var(--main)" x="12.8" y="8.6" width="2.6" height="1.6" rx="0.5" transform="rotate(16.7 14.1 9.4)"/><circle fill="var(--second)" cx="12" cy="16.4" r="0.9"/><rect fill="var(--main)" x="5.6" y="18.6" width="12.8" height="1.6" rx="0.8"/></g>"#,
    ),
    (
        "metronome",
        24,
        r#"<g transform="scale(1.0000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.2" stroke-linejoin="round" d="M10.2 4.6 L13.8 4.6 L17.4 18.4 L6.6 18.4 Z"/><path fill="var(--cut)" stroke="var(--cut)" stroke-width="0.6" stroke-linejoin="round" d="M11 7.2 L13 7.2 L14.9 15.2 L9.1 15.2 Z"/><path stroke="var(--main)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12 16.2 L15.6 4.2"/><rect fill="var(--main)" x="12.8" y="8.6" width="2.6" height="1.6" rx="0.5" transform="rotate(16.7 14.1 9.4)"/><circle fill="var(--second)" cx="12" cy="16.4" r="0.9"/><rect fill="var(--main)" x="5.6" y="18.6" width="12.8" height="1.6" rx="0.8"/></g>"#,
    ),
    (
        "metronome",
        30,
        r#"<g transform="scale(1.2500)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.2" stroke-linejoin="round" d="M10.2 4.6 L13.8 4.6 L17.4 18.4 L6.6 18.4 Z"/><path fill="var(--cut)" stroke="var(--cut)" stroke-width="0.6" stroke-linejoin="round" d="M11 7.2 L13 7.2 L14.9 15.2 L9.1 15.2 Z"/><path stroke="var(--main)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12 16.2 L15.6 4.2"/><rect fill="var(--main)" x="12.8" y="8.6" width="2.6" height="1.6" rx="0.5" transform="rotate(16.7 14.1 9.4)"/><circle fill="var(--second)" cx="12" cy="16.4" r="0.9"/><rect fill="var(--main)" x="5.6" y="18.6" width="12.8" height="1.6" rx="0.8"/></g>"#,
    ),
    (
        "metronome",
        36,
        r#"<g transform="scale(1.5000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="1.2" stroke-linejoin="round" d="M10.2 4.6 L13.8 4.6 L17.4 18.4 L6.6 18.4 Z"/><path fill="var(--cut)" stroke="var(--cut)" stroke-width="0.6" stroke-linejoin="round" d="M11 7.2 L13 7.2 L14.9 15.2 L9.1 15.2 Z"/><path stroke="var(--main)" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12 16.2 L15.6 4.2"/><rect fill="var(--main)" x="12.8" y="8.6" width="2.6" height="1.6" rx="0.5" transform="rotate(16.7 14.1 9.4)"/><circle fill="var(--second)" cx="12" cy="16.4" r="0.9"/><rect fill="var(--main)" x="5.6" y="18.6" width="12.8" height="1.6" rx="0.8"/></g>"#,
    ),
    (
        "countIn",
        16,
        r#"<rect class="f2" x="3" y="7" width="2" height="2"/><rect class="f2" x="6" y="7" width="2" height="2"/><path class="f1" d="M9 5 L13 8 L9 11 Z"/>"#,
    ),
    (
        "countIn",
        20,
        r#"<rect class="f2" x="4" y="9" width="2" height="2"/><rect class="f2" x="7" y="9" width="2" height="2"/><rect class="f2" x="10" y="9" width="2" height="2"/><path class="f1" d="M13 7 L17 10 L13 13 Z"/>"#,
    ),
    (
        "countIn",
        24,
        r#"<rect class="f2" x="5" y="11" width="2" height="2"/><rect class="f2" x="8" y="11" width="2" height="2"/><rect class="f2" x="11" y="11" width="2" height="2"/><path class="f1" d="M14 8 L19 12 L14 16 Z"/>"#,
    ),
    (
        "countIn",
        30,
        r#"<circle class="f2" cx="8" cy="15" r="1.4"/><circle class="f2" cx="11.5" cy="15" r="1.4"/><circle class="f2" cx="15" cy="15" r="1.4"/><path class="f1" d="M18 10 L24 15 L18 20 Z"/>"#,
    ),
    (
        "countIn",
        36,
        r#"<circle class="f2" cx="9" cy="18" r="1.6"/><circle class="f2" cx="13.5" cy="18" r="1.6"/><circle class="f2" cx="18" cy="18" r="1.6"/><path class="f1" d="M22 12 L29 18 L22 24 Z"/>"#,
    ),
    (
        "follow",
        16,
        r#"<rect class="f1" x="5" y="6" width="1" height="7"/><rect class="f1" x="8" y="8" width="3" height="1"/><g shape-rendering="crispEdges" transform="translate(3,3)"><rect x="0" y="0" width="5" height="1" fill="var(--main)"/><rect x="1" y="1" width="3" height="1" fill="var(--main)"/><rect x="2" y="2" width="1" height="1" fill="var(--main)"/></g><g shape-rendering="crispEdges" transform="translate(11,7)"><rect x="0" y="0" width="1" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="2" width="1" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "follow",
        20,
        r#"<rect class="f1" x="6" y="7" width="1" height="9"/><rect class="f1" x="9" y="10" width="4" height="1"/><g shape-rendering="crispEdges" transform="translate(4,4)"><rect x="0" y="0" width="5" height="1" fill="var(--main)"/><rect x="1" y="1" width="3" height="1" fill="var(--main)"/><rect x="2" y="2" width="1" height="1" fill="var(--main)"/></g><g shape-rendering="crispEdges" transform="translate(13,8)"><rect x="0" y="0" width="1" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="2" width="3" height="1" fill="var(--main)"/><rect x="0" y="3" width="2" height="1" fill="var(--main)"/><rect x="0" y="4" width="1" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "follow",
        24,
        r#"<rect class="f1" x="7" y="7" width="1" height="12"/><rect class="f1" x="11" y="12" width="5" height="1"/><g shape-rendering="crispEdges" transform="translate(5,5)"><rect x="0" y="0" width="5" height="1" fill="var(--main)"/><rect x="1" y="1" width="3" height="1" fill="var(--main)"/><rect x="2" y="2" width="1" height="1" fill="var(--main)"/></g><g shape-rendering="crispEdges" transform="translate(16,10)"><rect x="0" y="0" width="1" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="2" width="3" height="1" fill="var(--main)"/><rect x="0" y="3" width="2" height="1" fill="var(--main)"/><rect x="0" y="4" width="1" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "follow",
        30,
        r#"<path class="f1" d="M6.5 7 H13.5 L10 11.5 Z"/><path class="s1" stroke-width="2" d="M10 10 V24"/><path class="s1" stroke-width="2" stroke-linecap="round" d="M14 15 H22"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M19.5 12.5 L22.5 15 L19.5 17.5"/>"#,
    ),
    (
        "follow",
        36,
        r#"<path class="f1" d="M8 8 H16 L12 13 Z"/><path class="s1" stroke-width="2" d="M12 12 V28"/><path class="s1" stroke-width="2" stroke-linecap="round" d="M17 18 H26"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M23 15 L26.5 18 L23 21"/>"#,
    ),
    (
        "snap",
        16,
        r#"<g shape-rendering="crispEdges" transform="translate(4,3)"><rect x="0" y="0" width="2" height="1" fill="var(--main)"/><rect x="6" y="0" width="2" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="6" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="3" width="2" height="1" fill="var(--main)"/><rect x="6" y="3" width="2" height="1" fill="var(--main)"/><rect x="0" y="4" width="2" height="1" fill="var(--main)"/><rect x="6" y="4" width="2" height="1" fill="var(--main)"/><rect x="0" y="5" width="2" height="1" fill="var(--main)"/><rect x="6" y="5" width="2" height="1" fill="var(--main)"/><rect x="0" y="6" width="2" height="1" fill="var(--main)"/><rect x="6" y="6" width="2" height="1" fill="var(--main)"/><rect x="0" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="1" y="7" width="2" height="1" fill="var(--main)"/><rect x="5" y="7" width="2" height="1" fill="var(--main)"/><rect x="7" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="1" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="2" y="8" width="4" height="1" fill="var(--main)"/><rect x="6" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g>"#,
    ),
    (
        "snap",
        20,
        r#"<g shape-rendering="crispEdges" transform="translate(6,4)"><rect x="0" y="0" width="2" height="1" fill="var(--main)"/><rect x="6" y="0" width="2" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="6" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="3" width="2" height="1" fill="var(--main)"/><rect x="6" y="3" width="2" height="1" fill="var(--main)"/><rect x="0" y="4" width="2" height="1" fill="var(--main)"/><rect x="6" y="4" width="2" height="1" fill="var(--main)"/><rect x="0" y="5" width="2" height="1" fill="var(--main)"/><rect x="6" y="5" width="2" height="1" fill="var(--main)"/><rect x="0" y="6" width="2" height="1" fill="var(--main)"/><rect x="6" y="6" width="2" height="1" fill="var(--main)"/><rect x="0" y="7" width="2" height="1" fill="var(--main)"/><rect x="6" y="7" width="2" height="1" fill="var(--main)"/><rect x="0" y="8" width="2" height="1" fill="var(--main)"/><rect x="6" y="8" width="2" height="1" fill="var(--main)"/><rect x="0" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="1" y="9" width="2" height="1" fill="var(--main)"/><rect x="5" y="9" width="2" height="1" fill="var(--main)"/><rect x="7" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="1" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="2" y="10" width="4" height="1" fill="var(--main)"/><rect x="6" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g>"#,
    ),
    (
        "snap",
        24,
        r#"<rect class="f1" x="7" y="6" width="2" height="3"/><rect class="f1" x="15" y="6" width="2" height="3"/><path class="s1" stroke-width="2" d="M8 10 V13 A4 4 0 0 0 16 13 V10"/>"#,
    ),
    (
        "snap",
        30,
        r#"<rect class="f1" x="8" y="7" width="3" height="3"/><rect class="f1" x="19" y="7" width="3" height="3"/><path class="s1" stroke-width="3" d="M9.5 11 V15 A5.5 5.5 0 0 0 20.5 15 V11"/>"#,
    ),
    (
        "snap",
        36,
        r#"<rect class="f1" x="10" y="8" width="3" height="3" rx="0.5"/><rect class="f1" x="23" y="8" width="3" height="3" rx="0.5"/><path class="s1" stroke-width="3" d="M11.5 13 V18 A6.5 6.5 0 0 0 24.5 18 V13"/>"#,
    ),
    (
        "undo",
        16,
        r#"<path class="s1" stroke-width="1" d="M6 6.5 H9.5 A3 3 0 0 1 9.5 12.5 H6"/><g shape-rendering="crispEdges" transform="translate(3,4)"><rect x="2" y="0" width="1" height="1" fill="var(--main)"/><rect x="1" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="2" width="3" height="1" fill="var(--main)"/><rect x="1" y="3" width="2" height="1" fill="var(--main)"/><rect x="2" y="4" width="1" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "undo",
        20,
        r#"<g transform="translate(3,2)"><g shape-rendering="crispEdges"><rect x="4" y="4" width="1" height="1" fill="var(--main)"/><rect x="3" y="5" width="2" height="1" fill="var(--main)"/><rect x="2" y="6" width="8" height="1" fill="var(--main)"/><rect x="10" y="6" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="3" y="7" width="2" height="1" fill="var(--main)"/><rect x="11" y="7" width="1" height="1" fill="var(--main)"/><rect x="4" y="8" width="1" height="1" fill="var(--main)"/><rect x="11" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="12" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="12" y="9" width="1" height="1" fill="var(--main)"/><rect x="11" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="12" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="11" y="11" width="1" height="1" fill="var(--main)"/><rect x="5" y="12" width="6" height="1" fill="var(--main)"/><rect x="11" y="12" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g></g>"#,
    ),
    (
        "undo",
        24,
        r#"<g transform="translate(3,2)"><g shape-rendering="crispEdges"><rect x="6" y="4" width="1" height="1" fill="var(--main)"/><rect x="5" y="5" width="2" height="1" fill="var(--main)"/><rect x="4" y="6" width="3" height="1" fill="var(--main)"/><rect x="3" y="7" width="10" height="1" fill="var(--main)"/><rect x="13" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="4" y="8" width="3" height="1" fill="var(--main)"/><rect x="13" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="14" y="8" width="1" height="1" fill="var(--main)"/><rect x="5" y="9" width="2" height="1" fill="var(--main)"/><rect x="14" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="15" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="6" y="10" width="1" height="1" fill="var(--main)"/><rect x="14" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="15" y="10" width="1" height="1" fill="var(--main)"/><rect x="15" y="11" width="1" height="1" fill="var(--main)"/><rect x="14" y="12" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="15" y="12" width="1" height="1" fill="var(--main)"/><rect x="14" y="13" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="15" y="13" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="13" y="14" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="14" y="14" width="1" height="1" fill="var(--main)"/><rect x="7" y="15" width="6" height="1" fill="var(--main)"/><rect x="13" y="15" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g></g>"#,
    ),
    (
        "undo",
        30,
        r#"<path class="s1" stroke-width="2" stroke-linecap="round" d="M8.5 11 H17 A5 5 0 0 1 17 21 H10"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M11.5 7.5 L8 11 L11.5 14.5"/>"#,
    ),
    (
        "undo",
        36,
        r#"<path class="s1" stroke-width="2" stroke-linecap="round" d="M9.5 13 H20.5 A6 6 0 0 1 20.5 25 H11.5"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M13 9 L9 13 L13 17"/>"#,
    ),
    (
        "redo",
        16,
        r#"<path class="s1" stroke-width="1" d="M10 6.5 H6.5 A3 3 0 0 0 6.5 12.5 H10"/><g shape-rendering="crispEdges" transform="translate(10,4)"><rect x="0" y="0" width="1" height="1" fill="var(--main)"/><rect x="0" y="1" width="2" height="1" fill="var(--main)"/><rect x="0" y="2" width="3" height="1" fill="var(--main)"/><rect x="0" y="3" width="2" height="1" fill="var(--main)"/><rect x="0" y="4" width="1" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "redo",
        20,
        r#"<g transform="translate(2,2)"><g shape-rendering="crispEdges"><rect x="11" y="4" width="1" height="1" fill="var(--main)"/><rect x="11" y="5" width="2" height="1" fill="var(--main)"/><rect x="5" y="6" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="6" y="6" width="8" height="1" fill="var(--main)"/><rect x="4" y="7" width="1" height="1" fill="var(--main)"/><rect x="11" y="7" width="2" height="1" fill="var(--main)"/><rect x="3" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="4" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="11" y="8" width="1" height="1" fill="var(--main)"/><rect x="3" y="9" width="1" height="1" fill="var(--main)"/><rect x="3" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="4" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="4" y="11" width="1" height="1" fill="var(--main)"/><rect x="4" y="12" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="5" y="12" width="6" height="1" fill="var(--main)"/></g></g>"#,
    ),
    (
        "redo",
        24,
        r#"<g transform="translate(2,2)"><g shape-rendering="crispEdges"><rect x="13" y="4" width="1" height="1" fill="var(--main)"/><rect x="13" y="5" width="2" height="1" fill="var(--main)"/><rect x="13" y="6" width="3" height="1" fill="var(--main)"/><rect x="6" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="7" y="7" width="10" height="1" fill="var(--main)"/><rect x="5" y="8" width="1" height="1" fill="var(--main)"/><rect x="6" y="8" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="13" y="8" width="3" height="1" fill="var(--main)"/><rect x="4" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="5" y="9" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="13" y="9" width="2" height="1" fill="var(--main)"/><rect x="4" y="10" width="1" height="1" fill="var(--main)"/><rect x="5" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="13" y="10" width="1" height="1" fill="var(--main)"/><rect x="4" y="11" width="1" height="1" fill="var(--main)"/><rect x="4" y="12" width="1" height="1" fill="var(--main)"/><rect x="5" y="12" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="4" y="13" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="5" y="13" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="5" y="14" width="1" height="1" fill="var(--main)"/><rect x="6" y="14" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="6" y="15" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/><rect x="7" y="15" width="6" height="1" fill="var(--main)"/></g></g>"#,
    ),
    (
        "redo",
        30,
        r#"<path class="s1" stroke-width="2" stroke-linecap="round" d="M21.5 11 H13 A5 5 0 0 0 13 21 H20"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M18.5 7.5 L22 11 L18.5 14.5"/>"#,
    ),
    (
        "redo",
        36,
        r#"<path class="s1" stroke-width="2" stroke-linecap="round" d="M26.5 13 H15.5 A6 6 0 0 0 15.5 25 H24.5"/><path class="s1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M23 9 L27 13 L23 17"/>"#,
    ),
    (
        "draw",
        16,
        r#"<g transform="scale(0.6667)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M14 6.46 L14.98 5.49 L18.51 9.02 L17.54 10 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L16.31 4.15 L19.85 7.69 L10.42 17.11 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L5.92 18.08 L10.42 17.11"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M6.31 16.28 L5.92 18.08 L7.72 17.69 Z"/></g>"#,
    ),
    (
        "draw",
        20,
        r#"<g transform="scale(0.8333)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M14 6.46 L14.98 5.49 L18.51 9.02 L17.54 10 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L16.31 4.15 L19.85 7.69 L10.42 17.11 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L5.92 18.08 L10.42 17.11"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M6.31 16.28 L5.92 18.08 L7.72 17.69 Z"/></g>"#,
    ),
    (
        "draw",
        24,
        r#"<g transform="scale(1.0000)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M14 6.46 L14.98 5.49 L18.51 9.02 L17.54 10 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L16.31 4.15 L19.85 7.69 L10.42 17.11 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L5.92 18.08 L10.42 17.11"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M6.31 16.28 L5.92 18.08 L7.72 17.69 Z"/></g>"#,
    ),
    (
        "draw",
        30,
        r#"<g transform="scale(1.2500)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M14 6.46 L14.98 5.49 L18.51 9.02 L17.54 10 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L16.31 4.15 L19.85 7.69 L10.42 17.11 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L5.92 18.08 L10.42 17.11"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M6.31 16.28 L5.92 18.08 L7.72 17.69 Z"/></g>"#,
    ),
    (
        "draw",
        36,
        r#"<g transform="scale(1.5000)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M14 6.46 L14.98 5.49 L18.51 9.02 L17.54 10 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L16.31 4.15 L19.85 7.69 L10.42 17.11 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.89 13.58 L5.92 18.08 L10.42 17.11"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M6.31 16.28 L5.92 18.08 L7.72 17.69 Z"/></g>"#,
    ),
    (
        "select",
        16,
        r#"<g transform="scale(0.6667)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M7 4.2 L7 17.6 L10.5 14.3 L13 19.6 L15.3 18.6 L12.8 13.3 L17.5 13.3 Z"/></g>"#,
    ),
    (
        "select",
        20,
        r#"<g transform="scale(0.8333)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M7 4.2 L7 17.6 L10.5 14.3 L13 19.6 L15.3 18.6 L12.8 13.3 L17.5 13.3 Z"/></g>"#,
    ),
    (
        "select",
        24,
        r#"<g transform="scale(1.0000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M7 4.2 L7 17.6 L10.5 14.3 L13 19.6 L15.3 18.6 L12.8 13.3 L17.5 13.3 Z"/></g>"#,
    ),
    (
        "select",
        30,
        r#"<g transform="scale(1.2500)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M7 4.2 L7 17.6 L10.5 14.3 L13 19.6 L15.3 18.6 L12.8 13.3 L17.5 13.3 Z"/></g>"#,
    ),
    (
        "select",
        36,
        r#"<g transform="scale(1.5000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M7 4.2 L7 17.6 L10.5 14.3 L13 19.6 L15.3 18.6 L12.8 13.3 L17.5 13.3 Z"/></g>"#,
    ),
    (
        "slice",
        16,
        r#"<g transform="scale(0.6667)"><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M14.2 15.4 L10.81 12.23 L9.08 8.4 L7.4 2.6 L10.9 8.79 L12.4 11.39 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M9.8 15.4 L13.19 12.23 L14.92 8.4 L16.6 2.6 L13.1 8.79 L11.6 11.39 Z"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="16.3" cy="18.3" rx="2.75" ry="2.35" transform="rotate(18 16.3 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14 15 L14.9 16.2"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="7.7" cy="18.3" rx="2.75" ry="2.35" transform="rotate(-18 7.7 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10 15 L9.1 16.2"/><circle fill="var(--cut)" cx="12" cy="11.6" r="1.25"/><circle fill="var(--second)" cx="12" cy="11.6" r="0.6"/></g>"#,
    ),
    (
        "slice",
        20,
        r#"<g transform="scale(0.8333)"><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M14.2 15.4 L10.81 12.23 L9.08 8.4 L7.4 2.6 L10.9 8.79 L12.4 11.39 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M9.8 15.4 L13.19 12.23 L14.92 8.4 L16.6 2.6 L13.1 8.79 L11.6 11.39 Z"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="16.3" cy="18.3" rx="2.75" ry="2.35" transform="rotate(18 16.3 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14 15 L14.9 16.2"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="7.7" cy="18.3" rx="2.75" ry="2.35" transform="rotate(-18 7.7 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10 15 L9.1 16.2"/><circle fill="var(--cut)" cx="12" cy="11.6" r="1.25"/><circle fill="var(--second)" cx="12" cy="11.6" r="0.6"/></g>"#,
    ),
    (
        "slice",
        24,
        r#"<g transform="scale(1.0000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M14.2 15.4 L10.81 12.23 L9.08 8.4 L7.4 2.6 L10.9 8.79 L12.4 11.39 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M9.8 15.4 L13.19 12.23 L14.92 8.4 L16.6 2.6 L13.1 8.79 L11.6 11.39 Z"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="16.3" cy="18.3" rx="2.75" ry="2.35" transform="rotate(18 16.3 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14 15 L14.9 16.2"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="7.7" cy="18.3" rx="2.75" ry="2.35" transform="rotate(-18 7.7 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10 15 L9.1 16.2"/><circle fill="var(--cut)" cx="12" cy="11.6" r="1.25"/><circle fill="var(--second)" cx="12" cy="11.6" r="0.6"/></g>"#,
    ),
    (
        "slice",
        30,
        r#"<g transform="scale(1.2500)"><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M14.2 15.4 L10.81 12.23 L9.08 8.4 L7.4 2.6 L10.9 8.79 L12.4 11.39 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M9.8 15.4 L13.19 12.23 L14.92 8.4 L16.6 2.6 L13.1 8.79 L11.6 11.39 Z"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="16.3" cy="18.3" rx="2.75" ry="2.35" transform="rotate(18 16.3 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14 15 L14.9 16.2"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="7.7" cy="18.3" rx="2.75" ry="2.35" transform="rotate(-18 7.7 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10 15 L9.1 16.2"/><circle fill="var(--cut)" cx="12" cy="11.6" r="1.25"/><circle fill="var(--second)" cx="12" cy="11.6" r="0.6"/></g>"#,
    ),
    (
        "slice",
        36,
        r#"<g transform="scale(1.5000)"><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M14.2 15.4 L10.81 12.23 L9.08 8.4 L7.4 2.6 L10.9 8.79 L12.4 11.39 Z"/><path fill="var(--main)" stroke="var(--main)" stroke-width="0.4" stroke-linejoin="round" d="M9.8 15.4 L13.19 12.23 L14.92 8.4 L16.6 2.6 L13.1 8.79 L11.6 11.39 Z"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="16.3" cy="18.3" rx="2.75" ry="2.35" transform="rotate(18 16.3 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14 15 L14.9 16.2"/><ellipse stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="7.7" cy="18.3" rx="2.75" ry="2.35" transform="rotate(-18 7.7 18.3)"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10 15 L9.1 16.2"/><circle fill="var(--cut)" cx="12" cy="11.6" r="1.25"/><circle fill="var(--second)" cx="12" cy="11.6" r="0.6"/></g>"#,
    ),
    (
        "erase",
        16,
        r#"<g transform="scale(0.6667)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M10.16 7.71 L15.11 3.56 L19.74 9.07 L14.79 13.22 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.46 13.33 L15.11 3.56 L19.74 9.07 L8.09 18.84 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10.16 7.71 L14.79 13.22"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12.96 7.15 L15.83 10.56"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.01 6.27 L16.88 9.69"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.6 20.6 L13.4 20.6"/><circle fill="var(--main)" cx="16" cy="20.6" r="0.85"/></g>"#,
    ),
    (
        "erase",
        20,
        r#"<g transform="scale(0.8333)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M10.16 7.71 L15.11 3.56 L19.74 9.07 L14.79 13.22 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.46 13.33 L15.11 3.56 L19.74 9.07 L8.09 18.84 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10.16 7.71 L14.79 13.22"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12.96 7.15 L15.83 10.56"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.01 6.27 L16.88 9.69"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.6 20.6 L13.4 20.6"/><circle fill="var(--main)" cx="16" cy="20.6" r="0.85"/></g>"#,
    ),
    (
        "erase",
        24,
        r#"<g transform="scale(1.0000)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M10.16 7.71 L15.11 3.56 L19.74 9.07 L14.79 13.22 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.46 13.33 L15.11 3.56 L19.74 9.07 L8.09 18.84 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10.16 7.71 L14.79 13.22"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12.96 7.15 L15.83 10.56"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.01 6.27 L16.88 9.69"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.6 20.6 L13.4 20.6"/><circle fill="var(--main)" cx="16" cy="20.6" r="0.85"/></g>"#,
    ),
    (
        "erase",
        30,
        r#"<g transform="scale(1.2500)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M10.16 7.71 L15.11 3.56 L19.74 9.07 L14.79 13.22 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.46 13.33 L15.11 3.56 L19.74 9.07 L8.09 18.84 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10.16 7.71 L14.79 13.22"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12.96 7.15 L15.83 10.56"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.01 6.27 L16.88 9.69"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.6 20.6 L13.4 20.6"/><circle fill="var(--main)" cx="16" cy="20.6" r="0.85"/></g>"#,
    ),
    (
        "erase",
        36,
        r#"<g transform="scale(1.5000)"><path fill="var(--second)" stroke="var(--second)" stroke-width="0.4" stroke-linejoin="round" d="M10.16 7.71 L15.11 3.56 L19.74 9.07 L14.79 13.22 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.46 13.33 L15.11 3.56 L19.74 9.07 L8.09 18.84 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M10.16 7.71 L14.79 13.22"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M12.96 7.15 L15.83 10.56"/><path stroke="var(--cut)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.01 6.27 L16.88 9.69"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M3.6 20.6 L13.4 20.6"/><circle fill="var(--main)" cx="16" cy="20.6" r="0.85"/></g>"#,
    ),
    (
        "muteTool",
        16,
        r#"<g transform="scale(0.6667)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M4.4 9.4 L7.6 9.4 L11.6 5.4 L11.6 18.6 L7.6 14.6 L4.4 14.6 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.6 9.4 L19.6 14.4 M19.6 9.4 L14.6 14.4"/></g>"#,
    ),
    (
        "muteTool",
        20,
        r#"<g transform="scale(0.8333)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M4.4 9.4 L7.6 9.4 L11.6 5.4 L11.6 18.6 L7.6 14.6 L4.4 14.6 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.6 9.4 L19.6 14.4 M19.6 9.4 L14.6 14.4"/></g>"#,
    ),
    (
        "muteTool",
        24,
        r#"<g transform="scale(1.0000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M4.4 9.4 L7.6 9.4 L11.6 5.4 L11.6 18.6 L7.6 14.6 L4.4 14.6 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.6 9.4 L19.6 14.4 M19.6 9.4 L14.6 14.4"/></g>"#,
    ),
    (
        "muteTool",
        30,
        r#"<g transform="scale(1.2500)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M4.4 9.4 L7.6 9.4 L11.6 5.4 L11.6 18.6 L7.6 14.6 L4.4 14.6 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.6 9.4 L19.6 14.4 M19.6 9.4 L14.6 14.4"/></g>"#,
    ),
    (
        "muteTool",
        36,
        r#"<g transform="scale(1.5000)"><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M4.4 9.4 L7.6 9.4 L11.6 5.4 L11.6 18.6 L7.6 14.6 L4.4 14.6 Z"/><path stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.6 9.4 L19.6 14.4 M19.6 9.4 L14.6 14.4"/></g>"#,
    ),
    (
        "zoom",
        16,
        r#"<g transform="scale(0.6667)"><circle stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="10.2" cy="10.2" r="5.9"/><path stroke="var(--second)" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.91 9 A3.5 3.5 0 0 1 10.51 6.71"/><path stroke="var(--main)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.45 14.45 L15.75 15.75"/><path stroke="var(--main)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M16.45 16.45 L20.4 20.4"/></g>"#,
    ),
    (
        "zoom",
        20,
        r#"<g transform="scale(0.8333)"><circle stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="10.2" cy="10.2" r="5.9"/><path stroke="var(--second)" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.91 9 A3.5 3.5 0 0 1 10.51 6.71"/><path stroke="var(--main)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.45 14.45 L15.75 15.75"/><path stroke="var(--main)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M16.45 16.45 L20.4 20.4"/></g>"#,
    ),
    (
        "zoom",
        24,
        r#"<g transform="scale(1.0000)"><circle stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="10.2" cy="10.2" r="5.9"/><path stroke="var(--second)" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.91 9 A3.5 3.5 0 0 1 10.51 6.71"/><path stroke="var(--main)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.45 14.45 L15.75 15.75"/><path stroke="var(--main)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M16.45 16.45 L20.4 20.4"/></g>"#,
    ),
    (
        "zoom",
        30,
        r#"<g transform="scale(1.2500)"><circle stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="10.2" cy="10.2" r="5.9"/><path stroke="var(--second)" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.91 9 A3.5 3.5 0 0 1 10.51 6.71"/><path stroke="var(--main)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.45 14.45 L15.75 15.75"/><path stroke="var(--main)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M16.45 16.45 L20.4 20.4"/></g>"#,
    ),
    (
        "zoom",
        36,
        r#"<g transform="scale(1.5000)"><circle stroke="var(--main)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none" cx="10.2" cy="10.2" r="5.9"/><path stroke="var(--second)" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6.91 9 A3.5 3.5 0 0 1 10.51 6.71"/><path stroke="var(--main)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M14.45 14.45 L15.75 15.75"/><path stroke="var(--main)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M16.45 16.45 L20.4 20.4"/></g>"#,
    ),
    (
        "pick",
        16,
        r#"<g shape-rendering="crispEdges" transform="translate(4,3)"><rect x="7" y="0" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="8" y="0" width="1" height="1" fill="var(--main)"/><rect x="9" y="0" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="7" y="1" width="3" height="1" fill="var(--main)"/><rect x="7" y="2" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="8" y="2" width="1" height="1" fill="var(--main)"/><rect x="9" y="2" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="5" y="3" width="1" height="1" fill="var(--main)"/><rect x="6" y="4" width="1" height="1" fill="var(--main)"/><rect x="5" y="5" width="1" height="1" fill="var(--second)"/><rect x="7" y="5" width="1" height="1" fill="var(--main)"/><rect x="4" y="6" width="1" height="1" fill="var(--second)"/><rect x="3" y="7" width="1" height="1" fill="var(--second)"/><rect x="2" y="8" width="1" height="1" fill="var(--second)"/><rect x="1" y="9" width="1" height="1" fill="var(--main)"/><rect x="0" y="10" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g>"#,
    ),
    (
        "pick",
        20,
        r#"<g transform="translate(2,3)"><g shape-rendering="crispEdges"><rect x="11" y="2" width="2" height="1" fill="var(--main)"/><rect x="10" y="3" width="4" height="1" fill="var(--main)"/><rect x="10" y="4" width="4" height="1" fill="var(--main)"/><rect x="8" y="5" width="1" height="1" fill="var(--main)"/><rect x="11" y="5" width="2" height="1" fill="var(--main)"/><rect x="9" y="6" width="1" height="1" fill="var(--main)"/><rect x="7" y="7" width="2" height="1" fill="var(--second)"/><rect x="10" y="7" width="1" height="1" fill="var(--main)"/><rect x="6" y="8" width="2" height="1" fill="var(--second)"/><rect x="5" y="9" width="2" height="1" fill="var(--second)"/><rect x="4" y="10" width="2" height="1" fill="var(--second)"/><rect x="3" y="11" width="2" height="1" fill="var(--second)"/><rect x="2" y="12" width="1" height="1" fill="var(--main)"/><rect x="3" y="12" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g></g>"#,
    ),
    (
        "pick",
        24,
        r#"<g transform="translate(2,3)"><g shape-rendering="crispEdges"><rect x="14" y="3" width="2" height="1" fill="var(--main)"/><rect x="13" y="4" width="4" height="1" fill="var(--main)"/><rect x="13" y="5" width="4" height="1" fill="var(--main)"/><rect x="10" y="6" width="1" height="1" fill="var(--main)"/><rect x="14" y="6" width="2" height="1" fill="var(--main)"/><rect x="11" y="7" width="1" height="1" fill="var(--main)"/><rect x="12" y="8" width="1" height="1" fill="var(--main)"/><rect x="9" y="9" width="3" height="1" fill="var(--second)"/><rect x="13" y="9" width="1" height="1" fill="var(--main)"/><rect x="8" y="10" width="3" height="1" fill="var(--second)"/><rect x="7" y="11" width="3" height="1" fill="var(--second)"/><rect x="6" y="12" width="3" height="1" fill="var(--second)"/><rect x="5" y="13" width="3" height="1" fill="var(--second)"/><rect x="4" y="14" width="3" height="1" fill="var(--second)"/><rect x="3" y="15" width="1" height="1" fill="var(--main)"/><rect x="4" y="15" width="1" height="1" fill="var(--main)" fill-opacity="0.6"/></g></g>"#,
    ),
    (
        "pick",
        30,
        r#"<g transform="translate(3,3)"><g transform="rotate(-45 12 12)"><rect class="f1" x="15.5" y="9" width="6" height="6" rx="2.5"/><rect class="f1" x="13" y="8" width="1.5" height="8"/><rect class="f2" x="5" y="10.75" width="7" height="2.5"/><path class="f1" d="M2.5 12 L5 10.75 V13.25 Z"/></g></g>"#,
    ),
    (
        "pick",
        36,
        r#"<g transform="translate(2,2)"><g transform="rotate(-45 15.5 15.5)"><rect class="f1" x="19.5" y="12" width="7.5" height="7" rx="3"/><rect class="f1" x="16.5" y="10.5" width="2" height="10"/><rect class="f2" x="6.5" y="14" width="9" height="3"/><path class="f1" d="M3 15.5 L6.5 14 V17 Z"/></g></g>"#,
    ),
    (
        "gear",
        16,
        r#"<g shape-rendering="crispEdges" transform="translate(3,3)"><rect x="4" y="0" width="2" height="1" fill="var(--main)"/><rect x="3" y="1" width="4" height="1" fill="var(--main)"/><rect x="1" y="2" width="8" height="1" fill="var(--main)"/><rect x="1" y="3" width="3" height="1" fill="var(--main)"/><rect x="6" y="3" width="3" height="1" fill="var(--main)"/><rect x="0" y="4" width="3" height="1" fill="var(--main)"/><rect x="7" y="4" width="3" height="1" fill="var(--main)"/><rect x="0" y="5" width="3" height="1" fill="var(--main)"/><rect x="7" y="5" width="3" height="1" fill="var(--main)"/><rect x="1" y="6" width="3" height="1" fill="var(--main)"/><rect x="6" y="6" width="3" height="1" fill="var(--main)"/><rect x="1" y="7" width="8" height="1" fill="var(--main)"/><rect x="3" y="8" width="4" height="1" fill="var(--main)"/><rect x="4" y="9" width="2" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "gear",
        20,
        r#"<g transform="translate(2,2)"><g transform="translate(2,2)"><g shape-rendering="crispEdges"><rect x="5" y="0" width="2" height="1" fill="var(--main)"/><rect x="2" y="1" width="1" height="1" fill="var(--main)"/><rect x="5" y="1" width="2" height="1" fill="var(--main)"/><rect x="9" y="1" width="1" height="1" fill="var(--main)"/><rect x="1" y="2" width="10" height="1" fill="var(--main)"/><rect x="2" y="3" width="8" height="1" fill="var(--main)"/><rect x="2" y="4" width="2" height="1" fill="var(--main)"/><rect x="4" y="4" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="7" y="4" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="8" y="4" width="2" height="1" fill="var(--main)"/><rect x="0" y="5" width="4" height="1" fill="var(--main)"/><rect x="8" y="5" width="4" height="1" fill="var(--main)"/><rect x="0" y="6" width="4" height="1" fill="var(--main)"/><rect x="8" y="6" width="4" height="1" fill="var(--main)"/><rect x="2" y="7" width="2" height="1" fill="var(--main)"/><rect x="4" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="7" y="7" width="1" height="1" fill="var(--main)" fill-opacity="0.3"/><rect x="8" y="7" width="2" height="1" fill="var(--main)"/><rect x="2" y="8" width="8" height="1" fill="var(--main)"/><rect x="1" y="9" width="10" height="1" fill="var(--main)"/><rect x="2" y="10" width="1" height="1" fill="var(--main)"/><rect x="5" y="10" width="2" height="1" fill="var(--main)"/><rect x="9" y="10" width="1" height="1" fill="var(--main)"/><rect x="5" y="11" width="2" height="1" fill="var(--main)"/></g></g></g>"#,
    ),
    (
        "gear",
        24,
        r#"<g transform="translate(2,2)"><g transform="translate(3,3)"><g shape-rendering="crispEdges"><rect x="5" y="0" width="4" height="1" fill="var(--main)"/><rect x="5" y="1" width="4" height="1" fill="var(--main)"/><rect x="2" y="2" width="2" height="1" fill="var(--main)"/><rect x="5" y="2" width="4" height="1" fill="var(--main)"/><rect x="10" y="2" width="2" height="1" fill="var(--main)"/><rect x="2" y="3" width="10" height="1" fill="var(--main)"/><rect x="3" y="4" width="3" height="1" fill="var(--main)"/><rect x="8" y="4" width="3" height="1" fill="var(--main)"/><rect x="0" y="5" width="5" height="1" fill="var(--main)"/><rect x="9" y="5" width="5" height="1" fill="var(--main)"/><rect x="0" y="6" width="4" height="1" fill="var(--main)"/><rect x="10" y="6" width="4" height="1" fill="var(--main)"/><rect x="0" y="7" width="4" height="1" fill="var(--main)"/><rect x="10" y="7" width="4" height="1" fill="var(--main)"/><rect x="0" y="8" width="5" height="1" fill="var(--main)"/><rect x="9" y="8" width="5" height="1" fill="var(--main)"/><rect x="3" y="9" width="3" height="1" fill="var(--main)"/><rect x="8" y="9" width="3" height="1" fill="var(--main)"/><rect x="2" y="10" width="10" height="1" fill="var(--main)"/><rect x="2" y="11" width="2" height="1" fill="var(--main)"/><rect x="5" y="11" width="4" height="1" fill="var(--main)"/><rect x="10" y="11" width="2" height="1" fill="var(--main)"/><rect x="5" y="12" width="4" height="1" fill="var(--main)"/><rect x="5" y="13" width="4" height="1" fill="var(--main)"/></g></g></g>"#,
    ),
    (
        "gear",
        30,
        r#"<g transform="translate(3,3)"><circle class="s1" stroke-width="3" cx="12" cy="12" r="5"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(0 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(45 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(90 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(135 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(180 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(225 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(270 12 12)"/><rect class="f1" x="10.5" y="2.5" width="3" height="3.5" transform="rotate(315 12 12)"/><circle class="f2" cx="12" cy="12" r="1.5"/></g>"#,
    ),
    (
        "gear",
        36,
        r#"<g transform="translate(2,2)"><circle class="s1" stroke-width="3.5" cx="15.5" cy="15.5" r="6.25"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(0 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(45 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(90 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(135 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(180 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(225 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(270 15.5 15.5)"/><rect class="f1" x="13.5" y="4" width="4" height="4" transform="rotate(315 15.5 15.5)"/><circle class="f2" cx="15.5" cy="15.5" r="2"/></g>"#,
    ),
    (
        "arrangement",
        16,
        r#"<rect class="f1" x="3" y="4" width="7" height="2" rx="0.5"/><rect class="f1" x="6" y="7" width="7" height="2" rx="0.5"/><rect class="f1" x="3" y="10" width="5" height="2" rx="0.5"/>"#,
    ),
    (
        "arrangement",
        20,
        r#"<rect class="f1" x="4" y="5" width="8" height="2" rx="1"/><rect class="f1" x="8" y="9" width="8" height="2" rx="1"/><rect class="f1" x="4" y="13" width="5" height="2" rx="1"/>"#,
    ),
    (
        "arrangement",
        24,
        r#"<rect class="f1" x="5" y="6" width="9" height="2" rx="1"/><rect class="f1" x="10" y="11" width="9" height="2" rx="1"/><rect class="f1" x="5" y="16" width="6" height="2" rx="1"/>"#,
    ),
    (
        "arrangement",
        30,
        r#"<rect class="f1" x="7" y="8" width="10" height="3" rx="1.5"/><rect class="f1" x="12" y="14" width="11" height="3" rx="1.5"/><rect class="f1" x="7" y="20" width="7" height="3" rx="1.5"/>"#,
    ),
    (
        "arrangement",
        36,
        r#"<rect class="f1" x="7" y="10" width="13" height="4" rx="2"/><rect class="f1" x="14" y="16" width="15" height="4" rx="2"/><rect class="f1" x="7" y="22" width="9" height="4" rx="2"/>"#,
    ),
    (
        "pianoRoll",
        16,
        r#"<path class="s1" stroke-width="1" d="M3.5 4.5 H12.5 V11.5 H3.5 Z"/><rect class="f1" x="6" y="8" width="1" height="3"/><rect class="f1" x="9" y="8" width="1" height="3"/><rect class="f1" x="5" y="5" width="2" height="3"/><rect class="f1" x="9" y="5" width="2" height="3"/>"#,
    ),
    (
        "pianoRoll",
        20,
        r#"<path class="s1" stroke-width="1" d="M3.5 5.5 H15.5 V14.5 H3.5 Z"/><rect class="f1" x="7" y="10" width="1" height="4"/><rect class="f1" x="11" y="10" width="1" height="4"/><rect class="f1" x="6" y="6" width="3" height="4"/><rect class="f1" x="10" y="6" width="3" height="4"/>"#,
    ),
    (
        "pianoRoll",
        24,
        r#"<path class="s1" stroke-width="1" d="M4.5 6.5 H19.5 V17.5 H4.5 Z"/><rect class="f1" x="9" y="12" width="1" height="5"/><rect class="f1" x="14" y="12" width="1" height="5"/><rect class="f1" x="8" y="7" width="3" height="5"/><rect class="f1" x="13" y="7" width="3" height="5"/>"#,
    ),
    (
        "pianoRoll",
        30,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M6 7 H24 V23 H6 Z"/><rect class="f1" x="11" y="16" width="2" height="7"/><rect class="f1" x="17" y="16" width="2" height="7"/><rect class="f1" x="10" y="7" width="4" height="9"/><rect class="f1" x="16" y="7" width="4" height="9"/>"#,
    ),
    (
        "pianoRoll",
        36,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M6 8 H30 V28 H6 Z"/><rect class="f1" x="13" y="18" width="2" height="10"/><rect class="f1" x="21" y="18" width="2" height="10"/><rect class="f1" x="12" y="8" width="4" height="10"/><rect class="f1" x="20" y="8" width="4" height="10"/>"#,
    ),
    (
        "rack",
        16,
        r#"<rect class="f1" x="2" y="6" width="2" height="1"/><rect class="f1" x="5" y="5" width="2" height="2"/><rect class="f2" x="8" y="5" width="2" height="2"/><rect class="f1" x="11" y="5" width="2" height="2"/><rect class="f1" x="2" y="10" width="2" height="1"/><rect class="f2" x="5" y="9" width="2" height="2"/><rect class="f1" x="8" y="9" width="2" height="2"/><rect class="f2" x="11" y="9" width="2" height="2"/>"#,
    ),
    (
        "rack",
        20,
        r#"<rect class="f1" x="3" y="7" width="2" height="1"/><rect class="f1" x="6" y="6" width="3" height="3"/><rect class="f2" x="10" y="6" width="3" height="3"/><rect class="f1" x="14" y="6" width="3" height="3"/><rect class="f1" x="3" y="12" width="2" height="1"/><rect class="f2" x="6" y="11" width="3" height="3"/><rect class="f1" x="10" y="11" width="3" height="3"/><rect class="f2" x="14" y="11" width="3" height="3"/>"#,
    ),
    (
        "rack",
        24,
        r#"<rect class="f1" x="5" y="8" width="3" height="1" rx="0.5"/><rect class="f1" x="9" y="7" width="3" height="3" rx="0.5"/><rect class="f2" x="13" y="7" width="3" height="3" rx="0.5"/><rect class="f1" x="17" y="7" width="3" height="3" rx="0.5"/><rect class="f1" x="5" y="15" width="3" height="1" rx="0.5"/><rect class="f2" x="9" y="14" width="3" height="3" rx="0.5"/><rect class="f1" x="13" y="14" width="3" height="3" rx="0.5"/><rect class="f2" x="17" y="14" width="3" height="3" rx="0.5"/>"#,
    ),
    (
        "rack",
        30,
        r#"<rect class="f1" x="6" y="10" width="3" height="2" rx="0.5"/><rect class="f1" x="11" y="9" width="4" height="4" rx="1"/><rect class="f2" x="16" y="9" width="4" height="4" rx="1"/><rect class="f1" x="21" y="9" width="4" height="4" rx="1"/><rect class="f1" x="6" y="18" width="3" height="2" rx="0.5"/><rect class="f2" x="11" y="17" width="4" height="4" rx="1"/><rect class="f1" x="16" y="17" width="4" height="4" rx="1"/><rect class="f2" x="21" y="17" width="4" height="4" rx="1"/>"#,
    ),
    (
        "rack",
        36,
        r#"<rect class="f1" x="7" y="12" width="4" height="2" rx="0.5"/><rect class="f1" x="14" y="11" width="4" height="4" rx="1"/><rect class="f2" x="20" y="11" width="4" height="4" rx="1"/><rect class="f1" x="26" y="11" width="4" height="4" rx="1"/><rect class="f1" x="7" y="22" width="4" height="2" rx="0.5"/><rect class="f2" x="14" y="21" width="4" height="4" rx="1"/><rect class="f1" x="20" y="21" width="4" height="4" rx="1"/><rect class="f2" x="26" y="21" width="4" height="4" rx="1"/>"#,
    ),
    (
        "mixer",
        16,
        r#"<rect class="f2" x="3" y="3" width="1" height="10"/><rect class="f2" x="7" y="3" width="1" height="10"/><rect class="f2" x="11" y="3" width="1" height="10"/><rect class="f1" x="2" y="8" width="3" height="2"/><rect class="f1" x="6" y="4" width="3" height="2"/><rect class="f1" x="10" y="10" width="3" height="2"/>"#,
    ),
    (
        "mixer",
        20,
        r#"<rect class="f2" x="5" y="4" width="1" height="12"/><rect class="f2" x="9" y="4" width="1" height="12"/><rect class="f2" x="13" y="4" width="1" height="12"/><rect class="f1" x="4" y="10" width="3" height="2"/><rect class="f1" x="8" y="6" width="3" height="2"/><rect class="f1" x="12" y="12" width="3" height="2"/>"#,
    ),
    (
        "mixer",
        24,
        r#"<rect class="f2" x="6" y="5" width="1" height="14"/><rect class="f2" x="11" y="5" width="1" height="14"/><rect class="f2" x="16" y="5" width="1" height="14"/><rect class="f1" x="5" y="12" width="3" height="3" rx="0.5"/><rect class="f1" x="10" y="7" width="3" height="3" rx="0.5"/><rect class="f1" x="15" y="14" width="3" height="3" rx="0.5"/>"#,
    ),
    (
        "mixer",
        30,
        r#"<rect class="f2" x="8" y="7" width="2" height="16"/><rect class="f2" x="14" y="7" width="2" height="16"/><rect class="f2" x="20" y="7" width="2" height="16"/><rect class="f1" x="7" y="14" width="4" height="3" rx="1"/><rect class="f1" x="13" y="9" width="4" height="3" rx="1"/><rect class="f1" x="19" y="17" width="4" height="3" rx="1"/>"#,
    ),
    (
        "mixer",
        36,
        r#"<rect class="f2" x="10" y="9" width="2" height="18"/><rect class="f2" x="17" y="9" width="2" height="18"/><rect class="f2" x="24" y="9" width="2" height="18"/><rect class="f1" x="8" y="17" width="6" height="4" rx="1"/><rect class="f1" x="15" y="11" width="6" height="4" rx="1"/><rect class="f1" x="22" y="21" width="6" height="4" rx="1"/>"#,
    ),
    (
        "browser",
        16,
        r#"<path class="s1" stroke-width="1" d="M3.5 4.5 H6.5 L7.5 5.5 H12.5 V11.5 H3.5 Z"/>"#,
    ),
    (
        "browser",
        20,
        r#"<path class="s1" stroke-width="1" d="M4.5 5.5 H8.5 L9.5 6.5 H15.5 V14.5 H4.5 Z"/>"#,
    ),
    (
        "browser",
        24,
        r#"<path class="s1" stroke-width="1" d="M5.5 6.5 H10.5 L11.5 7.5 H18.5 V17.5 H5.5 Z"/><path class="s1" stroke-width="1" d="M5.5 9.5 H18.5"/>"#,
    ),
    (
        "browser",
        30,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M7 8 H12 L14 10 H23 V22 H7 Z"/><path class="s1" stroke-width="2" d="M7 13 H23"/>"#,
    ),
    (
        "browser",
        36,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M8 10 H15 L17 12.5 H28 V26 H8 Z"/><path class="s1" stroke-width="2" d="M8 16 H28"/>"#,
    ),
    (
        "plugins",
        16,
        r#"<g shape-rendering="crispEdges" transform="translate(4,3)"><rect x="1" y="0" width="1" height="1" fill="var(--main)"/><rect x="6" y="0" width="1" height="1" fill="var(--main)"/><rect x="1" y="1" width="1" height="1" fill="var(--main)"/><rect x="6" y="1" width="1" height="1" fill="var(--main)"/><rect x="0" y="2" width="8" height="1" fill="var(--main)"/><rect x="0" y="3" width="8" height="1" fill="var(--main)"/><rect x="1" y="4" width="6" height="1" fill="var(--main)"/><rect x="2" y="5" width="4" height="1" fill="var(--main)"/><rect x="3" y="6" width="2" height="1" fill="var(--main)"/><rect x="3" y="7" width="2" height="1" fill="var(--main)"/><rect x="3" y="8" width="2" height="1" fill="var(--main)"/><rect x="3" y="9" width="2" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "plugins",
        20,
        r#"<g shape-rendering="crispEdges" transform="translate(5,4)"><rect x="2" y="0" width="1" height="1" fill="var(--main)"/><rect x="7" y="0" width="1" height="1" fill="var(--main)"/><rect x="2" y="1" width="1" height="1" fill="var(--main)"/><rect x="7" y="1" width="1" height="1" fill="var(--main)"/><rect x="2" y="2" width="1" height="1" fill="var(--main)"/><rect x="7" y="2" width="1" height="1" fill="var(--main)"/><rect x="0" y="3" width="10" height="1" fill="var(--main)"/><rect x="0" y="4" width="10" height="1" fill="var(--main)"/><rect x="1" y="5" width="8" height="1" fill="var(--main)"/><rect x="2" y="6" width="6" height="1" fill="var(--main)"/><rect x="3" y="7" width="4" height="1" fill="var(--main)"/><rect x="4" y="8" width="2" height="1" fill="var(--main)"/><rect x="4" y="9" width="2" height="1" fill="var(--main)"/><rect x="4" y="10" width="2" height="1" fill="var(--main)"/><rect x="4" y="11" width="2" height="1" fill="var(--main)"/></g>"#,
    ),
    (
        "plugins",
        24,
        r#"<rect class="f1" x="9" y="5" width="1" height="3"/><rect class="f1" x="14" y="5" width="1" height="3"/><path class="s1" stroke-width="1" d="M6.5 8.5 H17.5 V10 A5.5 5.5 0 0 1 6.5 10 Z"/><rect class="f1" x="11" y="16" width="2" height="3"/>"#,
    ),
    (
        "plugins",
        30,
        r#"<rect class="f1" x="11" y="6" width="2" height="4"/><rect class="f1" x="17" y="6" width="2" height="4"/><path class="s1" stroke-width="2" stroke-linejoin="round" d="M8 11 H22 V13 A7 7 0 0 1 8 13 Z"/><rect class="f1" x="14" y="20" width="2" height="4"/>"#,
    ),
    (
        "plugins",
        36,
        r#"<rect class="f1" x="13" y="7" width="2" height="5"/><rect class="f1" x="21" y="7" width="2" height="5"/><path class="s1" stroke-width="2" stroke-linejoin="round" d="M10 13 H26 V15.5 A8 8 0 0 1 10 15.5 Z"/><rect class="f1" x="17" y="24" width="2" height="5"/>"#,
    ),
    (
        "inspector",
        16,
        r#"<path class="s1" stroke-width="1" d="M3.5 4.5 H12.5 V11.5 H3.5 Z"/><rect class="f1" x="9" y="5" width="3" height="6"/>"#,
    ),
    (
        "inspector",
        20,
        r#"<path class="s1" stroke-width="1" d="M4.5 5.5 H15.5 V14.5 H4.5 Z"/><path class="s1" stroke-width="1" d="M10.5 6 V14"/><rect class="f1" x="12" y="8" width="2" height="1"/><rect class="f1" x="12" y="10" width="2" height="1"/><rect class="f1" x="12" y="12" width="2" height="1"/>"#,
    ),
    (
        "inspector",
        24,
        r#"<path class="s1" stroke-width="1" d="M5.5 6.5 H18.5 V17.5 H5.5 Z"/><path class="s1" stroke-width="1" d="M13.5 7 V17"/><rect class="f1" x="15" y="9" width="2" height="1"/><rect class="f1" x="15" y="11" width="2" height="1"/><rect class="f1" x="15" y="13" width="2" height="1"/>"#,
    ),
    (
        "inspector",
        30,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M7 8 H23 V22 H7 Z"/><path class="s1" stroke-width="2" d="M17 8 V22"/><rect class="f1" x="19" y="11" width="2" height="2"/><rect class="f1" x="19" y="14" width="2" height="2"/><rect class="f1" x="19" y="17" width="2" height="2"/>"#,
    ),
    (
        "inspector",
        36,
        r#"<path class="s1" stroke-width="2" stroke-linejoin="round" d="M8 10 H28 V26 H8 Z"/><path class="s1" stroke-width="2" d="M21 10 V26"/><rect class="f1" x="23" y="13" width="3" height="2"/><rect class="f1" x="23" y="17" width="3" height="2"/><rect class="f1" x="23" y="21" width="3" height="2"/>"#,
    ),
];
