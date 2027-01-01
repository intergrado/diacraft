//! Where the name of a program may stand in a row of a catalog of the window, of the Help or of the website. A row is a context, the English text and the translation.
//!
//! The English is judged as the text it translates is: the window's words by the list they are translated from (`i18n/app/source.tsv`) when it holds them, a piece of a topic of the Help by the uses of
//! [`PRODUCT_USES`] in the topic, and a piece of a page of the website by what the page may hold. The translation may hold a program's name that the English of its row holds. All else is judged whole.

use std::collections::BTreeSet;
use std::path::Path;

use super::{DENY, Hit, PRODUCT_USES, SITE_PAGE_NAMES, allowed_in, has_word, without_allowed};
use crate::code::i18n::LIST;

/// The context and the English of each row of the list the window's words are translated from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WordList(BTreeSet<(String, String)>);

impl WordList {
    /// The rows of the list `text`, as it is written: a context, a tab, the English, a tab and what follows. A line that is a comment or has no English is none.
    pub fn read(text: &str) -> WordList {
        let rows = text.lines().filter(|line| !line.starts_with('#')).filter_map(|line| {
            let mut columns = line.splitn(3, '\t');
            Some((columns.next()?.to_owned(), columns.next()?.to_owned()))
        });
        WordList(rows.collect())
    }

    /// The list of the tree at `root`, empty where the tree has none.
    pub fn of(root: &Path) -> Result<WordList, String> {
        let file = root.join(LIST);
        if !file.is_file() {
            return Ok(WordList::default());
        }
        std::fs::read_to_string(file).map(|text| WordList::read(&text)).map_err(|e| format!("{LIST}: {e}"))
    }

    /// The text of `line`, a row of the catalog at `path`, in which the name `name` (in lower case) is a finding: what is left of the row without what may hold it there. `None` when `path` is no catalog or
    /// `line` no row, and then the whole line is judged.
    pub fn judged_text(&self, path: &str, line: &str, name: &str) -> Option<String> {
        let mut columns = line.splitn(3, '\t');
        let (context, english, translation) = (columns.next()?, columns.next()?, columns.next()?);
        let english_left = self.english_left(path, context, english, name)?;
        let named = DENY.contains(&name) && has_word(&english.to_ascii_lowercase(), name);
        let translation_left = if named { "" } else { translation };
        Some(format!("{context}\t{english_left}\t{translation_left}"))
    }

    /// The hits `found` in the file at `path` of `text`, but those of a row of a catalog whose name stands only where the row may hold it.
    pub fn judged(&self, path: &str, text: &str, mut found: Vec<Hit>) -> Vec<Hit> {
        if found.is_empty() {
            return found;
        }
        let rows: Vec<&str> = text.lines().collect();
        found.retain(|hit| {
            let row = hit.line.checked_sub(1).and_then(|at| rows.get(at));
            let left = row.and_then(|row| self.judged_text(path, row, hit.term));
            left.is_none_or(|left| has_word(&left.to_ascii_lowercase(), hit.term))
        });
        found
    }

    /// The English of a row of the catalog at `path` without what the text it translates may hold, for the name `name`. `None` when `path` is no catalog.
    fn english_left(&self, path: &str, context: &str, english: &str, name: &str) -> Option<String> {
        if catalog_name(path, "i18n/app/locales/") == Some("diacraft") {
            let listed = self.0.contains(&(context.to_owned(), english.to_owned()));
            return Some(if listed { String::new() } else { english.to_owned() });
        }
        if let Some(topic) = catalog_name(path, "i18n/help/") {
            // The description and the search title of a topic are read by the website alone, which may name the programs.
            let of_the_website = matches!(context, "description" | "seo_title") && SITE_PAGE_NAMES.contains(&name);
            return Some(if of_the_website { String::new() } else { without_allowed(english, &uses_in_topic(topic)) });
        }
        let page = catalog_name(path, "i18n/site/")?;
        Some(if SITE_PAGE_NAMES.contains(&name) { String::new() } else { without_allowed(english, &uses_on_page(page)) })
    }
}

/// What the catalog at `path` under `area` translates, by its name: `<area><language>/<name>.tsv`.
fn catalog_name<'a>(path: &'a str, area: &str) -> Option<&'a str> {
    let (_, file) = path.strip_prefix(area)?.split_once('/')?;
    file.strip_suffix(".tsv")
}

/// The uses of the names in the topic of the Help called `topic`, which is the name of its file.
fn uses_in_topic(topic: &str) -> Vec<&'static str> {
    let is_the_topic = |file: &str| {
        let name = file.strip_prefix("help/topics/").and_then(|rest| rest.rsplit('/').next());
        name.and_then(|name| name.strip_suffix(".md")) == Some(topic)
    };
    PRODUCT_USES.iter().filter(|(file, _)| is_the_topic(file)).map(|(_, text)| *text).collect()
}

/// The uses of the names on the page of the website called `page`; `common` holds the words that pages share, and so the uses of every page.
fn uses_on_page(page: &str) -> Vec<&'static str> {
    if page == "common" {
        return PRODUCT_USES.iter().filter(|(file, _)| file.starts_with("site/")).map(|(_, text)| *text).collect();
    }
    allowed_in(&format!("site/{page}.html"))
}
