//! Where the links of a page of a language go: to the language's own page where it has one, and to the English page, said to be English, where it has none.

use std::collections::BTreeMap;

use roxmltree::{Document, Node};

use super::edits::Edits;
use super::language::Language;
use crate::site::links::{self, Origins};
use crate::site::settings::Settings;

/// What the links of one page are made from.
pub(super) struct Addresses<'a> {
    pub(super) language: &'a Language,
    /// The English pages there are, by name.
    pub(super) english: &'a BTreeMap<String, String>,
    pub(super) settings: &'a Settings,
    /// The English page's name.
    pub(super) name: &'a str,
}

impl Addresses<'_> {
    /// Adds the changes to the links of `doc`, whose text is `source`.
    pub(super) fn edit(&self, doc: &Document<'_>, source: &str, edits: &mut Edits) {
        let links = doc.descendants().filter(|node| node.is_element() && matches!(node.tag_name().name(), "a" | "area"));
        for node in links {
            if node.has_attribute("data-app") {
                self.app(node, source, edits);
            } else {
                self.page(node, source, edits);
            }
        }
    }

    /// The link to the web app says the language.
    fn app(&self, node: Node<'_, '_>, source: &str, edits: &mut Edits) {
        let Some(href) = node.attributes().find(|attribute| attribute.name() == "href") else { return };
        let range = href.range_value();
        let Some(written) = source.get(range.clone()) else { return };
        let join = if written.contains('?') { "&amp;" } else { "?" };
        edits.insert(range.end, format!("{join}lang={}", self.language.code()));
    }

    /// The link to a page of the site goes to the language's page where it has one, and says English where it has none.
    fn page(&self, node: Node<'_, '_>, source: &str, edits: &mut Edits) {
        let Some(href) = node.attributes().find(|attribute| attribute.name() == "href") else { return };
        let written = href.value();
        if written.starts_with('#') || written.starts_with('?') {
            return;
        }
        let origins = Origins::new(&self.settings.domain, &self.settings.app_url);
        let Ok(Some((file, _))) = links::resolve(self.name, written, &origins) else { return };
        let page = if file.ends_with(".html") { file } else { format!("{file}.html") };
        if !self.english.contains_key(&page) {
            return;
        }
        if self.language.has_page(&page) {
            let range = href.range_value();
            if let Some(raw) = source.get(range.clone()) {
                edits.replace(range, self.moved(raw, &page));
            }
        } else if !node.has_attribute("hreflang") {
            edits.insert(href.range().end, " hreflang=\"en\"");
        }
    }

    /// The address `raw`, as the page writes it, of the language's version of `page`: the same form, in the language's folder.
    fn moved(&self, raw: &str, page: &str) -> String {
        let code = self.language.code();
        if let Some(rest) = raw.strip_prefix('/') {
            return format!("/{code}/{rest}");
        }
        if let Some(rest) = raw.strip_prefix(self.settings.domain.as_str()) {
            return format!("{}/{code}/{}", self.settings.domain, rest.trim_start_matches('/'));
        }
        let folder = page.strip_suffix("index.html").unwrap_or(page);
        let fragment = raw.find(['#', '?']).and_then(|at| raw.get(at..)).unwrap_or_default();
        format!("/{code}/{folder}{fragment}")
    }
}
