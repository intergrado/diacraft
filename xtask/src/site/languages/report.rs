//! What the tool says of the pages of the languages: what shows in English, what translates nothing, and what a release may not leave untranslated.

use std::collections::BTreeSet;

use super::language::Language;
use super::page::Made;

/// What making the pages of the languages found. None of it stops `--write` or the check; `refusals` stop a release.
#[derive(Debug, Default)]
pub(in crate::site) struct Report {
    notes: Vec<String>,
    refusals: Vec<String>,
}

impl Report {
    /// What to say of the pages, one line each.
    pub(in crate::site) fn lines(&self) -> &[String] {
        &self.notes
    }

    /// Why a release may not go out, when a published language lacks what each release translates.
    pub(in crate::site) fn release(&self) -> Result<(), String> {
        if self.refusals.is_empty() {
            return Ok(());
        }
        Err(format!("site: a release needs the Features page and the current changelog section of every language:\n  {}", self.refusals.join("\n  ")))
    }

    /// Notes what the page `name` of `language` shows in English.
    pub(super) fn page(&mut self, language: &Language, name: &str, made: &Made) {
        let code = language.code();
        if let Some(said) = pieces(made.missing.iter().map(|(_, _, english)| english)) {
            self.notes.push(format!("{code}/{name}: {said}"));
        }
        let current = |section: &Option<usize>| name == "features.html" || (name == "changelog.html" && *section == Some(0));
        let owed = made.missing.iter().filter(|(_, section, _)| current(section)).map(|(_, _, english)| english);
        if let Some(said) = pieces(owed) {
            self.refusals.push(format!("{code}: {name}: {said}"));
        }
    }

    /// Notes that `language` has no catalog for the page `name`, which a release needs.
    pub(super) fn not_made(&mut self, language: &Language, name: &str) {
        self.refusals.push(format!("{}: {name} is not translated", language.code()));
    }

    /// Notes the rows of the catalog `file` that translate nothing.
    pub(super) fn unused(&mut self, file: &str, rows: &BTreeSet<&str>) {
        if let Some(first) = rows.first() {
            let count = rows.len();
            let rows = if count == 1 { "row translates" } else { "rows translate" };
            self.notes.push(format!("{file}: {count} {rows} no piece of the pages (first: \"{first}\")"));
        }
    }
}

/// How many pieces of `missing` are not translated, and the first of them.
fn pieces<'a>(mut missing: impl Iterator<Item = &'a String>) -> Option<String> {
    let first = missing.next()?;
    let count = missing.count().saturating_add(1);
    let pieces = if count == 1 { "piece is not translated and shows" } else { "pieces are not translated and show" };
    Some(format!("{count} {pieces} in English (first: \"{first}\")"))
}
