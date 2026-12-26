//! The lines the tool writes into a page of the website for its languages. Each says `data-generated="i18n"`, and `--write` takes the old ones away before it makes
//! the new.

use std::fmt::Write as _;

use super::Languages;
use super::language::Language;
use super::template::escape;
use crate::site::settings::Settings;

/// What every line the tool writes holds.
const MARK: &str = " data-generated=\"i18n\"";

/// The starts of the lines the tool writes.
const OPENINGS: [&str; 6] = [
    "<link rel=\"alternate\" hreflang=",
    "<meta property=\"og:locale",
    "<nav class=\"languages\"",
    "<p class=\"translated-by\"",
    "<p class=\"translation-behind\"",
    "<p class=\"kept-english\"",
];

/// The locale of the English pages.
const ENGLISH_LOCALE: &str = "en_US";

/// How the structured data of an English page says its language (`seo.rs`), which a page of a language says as its own.
const DATA_IN_ENGLISH: &str = "\"inLanguage\": \"en\"";

/// The page that says how translations are made and corrected, in the repository.
const TRANSLATING: &str = "docs/translating.md";

/// The words the tool writes into a page of a language, which the language's shared catalog gives with the context [`TOOL_CONTEXT`].
pub(super) const TOOL_WORDS: [&str; 4] =
    ["Translated with AI; corrections welcome", "Languages", "The English page has changed since this translation.", super::page::OLDER_IN_ENGLISH];

/// The context of the rows of [`TOOL_WORDS`].
pub(super) const TOOL_CONTEXT: &str = "site";

/// What the lines of one page are made from.
pub(super) struct Decoration<'a> {
    pub(super) languages: &'a Languages,
    pub(super) settings: &'a Settings,
    /// The English page's name.
    pub(super) name: &'a str,
    /// The language of the page; `None` for an English page.
    pub(super) current: Option<&'a Language>,
    /// Whether the page shows English where it has no translation.
    pub(super) behind: bool,
}

/// `source` without the lines the tool wrote.
pub(super) fn strip(source: &str) -> String {
    let written = |line: &str| line.contains(MARK) && OPENINGS.iter().any(|opening| line.trim_start().starts_with(opening));
    source.split_inclusive('\n').filter(|line| !written(line)).collect()
}

/// The path of the address of the page `name`: `features` for `features.html`, and the folder for an index.
pub(super) fn route(name: &str) -> &str {
    name.strip_suffix("index.html").filter(|folder| folder.is_empty() || folder.ends_with('/')).or_else(|| name.strip_suffix(".html")).unwrap_or(name)
}

/// The versions of the English page `name` and the address of each, as `hreflang` names them, with English as the default. Empty where the page has no translation.
pub(super) fn cluster(languages: &Languages, domain: &str, name: &str) -> Vec<(String, String)> {
    let versions = languages.versions(name);
    if versions.is_empty() || name == "404.html" {
        return Vec::new();
    }
    let route = route(name);
    let english = format!("{domain}/{route}");
    let mut found = vec![("en".to_owned(), english.clone())];
    found.extend(versions.iter().map(|language| (language.tag().to_owned(), format!("{domain}/{}/{route}", language.code()))));
    found.push(("x-default".to_owned(), english));
    found
}

/// The word `english` of the tool in `language`, or in English where the catalog lacks it.
pub(super) fn tool_word<'a>(language: &'a Language, english: &'a str) -> &'a str {
    language.common().get(TOOL_CONTEXT, english).unwrap_or(english)
}

/// `page` with the lines of its versions in the head, the switcher above the legal line, and on a page of a language the AI line and the notice of what is behind.
/// The structured data of a page of a language says that language.
pub(super) fn decorate(page: &str, made: &Decoration<'_>) -> String {
    let lines: Vec<&str> = page.split_inclusive('\n').collect();
    let at = |start: &str| lines.iter().position(|line| line.trim_start().starts_with(start));
    let cluster = cluster(made.languages, &made.settings.domain, made.name);
    let head_end = at("</head>");
    let after_canonical = at("<link rel=\"canonical\"").or(head_end.and_then(|end| end.checked_sub(1)));
    let after_og = lines.iter().rposition(|line| line.trim_start().starts_with("<meta property=\"og:"));
    let before_footer = at("<p class=\"legal\"").or_else(|| at("</body>"));
    let after_main = at("<main").filter(|_| made.behind);
    let mut out = String::with_capacity(page.len().saturating_add(2048));
    for (n, line) in lines.iter().enumerate() {
        if Some(n) == before_footer {
            out.push_str(&footer(made));
        }
        match made.current {
            Some(language) if line.trim_start().starts_with(DATA_IN_ENGLISH) => {
                out.push_str(&line.replacen(DATA_IN_ENGLISH, &format!("\"inLanguage\": \"{}\"", language.tag()), 1));
            }
            _ => out.push_str(line),
        }
        if Some(n) == after_canonical {
            out.push_str(&alternates(&cluster));
        }
        if Some(n) == after_og && !cluster.is_empty() {
            out.push_str(&locales(made));
        }
        if Some(n) == after_main
            && let Some(language) = made.current
        {
            let words = escape(tool_word(language, TOOL_WORDS[2]));
            // Writing to a `String` cannot fail.
            let _ = writeln!(out, "    <p class=\"translation-behind\"{MARK}>{words}</p>");
        }
    }
    out
}

/// The `hreflang` lines of the head.
fn alternates(cluster: &[(String, String)]) -> String {
    let mut out = String::new();
    for (tag, address) in cluster {
        // Writing to a `String` cannot fail.
        let _ = writeln!(out, "  <link rel=\"alternate\" hreflang=\"{tag}\" href=\"{}\"{MARK} />", escape(address));
    }
    out
}

/// The `og:locale` of the page, and those of its other versions.
fn locales(made: &Decoration<'_>) -> String {
    let own = made.current.map_or(ENGLISH_LOCALE, Language::locale);
    let mut others = vec![ENGLISH_LOCALE];
    others.extend(made.languages.versions(made.name).into_iter().map(Language::locale));
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "  <meta property=\"og:locale\" content=\"{own}\"{MARK} />");
    for other in others.into_iter().filter(|other| *other != own) {
        let _ = writeln!(out, "  <meta property=\"og:locale:alternate\" content=\"{other}\"{MARK} />");
    }
    out
}

/// The switcher, and on a page of a language the line that says AI translated it.
fn footer(made: &Decoration<'_>) -> String {
    let label = made.current.map_or("Languages", |language| tool_word(language, TOOL_WORDS[1]));
    let found = made.name != "404.html";
    let path = |folder: &str, name: &str| format!("{folder}/{}", name.strip_suffix("index.html").unwrap_or(name));
    let here = |on: bool| if on && found { " aria-current=\"page\"" } else { "" };
    let mut links = Vec::new();
    let english = if found { path("", made.name) } else { "/".to_owned() };
    links.push(format!("<a href=\"{english}\" hreflang=\"en\" lang=\"en\"{}>English</a>", here(made.current.is_none())));
    for language in &made.languages.published {
        let folder = format!("/{}", language.code());
        let address = if found && language.has_page(made.name) { path(&folder, made.name) } else { format!("{folder}/") };
        let tag = language.tag();
        let current = here(made.current.is_some_and(|current| current.code() == language.code()));
        links.push(format!("<a href=\"{address}\" hreflang=\"{tag}\" lang=\"{tag}\"{current}>{}</a>", escape(language.name())));
    }
    let mut out = format!("    <nav class=\"languages\" aria-label=\"{}\"{MARK}>{}</nav>\n", escape(label), links.join(" "));
    if let Some(language) = made.current {
        let repository = &made.settings.repository;
        let words = escape(tool_word(language, TOOL_WORDS[0]));
        // Writing to a `String` cannot fail.
        let _ =
            writeln!(out, "    <p class=\"translated-by\"{MARK}><a href=\"https://github.com/{repository}/blob/HEAD/{TRANSLATING}\">{words}</a></p>");
    }
    out
}
