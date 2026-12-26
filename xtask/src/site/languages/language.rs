//! One published language: its names and tags, and the catalogs of its pages.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::CATALOGS;
use super::catalog::Catalog;
use xtask::pages::help::translated::language::hreflang_of;

/// The most files and folders of one language's catalogs, or of its folder of pages, that are looked at.
const MOST_FILES: usize = 512;

/// The most folders deep a language's catalogs, or its pages, are looked for.
const MOST_DEPTH: usize = 4;

/// The name of the catalog of the words every page shares.
const COMMON: &str = "common";

/// How much of a page is read to see whether the help made it.
const HEAD_BYTES: u64 = 256;

/// A published language of the website.
#[derive(Debug)]
pub(in crate::site) struct Language {
    code: String,
    tag: String,
    name: String,
    locale: String,
    common: Catalog,
    pages: BTreeMap<String, Catalog>,
    /// The pages of its folder that the help generator made: they are the language's, and the site tool neither makes nor splits them.
    made: BTreeSet<String>,
}

impl Language {
    /// The language of `code` as its table of the list says it, with the catalogs of `i18n/site/<code>/`.
    pub(super) fn load(root: &Path, code: &str, table: &toml::Table) -> Result<Language, String> {
        check_code(code)?;
        let text = |key: &str| table.get(key).and_then(toml::Value::as_str).filter(|value| !value.is_empty());
        let name = text("name").ok_or_else(|| format!("i18n/languages.toml: [{code}] has no name"))?;
        let locale = text("og_locale").ok_or_else(|| format!("i18n/languages.toml: [{code}] is published and has no og_locale, as \"de_DE\""))?;
        if !locale.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_') {
            return Err(format!("i18n/languages.toml: [{code}] og_locale `{locale}` is not a locale as \"de_DE\""));
        }
        if table.get("rtl").and_then(toml::Value::as_bool) != Some(false) {
            return Err(format!(
                "i18n/languages.toml: [{code}] is written from right to left, which the website does not make yet: it is not to be published"
            ));
        }
        let mut catalogs = read_catalogs(root, code)?;
        let common = catalogs.remove(COMMON).map_or_else(|| Catalog::parse(&format!("{CATALOGS}/{code}/{COMMON}.tsv"), code, ""), Ok)?;
        let mut pages = BTreeMap::new();
        for (stem, catalog) in catalogs {
            let page = format!("{stem}.html");
            page_of(root, &page).map_err(|why| format!("{CATALOGS}/{code}/{stem}.tsv: {why}"))?;
            pages.insert(page, catalog);
        }
        if !pages.contains_key("index.html") {
            return Err(format!("{CATALOGS}/{code}/index.tsv: {code} is published, so it needs the home page's catalog"));
        }
        // The pages the help made, and those it makes from the catalogs now, so that the first `--write` gives every page its versions.
        let mut made = help_pages(&root.join("site").join(code))?;
        made.extend(xtask::pages::help::translated::page_names(root, code)?);
        Ok(Language { code: code.to_owned(), tag: hreflang_of(code), name: name.to_owned(), locale: locale.to_owned(), common, pages, made })
    }

    /// The code, which names the language's folder (`pt-br`).
    pub(in crate::site) fn code(&self) -> &str {
        &self.code
    }

    /// The tag a page and a search engine are given (`pt-BR`).
    pub(in crate::site) fn tag(&self) -> &str {
        &self.tag
    }

    /// The language's name in itself.
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// What `og:locale` says (`pt_BR`).
    pub(super) fn locale(&self) -> &str {
        &self.locale
    }

    /// The pages the site tool makes for the language, with their catalogs.
    pub(super) fn pages(&self) -> impl Iterator<Item = (&str, &Catalog)> {
        self.pages.iter().map(|(name, catalog)| (name.as_str(), catalog))
    }

    /// The catalog of the words that every page shares.
    pub(super) fn common(&self) -> &Catalog {
        &self.common
    }

    /// Whether the language has the English page `name`: one the site tool makes, or one the help made.
    pub(super) fn has_page(&self, name: &str) -> bool {
        self.pages.contains_key(name) || self.made.contains(name)
    }

    /// The words for `english` in the catalog of `page`, or in the shared one; whether they are the shared one's.
    pub(super) fn word<'a>(&'a self, page: &str, context: &str, english: &'a str) -> Option<(bool, &'a str)> {
        let own = self.pages.get(page).and_then(|catalog| catalog.get(context, english));
        own.map(|words| (false, words)).or_else(|| self.common.get(context, english).map(|words| (true, words)))
    }
}

/// A code is lower case: a language of two or three letters, then subtags of two to eight letters or digits, as `pt-br`.
fn check_code(code: &str) -> Result<(), String> {
    let mut parts = code.split('-');
    let language = parts.next().unwrap_or_default();
    let fits = (2..=3).contains(&language.len())
        && language.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
    if fits { Ok(()) } else { Err(format!("i18n/languages.toml: [{code}] is not a language code in lower case, as `de` or `pt-br`")) }
}

/// Every file under `folder` whose name ends in `.<extension>`, by its path from `folder` without the extension. No folder is no file.
fn files_of(folder: &Path, extension: &str) -> Result<Vec<(String, PathBuf)>, String> {
    let mut found = Vec::new();
    let mut folders = vec![(folder.to_owned(), 0usize)];
    let mut seen = 0usize;
    while let Some((at, depth)) = folders.pop() {
        let entries = match fs::read_dir(&at) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", at.display())),
        };
        for entry in entries {
            seen = seen.saturating_add(1);
            if seen > MOST_FILES {
                return Err(format!("{}: more than {MOST_FILES} files", folder.display()));
            }
            let entry = entry.map_err(|e| format!("{}: {e}", at.display()))?;
            let path = entry.path();
            if path.is_dir() && depth < MOST_DEPTH {
                folders.push((path, depth.saturating_add(1)));
            } else if path.extension().is_some_and(|found| found == extension) {
                let Ok(relative) = path.strip_prefix(folder) else { continue };
                let stem = relative.with_extension("").to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
                found.push((stem, path));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The catalogs of the language `code`, by the names of their files without the extension.
fn read_catalogs(root: &Path, code: &str) -> Result<BTreeMap<String, Catalog>, String> {
    let mut catalogs = BTreeMap::new();
    for (stem, path) in files_of(&root.join(CATALOGS).join(code), "tsv")? {
        let file = format!("{CATALOGS}/{code}/{stem}.tsv");
        let limit = diacraft_i18n::limits::MAX_CATALOG_BYTES as u64;
        if fs::metadata(&path).map_err(|e| format!("{file}: {e}"))?.len() > limit {
            return Err(format!("{file}: over {limit} bytes"));
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        catalogs.insert(stem, Catalog::parse(&file, code, &text)?);
    }
    Ok(catalogs)
}

/// Why the site tool cannot make a page of a language from the English page `name`, if it cannot.
fn page_of(root: &Path, name: &str) -> Result<(), String> {
    if name == "404.html" {
        return Err("the page for a missing address has no translation".into());
    }
    let path = root.join("site").join(name);
    let Some(head) = head_of(&path)? else { return Err(format!("no page of the website is named {name}")) };
    if head.contains(xtask::pages::help::site::MARK) {
        return Err(format!("{name} is made from the help, which translates it: the site takes no catalog for it"));
    }
    Ok(())
}

/// The first bytes of the file at `path`; `None` when it is not there.
fn head_of(path: &Path) -> Result<Option<String>, String> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut bytes = Vec::new();
    file.take(HEAD_BYTES).read_to_end(&mut bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The names, from `folder`, of the pages in it that the help generator made.
fn help_pages(folder: &Path) -> Result<BTreeSet<String>, String> {
    let mut made = BTreeSet::new();
    for (stem, path) in files_of(folder, "html")? {
        if head_of(&path)?.is_some_and(|head| head.contains(xtask::pages::help::site::MARK)) {
            made.insert(format!("{stem}.html"));
        }
    }
    Ok(made)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/site/languages/language/tests.rs"]
mod tests;
