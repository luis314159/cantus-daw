//! What a Halitus tool binary was built from (round 34): the model's version, `DSP_VERSION` and
//! an FNV-1a 64 hash of the voice's source files as they were on disk when it was compiled. On
//! 2026-12-25 the release examples were built with a refuted bore's data, the data was put back a
//! second later and the binaries kept playing it (alto mf up to +161 cents) under v64's name.
//! The Python tools (`port/engine_stamp.py`) hash the same files of the tree and refuse a binary
//! whose stamp differs. The list must name every non-test `src/halitus*` file: the Python side
//! checks that too, so a new file cannot slip past it.

/// The files, in this order, by the names the Python side globs.
const FILES: [(&str, &[u8]); 12] = [
    ("halitus.rs", include_bytes!("../../src/halitus.rs")),
    (
        "halitus_bore.rs",
        include_bytes!("../../src/halitus_bore.rs"),
    ),
    (
        "halitus_data.rs",
        include_bytes!("../../src/halitus_data.rs"),
    ),
    (
        "halitus_guard.rs",
        include_bytes!("../../src/halitus_guard.rs"),
    ),
    (
        "halitus_noise.rs",
        include_bytes!("../../src/halitus_noise.rs"),
    ),
    (
        "halitus_player.rs",
        include_bytes!("../../src/halitus_player.rs"),
    ),
    (
        "halitus_rad.bin",
        include_bytes!("../../src/halitus_rad.bin"),
    ),
    (
        "halitus_reed.rs",
        include_bytes!("../../src/halitus_reed.rs"),
    ),
    (
        "halitus_resample.rs",
        include_bytes!("../../src/halitus_resample.rs"),
    ),
    (
        "halitus_tuning.rs",
        include_bytes!("../../src/halitus_tuning.rs"),
    ),
    (
        "halitus_unit.rs",
        include_bytes!("../../src/halitus_unit.rs"),
    ),
    (
        "halitus_voice.rs",
        include_bytes!("../../src/halitus_voice.rs"),
    ),
];

/// FNV-1a 64 over each file's name, a zero byte, its bytes, a zero byte, in `FILES`' order.
fn hash() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for (name, bytes) in FILES {
        for &b in name
            .as_bytes()
            .iter()
            .chain([0u8].iter())
            .chain(bytes)
            .chain([0u8].iter())
        {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// One line: `halitus <model> dsp <n> src <16 hex> files <a,b,...>`.
pub fn line() -> String {
    let names: Vec<&str> = FILES.iter().map(|f| f.0).collect();
    format!(
        "halitus {} dsp {} src {:016x} files {}",
        cantus_dsp::halitus::data::VERSION,
        cantus_dsp::DSP_VERSION,
        hash(),
        names.join(",")
    )
}

/// `--version` as the first argument prints the stamp and ends the process; otherwise the stamp
/// goes to stderr once, so every run's log names what made it.
pub fn announce() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{}", line());
        std::process::exit(0);
    }
    eprintln!("{}", line());
}
