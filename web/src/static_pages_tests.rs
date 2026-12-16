//! The manual and the press kit as committed, dressed: what search engines will read.

use super::*;
use std::collections::HashMap;

fn assets() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))
}

fn dressed() -> Vec<(StaticPage, String)> {
    all(assets())
        .into_iter()
        .map(|p| {
            let html = std::fs::read_to_string(assets().join(&p.file)).unwrap();
            let out = dress(&p, &html).unwrap();
            (p, out)
        })
        .collect()
}

#[test]
fn every_page_names_itself_as_its_canonical_address() {
    let pages = dressed();
    assert!(pages.len() > 40, "{}", pages.len());
    for (p, html) in &pages {
        let tag = format!("<link rel=\"canonical\" href=\"{}\">", p.url());
        assert_eq!(html.matches("rel=\"canonical\"").count(), 1, "{}", p.file);
        assert!(html.contains(&tag), "{}", p.file);
        assert!(html.find(&tag) < html.find("</head>"), "{}", p.file);
        assert!(!p.url().ends_with(".html"), "{}", p.url());
    }
    let url = |file: &str| pages.iter().find(|(p, _)| p.file == file).unwrap().0.url();
    assert_eq!(
        url("manual/en/index.html"),
        "https://cantusdaw.com/manual/en/"
    );
    assert_eq!(
        url("manual/es/stems.html"),
        "https://cantusdaw.com/manual/es/stems"
    );
    assert_eq!(url("press/index.html"), "https://cantusdaw.com/press/");
}

#[test]
fn every_page_has_its_own_title_heading_and_description() {
    let mut seen: HashMap<String, String> = HashMap::new();
    for (p, html) in dressed() {
        let title = between(&html, "<title>", "</title>").unwrap().to_string();
        let desc = between(&html, "name=\"description\" content=\"", "\"")
            .unwrap()
            .to_string();
        assert_eq!(html.matches("<h1").count(), 1, "{}", p.file);
        let h1 = text(
            between(&html, "<h1", "</h1>")
                .unwrap()
                .split_once('>')
                .unwrap()
                .1,
        );
        assert!(title.contains("Cantus"), "{title}");
        assert!(!desc.contains(" · "), "{}: links, not text: {desc}", p.file);
        let n = text(&desc).chars().count();
        assert!(
            (40..=DESCRIPTION + 1).contains(&n),
            "{}: {n}: {desc}",
            p.file
        );
        for (kind, s) in [("title", title), ("h1", h1), ("description", desc)] {
            if let Some(other) = seen.insert(format!("{kind}:{s}"), p.file.clone()) {
                panic!("{other} and {} share the {kind} {s}", p.file);
            }
        }
    }
}

#[test]
fn the_languages_point_at_each_other() {
    for (p, html) in dressed() {
        if !p.file.starts_with("manual/") {
            assert!(!html.contains("hreflang"));
            continue;
        }
        let (en, es) = p.alternates().expect(&p.file);
        assert_eq!(en.replace("/manual/en/", "/manual/es/"), es);
        for (code, url) in [("en", &en), ("es", &es), ("x-default", &en)] {
            let tag = format!("hreflang=\"{code}\" href=\"{url}\"");
            assert!(html.contains(&tag), "{}: {tag}", p.file);
        }
    }
}

/// Resolves a relative link against a page's published address, as a browser does.
fn resolve(base: &str, href: &str) -> String {
    let mut dir: Vec<&str> = base.split('/').collect();
    dir.pop();
    for part in href.split('/') {
        match part {
            ".." => {
                dir.pop();
            }
            "." => {}
            p => dir.push(p),
        }
    }
    let mut s = dir.join("/");
    if (href.ends_with("./") || href.ends_with("..")) && !s.ends_with('/') {
        s.push('/');
    }
    s
}

#[test]
fn every_link_and_asset_resolves_from_the_published_address() {
    let pages = dressed();
    let known: BTreeSet<String> = pages
        .iter()
        .map(|(p, _)| clean(&format!("/{}", p.file)))
        .collect();
    for (p, html) in &pages {
        let base = clean(&format!("/{}", p.file));
        for attr in ["href=\"", "src=\""] {
            for piece in html.split(attr).skip(1) {
                let to = piece.split('"').next().unwrap().split('#').next().unwrap();
                if to.is_empty() || to.contains(':') {
                    continue;
                }
                let at = if to.starts_with('/') {
                    to.to_string()
                } else {
                    resolve(&base, to)
                };
                let file = assets().join(at.trim_start_matches('/'));
                assert!(
                    at == "/" || known.contains(&at) || file.is_file(),
                    "{}: {to} is {at}, which the site does not have",
                    p.file
                );
            }
        }
    }
}

#[test]
fn the_redirects_are_permanent_and_never_loop() {
    let pages = all(assets());
    let text = redirects(&pages);
    let rules: HashMap<&str, &str> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            assert_eq!((f.len(), f[2]), (3, "301"), "{l}");
            (f[0], f[1])
        })
        .collect();
    // Cloudflare reads up to 2 000 plain rules.
    assert!(rules.len() < 2_000);
    for (from, to) in &rules {
        assert!(
            !rules.contains_key(to),
            "{from} leads to {to}, which redirects"
        );
        assert!(!from.contains('*') && !from.contains(':'), "{from}");
    }
    for p in &pages {
        let own = clean(&format!("/{}", p.file));
        assert!(!rules.contains_key(own.as_str()), "{own} must answer 200");
    }
    assert_eq!(rules["/manual/en/stems/"], "/manual/en/stems");
    assert_eq!(rules["/manual/en/stems.html"], "/manual/en/stems");
    assert_eq!(rules["/manual/en"], "/manual/en/");
    assert_eq!(rules["/press/index.html"], "/press/");
}

#[test]
fn dressing_twice_changes_nothing() {
    for (p, html) in dressed() {
        assert_eq!(dress(&p, &html).unwrap(), html, "{}", p.file);
    }
}

#[test]
fn links_lose_their_extension_and_keep_their_anchor() {
    assert_eq!(link("stems.html"), "stems");
    assert_eq!(link("stems.html#top"), "stems#top");
    assert_eq!(link("index.html"), "./");
    assert_eq!(link("index.html#1-install"), "./#1-install");
    assert_eq!(link("../es/index.html"), "../es/");
    assert_eq!(link("../es/stems.html"), "../es/stems");
    assert_eq!(link("../manual.css"), "../manual.css");
    assert_eq!(link("#here"), "#here");
    assert_eq!(link("https://a.b/c.html"), "https://a.b/c.html");
    assert!(link("../../PRIVACY.txt").starts_with("https://github.com/"));
}
