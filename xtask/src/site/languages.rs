//! The website in its published languages: the pages made for each from the English pages and the catalogs of `i18n/site/<code>/`, and what the tool says of them.
//!
//! A language is published when `i18n/languages.toml` says `site = "published"`. Its pages are in `site/<code>/`, made by `cargo xtask site --write`: the English page with its
//! words replaced by the catalog's, its links pointed at the language's own pages, and the lines that name the versions to a reader and a search engine. With no
//! language published the tool writes the site byte for byte as it would without this module.

mod addresses;
mod catalog;
mod edits;
mod generate;
mod help_page;
mod language;
mod lines;
mod page;
mod pieces;
mod report;
mod segments;
mod template;

use std::fs;
use std::path::Path;

use language::Language;
pub(super) use pieces::read;
pub(super) use report::Report;

/// The list of languages.
const LIST: &str = "i18n/languages.toml";

/// The folder of the website's catalogs, one folder for each language.
pub(super) const CATALOGS: &str = "i18n/site";

/// The most bytes of the list that are read.
const MOST_LIST: u64 = 64 * 1024;

/// The most languages the list may name.
const MOST_LANGUAGES: usize = 64;

/// The published languages, in the order of their codes.
#[derive(Debug, Default)]
pub(super) struct Languages {
    published: Vec<Language>,
}

impl Languages {
    /// The published languages of the repository at `root`, with their catalogs: none when it has no list.
    pub(super) fn load(root: &Path) -> Result<Languages, String> {
        let Some(list) = listed(root)? else { return Ok(Languages::default()) };
        if list.len() > MOST_LANGUAGES {
            return Err(format!("{LIST}: more than {MOST_LANGUAGES} languages"));
        }
        unlisted_folders(root, &list)?;
        let mut published = Vec::new();
        for (code, table) in &list {
            let table = table.as_table().ok_or_else(|| format!("{LIST}: [{code}] is not a table"))?;
            if publishes(code, table)? {
                published.push(Language::load(root, code, table)?);
            }
        }
        Ok(Languages { published })
    }

    /// Whether no language is published.
    pub(super) fn is_empty(&self) -> bool {
        self.published.is_empty()
    }

    /// The language whose folder the page `name` is in, and the name of the English page it is a version of.
    pub(super) fn of<'a>(&self, name: &'a str) -> Option<(&Language, &'a str)> {
        let (folder, rest) = name.split_once('/')?;
        self.published.iter().find(|language| language.code() == folder).map(|language| (language, rest))
    }

    /// The published languages that have the English page `name`.
    fn versions(&self, name: &str) -> Vec<&Language> {
        self.published.iter().filter(|language| language.has_page(name)).collect()
    }
}

/// The codes of the languages that the list of the repository at `root` names, published or not.
pub(super) fn codes(root: &Path) -> Result<Vec<String>, String> {
    let list = listed(root)?.unwrap_or_default();
    Ok(list.keys().take(MOST_LANGUAGES).cloned().collect())
}

/// Whether the page `source` is one the tool made for a language: its root element says `data-translated`.
pub(super) fn is_translation(source: &str) -> bool {
    let root = source.find("<html ").and_then(|at| source.get(at..)).and_then(|rest| rest.split_once('>'));
    root.is_some_and(|(tag, _)| tag.contains(" data-translated=\"\""))
}

/// The tables of the list by their codes; `None` when the repository has no list.
fn listed(root: &Path) -> Result<Option<toml::Table>, String> {
    let path = root.join(LIST);
    let meta = match fs::metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    if meta.len() > MOST_LIST {
        return Err(format!("{}: over {MOST_LIST} bytes", path.display()));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse::<toml::Table>().map(Some).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether the language of `code` has pages on the website (`site = "published"`).
fn publishes(code: &str, table: &toml::Table) -> Result<bool, String> {
    match table.get("site").and_then(toml::Value::as_str) {
        Some("published") => Ok(true),
        Some("none") => Ok(false),
        other => Err(format!("{LIST}: [{code}] site is `{}`, not \"published\" or \"none\"", other.unwrap_or("missing"))),
    }
}

/// A folder of catalogs for a code that the list does not name is a mistake in the folder's name, and nothing would read it.
fn unlisted_folders(root: &Path, list: &toml::Table) -> Result<(), String> {
    let folder = root.join(CATALOGS);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", folder.display())),
    };
    for entry in entries.take(MOST_LANGUAGES * 2) {
        let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() && !list.contains_key(&name) {
            return Err(format!("{CATALOGS}/{name}: not a language of {LIST}"));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/languages/tests.rs"]
mod tests;
