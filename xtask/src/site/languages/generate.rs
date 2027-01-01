//! What the site tool asks of the languages: their pages, the lines of the pages and of the sitemap, and the report.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use xtask::code::i18n::extract::escape;
use xtask::pages::help::site::phrases;

use super::language::Language;
use super::lines::{self, Decoration, TOOL_CONTEXT, TOOL_WORDS};
use super::page::Page;
use super::report::Report;
use super::{CATALOGS, Languages};
use crate::site::settings::Settings;

/// The pages that each release translates.
const OWED: [&str; 2] = ["features.html", "changelog.html"];

impl Languages {
    /// The pages of the languages, by name from the site's folder, made from the English pages `english` as `--write` keeps them, and what there is to say of them.
    /// `had` are the pages of languages that the folder holds: one that is no longer made is an error, so that no page stays behind its catalog.
    pub(in crate::site) fn make(
        &self,
        settings: &Settings,
        english: &BTreeMap<String, String>,
        had: &[String],
    ) -> Result<(Vec<(String, String)>, Report), String> {
        let mut made = Vec::new();
        let mut report = Report::default();
        for language in &self.published {
            has_tool_words(language)?;
            let mut used: BTreeSet<(Option<String>, String)> = BTreeSet::new();
            for (name, _) in language.pages() {
                let source = english.get(name).ok_or_else(|| {
                    let stem = name.strip_suffix(".html").unwrap_or(name);
                    format!("{CATALOGS}/{}/{stem}.tsv: no page of the website is made from {name}", language.code())
                })?;
                let page = Page { languages: self, language, settings, english, name }.make(source)?;
                report.page(language, name, &page);
                used.extend(page.used.iter().map(|(shared, words)| ((!shared).then(|| name.to_owned()), escape(words))));
                made.push((format!("{}/{name}", language.code()), page.html));
            }
            unused_rows(language, &used, &mut report);
            for name in OWED.iter().filter(|name| english.contains_key(**name) && !language.has_page(name)) {
                report.not_made(language, name);
            }
        }
        if let Some(name) = had.iter().find(|name| !made.iter().any(|(made, _)| made == *name)) {
            return Err(format!("{name}: a page of a language that is no longer made: delete it"));
        }
        Ok((made, report))
    }

    /// The name of the English page that the page `name` of the site is a version of: its own for an English page.
    pub(in crate::site) fn english_of<'a>(&self, name: &'a str) -> &'a str {
        self.of(name).map_or(name, |(_, english)| english)
    }

    /// `page`, the page `name` of the site as `--write` makes it, with the lines of its languages: the page is one that the tool does not make from catalogs.
    pub(in crate::site) fn decorate(&self, page: String, settings: &Settings, name: &str) -> String {
        if self.is_empty() {
            return page;
        }
        let (current, english) = self.of(name).map_or((None, name), |(language, english)| (Some(language), english));
        lines::decorate(&page, &Decoration { languages: self, settings, name: english, current, behind: false })
    }

    /// The page `source` without the lines the tool wrote for the languages.
    pub(in crate::site) fn strip(source: &str) -> String {
        lines::strip(source)
    }

    /// The `xhtml:link` elements the sitemap gives the address of the page `name`: none where the page has no translation.
    pub(in crate::site) fn sitemap_links(&self, domain: &str, name: &str) -> String {
        let mut out = String::new();
        for (tag, address) in lines::cluster(self, domain, self.english_of(name)) {
            // Writing to a `String` cannot fail.
            let _ = write!(out, "<xhtml:link rel=\"alternate\" hreflang=\"{tag}\" href=\"{address}\"/>");
        }
        out
    }
}

/// A published language has the words the tool writes into its pages.
fn has_tool_words(language: &Language) -> Result<(), String> {
    match TOOL_WORDS.iter().find(|english| language.common().get(TOOL_CONTEXT, english).is_none()) {
        Some(english) => Err(format!(
            "{CATALOGS}/{}/common.tsv: lacks the row `{TOOL_CONTEXT}\\t{english}`, which the tool writes into the pages",
            language.code()
        )),
        None => Ok(()),
    }
}

/// Notes the rows of the catalogs of `language` that gave no piece its words.
fn unused_rows(language: &Language, used: &BTreeSet<(Option<String>, String)>, report: &mut Report) {
    let shared = std::iter::once((None, language.common()));
    let own = language.pages().map(|(name, catalog)| (Some(name), catalog));
    for (name, catalog) in shared.chain(own) {
        let unused: BTreeSet<&str> = catalog
            .rows()
            .iter()
            .filter(|(context, english)| {
                context != TOOL_CONTEXT
                    && context != phrases::CONTEXT
                    && !(context.is_empty() && used.contains(&(name.map(str::to_owned), english.clone())))
            })
            .map(|(_, english)| english.as_str())
            .collect();
        let stem = name.map_or("common", |name| name.strip_suffix(".html").unwrap_or(name));
        report.unused(&format!("{CATALOGS}/{}/{stem}.tsv", language.code()), &unused);
    }
}
