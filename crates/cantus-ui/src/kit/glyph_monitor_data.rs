//! Monitor's headphones (round 50, the approved board `docs/round50/design/monitor-A`), in
//! the manner of set 3: one drawing for each device size the desk places it at, the ear cups
//! on whole pixels. *monitorMixed* is the same with its right half in the second ink: the
//! tracks of one strip that differ.

/// (name, canvas side in device pixels, SVG body).
pub const DRAWINGS: &[(&str, u16, &str)] = &[
    (
        "monitor",
        12,
        r#"<path class="s1" stroke-width="1.25" d="M2.5 7 V5.125 A3.5 3.5 0 0 1 9.5 5.125 V7"/><rect class="f1" x="1" y="6" width="3" height="4" rx="1.029"/><rect class="f1" x="8" y="6" width="3" height="4" rx="1.029"/>"#,
    ),
    (
        "monitor",
        14,
        r#"<path class="s1" stroke-width="1.5" d="M2.5 8 V6.25 A4.5 4.5 0 0 1 11.5 6.25 V8"/><rect class="f1" x="1" y="7" width="3" height="5" rx="1.2"/><rect class="f1" x="10" y="7" width="3" height="5" rx="1.2"/>"#,
    ),
    (
        "monitor",
        16,
        r#"<path class="s1" stroke-width="1.5" d="M3 9 V6.75 A5 5 0 0 1 13 6.75 V9"/><rect class="f1" x="1" y="8" width="4" height="5" rx="1.371"/><rect class="f1" x="11" y="8" width="4" height="5" rx="1.371"/>"#,
    ),
    (
        "monitor",
        18,
        r#"<path class="s1" stroke-width="1.75" d="M3 10 V7.875 A6 6 0 0 1 15 7.875 V10"/><rect class="f1" x="1" y="9" width="4" height="6" rx="1.543"/><rect class="f1" x="13" y="9" width="4" height="6" rx="1.543"/>"#,
    ),
    (
        "monitor",
        21,
        r#"<path class="s1" stroke-width="2" d="M3.5 11 V9 A7 7 0 0 1 17.5 9 V11"/><rect class="f1" x="1" y="10" width="5" height="7" rx="1.8"/><rect class="f1" x="15" y="10" width="5" height="7" rx="1.8"/>"#,
    ),
    (
        "monitor",
        24,
        r#"<path class="s1" stroke-width="2.25" d="M4.5 13 V10.625 A7.5 7.5 0 0 1 19.5 10.625 V13"/><rect class="f1" x="2" y="12" width="5" height="8" rx="2.057"/><rect class="f1" x="17" y="12" width="5" height="8" rx="2.057"/>"#,
    ),
    (
        "monitor",
        28,
        r#"<path class="s1" stroke-width="2.5" d="M5 14 V12.25 A9 9 0 0 1 23 12.25 V14"/><rect class="f1" x="2" y="13" width="6" height="10" rx="2.4"/><rect class="f1" x="20" y="13" width="6" height="10" rx="2.4"/>"#,
    ),
    (
        "monitorMixed",
        12,
        r#"<path class="s1" stroke-width="1.25" d="M2.5 7 V5.125 A3.5 3.5 0 0 1 6 1.625"/><path class="s2" stroke-width="1.25" d="M6 1.625 A3.5 3.5 0 0 1 9.5 5.125 V7"/><rect class="f1" x="1" y="6" width="3" height="4" rx="1.029"/><rect class="f2" x="8" y="6" width="3" height="4" rx="1.029"/>"#,
    ),
    (
        "monitorMixed",
        14,
        r#"<path class="s1" stroke-width="1.5" d="M2.5 8 V6.25 A4.5 4.5 0 0 1 7 1.75"/><path class="s2" stroke-width="1.5" d="M7 1.75 A4.5 4.5 0 0 1 11.5 6.25 V8"/><rect class="f1" x="1" y="7" width="3" height="5" rx="1.2"/><rect class="f2" x="10" y="7" width="3" height="5" rx="1.2"/>"#,
    ),
    (
        "monitorMixed",
        16,
        r#"<path class="s1" stroke-width="1.5" d="M3 9 V6.75 A5 5 0 0 1 8 1.75"/><path class="s2" stroke-width="1.5" d="M8 1.75 A5 5 0 0 1 13 6.75 V9"/><rect class="f1" x="1" y="8" width="4" height="5" rx="1.371"/><rect class="f2" x="11" y="8" width="4" height="5" rx="1.371"/>"#,
    ),
    (
        "monitorMixed",
        18,
        r#"<path class="s1" stroke-width="1.75" d="M3 10 V7.875 A6 6 0 0 1 9 1.875"/><path class="s2" stroke-width="1.75" d="M9 1.875 A6 6 0 0 1 15 7.875 V10"/><rect class="f1" x="1" y="9" width="4" height="6" rx="1.543"/><rect class="f2" x="13" y="9" width="4" height="6" rx="1.543"/>"#,
    ),
    (
        "monitorMixed",
        21,
        r#"<path class="s1" stroke-width="2" d="M3.5 11 V9 A7 7 0 0 1 10.5 2"/><path class="s2" stroke-width="2" d="M10.5 2 A7 7 0 0 1 17.5 9 V11"/><rect class="f1" x="1" y="10" width="5" height="7" rx="1.8"/><rect class="f2" x="15" y="10" width="5" height="7" rx="1.8"/>"#,
    ),
    (
        "monitorMixed",
        24,
        r#"<path class="s1" stroke-width="2.25" d="M4.5 13 V10.625 A7.5 7.5 0 0 1 12 3.125"/><path class="s2" stroke-width="2.25" d="M12 3.125 A7.5 7.5 0 0 1 19.5 10.625 V13"/><rect class="f1" x="2" y="12" width="5" height="8" rx="2.057"/><rect class="f2" x="17" y="12" width="5" height="8" rx="2.057"/>"#,
    ),
    (
        "monitorMixed",
        28,
        r#"<path class="s1" stroke-width="2.5" d="M5 14 V12.25 A9 9 0 0 1 14 3.25"/><path class="s2" stroke-width="2.5" d="M14 3.25 A9 9 0 0 1 23 12.25 V14"/><rect class="f1" x="2" y="13" width="6" height="10" rx="2.4"/><rect class="f2" x="20" y="13" width="6" height="10" rx="2.4"/>"#,
    ),
];
