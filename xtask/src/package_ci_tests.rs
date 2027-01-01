//! The release's stable download name kept equal in the packager, the release workflow
//! and the website; and CI's path filter kept honest (ADR 0048): a commit that changes
//! only documents runs nothing, but every file a test reads still triggers the tests.

use cantus_update::release;
use std::path::{Component, Path, PathBuf};

fn read(rel: &str) -> String {
    std::fs::read_to_string(crate::workspace().join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"))
        .replace("\r\n", "\n")
}

/// The website's download button: `releases/latest/download/<stable name>` of the
/// repository the updater asks, so the newest release's installer comes straight down.
pub fn site_download_url() -> String {
    format!(
        "https://github.com/{}/releases/latest/download/{}",
        cantus_update::updater::REPO,
        release::STABLE_INSTALLER_NAME
    )
}

#[test]
fn the_stable_installer_name_is_the_same_in_the_packager_the_workflow_and_the_site() {
    let stable = release::STABLE_INSTALLER_NAME;
    // The packager writes it (package_tests holds the file list); the workflow checks the
    // file is there before publishing, so a renamed constant fails the release, not the site.
    let wf = read(".github/workflows/release.yml");
    assert!(
        wf.contains(&format!("dist/{stable}")),
        "release.yml does not check dist/{stable}"
    );
    // The site's button points at it, through the same repository the updater asks.
    let top = read("web/src/top.rs");
    let url = site_download_url();
    assert!(
        top.contains(&format!("\"{url}\"")),
        "web/src/top.rs does not link {url}"
    );
    // The name is a plain file name: no version in it, nothing GitHub would rewrite.
    assert!(stable
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.'));
    assert!(
        !stable.contains(crate::package::VERSION),
        "{stable} names a version"
    );
}

/// The stable names of the three systems' files (ADR 0067): the release workflow checks
/// each is there before publishing, and the website links each through
/// `releases/latest/download/` of the repository the updater asks — the AppImage under the
/// catalogue's stable name since beta.16 (ADR 0067's amendment), which the workflow checks
/// too.
#[test]
fn every_system_s_stable_name_is_in_the_workflow_and_on_the_site() {
    let wf = read(".github/workflows/release.yml");
    let top = read("web/src/top.rs");
    for t in release::Target::ALL {
        let stable = t.stable_name();
        assert!(
            wf.contains(&format!("dist/{stable}")),
            "release.yml does not check dist/{stable}"
        );
        let linked = match t {
            release::Target::LinuxX64 => release::CATALOGUE_STABLE_APPIMAGE_NAME,
            _ => stable,
        };
        assert!(
            wf.contains(&format!("dist/{linked}")),
            "release.yml does not check dist/{linked}"
        );
        let url = format!(
            "https://github.com/{}/releases/latest/download/{linked}",
            cantus_update::updater::REPO
        );
        assert!(
            top.contains(&format!("\"{url}\"")),
            "web/src/top.rs does not link {url}"
        );
        // The versioned name the updater asks for is the one the workflow checks.
        let versioned = t.file_name("$v");
        assert!(
            wf.contains(&format!("dist/{versioned}")),
            "release.yml does not check dist/{versioned}"
        );
    }
    // The packaging scripts, called by the round-30 contract's interface.
    assert!(wf.contains("bash packaging/linux/build-appimage.sh \"$version\" dist"));
    assert!(wf.contains("bash packaging/macos/build-dmg.sh \"$version\" dist"));
}

/// The publisher the program checks its updates for comes from a signing step only, and
/// the job stops when the program and the installer disagree (RELEASING L9: 0.1.0-beta.16
/// and beta.17 were built with `CANTUS_PUBLISHER: ${{ vars.CANTUS_PUBLISHER }}` in the
/// job's env, an empty string with no such variable, and refused every unsigned update).
#[test]
fn the_publisher_comes_only_from_a_signing_step_and_is_checked() {
    let wf = read(".github/workflows/release.yml");
    let blank = "CANTUS_PUBLISHER: ${{ vars.CANTUS_PUBLISHER }}";
    assert!(
        !wf.contains(blank),
        "release.yml gives CANTUS_PUBLISHER straight from the variable (blank when unset)"
    );
    // Each signing step exports it after it has set signing up, never before its exit.
    for step in ["Signing with a PFX", "Signing with Azure Trusted Signing"] {
        let at = wf.find(step).unwrap_or_else(|| panic!("no step {step}"));
        let body = &wf[at..at + wf[at..].find("\n      - ").unwrap_or(wf.len() - at)];
        let export = body
            .find("\"CANTUS_PUBLISHER=$env:PUBLISHER\" >> $env:GITHUB_ENV")
            .unwrap_or_else(|| panic!("{step} does not export the publisher"));
        if let Some(exit) = body.find("exit 0") {
            assert!(
                exit < export,
                "{step} exports the publisher before it knows it signs"
            );
        }
    }
    let guard = wf
        .find("The publisher the program checks for is the signing's")
        .expect("the guard before packaging");
    let package = wf.find("cargo run -p xtask -- package").unwrap();
    let after = wf
        .find("The installer passes the program's own update check")
        .expect("the installer's check after packaging");
    assert!(guard < package && package < after);
}

/// The release's Linux job builds on the system packages CI tests with (ADR 0067): both
/// install them with the one script, `packaging/linux/deps.sh` (ADR 0065), which also
/// points pkg-config at newer PipeWire headers on Ubuntu 22.04.
#[test]
fn the_release_s_linux_job_installs_every_package_ci_does() {
    for wf in [".github/workflows/ci.yml", ".github/workflows/release.yml"] {
        assert!(
            read(wf).contains("run: bash packaging/linux/deps.sh"),
            "{wf}'s Linux job does not install through packaging/linux/deps.sh"
        );
    }
    let deps = read("packaging/linux/deps.sh");
    for p in [
        "libpipewire-0.3-dev",
        "libclang-dev",
        "libasound2-dev",
        "squashfs-tools",
    ] {
        assert!(deps.contains(p), "deps.sh does not install {p}");
    }
}

// The site's own reader of the workspace version, the same code `web/build.rs` runs.
#[path = "../../web/site_version.rs"]
mod site_version;

/// The website shows the DAW's version (round 39: it said beta.11 through beta.13). It is
/// not typed into the site: `web/build.rs` reads `[workspace.package] version` and hands it
/// to `web/src/top.rs` as `CANTUS_VERSION`; here that reading must give the version every
/// crate of the workspace builds with, and the site must not type a version of its own.
/// (site.yml also deploys when only `Cargo.toml` changes; CI does not run for site.yml, so
/// that line is not read here.)
#[test]
fn the_site_shows_the_workspace_s_version() {
    let ws_version = site_version::workspace_version(&read("Cargo.toml"));
    assert_eq!(ws_version.as_deref(), Some(crate::package::VERSION));
    let top = read("web/src/top.rs");
    assert!(
        top.contains("pub const VERSION: &str = env!(\"CANTUS_VERSION\");"),
        "web/src/top.rs must take its VERSION from build.rs"
    );
    assert!(
        !top.contains(&format!("\"{}\"", crate::package::VERSION)) && !top.contains("\"0.1.0-"),
        "web/src/top.rs types a version by hand"
    );
    let build = read("web/build.rs");
    assert!(build.contains("site_version::workspace_version(&toml)"));
    assert!(build.contains("cargo:rustc-env=CANTUS_VERSION={version}"));
    assert!(build.contains("cargo:rerun-if-changed=../Cargo.toml"));
    let sample = "[package]\nversion = \"9\"\n[workspace.package]\nedition = \"2021\"\n\
                  version = \"1.2.3-beta.4\" # x\n";
    assert_eq!(
        site_version::workspace_version(sample).as_deref(),
        Some("1.2.3-beta.4")
    );
    assert_eq!(
        site_version::workspace_version("[package]\nversion = \"9\"\n"),
        None
    );
}

/// GitHub's glob for `paths`: `*` is any run of characters but `/`, `**` any run at all,
/// `?` one character but `/`.
fn glob(pat: &[u8], path: &[u8]) -> bool {
    match pat {
        [] => path.is_empty(),
        [b'*', b'*', rest @ ..] => (0..=path.len()).any(|i| glob(rest, &path[i..])),
        [b'*', rest @ ..] => {
            let stop = path.iter().position(|&c| c == b'/').unwrap_or(path.len());
            (0..=stop).any(|i| glob(rest, &path[i..]))
        }
        [b'?', rest @ ..] => matches!(path, [c, tail @ ..] if *c != b'/' && glob(rest, tail)),
        [p, rest @ ..] => matches!(path, [c, tail @ ..] if c == p && glob(rest, tail)),
    }
}

/// Whether a commit changing only `path` runs a workflow with these `paths` patterns:
/// patterns are read in order, a later match wins, `!` excludes.
fn triggers(patterns: &[String], path: &str) -> bool {
    let mut on = false;
    for p in patterns {
        match p.strip_prefix('!') {
            Some(neg) if glob(neg.as_bytes(), path.as_bytes()) => on = false,
            None if glob(p.as_bytes(), path.as_bytes()) => on = true,
            _ => {}
        }
    }
    on
}

/// The `paths:` list under the trigger `event` (`push`, `pull_request`) of a workflow.
fn paths_of(yaml: &str, event: &str) -> Vec<String> {
    let mut lines = yaml
        .lines()
        .skip_while(|l| l.trim_end() != format!("  {event}:"));
    lines
        .next()
        .unwrap_or_else(|| panic!("no `{event}:` trigger"));
    let mut lines = lines.skip_while(|l| l.trim() != "paths:");
    lines
        .next()
        .unwrap_or_else(|| panic!("no paths under {event}"));
    lines
        .map_while(|l| l.trim().strip_prefix("- "))
        .map(|p| p.trim_matches('"').to_owned())
        .collect()
}

#[test]
fn the_glob_reads_patterns_as_github_does() {
    assert!(glob(b"**", b"a/b/c.rs"));
    assert!(glob(b"**.md", b"README.md"));
    assert!(glob(b"**.md", b"docs/round26/release.md"));
    assert!(glob(b"docs/**", b"docs/a/b.png"));
    assert!(!glob(b"docs/**", b"crates/docs.rs"));
    assert!(glob(b"web/src/top.rs", b"web/src/top.rs"));
    assert!(!glob(b"*.md", b"docs/a.md"));
    assert!(glob(b"*.md", b"a.md"));
}

#[test]
fn ci_runs_for_code_and_for_what_tests_read_but_not_for_documents_alone() {
    let yaml = read(".github/workflows/ci.yml");
    let push = paths_of(&yaml, "push");
    assert_eq!(
        push,
        paths_of(&yaml, "pull_request"),
        "the two lists differ"
    );
    for code in [
        "crates/cantus-ui/src/app.rs",
        "crates/cantus-engine/src/lib.rs",
        "xtask/src/main.rs",
        "third_party/cpal/src/lib.rs",
        "Cargo.lock",
        "Cargo.toml",
        "rust-toolchain.toml",
        "clippy.toml",
        "perf/baselines/gha-windows-latest.json",
        "LICENSE-GPL",
        "LICENSE-APACHE",
        // Documents a test reads.
        "docs/manual/en/README.md",
        "docs/manual/es/README.md",
        "docs/manual/img/mixer.png",
        "THIRD-PARTY-NOTICES.md",
        "PRIVACY.md",
        "COMMUNITY.md",
        "web/src/top.rs",
        "web/build.rs",
        "web/site_version.rs",
        ".github/workflows/ci.yml",
        ".github/workflows/release.yml",
        "xtask/installer/cantus.nsi",
        "crates/cantus-ui/locales/areas/update.en.txt",
        "crates/cantus-update/tests/fixtures/SHA256SUMS.txt",
        // Markdown read by tests or compiled in, outside the document folders.
        "xtask/notices/head.md",
        "crates/cantus-ui/locales/verses/README.md",
        "third_party/README.md",
    ] {
        assert!(triggers(&push, code), "{code} must run CI");
    }
    for doc in [
        "README.md",
        "CLAUDE.md",
        "CLA.md",
        "docs/STATUS.md",
        "docs/round26/release.md",
        "docs/images/hero.png",
        "docs/perf/proto/forkjoin/src/main.rs",
        "research/mixer-routing/notes.md",
        "web/src/body.rs",
        "web/index.html",
        "tools/wsl/check.sh",
        ".github/workflows/site.yml",
    ] {
        assert!(!triggers(&push, doc), "{doc} alone must not run CI");
    }
}

/// `a/b/../c` → `a/c`, with `/` separators.
fn normal(p: &Path) -> String {
    let mut out: Vec<String> = Vec::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    out.join("/")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() {
            if name != "target" && name != ".git" {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The string literal right after `call` in `text` at `at` (whitespace and newlines allowed
/// between, as rustfmt wraps `include_str!(\n    "…",\n)`), if it is one.
fn literal_after(text: &str, at: usize) -> Option<&str> {
    let rest = text[at..].trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(&rest[..rest.find('"')?])
}

/// The first file under `dir` (depth-first), to stand for "a change in this folder".
fn a_file_in(dir: &Path) -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries.iter().find(|p| p.is_file()).cloned().or_else(|| {
        entries
            .iter()
            .filter(|p| p.is_dir())
            .find_map(|d| a_file_in(d))
    })
}

#[test]
fn every_file_a_test_or_the_build_reads_runs_ci_when_it_changes() {
    let ws = crate::workspace();
    let push = paths_of(&read(".github/workflows/ci.yml"), "push");
    let mut files = Vec::new();
    for d in ["crates", "xtask", "third_party"] {
        rust_files(&ws.join(d), &mut files);
    }
    let (mut embedded, mut read_at_run) = (0, 0);
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        let dir = f.parent().unwrap();
        // Compiled in: relative to the source file.
        for mac in ["include_str!(", "include_bytes!("] {
            for (at, _) in text.match_indices(mac) {
                let Some(lit) = literal_after(&text, at + mac.len()) else {
                    continue;
                };
                let rel = normal(dir.join(lit).strip_prefix(&ws).unwrap_or(&dir.join(lit)));
                assert!(
                    triggers(&push, &rel),
                    "{rel} is compiled in ({}) but CI's paths ignore it",
                    f.display()
                );
                embedded += 1;
            }
        }
        // Read at run time (a test reading a document, the packager reading the
        // installer script): a literal handed to `.join(` or a `read*(` call that names an
        // existing file or folder, relative to the crate or to the workspace. An example
        // is never run by CI (`shoot_readme` *writes* docs/images/), so what it reads at
        // run time cannot change a CI result; what it compiles in is checked above.
        if f.components().any(|c| c.as_os_str() == "examples") {
            continue;
        }
        let krate = f
            .ancestors()
            .find(|a| a.join("Cargo.toml").is_file())
            .unwrap_or(&ws);
        for call in [".join(", "read_to_string(", "fs::read("] {
            for (at, _) in text.match_indices(call) {
                let Some(lit) = literal_after(&text, at + call.len()) else {
                    continue;
                };
                if lit.is_empty() || lit.starts_with('.') && !lit.starts_with("..") {
                    continue;
                }
                // A base the literal is relative to: the workspace or the crate (`ws`,
                // `root`, `workspace()`, `CARGO_MANIFEST_DIR`), or a path with folders in
                // it; `x.join(lang).join("README.md")` is relative to something else.
                let before = text[..at].trim_end();
                let from_base = ["workspace()", "ws", "root", "CARGO_MANIFEST_DIR\"))"]
                    .iter()
                    .any(|b| before.ends_with(b));
                if !from_base && !lit.contains('/') {
                    continue;
                }
                for base in [krate, ws.as_path()] {
                    let p = base.join(lit);
                    let rel = normal(p.strip_prefix(&ws).unwrap_or(&p));
                    if rel.starts_with("target") || rel.is_empty() {
                        continue;
                    }
                    let probe = if p.is_file() {
                        Some(rel.clone())
                    } else if p.is_dir() && rel.contains('/') {
                        a_file_in(&p).map(|q| normal(q.strip_prefix(&ws).unwrap_or(&q)))
                    } else {
                        None
                    };
                    if let Some(probe) = probe {
                        assert!(
                            triggers(&push, &probe),
                            "{probe} is read by {} but CI's paths ignore it",
                            f.display()
                        );
                        read_at_run += 1;
                    }
                }
            }
        }
    }
    assert!(
        embedded > 50,
        "the scan found the embedded files: {embedded}"
    );
    assert!(
        read_at_run > 10,
        "the scan found the files read at run time: {read_at_run}"
    );
}

/// A workflow step never relies on a negated command (`! cmd`): `set -e` does not stop on
/// one, so the check it means can never fail (review 6 #1: the macOS bridge's "no
/// entitlements" check). Write `if cmd; then …; exit 1; fi` instead.
#[test]
fn no_workflow_check_is_a_negated_command() {
    let dir = crate::workspace().join(".github/workflows");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("! ") {
                found.push(format!("{}:{}: {}", path.display(), i + 1, line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "negated commands set -e ignores: {found:#?}"
    );
}

/// The programs shipped beside Cantus are built and checked together on CI (the
/// integrated review: the ML helper was not): every workflow command that builds the MCP
/// bridge builds the ML helper too, the Windows release build runs when either changes,
/// and the macOS bundle check looks at both.
#[test]
fn the_helpers_shipped_beside_cantus_are_built_and_checked_together() {
    for wf in ["ci.yml", "windows-release.yml", "release.yml"] {
        let text = read(&format!(".github/workflows/{wf}"));
        for line in text
            .lines()
            .filter(|l| l.contains("cargo build") && l.contains("-p cantus-mcp"))
        {
            assert!(line.contains("-p cantus-ml"), "{wf}: {line}");
        }
    }
    let win = read(".github/workflows/windows-release.yml");
    assert_eq!(
        win.matches("\"crates/cantus-ml/**\"").count(),
        win.matches("\"crates/cantus-mcp/**\"").count(),
        "windows-release.yml runs for the ML helper as for the bridge"
    );
    let mac = read(".github/workflows/macos.yml");
    let archs = mac
        .lines()
        .find(|l| l.contains("for b in cantus "))
        .expect("the universal check");
    for b in ["cantus-mcp", "cantus-ml"] {
        assert!(
            archs
                .split_whitespace()
                .any(|w| w.trim_end_matches(';') == b),
            "{archs}"
        );
    }
    assert!(mac.contains("cantus-ml lacks the library-validation entitlement"));
}

/// The jobs of a workflow, by name, each with its text (`jobs:` and two-space keys).
fn jobs(yaml: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut inside = false;
    for line in yaml.lines() {
        if line == "jobs:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let key = line
            .strip_prefix("  ")
            .filter(|l| !l.starts_with(' ') && l.ends_with(':'));
        match key {
            Some(k) if !k.starts_with('#') => {
                out.push((k.trim_end_matches(':').into(), String::new()))
            }
            _ => {
                if let Some(j) = out.last_mut() {
                    j.1.push_str(line);
                    j.1.push('\n');
                }
            }
        }
    }
    out
}

/// rav1e's assembly needs nasm (ADR 0088, r35:video): every job that builds the
/// `video-asm` feature — directly, through `xtask package` or through `build-dmg.sh` —
/// installs it (deps.sh installs it for Linux).
#[test]
fn every_job_building_the_av1_assembly_installs_nasm() {
    assert!(read("packaging/macos/build-dmg.sh").contains("--features video-asm"));
    assert!(read("xtask/src/package.rs").contains("asio,video-asm"));
    assert!(read("packaging/linux/deps.sh").contains("nasm"));
    let dir = crate::workspace().join(".github/workflows");
    let mut seen = 0;
    for e in std::fs::read_dir(&dir).unwrap() {
        let path = e.unwrap().path();
        let rel = format!(
            ".github/workflows/{}",
            path.file_name().unwrap().to_string_lossy()
        );
        for (name, text) in jobs(&read(&rel)) {
            let builds = text.contains("video-asm")
                || text.contains("build-dmg.sh\"")
                || text.contains("build-dmg.sh \"")
                || text.contains("xtask -- package");
            if builds {
                seen += 1;
                let nasm = text.contains("install nasm")
                    || text.contains("choco install nasm")
                    || text.contains("packaging/linux/deps.sh");
                assert!(
                    nasm,
                    "{rel}: job {name} builds rav1e's assembly without nasm"
                );
            }
        }
    }
    assert!(
        seen >= 4,
        "the release's three systems and the Mac's dmg job: {seen}"
    );
}

/// A release published with the workflow's own token starts no other workflow: the site's
/// `release: published` never fired at beta.14 and the download page kept beta.13's files.
/// The release's publish job starts the site's deploy itself, by the one event that token
/// may start (a dispatch), and the site's workflow takes it.
#[test]
fn a_published_release_starts_the_sites_deploy() {
    let release = read(".github/workflows/release.yml");
    let publish = jobs(&release)
        .into_iter()
        .find(|(name, _)| name == "publish")
        .map(|(_, text)| text)
        .expect("the release's publish job");
    let created = publish
        .find("gh release create")
        .expect("it creates the release");
    let started = publish
        .find("gh workflow run site.yml")
        .expect("it starts the site's deploy");
    assert!(started > created, "after the release exists");
    assert!(publish.contains("actions: write"), "the token may start it");
    let site = read(".github/workflows/site.yml");
    assert!(
        site.contains("\n  workflow_dispatch:"),
        "the site takes a dispatch"
    );
}

/// The people whose issues, ideas and questions change Cantus are thanked (the owner,
/// 2026-12-14): the release notes' template has its *Thanks* and *Gracias*, the procedure
/// names the tool that writes them, and COMMUNITY.md keeps its two lists; those not to be
/// named are a private list outside the repository, so the public page names none of them.
#[test]
fn every_release_thanks_the_people_who_asked() {
    let template = read("docs/releases/TEMPLATE.md");
    assert!(
        template.contains("\n## Thanks\n"),
        "the English half thanks"
    );
    assert!(
        template.contains("\n### Gracias\n"),
        "the Spanish half thanks"
    );
    assert!(read("docs/RELEASING.md").contains("tools/release/thanks.py"));
    let community = read("COMMUNITY.md");
    for list in ["## Shipped", "## On the way"] {
        assert!(community.contains(list), "COMMUNITY.md has {list}");
    }
    let tool = read("tools/release/thanks.py");
    assert!(
        !community.contains("## Not to be named"),
        "no public list of those who asked not to be named"
    );
    assert!(
        tool.contains(".cantus-tools") && tool.contains("unnamed.txt"),
        "the tool reads the private list"
    );
    assert!(read("CONTRIBUTING.md").contains("COMMUNITY.md"));
}

/// beta.15's lessons (docs/RELEASING.md) are enforced, not only written: each lesson has its
/// box in the checklist's template, in order; a tag's three systems wait for the preflight
/// job, which runs the script that refuses an unticked checklist or a missing rehearsal; and
/// every suite in the release runs whole, so one run shows every failing binary.
#[test]
fn every_release_lesson_has_its_box_and_the_release_waits_for_the_checklist() {
    let first = |rest: &str| rest.split(' ').next().unwrap_or_default().to_string();
    let lessons: Vec<String> = read("docs/RELEASING.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .filter(|l| l.starts_with('L'))
        .map(first)
        .collect();
    assert!(lessons.len() >= 8, "{lessons:?}");
    let boxes: Vec<String> = read("docs/releases/PREFLIGHT.md")
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .map(first)
        .collect();
    assert_eq!(
        boxes, lessons,
        "docs/releases/PREFLIGHT.md needs one box per lesson of docs/RELEASING.md, in order"
    );
    let script = read("tools/release/preflight.sh");
    assert!(script.contains("docs/releases/$tag.preflight.md"));
    assert!(script.contains("workflow_dispatch"));
    let wf = read(".github/workflows/release.yml");
    let jobs = jobs(&wf);
    let job = |name: &str| {
        jobs.iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
            .unwrap_or_else(|| panic!("release.yml has no job {name}"))
    };
    let pre = job("preflight");
    assert!(pre.contains("run: bash tools/release/preflight.sh \"$GITHUB_REF_NAME\""));
    assert!(pre.contains("fetch-depth: 0"), "the diff needs the history");
    assert!(
        pre.contains("actions: read"),
        "the rehearsal is read through the API"
    );
    for name in ["test", "linux-test", "linux", "macos-test", "macos"] {
        assert!(
            job(name).contains("needs: preflight"),
            "release.yml's {name} starts before the preflight"
        );
    }
    // Every system runs its suite through tools/ci/suite.sh, which builds it in parts (round
    // 51's first rehearsal filled Linux's disk with the test programs of the whole workspace
    // at once), and in three jobs at once: one after another they took 235 of the 360 minutes
    // GitHub allows. The jobs are the whole between them: the crates, and every share of
    // cantus-ui once.
    assert_eq!(wf.matches("cargo test").count(), 0, "only through suite.sh");
    for name in ["test", "linux-test", "macos-test"] {
        let text = job(name);
        let parts: Vec<&str> = text
            .lines()
            .find_map(|l| l.strip_prefix("        part: [")?.strip_suffix(']'))
            .unwrap_or_else(|| panic!("release.yml's {name} names no parts"))
            .split(", ")
            .collect();
        let shares = parts.len() - 1;
        let whole: Vec<String> = std::iter::once("crates".into())
            .chain((1..=shares).map(|k| format!("ui {k}/{shares}")))
            .collect();
        assert!(shares >= 1, "{name} leaves out cantus-ui");
        assert_eq!(parts, whole, "{name}'s parts are not the whole suite");
        assert!(
            text.contains("run: bash tools/ci/suite.sh \"${{ matrix.part }}\"\n"),
            "{name} does not run its part"
        );
        assert!(
            text.contains("      fail-fast: false\n"),
            "a part that fails must not stop the others (RELEASING.md L2): {name}"
        );
        assert!(
            text.contains(
                "      - if: matrix.part == 'crates'\n        run: cargo clippy --workspace --all-targets\n"
            ),
            "{name} lints the whole workspace, once"
        );
    }
    let suite = read("tools/ci/suite.sh");
    for part in [
        "cargo test --workspace --no-fail-fast --exclude cantus-ui\n",
        "cargo test -p cantus-ui --lib --bins --no-fail-fast\n",
        "cargo test -p cantus-ui --no-fail-fast \"${args[@]}\"\n",
        "for f in \"$tests\"/*.rs; do\n",
        // A share is every Nth test: with `% shares` against each `share - 1`, none is left out.
        "  [ $(((seen - 1) % shares)) -eq $((share - 1)) ] || continue\n",
        "cargo test -p cantus-ui --doc --no-fail-fast\n",
    ] {
        assert!(suite.contains(part), "tools/ci/suite.sh leaves out {part}");
    }
    for line in suite.lines().filter(|l| !l.starts_with('#')) {
        assert!(
            !line.contains("cargo test") || line.contains("--no-fail-fast"),
            "every part runs whole (RELEASING.md L2): {line}"
        );
    }
    // The batches take the tests' files; one in a folder of its own would be left out.
    let folders = std::fs::read_dir(crate::workspace().join("crates/cantus-ui/tests"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().join("main.rs").exists())
        .count();
    assert_eq!(
        folders, 0,
        "a cantus-ui test in a folder: tools/ci/suite.sh would skip it"
    );
    assert!(
        job("test").contains("      - run: cargo run -p xtask -- asio-sdk\n"),
        "every part is tested with ASIO, as it ships"
    );
    assert!(
        job("package").contains("    needs: test\n"),
        "packaging waits for Windows's suite"
    );
    // The Mac's one job took 338 of the 360 minutes at beta.23 (suite, disk image and
    // plug-ins one after another): the suite and the files are two jobs that run at once,
    // and nothing is published unless both passed.
    assert!(
        !job("macos").contains("cargo test") && !job("macos").contains("cargo clippy"),
        "the Mac's files are built beside its suite, not after it"
    );
    // Linux's one job took 292 of the 360 at beta.24 (the suite 194, the files about 95):
    // the same two jobs, on the same system, so the suite passes where the files are built.
    assert!(
        job("linux-test").contains(
            "        if: matrix.part == 'crates'\n        run: cargo fmt --all -- --check\n"
        ),
        "the formatting is checked once, on Linux"
    );
    assert!(
        !job("linux").contains("cargo test") && !job("linux").contains("cargo clippy"),
        "Linux's files are built beside its suite, not after it"
    );
    for name in ["linux-test", "linux"] {
        assert!(
            job(name).contains("runs-on: ubuntu-22.04\n")
                && job(name).contains("run: bash packaging/linux/deps.sh\n"),
            "{name} runs on the system the AppImage is built on, with its packages"
        );
    }
    let publish = job("publish");
    assert!(
        publish.contains("needs: [package, linux-test, linux, macos-test, macos]"),
        "publishing waits for every system's suite and files"
    );
    for gate in [
        "needs.linux-test.result == 'success' && needs.linux.result == 'success'",
        "needs.macos-test.result == 'success' && needs.macos.result == 'success'",
        "needs.macos-test.result == 'skipped' && needs.macos.result == 'skipped'",
    ] {
        assert!(publish.contains(gate), "publish does not hold {gate}");
    }
}
