//! A small website in two languages, composed for the tests: pages in the shape of the real ones, and catalogs with made-up words.

use std::fmt::Write as _;
use std::fs;
use std::sync::Arc;

use xtask::release::brands::TRADEMARK;

use super::super::super::app::tests::{Dir, settings as site_settings};
use super::super::super::settings::{self, DateSource, Settings};
use super::super::{Languages, Report};

pub(super) const DOMAIN: &str = "https://example.invalid";

const HEADERS: &str = "/*\n  Content-Security-Policy: default-src 'self'; script-src 'self'; connect-src 'self' https://api.github.com; img-src 'self'; style-src 'self'; frame-ancestors 'none'\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n";

/// The list of languages: two published ones with made-up codes, and one that the site does not publish.
pub(super) const LANGUAGES: &str = r#"
[xx]
name = "Xish"
scripts = ["Latn"]
rtl = false
app = "none"
site = "published"
og_locale = "xx_XX"

[yz-latn]
name = "Yish"
scripts = ["Latn"]
rtl = false
app = "none"
site = "published"
og_locale = "yz_YZ"

[qq]
name = "Qish"
scripts = ["Latn"]
rtl = false
app = "none"
site = "none"
"#;

/// The repository of the tests: the site, the list of languages and their catalogs.
pub(super) struct Site {
    pub(super) root: Dir,
    pub(super) settings: Settings,
}

impl Site {
    /// The pages of the fixture, English only: a test adds the catalogs it wants and then calls [`Site::load`].
    pub(super) fn new() -> Self {
        let root = Dir::new("languages");
        root.write("site/index.html", home());
        root.write(
            "site/features.html",
            page("features.html", "Features", "    <h1 id=\"save\">Features</h1>\n    <p>The features of the tool.</p>"),
        );
        root.write("site/privacy.html", page("privacy.html", "About", "    <h1>About</h1>\n    <p>About the tool.</p>"));
        root.write("site/changelog.html", changelog());
        root.write("site/404.html", page("404.html", "Lost", "    <h1>Lost</h1>"));
        let guides =
            page("guides/index.html", "Guides", "    <h1>Guides</h1>").replace("<html lang=\"en\">", "<html lang=\"en\" data-generated=\"help\">");
        root.write("site/guides/index.html", guides);
        root.write("site/assets/social.jpg", "jpg");
        root.write("site/art.png", "png");
        root.write("site/styles.css", "body { margin: 0; }");
        root.write("site/_headers", HEADERS);
        root.write("i18n/languages.toml", LANGUAGES);
        Self { root, settings: site_settings("https://app.example.invalid") }
    }

    /// Writes the catalog `name` of the language `code`.
    pub(super) fn catalog(&self, code: &str, name: &str, text: impl AsRef<str>) {
        self.root.write(&format!("i18n/site/{code}/{name}.tsv"), text.as_ref());
    }

    /// The catalogs of the fixture's usual translations: `xx` has the home page, the Features page and the changelog, `yz-latn` the home page only.
    pub(super) fn translated() -> Self {
        let mut site = Site::new();
        site.catalog("xx", "common", common_catalog("Xi"));
        site.catalog("xx", "index", home_catalog("Xi"));
        site.catalog("xx", "features", page_catalog("Xi", "Features", &["The features of the tool."]));
        site.catalog("xx", "changelog", page_catalog("Xi", "Changelog", &["New in 2", "The second release."]));
        site.catalog("yz-latn", "common", common_catalog("Yi"));
        site.catalog("yz-latn", "index", home_catalog("Yi"));
        site.load();
        site
    }

    /// Reads the list of languages and their catalogs into the settings.
    pub(super) fn load(&mut self) {
        self.settings.languages = Some(Arc::new(Languages::load(self.root.path()).unwrap()));
    }

    /// `cargo xtask site --write` on the fixture's pages.
    pub(super) fn write(&self) -> Report {
        self.try_write().unwrap()
    }

    pub(super) fn try_write(&self) -> Result<Report, String> {
        settings::apply_with(&self.root.path().join("site"), &self.settings, true, &DateSource::Keep)
    }

    /// `cargo xtask site` on the fixture's pages: the generated values are current.
    pub(super) fn current(&self) -> Result<Report, String> {
        settings::apply(&self.root.path().join("site"), &self.settings, false)
    }

    pub(super) fn page(&self, name: &str) -> String {
        fs::read_to_string(self.root.path().join("site").join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    pub(super) fn has(&self, name: &str) -> bool {
        self.root.path().join("site").join(name).is_file()
    }

    /// The check of the pages that `cargo xtask site` runs over every file.
    pub(super) fn inspect(&self) -> Result<(), String> {
        super::super::super::tests::check(&self.root.path().join("site"), DOMAIN)
    }
}

/// The words the tool itself writes into a page, in the language of `tag`.
pub(super) fn tool_words(tag: &str) -> String {
    let mut out = String::new();
    for english in [
        "Translated with AI; corrections welcome",
        "Languages",
        "The English page has changed since this translation.",
        "Older versions are listed in English.",
    ] {
        // Writing to a `String` cannot fail.
        let _ = writeln!(out, "site\t{english}\t{tag} {english}");
    }
    out
}

/// A catalog's rows, each with no context.
pub(super) fn rows(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(english, other)| format!("\t{english}\t{other}\n")).collect()
}

/// A description of 150 characters that opens with `tag`: the length a result of a search shows whole.
pub(super) fn description(tag: &str) -> String {
    format!("{tag} {}", "d".repeat(150 - tag.chars().count() - 1))
}

/// A page of the shape the site's pages have: the head lines each on their own line, a header, a main and a footer with the trademark line.
pub(super) fn page(name: &str, title: &str, main: &str) -> String {
    let route = name.strip_suffix("index.html").unwrap_or_else(|| name.strip_suffix(".html").unwrap_or(name));
    let address = format!("{DOMAIN}/{route}");
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>{title} · DiaCraft</title>
  <meta name="description" content="A description of the {title} page." />
  <link rel="canonical" href="{address}" />
  <meta property="og:title" content="{title} · DiaCraft" />
  <meta property="og:description" content="A description of the {title} page." />
  <meta property="og:url" content="{address}" />
  <meta property="og:image" content="{DOMAIN}/assets/social.jpg" />
  <link rel="stylesheet" href="/styles.css" />
</head>
<body>
  <header><nav aria-label="Main navigation"><a href="/features.html">Features</a> <a href="/privacy.html">About</a> <a href="/changelog.html">Changelog</a></nav></header>
  <main id="main">
{main}
  </main>
  <footer>
    <nav aria-label="Footer"><a href="/guides/">Guides</a></nav>
    <p class="legal">{TRADEMARK}</p>
  </footer>
</body>
</html>
"#
    )
}

/// The home page.
pub(super) fn home() -> String {
    page(
        "index.html",
        "Draw",
        r##"    <h1>Open <em>many</em> drawings &amp; <a href="/features.html#save">save them</a></h1>
    <p>Run <code>tool convert</code> to make a copy.</p>
    <p translate="no">Never translated text.</p>
    <img src="/art.png" width="8" height="8" alt="A drawing of a box" />
    <p><a data-app="" href="https://app.example.invalid/">Open it in your browser</a></p>
    <p><a href="/privacy.html">About this</a> <a href="/guides/">The guides</a> <a href="#main">Top</a> <a href="https://github.com/owner/drawing">Source</a></p>"##,
    )
}

/// The changelog, with a current section and an older one.
pub(super) fn changelog() -> String {
    page(
        "changelog.html",
        "Changelog",
        r#"    <h1>Changelog</h1>
    <article>
      <section id="release-2">
        <h2>New in 2</h2>
        <p>The second release.</p>
      </section>
      <section id="release-1">
        <h2>New in 1</h2>
        <p>The first release.</p>
      </section>
    </article>"#,
    )
}

/// The catalog of the home page: every piece of it, in the words of `tag`.
pub(super) fn home_catalog(tag: &str) -> String {
    let title = format!("{tag} Draw · DiaCraft");
    let text = description(tag);
    let words = |english: &str| format!("{tag} {english}");
    let headline = format!("{tag} Open {{em1}}many{{/em1}} drawings & {{a1}}save them{{/a1}}");
    let make_a_copy = format!("{tag} Run {{code1}} to make a copy.");
    let pairs = [
        ("Draw · DiaCraft", title.as_str()),
        ("A description of the Draw page.", text.as_str()),
        ("Open {em1}many{/em1} drawings & {a1}save them{/a1}", headline.as_str()),
        ("Run {code1} to make a copy.", make_a_copy.as_str()),
    ];
    let plain: Vec<(String, String)> = ["A drawing of a box", "Open it in your browser", "About this", "The guides", "Top", "Source"]
        .iter()
        .map(|english| ((*english).to_owned(), words(english)))
        .collect();
    let plain: Vec<(&str, &str)> = plain.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    format!("{}{}", rows(&pairs), rows(&plain))
}

/// The pieces that every page shares: the header's and the footer's.
pub(super) fn common_catalog(tag: &str) -> String {
    let shared: Vec<(String, String)> =
        ["Main navigation", "Features", "About", "Changelog", "Footer", "Guides"].iter().map(|e| ((*e).to_owned(), format!("{tag} {e}"))).collect();
    let shared: Vec<(&str, &str)> = shared.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    format!("{}{}", rows(&shared), tool_words(tag))
}

/// The catalog of a page whose title is `title` and whose other pieces are `others`.
pub(super) fn page_catalog(tag: &str, title: &str, others: &[&str]) -> String {
    let translated_title = format!("{tag} {title} · DiaCraft");
    let english_title = format!("{title} · DiaCraft");
    let english_description = format!("A description of the {title} page.");
    let text = description(tag);
    let mut out = rows(&[(english_title.as_str(), translated_title.as_str()), (english_description.as_str(), text.as_str())]);
    for english in others {
        out.push_str(&rows(&[(english, &format!("{tag} {english}"))]));
    }
    out
}
