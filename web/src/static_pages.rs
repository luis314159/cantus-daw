//! The static pages beside the app's — the manual (`assets/manual/{en,es}`) and the press kit —
//! as search engines should see them. The pre-renderer runs this over `dist/` after
//! `trunk build`; the files in `assets/` and the manual installed with the program keep their
//! `.html` links, which also work from a folder.
//!
//! Why: Cloudflare serves `manual/en/stems.html` at `/manual/en/stems` and `index.html` at its
//! folder, and answers every other spelling with a *temporary* redirect (307). The manual had no
//! canonical address, and the sitemap and the links named the `.html` spellings, so Google met
//! two addresses per page and nothing to choose by ("Duplicate without user-selected
//! canonical"). The rules, held by the tests below:
//!
//! 1. One address per page, [`crate::route::clean`]: `/manual/en/` for a folder's index,
//!    `/manual/en/stems` (no slash, no extension) for a page in it — the host's own.
//! 2. Every page names that address, absolute, as its canonical, and its twin in the other
//!    language as `hreflang`. This also settles `http://` and the Worker's own host name.
//! 3. The sitemap and the links between pages use only that address.
//! 4. The other spellings answer 301 (`dist/_redirects`), which Google takes as permanent.

use std::collections::BTreeSet;
use std::path::Path;

use crate::head::{esc, og_locale};
use crate::lang::Lang;
use crate::route::{clean, ORIGIN};

/// The longest description, in characters; Google shows about this much.
const DESCRIPTION: usize = 155;

/// A static page: its file under `dist/` (`manual/en/stems.html`) and its languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticPage {
    pub file: String,
    pub lang: Lang,
    /// The same page in the other language, when there is one.
    pub twin: Option<String>,
}

impl StaticPage {
    /// The canonical address.
    pub fn url(&self) -> String {
        format!("{ORIGIN}{}", clean(&format!("/{}", self.file)))
    }

    /// `(English, Spanish)` addresses, when the page exists in both.
    pub fn alternates(&self) -> Option<(String, String)> {
        let twin = format!("{ORIGIN}{}", clean(&format!("/{}", self.twin.as_ref()?)));
        Some(match self.lang {
            Lang::En => (self.url(), twin),
            Lang::Es => (twin, self.url()),
        })
    }
}

/// The manual's pages in both languages, by name, then the press kit.
pub fn all(dist: &Path) -> Vec<StaticPage> {
    let names = |lang: Lang| -> BTreeSet<String> {
        std::fs::read_dir(dist.join("manual").join(lang.code()))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".html"))
            .collect()
    };
    let (en, es) = (names(Lang::En), names(Lang::Es));
    let mut v = Vec::new();
    for (lang, own, other, other_names) in [
        (Lang::En, &en, Lang::Es, &es),
        (Lang::Es, &es, Lang::En, &en),
    ] {
        v.extend(own.iter().map(|n| {
            StaticPage {
                file: format!("manual/{}/{n}", lang.code()),
                lang,
                twin: other_names
                    .contains(n)
                    .then(|| format!("manual/{}/{n}", other.code())),
            }
        }));
    }
    if dist.join("press/index.html").is_file() {
        v.push(StaticPage {
            file: "press/index.html".into(),
            lang: Lang::En,
            twin: None,
        });
    }
    v
}

/// The text between two marks, after `from`.
fn between<'a>(html: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let a = html.find(open)? + open.len();
    let b = html[a..].find(close)? + a;
    Some(&html[a..b])
}

/// A piece of HTML as plain text.
fn text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut tag = false;
    for c in html.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What marks a paragraph of links, not of text: the other language's page, "see also".
const NOT_TEXT: &[&str] = &[
    "href=\"../en/",
    "href=\"../es/",
    "See also:",
    "Ver también:",
];

/// The page's first paragraph, cut at a sentence when one ends in reach, else at a word. The
/// lines of links under the heading ([`NOT_TEXT`]) are passed over.
pub fn description(html: &str) -> Option<String> {
    let mut rest = &html[html.find("</h1>")?..];
    let first = loop {
        let p = between(rest, "<p>", "</p>")?;
        if !NOT_TEXT.iter().any(|n| p.contains(n)) {
            break text(p);
        }
        rest = &rest[rest.find("</p>")? + 4..];
    };
    if first.chars().count() <= DESCRIPTION {
        return Some(first);
    }
    let cut: String = first.chars().take(DESCRIPTION).collect();
    if let Some(i) = cut.rfind(". ").filter(|&i| i >= DESCRIPTION / 2) {
        return Some(cut[..=i].to_string());
    }
    let word = &cut[..cut.rfind(' ').unwrap_or(cut.len())];
    let word = word.trim_end_matches(|c: char| !c.is_alphanumeric() && c != ')');
    Some(format!("{word}…"))
}

/// A relative link as the site serves it: `stems.html#top` is `stems#top`, `index.html` is
/// `./`, `../es/index.html` is `../es/`. The licences' text is installed beside the program, not
/// on the site: there the link goes to the repository.
fn link(href: &str) -> String {
    if href.contains(':') || href.starts_with('/') || href.starts_with('#') {
        return href.to_string();
    }
    if let Some((_, to)) = DOCUMENTS
        .iter()
        .find(|(file, _)| href.trim_start_matches("../") == *file)
    {
        return (*to).to_string();
    }
    let (path, hash) = match href.find('#') {
        Some(i) => href.split_at(i),
        None => (href, ""),
    };
    let path = clean(path);
    let path = if path.is_empty() { "./" } else { &path };
    format!("{path}{hash}")
}

/// Installed beside the program as text; the manual links to them.
const DOCUMENTS: &[(&str, &str)] = &[
    (
        "PRIVACY.txt",
        "https://github.com/luis314159/cantus-daw/blob/master/PRIVACY.md",
    ),
    (
        "THIRD-PARTY-NOTICES.txt",
        "https://github.com/luis314159/cantus-daw/blob/master/THIRD-PARTY-NOTICES.md",
    ),
];

fn links(html: &str) -> String {
    const HREF: &str = "href=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find(HREF) {
        let a = i + HREF.len();
        let Some(n) = rest[a..].find('"') else { break };
        out.push_str(&rest[..a]);
        out.push_str(&link(&rest[a..a + n]));
        rest = &rest[a + n..];
    }
    out.push_str(rest);
    out
}

/// A page with its title, description, canonical address, languages and links as the site
/// publishes them. Running it twice changes nothing.
pub fn dress(page: &StaticPage, html: &str) -> Result<String, String> {
    if html.contains("rel=\"canonical\"") {
        return Ok(html.to_string());
    }
    let missing = |what: &str| format!("{}: no {what}", page.file);
    let own = between(html, "<title>", "</title>").ok_or_else(|| missing("<title>"))?;
    // "Separating stems" alone says nothing in a list of results.
    let title = if own.contains("Cantus") {
        own.to_string()
    } else {
        format!(
            "{own} — {}",
            page.lang.t("Cantus manual", "manual de Cantus")
        )
    };
    let desc = esc(&description(html).ok_or_else(|| missing("first paragraph"))?);
    let url = page.url();
    let mut head = format!(
        concat!(
            "<title>{title}</title>\n",
            "<meta name=\"description\" content=\"{desc}\">\n",
            "<link rel=\"canonical\" href=\"{url}\">\n",
        ),
        title = title,
        desc = desc,
        url = url
    );
    if let Some((en, es)) = page.alternates() {
        head.push_str(&format!(
            concat!(
                "<link rel=\"alternate\" hreflang=\"en\" href=\"{en}\">\n",
                "<link rel=\"alternate\" hreflang=\"es\" href=\"{es}\">\n",
                "<link rel=\"alternate\" hreflang=\"x-default\" href=\"{en}\">\n",
            ),
            en = en,
            es = es
        ));
    }
    head.push_str(&format!(
        concat!(
            "<meta property=\"og:title\" content=\"{title}\">\n",
            "<meta property=\"og:description\" content=\"{desc}\">\n",
            "<meta property=\"og:type\" content=\"article\">\n",
            "<meta property=\"og:site_name\" content=\"Cantus\">\n",
            "<meta property=\"og:url\" content=\"{url}\">\n",
            "<meta property=\"og:locale\" content=\"{locale}\">\n",
            "<meta property=\"og:image\" content=\"{origin}/{image}\">",
        ),
        title = title,
        desc = desc,
        url = url,
        locale = og_locale(page.lang),
        origin = ORIGIN,
        image = page.lang.t("og.png", "og-es.png"),
    ));
    // The links first: the head's own are absolute and stay as they are.
    Ok(links(html).replacen(&format!("<title>{own}</title>"), &head, 1))
}

/// Cloudflare's `_redirects`: every other spelling of a static page, permanently to its address.
/// A rule wins over the host's own 307. One rule per spelling, no wildcard: a pattern such as
/// `/manual/*` would also catch the pages themselves and loop.
pub fn redirects(pages: &[StaticPage]) -> String {
    let mut s = String::from(
        "# Written by web/src/static_pages.rs (the pre-renderer): do not edit.\n\
         # Every other spelling of a static page leads to its canonical address, for good.\n",
    );
    let mut rule = |from: &str, to: &str| s.push_str(&format!("{from} {to} 301\n"));
    for p in pages {
        let file = format!("/{}", p.file);
        let to = clean(&file);
        rule(&file, &to);
        if let Some(folder) = to.strip_suffix('/') {
            rule(folder, &to);
            rule(&format!("{folder}/index"), &to);
        } else {
            rule(&format!("{to}/"), &to);
        }
    }
    // Addresses people and crawlers have tried that had no page of their own: the manual's
    // folder, its first two addresses, and the two documents it linked to as installed files.
    rule("/manual", "/manual/en/");
    rule("/manual/", "/manual/en/");
    rule("/manual/en.html", "/manual/en/");
    rule("/manual/es.html", "/manual/es/");
    for (file, to) in DOCUMENTS {
        rule(&format!("/{file}"), to);
    }
    s
}

/// Dresses every static page in `dist` and writes `_redirects`; the pages, for the sitemap.
pub fn run(dist: &Path) -> Result<Vec<StaticPage>, String> {
    let pages = all(dist);
    for p in &pages {
        let file = dist.join(&p.file);
        let at = |e: std::io::Error| format!("{}: {e}", file.display());
        let html = std::fs::read_to_string(&file).map_err(at)?;
        std::fs::write(&file, dress(p, &html)?).map_err(at)?;
    }
    let file = dist.join("_redirects");
    std::fs::write(&file, redirects(&pages)).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(pages)
}

#[cfg(test)]
#[path = "static_pages_tests.rs"]
mod tests;
